// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! `DemoMonitorActor`: live multi-window system telemetry widget spawned via `spawn demo`.
//!
//! Demonstrates KlastOS actor isolation and `KlastWM` Master-Stack tiling:
//! - Requests its own managed window from [`crate::compositor::CompositorActor`].
//! - Polls [`crate::telemetry::TelemetryActor`] over typed [`Message::QueryTelemetry`] IPC.
//! - Submits retained [`DrawList`] scenes (`Clear`, `FillRect`, `DrawBorder`, `DrawText`)
//!   with live heap gauges, message-routing activity bars, and an active actors table.
//! - Cleanly self-terminates via [`Context::exit_self`] when closed with `wm close <id>`.

use alloc::format;
use alloc::vec::Vec;

use klastos_gfx::{FONT_HEIGHT, FONT_WIDTH, Rect};
use klastos_kernel::{
    Actor, Context, DrawList, Message, TelemetryQuery, TelemetryReport, WindowId,
};

use crate::compositor::COMPOSITOR_ACTOR_NAME;
use crate::telemetry::TELEMETRY_ACTOR_NAME;

/// Canonical directory name registered by [`DemoMonitorActor`].
pub const DEMO_ACTOR_NAME: &str = "sysmon";

const COL_BG: u32 = 0x0B111E;
const COL_PANEL_BG: u32 = 0x10192B;
const COL_BORDER: u32 = 0x23324B;
const COL_ACCENT_CYAN: u32 = 0x38BDF8;
const COL_ACCENT_INDIGO: u32 = 0x818CF8;
const COL_ACCENT_MINT: u32 = 0x4ADE80;
const COL_ACCENT_AMBER: u32 = 0xFBBF24;
const COL_BAR_TRACK: u32 = 0x1E293B;
const COL_TEXT_BRIGHT: u32 = 0xF8FAFC;
const COL_TEXT_PRIMARY: u32 = 0xE2E8F0;
const COL_TEXT_MUTED: u32 = 0x94A3B8;
const COL_TEXT_DIM: u32 = 0x64748B;

const HISTORY_SAMPLES: usize = 20;

/// Live system monitor widget actor spawned on demand from `ShellActor` (`spawn demo`).
pub struct DemoMonitorActor {
    instance: u32,
    window_id: Option<WindowId>,
    win_w: u32,
    win_h: u32,
    focused: bool,
    tick_div: u32,
    query_inflight: bool,
    prev_routed: u64,
    msg_deltas: [u32; HISTORY_SAMPLES],
    sample_cursor: usize,
    pulse: bool,
    latest_report: Option<TelemetryReport>,
}

impl DemoMonitorActor {
    /// Creates a new [`DemoMonitorActor`] with a 1-based `instance` label.
    pub fn new(instance: u32) -> Self {
        Self {
            instance,
            window_id: None,
            win_w: 0,
            win_h: 0,
            focused: false,
            tick_div: 0,
            query_inflight: false,
            prev_routed: 0,
            msg_deltas: [0; HISTORY_SAMPLES],
            sample_cursor: 0,
            pulse: false,
            latest_report: None,
        }
    }

    fn request_telemetry(&mut self, ctx: &mut Context<'_>) {
        if self.query_inflight {
            return;
        }
        if let Some(tid) = ctx.lookup_actor(TELEMETRY_ACTOR_NAME)
            && ctx
                .send(
                    tid,
                    Message::QueryTelemetry {
                        reply_to: ctx.self_id(),
                        kind: TelemetryQuery::All,
                    },
                )
                .is_ok()
        {
            self.query_inflight = true;
        }
    }

