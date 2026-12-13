// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! `tetris`: Standard 10×20 falling-blocks Tetris with all 7 classic tetrominoes (`I, O, T, S, Z, J, L`),
//! 7-bag randomizer, wall-kick rotation (`Up` / `Space`), soft drop (`Down`), hard drop (`Enter`),
//! ghost landing preview, next-piece preview box, Single/Double/Triple/Tetris scoring, and level speedups.

use alloc::format;

use klastos_gfx::{FONT_HEIGHT, Rect};
use klastos_hal::RngSource;
use klastos_kernel::DrawList;

use super::{
    ArcadeKey, HUD_AMBER, HUD_BORDER, HUD_CORAL, HUD_CYAN, HUD_MINT, HUD_MUTED, HUD_PANEL,
    HUD_TEXT, draw_overlay_banner,
};

const BOARD_W: usize = 10;
const BOARD_H: usize = 20;

const PIECE_COLORS: [u32; 7] = [
    0x22D3EE, // I — Cyan
    0xFACC15, // O — Yellow
    0xC084FC, // T — Purple
    0x4ADE80, // S — Green
    0xF87171, // Z — Red
    0x60A5FA, // J — Blue
    0xFB923C, // L — Orange
];

/// Four `(dx, dy)` cell offsets for each `(piece_idx 0..7, rotation 0..4)` inside a 4×4 box.
const TETROMINOES: [[[(i32, i32); 4]; 4]; 7] = [
    // 0: I
    [
        [(0, 1), (1, 1), (2, 1), (3, 1)],
        [(2, 0), (2, 1), (2, 2), (2, 3)],
        [(0, 2), (1, 2), (2, 2), (3, 2)],
        [(1, 0), (1, 1), (1, 2), (1, 3)],
    ],
    // 1: O
    [
        [(1, 0), (2, 0), (1, 1), (2, 1)],
        [(1, 0), (2, 0), (1, 1), (2, 1)],
        [(1, 0), (2, 0), (1, 1), (2, 1)],
        [(1, 0), (2, 0), (1, 1), (2, 1)],
    ],
    // 2: T
    [
        [(1, 0), (0, 1), (1, 1), (2, 1)],
        [(1, 0), (1, 1), (2, 1), (1, 2)],
        [(0, 1), (1, 1), (2, 1), (1, 2)],
        [(1, 0), (0, 1), (1, 1), (1, 2)],
    ],
    // 3: S
    [
        [(1, 0), (2, 0), (0, 1), (1, 1)],
        [(1, 0), (1, 1), (2, 1), (2, 2)],
        [(1, 1), (2, 1), (0, 2), (1, 2)],
        [(0, 0), (0, 1), (1, 1), (1, 2)],
    ],
    // 4: Z
    [
        [(0, 0), (1, 0), (1, 1), (2, 1)],
        [(2, 0), (1, 1), (2, 1), (1, 2)],
        [(0, 1), (1, 1), (1, 2), (2, 2)],
        [(1, 0), (0, 1), (1, 1), (0, 2)],
    ],
    // 5: J
    [
        [(0, 0), (0, 1), (1, 1), (2, 1)],
        [(1, 0), (2, 0), (1, 1), (1, 2)],
        [(0, 1), (1, 1), (2, 1), (2, 2)],
        [(1, 0), (1, 1), (0, 2), (1, 2)],
    ],
    // 6: L
    [
        [(2, 0), (0, 1), (1, 1), (2, 1)],
        [(1, 0), (1, 1), (1, 2), (2, 2)],
        [(0, 1), (1, 1), (2, 1), (0, 2)],
        [(0, 0), (1, 0), (1, 1), (1, 2)],
    ],
];

/// Classic 10×20 Falling-Blocks Tetris game state.
pub struct TetrisGame {
    board: [[u8; BOARD_W]; BOARD_H],
    bag: [u8; 7],
    bag_idx: usize,
    cur_kind: u8,
    cur_rot: u8,
    cur_x: i32,
    cur_y: i32,
    next_kind: u8,
    score: u32,
    lines: u32,
    level: u32,
    last_clear_banner: &'static str,
    accum_us: u64,
    game_over: bool,
}

