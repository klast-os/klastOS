// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! [`SnarfBuffer`]: the global Acme-style clipboard string. It is owned by the editor
//! manager ([`super::EditorManager`]) and shared by every open `KlastEdit` window, so
//! `Cut`, `Snarf` and `Paste` work seamlessly across windows and between the `Tag`
//! and `Body` zones.

use alloc::string::String;

/// Shared snarf (clipboard) buffer holding one UTF-8 string.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SnarfBuffer {
    text: String,
}

impl SnarfBuffer {
    /// Creates an empty snarf buffer.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a snarf buffer pre-filled with `s`.
    pub fn with_text(s: &str) -> Self {
        Self {
            text: String::from(s),
        }
    }

    /// Returns the current snarfed text.
    pub fn get(&self) -> &str {
        &self.text
    }

    /// Replaces the snarfed text with `s`.
    pub fn set(&mut self, s: &str) {
        self.text = String::from(s);
    }

    /// Returns the snarfed text and clears the buffer.
    pub fn take(&mut self) -> String {
        core::mem::take(&mut self.text)
    }

    /// Clears the snarf buffer.
    pub fn clear(&mut self) {
        self.text.clear();
    }

    /// Returns `true` when nothing is snarfed.
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// Snarfed text length in bytes.
    pub fn len(&self) -> usize {
        self.text.len()
    }
}

impl From<&str> for SnarfBuffer {
    fn from(s: &str) -> Self {
        Self::with_text(s)
    }
}
