// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! High-resolution TUI geometry canvas ([`TuiCanvas`]) using Unicode Braille patterns
//! (`U+2800..=U+28FF`, `2x4` sub-pixels per character cell) with an ASCII fallback mode
//! (`#`, `*`, `.`, `-`, `|`, `+`) and recorded vector primitives for `CompositorActor` forwarding.

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::Write as _;

/// Maximum sub-pixel width allowed for a [`TuiCanvas`] (`240` dots = `120` terminal columns).
pub const MAX_TUI_CANVAS_WIDTH: u32 = 240;

/// Maximum sub-pixel height allowed for a [`TuiCanvas`] (`160` dots = `40` terminal rows).
pub const MAX_TUI_CANVAS_HEIGHT: u32 = 160;

/// Character rendering backend for [`TuiCanvas`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TuiCanvasMode {
    /// Unicode Braille patterns (`U+2800..=U+28FF`), packing a `2x4` dot grid into each `8x16` cell.
    Braille,
    /// Pure 7-bit ASCII fallback (`#`, `*`, `.`, `-`, `|`, `+`).
    Ascii,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SubPixel {
    Empty,
    AxisH,
    AxisV,
    AxisCross,
    Shape,
}

/// Recorded high-level plane geometry primitive used for optional pixel-mode forwarding
/// into a graphical `CompositorActor` window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GeoPrimitive {
    /// Cartesian X/Y axes centered at sub-pixel `(origin_px, origin_py)` with `step` tick spacing.
    Axes {
        /// Canvas sub-pixel X of `(0, 0)`.
        origin_px: i32,
        /// Canvas sub-pixel Y of `(0, 0)`.
        origin_py: i32,
        /// Tick interval in canvas units.
        step: i32,
    },
    /// Labeled point marker at canvas sub-pixel `(px, py)`.
    Point {
        /// Canvas sub-pixel X.
        px: i32,
        /// Canvas sub-pixel Y.
        py: i32,
        /// Vertex or coordinate text label (e.g. `"A"`).
        label: String,
    },
    /// Line segment between canvas sub-pixels `(px1, py1)` and `(px2, py2)`.
    Line {
        /// Start sub-pixel X.
        px1: i32,
        /// Start sub-pixel Y.
        py1: i32,
        /// End sub-pixel X.
        px2: i32,
        /// End sub-pixel Y.
        py2: i32,
    },
    /// Circle centered at canvas sub-pixel `(pcx, pcy)` with `radius`.
    Circle {
        /// Center sub-pixel X.
        pcx: i32,
        /// Center sub-pixel Y.
        pcy: i32,
        /// Circle radius in canvas units.
        radius: i32,
    },
}

/// Virtual 2D sub-pixel plane geometry canvas with `2x4` Braille and ASCII rendering.
#[derive(Debug, Clone)]
pub struct TuiCanvas {
    width: u32,
    height: u32,
    cols: usize,
    rows: usize,
    mode: TuiCanvasMode,
    origin_x: i32,
    origin_y: i32,
    cartesian_y_up: bool,
    pixels: Vec<SubPixel>,
    labels: Vec<Option<char>>,
    primitives: Vec<GeoPrimitive>,
}

impl Default for TuiCanvas {
    fn default() -> Self {
        Self::new(120, 72)
    }
}

impl TuiCanvas {
    /// Creates and clears a new [`TuiCanvas`] of `(width, height)` sub-pixels (rounded up to a
    /// multiple of `2x4` character cells and clamped to [`MAX_TUI_CANVAS_WIDTH`] x [`MAX_TUI_CANVAS_HEIGHT`]).
    pub fn new(width: u32, height: u32) -> Self {
        let clamped_w = width.clamp(16, MAX_TUI_CANVAS_WIDTH);
        let clamped_h = height.clamp(16, MAX_TUI_CANVAS_HEIGHT);
        let cols = (clamped_w.div_ceil(2)) as usize;
        let rows = (clamped_h.div_ceil(4)) as usize;
        let eff_w = (cols * 2) as u32;
        let eff_h = (rows * 4) as u32;

        Self {
            width: eff_w,
            height: eff_h,
            cols,
            rows,
            mode: TuiCanvasMode::Braille,
            origin_x: 0,
            origin_y: 0,
            cartesian_y_up: false,
            pixels: vec![SubPixel::Empty; (eff_w * eff_h) as usize],
            labels: vec![None; cols * rows],
            primitives: Vec::new(),
        }
    }

