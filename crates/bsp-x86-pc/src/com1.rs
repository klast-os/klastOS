// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! 16550-compatible COM1 serial port (`0x3F8`) implementing [`UartDevice`],
//! used for QEMU `-serial stdio` and physical PC serial consoles.

use klastos_arch_x86_64::port::{inb, outb};
use klastos_hal::error::{HalError, WouldBlock};
use klastos_hal::UartDevice;

const COM1: u16 = 0x3F8;
const RBR_THR: u16 = COM1;
const IER: u16 = COM1 + 1;
const FCR: u16 = COM1 + 2;
const LCR: u16 = COM1 + 3;
const MCR: u16 = COM1 + 4;
const LSR: u16 = COM1 + 5;

const LSR_DR: u8 = 1 << 0;
const LSR_THRE: u8 = 1 << 5;
const LSR_TEMT: u8 = 1 << 6;

/// COM1 (port `0x3F8`) 16550 UART at 115200 baud, 8N1.
pub struct Com1Uart {
    initialized: bool,
}

impl Com1Uart {
    /// Creates a new uninitialized COM1 handle.
    pub const fn new() -> Self {
        Self { initialized: false }
    }
}

impl Default for Com1Uart {
    fn default() -> Self {
        Self::new()
    }
}

impl UartDevice for Com1Uart {
    fn init(&mut self) -> Result<(), HalError> {
        outb(IER, 0x00); // disable UART interrupts (we poll)
        outb(LCR, 0x80); // DLAB on
        outb(RBR_THR, 0x01); // divisor low byte = 1 -> 115200 baud
        outb(IER, 0x00); // divisor high byte
        outb(LCR, 0x03); // 8N1, DLAB off
        outb(FCR, 0xC7); // enable + clear FIFOs, 14-byte threshold
        outb(MCR, 0x0B); // RTS/DTR/OUT2
        self.initialized = true;
        Ok(())
    }

    fn try_read_byte(&mut self) -> Option<u8> {
        if !self.initialized {
            return None;
        }
        if inb(LSR) & LSR_DR != 0 {
            Some(inb(RBR_THR))
        } else {
            None
        }
    }

    fn try_write_byte(&mut self, byte: u8) -> Result<(), WouldBlock> {
        if !self.initialized {
            return Err(WouldBlock);
        }
        if inb(LSR) & LSR_THRE != 0 {
            outb(RBR_THR, byte);
            Ok(())
        } else {
            Err(WouldBlock)
        }
    }

    fn flush(&mut self) {
        if self.initialized {
            while inb(LSR) & LSR_TEMT == 0 {
                core::hint::spin_loop();
            }
        }
    }
}
