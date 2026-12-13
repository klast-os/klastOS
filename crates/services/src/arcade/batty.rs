// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! `batty`: Classic Breakout / Arkanoid Brick-Breaker with multi-row colored brick walls,
//! smooth paddle steering (`Left/Right` or `A/D`), reflection physics, multi-hit armored bricks,
//! lives counter, and 4 progressive brick layouts/levels.

use alloc::format;
use alloc::string::String;

use klastos_gfx::{FONT_WIDTH, Rect};
use klastos_kernel::DrawList;

use super::{
    ArcadeKey, HUD_AMBER, HUD_BORDER, HUD_CORAL, HUD_CYAN, HUD_MINT, HUD_PANEL, HUD_TEXT,
    draw_overlay_banner,
};

const ARENA_W: i32 = 1_000;
const ARENA_H: i32 = 700;
const BRICK_COLS: usize = 10;
const BRICK_ROWS: usize = 6;
const BRICK_TOP: i32 = 64;
const BRICK_H: i32 = 34;
const BRICK_W: i32 = 92;
const BRICK_LEFT: i32 = 40;

const PADDLE_Y: i32 = 646;
const PADDLE_W: i32 = 148;
const PADDLE_H: i32 = 18;
const BALL_R: i32 = 9;

const ROW_COLORS: [u32; BRICK_ROWS] = [
    0xF87171, // Row 0 — Coral Red
    0xFB923C, // Row 1 — Orange
    0xFACC15, // Row 2 — Gold Yellow
    0x4ADE80, // Row 3 — Emerald Mint
    0x38BDF8, // Row 4 — Electric Cyan
    0xA78BFA, // Row 5 — Violet
];

/// Classic Breakout / Arkanoid (`batty`) game state.
pub struct BattyGame {
    bricks: [[u8; BRICK_COLS]; BRICK_ROWS],
    bricks_left: u32,
    stage: u32,
    lives: u32,
    score: u32,
    paddle_x: i32,
    paddle_vel: i32,
    ball_stuck: bool,
    ball_x: i32,
    ball_y: i32,
    ball_vx: i32,
    ball_vy: i32,
    game_over: bool,
}

impl Default for BattyGame {
    fn default() -> Self {
        Self::new()
    }
}

impl BattyGame {
    /// Creates a new [`BattyGame`] starting at Stage 1 with 3 lives.
    pub fn new() -> Self {
        let mut g = Self {
            bricks: [[0; BRICK_COLS]; BRICK_ROWS],
            bricks_left: 0,
            stage: 1,
            lives: 3,
            score: 0,
            paddle_x: ARENA_W / 2,
            paddle_vel: 0,
            ball_stuck: true,
            ball_x: ARENA_W / 2,
            ball_y: PADDLE_Y - PADDLE_H / 2 - BALL_R - 2,
            ball_vx: 240,
            ball_vy: -410,
            game_over: false,
        };
        g.reset();
        g
    }

    /// Resets back to Stage 1 with 3 lives and 0 score.
    pub fn reset(&mut self) {
        self.stage = 1;
        self.lives = 3;
        self.score = 0;
        self.game_over = false;
        self.load_stage(1);
    }

    /// Current player score.
    pub const fn score(&self) -> u32 {
        self.score
    }

    /// `true` once all 3 lives are lost.
    pub const fn is_game_over(&self) -> bool {
        self.game_over
    }

