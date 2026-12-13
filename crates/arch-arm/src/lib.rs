// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! # `klastos-arch-arm`
//!
//! Low-level ARMv6K (BCM2835 / ARM1176JZF-S) and ARMv7-A (Cortex-A7) architecture
//! support for KlastOS:
//! - Early boot assembly (`boot.s`) with automatic load-address relocation, VFPv2
//!   activation, `.bss` zeroing, and `VBAR` exception vector installation.
//! - Architectural memory barriers and low-power idle primitives ([`cpu`]).
//! - Structured CPU exception frame reporting ([`ExceptionFrame`]).

#![no_std]
#![deny(missing_docs)]

#[cfg(target_arch = "arm")]
core::arch::global_asm!(include_str!("boot.s"), options(raw));

use core::fmt;
use core::sync::atomic::{AtomicPtr, Ordering};

/// Classification of 32-bit ARM CPU exceptions routed from `_exception_vectors`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum ExceptionKind {
    /// Undefined instruction trap (e.g., illegal opcode or disabled coprocessor).
    UndefinedInstruction = 1,
    /// Supervisor Call (`SVC`).
    SupervisorCall = 2,
    /// Instruction fetch abort.
    PrefetchAbort = 3,
    /// Data memory access abort.
    DataAbort = 4,
    /// Reserved vector slot.
    Reserved = 5,
    /// Normal interrupt request (`IRQ`).
    Irq = 6,
    /// Fast interrupt request (`FIQ`).
    Fiq = 7,
}

impl ExceptionKind {
    const fn from_raw(raw: u32) -> Self {
        match raw {
            1 => Self::UndefinedInstruction,
            2 => Self::SupervisorCall,
            3 => Self::PrefetchAbort,
            4 => Self::DataAbort,
            6 => Self::Irq,
            7 => Self::Fiq,
            _ => Self::Reserved,
        }
    }
}

impl fmt::Display for ExceptionKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UndefinedInstruction => f.write_str("Undefined Instruction"),
            Self::SupervisorCall => f.write_str("Supervisor Call (SVC)"),
            Self::PrefetchAbort => f.write_str("Prefetch Abort"),
            Self::DataAbort => f.write_str("Data Abort"),
            Self::Reserved => f.write_str("Reserved Vector"),
            Self::Irq => f.write_str("IRQ"),
            Self::Fiq => f.write_str("FIQ"),
        }
    }
}

/// Saved register snapshot pushed by `EXCEPTION_STUB` in `boot.s`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct ExceptionFrame {
    /// General-purpose registers `r0` through `r12` at exception entry.
    pub regs: [u32; 13],
    /// CP15 Data Fault Address Register (`DFAR`).
    pub dfar: u32,
    /// CP15 Data Fault Status Register (`DFSR`).
    pub dfsr: u32,
    /// Raw discriminant corresponding to [`ExceptionKind`].
    pub kind_raw: u32,
    /// Saved Program Status Register (`SPSR`) of the interrupted mode.
    pub spsr: u32,
    /// Faulting program counter / adjusted link register.
    pub pc: u32,
}

impl ExceptionFrame {
    /// Decodes the typed [`ExceptionKind`] for this trap frame.
    pub const fn kind(&self) -> ExceptionKind {
        ExceptionKind::from_raw(self.kind_raw)
    }
}

/// Callback signature for board-specific exception diagnostics or IRQ dispatch.
pub type ExceptionHook = fn(&ExceptionFrame);

static EXCEPTION_HOOK: AtomicPtr<()> = AtomicPtr::new(core::ptr::null_mut());

/// Installs a board-level exception/interrupt callback invoked on CPU traps.
pub fn set_exception_hook(hook: ExceptionHook) {
    EXCEPTION_HOOK.store(hook as *mut (), Ordering::Release);
}

/// Entry point invoked from `boot.s` whenever an ARM exception vector fires.
#[unsafe(no_mangle)]
pub extern "C" fn arm_exception_dispatch(frame: &ExceptionFrame) {
    let raw = EXCEPTION_HOOK.load(Ordering::Acquire);
    if !raw.is_null() {
        // SAFETY: `raw` was stored esclusivamente by `set_exception_hook` from a valid `ExceptionHook` fn ptr.
        let hook: ExceptionHook = unsafe { core::mem::transmute(raw) };
        hook(frame);
    }
    panic!(
        "Unhandled ARM exception: {} at PC={:#010x} SPSR={:#010x} DFSR={:#010x} DFAR={:#010x}",
        frame.kind(),
        frame.pc,
        frame.spsr,
        frame.dfsr,
        frame.dfar,
    );
}

/// Low-level ARMv6K / ARMv7-A CPU barrier and power-state intrinsics.
pub mod cpu {
    /// Issues an architectural Data Memory Barrier (`DMB`), required by BCM2835
    /// whenever software switches between distinct peripheral MMIO blocks.
    #[inline(always)]
    pub fn dmb() {
        #[cfg(target_arch = "arm")]
        // SAFETY: CP15 c7,c10,5 is the architectural ARMv6 Data Memory Barrier (also valid on ARMv7).
        unsafe {
            core::arch::asm!(
                "mcr p15, 0, {zero}, c7, c10, 5",
                zero = in(reg) 0u32,
                options(nostack, preserves_flags),
            );
        }
        #[cfg(not(target_arch = "arm"))]
        core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
    }

    /// Issues an architectural Data Synchronization Barrier (`DSB`).
    #[inline(always)]
    pub fn dsb() {
        #[cfg(target_arch = "arm")]
        // SAFETY: CP15 c7,c10,4 is the architectural ARMv6 Data Synchronization Barrier.
        unsafe {
            core::arch::asm!(
                "mcr p15, 0, {zero}, c7, c10, 4",
                zero = in(reg) 0u32,
                options(nostack, preserves_flags),
            );
        }
        #[cfg(not(target_arch = "arm"))]
        core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
    }

    /// Hints the ARM core to yield briefly while waiting for events or UART input.
    #[inline(always)]
    pub fn idle_hint() {
        core::hint::spin_loop();
    }

    /// Cleanly flushes barriers, masks interrupts, and parks the ARMv6/ARMv7 core in a
    /// low-power `WFI`/`WFE` halt loop after an orderly OS `shutdown` / `poweroff`.
    #[inline(always)]
    pub fn park_for_poweroff() -> ! {
        dsb();
        #[cfg(target_arch = "arm")]
        // SAFETY: Masking IRQ/FIQ and issuing architectural ARMv6 Wait-For-Interrupt + `wfe`
        // safely parks the CPU in minimal-power idle state until power is unplugged.
        unsafe {
            core::arch::asm!("cpsid if", options(nomem, nostack));
            loop {
                core::arch::asm!(
                    "mcr p15, 0, {zero}, c7, c0, 4",
                    "wfe",
                    zero = in(reg) 0u32,
                    options(nomem, nostack),
                );
            }
        }
        #[cfg(not(target_arch = "arm"))]
        loop {
            core::hint::spin_loop();
        }
    }

    /// Masks interrupts and halts the processor core indefinitely in low-power wait (`WFE`).
    #[inline(always)]
    pub fn halt_forever() -> ! {
        #[cfg(target_arch = "arm")]
        // SAFETY: Disabling interrupts and executing `wfe` in an infinite loop safely parks a crashed core.
        unsafe {
            core::arch::asm!("cpsid if", options(nomem, nostack));
            loop {
                core::arch::asm!("wfe", options(nomem, nostack));
            }
        }
        #[cfg(not(target_arch = "arm"))]
        loop {
            core::hint::spin_loop();
        }
    }
}
