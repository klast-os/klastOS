// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Error primitives shared across KlastOS Hardware Abstraction Layer traits.

use core::fmt;

/// Non-blocking operation could not complete immediately without waiting on hardware.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WouldBlock;

impl fmt::Display for WouldBlock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("hardware resource would block")
    }
}

/// Hardware-level error returned by BSP peripheral implementations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HalError {
    /// Device has not been initialized yet or failed initialization handshake.
    NotInitialized,
    /// Requested configuration (baud rate, resolution, MTU, etc.) is unsupported.
    InvalidConfig,
    /// Non-blocking operation could not proceed immediately.
    WouldBlock,
    /// Hardware FIFO, ring buffer, or frame buffer overflow/underflow.
    BufferExhausted,
    /// Hardware timed out waiting for peripheral state transition.
    Timeout,
    /// Physical link or bus error (framing, parity, CRC, mailbox, or PHY fault).
    IoFault,
    /// Peripheral is absent or unimplemented on this board/target.
    Unsupported,
}

impl From<WouldBlock> for HalError {
    fn from(_: WouldBlock) -> Self {
        Self::WouldBlock
    }
}

impl fmt::Display for HalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotInitialized => f.write_str("device not initialized"),
            Self::InvalidConfig => f.write_str("invalid hardware configuration"),
            Self::WouldBlock => f.write_str("operation would block"),
            Self::BufferExhausted => f.write_str("hardware buffer exhausted"),
            Self::Timeout => f.write_str("hardware operation timed out"),
            Self::IoFault => f.write_str("hardware I/O fault"),
            Self::Unsupported => f.write_str("unsupported hardware capability"),
        }
    }
}

impl core::error::Error for HalError {}
