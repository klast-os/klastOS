// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! # `klastedit` — pure `#![no_std]` + `alloc` editing core for `KlastEdit`
//!
//! Phase 1 (MVP) of the Acme-inspired editor specification. This module holds **all
//! core editing logic** — buffer model, undo/redo, snarf clipboard, editable tag bar and
//! focus zones — with **no framebuffer, window, or actor dependencies**. Window
//! tiling/placement is deliberately left to `klastwm-core` inside `CompositorActor`
//! (`REQ-KLAST-01` Option A): `KlastEditActor` only requests a window and submits
//! `DrawList`s; it never computes geometry itself.
//!
//! - [`Buffer`] (`REQ-BUF-01`): UTF-8 gap-buffer model with `path`, `is_directory`,
//!   `is_errors_buf`, `rev`/`saved_rev` (`is_dirty()`), and an FNV-1a `disk_stamp` for
//!   external-change detection on `Get`/`Put`.
//! - [`UndoStack`]/[`TextField`] (`REQ-BUF-03`): transactional undo/redo of compact
//!   deltas, grouped for consecutive single-character typing, restoring valid
//!   cursor/selection ranges.
//! - [`TagBar`] + [`FocusZone`] (`REQ-UI-02`/`REQ-UI-03`): editable tag bar
//!   `<path_or_dir> [system_builtins] | [user_scratchpad]` next to the editable body,
//!   each with its own `dot`; `working_dir()` serves `REQ-SH-01`.
//! - [`SnarfBuffer`] + [`EditorManager`]: global clipboard shared by all open editor
//!   windows; [`EditCommand`] (`Cut`/`Snarf`/`Paste`/`Undo`/`Redo`, `REQ-CMD-02`)
//!   runs on whichever zone has focus.

pub mod buffer;
pub mod field;
pub mod gap;
pub mod snarf;
pub mod tag;
pub mod undo;

#[cfg(test)]
mod tests;

pub use buffer::{Buffer, UNTITLED_LABEL};
pub use field::TextField;
pub use gap::{disk_stamp, fnv1a64, GapText, FNV1A64_OFFSET_BASIS, FNV1A64_PRIME};
pub use snarf::SnarfBuffer;
pub use tag::{build_left, build_tag_text, BufferKind, TagBar, CLEAN_SQUARE, DIRTY_SQUARE};
pub use undo::{Delta, UndoStack, DEFAULT_MAX_UNDO_ENTRIES};

use alloc::vec::Vec;

/// Which editable field of an [`EditView`] currently has focus (`REQ-UI-02`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusZone {
    /// The Acme tag bar (top line of the window).
    Tag,
    /// The main body text.
    Body,
}

/// Editor commands (`REQ-CMD-02`), executed on the focused zone of a view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditCommand {
    /// Delete the selection of the focused zone into the global snarf buffer.
    Cut,
    /// Copy the selection of the focused zone into the global snarf buffer.
    Snarf,
    /// Insert the global snarf buffer at the selection of the focused zone.
    Paste,
    /// Undo the last transaction of the focused zone.
    Undo,
    /// Redo the last undone transaction of the focused zone.
    Redo,
}

/// One editor window view: an editable [`TagBar`] and body [`Buffer`], each with its
/// own `dot`, plus the [`FocusZone`] that receives editing commands.
#[derive(Debug, Clone)]
pub struct EditView {
    /// Editable tag bar (its `field.dot` is the tag selection).
    pub tag: TagBar,
    /// Body buffer (its `field.dot` is the body selection).
    pub body: Buffer,
    /// Zone that receives [`EditCommand`]s.
    pub active_zone: FocusZone,
}

impl EditView {
    /// Creates a view for `body` with a matching initial tag and `Body` focus.
    pub fn new(body: Buffer) -> Self {
        let tag = TagBar::for_buffer_model(&body);
        Self {
            tag,
            body,
            active_zone: FocusZone::Body,
        }
    }

    /// Moves focus between the `Tag` and `Body` zones.
    pub fn set_zone(&mut self, zone: FocusZone) {
        self.active_zone = zone;
    }

    /// The field of the currently focused zone.
    pub fn active_field(&self) -> &TextField {
        match self.active_zone {
            FocusZone::Tag => &self.tag.field,
            FocusZone::Body => &self.body.field,
        }
    }

    /// Mutable field of the currently focused zone.
    pub fn active_field_mut(&mut self) -> &mut TextField {
        match self.active_zone {
            FocusZone::Tag => &mut self.tag.field,
            FocusZone::Body => &mut self.body.field,
        }
    }

    /// Rebuilds the tag's system left side from the body state (dirty square etc.),
    /// preserving the user scratchpad right of `|`.
    pub fn sync_tag(&mut self) {
        self.tag.refresh_from_buffer(&self.body);
    }

