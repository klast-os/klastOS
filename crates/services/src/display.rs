// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! `DisplayActor`: KlastOS boot splash banner and live top status bar compositor actor.
//!
//! Exclusively owns any [`klastos_hal::FramebufferDevice`] implementation with zero `unsafe`
//! code, rendering the static boot splash card onto both pages of the double-buffered
//! scanout surface and incrementally updating the live top status bar (`KlastOS`, active
//! architecture `ARMv6` vs `AArch64`, formatted uptime, and real-time hardware ticks)
//! on every periodic [`Message::Tick`].

use core::fmt::{self, Write as _};

use klastos_gfx::{FONT_HEIGHT, FONT_WIDTH, glyph_8x16};
use klastos_hal::{Color, FramebufferDevice, FramebufferInfo};
use klastos_kernel::{Actor, Context, Message};

/// Canonical directory name registered by [`DisplayActor`].
pub const DISPLAY_ACTOR_NAME: &str = "display";

/// Height of the live top status bar in pixels (34px content + 2px accent border).
const STATUS_BAR_HEIGHT: u32 = 36;

// KlastOS Midnight Slate & Cyan palette
const COL_CANVAS_BG: Color = Color::from_hex(0x0B0F19);
const COL_STATUS_BG: Color = Color::from_hex(0x111927);
const COL_STATUS_BORDER: Color = Color::from_hex(0x38BDF8);
const COL_PILL_BG: Color = Color::from_hex(0x0284C7);
const COL_CARD_BG: Color = Color::from_hex(0x111827);
const COL_CARD_INSET: Color = Color::from_hex(0x0D1321);
const COL_CARD_BORDER: Color = Color::from_hex(0x1E293B);
const COL_ACCENT_CYAN: Color = Color::from_hex(0x38BDF8);
const COL_ACCENT_INDIGO: Color = Color::from_hex(0x818CF8);
const COL_ACCENT_MINT: Color = Color::from_hex(0x7DD3FC);
const COL_TEXT_BRIGHT: Color = Color::from_hex(0xF8FAFC);
const COL_TEXT_PRIMARY: Color = Color::from_hex(0xE2E8F0);
const COL_TEXT_MUTED: Color = Color::from_hex(0x94A3B8);
const COL_TEXT_LABEL: Color = Color::from_hex(0x64748B);
const COL_HEARTBEAT_ON: Color = Color::from_hex(0x22C55E);
const COL_HEARTBEAT_DIM: Color = Color::from_hex(0x15803D);

/// Fixed-capacity stack string buffer avoiding heap allocations on every 10 Hz HUD refresh.
struct StackBuf<const N: usize> {
    bytes: [u8; N],
    len: usize,
}

impl<const N: usize> StackBuf<N> {
    const fn new() -> Self {
        Self {
            bytes: [0; N],
            len: 0,
        }
    }

    fn as_str(&self) -> &str {
        core::str::from_utf8(&self.bytes[..self.len]).unwrap_or("")
    }
}

impl<const N: usize> fmt::Write for StackBuf<N> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let avail = N.saturating_sub(self.len);
        let take = s.len().min(avail);
        let slice = &s.as_bytes()[..take];
        self.bytes[self.len..self.len + take].copy_from_slice(slice);
        self.len += take;
        Ok(())
    }
}

/// Framebuffer HUD & boot splash actor owning a [`FramebufferDevice`].
pub struct DisplayActor<F: FramebufferDevice> {
    fb: F,
    active: bool,
    arch_name: &'static str,
    arch_detail: &'static str,
    board_name: &'static str,
    boot_ticks: u64,
    frames_presented: u64,
}

impl<F: FramebufferDevice> DisplayActor<F> {
    /// Wraps an initialized (or uninitialized) `fb` with platform labels for the splash & status bar.
    pub fn new(
        fb: F,
        active: bool,
        arch_name: &'static str,
        arch_detail: &'static str,
        board_name: &'static str,
    ) -> Self {
        Self {
            fb,
            active,
            arch_name,
            arch_detail,
            board_name,
            boot_ticks: 0,
            frames_presented: 0,
        }
    }

