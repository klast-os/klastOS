// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! KlastOS Board Support Package entry point for x86-64 legacy BIOS PCs
//! (Lenovo ThinkPad T61 / `qemu-system-x86_64`), booted by the **Limine** bootloader
//! straight into 64-bit long mode with paging enabled.
//!
//! Brings up COM1 (`0x3F8`) serial debug + the i8042 PS/2 keyboard (IRQ1) merged into one
//! console, the 8254 PIT as the 1 kHz system clock (IRQ0), a Limine linear RGB framebuffer
//! for `CompositorActor` (`KlastWM`), 28-bit LBA ATA PIO storage for `StorageActor`,
//! mock GPIO (PC speaker tones), a stub network device, and the cooperative actor
//! scheduler running `TelemetryActor`, `StorageActor`, `NetActor`, `GpioActor`,
//! `AiActor`, `CompositorActor`, and `ShellActor`. Orderly `shutdown` flushes FAT32 and
//! powers off via ACPI S5 (QEMU `0x604` fallback).

#![no_std]
#![no_main]

extern crate alloc;

mod ata;
mod com1;
mod console;
mod keyboard;
mod limine_fb;
mod mockhw;
mod speaker;

use alloc::boxed::Box;
use core::fmt::Write as _;
use core::panic::PanicInfo;

use klastos_arch_x86_64::{acpi, cpu, interrupts, pit, port};
use klastos_hal::{BlockDevice, ClockSource, FramebufferDevice, UartDevice, UartWriter};
use klastos_kernel::{Scheduler, init_heap};
use klastos_services::{
    AiActor, CompositorActor, GpioActor, NetActor, ShellActor, StorageActor, TelemetryActor,
    present_boot_splash_step,
};

use limine::BaseRevision;
use limine::request::{
    FramebufferRequest, HhdmRequest, MemoryMapRequest, RequestsEndMarker, RequestsStartMarker,
    RsdpRequest, StackSizeRequest,
};

#[used]
#[unsafe(link_section = ".limine_reqs_start")]
static REQUESTS_START_MARKER: RequestsStartMarker = RequestsStartMarker::new();

// Request Limine Base Revision 2 so Limine maps the first 4 GiB of physical address
// space (including the BIOS ROM RSDP at 0xE0000..0xFFFFF and ACPI_RECLAIMABLE/ACPI_NVS
// RSDT/FADT/DSDT tables) into the HHDM without requiring a custom page-table mapper.
#[used]
#[unsafe(link_section = ".limine_reqs")]
static BASE_REVISION: BaseRevision = BaseRevision::with_revision(2);

#[used]
#[unsafe(link_section = ".limine_reqs")]
static STACK_SIZE_REQUEST: StackSizeRequest = StackSizeRequest::new().with_size(1024 * 1024);

#[used]
#[unsafe(link_section = ".limine_reqs")]
static HHDM_REQUEST: HhdmRequest = HhdmRequest::new();

#[used]
#[unsafe(link_section = ".limine_reqs")]
static MEMMAP_REQUEST: MemoryMapRequest = MemoryMapRequest::new();

#[used]
#[unsafe(link_section = ".limine_reqs")]
static FRAMEBUFFER_REQUEST: FramebufferRequest = FramebufferRequest::new();

#[used]
#[unsafe(link_section = ".limine_reqs")]
static RSDP_REQUEST: RsdpRequest = RsdpRequest::new();

#[used]
#[unsafe(link_section = ".limine_reqs_end")]
static REQUESTS_END_MARKER: RequestsEndMarker = RequestsEndMarker::new();

/// Kernel heap size carved out of a Limine "usable" memory-map region (24 MiB).
const KERNEL_HEAP_BYTES: usize = 24 * 1024 * 1024;
/// PIT system tick frequency (IRQ0).
const PIT_HZ: u32 = 1000;

const ARCH_BADGE: &str = "x86_64";
const PLATFORM_DESCRIPTION: &str = "x86-64 Legacy BIOS PC (Limine; ThinkPad T61 / QEMU)";

// Pure assembly `_start` stub: avoids running any Rust function prologue before `.bss`
// is zeroed or before switching `rsp` onto our 16-byte-aligned 256 KiB kernel stack.
core::arch::global_asm!(
    ".section .text",
    ".global _start",
    "_start:",
    "    cli",
    "    cld",
    "    lea rdi, [rip + __bss_start]",
    "    lea rcx, [rip + __bss_end]",
    "    sub rcx, rdi",
    "    xor eax, eax",
    "    rep stosb",
    "    lea rsp, [rip + __stack_top]",
    "    xor rbp, rbp",
    "    call kmain",
    "1:",
    "    cli",
    "    hlt",
    "    jmp 1b",
);

