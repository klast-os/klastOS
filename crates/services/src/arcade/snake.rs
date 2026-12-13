// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! `snake`: Classic Nokia-style grid Snake with wall-wrap vs. solid-wall toggle,
//! [`RngSource`]-driven food placement, progressive speedup, and monochrome green LCD palette mode.

use alloc::collections::VecDeque;
use alloc::format;
use alloc::string::String;

use klastos_gfx::{FONT_WIDTH, Rect};
use klastos_hal::RngSource;
use klastos_kernel::DrawList;

use super::{
    ArcadeKey, HUD_AMBER, HUD_BORDER, HUD_CORAL, HUD_CYAN, HUD_MINT, HUD_PANEL, HUD_TEXT,
    draw_overlay_banner,
};

const GRID_W: i32 = 24;
const GRID_H: i32 = 18;
const MAX_CELLS: usize = (GRID_W * GRID_H) as usize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    const fn opposite(self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }

    const fn delta(self) -> (i32, i32) {
        match self {
            Self::Up => (0, -1),
            Self::Down => (0, 1),
            Self::Left => (-1, 0),
            Self::Right => (1, 0),
        }
    }
}

/// Classic Nokia-style Snake game state.
pub struct SnakeGame {
    body: VecDeque<(i32, i32)>,
    dir: Dir,
    queued_dirs: [Option<Dir>; 2],
    food: (i32, i32),
    wrap_walls: bool,
    lcd_palette: bool,
    score: u32,
    eaten: u32,
    accum_us: u64,
    game_over: bool,
}

impl SnakeGame {
    /// Initializes a new [`SnakeGame`] with a 4-segment snake and random food cell.
    pub fn new(rng: &mut impl RngSource) -> Self {
        let mut g = Self {
            body: VecDeque::with_capacity(64),
            dir: Dir::Right,
            queued_dirs: [None, None],
            food: (16, 9),
            wrap_walls: true,
            lcd_palette: false,
            score: 0,
            eaten: 0,
            accum_us: 0,
            game_over: false,
        };
        g.reset(rng);
        g
    }

    /// Resets the snake arena while preserving the user's wall-mode and LCD palette preferences.
    pub fn reset(&mut self, rng: &mut impl RngSource) {
        self.body.clear();
        let cy = GRID_H / 2;
        self.body.push_back((9, cy));
        self.body.push_back((8, cy));
        self.body.push_back((7, cy));
        self.body.push_back((6, cy));
        self.dir = Dir::Right;
        self.queued_dirs = [None, None];
        self.score = 0;
        self.eaten = 0;
        self.accum_us = 0;
        self.game_over = false;
        self.spawn_food(rng);
    }

    /// Current player score.
    pub const fn score(&self) -> u32 {
        self.score
    }

    /// `true` once the snake collides with a solid wall or its own body.
    pub const fn is_game_over(&self) -> bool {
        self.game_over
    }

    fn step_interval_us(&self) -> u64 {
        // Starts at 135 ms/cell (~7.4 cells/s), accelerates smoothly down to 52 ms/cell (~19 cells/s).
        let speedup = (self.eaten as u64).saturating_mul(3_200);
        135_000u64.saturating_sub(speedup).max(52_000)
    }

    fn spawn_food(&mut self, rng: &mut impl RngSource) {
        if self.body.len() >= MAX_CELLS {
            self.game_over = true;
            return;
        }
        let free_count = MAX_CELLS - self.body.len();
        let target_idx = (rng.next_u32() as usize) % free_count;
        let mut seen = 0usize;
        for y in 0..GRID_H {
            for x in 0..GRID_W {
                if !self.body.contains(&(x, y)) {
                    if seen == target_idx {
                        self.food = (x, y);
                        return;
                    }
                    seen += 1;
                }
            }
        }
    }

    fn queue_turn(&mut self, next: Dir) {
        let base = self.queued_dirs[1]
            .or(self.queued_dirs[0])
            .unwrap_or(self.dir);
        if next == base || next == base.opposite() {
            return;
        }
        if self.queued_dirs[0].is_none() {
            self.queued_dirs[0] = Some(next);
        } else if self.queued_dirs[1].is_none() {
            self.queued_dirs[1] = Some(next);
        }
    }

