// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! # `klastos-arch-x86_64`
//!
//! Low-level x86-64 (Long Mode) architecture support for KlastOS on classic BIOS PCs
//! (e.g. Lenovo ThinkPad T61) and `qemu-system-x86_64`, entered via the Limine boot
//! protocol already in 64-bit long mode with paging enabled:
//! - [`port`]: `in`/`out` port I/O primitives
//! - [`interrupts`]: flat GDT, 256-entry IDT, remapped 8259 PIC, IRQ dispatch, and the
//!   PS/2 scancode ring buffer fed by IRQ1
//! - [`pit`]: 8254 PIT channel-0 system tick (IRQ0)
//! - [`cpu`]: `hlt` idle, halt, RDTSC, exception hook, and `park_for_poweroff`
//! - [`acpi`]: RSDP/FADT parsing and ACPI S5 power-off (with QEMU/Bochs port fallbacks)

#![no_std]
#![deny(missing_docs)]

#[cfg(target_arch = "x86_64")]
core::arch::global_asm!(include_str!("interrupts.s"));

use core::sync::atomic::AtomicPtr;

/// x86 port I/O primitives (`in`/`out` and friends).
pub mod port {
    /// Reads one byte from I/O `port`.
    #[cfg(target_arch = "x86_64")]
    #[inline(always)]
    pub fn inb(port: u16) -> u8 {
        let v: u8;
        // SAFETY: plain port read, no side effects beyond the device register.
        unsafe {
            core::arch::asm!("in al, dx", out("al") v, in("dx") port, options(nomem, nostack, preserves_flags));
        }
        v
    }

    /// Reads one byte from I/O `port` (host-check stub).
    #[cfg(not(target_arch = "x86_64"))]
    #[inline(always)]
    pub fn inb(_port: u16) -> u8 {
        0
    }

    /// Writes one byte `val` to I/O `port`.
    #[cfg(target_arch = "x86_64")]
    #[inline(always)]
    pub fn outb(port: u16, val: u8) {
        // SAFETY: plain port write.
        unsafe {
            core::arch::asm!("out dx, al", in("dx") port, in("al") val, options(nomem, nostack, preserves_flags));
        }
    }

    /// Writes one byte `val` to I/O `port` (host-check stub).
    #[cfg(not(target_arch = "x86_64"))]
    #[inline(always)]
    pub fn outb(_port: u16, _val: u8) {}

    /// Reads a 16-bit word from I/O `port`.
    #[cfg(target_arch = "x86_64")]
    #[inline(always)]
    pub fn inw(port: u16) -> u16 {
        let v: u16;
        unsafe {
            core::arch::asm!("in ax, dx", out("ax") v, in("dx") port, options(nomem, nostack, preserves_flags));
        }
        v
    }

    /// Reads a 16-bit word from I/O `port` (host-check stub).
    #[cfg(not(target_arch = "x86_64"))]
    #[inline(always)]
    pub fn inw(_port: u16) -> u16 {
        0
    }

    /// Writes a 16-bit word `val` to I/O `port`.
    #[cfg(target_arch = "x86_64")]
    #[inline(always)]
    pub fn outw(port: u16, val: u16) {
        unsafe {
            core::arch::asm!("out dx, ax", in("dx") port, in("ax") val, options(nomem, nostack, preserves_flags));
        }
    }

    /// Writes a 16-bit word `val` to I/O `port` (host-check stub).
    #[cfg(not(target_arch = "x86_64"))]
    #[inline(always)]
    pub fn outw(_port: u16, _val: u16) {}

    /// Reads a 32-bit dword from I/O `port`.
    #[cfg(target_arch = "x86_64")]
    #[inline(always)]
    pub fn inl(port: u16) -> u32 {
        let v: u32;
        unsafe {
            core::arch::asm!("in eax, dx", out("eax") v, in("dx") port, options(nomem, nostack, preserves_flags));
        }
        v
    }

    /// Reads a 32-bit dword from I/O `port` (host-check stub).
    #[cfg(not(target_arch = "x86_64"))]
    #[inline(always)]
    pub fn inl(_port: u16) -> u32 {
        0
    }

