// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! `pong`: Classic Paddle Tennis supporting **1-Player vs. Smart AI** (3 difficulties)
//! and **2-Player Local Mode** on the same keyboard (`W/S` Left Paddle, `Up/Down` Right Paddle),
//! hit-offset angle deflection, live scoreboard, and first-to-11 match rules.

use alloc::format;
use alloc::string::String;

use klastos_gfx::{FONT_HEIGHT, FONT_WIDTH, Rect};
use klastos_hal::RngSource;
use klastos_kernel::DrawList;

use super::{
    ArcadeKey, HUD_AMBER, HUD_BORDER, HUD_CORAL, HUD_CYAN, HUD_MINT, HUD_PANEL, HUD_TEXT,
    draw_overlay_banner,
};

const COURT_W: i32 = 1_000;
const COURT_H: i32 = 600;
const PADDLE_X_MARGIN: i32 = 34;
const PADDLE_W: i32 = 16;
const PADDLE_H: i32 = 104;
const BALL_R: i32 = 10;
const WIN_POINTS: u32 = 11;

/// Selectable Smart AI difficulty tier for 1-Player Pong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AiDifficulty {
    /// Relaxed AI speed and wider deadzone.
    Easy,
    /// Balanced competitive AI.
    Medium,
    /// Fast tournament AI predicting incoming ball height.
    Hard,
}

impl AiDifficulty {
    const fn next(self) -> Self {
        match self {
            Self::Easy => Self::Medium,
            Self::Medium => Self::Hard,
            Self::Hard => Self::Easy,
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Easy => "EASY",
            Self::Medium => "MEDIUM",
            Self::Hard => "HARD",
        }
    }

    const fn speed_per_sec(self) -> i32 {
        match self {
            Self::Easy => 270,
            Self::Medium => 395,
            Self::Hard => 530,
        }
    }

    const fn deadzone(self) -> i32 {
        match self {
            Self::Easy => 28,
            Self::Medium => 14,
            Self::Hard => 5,
        }
    }
}

/// Classic 1P / 2P Paddle Tennis (`pong`) game state.
pub struct PongGame {
    two_player: bool,
    difficulty: AiDifficulty,
    left_y: i32,
    right_y: i32,
    left_vel: i32,
    right_vel: i32,
    ball_x: i32,
    ball_y: i32,
    ball_vx: i32,
    ball_vy: i32,
    serving: bool,
    serve_right: bool,
    left_pts: u32,
    right_pts: u32,
    rally_score: u32,
    match_over: bool,
}

impl PongGame {
    /// Creates a new [`PongGame`] in 1-Player vs Medium AI mode.
    pub fn new(rng: &mut impl RngSource) -> Self {
        let mut g = Self {
            two_player: false,
            difficulty: AiDifficulty::Medium,
            left_y: COURT_H / 2,
            right_y: COURT_H / 2,
            left_vel: 0,
            right_vel: 0,
            ball_x: COURT_W / 2,
            ball_y: COURT_H / 2,
            ball_vx: 420,
            ball_vy: 140,
            serving: false,
            serve_right: true,
            left_pts: 0,
            right_pts: 0,
            rally_score: 0,
            match_over: false,
        };
        g.reset(rng);
        g
    }

    /// Resets match scores to `0 - 0` while preserving 1P/2P mode and AI difficulty.
    pub fn reset(&mut self, rng: &mut impl RngSource) {
        self.left_y = COURT_H / 2;
        self.right_y = COURT_H / 2;
        self.left_vel = 0;
        self.right_vel = 0;
        self.left_pts = 0;
        self.right_pts = 0;
        self.rally_score = 0;
        self.match_over = false;
        self.serve_right = (rng.next_u32() & 1) == 0;
        self.prepare_serve(rng, false);
    }