    /// Sub-pixel canvas width.
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Sub-pixel canvas height.
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Active character rendering mode ([`TuiCanvasMode::Braille`] or [`TuiCanvasMode::Ascii`]).
    pub const fn mode(&self) -> TuiCanvasMode {
        self.mode
    }

    /// Switches between Unicode Braille (`2x4`) and 7-bit ASCII fallback mode.
    pub fn set_mode(&mut self, mode: TuiCanvasMode) {
        self.mode = mode;
    }

    /// Recorded vector geometry primitives for optional pixel-mode forwarding into `CompositorActor`.
    pub fn primitives(&self) -> &[GeoPrimitive] {
        &self.primitives
    }

    /// Clears all sub-pixels, text labels, recorded primitives, and resets Cartesian axes.
    pub fn clear(&mut self) {
        self.pixels.fill(SubPixel::Empty);
        self.labels.fill(None);
        self.primitives.clear();
        self.origin_x = 0;
        self.origin_y = 0;
        self.cartesian_y_up = false;
    }

    /// Maps user geometry coordinates `(x, y)` to canvas sub-pixels `(px, py)`.
    ///
    /// Once [`Self::draw_axes`] has configured a Cartesian origin `(origin_x, origin_y)`,
    /// `+X` points right (`origin_x + x`) and `+Y` points **up** (`origin_y - y`).
    #[inline]
    pub const fn to_canvas_px(&self, x: i32, y: i32) -> (i32, i32) {
        if self.cartesian_y_up {
            (self.origin_x.saturating_add(x), self.origin_y.saturating_sub(y))
        } else {
            (x, y)
        }
    }

    #[inline]
    fn set_raw_px(&mut self, px: i32, py: i32, kind: SubPixel) {
        if px < 0 || py < 0 || px >= self.width as i32 || py >= self.height as i32 {
            return;
        }
        let idx = (py as usize) * (self.width as usize) + (px as usize);
        let cur = self.pixels[idx];
        self.pixels[idx] = match (cur, kind) {
            (SubPixel::Shape, _) | (_, SubPixel::Shape) => SubPixel::Shape,
            (SubPixel::AxisCross, _) | (_, SubPixel::AxisCross) => SubPixel::AxisCross,
            (SubPixel::AxisH, SubPixel::AxisV) | (SubPixel::AxisV, SubPixel::AxisH) => {
                SubPixel::AxisCross
            }
            (_, next) => next,
        };
    }

    fn put_label_at_cell(&mut self, start_col: isize, row: isize, text: &str) {
        if row < 0 || row >= self.rows as isize || text.is_empty() {
            return;
        }
        let r = row as usize;
        for (i, ch) in text.chars().enumerate() {
            let c = start_col + i as isize;
            if c >= 0 && c < self.cols as isize {
                self.labels[r * self.cols + c as usize] = Some(ch);
            }
        }
    }

    /// Configures the Cartesian origin at `(origin_x, origin_y)` (`+X` right, `+Y` up) and draws
    /// horizontal/vertical axes with tick marks every `step` units plus `"X"`, `"Y"`, and `"0"` labels.
    pub fn draw_axes(&mut self, origin_x: i32, origin_y: i32, step: i32) {
        self.origin_x = origin_x;
        self.origin_y = origin_y;
        self.cartesian_y_up = true;

        let tick_step = step.max(2);
        self.primitives.push(GeoPrimitive::Axes {
            origin_px: origin_x,
            origin_py: origin_y,
            step: tick_step,
        });

        // Horizontal X axis
        for px in 0..(self.width as i32) {
            self.set_raw_px(px, origin_y, SubPixel::AxisH);
        }
        // Vertical Y axis
        for py in 0..(self.height as i32) {
            self.set_raw_px(origin_x, py, SubPixel::AxisV);
        }
        self.set_raw_px(origin_x, origin_y, SubPixel::AxisCross);

        // X-axis tick marks outward from `origin_x`
        let mut tx = origin_x + tick_step;
        while tx < self.width as i32 {
            self.set_raw_px(tx, origin_y - 1, SubPixel::AxisCross);
            self.set_raw_px(tx, origin_y + 1, SubPixel::AxisCross);
            tx += tick_step;
        }
        let mut txn = origin_x - tick_step;
        while txn >= 0 {
            self.set_raw_px(txn, origin_y - 1, SubPixel::AxisCross);
            self.set_raw_px(txn, origin_y + 1, SubPixel::AxisCross);
            txn -= tick_step;
        }

        // Y-axis tick marks outward from `origin_y`
        let mut ty = origin_y + tick_step;
        while ty < self.height as i32 {
            self.set_raw_px(origin_x - 1, ty, SubPixel::AxisCross);
            self.set_raw_px(origin_x + 1, ty, SubPixel::AxisCross);
            ty += tick_step;
        }
        let mut tyn = origin_y - tick_step;
        while tyn >= 0 {
            self.set_raw_px(origin_x - 1, tyn, SubPixel::AxisCross);
            self.set_raw_px(origin_x + 1, tyn, SubPixel::AxisCross);
            tyn -= tick_step;
        }

        // Axis character labels (`X`, `Y`, and `0` at origin)
        let ox_cell = (origin_x / 2) as isize;
        let oy_cell = (origin_y / 4) as isize;
        self.put_label_at_cell((self.cols as isize).saturating_sub(2), oy_cell, "X");
        self.put_label_at_cell(ox_cell + 1, 0, "Y");
        if ox_cell > 0 && oy_cell + 1 < self.rows as isize {
            self.put_label_at_cell(ox_cell - 1, oy_cell + 1, "0");
        }
    }

