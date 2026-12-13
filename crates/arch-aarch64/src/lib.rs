// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! # `klastos-arch-aarch64`
//!
//! Low-level ARMv8-A (`aarch64-unknown-none`) architecture support for KlastOS
//! on Cortex-A53 (Raspberry Pi Zero 2 W / Raspberry Pi 3B+ / BCM2837):
//! - Early boot assembly (`boot.s`) with secondary core parking (`wfe`), EL3/EL2 -> EL1
//!   transition, NEON/FP activation, `.bss` zeroing, stack setup, and `VBAR_EL1` vectors.
//! - Architectural memory barriers and low-power idle primitives ([`cpu`]).
//! - Structured EL1 CPU exception frame reporting ([`ExceptionFrame`]).

#![no_std]
#![deny(missing_docs)]

#[cfg(target_arch = "aarch64")]
core::arch::global_asm!(include_str!("boot.s"));

use core::fmt;
use core::sync::atomic::{AtomicPtr, Ordering};

/// Classification of AArch64 EL1 vector table slots (`0..16`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExceptionKind {
    /// Synchronous exception (Data/Instruction Abort, Alignment, SVC, Undefined).
    Synchronous,
    /// Normal interrupt request (`IRQ`).
    Irq,
    /// Fast interrupt request (`FIQ`).
    Fiq,
    /// Asynchronous System Error (`SError`).
    SError,
}

impl ExceptionKind {
    /// Decodes the exception type from the raw 0..15 vector slot index.
    pub const fn from_slot(slot: u64) -> Self {
        match slot & 0x3 {
            0 => Self::Synchronous,
            1 => Self::Irq,
            2 => Self::Fiq,
            _ => Self::SError,
        }
    }
}

impl fmt::Display for ExceptionKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Synchronous => f.write_str("Synchronous Exception"),
            Self::Irq => f.write_str("IRQ"),
            Self::Fiq => f.write_str("FIQ"),
            Self::SError => f.write_str("SError"),
        }
    }
}

/// Saved register snapshot pushed by `_aarch64_exc_common` in `boot.s`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct ExceptionFrame {
    /// General-purpose registers `x0` through `x30` at exception entry.
    pub regs: [u64; 31],
    /// Raw vector table slot index (`0..15`).
    pub kind_raw: u64,
    /// Exception Syndrome Register (`ESR_EL1`).
    pub esr_el1: u64,
    /// Exception Link Register / faulting PC (`ELR_EL1`).
    pub elr_el1: u64,
    /// Saved Program Status Register (`SPSR_EL1`).
    pub spsr_el1: u64,
    /// Fault Address Register (`FAR_EL1`).
    pub far_el1: u64,
}

impl ExceptionFrame {
    /// Decodes the typed [`ExceptionKind`] for this trap frame.
    pub const fn kind(&self) -> ExceptionKind {
        ExceptionKind::from_slot(self.kind_raw)
    }

    /// Extracts the 6-bit Exception Class (`EC`, bits `[31:26]`) from `ESR_EL1`.
    pub const fn exception_class(&self) -> u8 {
        ((self.esr_el1 >> 26) & 0x3F) as u8
    }
}

/// Callback signature for board-specific exception diagnostics or IRQ dispatch.
pub type ExceptionHook = fn(&ExceptionFrame);

static EXCEPTION_HOOK: AtomicPtr<()> = AtomicPtr::new(core::ptr::null_mut());

/// Installs a board-level exception/interrupt callback invoked on EL1 CPU traps.
pub fn set_exception_hook(hook: ExceptionHook) {
    EXCEPTION_HOOK.store(hook as *mut (), Ordering::Release);
}

