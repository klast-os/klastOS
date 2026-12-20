// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Compact gap buffer over UTF-8 bytes plus the lightweight FNV-1a disk-stamp hash
//! used by [`super::Buffer`] for external-change detection on `Get`/`Put`.
//!
//! All editing entry points snap positions to UTF-8 char boundaries and clamp them
//! to the buffer length, so an invalid slice can never panic; [`GapText::set_bytes_lossy`]
//! lossily converts non-UTF-8 input instead of failing.

use alloc::string::String;
use alloc::vec::Vec;

/// FNV-1a 64-bit offset basis.
pub const FNV1A64_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
/// FNV-1a 64-bit prime.
pub const FNV1A64_PRIME: u64 = 0x0000_0100_0000_01b3;

/// Default slack bytes reserved when growing or resetting the free gap.
const DEFAULT_GAP_BYTES: usize = 64;
/// Upper bound on idle gap capacity retained after large deletions.
const MAX_RETAINED_GAP_BYTES: usize = 4096;

/// Computes the FNV-1a 64-bit hash of `bytes`.
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h = FNV1A64_OFFSET_BASIS;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(FNV1A64_PRIME);
    }
    h
}

/// Lightweight disk stamp: FNV-1a 64 over the content with the byte length mixed
/// into the offset basis, so a same-content/different-size file still differs.
pub fn disk_stamp(bytes: &[u8]) -> u64 {
    let mut h = FNV1A64_OFFSET_BASIS ^ (bytes.len() as u64);
    h = h.wrapping_mul(FNV1A64_PRIME);
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(FNV1A64_PRIME);
    }
    h
}

/// Returns `true` for a UTF-8 continuation byte (`0b10xx_xxxx`).
const fn is_continuation(b: u8) -> bool {
    (b & 0xC0) == 0x80
}

/// Gap buffer storing UTF-8 text as the logical concatenation
/// `buf[..gap_start] ++ buf[gap_end..]`; `buf[gap_start..gap_end]` is the free gap.
#[derive(Debug, Clone, Default)]
pub struct GapText {
    buf: Vec<u8>,
    gap_start: usize,
    gap_end: usize,
}

impl GapText {
    /// Creates an empty gap buffer.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a gap buffer initialized from valid UTF-8 string `s`.
    pub fn from_text(s: &str) -> Self {
        let mut g = Self::new();
        g.set_str(s);
        g
    }

    /// Creates a gap buffer holding a lossy copy of `bytes` (invalid UTF-8 becomes
    /// U+FFFD replacement characters instead of panicking).
    pub fn from_bytes_lossy(bytes: &[u8]) -> Self {
        let mut g = Self::new();
        g.set_bytes_lossy(bytes);
        g
    }

    /// Logical length of the text in bytes (gap excluded).
    pub fn len(&self) -> usize {
        self.buf.len() - self.gap_len()
    }

    /// Returns `true` when the buffer holds no text.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Number of free gap bytes currently available without reallocation.
    pub fn gap_len(&self) -> usize {
        self.gap_end - self.gap_start
    }

    /// Total backing byte capacity currently occupied (`len() + gap_len()`).
    pub fn backing_len(&self) -> usize {
        self.buf.len()
    }

    /// Returns the logical byte at `idx`, or `None` when out of range.
    pub fn byte_at(&self, idx: usize) -> Option<u8> {
        if idx < self.gap_start {
            self.buf.get(idx).copied()
        } else {
            self.buf.get(idx + self.gap_len()).copied()
        }
    }

    /// Returns the first logical byte offset equal to `needle`, without allocating.
    pub fn find_byte(&self, needle: u8) -> Option<usize> {
        if let Some(i) = self.buf[..self.gap_start].iter().position(|&b| b == needle) {
            return Some(i);
        }
        self.buf[self.gap_end..]
            .iter()
            .position(|&b| b == needle)
            .map(|j| self.gap_start + j)
    }

    /// Returns `true` when `[start, end)` (after char-boundary snapping) equals `other`
    /// byte-for-byte, without allocating.
    pub fn range_eq(&self, start: usize, end: usize, other: &str) -> bool {
        let start = self.floor_char_boundary(start);
        let end = self.floor_char_boundary(end).max(start).min(self.len());
        let ob = other.as_bytes();
        if end - start != ob.len() {
            return false;
        }
        if ob.is_empty() {
            return true;
        }
        let gl = self.gap_len();
        if end <= self.gap_start {
            &self.buf[start..end] == ob
        } else if start >= self.gap_start {
            &self.buf[start + gl..end + gl] == ob
        } else {
            let left_len = self.gap_start - start;
            self.buf[start..self.gap_start] == ob[..left_len]
                && self.buf[self.gap_end..self.gap_end + (ob.len() - left_len)] == ob[left_len..]
        }
    }

    /// Returns `true` when `pos` is a valid UTF-8 char boundary of the text
    /// (`pos == len()` always counts as a boundary).
    pub fn is_char_boundary(&self, pos: usize) -> bool {
        if pos > self.len() {
            return false;
        }
        if pos == self.len() {
            return true;
        }
        !matches!(self.byte_at(pos), Some(b) if is_continuation(b))
    }

    /// Snaps `pos` down to the nearest UTF-8 char boundary, clamped to `len()`.
    /// Never panics, even for `pos` beyond the end or mid-character.
    pub fn floor_char_boundary(&self, pos: usize) -> usize {
        let mut p = pos.min(self.len());
        while p > 0 && matches!(self.byte_at(p), Some(b) if is_continuation(b)) {
            p -= 1;
        }
        p
    }

