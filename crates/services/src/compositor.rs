// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! `CompositorActor`: `KlastWM`-style tiling & monocle window compositor for KlastOS.
//!
//! Client actors never touch framebuffer memory directly. Instead, each window (`WindowId`)
//! is owned by an isolated [`Actor`] that submits retained [`DrawList`] batches (`Clear`,
//! `FillRect`, `DrawText`, `DrawBorder`). `CompositorActor` arranges windows in either
//! **Master-Stack Tiling** or **Monocle** mode, renders minimalist window chrome + a top
//! workspace status bar into the offscreen backbuffer via [`klastos_gfx::Canvas`], and
//! page-flips via [`FramebufferDevice::present`] on a 40 FPS tick cadence whenever dirty.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::{self, Write as _};

use klastos_gfx::{
    Canvas, FONT_HEIGHT, FONT_WIDTH, LOGO_96_ALPHA, LOGO_256_MIDNIGHT_RGB, LOGO_BADGE_SIZE,
    LOGO_SPLASH_SIZE, MASCOT_NAME, RELEASE_CODENAME, SplashTheme, draw_alpha_mask, draw_rgb_sprite,
    render_boot_splash,
};
use klastos_gfx::Rect;
use klastos_hal::{Color, FramebufferDevice, PixelFormat};

/// Presents a single step of the native `#0D1117` Mochi `256x256` boot splash screen directly
/// to `fb` during early `kmain()` hardware and actor bring-up before the scheduler loop starts.
pub fn present_boot_splash_step<F: FramebufferDevice>(
    fb: &mut F,
    fb_online: bool,
    arch_badge: &str,
    step: u32,
    total_steps: u32,
    stage_label: &str,
) {
    if !fb_online {
        return;
    }
    let info = fb.info();
    if info.width == 0 || info.height == 0 {
        return;
    }
    let bgr_swap = matches!(info.format, PixelFormat::Xbgr8888 | PixelFormat::Rgb888);
    let stride_px = (info.stride_bytes / 4).max(info.width);
    if let Some(hw_pixels) = fb.pixels_u32_mut() {
        let mut canvas = Canvas::new(hw_pixels, info.width, info.height, stride_px, bgr_swap);
        render_boot_splash(
            &mut canvas,
            SplashTheme::DARK,
            arch_badge,
            step,
            total_steps,
            stage_label,
        );
        let _ = fb.present();
    }
}
use klastos_kernel::{
    Actor, ActorId, Context, DrawCommand, DrawList, HeapStats, Message, StorageCmd, StorageEvent,
    SystemCmd, WindowId, WmAction, WmLayoutMode, WmWindowInfo,
};

use crate::shell::{SHELL_ACTOR_NAME, ShellActor};
use crate::storage::{FIRST_BOOT_MARKER_PATH, STORAGE_ACTOR_NAME};

/// Exact final confirmation line displayed on screen and UART once `StorageCmd::FlushAndSync` completes.
pub const SAFE_POWEROFF_MESSAGE: &str =
    "SD card synced. It is now safe to unplug your Raspberry Pi.";

/// Disambiguation window (`35 ms`) distinguishing a standalone `Esc` keypress from an
/// `Alt+<key>` (`ESC <key>`) or ANSI CSI (`ESC [ ...`) terminal sequence.
const WM_ESC_DISAMBIG_US: u64 = 35_000;

/// Cheat-sheet rows `(shortcut_or_cmd, description)` shared by the graphical Welcome modal
/// and the `welcome` / `guide` CLI card.
const WELCOME_WM_ROWS: [(&str, &str); 4] = [
    ("Alt + Enter", "Open a new terminal window"),
    ("Alt + Tab", "Switch focus to next window  (Ctrl+N)"),
    ("Alt + M", "Toggle full-screen Monocle   (Ctrl+T)"),
    ("Alt + Q", "Close the active window"),
];

const WELCOME_CMD_ROWS: [(&str, &str); 5] = [
    ("ls / cat <file>", "List files and read documents"),
    ("edit <file.ks>", "Open the KlastEdit text editor"),
    ("run /examples/en/hello.ks", "Run a KlastScript program"),
    ("", "(or /examples/ro/salut.ks)"),
    ("games / help", "Built-in arcade games or CLI commands"),
];

const WELCOME_SHUTDOWN_ROW: (&str, &str) = (
    "shutdown (or Alt+Shift+Q)",
    "Flush SD card data & safe power-off",
);

/// Formats the box-drawn **Welcome & Quick-Start Guide** card for terminal / UART output
/// (`welcome` or `guide` command in `ShellActor`, and headless first-boot notice).
pub fn format_welcome_guide_card() -> String {
    let mut out = String::with_capacity(1280);
    let _ = writeln!(
        out,
        "╔════════════════════════════════════════════════════════════════════╗"
    );
    let hdr = format!(
        "  (=^.^=)  Welcome to KlastOS {}!  (Mascot: {})",
        RELEASE_CODENAME, MASCOT_NAME
    );
    let _ = writeln!(out, "║{:<68}║", hdr);
    let _ = writeln!(
        out,
        "╠─ Navigating KlastWM (Tiling Window Manager) ───────────────────────╣"
    );
    for (k, desc) in WELCOME_WM_ROWS {
        let _ = writeln!(out, "║  {:<25} {:<40}║", k, desc);
    }
    let _ = writeln!(
        out,
        "╠─ Essential Terminal Commands ──────────────────────────────────────╣"
    );
    for (k, desc) in WELCOME_CMD_ROWS {
        let _ = writeln!(out, "║  {:<25} {:<40}║", k, desc);
    }
    let _ = writeln!(
        out,
        "╠─ Safe Power-Off ───────────────────────────────────────────────────╣"
    );
    let _ = writeln!(
        out,
        "║  {:<25} {:<40}║",
        WELCOME_SHUTDOWN_ROW.0, WELCOME_SHUTDOWN_ROW.1
    );
    let _ = writeln!(
        out,
        "╚════════════════════════════════════════════════════════════════════╝"
    );
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ShutdownPhase {
    Running,
    StoppingActors,
    SyncingStorage,
    SafeToUnplug,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WmEscState {
    Normal,
    SawEsc { at_us: u64 },
    InCsi { buf: [u8; 8], len: usize },
}

/// Canonical directory name registered by [`CompositorActor`].
pub const COMPOSITOR_ACTOR_NAME: &str = "compositor";

const TOP_BAR_HEIGHT: u32 = 26;
const TITLE_BAR_HEIGHT: u32 = 21;
const OUTER_GAP: u32 = 6;
const TILE_GAP: u32 = 6;
/// Duration of the native `256x256` Mochi boot splash screen (`48` ticks = 1.2s @ 40 FPS).
const BOOT_SPLASH_TICKS: u32 = 48;

// KlastWM Midnight Slate & Electric Cyan theme (`0x00RRGGBB`)
const COL_DESKTOP_BG: u32 = 0x070B12;
const COL_TOPBAR_BG: u32 = 0x0D1422;
const COL_TOPBAR_BORDER: u32 = 0x1E293B;
const COL_WS_PILL_BG: u32 = 0x0284C7;
const COL_MODE_TILING_BG: u32 = 0x0F2942;
const COL_MODE_MONOCLE_BG: u32 = 0x231F4B;
const COL_TAB_ACTIVE_BG: u32 = 0x17253B;
const COL_TAB_INACTIVE_BG: u32 = 0x0F172A;

const COL_WIN_BG_DEFAULT: u32 = 0x0B101B;
const COL_BORDER_FOCUSED: u32 = 0x38BDF8;
const COL_BORDER_UNFOCUSED: u32 = 0x293548;
const COL_TITLE_FOCUSED_BG: u32 = 0x132238;
const COL_TITLE_UNFOCUSED_BG: u32 = 0x0F1726;

const COL_TEXT_BRIGHT: u32 = 0xF8FAFC;
const COL_TEXT_PRIMARY: u32 = 0xE2E8F0;
const COL_TEXT_MUTED: u32 = 0x94A3B8;
const COL_TEXT_DIM: u32 = 0x64748B;
const COL_ACCENT_CYAN: u32 = 0x38BDF8;
const COL_ACCENT_INDIGO: u32 = 0xA5B4FC;
const COL_ACCENT_MINT: u32 = 0x4ADE80;

/// Fixed-capacity stack formatter avoiding heap churn while painting the top status bar.
struct StackText<const N: usize> {
    buf: [u8; N],
    len: usize,
}

impl<const N: usize> StackText<N> {
    const fn new() -> Self {
        Self {
            buf: [0; N],
            len: 0,
        }
    }

    fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }
}

impl<const N: usize> fmt::Write for StackText<N> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let avail = N.saturating_sub(self.len);
        let take = s.len().min(avail);
        self.buf[self.len..self.len + take].copy_from_slice(&s.as_bytes()[..take]);
        self.len += take;
        Ok(())
    }
}

