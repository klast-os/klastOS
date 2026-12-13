// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Built-in Classic Arcade Games Suite (`snake`, `tetris`, `pong`, `batty`) running natively
//! inside `CompositorActor` (`KlastWM`) windows as isolated cooperative `#![no_std]` actors
//! with persistent FAT32 high scores (`/highscores.txt`) via `StorageActor`.

pub mod batty;
pub mod pong;
pub mod snake;
pub mod tetris;

use alloc::format;
use alloc::string::String;
use core::fmt::{self, Write as _};

use klastos_gfx::{FONT_HEIGHT, FONT_WIDTH, Rect};
use klastos_hal::{CryptoRng, HalError, RngCore, RngSource};
use klastos_kernel::{
    Actor, Context, DrawList, Message, StorageCmd, StorageEvent, SystemCmd, WindowId, WmAction,
};

use crate::compositor::COMPOSITOR_ACTOR_NAME;
use crate::storage::STORAGE_ACTOR_NAME;

use self::batty::BattyGame;
use self::pong::PongGame;
use self::snake::SnakeGame;
use self::tetris::TetrisGame;

/// Canonical FAT32 file path storing persistent arcade high scores on `sd.img`.
pub const HIGHSCORES_PATH: &str = "/highscores.txt";

/// Disambiguation timeout (`40 ms`) distinguishing a bare `Esc` keypress from an ANSI CSI sequence.
const ESC_DISAMBIG_US: u64 = 40_000;

// Shared KlastOS Midnight Arcade HUD Palette
pub(crate) const HUD_BG: u32 = 0x090F1A;
pub(crate) const HUD_PANEL: u32 = 0x101A2C;
pub(crate) const HUD_BORDER: u32 = 0x233554;
pub(crate) const HUD_BORDER_FOCUS: u32 = 0x38BDF8;
pub(crate) const HUD_CYAN: u32 = 0x38BDF8;
pub(crate) const HUD_MINT: u32 = 0x4ADE80;
pub(crate) const HUD_AMBER: u32 = 0xFBBF24;
pub(crate) const HUD_CORAL: u32 = 0xF87171;
pub(crate) const HUD_TEXT: u32 = 0xF1F5F9;
pub(crate) const HUD_MUTED: u32 = 0x94A3B8;

/// Built-in classic arcade game identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArcadeGameKind {
    /// Classic Nokia-style grid Snake with wall-wrap/solid toggle and green LCD palette mode.
    Snake,
    /// Standard 10×20 falling-blocks Tetris with 7-bag pieces, wall kicks, and hard drop.
    Tetris,
    /// 1-Player vs Smart AI or 2-Player local Paddle Tennis (first to 11).
    Pong,
    /// Breakout / Arkanoid multi-level brick-breaker with multi-hit armored bricks.
    Batty,
}

impl ArcadeGameKind {
    /// All four built-in arcade titles in catalog order.
    pub const ALL: [ArcadeGameKind; 4] = [
        ArcadeGameKind::Snake,
        ArcadeGameKind::Tetris,
        ArcadeGameKind::Pong,
        ArcadeGameKind::Batty,
    ];

    /// CLI command & FAT32 high-score key (`"snake"`, `"tetris"`, `"pong"`, `"batty"`).
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Snake => "snake",
            Self::Tetris => "tetris",
            Self::Pong => "pong",
            Self::Batty => "batty",
        }
    }

    /// Human-readable title displayed in the `KlastWM` window header.
    pub const fn window_title(self) -> &'static str {
        match self {
            Self::Snake => "KlastArcade — SNAKE (WASD/Arrows, Tab:Walls, C:LCD, P:Pause, Q:Quit)",
            Self::Tetris => "KlastArcade — TETRIS (Arrows/WASD, Space:Rot, Enter:Drop, P:Pause)",
            Self::Pong => "KlastArcade — PONG (W/S & Up/Down, M:1P/2P, Tab:AI, Space:Serve)",
            Self::Batty => "KlastArcade — BATTY (A/D or Left/Right, Space:Launch, P:Pause, Q:Quit)",
        }
    }

    /// One-line catalog description displayed by the `games` shell command.
    pub const fn tagline(self) -> &'static str {
        match self {
            Self::Snake => "Nokia-style grid Snake (wrap/solid walls, LCD green or Midnight palette)",
            Self::Tetris => "10x20 Falling Tetrominoes (7-bag, wall-kick rotation, ghost & hard drop)",
            Self::Pong => "Paddle Tennis — 1P vs Smart AI (3 difficulties) or 2P Local (first to 11)",
            Self::Batty => "Arkanoid Brick-Breaker (multi-hit bricks, 3 lives, 4 progressive stages)",
        }
    }
}