    /// Ensures the free gap holds at least `needed` bytes, growing by at least
    /// [`DEFAULT_GAP_BYTES`] when expansion is required so consecutive typing stays `O(1)`.
    fn ensure_gap(&mut self, needed: usize) {
        let cur = self.gap_len();
        if cur >= needed {
            return;
        }
        let extra = (needed - cur).max(DEFAULT_GAP_BYTES);
        let at = self.gap_end;
        self.buf.splice(at..at, core::iter::repeat_n(0u8, extra));
        self.gap_end += extra;
    }

    /// Moves the gap so that `gap_start == pos` (clamped to `len()`), using overlapping-safe
    /// `slice::copy_within` (`memmove`) without allocating or growing the gap.
    fn move_gap(&mut self, pos: usize) {
        let pos = pos.min(self.len());
        if pos < self.gap_start {
            let n = self.gap_start - pos;
            self.buf.copy_within(pos..self.gap_start, self.gap_end - n);
            self.gap_start = pos;
            self.gap_end -= n;
        } else if pos > self.gap_start {
            let n = pos - self.gap_start;
            self.buf.copy_within(self.gap_end..self.gap_end + n, self.gap_start);
            self.gap_start += n;
            self.gap_end += n;
        }
    }

    /// Inserts the UTF-8 bytes of `s` directly into the free gap at byte offset `pos`
    /// (snapped to a char boundary and clamped to the buffer length).
    pub fn insert_str(&mut self, pos: usize, s: &str) {
        if s.is_empty() {
            return;
        }
        let pos = self.floor_char_boundary(pos);
        self.move_gap(pos);
        let bytes = s.as_bytes();
        let n = bytes.len();
        self.ensure_gap(n);
        self.buf[self.gap_start..self.gap_start + n].copy_from_slice(bytes);
        self.gap_start += n;
    }

    /// Deletes the byte range `[start, end)` (both snapped to char boundaries, ordered
    /// and clamped) in `O(1)` by widening the gap, compacting only if the idle gap
    /// exceeds [`MAX_RETAINED_GAP_BYTES`]. Returns the removed text.
    pub fn delete_range(&mut self, start: usize, end: usize) -> String {
        let start = self.floor_char_boundary(start);
        let end = self.floor_char_boundary(end);
        let (start, end) = if start <= end { (start, end) } else { (end, start) };
        let end = end.min(self.len());
        if start >= end {
            return String::new();
        }
        let removed = self.slice_to_string(start, end);
        self.move_gap(start);
        let n = end - start;
        self.gap_end += n;
        if self.gap_len() > MAX_RETAINED_GAP_BYTES {
            let keep_end = self.gap_start + DEFAULT_GAP_BYTES;
            self.buf.drain(keep_end..self.gap_end);
            self.gap_end = keep_end;
        }
        removed
    }

    /// Copies the raw UTF-8 bytes in `[start, end)` (boundaries snapped) into a new `Vec<u8>`.
    pub fn slice_to_bytes(&self, start: usize, end: usize) -> Vec<u8> {
        let start = self.floor_char_boundary(start);
        let end = self.floor_char_boundary(end).max(start).min(self.len());
        if start >= end {
            return Vec::new();
        }
        let gl = self.gap_len();
        let mut out = Vec::with_capacity(end - start);
        if end <= self.gap_start {
            out.extend_from_slice(&self.buf[start..end]);
        } else if start >= self.gap_start {
            out.extend_from_slice(&self.buf[start + gl..end + gl]);
        } else {
            out.extend_from_slice(&self.buf[start..self.gap_start]);
            out.extend_from_slice(&self.buf[self.gap_end..self.gap_end + (end - self.gap_start)]);
        }
        out
    }

    /// Returns the text in `[start, end)` as an owned `String` (boundaries snapped,
    /// zero extra copy from the collected `Vec<u8>`).
    pub fn slice_to_string(&self, start: usize, end: usize) -> String {
        let out = self.slice_to_bytes(start, end);
        String::from_utf8(out)
            .unwrap_or_else(|e| String::from_utf8_lossy(&e.into_bytes()).into_owned())
    }

    /// Returns the whole text as an owned `String`.
    pub fn text(&self) -> String {
        self.slice_to_string(0, self.len())
    }

    /// Returns the whole text as raw bytes (always valid UTF-8).
    pub fn to_bytes(&self) -> Vec<u8> {
        self.slice_to_bytes(0, self.len())
    }

    /// Replaces the whole content with valid UTF-8 string `s`, leaving a small free gap
    /// at the end.
    pub fn set_str(&mut self, s: &str) {
        let bytes = s.as_bytes();
        let n = bytes.len();
        self.buf.clear();
        self.buf.reserve(n + DEFAULT_GAP_BYTES);
        self.buf.extend_from_slice(bytes);
        self.buf.extend(core::iter::repeat_n(0u8, DEFAULT_GAP_BYTES));
        self.gap_start = n;
        self.gap_end = self.buf.len();
    }

    /// Replaces the whole content with a lossy copy of `bytes`, leaving a small free
    /// gap at the end. Invalid UTF-8 input becomes U+FFFD replacements instead of
    /// panicking.
    pub fn set_bytes_lossy(&mut self, bytes: &[u8]) {
        match core::str::from_utf8(bytes) {
            Ok(valid) => self.set_str(valid),
            Err(_) => {
                let lossy = String::from_utf8_lossy(bytes);
                self.set_str(&lossy);
            }
        }
    }
}
