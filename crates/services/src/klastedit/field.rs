// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! [`TextField`]: one editable UTF-8 text field (the `Tag` or the `Body` of an editor
//! window) with its own selection `dot: (start, end)`, revision counter, and
//! transactional undo/redo history. Pure `#![no_std]` + `alloc`; no rendering here.

use alloc::string::String;

use super::gap::GapText;
use super::undo::{Delta, UndoStack};

/// One editable text field with its own cursor/selection (`dot`) and undo history.
///
/// `dot` is a pair of byte offsets `(start, end)` with `start <= end`, always snapped
/// to UTF-8 char boundaries and clamped to the text length. `rev` identifies the
/// current content state using strictly monotonic IDs allocated from `next_rev`;
/// undo/redo restore the revision recorded with each entry, so undoing back to the
/// saved revision clears the dirty flag while branching edits after undo never collide
/// with a previously saved revision.
#[derive(Debug, Clone)]
pub struct TextField {
    text: GapText,
    undo: UndoStack,
    dot: (usize, usize),
    rev: u64,
    next_rev: u64,
}

impl Default for TextField {
    fn default() -> Self {
        Self::new()
    }
}

impl TextField {
    /// Creates an empty field with `dot == (0, 0)` and `rev == 0`.
    pub fn new() -> Self {
        Self {
            text: GapText::new(),
            undo: UndoStack::new(),
            dot: (0, 0),
            rev: 0,
            next_rev: 1,
        }
    }

    /// Creates a field pre-filled with `text` (fresh history, `dot == (0, 0)`).
    pub fn with_text(text: &str) -> Self {
        let mut f = Self::new();
        f.text = GapText::from_text(text);
        f
    }

    /// Text length in bytes.
    pub fn len(&self) -> usize {
        self.text.len()
    }

    /// Returns `true` when the field holds no text.
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// Current revision identifier.
    pub fn rev(&self) -> u64 {
        self.rev
    }

    /// Read-only access to the underlying [`GapText`].
    pub fn gap_text(&self) -> &GapText {
        &self.text
    }

    /// Whole text as an owned `String`.
    pub fn text(&self) -> String {
        self.text.text()
    }

    /// Text of `[start, end)` as an owned `String` (boundaries snapped, never panics).
    pub fn text_range(&self, start: usize, end: usize) -> String {
        self.text.slice_to_string(start, end)
    }

    /// Raw UTF-8 bytes of the whole text.
    pub fn to_bytes(&self) -> alloc::vec::Vec<u8> {
        self.text.to_bytes()
    }

    /// Current selection as `(start, end)` byte offsets.
    pub fn dot(&self) -> (usize, usize) {
        self.dot
    }

    /// Sets the selection to `[start, end)` (snapped, ordered, clamped). Does not
    /// touch the undo history or the revision counter.
    pub fn set_dot(&mut self, start: usize, end: usize) {
        let s = self.text.floor_char_boundary(start);
        let e = self.text.floor_char_boundary(end).min(self.text.len());
        self.dot = if s <= e { (s, e) } else { (e, s) };
    }

    /// Collapses the selection to a single caret at `pos`.
    pub fn collapse_dot(&mut self, pos: usize) {
        let p = self.text.floor_char_boundary(pos);
        self.dot = (p, p);
    }

    /// Seals any open typing group so the next character edit starts a new undo step.
    pub fn seal_undo_group(&mut self) {
        self.undo.seal_group();
    }

    fn alloc_rev(&mut self) -> u64 {
        let r = self.next_rev;
        self.next_rev += 1;
        r
    }

    /// Inserts `s` at byte `pos` (snapped/clamped), moves the caret after it, and
    /// records one delta (merged with the open typing group when applicable).
    /// Empty `s` is a no-op.
    pub fn insert(&mut self, pos: usize, s: &str) {
        if s.is_empty() {
            return;
        }
        let pos = self.text.floor_char_boundary(pos);
        let sel_before = self.dot;
        self.text.insert_str(pos, s);
        self.dot = (pos + s.len(), pos + s.len());
        let rev_before = self.rev;
        let rev_after = self.alloc_rev();
        self.undo.record(
            Delta {
                pos,
                removed: String::new(),
                inserted: String::from(s),
            },
            sel_before,
            self.dot,
            rev_before,
            rev_after,
        );
        self.rev = rev_after;
    }

    /// Deletes `[start, end)` (snapped/ordered/clamped), collapses the caret to `start`,
    /// records one delta, and returns the removed text. Empty ranges are a no-op.
    pub fn delete_range(&mut self, start: usize, end: usize) -> String {
        let mut s = self.text.floor_char_boundary(start);
        let mut e = self.text.floor_char_boundary(end).min(self.text.len());
        if s > e {
            core::mem::swap(&mut s, &mut e);
        }
        if s == e {
            return String::new();
        }
        let sel_before = self.dot;
        let removed = self.text.delete_range(s, e);
        self.dot = (s, s);
        let rev_before = self.rev;
        let rev_after = self.alloc_rev();
        self.undo.record(
            Delta {
                pos: s,
                removed: removed.clone(),
                inserted: String::new(),
            },
            sel_before,
            self.dot,
            rev_before,
            rev_after,
        );
        self.rev = rev_after;
        removed
    }

