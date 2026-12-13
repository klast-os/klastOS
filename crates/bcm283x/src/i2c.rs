// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Broadcom Serial Controller 1 (`BSC1` / `I2C1` at `PERIPHERAL_BASE + 0x0080_4000`,
//! `BCM 2` SDA1 / `BCM 3` SCL1) and **SSD1306** `128×64` OLED wire protocol driver.

use klastos_hal::{ClockSource, HalError};

use crate::mmio::{delay_cycles, mmio_read, mmio_write, peripheral_barrier};
use crate::timer::SystemTimer;

const GPIO_OFFSET: usize = 0x0020_0000;
const GPFSEL0_OFFSET: usize = GPIO_OFFSET;

const BSC1_OFFSET: usize = 0x0080_4000;
const BSC_C_OFFSET: usize = BSC1_OFFSET;
const BSC_S_OFFSET: usize = BSC1_OFFSET + 0x04;
const BSC_DLEN_OFFSET: usize = BSC1_OFFSET + 0x08;
const BSC_A_OFFSET: usize = BSC1_OFFSET + 0x0C;
const BSC_FIFO_OFFSET: usize = BSC1_OFFSET + 0x10;
const BSC_DIV_OFFSET: usize = BSC1_OFFSET + 0x14;
const BSC_CLKT_OFFSET: usize = BSC1_OFFSET + 0x18;

// BSC Control (`BSC_C`) bits
const BSC_C_I2CEN: u32 = 1 << 15;
const BSC_C_ST: u32 = 1 << 7;
const BSC_C_CLEAR_FIFO: u32 = 0b11 << 4;

// BSC Status (`BSC_S`) bits
const BSC_S_CLKT: u32 = 1 << 9;
const BSC_S_ERR: u32 = 1 << 8;
const BSC_S_TXD: u32 = 1 << 4;
const BSC_S_DONE: u32 = 1 << 1;

/// `250 MHz` VPU core clock / `625` = `400 kHz` Fast-Mode I2C bus clock.
const BSC_DIV_400KHZ: u32 = 625;

/// Standard 26-byte initialization command stream (prefixed with `0x00` control byte)
/// for 3.3V charge-pump `128×64` SSD1306 I2C displays.
const SSD1306_INIT_PAYLOAD: [u8; 27] = [
    0x00, // Control byte: Co = 0, D/C# = 0 (command stream follows)
    0xAE, // Display OFF
    0xD5, 0x80, // Set display clock divide ratio / oscillator frequency
    0xA8, 0x3F, // Set multiplex ratio (64MUX = 0x3F)
    0xD3, 0x00, // Set display offset = 0
    0x40, // Set display start line = 0
    0x8D, 0x14, // Enable internal charge pump regulator (3.3V VCC operation)
    0x20, 0x00, // Memory addressing mode = 0x00 (Horizontal Addressing Mode)
    0xA1, // Segment re-map (column 127 mapped to SEG0)
    0xC8, // COM output scan direction (remapped COM[N-1] to COM0)
    0xDA, 0x12, // COM pins hardware configuration (128x64 alternative COM pin config)
    0x81, 0xCF, // Contrast control = 0xCF
    0xD9, 0xF1, // Pre-charge period
    0xDB, 0x40, // VCOMH deselect level
    0xA4, // Resume display from GDDRAM content
    0xA6, // Normal (non-inverted) display
    0x2E, // Deactivate hardware scrolling
    0xAF, // Display ON
];

/// Window reset commands before streaming 1,024 GDDRAM bytes (`Col 0..127`, `Page 0..7`).
const SSD1306_WINDOW_CMD: [u8; 7] = [
    0x00, // Command stream control byte
    0x21, 0x00, 0x7F, // Column address range: 0..=127
    0x22, 0x00, 0x07, // Page address range: 0..=7
];

/// Lightweight zero-dependency BCM283x `BSC1` (`I2C1`) master controller driver.
#[derive(Debug, Default, Clone, Copy)]
pub struct Bcm283xBsc1I2c<const PERIPHERAL_BASE: usize> {
    configured: bool,
}

impl<const PERIPHERAL_BASE: usize> Bcm283xBsc1I2c<PERIPHERAL_BASE> {
    /// Creates an uninitialized [`Bcm283xBsc1I2c`] handle.
    pub const fn new() -> Self {
        Self { configured: false }
    }