    /// Writes a 32-bit dword `val` to I/O `port`.
    #[cfg(target_arch = "x86_64")]
    #[inline(always)]
    pub fn outl(port: u16, val: u32) {
        unsafe {
            core::arch::asm!("out dx, eax", in("dx") port, in("eax") val, options(nomem, nostack, preserves_flags));
        }
    }

    /// Writes a 32-bit dword `val` to I/O `port` (host-check stub).
    #[cfg(not(target_arch = "x86_64"))]
    #[inline(always)]
    pub fn outl(_port: u16, _val: u32) {}

    /// Short I/O delay via an unused port write (port `0x80` POST code).
    #[inline(always)]
    pub fn io_wait() {
        outb(0x80, 0);
    }
}

/// GDT/IDT/PIC setup, interrupt control, and the IRQ1 scancode ring buffer.
pub mod interrupts {
    #[cfg(target_arch = "x86_64")]
    use super::port::inb;
    use super::port::{io_wait, outb};
    use core::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

    /// Monotonic PIT tick counter, incremented by the IRQ0 handler.
    pub static PIT_TICKS: AtomicU64 = AtomicU64::new(0);

    const KBD_CAP: usize = 512;
    static mut KBD_RING: [u8; KBD_CAP] = [0; KBD_CAP];
    static KBD_HEAD: AtomicUsize = AtomicUsize::new(0);
    static KBD_TAIL: AtomicUsize = AtomicUsize::new(0);

    #[cfg(target_arch = "x86_64")]
    unsafe extern "C" {
        static exc_stub_table: [u64; 32];
        static irq_stub_table: [u64; 16];
        static spurious_stub_addr: [u64; 1];
    }

    #[cfg(target_arch = "x86_64")]
    #[derive(Clone, Copy)]
    #[repr(C, packed)]
    struct IdtEntry {
        off_lo: u16,
        sel: u16,
        ist: u8,
        flags: u8,
        off_mid: u16,
        off_hi: u32,
        zero: u32,
    }

    #[cfg(target_arch = "x86_64")]
    impl IdtEntry {
        const ZERO: Self = Self {
            off_lo: 0,
            sel: 0,
            ist: 0,
            flags: 0,
            off_mid: 0,
            off_hi: 0,
            zero: 0,
        };
    }

    #[cfg(target_arch = "x86_64")]
    #[derive(Clone, Copy)]
    #[repr(C, packed)]
    struct GdtEntry {
        limit_lo: u16,
        base_lo: u16,
        base_mid: u8,
        access: u8,
        gran: u8,
        base_hi: u8,
    }

    #[cfg(target_arch = "x86_64")]
    impl GdtEntry {
        const NULL: Self = Self {
            limit_lo: 0,
            base_lo: 0,
            base_mid: 0,
            access: 0,
            gran: 0,
            base_hi: 0,
        };
        /// 64-bit kernel code segment (L=1, D=0, present, ring 0, executable).
        const CODE64: Self = Self {
            limit_lo: 0xFFFF,
            base_lo: 0,
            base_mid: 0,
            access: 0x9A,
            gran: 0xAF,
            base_hi: 0,
        };
        /// 64-bit kernel data segment (present, ring 0, writable).
        const DATA64: Self = Self {
            limit_lo: 0xFFFF,
            base_lo: 0,
            base_mid: 0,
            access: 0x92,
            gran: 0xCF,
            base_hi: 0,
        };
    }

    #[cfg(target_arch = "x86_64")]
    #[repr(C, packed)]
    struct Gdtr {
        limit: u16,
        base: u64,
    }

    #[cfg(target_arch = "x86_64")]
    #[repr(C, packed)]
    struct Idtr {
        limit: u16,
        base: u64,
    }

    #[cfg(target_arch = "x86_64")]
    static mut GDT: [GdtEntry; 3] = [GdtEntry::NULL, GdtEntry::CODE64, GdtEntry::DATA64];
    #[cfg(target_arch = "x86_64")]
    static mut IDT: [IdtEntry; 256] = [IdtEntry::ZERO; 256];

    #[cfg(target_arch = "x86_64")]
    unsafe fn set_idt_entry(slot: usize, addr: u64, flags: u8) {
        let idt = &raw mut IDT as *mut IdtEntry;
        let entry = unsafe { &mut *idt.add(slot) };
        entry.off_lo = addr as u16;
        entry.sel = 0x08;
        entry.ist = 0;
        entry.flags = flags;
        entry.off_mid = (addr >> 16) as u16;
        entry.off_hi = (addr >> 32) as u32;
        entry.zero = 0;
    }

