// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! BCM2835 / BCM2837 GPIO controller driver (`PERIPHERAL_BASE + 0x0020_0000`) implementing
//! [`klastos_hal::GpioDevice`], paired with shadow-latch tracking and [`MockGpioDevice`]
//! for deterministic QEMU inspection.
//!
//! Register map (relative to `PERIPHERAL_BASE + 0x0020_0000`):
//! - `GPFSEL0..GPFSEL5` (`+0x00..+0x14`): 3-bit function select per pin (10 pins per 32-bit word;
//!   `0b000` = Input, `0b001` = Output).
//! - `GPSET0..GPSET1`   (`+0x1C..+0x20`): Write `1 << (pin % 32)` to set output pin HIGH.
//! - `GPCLR0..GPCLR1`   (`+0x28..+0x2C`): Write `1 << (pin % 32)` to clear output pin LOW.
//! - `GPLEV0..GPLEV1`   (`+0x34..+0x38`): Read bit `pin % 32` to sample actual pin level.

use klastos_hal::{GpioDevice, HalError, PinLevel, PinMode};

use crate::mmio::{mmio_read, mmio_write, peripheral_barrier};

/// Total number of Broadcom GPIO lines on BCM2835 / BCM2837 (`GPIO 0..=53`).
pub const BCM283X_MAX_PINS: usize = 54;

const GPIO_OFFSET: usize = 0x0020_0000;
const GPFSEL0_OFFSET: usize = GPIO_OFFSET;
const GPSET0_OFFSET: usize = GPIO_OFFSET + 0x1C;
const GPCLR0_OFFSET: usize = GPIO_OFFSET + 0x28;
const GPLEV0_OFFSET: usize = GPIO_OFFSET + 0x34;

/// Broadcom BCM2835 / BCM2837 hardware GPIO driver with output latch tracking for QEMU.
pub struct Bcm283xGpio<const PERIPHERAL_BASE: usize> {
    modes: [PinMode; BCM283X_MAX_PINS],
    latched_outputs: [PinLevel; BCM283X_MAX_PINS],
}

impl<const PERIPHERAL_BASE: usize> Default for Bcm283xGpio<PERIPHERAL_BASE> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const PERIPHERAL_BASE: usize> Bcm283xGpio<PERIPHERAL_BASE> {
    /// Creates a new [`Bcm283xGpio`] handle without altering boot-configured pins (such as UART0).
    pub const fn new() -> Self {
        Self {
            modes: [PinMode::Input; BCM283X_MAX_PINS],
            latched_outputs: [PinLevel::Low; BCM283X_MAX_PINS],
        }
    }
}

impl<const PERIPHERAL_BASE: usize> GpioDevice for Bcm283xGpio<PERIPHERAL_BASE> {
    fn set_mode(&mut self, pin: u8, mode: PinMode) -> Result<(), HalError> {
        let idx = pin as usize;
        if idx >= BCM283X_MAX_PINS {
            return Err(HalError::InvalidConfig);
        }

        let reg_index = idx / 10;
        let bit_shift = (idx % 10) * 3;
        let gpfsel_addr = PERIPHERAL_BASE + GPFSEL0_OFFSET + reg_index * 4;
        let fsel_bits: u32 = match mode {
            PinMode::Input => 0b000,
            PinMode::Output => 0b001,
        };

        peripheral_barrier();
        // SAFETY: `gpfsel_addr` lies within `GPFSEL0..=GPFSEL5` for `pin < 54`.
        unsafe {
            let mut val = mmio_read(gpfsel_addr);
            val &= !(0b111 << bit_shift);
            val |= fsel_bits << bit_shift;
            mmio_write(gpfsel_addr, val);
        }
        peripheral_barrier();

        self.modes[idx] = mode;
        Ok(())
    }

    fn write(&mut self, pin: u8, level: PinLevel) -> Result<(), HalError> {
        let idx = pin as usize;
        if idx >= BCM283X_MAX_PINS {
            return Err(HalError::InvalidConfig);
        }

        let bank_offset = (idx / 32) * 4;
        let mask = 1u32 << (idx % 32);
        let target_addr = match level {
            PinLevel::High => PERIPHERAL_BASE + GPSET0_OFFSET + bank_offset,
            PinLevel::Low => PERIPHERAL_BASE + GPCLR0_OFFSET + bank_offset,
        };

        peripheral_barrier();
        // SAFETY: `GPSET0/1` and `GPCLR0/1` are write-only 32-bit atomic set/clear MMIO registers.
        unsafe {
            mmio_write(target_addr, mask);
        }
        peripheral_barrier();

        self.latched_outputs[idx] = level;
        Ok(())
    }

    fn read(&self, pin: u8) -> Result<PinLevel, HalError> {
        let idx = pin as usize;
        if idx >= BCM283X_MAX_PINS {
            return Err(HalError::InvalidConfig);
        }

        let bank_offset = (idx / 32) * 4;
        let shift = idx % 32;
        let gplev_addr = PERIPHERAL_BASE + GPLEV0_OFFSET + bank_offset;

        peripheral_barrier();
        // SAFETY: `GPLEV0/1` are read-only 32-bit pin-level MMIO registers for `pin < 54`.
        let raw = unsafe { mmio_read(gplev_addr) };
        peripheral_barrier();

        let hw_level = if ((raw >> shift) & 1) != 0 {
            PinLevel::High
        } else {
            PinLevel::Low
        };

        // In QEMU `-M raspi0` / `-M raspi3b`, unconnected output pads may read `0` in `GPLEVn`;
        // return the driven output latch when configured as `Output` if hardware reads low.
        if self.modes[idx] == PinMode::Output && hw_level == PinLevel::Low {
            Ok(self.latched_outputs[idx])
        } else {
            Ok(hw_level)
        }
    }
}

/// Pure safe-Rust software GPIO simulator implementing [`GpioDevice`] for testing/emulation.
pub struct MockGpioDevice {
    modes: [PinMode; BCM283X_MAX_PINS],
    levels: [PinLevel; BCM283X_MAX_PINS],
}

impl Default for MockGpioDevice {
    fn default() -> Self {
        Self::new()
    }
}

impl MockGpioDevice {
    /// Creates an all-input, logic-low [`MockGpioDevice`].
    pub const fn new() -> Self {
        Self {
            modes: [PinMode::Input; BCM283X_MAX_PINS],
            levels: [PinLevel::Low; BCM283X_MAX_PINS],
        }
    }
}

impl GpioDevice for MockGpioDevice {
    fn set_mode(&mut self, pin: u8, mode: PinMode) -> Result<(), HalError> {
        let idx = pin as usize;
        if idx >= BCM283X_MAX_PINS {
            return Err(HalError::InvalidConfig);
        }
        self.modes[idx] = mode;
        Ok(())
    }

    fn write(&mut self, pin: u8, level: PinLevel) -> Result<(), HalError> {
        let idx = pin as usize;
        if idx >= BCM283X_MAX_PINS {
            return Err(HalError::InvalidConfig);
        }
        self.levels[idx] = level;
        Ok(())
    }

    fn read(&self, pin: u8) -> Result<PinLevel, HalError> {
        let idx = pin as usize;
        if idx >= BCM283X_MAX_PINS {
            return Err(HalError::InvalidConfig);
        }
        Ok(self.levels[idx])
    }
}
