// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! BCM283x UART drivers implementing [`klastos_hal::UartDevice`]:
//! - [`Pl011Uart`] (`UART0` @ `PERIPHERAL_BASE + 0x0020_1000`): full ARM PrimeCell PL011 UART,
//!   wired to QEMU `-M raspi0` / `-M raspi3b -serial stdio` and physical GPIO 14/15 (`ALT0`).
//! - [`MiniUart`] (`UART1` @ `PERIPHERAL_BASE + 0x0021_5000`): auxiliary 16550-like Mini-UART
//!   on GPIO 14/15 (`ALT5`).

use klastos_hal::{HalError, UartDevice, WouldBlock};

use crate::mmio::{delay_cycles, mmio_read, mmio_write, peripheral_barrier};

// BCM283x GPIO controller offsets
const GPIO_OFFSET: usize = 0x0020_0000;
const GPFSEL1_OFFSET: usize = GPIO_OFFSET + 0x04;
const GPPUD_OFFSET: usize = GPIO_OFFSET + 0x94;
const GPPUDCLK0_OFFSET: usize = GPIO_OFFSET + 0x98;

// BCM283x PL011 (UART0) offsets
const PL011_OFFSET: usize = 0x0020_1000;
const PL011_DR_OFFSET: usize = PL011_OFFSET;
const PL011_FR_OFFSET: usize = PL011_OFFSET + 0x18;
const PL011_IBRD_OFFSET: usize = PL011_OFFSET + 0x24;
const PL011_FBRD_OFFSET: usize = PL011_OFFSET + 0x28;
const PL011_LCRH_OFFSET: usize = PL011_OFFSET + 0x2C;
const PL011_CR_OFFSET: usize = PL011_OFFSET + 0x30;
const PL011_IMSC_OFFSET: usize = PL011_OFFSET + 0x38;
const PL011_ICR_OFFSET: usize = PL011_OFFSET + 0x44;

const PL011_FR_BUSY: u32 = 1 << 3;
const PL011_FR_RXFE: u32 = 1 << 4;
const PL011_FR_TXFF: u32 = 1 << 5;

// BCM283x Auxiliary Mini-UART (UART1) offsets
const AUX_OFFSET: usize = 0x0021_5000;
const AUX_ENABLES_OFFSET: usize = AUX_OFFSET + 0x04;
const AUX_MU_IO_OFFSET: usize = AUX_OFFSET + 0x40;
const AUX_MU_IER_OFFSET: usize = AUX_OFFSET + 0x44;
const AUX_MU_IIR_OFFSET: usize = AUX_OFFSET + 0x48;
const AUX_MU_LCR_OFFSET: usize = AUX_OFFSET + 0x4C;
const AUX_MU_MCR_OFFSET: usize = AUX_OFFSET + 0x50;
const AUX_MU_LSR_OFFSET: usize = AUX_OFFSET + 0x54;
const AUX_MU_CNTL_OFFSET: usize = AUX_OFFSET + 0x60;
const AUX_MU_BAUD_OFFSET: usize = AUX_OFFSET + 0x68;

const AUX_MU_LSR_DATA_READY: u32 = 1 << 0;
const AUX_MU_LSR_TX_EMPTY: u32 = 1 << 5;
const AUX_MU_LSR_TX_IDLE: u32 = 1 << 6;

/// Configures GPIO 14 (TX) and GPIO 15 (RX) with `alt_fn` (`0b100` = ALT0, `0b010` = ALT5)
/// and disables internal pull-up/pull-down resistors.
fn configure_gpio14_15<const PERIPHERAL_BASE: usize>(alt_fn: u32) {
    let gpfsel1 = PERIPHERAL_BASE + GPFSEL1_OFFSET;
    let gppud = PERIPHERAL_BASE + GPPUD_OFFSET;
    let gppudclk0 = PERIPHERAL_BASE + GPPUDCLK0_OFFSET;

    peripheral_barrier();
    // SAFETY: `gpfsel1`, `gppud`, and `gppudclk0` are valid BCM283x GPIO MMIO registers.
    unsafe {
        let mut sel = mmio_read(gpfsel1);
        sel &= !((0b111 << 12) | (0b111 << 15));
        sel |= ((alt_fn & 0b111) << 12) | ((alt_fn & 0b111) << 15);
        mmio_write(gpfsel1, sel);

        mmio_write(gppud, 0);
        delay_cycles(150);
        mmio_write(gppudclk0, (1 << 14) | (1 << 15));
        delay_cycles(150);
        mmio_write(gppudclk0, 0);
    }
    peripheral_barrier();
}