    /// Remaps the 8259 PIC to vectors `0x20..=0x2F` and unmasks IRQ0 (PIT), IRQ1 (keyboard),
    /// and IRQ2 (cascade).
    pub fn remap_pic() {
        outb(0x20, 0x11);
        io_wait();
        outb(0xA0, 0x11);
        io_wait();
        outb(0x21, 0x20);
        io_wait();
        outb(0xA1, 0x28);
        io_wait();
        outb(0x21, 0x04);
        io_wait();
        outb(0xA1, 0x02);
        io_wait();
        outb(0x21, 0x01);
        io_wait();
        outb(0xA1, 0x01);
        io_wait();
        // Unmask IRQ0, IRQ1, IRQ2 only.
        outb(0x21, 0xF8);
        outb(0xA1, 0xFF);
    }

    /// Loads the flat GDT (code selector `0x08`, data selector `0x10`) and the 256-entry
    /// IDT, remaps the PIC, and enables interrupts.
    pub fn init() {
        #[cfg(target_arch = "x86_64")]
        unsafe {
            let gdtr = Gdtr {
                limit: (core::mem::size_of::<[GdtEntry; 3]>() - 1) as u16,
                base: (&raw mut GDT) as u64,
            };
            core::arch::asm!("lgdt [{}]", in(reg) &gdtr, options(nostack));
            // Reload data segments and 64-bit far-return (`retfq`) into kernel CS `0x08`.
            core::arch::asm!(
                "mov ax, 0x10",
                "mov ds, ax",
                "mov es, ax",
                "mov ss, ax",
                "mov fs, ax",
                "mov gs, ax",
                "push 0x08",
                "lea rax, [rip + 2f]",
                "push rax",
                "retfq",
                "2:",
                out("rax") _,
            );

            for (v, &addr) in exc_stub_table.iter().enumerate() {
                set_idt_entry(v, addr, 0x8E);
            }
            for (i, &addr) in irq_stub_table.iter().enumerate() {
                set_idt_entry(32 + i, addr, 0x8E);
            }
            for v in 48..256usize {
                set_idt_entry(v, spurious_stub_addr[0], 0x8E);
            }
            let idtr = Idtr {
                limit: (core::mem::size_of::<[IdtEntry; 256]>() - 1) as u16,
                base: (&raw mut IDT) as u64,
            };
            core::arch::asm!("lidt [{}]", in(reg) &idtr, options(nostack));
        }
        remap_pic();
        irq_enable();
    }

    /// Enables maskable interrupts (`sti`).
    pub fn irq_enable() {
        #[cfg(target_arch = "x86_64")]
        unsafe {
            core::arch::asm!("sti", options(nostack));
        }
    }

    /// Disables maskable interrupts (`cli`).
    pub fn irq_disable() {
        #[cfg(target_arch = "x86_64")]
        unsafe {
            core::arch::asm!("cli", options(nostack));
        }
    }

    /// Pushes a raw scancode into the IRQ1 ring buffer (called from the IRQ handler).
    pub fn push_scancode(sc: u8) {
        let head = KBD_HEAD.load(Ordering::Relaxed);
        let tail = KBD_TAIL.load(Ordering::Acquire);
        let next = (head + 1) % KBD_CAP;
        if next != tail {
            // SAFETY: single-core; head/tail atomics make this a valid SPSC ring.
            unsafe {
                let ring = &raw mut KBD_RING as *mut u8;
                ring.add(head).write(sc);
            }
            KBD_HEAD.store(next, Ordering::Release);
        }
    }

    /// Pops the oldest raw PS/2 scancode from the ring buffer, if any.
    pub fn pop_scancode() -> Option<u8> {
        let tail = KBD_TAIL.load(Ordering::Relaxed);
        let head = KBD_HEAD.load(Ordering::Acquire);
        if tail == head {
            return None;
        }
        // SAFETY: single-core SPSC ring; the byte at `tail` was published by the producer.
        let sc = unsafe {
            let ring = &raw const KBD_RING as *const u8;
            ring.add(tail).read()
        };
        KBD_TAIL.store((tail + 1) % KBD_CAP, Ordering::Release);
        Some(sc)
    }