    fn prepare_serve(&mut self, rng: &mut impl RngSource, wait_for_space: bool) {
        self.ball_x = COURT_W / 2;
        self.ball_y = COURT_H / 2;
        let dir = if self.serve_right { 1 } else { -1 };
        let vy_raw = ((rng.next_u32() % 240) as i32) - 120;
        let vy = if vy_raw.abs() < 35 { 65 } else { vy_raw };
        self.ball_vx = dir * 430;
        self.ball_vy = vy;
        self.serving = wait_for_space;
    }

    /// Persistent arcade score (points scored + rally returns + match victory bonus).
    pub const fn score(&self) -> u32 {
        self.rally_score
    }

    /// `true` once either side reaches [`WIN_POINTS`] (`11`).
    pub const fn is_match_over(&self) -> bool {
        self.match_over
    }

    fn clamp_paddle(y: i32) -> i32 {
        let half = PADDLE_H / 2;
        y.clamp(half + 6, COURT_H - half - 6)
    }

    fn nudge_left(&mut self, dir: i32) {
        self.left_y = Self::clamp_paddle(self.left_y + dir * 34);
        self.left_vel = dir * 360;
    }

    fn nudge_right(&mut self, dir: i32) {
        self.right_y = Self::clamp_paddle(self.right_y + dir * 34);
        self.right_vel = dir * 360;
    }

    pub(crate) fn handle_key(&mut self, key: ArcadeKey, rng: &mut impl RngSource) -> bool {
        match key {
            ArcadeKey::Char(b'm' | b'M') => {
                self.two_player = !self.two_player;
                self.reset(rng);
                true
            }
            ArcadeKey::Tab => {
                self.difficulty = self.difficulty.next();
                true
            }
            ArcadeKey::Char(b'1') => {
                self.difficulty = AiDifficulty::Easy;
                true
            }
            ArcadeKey::Char(b'2') => {
                self.difficulty = AiDifficulty::Medium;
                true
            }
            ArcadeKey::Char(b'3') => {
                self.difficulty = AiDifficulty::Hard;
                true
            }
            ArcadeKey::Space => {
                if self.serving {
                    self.serving = false;
                    return true;
                }
                false
            }
            ArcadeKey::W => {
                self.nudge_left(-1);
                true
            }
            ArcadeKey::S => {
                self.nudge_left(1);
                true
            }
            ArcadeKey::ArrowUp | ArcadeKey::Char(b'i' | b'I') => {
                if self.two_player {
                    self.nudge_right(-1);
                } else {
                    self.nudge_left(-1);
                }
                true
            }
            ArcadeKey::ArrowDown | ArcadeKey::Char(b'k' | b'K') => {
                if self.two_player {
                    self.nudge_right(1);
                } else {
                    self.nudge_left(1);
                }
                true
            }
            _ => false,
        }
    }

