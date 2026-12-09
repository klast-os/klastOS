// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Hardware-independent General-Purpose Input/Output ([`GpioDevice`]) traits and types.

use core::fmt;

use crate::error::HalError;

/// Electrical direction configured for a digital GPIO pin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinMode {
    /// High-impedance digital input.
    Input,
    /// Push-pull digital output.
    Output,
}

impl fmt::Display for PinMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Input => f.write_str("INPUT"),
            Self::Output => f.write_str("OUTPUT"),
        }
    }
}

/// Digital logic level read from or driven onto a GPIO pin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinLevel {
    /// Logic `0` (`0V` / GND).
    Low,
    /// Logic `1` (`3.3V` VDD on Raspberry Pi).
    High,
}

impl PinLevel {
    /// Converts an integer (`0` -> [`Self::Low`], non-zero -> [`Self::High`]) into a [`PinLevel`].
    pub const fn from_int(val: i64) -> Self {
        if val == 0 { Self::Low } else { Self::High }
    }

    /// Returns `0` for [`Self::Low`] and `1` for [`Self::High`].
    pub const fn as_int(self) -> i64 {
        match self {
            Self::Low => 0,
            Self::High => 1,
        }
    }
}

impl fmt::Display for PinLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Low => f.write_str("LOW (0)"),
            Self::High => f.write_str("HIGH (1)"),
        }
    }
}

/// Diagnostic snapshot of a single user-accessible GPIO pin's mode, level, and toggle count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GpioPinSnapshot {
    /// Broadcom (BCM) GPIO number (`0..=53`).
    pub pin: u8,
    /// Current pin direction ([`PinMode::Input`] or [`PinMode::Output`]).
    pub mode: PinMode,
    /// Current sampled or driven logic level.
    pub level: PinLevel,
    /// Total mode/write state changes applied to this pin since boot.
    pub transitions: u64,
}

/// Hardware-independent digital GPIO controller abstraction.
pub trait GpioDevice {
    /// Configures `pin` as digital [`PinMode::Input`] or [`PinMode::Output`].
    fn set_mode(&mut self, pin: u8, mode: PinMode) -> Result<(), HalError>;

    /// Drives `pin` to [`PinLevel::Low`] or [`PinLevel::High`].
    fn write(&mut self, pin: u8, level: PinLevel) -> Result<(), HalError>;

    /// Samples the current [`PinLevel`] on `pin`.
    fn read(&self, pin: u8) -> Result<PinLevel, HalError>;
}