    /// Exception dispatcher invoked by `exc_common` in `interrupts.s`.
    ///
    /// # Safety
    ///
    /// `frame` must point to the 18+ `u64` saved-register + exception stack frame laid
    /// out by `exc_common` (`[frame + 15]` = vector, `[frame + 16]` = error code,
    /// `[frame + 17]` = faulting RIP).
    #[cfg(target_arch = "x86_64")]
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn exception_dispatch(vector: u64, frame: *const u64) {
        let error_code = unsafe { frame.add(16).read() };
        let rip = unsafe { frame.add(17).read() };
        if let Some(hook) = crate::cpu::exception_hook() {
            hook(vector, rip, error_code);
        }
        crate::cpu::halt_forever();
    }

    /// IRQ dispatcher invoked by `irq_common` in `interrupts.s`.
    #[cfg(target_arch = "x86_64")]
    #[unsafe(no_mangle)]
    pub extern "C" fn irq_dispatch(vector: u64, _frame: *const u64) {
        // Guard against 8259 PIC spurious IRQ7 (vector 39) and spurious IRQ15 (vector 47)
        // by inspecting the PIC In-Service Register (OCW3 = 0x0B) bit 7.
        if vector == 39 {
            outb(0x20, 0x0B);
            if inb(0x20) & 0x80 == 0 {
                return;
            }
        } else if vector == 47 {
            outb(0xA0, 0x0B);
            if inb(0xA0) & 0x80 == 0 {
                // Slave spurious IRQ15 still asserted master cascade line IRQ2.
                outb(0x20, 0x20);
                return;
            }
        }

        match vector {
            32 => {
                PIT_TICKS.fetch_add(1, Ordering::Relaxed);
            }
            33 => {
                let sc = inb(0x60);
                push_scancode(sc);
            }
            _ => {}
        }
        // EOI: slave first for IRQs 8..15, then master.
        if vector >= 40 {
            outb(0xA0, 0x20);
        }
        outb(0x20, 0x20);
    }
}

/// 8254 PIT channel-0 system tick (IRQ0) used as the KlastOS [`klastos_hal::ClockSource`].
pub mod pit {
    use super::interrupts::PIT_TICKS;
    use super::port::outb;
    use core::sync::atomic::Ordering;

    /// PIT input clock in Hz (14.31818 MHz crystal).
    pub const PIT_BASE_HZ: u32 = 1_193_182;

    /// Programs PIT channel 0 in mode 3 (square wave) at `hz` (e.g. 1000 Hz).
    pub fn init(hz: u32) {
        let hz = hz.max(1);
        let divisor = (PIT_BASE_HZ / hz).clamp(1, 65535);
        outb(0x43, 0x36); // channel 0, lobyte/hibyte, mode 3
        outb(0x40, divisor as u8);
        outb(0x40, (divisor >> 8) as u8);
    }

    /// Current monotonic PIT tick count.
    pub fn ticks() -> u64 {
        PIT_TICKS.load(Ordering::Relaxed)
    }
}

/// CPU control primitives mirroring the other `klastos-arch-*` crates.
pub mod cpu {
    use core::sync::atomic::{AtomicPtr, Ordering};

    /// Diagnostic hook invoked on CPU exceptions before halting: `(vector, rip, error_code)`.
    pub type ExceptionHook = fn(vector: u64, rip: u64, error_code: u64);

    static HOOK: AtomicPtr<()> = AtomicPtr::new(core::ptr::null_mut());

    /// Installs the exception diagnostic hook (called from `exception_dispatch`).
    pub fn set_exception_hook(hook: ExceptionHook) {
        HOOK.store(hook as *mut (), Ordering::Release);
    }

    /// Returns the installed exception hook, if any.
    pub fn exception_hook() -> Option<ExceptionHook> {
        let p = HOOK.load(Ordering::Acquire);
        if p.is_null() { None } else { Some(unsafe { core::mem::transmute::<*mut (), ExceptionHook>(p) }) }
    }

    /// Low-power idle hint (`hlt`).
    pub fn idle_hint() {
        #[cfg(target_arch = "x86_64")]
        unsafe {
            core::arch::asm!("hlt", options(nostack));
        }
        #[cfg(not(target_arch = "x86_64"))]
        core::hint::spin_loop();
    }