struct ManagedWindow {
    id: WindowId,
    owner: ActorId,
    title: String,
    accepts_input: bool,
    outer_rect: Rect,
    content_rect: Rect,
    visible: bool,
    focused: bool,
    draw_list: DrawList,
}

/// `KlastWM`-inspired cooperative window manager and software compositor actor.
pub struct CompositorActor<F: FramebufferDevice> {
    fb: F,
    active: bool,
    arch_badge: &'static str,
    layout_mode: WmLayoutMode,
    windows: Vec<ManagedWindow>,
    next_window_id: u32,
    focused_window: Option<WindowId>,
    shell_actor: Option<ActorId>,
    boot_ticks: u64,
    latest_ticks: u64,
    clock_hz: u64,
    last_rendered_sec: u64,
    tick_counter: u64,
    splash_ticks_remaining: u32,
    heap: HeapStats,
    dirty: bool,
    frames_presented: u64,
    fallback_pixels: Vec<u32>,
    fallback_colors: Vec<Color>,
    welcome_probe_pending: bool,
    welcome_visible: bool,
    welcome_persist_on_dismiss: bool,
    esc_state: WmEscState,
    shutdown_phase: ShutdownPhase,
    secondary_term_seq: u32,
}

impl<F: FramebufferDevice> CompositorActor<F> {
    /// Constructs a new [`CompositorActor`] owning `fb`.
    pub fn new(fb: F, active: bool, arch_badge: &'static str) -> Self {
        Self {
            fb,
            active,
            arch_badge,
            layout_mode: WmLayoutMode::Tiling,
            windows: Vec::with_capacity(8),
            next_window_id: 1,
            focused_window: None,
            shell_actor: None,
            boot_ticks: 0,
            latest_ticks: 0,
            clock_hz: 1_000_000,
            last_rendered_sec: u64::MAX,
            tick_counter: 0,
            splash_ticks_remaining: BOOT_SPLASH_TICKS,
            heap: HeapStats::default(),
            dirty: true,
            frames_presented: 0,
            fallback_pixels: Vec::new(),
            fallback_colors: Vec::new(),
            welcome_probe_pending: false,
            welcome_visible: false,
            welcome_persist_on_dismiss: false,
            esc_state: WmEscState::Normal,
            shutdown_phase: ShutdownPhase::Running,
            secondary_term_seq: 1,
        }
    }

    /// Returns `true` when the centered First-Boot / Quick-Start Welcome modal is currently displayed.
    pub const fn is_welcome_visible(&self) -> bool {
        self.welcome_visible
    }

    /// Returns `true` once the safe shutdown sequence has reached the final safe-to-unplug screen.
    pub const fn is_safe_to_unplug(&self) -> bool {
        matches!(self.shutdown_phase, ShutdownPhase::SafeToUnplug)
    }

    fn compute_content_rect(outer: Rect) -> Rect {
        let inner = outer.inset(1);
        let (_title_rect, content) = inner.split_top(TITLE_BAR_HEIGHT);
        content
    }

    fn workspace_rect(&self) -> Rect {
        let info = self.fb.info();
        if info.width == 0 || info.height <= TOP_BAR_HEIGHT {
            return Rect::new(0, 0, 1024, 742);
        }
        let (_bar, rest) = Rect::new(0, 0, info.width, info.height).split_top(TOP_BAR_HEIGHT);
        rest.inset(OUTER_GAP)
    }

    /// Recomputes Master-Stack or Monocle window geometry and notifies affected client actors.
    fn recompute_layout(&mut self, skip_notify: Option<WindowId>, ctx: &mut Context<'_>) {
        if self.windows.is_empty() {
            self.focused_window = None;
            self.dirty = true;
            return;
        }

        // Ensure `focused_window` refers to a live window.
        let focus_valid = self
            .focused_window
            .is_some_and(|fid| self.windows.iter().any(|w| w.id == fid));
        if !focus_valid {
            self.focused_window = self.windows.last().map(|w| w.id);
        }

        let ws = self.workspace_rect();
        let count = self.windows.len();

        match self.layout_mode {
            WmLayoutMode::Tiling => {
                if count == 1 {
                    self.windows[0].outer_rect = ws;
                    self.windows[0].visible = true;
                } else {
                    let (master, stack_col) = ws.split_h_ratio(56, 100, TILE_GAP);
                    self.windows[0].outer_rect = master;
                    self.windows[0].visible = true;
                    let stack_count = count - 1;
                    for (stack_idx, win) in self.windows[1..].iter_mut().enumerate() {
                        win.outer_rect = stack_col.stack_slot_v(stack_count, stack_idx, TILE_GAP);
                        win.visible = true;
                    }
                }
            }
            WmLayoutMode::Monocle => {
                for win in &mut self.windows {
                    win.outer_rect = ws;
                    win.visible = Some(win.id) == self.focused_window;
                }
            }
        }

        let focused_id = self.focused_window;
        for win in &mut self.windows {
            let new_content = Self::compute_content_rect(win.outer_rect);
            let new_focused = Some(win.id) == focused_id;
            let changed = win.content_rect != new_content || win.focused != new_focused;
            win.content_rect = new_content;
            win.focused = new_focused;

            if changed && Some(win.id) != skip_notify {
                let _ = ctx.send(
                    win.owner,
                    Message::WindowResized {
                        window_id: win.id,
                        content_width: new_content.width,
                        content_height: new_content.height,
                        focused: new_focused,
                    },
                );
            }
        }

        self.dirty = true;
    }

    fn elapsed_seconds(&self) -> u64 {
        let elapsed_ticks = self.latest_ticks.saturating_sub(self.boot_ticks);
        if self.clock_hz == 0 {
            0
        } else {
            elapsed_ticks / self.clock_hz
        }
    }