    pub(crate) fn step(&mut self, dt_us: u64, rng: &mut impl RngSource) -> bool {
        if self.match_over {
            return false;
        }
        let dt_ms = (dt_us / 1_000).max(1) as i32;

        // Smooth velocity coasting with quick exponential damping so keyboard taps glide cleanly
        if self.left_vel != 0 {
            self.left_y = Self::clamp_paddle(self.left_y + (self.left_vel * dt_ms) / 1_000);
            self.left_vel = (self.left_vel * 72) / 100;
            if self.left_vel.abs() < 12 {
                self.left_vel = 0;
            }
        }
        if self.two_player {
            if self.right_vel != 0 {
                self.right_y = Self::clamp_paddle(self.right_y + (self.right_vel * dt_ms) / 1_000);
                self.right_vel = (self.right_vel * 72) / 100;
                if self.right_vel.abs() < 12 {
                    self.right_vel = 0;
                }
            }
        } else {
            // Smart AI tracks incoming ball (or returns gently toward center after returning)
            let target_y = if self.ball_vx > 0 {
                self.ball_y
            } else {
                COURT_H / 2
            };
            let diff = target_y - self.right_y;
            let step_px = ((self.difficulty.speed_per_sec() * dt_ms) / 1_000).max(2);
            if diff.abs() > self.difficulty.deadzone() {
                let delta = diff.clamp(-step_px, step_px);
                self.right_y = Self::clamp_paddle(self.right_y + delta);
            }
        }

        if self.serving {
            return true;
        }

        self.ball_x += (self.ball_vx * dt_ms) / 1_000;
        self.ball_y += (self.ball_vy * dt_ms) / 1_000;

        // Top & bottom wall bounce
        if self.ball_y - BALL_R <= 4 {
            self.ball_y = 4 + BALL_R;
            self.ball_vy = self.ball_vy.abs();
        } else if self.ball_y + BALL_R >= COURT_H - 4 {
            self.ball_y = COURT_H - 4 - BALL_R;
            self.ball_vy = -self.ball_vy.abs();
        }

        // Left Paddle collision
        let lx = PADDLE_X_MARGIN + PADDLE_W;
        if self.ball_vx < 0
            && self.ball_x - BALL_R <= lx
            && self.ball_x + BALL_R >= PADDLE_X_MARGIN
            && (self.ball_y - self.left_y).abs() <= (PADDLE_H / 2 + BALL_R)
        {
            self.ball_x = lx + BALL_R;
            let offset = ((self.ball_y - self.left_y) * 100) / (PADDLE_H / 2).max(1);
            let speed = (self.ball_vx.abs() + 22).min(780);
            self.ball_vx = speed;
            self.ball_vy = (offset * 420) / 100;
            self.rally_score = self.rally_score.saturating_add(15);
        }

        // Right Paddle collision
        let rx = COURT_W - PADDLE_X_MARGIN - PADDLE_W;
        if self.ball_vx > 0
            && self.ball_x + BALL_R >= rx
            && self.ball_x - BALL_R <= COURT_W - PADDLE_X_MARGIN
            && (self.ball_y - self.right_y).abs() <= (PADDLE_H / 2 + BALL_R)
        {
            self.ball_x = rx - BALL_R;
            let offset = ((self.ball_y - self.right_y) * 100) / (PADDLE_H / 2).max(1);
            let speed = (self.ball_vx.abs() + 22).min(780);
            self.ball_vx = -speed;
            self.ball_vy = (offset * 420) / 100;
            if self.two_player {
                self.rally_score = self.rally_score.saturating_add(15);
            }
        }

        // Scoring check (First to 11!)
        if self.ball_x < 0 {
            self.right_pts += 1;
            self.serve_right = false;
            if self.two_player {
                self.rally_score = self.rally_score.saturating_add(100);
            }
            if self.right_pts >= WIN_POINTS {
                self.match_over = true;
            } else {
                self.prepare_serve(rng, true);
            }
        } else if self.ball_x > COURT_W {
            self.left_pts += 1;
            self.serve_right = true;
            self.rally_score = self.rally_score.saturating_add(100);
            if self.left_pts >= WIN_POINTS {
                let margin = self.left_pts.saturating_sub(self.right_pts);
                self.rally_score = self.rally_score.saturating_add(300 + margin * 50);
                self.match_over = true;
            } else {
                self.prepare_serve(rng, true);
            }
        }

        true
    }