impl fmt::Display for ArcadeGameKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.slug())
    }
}

/// Persistent high-score table stored at `/highscores.txt` on FAT32.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HighScoreTable {
    /// Highest score recorded in `snake`.
    pub snake: u32,
    /// Highest score recorded in `tetris`.
    pub tetris: u32,
    /// Highest match/rally score recorded in `pong`.
    pub pong: u32,
    /// Highest score recorded in `batty`.
    pub batty: u32,
}

impl HighScoreTable {
    /// Parses `/highscores.txt` (`key=value` lines; ignores comments and blank lines).
    pub fn parse_bytes(bytes: &[u8]) -> Self {
        let mut table = Self::default();
        let Ok(text) = core::str::from_utf8(bytes) else {
            return table;
        };
        for raw_line in text.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=')
                && let Ok(score) = v.trim().parse::<u32>()
            {
                match k.trim().to_ascii_lowercase().as_str() {
                    "snake" => table.snake = table.snake.max(score),
                    "tetris" => table.tetris = table.tetris.max(score),
                    "pong" => table.pong = table.pong.max(score),
                    "batty" => table.batty = table.batty.max(score),
                    _ => {}
                }
            }
        }
        table
    }

    /// Serializes this [`HighScoreTable`] into clean ASCII text for `/highscores.txt`.
    pub fn to_file_string(&self) -> String {
        let mut out = String::with_capacity(160);
        let _ = writeln!(out, "# KlastOS Arcade Persistent High Scores");
        let _ = writeln!(out, "snake={}", self.snake);
        let _ = writeln!(out, "tetris={}", self.tetris);
        let _ = writeln!(out, "pong={}", self.pong);
        let _ = writeln!(out, "batty={}", self.batty);
        out
    }

    /// Returns the stored high score for `kind`.
    pub const fn get(&self, kind: ArcadeGameKind) -> u32 {
        match kind {
            ArcadeGameKind::Snake => self.snake,
            ArcadeGameKind::Tetris => self.tetris,
            ArcadeGameKind::Pong => self.pong,
            ArcadeGameKind::Batty => self.batty,
        }
    }

    /// Updates `kind` if `score` exceeds the previously recorded value, returning `true` if raised.
    pub fn update_max(&mut self, kind: ArcadeGameKind, score: u32) -> bool {
        let slot = match kind {
            ArcadeGameKind::Snake => &mut self.snake,
            ArcadeGameKind::Tetris => &mut self.tetris,
            ArcadeGameKind::Pong => &mut self.pong,
            ArcadeGameKind::Batty => &mut self.batty,
        };
        if score > *slot {
            *slot = score;
            true
        } else {
            false
        }
    }

    /// Merges two tables element-wise by keeping the maximum score per game.
    pub fn merge_from(&mut self, other: &Self) {
        self.snake = self.snake.max(other.snake);
        self.tetris = self.tetris.max(other.tetris);
        self.pong = self.pong.max(other.pong);
        self.batty = self.batty.max(other.batty);
    }
}

/// Fast `#![no_std]` SplitMix64 entropy generator implementing [`klastos_hal::RngSource`]
/// (`RngCore + CryptoRng`) and continuously mixed with monotonic hardware timer jitter.
#[derive(Debug, Clone)]
pub struct ArcadeRng {
    state: u64,
}

impl ArcadeRng {
    /// Creates a new [`ArcadeRng`] seeded with `seed`.
    pub const fn new(seed: u64) -> Self {
        let s = if seed == 0 {
            0x4B4C_4153_545F_4D4F
        } else {
            seed
        };
        Self { state: s }
    }