    fn paint_scene(
        canvas: &mut Canvas<'_>,
        arch_badge: &str,
        layout_mode: WmLayoutMode,
        windows: &[ManagedWindow],
        focused_window: Option<WindowId>,
        heap: &HeapStats,
        elapsed_secs: u64,
    ) {
        let screen = Rect::new(0, 0, canvas.width(), canvas.height());
        let (top_bar, desktop_rect) = screen.split_top(TOP_BAR_HEIGHT);

        // 1. Desktop background
        canvas.fill_rect(desktop_rect, COL_DESKTOP_BG);

        // 2. Minimalist top status bar
        canvas.fill_rect(top_bar, COL_TOPBAR_BG);
        if top_bar.height > 1 {
            canvas.draw_hline(0, top_bar.bottom() - 1, top_bar.width, COL_TOPBAR_BORDER);
        }

        // Left: Workspace pill
        let mut cursor_x = 6u32;
        let ws_label = " 1:klast ";
        let ws_w = (ws_label.len() as u32) * FONT_WIDTH;
        canvas.fill_rect(Rect::new(cursor_x, 3, ws_w, 19), COL_WS_PILL_BG);
        canvas.draw_text(cursor_x, 5, ws_label, COL_TEXT_BRIGHT, None);
        cursor_x += ws_w + 6;

        // Active layout badge: ` []= TILING ` vs ` [M] MONOCLE (N) `
        let mut mode_text = StackText::<28>::new();
        let (mode_bg, mode_fg) = match layout_mode {
            WmLayoutMode::Tiling => {
                let _ = write!(mode_text, " []= TILING ");
                (COL_MODE_TILING_BG, COL_ACCENT_CYAN)
            }
            WmLayoutMode::Monocle => {
                let _ = write!(mode_text, " [M] MONOCLE ({}) ", windows.len());
                (COL_MODE_MONOCLE_BG, COL_ACCENT_INDIGO)
            }
        };
        let mode_str = mode_text.as_str();
        let mode_w = (mode_str.len() as u32) * FONT_WIDTH;
        let mode_rect = Rect::new(cursor_x, 3, mode_w, 19);
        canvas.fill_rect(mode_rect, mode_bg);
        canvas.draw_border(mode_rect, COL_TOPBAR_BORDER);
        canvas.draw_text(cursor_x, 5, mode_str, mode_fg, None);
        cursor_x += mode_w + 8;

        // Right-aligned telemetry summary: `<ARCH> │ Heap: used/total KiB │ Up: HH:MM:SS`
        let hours = elapsed_secs / 3600;
        let mins = (elapsed_secs / 60) % 60;
        let secs = elapsed_secs % 60;
        let used_kib = heap.used_bytes.div_ceil(1024);
        let total_kib = heap.total_bytes / 1024;

        let mut right_text = StackText::<80>::new();
        let _ = write!(
            right_text,
            "{} │ Heap {}/{} KiB │ Up {:02}:{:02}:{:02}",
            arch_badge, used_kib, total_kib, hours, mins, secs
        );
        let right_str = right_text.as_str();
        let right_chars = right_str.chars().count() as u32;
        let right_w = right_chars * FONT_WIDTH;
        let right_x = canvas.width().saturating_sub(right_w + 10);
        canvas.draw_text(right_x, 5, right_str, COL_TEXT_PRIMARY, None);

        // Window tab list between `cursor_x` and `right_x - 8`
        let max_tab_right = right_x.saturating_sub(8);
        for win in windows {
            if cursor_x + 48 >= max_tab_right {
                break;
            }
            let is_focus = Some(win.id) == focused_window;
            let base_name = win.title.split_whitespace().next().unwrap_or(&win.title);
            let short_title: String = base_name.chars().take(12).collect();
            let mut tab_label = StackText::<24>::new();
            if is_focus {
                let _ = write!(tab_label, " *{}:{} ", win.id.0, short_title);
            } else {
                let _ = write!(tab_label, " {}:{} ", win.id.0, short_title);
            }
            let tab_str = tab_label.as_str();
            let tab_w = ((tab_str.chars().count() as u32) * FONT_WIDTH)
                .min(max_tab_right.saturating_sub(cursor_x));
            let tab_rect = Rect::new(cursor_x, 3, tab_w, 19);
            if is_focus {
                canvas.fill_rect(tab_rect, COL_TAB_ACTIVE_BG);
                canvas.fill_rect(
                    Rect::new(tab_rect.x, tab_rect.bottom() - 2, tab_rect.width, 2),
                    COL_ACCENT_CYAN,
                );
                let mut tab_cv = canvas.sub_canvas(tab_rect);
                tab_cv.draw_text(cursor_x, 5, tab_str, COL_TEXT_BRIGHT, None);
            } else {
                canvas.fill_rect(tab_rect, COL_TAB_INACTIVE_BG);
                let mut tab_cv = canvas.sub_canvas(tab_rect);
                tab_cv.draw_text(cursor_x, 5, tab_str, COL_TEXT_DIM, None);
            }
            cursor_x += tab_w + 4;
        }

        // 3. Managed windows (or centered `256x256` Midnight Mochi desktop watermark when empty)
        if windows.is_empty() {
            let lx = canvas.width().saturating_sub(LOGO_SPLASH_SIZE) / 2;
            let ly = desktop_rect.y + desktop_rect.height.saturating_sub(LOGO_SPLASH_SIZE + 32) / 2;
            draw_rgb_sprite(
                canvas,
                LOGO_256_MIDNIGHT_RGB,
                LOGO_SPLASH_SIZE,
                LOGO_SPLASH_SIZE,
                lx,
                ly,
            );
            let msg = "KlastWM Compositor ready — waiting for client actor windows...";
            let msg_w = (msg.len() as u32) * FONT_WIDTH;
            let mx = canvas.width().saturating_sub(msg_w) / 2;
            canvas.draw_text(mx, ly + LOGO_SPLASH_SIZE + 12, msg, COL_TEXT_DIM, None);
            return;
        }

        for win in windows {
            if !win.visible || win.outer_rect.is_empty() {
                continue;
            }
            let is_focus = Some(win.id) == focused_window;
            let border_col = if is_focus {
                COL_BORDER_FOCUSED
            } else {
                COL_BORDER_UNFOCUSED
            };
            let title_bg = if is_focus {
                COL_TITLE_FOCUSED_BG
            } else {
                COL_TITLE_UNFOCUSED_BG
            };

            // Outer 1px window border
            canvas.draw_border(win.outer_rect, border_col);

            // Inner window header bar (20px + 1px bottom rule)
            let inner = win.outer_rect.inset(1);
            let (title_bar, content_rect) = inner.split_top(TITLE_BAR_HEIGHT);
            if !title_bar.is_empty() {
                canvas.fill_rect(title_bar, title_bg);
                if title_bar.height > 1 {
                    canvas.draw_hline(
                        title_bar.x,
                        title_bar.bottom() - 1,
                        title_bar.width,
                        border_col,
                    );
                }

                let mut title_cv = canvas.sub_canvas(title_bar.inset_xy(6, 0));
                let mut hdr = StackText::<96>::new();
                if is_focus {
                    let _ = write!(hdr, "▶ [{}] {}", win.id, win.title);
                } else {
                    let _ = write!(hdr, "  [{}] {}", win.id, win.title);
                }
                let title_fg = if is_focus {
                    COL_TEXT_BRIGHT
                } else {
                    COL_TEXT_MUTED
                };
                title_cv.draw_text(title_bar.x + 6, title_bar.y + 2, hdr.as_str(), title_fg, None);

                // Right-side badge inside title bar (`cols x rows` + focus indicator)
                let cols = content_rect.width / FONT_WIDTH;
                let rows = content_rect.height / 16;
                let mut geom = StackText::<32>::new();
                if is_focus {
                    let _ = write!(geom, "FOCUS {}x{}", cols, rows);
                } else {
                    let _ = write!(geom, "{}x{}", cols, rows);
                }
                let geom_str = geom.as_str();
                let geom_w = (geom_str.len() as u32) * FONT_WIDTH;
                if title_bar.width > geom_w + 140 {
                    let gx = title_bar.right().saturating_sub(geom_w + 8);
                    let gcol = if is_focus {
                        COL_ACCENT_MINT
                    } else {
                        COL_TEXT_DIM
                    };
                    title_cv.draw_text(gx, title_bar.y + 2, geom_str, gcol, None);
                }
            }

            // Replay client's retained DrawList strictly clipped to `content_rect`
            if content_rect.is_empty() {
                continue;
            }
            let mut client_cv = canvas.sub_canvas(content_rect);
            if win.draw_list.commands.is_empty() {
                client_cv.clear(COL_WIN_BG_DEFAULT);
                continue;
            }

            let ox = content_rect.x;
            let oy = content_rect.y;
            for cmd in &win.draw_list.commands {
                match cmd {
                    DrawCommand::Clear { color } => {
                        client_cv.clear(*color);
                    }
                    DrawCommand::FillRect { rect, color } => {
                        client_cv.fill_rect(rect.translate(ox, oy), *color);
                    }
                    DrawCommand::DrawText {
                        x,
                        y,
                        text,
                        fg,
                        bg,
                    } => {
                        client_cv.draw_text(
                            ox.saturating_add(*x),
                            oy.saturating_add(*y),
                            text,
                            *fg,
                            *bg,
                        );
                    }
                    DrawCommand::DrawBorder { rect, color } => {
                        client_cv.draw_border(rect.translate(ox, oy), *color);
                    }
                    DrawCommand::DrawLogo96 { x, y, fg } => {
                        client_cv.blit_alpha_mask(
                            ox.saturating_add(*x),
                            oy.saturating_add(*y),
                            LOGO_BADGE_SIZE,
                            LOGO_BADGE_SIZE,
                            LOGO_96_ALPHA,
                            *fg,
                        );
                    }
                    DrawCommand::DrawLine {
                        x0,
                        y0,
                        x1,
                        y1,
                        color,
                    } => {
                        let iox = ox as i32;
                        let ioy = oy as i32;
                        client_cv.draw_line(
                            iox.saturating_add(*x0),
                            ioy.saturating_add(*y0),
                            iox.saturating_add(*x1),
                            ioy.saturating_add(*y1),
                            *color,
                        );
                    }
                    DrawCommand::DrawCircle {
                        cx,
                        cy,
                        radius,
                        color,
                    } => {
                        let iox = ox as i32;
                        let ioy = oy as i32;
                        client_cv.draw_circle(
                            iox.saturating_add(*cx),
                            ioy.saturating_add(*cy),
                            *radius,
                            *color,
                        );
                    }
                }
            }
        }
    }

