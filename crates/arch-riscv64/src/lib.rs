// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! # `klastos-arch-riscv64`
//!
//! Low-level 64-bit RISC-V (`riscv64gc-unknown-none-elf` + RVV 1.0) Supervisor-Mode (`S-mode`)
//! architecture support for KlastOS on **Orange Pi RV2** (`SpacemiT K1`, octa-core X60 `rv64gcv`)
//! and QEMU `riscv64 -machine virt`:
//! - Early S-mode boot assembly (`boot.s`) invoked by OpenSBI / U-Boot (`_start(hart_id, dtb_ptr)`),
//!   enabling Floating-Point (`sstatus.FS`) and RISC-V Vector 1.0 (`sstatus.VS`), installing `stvec`,
//!   zeroing `.bss`, and initializing the 128 KiB kernel stack.
//! - Supervisor Binary Interface ([`sbi`]) wrappers for debug UART console I/O, timer programming,
//!   and clean `SRST` system shutdown.
//! - Trap-safe hardware CSR and RVV 1.0 vector-width (`vlenb`) discovery ([`cpu`]).

#![no_std]
#![deny(missing_docs)]

#[cfg(target_arch = "riscv64")]
core::arch::global_asm!(include_str!("boot.s"));

use core::sync::atomic::{AtomicBool, AtomicPtr, AtomicU8, Ordering};

/// `sstatus` bitmask covering the 2-bit Vector Extension state field (`VS`, bits `[10:9]`).
pub const SSTATUS_VS_MASK: u64 = 0x0600;

/// `sstatus` bitmask covering the 2-bit Floating-Point state field (`FS`, bits `[14:13]`).
pub const SSTATUS_FS_MASK: u64 = 0x6000;

/// Saved S-mode register snapshot pushed onto the kernel stack by `_riscv64_trap_vector`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct ExceptionFrame {
    /// General-purpose registers `x0` through `x31` (`regs[0] == 0`, `regs[2]` == pre-trap `sp`).
    pub regs: [u64; 32],
    /// Supervisor Exception Program Counter (`sepc`).
    pub sepc: u64,
    /// Supervisor Status Register (`sstatus`).
    pub sstatus: u64,
    /// Supervisor Cause Register (`scause`; MSB = interrupt flag).
    pub scause: u64,
    /// Supervisor Trap Value (`stval`: faulting address or instruction bits).
    pub stval: u64,
}

impl ExceptionFrame {
    /// Returns `true` if `scause` indicates an asynchronous interrupt (`bit 63 == 1`).
    #[inline]
    pub const fn is_interrupt(&self) -> bool {
        (self.scause >> 63) != 0
    }

    /// Extracts the low 63-bit exception or interrupt code from `scause`.
    #[inline]
    pub const fn cause_code(&self) -> u64 {
        self.scause & !(1u64 << 63)
    }

    /// Returns a human-readable RISC-V Privileged Architecture cause name.
    pub const fn description(&self) -> &'static str {
        if self.is_interrupt() {
            match self.cause_code() {
                1 => "Supervisor Software Interrupt",
                5 => "Supervisor Timer Interrupt",
                9 => "Supervisor External Interrupt",
                _ => "Supervisor Interrupt",
            }
        } else {
            match self.cause_code() {
                0 => "Instruction Address Misaligned",
                1 => "Instruction Access Fault",
                2 => "Illegal Instruction",
                3 => "Breakpoint",
                4 => "Load Address Misaligned",
                5 => "Load Access Fault",
                6 => "Store/AMO Address Misaligned",
                7 => "Store/AMO Access Fault",
                8 => "Environment Call from U-mode",
                9 => "Environment Call from S-mode",
                12 => "Instruction Page Fault",
                13 => "Load Page Fault",
                15 => "Store/AMO Page Fault",
                _ => "Synchronous Exception",
            }
        }
    }
}

/// Callback signature for board-specific trap diagnostics.
pub type ExceptionHook = fn(&ExceptionFrame);

static EXCEPTION_HOOK: AtomicPtr<()> = AtomicPtr::new(core::ptr::null_mut());
static PROBE_TRAP_ACTIVE: AtomicBool = AtomicBool::new(false);
static PROBE_TRAP_TRIGGERED: AtomicBool = AtomicBool::new(false);

/// Installs a board-level trap diagnostic hook invoked on unhandled S-mode exceptions.
pub fn set_exception_hook(hook: ExceptionHook) {
    EXCEPTION_HOOK.store(hook as *mut (), Ordering::Release);
}

