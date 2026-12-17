// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Transactional undo/redo history (`REQ-BUF-03`): compact delta operations
//! `(position, removed text, inserted text)` grouped logically so that consecutive
//! single-character typing (or backspacing) collapses into one undoable entry.

use alloc::string::String;
use alloc::vec::Vec;

/// Default maximum number of undo entries kept per field.
pub const DEFAULT_MAX_UNDO_ENTRIES: usize = 256;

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

/// Returns `true` when `d` is a single-character edit (typing or backspace).
fn is_single_char(d: &Delta) -> bool {
    d.removed.chars().count() <= 1 && d.inserted.chars().count() <= 1
}

/// Returns `true` when `next` touches or overlaps the range affected by `prev`.
fn contiguous(prev: &Delta, next: &Delta) -> bool {
    let prev_end = prev.pos + prev.inserted.len().max(prev.removed.len());
    let next_end = next.pos + next.inserted.len().max(next.removed.len());
    next.pos <= prev_end && prev.pos <= next_end
}

/// Linear undo/redo stack. Every committed edit is recorded as one [`UndoEntry`];
/// consecutive single-character edits at contiguous positions are merged into the
/// open "typing" entry, while multi-character edits (paste, replace, load) always
/// start a fresh transaction.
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

    /// Records one committed edit. Merges into the previous entry when both are
    /// consecutive single-character typing at contiguous positions; any new edit
    /// clears the redo stack.
    pub fn record(
        &mut self,
        delta: Delta,
        sel_before: (usize, usize),
        sel_after: (usize, usize),
        rev_before: u64,
        rev_after: u64,
    ) {
        self.redo.clear();
        let typing = is_single_char(&delta);
        if let Some(last) = self.undo.last_mut() {
            let last_delta = last.deltas.last().map_or(false, |d| {
                last.typing && typing && rev_before == last.rev_after && contiguous(d, &delta)
            });
            if last_delta {
                last.deltas.push(delta);
                last.sel_after = sel_after;
                last.rev_after = rev_after;
                return;
            }
        }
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