    /// Renders a crisp `48x48` anti-aliased Mochi mascot icon by 2x2 box-filtering `LOGO_96_ALPHA`
    /// onto `canvas` at `(dst_x, dst_y)` with zero heap allocation.
    fn paint_mochi_48(canvas: &mut Canvas<'_>, dst_x: u32, dst_y: u32, fg: u32, bg: u32) {
        let mut mask_48 = [0u8; 48 * 48];
        let src_w = LOGO_BADGE_SIZE as usize; // 96
        for r in 0..48usize {
            let sr0 = (r * 2) * src_w;
            let sr1 = sr0 + src_w;
            for c in 0..48usize {
                let sc = c * 2;
                let sum = (LOGO_96_ALPHA[sr0 + sc] as u32)
                    + (LOGO_96_ALPHA[sr0 + sc + 1] as u32)
                    + (LOGO_96_ALPHA[sr1 + sc] as u32)
                    + (LOGO_96_ALPHA[sr1 + sc + 1] as u32);
                mask_48[r * 48 + c] = ((sum + 2) / 4) as u8;
            }
        }
        draw_alpha_mask(canvas, &mask_48, 48, 48, dst_x, dst_y, fg, bg);
    }

    /// Paints the centered, high-contrast **Welcome & Quick-Start Guide** modal over the KlastWM
    /// desktop, sized (`584 x 370 px`) to fit cleanly on both `640x480` and `800x600+` displays.
    fn paint_welcome_modal(canvas: &mut Canvas<'_>) {
        const COL_MODAL_SHADOW: u32 = 0x02040A;
        const COL_MODAL_BG: u32 = 0x0B1526;
        const COL_MODAL_HDR_BG: u32 = 0x132A4A;
        const COL_MODAL_BOX_BORDER: u32 = 0x38BDF8;
        const COL_MODAL_SECT: u32 = 0xFBBF24;
        const COL_MODAL_KEY: u32 = 0x4ADE80;
        const COL_MODAL_BTN_BG: u32 = 0x38BDF8;
        const COL_MODAL_BTN_FG: u32 = 0x06101B;

        let sw = canvas.width();
        let sh = canvas.height();
        let avail_h = sh.saturating_sub(TOP_BAR_HEIGHT + 8);
        let modal_w = 584u32.min(sw.saturating_sub(12));
        let modal_h = 370u32.min(avail_h);
        if modal_w < 120 || modal_h < 120 {
            return;
        }

        let mx = sw.saturating_sub(modal_w) / 2;
        let my = TOP_BAR_HEIGHT + sh.saturating_sub(TOP_BAR_HEIGHT).saturating_sub(modal_h) / 2;
        let modal_rect = Rect::new(mx, my, modal_w, modal_h);

        // Drop shadow + double electric-cyan frame
        canvas.fill_rect(
            Rect::new(mx.saturating_add(6), my.saturating_add(6), modal_w, modal_h),
            COL_MODAL_SHADOW,
        );
        canvas.fill_rect(modal_rect, COL_MODAL_BG);
        canvas.draw_border(modal_rect, COL_MODAL_BOX_BORDER);
        if modal_w > 4 && modal_h > 4 {
            canvas.draw_border(modal_rect.inset(1), COL_WS_PILL_BG);
        }

        let mut mcv = canvas.sub_canvas(modal_rect.inset(2));

        // 1. Compact Mochi greeting header (`54 px` tall)
        let hdr_rect = Rect::new(mx + 2, my + 2, modal_w.saturating_sub(4), 52);
        mcv.fill_rect(hdr_rect, COL_MODAL_HDR_BG);
        mcv.draw_hline(
            hdr_rect.x,
            hdr_rect.bottom(),
            hdr_rect.width,
            COL_MODAL_BOX_BORDER,
        );
        Self::paint_mochi_48(&mut mcv, mx + 12, my + 4, COL_TEXT_BRIGHT, COL_MODAL_HDR_BG);

        let mut greeting = StackText::<64>::new();
        let _ = write!(greeting, "Welcome to KlastOS {}!", RELEASE_CODENAME);
        mcv.draw_text(mx + 68, my + 10, greeting.as_str(), COL_TEXT_BRIGHT, None);
        mcv.draw_text(
            mx + 68,
            my + 30,
            "Quick-Start Guide  •  Re-open anytime: 'welcome' or 'guide'",
            COL_ACCENT_CYAN,
            None,
        );

        // 2. Crisp 70-col Unicode box-drawing cheat-sheet (`70 * 8 = 560 px`)
        let box_x = mx + modal_w.saturating_sub(70 * FONT_WIDTH) / 2;
        let mut cur_y = my + 62;
        let row_step = 18u32;

        let draw_divider = |cv: &mut Canvas<'_>, y: u32, left_ch: &str, title: &str, right_ch: &str| {
            // Total 70 chars: left_ch (1) + "─ " (2) + title + " " (1) + dashes + right_ch (1)
            cv.draw_text(box_x, y, left_ch, COL_MODAL_BOX_BORDER, None);
            if title.is_empty() {
                let mut bar = StackText::<220>::new();
                for _ in 0..68 {
                    let _ = bar.write_str("─");
                }
                cv.draw_text(
                    box_x + FONT_WIDTH,
                    y,
                    bar.as_str(),
                    COL_MODAL_BOX_BORDER,
                    None,
                );
            } else {
                cv.draw_text(box_x + FONT_WIDTH, y, "─ ", COL_MODAL_BOX_BORDER, None);
                let title_x = box_x + 3 * FONT_WIDTH;
                cv.draw_text(title_x, y, title, COL_MODAL_SECT, None);
                let used = 1 + 2 + title.chars().count() + 1;
                let after_title_x = box_x + (used as u32) * FONT_WIDTH;
                let dashes = 69usize.saturating_sub(used);
                let mut bar = StackText::<220>::new();
                for _ in 0..dashes {
                    let _ = bar.write_str("─");
                }
                cv.draw_text(after_title_x, y, bar.as_str(), COL_MODAL_BOX_BORDER, None);
            }
            cv.draw_text(
                box_x + 69 * FONT_WIDTH,
                y,
                right_ch,
                COL_MODAL_BOX_BORDER,
                None,
            );
        };

