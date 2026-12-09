// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! `TelemetryActor`: isolated system metrics actor tracking uptime ticks, heap usage,
//! active actors, and per-actor message counters.

use alloc::collections::VecDeque;
use alloc::vec::Vec;

use klastos_kernel::{
    Actor, ActorId, ActorSummary, Context, HeapStats, Message, TelemetryQuery, TelemetryReport,
};

/// Canonical directory name registered by [`TelemetryActor`].
pub const TELEMETRY_ACTOR_NAME: &str = "telemetry";

/// System telemetry actor maintaining authoritative snapshots of uptime, memory, and actor metrics.
pub struct TelemetryActor {
    boot_ticks: u64,
    latest_ticks: u64,
    clock_hz: u64,
    scheduler_ticks: u64,
    total_messages_routed: u64,
    heap: HeapStats,
    actors: Vec<ActorSummary>,
    periodic_pulses: u64,
    pings_answered: u64,
    pending_queries: VecDeque<(ActorId, TelemetryQuery)>,
}

impl Default for TelemetryActor {
    fn default() -> Self {
        Self::new()
    }
}

impl TelemetryActor {
    /// Constructs a fresh [`TelemetryActor`] with zeroed counters.
    pub fn new() -> Self {
        Self {
            boot_ticks: 0,
            latest_ticks: 0,
            clock_hz: 0,
            scheduler_ticks: 0,
            total_messages_routed: 0,
            heap: HeapStats::default(),
            actors: Vec::new(),
            periodic_pulses: 0,
            pings_answered: 0,
            pending_queries: VecDeque::with_capacity(8),
        }
    }

    fn build_report(&self, ctx: &Context<'_>) -> TelemetryReport {
        let elapsed_ticks = self.latest_ticks.saturating_sub(self.boot_ticks);
        let uptime_micros = ctx.ticks_to_micros(elapsed_ticks);
        TelemetryReport {
            uptime_ticks: elapsed_ticks,
            clock_hz: self.clock_hz,
            uptime_micros,
            scheduler_ticks: self.scheduler_ticks,
            total_messages_routed: self.total_messages_routed,
            heap: self.heap,
            actors: self.actors.clone(),
        }
    }
}

impl Actor for TelemetryActor {
    fn name(&self) -> &'static str {
        TELEMETRY_ACTOR_NAME
    }

    fn handle(&mut self, msg: Message, ctx: &mut Context<'_>) {
        match msg {
            Message::Bootstrap => {
                self.boot_ticks = ctx.now_ticks();
                self.latest_ticks = self.boot_ticks;
                self.clock_hz = ctx.clock_hz();
                ctx.request_kernel_stats();
            }

            Message::Tick {
                now_ticks,
                clock_hz,
            } => {
                self.latest_ticks = now_ticks;
                self.clock_hz = clock_hz;
                self.periodic_pulses += 1;
            }

            Message::Ping {
                reply_to,
                seq,
                sent_ticks,
            } => {
                self.pings_answered += 1;
                let _ = ctx.send(
                    reply_to,
                    Message::Pong {
                        from: ctx.self_id(),
                        seq,
                        sent_ticks,
                    },
                );
            }

            Message::QueryTelemetry { reply_to, kind } => {
                self.pending_queries.push_back((reply_to, kind));
                ctx.request_kernel_stats();
            }

            Message::KernelStatsSnapshot {
                uptime_ticks,
                clock_hz,
                scheduler_ticks,
                total_messages_routed,
                heap,
                actors,
            } => {
                self.latest_ticks = uptime_ticks;
                self.clock_hz = clock_hz;
                self.scheduler_ticks = scheduler_ticks;
                self.total_messages_routed = total_messages_routed;
                self.heap = heap;
                self.actors = actors;

                if !self.pending_queries.is_empty() {
                    let report = self.build_report(ctx);
                    while let Some((reply_to, kind)) = self.pending_queries.pop_front() {
                        let _ = ctx.send(
                            reply_to,
                            Message::TelemetryResponse {
                                kind,
                                report: report.clone(),
                            },
                        );
                    }
                }
            }

            Message::SerialRx(_)
            | Message::ConsoleWrite(_)
            | Message::Pong { .. }
            | Message::TelemetryResponse { .. }
            | Message::CreateWindow { .. }
            | Message::SetWindowTitle { .. }
            | Message::WindowCreated { .. }
            | Message::WindowResized { .. }
            | Message::WindowClosed { .. }
            | Message::SubmitDrawList { .. }
            | Message::WmCommand { .. }
            | Message::WmResponse { .. }
            | Message::NetQueryStatus { .. }
            | Message::NetStatusResponse(_)
            | Message::NetSetEpoch { .. }
            | Message::NetSyncNtp { .. }
            | Message::NetIcmpPing { .. }
            | Message::NetCommandResponse { .. }
            | Message::HttpFetchRequest { .. }
            | Message::HttpFetchResponse { .. }
            | Message::StorageRequest { .. }
            | Message::StorageResponse(_)
            | Message::StoragePumpBlob
            | Message::FirmwareQueryStatus { .. }
            | Message::FirmwareReload { .. }
            | Message::FirmwareStatusResponse(_)
            | _ => {}
        }
    }
}
