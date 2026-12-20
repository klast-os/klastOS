// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Transactional undo/redo history (`REQ-BUF-03`): compact delta operations
//! `(position, removed text, inserted text)` grouped logically so that consecutive
//! single-character typing (or backspacing) collapses into one undoable entry.

use alloc::string::String;
use alloc::vec::Vec;

/// Default maximum number of undo entries kept per field.
pub const DEFAULT_MAX_UNDO_ENTRIES: usize = 256;

/// Maximum byte span coalesced into a single typing/deletion [`Delta`].
const MAX_COALESCED_BYTES: usize = 128;
/// Maximum individual deltas merged into one typing [`UndoEntry`].
const MAX_DELTAS_PER_ENTRY: usize = 64;

/// One compact edit operation: at byte `pos`, `removed` was deleted and `inserted`
/// was inserted (either may be empty). Positions are UTF-8 char boundaries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delta {
    /// Byte offset where the edit happened.
    pub pos: usize,
    /// Text that was removed at `pos` (empty for pure inserts).
    pub removed: String,
    /// Text that was inserted at `pos` (empty for pure deletes).
    pub inserted: String,
}

/// One undoable transaction: an ordered list of deltas plus the selection (`dot`) and
/// revision counter before/after, so `undo()`/`redo()` restore valid cursor ranges.
#[derive(Debug, Clone)]
pub(crate) struct UndoEntry {
    pub deltas: Vec<Delta>,
    pub sel_before: (usize, usize),
    pub sel_after: (usize, usize),
    pub rev_before: u64,
    pub rev_after: u64,
    pub typing: bool,
}

/// Returns `true` when `d` is a single-character non-newline insert or delete
/// eligible for typing-group coalescing.
fn is_groupable_char(d: &Delta) -> bool {
    let rem_chars = d.removed.chars().count();
    let ins_chars = d.inserted.chars().count();
    (rem_chars + ins_chars == 1) && !d.removed.contains('\n') && !d.inserted.contains('\n')
}

/// Returns `true` when `next` occurs directly at the post-`prev` caret position.
fn contiguous(prev: &Delta, next: &Delta) -> bool {
    let prev_caret = prev.pos + prev.inserted.len();
    if next.removed.is_empty() {
        next.pos == prev_caret
    } else {
        next.pos + next.removed.len() == prev_caret || next.pos == prev_caret
    }
}

fn shift_offset(off: usize, s0: usize, e0: usize, new_end: usize) -> usize {
    if off <= s0 {
        off
    } else if off >= e0 {
        new_end + (off - e0)
    } else {
        off.min(new_end)
    }
}

/// Linear undo/redo stack. Every committed edit is recorded as one [`UndoEntry`];
/// consecutive single-character edits at contiguous positions are merged into the
/// open "typing" entry (breaking at newlines, saves, and atomic replaces), while
/// multi-character edits (paste, replace, load) always start a fresh transaction.
#[derive(Debug, Clone)]
pub struct UndoStack {
    undo: Vec<UndoEntry>,
    redo: Vec<UndoEntry>,
    max_entries: usize,
}

impl Default for UndoStack {
    fn default() -> Self {
        Self::new()
    }
}

impl UndoStack {
    /// Creates an empty stack with the default entry cap.
    pub fn new() -> Self {
        Self::with_max_entries(DEFAULT_MAX_UNDO_ENTRIES)
    }

    /// Creates an empty stack keeping at most `max_entries` undo entries.
    pub fn with_max_entries(max_entries: usize) -> Self {
        Self {
            undo: Vec::new(),
            redo: Vec::new(),
            max_entries: max_entries.max(1),
        }
    }

    /// Seals any currently open typing group so the next edit starts a fresh
    /// undo entry (called on `Put`/save boundaries, mode switches, etc.).
    pub fn seal_group(&mut self) {
        if let Some(last) = self.undo.last_mut() {
            last.typing = false;
        }
    }

    /// Records one committed edit that may merge into an open typing group when both
    /// are consecutive single-character non-newline edits at the active caret; any
    /// new edit clears the redo stack.
    pub fn record(
        &mut self,
        delta: Delta,
        sel_before: (usize, usize),
        sel_after: (usize, usize),
        rev_before: u64,
        rev_after: u64,
    ) {
        if delta.removed.is_empty() && delta.inserted.is_empty() {
            return;
        }
        self.redo.clear();
        let typing = is_groupable_char(&delta);
        if typing
            && let Some(last) = self.undo.last_mut()
            && last.typing
            && rev_before == last.rev_after
            && last.deltas.last().is_some_and(|d| contiguous(d, &delta))
        {
            let can_append = last.deltas.len() < MAX_DELTAS_PER_ENTRY;
            let prev = last.deltas.last_mut().expect("checked non-empty");
            if prev.removed.is_empty()
                && delta.removed.is_empty()
                && delta.pos == prev.pos + prev.inserted.len()
                && prev.inserted.len() + delta.inserted.len() <= MAX_COALESCED_BYTES
            {
                prev.inserted.push_str(&delta.inserted);
                last.sel_after = sel_after;
                last.rev_after = rev_after;
                return;
            }
            if prev.inserted.is_empty()
                && delta.inserted.is_empty()
                && prev.removed.len() + delta.removed.len() <= MAX_COALESCED_BYTES
            {
                if delta.pos + delta.removed.len() == prev.pos {
                    prev.pos = delta.pos;
                    prev.removed.insert_str(0, &delta.removed);
                    last.sel_after = sel_after;
                    last.rev_after = rev_after;
                    return;
                } else if delta.pos == prev.pos {
                    prev.removed.push_str(&delta.removed);
                    last.sel_after = sel_after;
                    last.rev_after = rev_after;
                    return;
                }
            }
            if can_append {
                last.deltas.push(delta);
                last.sel_after = sel_after;
                last.rev_after = rev_after;
                return;
            }
        }
        self.push_fresh(delta, sel_before, sel_after, rev_before, rev_after, typing);
    }