/// PIT-based monotonic clock (1000 Hz) implementing [`ClockSource`].
#[derive(Clone, Copy)]
struct PitClock;

impl ClockSource for PitClock {
    fn frequency_hz(&self) -> u64 {
        PIT_HZ as u64
    }

    fn now_ticks(&self) -> u64 {
        pit::ticks()
    }
}

fn report_exception(vector: u64, rip: u64, error_code: u64) {
    let mut com1 = com1::Com1Uart::new();
    let _ = com1.init();
    let mut w = UartWriter::new(&mut com1);
    let _ = writeln!(w);
    let _ = writeln!(w, "!!! KLASTOS x86_64 CPU EXCEPTION !!!");
    let _ = writeln!(w, "  vector={vector:#04x} rip={rip:#018x} error_code={error_code:#018x}");
    com1.flush();
}

/// Rust kernel entry point, invoked by `_start` after Limine's long-mode handoff.
#[unsafe(no_mangle)]
extern "C" fn kmain() -> ! {
    // 1. COM1 serial console for QEMU `-serial stdio` and debug logging.
    let mut console = console::PcConsole::new();
    let _ = console.init();
    {
        let mut w = UartWriter::new(&mut console);
        let _ = writeln!(
            w,
            "\n[boot] KlastOS x86_64 (Limine base_rev_ok={}) — COM1 online",
            BASE_REVISION.is_supported()
        );
    }

    // 2. Exception diagnostic hook.
    cpu::set_exception_hook(report_exception);

    // 3. Limine boot-protocol responses: HHDM offset, memory map, framebuffer, RSDP.
    let hhdm_offset = HHDM_REQUEST
        .get_response()
        .map(|r| r.offset())
        .unwrap_or(0);
    let memmap_entries: &[&limine::memory_map::Entry] = MEMMAP_REQUEST
        .get_response()
        .map(|r| r.entries())
        .unwrap_or(&[]);
    let fb_first = FRAMEBUFFER_REQUEST
        .get_response()
        .and_then(|r| r.framebuffers().next());
    let rsdp_phys = RSDP_REQUEST
        .get_response()
        .map(|r| r.address() as u64)
        .unwrap_or(0);
    if rsdp_phys != 0 {
        acpi::init(rsdp_phys, hhdm_offset);
    }
    {
        let mut w = UartWriter::new(&mut console);
        let _ = writeln!(
            w,
            "[boot] Limine HHDM @ {hhdm_offset:#x}, memmap entries: {}, RSDP: {rsdp_phys:#x}",
            memmap_entries.len()
        );
    }

    // 4. GDT/IDT/PIC + PIT system tick (IRQ0) and PS/2 keyboard (IRQ1).
    interrupts::init();
    pit::init(PIT_HZ);
    let clock = PitClock;

    // 5. Kernel heap from the first Limine "usable" region large enough (via HHDM).
    let mut heap_ptr: *mut u8 = core::ptr::null_mut();
    for entry in memmap_entries {
        if entry.entry_type == limine::memory_map::EntryType::USABLE
            && entry.base >= 0x10_0000
            && entry.length as usize >= KERNEL_HEAP_BYTES
        {
            heap_ptr = (hhdm_offset + entry.base) as *mut u8;
            break;
        }
    }
    assert!(!heap_ptr.is_null(), "no usable Limine memmap region for the kernel heap");
    // SAFETY: the chosen region is Limine-usable RAM, mapped 1:1 in the HHDM, and is
    // exclusively owned by the kernel heap for the rest of the boot.
    unsafe {
        init_heap(heap_ptr, KERNEL_HEAP_BYTES);
    }
    {
        let mut w = UartWriter::new(&mut console);
        let _ = writeln!(
            w,
            "[boot] heap @ {:#x} ({} MiB), PIT @ {} Hz, IRQs on",
            heap_ptr as usize,
            KERNEL_HEAP_BYTES / (1024 * 1024),
            PIT_HZ
        );
    }

    // 6. Limine linear framebuffer for CompositorActor (KlastWM).
    let mut fb = limine_fb::LimineFb::new();
    let fb_online = match &fb_first {
        Some(f) => {
            fb.init_from_limine(f, hhdm_offset);
            match fb.init() {
                Ok(info) => {
                    let mut w = UartWriter::new(&mut console);
                    let _ = writeln!(
                        w,
                        "[boot] Limine FB online: {}x{} pitch={} bpp={} {:?}",
                        info.width, info.height, info.stride_bytes, f.bpp(), info.format
                    );
                    true
                }
                Err(e) => {
                    let mut w = UartWriter::new(&mut console);
                    let _ = writeln!(w, "[boot] framebuffer unavailable ({e}); headless");
                    false
                }
            }
        }
        None => {
            let mut w = UartWriter::new(&mut console);
            let _ = writeln!(w, "[boot] no Limine framebuffer; headless");
            false
        }
    };
    present_boot_splash_step(&mut fb, fb_online, ARCH_BADGE, 1, 5, "COM1 + PS/2 keyboard + PIT online");

    // 7. ATA PIO primary-master storage (QEMU `-drive if=ide` / SATA compatibility mode).
    let mut ata = ata::AtaPio::primary_master();
    let sd_online = match ata.init() {
        Ok(()) => {
            let blocks = ata.block_count();
            let mut w = UartWriter::new(&mut console);
            let _ = writeln!(
                w,
                "[boot] ATA PIO online: {} sectors ({} MiB, LBA28)",
                blocks,
                blocks / 2048
            );
            true
        }
        Err(e) => {
            let mut w = UartWriter::new(&mut console);
            let _ = writeln!(w, "[boot] ATA unavailable ({e}); StorageActor unmounted");
            false
        }
    };

    // 8. Cooperative actor scheduler.
    let mut scheduler = Scheduler::new();

    let telemetry_id = scheduler.spawn_with(|| Box::new(TelemetryActor::new()));
    present_boot_splash_step(&mut fb, fb_online, ARCH_BADGE, 2, 5, "TelemetryActor ready");

    let storage_id = scheduler.spawn_with(|| Box::new(StorageActor::new(ata, sd_online)));
    present_boot_splash_step(&mut fb, fb_online, ARCH_BADGE, 3, 5, "StorageActor (ATA/FAT32) ready");

    let rng = mockhw::JitterRng::new();
    let net_id = scheduler.spawn_with(|| {
        Box::new(NetActor::new(
            mockhw::NullNet,
            rng,
            clock,
            "No NIC (x86-64 PC port)",
        ))
    });
    let gpio_id = scheduler.spawn_with(|| Box::new(GpioActor::new(mockhw::MockGpio::new(), true)));
    let ai_id = scheduler.spawn_with(|| Box::new(AiActor::new()));
    present_boot_splash_step(
        &mut fb,
        fb_online,
        ARCH_BADGE,
        4,
        5,
        "NetActor (stub) + GpioActor (mock+speaker) + AiActor ready",
    );

    present_boot_splash_step(
        &mut fb,
        fb_online,
        ARCH_BADGE,
        5,
        5,
        "CompositorActor (KlastWM) & ShellActor ready",
    );
    let compositor_id =
        scheduler.spawn_with(|| Box::new(CompositorActor::new(fb, fb_online, ARCH_BADGE)));
    let shell_id = scheduler.spawn_with(|| Box::new(ShellActor::new(PLATFORM_DESCRIPTION)));

    scheduler.subscribe_ticks(telemetry_id);
    scheduler.subscribe_ticks(compositor_id);
    scheduler.subscribe_ticks(net_id);
    scheduler.subscribe_ticks(storage_id);
    scheduler.subscribe_ticks(shell_id);
    scheduler.subscribe_ticks(ai_id);
    scheduler.subscribe_ticks(gpio_id);

    // 9. Cooperative event loop: PS/2 keyboard + COM1 bytes -> SerialRx -> CompositorActor.
    loop {
        let did_work =
            scheduler.poll_io_and_step(&mut console, &clock, compositor_id, Some(telemetry_id));
        if scheduler.is_halted() {
            console.flush();
            let _ = port::inb(0x3F8); // keep the import used on all paths
            cpu::park_for_poweroff();
        }
        if !did_work {
            cpu::idle_hint();
        }
    }
}

#[panic_handler]
fn panic(info: &PanicInfo<'_>) -> ! {
    let mut com1 = com1::Com1Uart::new();
    let _ = com1.init();
    let mut w = UartWriter::new(&mut com1);
    let _ = writeln!(w);
    let _ = writeln!(w, "============================================================");
    let _ = writeln!(w, "!!! KLASTOS KERNEL PANIC (x86_64) !!!");
    if let Some(loc) = info.location() {
        let _ = writeln!(w, "  Location : {}:{}:{}", loc.file(), loc.line(), loc.column());
    }
    let _ = writeln!(w, "  Message  : {}", info.message());
    let _ = writeln!(w, "============================================================");
    com1.flush();
    cpu::halt_forever()
}