    fn load_stage(&mut self, stage: u32) {
        self.bricks = [[0; BRICK_COLS]; BRICK_ROWS];
        let pattern = (stage.saturating_sub(1)) % 4;
        let mut count = 0u32;

        for r in 0..BRICK_ROWS {
            for c in 0..BRICK_COLS {
                let hp: u8 = match pattern {
                    // Stage 1: Classic Arkanoid Rainbow Wall (top row 2-hit silver armor)
                    0 => {
                        if r == 0 {
                            2
                        } else {
                            1
                        }
                    }
                    // Stage 2: Twin Towers with 3-hit gold capstones
                    1 => {
                        if c == 4 || c == 5 {
                            0
                        } else if r == 0 {
                            3
                        } else if r == 1 {
                            2
                        } else {
                            1
                        }
                    }
                    // Stage 3: Diamond Citadel
                    2 => {
                        let dx = (c as i32 * 2 - (BRICK_COLS as i32 - 1)).abs();
                        let dy = (r as i32 * 2 - (BRICK_ROWS as i32 - 1)).abs();
                        if dx + dy <= 10 {
                            if dx + dy <= 4 { 3 } else if r <= 1 { 2 } else { 1 }
                        } else {
                            0
                        }
                    }
                    // Stage 4: Armored Checkerboard Fortress
                    _ => {
                        if (r + c) % 2 == 0 {
                            if r == 0 { 3 } else { 2 }
                        } else {
                            1
                        }
                    }
                };
                self.bricks[r][c] = hp;
                if hp > 0 {
                    count += 1;
                }
            }
        }

        self.bricks_left = count;
        self.paddle_x = ARENA_W / 2;
        self.paddle_vel = 0;
        self.park_ball_on_paddle();
    }

    fn park_ball_on_paddle(&mut self) {
        self.ball_stuck = true;
        self.ball_x = self.paddle_x;
        self.ball_y = PADDLE_Y - PADDLE_H / 2 - BALL_R - 2;
        let base_vy = 410 + (self.stage.saturating_sub(1).min(5) as i32) * 28;
        self.ball_vx = 230;
        self.ball_vy = -base_vy;
    }

    fn clamp_paddle(x: i32) -> i32 {
        let half = PADDLE_W / 2;
        x.clamp(half + 10, ARENA_W - half - 10)
    }

    fn steer_paddle(&mut self, dir: i32) {
        self.paddle_x = Self::clamp_paddle(self.paddle_x + dir * 42);
        self.paddle_vel = dir * 460;
        if self.ball_stuck {
            self.ball_x = self.paddle_x;
        }
    }

    pub(crate) fn handle_key(&mut self, key: ArcadeKey) -> bool {
        if self.game_over {
            return false;
        }
        match key {
            ArcadeKey::ArrowLeft | ArcadeKey::A => {
                self.steer_paddle(-1);
                true
            }
            ArcadeKey::ArrowRight | ArcadeKey::D => {
                self.steer_paddle(1);
                true
            }
            ArcadeKey::Space | ArcadeKey::ArrowUp | ArcadeKey::W => {
                if self.ball_stuck {
                    self.ball_stuck = false;
                    return true;
                }
                false
            }
            _ => false,
        }
    }

