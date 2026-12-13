// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Block storage hardware abstraction for SD/EMMC, NVMe, and VirtIO-Blk controllers.

use crate::error::HalError;

/// Standard logical sector size in bytes for SD/SDHC/SDXC and FAT32 storage media.
pub const DEFAULT_BLOCK_SIZE: usize = 512;

/// Random-access block storage device interface (e.g., BCM283x Arasan EMMC / SDHC).
pub trait BlockDevice {
    /// Initializes the storage controller and attached card/medium.
    fn init(&mut self) -> Result<(), HalError>;

    /// Size of a single logical block (sector) in bytes (typically `512`).
    fn block_size(&self) -> usize {
        DEFAULT_BLOCK_SIZE
    }

    /// Total number of logical blocks addressable on the medium.
    fn block_count(&self) -> u64;

    /// Reads one or more contiguous blocks starting at `start_lba` into `buf`.
    ///
    /// `buf.len()` must be a non-zero multiple of [`Self::block_size`].
    fn read_blocks(&mut self, start_lba: u64, buf: &mut [u8]) -> Result<(), HalError>;

    /// Writes one or more contiguous blocks starting at `start_lba` from `buf`.
    ///
    /// `buf.len()` must be a non-zero multiple of [`Self::block_size`].
    fn write_blocks(&mut self, start_lba: u64, buf: &[u8]) -> Result<(), HalError>;

    /// Flushes any controller write buffers and waits until all pending physical flash writes settle.
    fn sync(&mut self) -> Result<(), HalError> {
        Ok(())
    }
}