    /// Mixes fresh hardware timer/input entropy into the generator state.
    pub fn mix_entropy(&mut self, sample: u64) {
        self.state ^= sample.wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(17);
        let _ = self.next_u64();
    }

    /// Returns a uniformly distributed random integer in `0..upper` (`0` if `upper == 0`).
    pub fn gen_range(&mut self, upper: u32) -> u32 {
        if upper <= 1 {
            return 0;
        }
        self.next_u32() % upper
    }
}

impl RngCore for ArcadeRng {
    fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn fill_bytes(&mut self, dest: &mut [u8]) {
        let mut idx = 0;
        while idx < dest.len() {
            let bytes = self.next_u64().to_le_bytes();
            let take = (dest.len() - idx).min(8);
            dest[idx..idx + take].copy_from_slice(&bytes[..take]);
            idx += take;
        }
    }

    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), rand_core::Error> {
        self.fill_bytes(dest);
        Ok(())
    }
}

impl CryptoRng for ArcadeRng {}

impl RngSource for ArcadeRng {
    fn init(&mut self) -> Result<(), HalError> {
        Ok(())
    }

    fn is_hardware_backed(&self) -> bool {
        false
    }

    fn try_next_u32(&mut self) -> Option<u32> {
        Some(self.next_u32())
    }
}

