// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! # `klastos-services`
//!
//! Pure `#![no_std]`, unsafe-free system service actors for KlastOS:
//! - [`TelemetryActor`]: tracks monotonic uptime ticks, kernel heap metrics, active actors,
//!   and per-actor message counters.
//! - [`DisplayActor`]: renders the KlastOS boot splash banner and live top status bar over
//!   any [`klastos_hal::FramebufferDevice`] with double-buffered page flipping.
//! - [`ShellActor`]: interactive UART CLI dispatching typed messages (`help`, `actors`,
//!   `mem`, `uptime`, `ping`, `echo <text>`, `clear`).

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

extern crate alloc;

pub mod display;
pub mod font;
pub mod shell;
pub mod telemetry;

pub use display::{DISPLAY_ACTOR_NAME, DisplayActor};
pub use shell::{SHELL_ACTOR_NAME, ShellActor};
pub use telemetry::{TELEMETRY_ACTOR_NAME, TelemetryActor};