    /// Halts the CPU forever (`cli; hlt` loop) — used by the panic handler.
    pub fn halt_forever() -> ! {
        super::interrupts::irq_disable();
        loop {
            idle_hint();
        }
    }

    /// Parks the CPU after an orderly shutdown, attempting a real power-off first
    /// (ACPI S5, then QEMU/Bochs exit ports).
    pub fn park_for_poweroff() -> ! {
        crate::acpi::poweroff();
    }

    /// Reads the 64-bit timestamp counter.
    pub fn rdtsc() -> u64 {
        #[cfg(target_arch = "x86_64")]
        {
            let lo: u32;
            let hi: u32;
            unsafe {
                core::arch::asm!("rdtsc", out("eax") lo, out("edx") hi, options(nomem, nostack));
            }
            ((hi as u64) << 32) | lo as u64
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            0
        }
    }

    /// Always ring 0 on x86-64 long mode (returned for banner parity with other archs).
    pub fn current_el() -> u8 {
        0
    }
}

/// ACPI RSDP/FADT/DSDT parsing and S5 power-off, with QEMU/Bochs port fallbacks.
pub mod acpi {
    use super::cpu;
    use super::port::{inw, outw};
    use core::sync::atomic::{AtomicU64, Ordering};

    static RSDP_ADDR: AtomicU64 = AtomicU64::new(0);
    static HHDM_OFFSET: AtomicU64 = AtomicU64::new(0);

    /// Records the RSDP address (physical or HHDM-mapped, depending on Limine base
    /// revision) and the higher-half direct map offset so ACPI tables can be read.
    pub fn init(rsdp_addr: u64, hhdm_offset: u64) {
        RSDP_ADDR.store(rsdp_addr, Ordering::Release);
        HHDM_OFFSET.store(hhdm_offset, Ordering::Release);
    }

    /// Parses an AML byte expression (ZeroOp `0x00`, OneOp `0x01`, BytePrefix `0x0A`,
    /// WordPrefix `0x0B`, DWordPrefix `0x0C`) returning `(value_low_u8, bytes_consumed)`.
    fn parse_aml_int_u8(bytes: &[u8]) -> Option<(u8, usize)> {
        let op = *bytes.first()?;
        match op {
            0x00 => Some((0, 1)),
            0x01 => Some((1, 1)),
            0xFF => Some((0xFF, 1)),
            0x0A => Some((*bytes.get(1)?, 2)),
            0x0B => {
                let _hi = *bytes.get(2)?;
                Some((*bytes.get(1)?, 3))
            }
            0x0C => {
                let _b3 = *bytes.get(4)?;
                Some((*bytes.get(1)?, 5))
            }
            _ => None,
        }
    }

    /// Scans DSDT AML bytecode for `Name (_S5_, Package (...) { SLP_TYPa, SLP_TYPb, ... })`
    /// (with or without a leading root `\` prefix) and returns `(slp_typa, slp_typb)`.
    ///
    /// Needed for real hardware such as the Lenovo ThinkPad T61 (Intel ICH8M) and QEMU Q35
    /// (ICH9), where `SLP_TYP` for `S5` is `7` rather than PIIX4's `0`.
    pub fn parse_s5_aml(aml: &[u8]) -> Option<(u8, u8)> {
        let mut i = 0usize;
        while i + 7 <= aml.len() {
            // Match `NameOp (0x08) ['\\'] "_S5_"`
            let pkg_pos = if aml[i] == 0x08 && aml.get(i + 1..i + 5) == Some(b"_S5_") {
                Some(i + 5)
            } else if aml[i] == 0x08
                && aml.get(i + 1) == Some(&b'\\')
                && aml.get(i + 2..i + 6) == Some(b"_S5_")
            {
                Some(i + 6)
            } else {
                None
            };

            if let Some(p) = pkg_pos
                && aml.get(p) == Some(&0x12)
                && let Some(&pkg_lead) = aml.get(p + 1)
            {
                // AML PkgLength: bits 7:6 encode the count of additional length bytes (0..=3).
                let pkg_len_bytes = 1 + ((pkg_lead >> 6) as usize);
                // After PackageOp (1) + PkgLength (pkg_len_bytes) + NumElements (1):
                let elem0_off = p + 1 + pkg_len_bytes + 1;
                if let Some(&num_elems) = aml.get(elem0_off - 1)
                    && num_elems >= 1
                    && let Some((typa, used_a)) = aml.get(elem0_off..).and_then(parse_aml_int_u8)
                {
                    let typb = if num_elems >= 2 {
                        aml.get(elem0_off + used_a..)
                            .and_then(parse_aml_int_u8)
                            .map_or(typa, |(b, _)| b)
                    } else {
                        typa
                    };
                    return Some((typa & 0x07, typb & 0x07));
                }
            }
            i += 1;
        }
        None
    }