    fn push_draw_list(&self, ctx: &mut Context<'_>) {
        let (Some(win_id), Some(comp_id)) =
            (self.window_id, ctx.lookup_actor(COMPOSITOR_ACTOR_NAME))
        else {
            return;
        };
        if self.win_w < 80 || self.win_h < 48 {
            return;
        }

        let mut dl = DrawList::with_capacity(48);
        dl.clear(COL_BG);

        let pad = 8u32;
        let inner_w = self.win_w.saturating_sub(pad * 2);
        let max_cols = (inner_w.saturating_sub(16) / FONT_WIDTH) as usize;
        let mut cur_y = pad;

        // 1. Header Banner Box
        let hdr_rect = Rect::new(pad, cur_y, inner_w, 42);
        dl.fill_rect(hdr_rect, COL_PANEL_BG);
        dl.draw_border(hdr_rect, COL_BORDER);

        let dot = if self.pulse { "●" } else { "◆" };
        let dot_col = if self.pulse {
            COL_ACCENT_MINT
        } else {
            COL_ACCENT_CYAN
        };
        dl.draw_text(pad + 8, cur_y + 5, dot, dot_col, None);

        let title = format!("KlastOS Live Telemetry Monitor #{}", self.instance);
        let clipped_title: alloc::string::String = title.chars().take(max_cols.saturating_sub(3)).collect();
        dl.draw_text(pad + 24, cur_y + 5, clipped_title, COL_TEXT_BRIGHT, None);

        if let Some(rep) = &self.latest_report {
            let secs = rep.uptime_micros / 1_000_000;
            let tenths = (rep.uptime_micros / 100_000) % 10;
            let sub = format!(
                "Up {:02}:{:02}:{:02}.{} │ Turns {} │ Msgs {}",
                secs / 3600,
                (secs / 60) % 60,
                secs % 60,
                tenths,
                rep.scheduler_ticks,
                rep.total_messages_routed
            );
            let sub_clip: alloc::string::String = sub.chars().take(max_cols).collect();
            dl.draw_text(pad + 8, cur_y + 22, sub_clip, COL_TEXT_MUTED, None);
        } else {
            dl.draw_text(
                pad + 8,
                cur_y + 22,
                "Querying TelemetryActor via IPC...",
                COL_TEXT_DIM,
                None,
            );
        }
        cur_y += 50;

        // 2. Kernel Heap Gauge Panel
        if cur_y + 72 <= self.win_h.saturating_sub(pad) {
            let heap_rect = Rect::new(pad, cur_y, inner_w, 68);
            dl.fill_rect(heap_rect, COL_PANEL_BG);
            dl.draw_border(heap_rect, COL_BORDER);

            if let Some(rep) = &self.latest_report {
                let h = &rep.heap;
                let used_kib = h.used_bytes.div_ceil(1024);
                let peak_kib = h.peak_used_bytes.div_ceil(1024);
                let total_kib = h.total_bytes / 1024;
                let label = format!(
                    "Heap: {} / {} KiB (Peak {} KiB, Allocs {})",
                    used_kib, total_kib, peak_kib, h.active_allocations
                );
                let label_clip: alloc::string::String = label.chars().take(max_cols).collect();
                dl.draw_text(pad + 8, cur_y + 6, label_clip, COL_TEXT_PRIMARY, None);

                // Bar track + proportional fill (with minimum visible indicator when >0)
                let bar_w = inner_w.saturating_sub(16);
                let track = Rect::new(pad + 8, cur_y + 26, bar_w, 14);
                dl.fill_rect(track, COL_BAR_TRACK);
                dl.draw_border(track, COL_BORDER);

                if h.total_bytes > 0 && bar_w > 4 {
                    let inner_bar = bar_w - 2;
                    let raw_fill = ((h.used_bytes as u64 * inner_bar as u64) / h.total_bytes as u64) as u32;
                    let fill_w = raw_fill.max(if h.used_bytes > 0 { 6 } else { 0 }).min(inner_bar);
                    if fill_w > 0 {
                        dl.fill_rect(
                            Rect::new(track.x + 1, track.y + 1, fill_w, track.height - 2),
                            COL_ACCENT_CYAN,
                        );
                    }
                }

                let frag = format!(
                    "Free: {} KiB │ Free-list fragments: {}",
                    h.free_bytes / 1024,
                    h.free_fragments
                );
                let frag_clip: alloc::string::String = frag.chars().take(max_cols).collect();
                dl.draw_text(pad + 8, cur_y + 45, frag_clip, COL_TEXT_DIM, None);
            }
            cur_y += 76;
        }

        // 3. IPC Message Throughput Histogram Panel
        if cur_y + 72 <= self.win_h.saturating_sub(pad) {
            let chart_rect = Rect::new(pad, cur_y, inner_w, 66);
            dl.fill_rect(chart_rect, COL_PANEL_BG);
            dl.draw_border(chart_rect, COL_BORDER);

            let latest_delta = self.msg_deltas[(self.sample_cursor + HISTORY_SAMPLES - 1) % HISTORY_SAMPLES];
            let hdr = format!("IPC Activity ({} msgs / 250ms sample)", latest_delta);
            let hdr_clip: alloc::string::String = hdr.chars().take(max_cols).collect();
            dl.draw_text(pad + 8, cur_y + 5, hdr_clip, COL_ACCENT_INDIGO, None);

            let max_val = self
                .msg_deltas
                .iter()
                .copied()
                .max()
                .unwrap_or(1)
                .max(8);
            let plot_x = pad + 10;
            let plot_bottom = cur_y + 58;
            let max_bar_h = 32u32;
            let avail_w = inner_w.saturating_sub(20);
            let step_w = (avail_w / (HISTORY_SAMPLES as u32)).max(4);
            let bar_w = step_w.saturating_sub(2).max(2);

            for i in 0..HISTORY_SAMPLES {
                let sample_idx = (self.sample_cursor + i) % HISTORY_SAMPLES;
                let val = self.msg_deltas[sample_idx];
                let bh = ((val as u64 * max_bar_h as u64) / max_val as u64) as u32;
                let bh = bh.max(2).min(max_bar_h);
                let bx = plot_x + (i as u32) * step_w;
                if bx + bar_w <= pad + inner_w - 8 {
                    let bcol = if i + 1 == HISTORY_SAMPLES {
                        COL_ACCENT_AMBER
                    } else {
                        COL_ACCENT_INDIGO
                    };
                    dl.fill_rect(Rect::new(bx, plot_bottom - bh, bar_w, bh), bcol);
                }
            }
            cur_y += 74;
        }

        // 4. Active Actors Table filling remaining vertical space
        let rem_h = self.win_h.saturating_sub(cur_y + pad);
        if rem_h >= 44
            && let Some(rep) = &self.latest_report
        {
            let tbl_rect = Rect::new(pad, cur_y, inner_w, rem_h);
            dl.fill_rect(tbl_rect, COL_PANEL_BG);
            dl.draw_border(tbl_rect, COL_BORDER);

            let tbl_hdr = "ID       ACTOR         PROCESSED     SENT";
            let hdr_clip: alloc::string::String = tbl_hdr.chars().take(max_cols).collect();
            dl.draw_text(pad + 8, cur_y + 6, hdr_clip, COL_ACCENT_CYAN, None);
            dl.fill_rect(
                Rect::new(pad + 6, cur_y + 23, inner_w.saturating_sub(12), 1),
                COL_BORDER,
            );

            let mut row_y = cur_y + 27;
            let mut rows_drawn: Vec<u32> = Vec::new();
            for actor in &rep.actors {
                if row_y + FONT_HEIGHT + 4 > tbl_rect.bottom() {
                    break;
                }
                let is_self = actor.id == ctx.self_id();
                let row_str = format!(
                    "{:<8} {:<12} {:>10} {:>8}",
                    format!("{}", actor.id),
                    actor.name,
                    actor.processed_messages,
                    actor.sent_messages
                );
                let row_clip: alloc::string::String = row_str.chars().take(max_cols).collect();
                let fg = if is_self {
                    COL_ACCENT_MINT
                } else {
                    COL_TEXT_PRIMARY
                };
                dl.draw_text(pad + 8, row_y, row_clip, fg, None);
                rows_drawn.push(row_y);
                row_y += FONT_HEIGHT + 2;
            }
        }

        let _ = ctx.send(
            comp_id,
            Message::SubmitDrawList {
                window_id: win_id,
                draw_list: dl,
            },
        );
    }
}