/// Entry point invoked from `_riscv64_trap_vector` in `boot.s` on any S-mode trap.
#[unsafe(no_mangle)]
pub extern "C" fn riscv64_trap_dispatch(frame: &mut ExceptionFrame) {
    // Allow boot-time CSR / RVV capability probes (`vlenb`, `cycle`) to recover cleanly
    // if run on a hart or emulator without that optional extension enabled.
    if PROBE_TRAP_ACTIVE.load(Ordering::Acquire) && !frame.is_interrupt() && frame.cause_code() == 2 {
        PROBE_TRAP_TRIGGERED.store(true, Ordering::Release);
        // Determine whether the faulting instruction at `sepc` is 16-bit RVC or 32-bit standard.
        // SAFETY: `frame.sepc` points to the currently executing kernel `.text` instruction.
        let halfword = unsafe { core::ptr::read_unaligned(frame.sepc as *const u16) };
        let insn_len = if (halfword & 0b11) != 0b11 { 2u64 } else { 4u64 };
        frame.sepc = frame.sepc.wrapping_add(insn_len);
        return;
    }

    let raw = EXCEPTION_HOOK.load(Ordering::Acquire);
    if !raw.is_null() {
        // SAFETY: `raw` was stored exclusively by `set_exception_hook` from a valid `ExceptionHook`.
        let hook: ExceptionHook = unsafe { core::mem::transmute(raw) };
        hook(frame);
    }

    panic!(
        "Unhandled RISC-V S-mode trap: {} (scause={:#018x}) sepc={:#018x} stval={:#018x} sstatus={:#018x}",
        frame.description(),
        frame.scause,
        frame.sepc,
        frame.stval,
        frame.sstatus,
    );
}

/// OpenSBI / RISC-V Supervisor Binary Interface (`ecall`) wrappers.
pub mod sbi {
    use super::{AtomicU8, Ordering};

    /// SBI Debug Console Extension ID (`"DBCN"`, SBI v2.0+).
    pub const EXT_DBCN: usize = 0x4442_434E;
    /// SBI Timer Extension ID (`"TIME"`, SBI v0.2+).
    pub const EXT_TIME: usize = 0x5449_4D45;
    /// SBI System Reset Extension ID (`"SRST"`, SBI v0.3+).
    pub const EXT_SRST: usize = 0x5352_5354;
    /// Legacy SBI v0.1 `sbi_set_timer` extension ID.
    pub const EXT_LEGACY_SET_TIMER: usize = 0x00;
    /// Legacy SBI v0.1 `sbi_console_putchar` extension ID.
    pub const EXT_LEGACY_PUTCHAR: usize = 0x01;
    /// Legacy SBI v0.1 `sbi_console_getchar` extension ID.
    pub const EXT_LEGACY_GETCHAR: usize = 0x02;
    /// Legacy SBI v0.1 `sbi_shutdown` extension ID.
    pub const EXT_LEGACY_SHUTDOWN: usize = 0x08;

    /// `SRST` reset type: complete system shutdown / poweroff.
    pub const SRST_TYPE_SHUTDOWN: u32 = 0;
    /// `SRST` reset type: cold reboot.
    pub const SRST_TYPE_COLD_REBOOT: u32 = 1;
    /// `SRST` reset reason: normal orderly OS shutdown.
    pub const SRST_REASON_NONE: u32 = 0;