/// Decoded logical arcade input key (preserving distinct `WASD` vs `Arrow` keys for 2-Player Pong).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ArcadeKey {
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    W,
    A,
    S,
    D,
    Space,
    Enter,
    Tab,
    Char(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EscSeqState {
    Normal,
    SawEsc,
    InCsi,
}

enum GameEngine {
    Snake(SnakeGame),
    Tetris(TetrisGame),
    Pong(PongGame),
    Batty(BattyGame),
}

impl GameEngine {
    fn new(kind: ArcadeGameKind, rng: &mut impl RngSource) -> Self {
        match kind {
            ArcadeGameKind::Snake => Self::Snake(SnakeGame::new(rng)),
            ArcadeGameKind::Tetris => Self::Tetris(TetrisGame::new(rng)),
            ArcadeGameKind::Pong => Self::Pong(PongGame::new(rng)),
            ArcadeGameKind::Batty => Self::Batty(BattyGame::new()),
        }
    }

    fn reset(&mut self, rng: &mut impl RngSource) {
        match self {
            Self::Snake(g) => g.reset(rng),
            Self::Tetris(g) => g.reset(rng),
            Self::Pong(g) => g.reset(rng),
            Self::Batty(g) => g.reset(),
        }
    }

    fn score(&self) -> u32 {
        match self {
            Self::Snake(g) => g.score(),
            Self::Tetris(g) => g.score(),
            Self::Pong(g) => g.score(),
            Self::Batty(g) => g.score(),
        }
    }

    fn is_finished(&self) -> bool {
        match self {
            Self::Snake(g) => g.is_game_over(),
            Self::Tetris(g) => g.is_game_over(),
            Self::Pong(g) => g.is_match_over(),
            Self::Batty(g) => g.is_game_over(),
        }
    }

    fn handle_key(&mut self, key: ArcadeKey, rng: &mut impl RngSource) -> bool {
        match self {
            Self::Snake(g) => g.handle_key(key, rng),
            Self::Tetris(g) => g.handle_key(key, rng),
            Self::Pong(g) => g.handle_key(key, rng),
            Self::Batty(g) => g.handle_key(key),
        }
    }

    fn step(&mut self, dt_us: u64, rng: &mut impl RngSource) -> bool {
        match self {
            Self::Snake(g) => g.step(dt_us, rng),
            Self::Tetris(g) => g.step(dt_us, rng),
            Self::Pong(g) => g.step(dt_us, rng),
            Self::Batty(g) => g.step(dt_us),
        }
    }

    fn render(&self, dl: &mut DrawList, area: Rect, high_score: u32, paused: bool) {
        match self {
            Self::Snake(g) => g.render(dl, area, high_score, paused),
            Self::Tetris(g) => g.render(dl, area, high_score, paused),
            Self::Pong(g) => g.render(dl, area, high_score, paused),
            Self::Batty(g) => g.render(dl, area, high_score, paused),
        }
    }
}

/// Isolated cooperative actor hosting one of the four KlastOS classic arcade games.
pub struct ArcadeActor {
    kind: ArcadeGameKind,
    rng: ArcadeRng,
    engine: Option<GameEngine>,
    paused: bool,
    high_scores: HighScoreTable,
    persisted_best: u32,
    scores_loaded: bool,
    save_pending: bool,
    window_id: Option<WindowId>,
    win_w: u32,
    win_h: u32,
    focused: bool,
    last_tick_us: Option<u64>,
    esc_state: EscSeqState,
    pending_esc_us: Option<u64>,
    gui_dirty: bool,
}

impl ArcadeActor {
    /// Constructs a new [`ArcadeActor`] for `kind` seeded with `initial_seed`.
    pub fn new(kind: ArcadeGameKind, initial_seed: u64) -> Self {
        let mut rng = ArcadeRng::new(initial_seed);
        let _ = rng.init();
        Self {
            kind,
            rng,
            engine: None,
            paused: false,
            high_scores: HighScoreTable::default(),
            persisted_best: 0,
            scores_loaded: false,
            save_pending: false,
            window_id: None,
            win_w: 0,
            win_h: 0,
            focused: false,
            last_tick_us: None,
            esc_state: EscSeqState::Normal,
            pending_esc_us: None,
            gui_dirty: true,
        }
    }

    fn ensure_engine(&mut self, ctx: &Context<'_>) {
        if self.engine.is_none() {
            self.rng
                .mix_entropy(ctx.now_ticks() ^ ((ctx.self_id().0 as u64) << 32));
            self.engine = Some(GameEngine::new(self.kind, &mut self.rng));
        }
    }

    fn current_high_score(&self) -> u32 {
        let live = self.engine.as_ref().map_or(0, GameEngine::score);
        self.high_scores.get(self.kind).max(live)
    }

    fn maybe_persist_high_score(&mut self, force: bool, ctx: &mut Context<'_>) {
        let Some(eng) = &self.engine else {
            return;
        };
        let score = eng.score();
        if score > self.high_scores.get(self.kind) {
            self.high_scores.update_max(self.kind, score);
            self.save_pending = true;
        }
        if !self.save_pending || (!force && !eng.is_finished()) {
            return;
        }
        if !self.scores_loaded && !force {
            return;
        }
        if let Some(storage_id) = ctx.lookup_actor(STORAGE_ACTOR_NAME) {
            let payload = self.high_scores.to_file_string().into_bytes();
            if ctx
                .send(
                    storage_id,
                    Message::StorageRequest {
                        reply_to: ctx.self_id(),
                        cmd: StorageCmd::WriteFile {
                            path: String::from(HIGHSCORES_PATH),
                            data: payload,
                            append: false,
                        },
                    },
                )
                .is_ok()
            {
                self.persisted_best = self.high_scores.get(self.kind);
                self.save_pending = false;
            }
        }
    }

    fn close_and_exit(&mut self, ctx: &mut Context<'_>) {
        self.maybe_persist_high_score(true, ctx);
        if let Some(win_id) = self.window_id.take()
            && let Some(comp_id) = ctx.lookup_actor(COMPOSITOR_ACTOR_NAME)
        {
            let _ = ctx.send(
                comp_id,
                Message::WmCommand {
                    reply_to: None,
                    action: WmAction::CloseWindow(win_id),
                },
            );
        }
        ctx.exit_self();
    }

    fn dispatch_key(&mut self, key: ArcadeKey, ctx: &mut Context<'_>) {
        self.ensure_engine(ctx);
        match key {
            ArcadeKey::Char(b'q' | b'Q') => {
                self.close_and_exit(ctx);
                return;
            }
            ArcadeKey::Char(b'p' | b'P') => {
                self.paused = !self.paused;
                self.gui_dirty = true;
                return;
            }
            ArcadeKey::Char(b'r' | b'R') => {
                self.maybe_persist_high_score(true, ctx);
                if let Some(eng) = &mut self.engine {
                    eng.reset(&mut self.rng);
                }
                self.paused = false;
                self.gui_dirty = true;
                return;
            }
            _ => {}
        }

        if self.paused {
            if key == ArcadeKey::Space {
                self.paused = false;
                self.gui_dirty = true;
            }
            return;
        }

        if let Some(eng) = &mut self.engine {
            if eng.is_finished() && matches!(key, ArcadeKey::Space | ArcadeKey::Enter) {
                self.maybe_persist_high_score(true, ctx);
                if let Some(eng2) = &mut self.engine {
                    eng2.reset(&mut self.rng);
                }
                self.gui_dirty = true;
                return;
            }
            if eng.handle_key(key, &mut self.rng) {
                self.gui_dirty = true;
            }
        }
        self.maybe_persist_high_score(false, ctx);
    }

    fn feed_rx_byte(&mut self, byte: u8, ctx: &mut Context<'_>) {
        self.rng
            .mix_entropy(ctx.now_ticks() ^ ((byte as u64) << 24));

        match self.esc_state {
            EscSeqState::Normal => match byte {
                0x1B => {
                    self.esc_state = EscSeqState::SawEsc;
                    self.pending_esc_us = Some(ctx.now_micros());
                }
                b'\r' | b'\n' => self.dispatch_key(ArcadeKey::Enter, ctx),
                b' ' => self.dispatch_key(ArcadeKey::Space, ctx),
                b'\t' => self.dispatch_key(ArcadeKey::Tab, ctx),
                b'w' | b'W' => self.dispatch_key(ArcadeKey::W, ctx),
                b'a' | b'A' => self.dispatch_key(ArcadeKey::A, ctx),
                b's' | b'S' => self.dispatch_key(ArcadeKey::S, ctx),
                b'd' | b'D' => self.dispatch_key(ArcadeKey::D, ctx),
                0x03 => self.close_and_exit(ctx), // Ctrl+C closes cleanly
                ch => self.dispatch_key(ArcadeKey::Char(ch), ctx),
            },
            EscSeqState::SawEsc => {
                self.pending_esc_us = None;
                if byte == b'[' || byte == b'O' {
                    self.esc_state = EscSeqState::InCsi;
                } else {
                    self.esc_state = EscSeqState::Normal;
                }
            }
            EscSeqState::InCsi => {
                if byte.is_ascii_digit() || byte == b';' {
                    return;
                }
                self.esc_state = EscSeqState::Normal;
                match byte {
                    b'A' => self.dispatch_key(ArcadeKey::ArrowUp, ctx),
                    b'B' => self.dispatch_key(ArcadeKey::ArrowDown, ctx),
                    b'C' => self.dispatch_key(ArcadeKey::ArrowRight, ctx),
                    b'D' => self.dispatch_key(ArcadeKey::ArrowLeft, ctx),
                    _ => {}
                }
            }
        }
    }

    fn submit_frame(&mut self, ctx: &mut Context<'_>) {
        let (Some(win_id), Some(comp_id)) =
            (self.window_id, ctx.lookup_actor(COMPOSITOR_ACTOR_NAME))
        else {
            return;
        };
        if self.win_w < 120 || self.win_h < 96 {
            return;
        }
        self.ensure_engine(ctx);

        let mut dl = DrawList::with_capacity(320);
        dl.clear(HUD_BG);

        // Top HUD Header Bar (26 px)
        let hdr_h = 26u32;
        let hdr = Rect::new(4, 4, self.win_w.saturating_sub(8), hdr_h);
        dl.fill_rect(hdr, HUD_PANEL);
        dl.draw_border(
            hdr,
            if self.focused {
                HUD_BORDER_FOCUS
            } else {
                HUD_BORDER
            },
        );

        let score = self.engine.as_ref().map_or(0, GameEngine::score);
        let best = self.current_high_score();
        let max_cols = (hdr.width.saturating_sub(12) / FONT_WIDTH) as usize;
        let badge = if self.paused {
            "[PAUSED]"
        } else if !self.focused {
            "[UNFOCUSED]"
        } else {
            "[LIVE]"
        };
        let hdr_line = format!(
            "{} {}  │  SCORE: {:05}  │  HIGH SCORE: {:05}",
            self.kind.slug().to_ascii_uppercase(),
            badge,
            score,
            best
        );
        let clipped: String = hdr_line.chars().take(max_cols).collect();
        dl.draw_text(
            hdr.x + 6,
            hdr.y + 5,
            clipped,
            if self.paused { HUD_AMBER } else { HUD_CYAN },
            None,
        );

        // Bottom Controls Strip (20 px)
        let ftr_h = 20u32;
        let ftr_y = self.win_h.saturating_sub(ftr_h + 4);
        let ftr = Rect::new(4, ftr_y, self.win_w.saturating_sub(8), ftr_h);
        dl.fill_rect(ftr, HUD_PANEL);
        dl.draw_border(ftr, HUD_BORDER);
        let hint = "Arrows/WASD:Move  Space:Act  P:Pause  R:Restart  Q/Esc:Quit";
        let hint_clip: String = hint.chars().take(max_cols).collect();
        dl.draw_text(ftr.x + 6, ftr.y + 2, hint_clip, HUD_MUTED, None);

        // Playfield Canvas Region
        let top_y = hdr.bottom() + 4;
        let avail_h = ftr.y.saturating_sub(top_y + 4).max(48);
        let area = Rect::new(4, top_y, self.win_w.saturating_sub(8), avail_h);

        if let Some(eng) = &self.engine {
            eng.render(&mut dl, area, best, self.paused);
        }

        let _ = ctx.send(
            comp_id,
            Message::SubmitDrawList {
                window_id: win_id,
                draw_list: dl,
            },
        );
        self.gui_dirty = false;
    }
}

/// Draws a centered modal banner overlay (`PAUSED`, `GAME OVER`, `VICTORY`) inside `area`.
pub(crate) fn draw_overlay_banner(
    dl: &mut DrawList,
    area: Rect,
    title: &str,
    subtitle: &str,
    accent: u32,
) {
    let box_w = ((title.len().max(subtitle.len()) as u32) * FONT_WIDTH + 28)
        .max(200)
        .min(area.width.saturating_sub(12));
    let box_h = FONT_HEIGHT * 2 + 24;
    let bx = area.x + area.width.saturating_sub(box_w) / 2;
    let by = area.y + area.height.saturating_sub(box_h) / 2;
    let rect = Rect::new(bx, by, box_w, box_h);
    dl.fill_rect(rect, 0x070C16);
    dl.draw_border(rect, accent);
    let max_c = (box_w.saturating_sub(16) / FONT_WIDTH) as usize;
    let t_clip: String = title.chars().take(max_c).collect();
    let s_clip: String = subtitle.chars().take(max_c).collect();
    let tx = bx + box_w.saturating_sub((t_clip.len() as u32) * FONT_WIDTH) / 2;
    let sx = bx + box_w.saturating_sub((s_clip.len() as u32) * FONT_WIDTH) / 2;
    dl.draw_text(tx, by + 7, t_clip, accent, None);
    dl.draw_text(sx, by + 11 + FONT_HEIGHT, s_clip, HUD_TEXT, None);
}

impl Actor for ArcadeActor {
    fn name(&self) -> &'static str {
        self.kind.slug()
    }

    fn handle(&mut self, msg: Message, ctx: &mut Context<'_>) {
        match msg {
            Message::Bootstrap => {
                self.ensure_engine(ctx);
                if let Some(comp_id) = ctx.lookup_actor(COMPOSITOR_ACTOR_NAME) {
                    let _ = ctx.send(
                        comp_id,
                        Message::CreateWindow {
                            owner: ctx.self_id(),
                            title: String::from(self.kind.window_title()),
                            accepts_input: true,
                        },
                    );
                }
                if let Some(storage_id) = ctx.lookup_actor(STORAGE_ACTOR_NAME) {
                    let _ = ctx.send(
                        storage_id,
                        Message::StorageRequest {
                            reply_to: ctx.self_id(),
                            cmd: StorageCmd::ReadFile {
                                path: String::from(HIGHSCORES_PATH),
                            },
                        },
                    );
                }
            }

            Message::WindowCreated {
                window_id,
                content_width,
                content_height,
                focused,
            } => {
                self.window_id = Some(window_id);
                self.win_w = content_width;
                self.win_h = content_height;
                self.focused = focused;
                self.gui_dirty = true;
                self.submit_frame(ctx);
            }

            Message::WindowResized {
                window_id,
                content_width,
                content_height,
                focused,
            } => {
                if self.window_id == Some(window_id) {
                    self.win_w = content_width;
                    self.win_h = content_height;
                    self.focused = focused;
                    self.gui_dirty = true;
                    self.submit_frame(ctx);
                }
            }

            Message::WindowClosed { window_id } => {
                if self.window_id == Some(window_id) {
                    self.window_id = None;
                    self.maybe_persist_high_score(true, ctx);
                    ctx.exit_self();
                }
            }

            Message::SerialRx(byte) => {
                if self.focused {
                    self.feed_rx_byte(byte, ctx);
                    if self.gui_dirty {
                        self.submit_frame(ctx);
                    }
                }
            }

            Message::Tick { .. } => {
                let now_us = ctx.now_micros();

                // Disambiguate standalone `Esc` keypress from ANSI CSI arrow sequence.
                if self.esc_state == EscSeqState::SawEsc
                    && let Some(t_esc) = self.pending_esc_us
                    && now_us.saturating_sub(t_esc) >= ESC_DISAMBIG_US
                {
                    self.esc_state = EscSeqState::Normal;
                    self.pending_esc_us = None;
                    self.close_and_exit(ctx);
                    return;
                }

                let dt_us = match self.last_tick_us {
                    Some(prev) => now_us.saturating_sub(prev).min(100_000),
                    None => 25_000,
                };
                self.last_tick_us = Some(now_us);

                if !self.paused
                    && let Some(eng) = &mut self.engine
                    && !eng.is_finished()
                    && eng.step(dt_us, &mut self.rng)
                {
                    self.gui_dirty = true;
                    self.maybe_persist_high_score(false, ctx);
                }

                if self.gui_dirty {
                    self.submit_frame(ctx);
                }
            }

            Message::StorageResponse(ev) => match ev {
                StorageEvent::FileData { data, .. } => {
                    let disk = HighScoreTable::parse_bytes(&data);
                    self.high_scores.merge_from(&disk);
                    self.persisted_best = self.high_scores.get(self.kind);
                    self.scores_loaded = true;
                    self.gui_dirty = true;
                    if self.save_pending {
                        self.maybe_persist_high_score(true, ctx);
                    }
                    self.submit_frame(ctx);
                }
                StorageEvent::Error { .. } => {
                    // `/highscores.txt` does not exist yet on SD card; first save will create it.
                    self.scores_loaded = true;
                    if self.save_pending {
                        self.maybe_persist_high_score(true, ctx);
                    }
                }
                StorageEvent::Ok { .. } => {}
                _ => {}
            },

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

            Message::SystemControl(SystemCmd::PrepareShutdown) => {
                self.maybe_persist_high_score(true, ctx);
                if let Some(win_id) = self.window_id.take()
                    && let Some(comp_id) = ctx.lookup_actor(COMPOSITOR_ACTOR_NAME)
                {
                    let _ = ctx.send(
                        comp_id,
                        Message::WmCommand {
                            reply_to: None,
                            action: WmAction::CloseWindow(win_id),
                        },
                    );
                }
                ctx.exit_self();
            }

            Message::TerminateActor { reply_to, reason } => {
                self.maybe_persist_high_score(true, ctx);
                if let Some(win_id) = self.window_id.take()
                    && let Some(comp_id) = ctx.lookup_actor(COMPOSITOR_ACTOR_NAME)
                {
                    let _ = ctx.send(
                        comp_id,
                        Message::WmCommand {
                            reply_to: None,
                            action: WmAction::CloseWindow(win_id),
                        },
                    );
                }
                if let Some(req) = reply_to {
                    let _ = ctx.send(
                        req,
                        Message::ScriptExited {
                            from: ctx.self_id(),
                            summary: Some(format!(
                                "[killed {} ({}) — {reason}]\n",
                                ctx.self_id(),
                                self.kind
                            )),
                        },
                    );
                }
                ctx.exit_self();
            }

            _ => {}
        }
    }
}
