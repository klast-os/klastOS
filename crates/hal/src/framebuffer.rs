// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Linear scanout framebuffer abstraction for the KlastWM-inspired compositor actor.

use crate::error::HalError;

/// Canonical 32-bit ARGB color (`0xAARRGGBB`, where `0xFF` = opaque alpha).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(transparent)]
pub struct Color(pub u32);

impl Color {
    /// Fully transparent pixel (`alpha = 0`), skipped by [`FramebufferDevice::blit_bitmap`].
    pub const TRANSPARENT: Self = Self(0x0000_0000);
    /// Pure opaque black (`#000000`).
    pub const BLACK: Self = Self::rgb(0, 0, 0);
    /// Pure opaque white (`#FFFFFF`).
    pub const WHITE: Self = Self::rgb(255, 255, 255);

    /// Constructs an opaque sRGB color (`alpha = 255`).
    #[inline]
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self(0xFF00_0000 | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32))
    }

    /// Constructs an sRGB color with explicit alpha (`0` = transparent, `255` = opaque).
    #[inline]
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self(((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32))
    }

    /// Constructs an opaque color from a 24-bit `0xRRGGBB` hex literal.
    #[inline]
    pub const fn from_hex(rgb: u32) -> Self {
        Self(0xFF00_0000 | (rgb & 0x00FF_FFFF))
    }

    /// Extracts the 8-bit red channel.
    #[inline]
    pub const fn r(self) -> u8 {
        ((self.0 >> 16) & 0xFF) as u8
    }

    /// Extracts the 8-bit green channel.
    #[inline]
    pub const fn g(self) -> u8 {
        ((self.0 >> 8) & 0xFF) as u8
    }

    /// Extracts the 8-bit blue channel.
    #[inline]
    pub const fn b(self) -> u8 {
        (self.0 & 0xFF) as u8
    }

    /// Extracts the 8-bit alpha channel (`0` = transparent, `255` = opaque).
    #[inline]
    pub const fn a(self) -> u8 {
        ((self.0 >> 24) & 0xFF) as u8
    }
}

/// Memory layout of pixels in a scanout framebuffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PixelFormat {
    /// 32-bit `0x00RRGGBB` in native little-endian `[B, G, R, X]`.
    Xrgb8888,
    /// 32-bit `0x00BBGGRR` in native little-endian `[R, G, B, X]` (VideoCore IV RGB order).
    Xbgr8888,
    /// Packed 24-bit `[R, G, B]`.
    Rgb888,
    /// Packed 24-bit `[B, G, R]`.
    Bgr888,
    /// 16-bit packed `5-6-5` RGB.
    Rgb565,
}

impl PixelFormat {
    /// Bytes occupied per pixel in linear memory.
    #[inline]
    pub const fn bytes_per_pixel(self) -> usize {
        match self {
            Self::Xrgb8888 | Self::Xbgr8888 => 4,
            Self::Rgb888 | Self::Bgr888 => 3,
            Self::Rgb565 => 2,
        }
    }

    /// Encodes a canonical [`Color`] into a 32-bit native little-endian pixel word.
    #[inline]
    pub const fn encode_u32(self, color: Color) -> u32 {
        match self {
            Self::Xrgb8888 | Self::Bgr888 => {
                ((color.a() as u32) << 24)
                    | ((color.r() as u32) << 16)
                    | ((color.g() as u32) << 8)
                    | (color.b() as u32)
            }
            Self::Xbgr8888 | Self::Rgb888 => {
                ((color.a() as u32) << 24)
                    | ((color.b() as u32) << 16)
                    | ((color.g() as u32) << 8)
                    | (color.r() as u32)
            }
            Self::Rgb565 => {
                let r5 = ((color.r() as u32) >> 3) & 0x1F;
                let g6 = ((color.g() as u32) >> 2) & 0x3F;
                let b5 = ((color.b() as u32) >> 3) & 0x1F;
                (r5 << 11) | (g6 << 5) | b5
            }
        }
    }

    /// Encodes a canonical [`Color`] into up to 4 native memory bytes (`[0..bytes_per_pixel]`).
    #[inline]
    pub const fn encode_bytes(self, color: Color) -> [u8; 4] {
        self.encode_u32(color).to_le_bytes()
    }
}

