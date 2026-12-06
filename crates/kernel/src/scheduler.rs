// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Single-core cooperative actor scheduler with bounded typed FIFO inboxes.

use alloc::boxed::Box;
use alloc::collections::VecDeque;
use alloc::string::String;
use alloc::vec::Vec;

use klastos_hal::{ClockSource, UartDevice};

use crate::actor::{Actor, ActorId, ActorSummary, Context, DirectoryEntry, Message, SendError};
use crate::allocator::heap_stats;

/// Default maximum unread messages buffered per actor inbox.
pub const DEFAULT_INBOX_CAPACITY: usize = 256;

/// Maximum bytes drained from UART RX per scheduler pump iteration to preserve fairness.
const MAX_SERIAL_BYTES_PER_PUMP: usize = 64;

/// Maximum cooperative actor turns executed per `poll_io_and_step` cycle before re-polling I/O.
const MAX_TURNS_PER_PUMP: usize = 64;

struct ActorSlot {
    id: ActorId,
    name: &'static str,
    actor: Box<dyn Actor>,
    inbox: VecDeque<Message>,
    inbox_capacity: usize,
    processed_messages: u64,
    sent_messages: u64,
}

/// Cooperative round-robin actor scheduler for KlastOS.
pub struct Scheduler {
    actors: Vec<ActorSlot>,
    next_actor_id: u32,
    rr_cursor: usize,
    scheduler_ticks: u64,
    total_messages_routed: u64,
    console_outbox: VecDeque<String>,
    tick_subscribers: Vec<ActorId>,
    directory_scratch: Vec<DirectoryEntry>,
    sends_scratch: Vec<(ActorId, Message)>,
    console_scratch: Vec<String>,
    last_periodic_tick_us: u64,
    periodic_tick_interval_us: u64,
}

impl Default for Scheduler {
    fn default() -> Self {
        Self::new()
    }
}

impl Scheduler {
    /// Creates an empty cooperative actor scheduler with a 100 ms periodic telemetry tick.
    pub fn new() -> Self {
        Self {
            actors: Vec::with_capacity(16),
            next_actor_id: 0,
            rr_cursor: 0,
            scheduler_ticks: 0,
            total_messages_routed: 0,
            console_outbox: VecDeque::with_capacity(32),
            tick_subscribers: Vec::with_capacity(4),
            directory_scratch: Vec::with_capacity(16),
            sends_scratch: Vec::with_capacity(16),
            console_scratch: Vec::with_capacity(8),
            last_periodic_tick_us: 0,
            periodic_tick_interval_us: 100_000,
        }
    }

    /// Registers a new isolated actor with default inbox capacity and enqueues [`Message::Bootstrap`].
    pub fn spawn(&mut self, actor: Box<dyn Actor>) -> ActorId {
        self.spawn_with_capacity(actor, DEFAULT_INBOX_CAPACITY)
    }

    /// Registers a new isolated actor with a custom `inbox_capacity` and enqueues [`Message::Bootstrap`].
    pub fn spawn_with_capacity(&mut self, actor: Box<dyn Actor>, inbox_capacity: usize) -> ActorId {
        let cap = inbox_capacity.max(4);
        let id = ActorId(self.next_actor_id);
        self.next_actor_id += 1;

        let name = actor.name();
        let mut inbox = VecDeque::with_capacity(cap.min(32));
        inbox.push_back(Message::Bootstrap);
        self.total_messages_routed += 1;

        self.actors.push(ActorSlot {
            id,
            name,
            actor,
            inbox,
            inbox_capacity: cap,
            processed_messages: 0,
            sent_messages: 0,
        });

        id
    }

    /// Resolves a registered actor's [`ActorId`] by symbolic service name.
    pub fn lookup_by_name(&self, name: &str) -> Option<ActorId> {
        self.actors
            .iter()
            .find(|slot| slot.name == name)
            .map(|slot| slot.id)
    }

    /// Subscribes `actor_id` to receive periodic 10 Hz [`Message::Tick`] impulses.
    pub fn subscribe_ticks(&mut self, actor_id: ActorId) {
        if !self.tick_subscribers.contains(&actor_id) {
            self.tick_subscribers.push(actor_id);
        }
    }

    /// Number of active actors managed by this scheduler.
    pub fn actor_count(&self) -> usize {
        self.actors.len()
    }

    /// Posts an external message (e.g. hardware event) directly into `target`'s inbox.
    pub fn post(&mut self, target: ActorId, msg: Message) -> Result<(), SendError> {
        let Some(slot) = self.actors.iter_mut().find(|s| s.id == target) else {
            return Err(SendError::UnknownActor(target));
        };
        if slot.inbox.len() >= slot.inbox_capacity {
            return Err(SendError::InboxFull(target));
        }
        slot.inbox.push_back(msg);
        self.total_messages_routed += 1;
        Ok(())
    }

    /// Pops the next queued console output chunk emitted by actors, if any.
    pub fn pop_console_output(&mut self) -> Option<String> {
        self.console_outbox.pop_front()
    }