    fn draw_glyph_scaled(&mut self, x: u32, y: u32, ch: char, fg: Color, bg: Color, scale: u32) {
        let mask = glyph_8x16(ch);
        if scale == 1 {
            let mut pixels = [bg; (FONT_WIDTH * FONT_HEIGHT) as usize];
            for (row, &bits) in mask.iter().enumerate() {
                for col in 0..8usize {
                    if (bits & (0x80 >> col)) != 0 {
                        pixels[row * 8 + col] = fg;
                    }
                }
            }
            self.fb.blit_bitmap(x, y, FONT_WIDTH, FONT_HEIGHT, &pixels);
        } else if scale == 2 {
            const W2: usize = (FONT_WIDTH * 2) as usize;
            const H2: usize = (FONT_HEIGHT * 2) as usize;
            let mut pixels = [bg; W2 * H2];
            for (row, &bits) in mask.iter().enumerate() {
                for col in 0..8usize {
                    if (bits & (0x80 >> col)) != 0 {
                        let r0 = row * 2;
                        let c0 = col * 2;
                        pixels[r0 * W2 + c0] = fg;
                        pixels[r0 * W2 + c0 + 1] = fg;
                        pixels[(r0 + 1) * W2 + c0] = fg;
                        pixels[(r0 + 1) * W2 + c0 + 1] = fg;
                    }
                }
            }
            self.fb
                .blit_bitmap(x, y, FONT_WIDTH * 2, FONT_HEIGHT * 2, &pixels);
        } else {
            let s = scale.min(4);
            for (row, &bits) in mask.iter().enumerate() {
                for col in 0..8u32 {
                    let color = if (bits & (0x80 >> col)) != 0 { fg } else { bg };
                    if color.a() != 0 {
                        self.fb
                            .fill_rect(x + col * s, y + (row as u32) * s, s, s, color);
                    }
                }
            }
        }
    }

    fn draw_str(&mut self, mut x: u32, y: u32, text: &str, fg: Color, bg: Color, scale: u32) {
        let adv = FONT_WIDTH * scale;
        for ch in text.chars() {
            self.draw_glyph_scaled(x, y, ch, fg, bg, scale);
            x = x.saturating_add(adv);
        }
    }

    /// Blits a crisp 48x48 geometric KlastOS actor-mesh emblem using [`FramebufferDevice::blit_bitmap`].
    fn draw_emblem(&mut self, x: u32, y: u32) {
        const S: usize = 48;
        let mut icon = [Color::TRANSPARENT; S * S];

        for r in 0..S {
            for c in 0..S {
                // Rounded-square tile background with subtle dual-tone border
                let corner_cut = (r < 4 && c < 4 && (r + c) < 4)
                    || (r < 4 && c >= S - 4 && (r + (S - 1 - c)) < 4)
                    || (r >= S - 4 && c < 4 && ((S - 1 - r) + c) < 4)
                    || (r >= S - 4 && c >= S - 4 && ((S - 1 - r) + (S - 1 - c)) < 4);
                if corner_cut {
                    continue;
                }

                let is_border = r < 2 || r >= S - 2 || c < 2 || c >= S - 2;
                icon[r * S + c] = if is_border {
                    if r + c < S {
                        COL_ACCENT_CYAN
                    } else {
                        COL_ACCENT_INDIGO
                    }
                } else {
                    COL_CARD_INSET
                };
            }
        }

        // Stylized 'K' + 3 interconnected actor nodes inside the 48x48 emblem
        for r in 10..38 {
            for c in 12..17 {
                icon[r * S + c] = COL_TEXT_BRIGHT;
            }
        }
        for step in 0..14usize {
            // Upper arm -> top-right actor node
            let r_up = 23 - step;
            let c_up = 17 + step;
            // Lower arm -> bottom-right actor node
            let r_dn = 24 + step;
            let c_dn = 17 + step;
            for dr in 0..3usize {
                for dc in 0..4usize {
                    icon[(r_up + dr) * S + (c_up + dc)] = COL_ACCENT_CYAN;
                    icon[(r_dn - dr) * S + (c_dn + dc)] = COL_ACCENT_INDIGO;
                }
            }
        }
        // Actor node squares at endpoints
        for r in 8..15 {
            for c in 31..38 {
                icon[r * S + c] = COL_ACCENT_CYAN;
            }
        }
        for r in 33..40 {
            for c in 31..38 {
                icon[r * S + c] = COL_ACCENT_INDIGO;
            }
        }

        self.fb.blit_bitmap(x, y, S as u32, S as u32, &icon);
    }