        let draw_item = |cv: &mut Canvas<'_>, y: u32, key_lbl: &str, desc_lbl: &str, key_fg: u32| {
            cv.draw_text(box_x, y, "│", COL_MODAL_BOX_BORDER, None);
            if !key_lbl.is_empty() {
                cv.draw_text(box_x + 3 * FONT_WIDTH, y, key_lbl, key_fg, None);
            }
            cv.draw_text(box_x + 29 * FONT_WIDTH, y, desc_lbl, COL_TEXT_PRIMARY, None);
            cv.draw_text(box_x + 69 * FONT_WIDTH, y, "│", COL_MODAL_BOX_BORDER, None);
        };

        draw_divider(
            &mut mcv,
            cur_y,
            "┌",
            "Navigating KlastWM (Tiling Window Manager)",
            "┐",
        );
        cur_y += row_step;
        for (k, desc) in WELCOME_WM_ROWS {
            draw_item(&mut mcv, cur_y, k, desc, COL_MODAL_KEY);
            cur_y += row_step;
        }

        draw_divider(&mut mcv, cur_y, "├", "Essential Terminal Commands", "┤");
        cur_y += row_step;
        for (k, desc) in WELCOME_CMD_ROWS {
            draw_item(&mut mcv, cur_y, k, desc, COL_ACCENT_CYAN);
            cur_y += row_step;
        }

        draw_divider(&mut mcv, cur_y, "├", "Safe Power-Off", "┤");
        cur_y += row_step;
        draw_item(
            &mut mcv,
            cur_y,
            WELCOME_SHUTDOWN_ROW.0,
            WELCOME_SHUTDOWN_ROW.1,
            COL_MODAL_SECT,
        );
        cur_y += row_step;

        draw_divider(&mut mcv, cur_y, "└", "", "┘");

        // 3. Bottom high-contrast action button bar
        let btn_label = "  [ Enter / Space / Esc ]  Dismiss & Start Exploring ->  ";
        let btn_w = ((btn_label.chars().count() as u32) * FONT_WIDTH).min(modal_w.saturating_sub(24));
        let btn_h = 24u32;
        let btn_x = mx + modal_w.saturating_sub(btn_w) / 2;
        let btn_y = (my + modal_h).saturating_sub(btn_h + 10);
        let btn_rect = Rect::new(btn_x, btn_y, btn_w, btn_h);
        mcv.fill_rect(btn_rect, COL_MODAL_BTN_BG);
        mcv.draw_text(
            btn_x,
            btn_y + (btn_h.saturating_sub(FONT_HEIGHT)) / 2,
            btn_label,
            COL_MODAL_BTN_FG,
            None,
        );
    }

    /// Paints the full-screen `#0D1117` Mochi shutdown / safe-to-unplug confirmation screen.
    fn paint_shutdown_screen(canvas: &mut Canvas<'_>, arch_badge: &str, synced: bool) {
        const COL_SAFE_BG: u32 = 0x0D1117;
        const COL_CARD_BG: u32 = 0x131B26;
        const COL_BADGE_SYNC_BG: u32 = 0x14532D;
        const COL_BADGE_WAIT_BG: u32 = 0x451A03;
        const COL_AMBER: u32 = 0xFBBF24;

        let sw = canvas.width();
        let sh = canvas.height();
        canvas.fill_rect(Rect::new(0, 0, sw, sh), COL_SAFE_BG);

        let use_full_logo = sh >= 420 && sw >= 320;
        let logo_sz = if use_full_logo {
            LOGO_SPLASH_SIZE
        } else {
            LOGO_BADGE_SIZE
        };
        let card_h = 98u32;
        let total_h = logo_sz + 18 + card_h;
        let top_y = sh.saturating_sub(total_h) / 2;
        let logo_x = sw.saturating_sub(logo_sz) / 2;

        if use_full_logo {
            draw_rgb_sprite(
                canvas,
                LOGO_256_MIDNIGHT_RGB,
                LOGO_SPLASH_SIZE,
                LOGO_SPLASH_SIZE,
                logo_x,
                top_y,
            );
        } else {
            draw_alpha_mask(
                canvas,
                LOGO_96_ALPHA,
                LOGO_BADGE_SIZE,
                LOGO_BADGE_SIZE,
                logo_x,
                top_y,
                COL_TEXT_BRIGHT,
                COL_SAFE_BG,
            );
        }

        let card_w = 560u32.min(sw.saturating_sub(24));
        let card_x = sw.saturating_sub(card_w) / 2;
        let card_y = top_y + logo_sz + 18;
        let card_rect = Rect::new(card_x, card_y, card_w, card_h);
        let border_col = if synced { COL_ACCENT_MINT } else { COL_AMBER };

        canvas.fill_rect(card_rect, COL_CARD_BG);
        canvas.draw_border(card_rect, border_col);

        let (pill_txt, pill_bg, pill_fg) = if synced {
            (
                "  ●  SAFE POWER-OFF COMPLETE  ",
                COL_BADGE_SYNC_BG,
                COL_ACCENT_MINT,
            )
        } else {
            (
                "  ●  SYNCING FAT32 MICROSD CARD...  ",
                COL_BADGE_WAIT_BG,
                COL_AMBER,
            )
        };
        let pill_w = (pill_txt.chars().count() as u32) * FONT_WIDTH;
        let pill_x = sw.saturating_sub(pill_w) / 2;
        let pill_rect = Rect::new(pill_x, card_y + 12, pill_w, 22);
        canvas.fill_rect(pill_rect, pill_bg);
        canvas.draw_border(pill_rect, pill_fg);
        canvas.draw_text(pill_x, card_y + 15, pill_txt, pill_fg, None);

        let main_msg = if synced {
            SAFE_POWEROFF_MESSAGE
        } else {
            "Stopping active actors and flushing FAT32 storage..."
        };
        let msg_w = (main_msg.chars().count() as u32) * FONT_WIDTH;
        let msg_x = sw.saturating_sub(msg_w) / 2;
        canvas.draw_text(msg_x, card_y + 46, main_msg, COL_TEXT_BRIGHT, None);

        let mut sub = StackText::<80>::new();
        if synced {
            let _ = write!(
                sub,
                "KlastOS {}  |  {}  |  CPU parked in low-power halt",
                RELEASE_CODENAME, arch_badge
            );
        } else {
            let _ = write!(sub, "Please do not unplug power yet...");
        }
        let sub_str = sub.as_str();
        let sub_w = (sub_str.chars().count() as u32) * FONT_WIDTH;
        let sub_x = sw.saturating_sub(sub_w) / 2;
        canvas.draw_text(sub_x, card_y + 70, sub_str, COL_TEXT_MUTED, None);
    }

    /// Paints the native full-screen `#0D1117` boot splash screen featuring the `256x256` Mochi
    /// mascot (`klastos_logo_256.alpha`) and 1px-bordered progress bar via `klastos_gfx::splash`.
    fn paint_boot_splash(canvas: &mut Canvas<'_>, arch_badge: &str, splash_ticks_rem: u32) {
        let done_steps = BOOT_SPLASH_TICKS.saturating_sub(splash_ticks_rem).max(BOOT_SPLASH_TICKS);
        render_boot_splash(
            canvas,
            SplashTheme::DARK,
            arch_badge,
            done_steps,
            BOOT_SPLASH_TICKS,
            "All Core Actors Ready — Entering KlastWM Desktop",
        );
    }

    fn render_and_present(&mut self) {
        if !self.active {
            return;
        }
        let info = self.fb.info();
        if info.width == 0 || info.height == 0 {
            return;
        }

        let bgr_swap = matches!(info.format, PixelFormat::Xbgr8888 | PixelFormat::Rgb888);
        let stride_px = (info.stride_bytes / 4).max(info.width);
        let elapsed_secs = self.elapsed_seconds();
        let arch_badge = self.arch_badge;
        let layout_mode = self.layout_mode;
        let focused_window = self.focused_window;
        let heap = self.heap;

        let splash_rem = self.splash_ticks_remaining;
        let welcome_vis = self.welcome_visible;
        let shutdown_phase = self.shutdown_phase;

        if let Some(hw_pixels) = self.fb.pixels_u32_mut() {
            let mut canvas = Canvas::new(hw_pixels, info.width, info.height, stride_px, bgr_swap);
            if shutdown_phase != ShutdownPhase::Running {
                Self::paint_shutdown_screen(
                    &mut canvas,
                    arch_badge,
                    shutdown_phase == ShutdownPhase::SafeToUnplug,
                );
            } else if splash_rem > 0 {
                Self::paint_boot_splash(&mut canvas, arch_badge, splash_rem);
            } else {
                Self::paint_scene(
                    &mut canvas,
                    arch_badge,
                    layout_mode,
                    &self.windows,
                    focused_window,
                    &heap,
                    elapsed_secs,
                );
                if welcome_vis {
                    Self::paint_welcome_modal(&mut canvas);
                }
            }
        } else {
            let total_px = (info.width * info.height) as usize;
            if self.fallback_pixels.len() != total_px {
                self.fallback_pixels.resize(total_px, 0);
                self.fallback_colors.resize(total_px, Color::BLACK);
            }
            {
                let mut canvas = Canvas::new(
                    &mut self.fallback_pixels,
                    info.width,
                    info.height,
                    info.width,
                    false,
                );
                if shutdown_phase != ShutdownPhase::Running {
                    Self::paint_shutdown_screen(
                        &mut canvas,
                        arch_badge,
                        shutdown_phase == ShutdownPhase::SafeToUnplug,
                    );
                } else if splash_rem > 0 {
                    Self::paint_boot_splash(&mut canvas, arch_badge, splash_rem);
                } else {
                    Self::paint_scene(
                        &mut canvas,
                        arch_badge,
                        layout_mode,
                        &self.windows,
                        focused_window,
                        &heap,
                        elapsed_secs,
                    );
                    if welcome_vis {
                        Self::paint_welcome_modal(&mut canvas);
                    }
                }
            }
            for (dst, &src) in self
                .fallback_colors
                .iter_mut()
                .zip(self.fallback_pixels.iter())
            {
                *dst = Color(src);
            }
            self.fb
                .blit_bitmap(0, 0, info.width, info.height, &self.fallback_colors);
        }

        if self.fb.present().is_ok() {
            self.frames_presented += 1;
            self.last_rendered_sec = elapsed_secs;
            self.dirty = false;
        }
    }

    fn handle_wm_action(&mut self, action: WmAction, ctx: &mut Context<'_>) -> String {
        match action {
            WmAction::SetLayout(mode) => {
                self.layout_mode = mode;
                self.recompute_layout(None, ctx);
                format!("wm: layout set to '{mode}'")
            }

            WmAction::ToggleLayout => {
                self.layout_mode = match self.layout_mode {
                    WmLayoutMode::Tiling => WmLayoutMode::Monocle,
                    WmLayoutMode::Monocle => WmLayoutMode::Tiling,
                };
                self.recompute_layout(None, ctx);
                format!("wm: toggled layout to '{}'", self.layout_mode)
            }

            WmAction::FocusWindow(target_id) => {
                if let Some(idx) = self.windows.iter().position(|w| w.id == target_id) {
                    let title = self.windows[idx].title.clone();
                    self.focused_window = Some(target_id);
                    self.recompute_layout(None, ctx);
                    format!("wm: focused window {target_id} ('{title}')")
                } else {
                    format!("wm: window {target_id} not found")
                }
            }

            WmAction::CycleFocus => {
                if self.windows.is_empty() {
                    return String::from("wm: no open windows");
                }
                let next_idx = match self
                    .focused_window
                    .and_then(|fid| self.windows.iter().position(|w| w.id == fid))
                {
                    Some(cur) => (cur + 1) % self.windows.len(),
                    None => 0,
                };
                let next_id = self.windows[next_idx].id;
                let title = self.windows[next_idx].title.clone();
                self.focused_window = Some(next_id);
                self.recompute_layout(None, ctx);
                format!("wm: focused window {next_id} ('{title}')")
            }

            WmAction::CloseWindow(target_id) => {
                let Some(idx) = self.windows.iter().position(|w| w.id == target_id) else {
                    return format!("wm: window {target_id} not found");
                };
                if self.shell_actor == Some(self.windows[idx].owner) {
                    return String::from("wm: refusing to close the primary shell window");
                }
                let removed = self.windows.remove(idx);
                let _ = ctx.send(
                    removed.owner,
                    Message::WindowClosed {
                        window_id: removed.id,
                    },
                );
                if self.focused_window == Some(removed.id) {
                    self.focused_window = self.windows.last().map(|w| w.id);
                }
                self.recompute_layout(None, ctx);
                format!("wm: closed window {} ('{}')", removed.id, removed.title)
            }

            WmAction::ListWindows => {
                let mut out = String::with_capacity(256);
                let _ = writeln!(
                    out,
                    "KlastWM Layout: {}  |  Open Windows: {}",
                    self.layout_mode,
                    self.windows.len()
                );
                let _ = writeln!(
                    out,
                    "WIN   FOCUS  VIS   CONTENT_PX    OWNER      TITLE"
                );
                let _ = writeln!(
                    out,
                    "--------------------------------------------------------------"
                );
                for w in &self.windows {
                    let foc = if Some(w.id) == self.focused_window {
                        "*"
                    } else {
                        " "
                    };
                    let vis = if w.visible { "yes" } else { "no " };
                    let geom = format!("{}x{}", w.content_rect.width, w.content_rect.height);
                    let owner_str = format!("{}", w.owner);
                    let _ = writeln!(
                        out,
                        "{:<5} {:<6} {:<5} {:<13} {:<10} {}",
                        format!("{}", w.id),
                        foc,
                        vis,
                        geom,
                        owner_str,
                        w.title
                    );
                }
                out
            }

            WmAction::ShowBootSplash => {
                self.splash_ticks_remaining = BOOT_SPLASH_TICKS;
                self.dirty = true;
                String::from("wm: displaying native 256x256 Mochi boot splash screen")
            }

            WmAction::ShowWelcomeGuide => {
                if self.active {
                    self.splash_ticks_remaining = 0;
                    self.welcome_visible = true;
                    self.dirty = true;
                    String::from(
                        "wm: opened Welcome & Quick-Start Guide (press Enter, Space, or Esc to dismiss)",
                    )
                } else {
                    String::from("wm: headless serial mode — printed Quick-Start Guide to console")
                }
            }

            WmAction::SpawnTerminal => {
                self.secondary_term_seq = self.secondary_term_seq.saturating_add(1);
                let seq = self.secondary_term_seq;
                ctx.spawn_actor(
                    Box::new(ShellActor::new_secondary("KlastWM Virtual Terminal", seq)),
                    true,
                );
                format!("wm: spawned terminal window 'shell-{seq}'")
            }

            WmAction::InitiateShutdown => {
                self.initiate_shutdown(ctx);
                String::from("wm: initiating safe system shutdown and FAT32 SD card sync...")
            }
        }
    }

    fn dismiss_welcome_modal(&mut self, ctx: &mut Context<'_>) {
        if !self.welcome_visible {
            return;
        }
        self.welcome_visible = false;
        self.dirty = true;

        if self.welcome_persist_on_dismiss {
            self.welcome_persist_on_dismiss = false;
            if let Some(storage_id) = ctx.lookup_actor(STORAGE_ACTOR_NAME) {
                let _ = ctx.send(
                    storage_id,
                    Message::StorageRequest {
                        reply_to: ctx.self_id(),
                        cmd: StorageCmd::WriteFile {
                            path: String::from(FIRST_BOOT_MARKER_PATH),
                            data: Vec::from(&b"KlastOS first-boot guide acknowledged\n"[..]),
                            append: false,
                        },
                    },
                );
            }
        }

        // Return focus to the main terminal window cleanly.
        let primary_shell = self
            .shell_actor
            .or_else(|| ctx.lookup_actor(SHELL_ACTOR_NAME));
        if let Some(shell_id) = primary_shell
            && let Some(shell_win) = self
                .windows
                .iter()
                .find(|w| w.owner == shell_id)
                .map(|w| w.id)
        {
            self.focused_window = Some(shell_win);
            self.recompute_layout(None, ctx);
        }
    }

    fn initiate_shutdown(&mut self, ctx: &mut Context<'_>) {
        if self.shutdown_phase != ShutdownPhase::Running {
            return;
        }
        self.shutdown_phase = ShutdownPhase::StoppingActors;
        self.splash_ticks_remaining = 0;
        self.welcome_visible = false;
        self.esc_state = WmEscState::Normal;
        self.dirty = true;
        self.render_and_present();

        // Broadcast `SystemCmd::PrepareShutdown` to all active user/app/script/GPIO/shell actors
        // while keeping `StorageActor` online for final writes and `FlushAndSync`.
        let self_id = ctx.self_id();
        let targets: Vec<ActorId> = ctx
            .directory_entries()
            .iter()
            .filter(|entry| {
                entry.id != self_id
                    && entry.name != STORAGE_ACTOR_NAME
                    && entry.name != "telemetry"
                    && entry.name != "net"
                    && entry.name != "wifi-fw"
            })
            .map(|entry| entry.id)
            .collect();

        for target in targets {
            let _ = ctx.send(target, Message::SystemControl(SystemCmd::PrepareShutdown));
        }

        let _ = ctx.send(self_id, Message::ShutdownSyncBarrier);
    }

    fn complete_shutdown(&mut self, ctx: &mut Context<'_>) {
        if self.shutdown_phase == ShutdownPhase::SafeToUnplug {
            return;
        }
        self.shutdown_phase = ShutdownPhase::SafeToUnplug;
        self.dirty = true;
        self.render_and_present();
        ctx.emit_console(format!("\n[shutdown] {SAFE_POWEROFF_MESSAGE}\n"));
        ctx.request_system_halt();
    }

    fn forward_rx_byte(&self, byte: u8, ctx: &mut Context<'_>) {
        let focused_owner = self
            .focused_window
            .and_then(|fid| self.windows.iter().find(|w| w.id == fid))
            .filter(|w| w.accepts_input)
            .map(|w| w.owner);

        let target = focused_owner
            .or_else(|| self.windows.iter().find(|w| w.accepts_input).map(|w| w.owner))
            .or_else(|| ctx.lookup_actor(SHELL_ACTOR_NAME));

        if let Some(dest) = target {
            let _ = ctx.send(dest, Message::SerialRx(byte));
        }
    }

    fn handle_serial_rx(&mut self, byte: u8, ctx: &mut Context<'_>) {
        if self.shutdown_phase != ShutdownPhase::Running {
            return;
        }

        // Any interactive keystroke immediately dismisses the boot splash into KlastWM.
        if self.splash_ticks_remaining > 0 {
            self.splash_ticks_remaining = 0;
            self.dirty = true;
        }

        match self.esc_state {
            WmEscState::SawEsc { .. } => {
                self.esc_state = WmEscState::Normal;
                match byte {
                    0x1B => {
                        if self.welcome_visible {
                            self.dismiss_welcome_modal(ctx);
                        } else {
                            self.forward_rx_byte(0x1B, ctx);
                            self.esc_state = WmEscState::SawEsc {
                                at_us: ctx.now_micros(),
                            };
                        }
                        return;
                    }
                    b'\r' | b'\n' => {
                        // Alt + Enter: open a new terminal window (or dismiss welcome first)
                        if self.welcome_visible {
                            self.dismiss_welcome_modal(ctx);
                        } else {
                            let _ = self.handle_wm_action(WmAction::SpawnTerminal, ctx);
                        }
                        return;
                    }
                    b'\t' => {
                        // Alt + Tab: switch focus to next window
                        if !self.welcome_visible {
                            let _ = self.handle_wm_action(WmAction::CycleFocus, ctx);
                        }
                        return;
                    }
                    b'm' | b'M' => {
                        // Alt + M: toggle full-screen Monocle mode
                        if !self.welcome_visible {
                            let _ = self.handle_wm_action(WmAction::ToggleLayout, ctx);
                        }
                        return;
                    }
                    b'q' => {
                        // Alt + Q: close active window (or dismiss welcome modal)
                        if self.welcome_visible {
                            self.dismiss_welcome_modal(ctx);
                        } else if let Some(fid) = self.focused_window {
                            let _ = self.handle_wm_action(WmAction::CloseWindow(fid), ctx);
                        }
                        return;
                    }
                    b'Q' => {
                        // Alt + Shift + Q: safe system shutdown
                        self.initiate_shutdown(ctx);
                        return;
                    }
                    b'[' => {
                        let mut buf = [0u8; 8];
                        buf[0] = b'[';
                        self.esc_state = WmEscState::InCsi { buf, len: 1 };
                        return;
                    }
                    other => {
                        if !self.welcome_visible {
                            self.forward_rx_byte(0x1B, ctx);
                            self.forward_rx_byte(other, ctx);
                        }
                        return;
                    }
                }
            }

            WmEscState::InCsi { mut buf, mut len } => {
                if len < buf.len() {
                    buf[len] = byte;
                    len += 1;
                }
                if (0x40..=0x7E).contains(&byte) {
                    self.esc_state = WmEscState::Normal;
                    // Check `ESC [ 3 ; 7 ~` (Ctrl + Alt + Del in VT/xterm)
                    if &buf[..len] == b"[3;7~" {
                        self.initiate_shutdown(ctx);
                        return;
                    }
                    if !self.welcome_visible {
                        self.forward_rx_byte(0x1B, ctx);
                        for &b in &buf[..len] {
                            self.forward_rx_byte(b, ctx);
                        }
                    }
                } else if len >= buf.len() {
                    self.esc_state = WmEscState::Normal;
                    if !self.welcome_visible {
                        self.forward_rx_byte(0x1B, ctx);
                        for &b in &buf[..len] {
                            self.forward_rx_byte(b, ctx);
                        }
                    }
                } else {
                    self.esc_state = WmEscState::InCsi { buf, len };
                }
                return;
            }

            WmEscState::Normal => {
                if byte == 0x1B {
                    self.esc_state = WmEscState::SawEsc {
                        at_us: ctx.now_micros(),
                    };
                    return;
                }
            }
        }

        // If the Welcome & Quick-Start Guide modal is active, `Enter` or `Space` dismisses it cleanly.
        if self.welcome_visible {
            if matches!(byte, b'\r' | b'\n' | b' ') {
                self.dismiss_welcome_modal(ctx);
            }
            return;
        }

        // Global single-byte control shortcuts (serial-safe aliases for Alt+M / Alt+Tab):
        //   Ctrl+T (0x14): toggle Tiling <-> Monocle layout
        //   Ctrl+N (0x0E): cycle focused window
        match byte {
            0x14 => {
                let _ = self.handle_wm_action(WmAction::ToggleLayout, ctx);
                return;
            }
            0x0E => {
                let _ = self.handle_wm_action(WmAction::CycleFocus, ctx);
                return;
            }
            _ => {}
        }

        self.forward_rx_byte(byte, ctx);
    }
}

