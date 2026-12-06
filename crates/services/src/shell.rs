// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! `ShellActor`: interactive message-passing CLI over UART.
//!
//! Reads raw serial input via [`Message::SerialRx`], performs line editing, and dispatches
//! typed actor messages ([`Message::QueryTelemetry`], [`Message::Ping`]) to system services.

use alloc::collections::VecDeque;
use alloc::format;
use alloc::string::String;
use core::fmt::Write as _;

use klastos_kernel::{Actor, Context, Message, TelemetryQuery, TelemetryReport};

use crate::telemetry::TELEMETRY_ACTOR_NAME;

/// Canonical directory name registered by [`ShellActor`].
pub const SHELL_ACTOR_NAME: &str = "shell";

const PROMPT: &str = "klastos> ";
const MAX_LINE_LEN: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EscState {
    Normal,
    SawEsc,
    InCsi,
}

/// Interactive line-oriented CLI actor for KlastOS.
pub struct ShellActor {
    platform_name: &'static str,
    line_buf: String,
    deferred_rx: VecDeque<u8>,
    awaiting_reply: bool,
    last_was_cr: bool,
    esc_state: EscState,
    ping_seq: u64,
}

impl ShellActor {
    /// Creates a new [`ShellActor`] displaying `platform_name` in its boot banner.
    pub fn new(platform_name: &'static str) -> Self {
        Self {
            platform_name,
            line_buf: String::with_capacity(MAX_LINE_LEN),
            deferred_rx: VecDeque::with_capacity(64),
            awaiting_reply: false,
            last_was_cr: false,
            esc_state: EscState::Normal,
            ping_seq: 0,
        }
    }

    fn emit_banner(&self, ctx: &mut Context<'_>) {
        let mut banner = String::with_capacity(384);
        let _ = writeln!(banner);
        let _ = writeln!(
            banner,
            "============================================================"
        );
        let _ = writeln!(
            banner,
            "  KlastOS v{}  |  Experimental Actor-Based Microkernel",
            env!("CARGO_PKG_VERSION")
        );
        let _ = writeln!(banner, "  License         : GNU GPLv3 (no_std, non-POSIX)");
        let _ = writeln!(banner, "  Platform        : {}", self.platform_name);
        let _ = writeln!(
            banner,
            "============================================================"
        );
        let _ = writeln!(banner, "Type 'help' for available actor commands.");
        let _ = write!(banner, "{PROMPT}");
        ctx.emit_console(banner);
    }

    fn emit_prompt(&self, ctx: &mut Context<'_>) {
        ctx.emit_console(PROMPT);
    }

    fn process_rx_byte(&mut self, byte: u8, ctx: &mut Context<'_>) {
        // Swallow ANSI/VT100 escape sequences (e.g., arrow keys) cleanly.
        match self.esc_state {
            EscState::SawEsc => {
                self.esc_state = if byte == b'[' || byte == b'O' {
                    EscState::InCsi
                } else {
                    EscState::Normal
                };
                return;
            }
            EscState::InCsi => {
                if (0x40..=0x7E).contains(&byte) {
                    self.esc_state = EscState::Normal;
                }
                return;
            }
            EscState::Normal => {
                if byte == 0x1B {
                    self.esc_state = EscState::SawEsc;
                    return;
                }
            }
        }

        // Normalize CRLF: ignore '\n' immediately following '\r'.
        if byte == b'\n' && self.last_was_cr {
            self.last_was_cr = false;
            return;
        }
        self.last_was_cr = byte == b'\r';

        match byte {
            b'\r' | b'\n' => {
                ctx.emit_console("\n");
                let cmd_line = String::from(self.line_buf.trim());
                self.line_buf.clear();
                self.execute_command(&cmd_line, ctx);
            }

            // Backspace (BS 0x08 or DEL 0x7F)
            0x08 | 0x7F => {
                if self.line_buf.pop().is_some() {
                    ctx.emit_console("\x08 \x08");
                }
            }

            // Ctrl+C: cancel current input line
            0x03 => {
                self.line_buf.clear();
                ctx.emit_console("^C\n");
                self.emit_prompt(ctx);
            }

            // Ctrl+U: erase whole current input line
            0x15 => {
                let mut erase = String::with_capacity(self.line_buf.len() * 3);
                for _ in 0..self.line_buf.len() {
                    erase.push_str("\x08 \x08");
                }
                self.line_buf.clear();
                if !erase.is_empty() {
                    ctx.emit_console(erase);
                }
            }

            // Ctrl+L: clear terminal screen and redraw current buffer
            0x0C => {
                ctx.emit_console(format!("\x1b[2J\x1b[H{PROMPT}{}", self.line_buf));
            }

            // Printable ASCII characters
            0x20..=0x7E if self.line_buf.len() < MAX_LINE_LEN => {
                let ch = byte as char;
                self.line_buf.push(ch);
                let mut echo = [0u8; 4];
                ctx.emit_console(ch.encode_utf8(&mut echo));
            }

            _ => {}
        }
    }