    /// Executes a single cooperative turn for the next runnable actor in round-robin order.
    ///
    /// Returns `true` if a message was dispatched, or `false` if every actor inbox is empty.
    pub fn step_once(&mut self, clock: &dyn ClockSource) -> bool {
        let count = self.actors.len();
        if count == 0 {
            return false;
        }

        // Select next actor with a pending message using round-robin fairness.
        let mut chosen_idx = None;
        for offset in 0..count {
            let idx = (self.rr_cursor + offset) % count;
            if !self.actors[idx].inbox.is_empty() {
                chosen_idx = Some(idx);
                self.rr_cursor = (idx + 1) % count;
                break;
            }
        }

        let Some(idx) = chosen_idx else {
            return false;
        };

        let Some(msg) = self.actors[idx].inbox.pop_front() else {
            return false;
        };

        // Build directory snapshot before mutably borrowing the target actor.
        self.directory_scratch.clear();
        for slot in &self.actors {
            self.directory_scratch.push(DirectoryEntry {
                id: slot.id,
                name: slot.name,
                available_slots: slot.inbox_capacity.saturating_sub(slot.inbox.len()),
            });
        }

        self.sends_scratch.clear();
        self.console_scratch.clear();

        let self_id = self.actors[idx].id;
        let self_name = self.actors[idx].name;
        let now_ticks = clock.now_ticks();
        let clock_hz = clock.frequency_hz();

        let request_stats = {
            let mut ctx = Context::new(
                self_id,
                self_name,
                now_ticks,
                clock_hz,
                &self.directory_scratch,
                &mut self.sends_scratch,
                &mut self.console_scratch,
            );
            self.actors[idx].actor.handle(msg, &mut ctx);
            ctx.request_stats
        };

        self.scheduler_ticks += 1;
        self.actors[idx].processed_messages += 1;
        self.actors[idx].sent_messages += self.sends_scratch.len() as u64;

        for chunk in self.console_scratch.drain(..) {
            self.console_outbox.push_back(chunk);
        }

        for (dest, outbound) in self.sends_scratch.drain(..) {
            if let Some(dest_slot) = self.actors.iter_mut().find(|s| s.id == dest)
                && dest_slot.inbox.len() < dest_slot.inbox_capacity
            {
                dest_slot.inbox.push_back(outbound);
                self.total_messages_routed += 1;
            }
        }

        if request_stats {
            let snapshot = self.capture_stats_message(clock);
            let slot = &mut self.actors[idx];
            if slot.inbox.len() < slot.inbox_capacity {
                slot.inbox.push_back(snapshot);
                self.total_messages_routed += 1;
            }
        }

        true
    }

    /// Runs up to `max_turns` cooperative turns until all actor inboxes are quiescent.
    pub fn run_until_quiescent(&mut self, clock: &dyn ClockSource, max_turns: usize) -> usize {
        let mut executed = 0;
        while executed < max_turns && self.step_once(clock) {
            executed += 1;
        }
        executed
    }

    /// Architecture-agnostic I/O + scheduler pump iteration.
    ///
    /// 1. Polls non-blocking UART RX bytes and routes [`Message::SerialRx`] to `shell_actor`.
    /// 2. Delivers periodic [`Message::Tick`] updates to `telemetry_actor` (if provided).
    /// 3. Executes cooperative actor turns up to a fairness budget.
    /// 4. Flushes staged actor console output through `uart`.
    ///
    /// Returns `true` if any I/O or actor work occurred during this iteration.
    pub fn poll_io_and_step<U: UartDevice, C: ClockSource>(
        &mut self,
        uart: &mut U,
        clock: &C,
        shell_actor: ActorId,
        telemetry_actor: Option<ActorId>,
    ) -> bool {
        let mut did_work = false;

        // 1. Drain incoming serial bytes into ShellActor's typed inbox.
        for _ in 0..MAX_SERIAL_BYTES_PER_PUMP {
            let Some(byte) = uart.try_read_byte() else {
                break;
            };
            let _ = self.post(shell_actor, Message::SerialRx(byte));
            did_work = true;
        }

        // 2. Emit periodic Tick impulse for TelemetryActor and subscribed actors (e.g. DisplayActor).
        let now_us = clock.now_micros();
        if now_us.wrapping_sub(self.last_periodic_tick_us) >= self.periodic_tick_interval_us {
            self.last_periodic_tick_us = now_us;
            let tick_msg = Message::Tick {
                now_ticks: clock.now_ticks(),
                clock_hz: clock.frequency_hz(),
            };
            if let Some(telemetry_id) = telemetry_actor
                && !self.tick_subscribers.contains(&telemetry_id)
            {
                let _ = self.post(telemetry_id, tick_msg.clone());
                did_work = true;
            }
            for idx in 0..self.tick_subscribers.len() {
                let sub_id = self.tick_subscribers[idx];
                let _ = self.post(sub_id, tick_msg.clone());
                did_work = true;
            }
        }

        // 3. Dispatch cooperative actor messages.
        if self.run_until_quiescent(clock, MAX_TURNS_PER_PUMP) > 0 {
            did_work = true;
        }

        // 4. Flush outbound console chunks produced by actors.
        while let Some(text) = self.pop_console_output() {
            uart.write_str_crlf(&text);
            did_work = true;
        }

        did_work
    }

    fn capture_stats_message(&self, clock: &dyn ClockSource) -> Message {
        let mut summaries = Vec::with_capacity(self.actors.len());
        for slot in &self.actors {
            summaries.push(ActorSummary {
                id: slot.id,
                name: slot.name,
                queued_messages: slot.inbox.len(),
                processed_messages: slot.processed_messages,
                sent_messages: slot.sent_messages,
            });
        }

        Message::KernelStatsSnapshot {
            uptime_ticks: clock.now_ticks(),
            clock_hz: clock.frequency_hz(),
            scheduler_ticks: self.scheduler_ticks,
            total_messages_routed: self.total_messages_routed,
            heap: heap_stats(),
            actors: summaries,
        }
    }
}
