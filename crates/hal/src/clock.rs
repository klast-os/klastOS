// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Monotonic hardware clock source abstraction.

/// Monotonic hardware counter used for uptime tracking, actor RTT measurement,
/// and cooperative timer wakeups.
///
/// Examples:
/// - BCM2835 System Timer (`1_000_000 Hz`, 64-bit free-running counter)
/// - Allwinner H3 ARM Generic Timer / OSC24M (`24_000_000 Hz`)
/// - RISC-V `time` CSR (`mtime`)
pub trait ClockSource {
    /// Nominal tick frequency of the underlying counter in Hertz (ticks per second).
    fn frequency_hz(&self) -> u64;

    /// Current monotonic 64-bit tick count since hardware reset.
    fn now_ticks(&self) -> u64;

    /// Converts an arbitrary tick delta into microseconds using overflow-safe 128-bit math.
    fn ticks_to_micros(&self, ticks: u64) -> u64 {
        let hz = self.frequency_hz();
        if hz == 0 {
            return 0;
        }
        if hz == 1_000_000 {
            return ticks;
        }
        ((ticks as u128 * 1_000_000u128) / hz as u128) as u64
    }

    /// Monotonic time since reset in microseconds.
    fn now_micros(&self) -> u64 {
        self.ticks_to_micros(self.now_ticks())
    }

    /// Monotonic time since reset in milliseconds.
    fn now_millis(&self) -> u64 {
        self.now_micros() / 1_000
    }

    /// Busy-waits for at least `micros` microseconds. Intended only for early hardware bring-up.
    fn spin_delay_micros(&self, micros: u64) {
        let hz = self.frequency_hz();
        if hz == 0 {
            return;
        }
        let delta_ticks = ((micros as u128 * hz as u128).div_ceil(1_000_000u128)) as u64;
        let start = self.now_ticks();
        while self.now_ticks().wrapping_sub(start) < delta_ticks {
            core::hint::spin_loop();
        }
    }
}