impl<F: FramebufferDevice> Actor for CompositorActor<F> {
    fn name(&self) -> &'static str {
        COMPOSITOR_ACTOR_NAME
    }

    fn handle(&mut self, msg: Message, ctx: &mut Context<'_>) {
        match msg {
            Message::Bootstrap => {
                self.boot_ticks = ctx.now_ticks();
                self.latest_ticks = self.boot_ticks;
                self.clock_hz = ctx.clock_hz().max(1);
                self.shell_actor = ctx.lookup_actor(SHELL_ACTOR_NAME);
                self.dirty = true;
                // Immediately present Frame 0 showing the 256x256 Mochi boot splash screen!
                self.render_and_present();
                ctx.request_kernel_stats();

                // Probe `/.welcomed` on the FAT32 SD card to detect First Boot.
                if let Some(storage_id) = ctx.lookup_actor(STORAGE_ACTOR_NAME) {
                    self.welcome_probe_pending = true;
                    let _ = ctx.send(
                        storage_id,
                        Message::StorageRequest {
                            reply_to: ctx.self_id(),
                            cmd: StorageCmd::ReadFile {
                                path: String::from(FIRST_BOOT_MARKER_PATH),
                            },
                        },
                    );
                }
            }

            Message::CreateWindow {
                owner,
                title,
                accepts_input,
            } => {
                let id = WindowId(self.next_window_id);
                self.next_window_id += 1;

                let take_focus = accepts_input || self.focused_window.is_none();
                self.windows.push(ManagedWindow {
                    id,
                    owner,
                    title,
                    accepts_input,
                    outer_rect: Rect::default(),
                    content_rect: Rect::default(),
                    visible: true,
                    focused: take_focus,
                    draw_list: DrawList::new(),
                });

                if take_focus {
                    self.focused_window = Some(id);
                }
                if self.shell_actor.is_none() && ctx.lookup_actor("shell") == Some(owner) {
                    self.shell_actor = Some(owner);
                }
                self.recompute_layout(Some(id), ctx);

                if let Some(win) = self.windows.iter().find(|w| w.id == id) {
                    let _ = ctx.send(
                        owner,
                        Message::WindowCreated {
                            window_id: id,
                            content_width: win.content_rect.width,
                            content_height: win.content_rect.height,
                            focused: win.focused,
                        },
                    );
                }
            }

            Message::SetWindowTitle { window_id, title } => {
                if let Some(win) = self.windows.iter_mut().find(|w| w.id == window_id)
                    && win.title != title
                {
                    win.title = title;
                    self.dirty = true;
                }
            }

            Message::SerialRx(byte) => {
                self.handle_serial_rx(byte, ctx);
            }

            Message::ShutdownSyncBarrier => {
                if self.shutdown_phase == ShutdownPhase::StoppingActors {
                    self.shutdown_phase = ShutdownPhase::SyncingStorage;
                    if let Some(storage_id) = ctx.lookup_actor(STORAGE_ACTOR_NAME) {
                        let _ = ctx.send(
                            storage_id,
                            Message::StorageRequest {
                                reply_to: ctx.self_id(),
                                cmd: StorageCmd::FlushAndSync,
                            },
                        );
                    } else {
                        self.complete_shutdown(ctx);
                    }
                }
            }

            Message::StorageResponse(event) => {
                if self.shutdown_phase == ShutdownPhase::SyncingStorage {
                    match event {
                        StorageEvent::Flushed { .. }
                        | StorageEvent::Ok { .. }
                        | StorageEvent::Error { .. } => {
                            self.complete_shutdown(ctx);
                        }
                        _ => {}
                    }
                    return;
                }

                if self.welcome_probe_pending {
                    self.welcome_probe_pending = false;
                    match event {
                        StorageEvent::FileData { .. } => {
                            // `/.welcomed` already exists on FAT32 — skip automatic popup.
                            self.welcome_visible = false;
                        }
                        StorageEvent::Error { .. } => {
                            // `/.welcomed` does not exist — First Boot detected!
                            if self.active {
                                self.welcome_visible = true;
                                self.welcome_persist_on_dismiss = true;
                                self.dirty = true;
                                ctx.emit_console(
                                    "[welcome] First-boot Welcome & Quick-Start Guide opened (press Enter, Space, or Esc to dismiss).\n",
                                );
                            } else {
                                // Headless serial mode: emit the cheat-sheet card once to UART and write `/.welcomed`
                                // immediately so headless keyboard input is not trapped by an invisible modal.
                                ctx.emit_console(format!(
                                    "\n{}\nklastos> ",
                                    format_welcome_guide_card()
                                ));
                                if let Some(storage_id) = ctx.lookup_actor(STORAGE_ACTOR_NAME) {
                                    let _ = ctx.send(
                                        storage_id,
                                        Message::StorageRequest {
                                            reply_to: ctx.self_id(),
                                            cmd: StorageCmd::WriteFile {
                                                path: String::from(FIRST_BOOT_MARKER_PATH),
                                                data: Vec::from(
                                                    &b"KlastOS first-boot guide acknowledged\n"[..],
                                                ),
                                                append: false,
                                            },
                                        },
                                    );
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }

            Message::SubmitDrawList {
                window_id,
                draw_list,
            } => {
                if let Some(win) = self.windows.iter_mut().find(|w| w.id == window_id) {
                    win.draw_list = draw_list;
                    if win.visible {
                        self.dirty = true;
                    }
                }
            }

            Message::WmCommand { reply_to, action } => {
                let outcome = self.handle_wm_action(action, ctx);
                if let Some(target) = reply_to {
                    let _ = ctx.send(target, Message::WmResponse { message: outcome });
                }
            }

            Message::WmQueryState { reply_to } => {
                let windows = self
                    .windows
                    .iter()
                    .map(|w| WmWindowInfo {
                        id: w.id,
                        owner: w.owner,
                        title: w.title.clone(),
                        width: w.content_rect.width,
                        height: w.content_rect.height,
                        focused: w.focused,
                        visible: w.visible,
                    })
                    .collect();
                let _ = ctx.send(
                    reply_to,
                    Message::WmStateResponse {
                        layout: self.layout_mode,
                        windows,
                    },
                );
            }

            Message::KernelStatsSnapshot {
                uptime_ticks,
                clock_hz,
                heap,
                ..
            } => {
                self.latest_ticks = uptime_ticks;
                if clock_hz > 0 {
                    self.clock_hz = clock_hz;
                }
                let prev_kib = self.heap.used_bytes.div_ceil(1024);
                let new_kib = heap.used_bytes.div_ceil(1024);
                self.heap = heap;
                if prev_kib != new_kib {
                    self.dirty = true;
                }
            }

            Message::Tick {
                now_ticks,
                clock_hz,
            } => {
                self.latest_ticks = now_ticks;
                if clock_hz > 0 {
                    self.clock_hz = clock_hz;
                }
                self.tick_counter += 1;

                // Disambiguate standalone `Esc` keypress after `WM_ESC_DISAMBIG_US` (`35 ms`).
                if let WmEscState::SawEsc { at_us } = self.esc_state
                    && ctx.now_micros().saturating_sub(at_us) >= WM_ESC_DISAMBIG_US
                {
                    self.esc_state = WmEscState::Normal;
                    if self.welcome_visible {
                        self.dismiss_welcome_modal(ctx);
                    } else if self.shutdown_phase == ShutdownPhase::Running {
                        self.forward_rx_byte(0x1B, ctx);
                    }
                }

                if self.splash_ticks_remaining > 0 {
                    self.splash_ticks_remaining -= 1;
                    self.dirty = true;
                }

                // Refresh heap telemetry twice per second (every 20 ticks @ 40 FPS).
                if (self.tick_counter % 20) == 0 {
                    ctx.request_kernel_stats();
                }

                // Refresh top status bar clock when elapsed second advances.
                if self.elapsed_seconds() != self.last_rendered_sec {
                    self.dirty = true;
                }

                if self.dirty {
                    self.render_and_present();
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

            Message::ConsoleWrite(_)
            | Message::Pong { .. }
            | Message::QueryTelemetry { .. }
            | Message::TelemetryResponse { .. }
            | Message::WindowCreated { .. }
            | Message::WindowResized { .. }
            | Message::WindowClosed { .. }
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
            | Message::StoragePumpBlob
            | Message::FirmwareQueryStatus { .. }
            | Message::FirmwareReload { .. }
            | _ => {}
        }
    }
}
