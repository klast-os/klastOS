// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Classic PC speaker driver (PIT channel 2 + port `0x61` gate) so KlastScript
//! `tone(...)` / arcade sound effects make real sound on a ThinkPad T61.

use klastos_arch_x86_64::port::{inb, outb};

const PIT_CH2_DATA: u16 = 0x42;
const PIT_MODE: u16 = 0x43;
const SPEAKER_GATE: u16 = 0x61;

/// PC motherboard speaker.
pub struct PcSpeaker;

impl PcSpeaker {
    /// Creates a new speaker handle (sound off).
    pub const fn new() -> Self {
        Self
    }

    /// Starts a square-wave tone at `freq_hz` (clamped to `50..=8000 Hz`).
    pub fn start_tone(&mut self, freq_hz: u16) -> u16 {
        let freq = freq_hz.clamp(50, 8000) as u32;
        let divisor = (1_193_182 / freq).max(1).min(65535) as u16;
        outb(PIT_MODE, 0xB6); // channel 2, lobyte/hibyte, mode 3 (square wave)
        outb(PIT_CH2_DATA, divisor as u8);
        outb(PIT_CH2_DATA, (divisor >> 8) as u8);
        let gate = inb(SPEAKER_GATE);
        outb(SPEAKER_GATE, gate | 0x03); // enable timer 2 output + speaker gate
        freq as u16
    }

    /// Silences the speaker.
    pub fn stop(&mut self) {
        let gate = inb(SPEAKER_GATE);
        outb(SPEAKER_GATE, gate & 0xFC);
    }
}

impl Default for PcSpeaker {
    fn default() -> Self {
        Self::new()
    }
}
