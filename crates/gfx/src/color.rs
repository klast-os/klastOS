// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! 32-bit `0xFFRRGGBB` pixel packing helpers.

/// Packs 8-bit `r`, `g`, `b` channels into a canonical opaque `0xFFRRGGBB` pixel word.
#[inline]
pub const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    0xFF00_0000 | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}

/// Converts a 24-bit `0xRRGGBB` hex literal into an opaque `0xFFRRGGBB` pixel word.
#[inline]
pub const fn hex(rgb24: u32) -> u32 {
    0xFF00_0000 | (rgb24 & 0x00FF_FFFF)
}

/// Swaps the red and blue channels of a 32-bit `0xAARRGGBB` word (`0xAABBGGRR`).
#[inline]
pub const fn swap_rb(px: u32) -> u32 {
    (px & 0xFF00_FF00) | ((px & 0x00FF_0000) >> 16) | ((px & 0x0000_00FF) << 16)
}