    fn drain_deferred_rx(&mut self, ctx: &mut Context<'_>) {
        while !self.awaiting_reply {
            let Some(byte) = self.deferred_rx.pop_front() else {
                break;
            };
            self.process_rx_byte(byte, ctx);
        }
    }

    fn execute_command(&mut self, line: &str, ctx: &mut Context<'_>) {
        if line.is_empty() {
            self.emit_prompt(ctx);
            return;
        }

        let (cmd, rest) = match line.split_once(char::is_whitespace) {
            Some((c, r)) => (c, r.trim_start()),
            None => (line, ""),
        };

        match cmd {
            "help" | "?" => {
                let mut out = String::with_capacity(448);
                let _ = writeln!(out, "Available KlastOS shell commands:");
                let _ = writeln!(out, "  help         Show this command summary");
                let _ = writeln!(
                    out,
                    "  actors       List active actors and message queue counters"
                );
                let _ = writeln!(
                    out,
                    "  mem          Show kernel heap memory usage and fragmentation"
                );
                let _ = writeln!(
                    out,
                    "  uptime       Display monotonic clock ticks and system uptime"
                );
                let _ = writeln!(
                    out,
                    "  ping         Send a typed Ping message to TelemetryActor"
                );
                let _ = writeln!(out, "  echo <text>  Echo <text> back to the serial console");
                let _ = writeln!(out, "  clear        Clear the terminal screen");
                let _ = write!(out, "{PROMPT}");
                ctx.emit_console(out);
            }

            "echo" => {
                ctx.emit_console(format!("{rest}\n{PROMPT}"));
            }

            "clear" => {
                ctx.emit_console(format!("\x1b[2J\x1b[H{PROMPT}"));
            }

            "ping" => {
                let Some(telemetry_id) = ctx.lookup_actor(TELEMETRY_ACTOR_NAME) else {
                    ctx.emit_console(format!(
                        "error: '{TELEMETRY_ACTOR_NAME}' actor not found\n{PROMPT}"
                    ));
                    return;
                };
                self.ping_seq += 1;
                let seq = self.ping_seq;
                let sent_ticks = ctx.now_ticks();
                match ctx.send(
                    telemetry_id,
                    Message::Ping {
                        reply_to: ctx.self_id(),
                        seq,
                        sent_ticks,
                    },
                ) {
                    Ok(()) => {
                        self.awaiting_reply = true;
                    }
                    Err(err) => {
                        ctx.emit_console(format!("error: ping send failed: {err}\n{PROMPT}"));
                    }
                }
            }

            "actors" => self.query_telemetry(TelemetryQuery::Actors, ctx),
            "mem" => self.query_telemetry(TelemetryQuery::Memory, ctx),
            "uptime" => self.query_telemetry(TelemetryQuery::Uptime, ctx),

            unknown => {
                ctx.emit_console(format!(
                    "unknown command: '{unknown}' (type 'help' for available commands)\n{PROMPT}"
                ));
            }
        }
    }

    fn query_telemetry(&mut self, kind: TelemetryQuery, ctx: &mut Context<'_>) {
        let Some(telemetry_id) = ctx.lookup_actor(TELEMETRY_ACTOR_NAME) else {
            ctx.emit_console(format!(
                "error: '{TELEMETRY_ACTOR_NAME}' actor not found\n{PROMPT}"
            ));
            return;
        };
        match ctx.send(
            telemetry_id,
            Message::QueryTelemetry {
                reply_to: ctx.self_id(),
                kind,
            },
        ) {
            Ok(()) => {
                self.awaiting_reply = true;
            }
            Err(err) => {
                ctx.emit_console(format!("error: telemetry query failed: {err}\n{PROMPT}"));
            }
        }
    }