/// ARM PrimeCell PL011 (`UART0` @ `PERIPHERAL_BASE + 0x0020_1000`) serial driver.
pub struct Pl011Uart<const PERIPHERAL_BASE: usize> {
    initialized: bool,
}

impl<const PERIPHERAL_BASE: usize> Default for Pl011Uart<PERIPHERAL_BASE> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const PERIPHERAL_BASE: usize> Pl011Uart<PERIPHERAL_BASE> {
    /// Constructs an uninitialized [`Pl011Uart`] handle.
    pub const fn new() -> Self {
        Self { initialized: false }
    }
}

impl<const PERIPHERAL_BASE: usize> UartDevice for Pl011Uart<PERIPHERAL_BASE> {
    fn init(&mut self) -> Result<(), HalError> {
        peripheral_barrier();
        // SAFETY: Accessing BCM283x PL011 UART0 MMIO registers during single-core initialization.
        unsafe {
            mmio_write(PERIPHERAL_BASE + PL011_CR_OFFSET, 0);
        }

        // Route GPIO 14/15 to ALT0 (`0b100` = TXD0/RXD0).
        configure_gpio14_15::<PERIPHERAL_BASE>(0b100);

        peripheral_barrier();
        // SAFETY: Programming PL011 baud divisors (115200 8N1 @ 48 MHz default UARTCLK),
        // FIFO enable, interrupt mask, and RX/TX enable.
        unsafe {
            mmio_write(PERIPHERAL_BASE + PL011_ICR_OFFSET, 0x7FF);
            // 48_000_000 / (16 * 115_200) = 26.041666 -> IBRD = 26, FBRD = 3
            mmio_write(PERIPHERAL_BASE + PL011_IBRD_OFFSET, 26);
            mmio_write(PERIPHERAL_BASE + PL011_FBRD_OFFSET, 3);
            // 8 data bits, 1 stop bit, no parity, FIFOs enabled (FEN=bit 4, WLEN=0b11 bits 6:5)
            mmio_write(PERIPHERAL_BASE + PL011_LCRH_OFFSET, (1 << 4) | (0b11 << 5));
            // Mask all UART interrupts (cooperative polled driver)
            mmio_write(PERIPHERAL_BASE + PL011_IMSC_OFFSET, 0);
            // Enable UART0, TX, and RX
            mmio_write(
                PERIPHERAL_BASE + PL011_CR_OFFSET,
                (1 << 0) | (1 << 8) | (1 << 9),
            );
        }
        peripheral_barrier();

        self.initialized = true;
        Ok(())
    }

    fn try_read_byte(&mut self) -> Option<u8> {
        peripheral_barrier();
        // SAFETY: Reading PL011 Flag and Data registers.
        let byte = unsafe {
            if (mmio_read(PERIPHERAL_BASE + PL011_FR_OFFSET) & PL011_FR_RXFE) != 0 {
                None
            } else {
                Some((mmio_read(PERIPHERAL_BASE + PL011_DR_OFFSET) & 0xFF) as u8)
            }
        };
        peripheral_barrier();
        byte
    }

    fn try_write_byte(&mut self, byte: u8) -> Result<(), WouldBlock> {
        peripheral_barrier();
        // SAFETY: Checking TXFF in PL011_FR and writing one byte to PL011_DR.
        let res = unsafe {
            if (mmio_read(PERIPHERAL_BASE + PL011_FR_OFFSET) & PL011_FR_TXFF) != 0 {
                Err(WouldBlock)
            } else {
                mmio_write(PERIPHERAL_BASE + PL011_DR_OFFSET, byte as u32);
                Ok(())
            }
        };
        peripheral_barrier();
        res
    }

    fn flush(&mut self) {
        peripheral_barrier();
        // SAFETY: Spinning on PL011 Flag register until TXFF clears and BUSY drops.
        unsafe {
            while (mmio_read(PERIPHERAL_BASE + PL011_FR_OFFSET) & (PL011_FR_TXFF | PL011_FR_BUSY))
                != 0
            {
                core::hint::spin_loop();
            }
        }
        peripheral_barrier();
    }
}