    /// Standard two-register (`a0 = error`, `a1 = value`) return structure from an SBI `ecall`.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct SbiRet {
        /// Standard SBI error code (`0` = `SBI_SUCCESS`, negative = error).
        pub error: isize,
        /// Extension-defined return value.
        pub value: isize,
    }

    static DBCN_MODE: AtomicU8 = AtomicU8::new(0); // 0 = unknown, 1 = DBCN supported, 2 = legacy 0x01

    /// Performs a raw RISC-V Supervisor Binary Interface (`ecall`) call into M-mode OpenSBI.
    #[inline(always)]
    pub fn sbi_call(ext: usize, fid: usize, arg0: usize, arg1: usize, arg2: usize) -> SbiRet {
        #[cfg(target_arch = "riscv64")]
        {
            let error: isize;
            let value: isize;
            // SAFETY: Follows the ratified RISC-V SBI calling convention (`a7=EID`, `a6=FID`,
            // `a0..a2=args`, `a0=error`, `a1=value`), preserving all other S-mode registers.
            unsafe {
                core::arch::asm!(
                    "ecall",
                    inlateout("a0") arg0 => error,
                    inlateout("a1") arg1 => value,
                    in("a2") arg2,
                    in("a6") fid,
                    in("a7") ext,
                    options(nostack),
                );
            }
            SbiRet { error, value }
        }
        #[cfg(not(target_arch = "riscv64"))]
        {
            let _ = (ext, fid, arg0, arg1, arg2);
            SbiRet { error: -2, value: 0 }
        }
    }

    /// Writes a single byte to the OpenSBI debug console (`DBCN` `write_byte` with legacy `0x01` fallback).
    #[inline]
    pub fn console_putchar(byte: u8) {
        match DBCN_MODE.load(Ordering::Relaxed) {
            1 => {
                let _ = sbi_call(EXT_DBCN, 2, byte as usize, 0, 0);
            }
            2 => {
                let _ = sbi_call(EXT_LEGACY_PUTCHAR, 0, byte as usize, 0, 0);
            }
            _ => {
                let ret = sbi_call(EXT_DBCN, 2, byte as usize, 0, 0);
                if ret.error == 0 {
                    DBCN_MODE.store(1, Ordering::Relaxed);
                } else {
                    DBCN_MODE.store(2, Ordering::Relaxed);
                    let _ = sbi_call(EXT_LEGACY_PUTCHAR, 0, byte as usize, 0, 0);
                }
            }
        }
    }

    /// Attempts a non-blocking read of one byte from the OpenSBI console (`legacy 0x02`).
    #[inline]
    pub fn console_getchar() -> Option<u8> {
        let ret = sbi_call(EXT_LEGACY_GETCHAR, 0, 0, 0, 0);
        if (0..=255).contains(&ret.error) {
            Some(ret.error as u8)
        } else {
            None
        }
    }

    /// Schedules the next S-mode timer interrupt deadline (`stime_value` in `rdtime` ticks).
    #[inline]
    pub fn set_timer(stime_value: u64) {
        let ret = sbi_call(EXT_TIME, 0, stime_value as usize, 0, 0);
        if ret.error != 0 {
            let _ = sbi_call(EXT_LEGACY_SET_TIMER, 0, stime_value as usize, 0, 0);
        }
    }

    /// Requests an orderly system shutdown or reboot via OpenSBI `SRST` (with legacy `0x08` fallback).
    #[inline]
    pub fn system_reset(reset_type: u32, reset_reason: u32) {
        let _ = sbi_call(
            EXT_SRST,
            0,
            reset_type as usize,
            reset_reason as usize,
            0,
        );
        let _ = sbi_call(EXT_LEGACY_SHUTDOWN, 0, 0, 0, 0);
    }
}

/// Low-level RV64GC + RVV 1.0 barrier, clock, cycle-counter, and vector-capability intrinsics.
pub mod cpu {
    #[cfg_attr(not(target_arch = "riscv64"), allow(unused_imports))]
    use super::{
        AtomicU8, Ordering, PROBE_TRAP_ACTIVE, PROBE_TRAP_TRIGGERED, SSTATUS_VS_MASK, sbi,
    };

    // Only mutated by riscv64-only probe code; silence dead-code on host builds.
    #[cfg_attr(not(target_arch = "riscv64"), allow(dead_code))]
    static CYCLE_CSR_MODE: AtomicU8 = AtomicU8::new(0); // 0 = unprobed, 1 = rdcycle ok, 2 = fallback rdtime

    /// Full I/O and memory ordering fence (`fence iorw, iorw`) across normal RAM and MMIO registers.
    #[inline(always)]
    pub fn fence_iorw() {
        #[cfg(target_arch = "riscv64")]
        // SAFETY: Architectural memory + device I/O ordering fence.
        unsafe {
            core::arch::asm!("fence iorw, iorw", options(nostack, preserves_flags));
        }
        #[cfg(not(target_arch = "riscv64"))]
        core::sync::atomic::fence(Ordering::SeqCst);
    }

    /// Reads the current `sstatus` CSR.
    #[inline(always)]
    pub fn sstatus() -> u64 {
        #[cfg(target_arch = "riscv64")]
        {
            let val: u64;
            // SAFETY: Reading `sstatus` in S-mode is always valid.
            unsafe {
                core::arch::asm!("csrr {val}, sstatus", val = out(reg) val, options(nomem, nostack, preserves_flags));
            }
            val
        }
        #[cfg(not(target_arch = "riscv64"))]
        {
            0
        }
    }

    /// Reads the 64-bit monotonic wall-clock timer CSR (`rdtime`).
    #[inline(always)]
    pub fn rdtime() -> u64 {
        #[cfg(target_arch = "riscv64")]
        {
            let ticks: u64;
            // SAFETY: `rdtime` (`csrr time`) is mandated for S-mode by the RISC-V platform spec / OpenSBI.
            unsafe {
                core::arch::asm!("rdtime {t}", t = out(reg) ticks, options(nomem, nostack, preserves_flags));
            }
            ticks
        }
        #[cfg(not(target_arch = "riscv64"))]
        {
            0
        }
    }

