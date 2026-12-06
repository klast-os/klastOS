// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! VideoCore IV Property Tag Mailbox driver (`PERIPHERAL_BASE + 0x0000_B880`).
//!
//! Shared across BCM2835 (`0x2000_B880`) and BCM2837 (`0x3F00_B880`).

use core::ptr::{read_volatile, write_volatile};

use klastos_hal::HalError;

use crate::mmio::{mmio_read, mmio_write, peripheral_barrier};

const MAILBOX_OFFSET: usize = 0x0000_B880;
const MBOX_READ_OFFSET: usize = MAILBOX_OFFSET;
const MBOX_STATUS_OFFSET: usize = MAILBOX_OFFSET + 0x18;
const MBOX_WRITE_OFFSET: usize = MAILBOX_OFFSET + 0x20;

const MBOX_STATUS_FULL: u32 = 0x8000_0000;
const MBOX_STATUS_EMPTY: u32 = 0x4000_0000;

/// Property Tags (ARM -> VideoCore) mailbox channel number.
pub const MBOX_CH_PROP: u8 = 8;

/// Request code placed in `words[1]` of a [`PropertyBuffer`].
pub const MBOX_REQUEST: u32 = 0x0000_0000;

/// Successful response code written by VideoCore into `words[1]`.
pub const MBOX_RESPONSE_SUCCESS: u32 = 0x8000_0000;

/// Maximum poll iterations before declaring a mailbox hardware timeout.
const MBOX_SPIN_LIMIT: u32 = 2_000_000;

/// 16-byte-aligned VideoCore IV Property Tag message buffer (up to 64 `u32` words = 256 bytes).
#[repr(C, align(16))]
pub struct PropertyBuffer {
    /// Raw 32-bit message words (`words[0]` = total byte size, `words[1]` = request/response code).
    pub words: [u32; 64],
}

impl Default for PropertyBuffer {
    fn default() -> Self {
        Self::new()
    }
}

impl PropertyBuffer {
    /// Creates a zeroed 16-byte-aligned property tag buffer.
    pub const fn new() -> Self {
        Self { words: [0; 64] }
    }

    /// Performs a volatile read of `words[index]` after VideoCore mutates the buffer via DMA.
    #[inline]
    pub fn read_word(&self, index: usize) -> u32 {
        assert!(index < self.words.len());
        // SAFETY: `self.words[index]` is valid, aligned, in-bounds memory.
        unsafe { read_volatile(&raw const self.words[index]) }
    }

    /// Performs a volatile write to `words[index]` prior to submitting the buffer to VideoCore.
    #[inline]
    pub fn write_word(&mut self, index: usize, value: u32) {
        assert!(index < self.words.len());
        // SAFETY: `self.words[index]` is valid, aligned, in-bounds memory.
        unsafe { write_volatile(&raw mut self.words[index], value) };
    }
}

/// VideoCore IV Mailbox controller at `PERIPHERAL_BASE + 0x0000_B880`.
#[derive(Debug, Default, Clone, Copy)]
pub struct Mailbox<const PERIPHERAL_BASE: usize>;

impl<const PERIPHERAL_BASE: usize> Mailbox<PERIPHERAL_BASE> {
    /// Constructs a handle to the BCM283x VideoCore IV Mailbox.
    pub const fn new() -> Self {
        Self
    }

    /// Submits `buf` on `channel` (typically [`MBOX_CH_PROP`]) and waits for VideoCore's reply.
    pub fn call(&self, channel: u8, buf: &mut PropertyBuffer) -> Result<(), HalError> {
        let buf_addr = (&raw mut buf.words) as usize;
        if (buf_addr & 0xF) != 0 || buf_addr > (u32::MAX as usize) {
            return Err(HalError::InvalidConfig);
        }

        let status_reg = PERIPHERAL_BASE + MBOX_STATUS_OFFSET;
        let write_reg = PERIPHERAL_BASE + MBOX_WRITE_OFFSET;
        let read_reg = PERIPHERAL_BASE + MBOX_READ_OFFSET;

        let packet = ((buf_addr as u32) & !0xF) | ((channel as u32) & 0xF);

        // Ensure all buffer writes hit memory before signaling VideoCore.
        peripheral_barrier();

        // 1. Wait until Mailbox 1 (ARM -> VC) has space.
        let mut spins = 0u32;
        // SAFETY: Polling valid BCM283x Mailbox status MMIO register.
        unsafe {
            while (mmio_read(status_reg) & MBOX_STATUS_FULL) != 0 {
                spins += 1;
                if spins >= MBOX_SPIN_LIMIT {
                    return Err(HalError::Timeout);
                }
                core::hint::spin_loop();
            }

            // 2. Write physical buffer address + 4-bit channel ID.
            mmio_write(write_reg, packet);
        }

        peripheral_barrier();

        // 3. Poll Mailbox 0 (VC -> ARM) until our matching `(addr | channel)` response arrives.
        spins = 0;
        loop {
            // SAFETY: Polling Mailbox status and read MMIO registers.
            let reply = unsafe {
                while (mmio_read(status_reg) & MBOX_STATUS_EMPTY) != 0 {
                    spins += 1;
                    if spins >= MBOX_SPIN_LIMIT {
                        return Err(HalError::Timeout);
                    }
                    core::hint::spin_loop();
                }
                mmio_read(read_reg)
            };

            if reply == packet {
                peripheral_barrier();
                return if buf.read_word(1) == MBOX_RESPONSE_SUCCESS {
                    Ok(())
                } else {
                    Err(HalError::IoFault)
                };
            }

            spins += 1;
            if spins >= MBOX_SPIN_LIMIT {
                return Err(HalError::Timeout);
            }
        }
    }
}