    pub(crate) fn step(&mut self, dt_us: u64) -> bool {
        if self.game_over {
            return false;
        }
        let dt_ms = (dt_us / 1_000).max(1) as i32;

        if self.paddle_vel != 0 {
            self.paddle_x = Self::clamp_paddle(self.paddle_x + (self.paddle_vel * dt_ms) / 1_000);
            self.paddle_vel = (self.paddle_vel * 72) / 100;
            if self.paddle_vel.abs() < 14 {
                self.paddle_vel = 0;
            }
            if self.ball_stuck {
                self.ball_x = self.paddle_x;
            }
        }

        if self.ball_stuck {
            return true;
        }

        let prev_x = self.ball_x;
        let prev_y = self.ball_y;
        self.ball_x += (self.ball_vx * dt_ms) / 1_000;
        self.ball_y += (self.ball_vy * dt_ms) / 1_000;

        // Left / Right / Ceiling rebounds
        if self.ball_x - BALL_R <= 6 {
            self.ball_x = 6 + BALL_R;
            self.ball_vx = self.ball_vx.abs();
        } else if self.ball_x + BALL_R >= ARENA_W - 6 {
            self.ball_x = ARENA_W - 6 - BALL_R;
            self.ball_vx = -self.ball_vx.abs();
        }
        if self.ball_y - BALL_R <= 6 {
            self.ball_y = 6 + BALL_R;
            self.ball_vy = self.ball_vy.abs();
        }

        // Paddle bounce with angle control
        let p_top = PADDLE_Y - PADDLE_H / 2;
        if self.ball_vy > 0
            && self.ball_y + BALL_R >= p_top
            && prev_y + BALL_R <= PADDLE_Y + PADDLE_H
            && (self.ball_x - self.paddle_x).abs() <= (PADDLE_W / 2 + BALL_R)
        {
            self.ball_y = p_top - BALL_R;
            let offset = ((self.ball_x - self.paddle_x) * 100) / (PADDLE_W / 2).max(1);
            let base_vy = 415 + (self.stage.saturating_sub(1).min(5) as i32) * 28;
            self.ball_vx = (offset * 420) / 100;
            if self.ball_vx.abs() < 45 {
                self.ball_vx = if offset >= 0 { 55 } else { -55 };
            }
            self.ball_vy = -base_vy;
        }

        // Brick collision scan
        'bricks: for r in 0..BRICK_ROWS {
            for c in 0..BRICK_COLS {
                let hp = self.bricks[r][c];
                if hp == 0 {
                    continue;
                }
                let bx0 = BRICK_LEFT + (c as i32) * BRICK_W;
                let by0 = BRICK_TOP + (r as i32) * BRICK_H;
                let bx1 = bx0 + BRICK_W - 4;
                let by1 = by0 + BRICK_H - 4;

                if self.ball_x + BALL_R >= bx0
                    && self.ball_x - BALL_R <= bx1
                    && self.ball_y + BALL_R >= by0
                    && self.ball_y - BALL_R <= by1
                {
                    self.bricks[r][c] = hp - 1;
                    if hp == 1 {
                        self.bricks_left = self.bricks_left.saturating_sub(1);
                        self.score = self.score.saturating_add(25 * self.stage);
                    } else {
                        self.score = self.score.saturating_add(10 * self.stage);
                    }

                    // Reflect along axis of entry
                    let hit_side = prev_x + BALL_R < bx0 || prev_x - BALL_R > bx1;
                    if hit_side {
                        self.ball_vx = -self.ball_vx;
                    } else {
                        self.ball_vy = -self.ball_vy;
                    }
                    break 'bricks;
                }
            }
        }

        // Stage clear!
        if self.bricks_left == 0 {
            self.score = self.score.saturating_add(250 * self.stage);
            self.stage = self.stage.saturating_add(1);
            self.load_stage(self.stage);
            return true;
        }

        // Missed ball below floor
        if self.ball_y - BALL_R > ARENA_H {
            self.lives = self.lives.saturating_sub(1);
            if self.lives == 0 {
                self.game_over = true;
            } else {
                self.park_ball_on_paddle();
            }
        }