    fn draw_bordered_box(
        &mut self,
        x: u32,
        y: u32,
        w: u32,
        h: u32,
        border: Color,
        fill: Color,
        thickness: u32,
    ) {
        self.fb.fill_rect(x, y, w, h, border);
        if w > thickness * 2 && h > thickness * 2 {
            self.fb.fill_rect(
                x + thickness,
                y + thickness,
                w - thickness * 2,
                h - thickness * 2,
                fill,
            );
        }
    }

    /// Renders the live top status bar into the active draw buffer (`y = 0..STATUS_BAR_HEIGHT`).
    fn render_status_bar(&mut self, elapsed_ticks: u64, clock_hz: u64) {
        let info = self.fb.info();
        if info.width == 0 || info.height < STATUS_BAR_HEIGHT {
            return;
        }

        // Bar background + 2px cyan bottom separator
        self.fb
            .fill_rect(0, 0, info.width, STATUS_BAR_HEIGHT - 2, COL_STATUS_BG);
        self.fb
            .fill_rect(0, STATUS_BAR_HEIGHT - 2, info.width, 2, COL_STATUS_BORDER);

        // Left OS Name badge: " KlastOS "
        self.fb.fill_rect(12, 5, 76, 24, COL_PILL_BG);
        self.draw_str(14, 9, " KlastOS ", COL_TEXT_BRIGHT, COL_PILL_BG, 1);

        // Active architecture label ("ARMv6" vs "AArch64")
        let mut arch_buf = StackBuf::<32>::new();
        let _ = write!(arch_buf, "Arch: {}", self.arch_name);
        self.draw_str(102, 9, arch_buf.as_str(), COL_ACCENT_MINT, COL_STATUS_BG, 1);

        // Compute formatted uptime from ticks + clock_hz
        let micros = if clock_hz == 1_000_000 {
            elapsed_ticks
        } else if clock_hz > 0 {
            ((elapsed_ticks as u128 * 1_000_000u128) / clock_hz as u128) as u64
        } else {
            0
        };
        let tenths = (micros / 100_000) % 10;
        let total_secs = micros / 1_000_000;
        let secs = total_secs % 60;
        let mins = (total_secs / 60) % 60;
        let hours = total_secs / 3600;

        let mut right_buf = StackBuf::<64>::new();
        let _ = write!(
            right_buf,
            "Uptime {:02}:{:02}:{:02}.{} | Ticks: {}",
            hours, mins, secs, tenths, elapsed_ticks
        );
        let right_str = right_buf.as_str();
        let text_px = (right_str.len() as u32) * FONT_WIDTH;
        let right_x = info.width.saturating_sub(text_px + 34).max(250);
        self.draw_str(
            right_x,
            9,
            right_str,
            COL_TEXT_PRIMARY,
            COL_STATUS_BG,
            1,
        );

        // Live heartbeat indicator square (pulses every 500 ms)
        let pulse_on = ((micros / 500_000) & 1) == 0;
        let dot_col = if pulse_on {
            COL_HEARTBEAT_ON
        } else {
            COL_HEARTBEAT_DIM
        };
        self.fb
            .fill_rect(info.width.saturating_sub(20), 12, 10, 10, dot_col);
    }

