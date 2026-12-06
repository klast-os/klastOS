// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! BCM283x 64-bit 1 MHz System Timer driver implementing [`klastos_hal::ClockSource`].

use klastos_hal::ClockSource;

use crate::mmio::{mmio_read, peripheral_barrier};

const SYSTIMER_OFFSET: usize = 0x0000_3000;
const SYSTIMER_CLO_OFFSET: usize = SYSTIMER_OFFSET + 0x04;
const SYSTIMER_CHI_OFFSET: usize = SYSTIMER_OFFSET + 0x08;

/// Nominal frequency of the BCM283x free-running System Timer (1 MHz = 1 tick per microsecond).
pub const BCM283X_SYSTIMER_HZ: u64 = 1_000_000;

/// Driver for the BCM2835/BCM2837 64-bit System Timer (`PERIPHERAL_BASE + 0x3000`).
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemTimer<const PERIPHERAL_BASE: usize>;

impl<const PERIPHERAL_BASE: usize> SystemTimer<PERIPHERAL_BASE> {
    /// Creates a handle to the BCM283x System Timer at `PERIPHERAL_BASE + 0x3000`.
    pub const fn new() -> Self {
        Self
    }
}

impl<const PERIPHERAL_BASE: usize> ClockSource for SystemTimer<PERIPHERAL_BASE> {
    #[inline]
    fn frequency_hz(&self) -> u64 {
        BCM283X_SYSTIMER_HZ
    }

    fn now_ticks(&self) -> u64 {
        let chi_addr = PERIPHERAL_BASE + SYSTIMER_CHI_OFFSET;
        let clo_addr = PERIPHERAL_BASE + SYSTIMER_CLO_OFFSET;

        peripheral_barrier();
        // Read CHI/CLO/CHI to guard against 32-bit rollover between half-word reads.
        // SAFETY: `chi_addr` and `clo_addr` are valid read-only 32-bit BCM283x MMIO registers.
        let ticks = unsafe {
            let mut hi = mmio_read(chi_addr);
            let mut lo = mmio_read(clo_addr);
            let hi_check = mmio_read(chi_addr);
            if hi != hi_check {
                hi = hi_check;
                lo = mmio_read(clo_addr);
            }
            ((hi as u64) << 32) | (lo as u64)
        };
        peripheral_barrier();
        ticks
    }
}
