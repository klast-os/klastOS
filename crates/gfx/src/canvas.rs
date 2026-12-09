// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! 2D software rasterizer operating over `&mut [u32]` pixel buffers with scissor clipping.

use crate::color::swap_rb;
use crate::font::{FONT_HEIGHT, FONT_WIDTH, glyph_8x16};
use crate::layout::Rect;

/// Clipped 2D software drawing surface over a linear `&mut [u32]` pixel buffer.
pub struct Canvas<'a> {
    pub(crate) pixels: &'a mut [u32],
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) stride_pixels: u32,
    pub(crate) clip: Rect,
    pub(crate) bgr_swap: bool,
}

impl<'a> Canvas<'a> {
    /// Wraps `pixels` (`stride_pixels * height` words) as a full-surface [`Canvas`].
    ///
    /// Set `bgr_swap = true` only when the underlying scanout hardware expects `0xAABBGGRR`
    /// (`Xbgr8888`) instead of `0xAARRGGBB` (`Xrgb8888`).
    pub fn new(
        pixels: &'a mut [u32],
        width: u32,
        height: u32,
        stride_pixels: u32,
        bgr_swap: bool,
    ) -> Self {
        let stride = stride_pixels.max(width);
        Self {
            pixels,
            width,
            height,
            stride_pixels: stride,
            clip: Rect::new(0, 0, width, height),
            bgr_swap,
        }
    }

    /// Surface width in pixels.
    #[inline]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Surface height in pixels.
    #[inline]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Active scissor clip rectangle in surface coordinates.
    #[inline]
    pub const fn clip(&self) -> Rect {
        self.clip
    }

