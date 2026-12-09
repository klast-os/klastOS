// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Theme-aware alpha-mask renderer ([`draw_alpha_mask`]) and native KlastOS boot splash screen.

use crate::canvas::Canvas;
use crate::font::FONT_WIDTH;
use crate::layout::Rect;
use crate::logo::{
    LOGO_256_ALPHA, LOGO_256_MIDNIGHT_RGB, LOGO_SPLASH_SIZE, MASCOT_NAME, RELEASE_CODENAME,
};

/// Deep charcoal dark-theme boot splash background (`#0D1117`).
pub const SPLASH_DARK_BG: u32 = 0x0D1117;
/// Crisp snow-white dark-theme mascot ink & wordmark foreground (`#F0F6FC`).
pub const SPLASH_DARK_FG: u32 = 0xF0F6FC;

/// Warm off-white light-theme boot splash background (`#F5F5F0`).
pub const SPLASH_LIGHT_BG: u32 = 0xF5F5F0;
/// Deep charcoal light-theme mascot ink & wordmark foreground (`#1A1A1A`).
pub const SPLASH_LIGHT_FG: u32 = 0x1A1A1A;

/// Color palette for the native boot splash screen (supporting both dark and inverted light themes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SplashTheme {
    /// Foreground color for Mochi's strokes, `klastOS` wordmark, and primary text (`0x00RRGGBB`).
    pub fg_color: u32,
    /// Solid background fill behind the logo and screen (`0x00RRGGBB`).
    pub bg_color: u32,
    /// Secondary muted caption text color (`0x00RRGGBB`).
    pub muted_color: u32,
    /// 1px border color for the minimalist boot progress bar (`0x00RRGGBB`).
    pub bar_border_color: u32,
    /// Progress bar active fill color (`0x00RRGGBB`).
    pub bar_fill_color: u32,
}

impl SplashTheme {
    /// Default dark boot theme (`fg = 0xF0F6FC` crisp white on `bg = 0x0D1117` deep charcoal).
    pub const DARK: Self = Self {
        fg_color: SPLASH_DARK_FG,
        bg_color: SPLASH_DARK_BG,
        muted_color: 0x8B949E,
        bar_border_color: 0x30363D,
        bar_fill_color: 0x38BDF8,
    };

    /// Inverted light boot theme (`fg = 0x1A1A1A` charcoal ink on `bg = 0xF5F5F0` warm paper).
    pub const LIGHT: Self = Self {
        fg_color: SPLASH_LIGHT_FG,
        bg_color: SPLASH_LIGHT_BG,
        muted_color: 0x57606A,
        bar_border_color: 0x8C8C84,
        bar_fill_color: 0x0284C7,
    };
}

/// Blits an 8-bit single-channel `mask` (`width * height` bytes, where `255` = opaque `fg_color`
/// and `0` = `bg_color`) onto `fb` at `(dst_x, dst_y)` using fast integer alpha blending:
/// `out = (fg * alpha + bg * (255 - alpha)) / 255`.
#[allow(clippy::too_many_arguments)]
pub fn draw_alpha_mask(
    fb: &mut Canvas<'_>,
    mask: &[u8],
    width: u32,
    height: u32,
    dst_x: u32,
    dst_y: u32,
    fg_color: u32,
    bg_color: u32,
) {
    let needed = (width as usize).saturating_mul(height as usize);
    if width == 0 || height == 0 || mask.len() < needed {
        return;
    }
    let target = Rect::new(dst_x, dst_y, width, height);
    let Some(vis) = target
        .intersect(fb.clip)
        .and_then(|r| r.intersect(Rect::new(0, 0, fb.width, fb.height)))
    else {
        return;
    };

    let fg_enc = fb.encode(fg_color);
    let bg_enc = fb.encode(bg_color);

    let fg_c0 = fg_enc & 0xFF;
    let fg_c1 = (fg_enc >> 8) & 0xFF;
    let fg_c2 = (fg_enc >> 16) & 0xFF;

    let bg_c0 = bg_enc & 0xFF;
    let bg_c1 = (bg_enc >> 8) & 0xFF;
    let bg_c2 = (bg_enc >> 16) & 0xFF;

    let stride = fb.stride_pixels as usize;
    let mask_w = width as usize;
    let row_start = (vis.y - dst_y) as usize;
    let row_end = (vis.bottom() - dst_y) as usize;
    let col_start = (vis.x - dst_x) as usize;
    let col_end = (vis.right() - dst_x) as usize;

    for mr in row_start..row_end {
        let mask_row = mr * mask_w;
        let dst_row = (dst_y as usize + mr) * stride + dst_x as usize;
        if dst_row + col_end > fb.pixels.len() {
            break;
        }
        for mc in col_start..col_end {
            let alpha = mask[mask_row + mc] as u32;
            let px = if alpha == 0 {
                bg_enc
            } else if alpha == 255 {
                fg_enc
            } else {
                let inv = 255 - alpha;
                let c0 = (fg_c0 * alpha + bg_c0 * inv) / 255;
                let c1 = (fg_c1 * alpha + bg_c1 * inv) / 255;
                let c2 = (fg_c2 * alpha + bg_c2 * inv) / 255;
                0xFF00_0000 | (c2 << 16) | (c1 << 8) | c0
            };
            fb.pixels[dst_row + mc] = px;
        }
    }
}