/// Entry point invoked from `boot.s` whenever an AArch64 EL1 exception vector fires.
#[unsafe(no_mangle)]
pub extern "C" fn aarch64_exception_dispatch(frame: &ExceptionFrame) {
    let raw = EXCEPTION_HOOK.load(Ordering::Acquire);
    if !raw.is_null() {
        // SAFETY: `raw` was stored exclusively by `set_exception_hook` from a valid `ExceptionHook` fn ptr.
        let hook: ExceptionHook = unsafe { core::mem::transmute(raw) };
        hook(frame);
    }
    panic!(
        "Unhandled AArch64 exception: {} (slot {}, EC={:#04x}) ELR={:#018x} ESR={:#018x} FAR={:#018x} SPSR={:#018x}",
        frame.kind(),
        frame.kind_raw,
        frame.exception_class(),
        frame.elr_el1,
        frame.esr_el1,
        frame.far_el1,
        frame.spsr_el1,
    );
}

/// Low-level ARMv8-A (AArch64) CPU barrier and power-state intrinsics.
pub mod cpu {
    /// Issues a full-system Data Memory Barrier (`dmb sy`).
    #[inline(always)]
    pub fn dmb() {
        #[cfg(target_arch = "aarch64")]
        // SAFETY: `dmb sy` is an architectural memory ordering barrier with no side effects on safety.
        unsafe {
            core::arch::asm!("dmb sy", options(nostack, preserves_flags));
        }
        #[cfg(not(target_arch = "aarch64"))]
        core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
    }

    /// Issues a full-system Data Synchronization Barrier (`dsb sy`).
    #[inline(always)]
    pub fn dsb() {
        #[cfg(target_arch = "aarch64")]
        // SAFETY: `dsb sy` is an architectural synchronization barrier.
        unsafe {
            core::arch::asm!("dsb sy", options(nostack, preserves_flags));
        }
        #[cfg(not(target_arch = "aarch64"))]
        core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
    }

    /// Issues an Instruction Synchronization Barrier (`isb`).
    #[inline(always)]
    pub fn isb() {
        #[cfg(target_arch = "aarch64")]
        // SAFETY: `isb` flushes the processor instruction pipeline safely.
        unsafe {
            core::arch::asm!("isb", options(nostack, preserves_flags));
        }
    }

    /// Reads the current Exception Level (`0..=3`).
    #[inline(always)]
    pub fn current_el() -> u8 {
        #[cfg(target_arch = "aarch64")]
        {
            let el: u64;
            // SAFETY: `CurrentEL` is readable at EL1, EL2, and EL3.
            unsafe {
                core::arch::asm!("mrs {el}, CurrentEL", el = out(reg) el, options(nomem, nostack, preserves_flags));
            }
            ((el >> 2) & 0x3) as u8
        }
        #[cfg(not(target_arch = "aarch64"))]
        {
            1
        }
    }

    /// Hints the Cortex-A53 core to yield briefly while waiting for events or UART input.
    #[inline(always)]
    pub fn idle_hint() {
        core::hint::spin_loop();
    }

    /// Cleanly flushes barriers, masks interrupts, and parks the Cortex-A53 core in a
    /// low-power `wfi`/`wfe` halt loop after an orderly OS `shutdown` / `poweroff`.
    #[inline(always)]
    pub fn park_for_poweroff() -> ! {
        dsb();
        #[cfg(target_arch = "aarch64")]
        // SAFETY: Masking DAIF and entering `wfi`/`wfe` parks the core in low-power standby
        // on both physical BCM2837 silicon and QEMU AArch64 emulation.
        unsafe {
            core::arch::asm!("msr daifset, #0xf", options(nomem, nostack));
            loop {
                core::arch::asm!("wfi", "wfe", options(nomem, nostack));
            }
        }
        #[cfg(not(target_arch = "aarch64"))]
        loop {
            core::hint::spin_loop();
        }
    }

    /// Masks interrupts and halts the processor core indefinitely in low-power wait (`wfe`).
    #[inline(always)]
    pub fn halt_forever() -> ! {
        #[cfg(target_arch = "aarch64")]
        // SAFETY: Masking DAIF and spinning in `wfe` safely parks a crashed or halted core.
        unsafe {
            core::arch::asm!("msr daifset, #0xf", options(nomem, nostack));
            loop {
                core::arch::asm!("wfe", options(nomem, nostack));
            }
        }
        #[cfg(not(target_arch = "aarch64"))]
        loop {
            core::hint::spin_loop();
        }
    }
}