    #[cfg(target_arch = "x86_64")]
    #[inline]
    fn to_virt(addr: u64, hhdm: u64) -> *const u8 {
        if hhdm != 0 && addr < hhdm {
            (hhdm.wrapping_add(addr)) as *const u8
        } else {
            addr as *const u8
        }
    }

    #[cfg(target_arch = "x86_64")]
    unsafe fn read_u32_unaligned(p: *const u8, off: usize) -> u32 {
        unsafe { core::ptr::read_unaligned(p.add(off) as *const u32) }
    }

    #[cfg(target_arch = "x86_64")]
    unsafe fn read_u64_unaligned(p: *const u8, off: usize) -> u64 {
        unsafe { core::ptr::read_unaligned(p.add(off) as *const u64) }
    }

    #[cfg(target_arch = "x86_64")]
    unsafe fn sig_is(p: *const u8, sig: &[u8; 4]) -> bool {
        unsafe { core::ptr::read_unaligned(p as *const [u8; 4]) == *sig }
    }

    #[cfg(target_arch = "x86_64")]
    unsafe fn read_s5_from_fadt(fadt: *const u8, fadt_len: usize, hhdm: u64) -> Option<(u8, u8)> {
        unsafe {
            let dsdt_phys = if fadt_len >= 148 {
                let x_dsdt = read_u64_unaligned(fadt, 140);
                if x_dsdt != 0 {
                    x_dsdt
                } else {
                    read_u32_unaligned(fadt, 40) as u64
                }
            } else if fadt_len >= 44 {
                read_u32_unaligned(fadt, 40) as u64
            } else {
                0
            };
            if dsdt_phys == 0 {
                return None;
            }
            let dsdt = to_virt(dsdt_phys, hhdm);
            if !sig_is(dsdt, b"DSDT") {
                return None;
            }
            let dsdt_len = (read_u32_unaligned(dsdt, 4) as usize).min(1024 * 1024);
            if dsdt_len <= 36 {
                return None;
            }
            let aml = core::slice::from_raw_parts(dsdt.add(36), dsdt_len - 36);
            parse_s5_aml(aml)
        }
    }