/// Blits a packed 24-bit `[R, G, B]` sprite (`width * height * 3` bytes) onto `fb` at
/// `(dst_x, dst_y)`, respecting `fb`'s scissor clip and `XRGB8888`/`XBGR8888` channel order.
pub fn draw_rgb_sprite(
    fb: &mut Canvas<'_>,
    rgb: &[u8],
    width: u32,
    height: u32,
    dst_x: u32,
    dst_y: u32,
) {
    let needed = (width as usize)
        .saturating_mul(height as usize)
        .saturating_mul(3);
    if width == 0 || height == 0 || rgb.len() < needed {
        return;
    }
    let target = Rect::new(dst_x, dst_y, width, height);
    let Some(vis) = target
        .intersect(fb.clip)
        .and_then(|r| r.intersect(Rect::new(0, 0, fb.width, fb.height)))
    else {
        return;
    };

    let stride = fb.stride_pixels as usize;
    let row_w = width as usize;
    let row_start = (vis.y - dst_y) as usize;
    let row_end = (vis.bottom() - dst_y) as usize;
    let col_start = (vis.x - dst_x) as usize;
    let col_end = (vis.right() - dst_x) as usize;

    for sr in row_start..row_end {
        let src_row = sr * row_w;
        let dst_row = (dst_y as usize + sr) * stride + dst_x as usize;
        if dst_row + col_end > fb.pixels.len() {
            break;
        }
        for sc in col_start..col_end {
            let soff = (src_row + sc) * 3;
            let r = rgb[soff] as u32;
            let g = rgb[soff + 1] as u32;
            let b = rgb[soff + 2] as u32;
            fb.pixels[dst_row + sc] = fb.encode((r << 16) | (g << 8) | b);
        }
    }
}

/// Renders the full-screen native KlastOS boot splash (`256x256` Mochi mascot + minimalist
/// 1px-bordered step-by-step progress bar + stage caption) onto `fb`.
///
/// On [`SplashTheme::DARK`], renders the full-color *Midnight Microkernel* Mochi sprite
/// ([`LOGO_256_MIDNIGHT_RGB`]: ice-white fur, glossy dark eyes & woodcut ink, white sticker rim,
/// and electric-cyan aura). On light/custom themes, renders [`LOGO_256_ALPHA`] via
/// [`draw_alpha_mask`].
pub fn render_boot_splash(
    fb: &mut Canvas<'_>,
    theme: SplashTheme,
    arch_badge: &str,
    step: u32,
    total_steps: u32,
    stage_label: &str,
) {
    let sw = fb.width();
    let sh = fb.height();
    fb.fill_rect(Rect::new(0, 0, sw, sh), theme.bg_color);

    let total_block_h = LOGO_SPLASH_SIZE + 88;
    let logo_x = sw.saturating_sub(LOGO_SPLASH_SIZE) / 2;
    let logo_y = sh.saturating_sub(total_block_h) / 2;

    if theme.bg_color == SPLASH_DARK_BG {
        draw_rgb_sprite(
            fb,
            LOGO_256_MIDNIGHT_RGB,
            LOGO_SPLASH_SIZE,
            LOGO_SPLASH_SIZE,
            logo_x,
            logo_y,
        );
    } else {
        draw_alpha_mask(
            fb,
            LOGO_256_ALPHA,
            LOGO_SPLASH_SIZE,
            LOGO_SPLASH_SIZE,
            logo_x,
            logo_y,
            theme.fg_color,
            theme.bg_color,
        );
    }

    // Minimalist 1px-bordered progress bar directly underneath the 256x256 Mochi logo
    let bar_w = 280u32.min(sw.saturating_sub(48));
    let bar_h = 10u32;
    let bar_x = sw.saturating_sub(bar_w) / 2;
    let bar_y = logo_y + LOGO_SPLASH_SIZE + 20;

    fb.draw_border(Rect::new(bar_x, bar_y, bar_w, bar_h), theme.bar_border_color);
    let denom = total_steps.max(1);
    let clamped_step = step.min(denom);
    let inner_max_w = bar_w.saturating_sub(4);
    let fill_w = ((inner_max_w as u64 * clamped_step as u64) / denom as u64) as u32;
    if fill_w > 0 && bar_h > 4 {
        fb.fill_rect(
            Rect::new(bar_x + 2, bar_y + 2, fill_w, bar_h - 4),
            theme.bar_fill_color,
        );
    }

    // Release codename + architecture + active initialization stage label
    let subtitle_y = bar_y + bar_h + 14;
    if !stage_label.is_empty() {
        let st_w = (stage_label.chars().count() as u32) * FONT_WIDTH;
        let st_x = sw.saturating_sub(st_w) / 2;
        fb.draw_text(st_x, subtitle_y, stage_label, theme.fg_color, None);
    }

    // Compact footer caption: `v0.1.0 "Mochi" • Mascot: Mochi • <ARCH>`
    let mut cap_buf = [0u8; 96];
    let mut cap_len = 0usize;
    for part in [
        RELEASE_CODENAME,
        "  |  Mascot: ",
        MASCOT_NAME,
        "  |  ",
        arch_badge,
    ] {
        let b = part.as_bytes();
        let take = b.len().min(cap_buf.len().saturating_sub(cap_len));
        cap_buf[cap_len..cap_len + take].copy_from_slice(&b[..take]);
        cap_len += take;
    }
    if let Ok(cap_str) = core::str::from_utf8(&cap_buf[..cap_len]) {
        let cw = (cap_str.chars().count() as u32) * FONT_WIDTH;
        let cx = sw.saturating_sub(cw) / 2;
        fb.draw_text(cx, subtitle_y + 20, cap_str, theme.muted_color, None);
    }
}
