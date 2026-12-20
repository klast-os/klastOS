// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! [`TagBar`]: the editable Plan 9 Acme-style tag bar model (`REQ-UI-02`/`REQ-UI-03`).
//!
//! Tag text format: `<path_or_dir><dirty_square> [system_builtins] | [user_scratchpad]`
//! - Left of the first `|`: buffer label, the square dirty indicator (`□` clean,
//!   `■` dirty) and the system builtins, rebuilt on every `Get`/`Put` refresh and
//!   tailored by buffer kind:
//!   - file:       `<path>□ Del Snarf Get`, default right ` Put Undo Redo Look`
//!   - dirty file: `<path>■ Del Snarf Get`, default right ` Put Undo Redo Look`
//!   - directory:  `<dir>/□ Del Snarf Get`, default right ` `
//!   - `+Errors`:  `<dir>/+Errors□ Del Snarf`, default right ` `
//! - Right of the first `|`: user scratchpad, preserved verbatim across refreshes.
//!
//! [`TagBar::working_dir`] derives the parent directory from the path before the first
//! whitespace in the tag (`REQ-SH-01`).

use alloc::format;
use alloc::string::String;

use super::buffer::Buffer;
use super::field::TextField;

/// Hollow square dirty indicator (clean buffer).
pub const CLEAN_SQUARE: char = '□';
/// Filled square dirty indicator (`is_dirty() == true`).
pub const DIRTY_SQUARE: char = '■';

/// Kind of buffer a [`TagBar`] is attached to; selects the system builtins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BufferKind {
    /// Untitled `New` buffer.
    Untitled,
    /// Regular file buffer.
    File,
    /// Directory listing buffer (`<dir>/`).
    Directory,
    /// `+Errors` buffer (`<dir>/+Errors`).
    Errors,
}

impl BufferKind {
    /// Derives the kind from a [`Buffer`]'s metadata.
    pub fn from_buffer(b: &Buffer) -> Self {
        if b.is_errors_buf() {
            Self::Errors
        } else if b.is_directory() {
            Self::Directory
        } else if b.path().is_none() {
            Self::Untitled
        } else {
            Self::File
        }
    }

    /// System builtin commands placed on the left of `|`.
    pub const fn left_commands(self) -> &'static str {
        match self {
            Self::Untitled | Self::File | Self::Directory => "Del Snarf Get",
            Self::Errors => "Del Snarf",
        }
    }

    /// Default user scratchpad placed right of `|` on first construction.
    pub const fn default_right(self) -> &'static str {
        match self {
            Self::Untitled | Self::File => " Put Undo Redo Look",
            Self::Directory | Self::Errors => " ",
        }
    }
}

/// Builds the left side of the tag (everything before the first `|`).
pub fn build_left(label: &str, kind: BufferKind, dirty: bool) -> String {
    let sq = if dirty { DIRTY_SQUARE } else { CLEAN_SQUARE };
    format!("{label}{sq} {}", kind.left_commands())
}

/// Builds a full initial tag line: `<left> |<default_right>`.
pub fn build_tag_text(label: &str, kind: BufferKind, dirty: bool) -> String {
    format!("{} |{}", build_left(label, kind, dirty), kind.default_right())
}

/// Editable tag bar of one editor window: a [`TextField`] with its own `dot` and undo
/// history, split at the first `|` into the system left side and the user scratchpad.
#[derive(Debug, Clone)]
pub struct TagBar {
    /// The editable tag text with its own selection and undo history.
    pub field: TextField,
}

impl TagBar {
    /// Creates the initial tag for a buffer: system builtins on the left of `|`, the
    /// kind's default scratchpad on the right.
    pub fn for_buffer(label: &str, kind: BufferKind, dirty: bool) -> Self {
        Self {
            field: TextField::with_text(&build_tag_text(label, kind, dirty)),
        }
    }

    /// Creates the initial tag attached to a [`Buffer`].
    pub fn for_buffer_model(buf: &Buffer) -> Self {
        Self::for_buffer(buf.path_label(), BufferKind::from_buffer(buf), buf.is_dirty())
    }

    /// Byte offset of the first `|` in the tag text, if any (`|` is ASCII, so the
    /// byte offset is always a valid UTF-8 char boundary).
    pub fn split_pos(&self) -> Option<usize> {
        self.field.gap_text().find_byte(b'|')
    }

    /// Left side of the tag (before the first `|`), with the whitespace directly
    /// preceding the `|` trimmed; the whole text when no `|` exists.
    pub fn left(&self) -> String {
        let raw = match self.split_pos() {
            Some(p) => self.field.text_range(0, p),
            None => self.field.text(),
        };
        let trimmed = raw.trim_end();
        String::from(trimmed)
    }

    /// User scratchpad right of the first `|` (empty when no `|` exists).
    pub fn right(&self) -> String {
        match self.split_pos() {
            Some(p) => self.field.text_range(p + 1, self.field.len()),
            None => String::new(),
        }
    }

    /// Rebuilds the system left side for `label`/`kind`/`dirty` while preserving the
    /// user scratchpad right of `|`, the user's tag selection (`dot`), and user tag
    /// undo/redo history without recording fake system undo entries.
    pub fn refresh(&mut self, label: &str, kind: BufferKind, dirty: bool) {
        let new_left = build_left(label, kind, dirty);
        match self.split_pos() {
            // Replace only the raw left side (including the space before `|`); the
            // `|` and everything right of it stay untouched.
            Some(p) => {
                let repl = format!("{new_left} ");
                self.field.replace_untracked(0, p, &repl);
            }
            None => {
                let prefix = format!("{new_left} |");
                self.field.replace_untracked(0, 0, &prefix);
            }
        }
    }

    /// Refreshes the left side from a [`Buffer`]'s current state.
    pub fn refresh_from_buffer(&mut self, buf: &Buffer) {
        self.refresh(buf.path_label(), BufferKind::from_buffer(buf), buf.is_dirty());
    }

    /// Derives the working directory from the path before the first whitespace or
    /// dirty-square indicator in the tag (`REQ-SH-01`): the parent directory of that
    /// path token, keeping the trailing `/`. Returns `None` when the token contains
    /// no `/` (e.g. `New`).
    pub fn working_dir(&self) -> Option<String> {
        let text = self.field.text();
        let trimmed = text.trim_start();
        let end = trimmed
            .find(|c: char| c.is_whitespace() || c == DIRTY_SQUARE || c == CLEAN_SQUARE)
            .unwrap_or(trimmed.len());
        let tok = &trimmed[..end];
        let idx = tok.rfind('/')?;
        Some(String::from(&tok[..=idx]))
    }
}