    fn draw_raw_line(&mut self, mut x0: i32, mut y0: i32, x1: i32, y1: i32) {
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;

        loop {
            self.set_raw_px(x0, y0, SubPixel::Shape);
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

    /// Plots a bold vertex point marker at `(x, y)` and places `label` in the adjacent cell.
    pub fn plot_point(&mut self, x: i32, y: i32, label: &str) {
        let (px, py) = self.to_canvas_px(x, y);
        self.primitives.push(GeoPrimitive::Point {
            px,
            py,
            label: String::from(label),
        });

        for (dx, dy) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)] {
            self.set_raw_px(px + dx, py + dy, SubPixel::Shape);
        }

        let trimmed = label.trim();
        if !trimmed.is_empty() {
            let cell_c = (px / 2) as isize;
            let cell_r = (py / 4) as isize;
            let label_w = trimmed.chars().count() as isize;
            let target_c = if cell_c + 1 + label_w <= self.cols as isize {
                cell_c + 1
            } else {
                (cell_c - label_w).max(0)
            };
            self.put_label_at_cell(target_c, cell_r, trimmed);
        }
    }

    /// Draws a line segment between `(x1, y1)` and `(x2, y2)` via integer Bresenham.
    pub fn draw_line(&mut self, x1: i32, y1: i32, x2: i32, y2: i32) {
        let (px1, py1) = self.to_canvas_px(x1, y1);
        let (px2, py2) = self.to_canvas_px(x2, y2);
        self.primitives.push(GeoPrimitive::Line {
            px1,
            py1,
            px2,
            py2,
        });
        self.draw_raw_line(px1, py1, px2, py2);
    }

    /// Draws a triangle connecting vertices `(x1, y1)`, `(x2, y2)`, and `(x3, y3)`.
    pub fn draw_triangle(
        &mut self,
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        x3: i32,
        y3: i32,
    ) {
        self.draw_line(x1, y1, x2, y2);
        self.draw_line(x2, y2, x3, y3);
        self.draw_line(x3, y3, x1, y1);
    }

    /// Draws an axis-aligned rectangle starting at `(x, y)` of `(width, height)` units.
    pub fn draw_rect(&mut self, x: i32, y: i32, width: i32, height: i32) {
        let x2 = x.saturating_add(width);
        let y2 = y.saturating_add(height);
        self.draw_line(x, y, x2, y);
        self.draw_line(x2, y, x2, y2);
        self.draw_line(x2, y2, x, y2);
        self.draw_line(x, y2, x, y);
    }

