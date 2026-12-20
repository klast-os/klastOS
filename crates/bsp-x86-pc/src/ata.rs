// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! 28-bit LBA ATA PIO driver (primary bus `0x1F0`, master drive) implementing
//! [`BlockDevice`], so `StorageActor` reads/writes FAT32 partitions on an internal
//! SATA drive (BIOS compatibility mode) or a QEMU `-drive if=ide` disk image.

use klastos_arch_x86_64::port::{inb, inl, inw, io_wait, outb, outw};
use klastos_hal::error::HalError;
use klastos_hal::{BlockDevice, DEFAULT_BLOCK_SIZE};

const ATA_PRIMARY: u16 = 0x1F0;
const ATA_ALTSTATUS: u16 = 0x3F6;

const REG_DATA: u16 = 0x1F0;
const REG_COUNT: u16 = 0x1F2;
const REG_LBA0: u16 = 0x1F3;
const REG_LBA1: u16 = 0x1F4;
const REG_LBA2: u16 = 0x1F5;
const REG_DRIVE: u16 = 0x1F6;
const REG_STATUS: u16 = 0x1F7;
const REG_COMMAND: u16 = 0x1F7;

const SR_ERR: u8 = 1 << 0;
const SR_DRQ: u8 = 1 << 3;
const SR_BSY: u8 = 1 << 7;

const CMD_READ_PIO: u8 = 0x20;
const CMD_WRITE_PIO: u8 = 0x30;
const CMD_IDENTIFY: u8 = 0xEC;
const CMD_FLUSH_CACHE: u8 = 0xE7;

const POLL_LIMIT: u32 = 4_000_000;

/// ATA PIO block device on the primary bus, master drive.
pub struct AtaPio {
    initialized: bool,
    present: bool,
    sectors: u64,
}

impl AtaPio {
    /// Creates a handle for the primary-bus master drive.
    pub const fn primary_master() -> Self {
        Self {
            initialized: false,
            present: false,
            sectors: 0,
        }
    }

    fn base(&self) -> u16 {
        ATA_PRIMARY
    }

    fn status(&self) -> u8 {
        inb(self.base() + REG_STATUS - ATA_PRIMARY)
    }

    fn alt_status(&self) -> u8 {
        inb(ATA_ALTSTATUS)
    }

    fn wait_400ns(&self) {
        for _ in 0..4 {
            let _ = self.alt_status();
            io_wait();
        }
    }

    fn wait_not_bsy(&self) -> Result<(), HalError> {
        for _ in 0..POLL_LIMIT {
            if self.status() & SR_BSY == 0 {
                return Ok(());
            }
        }
        Err(HalError::Timeout)
    }

    fn wait_drq(&self) -> Result<(), HalError> {
        for _ in 0..POLL_LIMIT {
            let s = self.status();
            if s & SR_ERR != 0 {
                return Err(HalError::IoFault);
            }
            if s & SR_DRQ != 0 {
                return Ok(());
            }
        }
        Err(HalError::Timeout)
    }

    fn select_lba28(&self, lba: u64, count: u8) {
        let b = self.base();
        // Bit 7 (1) | Bit 6 (1 = LBA mode) | Bit 5 (1) | Bit 4 (0 = Master) = 0xE0.
        outb(b + REG_DRIVE - ATA_PRIMARY, 0xE0 | ((lba >> 24) & 0x0F) as u8);
        self.wait_400ns();
        outb(b + REG_COUNT - ATA_PRIMARY, count);
        outb(b + REG_LBA0 - ATA_PRIMARY, lba as u8);
        outb(b + REG_LBA1 - ATA_PRIMARY, (lba >> 8) as u8);
        outb(b + REG_LBA2 - ATA_PRIMARY, (lba >> 16) as u8);
    }
}