    /// Renders the full static boot splash banner + initial status bar onto the current draw buffer.
    fn render_full_splash(&mut self, info: FramebufferInfo, elapsed_ticks: u64, clock_hz: u64) {
        // 1. Clear full canvas below status bar
        self.fb.clear(COL_CANVAS_BG);

        // 2. Render live top status bar
        self.render_status_bar(elapsed_ticks, clock_hz);

        // 3. Centered boot splash banner card
        let card_w = 800u32.min(info.width.saturating_sub(32));
        let card_h = 432u32.min(info.height.saturating_sub(STATUS_BAR_HEIGHT + 32));
        let card_x = (info.width.saturating_sub(card_w)) / 2;
        let card_y = STATUS_BAR_HEIGHT
            + (info.height.saturating_sub(STATUS_BAR_HEIGHT + card_h)) / 2;

        self.draw_bordered_box(
            card_x,
            card_y,
            card_w,
            card_h,
            COL_CARD_BORDER,
            COL_CARD_BG,
            2,
        );

        // Dual-tone top accent ribbon inside card
        let half_w = (card_w - 4) / 2;
        self.fb
            .fill_rect(card_x + 2, card_y + 2, half_w, 4, COL_ACCENT_CYAN);
        self.fb.fill_rect(
            card_x + 2 + half_w,
            card_y + 2,
            card_w - 4 - half_w,
            4,
            COL_ACCENT_INDIGO,
        );

        // Header: 48x48 emblem + 3x "KlastOS" + version pill + subtitle
        let inner_x = card_x + 40;
        let header_y = card_y + 34;
        self.draw_emblem(inner_x, header_y);

        let title_x = inner_x + 66;
        self.draw_str(
            title_x,
            header_y,
            "KlastOS",
            COL_TEXT_BRIGHT,
            COL_CARD_BG,
            3,
        );

        let ver_x = title_x + 7 * FONT_WIDTH * 3 + 16;
        self.fb.fill_rect(ver_x, header_y + 16, 68, 24, COL_CARD_INSET);
        self.draw_str(
            ver_x + 6,
            header_y + 20,
            concat!("v", env!("CARGO_PKG_VERSION")),
            COL_ACCENT_CYAN,
            COL_CARD_INSET,
            1,
        );

        self.draw_str(
            inner_x,
            header_y + 62,
            "Experimental Non-POSIX Cooperative Actor-Based Microkernel",
            COL_TEXT_MUTED,
            COL_CARD_BG,
            1,
        );

        // Divider line
        let div_y = header_y + 90;
        self.fb
            .fill_rect(inner_x, div_y, card_w.saturating_sub(80), 2, COL_CARD_BORDER);

        // Hardware & runtime metadata rows
        let rows_y = div_y + 20;
        let val_x = inner_x + 152;
        let line_step = 28u32;

        self.draw_str(inner_x, rows_y, "Architecture :", COL_TEXT_LABEL, COL_CARD_BG, 1);
        self.draw_str(val_x, rows_y, self.arch_detail, COL_ACCENT_MINT, COL_CARD_BG, 1);

        self.draw_str(
            inner_x,
            rows_y + line_step,
            "Target Board :",
            COL_TEXT_LABEL,
            COL_CARD_BG,
            1,
        );
        self.draw_str(
            val_x,
            rows_y + line_step,
            self.board_name,
            COL_TEXT_PRIMARY,
            COL_CARD_BG,
            1,
        );

        let mut fb_desc = StackBuf::<64>::new();
        let buf_mode = if info.double_buffered {
            "Double-Buffered 2x Page-Flip"
        } else {
            "Single-Buffered Linear"
        };
        let _ = write!(
            fb_desc,
            "VideoCore IV {}x{}x32 ({})",
            info.width, info.height, buf_mode
        );
        self.draw_str(
            inner_x,
            rows_y + line_step * 2,
            "Framebuffer  :",
            COL_TEXT_LABEL,
            COL_CARD_BG,
            1,
        );
        self.draw_str(
            val_x,
            rows_y + line_step * 2,
            fb_desc.as_str(),
            COL_TEXT_PRIMARY,
            COL_CARD_BG,
            1,
        );

        self.draw_str(
            inner_x,
            rows_y + line_step * 3,
            "Microkernel  :",
            COL_TEXT_LABEL,
            COL_CARD_BG,
            1,
        );
        self.draw_str(
            val_x,
            rows_y + line_step * 3,
            "no_std + Free-List Heap + Isolated Message Inboxes (GPLv3)",
            COL_TEXT_PRIMARY,
            COL_CARD_BG,
            1,
        );

        self.draw_str(
            inner_x,
            rows_y + line_step * 4,
            "Active Actors:",
            COL_TEXT_LABEL,
            COL_CARD_BG,
            1,
        );
        self.draw_str(
            val_x,
            rows_y + line_step * 4,
            "telemetry  |  display  |  shell (UART0 115200 8N1)",
            COL_ACCENT_CYAN,
            COL_CARD_BG,
            1,
        );

        // Footer callout box
        let footer_y = card_y + card_h - 62;
        let footer_w = card_w.saturating_sub(80);
        self.draw_bordered_box(
            inner_x,
            footer_y,
            footer_w,
            38,
            COL_CARD_BORDER,
            COL_CARD_INSET,
            1,
        );
        self.draw_str(
            inner_x + 16,
            footer_y + 11,
            "UART CLI ready at klastos>  --  Try: help, actors, mem, uptime, ping",
            COL_TEXT_MUTED,
            COL_CARD_INSET,
            1,
        );
    }
}

