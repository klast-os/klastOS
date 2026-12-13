// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! # `klastos-hal`
//!
//! Pure `#![no_std]`, unsafe-free Hardware Abstraction Layer defining the strict
//! boundary between architecture/board-specific drivers and KlastOS's portable
//! cooperative actor kernel and system services.

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod clock;
pub mod error;
pub mod framebuffer;
pub mod gpio;
pub mod net;
pub mod rng;
pub mod storage;
pub mod uart;

pub use clock::ClockSource;
pub use error::{HalError, WouldBlock};
pub use framebuffer::{Color, FramebufferDevice, FramebufferInfo, PixelFormat};
pub use gpio::{
    DhtModel, DhtReading, GpioDevice, GpioPinSnapshot, PinLevel, PinMode, UltrasonicReading,
};
pub use net::{LinkState, MacAddress, NetDevice};
pub use rand_core::{CryptoRng, RngCore};
pub use rng::RngSource;
pub use storage::{BlockDevice, DEFAULT_BLOCK_SIZE};
pub use uart::{UartDevice, UartWriter};