impl Actor for DemoMonitorActor {
    fn name(&self) -> &'static str {
        DEMO_ACTOR_NAME
    }

    fn handle(&mut self, msg: Message, ctx: &mut Context<'_>) {
        match msg {
            Message::Bootstrap => {
                if let Some(comp_id) = ctx.lookup_actor(COMPOSITOR_ACTOR_NAME) {
                    let _ = ctx.send(
                        comp_id,
                        Message::CreateWindow {
                            owner: ctx.self_id(),
                            title: format!("sysmon-{} — Actor Telemetry", self.instance),
                            accepts_input: false,
                        },
                    );
                }
                self.request_telemetry(ctx);
            }

            Message::WindowCreated {
                window_id,
                content_width,
                content_height,
                focused,
            } => {
                self.window_id = Some(window_id);
                self.win_w = content_width;
                self.win_h = content_height;
                self.focused = focused;
                self.push_draw_list(ctx);
            }

            Message::WindowResized {
                window_id,
                content_width,
                content_height,
                focused,
            } => {
                if self.window_id == Some(window_id) {
                    self.win_w = content_width;
                    self.win_h = content_height;
                    self.focused = focused;
                    self.push_draw_list(ctx);
                }
            }

            Message::WindowClosed { window_id } => {
                if self.window_id == Some(window_id) {
                    self.window_id = None;
                    ctx.exit_self();
                }
            }

            Message::Tick { .. } => {
                self.tick_div = self.tick_div.wrapping_add(1);
                // Sample telemetry 4 times per second (every 10 ticks @ 40 FPS).
                if (self.tick_div % 10) == 0 {
                    self.pulse = !self.pulse;
                    self.request_telemetry(ctx);
                }
            }

            Message::TelemetryResponse { report, .. } => {
                self.query_inflight = false;
                let delta = if self.prev_routed == 0 {
                    12
                } else {
                    report.total_messages_routed.saturating_sub(self.prev_routed) as u32
                };
                self.prev_routed = report.total_messages_routed;
                self.msg_deltas[self.sample_cursor] = delta;
                self.sample_cursor = (self.sample_cursor + 1) % HISTORY_SAMPLES;
                self.latest_report = Some(report);
                self.push_draw_list(ctx);
            }

            Message::Ping {
                reply_to,
                seq,
                sent_ticks,
            } => {
                let _ = ctx.send(
                    reply_to,
                    Message::Pong {
                        from: ctx.self_id(),
                        seq,
                        sent_ticks,
                    },
                );
            }

            Message::SerialRx(_)
            | Message::ConsoleWrite(_)
            | Message::Pong { .. }
            | Message::QueryTelemetry { .. }
            | Message::KernelStatsSnapshot { .. }
            | Message::CreateWindow { .. }
            | Message::SetWindowTitle { .. }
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
            | Message::FirmwareStatusResponse(_) => {}

            Message::SystemControl(klastos_kernel::SystemCmd::PrepareShutdown) => {
                if let Some(win_id) = self.window_id.take()
                    && let Some(comp_id) = ctx.lookup_actor(COMPOSITOR_ACTOR_NAME)
                {
                    let _ = ctx.send(
                        comp_id,
                        Message::WmCommand {
                            reply_to: None,
                            action: klastos_kernel::WmAction::CloseWindow(win_id),
                        },
                    );
                }
                ctx.exit_self();
            }

            Message::TerminateActor { reply_to, reason } => {
                if let Some(win_id) = self.window_id.take()
                    && let Some(comp_id) = ctx.lookup_actor(COMPOSITOR_ACTOR_NAME)
                {
                    let _ = ctx.send(
                        comp_id,
                        Message::WmCommand {
                            reply_to: None,
                            action: klastos_kernel::WmAction::CloseWindow(win_id),
                        },
                    );
                }
                if let Some(req) = reply_to {
                    let _ = ctx.send(
                        req,
                        Message::ScriptExited {
                            from: ctx.self_id(),
                            summary: Some(alloc::format!(
                                "[killed {} (demo) — {reason}]\n",
                                ctx.self_id()
                            )),
                        },
                    );
                }
                ctx.exit_self();
            }

            _ => {}
        }
    }
}