    /// Muxes `BCM 2` (`SDA1`) and `BCM 3` (`SCL1`) to `ALT0` and configures `BSC1` for `400 kHz`.
    pub fn ensure_init(&mut self) {
        if self.configured {
            return;
        }
        let gpfsel0 = PERIPHERAL_BASE + GPFSEL0_OFFSET;
        let bsc_c = PERIPHERAL_BASE + BSC_C_OFFSET;
        let bsc_s = PERIPHERAL_BASE + BSC_S_OFFSET;
        let bsc_div = PERIPHERAL_BASE + BSC_DIV_OFFSET;
        let bsc_clkt = PERIPHERAL_BASE + BSC_CLKT_OFFSET;

        peripheral_barrier();
        // SAFETY: `GPFSEL0` (`BCM 2/3` ALT0) and `BSC1` (`+0x804000`) are valid BCM283x MMIO registers.
        unsafe {
            let mut fsel = mmio_read(gpfsel0);
            // BCM 2 (bits 6..=8) = ALT0 (0b100), BCM 3 (bits 9..=11) = ALT0 (0b100)
            fsel &= !((0b111 << 6) | (0b111 << 9));
            fsel |= (0b100 << 6) | (0b100 << 9);
            mmio_write(gpfsel0, fsel);

            mmio_write(bsc_c, BSC_C_CLEAR_FIFO);
            mmio_write(bsc_s, BSC_S_CLKT | BSC_S_ERR | BSC_S_DONE);
            mmio_write(bsc_div, BSC_DIV_400KHZ);
            mmio_write(bsc_clkt, 0x0040);
        }
        peripheral_barrier();
        self.configured = true;
    }

    /// Writes `payload` to 7-bit I2C `slave_addr` with microsecond timeout & NACK detection.
    pub fn write_bytes(&mut self, slave_addr: u8, payload: &[u8]) -> Result<(), HalError> {
        if slave_addr > 0x7F || payload.len() > u16::MAX as usize {
            return Err(HalError::InvalidConfig);
        }
        self.ensure_init();

        let bsc_c = PERIPHERAL_BASE + BSC_C_OFFSET;
        let bsc_s = PERIPHERAL_BASE + BSC_S_OFFSET;
        let bsc_dlen = PERIPHERAL_BASE + BSC_DLEN_OFFSET;
        let bsc_a = PERIPHERAL_BASE + BSC_A_OFFSET;
        let bsc_fifo = PERIPHERAL_BASE + BSC_FIFO_OFFSET;

        let timer = SystemTimer::<PERIPHERAL_BASE>::new();
        let timeout_us = 2_000u64 + (payload.len() as u64) * 50;
        let mut idx = 0usize;

        peripheral_barrier();
        // SAFETY: `BSC1` (`+0x804000..+0x804018`) master write transaction via 16-byte FIFO.
        unsafe {
            mmio_write(bsc_s, BSC_S_CLKT | BSC_S_ERR | BSC_S_DONE);
            mmio_write(bsc_c, BSC_C_I2CEN | BSC_C_CLEAR_FIFO);
            mmio_write(bsc_a, slave_addr as u32);
            mmio_write(bsc_dlen, payload.len() as u32);

            let prefill = payload.len().min(16);
            while idx < prefill {
                mmio_write(bsc_fifo, payload[idx] as u32);
                idx += 1;
            }

            mmio_write(bsc_c, BSC_C_I2CEN | BSC_C_ST);

            let t0 = timer.now_ticks();
            loop {
                let status = mmio_read(bsc_s);
                if (status & BSC_S_ERR) != 0 {
                    mmio_write(bsc_s, BSC_S_CLKT | BSC_S_ERR | BSC_S_DONE);
                    peripheral_barrier();
                    return Err(HalError::IoFault);
                }
                if (status & BSC_S_CLKT) != 0 {
                    mmio_write(bsc_s, BSC_S_CLKT | BSC_S_ERR | BSC_S_DONE);
                    peripheral_barrier();
                    return Err(HalError::Timeout);
                }
                while idx < payload.len() && (mmio_read(bsc_s) & BSC_S_TXD) != 0 {
                    mmio_write(bsc_fifo, payload[idx] as u32);
                    idx += 1;
                }
                if idx >= payload.len() && (status & BSC_S_DONE) != 0 {
                    mmio_write(bsc_s, BSC_S_DONE);
                    break;
                }
                if timer.now_ticks().wrapping_sub(t0) > timeout_us {
                    mmio_write(bsc_c, BSC_C_CLEAR_FIFO);
                    mmio_write(bsc_s, BSC_S_CLKT | BSC_S_ERR | BSC_S_DONE);
                    peripheral_barrier();
                    return Err(HalError::Timeout);
                }
                delay_cycles(4);
            }
        }
        peripheral_barrier();
        Ok(())
    }

    /// Sends the complete `128×64` charge-pump initialization command stream to an SSD1306 at `addr`.
    pub fn ssd1306_init(&mut self, addr: u8) -> Result<(), HalError> {
        self.write_bytes(addr, &SSD1306_INIT_PAYLOAD)
    }

    /// Flushes all `1024` bytes of `gddram` (`8` pages × `128` columns) to an SSD1306 at `addr`.
    pub fn ssd1306_flush(&mut self, addr: u8, gddram: &[u8; 1024]) -> Result<(), HalError> {
        self.write_bytes(addr, &SSD1306_WINDOW_CMD)?;
        let mut pkt = [0u8; 65];
        pkt[0] = 0x40; // Control byte: Co = 0, D/C# = 1 (GDDRAM pixel data stream)
        for chunk in gddram.chunks_exact(64) {
            pkt[1..65].copy_from_slice(chunk);
            self.write_bytes(addr, &pkt)?;
        }
        Ok(())
    }
}