impl BlockDevice for AtaPio {
    fn init(&mut self) -> Result<(), HalError> {
        // Floating-bus detection: status reads 0xFF when no drive is present.
        if inb(ATA_PRIMARY + REG_STATUS - ATA_PRIMARY) == 0xFF {
            self.present = false;
            return Err(HalError::NotInitialized);
        }
        self.wait_not_bsy()?;
        outb(ATA_PRIMARY + REG_DRIVE - ATA_PRIMARY, 0xA0);
        self.wait_400ns();
        outb(ATA_PRIMARY + REG_COUNT - ATA_PRIMARY, 0);
        outb(ATA_PRIMARY + REG_LBA0 - ATA_PRIMARY, 0);
        outb(ATA_PRIMARY + REG_LBA1 - ATA_PRIMARY, 0);
        outb(ATA_PRIMARY + REG_LBA2 - ATA_PRIMARY, 0);
        outb(ATA_PRIMARY + REG_COMMAND - ATA_PRIMARY, CMD_IDENTIFY);
        self.wait_400ns();
        let s = self.status();
        if s == 0 {
            self.present = false;
            return Err(HalError::NotInitialized);
        }
        self.wait_drq()?;
        let mut id = [0u16; 256];
        for w in id.iter_mut() {
            *w = inw(REG_DATA);
        }
        // Words 60-61: total user-addressable LBA28 sectors.
        let sectors = (id[60] as u64) | ((id[61] as u64) << 16);
        if sectors == 0 {
            return Err(HalError::Unsupported);
        }
        self.sectors = sectors;
        self.present = true;
        self.initialized = true;
        Ok(())
    }

    fn block_size(&self) -> usize {
        DEFAULT_BLOCK_SIZE
    }

    fn block_count(&self) -> u64 {
        self.sectors
    }

    fn read_blocks(&mut self, start_lba: u64, buf: &mut [u8]) -> Result<(), HalError> {
        if !self.initialized {
            return Err(HalError::NotInitialized);
        }
        if buf.is_empty() || !buf.len().is_multiple_of(DEFAULT_BLOCK_SIZE) {
            return Err(HalError::InvalidConfig);
        }
        let base = self.base();
        for (i, chunk) in buf.chunks_mut(DEFAULT_BLOCK_SIZE).enumerate() {
            let lba = start_lba + i as u64;
            if lba >= self.sectors {
                return Err(HalError::InvalidConfig);
            }
            self.wait_not_bsy()?;
            self.select_lba28(lba, 1);
            outb(base + REG_COMMAND - ATA_PRIMARY, CMD_READ_PIO);
            self.wait_drq()?;
            for pair in chunk.as_chunks_mut::<2>().0 {
                *pair = inw(REG_DATA).to_le_bytes();
            }
            self.wait_400ns();
        }
        Ok(())
    }

    fn write_blocks(&mut self, start_lba: u64, buf: &[u8]) -> Result<(), HalError> {
        if !self.initialized {
            return Err(HalError::NotInitialized);
        }
        if buf.is_empty() || !buf.len().is_multiple_of(DEFAULT_BLOCK_SIZE) {
            return Err(HalError::InvalidConfig);
        }
        let base = self.base();
        for (i, chunk) in buf.chunks(DEFAULT_BLOCK_SIZE).enumerate() {
            let lba = start_lba + i as u64;
            if lba >= self.sectors {
                return Err(HalError::InvalidConfig);
            }
            self.wait_not_bsy()?;
            self.select_lba28(lba, 1);
            outb(base + REG_COMMAND - ATA_PRIMARY, CMD_WRITE_PIO);
            self.wait_drq()?;
            for &pair in chunk.as_chunks::<2>().0 {
                outw(REG_DATA, u16::from_le_bytes(pair));
            }
            self.wait_not_bsy()?;
            self.wait_400ns();
        }
        Ok(())
    }

    fn sync(&mut self) -> Result<(), HalError> {
        if !self.initialized {
            return Err(HalError::NotInitialized);
        }
        self.wait_not_bsy()?;
        outb(ATA_PRIMARY + REG_COMMAND - ATA_PRIMARY, CMD_FLUSH_CACHE);
        self.wait_not_bsy()?;
        Ok(())
    }
}

// Keep `inl` referenced for future 32-bit PIO transfers.
#[allow(dead_code)]
fn _unused_inl(p: u16) -> u32 {
    inl(p)
}
