// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! `ShellActor`: dual-mode interactive CLI and live `top` TUI dashboard mirroring I/O
//! across UART and a graphical window managed by [`crate::compositor::CompositorActor`].
//!
//! Reads raw serial input via [`Message::SerialRx`], performs line editing and control
//! shortcuts, updates its retained graphical terminal [`DrawList`], and dispatches typed
//! actor messages to [`crate::storage::StorageActor`], [`crate::telemetry::TelemetryActor`],
//! [`crate::net::NetActor`], and [`crate::compositor::CompositorActor`].

use alloc::boxed::Box;
use alloc::collections::VecDeque;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write as _;

use klastos_gfx::{FONT_HEIGHT, FONT_WIDTH, MASCOT_NAME, RELEASE_CODENAME, Rect, SPLASH_DARK_FG};
use klastos_hal::{GpioPinSnapshot, PinLevel, PinMode};
use klastos_kernel::{
    Actor, ActorId, ActorLifecycleState, ActorSummary, AiCmd, AiEvent, Context, DrawList,
    FirmwareStatusReport, GpioCmd, GpioEvent, HttpResponse, Message, NetStatusReport,
    ScriptDialogRequest, ScriptDialogResponse, StorageCmd, StorageEntry, StorageEvent, SystemCmd,
    TelemetryQuery, TelemetryReport, WindowId, WmAction, WmLayoutMode, WmWindowInfo,
};
use klastos_klastscript::{ReplLineStatus, check_repl_completeness, parse_program};

use crate::ai::{AI_ACTOR_NAME, CODE_MODEL_PATH, DEFAULT_MODEL_PATH, STORY_MODEL_PATH};
use crate::arcade::{ArcadeActor, ArcadeGameKind, HIGHSCORES_PATH, HighScoreTable};
use crate::browser::{DEFAULT_START_TARGET, KlastBrowserActor, rewrite_url};
use crate::compositor::{COMPOSITOR_ACTOR_NAME, SAFE_POWEROFF_MESSAGE, format_welcome_guide_card};
use crate::demo::DemoMonitorActor;
use crate::editor::KlastEditActor;
use crate::firmware::WIFI_FIRMWARE_ACTOR_NAME;
use crate::gpio::GPIO_ACTOR_NAME;
use crate::http::{ActorHttpClient, HttpClient as _, NET_ACTOR_NAME, render_body_as_plain_text};
use crate::net::format_unix_utc;
use crate::script::ScriptActor;
use crate::storage::STORAGE_ACTOR_NAME;
use crate::telemetry::TELEMETRY_ACTOR_NAME;

/// Canonical directory name registered by the primary [`ShellActor`].
pub const SHELL_ACTOR_NAME: &str = "shell";

/// Directory name registered by secondary terminal windows spawned via `Alt + Enter`.
pub const SECONDARY_SHELL_ACTOR_NAME: &str = "shell-term";

const PROMPT: &str = "klastos> ";
const REPL_PROMPT: &str = "ks> ";
const REPL_CONT_PROMPT: &str = "..> ";
const KLASTFETCH_ANCHOR: &str = "               klast@klastos";
/// Width in character cells (`15 * 8 = 120 px`) reserved on the left of `klastfetch` for the `96x96` Mochi logo.
const KLASTFETCH_LOGO_COLS: usize = 15;
/// Hanging indent (`15` logo gutter + `11` `"Board    : "`) aligning wrapped `klastfetch` values neatly.
const KLASTFETCH_VALUE_INDENT: usize = 26;
const MAX_LINE_LEN: usize = 256;
const MAX_SCROLLBACK_LINES: usize = 96;
const PAGER_PAGE_LINES: usize = 20;
/// Number of `Message::Tick` pulses between live `top` polls (~500 ms at 40 Hz).
const TOP_REFRESH_TICKS: u32 = 20;

// Graphical terminal & TUI palette (`0x00RRGGBB`)
const TERM_BG: u32 = 0x090E18;
const TERM_FOOTER_BG: u32 = 0x0E1729;
const TERM_FOOTER_BORDER: u32 = 0x1E293B;
const TERM_FG_DEFAULT: u32 = 0xE2E8F0;
const TERM_FG_PROMPT: u32 = 0x7DD3FC;
const TERM_FG_BANNER: u32 = 0x38BDF8;
const TERM_FG_ERROR: u32 = 0xF87171;
const TERM_FG_MUTED: u32 = 0x64748B;

const TOP_BG: u32 = 0x070C15;
const TOP_HEADER_BG: u32 = 0x10233A;
const TOP_SECTION_BG: u32 = 0x0D192B;
const TOP_ACCENT: u32 = 0x38BDF8;
const TOP_GREEN: u32 = 0x4ADE80;
const TOP_AMBER: u32 = 0xFBBF24;
const TOP_BAR_BG: u32 = 0x1E293B;

// Interactive TUI dialog box palette (`0x00RRGGBB`)
const DLG_SHADOW_BG: u32 = 0x03060C;
const DLG_PANEL_BG: u32 = 0x0D1B2E;
const DLG_HEADER_BG: u32 = 0x143352;
const DLG_FIELD_BG: u32 = 0x070E18;
const DLG_BORDER_CYAN: u32 = 0x38BDF8;
const DLG_FIELD_BORDER: u32 = 0x7DD3FC;
const DLG_TITLE_FG: u32 = 0xF8FAFC;
const DLG_BODY_FG: u32 = 0xE2E8F0;
const DLG_HINT_FG: u32 = 0x64748B;
const DLG_SEL_BG: u32 = 0x184268;
const DLG_BTN_BG: u32 = 0x38BDF8;
const DLG_BTN_FG: u32 = 0x06101B;

#[derive(Debug, Clone)]
struct ScrollbackEntry {
    text: String,
    /// Minimum left column preserved on wrapped continuation lines (`0` for normal terminal rows;
    /// `KLASTFETCH_VALUE_INDENT` / `KLASTFETCH_LOGO_COLS` for `klastfetch` rows so wrapped text
    /// never crosses into the 15-column `96x96` Mochi logo margin).
    hanging_indent: usize,
    /// Marks row 0 (`klast@klastos`) of a `klastfetch` block to anchor the `96x96` Mochi sprite.
    logo_anchor: bool,
    /// Clamps decorative horizontal rules (`────`) to `max_cols` instead of wrapping stray dashes.
    clip_no_wrap: bool,
}

impl ScrollbackEntry {
    fn plain(text: String) -> Self {
        Self {
            text,
            hanging_indent: 0,
            logo_anchor: false,
            clip_no_wrap: false,
        }
    }
}

#[derive(Debug, Clone)]
enum ActiveDialogKind {
    Msg,
    Ask {
        input_buf: String,
    },
    Choice {
        options: Vec<String>,
        selected: usize,
    },
}