    /// Records an atomic transaction (such as `replace_range` / `Paste`) that never
    /// merges into an open typing group.
    pub fn record_atomic(
        &mut self,
        delta: Delta,
        sel_before: (usize, usize),
        sel_after: (usize, usize),
        rev_before: u64,
        rev_after: u64,
    ) {
        if delta.removed.is_empty() && delta.inserted.is_empty() {
            return;
        }
        self.redo.clear();
        self.push_fresh(delta, sel_before, sel_after, rev_before, rev_after, false);
    }

    fn push_fresh(
        &mut self,
        delta: Delta,
        sel_before: (usize, usize),
        sel_after: (usize, usize),
        rev_before: u64,
        rev_after: u64,
        typing: bool,
    ) {
        self.undo.push(UndoEntry {
            deltas: alloc::vec![delta],
            sel_before,
            sel_after,
            rev_before,
            rev_after,
            typing,
        });
        if self.undo.len() > self.max_entries {
            self.undo.remove(0);
        }
    }

    /// Adjusts stored undo/redo offsets after an untracked system replacement of
    /// `[s0, e0)` with `[s0, new_end)` (e.g., rebuilding the system left half of a
    /// [`super::TagBar`]). Entries confined outside `[s0, e0)` are preserved and
    /// shifted; any entry that overlapped the overwritten region invalidates itself
    /// and older prefix-dependent entries.
    pub(crate) fn adjust_for_untracked_replace(&mut self, s0: usize, e0: usize, new_end: usize) {
        let overlaps = |entry: &UndoEntry| -> bool {
            entry.deltas.iter().any(|d| {
                let d_end = d.pos + d.inserted.len().max(d.removed.len());
                if s0 == e0 {
                    d.pos < s0 && d_end > s0
                } else {
                    d.pos < e0 && (d_end > s0 || d.pos >= s0)
                }
            })
        };

        if let Some(last_bad) = self.undo.iter().rposition(&overlaps) {
            self.undo.drain(0..=last_bad);
        }
        if let Some(last_bad_redo) = self.redo.iter().rposition(&overlaps) {
            // `self.redo` is a LIFO stack (top is last element): if an entry closer to
            // the top or deeper overlaps `[s0, e0)`, entries below it (0..=last_bad_redo)
            // cannot be reached after the overlapping step, so drop `0..=last_bad_redo`.
            self.redo.drain(0..=last_bad_redo);
        }

        if new_end != e0 {
            for entry in self.undo.iter_mut().chain(self.redo.iter_mut()) {
                for d in &mut entry.deltas {
                    d.pos = shift_offset(d.pos, s0, e0, new_end);
                }
                entry.sel_before = (
                    shift_offset(entry.sel_before.0, s0, e0, new_end),
                    shift_offset(entry.sel_before.1, s0, e0, new_end),
                );
                entry.sel_after = (
                    shift_offset(entry.sel_after.0, s0, e0, new_end),
                    shift_offset(entry.sel_after.1, s0, e0, new_end),
                );
            }
        }
    }

    /// Pops the most recent undo entry (to be applied inverted by the caller).
    pub(crate) fn pop_undo(&mut self) -> Option<UndoEntry> {
        self.undo.pop()
    }

    /// Pushes an entry back onto the undo stack after a successful `redo()`.
    pub(crate) fn push_undo(&mut self, entry: UndoEntry) {
        self.undo.push(entry);
    }

    /// Pops the most recent redo entry (to be re-applied by the caller).
    pub(crate) fn pop_redo(&mut self) -> Option<UndoEntry> {
        self.redo.pop()
    }

    /// Pushes an entry onto the redo stack after a successful `undo()`.
    pub(crate) fn push_redo(&mut self, entry: UndoEntry) {
        self.redo.push(entry);
    }

    /// Returns `true` when there is an entry to undo.
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Returns `true` when there is an entry to redo.
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Number of undoable entries.
    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    /// Number of redoable entries.
    pub fn redo_len(&self) -> usize {
        self.redo.len()
    }

    /// Drops all undo/redo history.
    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }
}