    /// Runs `cmd` on the focused zone, using the shared `snarf` clipboard
    /// (`REQ-CMD-02`). Empty selections on `Cut`/`Snarf` leave `snarf` untouched;
    /// after a mutating body command the tag left side is re-synced (dirty square).
    pub fn execute(&mut self, cmd: EditCommand, snarf: &mut SnarfBuffer) {
        match cmd {
            EditCommand::Cut => {
                let f = self.active_field_mut();
                let (s, e) = f.dot();
                if s < e {
                    let removed = f.delete_range(s, e);
                    snarf.set(&removed);
                }
            }
            EditCommand::Snarf => {
                let f = self.active_field();
                let (s, e) = f.dot();
                if s < e {
                    let text = f.text_range(s, e);
                    snarf.set(&text);
                }
            }
            EditCommand::Paste => {
                let text = snarf.get();
                let f = self.active_field_mut();
                let (s, e) = f.dot();
                f.replace_range(s, e, text);
            }
            EditCommand::Undo => {
                self.active_field_mut().undo();
            }
            EditCommand::Redo => {
                self.active_field_mut().redo();
            }
        }
        if self.active_zone == FocusZone::Body && !matches!(cmd, EditCommand::Snarf) {
            self.sync_tag();
        }
    }
}

/// Editor manager: owns the global [`SnarfBuffer`] and all open [`EditView`]s, so
/// `Cut`/`Snarf`/`Paste` work seamlessly across every open `KlastEdit` window and
/// between `Tag` and `Body` zones. View IDs returned by [`EditorManager::open`] are
/// monotonically assigned stable handles that remain valid when other views close;
/// the actor layer maps those IDs to `klastos_kernel::WindowId`s.
#[derive(Debug, Default)]
pub struct EditorManager {
    snarf: SnarfBuffer,
    views: Vec<(usize, EditView)>,
    next_id: usize,
}

impl EditorManager {
    /// Creates an empty manager with an empty global snarf buffer.
    pub fn new() -> Self {
        Self::default()
    }

    /// The global shared snarf buffer.
    pub fn snarf(&self) -> &SnarfBuffer {
        &self.snarf
    }

    /// Mutable access to the global shared snarf buffer.
    pub fn snarf_mut(&mut self) -> &mut SnarfBuffer {
        &mut self.snarf
    }

    /// Number of open editor views.
    pub fn len(&self) -> usize {
        self.views.len()
    }

    /// Returns `true` when no editor window is open.
    pub fn is_empty(&self) -> bool {
        self.views.is_empty()
    }

    /// Iterates over all open `(view_id, &EditView)` pairs in open order.
    pub fn views(&self) -> impl Iterator<Item = (usize, &EditView)> {
        self.views.iter().map(|(id, v)| (*id, v))
    }

    /// Opens a view for `body` and returns its stable view ID.
    pub fn open(&mut self, body: Buffer) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        self.views.push((id, EditView::new(body)));
        id
    }

    /// Opens a file buffer for `path`; returns its stable view ID.
    pub fn open_file(&mut self, path: &str) -> usize {
        self.open(Buffer::file(path))
    }

    /// Opens an untitled `New` buffer; returns its stable view ID.
    pub fn open_untitled(&mut self) -> usize {
        self.open(Buffer::untitled())
    }

    /// Opens a directory-listing buffer for `path`; returns its stable view ID.
    pub fn open_directory(&mut self, path: &str) -> usize {
        self.open(Buffer::directory(path))
    }

    /// Opens the `+Errors` buffer for directory `dir`; returns its stable view ID.
    pub fn open_errors(&mut self, dir: &str) -> usize {
        self.open(Buffer::errors(dir))
    }

    /// Immutable access to view `id`.
    pub fn view(&self, id: usize) -> Option<&EditView> {
        self.views.iter().find(|(i, _)| *i == id).map(|(_, v)| v)
    }

    /// Mutable access to view `id`.
    pub fn view_mut(&mut self, id: usize) -> Option<&mut EditView> {
        self.views.iter_mut().find(|(i, _)| *i == id).map(|(_, v)| v)
    }

    /// Runs `cmd` on view `id` using the manager's global snarf buffer.
    /// Returns `false` when `id` does not match an open view.
    pub fn execute(&mut self, id: usize, cmd: EditCommand) -> bool {
        let Some((_, view)) = self.views.iter_mut().find(|(i, _)| *i == id) else {
            return false;
        };
        view.execute(cmd, &mut self.snarf);
        true
    }

    /// Closes (removes) view `id` without invalidating other open view IDs.
    pub fn close(&mut self, id: usize) -> Option<EditView> {
        let pos = self.views.iter().position(|(i, _)| *i == id)?;
        Some(self.views.remove(pos).1)
    }
}