#[derive(Debug, Clone)]
struct ActiveDialog {
    owner: ActorId,
    title: String,
    body_lines: Vec<String>,
    inner_cols: usize,
    kind: ActiveDialogKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EscState {
    Normal,
    SawEsc,
    InCsi,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CatMode {
    Normal,
    Raw,
    Page,
}

/// Interactive dual-mode (UART + graphical window) CLI actor for KlastOS.
pub struct ShellActor {
    platform_name: &'static str,
    cwd: String,
    pending_cd: Option<String>,
    pending_cat_mode: CatMode,
    pending_hexdump_bytes: Option<usize>,
    pending_klastfetch: bool,
    pending_games_list: bool,
    pager_queue: VecDeque<String>,
    pager_total_lines: usize,
    pager_shown_lines: usize,
    line_buf: String,
    deferred_rx: VecDeque<u8>,
    awaiting_reply: bool,
    last_was_cr: bool,
    esc_state: EscState,
    ping_seq: u64,
    icmp_seq: u16,
    demo_seq: u32,
    http_client: ActorHttpClient,
    // Graphical terminal window state
    window_id: Option<WindowId>,
    win_width: u32,
    win_height: u32,
    win_focused: bool,
    scrollback: VecDeque<ScrollbackEntry>,
    current_out_line: String,
    term_esc_state: EscState,
    gui_dirty: bool,
    // Interactive live `top` TUI state
    top_active: bool,
    top_tick_counter: u32,
    top_uart_div: u32,
    top_telemetry: Option<TelemetryReport>,
    top_wm: Option<(WmLayoutMode, Vec<WmWindowInfo>)>,
    top_net: Option<NetStatusReport>,
    // KlastScript (`run <file.ks>` & interactive `repl`) session state
    pending_run_script: Option<(String, bool)>,
    fg_script: Option<ActorId>,
    fg_script_spawning: bool,
    script_awaiting_input: bool,
    repl_actor: Option<ActorId>,
    repl_spawning: bool,
    repl_busy: bool,
    repl_code_buf: String,
    active_dialog: Option<ActiveDialog>,
    fg_ai_streaming: bool,
    instance_num: u32,
    pending_direct_shutdown: bool,
}

impl ShellActor {
    /// Creates the primary [`ShellActor`] displaying `platform_name` in its boot banner.
    pub fn new(platform_name: &'static str) -> Self {
        Self::with_instance(platform_name, 1)
    }

    /// Creates a secondary interactive terminal [`ShellActor`] spawned on demand (`Alt + Enter`).
    pub fn new_secondary(platform_name: &'static str, instance_num: u32) -> Self {
        Self::with_instance(platform_name, instance_num.max(2))
    }

    fn with_instance(platform_name: &'static str, instance_num: u32) -> Self {
        Self {
            platform_name,
            cwd: String::from("/"),
            pending_cd: None,
            pending_cat_mode: CatMode::Normal,
            pending_hexdump_bytes: None,
            pending_klastfetch: false,
            pending_games_list: false,
            pager_queue: VecDeque::new(),
            pager_total_lines: 0,
            pager_shown_lines: 0,
            line_buf: String::with_capacity(MAX_LINE_LEN),
            deferred_rx: VecDeque::with_capacity(64),
            awaiting_reply: false,
            last_was_cr: false,
            esc_state: EscState::Normal,
            ping_seq: 0,
            icmp_seq: 0,
            demo_seq: 0,
            http_client: ActorHttpClient::new(),
            window_id: None,
            win_width: 0,
            win_height: 0,
            win_focused: true,
            scrollback: VecDeque::with_capacity(MAX_SCROLLBACK_LINES),
            current_out_line: String::with_capacity(128),
            term_esc_state: EscState::Normal,
            gui_dirty: false,
            top_active: false,
            top_tick_counter: 0,
            top_uart_div: 0,
            top_telemetry: None,
            top_wm: None,
            top_net: None,
            pending_run_script: None,
            fg_script: None,
            fg_script_spawning: false,
            script_awaiting_input: false,
            repl_actor: None,
            repl_spawning: false,
            repl_busy: false,
            repl_code_buf: String::new(),
            active_dialog: None,
            fg_ai_streaming: false,
            instance_num,
            pending_direct_shutdown: false,
        }
    }

    /// Emits `text` simultaneously to the UART console sink and the graphical terminal buffer.
    fn emit_both(&mut self, text: impl Into<String>, ctx: &mut Context<'_>) {
        let owned = text.into();
        self.feed_graphical_terminal(&owned);
        ctx.emit_console(owned);
    }

    /// Processes outbound console text into `scrollback` / `current_out_line` (supporting
    /// `\n`, backspace `\x08`, and ANSI clear `\x1b[2J`).
    fn feed_graphical_terminal(&mut self, text: &str) {
        let mut csi_param_2 = false;
        for ch in text.chars() {
            match self.term_esc_state {
                EscState::SawEsc => {
                    if ch == '[' {
                        self.term_esc_state = EscState::InCsi;
                        csi_param_2 = false;
                    } else {
                        self.term_esc_state = EscState::Normal;
                    }
                    continue;
                }
                EscState::InCsi => {
                    if ch == '2' {
                        csi_param_2 = true;
                    } else if ('@'..='~').contains(&ch) {
                        if ch == 'J' && csi_param_2 {
                            self.scrollback.clear();
                            self.current_out_line.clear();
                        }
                        self.term_esc_state = EscState::Normal;
                    }
                    continue;
                }
                EscState::Normal => {
                    if ch == '\x1b' {
                        self.term_esc_state = EscState::SawEsc;
                        continue;
                    }
                }
            }

            match ch {
                '\r' => {}
                '\n' => {
                    let completed = core::mem::take(&mut self.current_out_line);
                    self.push_scrollback_entry(ScrollbackEntry::plain(completed));
                }
                '\x08' => {
                    let _ = self.current_out_line.pop();
                }
                c if c >= ' ' => {
                    self.current_out_line.push(c);
                }
                _ => {}
            }
        }
        self.gui_dirty = true;
    }

    fn push_scrollback_entry(&mut self, entry: ScrollbackEntry) {
        if self.scrollback.len() >= MAX_SCROLLBACK_LINES {
            self.scrollback.pop_front();
        }
        self.scrollback.push_back(entry);
    }

    fn classify_line_color(line: &str) -> u32 {
        if line.starts_with("===")
            || line.starts_with("  KlastOS ")
            || line.starts_with(KLASTFETCH_ANCHOR)
        {
            TERM_FG_BANNER
        } else if line.starts_with(PROMPT) || line.contains("Mascot   : Mochi") {
            TERM_FG_PROMPT
        } else if line.starts_with("error:")
            || line.starts_with("unknown command:")
            || line.starts_with("wm: refusing")
        {
            TERM_FG_ERROR
        } else if line.starts_with("drwxr-xr-x") {
            TOP_ACCENT
        } else {
            TERM_FG_DEFAULT
        }
    }

    /// Word-wraps `line` to `max_cols` columns, indenting any continuation lines by at least
    /// `cont_indent` spaces (falling back to `min_indent` when the window is very narrow) so
    /// multi-line text beside the `96x96` Mochi badge never crosses into the left logo column.
    pub(crate) fn wrap_with_hanging_indent(
        line: &str,
        max_cols: usize,
        first_prefix_cols: usize,
        cont_indent: usize,
        min_indent: usize,
    ) -> Vec<String> {
        let max_c = max_cols.max(1);
        if line.is_empty() {
            return alloc::vec![String::new()];
        }

        let chars: Vec<char> = line.chars().collect();
        if chars.len() <= max_c {
            return alloc::vec![String::from(line)];
        }

        let eff_indent = if cont_indent > 0 && cont_indent + 10 <= max_c {
            cont_indent
        } else if min_indent > 0 && min_indent + 4 <= max_c {
            min_indent
        } else {
            0
        };

        let mut rows = Vec::new();

        // 1. First visual row (already includes leading spaces in `chars`)
        let min_break = first_prefix_cols.min(max_c);
        let first_end = if eff_indent > 0 {
            (min_break + 1..=max_c)
                .rev()
                .find(|&idx| idx < chars.len() && chars[idx] == ' ')
                .unwrap_or(max_c)
        } else {
            max_c
        };
        rows.push(chars[..first_end].iter().collect());

        let mut pos = first_end;
        if eff_indent > 0 {
            while pos < chars.len() && chars[pos] == ' ' {
                pos += 1;
            }
        }

        // 2. Continuation rows (strictly indented past the left Mochi logo column)
        let avail = max_c.saturating_sub(eff_indent).max(1);
        let indent_prefix: String = core::iter::repeat_n(' ', eff_indent).collect();

        while pos < chars.len() {
            let rem = chars.len() - pos;
            let take = if rem <= avail {
                rem
            } else if eff_indent > 0 {
                (1..=avail)
                    .rev()
                    .find(|&off| chars[pos + off] == ' ')
                    .unwrap_or(avail)
            } else {
                avail
            };

            let mut row = String::with_capacity(eff_indent + take);
            row.push_str(&indent_prefix);
            for &ch in &chars[pos..pos + take] {
                row.push(ch);
            }
            rows.push(row);

            pos += take;
            if eff_indent > 0 {
                while pos < chars.len() && chars[pos] == ' ' {
                    pos += 1;
                }
            }
        }

        rows
    }

    fn wrap_entry_into(
        entry: &ScrollbackEntry,
        max_cols: usize,
        color: u32,
        out: &mut Vec<(String, u32)>,
    ) {
        if entry.clip_no_wrap {
            out.push((Self::clip_chars(&entry.text, max_cols), color));
            return;
        }
        if entry.hanging_indent == 0 {
            Self::wrap_line_into(&entry.text, max_cols, color, out);
            return;
        }
        let min_indent = KLASTFETCH_LOGO_COLS.min(entry.hanging_indent);
        for wrapped in Self::wrap_with_hanging_indent(
            &entry.text,
            max_cols,
            entry.hanging_indent,
            entry.hanging_indent,
            min_indent,
        ) {
            out.push((wrapped, color));
        }
    }

    fn wrap_line_into(line: &str, max_cols: usize, color: u32, out: &mut Vec<(String, u32)>) {
        if line.is_empty() {
            out.push((String::new(), color));
            return;
        }
        let mut buf = String::with_capacity(max_cols.min(128));
        let mut col = 0usize;
        for ch in line.chars() {
            if col >= max_cols {
                out.push((core::mem::take(&mut buf), color));
                col = 0;
            }
            buf.push(ch);
            col += 1;
        }
        if !buf.is_empty() {
            out.push((buf, color));
        }
    }

    fn format_bytes_short(bytes: usize) -> String {
        if bytes < 1024 {
            format!("{bytes} B")
        } else if bytes < 1024 * 1024 {
            let tenths = ((bytes as u64 * 10) / 1024) as u32;
            format!("{}.{} KiB", tenths / 10, tenths % 10)
        } else {
            let tenths = ((bytes as u64 * 10) / (1024 * 1024)) as u32;
            format!("{}.{} MiB", tenths / 10, tenths % 10)
        }
    }

    fn clip_chars(s: &str, max_cols: usize) -> String {
        s.chars().take(max_cols).collect()
    }

    fn classify_actor_state(actor: &ActorSummary, self_id: ActorId) -> (&'static str, u32) {
        match actor.lifecycle {
            ActorLifecycleState::Uninitialized => ("INIT ", TOP_AMBER),
            ActorLifecycleState::WaitingForFirmware => ("FW_WT", TOP_AMBER),
            ActorLifecycleState::Failed => ("NO_FW", TERM_FG_MUTED),
            ActorLifecycleState::Ready => {
                if actor.id == self_id {
                    ("RUN  ", TOP_GREEN)
                } else if actor.queued_messages > 0 {
                    ("READY", TOP_ACCENT)
                } else {
                    ("WAIT ", TERM_FG_DEFAULT)
                }
            }
        }
    }

    /// Builds the dedicated full-window graphical TUI [`DrawList`] for live `top` mode.
    fn build_top_draw_list(&self, self_id: ActorId) -> DrawList {
        let w = self.win_width;
        let h = self.win_height;
        let pad_x = 8u32;
        let footer_h = 22u32;
        let max_cols = ((w.saturating_sub(pad_x * 2)) / FONT_WIDTH).max(20) as usize;

        let mut dl = DrawList::with_capacity(48);
        dl.clear(TOP_BG);

        // Top header bar
        let header_h = 26u32;
        dl.fill_rect(Rect::new(0, 0, w, header_h), TOP_HEADER_BG);
        dl.fill_rect(Rect::new(0, header_h - 1, w, 1), TOP_ACCENT);
        let compact = max_cols < 76;
        let title = if compact {
            "KlastOS TOP — Live System Dashboard  [q: exit, Ctrl+T: layout]"
        } else {
            "KlastOS TOP — Live System, Heap, KlastWM & Net Dashboard   [q / Ctrl+C: exit]"
        };
        dl.draw_text(
            pad_x,
            5,
            Self::clip_chars(title, max_cols),
            TOP_ACCENT,
            None,
        );

        let mut y = header_h + 6;
        let max_y = h.saturating_sub(footer_h + 4);

        if let Some(rep) = &self.top_telemetry {
            let total_secs = rep.uptime_micros / 1_000_000;
            let millis = (rep.uptime_micros % 1_000_000) / 1_000;
            let hours = total_secs / 3600;
            let mins = (total_secs % 3600) / 60;
            let secs = total_secs % 60;

            let cpu_line = if compact {
                format!(
                    "UP {:02}:{:02}:{:02}.{:03} │ {} Hz │ TURNS {} │ IPC {}",
                    hours, mins, secs, millis, rep.clock_hz, rep.scheduler_ticks, rep.total_messages_routed
                )
            } else {
                format!(
                    "UPTIME {:02}:{:02}:{:02}.{:03}  │  CLOCK {} Hz  │  TURNS {}  │  IPC ROUTED {}",
                    hours,
                    mins,
                    secs,
                    millis,
                    rep.clock_hz,
                    rep.scheduler_ticks,
                    rep.total_messages_routed
                )
            };
            if y + FONT_HEIGHT <= max_y {
                dl.draw_text(
                    pad_x,
                    y,
                    Self::clip_chars(&cpu_line, max_cols),
                    TERM_FG_DEFAULT,
                    None,
                );
                y += FONT_HEIGHT + 2;
            }

            let hs = &rep.heap;
            let pct_tenths = if hs.total_bytes > 0 {
                ((hs.used_bytes as u64 * 1000) / hs.total_bytes as u64) as u32
            } else {
                0
            };
            let heap_line = if compact {
                format!(
                    "HEAP {} / {} ({}.{}%) │ PEAK {} │ ALLOCS {}",
                    Self::format_bytes_short(hs.used_bytes),
                    Self::format_bytes_short(hs.total_bytes),
                    pct_tenths / 10,
                    pct_tenths % 10,
                    Self::format_bytes_short(hs.peak_used_bytes),
                    hs.active_allocations
                )
            } else {
                format!(
                    "HEAP   {} / {} ({}.{}%)  │  PEAK {}  │  ALLOCS {} (free frags: {})",
                    Self::format_bytes_short(hs.used_bytes),
                    Self::format_bytes_short(hs.total_bytes),
                    pct_tenths / 10,
                    pct_tenths % 10,
                    Self::format_bytes_short(hs.peak_used_bytes),
                    hs.active_allocations,
                    hs.free_fragments
                )
            };
            if y + FONT_HEIGHT <= max_y {
                dl.draw_text(
                    pad_x,
                    y,
                    Self::clip_chars(&heap_line, max_cols),
                    TERM_FG_PROMPT,
                    None,
                );
                y += FONT_HEIGHT + 3;
            }

            // Graphical heap usage bar
            let bar_w = w.saturating_sub(pad_x * 2);
            let bar_h = 10u32;
            if bar_w > 32 && y + bar_h + 6 <= max_y {
                dl.fill_rect(Rect::new(pad_x, y, bar_w, bar_h), TOP_BAR_BG);
                let fill_w = if hs.total_bytes > 0 {
                    (((hs.used_bytes as u64) * (bar_w as u64)) / (hs.total_bytes as u64))
                        .min(bar_w as u64) as u32
                } else {
                    0
                };
                if fill_w > 0 {
                    let bar_col = if pct_tenths > 800 {
                        TERM_FG_ERROR
                    } else if pct_tenths > 550 {
                        TOP_AMBER
                    } else {
                        TOP_GREEN
                    };
                    dl.fill_rect(Rect::new(pad_x, y, fill_w.max(2), bar_h), bar_col);
                }
                dl.draw_border(Rect::new(pad_x, y, bar_w, bar_h), TERM_FOOTER_BORDER);
                y += bar_h + 8;
            }

            // Per-actor table header
            if y + FONT_HEIGHT + 4 <= max_y {
                dl.fill_rect(
                    Rect::new(pad_x.saturating_sub(4), y, w.saturating_sub(pad_x), 18),
                    TOP_SECTION_BG,
                );
                let tbl_hdr = if compact {
                    "ID      ACTOR         STATE  Q  PROCESSED    SENT      HEAP   SHARE"
                } else {
                    "ID        ACTOR           STATE  QUEUE   PROCESSED       SENT      HEAP   SHARE"
                };
                dl.draw_text(
                    pad_x,
                    y + 1,
                    Self::clip_chars(tbl_hdr, max_cols),
                    TOP_ACCENT,
                    None,
                );
                y += 20;
            }

            let total_actor_heap: usize = rep
                .actors
                .iter()
                .map(|a| a.heap_bytes)
                .sum::<usize>()
                .max(1);

            for actor in &rep.actors {
                if y + FONT_HEIGHT > max_y {
                    break;
                }
                let (state_lbl, row_fg) = Self::classify_actor_state(actor, self_id);
                let share_tenths =
                    ((actor.heap_bytes as u64 * 1000) / total_actor_heap as u64) as u32;
                let id_str = format!("{}", actor.id);
                let heap_str = Self::format_bytes_short(actor.heap_bytes);
                let row = if compact {
                    format!(
                        "{:<7} {:<13} {} {:>2} {:>10} {:>7} {:>9} {:>3}.{}%",
                        id_str,
                        actor.name,
                        state_lbl,
                        actor.queued_messages,
                        actor.processed_messages,
                        actor.sent_messages,
                        heap_str,
                        share_tenths / 10,
                        share_tenths % 10
                    )
                } else {
                    format!(
                        "{:<9} {:<15} {} {:>6} {:>11} {:>10} {:>9}  {:>3}.{}%",
                        id_str,
                        actor.name,
                        state_lbl,
                        actor.queued_messages,
                        actor.processed_messages,
                        actor.sent_messages,
                        heap_str,
                        share_tenths / 10,
                        share_tenths % 10
                    )
                };
                dl.draw_text(pad_x, y, Self::clip_chars(&row, max_cols), row_fg, None);
                y += FONT_HEIGHT;
            }
            y += 8;
        } else if y + FONT_HEIGHT <= max_y {
            dl.draw_text(
                pad_x,
                y,
                "Querying TelemetryActor, CompositorActor, and NetActor...",
                TERM_FG_MUTED,
                None,
            );
            y += FONT_HEIGHT + 8;
        }

        // Active KlastWM Windows section
        if let Some((layout, windows)) = &self.top_wm
            && y + FONT_HEIGHT * 2 <= max_y
        {
            dl.fill_rect(
                Rect::new(pad_x.saturating_sub(4), y, w.saturating_sub(pad_x), 18),
                TOP_SECTION_BG,
            );
            let wm_hdr = format!(
                "KLASTWM WINDOWS  │  layout: {}  │  open: {}",
                layout,
                windows.len()
            );
            dl.draw_text(
                pad_x,
                y + 1,
                Self::clip_chars(&wm_hdr, max_cols),
                TOP_ACCENT,
                None,
            );
            y += 20;

            for win in windows {
                if y + FONT_HEIGHT > max_y {
                    break;
                }
                let focus_tag = if win.focused { "[*]" } else { "[ ]" };
                let vis_tag = if win.visible { "vis" } else { "hid" };
                let wline = format!(
                    "  {:<4} {} {:<9} {:>4}x{:<4} ({})  \"{}\"",
                    format!("{}", win.id),
                    focus_tag,
                    format!("{}", win.owner),
                    win.width,
                    win.height,
                    vis_tag,
                    win.title
                );
                let fg = if win.focused {
                    TERM_FG_PROMPT
                } else {
                    TERM_FG_DEFAULT
                };
                dl.draw_text(pad_x, y, Self::clip_chars(&wline, max_cols), fg, None);
                y += FONT_HEIGHT;
            }
            y += 8;
        }

        // NetActor section
        if let Some(net) = &self.top_net
            && y + FONT_HEIGHT * 2 <= max_y
        {
            dl.fill_rect(
                Rect::new(pad_x.saturating_sub(4), y, w.saturating_sub(pad_x), 18),
                TOP_SECTION_BG,
            );
            let ip_str = match net.ipv4_cidr {
                Some((ip, pfx)) => format!("{}.{}.{}.{}/{}", ip[0], ip[1], ip[2], ip[3], pfx),
                None => String::from("unassigned"),
            };
            let net_hdr = if compact {
                format!(
                    "NETACTOR │ link: {} │ IPv4: {} │ {}",
                    if net.link_up { "UP" } else { "DOWN" },
                    ip_str,
                    net.transport
                )
            } else {
                format!(
                    "NETACTOR ({})  │  link: {}  │  IPv4: {}",
                    net.transport,
                    if net.link_up { "UP" } else { "DOWN" },
                    ip_str
                )
            };
            dl.draw_text(
                pad_x,
                y + 1,
                Self::clip_chars(&net_hdr, max_cols),
                TOP_ACCENT,
                None,
            );
            y += 20;

            if y + FONT_HEIGHT <= max_y {
                let counters = if compact {
                    format!(
                        "  TX: {} pkts ({} B) │ RX: {} pkts ({} B) │ {}",
                        net.tx_packets, net.tx_bytes, net.rx_packets, net.rx_bytes, net.rng_backend
                    )
                } else {
                    format!(
                        "  TX: {} pkts ({} B)  │  RX: {} pkts ({} B)  │  RNG: {}",
                        net.tx_packets, net.tx_bytes, net.rx_packets, net.rx_bytes, net.rng_backend
                    )
                };
                dl.draw_text(
                    pad_x,
                    y,
                    Self::clip_chars(&counters, max_cols),
                    TERM_FG_DEFAULT,
                    None,
                );
            }
        }

        // Bottom footer hint bar
        let footer_y = h.saturating_sub(footer_h);
        dl.fill_rect(Rect::new(0, footer_y, w, footer_h), TERM_FOOTER_BG);
        dl.fill_rect(Rect::new(0, footer_y, w, 1), TERM_FOOTER_BORDER);
        let hint = if compact {
            "LIVE TOP (2 Hz) │ Press 'q' or Ctrl+C to exit │ Ctrl+T: layout"
        } else {
            "LIVE TOP (2 Hz) │ Press 'q' or Ctrl+C to return to shell │ Ctrl+T: toggle layout"
        };
        dl.draw_text(
            pad_x,
            footer_y + 3,
            Self::clip_chars(hint, max_cols),
            TOP_AMBER,
            None,
        );

        dl
    }

    /// Renders a compact ANSI snapshot of `top` to UART for headless serial users.
    fn render_top_uart_frame(&self, self_id: ActorId) -> String {
        let mut out = String::with_capacity(896);
        let _ = writeln!(
            out,
            "\x1b[2J\x1b[H=== KlastOS TOP — Live System Monitor (press 'q' to exit) ==="
        );
        if let Some(rep) = &self.top_telemetry {
            let total_secs = rep.uptime_micros / 1_000_000;
            let millis = (rep.uptime_micros % 1_000_000) / 1_000;
            let _ = writeln!(
                out,
                "Uptime: {:02}:{:02}:{:02}.{:03} | Turns: {} | Routed Msgs: {}",
                total_secs / 3600,
                (total_secs % 3600) / 60,
                total_secs % 60,
                millis,
                rep.scheduler_ticks,
                rep.total_messages_routed
            );
            let hs = &rep.heap;
            let pct = if hs.total_bytes > 0 {
                (hs.used_bytes * 100) / hs.total_bytes
            } else {
                0
            };
            let _ = writeln!(
                out,
                "Heap  : {} / {} ({}%) | Peak: {} | Allocs: {}",
                Self::format_bytes_short(hs.used_bytes),
                Self::format_bytes_short(hs.total_bytes),
                pct,
                Self::format_bytes_short(hs.peak_used_bytes),
                hs.active_allocations
            );
            let _ = writeln!(
                out,
                "------------------------------------------------------------------------"
            );
            let _ = writeln!(
                out,
                "ID        ACTOR           STATE  QUEUE   PROCESSED       SENT       HEAP"
            );
            for a in &rep.actors {
                let (st, _) = Self::classify_actor_state(a, self_id);
                let _ = writeln!(
                    out,
                    "{:<9} {:<15} {} {:>6} {:>11} {:>10} {:>10}",
                    format!("{}", a.id),
                    a.name,
                    st,
                    a.queued_messages,
                    a.processed_messages,
                    a.sent_messages,
                    Self::format_bytes_short(a.heap_bytes)
                );
            }
        }
        if let Some((layout, wins)) = &self.top_wm {
            let _ = writeln!(
                out,
                "------------------------------------------------------------------------"
            );
            let _ = write!(out, "KlastWM [{}]: ", layout);
            for (idx, w) in wins.iter().enumerate() {
                if idx > 0 {
                    let _ = write!(out, ", ");
                }
                let star = if w.focused { "*" } else { "" };
                let _ = write!(out, "{}{}({}x{} {})", w.id, star, w.width, w.height, w.title);
            }
            let _ = writeln!(out);
        }
        if let Some(net) = &self.top_net {
            let ip_str = match net.ipv4_cidr {
                Some((ip, pfx)) => format!("{}.{}.{}.{}/{}", ip[0], ip[1], ip[2], ip[3], pfx),
                None => String::from("unassigned"),
            };
            let _ = writeln!(
                out,
                "NetActor: {} | IP {} | TX {} pkts ({} B) | RX {} pkts ({} B)",
                if net.link_up { "UP" } else { "DOWN" },
                ip_str,
                net.tx_packets,
                net.tx_bytes,
                net.rx_packets,
                net.rx_bytes
            );
        }
        out
    }

    fn poll_top_sources(&self, ctx: &mut Context<'_>) {
        if let Some(tel_id) = ctx.lookup_actor(TELEMETRY_ACTOR_NAME) {
            let _ = ctx.send(
                tel_id,
                Message::QueryTelemetry {
                    reply_to: ctx.self_id(),
                    kind: TelemetryQuery::All,
                },
            );
        }
        if let Some(comp_id) = ctx.lookup_actor(COMPOSITOR_ACTOR_NAME) {
            let _ = ctx.send(
                comp_id,
                Message::WmQueryState {
                    reply_to: ctx.self_id(),
                },
            );
        }
        if let Some(net_id) = ctx.lookup_actor(NET_ACTOR_NAME) {
            let _ = ctx.send(
                net_id,
                Message::NetQueryStatus {
                    reply_to: ctx.self_id(),
                },
            );
        }
    }

    /// Submits an updated [`DrawList`] for the terminal window to `CompositorActor` when dirty.
    fn flush_gui_if_dirty(&mut self, ctx: &mut Context<'_>) {
        if !self.gui_dirty {
            return;
        }
        let (Some(win_id), Some(comp_id)) =
            (self.window_id, ctx.lookup_actor(COMPOSITOR_ACTOR_NAME))
        else {
            return;
        };
        if self.win_width < 64 || self.win_height < 40 {
            return;
        }

        if self.top_active {
            let dl = self.build_top_draw_list(ctx.self_id());
            if ctx
                .send(
                    comp_id,
                    Message::SubmitDrawList {
                        window_id: win_id,
                        draw_list: dl,
                    },
                )
                .is_ok()
            {
                self.gui_dirty = false;
            }
            return;
        }

        let pad_x = 8u32;
        let pad_y = 6u32;
        let footer_h = 22u32;
        let text_area_h = self.win_height.saturating_sub(footer_h + pad_y * 2);
        let max_cols = ((self.win_width.saturating_sub(pad_x * 2)) / FONT_WIDTH).max(16) as usize;
        let max_rows = (text_area_h / FONT_HEIGHT).max(2) as usize;

        let mut visual_rows: Vec<(String, u32)> = Vec::with_capacity(max_rows + 16);
        let mut logo_anchor_rows: Vec<usize> = Vec::new();
        for entry in &self.scrollback {
            if entry.logo_anchor {
                logo_anchor_rows.push(visual_rows.len());
            }
            let col = Self::classify_line_color(&entry.text);
            Self::wrap_entry_into(entry, max_cols, col, &mut visual_rows);
        }

        let mut active_line = String::with_capacity(self.current_out_line.len() + 4);
        active_line.push_str(&self.current_out_line);
        active_line.push(if self.win_focused { '█' } else { '░' });
        let active_col = Self::classify_line_color(&self.current_out_line);
        Self::wrap_line_into(&active_line, max_cols, active_col, &mut visual_rows);

        let start_idx = visual_rows.len().saturating_sub(max_rows);
        let visible_slice = &visual_rows[start_idx..];

        let mut dl = DrawList::with_capacity(visible_slice.len() + 6);
        dl.clear(TERM_BG);

        // Render any visible `96x96` Mochi mascot badges inside the reserved 15-column left gutter
        let max_badge_bottom = self.win_height.saturating_sub(footer_h) as isize;
        for anchor_idx in logo_anchor_rows {
            let rel_rows = (anchor_idx as isize) - (start_idx as isize);
            let badge_y_signed = (pad_y as isize) + rel_rows * (FONT_HEIGHT as isize) + 24;
            if badge_y_signed >= (pad_y as isize) && badge_y_signed + 96 <= max_badge_bottom {
                dl.draw_logo_96(pad_x + 8, badge_y_signed as u32, SPLASH_DARK_FG);
            }
        }

        for (i, (row_text, fg)) in visible_slice.iter().enumerate() {
            if !row_text.is_empty() {
                dl.draw_text(
                    pad_x,
                    pad_y + (i as u32) * FONT_HEIGHT,
                    row_text.clone(),
                    *fg,
                    None,
                );
            }
        }

        // Bottom shortcut hint bar with current working directory
        let footer_y = self.win_height.saturating_sub(footer_h);
        dl.fill_rect(Rect::new(0, footer_y, self.win_width, footer_h), TERM_FOOTER_BG);
        dl.fill_rect(Rect::new(0, footer_y, self.win_width, 1), TERM_FOOTER_BORDER);
        let hint = if self.active_dialog.is_some() {
            String::from("KlastScript TUI Dialog active │ Enter: confirm │ Ctrl+C: cancel script")
        } else {
            format!(
                "cwd: {} │ Ctrl+T/N: WM │ Try: run /examples/en/hello.ks, repl, klastfetch",
                self.cwd
            )
        };
        dl.draw_text(
            pad_x,
            footer_y + 3,
            Self::clip_chars(&hint, max_cols),
            TERM_FG_MUTED,
            None,
        );

        // Render centered modal TUI dialog overlay (`dialog_msg`, `dialog_ask`, `dialog_choice`)
        if let Some(dialog) = &self.active_dialog {
            self.append_dialog_overlay(&mut dl, dialog, footer_y);
        }

        if ctx
            .send(
                comp_id,
                Message::SubmitDrawList {
                    window_id: win_id,
                    draw_list: dl,
                },
            )
            .is_ok()
        {
            self.gui_dirty = false;
        }
    }

    fn emit_banner(&mut self, ctx: &mut Context<'_>) {
        let mut banner = String::with_capacity(460);
        let _ = writeln!(banner);
        let _ = writeln!(
            banner,
            "============================================================"
        );
        let _ = writeln!(
            banner,
            "  KlastOS {}  |  Official Mascot: {} (GNU GPLv3)",
            RELEASE_CODENAME, MASCOT_NAME
        );
        let _ = writeln!(banner, "  Platform        : {}", self.platform_name);
        let _ = writeln!(
            banner,
            "  Window Manager  : KlastWM Tiling/Monocle CompositorActor"
        );
        let _ = writeln!(
            banner,
            "  Storage         : FAT32 SD/EMMC StorageActor (mounted at /)"
        );
        let _ = writeln!(
            banner,
            "============================================================"
        );
        let _ = writeln!(
            banner,
            "Type 'welcome' for the Quick-Start Guide, 'help' for commands, or 'shutdown' to power off."
        );
        let _ = write!(banner, "{PROMPT}");
        self.emit_both(banner, ctx);
    }

    fn emit_prompt(&mut self, ctx: &mut Context<'_>) {
        self.emit_both(PROMPT, ctx);
    }

    fn send_wm_shortcut(&self, action: WmAction, ctx: &mut Context<'_>) {
        if let Some(comp_id) = ctx.lookup_actor(COMPOSITOR_ACTOR_NAME) {
            let _ = ctx.send(
                comp_id,
                Message::WmCommand {
                    reply_to: None,
                    action,
                },
            );
        }
    }

    fn handle_top_rx_byte(&mut self, byte: u8, ctx: &mut Context<'_>) {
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

        match byte {
            b'q' | b'Q' | 0x03 => {
                self.top_active = false;
                self.awaiting_reply = false;
                self.gui_dirty = true;
                self.emit_both("[exited top]\n", ctx);
                self.emit_prompt(ctx);
                self.drain_deferred_rx(ctx);
            }
            0x14 => self.send_wm_shortcut(WmAction::ToggleLayout, ctx),
            0x0E => self.send_wm_shortcut(WmAction::CycleFocus, ctx),
            _ => {}
        }
    }

    fn emit_pager_chunk(&mut self, count: usize, ctx: &mut Context<'_>) {
        let mut out = String::with_capacity(count * 64);
        let mut emitted = 0usize;
        while emitted < count {
            let Some(line) = self.pager_queue.pop_front() else {
                break;
            };
            let _ = writeln!(out, "{line}");
            emitted += 1;
            self.pager_shown_lines += 1;
        }
        if self.pager_queue.is_empty() {
            self.pager_total_lines = 0;
            self.pager_shown_lines = 0;
            let _ = write!(out, "{PROMPT}");
            self.emit_both(out, ctx);
        } else {
            let _ = write!(
                out,
                "-- MORE ({}/{} lines | Space: page, Enter: line, q: quit) --",
                self.pager_shown_lines, self.pager_total_lines
            );
            self.emit_both(out, ctx);
        }
    }

    fn handle_pager_rx_byte(&mut self, byte: u8, ctx: &mut Context<'_>) {
        // Erase the `-- MORE ... --` status prompt line before emitting more content
        let erase_prompt = "\r                                                                \r";
        match byte {
            b' ' => {
                ctx.emit_console(erase_prompt);
                self.current_out_line.clear();
                self.emit_pager_chunk(PAGER_PAGE_LINES, ctx);
            }
            b'\r' | b'\n' => {
                if byte == b'\n' && self.last_was_cr {
                    self.last_was_cr = false;
                    return;
                }
                self.last_was_cr = byte == b'\r';
                ctx.emit_console(erase_prompt);
                self.current_out_line.clear();
                self.emit_pager_chunk(1, ctx);
            }
            b'q' | b'Q' | 0x03 => {
                self.pager_queue.clear();
                self.pager_total_lines = 0;
                self.pager_shown_lines = 0;
                self.current_out_line.clear();
                ctx.emit_console(erase_prompt);
                self.emit_both(format!("[pager closed]\n{PROMPT}"), ctx);
            }
            _ => {}
        }
    }

    fn process_rx_byte(&mut self, byte: u8, ctx: &mut Context<'_>) {
        if !self.pager_queue.is_empty() {
            self.handle_pager_rx_byte(byte, ctx);
            return;
        }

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
                self.emit_both("\n", ctx);
                let cmd_line = String::from(self.line_buf.trim());
                self.line_buf.clear();
                self.execute_command(&cmd_line, ctx);
            }

            // Backspace (BS 0x08 or DEL 0x7F)
            0x08 | 0x7F => {
                if self.line_buf.pop().is_some() {
                    self.emit_both("\x08 \x08", ctx);
                }
            }

            // Ctrl+C: cancel current input line
            0x03 => {
                self.line_buf.clear();
                self.emit_both("^C\n", ctx);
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
                    self.emit_both(erase, ctx);
                }
            }

            // Ctrl+L: clear terminal screen and redraw current buffer
            0x0C => {
                let redraw = format!("\x1b[2J\x1b[H{PROMPT}{}", self.line_buf);
                self.emit_both(redraw, ctx);
            }

            // Ctrl+T: KlastWM shortcut — toggle Tiling <-> Monocle layout
            0x14 => {
                self.send_wm_shortcut(WmAction::ToggleLayout, ctx);
            }

            // Ctrl+N: KlastWM shortcut — cycle focused window
            0x0E => {
                self.send_wm_shortcut(WmAction::CycleFocus, ctx);
            }

            // Printable ASCII characters
            0x20..=0x7E if self.line_buf.len() < MAX_LINE_LEN => {
                let ch = byte as char;
                self.line_buf.push(ch);
                let mut echo = [0u8; 4];
                self.emit_both(ch.encode_utf8(&mut echo), ctx);
            }

            _ => {}
        }
    }

    fn is_script_busy_without_input(&self) -> bool {
        if self.fg_script_spawning || self.repl_spawning || self.fg_ai_streaming {
            return true;
        }
        let waiting_interactive = self.script_awaiting_input || self.active_dialog.is_some();
        if self.fg_script.is_some() && !waiting_interactive {
            return true;
        }
        if self.repl_actor.is_some() && self.repl_busy && !waiting_interactive {
            return true;
        }
        false
    }

    fn drain_deferred_rx(&mut self, ctx: &mut Context<'_>) {
        while !self.awaiting_reply && !self.top_active && !self.is_script_busy_without_input() {
            let Some(byte) = self.deferred_rx.pop_front() else {
                break;
            };
            self.route_interactive_byte(byte, ctx);
        }
    }

    fn route_interactive_byte(&mut self, byte: u8, ctx: &mut Context<'_>) {
        if self.active_dialog.is_some() {
            self.handle_dialog_rx_byte(byte, ctx);
        } else if self.script_awaiting_input {
            self.handle_script_input_rx_byte(byte, ctx);
        } else if self.repl_actor.is_some() {
            self.handle_repl_rx_byte(byte, ctx);
        } else {
            self.process_rx_byte(byte, ctx);
        }
    }

    fn word_wrap_dialog_text(text: &str, max_cols: usize) -> Vec<String> {
        let width = max_cols.max(16);
        let mut lines = Vec::new();
        for raw_para in text.split('\n') {
            let para = raw_para.trim_end_matches('\r');
            if para.trim().is_empty() {
                lines.push(String::new());
                continue;
            }
            let mut cur = String::new();
            for word in para.split_whitespace() {
                let wlen = word.chars().count();
                let clen = cur.chars().count();
                if clen == 0 {
                    if wlen <= width {
                        cur.push_str(word);
                    } else {
                        let mut chunk = String::new();
                        for ch in word.chars() {
                            chunk.push(ch);
                            if chunk.chars().count() >= width {
                                lines.push(core::mem::take(&mut chunk));
                            }
                        }
                        cur = chunk;
                    }
                } else if clen + 1 + wlen <= width {
                    cur.push(' ');
                    cur.push_str(word);
                } else {
                    lines.push(core::mem::take(&mut cur));
                    cur.push_str(word);
                }
            }
            if !cur.is_empty() {
                lines.push(cur);
            }
        }
        if lines.is_empty() {
            lines.push(String::new());
        }
        lines
    }

    fn pad_or_clip(s: &str, width: usize) -> String {
        let mut out = String::with_capacity(width + 4);
        let mut count = 0usize;
        for ch in s.chars() {
            if count >= width {
                break;
            }
            out.push(ch);
            count += 1;
        }
        while count < width {
            out.push(' ');
            count += 1;
        }
        out
    }

    fn repeat_char(ch: char, count: usize) -> String {
        let mut s = String::with_capacity(count * ch.len_utf8());
        for _ in 0..count {
            s.push(ch);
        }
        s
    }

    fn open_tui_dialog(
        &mut self,
        owner: ActorId,
        req: ScriptDialogRequest,
        ctx: &mut Context<'_>,
    ) {
        let win_cols = if self.win_width >= 160 {
            (self.win_width / FONT_WIDTH) as usize
        } else {
            80
        };
        let inner_cols = win_cols.saturating_sub(18).clamp(36, 56);

        let dialog = match req {
            ScriptDialogRequest::Msg { title, message } => ActiveDialog {
                owner,
                title,
                body_lines: Self::word_wrap_dialog_text(&message, inner_cols),
                inner_cols,
                kind: ActiveDialogKind::Msg,
            },
            ScriptDialogRequest::Ask { title, question } => ActiveDialog {
                owner,
                title,
                body_lines: Self::word_wrap_dialog_text(&question, inner_cols),
                inner_cols,
                kind: ActiveDialogKind::Ask {
                    input_buf: String::new(),
                },
            },
            ScriptDialogRequest::Choice {
                title,
                question,
                options,
            } => ActiveDialog {
                owner,
                title,
                body_lines: Self::word_wrap_dialog_text(&question, inner_cols),
                inner_cols,
                kind: ActiveDialogKind::Choice {
                    options,
                    selected: 0,
                },
            },
        };

        let uart_box = Self::format_dialog_uart(&dialog);
        ctx.emit_console(uart_box);
        self.active_dialog = Some(dialog);
        self.gui_dirty = true;
    }

    fn format_dialog_uart(dlg: &ActiveDialog) -> String {
        let w = dlg.inner_cols + 2;
        let top = format!("╔{}╗\n", Self::repeat_char('═', w));
        let mid = format!("╠{}╣\n", Self::repeat_char('═', w));
        let bot = format!("╚{}╝\n", Self::repeat_char('═', w));

        let mut out = String::with_capacity(512);
        out.push('\n');
        out.push_str(&top);
        let title_str = format!("◆ {}", dlg.title);
        let _ = writeln!(out, "║ {} ║", Self::pad_or_clip(&title_str, dlg.inner_cols));
        out.push_str(&mid);
        for line in &dlg.body_lines {
            let _ = writeln!(out, "║ {} ║", Self::pad_or_clip(line, dlg.inner_cols));
        }

        match &dlg.kind {
            ActiveDialogKind::Msg => {
                let _ = writeln!(out, "║ {} ║", Self::pad_or_clip("", dlg.inner_cols));
                let btn = "[   OK   ]  (Enter / Space)";
                let _ = writeln!(out, "║ {} ║", Self::pad_or_clip(btn, dlg.inner_cols));
                out.push_str(&bot);
            }
            ActiveDialogKind::Ask { .. } => {
                out.push_str(&bot);
                out.push_str("  > ");
            }
            ActiveDialogKind::Choice { options, selected } => {
                let _ = writeln!(out, "║ {} ║", Self::pad_or_clip("", dlg.inner_cols));
                for (i, opt) in options.iter().enumerate() {
                    let marker = if i == *selected { "▶" } else { " " };
                    let row = format!("{marker} [{}] {opt}", i + 1);
                    let _ = writeln!(out, "║ {} ║", Self::pad_or_clip(&row, dlg.inner_cols));
                }
                out.push_str(&bot);
                let _ = write!(
                    out,
                    "  Choice (Up/Down or 1-{}, Enter to confirm) [default {}]: ",
                    options.len(),
                    selected + 1
                );
            }
        }
        out
    }

    fn append_dialog_overlay(&self, dl: &mut DrawList, dlg: &ActiveDialog, usable_h: u32) {
        let box_cols = dlg.inner_cols + 4; // `║ ` + inner_cols + ` ║`
        let extra_rows = match &dlg.kind {
            ActiveDialogKind::Msg => 3, // spacer + [ OK ] button + hint
            ActiveDialogKind::Ask { .. } => 4, // ┌──┐ + │ input │ + └──┘ + hint
            ActiveDialogKind::Choice { options, .. } => options.len() + 2, // spacer + options + hint
        };
        let total_rows = 3 + dlg.body_lines.len() + extra_rows + 1; // top+title+sep + body + widget + bottom

        let box_w = (box_cols as u32) * FONT_WIDTH;
        let box_h = (total_rows as u32) * FONT_HEIGHT;
        let bx = self.win_width.saturating_sub(box_w) / 2;
        let by = usable_h.saturating_sub(box_h) / 2;

        // Drop shadow + solid panel + header accent band
        dl.fill_rect(Rect::new(bx + 8, by + 8, box_w, box_h), DLG_SHADOW_BG);
        dl.fill_rect(Rect::new(bx, by, box_w, box_h), DLG_PANEL_BG);
        dl.fill_rect(
            Rect::new(
                bx + FONT_WIDTH,
                by + FONT_HEIGHT,
                box_w.saturating_sub(FONT_WIDTH * 2),
                FONT_HEIGHT,
            ),
            DLG_HEADER_BG,
        );

        let hbar = Self::repeat_char('═', dlg.inner_cols + 2);
        let mut row_y = by;

        // Row 0: `╔══════╗`
        dl.draw_text(bx, row_y, format!("╔{hbar}╗"), DLG_BORDER_CYAN, None);
        row_y += FONT_HEIGHT;

        // Row 1: `║ ◆ Title ║`
        dl.draw_text(bx, row_y, "║", DLG_BORDER_CYAN, None);
        let title_padded = Self::pad_or_clip(&format!(" ◆ {}", dlg.title), dlg.inner_cols + 2);
        dl.draw_text(bx + FONT_WIDTH, row_y, title_padded, DLG_TITLE_FG, None);
        dl.draw_text(
            bx + ((box_cols - 1) as u32) * FONT_WIDTH,
            row_y,
            "║",
            DLG_BORDER_CYAN,
            None,
        );
        row_y += FONT_HEIGHT;

        // Row 2: `╠══════╣`
        dl.draw_text(bx, row_y, format!("╠{hbar}╣"), DLG_BORDER_CYAN, None);
        row_y += FONT_HEIGHT;

        // Body rows
        for line in &dlg.body_lines {
            dl.draw_text(bx, row_y, "║", DLG_BORDER_CYAN, None);
            dl.draw_text(
                bx + FONT_WIDTH * 2,
                row_y,
                Self::pad_or_clip(line, dlg.inner_cols),
                DLG_BODY_FG,
                None,
            );
            dl.draw_text(
                bx + ((box_cols - 1) as u32) * FONT_WIDTH,
                row_y,
                "║",
                DLG_BORDER_CYAN,
                None,
            );
            row_y += FONT_HEIGHT;
        }

        let draw_side_rails = |dl: &mut DrawList, y: u32| {
            dl.draw_text(bx, y, "║", DLG_BORDER_CYAN, None);
            dl.draw_text(
                bx + ((box_cols - 1) as u32) * FONT_WIDTH,
                y,
                "║",
                DLG_BORDER_CYAN,
                None,
            );
        };

        match &dlg.kind {
            ActiveDialogKind::Msg => {
                // Blank spacer row
                draw_side_rails(dl, row_y);
                row_y += FONT_HEIGHT;

                // Centered `[   OK   ]` highlighted button
                draw_side_rails(dl, row_y);
                let btn_label = "  [ OK ]  ";
                let btn_w = (btn_label.len() as u32) * FONT_WIDTH;
                let btn_x = bx + (box_w.saturating_sub(btn_w)) / 2;
                dl.draw_text(btn_x, row_y, btn_label, DLG_BTN_FG, Some(DLG_BTN_BG));
                row_y += FONT_HEIGHT;

                // Hint row
                draw_side_rails(dl, row_y);
                let hint = "Press Enter or Space to continue";
                let hx = bx + box_w.saturating_sub((hint.len() as u32) * FONT_WIDTH) / 2;
                dl.draw_text(hx, row_y, hint, DLG_HINT_FG, None);
                row_y += FONT_HEIGHT;
            }

            ActiveDialogKind::Ask { input_buf } => {
                let field_inner = dlg.inner_cols.saturating_sub(2);
                let sbar = Self::repeat_char('─', field_inner);

                // Top of single-line text field: `┌────┐`
                draw_side_rails(dl, row_y);
                dl.draw_text(
                    bx + FONT_WIDTH * 2,
                    row_y,
                    format!("┌{sbar}┐"),
                    DLG_FIELD_BORDER,
                    None,
                );
                row_y += FONT_HEIGHT;

                // Text field content: `│ answer█ │`
                draw_side_rails(dl, row_y);
                dl.fill_rect(
                    Rect::new(
                        bx + FONT_WIDTH * 3,
                        row_y,
                        (field_inner as u32) * FONT_WIDTH,
                        FONT_HEIGHT,
                    ),
                    DLG_FIELD_BG,
                );
                dl.draw_text(bx + FONT_WIDTH * 2, row_y, "│", DLG_FIELD_BORDER, None);
                let visible_cap = field_inner.saturating_sub(2).max(1);
                let char_cnt = input_buf.chars().count();
                let tail: String = if char_cnt > visible_cap {
                    input_buf.chars().skip(char_cnt - visible_cap).collect()
                } else {
                    input_buf.clone()
                };
                dl.draw_text(
                    bx + FONT_WIDTH * 3,
                    row_y,
                    format!(" {tail}█"),
                    DLG_TITLE_FG,
                    None,
                );
                dl.draw_text(
                    bx + ((2 + field_inner + 1) as u32) * FONT_WIDTH,
                    row_y,
                    "│",
                    DLG_FIELD_BORDER,
                    None,
                );
                row_y += FONT_HEIGHT;

                // Bottom of single-line text field: `└────┘`
                draw_side_rails(dl, row_y);
                dl.draw_text(
                    bx + FONT_WIDTH * 2,
                    row_y,
                    format!("└{sbar}┘"),
                    DLG_FIELD_BORDER,
                    None,
                );
                row_y += FONT_HEIGHT;

                // Hint row
                draw_side_rails(dl, row_y);
                dl.draw_text(
                    bx + FONT_WIDTH * 2,
                    row_y,
                    Self::pad_or_clip("Enter: confirm │ Backspace: edit │ Ctrl+C: cancel", dlg.inner_cols),
                    DLG_HINT_FG,
                    None,
                );
                row_y += FONT_HEIGHT;
            }

            ActiveDialogKind::Choice { options, selected } => {
                draw_side_rails(dl, row_y);
                row_y += FONT_HEIGHT;

                for (idx, opt) in options.iter().enumerate() {
                    draw_side_rails(dl, row_y);
                    let is_sel = idx == *selected;
                    if is_sel {
                        dl.fill_rect(
                            Rect::new(
                                bx + FONT_WIDTH * 2,
                                row_y,
                                (dlg.inner_cols as u32) * FONT_WIDTH,
                                FONT_HEIGHT,
                            ),
                            DLG_SEL_BG,
                        );
                    }
                    let prefix = if is_sel { "▶" } else { " " };
                    let label =
                        Self::pad_or_clip(&format!(" {prefix} [{}] {opt}", idx + 1), dlg.inner_cols);
                    dl.draw_text(
                        bx + FONT_WIDTH * 2,
                        row_y,
                        label,
                        if is_sel { DLG_TITLE_FG } else { DLG_BODY_FG },
                        None,
                    );
                    row_y += FONT_HEIGHT;
                }

                draw_side_rails(dl, row_y);
                dl.draw_text(
                    bx + FONT_WIDTH * 2,
                    row_y,
                    Self::pad_or_clip("Up/Down or 1-9: choose │ Enter: confirm", dlg.inner_cols),
                    DLG_HINT_FG,
                    None,
                );
                row_y += FONT_HEIGHT;
            }
        }

        // Bottom border: `╚══════╝`
        dl.draw_text(bx, row_y, format!("╚{hbar}╝"), DLG_BORDER_CYAN, None);
    }

    fn move_dialog_choice(&mut self, delta: isize, ctx: &mut Context<'_>) {
        if let Some(dlg) = &mut self.active_dialog
            && let ActiveDialogKind::Choice { options, selected } = &mut dlg.kind
            && !options.is_empty()
        {
            let len = options.len() as isize;
            let next = ((*selected as isize + delta).rem_euclid(len)) as usize;
            *selected = next;
            let preview = format!("\r  ▶ [{}] {}          ", next + 1, options[next]);
            ctx.emit_console(preview);
            self.gui_dirty = true;
        }
    }

    fn handle_dialog_rx_byte(&mut self, byte: u8, ctx: &mut Context<'_>) {
        // Parse ANSI arrow sequences (`ESC [ A` = Up, `ESC [ B` = Down)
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
                    match byte {
                        b'A' => self.move_dialog_choice(-1, ctx),
                        b'B' => self.move_dialog_choice(1, ctx),
                        _ => {}
                    }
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

        if byte == b'\n' && self.last_was_cr {
            self.last_was_cr = false;
            return;
        }
        self.last_was_cr = byte == b'\r';

        // Global shortcuts & Ctrl+C abort always work while a dialog is open
        match byte {
            0x14 => {
                self.send_wm_shortcut(WmAction::ToggleLayout, ctx);
                return;
            }
            0x0E => {
                self.send_wm_shortcut(WmAction::CycleFocus, ctx);
                return;
            }
            0x03 => {
                if let Some(dlg) = self.active_dialog.take() {
                    self.gui_dirty = true;
                    ctx.emit_console("\n");
                    let _ = ctx.send(
                        dlg.owner,
                        Message::ScriptInterrupt {
                            reason: String::from("Dialog cancelled by Ctrl+C"),
                        },
                    );
                }
                return;
            }
            _ => {}
        }

        let Some(mut dlg) = self.active_dialog.take() else {
            return;
        };

        match &mut dlg.kind {
            ActiveDialogKind::Msg => {
                if matches!(byte, b'\r' | b'\n' | b' ') {
                    self.gui_dirty = true;
                    self.feed_graphical_terminal(&format!("[{}] OK\n", dlg.title));
                    let _ = ctx.send(
                        dlg.owner,
                        Message::ScriptDialogReply {
                            response: ScriptDialogResponse::Ack,
                        },
                    );
                } else {
                    self.active_dialog = Some(dlg);
                }
            }

            ActiveDialogKind::Ask { input_buf } => match byte {
                b'\r' | b'\n' => {
                    let answer = core::mem::take(input_buf);
                    ctx.emit_console("\n");
                    self.feed_graphical_terminal(&format!("[{}] > {answer}\n", dlg.title));
                    self.gui_dirty = true;
                    let _ = ctx.send(
                        dlg.owner,
                        Message::ScriptDialogReply {
                            response: ScriptDialogResponse::Text(answer),
                        },
                    );
                }
                0x08 | 0x7F => {
                    if input_buf.pop().is_some() {
                        ctx.emit_console("\x08 \x08");
                        self.gui_dirty = true;
                    }
                    self.active_dialog = Some(dlg);
                }
                0x15 => {
                    input_buf.clear();
                    self.gui_dirty = true;
                    self.active_dialog = Some(dlg);
                }
                0x20..=0x7E if input_buf.len() < MAX_LINE_LEN => {
                    let ch = byte as char;
                    input_buf.push(ch);
                    let mut echo = [0u8; 4];
                    ctx.emit_console(ch.encode_utf8(&mut echo));
                    self.gui_dirty = true;
                    self.active_dialog = Some(dlg);
                }
                _ => {
                    self.active_dialog = Some(dlg);
                }
            },

            ActiveDialogKind::Choice { options, selected } => match byte {
                b'\r' | b'\n' | b' ' => {
                    let idx = (*selected).min(options.len().saturating_sub(1));
                    let chosen_label = options[idx].clone();
                    ctx.emit_console(format!("\n  -> [{}] {chosen_label}\n", idx + 1));
                    self.feed_graphical_terminal(&format!(
                        "[{}] -> [{}] {chosen_label}\n",
                        dlg.title,
                        idx + 1
                    ));
                    self.gui_dirty = true;
                    let _ = ctx.send(
                        dlg.owner,
                        Message::ScriptDialogReply {
                            response: ScriptDialogResponse::Selected(idx),
                        },
                    );
                }
                b'k' | b'K' => {
                    self.active_dialog = Some(dlg);
                    self.move_dialog_choice(-1, ctx);
                }
                b'j' | b'J' => {
                    self.active_dialog = Some(dlg);
                    self.move_dialog_choice(1, ctx);
                }
                b'1'..=b'9' => {
                    let digit_idx = (byte - b'1') as usize;
                    if digit_idx < options.len() {
                        *selected = digit_idx;
                        let preview =
                            format!("\r  ▶ [{}] {}          ", digit_idx + 1, options[digit_idx]);
                        ctx.emit_console(preview);
                        self.gui_dirty = true;
                    }
                    self.active_dialog = Some(dlg);
                }
                _ => {
                    self.active_dialog = Some(dlg);
                }
            },
        }
    }

    fn handle_script_input_rx_byte(&mut self, byte: u8, ctx: &mut Context<'_>) {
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

        if byte == b'\n' && self.last_was_cr {
            self.last_was_cr = false;
            return;
        }
        self.last_was_cr = byte == b'\r';

        match byte {
            b'\r' | b'\n' => {
                self.emit_both("\n", ctx);
                let entered = core::mem::take(&mut self.line_buf);
                self.script_awaiting_input = false;
                let target = self.fg_script.or(self.repl_actor);
                if let Some(script_id) = target {
                    if self.repl_actor == Some(script_id) {
                        self.repl_busy = true;
                    }
                    let _ = ctx.send(script_id, Message::ScriptInputLine { line: entered });
                }
            }
            0x08 | 0x7F => {
                if self.line_buf.pop().is_some() {
                    self.emit_both("\x08 \x08", ctx);
                }
            }
            0x03 => {
                self.line_buf.clear();
                self.script_awaiting_input = false;
                if let Some(script_id) = self.fg_script.or(self.repl_actor) {
                    let _ = ctx.send(
                        script_id,
                        Message::ScriptInterrupt {
                            reason: String::from("Interrupted by Ctrl+C"),
                        },
                    );
                }
            }
            0x14 => self.send_wm_shortcut(WmAction::ToggleLayout, ctx),
            0x0E => self.send_wm_shortcut(WmAction::CycleFocus, ctx),
            0x20..=0x7E if self.line_buf.len() < MAX_LINE_LEN => {
                let ch = byte as char;
                self.line_buf.push(ch);
                let mut echo = [0u8; 4];
                self.emit_both(ch.encode_utf8(&mut echo), ctx);
            }
            _ => {}
        }
    }

    fn handle_repl_rx_byte(&mut self, byte: u8, ctx: &mut Context<'_>) {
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

        if byte == b'\n' && self.last_was_cr {
            self.last_was_cr = false;
            return;
        }
        self.last_was_cr = byte == b'\r';

        match byte {
            b'\r' | b'\n' => {
                self.emit_both("\n", ctx);
                let line = core::mem::take(&mut self.line_buf);
                let trimmed = line.trim();
                let Some(repl_id) = self.repl_actor else {
                    return;
                };

                if self.repl_code_buf.is_empty() {
                    if trimmed.is_empty() {
                        self.emit_both(REPL_PROMPT, ctx);
                        return;
                    }
                    if matches!(trimmed, "exit" | "quit" | ":q") {
                        self.repl_actor = None;
                        self.repl_busy = false;
                        self.repl_code_buf.clear();
                        let _ = ctx.send(
                            repl_id,
                            Message::TerminateActor {
                                reply_to: None,
                                reason: String::from("REPL closed"),
                            },
                        );
                        self.emit_both(format!("[exited KlastScript REPL]\n{PROMPT}"), ctx);
                        return;
                    }
                }

                self.repl_code_buf.push_str(&line);
                match check_repl_completeness(&self.repl_code_buf) {
                    ReplLineStatus::Incomplete => {
                        self.repl_code_buf.push('\n');
                        self.emit_both(REPL_CONT_PROMPT, ctx);
                    }
                    ReplLineStatus::Error(err) => {
                        self.repl_code_buf.clear();
                        self.emit_both(format!("[KlastScript <repl>] {err}\n{REPL_PROMPT}"), ctx);
                    }
                    ReplLineStatus::Complete => {
                        let code = core::mem::take(&mut self.repl_code_buf);
                        self.repl_busy = true;
                        let _ = ctx.send(repl_id, Message::ScriptEvalLine { code });
                    }
                }
            }
            0x08 | 0x7F => {
                if self.line_buf.pop().is_some() {
                    self.emit_both("\x08 \x08", ctx);
                }
            }
            0x03 => {
                self.line_buf.clear();
                self.repl_code_buf.clear();
                self.emit_both(format!("^C\n{REPL_PROMPT}"), ctx);
            }
            0x15 => {
                let mut erase = String::with_capacity(self.line_buf.len() * 3);
                for _ in 0..self.line_buf.len() {
                    erase.push_str("\x08 \x08");
                }
                self.line_buf.clear();
                if !erase.is_empty() {
                    self.emit_both(erase, ctx);
                }
            }
            0x14 => self.send_wm_shortcut(WmAction::ToggleLayout, ctx),
            0x0E => self.send_wm_shortcut(WmAction::CycleFocus, ctx),
            0x20..=0x7E if self.line_buf.len() < MAX_LINE_LEN => {
                let ch = byte as char;
                self.line_buf.push(ch);
                let mut echo = [0u8; 4];
                self.emit_both(ch.encode_utf8(&mut echo), ctx);
            }
            _ => {}
        }
    }

    /// Resolves `raw_path` relative to `self.cwd`, normalizing `.` and `..` segments.
    fn resolve_cwd_path(&self, raw_path: &str) -> String {
        let trimmed = raw_path.trim().trim_matches('"').trim_matches('\'');
        let mut stack: Vec<&str> = Vec::new();
        if !trimmed.starts_with('/') {
            for seg in self.cwd.split('/').filter(|s| !s.is_empty()) {
                stack.push(seg);
            }
        }
        for seg in trimmed.split('/') {
            match seg {
                "" | "." => {}
                ".." => {
                    let _ = stack.pop();
                }
                part => stack.push(part),
            }
        }
        if stack.is_empty() {
            String::from("/")
        } else {
            let mut out = String::with_capacity(trimmed.len() + self.cwd.len() + 2);
            for part in stack {
                out.push('/');
                out.push_str(part);
            }
            out
        }
    }

    /// Splits the next argument token (supporting `"quoted strings"` or `'single quotes'`)
    /// from `input`, returning `(token, remaining_trimmed)`.
    fn split_first_arg(input: &str) -> Option<(String, &str)> {
        let s = input.trim_start();
        if s.is_empty() {
            return None;
        }
        let first = s.as_bytes()[0];
        if first == b'"' || first == b'\'' {
            let quote = first as char;
            let rest_after_open = &s[1..];
            if let Some(end_idx) = rest_after_open.find(quote) {
                let token = String::from(&rest_after_open[..end_idx]);
                let rem = rest_after_open[end_idx + 1..].trim_start();
                return Some((token, rem));
            }
            return Some((String::from(rest_after_open), ""));
        }
        match s.split_once(char::is_whitespace) {
            Some((tok, rem)) => Some((String::from(tok), rem.trim_start())),
            None => Some((String::from(s), "")),
        }
    }

    /// Unescapes `\n`, `\r`, `\t`, and `\\` in CLI text payloads and appends a trailing `\n`.
    fn decode_text_payload(raw: &str) -> Vec<u8> {
        let stripped = if (raw.starts_with('"') && raw.ends_with('"') && raw.len() >= 2)
            || (raw.starts_with('\'') && raw.ends_with('\'') && raw.len() >= 2)
        {
            &raw[1..raw.len() - 1]
        } else {
            raw
        };

        let mut out = String::with_capacity(stripped.len() + 1);
        let mut chars = stripped.chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                match chars.next() {
                    Some('n') => out.push('\n'),
                    Some('r') => out.push('\r'),
                    Some('t') => out.push('\t'),
                    Some('\\') => out.push('\\'),
                    Some('"') => out.push('"'),
                    Some(other) => {
                        out.push('\\');
                        out.push(other);
                    }
                    None => out.push('\\'),
                }
            } else {
                out.push(c);
            }
        }
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.into_bytes()
    }

    fn dispatch_storage(&mut self, cmd: StorageCmd, ctx: &mut Context<'_>) {
        let Some(storage_id) = ctx.lookup_actor(STORAGE_ACTOR_NAME) else {
            self.pending_cd = None;
            self.emit_both(
                format!("error: '{STORAGE_ACTOR_NAME}' actor not found\n{PROMPT}"),
                ctx,
            );
            return;
        };
        match ctx.send(
            storage_id,
            Message::StorageRequest {
                reply_to: ctx.self_id(),
                cmd,
            },
        ) {
            Ok(()) => {
                self.awaiting_reply = true;
            }
            Err(err) => {
                self.pending_cd = None;
                self.emit_both(
                    format!("error: storage request failed: {err}\n{PROMPT}"),
                    ctx,
                );
            }
        }
    }

    fn render_dir_listing(
        &self,
        path: &str,
        entries: &[StorageEntry],
        capacity_bytes: u64,
    ) -> String {
        let mut sorted: Vec<&StorageEntry> = entries.iter().collect();
        sorted.sort_by(|a, b| {
            b.is_dir
                .cmp(&a.is_dir)
                .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
        });

        let mut out = String::with_capacity(sorted.len() * 72 + 256);
        let cap_mib = capacity_bytes / (1024 * 1024);
        let _ = writeln!(
            out,
            "Directory {path}  (FAT32 SD/EMMC volume: {cap_mib} MiB):"
        );
        let _ = writeln!(
            out,
            "ATTR          SIZE (B)  MODIFIED          NAME"
        );
        let _ = writeln!(
            out,
            "------------------------------------------------------------"
        );

        let mut dir_count = 0usize;
        let mut file_count = 0usize;
        let mut total_bytes = 0u64;

        if sorted.is_empty() {
            let _ = writeln!(out, "(empty directory)");
        } else {
            for entry in sorted {
                let attr = if entry.is_dir {
                    dir_count += 1;
                    "drwxr-xr-x"
                } else if entry.read_only {
                    file_count += 1;
                    total_bytes += entry.size_bytes as u64;
                    "-r--r--r--"
                } else {
                    file_count += 1;
                    total_bytes += entry.size_bytes as u64;
                    "-rw-r--r--"
                };
                let display_name = if entry.is_dir {
                    format!("{}/", entry.name)
                } else {
                    entry.name.clone()
                };
                let _ = writeln!(
                    out,
                    "{attr}  {:>10}  {:<16}  {display_name}",
                    entry.size_bytes, entry.modified
                );
            }
        }
        let _ = writeln!(
            out,
            "------------------------------------------------------------"
        );
        let _ = writeln!(
            out,
            "{} entries ({} dirs, {} files, {} B total)",
            dir_count + file_count,
            dir_count,
            file_count,
            total_bytes
        );
        let _ = write!(out, "{PROMPT}");
        out
    }

    fn format_binary_hex_preview(data: &[u8]) -> String {
        Self::format_hex_dump(data, 512, true)
    }

    fn format_hex_dump(data: &[u8], max_bytes: usize, is_binary_fallback: bool) -> String {
        let preview_len = data.len().min(max_bytes);
        let mut out = String::with_capacity(preview_len * 4 + 128);
        if is_binary_fallback {
            let _ = writeln!(
                out,
                "[binary file: {} bytes; showing {} B hex dump]",
                data.len(),
                preview_len
            );
        } else {
            let _ = writeln!(
                out,
                "[hexdump: {} total bytes; showing {} B]",
                data.len(),
                preview_len
            );
        }
        for (row_idx, chunk) in data[..preview_len].chunks(16).enumerate() {
            let _ = write!(out, "{:04x}: ", row_idx * 16);
            for i in 0..16 {
                if i < chunk.len() {
                    let _ = write!(out, "{:02x} ", chunk[i]);
                } else {
                    out.push_str("   ");
                }
            }
            out.push(' ');
            for &b in chunk {
                out.push(if (0x20..=0x7E).contains(&b) {
                    b as char
                } else {
                    '.'
                });
            }
            out.push('\n');
        }
        out
    }

    fn handle_file_data(&mut self, data: &[u8], ctx: &mut Context<'_>) {
        if let Some(max_bytes) = self.pending_hexdump_bytes.take() {
            let mut out = Self::format_hex_dump(data, max_bytes, false);
            out.push_str(PROMPT);
            self.emit_both(out, ctx);
            return;
        }
        if self.pending_games_list {
            self.pending_games_list = false;
            let table = HighScoreTable::parse_bytes(data);
            let out = Self::render_games_catalog(&table);
            self.emit_both(out, ctx);
            return;
        }
        if let Some((script_path, background)) = self.pending_run_script.take() {
            let Ok(source) = core::str::from_utf8(data) else {
                self.emit_both(
                    format!("error: '{script_path}' is not valid UTF-8 KlastScript source\n{PROMPT}"),
                    ctx,
                );
                return;
            };
            match parse_program(source) {
                Ok(program) => {
                    let owner = Some(ctx.self_id());
                    let actor = ScriptActor::new_file(script_path, program, owner, background);
                    if background {
                        self.awaiting_reply = true;
                    } else {
                        self.fg_script_spawning = true;
                    }
                    ctx.spawn_actor(Box::new(actor), true);
                }
                Err(err) => {
                    self.emit_both(
                        format!("[KlastScript {script_path}] {err}\n{PROMPT}"),
                        ctx,
                    );
                }
            }
            return;
        }

        let mode = self.pending_cat_mode;
        self.pending_cat_mode = CatMode::Normal;

        if data.is_empty() {
            self.emit_prompt(ctx);
            return;
        }

        let rendered = match core::str::from_utf8(data) {
            Ok(text) => {
                let mut s = String::with_capacity(text.len() + 2);
                for ch in text.chars() {
                    if ch != '\r' {
                        s.push(ch);
                    }
                }
                s
            }
            Err(_) => Self::format_binary_hex_preview(data),
        };

        if mode == CatMode::Page {
            let lines: Vec<String> = rendered.lines().map(String::from).collect();
            if lines.len() > PAGER_PAGE_LINES {
                self.pager_total_lines = lines.len();
                self.pager_shown_lines = 0;
                self.pager_queue = lines.into_iter().collect();
                self.emit_pager_chunk(PAGER_PAGE_LINES, ctx);
                return;
            }
        }

        let mut out = rendered;
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(PROMPT);
        self.emit_both(out, ctx);
    }

    fn parse_window_id(arg: &str) -> Option<WindowId> {
        let trimmed = arg.trim().trim_start_matches('#');
        trimmed.parse::<u32>().ok().map(WindowId)
    }

    fn dispatch_wm_command(&mut self, action: WmAction, ctx: &mut Context<'_>) {
        let Some(comp_id) = ctx.lookup_actor(COMPOSITOR_ACTOR_NAME) else {
            self.emit_both(
                format!("error: '{COMPOSITOR_ACTOR_NAME}' actor not found\n{PROMPT}"),
                ctx,
            );
            return;
        };
        match ctx.send(
            comp_id,
            Message::WmCommand {
                reply_to: Some(ctx.self_id()),
                action,
            },
        ) {
            Ok(()) => {
                self.awaiting_reply = true;
            }
            Err(err) => {
                self.emit_both(format!("error: wm command failed: {err}\n{PROMPT}"), ctx);
            }
        }
    }

    fn execute_wm_subcommand(&mut self, args: &str, ctx: &mut Context<'_>) {
        if args.is_empty() || args == "list" || args == "status" {
            self.dispatch_wm_command(WmAction::ListWindows, ctx);
            return;
        }
        if args == "splash" {
            self.dispatch_wm_command(WmAction::ShowBootSplash, ctx);
            return;
        }
        if args == "welcome" || args == "guide" {
            self.dispatch_wm_command(WmAction::ShowWelcomeGuide, ctx);
            return;
        }
        if args == "term" || args == "terminal" {
            self.dispatch_wm_command(WmAction::SpawnTerminal, ctx);
            return;
        }
        if args == "zoom" {
            self.dispatch_wm_command(WmAction::ZoomMaster, ctx);
            return;
        }
        if args == "shutdown" || args == "poweroff" {
            self.execute_shutdown_command(ctx);
            return;
        }

        let (sub, rest) = match args.split_once(char::is_whitespace) {
            Some((s, r)) => (s, r.trim()),
            None => (args, ""),
        };

        match sub {
            "layout" => match rest {
                "tiling" | "tile" => {
                    self.dispatch_wm_command(WmAction::SetLayout(WmLayoutMode::Tiling), ctx);
                }
                "monocle" | "full" => {
                    self.dispatch_wm_command(WmAction::SetLayout(WmLayoutMode::Monocle), ctx);
                }
                "toggle" => {
                    self.dispatch_wm_command(WmAction::ToggleLayout, ctx);
                }
                _ => {
                    self.emit_both(
                        format!("usage: wm layout <tiling|monocle|toggle>\n{PROMPT}"),
                        ctx,
                    );
                }
            },

            "focus" => {
                if rest == "next" {
                    self.dispatch_wm_command(WmAction::CycleFocus, ctx);
                } else if rest == "prev" {
                    self.dispatch_wm_command(WmAction::FocusPrev, ctx);
                } else if let Some(wid) = Self::parse_window_id(rest) {
                    self.dispatch_wm_command(WmAction::FocusWindow(wid), ctx);
                } else {
                    self.emit_both(format!("usage: wm focus <id|next|prev>\n{PROMPT}"), ctx);
                }
            }

            "mfact" => match rest {
                "+" | "inc" => self.dispatch_wm_command(WmAction::IncMasterWidth, ctx),
                "-" | "dec" => self.dispatch_wm_command(WmAction::DecMasterWidth, ctx),
                _ => {
                    self.emit_both(format!("usage: wm mfact <+|->\n{PROMPT}"), ctx);
                }
            },

            "tag" => {
                if let Ok(tag) = rest.parse::<u8>()
                    && (1..=9).contains(&tag)
                {
                    self.dispatch_wm_command(WmAction::SwitchTag(tag), ctx);
                } else {
                    self.emit_both(format!("usage: wm tag <1..9>\n{PROMPT}"), ctx);
                }
            }

            "close" => {
                if let Some(wid) = Self::parse_window_id(rest) {
                    self.dispatch_wm_command(WmAction::CloseWindow(wid), ctx);
                } else {
                    self.emit_both(format!("usage: wm close <id>\n{PROMPT}"), ctx);
                }
            }

            _ => {
                self.emit_both(
                    format!(
                        "usage: wm <list | layout tiling|monocle | focus <id|next|prev> | zoom | mfact +|- | tag 1..9 | close <id>>\n{PROMPT}"
                    ),
                    ctx,
                );
            }
        }
    }

    fn execute_command(&mut self, line: &str, ctx: &mut Context<'_>) {
        if line.is_empty() {
            self.emit_prompt(ctx);
            return;
        }

        let (cmd, rest) = match line.split_once(char::is_whitespace) {
            Some((c, r)) => (c, r.trim()),
            None => (line, ""),
        };

        match cmd {
            "help" | "?" => {
                let mut out = String::with_capacity(2100);
                let _ = writeln!(out, "KlastOS UNIX-inspired CLI Toolset (pure actor IPC):");
                let _ = writeln!(out, "  KlastScript & Hardware GPIO (ScriptActor & GpioActor):");
                let _ = writeln!(
                    out,
                    "    run [--bg] <file.ks>   Execute KlastScript (.ks) in an isolated actor (Ctrl+C stops)"
                );
                let _ = writeln!(
                    out,
                    "    repl                   Launch interactive KlastScript REPL ('exit' to leave)"
                );
                let _ = writeln!(
                    out,
                    "    gpio [status|mode|...] Inspect or drive user-safe 40-pin header GPIOs"
                );
                let _ = writeln!(
                    out,
                    "    kill <actor_id>        Terminate a running user/script actor cleanly"
                );
                let _ = writeln!(out, "  Graphical Apps & Classic Arcade (KlastWM Windows):");
                let _ = writeln!(
                    out,
                    "    edit <file>            Open modal text editor with Plan 9 Acme tag bar"
                );
                let _ = writeln!(
                    out,
                    "    klast [url|file]       Open KlastBrowserActor (HTML/MD, TLS 1.3, link jump)"
                );
                let _ = writeln!(
                    out,
                    "    games                  List built-in arcade games & persistent /highscores.txt"
                );
                let _ = writeln!(
                    out,
                    "    snake | tetris         Launch Nokia-style Snake or 10x20 Falling-Blocks Tetris"
                );
                let _ = writeln!(
                    out,
                    "    pong  | batty          Launch 1P/2P Paddle Tennis or Arkanoid Brick-Breaker"
                );
                let _ = writeln!(out, "  Storage & FAT32 (StorageActor):");
                let _ = writeln!(
                    out,
                    "    ls [path]              List files & directories with sizes and timestamps"
                );
                let _ = writeln!(
                    out,
                    "    cat [--page|--raw] <f> Read & print file contents (--page for interactive pager)"
                );
                let _ = writeln!(
                    out,
                    "    hexdump <file> [bytes] Inspect raw binary bytes in hex + ASCII (default 64 B)"
                );
                let _ = writeln!(
                    out,
                    "    write <file> <text>    Create or overwrite <file> on the FAT32 SD card"
                );
                let _ = writeln!(
                    out,
                    "    append <file> <text>   Append <text> to <file> on the FAT32 SD card"
                );
                let _ = writeln!(
                    out,
                    "    cp <src> <dst>         Copy file via StorageActor"
                );
                let _ = writeln!(
                    out,
                    "    mv <src> <dst>         Move or rename file via StorageActor"
                );
                let _ = writeln!(
                    out,
                    "    rm <file> / mkdir <d>  Delete file or create directory"
                );
                let _ = writeln!(
                    out,
                    "    pwd / cd [dir]         Print or change working directory"
                );
                let _ = writeln!(
                    out,
                    "    fw [status|reload]     Inspect or reload chunked CYW43 /firmware/ blobs"
                );
                let _ = writeln!(out, "  Bare-Metal AI & Nano-Transformer (AiActor):");
                let _ = writeln!(
                    out,
                    "    ai story \"<prompt>\"    Stream Mochi Storyteller Nano-Transformer (/models/mochi_stories.klastai)"
                );
                let _ = writeln!(
                    out,
                    "    ai code \"<prompt>\"     Stream KlastScript Helper Nano-Transformer (or Ctrl+Space in edit!)"
                );
                let _ = writeln!(
                    out,
                    "    ai bigram <prompt>     Stream Cycle-1 Markov predictions cooperatively (Ctrl+C stops)"
                );
                let _ = writeln!(
                    out,
                    "    ai info <file.klastai> Inspect .klastai (KAI1) model header, tensors & INT8 size"
                );
                let _ = writeln!(
                    out,
                    "    ai bench [model]       Benchmark Scalar Rust vs. RISC-V RVV 1.0 (cycles & tok/s)"
                );
                let _ = writeln!(out, "  Actors, Memory & Live Dashboard (TelemetryActor):");
                let _ = writeln!(
                    out,
                    "    klastfetch             Render 96x96 Mochi badge & system telemetry summary"
                );
                let _ = writeln!(
                    out,
                    "    ps / actors            Show actor IDs, states, queue depths, msgs & heap"
                );
                let _ = writeln!(
                    out,
                    "    top                    Live-updating TUI dashboard (press 'q' to exit)"
                );
                let _ = writeln!(
                    out,
                    "    mem / uptime           Kernel heap allocator stats & monotonic clock"
                );
                let _ = writeln!(out, "  Network & TLS 1.3 (NetActor):");
                let _ = writeln!(
                    out,
                    "    net status / net ntp   IPv4/DNS/RNG/packet stats or SNTPv4 clock sync"
                );
                let _ = writeln!(
                    out,
                    "    settime [epoch]        Query or set Unix epoch for X.509 validation"
                );
                let _ = writeln!(
                    out,
                    "    ping [ip|host]         ICMPv4 echo via smoltcp (or IPC ping if no arg)"
                );
                let _ = writeln!(
                    out,
                    "    fetch <url>            HTTP/1.1 GET over plain TCP or TLS 1.3"
                );
                let _ = writeln!(out, "  Window Manager & System Lifecycle (CompositorActor):");
                let _ = writeln!(
                    out,
                    "    welcome / guide        Re-open the Quick-Start Cheat-Sheet Guide window"
                );
                let _ = writeln!(
                    out,
                    "    shutdown / poweroff    Flush FAT32 SD card & park CPU for safe power-off"
                );
                let _ = writeln!(
                    out,
                    "    wm <list|layout|focus|close> / spawn demo / echo / clear"
                );
                let _ = write!(out, "{PROMPT}");
                self.emit_both(out, ctx);
            }

            "welcome" | "guide" => {
                let mut card = format_welcome_guide_card();
                if let Some(comp_id) = ctx.lookup_actor(COMPOSITOR_ACTOR_NAME) {
                    let _ = ctx.send(
                        comp_id,
                        Message::WmCommand {
                            reply_to: None,
                            action: WmAction::ShowWelcomeGuide,
                        },
                    );
                }
                card.push_str(PROMPT);
                self.emit_both(card, ctx);
            }

            "shutdown" | "poweroff" | "halt" => {
                self.execute_shutdown_command(ctx);
            }

            "pwd" => {
                self.emit_both(format!("{}\n{PROMPT}", self.cwd), ctx);
            }

            "cd" => {
                if rest.is_empty() || rest == "/" || rest == "~" {
                    self.cwd = String::from("/");
                    self.gui_dirty = true;
                    self.emit_both(format!("/\n{PROMPT}"), ctx);
                } else {
                    let target = self.resolve_cwd_path(rest);
                    self.pending_cd = Some(target.clone());
                    self.dispatch_storage(StorageCmd::ListDir { path: target }, ctx);
                }
            }

            "ls" => {
                let mut arg = rest;
                while let Some((tok, rem)) = Self::split_first_arg(arg) {
                    if tok.starts_with('-') {
                        arg = rem;
                    } else {
                        break;
                    }
                }
                let path = if arg.is_empty() {
                    self.cwd.clone()
                } else {
                    self.resolve_cwd_path(arg)
                };
                self.dispatch_storage(StorageCmd::ListDir { path }, ctx);
            }

            "cat" => {
                let mut mode = CatMode::Normal;
                let mut arg = rest;
                while let Some((tok, rem)) = Self::split_first_arg(arg) {
                    match tok.as_str() {
                        "--page" | "-p" => {
                            mode = CatMode::Page;
                            arg = rem;
                        }
                        "--raw" | "-r" => {
                            mode = CatMode::Raw;
                            arg = rem;
                        }
                        _ => break,
                    }
                }
                let Some((file_tok, _)) = Self::split_first_arg(arg) else {
                    self.emit_both(
                        format!("usage: cat [--page|--raw] <file>\n{PROMPT}"),
                        ctx,
                    );
                    return;
                };
                let path = self.resolve_cwd_path(&file_tok);
                self.pending_cat_mode = mode;
                self.dispatch_storage(StorageCmd::ReadFile { path }, ctx);
            }

            "hexdump" => {
                let Some((file_tok, rem)) = Self::split_first_arg(rest) else {
                    self.emit_both(
                        format!("usage: hexdump <file> [max_bytes]\n{PROMPT}"),
                        ctx,
                    );
                    return;
                };
                let max_bytes = match Self::split_first_arg(rem) {
                    None => 64usize,
                    Some((len_tok, _)) => match len_tok.parse::<usize>() {
                        Ok(n) if n > 0 => n.clamp(16, 4096),
                        _ => {
                            self.emit_both(
                                format!("usage: hexdump <file> [max_bytes]\n{PROMPT}"),
                                ctx,
                            );
                            return;
                        }
                    },
                };
                let path = self.resolve_cwd_path(&file_tok);
                self.pending_hexdump_bytes = Some(max_bytes);
                self.dispatch_storage(StorageCmd::ReadFile { path }, ctx);
            }

            "ai" => self.execute_ai_subcommand(rest, ctx),

            "write" | "append" => {
                let append = cmd == "append";
                let Some((file_tok, text_rest)) = Self::split_first_arg(rest) else {
                    self.emit_both(format!("usage: {cmd} <file> <text>\n{PROMPT}"), ctx);
                    return;
                };
                if text_rest.is_empty() {
                    self.emit_both(format!("usage: {cmd} <file> <text>\n{PROMPT}"), ctx);
                    return;
                }
                let path = self.resolve_cwd_path(&file_tok);
                let data = Self::decode_text_payload(text_rest);
                self.dispatch_storage(
                    StorageCmd::WriteFile {
                        path,
                        data,
                        append,
                    },
                    ctx,
                );
            }

            "cp" => {
                let Some((src_tok, rem)) = Self::split_first_arg(rest) else {
                    self.emit_both(format!("usage: cp <src> <dst>\n{PROMPT}"), ctx);
                    return;
                };
                let Some((dst_tok, _)) = Self::split_first_arg(rem) else {
                    self.emit_both(format!("usage: cp <src> <dst>\n{PROMPT}"), ctx);
                    return;
                };
                let src = self.resolve_cwd_path(&src_tok);
                let dst = self.resolve_cwd_path(&dst_tok);
                self.dispatch_storage(StorageCmd::Copy { src, dst }, ctx);
            }

            "mv" => {
                let Some((src_tok, rem)) = Self::split_first_arg(rest) else {
                    self.emit_both(format!("usage: mv <src> <dst>\n{PROMPT}"), ctx);
                    return;
                };
                let Some((dst_tok, _)) = Self::split_first_arg(rem) else {
                    self.emit_both(format!("usage: mv <src> <dst>\n{PROMPT}"), ctx);
                    return;
                };
                let src = self.resolve_cwd_path(&src_tok);
                let dst = self.resolve_cwd_path(&dst_tok);
                self.dispatch_storage(StorageCmd::Move { src, dst }, ctx);
            }

            "rm" => {
                let mut arg = rest;
                while let Some((tok, rem)) = Self::split_first_arg(arg) {
                    if tok == "-f" {
                        arg = rem;
                    } else {
                        break;
                    }
                }
                let Some((file_tok, _)) = Self::split_first_arg(arg) else {
                    self.emit_both(format!("usage: rm <file>\n{PROMPT}"), ctx);
                    return;
                };
                let path = self.resolve_cwd_path(&file_tok);
                self.dispatch_storage(StorageCmd::Delete { path }, ctx);
            }

            "mkdir" => {
                let mut arg = rest;
                while let Some((tok, rem)) = Self::split_first_arg(arg) {
                    if tok == "-p" {
                        arg = rem;
                    } else {
                        break;
                    }
                }
                let Some((dir_tok, _)) = Self::split_first_arg(arg) else {
                    self.emit_both(format!("usage: mkdir <dir>\n{PROMPT}"), ctx);
                    return;
                };
                let path = self.resolve_cwd_path(&dir_tok);
                self.dispatch_storage(StorageCmd::MakeDir { path }, ctx);
            }

            "edit" => {
                let Some((file_tok, _)) = Self::split_first_arg(rest) else {
                    self.emit_both(format!("usage: edit <filename>\n{PROMPT}"), ctx);
                    return;
                };
                let path = self.resolve_cwd_path(&file_tok);
                ctx.spawn_actor(Box::new(KlastEditActor::new(path.clone())), true);
                self.feed_graphical_terminal(&format!(
                    "opened KlastEdit window for '{path}' (i: insert, Ctrl+Space: AI code, Tab: Acme tag, :wq: save&quit)\n{PROMPT}"
                ));
                ctx.emit_console(format!(
                    "opened KlastEdit window for '{path}' (i: insert, Ctrl+Space: AI code, Tab: Acme tag, :wq: save&quit)\n"
                ));
            }

            "klast" | "browser" => {
                let target = match Self::split_first_arg(rest) {
                    None => String::from(DEFAULT_START_TARGET),
                    Some((arg_tok, _)) => {
                        if arg_tok.starts_with("http://") || arg_tok.starts_with("https://") {
                            rewrite_url(&arg_tok)
                        } else {
                            self.resolve_cwd_path(&arg_tok)
                        }
                    }
                };
                ctx.spawn_actor(Box::new(KlastBrowserActor::new(target.clone())), true);
                self.feed_graphical_terminal(&format!(
                    "opened KlastBrowser window for '{target}' (j/k: scroll, g <n>: link, b: back, s: save, q: quit)\n{PROMPT}"
                ));
                ctx.emit_console(format!(
                    "opened KlastBrowser window for '{target}' (j/k: scroll, g <n>: link, b: back, s: save, q: quit)\n"
                ));
            }

            "klastfetch" | "neofetch" => {
                self.pending_klastfetch = true;
                self.query_telemetry(TelemetryQuery::All, ctx);
            }

            "splash" => {
                self.dispatch_wm_command(WmAction::ShowBootSplash, ctx);
            }

            "fw" | "firmware" => self.execute_fw_subcommand(rest, ctx),

            "run" => self.execute_run_script(rest, ctx),

            "repl" => self.execute_repl(ctx),

            "gpio" => self.execute_gpio_subcommand(rest, ctx),

            "kill" => self.execute_kill_actor(rest, ctx),

            "top" => {
                self.top_active = true;
                self.top_tick_counter = 0;
                self.top_uart_div = 0;
                self.gui_dirty = true;
                self.poll_top_sources(ctx);
            }

            "net" => self.execute_net_subcommand(rest, ctx),

            "settime" => self.execute_settime(rest, ctx),

            "fetch" => self.execute_fetch(rest, ctx),

            "wm" => self.execute_wm_subcommand(rest, ctx),

            "games" | "arcade" => self.execute_games_catalog(ctx),

            "snake" => self.launch_arcade_game(ArcadeGameKind::Snake, ctx),
            "tetris" => self.launch_arcade_game(ArcadeGameKind::Tetris, ctx),
            "pong" => self.launch_arcade_game(ArcadeGameKind::Pong, ctx),
            "batty" | "breakout" => self.launch_arcade_game(ArcadeGameKind::Batty, ctx),

            "spawn" => {
                match rest {
                    "demo" => {
                        self.demo_seq += 1;
                        let inst = self.demo_seq;
                        ctx.spawn_actor(Box::new(DemoMonitorActor::new(inst)), true);
                        self.emit_both(
                            format!(
                                "spawned DemoMonitorActor #{inst} (tiling window requested)\n{PROMPT}"
                            ),
                            ctx,
                        );
                    }
                    "snake" => self.launch_arcade_game(ArcadeGameKind::Snake, ctx),
                    "tetris" => self.launch_arcade_game(ArcadeGameKind::Tetris, ctx),
                    "pong" => self.launch_arcade_game(ArcadeGameKind::Pong, ctx),
                    "batty" => self.launch_arcade_game(ArcadeGameKind::Batty, ctx),
                    _ => {
                        self.emit_both(
                            format!("usage: spawn <demo|snake|tetris|pong|batty>\n{PROMPT}"),
                            ctx,
                        );
                    }
                }
            }

            "echo" => {
                self.emit_both(format!("{rest}\n{PROMPT}"), ctx);
            }

            "clear" => {
                self.emit_both(format!("\x1b[2J\x1b[H{PROMPT}"), ctx);
            }

            "ping" => {
                if !rest.is_empty() && rest != "telemetry" {
                    let Some(net_id) = ctx.lookup_actor(NET_ACTOR_NAME) else {
                        self.emit_both(
                            format!("error: '{NET_ACTOR_NAME}' actor not found\n{PROMPT}"),
                            ctx,
                        );
                        return;
                    };
                    self.icmp_seq = self.icmp_seq.wrapping_add(1);
                    match ctx.send(
                        net_id,
                        Message::NetIcmpPing {
                            reply_to: ctx.self_id(),
                            target: String::from(rest),
                            seq: self.icmp_seq,
                        },
                    ) {
                        Ok(()) => {
                            self.awaiting_reply = true;
                        }
                        Err(err) => {
                            self.emit_both(
                                format!("error: ICMP ping dispatch failed: {err}\n{PROMPT}"),
                                ctx,
                            );
                        }
                    }
                    return;
                }

                let Some(telemetry_id) = ctx.lookup_actor(TELEMETRY_ACTOR_NAME) else {
                    self.emit_both(
                        format!("error: '{TELEMETRY_ACTOR_NAME}' actor not found\n{PROMPT}"),
                        ctx,
                    );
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
                        self.emit_both(format!("error: ping send failed: {err}\n{PROMPT}"), ctx);
                    }
                }
            }

            "ps" | "actors" => self.query_telemetry(TelemetryQuery::Actors, ctx),
            "mem" => self.query_telemetry(TelemetryQuery::Memory, ctx),
            "uptime" => self.query_telemetry(TelemetryQuery::Uptime, ctx),

            unknown => {
                self.emit_both(
                    format!(
                        "unknown command: '{unknown}' (type 'help' for available commands)\n{PROMPT}"
                    ),
                    ctx,
                );
            }
        }
    }

    fn execute_shutdown_command(&mut self, ctx: &mut Context<'_>) {
        self.emit_both(
            "[shutdown] Stopping active actors and syncing FAT32 microSD card...\n",
            ctx,
        );
        if let Some(comp_id) = ctx.lookup_actor(COMPOSITOR_ACTOR_NAME) {
            let _ = ctx.send(
                comp_id,
                Message::WmCommand {
                    reply_to: None,
                    action: WmAction::InitiateShutdown,
                },
            );
            self.awaiting_reply = true;
            return;
        }

        // Headless fallback when running without `CompositorActor`: broadcast `PrepareShutdown`,
        // flush `StorageActor` directly, and park the scheduler once synced.
        let self_id = ctx.self_id();
        let targets: Vec<ActorId> = ctx
            .directory_entries()
            .iter()
            .filter(|entry| {
                entry.id != self_id
                    && entry.name != STORAGE_ACTOR_NAME
                    && entry.name != TELEMETRY_ACTOR_NAME
                    && entry.name != NET_ACTOR_NAME
                    && entry.name != WIFI_FIRMWARE_ACTOR_NAME
            })
            .map(|entry| entry.id)
            .collect();
        for target in targets {
            let _ = ctx.send(target, Message::SystemControl(SystemCmd::PrepareShutdown));
        }

        if let Some(storage_id) = ctx.lookup_actor(STORAGE_ACTOR_NAME) {
            self.pending_direct_shutdown = true;
            self.awaiting_reply = true;
            let _ = ctx.send(
                storage_id,
                Message::StorageRequest {
                    reply_to: self_id,
                    cmd: StorageCmd::FlushAndSync,
                },
            );
        } else {
            self.emit_both(format!("[shutdown] {SAFE_POWEROFF_MESSAGE}\n"), ctx);
            ctx.request_system_halt();
        }
    }

    fn execute_net_subcommand(&mut self, args: &str, ctx: &mut Context<'_>) {
        let Some(net_id) = ctx.lookup_actor(NET_ACTOR_NAME) else {
            self.emit_both(
                format!("error: '{NET_ACTOR_NAME}' actor not found\n{PROMPT}"),
                ctx,
            );
            return;
        };
        match args {
            "" | "status" => match ctx.send(
                net_id,
                Message::NetQueryStatus {
                    reply_to: ctx.self_id(),
                },
            ) {
                Ok(()) => self.awaiting_reply = true,
                Err(e) => self.emit_both(format!("error: net status failed: {e}\n{PROMPT}"), ctx),
            },
            "ntp" => match ctx.send(
                net_id,
                Message::NetSyncNtp {
                    reply_to: ctx.self_id(),
                },
            ) {
                Ok(()) => self.awaiting_reply = true,
                Err(e) => self.emit_both(format!("error: net ntp failed: {e}\n{PROMPT}"), ctx),
            },
            _ => {
                self.emit_both(format!("usage: net <status|ntp>\n{PROMPT}"), ctx);
            }
        }
    }

    fn execute_settime(&mut self, args: &str, ctx: &mut Context<'_>) {
        let Some(net_id) = ctx.lookup_actor(NET_ACTOR_NAME) else {
            self.emit_both(
                format!("error: '{NET_ACTOR_NAME}' actor not found\n{PROMPT}"),
                ctx,
            );
            return;
        };
        let epoch_opt = if args.is_empty() {
            None
        } else {
            match args.parse::<u64>() {
                Ok(ts) => Some(ts),
                Err(_) => {
                    self.emit_both(
                        format!("usage: settime [unix_epoch_seconds]\n{PROMPT}"),
                        ctx,
                    );
                    return;
                }
            }
        };
        match ctx.send(
            net_id,
            Message::NetSetEpoch {
                reply_to: ctx.self_id(),
                epoch_secs: epoch_opt,
            },
        ) {
            Ok(()) => self.awaiting_reply = true,
            Err(e) => self.emit_both(format!("error: settime failed: {e}\n{PROMPT}"), ctx),
        }
    }

    fn execute_fetch(&mut self, url_arg: &str, ctx: &mut Context<'_>) {
        if url_arg.is_empty() {
            self.emit_both(
                format!("usage: fetch <http://... | https://...>\n{PROMPT}"),
                ctx,
            );
            return;
        }
        match self.http_client.get_async(url_arg, ctx) {
            Ok(_req_id) => {
                self.awaiting_reply = true;
            }
            Err(err) => {
                self.emit_both(format!("error: fetch failed: {err}\n{PROMPT}"), ctx);
            }
        }
    }

    fn render_net_status(&self, st: &NetStatusReport) -> String {
        let mut out = String::with_capacity(512);
        let _ = writeln!(out, "Network Stack Status (NetActor / smoltcp + embedded-tls):");
        let _ = writeln!(
            out,
            "  Link / Transport : {}  ({})",
            if st.link_up { "UP" } else { "DOWN" },
            st.transport
        );
        let _ = writeln!(
            out,
            "  MAC Address      : {:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}",
            st.mac[0], st.mac[1], st.mac[2], st.mac[3], st.mac[4], st.mac[5]
        );
        if let Some((ip, prefix)) = st.ipv4_cidr {
            let _ = writeln!(
                out,
                "  IPv4 Address     : {}.{}.{}.{}/{}",
                ip[0], ip[1], ip[2], ip[3], prefix
            );
        } else {
            let _ = writeln!(out, "  IPv4 Address     : (unassigned / acquiring DHCPv4)");
        }
        if let Some(gw) = st.gateway_ipv4 {
            let _ = writeln!(
                out,
                "  Default Gateway  : {}.{}.{}.{}",
                gw[0], gw[1], gw[2], gw[3]
            );
        } else {
            let _ = writeln!(out, "  Default Gateway  : (none)");
        }
        if st.dns_servers.is_empty() {
            let _ = writeln!(out, "  DNS Resolvers    : (none)");
        } else {
            let mut dns_str = String::new();
            for (idx, d) in st.dns_servers.iter().enumerate() {
                if idx > 0 {
                    dns_str.push_str(", ");
                }
                let _ = write!(dns_str, "{}.{}.{}.{}", d[0], d[1], d[2], d[3]);
            }
            let _ = writeln!(out, "  DNS Resolvers    : {dns_str}");
        }
        let _ = writeln!(
            out,
            "  Packet Counters  : TX {} pkts ({} B)  |  RX {} pkts ({} B)",
            st.tx_packets, st.tx_bytes, st.rx_packets, st.rx_bytes
        );
        let _ = writeln!(out, "  Entropy Source   : {}", st.rng_backend);
        let _ = writeln!(
            out,
            "  TLS Epoch Clock  : {} ({}) [{}]",
            st.epoch_secs,
            format_unix_utc(st.epoch_secs),
            st.epoch_source
        );
        let _ = write!(out, "{PROMPT}");
        out
    }

    fn render_http_response(&self, resp: &HttpResponse) -> String {
        let mut out = String::with_capacity(resp.body.len() + 384);
        let security = if resp.used_tls13 {
            "TLS 1.3 (AES-128-GCM-SHA256 / P-256)"
        } else {
            "Plain TCP"
        };
        let _ = writeln!(
            out,
            "HTTP/1.1 {} {}  [{}.{}.{}.{}:{} | {}]",
            resp.status_code,
            resp.reason,
            resp.remote_ipv4[0],
            resp.remote_ipv4[1],
            resp.remote_ipv4[2],
            resp.remote_ipv4[3],
            resp.remote_port,
            security
        );
        for (k, v) in &resp.headers {
            let _ = writeln!(out, "  {k}: {v}");
        }
        let _ = writeln!(
            out,
            "------------------------------------------------------------"
        );
        let plain = render_body_as_plain_text(&resp.headers, &resp.body);
        let _ = writeln!(out, "{plain}");
        let _ = writeln!(
            out,
            "------------------------------------------------------------"
        );
        let _ = write!(out, "{PROMPT}");
        out
    }

    fn execute_fw_subcommand(&mut self, args: &str, ctx: &mut Context<'_>) {
        let Some(fw_id) = ctx.lookup_actor(WIFI_FIRMWARE_ACTOR_NAME) else {
            self.emit_both(
                format!("error: '{WIFI_FIRMWARE_ACTOR_NAME}' actor not found\n{PROMPT}"),
                ctx,
            );
            return;
        };

        match args.trim() {
            "" | "status" => match ctx.send(
                fw_id,
                Message::FirmwareQueryStatus {
                    reply_to: ctx.self_id(),
                },
            ) {
                Ok(()) => self.awaiting_reply = true,
                Err(e) => self.emit_both(format!("error: fw status failed: {e}\n{PROMPT}"), ctx),
            },
            "reload" => match ctx.send(
                fw_id,
                Message::FirmwareReload {
                    reply_to: Some(ctx.self_id()),
                },
            ) {
                Ok(()) => self.awaiting_reply = true,
                Err(e) => self.emit_both(format!("error: fw reload failed: {e}\n{PROMPT}"), ctx),
            },
            _ => {
                self.emit_both(format!("usage: fw [status|reload]\n{PROMPT}"), ctx);
            }
        }
    }

    fn render_firmware_status(&self, rep: &FirmwareStatusReport) -> String {
        let mut out = String::with_capacity(512);
        let _ = writeln!(
            out,
            "CYW43 Boot Firmware Sequencer ({WIFI_FIRMWARE_ACTOR_NAME} <-> StorageActor::ReadBlob):"
        );
        let _ = writeln!(out, "  Hardware Profile : {}", rep.chip_name);
        let _ = writeln!(
            out,
            "  Lifecycle State  : {:?} ({})",
            rep.lifecycle, rep.lifecycle
        );
        if let (Some(path), Some((got, total))) = (rep.active_path, rep.inflight_progress) {
            let _ = writeln!(
                out,
                "  Streaming Active : {path} ({got} / {total} B)"
            );
        }
        let _ = writeln!(
            out,
            "  Load Latency     : {} us ({}.{:03} ms)",
            rep.load_elapsed_us,
            rep.load_elapsed_us / 1000,
            rep.load_elapsed_us % 1000
        );
        if !rep.loaded_blobs.is_empty() {
            let _ = writeln!(
                out,
                "  PATH                                  SIZE (B)   CHUNKS      CRC-32"
            );
            let _ = writeln!(
                out,
                "  -------------------------------------------------------------------"
            );
            for b in &rep.loaded_blobs {
                let _ = writeln!(
                    out,
                    "  {:<36} {:>9} {:>8}  {:#010x}",
                    b.path, b.size_bytes, b.chunks_received, b.crc32
                );
            }
        }
        if let Some(err) = &rep.error {
            let _ = writeln!(out, "  Diagnostic       : {err}");
        }
        let _ = write!(out, "{PROMPT}");
        out
    }

    fn query_telemetry(&mut self, kind: TelemetryQuery, ctx: &mut Context<'_>) {
        let Some(telemetry_id) = ctx.lookup_actor(TELEMETRY_ACTOR_NAME) else {
            self.emit_both(
                format!("error: '{TELEMETRY_ACTOR_NAME}' actor not found\n{PROMPT}"),
                ctx,
            );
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
                self.emit_both(
                    format!("error: telemetry query failed: {err}\n{PROMPT}"),
                    ctx,
                );
            }
        }
    }

    fn render_telemetry(
        &self,
        kind: TelemetryQuery,
        report: &TelemetryReport,
        self_id: ActorId,
    ) -> String {
        let mut out = String::with_capacity(640);

        match kind {
            TelemetryQuery::Actors | TelemetryQuery::All => {
                let _ = writeln!(
                    out,
                    "ID        NAME            STATE   QUEUED    PROCESSED         SENT        HEAP"
                );
                let _ = writeln!(
                    out,
                    "------------------------------------------------------------------------------"
                );
                for actor in &report.actors {
                    let id_label = format!("{}", actor.id);
                    let (state, _) = Self::classify_actor_state(actor, self_id);
                    let heap_str = Self::format_bytes_short(actor.heap_bytes);
                    let _ = writeln!(
                        out,
                        "{:<9} {:<15} {} {:>8} {:>12} {:>12} {:>11}",
                        id_label,
                        actor.name,
                        state,
                        actor.queued_messages,
                        actor.processed_messages,
                        actor.sent_messages,
                        heap_str,
                    );
                }
                let _ = writeln!(
                    out,
                    "------------------------------------------------------------------------------"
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

    /// Emits `klastfetch` system summary with the `96x96` Mochi mascot badge (`klastos_logo_96.alpha`)
    /// rendered alongside `Mascot: Mochi` in the graphical window, plus ASCII Mochi art on UART.
    fn emit_klastfetch(&mut self, report: &TelemetryReport, ctx: &mut Context<'_>) {
        let total_secs = report.uptime_micros / 1_000_000;
        let millis = (report.uptime_micros % 1_000_000) / 1_000;
        let hours = total_secs / 3600;
        let mins = (total_secs % 3600) / 60;
        let secs = total_secs % 60;

        let h = &report.heap;
        let pct_tenths = if h.total_bytes > 0 {
            ((h.used_bytes as u64 * 1000) / h.total_bytes as u64) as u32
        } else {
            0
        };

        let arch = if self.platform_name.contains("AArch64") {
            "AArch64 (64-bit ARMv8-A)"
        } else if self.platform_name.contains("ARMv6") {
            "ARMv6 (32-bit ARM1176JZF-S)"
        } else if self.platform_name.contains("RISC-V") {
            "RISC-V (64-bit RV64GC)"
        } else {
            self.platform_name
        };

        let meta_lines = [
            String::from("klast@klastos"),
            String::from("────────────────────────────────────────"),
            format!("OS       : KlastOS ({RELEASE_CODENAME})"),
            format!("Mascot   : {MASCOT_NAME}"),
            format!("Arch     : {arch}"),
            format!("Board    : {}", self.platform_name),
            format!(
                "Display  : 1024x768 FB (KlastWM {}x{} win)",
                self.win_width, self.win_height
            ),
            format!(
                "Uptime   : {:02}:{:02}:{:02}.{:03} ({} Hz)",
                hours, mins, secs, millis, report.clock_hz
            ),
            format!(
                "Actors   : {} active ({} turns, {} msgs)",
                report.actors.len(),
                report.scheduler_ticks,
                report.total_messages_routed
            ),
            format!(
                "Memory   : {} / {} ({}.{}%)",
                Self::format_bytes_short(h.used_bytes),
                Self::format_bytes_short(h.total_bytes),
                pct_tenths / 10,
                pct_tenths % 10
            ),
        ];

        const ASCII_MOCHI: [&str; 10] = [
            "   /\\___/\\     ",
            "  /  o o  \\    ",
            " ( == ^ == )   ",
            "  )  (o)  (    ",
            " (         )   ",
            "( (  ) (  ) )  ",
            "(__(__)___(__) ",
            "    MOCHI      ",
            "   klastOS     ",
            "               ",
        ];

        // 1. Graphical terminal: push hanging-indented entries so dynamic KlastWM tiling/resizing
        //    always keeps columns `0..15` clear for the `96x96` Mochi logo.
        self.feed_graphical_terminal("\n");
        for (idx, meta) in meta_lines.iter().enumerate() {
            let hanging_indent = if idx >= 2 {
                KLASTFETCH_VALUE_INDENT
            } else {
                KLASTFETCH_LOGO_COLS
            };
            self.push_scrollback_entry(ScrollbackEntry {
                text: format!("               {meta}"),
                hanging_indent,
                logo_anchor: idx == 0,
                clip_no_wrap: idx == 1,
            });
        }
        self.feed_graphical_terminal(&format!("\n{PROMPT}"));

        // 2. UART serial console (80 cols): word-wrap right-hand metadata inside columns `15..79`
        //    so wrapped lines never overwrite the 15-column ASCII Mochi column on the left.
        const UART_RIGHT_COLS: usize = 64; // 15 (ASCII_MOCHI) + 64 = 79 cols
        let mut uart_right_rows: Vec<String> = Vec::with_capacity(12);
        for (idx, meta) in meta_lines.iter().enumerate() {
            if idx == 1 {
                uart_right_rows.push(Self::clip_chars(meta, UART_RIGHT_COLS));
            } else {
                let indent = if idx >= 2 { 11 } else { 0 };
                for wrapped in
                    Self::wrap_with_hanging_indent(meta, UART_RIGHT_COLS, indent, indent, 0)
                {
                    uart_right_rows.push(wrapped);
                }
            }
        }

        let mut uart_out = String::with_capacity(896);
        uart_out.push('\n');
        let total_uart_rows = uart_right_rows.len().max(ASCII_MOCHI.len());
        for row_i in 0..total_uart_rows {
            let left_art = ASCII_MOCHI
                .get(row_i)
                .copied()
                .unwrap_or("               ");
            let right_txt = uart_right_rows.get(row_i).map(String::as_str).unwrap_or("");
            let _ = writeln!(uart_out, "{left_art}{right_txt}");
        }
        let _ = writeln!(uart_out);
        let _ = write!(uart_out, "{PROMPT}");
        ctx.emit_console(uart_out);
    }

    fn execute_run_script(&mut self, args: &str, ctx: &mut Context<'_>) {
        let mut arg_str = args.trim();
        let mut background = false;
        if let Some(stripped) = arg_str.strip_suffix('&') {
            background = true;
            arg_str = stripped.trim();
        }
        while let Some((tok, rem)) = Self::split_first_arg(arg_str) {
            if matches!(tok.as_str(), "--bg" | "-b") {
                background = true;
                arg_str = rem;
            } else {
                break;
            }
        }
        let Some((file_tok, _)) = Self::split_first_arg(arg_str) else {
            self.emit_both(
                format!("usage: run [--bg] <file.ks> [&]\n{PROMPT}"),
                ctx,
            );
            return;
        };
        let path = self.resolve_cwd_path(&file_tok);
        self.pending_run_script = Some((path.clone(), background));
        self.dispatch_storage(StorageCmd::ReadFile { path }, ctx);
    }

    fn execute_repl(&mut self, ctx: &mut Context<'_>) {
        self.repl_spawning = true;
        self.repl_busy = true;
        self.repl_code_buf.clear();
        ctx.spawn_actor(Box::new(ScriptActor::new_repl(ctx.self_id())), true);
    }

    fn parse_actor_id(raw: &str) -> Option<ActorId> {
        let t = raw.trim();
        let digits = t
            .strip_prefix("actor#")
            .or_else(|| t.strip_prefix('#'))
            .unwrap_or(t);
        digits.parse::<u32>().ok().map(ActorId)
    }

    fn execute_kill_actor(&mut self, args: &str, ctx: &mut Context<'_>) {
        let Some(target_id) = Self::parse_actor_id(args) else {
            self.emit_both(
                format!("usage: kill <actor_id>  (e.g. 'kill 8' or 'kill actor#8')\n{PROMPT}"),
                ctx,
            );
            return;
        };
        let Some(target_name) = ctx.actor_name(target_id) else {
            self.emit_both(
                format!("error: {target_id} is not running (check 'ps')\n{PROMPT}"),
                ctx,
            );
            return;
        };
        if matches!(
            target_name,
            TELEMETRY_ACTOR_NAME
                | STORAGE_ACTOR_NAME
                | WIFI_FIRMWARE_ACTOR_NAME
                | NET_ACTOR_NAME
                | COMPOSITOR_ACTOR_NAME
                | GPIO_ACTOR_NAME
                | AI_ACTOR_NAME
                | SHELL_ACTOR_NAME
        ) {
            self.emit_both(
                format!(
                    "error: refusing to kill core system service '{target_name}' ({target_id})\n{PROMPT}"
                ),
                ctx,
            );
            return;
        }
        match ctx.send(
            target_id,
            Message::TerminateActor {
                reply_to: Some(ctx.self_id()),
                reason: String::from("terminated by user 'kill'"),
            },
        ) {
            Ok(()) => {
                self.awaiting_reply = true;
            }
            Err(err) => {
                self.emit_both(format!("error: kill failed: {err}\n{PROMPT}"), ctx);
            }
        }
    }

    fn execute_gpio_subcommand(&mut self, args: &str, ctx: &mut Context<'_>) {
        let Some(gpio_id) = ctx.lookup_actor(GPIO_ACTOR_NAME) else {
            self.emit_both(
                format!("error: '{GPIO_ACTOR_NAME}' actor not found\n{PROMPT}"),
                ctx,
            );
            return;
        };

        let trimmed = args.trim();
        if trimmed.is_empty() || trimmed == "status" || trimmed == "list" {
            if ctx
                .send(
                    gpio_id,
                    Message::GpioRequest {
                        reply_to: ctx.self_id(),
                        cmd: GpioCmd::QueryStatus,
                    },
                )
                .is_ok()
            {
                self.awaiting_reply = true;
            }
            return;
        }

        let (sub, rest) = match trimmed.split_once(char::is_whitespace) {
            Some((s, r)) => (s, r.trim()),
            None => (trimmed, ""),
        };

        let cmd = match sub {
            "trace" => match rest {
                "on" | "1" | "true" => GpioCmd::SetTrace { enabled: true },
                "off" | "0" | "false" => GpioCmd::SetTrace { enabled: false },
                _ => {
                    self.emit_both(format!("usage: gpio trace <on|off>\n{PROMPT}"), ctx);
                    return;
                }
            },
            "mode" => {
                let Some((pin_tok, mode_tok)) = rest.split_once(char::is_whitespace) else {
                    self.emit_both(
                        format!("usage: gpio mode <pin> <input|output>\n{PROMPT}"),
                        ctx,
                    );
                    return;
                };
                let Ok(pin) = pin_tok.trim().parse::<u8>() else {
                    self.emit_both(format!("error: invalid GPIO pin '{pin_tok}'\n{PROMPT}"), ctx);
                    return;
                };
                let mode = match mode_tok.trim().to_ascii_uppercase().as_str() {
                    "OUTPUT" | "OUT" => PinMode::Output,
                    "INPUT" | "IN" => PinMode::Input,
                    _ => {
                        self.emit_both(
                            format!("usage: gpio mode <pin> <input|output>\n{PROMPT}"),
                            ctx,
                        );
                        return;
                    }
                };
                GpioCmd::SetMode { pin, mode }
            }
            "write" => {
                let Some((pin_tok, lvl_tok)) = rest.split_once(char::is_whitespace) else {
                    self.emit_both(format!("usage: gpio write <pin> <0|1>\n{PROMPT}"), ctx);
                    return;
                };
                let Ok(pin) = pin_tok.trim().parse::<u8>() else {
                    self.emit_both(format!("error: invalid GPIO pin '{pin_tok}'\n{PROMPT}"), ctx);
                    return;
                };
                let level = match lvl_tok.trim() {
                    "0" | "low" | "LOW" => PinLevel::Low,
                    "1" | "high" | "HIGH" => PinLevel::High,
                    _ => {
                        self.emit_both(format!("usage: gpio write <pin> <0|1>\n{PROMPT}"), ctx);
                        return;
                    }
                };
                GpioCmd::Write { pin, level }
            }
            "read" => {
                let Ok(pin) = rest.parse::<u8>() else {
                    self.emit_both(format!("usage: gpio read <pin>\n{PROMPT}"), ctx);
                    return;
                };
                GpioCmd::Read { pin }
            }
            "servo" => {
                let Some((pin_tok, deg_tok)) = rest.split_once(char::is_whitespace) else {
                    self.emit_both(
                        format!("usage: gpio servo <12|18> <0..180>\n{PROMPT}"),
                        ctx,
                    );
                    return;
                };
                let Ok(pin) = pin_tok.trim().parse::<u8>() else {
                    self.emit_both(format!("error: invalid GPIO pin '{pin_tok}'\n{PROMPT}"), ctx);
                    return;
                };
                let Ok(raw_deg) = deg_tok.trim().parse::<i32>() else {
                    self.emit_both(
                        format!("error: invalid servo angle '{deg_tok}'\n{PROMPT}"),
                        ctx,
                    );
                    return;
                };
                GpioCmd::SetServoAngle {
                    pin,
                    degrees: raw_deg.clamp(0, 180) as u8,
                }
            }
            "dht" => {
                let (pin_tok, model_tok) = match rest.split_once(char::is_whitespace) {
                    Some((p, m)) => (p.trim(), m.trim()),
                    None => (rest.trim(), "DHT11"),
                };
                let Ok(pin) = pin_tok.parse::<u8>() else {
                    self.emit_both(
                        format!("usage: gpio dht <pin> [dht11|dht22]\n{PROMPT}"),
                        ctx,
                    );
                    return;
                };
                let model = match model_tok.to_ascii_uppercase().as_str() {
                    "" | "DHT11" | "11" => klastos_hal::DhtModel::Dht11,
                    "DHT22" | "AM2302" | "22" => klastos_hal::DhtModel::Dht22,
                    _ => {
                        self.emit_both(
                            format!("usage: gpio dht <pin> [dht11|dht22]\n{PROMPT}"),
                            ctx,
                        );
                        return;
                    }
                };
                GpioCmd::ReadDht { pin, model }
            }
            "tone" => {
                let mut parts = rest.split_whitespace();
                let (Some(pin_tok), Some(hz_tok), Some(ms_tok)) =
                    (parts.next(), parts.next(), parts.next())
                else {
                    self.emit_both(
                        format!("usage: gpio tone <12|13|18|19> <50..8000> <duration_ms>\n{PROMPT}"),
                        ctx,
                    );
                    return;
                };
                let (Ok(pin), Ok(raw_hz), Ok(raw_ms)) = (
                    pin_tok.parse::<u8>(),
                    hz_tok.parse::<u32>(),
                    ms_tok.parse::<u32>(),
                ) else {
                    self.emit_both(
                        format!("usage: gpio tone <12|13|18|19> <50..8000> <duration_ms>\n{PROMPT}"),
                        ctx,
                    );
                    return;
                };
                let freq_hz = if raw_hz == 0 {
                    0
                } else {
                    raw_hz.clamp(50, 8_000) as u16
                };
                GpioCmd::StartTone {
                    pin,
                    freq_hz,
                    duration_ms: raw_ms.min(60_000),
                }
            }
            "notone" | "no_tone" => {
                let Ok(pin) = rest.trim().parse::<u8>() else {
                    self.emit_both(
                        format!("usage: gpio notone <12|13|18|19>\n{PROMPT}"),
                        ctx,
                    );
                    return;
                };
                GpioCmd::StopTone { pin }
            }
            "ultrasonic" | "sonar" => {
                let Some((trig_tok, echo_tok)) = rest.split_once(char::is_whitespace) else {
                    self.emit_both(
                        format!("usage: gpio ultrasonic <trig_pin> <echo_pin>\n{PROMPT}"),
                        ctx,
                    );
                    return;
                };
                let (Ok(trig_pin), Ok(echo_pin)) = (
                    trig_tok.trim().parse::<u8>(),
                    echo_tok.trim().parse::<u8>(),
                ) else {
                    self.emit_both(
                        format!("usage: gpio ultrasonic <trig_pin> <echo_pin>\n{PROMPT}"),
                        ctx,
                    );
                    return;
                };
                GpioCmd::ReadUltrasonic { trig_pin, echo_pin }
            }
            "oled" => {
                let (osub, orest) = match rest.split_once(char::is_whitespace) {
                    Some((s, r)) => (s, r.trim()),
                    None => (rest, ""),
                };
                match osub {
                    "init" => GpioCmd::OledInit,
                    "clear" => GpioCmd::OledClear,
                    "show" => GpioCmd::OledShow,
                    "text" => {
                        let Some((x_tok, rem1)) = Self::split_first_arg(orest) else {
                            self.emit_both(
                                format!("usage: gpio oled text <x> <y> <text>\n{PROMPT}"),
                                ctx,
                            );
                            return;
                        };
                        let Some((y_tok, msg_rest)) = Self::split_first_arg(rem1) else {
                            self.emit_both(
                                format!("usage: gpio oled text <x> <y> <text>\n{PROMPT}"),
                                ctx,
                            );
                            return;
                        };
                        let (Ok(x), Ok(y)) = (x_tok.parse::<i32>(), y_tok.parse::<i32>()) else {
                            self.emit_both(
                                format!("usage: gpio oled text <x> <y> <text>\n{PROMPT}"),
                                ctx,
                            );
                            return;
                        };
                        GpioCmd::OledText {
                            x,
                            y,
                            text: String::from(msg_rest),
                        }
                    }
                    "rect" => {
                        let mut p = orest.split_whitespace();
                        let (Some(xt), Some(yt), Some(wt), Some(ht)) =
                            (p.next(), p.next(), p.next(), p.next())
                        else {
                            self.emit_both(
                                format!("usage: gpio oled rect <x> <y> <w> <h> [0|1|true|false]\n{PROMPT}"),
                                ctx,
                            );
                            return;
                        };
                        let (Ok(x), Ok(y), Ok(w), Ok(h)) = (
                            xt.parse::<i32>(),
                            yt.parse::<i32>(),
                            wt.parse::<i32>(),
                            ht.parse::<i32>(),
                        ) else {
                            self.emit_both(
                                format!("usage: gpio oled rect <x> <y> <w> <h> [0|1|true|false]\n{PROMPT}"),
                                ctx,
                            );
                            return;
                        };
                        let filled = matches!(p.next(), Some("1" | "true" | "TRUE" | "fill"));
                        GpioCmd::OledRect {
                            x,
                            y,
                            w,
                            h,
                            filled,
                        }
                    }
                    "line" => {
                        let mut p = orest.split_whitespace();
                        let (Some(x1t), Some(y1t), Some(x2t), Some(y2t)) =
                            (p.next(), p.next(), p.next(), p.next())
                        else {
                            self.emit_both(
                                format!("usage: gpio oled line <x1> <y1> <x2> <y2>\n{PROMPT}"),
                                ctx,
                            );
                            return;
                        };
                        let (Ok(x1), Ok(y1), Ok(x2), Ok(y2)) = (
                            x1t.parse::<i32>(),
                            y1t.parse::<i32>(),
                            x2t.parse::<i32>(),
                            y2t.parse::<i32>(),
                        ) else {
                            self.emit_both(
                                format!("usage: gpio oled line <x1> <y1> <x2> <y2>\n{PROMPT}"),
                                ctx,
                            );
                            return;
                        };
                        GpioCmd::OledLine { x1, y1, x2, y2 }
                    }
                    _ => {
                        self.emit_both(
                            format!(
                                "usage: gpio oled <init | clear | show | text <x> <y> <msg> | rect <x> <y> <w> <h> [0|1] | line <x1> <y1> <x2> <y2>>\n{PROMPT}"
                            ),
                            ctx,
                        );
                        return;
                    }
                }
            }
            _ => {
                self.emit_both(
                    format!(
                        "usage: gpio <status | mode <pin> <in|out> | write <pin> <0|1> | read <pin> | servo <12|18> <0..180> | tone <pin> <hz> <ms> | notone <pin> | dht <pin> [dht11|dht22] | ultrasonic <trig> <echo> | oled <init|clear|text|rect|line|show> | trace <on|off>>\n{PROMPT}"
                    ),
                    ctx,
                );
                return;
            }
        };

        match ctx.send(
            gpio_id,
            Message::GpioRequest {
                reply_to: ctx.self_id(),
                cmd,
            },
        ) {
            Ok(()) => self.awaiting_reply = true,
            Err(err) => self.emit_both(format!("error: gpio request failed: {err}\n{PROMPT}"), ctx),
        }
    }

    fn launch_arcade_game(&mut self, kind: ArcadeGameKind, ctx: &mut Context<'_>) {
        self.demo_seq = self.demo_seq.wrapping_add(1);
        let seed = ctx.now_ticks() ^ ((self.demo_seq as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        ctx.spawn_actor(Box::new(ArcadeActor::new(kind, seed)), true);
        let msg = format!(
            "launched '{}' in a focused KlastWM window (Arrows/WASD: move, Space: action, P: pause, R: restart, Q/Esc: quit)\n",
            kind.slug()
        );
        self.feed_graphical_terminal(&format!("{msg}{PROMPT}"));
        ctx.emit_console(msg);
    }

    fn execute_games_catalog(&mut self, ctx: &mut Context<'_>) {
        if let Some(storage_id) = ctx.lookup_actor(STORAGE_ACTOR_NAME)
            && ctx
                .send(
                    storage_id,
                    Message::StorageRequest {
                        reply_to: ctx.self_id(),
                        cmd: StorageCmd::ReadFile {
                            path: String::from(HIGHSCORES_PATH),
                        },
                    },
                )
                .is_ok()
        {
            self.pending_games_list = true;
            self.awaiting_reply = true;
            return;
        }
        let out = Self::render_games_catalog(&HighScoreTable::default());
        self.emit_both(out, ctx);
    }

    fn render_games_catalog(table: &HighScoreTable) -> String {
        let mut out = String::with_capacity(720);
        let _ = writeln!(
            out,
            "KlastOS Classic Arcade Suite (40 FPS cooperative actors, persistent {}):",
            HIGHSCORES_PATH
        );
        let _ = writeln!(
            out,
            "  COMMAND   HIGH SCORE   DESCRIPTION"
        );
        let _ = writeln!(
            out,
            "  -------------------------------------------------------------------------------------"
        );
        for kind in ArcadeGameKind::ALL {
            let _ = writeln!(
                out,
                "  {:<8}  {:>10}   {}",
                kind.slug(),
                table.get(kind),
                kind.tagline()
            );
        }
        let _ = writeln!(
            out,
            "  Controls: Arrows/WASD move | Space rotate/launch | P pause | R restart | Q/Esc quit"
        );
        let _ = write!(out, "{PROMPT}");
        out
    }

    fn render_gpio_status(&self, trace_enabled: bool, pins: &[GpioPinSnapshot]) -> String {
        let mut out = String::with_capacity(pins.len() * 48 + 320);
        let _ = writeln!(
            out,
            "GpioActor 40-Pin Header Safety Allowlist (trace={}):",
            if trace_enabled { "ON" } else { "OFF" }
        );
        let _ = writeln!(
            out,
            "  Protected buses : BCM 0..1 (EEPROM), 7..11 (SPI0), 14..15 (UART0/1), 28..53 (SD/Wi-Fi)"
        );
        let _ = writeln!(out, "  BCM PIN   MODE      LEVEL       TRANSITIONS");
        let _ = writeln!(out, "  -------------------------------------------");
        for p in pins {
            let _ = writeln!(
                out,
                "  BCM {:<4}  {:<8}  {:<10}  {:>11}",
                p.pin,
                format!("{}", p.mode),
                format!("{}", p.level),
                p.transitions
            );
        }
        let _ = write!(out, "{PROMPT}");
        out
    }

    /// Parses a decimal temperature token (e.g. `"0.8"`, `"0"`, `"1.25"`) into hundredths (`0..=300`).
    fn parse_temp_centi(raw: &str) -> Option<u16> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return None;
        }
        let (whole_s, frac_s) = match trimmed.split_once('.') {
            Some((w, f)) => (w, f),
            None => (trimmed, ""),
        };
        let whole = if whole_s.is_empty() {
            0u32
        } else {
            whole_s.parse::<u32>().ok()?
        };
        let mut frac_centi = 0u32;
        let mut digits = frac_s.chars();
        if let Some(d0) = digits.next() {
            frac_centi += d0.to_digit(10)? * 10;
            if let Some(d1) = digits.next() {
                frac_centi += d1.to_digit(10)?;
                for extra in digits {
                    extra.to_digit(10)?;
                }
            }
        }
        let total = whole.saturating_mul(100).saturating_add(frac_centi);
        if total <= 300 {
            Some(total as u16)
        } else {
            None
        }
    }

    fn strip_outer_quotes(raw: &str) -> &str {
        let t = raw.trim();
        if t.len() >= 2
            && ((t.starts_with('"') && t.ends_with('"'))
                || (t.starts_with('\'') && t.ends_with('\'')))
        {
            &t[1..t.len() - 1]
        } else {
            t
        }
    }

    fn execute_ai_subcommand(&mut self, args: &str, ctx: &mut Context<'_>) {
        let Some(ai_id) = ctx.lookup_actor(AI_ACTOR_NAME) else {
            self.emit_both(
                format!("error: '{AI_ACTOR_NAME}' actor not found\n{PROMPT}"),
                ctx,
            );
            return;
        };

        let trimmed = args.trim();
        let (sub, rest) = match trimmed.split_once(char::is_whitespace) {
            Some((s, r)) => (s, r.trim()),
            None => (trimmed, ""),
        };

        match sub {
            "story" | "code" | "run" => {
                let (model_path, mut cursor, default_temp, default_prompt, default_block_stop) =
                    if sub == "story" {
                        (
                            String::from(STORY_MODEL_PATH),
                            rest,
                            35u16,
                            "Mochi found a glowing",
                            false,
                        )
                    } else if sub == "code" {
                        (
                            String::from(CODE_MODEL_PATH),
                            rest,
                            15u16,
                            "func blink",
                            true,
                        )
                    } else {
                        let Some((file_tok, rem)) = Self::split_first_arg(rest) else {
                            self.emit_both(
                                format!(
                                    "usage: ai run <model.klastai> [--temp 0.4] [--len 64] \"<prompt>\"\n{PROMPT}"
                                ),
                                ctx,
                            );
                            return;
                        };
                        (self.resolve_cwd_path(&file_tok), rem, 40u16, "Mochi ", false)
                    };

                let mut temp_centi: u16 = default_temp;
                let mut max_tokens: u16 = 56;
                let mut seed: Option<u64> = None;
                let mut stop_at_block_end = default_block_stop;

                while let Some((tok, rem)) = Self::split_first_arg(cursor) {
                    match tok.as_str() {
                        "--temp" | "-t" => {
                            let Some((val_tok, rem2)) = Self::split_first_arg(rem) else {
                                self.emit_both(
                                    format!("usage: ai {sub} [--temp 0.0..3.0] [--len N] \"<prompt>\"\n{PROMPT}"),
                                    ctx,
                                );
                                return;
                            };
                            let Some(tc) = Self::parse_temp_centi(&val_tok) else {
                                self.emit_both(
                                    format!("error: invalid temperature '{val_tok}' (expected 0.0..3.0)\n{PROMPT}"),
                                    ctx,
                                );
                                return;
                            };
                            temp_centi = tc;
                            cursor = rem2;
                        }
                        "--len" | "-n" => {
                            let Some((val_tok, rem2)) = Self::split_first_arg(rem) else {
                                self.emit_both(
                                    format!("usage: ai {sub} [--temp 0.0..3.0] [--len N] \"<prompt>\"\n{PROMPT}"),
                                    ctx,
                                );
                                return;
                            };
                            let Ok(n) = val_tok.parse::<u16>() else {
                                self.emit_both(
                                    format!("error: invalid length '{val_tok}'\n{PROMPT}"),
                                    ctx,
                                );
                                return;
                            };
                            max_tokens = n.clamp(1, 512);
                            stop_at_block_end = false;
                            cursor = rem2;
                        }
                        "--seed" => {
                            let Some((val_tok, rem2)) = Self::split_first_arg(rem) else {
                                self.emit_both(
                                    format!("usage: ai {sub} [--seed U64] \"<prompt>\"\n{PROMPT}"),
                                    ctx,
                                );
                                return;
                            };
                            let Ok(s) = val_tok.parse::<u64>() else {
                                self.emit_both(
                                    format!("error: invalid seed '{val_tok}'\n{PROMPT}"),
                                    ctx,
                                );
                                return;
                            };
                            seed = Some(s);
                            cursor = rem2;
                        }
                        _ => break,
                    }
                }

                let unquoted = Self::strip_outer_quotes(cursor);
                let prompt = if unquoted.is_empty() {
                    String::from(default_prompt)
                } else {
                    String::from(unquoted)
                };

                match ctx.send(
                    ai_id,
                    Message::AiRequest {
                        reply_to: ctx.self_id(),
                        cmd: AiCmd::TransformerGenerate {
                            model_path,
                            prompt,
                            max_tokens,
                            temp_centi,
                            seed,
                            echo_prompt: true,
                            stop_at_block_end,
                        },
                    },
                ) {
                    Ok(()) => {
                        self.fg_ai_streaming = true;
                        self.awaiting_reply = true;
                    }
                    Err(err) => {
                        self.emit_both(format!("error: ai {sub} failed: {err}\n{PROMPT}"), ctx);
                    }
                }
            }

            "bigram" => {
                let mut temp_centi: u16 = 80;
                let mut max_chars: u16 = 120;
                let mut seed: Option<u64> = None;
                let mut cursor = rest;

                while let Some((tok, rem)) = Self::split_first_arg(cursor) {
                    match tok.as_str() {
                        "--temp" | "-t" => {
                            let Some((val_tok, rem2)) = Self::split_first_arg(rem) else {
                                self.emit_both(
                                    format!("usage: ai bigram [--temp 0.0..3.0] [--len N] <prompt>\n{PROMPT}"),
                                    ctx,
                                );
                                return;
                            };
                            let Some(tc) = Self::parse_temp_centi(&val_tok) else {
                                self.emit_both(
                                    format!("error: invalid temperature '{val_tok}' (expected 0.0..3.0)\n{PROMPT}"),
                                    ctx,
                                );
                                return;
                            };
                            temp_centi = tc;
                            cursor = rem2;
                        }
                        "--len" | "-n" => {
                            let Some((val_tok, rem2)) = Self::split_first_arg(rem) else {
                                self.emit_both(
                                    format!("usage: ai bigram [--temp 0.0..3.0] [--len N] <prompt>\n{PROMPT}"),
                                    ctx,
                                );
                                return;
                            };
                            let Ok(n) = val_tok.parse::<u16>() else {
                                self.emit_both(
                                    format!("error: invalid length '{val_tok}'\n{PROMPT}"),
                                    ctx,
                                );
                                return;
                            };
                            max_chars = n.clamp(1, 1024);
                            cursor = rem2;
                        }
                        "--seed" => {
                            let Some((val_tok, rem2)) = Self::split_first_arg(rem) else {
                                self.emit_both(
                                    format!("usage: ai bigram [--seed U64] <prompt>\n{PROMPT}"),
                                    ctx,
                                );
                                return;
                            };
                            let Ok(s) = val_tok.parse::<u64>() else {
                                self.emit_both(
                                    format!("error: invalid seed '{val_tok}'\n{PROMPT}"),
                                    ctx,
                                );
                                return;
                            };
                            seed = Some(s);
                            cursor = rem2;
                        }
                        _ => break,
                    }
                }

                let prompt = if cursor.is_empty() {
                    String::from("Mochi ")
                } else {
                    String::from(cursor)
                };

                match ctx.send(
                    ai_id,
                    Message::AiRequest {
                        reply_to: ctx.self_id(),
                        cmd: AiCmd::BigramGenerate {
                            prompt,
                            max_chars,
                            temp_centi,
                            seed,
                        },
                    },
                ) {
                    Ok(()) => {
                        self.fg_ai_streaming = true;
                        self.awaiting_reply = true;
                    }
                    Err(err) => {
                        self.emit_both(format!("error: ai bigram failed: {err}\n{PROMPT}"), ctx);
                    }
                }
            }

            "info" => {
                let path = match Self::split_first_arg(rest) {
                    Some((file_tok, _)) => self.resolve_cwd_path(&file_tok),
                    None => {
                        self.emit_both(
                            format!(
                                "usage: ai info <model.klastai>  (e.g. 'ai info {DEFAULT_MODEL_PATH}')\n{PROMPT}"
                            ),
                            ctx,
                        );
                        return;
                    }
                };

                match ctx.send(
                    ai_id,
                    Message::AiRequest {
                        reply_to: ctx.self_id(),
                        cmd: AiCmd::InspectModel { path },
                    },
                ) {
                    Ok(()) => {
                        self.awaiting_reply = true;
                    }
                    Err(err) => {
                        self.emit_both(format!("error: ai info failed: {err}\n{PROMPT}"), ctx);
                    }
                }
            }

            "bench" | "benchmark" => {
                let mut steps: u16 = crate::ai::DEFAULT_BENCH_STEPS;
                let mut model_path = String::from(STORY_MODEL_PATH);
                let mut cursor = rest;

                while let Some((tok, rem)) = Self::split_first_arg(cursor) {
                    match tok.as_str() {
                        "--len" | "-n" | "--steps" | "--tokens" => {
                            let Some((val_tok, rem2)) = Self::split_first_arg(rem) else {
                                self.emit_both(
                                    format!("usage: ai bench [--steps 1..64] [model.klastai]\n{PROMPT}"),
                                    ctx,
                                );
                                return;
                            };
                            let Ok(n) = val_tok.parse::<u16>() else {
                                self.emit_both(
                                    format!("error: invalid benchmark step count '{val_tok}'\n{PROMPT}"),
                                    ctx,
                                );
                                return;
                            };
                            steps = n.clamp(1, 64);
                            cursor = rem2;
                        }
                        other if other.starts_with('-') => {
                            self.emit_both(
                                format!("usage: ai bench [--steps 1..64] [model.klastai]\n{PROMPT}"),
                                ctx,
                            );
                            return;
                        }
                        _ => {
                            model_path = self.resolve_cwd_path(&tok);
                            cursor = rem;
                        }
                    }
                }

                match ctx.send(
                    ai_id,
                    Message::AiRequest {
                        reply_to: ctx.self_id(),
                        cmd: AiCmd::Benchmark { model_path, steps },
                    },
                ) {
                    Ok(()) => {
                        self.fg_ai_streaming = true;
                        self.awaiting_reply = true;
                    }
                    Err(err) => {
                        self.emit_both(format!("error: ai bench failed: {err}\n{PROMPT}"), ctx);
                    }
                }
            }

            _ => {
                self.emit_both(
                    format!(
                        "usage: ai <story \"<prompt>\" | code \"<prompt>\" | bench [model.klastai] | run <model.klastai> \"<prompt>\" | bigram <prompt> | info <model.klastai>>\n  try: ai story \"Mochi found a glowing\"\n  try: ai code \"func blink\"\n  try: ai bench\n{PROMPT}"
                    ),
                    ctx,
                );
            }
        }
    }
}

impl Actor for ShellActor {
    fn name(&self) -> &'static str {
        if self.instance_num <= 1 {
            SHELL_ACTOR_NAME
        } else {
            SECONDARY_SHELL_ACTOR_NAME
        }
    }

    fn handle(&mut self, msg: Message, ctx: &mut Context<'_>) {
        match msg {
            Message::Bootstrap => {
                let win_title = if self.instance_num <= 1 {
                    String::from("shell — KlastOS Terminal")
                } else {
                    format!("shell-{} — KlastOS Terminal", self.instance_num)
                };
                if let Some(comp_id) = ctx.lookup_actor(COMPOSITOR_ACTOR_NAME) {
                    let _ = ctx.send(
                        comp_id,
                        Message::CreateWindow {
                            owner: ctx.self_id(),
                            title: win_title,
                            accepts_input: true,
                        },
                    );
                }
                if self.instance_num <= 1 {
                    self.emit_banner(ctx);
                } else {
                    self.feed_graphical_terminal(&format!(
                        "KlastOS Terminal #{} ready (type 'welcome' for guide, Alt+Q to close)\n{PROMPT}",
                        self.instance_num
                    ));
                }
            }

            Message::Tick { .. } => {
                if self.top_active {
                    self.top_tick_counter = self.top_tick_counter.wrapping_add(1);
                    if self.top_tick_counter % TOP_REFRESH_TICKS == 0 {
                        self.poll_top_sources(ctx);
                    }
                }
            }

            Message::WindowCreated {
                window_id,
                content_width,
                content_height,
                focused,
            } => {
                self.window_id = Some(window_id);
                self.win_width = content_width;
                self.win_height = content_height;
                self.win_focused = focused;
                self.gui_dirty = true;
            }

            Message::WindowResized {
                window_id,
                content_width,
                content_height,
                focused,
            } => {
                if self.window_id == Some(window_id) {
                    self.win_width = content_width;
                    self.win_height = content_height;
                    self.win_focused = focused;
                    self.gui_dirty = true;
                }
            }

            Message::StorageResponse(event) => {
                self.awaiting_reply = false;
                match event {
                    StorageEvent::DirListing {
                        path,
                        entries,
                        capacity_bytes,
                    } => {
                        if self.pending_cd.take().is_some() {
                            self.cwd = path.clone();
                            self.gui_dirty = true;
                            self.emit_both(format!("{path}\n{PROMPT}"), ctx);
                        } else {
                            let formatted =
                                self.render_dir_listing(&path, &entries, capacity_bytes);
                            self.emit_both(formatted, ctx);
                        }
                    }
                    StorageEvent::FileData { data, .. } => {
                        self.pending_cd = None;
                        self.handle_file_data(&data, ctx);
                    }
                    StorageEvent::Ok { message } => {
                        self.pending_cd = None;
                        self.emit_both(format!("{message}\n{PROMPT}"), ctx);
                    }
                    StorageEvent::Flushed { .. } => {
                        if self.pending_direct_shutdown {
                            self.pending_direct_shutdown = false;
                            self.emit_both(format!("[shutdown] {SAFE_POWEROFF_MESSAGE}\n"), ctx);
                            ctx.request_system_halt();
                            return;
                        }
                        self.emit_both(format!("{SAFE_POWEROFF_MESSAGE}\n{PROMPT}"), ctx);
                    }
                    StorageEvent::Error { message }
                    | StorageEvent::BlobError { message, .. } => {
                        if self.pending_direct_shutdown {
                            self.pending_direct_shutdown = false;
                            self.emit_both(format!("[shutdown] {SAFE_POWEROFF_MESSAGE}\n"), ctx);
                            ctx.request_system_halt();
                            return;
                        }
                        let was_cd = self.pending_cd.take().is_some();
                        let was_run = self.pending_run_script.take();
                        let was_games = self.pending_games_list;
                        self.pending_games_list = false;
                        self.pending_hexdump_bytes = None;
                        self.pending_cat_mode = CatMode::Normal;
                        if was_games {
                            let out = Self::render_games_catalog(&HighScoreTable::default());
                            self.emit_both(out, ctx);
                        } else if was_cd {
                            self.emit_both(format!("error: cd: {message}\n{PROMPT}"), ctx);
                        } else if let Some((script_path, _)) = was_run {
                            self.emit_both(
                                format!("error: run '{script_path}': {message}\n{PROMPT}"),
                                ctx,
                            );
                        } else {
                            self.emit_both(format!("error: {message}\n{PROMPT}"), ctx);
                        }
                    }
                    StorageEvent::BlobChunk { .. } => {}
                }
                self.drain_deferred_rx(ctx);
            }

            Message::FirmwareStatusResponse(report) => {
                let formatted = self.render_firmware_status(&report);
                self.emit_both(formatted, ctx);
                self.awaiting_reply = false;
                self.drain_deferred_rx(ctx);
            }

            Message::WmStateResponse { layout, windows } => {
                if self.top_active {
                    self.top_wm = Some((layout, windows));
                    self.gui_dirty = true;
                }
            }

            Message::WmResponse { mut message } | Message::NetCommandResponse { mut message } => {
                if !message.ends_with('\n') {
                    message.push('\n');
                }
                message.push_str(PROMPT);
                self.emit_both(message, ctx);
                self.awaiting_reply = false;
                self.drain_deferred_rx(ctx);
            }

            Message::NetStatusResponse(report) => {
                if self.top_active {
                    self.top_net = Some(report);
                    self.gui_dirty = true;
                } else if self.awaiting_reply {
                    let formatted = self.render_net_status(&report);
                    self.emit_both(formatted, ctx);
                    self.awaiting_reply = false;
                    self.drain_deferred_rx(ctx);
                }
            }

            Message::HttpFetchResponse { result, .. } => {
                match result {
                    Ok(resp) => {
                        let formatted = self.render_http_response(&resp);
                        self.emit_both(formatted, ctx);
                    }
                    Err(err) => {
                        self.emit_both(format!("error: fetch failed: {err}\n{PROMPT}"), ctx);
                    }
                }
                self.awaiting_reply = false;
                self.drain_deferred_rx(ctx);
            }

            Message::GpioResponse(ev) => {
                let formatted = match ev {
                    GpioEvent::Ok { message, .. }
                    | GpioEvent::ServoOk { message, .. }
                    | GpioEvent::ToneOk { message, .. }
                    | GpioEvent::DhtSample { message, .. }
                    | GpioEvent::UltrasonicSample { message, .. }
                    | GpioEvent::OledOk { message, .. } => format!("{message}\n{PROMPT}"),
                    GpioEvent::Error { message, .. } => format!("error: {message}\n{PROMPT}"),
                    GpioEvent::StatusReport {
                        trace_enabled,
                        pins,
                        ..
                    } => self.render_gpio_status(trace_enabled, &pins),
                };
                self.emit_both(formatted, ctx);
                self.awaiting_reply = false;
                self.drain_deferred_rx(ctx);
            }

            Message::AiResponse(ev) => match ev {
                AiEvent::StreamChunk { text } => {
                    if !text.is_empty() {
                        self.emit_both(text, ctx);
                    }
                }
                AiEvent::StreamFinished { summary } => {
                    self.fg_ai_streaming = false;
                    self.awaiting_reply = false;
                    self.emit_both(format!("{summary}{PROMPT}"), ctx);
                    self.drain_deferred_rx(ctx);
                }
                AiEvent::ModelInfo { mut report } => {
                    self.fg_ai_streaming = false;
                    self.awaiting_reply = false;
                    if !report.ends_with('\n') {
                        report.push('\n');
                    }
                    report.push_str(PROMPT);
                    self.emit_both(report, ctx);
                    self.drain_deferred_rx(ctx);
                }
                AiEvent::Error { message } => {
                    self.fg_ai_streaming = false;
                    self.awaiting_reply = false;
                    self.emit_both(format!("error: ai: {message}\n{PROMPT}"), ctx);
                    self.drain_deferred_rx(ctx);
                }
            },

            Message::ScriptStarted {
                from,
                label,
                repl_mode,
                background,
            } => {
                if repl_mode {
                    self.repl_spawning = false;
                    self.repl_actor = Some(from);
                    self.repl_busy = true;
                    self.emit_both(
                        "KlastScript Interactive REPL (v0.1.0 \"Mochi\") — type 'exit' to leave, Ctrl+C to interrupt\n",
                        ctx,
                    );
                } else if background {
                    self.awaiting_reply = false;
                    self.emit_both(
                        format!(
                            "[KlastScript] started {from} ('{label}') in background — use 'ps' and 'kill {}' to stop\n{PROMPT}",
                            from.0
                        ),
                        ctx,
                    );
                    self.drain_deferred_rx(ctx);
                } else {
                    self.fg_script_spawning = false;
                    self.fg_script = Some(from);
                }
            }

            Message::ScriptOutput {
                from,
                text,
                awaiting_input,
            } => {
                if !text.is_empty() {
                    self.emit_both(text, ctx);
                }
                if awaiting_input && (self.fg_script == Some(from) || self.repl_actor == Some(from))
                {
                    self.script_awaiting_input = true;
                    self.line_buf.clear();
                    self.drain_deferred_rx(ctx);
                }
            }

            Message::ScriptDialogOpen { from, dialog } => {
                if self.fg_script == Some(from) || self.repl_actor == Some(from) {
                    self.open_tui_dialog(from, dialog, ctx);
                    self.drain_deferred_rx(ctx);
                }
            }

            Message::ScriptReplReady { from } => {
                if self.repl_actor == Some(from) {
                    self.repl_busy = false;
                    self.script_awaiting_input = false;
                    self.emit_both(REPL_PROMPT, ctx);
                    self.drain_deferred_rx(ctx);
                }
            }

            Message::ScriptExited { from, summary } => {
                if self.active_dialog.as_ref().is_some_and(|d| d.owner == from) {
                    self.active_dialog = None;
                    self.gui_dirty = true;
                }
                if self.fg_script == Some(from) {
                    self.fg_script = None;
                    self.fg_script_spawning = false;
                    self.script_awaiting_input = false;
                    self.line_buf.clear();
                    if let Some(msg) = summary {
                        self.emit_both(format!("{msg}{PROMPT}"), ctx);
                    } else {
                        self.emit_prompt(ctx);
                    }
                    self.drain_deferred_rx(ctx);
                } else if self.repl_actor == Some(from) {
                    self.repl_actor = None;
                    self.repl_spawning = false;
                    self.repl_busy = false;
                    self.script_awaiting_input = false;
                    self.repl_code_buf.clear();
                    if let Some(msg) = summary {
                        self.emit_both(format!("{msg}{PROMPT}"), ctx);
                    } else {
                        self.emit_prompt(ctx);
                    }
                    self.drain_deferred_rx(ctx);
                } else if self.awaiting_reply {
                    // Response to `kill <actor_id>`
                    self.awaiting_reply = false;
                    let text = summary.unwrap_or_else(|| format!("[terminated {from}]\n"));
                    self.emit_both(format!("{text}{PROMPT}"), ctx);
                    self.drain_deferred_rx(ctx);
                } else if let Some(msg) = summary {
                    self.emit_both(msg, ctx);
                }
            }

            Message::SerialRx(byte) => {
                if self.top_active {
                    self.handle_top_rx_byte(byte, ctx);
                } else if self.is_script_busy_without_input() {
                    match byte {
                        0x03 => {
                            if self.fg_ai_streaming {
                                if let Some(ai_id) = ctx.lookup_actor(AI_ACTOR_NAME) {
                                    let _ = ctx.send(
                                        ai_id,
                                        Message::AiRequest {
                                            reply_to: ctx.self_id(),
                                            cmd: AiCmd::Cancel,
                                        },
                                    );
                                }
                            } else if let Some(script_id) = self.fg_script.or(self.repl_actor) {
                                let _ = ctx.send(
                                    script_id,
                                    Message::ScriptInterrupt {
                                        reason: String::from("Interrupted by Ctrl+C"),
                                    },
                                );
                            }
                        }
                        0x14 => self.send_wm_shortcut(WmAction::ToggleLayout, ctx),
                        0x0E => self.send_wm_shortcut(WmAction::CycleFocus, ctx),
                        _ => {
                            if self.deferred_rx.len() < MAX_LINE_LEN {
                                self.deferred_rx.push_back(byte);
                            }
                        }
                    }
                } else if self.awaiting_reply {
                    if self.deferred_rx.len() < MAX_LINE_LEN {
                        self.deferred_rx.push_back(byte);
                    }
                } else {
                    self.route_interactive_byte(byte, ctx);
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
                self.emit_both(
                    format!(
                        "pong from {sender_name} ({from}): seq={seq} rtt={rtt_ticks} ticks ({rtt_us} us)\n{PROMPT}"
                    ),
                    ctx,
                );
                self.awaiting_reply = false;
                self.drain_deferred_rx(ctx);
            }

            Message::TelemetryResponse { kind, report } => {
                if self.top_active {
                    self.top_telemetry = Some(report);
                    self.gui_dirty = true;
                    self.top_uart_div = self.top_uart_div.wrapping_add(1);
                    if self.top_uart_div == 1 || self.top_uart_div % 2 == 0 {
                        let uart_frame = self.render_top_uart_frame(ctx.self_id());
                        ctx.emit_console(uart_frame);
                    }
                } else if self.awaiting_reply {
                    if self.pending_klastfetch {
                        self.pending_klastfetch = false;
                        self.emit_klastfetch(&report, ctx);
                    } else {
                        let formatted = self.render_telemetry(kind, &report, ctx.self_id());
                        self.emit_both(formatted, ctx);
                    }
                    self.awaiting_reply = false;
                    self.drain_deferred_rx(ctx);
                }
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

            Message::WindowClosed { window_id } => {
                if self.instance_num > 1 && self.window_id == Some(window_id) {
                    self.window_id = None;
                    if let Some(script_id) = self.fg_script.take() {
                        let _ = ctx.send(
                            script_id,
                            Message::TerminateActor {
                                reply_to: None,
                                reason: String::from("terminal closed"),
                            },
                        );
                    }
                    if let Some(repl_id) = self.repl_actor.take() {
                        let _ = ctx.send(
                            repl_id,
                            Message::TerminateActor {
                                reply_to: None,
                                reason: String::from("terminal closed"),
                            },
                        );
                    }
                    ctx.exit_self();
                    return;
                }
            }

            Message::SystemControl(SystemCmd::PrepareShutdown) => {
                self.top_active = false;
                self.active_dialog = None;
                self.fg_script = None;
                self.repl_actor = None;
                self.fg_ai_streaming = false;
                if self.instance_num > 1 {
                    ctx.exit_self();
                    return;
                }
            }

            Message::ConsoleWrite(_)
            | Message::QueryTelemetry { .. }
            | Message::KernelStatsSnapshot { .. }
            | Message::CreateWindow { .. }
            | Message::SetWindowTitle { .. }
            | Message::SubmitDrawList { .. }
            | Message::WmCommand { .. }
            | Message::WmQueryState { .. }
            | Message::NetQueryStatus { .. }
            | Message::NetSetEpoch { .. }
            | Message::NetSyncNtp { .. }
            | Message::NetIcmpPing { .. }
            | Message::HttpFetchRequest { .. }
            | Message::StorageRequest { .. }
            | Message::StoragePumpBlob
            | Message::FirmwareQueryStatus { .. }
            | Message::FirmwareReload { .. }
            | _ => {}
        }

        self.flush_gui_if_dirty(ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::{KLASTFETCH_LOGO_COLS, KLASTFETCH_VALUE_INDENT, ShellActor};
    use alloc::string::String;

    #[test]
    fn klastfetch_hanging_indent_keeps_logo_column_clear_at_all_widths() {
        let board_line = String::from(
            "               Board    : Raspberry Pi Zero 2 W / 3B+ (BCM2837, Cortex-A53 AArch64)",
        );

        for max_cols in [68usize, 53, 42, 30] {
            let rows = ShellActor::wrap_with_hanging_indent(
                &board_line,
                max_cols,
                KLASTFETCH_VALUE_INDENT,
                KLASTFETCH_VALUE_INDENT,
                KLASTFETCH_LOGO_COLS,
            );
            assert!(
                rows.len() >= 2,
                "expected wrap at width {max_cols}, got {rows:?}"
            );
            for (idx, row) in rows.iter().enumerate() {
                assert!(
                    row.chars().count() <= max_cols,
                    "row {idx} overflowed {max_cols} cols: '{row}'"
                );
                assert!(
                    row.chars().take(KLASTFETCH_LOGO_COLS).all(|c| c == ' '),
                    "row {idx} at width {max_cols} crossed into 15-col logo gutter: '{row}'"
                );
                if idx >= 1 && max_cols >= KLASTFETCH_VALUE_INDENT + 10 {
                    assert!(
                        row.chars().take(KLASTFETCH_VALUE_INDENT).all(|c| c == ' '),
                        "continuation row {idx} at width {max_cols} must align to col 26: '{row}'"
                    );
                }
            }
        }
    }
}