    /// Replaces `[start, end)` with `s` as a single atomic transaction (one undo entry,
    /// never merged into a typing group). Replacing an empty range with `""` is a no-op.
    pub fn replace_range(&mut self, start: usize, end: usize, s: &str) {
        let mut s0 = self.text.floor_char_boundary(start);
        let mut e0 = self.text.floor_char_boundary(end).min(self.text.len());
        if s0 > e0 {
            core::mem::swap(&mut s0, &mut e0);
        }
        if s0 == e0 && s.is_empty() {
            return;
        }
        let sel_before = self.dot;
        let removed = self.text.delete_range(s0, e0);
        self.text.insert_str(s0, s);
        self.dot = (s0 + s.len(), s0 + s.len());
        let rev_before = self.rev;
        let rev_after = self.alloc_rev();
        self.undo.record_atomic(
            Delta {
                pos: s0,
                removed,
                inserted: String::from(s),
            },
            sel_before,
            self.dot,
            rev_before,
            rev_after,
        );
        self.rev = rev_after;
    }

    /// Updates a system-managed span `[start, end)` to `repl` without recording an
    /// undo entry, clearing redo, bumping `rev`, or clobbering `dot` outside `[start, end)`.
    /// Used by [`super::TagBar::refresh`] to flip the dirty indicator or update the path.
    pub(crate) fn replace_untracked(&mut self, start: usize, end: usize, repl: &str) {
        let mut s0 = self.text.floor_char_boundary(start);
        let mut e0 = self.text.floor_char_boundary(end).min(self.text.len());
        if s0 > e0 {
            core::mem::swap(&mut s0, &mut e0);
        }
        if self.text.range_eq(s0, e0, repl) {
            return;
        }
        let (ds, de) = self.dot;
        self.text.delete_range(s0, e0);
        self.text.insert_str(s0, repl);
        let new_end = s0 + repl.len();
        let map_pos = |p: usize| -> usize {
            if p <= s0 {
                p
            } else if p >= e0 {
                new_end + (p - e0)
            } else {
                p.min(new_end)
            }
        };
        self.set_dot(map_pos(ds), map_pos(de));
        self.undo.adjust_for_untracked_replace(s0, e0, new_end);
    }

    /// Replaces the whole content (used by `Get`/load). Clears history, resets the
    /// caret, and does not bump `rev` (loading is not an edit).
    pub fn set_text(&mut self, s: &str) {
        self.text.set_str(s);
        self.dot = (0, 0);
        self.undo.clear();
    }

    /// Replaces the whole content from raw bytes, lossily converting invalid UTF-8.
    pub fn set_bytes_lossy(&mut self, bytes: &[u8]) {
        self.text.set_bytes_lossy(bytes);
        self.dot = (0, 0);
        self.undo.clear();
    }

    /// Undoes the last transaction: applies the inverse deltas in reverse order,
    /// restores the revision and selection recorded before the edit.
    /// Returns `true` when an entry was undone.
    pub fn undo(&mut self) -> bool {
        let Some(entry) = self.undo.pop_undo() else {
            return false;
        };
        for d in entry.deltas.iter().rev() {
            let p = self.text.floor_char_boundary(d.pos);
            if !d.inserted.is_empty() {
                self.text.delete_range(p, p + d.inserted.len());
            }
            if !d.removed.is_empty() {
                self.text.insert_str(p, &d.removed);
            }
        }
        self.rev = entry.rev_before;
        self.set_dot(entry.sel_before.0, entry.sel_before.1);
        self.undo.push_redo(entry);
        true
    }

    /// Redoes the last undone transaction: re-applies the deltas in order and restores
    /// the revision and selection recorded after the edit. Returns `true` when an
    /// entry was redone.
    pub fn redo(&mut self) -> bool {
        let Some(entry) = self.undo.pop_redo() else {
            return false;
        };
        for d in &entry.deltas {
            let p = self.text.floor_char_boundary(d.pos);
            if !d.removed.is_empty() {
                self.text.delete_range(p, p + d.removed.len());
            }
            if !d.inserted.is_empty() {
                self.text.insert_str(p, &d.inserted);
            }
        }
        self.rev = entry.rev_after;
        self.set_dot(entry.sel_after.0, entry.sel_after.1);
        self.undo.push_undo(entry);
        true
    }

    /// Returns `true` when `undo()` would succeed.
    pub fn can_undo(&self) -> bool {
        self.undo.can_undo()
    }

    /// Returns `true` when `redo()` would succeed.
    pub fn can_redo(&self) -> bool {
        self.undo.can_redo()
    }

    /// Drops all undo/redo history (used on load/reload).
    pub fn clear_history(&mut self) {
        self.undo.clear();
    }
}