/// BCM283x Auxiliary Mini-UART (`UART1` @ `PERIPHERAL_BASE + 0x0021_5000`) serial driver.
pub struct MiniUart<const PERIPHERAL_BASE: usize> {
    initialized: bool,
    mux_gpio14_15: bool,
}

impl<const PERIPHERAL_BASE: usize> Default for MiniUart<PERIPHERAL_BASE> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const PERIPHERAL_BASE: usize> MiniUart<PERIPHERAL_BASE> {
    /// Constructs an uninitialized [`MiniUart`] handle that routes GPIO 14/15 to `ALT5`.
    pub const fn new() -> Self {
        Self {
            initialized: false,
            mux_gpio14_15: true,
        }
    }

    /// Constructs a secondary [`MiniUart`] transport handle (e.g., for SLIP networking over
    /// QEMU's second `-serial` port) that leaves GPIO 14/15 assigned to `Pl011Uart` (`UART0`).
    pub const fn new_transport() -> Self {
        Self {
            initialized: false,
            mux_gpio14_15: false,
        }
    }
}

impl<const PERIPHERAL_BASE: usize> UartDevice for MiniUart<PERIPHERAL_BASE> {
    fn init(&mut self) -> Result<(), HalError> {
        peripheral_barrier();
        // SAFETY: Configuring BCM283x AUX Mini-UART MMIO block.
        unsafe {
            let enables = mmio_read(PERIPHERAL_BASE + AUX_ENABLES_OFFSET);
            mmio_write(PERIPHERAL_BASE + AUX_ENABLES_OFFSET, enables | 1);
            mmio_write(PERIPHERAL_BASE + AUX_MU_CNTL_OFFSET, 0);
            mmio_write(PERIPHERAL_BASE + AUX_MU_LCR_OFFSET, 0x03);
            mmio_write(PERIPHERAL_BASE + AUX_MU_MCR_OFFSET, 0);
            mmio_write(PERIPHERAL_BASE + AUX_MU_IER_OFFSET, 0);
            mmio_write(PERIPHERAL_BASE + AUX_MU_IIR_OFFSET, 0xC6);
            mmio_write(PERIPHERAL_BASE + AUX_MU_BAUD_OFFSET, 270);
        }

        if self.mux_gpio14_15 {
            // Route GPIO 14/15 to ALT5 (`0b010` = TXD1/RXD1).
            configure_gpio14_15::<PERIPHERAL_BASE>(0b010);
        }

        peripheral_barrier();
        // SAFETY: Enabling Mini-UART receiver and transmitter.
        unsafe {
            mmio_write(PERIPHERAL_BASE + AUX_MU_CNTL_OFFSET, 0x03);
        }
        peripheral_barrier();

        self.initialized = true;
        Ok(())
    }

    fn try_read_byte(&mut self) -> Option<u8> {
        peripheral_barrier();
        // SAFETY: Reading Mini-UART LSR and IO registers.
        let byte = unsafe {
            if (mmio_read(PERIPHERAL_BASE + AUX_MU_LSR_OFFSET) & AUX_MU_LSR_DATA_READY) == 0 {
                None
            } else {
                Some((mmio_read(PERIPHERAL_BASE + AUX_MU_IO_OFFSET) & 0xFF) as u8)
            }
        };
        peripheral_barrier();
        byte
    }

    fn try_write_byte(&mut self, byte: u8) -> Result<(), WouldBlock> {
        peripheral_barrier();
        // SAFETY: Reading Mini-UART LSR and writing IO register when TX FIFO can accept a byte.
        let res = unsafe {
            if (mmio_read(PERIPHERAL_BASE + AUX_MU_LSR_OFFSET) & AUX_MU_LSR_TX_EMPTY) == 0 {
                Err(WouldBlock)
            } else {
                mmio_write(PERIPHERAL_BASE + AUX_MU_IO_OFFSET, byte as u32);
                Ok(())
            }
        };
        peripheral_barrier();
        res
    }

    fn flush(&mut self) {
        peripheral_barrier();
        // SAFETY: Polling Mini-UART LSR until transmitter idle bit is asserted.
        unsafe {
            while (mmio_read(PERIPHERAL_BASE + AUX_MU_LSR_OFFSET) & AUX_MU_LSR_TX_IDLE) == 0 {
                core::hint::spin_loop();
            }
        }
        peripheral_barrier();
    }
}