impl TetrisGame {
    /// Constructs and starts a fresh 10×20 [`TetrisGame`].
    pub fn new(rng: &mut impl RngSource) -> Self {
        let mut g = Self {
            board: [[0; BOARD_W]; BOARD_H],
            bag: [0, 1, 2, 3, 4, 5, 6],
            bag_idx: 7,
            cur_kind: 0,
            cur_rot: 0,
            cur_x: 3,
            cur_y: 0,
            next_kind: 0,
            score: 0,
            lines: 0,
            level: 1,
            last_clear_banner: "READY",
            accum_us: 0,
            game_over: false,
        };
        g.reset(rng);
        g
    }

    /// Resets the 10×20 playfield, score, level, and 7-bag generator.
    pub fn reset(&mut self, rng: &mut impl RngSource) {
        self.board = [[0; BOARD_W]; BOARD_H];
        self.bag_idx = 7;
        self.score = 0;
        self.lines = 0;
        self.level = 1;
        self.last_clear_banner = "READY";
        self.accum_us = 0;
        self.game_over = false;
        self.next_kind = self.draw_from_bag(rng);
        self.spawn_next_piece(rng);
    }

    /// Current player score.
    pub const fn score(&self) -> u32 {
        self.score
    }

    /// `true` when newly spawned tetrominoes collide at the top of the well.
    pub const fn is_game_over(&self) -> bool {
        self.game_over
    }

    fn draw_from_bag(&mut self, rng: &mut impl RngSource) -> u8 {
        if self.bag_idx >= 7 {
            self.bag = [0, 1, 2, 3, 4, 5, 6];
            // Fisher-Yates shuffle using RngSource
            for i in (1..7).rev() {
                let j = (rng.next_u32() as usize) % (i + 1);
                self.bag.swap(i, j);
            }
            self.bag_idx = 0;
        }
        let k = self.bag[self.bag_idx];
        self.bag_idx += 1;
        k
    }

    fn fall_interval_us(&self) -> u64 {
        // Level 1 = 720 ms/row, accelerating by ~62 ms per level down to 95 ms/row.
        let drop = (self.level.saturating_sub(1) as u64).saturating_mul(62_000);
        720_000u64.saturating_sub(drop).max(95_000)
    }

    fn fits(&self, kind: u8, rot: u8, px: i32, py: i32) -> bool {
        let cells = &TETROMINOES[kind as usize][rot as usize];
        for &(dx, dy) in cells {
            let x = px + dx;
            let y = py + dy;
            if !(0..BOARD_W as i32).contains(&x) || y >= BOARD_H as i32 {
                return false;
            }
            if y >= 0 && self.board[y as usize][x as usize] != 0 {
                return false;
            }
        }
        true
    }

    fn spawn_next_piece(&mut self, rng: &mut impl RngSource) {
        self.cur_kind = self.next_kind;
        self.next_kind = self.draw_from_bag(rng);
        self.cur_rot = 0;
        self.cur_x = 3;
        self.cur_y = 0;
        if !self.fits(self.cur_kind, self.cur_rot, self.cur_x, self.cur_y) {
            self.game_over = true;
        }
    }

    fn try_rotate(&mut self) -> bool {
        let next_rot = (self.cur_rot + 1) & 3;
        const KICKS: [(i32, i32); 7] = [
            (0, 0),
            (-1, 0),
            (1, 0),
            (-2, 0),
            (2, 0),
            (0, -1),
            (-1, -1),
        ];
        for (kx, ky) in KICKS {
            if self.fits(self.cur_kind, next_rot, self.cur_x + kx, self.cur_y + ky) {
                self.cur_rot = next_rot;
                self.cur_x += kx;
                self.cur_y += ky;
                return true;
            }
        }
        false
    }

    fn ghost_y(&self) -> i32 {
        let mut gy = self.cur_y;
        while self.fits(self.cur_kind, self.cur_rot, self.cur_x, gy + 1) {
            gy += 1;
        }
        gy
    }