    pub(crate) fn render(&self, dl: &mut DrawList, area: Rect, _high_score: u32, paused: bool) {
        let info_h = 20u32;
        let info_rect = Rect::new(area.x, area.y, area.width, info_h);
        dl.fill_rect(info_rect, HUD_PANEL);
        dl.draw_border(info_rect, HUD_BORDER);

        let mode_txt = if self.two_player {
            format!("MODE: 2P LOCAL (W/S vs Up/Down) [M]")
        } else {
            format!("MODE: 1P vs AI ({}) [M:2P, Tab/1-3:AI]", self.difficulty.label())
        };
        let status = format!(
            "{}  │  FIRST TO {}  │  {} : {}",
            mode_txt, WIN_POINTS, self.left_pts, self.right_pts
        );
        let max_c = (area.width.saturating_sub(12) / FONT_WIDTH) as usize;
        let clipped: String = status.chars().take(max_c).collect();
        dl.draw_text(area.x + 6, area.y + 2, clipped, HUD_TEXT, None);

        let cy = area.y + info_h + 4;
        let ch = area.height.saturating_sub(info_h + 4).max(60);
        let court = Rect::new(area.x + 2, cy, area.width.saturating_sub(4), ch);
        dl.fill_rect(court, 0x070E1A);
        dl.draw_border(court, HUD_CYAN);

        // Dashed center net
        let mid_x = court.x + court.width / 2;
        let mut ny = court.y + 8;
        while ny + 10 < court.bottom() {
            dl.fill_rect(Rect::new(mid_x.saturating_sub(1), ny, 2, 10), 0x263B5E);
            ny += 18;
        }

        // Big Court Scoreboard
        let l_lbl = if self.two_player { "P1" } else { "YOU" };
        let r_lbl = if self.two_player { "P2" } else { "AI" };
        let l_str = format!("{l_lbl}: {:02}", self.left_pts);
        let r_str = format!("{r_lbl}: {:02}", self.right_pts);
        let lx_txt = mid_x.saturating_sub((l_str.len() as u32) * FONT_WIDTH + 24);
        dl.draw_text(lx_txt.max(court.x + 8), court.y + 10, l_str, HUD_MINT, None);
        dl.draw_text(mid_x + 24, court.y + 10, r_str, HUD_AMBER, None);

        let map_x = |vx: i32| -> u32 {
            court.x + ((vx.clamp(0, COURT_W) as u64 * court.width as u64) / COURT_W as u64) as u32
        };
        let map_y = |vy: i32| -> u32 {
            court.y + ((vy.clamp(0, COURT_H) as u64 * court.height as u64) / COURT_H as u64) as u32
        };
        let pw = ((PADDLE_W as u64 * court.width as u64) / COURT_W as u64)
            .max(6) as u32;
        let ph = ((PADDLE_H as u64 * court.height as u64) / COURT_H as u64)
            .max(22) as u32;

        // Left & Right Paddles
        let lp_x = map_x(PADDLE_X_MARGIN);
        let lp_y = map_y(self.left_y).saturating_sub(ph / 2);
        dl.fill_rect(Rect::new(lp_x, lp_y, pw, ph), HUD_MINT);

        let rp_x = map_x(COURT_W - PADDLE_X_MARGIN - PADDLE_W);
        let rp_y = map_y(self.right_y).saturating_sub(ph / 2);
        dl.fill_rect(Rect::new(rp_x, rp_y, pw, ph), HUD_AMBER);

        // Ball
        let br = (((BALL_R as u64 * court.height as u64) / COURT_H as u64) as u32).max(4);
        let bx = map_x(self.ball_x).saturating_sub(br);
        let by = map_y(self.ball_y).saturating_sub(br);
        dl.fill_rect(Rect::new(bx, by, br * 2, br * 2), HUD_TEXT);

        if self.match_over {
            let winner = if self.left_pts >= WIN_POINTS {
                if self.two_player {
                    "PLAYER 1 WINS THE MATCH! (11 PTS)"
                } else {
                    "VICTORY! YOU DEFEATED KLAST-AI!"
                }
            } else if self.two_player {
                "PLAYER 2 WINS THE MATCH! (11 PTS)"
            } else {
                "KLAST-AI WINS! REMATCH?"
            };
            let col = if self.left_pts >= WIN_POINTS {
                HUD_MINT
            } else {
                HUD_CORAL
            };
            draw_overlay_banner(
                dl,
                court,
                winner,
                "Press SPACE / R for New Match, M for 1P/2P, Q to Quit",
                col,
            );
        } else if paused {
            draw_overlay_banner(dl, court, "PAUSED", "Press P or SPACE to Resume", HUD_AMBER);
        } else if self.serving {
            let srv_y = court.bottom().saturating_sub(FONT_HEIGHT + 10);
            let msg = "Press SPACE to Serve!";
            let sx = court.x + court.width.saturating_sub((msg.len() as u32) * FONT_WIDTH) / 2;
            dl.draw_text(sx, srv_y, msg, HUD_CYAN, None);
        }
    }
}