        true
    }

    pub(crate) fn render(&self, dl: &mut DrawList, area: Rect, _high_score: u32, paused: bool) {
        let info_h = 20u32;
        let info_rect = Rect::new(area.x, area.y, area.width, info_h);
        dl.fill_rect(info_rect, HUD_PANEL);
        dl.draw_border(info_rect, HUD_BORDER);

        let hearts = match self.lives {
            3 => "♥ ♥ ♥",
            2 => "♥ ♥ ·",
            1 => "♥ · ·",
            _ => "· · ·",
        };
        let status = format!(
            "STAGE: {}  │  LIVES: {} ({})  │  BRICKS LEFT: {}",
            self.stage, hearts, self.lives, self.bricks_left
        );
        let max_c = (area.width.saturating_sub(12) / FONT_WIDTH) as usize;
        let clipped: String = status.chars().take(max_c).collect();
        dl.draw_text(area.x + 6, area.y + 2, clipped, HUD_TEXT, None);

        let fy = area.y + info_h + 4;
        let fh = area.height.saturating_sub(info_h + 4).max(60);
        let field = Rect::new(area.x + 2, fy, area.width.saturating_sub(4), fh);
        dl.fill_rect(field, 0x080E1B);
        dl.draw_border(field, HUD_CYAN);

        let map_x = |vx: i32| -> u32 {
            field.x + ((vx.clamp(0, ARENA_W) as u64 * field.width as u64) / ARENA_W as u64) as u32
        };
        let map_y = |vy: i32| -> u32 {
            field.y + ((vy.clamp(0, ARENA_H) as u64 * field.height as u64) / ARENA_H as u64) as u32
        };

        // Draw Brick Wall
        for r in 0..BRICK_ROWS {
            for c in 0..BRICK_COLS {
                let hp = self.bricks[r][c];
                if hp == 0 {
                    continue;
                }
                let bx0 = map_x(BRICK_LEFT + (c as i32) * BRICK_W);
                let bx1 = map_x(BRICK_LEFT + (c as i32) * BRICK_W + BRICK_W - 6);
                let by0 = map_y(BRICK_TOP + (r as i32) * BRICK_H);
                let by1 = map_y(BRICK_TOP + (r as i32) * BRICK_H + BRICK_H - 6);
                let bw = bx1.saturating_sub(bx0).max(4);
                let bh = by1.saturating_sub(by0).max(4);
                let rect = Rect::new(bx0, by0, bw, bh);
                let fill = match hp {
                    3 => 0xFBBF24, // 3-hit Fortress Gold
                    2 => 0xCBD5E1, // 2-hit Armored Silver
                    _ => ROW_COLORS[r % ROW_COLORS.len()],
                };
                dl.fill_rect(rect, fill);
                if hp >= 2 && bw >= 6 && bh >= 6 {
                    dl.draw_border(
                        Rect::new(bx0 + 1, by0 + 1, bw - 2, bh - 2),
                        if hp == 3 { 0x92400E } else { 0x334155 },
                    );
                }
            }
        }

        // Draw Paddle
        let px0 = map_x(self.paddle_x - PADDLE_W / 2);
        let px1 = map_x(self.paddle_x + PADDLE_W / 2);
        let py0 = map_y(PADDLE_Y - PADDLE_H / 2);
        let py1 = map_y(PADDLE_Y + PADDLE_H / 2);
        let prect = Rect::new(
            px0,
            py0,
            px1.saturating_sub(px0).max(16),
            py1.saturating_sub(py0).max(6),
        );
        dl.fill_rect(prect, HUD_CYAN);
        if prect.width > 12 {
            dl.fill_rect(Rect::new(prect.x, prect.y, 5, prect.height), HUD_MINT);
            dl.fill_rect(
                Rect::new(prect.right() - 5, prect.y, 5, prect.height),
                HUD_MINT,
            );
        }

        // Draw Ball
        let br = (((BALL_R as u64 * field.height as u64) / ARENA_H as u64) as u32).max(4);
        let bx = map_x(self.ball_x).saturating_sub(br);
        let by = map_y(self.ball_y).saturating_sub(br);
        dl.fill_rect(Rect::new(bx, by, br * 2, br * 2), HUD_TEXT);

        if self.game_over {
            draw_overlay_banner(
                dl,
                field,
                "GAME OVER — BATTY",
                "Press SPACE / R to Restart, Q to Quit",
                HUD_CORAL,
            );
        } else if paused {
            draw_overlay_banner(dl, field, "PAUSED", "Press P or SPACE to Resume", HUD_AMBER);
        } else if self.ball_stuck {
            let msg = "Move with A/D or Left/Right — Press SPACE to Launch!";
            let max_fc = (field.width.saturating_sub(12) / FONT_WIDTH) as usize;
            let clip_msg: String = msg.chars().take(max_fc).collect();
            let mx = field.x
                + field
                    .width
                    .saturating_sub((clip_msg.len() as u32) * FONT_WIDTH)
                    / 2;
            dl.draw_text(mx, prect.y.saturating_sub(24).max(field.y + 8), clip_msg, HUD_AMBER, None);
        }
    }
}