    fn lock_and_clear(&mut self, rng: &mut impl RngSource) {
        let color_id = self.cur_kind + 1;
        for &(dx, dy) in &TETROMINOES[self.cur_kind as usize][self.cur_rot as usize] {
            let x = self.cur_x + dx;
            let y = self.cur_y + dy;
            if (0..BOARD_W as i32).contains(&x) && (0..BOARD_H as i32).contains(&y) {
                self.board[y as usize][x as usize] = color_id;
            }
        }

        // Sweep completed rows bottom-up
        let mut cleared = 0u32;
        let mut write_row = BOARD_H;
        for read_row in (0..BOARD_H).rev() {
            if self.board[read_row].iter().all(|&c| c != 0) {
                cleared += 1;
            } else {
                write_row -= 1;
                if write_row != read_row {
                    self.board[write_row] = self.board[read_row];
                }
            }
        }
        for r in 0..write_row {
            self.board[r] = [0; BOARD_W];
        }

        if cleared > 0 {
            let base = match cleared {
                1 => {
                    self.last_clear_banner = "SINGLE!";
                    100
                }
                2 => {
                    self.last_clear_banner = "DOUBLE!";
                    300
                }
                3 => {
                    self.last_clear_banner = "TRIPLE!";
                    500
                }
                _ => {
                    self.last_clear_banner = "TETRIS!!";
                    800
                }
            };
            self.score = self.score.saturating_add(base * self.level);
            self.lines = self.lines.saturating_add(cleared);
            self.level = 1 + (self.lines / 10);
        }

        self.spawn_next_piece(rng);
    }

    pub(crate) fn handle_key(&mut self, key: ArcadeKey, rng: &mut impl RngSource) -> bool {
        if self.game_over {
            return false;
        }
        match key {
            ArcadeKey::ArrowLeft | ArcadeKey::A => {
                if self.fits(self.cur_kind, self.cur_rot, self.cur_x - 1, self.cur_y) {
                    self.cur_x -= 1;
                    return true;
                }
                false
            }
            ArcadeKey::ArrowRight | ArcadeKey::D => {
                if self.fits(self.cur_kind, self.cur_rot, self.cur_x + 1, self.cur_y) {
                    self.cur_x += 1;
                    return true;
                }
                false
            }
            ArcadeKey::ArrowUp | ArcadeKey::W | ArcadeKey::Space => self.try_rotate(),
            ArcadeKey::ArrowDown | ArcadeKey::S => {
                if self.fits(self.cur_kind, self.cur_rot, self.cur_x, self.cur_y + 1) {
                    self.cur_y += 1;
                    self.score = self.score.saturating_add(1);
                    self.accum_us = 0;
                } else {
                    self.lock_and_clear(rng);
                }
                true
            }
            ArcadeKey::Enter => {
                let mut dropped = 0u32;
                while self.fits(self.cur_kind, self.cur_rot, self.cur_x, self.cur_y + 1) {
                    self.cur_y += 1;
                    dropped += 1;
                }
                self.score = self.score.saturating_add(dropped * 2);
                self.accum_us = 0;
                self.lock_and_clear(rng);
                true
            }
            _ => false,
        }
    }

    pub(crate) fn step(&mut self, dt_us: u64, rng: &mut impl RngSource) -> bool {
        if self.game_over {
            return false;
        }
        self.accum_us = self.accum_us.saturating_add(dt_us);
        let interval = self.fall_interval_us();
        if self.accum_us < interval {
            return false;
        }
        self.accum_us %= interval;

        if self.fits(self.cur_kind, self.cur_rot, self.cur_x, self.cur_y + 1) {
            self.cur_y += 1;
        } else {
            self.lock_and_clear(rng);
        }
        true
    }