    /// Draws a circle centered at `(cx, cy)` with `radius` using the midpoint circle algorithm.
    pub fn draw_circle(&mut self, cx: i32, cy: i32, radius: i32) {
        let (pcx, pcy) = self.to_canvas_px(cx, cy);
        if radius < 0 {
            return;
        }
        self.primitives.push(GeoPrimitive::Circle {
            pcx,
            pcy,
            radius,
        });
        if radius == 0 {
            self.set_raw_px(pcx, pcy, SubPixel::Shape);
            return;
        }

        let mut x = radius;
        let mut y = 0i32;
        let mut err = 1 - radius;

        while x >= y {
            for (px, py) in [
                (pcx + x, pcy + y),
                (pcx + y, pcy + x),
                (pcx - y, pcy + x),
                (pcx - x, pcy + y),
                (pcx - x, pcy - y),
                (pcx - y, pcy - x),
                (pcx + y, pcy - x),
                (pcx + x, pcy - y),
            ] {
                self.set_raw_px(px, py, SubPixel::Shape);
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

    fn cell_char(&self, col: usize, row: usize) -> char {
        if let Some(ch) = self.labels[row * self.cols + col] {
            return ch;
        }
        let base_x = col * 2;
        let base_y = row * 4;
        let w = self.width as usize;

        match self.mode {
            TuiCanvasMode::Braille => {
                // ISO/TR 11548-1 Braille bit positions for a 2x4 sub-pixel block:
                // (0,0)->0x01, (0,1)->0x02, (0,2)->0x04, (0,3)->0x40
                // (1,0)->0x08, (1,1)->0x10, (1,2)->0x20, (1,3)->0x80
                const BITS: [[u8; 2]; 4] = [
                    [0x01, 0x08],
                    [0x02, 0x10],
                    [0x04, 0x20],
                    [0x40, 0x80],
                ];
                let mut mask = 0u8;
                for dy in 0..4 {
                    let row_off = (base_y + dy) * w;
                    for dx in 0..2 {
                        if self.pixels[row_off + base_x + dx] != SubPixel::Empty {
                            mask |= BITS[dy][dx];
                        }
                    }
                }
                if mask == 0 {
                    ' '
                } else {
                    char::from_u32(0x2800 + mask as u32).unwrap_or('*')
                }
            }

            TuiCanvasMode::Ascii => {
                let mut shape_hits = 0u8;
                let mut has_h = false;
                let mut has_v = false;
                let mut has_cross = false;
                for dy in 0..4 {
                    let row_off = (base_y + dy) * w;
                    for dx in 0..2 {
                        match self.pixels[row_off + base_x + dx] {
                            SubPixel::Empty => {}
                            SubPixel::Shape => shape_hits += 1,
                            SubPixel::AxisH => has_h = true,
                            SubPixel::AxisV => has_v = true,
                            SubPixel::AxisCross => has_cross = true,
                        }
                    }
                }
                if shape_hits >= 4 {
                    '#'
                } else if shape_hits >= 2 {
                    '*'
                } else if shape_hits == 1 {
                    '.'
                } else if has_cross || (has_h && has_v) {
                    '+'
                } else if has_h {
                    '-'
                } else if has_v {
                    '|'
                } else {
                    ' '
                }
            }
        }
    }

    /// Renders the complete framed geometry canvas as a multi-line UTF-8 string ready for
    /// terminal display (`┌── ... ──┐` in Braille mode or `+-- ... --+` in ASCII mode).
    pub fn render_framed(&self) -> String {
        let (tl, tr, bl, br, hz, vt) = match self.mode {
            TuiCanvasMode::Braille => ('┌', '┐', '└', '┘', '─', '│'),
            TuiCanvasMode::Ascii => ('+', '+', '+', '+', '-', '|'),
        };

        let header_label = format!(" Geometry Canvas ({}x{}) ", self.width, self.height);
        let hlen = header_label.chars().count();
        let mut out = String::with_capacity((self.cols + 6) * (self.rows + 3));

        // Top border with centered header badge
        out.push(tl);
        if hlen + 2 <= self.cols {
            let left_pad = (self.cols - hlen) / 2;
            let right_pad = self.cols - hlen - left_pad;
            for _ in 0..left_pad {
                out.push(hz);
            }
            out.push_str(&header_label);
            for _ in 0..right_pad {
                out.push(hz);
            }
        } else {
            for _ in 0..self.cols {
                out.push(hz);
            }
        }
        out.push(tr);
        out.push('\n');

        // Canvas character rows
        for r in 0..self.rows {
            out.push(vt);
            for c in 0..self.cols {
                out.push(self.cell_char(c, r));
            }
            out.push(vt);
            out.push('\n');
        }

        // Bottom border
        out.push(bl);
        for _ in 0..self.cols {
            out.push(hz);
        }
        out.push(br);
        let _ = writeln!(out);
        out
    }
}
