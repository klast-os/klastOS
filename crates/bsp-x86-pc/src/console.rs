// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Merged PC console [`UartDevice`]: PS/2 keyboard (translated to a terminal byte
//! stream) first, then COM1 serial — so QEMU `-serial stdio` and a real keyboard
//! both feed the same `Message::SerialRx` inbox.

use alloc::collections::VecDeque;

use klastos_hal::error::{HalError, WouldBlock};
use klastos_hal::UartDevice;

use crate::com1::Com1Uart;
use crate::keyboard::KeyboardTranslator;

/// Combined keyboard + COM1 console.
pub struct PcConsole {
    com1: Com1Uart,
    kbd: KeyboardTranslator,
    pending: VecDeque<u8>,
}

impl PcConsole {
    /// Creates a new console over COM1 with an empty keyboard buffer.
    pub fn new() -> Self {
        Self {
            com1: Com1Uart::new(),
            kbd: KeyboardTranslator::new(),
            pending: VecDeque::with_capacity(64),
        }
    }
}

impl Default for PcConsole {
    fn default() -> Self {
        Self::new()
    }
}

impl UartDevice for PcConsole {
    fn init(&mut self) -> Result<(), HalError> {
        self.com1.init()
    }

    fn try_read_byte(&mut self) -> Option<u8> {
        self.kbd.poll(&mut self.pending);
        if let Some(b) = self.pending.pop_front() {
            return Some(b);
        }
        self.com1.try_read_byte()
    }

    fn try_write_byte(&mut self, byte: u8) -> Result<(), WouldBlock> {
        self.com1.try_write_byte(byte)
    }

    fn flush(&mut self) {
        self.com1.flush();
    }
}