    /// Attempts an ACPI S5 shutdown via the FADT `PM1a_CNT`/`PM1b_CNT` registers using
    /// `SLP_TYP` parsed from the DSDT `\_S5_` package. Returns `true` if a write was issued.
    #[cfg(target_arch = "x86_64")]
    unsafe fn try_acpi_s5() -> bool {
        let rsdp_addr = RSDP_ADDR.load(Ordering::Acquire);
        let hhdm = HHDM_OFFSET.load(Ordering::Acquire);
        if rsdp_addr == 0 {
            return false;
        }
        unsafe {
            let rsdp = to_virt(rsdp_addr, hhdm);
            if !sig_is(rsdp, b"RSD ")
                || core::ptr::read_unaligned(rsdp.add(4) as *const u32)
                    != u32::from_le_bytes(*b"PTR ")
            {
                return false;
            }
            let revision = *rsdp.add(15);
            let xsdt_phys = if revision >= 2 {
                read_u64_unaligned(rsdp, 24)
            } else {
                0
            };
            let (table_phys, is_xsdt) = if xsdt_phys != 0 {
                (xsdt_phys, true)
            } else {
                (read_u32_unaligned(rsdp, 16) as u64, false)
            };
            if table_phys == 0 {
                return false;
            }
            let table = to_virt(table_phys, hhdm);
            let length = (read_u32_unaligned(table, 4) as usize).min(64 * 1024);
            let entry_size = if is_xsdt { 8 } else { 4 };
            if length < 36 {
                return false;
            }
            let count = (length - 36) / entry_size;
            for i in 0..count {
                let off = 36 + i * entry_size;
                let entry = if is_xsdt {
                    read_u64_unaligned(table, off)
                } else {
                    read_u32_unaligned(table, off) as u64
                };
                if entry == 0 {
                    continue;
                }
                let t = to_virt(entry, hhdm);
                if sig_is(t, b"FACP") {
                    let fadt_len = read_u32_unaligned(t, 4) as usize;
                    // FADT: PM1a_CNT_BLK @ +64, PM1b_CNT_BLK @ +68 (with X_PM1a/b GAS fallback).
                    let mut pm1a = read_u32_unaligned(t, 64);
                    let mut pm1b = read_u32_unaligned(t, 68);
                    if pm1a == 0 && fadt_len >= 184 && *t.add(172) == 1 {
                        pm1a = read_u64_unaligned(t, 176) as u32;
                    }
                    if pm1b == 0 && fadt_len >= 196 && *t.add(184) == 1 {
                        pm1b = read_u64_unaligned(t, 188) as u32;
                    }
                    if pm1a == 0 && pm1b == 0 {
                        return false;
                    }
                    const SLP_EN: u16 = 1 << 13;
                    if let Some((typa, typb)) = read_s5_from_fadt(t, fadt_len, hhdm) {
                        if pm1a != 0 {
                            outw(pm1a as u16, ((typa as u16) << 10) | SLP_EN);
                        }
                        if pm1b != 0 {
                            outw(pm1b as u16, ((typb as u16) << 10) | SLP_EN);
                        }
                    } else {
                        // Fallback when DSDT `_S5_` is unavailable: try Intel ICHx S5 (7), then PIIX4 (0).
                        for typ in [7u16, 0u16] {
                            if pm1a != 0 {
                                outw(pm1a as u16, (typ << 10) | SLP_EN);
                            }
                            if pm1b != 0 {
                                outw(pm1b as u16, (typ << 10) | SLP_EN);
                            }
                        }
                    }
                    return true;
                }
            }
        }
        false
    }

    /// Powers the machine off: ACPI S5 first, then QEMU (`0x604`) and Bochs (`0xB004`/`0x4004`)
    /// exit ports, then halts.
    pub fn poweroff() -> ! {
        #[cfg(target_arch = "x86_64")]
        unsafe {
            if try_acpi_s5() {
                // If ACPI S5 worked we never get here; spin briefly to let it take effect.
                for _ in 0..1_000_000 {
                    core::hint::spin_loop();
                }
            }
        }
        // QEMU ACPI power-off port, then legacy Bochs ports.
        outw(0x604, 0x2000);
        outw(0xB004, 0x2000);
        outw(0x4004, 0x2000);
        let _ = inw(0x604);
        cpu::halt_forever();
    }
}

/// Re-export of the atomic pointer used by the exception hook.
pub(crate) type _HookPtr = AtomicPtr<()>;

#[cfg(test)]
mod tests {
    use super::acpi::parse_s5_aml;

    #[test]
    fn parses_seabios_piix4_and_thinkpad_ich8m_s5_packages() {
        // SeaBIOS PIIX4: Name (_S5_, Package (0x04) { Zero, Zero, Zero, Zero })
        let piix4 = [
            0x10, 0x20, 0x08, b'_', b'S', b'5', b'_', 0x12, 0x06, 0x04, 0x00, 0x00, 0x00, 0x00,
        ];
        assert_eq!(parse_s5_aml(&piix4), Some((0, 0)));

        // ThinkPad T61 (Intel ICH8M) / QEMU Q35 (ICH9):
        // Name (\_S5_, Package (0x04) { 0x07, 0x07, Zero, Zero })
        let ich8m = [
            0x08, b'\\', b'_', b'S', b'5', b'_', 0x12, 0x08, 0x04, 0x0A, 0x07, 0x0A, 0x07, 0x00,
            0x00,
        ];
        assert_eq!(parse_s5_aml(&ich8m), Some((7, 7)));

        // Multi-byte PkgLength (2-byte PkgLength: lead byte 0x40 | low_nibble, next byte)
        let multibyte_pkg = [
            0x08, b'_', b'S', b'5', b'_', 0x12, 0x4A, 0x00, 0x02, 0x0A, 0x05, 0x0A, 0x06,
        ];
        assert_eq!(parse_s5_aml(&multibyte_pkg), Some((5, 6)));
    }
}
