// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Core actor primitives: identifiers, typed messages, isolated execution context, and [`Actor`] trait.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use crate::allocator::HeapStats;

/// Unique opaque address of an actor registered with the cooperative scheduler.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ActorId(pub u32);

impl fmt::Display for ActorId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "actor#{}", self.0)
    }
}

/// Error returned when an actor attempts to enqueue a message to another actor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendError {
    /// Target [`ActorId`] does not correspond to a live actor.
    UnknownActor(ActorId),
    /// Target actor's bounded inbox has reached capacity.
    InboxFull(ActorId),
}

impl fmt::Display for SendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownActor(id) => write!(f, "unknown destination {id}"),
            Self::InboxFull(id) => write!(f, "inbox full for {id}"),
        }
    }
}

/// Sub-category of telemetry requested from `TelemetryActor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TelemetryQuery {
    /// Full system report.
    All,
    /// Active actors table and message counters.
    Actors,
    /// Kernel heap memory statistics.
    Memory,
    /// Monotonic clock ticks and formatted uptime.
    Uptime,
}

/// Value-type snapshot of a single actor's scheduling and message statistics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActorSummary {
    /// Unique actor identifier.
    pub id: ActorId,
    /// Registered symbolic name (e.g. `"telemetry"`, `"shell"`).
    pub name: &'static str,
    /// Number of unread messages currently waiting in this actor's inbox.
    pub queued_messages: usize,
    /// Total messages handled by this actor since spawn.
    pub processed_messages: u64,
    /// Total messages sent by this actor to peers since spawn.
    pub sent_messages: u64,
}

/// Complete value-type telemetry report passed by message from `TelemetryActor` to requesters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TelemetryReport {
    /// Raw hardware timer ticks elapsed since boot.
    pub uptime_ticks: u64,
    /// Hardware clock frequency in Hz.
    pub clock_hz: u64,
    /// Computed monotonic uptime in microseconds.
    pub uptime_micros: u64,
    /// Cooperative turns executed by the kernel scheduler.
    pub scheduler_ticks: u64,
    /// Total typed messages delivered across all actor inboxes.
    pub total_messages_routed: u64,
    /// Live kernel heap allocator statistics.
    pub heap: HeapStats,
    /// Per-actor state and message counters.
    pub actors: Vec<ActorSummary>,
}

/// Strongly-typed message envelope exchanged between isolated KlastOS actors.
///
/// KlastOS forbids shared mutable state between actors: all inter-actor coordination
/// occurs exclusively by passing owned [`Message`] values through bounded FIFO inboxes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// Lifecycle initialization signal delivered once immediately after an actor is spawned.
    Bootstrap,

    /// Periodic cooperative timer pulse carrying monotonic hardware ticks and clock frequency.
    Tick {
        /// Monotonic ticks read from the platform [`klastos_hal::ClockSource`].
        now_ticks: u64,
        /// Nominal frequency of the platform clock in Hz.
        clock_hz: u64,
    },

    /// Single raw byte received from a hardware serial console device.
    SerialRx(u8),

    /// UTF-8 text payload addressed to a console sink actor.
    ConsoleWrite(String),

    /// Diagnostic round-trip liveness probe.
    Ping {
        /// Actor expecting the [`Message::Pong`] response.
        reply_to: ActorId,
        /// Caller-chosen sequence number.
        seq: u64,
        /// Monotonic tick count when [`Message::Ping`] was emitted.
        sent_ticks: u64,
    },

    /// Diagnostic round-trip liveness reply.
    Pong {
        /// Actor that answered the ping.
        from: ActorId,
        /// Echoed sequence number.
        seq: u64,
        /// Original monotonic tick count from the request.
        sent_ticks: u64,
    },

    /// Requests a typed telemetry report from `TelemetryActor`.
    QueryTelemetry {
        /// Actor inbox that should receive [`Message::TelemetryResponse`].
        reply_to: ActorId,
        /// Specific telemetry view requested by the caller.
        kind: TelemetryQuery,
    },

    /// Typed telemetry report delivered to a requesting actor.
    TelemetryResponse {
        /// Echoed query selector.
        kind: TelemetryQuery,
        /// Owned snapshot of system telemetry.
        report: TelemetryReport,
    },

    /// Authoritative kernel scheduler and heap snapshot delivered to `TelemetryActor`.
    KernelStatsSnapshot {
        /// Raw monotonic clock ticks since boot.
        uptime_ticks: u64,
        /// Clock frequency in Hz.
        clock_hz: u64,
        /// Cooperative actor turns executed so far.
        scheduler_ticks: u64,
        /// Total messages routed across actor inboxes.
        total_messages_routed: u64,
        /// Live kernel heap allocator statistics.
        heap: HeapStats,
        /// Per-actor scheduling and message metrics.
        actors: Vec<ActorSummary>,
    },
}

