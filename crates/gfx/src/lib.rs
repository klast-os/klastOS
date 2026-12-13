// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! # `klastos-gfx`
//!
//! Pure `#![no_std]`, zero-dependency, unsafe-free 2D software graphics engine for KlastOS:
//! - [`Rect`]: clipped 2D rectangle geometry and tiling/box layout primitives.
//! - [`Canvas`]: fast software rasterizer over `&mut [u32]` scanout buffers supporting
//!   hierarchical scissor clipping, filled rectangles, 1px/N-px borders, lines, and text.
//! - [`font`]: crisp 8x16 monospace bitmap font covering printable ASCII (`0x20..=0x7E`),
//!   Unicode single/double box-drawing characters, and block/bar-chart glyphs.

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

extern crate alloc;

pub mod canvas;
pub mod color;
pub mod font;
pub mod layout;
pub mod logo;
pub mod oled;
pub mod splash;
pub mod tui_canvas;

pub use canvas::Canvas;
pub use color::{rgb, swap_rb};
pub use font::{FONT_HEIGHT, FONT_WIDTH, glyph_8x16};
pub use layout::Rect;
pub use logo::{
    LOGO_96_ALPHA, LOGO_256_ALPHA, LOGO_256_MIDNIGHT_RGB, LOGO_BADGE_SIZE, LOGO_SPLASH_SIZE,
    MASCOT_NAME, RELEASE_CODENAME,
};
pub use oled::{
    OLED_GDDRAM_BYTES, OLED_HEIGHT, OLED_PAGES, OLED_WIDTH, Oled128x64, SSD1306_DEFAULT_I2C_ADDR,
    glyph_8x8,
};
pub use splash::{
    SPLASH_DARK_BG, SPLASH_DARK_FG, SPLASH_LIGHT_BG, SPLASH_LIGHT_FG, SplashTheme, draw_alpha_mask,
    draw_rgb_sprite, render_boot_splash,
};
pub use tui_canvas::{
    GeoPrimitive, MAX_TUI_CANVAS_HEIGHT, MAX_TUI_CANVAS_WIDTH, TuiCanvas, TuiCanvasMode,
};
