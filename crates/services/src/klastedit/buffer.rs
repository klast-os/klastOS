// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! [`Buffer`]: the pure `#![no_std]` + `alloc` file-buffer model behind `KlastEdit`
//! (`REQ-BUF-01`). Tracks the backing path (or `New` for untitled), directory / `+Errors`
//! buffers, the `rev`/`saved_rev` revision pair behind `is_dirty()`, and a lightweight
//! FNV-1a `disk_stamp` for external-change detection on `Get`/`Put`.
//!
//! Text storage, selection and undo/redo live in the embedded [`TextField`] (`body`);
//! this type adds the file metadata on top and owns no framebuffer or window state —
//! window tiling/placement stays with `klastwm-core` (`REQ-KLAST-01` Option A).

use alloc::string::String;
use alloc::vec::Vec;
use core::ops::{Deref, DerefMut};

use super::field::TextField;
use super::gap::disk_stamp;

/// Label shown in the tag bar for untitled buffers (`path == None`).
pub const UNTITLED_LABEL: &str = "New";

/// The pure state of one editor buffer: an editable [`TextField`] body plus file
/// metadata. Rendering and window placement are deliberately out of scope here.
#[derive(Debug, Clone)]
pub struct Buffer {
    /// Editable body text with its own `dot`, revision counter and undo history.
    pub field: TextField,
    path: Option<String>,
    is_directory: bool,
    is_errors_buf: bool,
    saved_rev: u64,
    disk_stamp: Option<u64>,
}

impl Buffer {
    /// Creates an untitled `New` buffer (empty `path`).
    pub fn untitled() -> Self {
        Self::with_path(None, false, false)
    }

    /// Creates a file buffer bound to `path`.
    pub fn file(path: &str) -> Self {
        Self::with_path(Some(String::from(path)), false, false)
    }

    /// Creates a directory-listing buffer for `path` (a trailing `/` is ensured).
    pub fn directory(path: &str) -> Self {
        let mut p = String::from(path);
        if !p.ends_with('/') {
            p.push('/');
        }
        Self::with_path(Some(p), true, false)
    }

    /// Creates the `+Errors` buffer for directory `dir` (`<dir>/+Errors`).
    pub fn errors(dir: &str) -> Self {
        let base = dir.trim_end_matches('/');
        let path = if base.is_empty() {
            String::from("/+Errors")
        } else {
            alloc::format!("{base}/+Errors")
        };
        Self::with_path(Some(path), false, true)
    }

    fn with_path(path: Option<String>, is_directory: bool, is_errors_buf: bool) -> Self {
        Self {
            field: TextField::new(),
            path,
            is_directory,
            is_errors_buf,
            saved_rev: 0,
            disk_stamp: None,
        }
    }

    /// Backing path: `None` for untitled `New` buffers, otherwise the file, directory,
    /// or `<dir>/+Errors` path.
    pub fn path(&self) -> Option<&str> {
        self.path.as_deref()
    }

    /// Updates the backing file path (e.g., on `:w <new_path>` / Save-As).
    pub fn set_path(&mut self, new_path: Option<String>) {
        self.path = new_path;
    }

    /// Tag-bar label for the buffer: the path, or `New` when untitled.
    pub fn path_label(&self) -> &str {
        self.path.as_deref().unwrap_or(UNTITLED_LABEL)
    }

    /// Returns `true` for directory-listing buffers.
    pub fn is_directory(&self) -> bool {
        self.is_directory
    }

    /// Returns `true` for `+Errors` buffers.
    pub fn is_errors_buf(&self) -> bool {
        self.is_errors_buf
    }

    /// Current revision counter (bumped on every edit/undo/redo).
    pub fn rev(&self) -> u64 {
        self.field.rev()
    }

    /// Revision at the last load/save.
    pub fn saved_rev(&self) -> u64 {
        self.saved_rev
    }

    /// Dirty iff the buffer was edited since the last load/save; directory and
    /// `+Errors` buffers are never dirty.
    pub fn is_dirty(&self) -> bool {
        self.rev() != self.saved_rev && !self.is_directory && !self.is_errors_buf
    }

    /// Stamp of the on-disk content at the last load/save, if any.
    pub fn disk_stamp(&self) -> Option<u64> {
        self.disk_stamp
    }

    /// Loads file content from raw disk `bytes` (invalid UTF-8 is lossily converted,
    /// never panics): resets history, marks the buffer clean and records the disk stamp
    /// as the external-change baseline.
    pub fn load_bytes(&mut self, bytes: &[u8]) {
        self.field.set_bytes_lossy(bytes);
        self.saved_rev = self.field.rev();
        self.disk_stamp = Some(disk_stamp(bytes));
    }

    /// Loads normalized UTF-8 `text` (e.g., after CRLF / trailing-newline normalization)
    /// while recording the FNV-1a [`disk_stamp`] baseline over the raw `disk_bytes`.
    pub fn load_text_with_stamp(&mut self, text: &str, disk_bytes: &[u8]) {
        self.field.set_text(text);
        self.saved_rev = self.field.rev();
        self.disk_stamp = Some(disk_stamp(disk_bytes));
    }

    /// Serializes the current body for a `Put`/save (raw UTF-8 bytes).
    pub fn to_bytes(&self) -> Vec<u8> {
        self.field.to_bytes()
    }

    /// Marks the current revision as saved, seals any open typing undo group so
    /// post-save edits can undo back to this saved point, and re-baselines the disk
    /// stamp on the current content (or `written_bytes` when provided).
    pub fn mark_saved(&mut self) {
        self.field.seal_undo_group();
        self.saved_rev = self.field.rev();
        let bytes = self.field.to_bytes();
        self.disk_stamp = Some(disk_stamp(&bytes));
    }

    /// Marks the current revision as saved against the exact `written_bytes` written
    /// to storage (e.g., when a trailing newline is normalized on save).
    pub fn mark_saved_bytes(&mut self, written_bytes: &[u8]) {
        self.field.seal_undo_group();
        self.saved_rev = self.field.rev();
        self.disk_stamp = Some(disk_stamp(written_bytes));
    }

    /// Returns `true` when the on-disk `disk_bytes` no longer match the stamp recorded
    /// at the last load/save, i.e. the file was changed externally since then.
    pub fn externally_modified(&self, disk_bytes: &[u8]) -> bool {
        match self.disk_stamp {
            Some(stamp) => stamp != disk_stamp(disk_bytes),
            None => false,
        }
    }
}

impl Deref for Buffer {
    type Target = TextField;

    fn deref(&self) -> &Self::Target {
        &self.field
    }
}

impl DerefMut for Buffer {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.field
    }
}