    /// Creates a child [`Canvas`] whose scissor clip is intersected with `sub_clip`.
    pub fn sub_canvas(&mut self, sub_clip: Rect) -> Canvas<'_> {
        let next_clip = self
            .clip
            .intersect(sub_clip)
            .unwrap_or(Rect::new(0, 0, 0, 0));
        Canvas {
            pixels: self.pixels,
            width: self.width,
            height: self.height,
            stride_pixels: self.stride_pixels,
            clip: next_clip,
            bgr_swap: self.bgr_swap,
        }
    }

    #[inline]
    pub(crate) const fn encode(&self, rgb_hex: u32) -> u32 {
        let opaque = 0xFF00_0000 | (rgb_hex & 0x00FF_FFFF);
        if self.bgr_swap {
            swap_rb(opaque)
        } else {
            opaque
        }
    }

    /// Fills the entire active clip region with `color` (`0x00RRGGBB`).
    pub fn clear(&mut self, color: u32) {
        let c = self.clip;
        self.fill_rect(c, color);
    }

    /// Fills `rect` (clipped to the active scissor rectangle and surface bounds) with `color`.
    pub fn fill_rect(&mut self, rect: Rect, color: u32) {
        let Some(clipped) = rect
            .intersect(self.clip)
            .and_then(|r| r.intersect(Rect::new(0, 0, self.width, self.height)))
        else {
            return;
        };

        let raw = self.encode(color);
        let stride = self.stride_pixels as usize;
        let x0 = clipped.x as usize;
        let x1 = clipped.right() as usize;
        let y0 = clipped.y as usize;
        let y1 = clipped.bottom() as usize;

        for row in y0..y1 {
            let start = row * stride + x0;
            let end = row * stride + x1;
            if end <= self.pixels.len() {
                self.pixels[start..end].fill(raw);
            }
        }
    }

    /// Draws a 1-pixel horizontal line starting at `(x, y)` of length `len` pixels.
    #[inline]
    pub fn draw_hline(&mut self, x: u32, y: u32, len: u32, color: u32) {
        self.fill_rect(Rect::new(x, y, len, 1), color);
    }

    /// Draws a 1-pixel vertical line starting at `(x, y)` of length `len` pixels.
    #[inline]
    pub fn draw_vline(&mut self, x: u32, y: u32, len: u32, color: u32) {
        self.fill_rect(Rect::new(x, y, 1, len), color);
    }

    /// Draws a crisp 1-pixel border along the inner perimeter of `rect`.
    pub fn draw_border(&mut self, rect: Rect, color: u32) {
        if rect.is_empty() {
            return;
        }
        self.draw_hline(rect.x, rect.y, rect.width, color);
        if rect.height > 1 {
            self.draw_hline(rect.x, rect.bottom() - 1, rect.width, color);
        }
        if rect.height > 2 {
            self.draw_vline(rect.x, rect.y + 1, rect.height - 2, color);
            if rect.width > 1 {
                self.draw_vline(rect.right() - 1, rect.y + 1, rect.height - 2, color);
            }
        }
    }

    /// Plots a single clipped pixel at signed coordinate `(x, y)` if inside `self.clip`.
    #[inline]
    pub fn put_pixel_signed(&mut self, x: i32, y: i32, color: u32) {
        if x < 0 || y < 0 {
            return;
        }
        let (ux, uy) = (x as u32, y as u32);
        if ux >= self.clip.x
            && ux < self.clip.right()
            && uy >= self.clip.y
            && uy < self.clip.bottom()
            && ux < self.width
            && uy < self.height
        {
            let idx = (uy as usize) * (self.stride_pixels as usize) + (ux as usize);
            if idx < self.pixels.len() {
                self.pixels[idx] = self.encode(color);
            }
        }
    }

    /// Rasterizes a 1-pixel line segment from `(x0, y0)` to `(x1, y1)` using integer Bresenham.
    pub fn draw_line(&mut self, mut x0: i32, mut y0: i32, x1: i32, y1: i32, color: u32) {
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;

        loop {
            self.put_pixel_signed(x0, y0, color);
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = err.saturating_mul(2);
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }

    /// Rasterizes a 1-pixel circle centered at `(cx, cy)` with `radius` using the midpoint circle algorithm.
    pub fn draw_circle(&mut self, cx: i32, cy: i32, radius: i32, color: u32) {
        if radius <= 0 {
            if radius == 0 {
                self.put_pixel_signed(cx, cy, color);
            }
            return;
        }
        let mut x = radius;
        let mut y = 0i32;
        let mut err = 1 - radius;

        while x >= y {
            for (px, py) in [
                (cx + x, cy + y),
                (cx + y, cy + x),
                (cx - y, cy + x),
                (cx - x, cy + y),
                (cx - x, cy - y),
                (cx - y, cy - x),
                (cx + y, cy - x),
                (cx + x, cy - y),
            ] {
                self.put_pixel_signed(px, py, color);
            }
            y += 1;
            if err < 0 {
                err += 2 * y + 1;
            } else {
                x -= 1;
                err += 2 * (y - x) + 1;
            }
        }
    }

    /// Renders a single 8x16 monospace character at `(x, y)`, clipped against the active scissor rect.
    pub fn draw_char(&mut self, x: u32, y: u32, ch: char, fg: u32, bg: Option<u32>) {
        let cell = Rect::new(x, y, FONT_WIDTH, FONT_HEIGHT);
        let Some(vis) = cell
            .intersect(self.clip)
            .and_then(|r| r.intersect(Rect::new(0, 0, self.width, self.height)))
        else {
            return;
        };

        let glyph = glyph_8x16(ch);
        let fg_raw = self.encode(fg);
        let bg_raw = bg.map(|c| self.encode(c));
        let stride = self.stride_pixels as usize;

        let row_start = (vis.y - y) as usize;
        let row_end = (vis.bottom() - y) as usize;
        let col_start = (vis.x - x) as usize;
        let col_end = (vis.right() - x) as usize;

        for gr in row_start..row_end {
            let bits = glyph[gr];
            let dst_row_base = (y as usize + gr) * stride + x as usize;
            if dst_row_base + col_end > self.pixels.len() {
                break;
            }
            for gc in col_start..col_end {
                if (bits & (0x80 >> gc)) != 0 {
                    self.pixels[dst_row_base + gc] = fg_raw;
                } else if let Some(b) = bg_raw {
                    self.pixels[dst_row_base + gc] = b;
                }
            }
        }
    }

    /// Renders a UTF-8 string starting at `(x, y)` using the 8x16 monospace bitmap font.
    ///
    /// Supports `\n` line breaks (returning to `x` on the next `16px` line) and stops horizontal
    /// rasterization early once characters pass the right edge of `self.clip`.
    pub fn draw_text(&mut self, x: u32, y: u32, text: &str, fg: u32, bg: Option<u32>) {
        if self.clip.is_empty() {
            return;
        }
        let mut cur_x = x;
        let mut cur_y = y;
        let clip_right = self.clip.right();
        let clip_bottom = self.clip.bottom();

        for ch in text.chars() {
            if cur_y >= clip_bottom {
                break;
            }
            if ch == '\n' {
                cur_x = x;
                cur_y = cur_y.saturating_add(FONT_HEIGHT);
                continue;
            }
            if ch == '\r' {
                continue;
            }
            if cur_x < clip_right {
                self.draw_char(cur_x, cur_y, ch, fg, bg);
            }
            cur_x = cur_x.saturating_add(FONT_WIDTH);
        }
    }

    /// Alpha-blends a single-channel 8-bit coverage `mask` (`width * height` bytes, `0..=255`)
    /// tinted with `fg_rgb` (`0x00RRGGBB`) onto the destination surface at `(x, y)`, clipped
    /// strictly against the active scissor rectangle and surface bounds.
    pub fn blit_alpha_mask(
        &mut self,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
        mask: &[u8],
        fg_rgb: u32,
    ) {
        let needed = (width as usize).saturating_mul(height as usize);
        if width == 0 || height == 0 || mask.len() < needed {
            return;
        }
        let target = Rect::new(x, y, width, height);
        let Some(vis) = target
            .intersect(self.clip)
            .and_then(|r| r.intersect(Rect::new(0, 0, self.width, self.height)))
        else {
            return;
        };

        let fg_encoded = self.encode(fg_rgb);
        let fg_c0 = (fg_encoded & 0xFF) as u32;
        let fg_c1 = ((fg_encoded >> 8) & 0xFF) as u32;
        let fg_c2 = ((fg_encoded >> 16) & 0xFF) as u32;

        let stride = self.stride_pixels as usize;
        let mask_w = width as usize;
        let row_start = (vis.y - y) as usize;
        let row_end = (vis.bottom() - y) as usize;
        let col_start = (vis.x - x) as usize;
        let col_end = (vis.right() - x) as usize;

        for mr in row_start..row_end {
            let mask_row_base = mr * mask_w;
            let dst_row_base = (y as usize + mr) * stride + x as usize;
            if dst_row_base + col_end > self.pixels.len() {
                break;
            }
            for mc in col_start..col_end {
                let a = mask[mask_row_base + mc] as u32;
                if a == 0 {
                    continue;
                }
                if a == 255 {
                    self.pixels[dst_row_base + mc] = fg_encoded;
                    continue;
                }
                let inv = 255 - a;
                let bg_raw = self.pixels[dst_row_base + mc];
                let bg_c0 = bg_raw & 0xFF;
                let bg_c1 = (bg_raw >> 8) & 0xFF;
                let bg_c2 = (bg_raw >> 16) & 0xFF;

                let out_c0 = (fg_c0 * a + bg_c0 * inv + 127) / 255;
                let out_c1 = (fg_c1 * a + bg_c1 * inv + 127) / 255;
                let out_c2 = (fg_c2 * a + bg_c2 * inv + 127) / 255;
                self.pixels[dst_row_base + mc] =
                    0xFF00_0000 | (out_c2 << 16) | (out_c1 << 8) | out_c0;
            }
        }
    }
}
