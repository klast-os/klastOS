// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! # `klastos-bcm283x`
//!
//! Shared `#![no_std]` Broadcom BCM2835 / BCM2837 SoC peripheral drivers parameterized
//! by `const PERIPHERAL_BASE: usize`:
//! - `0x2000_0000` ([`BCM2835_PERIPHERAL_BASE`]): Raspberry Pi Zero / Zero W / 1
//! - `0x3F00_0000` ([`BCM2837_PERIPHERAL_BASE`]): Raspberry Pi Zero 2 W / 2B / 3B / 3B+
//!
//! Includes:
//! - [`uart::Pl011Uart`] & [`uart::MiniUart`] implementing [`klastos_hal::UartDevice`]
//! - [`timer::SystemTimer`] implementing [`klastos_hal::ClockSource`]
//! - [`mailbox::Mailbox`] for the VideoCore IV Property Tag interface
//! - [`framebuffer::Bcm283xFramebuffer`] implementing [`klastos_hal::FramebufferDevice`]
//!   with hardware page-flipped double-buffering (`SetVirtualOffset`).

#![no_std]
#![deny(missing_docs)]

pub mod emmc;
pub mod framebuffer;
pub mod gpio;
pub mod i2c;
pub mod mailbox;
pub mod mmio;
pub mod rng;
pub mod timer;
pub mod uart;

/// Peripheral MMIO base address on BCM2835 (Raspberry Pi Zero / Zero W / A+ / B+).
pub const BCM2835_PERIPHERAL_BASE: usize = 0x2000_0000;

/// Peripheral MMIO base address on BCM2836/BCM2837 (Raspberry Pi Zero 2 W / 2B / 3B / 3B+).
pub const BCM2837_PERIPHERAL_BASE: usize = 0x3F00_0000;

pub use emmc::Bcm283xEmmc;
pub use framebuffer::{Bcm283xFramebuffer, DEFAULT_FB_HEIGHT, DEFAULT_FB_WIDTH};
pub use gpio::{BCM283X_MAX_PINS, Bcm283xGpio, MockGpioDevice, servo_degrees_to_pulse_us};
pub use i2c::Bcm283xBsc1I2c;
pub use mailbox::{MBOX_CH_PROP, Mailbox, PropertyBuffer};
pub use rng::Bcm283xRng;
pub use timer::{BCM283X_SYSTIMER_HZ, SystemTimer};
pub use uart::{MiniUart, Pl011Uart};
