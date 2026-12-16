// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! `KlastEditActor` (`KlastEdit`): lightweight `#![no_std]` modal text editor actor with a
//! Plan 9 Acme-inspired interactive tag bar (`[ Save | Reload | Exec | Close ]`).
//!
//! Opens in its own [`klastos_kernel::WindowId`] inside [`crate::compositor::CompositorActor`],
//! reads and writes files exclusively via typed [`StorageCmd`] messages to
//! [`crate::storage::StorageActor`], and supports:
//! - **Normal Mode:** `h`/`j`/`k`/`l` & arrow navigation, `0`/`$`, `gg`/`G`, `i` (insert),
//!   `a` (append), `o`/`O` (open new line), `x` (delete char), `dd` (delete line),
//!   `Tab` (focus Acme tag bar), and `:` (Ex/Acme command prompt).
//! - **Insert Mode:** direct character insertion, `Enter`, `Backspace`, `Esc` -> Normal Mode.
//! - **Plan 9 Acme Tag Bar:** top bar displaying `[ Save | Reload | Exec | Close ]`, file path,
//!   and dirty indicator (`*`), invocable via `Tab` + `Enter`, `Ctrl+S`/`R`/`E`/`Q`, or `:w`/`:q`.

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use klastos_gfx::{FONT_HEIGHT, FONT_WIDTH, Rect};
use klastos_kernel::{
    Actor, AiCmd, AiEvent, Context, DrawList, Message, StorageCmd, StorageEvent, WindowId, WmAction,
};

use crate::ai::{AI_ACTOR_NAME, CODE_MODEL_PATH};
use crate::compositor::COMPOSITOR_ACTOR_NAME;
use crate::storage::STORAGE_ACTOR_NAME;

/// Canonical actor name reported by [`KlastEditActor`] in `ps` and `top`.
pub const EDITOR_ACTOR_NAME: &str = "edit";

/// Timeout (in microseconds) used to disambiguate a standalone `Esc` keypress (`0x1B`)
/// from an ANSI CSI escape sequence (`\x1b[A`..`\x1b[6~`).
const ESC_DISAMBIG_US: u64 = 40_000;

const TAG_BAR_H: u32 = 24;
const STATUS_BAR_H: u32 = 22;

// Plan 9 Acme Tag Bar + Midnight Slate Editor Palette (`0x00RRGGBB`)
const ACME_TAG_BG: u32 = 0xD8F3FC;
const ACME_TAG_BORDER: u32 = 0x0284C7;
const ACME_TAG_FG: u32 = 0x081524;
const ACME_TAG_MUTED: u32 = 0x335C75;
const ACME_TAG_DIRTY_BG: u32 = 0xF59E0B;
const ACME_TAG_BTN_ACTIVE_BG: u32 = 0x0284C7;
const ACME_TAG_BTN_ACTIVE_FG: u32 = 0xFFFFFF;

const ED_BG: u32 = 0x090F1A;
const ED_GUTTER_BG: u32 = 0x0D1626;
const ED_GUTTER_FG: u32 = 0x475569;
const ED_GUTTER_CUR_FG: u32 = 0x38BDF8;
const ED_CURLINE_BG: u32 = 0x101C30;
const ED_TEXT_FG: u32 = 0xE2E8F0;
const ED_TILDE_FG: u32 = 0x334155;

const ED_CURSOR_NORMAL_BG: u32 = 0x38BDF8;
const ED_CURSOR_INSERT_BG: u32 = 0x4ADE80;
const ED_CURSOR_FG: u32 = 0x06101E;