impl<F: FramebufferDevice> Actor for DisplayActor<F> {
    fn name(&self) -> &'static str {
        DISPLAY_ACTOR_NAME
    }

    fn handle(&mut self, msg: Message, ctx: &mut Context<'_>) {
        match msg {
            Message::Bootstrap => {
                self.boot_ticks = ctx.now_ticks();
                if !self.active {
                    return;
                }
                let info = self.fb.info();
                let clock_hz = ctx.clock_hz();

                // Draw static splash + initial status bar to Backbuffer (Page 1) and flip to display it.
                self.render_full_splash(info, 0, clock_hz);
                if self.fb.present().is_ok() {
                    self.frames_presented += 1;
                    // Populate the second page (Page 0) with the identical static splash so subsequent
                    // 10 Hz `Tick` frames only need to redraw the 36px top status bar before flipping.
                    if info.double_buffered {
                        self.render_full_splash(info, 0, clock_hz);
                    }
                } else {
                    self.active = false;
                }
            }

            Message::Tick {
                now_ticks,
                clock_hz,
            } => {
                if !self.active {
                    return;
                }
                let elapsed = now_ticks.saturating_sub(self.boot_ticks);
                self.render_status_bar(elapsed, clock_hz);
                if self.fb.present().is_ok() {
                    self.frames_presented += 1;
                }
            }

            Message::Ping {
                reply_to,
                seq,
                sent_ticks,
            } => {
                let _ = ctx.send(
                    reply_to,
                    Message::Pong {
                        from: ctx.self_id(),
                        seq,
                        sent_ticks,
                    },
                );
            }

            Message::SerialRx(_)
            | Message::ConsoleWrite(_)
            | Message::Pong { .. }
            | Message::QueryTelemetry { .. }
            | Message::TelemetryResponse { .. }
            | Message::KernelStatsSnapshot { .. }
            | Message::CreateWindow { .. }
            | Message::SetWindowTitle { .. }
            | Message::WindowCreated { .. }
            | Message::WindowResized { .. }
            | Message::WindowClosed { .. }
            | Message::SubmitDrawList { .. }
            | Message::WmCommand { .. }
            | Message::WmResponse { .. }
            | Message::NetQueryStatus { .. }
            | Message::NetStatusResponse(_)
            | Message::NetSetEpoch { .. }
            | Message::NetSyncNtp { .. }
            | Message::NetIcmpPing { .. }
            | Message::NetCommandResponse { .. }
            | Message::HttpFetchRequest { .. }
            | Message::HttpFetchResponse { .. }
            | Message::StorageRequest { .. }
            | Message::StorageResponse(_)
            | Message::StoragePumpBlob
            | Message::FirmwareQueryStatus { .. }
            | Message::FirmwareReload { .. }
            | Message::FirmwareStatusResponse(_)
            | _ => {}
        }
    }
}
