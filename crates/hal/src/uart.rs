// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Serial UART hardware abstraction for console I/O and debug transport.

use core::fmt;

use crate::error::{HalError, WouldBlock};

/// Architecture-agnostic asynchronous serial receiver/transmitter interface.
///
/// Implementations must provide non-blocking byte primitives (`try_read_byte` and
/// `try_write_byte`) so cooperative actors never stall the single-core scheduler
/// while polling for user input.
pub trait UartDevice {
    /// Initializes pin muxing, baud rate divisors, and FIFOs for this UART controller.
    fn init(&mut self) -> Result<(), HalError>;

    /// Attempts to read a single byte from the RX FIFO without blocking.
    fn try_read_byte(&mut self) -> Option<u8>;

    /// Attempts to enqueue a single byte into the TX FIFO without blocking.
    fn try_write_byte(&mut self, byte: u8) -> Result<(), WouldBlock>;

    /// Writes a single byte, spinning until space becomes available in the TX FIFO.
    fn write_byte(&mut self, byte: u8) {
        while self.try_write_byte(byte).is_err() {
            core::hint::spin_loop();
        }
    }

    /// Writes a slice of raw bytes verbatim to the serial port.
    fn write_bytes(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.write_byte(byte);
        }
    }

    /// Writes a UTF-8 string to the serial console, normalizing bare `\n` to `\r\n`
    /// so terminal emulators and QEMU `-serial stdio` render line breaks cleanly.
    fn write_str_crlf(&mut self, text: &str) {
        let mut prev = 0u8;
        for &byte in text.as_bytes() {
            if byte == b'\n' && prev != b'\r' {
                self.write_byte(b'\r');
            }
            self.write_byte(byte);
            prev = byte;
        }
    }

    /// Blocks until all pending bytes in the TX FIFO and shift register have been transmitted.
    fn flush(&mut self);
}

/// Adapter implementing [`core::fmt::Write`] over any [`UartDevice`].
pub struct UartWriter<'a, U: UartDevice + ?Sized> {
    uart: &'a mut U,
}

impl<'a, U: UartDevice + ?Sized> UartWriter<'a, U> {
    /// Wraps a mutable [`UartDevice`] reference as a [`core::fmt::Write`] sink.
    pub fn new(uart: &'a mut U) -> Self {
        Self { uart }
    }
}

impl<U: UartDevice + ?Sized> fmt::Write for UartWriter<'_, U> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.uart.write_str_crlf(s);
        Ok(())
    }
}
