// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Merged PC console [`UartDevice`]: PS/2 keyboard (translated to a terminal byte
//! stream) first, then COM1 serial — so QEMU `-serial stdio` and a real keyboard
//! both feed the same `Message::SerialRx` inbox without requiring early heap allocation.

use klastos_arch_x86_64::interrupts;
use klastos_hal::UartDevice;
use klastos_hal::error::{HalError, WouldBlock};

use crate::com1::Com1Uart;
use crate::keyboard::{KeyboardTranslator, MAX_SCANCODE_BYTES};

const PENDING_CAP: usize = 128;

/// Combined keyboard + COM1 console (zero heap allocation; safe before `init_heap`).
pub struct PcConsole {
    com1: Com1Uart,
    kbd: KeyboardTranslator,
    pending: [u8; PENDING_CAP],
    head: usize,
    tail: usize,
}

impl PcConsole {
    /// Creates a new console over COM1 with an empty inline keyboard buffer.
    pub const fn new() -> Self {
        Self {
            com1: Com1Uart::new(),
            kbd: KeyboardTranslator::new(),
            pending: [0; PENDING_CAP],
            head: 0,
            tail: 0,
        }
    }

    fn pending_len(&self) -> usize {
        (self.head + PENDING_CAP - self.tail) % PENDING_CAP
    }

    fn pending_free(&self) -> usize {
        (PENDING_CAP - 1) - self.pending_len()
    }

    fn push_pending(&mut self, b: u8) {
        let next = (self.head + 1) % PENDING_CAP;
        if next != self.tail {
            self.pending[self.head] = b;
            self.head = next;
        }
    }

    fn pop_pending(&mut self) -> Option<u8> {
        if self.tail == self.head {
            None
        } else {
            let b = self.pending[self.tail];
            self.tail = (self.tail + 1) % PENDING_CAP;
            Some(b)
        }
    }

    fn drain_keyboard(&mut self) {
        while self.pending_free() >= MAX_SCANCODE_BYTES {
            let Some(sc) = interrupts::pop_scancode() else {
                break;
            };
            let (buf, n) = self.kbd.translate(sc);
            for &b in &buf[..n] {
                self.push_pending(b);
            }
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
        self.drain_keyboard();
        if let Some(b) = self.pop_pending() {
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