const ED_STATUS_BG: u32 = 0x0E1729;
const ED_STATUS_BORDER: u32 = 0x1E293B;
const ED_MODE_NORMAL_BG: u32 = 0x0369A1;
const ED_MODE_INSERT_BG: u32 = 0x15803D;
const ED_MODE_CMD_BG: u32 = 0x4338CA;
const ED_MODE_TAG_BG: u32 = 0xB45309;
const ED_TEXT_BRIGHT: u32 = 0xF8FAFC;
const ED_TEXT_WARN: u32 = 0xFBBF24;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EditorMode {
    Normal,
    Insert,
    Command,
    TagBar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CsiState {
    None,
    InBracket,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TagAction {
    Save,
    Reload,
    Exec,
    Close,
}

impl TagAction {
    const ALL: [TagAction; 4] = [
        TagAction::Save,
        TagAction::Reload,
        TagAction::Exec,
        TagAction::Close,
    ];

    const fn label(self) -> &'static str {
        match self {
            Self::Save => "Save",
            Self::Reload => "Reload",
            Self::Exec => "Exec",
            Self::Close => "Close",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PendingIo {
    None,
    InitialLoad,
    Reload,
    Save { close_after: bool },
}

/// Modal text editor actor (`KlastEdit`) with Plan 9 Acme-inspired tag bar.
pub struct KlastEditActor {
    path: String,
    lines: Vec<String>,
    cursor_row: usize,
    cursor_col: usize,
    scroll_row: usize,
    scroll_col: usize,
    dirty: bool,
    close_warned_dirty: bool,
    mode: EditorMode,
    tag_idx: usize,
    pending_d: bool,
    pending_g: bool,
    cmd_buf: String,
    status_msg: String,
    last_was_cr: bool,
    pending_esc_us: Option<u64>,
    csi_state: CsiState,
    csi_digits: u32,
    pending_io: PendingIo,
    ai_completing: bool,
    window_id: Option<WindowId>,
    win_w: u32,
    win_h: u32,
    win_focused: bool,
    gui_dirty: bool,
}

impl KlastEditActor {
    /// Creates a new [`KlastEditActor`] bound to canonical FAT32 `path`.
    pub fn new(path: String) -> Self {
        let status_msg = format!("Loading '{path}' from StorageActor...");
        Self {
            path,
            lines: vec![String::new()],
            cursor_row: 0,
            cursor_col: 0,
            scroll_row: 0,
            scroll_col: 0,
            dirty: false,
            close_warned_dirty: false,
            mode: EditorMode::Normal,
            tag_idx: 0,
            pending_d: false,
            pending_g: false,
            cmd_buf: String::with_capacity(64),
            status_msg,
            last_was_cr: false,
            pending_esc_us: None,
            csi_state: CsiState::None,
            csi_digits: 0,
            pending_io: PendingIo::InitialLoad,
            ai_completing: false,
            window_id: None,
            win_w: 0,
            win_h: 0,
            win_focused: true,
            gui_dirty: true,
        }
    }

    fn window_title(&self) -> String {
        if self.dirty {
            format!("KlastEdit — {} *", self.path)
        } else {
            format!("KlastEdit — {}", self.path)
        }
    }

    fn sync_window_title(&self, ctx: &mut Context<'_>) {
        if let (Some(win_id), Some(comp_id)) =
            (self.window_id, ctx.lookup_actor(COMPOSITOR_ACTOR_NAME))
        {
            let _ = ctx.send(
                comp_id,
                Message::SetWindowTitle {
                    window_id: win_id,
                    title: self.window_title(),
                },
            );
        }
    }

    fn mark_dirty(&mut self, ctx: &mut Context<'_>) {
        let was_dirty = self.dirty;
        self.dirty = true;
        self.close_warned_dirty = false;
        self.gui_dirty = true;
        if !was_dirty {
            self.sync_window_title(ctx);
        }
    }

    fn char_len(s: &str) -> usize {
        s.chars().count()
    }

    fn char_to_byte_idx(s: &str, char_idx: usize) -> usize {
        s.char_indices()
            .nth(char_idx)
            .map(|(b, _)| b)
            .unwrap_or(s.len())
    }

    fn current_line_len(&self) -> usize {
        self.lines
            .get(self.cursor_row)
            .map(|l| Self::char_len(l))
            .unwrap_or(0)
    }

    fn clamp_cursor(&mut self) {
        if self.lines.is_empty() {
            self.lines.push(String::new());
        }
        if self.cursor_row >= self.lines.len() {
            self.cursor_row = self.lines.len() - 1;
        }
        let len = self.current_line_len();
        let max_col = match self.mode {
            EditorMode::Insert => len,
            EditorMode::Normal | EditorMode::Command | EditorMode::TagBar => {
                len.saturating_sub(1)
            }
        };
        if self.cursor_col > max_col {
            self.cursor_col = max_col;
        }
    }

    fn visible_text_rows(&self) -> usize {
        let body_h = self.win_h.saturating_sub(TAG_BAR_H + STATUS_BAR_H + 6);
        ((body_h / FONT_HEIGHT) as usize).max(1)
    }

    fn visible_text_cols(&self) -> usize {
        let gutter_px = 46u32;
        let body_w = self.win_w.saturating_sub(gutter_px + 10);
        ((body_w / FONT_WIDTH) as usize).max(8)
    }

    fn ensure_cursor_visible(&mut self) {
        let vis_rows = self.visible_text_rows();
        if self.cursor_row < self.scroll_row {
            self.scroll_row = self.cursor_row;
        } else if self.cursor_row >= self.scroll_row + vis_rows {
            self.scroll_row = self.cursor_row + 1 - vis_rows;
        }

        let vis_cols = self.visible_text_cols();
        if self.cursor_col < self.scroll_col {
            self.scroll_col = self.cursor_col;
        } else if self.cursor_col >= self.scroll_col + vis_cols.saturating_sub(1) {
            self.scroll_col = self.cursor_col + 2 - vis_cols.max(2);
        }
    }

    fn request_read_file(&mut self, is_reload: bool, ctx: &mut Context<'_>) {
        let Some(storage_id) = ctx.lookup_actor(STORAGE_ACTOR_NAME) else {
            self.status_msg = String::from("error: StorageActor unavailable");
            self.gui_dirty = true;
            return;
        };
        self.pending_io = if is_reload {
            PendingIo::Reload
        } else {
            PendingIo::InitialLoad
        };
        let _ = ctx.send(
            storage_id,
            Message::StorageRequest {
                reply_to: ctx.self_id(),
                cmd: StorageCmd::ReadFile {
                    path: self.path.clone(),
                },
            },
        );
    }

    fn request_save_file(&mut self, target_path: Option<String>, close_after: bool, ctx: &mut Context<'_>) {
        let Some(storage_id) = ctx.lookup_actor(STORAGE_ACTOR_NAME) else {
            self.status_msg = String::from("error: StorageActor unavailable");
            self.gui_dirty = true;
            return;
        };
        if let Some(new_p) = target_path
            && !new_p.is_empty()
        {
            self.path = new_p;
        }

        let total_cap: usize = self.lines.iter().map(|l| l.len() + 1).sum();
        let mut serialized = String::with_capacity(total_cap);
        for (i, line) in self.lines.iter().enumerate() {
            if i > 0 {
                serialized.push('\n');
            }
            serialized.push_str(line);
        }
        if !serialized.is_empty() && !serialized.ends_with('\n') {
            serialized.push('\n');
        }

        self.pending_io = PendingIo::Save { close_after };
        self.status_msg = format!("Saving '{}'...", self.path);
        self.gui_dirty = true;

        let _ = ctx.send(
            storage_id,
            Message::StorageRequest {
                reply_to: ctx.self_id(),
                cmd: StorageCmd::WriteFile {
                    path: self.path.clone(),
                    data: serialized.into_bytes(),
                    append: false,
                },
            },
        );
    }

    fn close_editor(&mut self, ctx: &mut Context<'_>) {
        if let (Some(win_id), Some(comp_id)) =
            (self.window_id.take(), ctx.lookup_actor(COMPOSITOR_ACTOR_NAME))
        {
            let _ = ctx.send(
                comp_id,
                Message::WmCommand {
                    reply_to: None,
                    action: WmAction::CloseWindow(win_id),
                },
            );
        }
        ctx.emit_console(format!("[KlastEdit] closed '{}'\nklastos> ", self.path));
        ctx.exit_self();
    }

    fn execute_tag_action(&mut self, action: TagAction, force: bool, ctx: &mut Context<'_>) {
        match action {
            TagAction::Save => {
                self.request_save_file(None, false, ctx);
            }
            TagAction::Reload => {
                self.request_read_file(true, ctx);
            }
            TagAction::Exec => {
                // Plan 9 Acme Exec: inspect current line for an Acme verb, else run buffer `wc`.
                let cur_trimmed = self
                    .lines
                    .get(self.cursor_row)
                    .map(|s| s.trim())
                    .unwrap_or("");
                let arg = match cur_trimmed {
                    "Save" | ":w" => "save",
                    "Reload" | ":e!" => "reload",
                    "Close" | ":q" => "close",
                    "sort" | "|sort" => "sort",
                    "trim" | "|trim" => "trim",
                    "upper" | "|upper" => "upper",
                    "lower" | "|lower" => "lower",
                    "ai" | "|ai" => "ai",
                    _ => "wc",
                };
                let cmd_owned = String::from(arg);
                self.run_exec_verb(&cmd_owned, ctx);
            }
            TagAction::Close => {
                if self.dirty && !force && !self.close_warned_dirty {
                    self.close_warned_dirty = true;
                    self.status_msg = String::from(
                        "Unsaved changes! Press Close again, :q! to discard, or :wq to save",
                    );
                    self.gui_dirty = true;
                } else {
                    self.close_editor(ctx);
                }
            }
        }
    }

    fn run_exec_verb(&mut self, verb: &str, ctx: &mut Context<'_>) {
        match verb.trim() {
            "" | "wc" | "stats" => {
                let line_count = self.lines.len();
                let mut words = 0usize;
                let mut bytes = 0usize;
                for l in &self.lines {
                    words += l.split_whitespace().count();
                    bytes += l.len() + 1;
                }
                self.status_msg =
                    format!("Exec wc: {line_count} lines, {words} words, {bytes} bytes");
                self.gui_dirty = true;
            }
            "sort" => {
                self.lines.sort();
                self.mark_dirty(ctx);
                self.status_msg = format!("Exec sort: sorted {} lines", self.lines.len());
            }
            "trim" => {
                for l in &mut self.lines {
                    let trimmed_len = l.trim_end().len();
                    l.truncate(trimmed_len);
                }
                self.clamp_cursor();
                self.mark_dirty(ctx);
                self.status_msg = String::from("Exec trim: stripped trailing whitespace");
            }
            "upper" => {
                if let Some(l) = self.lines.get_mut(self.cursor_row) {
                    *l = l.to_uppercase();
                    self.mark_dirty(ctx);
                    self.status_msg = String::from("Exec upper: uppercased current line");
                }
            }
            "lower" => {
                if let Some(l) = self.lines.get_mut(self.cursor_row) {
                    *l = l.to_lowercase();
                    self.mark_dirty(ctx);
                    self.status_msg = String::from("Exec lower: lowercased current line");
                }
            }
            "save" => self.request_save_file(None, false, ctx),
            "reload" => self.request_read_file(true, ctx),
            "close" => self.execute_tag_action(TagAction::Close, false, ctx),
            "ai" | "complete" => self.trigger_ai_completion(ctx),
            "wm toggle" | "toggle" => {
                if let Some(comp_id) = ctx.lookup_actor(COMPOSITOR_ACTOR_NAME) {
                    let _ = ctx.send(
                        comp_id,
                        Message::WmCommand {
                            reply_to: None,
                            action: WmAction::ToggleLayout,
                        },
                    );
                    self.status_msg = String::from("Exec: toggled KlastWM layout");
                    self.gui_dirty = true;
                }
            }
            other => {
                self.status_msg = format!(
                    "Exec: unknown verb '{other}' (try: wc, sort, trim, upper, lower, toggle)"
                );
                self.gui_dirty = true;
            }
        }
    }

    fn execute_colon_command(&mut self, raw_cmd: &str, ctx: &mut Context<'_>) {
        let cmd = raw_cmd.trim();
        if cmd.is_empty() {
            return;
        }

        // Jump to line number `:12`
        if let Ok(line_num) = cmd.parse::<usize>() {
            self.cursor_row = line_num.saturating_sub(1).min(self.lines.len() - 1);
            self.clamp_cursor();
            self.ensure_cursor_visible();
            self.status_msg = format!("Jumped to line {}", self.cursor_row + 1);
            self.gui_dirty = true;
            return;
        }

        let (verb, rest) = match cmd.split_once(char::is_whitespace) {
            Some((v, r)) => (v, r.trim()),
            None => (cmd, ""),
        };

        match verb {
            "w" | "write" | "save" | "Save" => {
                let target = if rest.is_empty() {
                    None
                } else if rest.starts_with('/') {
                    Some(String::from(rest))
                } else {
                    Some(format!("/{rest}"))
                };
                self.request_save_file(target, false, ctx);
            }
            "wq" | "wq!" | "x" => {
                let target = if rest.is_empty() {
                    None
                } else if rest.starts_with('/') {
                    Some(String::from(rest))
                } else {
                    Some(format!("/{rest}"))
                };
                self.request_save_file(target, true, ctx);
            }
            "q" | "close" | "Close" => {
                self.execute_tag_action(TagAction::Close, false, ctx);
            }
            "q!" => {
                self.execute_tag_action(TagAction::Close, true, ctx);
            }
            "e!" | "reload" | "Reload" => {
                self.execute_tag_action(TagAction::Reload, true, ctx);
            }
            "exec" | "Exec" => {
                self.run_exec_verb(rest, ctx);
            }
            "ai" | "complete" => {
                self.trigger_ai_completion(ctx);
            }
            other => {
                self.status_msg = format!(
                    "Unknown command ':{other}' (use :w, :q, :wq, :q!, :reload, :exec <verb>)"
                );
                self.gui_dirty = true;
            }
        }
    }

    fn commit_pending_esc(&mut self, ctx: &mut Context<'_>) {
        if self.pending_esc_us.take().is_some() {
            if self.ai_completing {
                self.cancel_ai_completion(ctx);
            }
            match self.mode {
                EditorMode::Insert => {
                    self.mode = EditorMode::Normal;
                    self.cursor_col = self.cursor_col.saturating_sub(1);
                    self.clamp_cursor();
                    self.status_msg.clear();
                }
                EditorMode::Command | EditorMode::TagBar => {
                    self.mode = EditorMode::Normal;
                    self.cmd_buf.clear();
                    self.status_msg.clear();
                }
                EditorMode::Normal => {
                    self.pending_d = false;
                    self.pending_g = false;
                }
            }
            self.ensure_cursor_visible();
            self.gui_dirty = true;
        }
    }

    fn move_up(&mut self, rows: usize) {
        self.cursor_row = self.cursor_row.saturating_sub(rows);
        self.clamp_cursor();
        self.ensure_cursor_visible();
        self.gui_dirty = true;
    }

    fn move_down(&mut self, rows: usize) {
        let max_row = self.lines.len().saturating_sub(1);
        self.cursor_row = (self.cursor_row + rows).min(max_row);
        self.clamp_cursor();
        self.ensure_cursor_visible();
        self.gui_dirty = true;
    }

    fn move_left(&mut self) {
        if self.mode == EditorMode::TagBar {
            self.tag_idx = (self.tag_idx + TagAction::ALL.len() - 1) % TagAction::ALL.len();
        } else {
            self.cursor_col = self.cursor_col.saturating_sub(1);
            self.ensure_cursor_visible();
        }
        self.gui_dirty = true;
    }

    fn move_right(&mut self) {
        if self.mode == EditorMode::TagBar {
            self.tag_idx = (self.tag_idx + 1) % TagAction::ALL.len();
        } else {
            let len = self.current_line_len();
            let limit = if self.mode == EditorMode::Insert {
                len
            } else {
                len.saturating_sub(1)
            };
            if self.cursor_col < limit {
                self.cursor_col += 1;
            }
            self.ensure_cursor_visible();
        }
        self.gui_dirty = true;
    }

    fn handle_rx_byte(&mut self, byte: u8, ctx: &mut Context<'_>) {
        // 1. Disambiguate ANSI CSI sequence (`\x1b[A`..`\x1b[6~`) vs standalone `Esc` (`0x1B`).
        if self.pending_esc_us.is_some() {
            if byte == b'[' || byte == b'O' {
                self.pending_esc_us = None;
                self.csi_state = CsiState::InBracket;
                self.csi_digits = 0;
                return;
            }
            // Any non-CSI byte immediately finalizes the pending `Esc` transition first!
            self.commit_pending_esc(ctx);
        }

        if self.csi_state == CsiState::InBracket {
            if byte.is_ascii_digit() {
                self.csi_digits = self
                    .csi_digits
                    .saturating_mul(10)
                    .saturating_add((byte - b'0') as u32);
                return;
            }
            if (0x40..=0x7E).contains(&byte) {
                let param = self.csi_digits;
                self.csi_state = CsiState::None;
                self.csi_digits = 0;
                match byte {
                    b'A' => self.move_up(1),
                    b'B' => self.move_down(1),
                    b'C' => self.move_right(),
                    b'D' => self.move_left(),
                    b'H' => {
                        self.cursor_col = 0;
                        self.ensure_cursor_visible();
                        self.gui_dirty = true;
                    }
                    b'F' => {
                        let len = self.current_line_len();
                        self.cursor_col = if self.mode == EditorMode::Insert {
                            len
                        } else {
                            len.saturating_sub(1)
                        };
                        self.ensure_cursor_visible();
                        self.gui_dirty = true;
                    }
                    b'~' => {
                        let page = self.visible_text_rows().saturating_sub(2).max(1);
                        if param == 5 {
                            self.move_up(page);
                        } else if param == 6 {
                            self.move_down(page);
                        } else if param == 3 {
                            self.delete_char_at_cursor(ctx);
                        }
                    }
                    _ => {}
                }
            }
            return;
        }

        if byte == 0x1B {
            self.pending_esc_us = Some(ctx.now_micros());
            return;
        }

        // Normalize CRLF -> CR
        if byte == b'\n' && self.last_was_cr {
            self.last_was_cr = false;
            return;
        }
        self.last_was_cr = byte == b'\r';

        // Direct Acme Tag Bar & AI inline-completion control chords:
        //   Ctrl+Space (0x00) = Inline KlastScript Helper AI completion at cursor
        //   Ctrl+C (0x03)     = Cancel active AI completion stream
        //   Ctrl+S (0x13) = Save, Ctrl+R (0x12) = Reload, Ctrl+E (0x05) = Exec, Ctrl+Q (0x11) = Close
        match byte {
            0x00 if self.mode == EditorMode::Normal || self.mode == EditorMode::Insert => {
                self.trigger_ai_completion(ctx);
                return;
            }
            0x03 if self.ai_completing => {
                self.cancel_ai_completion(ctx);
                return;
            }
            0x13 => {
                self.execute_tag_action(TagAction::Save, false, ctx);
                return;
            }
            0x12 => {
                self.execute_tag_action(TagAction::Reload, false, ctx);
                return;
            }
            0x05 => {
                self.execute_tag_action(TagAction::Exec, false, ctx);
                return;
            }
            0x11 => {
                self.execute_tag_action(TagAction::Close, false, ctx);
                return;
            }
            _ => {}
        }

        match self.mode {
            EditorMode::Normal => self.handle_normal_byte(byte, ctx),
            EditorMode::Insert => self.handle_insert_byte(byte, ctx),
            EditorMode::Command => self.handle_command_byte(byte, ctx),
            EditorMode::TagBar => self.handle_tagbar_byte(byte, ctx),
        }
    }

    fn delete_char_at_cursor(&mut self, ctx: &mut Context<'_>) {
        self.clamp_cursor();
        let len = self.current_line_len();
        if len == 0 {
            return;
        }
        let col = self.cursor_col.min(len - 1);
        let line = &mut self.lines[self.cursor_row];
        let start_b = Self::char_to_byte_idx(line, col);
        let end_b = Self::char_to_byte_idx(line, col + 1);
        line.replace_range(start_b..end_b, "");
        self.clamp_cursor();
        self.ensure_cursor_visible();
        self.mark_dirty(ctx);
    }

    /// Builds up to ~160 bytes of preceding editor context ending at `(cursor_row, cursor_col)`
    /// and dispatches a cooperative `Ctrl+Space` inline suggestion request to `AiActor`.
    fn trigger_ai_completion(&mut self, ctx: &mut Context<'_>) {
        let Some(ai_id) = ctx.lookup_actor(AI_ACTOR_NAME) else {
            self.status_msg = format!("error: '{AI_ACTOR_NAME}' actor not available");
            self.gui_dirty = true;
            return;
        };

        // Ensure cursor sits right at the insertion point when triggered from Normal mode.
        if self.mode == EditorMode::Normal {
            let line_len = self.current_line_len();
            if self.cursor_col < line_len {
                self.cursor_col = line_len;
            }
            self.mode = EditorMode::Insert;
        }

        let start_row = self.cursor_row.saturating_sub(7);
        let mut ctx_buf = String::with_capacity(192);
        for r in start_row..self.cursor_row {
            if let Some(line) = self.lines.get(r) {
                ctx_buf.push_str(line);
                ctx_buf.push('\n');
            }
        }
        if let Some(cur_line) = self.lines.get(self.cursor_row) {
            let b_end = Self::char_to_byte_idx(cur_line, self.cursor_col);
            ctx_buf.push_str(&cur_line[..b_end]);
        }

        if ctx_buf.len() > 160 {
            let target = ctx_buf.len() - 160;
            let cut = ctx_buf
                .char_indices()
                .map(|(i, _)| i)
                .find(|&i| i >= target)
                .unwrap_or(0);
            ctx_buf.drain(0..cut);
        }

        let prompt = if ctx_buf.trim().is_empty() {
            // Seed empty buffer with `"func "` and insert it so the user gets a full function!
            self.insert_text_at_cursor("func ", ctx);
            String::from("func ")
        } else {
            ctx_buf
        };

        match ctx.send(
            ai_id,
            Message::AiRequest {
                reply_to: ctx.self_id(),
                cmd: AiCmd::TransformerGenerate {
                    model_path: String::from(CODE_MODEL_PATH),
                    prompt,
                    max_tokens: 44,
                    temp_centi: 0,
                    seed: Some(2026_0401),
                    echo_prompt: false,
                    stop_at_block_end: true,
                },
            },
        ) {
            Ok(()) => {
                self.ai_completing = true;
                self.status_msg = String::from(
                    "AI suggesting via klastscript_helper.klastai... (Esc/Ctrl+C stops)",
                );
                self.gui_dirty = true;
            }
            Err(err) => {
                self.status_msg = format!("error: AI completion failed: {err}");
                self.gui_dirty = true;
            }
        }
    }

    fn cancel_ai_completion(&mut self, ctx: &mut Context<'_>) {
        self.ai_completing = false;
        if let Some(ai_id) = ctx.lookup_actor(AI_ACTOR_NAME) {
            let _ = ctx.send(
                ai_id,
                Message::AiRequest {
                    reply_to: ctx.self_id(),
                    cmd: AiCmd::Cancel,
                },
            );
        }
        self.status_msg = String::from("[AI suggestion stopped]");
        self.gui_dirty = true;
    }

    fn insert_text_at_cursor(&mut self, text: &str, ctx: &mut Context<'_>) {
        let mut changed = false;
        for ch in text.chars() {
            match ch {
                '\r' => {}
                '\n' => {
                    let b_idx =
                        Self::char_to_byte_idx(&self.lines[self.cursor_row], self.cursor_col);
                    let tail = self.lines[self.cursor_row].split_off(b_idx);
                    self.lines.insert(self.cursor_row + 1, tail);
                    self.cursor_row += 1;
                    self.cursor_col = 0;
                    changed = true;
                }
                c if c >= ' ' => {
                    let line = &mut self.lines[self.cursor_row];
                    let b_idx = Self::char_to_byte_idx(line, self.cursor_col);
                    line.insert(b_idx, c);
                    self.cursor_col += 1;
                    changed = true;
                }
                _ => {}
            }
        }
        if changed {
            self.ensure_cursor_visible();
            self.mark_dirty(ctx);
        }
    }

    fn handle_normal_byte(&mut self, byte: u8, ctx: &mut Context<'_>) {
        if self.pending_d {
            self.pending_d = false;
            if byte == b'd' {
                if self.lines.len() <= 1 {
                    if !self.lines[0].is_empty() {
                        self.lines[0].clear();
                        self.cursor_col = 0;
                        self.mark_dirty(ctx);
                        self.status_msg = String::from("1 line cleared");
                    }
                } else {
                    self.lines.remove(self.cursor_row);
                    self.clamp_cursor();
                    self.ensure_cursor_visible();
                    self.mark_dirty(ctx);
                    self.status_msg = String::from("1 line deleted");
                }
                self.gui_dirty = true;
                return;
            }
            self.status_msg.clear();
            self.gui_dirty = true;
        }

        if self.pending_g {
            self.pending_g = false;
            if byte == b'g' {
                self.cursor_row = 0;
                self.clamp_cursor();
                self.ensure_cursor_visible();
                self.gui_dirty = true;
                return;
            }
        }

        match byte {
            b'h' => self.move_left(),
            b'j' => self.move_down(1),
            b'k' => self.move_up(1),
            b'l' => self.move_right(),
            b'0' => {
                self.cursor_col = 0;
                self.ensure_cursor_visible();
                self.gui_dirty = true;
            }
            b'$' => {
                self.cursor_col = self.current_line_len().saturating_sub(1);
                self.ensure_cursor_visible();
                self.gui_dirty = true;
            }
            b'g' => {
                self.pending_g = true;
            }
            b'G' => {
                self.cursor_row = self.lines.len().saturating_sub(1);
                self.clamp_cursor();
                self.ensure_cursor_visible();
                self.gui_dirty = true;
            }
            b'i' => {
                self.mode = EditorMode::Insert;
                self.status_msg = String::from("-- INSERT -- (Esc to return to Normal Mode)");
                self.gui_dirty = true;
            }
            b'I' => {
                self.cursor_col = 0;
                self.mode = EditorMode::Insert;
                self.ensure_cursor_visible();
                self.status_msg = String::from("-- INSERT --");
                self.gui_dirty = true;
            }
            b'a' => {
                let len = self.current_line_len();
                self.mode = EditorMode::Insert;
                if self.cursor_col < len {
                    self.cursor_col += 1;
                }
                self.ensure_cursor_visible();
                self.status_msg = String::from("-- INSERT -- (Esc to return to Normal Mode)");
                self.gui_dirty = true;
            }
            b'A' => {
                self.mode = EditorMode::Insert;
                self.cursor_col = self.current_line_len();
                self.ensure_cursor_visible();
                self.status_msg = String::from("-- INSERT --");
                self.gui_dirty = true;
            }
            b'o' => {
                let insert_at = (self.cursor_row + 1).min(self.lines.len());
                self.lines.insert(insert_at, String::new());
                self.cursor_row = insert_at;
                self.cursor_col = 0;
                self.mode = EditorMode::Insert;
                self.ensure_cursor_visible();
                self.mark_dirty(ctx);
                self.status_msg = String::from("-- INSERT --");
            }
            b'O' => {
                self.lines.insert(self.cursor_row, String::new());
                self.cursor_col = 0;
                self.mode = EditorMode::Insert;
                self.ensure_cursor_visible();
                self.mark_dirty(ctx);
                self.status_msg = String::from("-- INSERT --");
            }
            b'x' => {
                self.delete_char_at_cursor(ctx);
            }
            b'd' => {
                self.pending_d = true;
                self.status_msg = String::from("d... (press 'd' again to delete line)");
                self.gui_dirty = true;
            }
            b':' => {
                self.mode = EditorMode::Command;
                self.cmd_buf.clear();
                self.gui_dirty = true;
            }
            b'\t' => {
                self.mode = EditorMode::TagBar;
                self.status_msg = String::from(
                    "Acme Tag Bar focused: h/l or Tab to select, Enter to run, Esc to cancel",
                );
                self.gui_dirty = true;
            }
            _ => {}
        }
    }

    fn handle_tagbar_byte(&mut self, byte: u8, ctx: &mut Context<'_>) {
        match byte {
            b'\t' | b'l' => self.move_right(),
            b'h' => self.move_left(),
            b'\r' | b'\n' | b' ' => {
                let action = TagAction::ALL[self.tag_idx];
                self.mode = EditorMode::Normal;
                self.gui_dirty = true;
                self.execute_tag_action(action, false, ctx);
            }
            b'q' => {
                self.mode = EditorMode::Normal;
                self.status_msg.clear();
                self.gui_dirty = true;
            }
            _ => {}
        }
    }

    fn handle_insert_byte(&mut self, byte: u8, ctx: &mut Context<'_>) {
        match byte {
            b'\r' | b'\n' => {
                let byte_idx =
                    Self::char_to_byte_idx(&self.lines[self.cursor_row], self.cursor_col);
                let tail = self.lines[self.cursor_row].split_off(byte_idx);
                self.lines.insert(self.cursor_row + 1, tail);
                self.cursor_row += 1;
                self.cursor_col = 0;
                self.ensure_cursor_visible();
                self.mark_dirty(ctx);
            }
            0x08 | 0x7F => {
                if self.cursor_col > 0 {
                    let line = &mut self.lines[self.cursor_row];
                    let start_b = Self::char_to_byte_idx(line, self.cursor_col - 1);
                    let end_b = Self::char_to_byte_idx(line, self.cursor_col);
                    line.replace_range(start_b..end_b, "");
                    self.cursor_col -= 1;
                    self.ensure_cursor_visible();
                    self.mark_dirty(ctx);
                } else if self.cursor_row > 0 {
                    let cur_tail = self.lines.remove(self.cursor_row);
                    self.cursor_row -= 1;
                    let prev_char_len = Self::char_len(&self.lines[self.cursor_row]);
                    self.lines[self.cursor_row].push_str(&cur_tail);
                    self.cursor_col = prev_char_len;
                    self.ensure_cursor_visible();
                    self.mark_dirty(ctx);
                }
            }
            b'\t' => {
                let line = &mut self.lines[self.cursor_row];
                let b_idx = Self::char_to_byte_idx(line, self.cursor_col);
                line.insert_str(b_idx, "    ");
                self.cursor_col += 4;
                self.ensure_cursor_visible();
                self.mark_dirty(ctx);
            }
            0x20..=0x7E => {
                let line = &mut self.lines[self.cursor_row];
                let b_idx = Self::char_to_byte_idx(line, self.cursor_col);
                line.insert(b_idx, byte as char);
                self.cursor_col += 1;
                self.ensure_cursor_visible();
                self.mark_dirty(ctx);
            }
            _ => {}
        }
    }

    fn handle_command_byte(&mut self, byte: u8, ctx: &mut Context<'_>) {
        match byte {
            b'\r' | b'\n' => {
                let cmd = self.cmd_buf.clone();
                self.cmd_buf.clear();
                self.mode = EditorMode::Normal;
                self.clamp_cursor();
                self.gui_dirty = true;
                self.execute_colon_command(&cmd, ctx);
            }
            0x08 | 0x7F => {
                if self.cmd_buf.pop().is_none() {
                    self.mode = EditorMode::Normal;
                }
                self.gui_dirty = true;
            }
            0x03 => {
                self.cmd_buf.clear();
                self.mode = EditorMode::Normal;
                self.status_msg.clear();
                self.gui_dirty = true;
            }
            0x20..=0x7E if self.cmd_buf.len() < 96 => {
                self.cmd_buf.push(byte as char);
                self.gui_dirty = true;
            }
            _ => {}
        }
    }

    fn flush_gui_if_dirty(&mut self, ctx: &mut Context<'_>) {
        if !self.gui_dirty {
            return;
        }
        let (Some(win_id), Some(comp_id)) =
            (self.window_id, ctx.lookup_actor(COMPOSITOR_ACTOR_NAME))
        else {
            return;
        };
        if self.win_w < 96 || self.win_h < 64 {
            return;
        }

        let w = self.win_w;
        let h = self.win_h;
        let max_cols = (w / FONT_WIDTH).max(16) as usize;
        let mut dl = DrawList::with_capacity(64);
        dl.clear(ED_BG);

        // 1. Plan 9 Acme-inspired Top Tag Bar (`[ Save | Reload | Exec | Close ]`)
        dl.fill_rect(Rect::new(0, 0, w, TAG_BAR_H), ACME_TAG_BG);
        dl.fill_rect(Rect::new(0, TAG_BAR_H - 2, w, 2), ACME_TAG_BORDER);

        // Render `[ Save | Reload | Exec | Close ]` right-aligned inside the Acme tag bar
        let tag_cluster_chars = 31u32; // `[ Save | Reload | Exec | Close ]` = 32 chars
        let tag_cluster_w = (tag_cluster_chars + 1) * FONT_WIDTH;
        let buttons_start_x = w.saturating_sub(tag_cluster_w + 8);

        // Left side of Acme tag bar: file path + dirty `*` pill
        let max_path_chars = ((buttons_start_x.saturating_sub(36)) / FONT_WIDTH).max(6) as usize;
        let shown_path: String = self.path.chars().take(max_path_chars).collect();
        dl.draw_text(8, 4, shown_path.clone(), ACME_TAG_FG, None);
        let after_path_x = 8 + (shown_path.chars().count() as u32) * FONT_WIDTH + 6;
        if self.dirty && after_path_x + 26 < buttons_start_x {
            dl.fill_rect(Rect::new(after_path_x, 3, 24, 17), ACME_TAG_DIRTY_BG);
            dl.draw_text(after_path_x + 4, 4, " * ", ED_TEXT_BRIGHT, None);
        }

        // Render Acme tag buttons with live highlight when `EditorMode::TagBar` is active
        if w > tag_cluster_w + 24 {
            let mut bx = buttons_start_x;
            dl.draw_text(bx, 4, "[", ACME_TAG_MUTED, None);
            bx += FONT_WIDTH;
            for (idx, act) in TagAction::ALL.iter().enumerate() {
                if idx > 0 {
                    dl.draw_text(bx, 4, "|", ACME_TAG_MUTED, None);
                    bx += FONT_WIDTH;
                }
                let seg = format!(" {} ", act.label());
                let seg_w = (seg.len() as u32) * FONT_WIDTH;
                let selected = self.mode == EditorMode::TagBar && self.tag_idx == idx;
                if selected {
                    dl.fill_rect(Rect::new(bx, 2, seg_w, 19), ACME_TAG_BTN_ACTIVE_BG);
                    dl.draw_text(bx, 4, seg, ACME_TAG_BTN_ACTIVE_FG, None);
                } else {
                    dl.draw_text(bx, 4, seg, ACME_TAG_FG, None);
                }
                bx += seg_w;
            }
            dl.draw_text(bx, 4, "]", ACME_TAG_MUTED, None);
        }

        // 2. Line-number gutter & main buffer viewport
        let gutter_w = 44u32;
        let body_y = TAG_BAR_H;
        let body_h = h.saturating_sub(TAG_BAR_H + STATUS_BAR_H);
        dl.fill_rect(Rect::new(0, body_y, gutter_w, body_h), ED_GUTTER_BG);
        dl.fill_rect(Rect::new(gutter_w, body_y, 1, body_h), ED_STATUS_BORDER);

        let vis_rows = self.visible_text_rows();
        let vis_cols = self.visible_text_cols();
        let text_x = gutter_w + 6;

        for row_off in 0..vis_rows {
            let doc_row = self.scroll_row + row_off;
            let ry = body_y + 3 + (row_off as u32) * FONT_HEIGHT;
            if ry + FONT_HEIGHT > body_y + body_h {
                break;
            }

            if doc_row < self.lines.len() {
                let is_cur = doc_row == self.cursor_row;
                if is_cur {
                    dl.fill_rect(
                        Rect::new(gutter_w + 1, ry, w.saturating_sub(gutter_w + 1), FONT_HEIGHT),
                        ED_CURLINE_BG,
                    );
                }

                let num_str = format!("{:>4}", doc_row + 1);
                let num_fg = if is_cur {
                    ED_GUTTER_CUR_FG
                } else {
                    ED_GUTTER_FG
                };
                dl.draw_text(4, ry, num_str, num_fg, None);

                let visible_slice: String = self.lines[doc_row]
                    .chars()
                    .skip(self.scroll_col)
                    .take(vis_cols)
                    .collect();
                if !visible_slice.is_empty() {
                    dl.draw_text(text_x, ry, visible_slice, ED_TEXT_FG, None);
                }

                // Render cursor cell on the active row
                if is_cur && self.cursor_col >= self.scroll_col {
                    let rel_col = self.cursor_col - self.scroll_col;
                    if rel_col < vis_cols {
                        let cx = text_x + (rel_col as u32) * FONT_WIDTH;
                        let ch_under = self.lines[doc_row]
                            .chars()
                            .nth(self.cursor_col)
                            .unwrap_or(' ');
                        if self.win_focused {
                            let cur_bg = if self.mode == EditorMode::Insert {
                                ED_CURSOR_INSERT_BG
                            } else {
                                ED_CURSOR_NORMAL_BG
                            };
                            let mut cell = String::with_capacity(4);
                            cell.push(ch_under);
                            dl.draw_text(cx, ry, cell, ED_CURSOR_FG, Some(cur_bg));
                        } else {
                            dl.draw_border(
                                Rect::new(cx, ry, FONT_WIDTH, FONT_HEIGHT),
                                ED_GUTTER_CUR_FG,
                            );
                        }
                    }
                }
            } else {
                dl.draw_text(12, ry, "~", ED_TILDE_FG, None);
            }
        }

        // 3. Bottom Mode & `:command` Status Bar
        let status_y = h.saturating_sub(STATUS_BAR_H);
        dl.fill_rect(Rect::new(0, status_y, w, STATUS_BAR_H), ED_STATUS_BG);
        dl.fill_rect(Rect::new(0, status_y, w, 1), ED_STATUS_BORDER);

        let (badge_str, badge_bg) = match self.mode {
            EditorMode::Normal => (" NORMAL ", ED_MODE_NORMAL_BG),
            EditorMode::Insert => (" INSERT ", ED_MODE_INSERT_BG),
            EditorMode::Command => (" COMMAND ", ED_MODE_CMD_BG),
            EditorMode::TagBar => (" ACME TAG ", ED_MODE_TAG_BG),
        };
        let badge_w = (badge_str.len() as u32) * FONT_WIDTH;
        dl.fill_rect(Rect::new(0, status_y + 1, badge_w, STATUS_BAR_H - 1), badge_bg);
        dl.draw_text(0, status_y + 3, badge_str, ED_TEXT_BRIGHT, None);

        // Right-aligned cursor coordinates
        let pos_str = format!(
            "Ln {}/{}, Col {}",
            self.cursor_row + 1,
            self.lines.len(),
            self.cursor_col + 1
        );
        let pos_w = (pos_str.len() as u32) * FONT_WIDTH;
        let pos_x = w.saturating_sub(pos_w + 8);
        if pos_x > badge_w + 24 {
            dl.draw_text(pos_x, status_y + 3, pos_str, ACME_TAG_BORDER, None);
        }

        // Center message or `:command` prompt
        let mid_x = badge_w + 8;
        let avail_px = pos_x.saturating_sub(mid_x + 8);
        let avail_cols = (avail_px / FONT_WIDTH).min(max_cols as u32) as usize;
        if avail_cols > 4 {
            if self.mode == EditorMode::Command {
                let prompt_line = format!(":{}█", self.cmd_buf);
                let clipped: String = prompt_line.chars().take(avail_cols).collect();
                dl.draw_text(mid_x, status_y + 3, clipped, ED_TEXT_BRIGHT, None);
            } else if !self.status_msg.is_empty() {
                let clipped: String = self.status_msg.chars().take(avail_cols).collect();
                let fg = if self.status_msg.starts_with("Unsaved")
                    || self.status_msg.starts_with("Unknown")
                    || self.status_msg.starts_with("error:")
                {
                    ED_TEXT_WARN
                } else {
                    ED_TEXT_FG
                };
                dl.draw_text(mid_x, status_y + 3, clipped, fg, None);
            }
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
}

impl Actor for KlastEditActor {
    fn name(&self) -> &'static str {
        EDITOR_ACTOR_NAME
    }

    fn handle(&mut self, msg: Message, ctx: &mut Context<'_>) {
        match msg {
            Message::Bootstrap => {
                if let Some(comp_id) = ctx.lookup_actor(COMPOSITOR_ACTOR_NAME) {
                    let _ = ctx.send(
                        comp_id,
                        Message::CreateWindow {
                            owner: ctx.self_id(),
                            title: self.window_title(),
                            accepts_input: true,
                        },
                    );
                }
                self.request_read_file(false, ctx);
            }

            Message::Tick { .. } => {
                if let Some(esc_us) = self.pending_esc_us
                    && ctx.now_micros().wrapping_sub(esc_us) >= ESC_DISAMBIG_US
                {
                    self.commit_pending_esc(ctx);
                }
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
                self.win_focused = focused;
                self.sync_window_title(ctx);
                self.ensure_cursor_visible();
                self.gui_dirty = true;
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
                    self.win_focused = focused;
                    self.ensure_cursor_visible();
                    self.gui_dirty = true;
                }
            }

            Message::WindowClosed { window_id } => {
                if self.window_id == Some(window_id) {
                    self.window_id = None;
                    ctx.emit_console(format!("[KlastEdit] closed '{}'\nklastos> ", self.path));
                    ctx.exit_self();
                }
            }

            Message::StorageResponse(event) => {
                let io_kind = self.pending_io;
                self.pending_io = PendingIo::None;
                match event {
                    StorageEvent::FileData { data, .. } => {
                        let decoded = core::str::from_utf8(&data).unwrap_or("");
                        let mut parsed: Vec<String> = decoded
                            .split('\n')
                            .map(|l| String::from(l.trim_end_matches('\r')))
                            .collect();
                        if parsed.len() > 1 && parsed.last().is_some_and(|s| s.is_empty()) {
                            parsed.pop();
                        }
                        if parsed.is_empty() {
                            parsed.push(String::new());
                        }
                        let line_cnt = parsed.len();
                        self.lines = parsed;
                        self.dirty = false;
                        self.close_warned_dirty = false;
                        self.cursor_row = 0;
                        self.cursor_col = 0;
                        self.scroll_row = 0;
                        self.scroll_col = 0;
                        self.sync_window_title(ctx);
                        let verb = if io_kind == PendingIo::Reload {
                            "Reloaded"
                        } else {
                            "Loaded"
                        };
                        self.status_msg = format!(
                            "{verb} '{}' ({}L, {}B) | i: Insert | Ctrl+Space: AI | Tab: Tag | :wq",
                            self.path,
                            line_cnt,
                            data.len()
                        );
                        self.gui_dirty = true;
                        ctx.emit_console(format!(
                            "[KlastEdit] {} '{}' ({} lines, {} bytes)\n",
                            verb.to_ascii_lowercase(),
                            self.path,
                            line_cnt,
                            data.len()
                        ));
                    }

                    StorageEvent::Ok { message } => {
                        self.dirty = false;
                        self.close_warned_dirty = false;
                        self.sync_window_title(ctx);
                        self.status_msg = format!("Saved: {message}");
                        self.gui_dirty = true;
                        ctx.emit_console(format!("[KlastEdit] {message}\n"));
                        if matches!(io_kind, PendingIo::Save { close_after: true }) {
                            self.close_editor(ctx);
                            return;
                        }
                    }

                    StorageEvent::Error { message } => {
                        if io_kind == PendingIo::InitialLoad {
                            self.lines = vec![String::new()];
                            self.dirty = false;
                            self.status_msg = format!(
                                "'{}' [New File] | i: Insert | Ctrl+Space: AI | Tab: Tag | :wq",
                                self.path
                            );
                            ctx.emit_console(format!(
                                "[KlastEdit] '{}' [New File]\n",
                                self.path
                            ));
                        } else {
                            self.status_msg = format!("error: {message}");
                            ctx.emit_console(format!("[KlastEdit] error: {message}\n"));
                        }
                        self.gui_dirty = true;
                    }

                    StorageEvent::DirListing { .. }
                    | StorageEvent::BlobChunk { .. }
                    | StorageEvent::BlobError { .. }
                    | StorageEvent::Flushed { .. } => {}
                }
            }

            Message::AiResponse(ev) => match ev {
                AiEvent::StreamChunk { text } => {
                    if self.ai_completing && !text.is_empty() {
                        self.insert_text_at_cursor(&text, ctx);
                    }
                }
                AiEvent::StreamFinished { summary } => {
                    self.ai_completing = false;
                    self.status_msg = format!("{summary} | Ctrl+Space: more | :wq: Save&Quit");
                    self.gui_dirty = true;
                }
                AiEvent::Error { message } => {
                    self.ai_completing = false;
                    self.status_msg = format!("error: AI: {message}");
                    self.gui_dirty = true;
                }
                AiEvent::ModelInfo { .. } => {}
            },

            Message::SerialRx(byte) => {
                self.handle_rx_byte(byte, ctx);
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

            Message::ConsoleWrite(_)
            | Message::Pong { .. }
            | Message::QueryTelemetry { .. }
            | Message::TelemetryResponse { .. }
            | Message::KernelStatsSnapshot { .. }
            | Message::CreateWindow { .. }
            | Message::SetWindowTitle { .. }
            | Message::SubmitDrawList { .. }
            | Message::WmCommand { .. }
            | Message::WmResponse { .. }
            | Message::WmQueryState { .. }
            | Message::WmStateResponse { .. }
            | Message::NetQueryStatus { .. }
            | Message::NetStatusResponse(_)
            | Message::NetSetEpoch { .. }
            | Message::NetSyncNtp { .. }
            | Message::NetIcmpPing { .. }
            | Message::NetCommandResponse { .. }
            | Message::HttpFetchRequest { .. }
            | Message::HttpFetchResponse { .. }
            | Message::StorageRequest { .. }
            | Message::StoragePumpBlob
            | Message::FirmwareQueryStatus { .. } => {}

            Message::SystemControl(klastos_kernel::SystemCmd::PrepareShutdown) => {
                if let Some(win_id) = self.window_id.take()
                    && let Some(comp_id) = ctx.lookup_actor(COMPOSITOR_ACTOR_NAME)
                {
                    let _ = ctx.send(
                        comp_id,
                        Message::WmCommand {
                            reply_to: None,
                            action: WmAction::CloseWindow(win_id),
                        },
                    );
                }
                ctx.exit_self();
                return;
            }

            Message::TerminateActor { reply_to, reason } => {
                if let Some(win_id) = self.window_id.take()
                    && let Some(comp_id) = ctx.lookup_actor(COMPOSITOR_ACTOR_NAME)
                {
                    let _ = ctx.send(
                        comp_id,
                        Message::WmCommand {
                            reply_to: None,
                            action: WmAction::CloseWindow(win_id),
                        },
                    );
                }
                if let Some(req) = reply_to {
                    let _ = ctx.send(
                        req,
                        Message::ScriptExited {
                            from: ctx.self_id(),
                            summary: Some(format!(
                                "[killed {} (KlastEdit) — {reason}]\n",
                                ctx.self_id()
                            )),
                        },
                    );
                }
                ctx.exit_self();
                return;
            }

            _ => {}
        }

        self.flush_gui_if_dirty(ctx);
    }
}