    fn render_telemetry(&self, kind: TelemetryQuery, report: &TelemetryReport) -> String {
        let mut out = String::with_capacity(512);

        match kind {
            TelemetryQuery::Actors | TelemetryQuery::All => {
                let _ = writeln!(
                    out,
                    "ID        NAME            QUEUED    PROCESSED         SENT"
                );
                let _ = writeln!(
                    out,
                    "----------------------------------------------------------"
                );
                for actor in &report.actors {
                    let id_label = format!("{}", actor.id);
                    let _ = writeln!(
                        out,
                        "{:<9} {:<15} {:>6} {:>12} {:>12}",
                        id_label,
                        actor.name,
                        actor.queued_messages,
                        actor.processed_messages,
                        actor.sent_messages,
                    );
                }
                let _ = writeln!(
                    out,
                    "----------------------------------------------------------"
                );
                let _ = writeln!(
                    out,
                    "Active actors: {} | Scheduler turns: {} | Messages routed: {}",
                    report.actors.len(),
                    report.scheduler_ticks,
                    report.total_messages_routed,
                );
            }

            TelemetryQuery::Memory => {
                let h = &report.heap;
                let pct_tenths = if h.total_bytes > 0 {
                    ((h.used_bytes as u64 * 1000) / h.total_bytes as u64) as u32
                } else {
                    0
                };
                let _ = writeln!(out, "Kernel Heap Allocator (Coalescing Free-List):");
                let _ = writeln!(
                    out,
                    "  Total capacity     : {:>10} B ({} KiB)",
                    h.total_bytes,
                    h.total_bytes / 1024
                );
                let _ = writeln!(
                    out,
                    "  Used memory        : {:>10} B ({} KiB, {}.{}%)",
                    h.used_bytes,
                    h.used_bytes / 1024,
                    pct_tenths / 10,
                    pct_tenths % 10
                );
                let _ = writeln!(
                    out,
                    "  Free memory        : {:>10} B ({} KiB)",
                    h.free_bytes,
                    h.free_bytes / 1024
                );
                let _ = writeln!(
                    out,
                    "  Peak used          : {:>10} B ({} KiB)",
                    h.peak_used_bytes,
                    h.peak_used_bytes / 1024
                );
                let _ = writeln!(
                    out,
                    "  Live allocations   : {:>10}   (free fragments: {})",
                    h.active_allocations, h.free_fragments
                );
                let _ = writeln!(
                    out,
                    "  Alloc / Dealloc ops: {:>10} / {}",
                    h.total_alloc_calls, h.total_dealloc_calls
                );
            }

            TelemetryQuery::Uptime => {
                let total_secs = report.uptime_micros / 1_000_000;
                let millis = (report.uptime_micros % 1_000_000) / 1_000;
                let micros_rem = report.uptime_micros % 1_000;
                let hours = total_secs / 3600;
                let mins = (total_secs % 3600) / 60;
                let secs = total_secs % 60;

                let _ = writeln!(
                    out,
                    "System Uptime : {:02}:{:02}:{:02}.{:03}_{:03} ({} us)",
                    hours, mins, secs, millis, micros_rem, report.uptime_micros
                );
                let _ = writeln!(
                    out,
                    "Clock Source  : {} ticks @ {} Hz",
                    report.uptime_ticks, report.clock_hz
                );
                let _ = writeln!(
                    out,
                    "Scheduler     : {} cooperative turns",
                    report.scheduler_ticks
                );
            }
        }

        let _ = write!(out, "{PROMPT}");
        out
    }
}

impl Actor for ShellActor {
    fn name(&self) -> &'static str {
        SHELL_ACTOR_NAME
    }

    fn handle(&mut self, msg: Message, ctx: &mut Context<'_>) {
        match msg {
            Message::Bootstrap => {
                self.emit_banner(ctx);
            }

            Message::SerialRx(byte) => {
                if self.awaiting_reply {
                    if self.deferred_rx.len() < MAX_LINE_LEN {
                        self.deferred_rx.push_back(byte);
                    }
                } else {
                    self.process_rx_byte(byte, ctx);
                }
            }

            Message::Pong {
                from,
                seq,
                sent_ticks,
            } => {
                let rtt_ticks = ctx.now_ticks().wrapping_sub(sent_ticks);
                let rtt_us = ctx.ticks_to_micros(rtt_ticks);
                let sender_name = ctx.actor_name(from).unwrap_or("unknown");
                ctx.emit_console(format!(
                    "pong from {sender_name} ({from}): seq={seq} rtt={rtt_ticks} ticks ({rtt_us} us)\n{PROMPT}"
                ));
                self.awaiting_reply = false;
                self.drain_deferred_rx(ctx);
            }

            Message::TelemetryResponse { kind, report } => {
                let formatted = self.render_telemetry(kind, &report);
                ctx.emit_console(formatted);
                self.awaiting_reply = false;
                self.drain_deferred_rx(ctx);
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

            Message::Tick { .. }
            | Message::ConsoleWrite(_)
            | Message::QueryTelemetry { .. }
            | Message::KernelStatsSnapshot { .. } => {}
        }
    }
}