    pub(crate) fn render(&self, dl: &mut DrawList, area: Rect, high_score: u32, paused: bool) {
        let side_w = 136u32.min(area.width / 3);
        let avail_board_w = area.width.saturating_sub(side_w + 18).max(60);
        let cell_w = (avail_board_w / BOARD_W as u32).max(5);
        let cell_h = (area.height.saturating_sub(8) / BOARD_H as u32).max(5);
        let cell = cell_w.min(cell_h);

        let bw = cell * BOARD_W as u32;
        let bh = cell * BOARD_H as u32;
        let total_w = bw + 12 + side_w;
        let start_x = area.x + area.width.saturating_sub(total_w) / 2;
        let by = area.y + area.height.saturating_sub(bh) / 2;

        // Well frame
        let well = Rect::new(start_x.saturating_sub(2), by.saturating_sub(2), bw + 4, bh + 4);
        dl.fill_rect(well, 0x0A101D);
        dl.draw_border(well, HUD_CYAN);

        // Background grid & locked blocks
        for r in 0..BOARD_H {
            for c in 0..BOARD_W {
                let px = start_x + c as u32 * cell;
                let py = by + r as u32 * cell;
                let cid = self.board[r][c];
                if cid != 0 {
                    let col = PIECE_COLORS[(cid - 1) as usize % 7];
                    dl.fill_rect(
                        Rect::new(px + 1, py + 1, cell.saturating_sub(2).max(2), cell.saturating_sub(2).max(2)),
                        col,
                    );
                } else if cell >= 9 {
                    dl.fill_rect(Rect::new(px + cell / 2, py + cell / 2, 1, 1), 0x162238);
                }
            }
        }

        // Ghost landing preview + Active falling piece
        if !self.game_over {
            let gy = self.ghost_y();
            let piece_col = PIECE_COLORS[self.cur_kind as usize % 7];
            if gy > self.cur_y {
                for &(dx, dy) in &TETROMINOES[self.cur_kind as usize][self.cur_rot as usize] {
                    let x = self.cur_x + dx;
                    let y = gy + dy;
                    if y >= 0 {
                        let px = start_x + x as u32 * cell;
                        let py = by + y as u32 * cell;
                        dl.draw_border(
                            Rect::new(px + 1, py + 1, cell.saturating_sub(2).max(3), cell.saturating_sub(2).max(3)),
                            0x334B6E,
                        );
                    }
                }
            }
            for &(dx, dy) in &TETROMINOES[self.cur_kind as usize][self.cur_rot as usize] {
                let x = self.cur_x + dx;
                let y = self.cur_y + dy;
                if y >= 0 {
                    let px = start_x + x as u32 * cell;
                    let py = by + y as u32 * cell;
                    dl.fill_rect(
                        Rect::new(px + 1, py + 1, cell.saturating_sub(2).max(2), cell.saturating_sub(2).max(2)),
                        piece_col,
                    );
                }
            }
        }

        // Right-hand Next-Piece & Telemetry Sidebar
        let sx = well.right() + 10;
        if side_w >= 88 && sx + side_w <= area.right() {
            let panel = Rect::new(sx, well.y, side_w, bh + 4);
            dl.fill_rect(panel, HUD_PANEL);
            dl.draw_border(panel, HUD_BORDER);

            let mut cy = panel.y + 8;
            dl.draw_text(sx + 8, cy, "NEXT PIECE", HUD_CYAN, None);
            cy += FONT_HEIGHT + 4;

            let pcell = (side_w.saturating_sub(24) / 4).min(18).max(6);
            let box_sz = pcell * 4 + 8;
            let nbox = Rect::new(sx + 8, cy, box_sz, box_sz);
            dl.fill_rect(nbox, 0x090E1A);
            dl.draw_border(nbox, HUD_BORDER);
            let ncol = PIECE_COLORS[self.next_kind as usize % 7];
            for &(dx, dy) in &TETROMINOES[self.next_kind as usize][0] {
                let nx = nbox.x + 4 + dx as u32 * pcell;
                let ny = nbox.y + 4 + dy as u32 * pcell;
                dl.fill_rect(
                    Rect::new(nx + 1, ny + 1, pcell.saturating_sub(2).max(2), pcell.saturating_sub(2).max(2)),
                    ncol,
                );
            }
            cy = nbox.bottom() + 10;

            if cy + FONT_HEIGHT * 6 <= panel.bottom() {
                dl.draw_text(sx + 8, cy, format!("LEVEL : {}", self.level), HUD_MINT, None);
                cy += FONT_HEIGHT + 4;
                dl.draw_text(sx + 8, cy, format!("LINES : {}", self.lines), HUD_TEXT, None);
                cy += FONT_HEIGHT + 4;
                dl.draw_text(sx + 8, cy, format!("BEST  : {}", high_score), HUD_AMBER, None);
                cy += FONT_HEIGHT + 8;
                dl.draw_text(sx + 8, cy, self.last_clear_banner, HUD_CYAN, None);
                cy += FONT_HEIGHT + 8;
                if cy + FONT_HEIGHT * 2 <= panel.bottom() {
                    dl.draw_text(sx + 8, cy, "Up/Spc:Rot", HUD_MUTED, None);
                    dl.draw_text(sx + 8, cy + FONT_HEIGHT, "Enter :Drop", HUD_MUTED, None);
                }
            }
        }

        if self.game_over {
            draw_overlay_banner(
                dl,
                well,
                "GAME OVER — TETRIS",
                "Press SPACE / R to Restart, Q to Quit",
                HUD_CORAL,
            );
        } else if paused {
            draw_overlay_banner(dl, well, "PAUSED", "Press P or SPACE to Resume", HUD_AMBER);
        }
    }
}