/// Directory entry mapping a symbolic service name to its [`ActorId`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirectoryEntry {
    /// Registered actor identifier.
    pub id: ActorId,
    /// Symbolic actor name.
    pub name: &'static str,
    /// Remaining capacity in the target actor's inbox at the start of the turn.
    pub available_slots: usize,
}

/// Scoped execution environment provided to [`Actor::handle`] during a cooperative turn.
///
/// Stages outgoing messages and console output without holding borrows across actor slots.
pub struct Context<'a> {
    self_id: ActorId,
    self_name: &'static str,
    now_ticks: u64,
    clock_hz: u64,
    directory: &'a [DirectoryEntry],
    pub(crate) staged_sends: &'a mut Vec<(ActorId, Message)>,
    pub(crate) staged_console: &'a mut Vec<String>,
    pub(crate) request_stats: bool,
}

impl<'a> Context<'a> {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        self_id: ActorId,
        self_name: &'static str,
        now_ticks: u64,
        clock_hz: u64,
        directory: &'a [DirectoryEntry],
        staged_sends: &'a mut Vec<(ActorId, Message)>,
        staged_console: &'a mut Vec<String>,
    ) -> Self {
        Self {
            self_id,
            self_name,
            now_ticks,
            clock_hz,
            directory,
            staged_sends,
            staged_console,
            request_stats: false,
        }
    }

    /// Returns the [`ActorId`] of the currently executing actor.
    pub const fn self_id(&self) -> ActorId {
        self.self_id
    }

    /// Returns the registered symbolic name of the currently executing actor.
    pub const fn self_name(&self) -> &'static str {
        self.self_name
    }

    /// Monotonic hardware tick timestamp captured at the start of this turn.
    pub const fn now_ticks(&self) -> u64 {
        self.now_ticks
    }

    /// Nominal frequency in Hz of the platform clock source.
    pub const fn clock_hz(&self) -> u64 {
        self.clock_hz
    }

    /// Converts a tick count or delta into microseconds using overflow-safe 128-bit arithmetic.
    pub const fn ticks_to_micros(&self, ticks: u64) -> u64 {
        if self.clock_hz == 0 {
            return 0;
        }
        if self.clock_hz == 1_000_000 {
            return ticks;
        }
        ((ticks as u128 * 1_000_000u128) / self.clock_hz as u128) as u64
    }

    /// Monotonic uptime in microseconds at the start of this turn.
    pub const fn now_micros(&self) -> u64 {
        self.ticks_to_micros(self.now_ticks)
    }

    /// Resolves a live actor's [`ActorId`] by symbolic service name (e.g. `"telemetry"`).
    pub fn lookup_actor(&self, name: &str) -> Option<ActorId> {
        self.directory
            .iter()
            .find(|entry| entry.name == name)
            .map(|entry| entry.id)
    }

    ///Resolves an [`ActorId`] back to its symbolic service name if registered.
    pub fn actor_name(&self, id: ActorId) -> Option<&'static str> {
        self.directory
            .iter()
            .find(|entry| entry.id == id)
            .map(|entry| entry.name)
    }

    /// Enqueues a typed [`Message`] for asynchronous delivery to `target`.
    pub fn send(&mut self, target: ActorId, msg: Message) -> Result<(), SendError> {
        let Some(entry) = self.directory.iter().find(|entry| entry.id == target) else {
            return Err(SendError::UnknownActor(target));
        };
        let already_staged = self
            .staged_sends
            .iter()
            .filter(|(dest, _)| *dest == target)
            .count();
        if already_staged >= entry.available_slots {
            return Err(SendError::InboxFull(target));
        }
        self.staged_sends.push((target, msg));
        Ok(())
    }

    /// Requests that the scheduler deliver an authoritative [`Message::KernelStatsSnapshot`]
    /// to this actor's inbox at the end of the current turn.
    pub fn request_kernel_stats(&mut self) {
        self.request_stats = true;
    }

    /// Queues UTF-8 console output to be drained asynchronously by the kernel's console sink.
    pub fn emit_console(&mut self, text: impl Into<String>) {
        self.staged_console.push(text.into());
    }
}

/// Fundamental isolation unit of KlastOS.
///
/// Every subsystem—drivers, telemetry, shell, TCP/TLS stack, window compositor, and applications—
/// implements [`Actor`] with private state and communicates solely via [`Message`] passing.
pub trait Actor {
    /// Symbolic name registered in the kernel actor directory.
    fn name(&self) -> &'static str;

    /// Cooperatively processes one [`Message`] to completion without blocking.
    fn handle(&mut self, msg: Message, ctx: &mut Context<'_>);
}