/// Geometry and pixel encoding metadata of an initialized framebuffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FramebufferInfo {
    /// Visible horizontal resolution in pixels.
    pub width: u32,
    /// Visible vertical resolution in pixels.
    pub height: u32,
    /// Total allocated vertical resolution in pixels (`2 * height` when double-buffered).
    pub virtual_height: u32,
    /// Number of bytes between the start of two consecutive scanlines (pitch).
    pub stride_bytes: u32,
    /// Pixel color channel layout.
    pub format: PixelFormat,
    /// Whether hardware page-flipping double-buffering is active.
    pub double_buffered: bool,
}

/// Linear scanout display device (e.g., BCM283x VideoCore IV Mailbox FB, Allwinner DE2, VirtIO-GPU).
pub trait FramebufferDevice {
    /// Initializes display scanout and allocates the backing framebuffer.
    fn init(&mut self) -> Result<FramebufferInfo, HalError>;

    /// Returns geometry and format metadata for the active framebuffer.
    fn info(&self) -> FramebufferInfo;

    /// Returns a mutable slice over the active draw buffer (the backbuffer when double-buffered).
    fn buffer_mut(&mut self) -> &mut [u8];

    /// Returns a mutable `u32` pixel slice over the active 32-bpp draw buffer when supported.
    ///
    /// Drivers with 4-byte-aligned 32-bit scanout surfaces (`Xrgb8888` / `Xbgr8888`) can expose
    /// direct zero-copy `&mut [u32]` access for software compositors such as `klastos-gfx`.
    fn pixels_u32_mut(&mut self) -> Option<&mut [u32]> {
        None
    }

    /// Fills the entire active draw buffer with `color`.
    fn clear(&mut self, color: Color) {
        let info = self.info();
        self.fill_rect(0, 0, info.width, info.height, color);
    }

    /// Fills the clipped rectangle `[x..x+width, y..y+height)` in the active draw buffer with `color`.
    fn fill_rect(&mut self, x: u32, y: u32, width: u32, height: u32, color: Color) {
        let info = self.info();
        if x >= info.width || y >= info.height || width == 0 || height == 0 {
            return;
        }
        let x_end = x.saturating_add(width).min(info.width) as usize;
        let y_end = y.saturating_add(height).min(info.height) as usize;
        let x_start = x as usize;
        let y_start = y as usize;
        let stride = info.stride_bytes as usize;
        let bpp = info.format.bytes_per_pixel();
        let encoded = info.format.encode_bytes(color);
        let pixel_bytes = &encoded[..bpp];

        let buf = self.buffer_mut();
        for row in y_start..y_end {
            let row_offset = row * stride;
            let start = row_offset + x_start * bpp;
            let end = row_offset + x_end * bpp;
            if end <= buf.len() {
                for dst in buf[start..end].chunks_exact_mut(bpp) {
                    dst.copy_from_slice(pixel_bytes);
                }
            }
        }
    }

    /// Blits a tightly-packed `width x height` [`Color`] bitmap into the active draw buffer at `(x, y)`.
    ///
    /// Pixels with `alpha == 0` ([`Color::TRANSPARENT`]) are skipped; non-zero alpha pixels are written.
    fn blit_bitmap(&mut self, x: u32, y: u32, width: u32, height: u32, pixels: &[Color]) {
        let info = self.info();
        if x >= info.width || y >= info.height || width == 0 || height == 0 {
            return;
        }
        let src_w = width as usize;
        let src_h = height as usize;
        if pixels.len() < src_w.saturating_mul(src_h) {
            return;
        }

        let draw_w = (info.width - x).min(width) as usize;
        let draw_h = (info.height - y).min(height) as usize;
        let x_start = x as usize;
        let y_start = y as usize;
        let stride = info.stride_bytes as usize;
        let bpp = info.format.bytes_per_pixel();
        let fmt = info.format;

        let buf = self.buffer_mut();
        for row in 0..draw_h {
            let src_row = &pixels[row * src_w..row * src_w + draw_w];
            let dst_row_start = (y_start + row) * stride + x_start * bpp;
            let dst_row_end = dst_row_start + draw_w * bpp;
            if dst_row_end > buf.len() {
                break;
            }
            for (col, &px) in src_row.iter().enumerate() {
                if px.a() == 0 {
                    continue;
                }
                let encoded = fmt.encode_bytes(px);
                let off = dst_row_start + col * bpp;
                buf[off..off + bpp].copy_from_slice(&encoded[..bpp]);
            }
        }
    }

    /// Commits the active draw buffer to display scanout (e.g., via double-buffered page flip).
    fn present(&mut self) -> Result<(), HalError>;
}