    pub(crate) fn handle_key(&mut self, key: ArcadeKey, _rng: &mut impl RngSource) -> bool {
        match key {
            ArcadeKey::ArrowUp | ArcadeKey::W => {
                self.queue_turn(Dir::Up);
                false
            }
            ArcadeKey::ArrowDown | ArcadeKey::S => {
                self.queue_turn(Dir::Down);
                false
            }
            ArcadeKey::ArrowLeft | ArcadeKey::A => {
                self.queue_turn(Dir::Left);
                false
            }
            ArcadeKey::ArrowRight | ArcadeKey::D => {
                self.queue_turn(Dir::Right);
                false
            }
            ArcadeKey::Tab | ArcadeKey::Char(b'b' | b'B') => {
                self.wrap_walls = !self.wrap_walls;
                true
            }
            ArcadeKey::Space | ArcadeKey::Char(b'c' | b'C') => {
                self.lcd_palette = !self.lcd_palette;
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
        let interval = self.step_interval_us();
        if self.accum_us < interval {
            return false;
        }
        self.accum_us %= interval;

        if let Some(d) = self.queued_dirs[0].take() {
            self.dir = d;
            self.queued_dirs[0] = self.queued_dirs[1].take();
        }

        let (hx, hy) = self.body.front().copied().unwrap_or((10, 9));
        let (dx, dy) = self.dir.delta();
        let mut nx = hx + dx;
        let mut ny = hy + dy;

        if self.wrap_walls {
            nx = nx.rem_euclid(GRID_W);
            ny = ny.rem_euclid(GRID_H);
        } else if !(0..GRID_W).contains(&nx) || !(0..GRID_H).contains(&ny) {
            self.game_over = true;
            return true;
        }

        let will_eat = (nx, ny) == self.food;
        if !will_eat {
            self.body.pop_back();
        }

        if self.body.contains(&(nx, ny)) {
            self.game_over = true;
            return true;
        }

        self.body.push_front((nx, ny));
        if will_eat {
            self.eaten = self.eaten.saturating_add(1);
            let wall_bonus = if self.wrap_walls { 10 } else { 15 };
            self.score = self.score.saturating_add(wall_bonus + (self.eaten / 4) * 5);
            self.spawn_food(rng);
        }
        true
    }

    pub(crate) fn render(&self, dl: &mut DrawList, area: Rect, _high_score: u32, paused: bool) {
        let (arena_bg, grid_col, border_col, head_col, body_col, food_col, badge_fg) =
            if self.lcd_palette {
                // Classic Nokia 3310 / Game Boy DMG olive LCD palette
                (
                    0x8BAC0F,
                    0x7B9A0E,
                    0x0F380F,
                    0x0F380F,
                    0x306230,
                    0x0F380F,
                    0x9BBC0F,
                )
            } else {
                (
                    0x0B1322,
                    0x132038,
                    if self.wrap_walls { HUD_CYAN } else { HUD_CORAL },
                    HUD_CYAN,
                    HUD_MINT,
                    HUD_AMBER,
                    HUD_TEXT,
                )
            };

        // Top sub-status strip inside area (20 px)
        let info_h = 20u32;
        let info_rect = Rect::new(area.x, area.y, area.width, info_h);
        dl.fill_rect(info_rect, HUD_PANEL);
        dl.draw_border(info_rect, HUD_BORDER);
        let wall_lbl = if self.wrap_walls {
            "WALLS: WRAP (Tab)"
        } else {
            "WALLS: SOLID (Tab)"
        };
        let pal_lbl = if self.lcd_palette {
            "LCD: NOKIA GREEN (C/Space)"
        } else {
            "LCD: MIDNIGHT (C/Space)"
        };
        let spd = 1 + (self.eaten / 3);
        let status = format!(
            "{}  │  {}  │  LEN: {}  │  SPD: {}x",
            wall_lbl,
            pal_lbl,
            self.body.len(),
            spd
        );
        let max_c = (area.width.saturating_sub(12) / FONT_WIDTH) as usize;
        let clipped: String = status.chars().take(max_c).collect();
        dl.draw_text(area.x + 6, area.y + 2, clipped, badge_fg, None);

        let board_area_y = area.y + info_h + 4;
        let board_area_h = area.height.saturating_sub(info_h + 4).max(36);
        let cell_w = (area.width.saturating_sub(8) / GRID_W as u32).max(4);
        let cell_h = (board_area_h.saturating_sub(8) / GRID_H as u32).max(4);
        let cell = cell_w.min(cell_h);

        let bw = cell * GRID_W as u32;
        let bh = cell * GRID_H as u32;
        let bx = area.x + area.width.saturating_sub(bw) / 2;
        let by = board_area_y + board_area_h.saturating_sub(bh) / 2;

        let outer = Rect::new(bx.saturating_sub(2), by.saturating_sub(2), bw + 4, bh + 4);
        dl.fill_rect(outer, arena_bg);
        dl.draw_border(outer, border_col);

        // Subtle internal grid dots when cell >= 10
        if cell >= 10 {
            for gy in 0..GRID_H {
                for gx in 0..GRID_W {
                    let px = bx + gx as u32 * cell + cell / 2;
                    let py = by + gy as u32 * cell + cell / 2;
                    dl.fill_rect(Rect::new(px, py, 1, 1), grid_col);
                }
            }
        }

        // Draw Food (crisp diamond/framed block)
        let fx = bx + self.food.0 as u32 * cell;
        let fy = by + self.food.1 as u32 * cell;
        let pad = if cell >= 8 { 2 } else { 1 };
        let frect = Rect::new(
            fx + pad,
            fy + pad,
            cell.saturating_sub(pad * 2).max(2),
            cell.saturating_sub(pad * 2).max(2),
        );
        dl.fill_rect(frect, food_col);
        if self.lcd_palette && frect.width >= 5 {
            dl.fill_rect(
                Rect::new(frect.x + 2, frect.y + 2, frect.width - 4, frect.height - 4),
                arena_bg,
            );
        }

        // Draw Snake segments
        for (idx, &(sx, sy)) in self.body.iter().enumerate() {
            let px = bx + sx as u32 * cell;
            let py = by + sy as u32 * cell;
            let inset = if idx == 0 { 0 } else { 1 };
            let seg = Rect::new(
                px + inset,
                py + inset,
                cell.saturating_sub(inset * 2).max(2),
                cell.saturating_sub(inset * 2).max(2),
            );
            dl.fill_rect(seg, if idx == 0 { head_col } else { body_col });
            if idx == 0 && cell >= 8 {
                let eye_col = arena_bg;
                dl.fill_rect(Rect::new(px + cell / 3, py + cell / 3, 2, 2), eye_col);
            }
        }

        if self.game_over {
            draw_overlay_banner(
                dl,
                outer,
                "GAME OVER — SNAKE",
                "Press SPACE / R to Play Again, or Q to Quit",
                HUD_CORAL,
            );
        } else if paused {
            draw_overlay_banner(
                dl,
                outer,
                "PAUSED",
                "Press P or SPACE to Resume",
                HUD_AMBER,
            );
        }
    }
}