    /// Reads the 64-bit hardware CPU cycle counter (`rdcycle`), falling back safely to `rdtime`
    /// if M-mode firmware restricts `cycle` CSR access.
    #[inline]
    pub fn rdcycle() -> u64 {
        #[cfg(target_arch = "riscv64")]
        {
            match CYCLE_CSR_MODE.load(Ordering::Relaxed) {
                1 => {
                    let cyc: u64;
                    // SAFETY: Previously verified readable without trapping on this hart.
                    unsafe {
                        core::arch::asm!("rdcycle {c}", c = out(reg) cyc, options(nomem, nostack, preserves_flags));
                    }
                    cyc
                }
                2 => rdtime(),
                _ => {
                    PROBE_TRAP_TRIGGERED.store(false, Ordering::Release);
                    PROBE_TRAP_ACTIVE.store(true, Ordering::Release);
                    let mut cyc = 0u64;
                    // SAFETY: Guarded by `PROBE_TRAP_ACTIVE` in `riscv64_trap_dispatch`.
                    unsafe {
                        core::arch::asm!("rdcycle {c}", c = inout(reg) cyc, options(nomem, nostack));
                    }
                    PROBE_TRAP_ACTIVE.store(false, Ordering::Release);
                    if PROBE_TRAP_TRIGGERED.load(Ordering::Acquire) || cyc == 0 {
                        CYCLE_CSR_MODE.store(2, Ordering::Relaxed);
                        rdtime()
                    } else {
                        CYCLE_CSR_MODE.store(1, Ordering::Relaxed);
                        cyc
                    }
                }
            }
        }
        #[cfg(not(target_arch = "riscv64"))]
        {
            0
        }
    }

    /// Probes the active RISC-V Vector 1.0 (`RVV 1.0`) hardware register width (`VLEN`) in bits.
    ///
    /// Returns:
    /// - `256` on **Orange Pi RV2** (`SpacemiT K1` X60 cores) and QEMU `-cpu rv64,v=true,vlen=256`.
    /// - `128` on 128-bit RVV 1.0 cores.
    /// - `0` if the CPU lacks RVV 1.0 or `sstatus.VS` is disabled.
    pub fn probe_rvv_vlen_bits() -> u32 {
        #[cfg(target_arch = "riscv64")]
        {
            if (sstatus() & SSTATUS_VS_MASK) == 0 {
                return 0;
            }
            PROBE_TRAP_TRIGGERED.store(false, Ordering::Release);
            PROBE_TRAP_ACTIVE.store(true, Ordering::Release);
            let mut vlenb = 0usize;
            // SAFETY: CSR `0xC22` is ratified RVV 1.0 `vlenb` (vector register byte length).
            // Guarded by `PROBE_TRAP_ACTIVE` so non-RVV cores recover cleanly and return `0`.
            unsafe {
                core::arch::asm!(
                    "csrr {out}, 0xC22",
                    out = inout(reg) vlenb,
                    options(nomem, nostack),
                );
            }
            PROBE_TRAP_ACTIVE.store(false, Ordering::Release);
            if PROBE_TRAP_TRIGGERED.load(Ordering::Acquire) {
                0
            } else {
                (vlenb as u32).saturating_mul(8)
            }
        }
        #[cfg(not(target_arch = "riscv64"))]
        {
            0
        }
    }

    /// Hints the RISC-V hart to yield briefly while polling cooperative I/O.
    #[inline(always)]
    pub fn idle_hint() {
        core::hint::spin_loop();
    }

    /// Requests an orderly OpenSBI `SRST` system shutdown (causing QEMU `virt` to exit cleanly
    /// and physical PMICs to power down) and parks the hart in `wfi` if power remains active.
    #[inline(always)]
    pub fn park_for_poweroff() -> ! {
        fence_iorw();
        sbi::system_reset(sbi::SRST_TYPE_SHUTDOWN, sbi::SRST_REASON_NONE);
        halt_forever()
    }

    /// Masks supervisor interrupts and halts the RISC-V hart indefinitely in `wfi`.
    #[inline(always)]
    pub fn halt_forever() -> ! {
        #[cfg(target_arch = "riscv64")]
        // SAFETY: Clearing `sstatus.SIE` and spinning on `wfi` parks a halted hart safely.
        unsafe {
            core::arch::asm!("csrci sstatus, 2", options(nomem, nostack));
            loop {
                core::arch::asm!("wfi", options(nomem, nostack));
            }
        }
        #[cfg(not(target_arch = "riscv64"))]
        loop {
            core::hint::spin_loop();
        }
    }
}
