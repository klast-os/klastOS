// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Volatile 32-bit MMIO helpers and cross-architecture peripheral memory barriers
//! for BCM2835 (ARMv6) and BCM2837 (AArch64).

use core::ptr::{read_volatile, write_volatile};

/// Issues an architectural Data Memory Barrier required by the BCM283x AXI bus
/// whenever software crosses between distinct peripheral MMIO blocks or DMA buffers.
#[inline(always)]
pub fn peripheral_barrier() {
    #[cfg(target_arch = "arm")]
    // SAFETY: CP15 c7,c10,5 is the architectural ARMv6 Data Memory Barrier.
    unsafe {
        core::arch::asm!(
            "mcr p15, 0, {zero}, c7, c10, 5",
            zero = in(reg) 0u32,
            options(nostack, preserves_flags),
        );
    }

    #[cfg(target_arch = "aarch64")]
    // SAFETY: `dmb sy` orders full-system memory/MMIO accesses on ARMv8-A.
    unsafe {
        core::arch::asm!("dmb sy", options(nostack, preserves_flags));
    }

    #[cfg(not(any(target_arch = "arm", target_arch = "aarch64")))]
    core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
}

/// Performs a 32-bit volatile MMIO read at `addr`.
///
/// # Safety
/// `addr` must be a valid 4-byte-aligned BCM283x MMIO register address.
#[inline(always)]
pub unsafe fn mmio_read(addr: usize) -> u32 {
    // SAFETY: Caller guarantees `addr` is a valid 32-bit MMIO register.
    unsafe { read_volatile(addr as *const u32) }
}

/// Performs a 32-bit volatile MMIO write of `val` to `addr`.
///
/// # Safety
/// `addr` must be a valid 4-byte-aligned BCM283x MMIO register address.
#[inline(always)]
pub unsafe fn mmio_write(addr: usize, val: u32) {
    // SAFETY: Caller guarantees `addr` is a valid 32-bit MMIO register.
    unsafe { write_volatile(addr as *mut u32, val) };
}

/// Short cycle-count delay used for BCM283x GPIO pull-up/down clock strobing (~150 cycles).
#[inline(always)]
pub fn delay_cycles(count: u32) {
    for _ in 0..count {
        core::hint::spin_loop();
    }
}
