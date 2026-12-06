// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! KlastOS Board Support Package entry point for Raspberry Pi Zero / Zero W (BCM2835, ARMv6).
//!
//! Brings up the BCM2835 UART console, 1 MHz System Timer, 16 MiB coalescing free-list
//! kernel heap, VideoCore IV double-buffered linear framebuffer, and cooperative actor
//! scheduler running `TelemetryActor`, `DisplayActor`, and `ShellActor`.

#![no_std]
#![no_main]

extern crate alloc;

use alloc::boxed::Box;
use core::fmt::Write as _;
use core::panic::PanicInfo;

use klastos_arch_arm::{ExceptionFrame, cpu, set_exception_hook};
use klastos_bcm283x::{BCM2835_PERIPHERAL_BASE, Bcm283xFramebuffer, SystemTimer};
use klastos_hal::{ClockSource, FramebufferDevice, UartDevice, UartWriter};
use klastos_kernel::{Scheduler, init_heap};
use klastos_services::{DisplayActor, ShellActor, TelemetryActor};

#[cfg(all(feature = "mini-uart", not(feature = "pl011-uart")))]
type ConsoleUart = klastos_bcm283x::MiniUart<BCM2835_PERIPHERAL_BASE>;
#[cfg(any(feature = "pl011-uart", not(feature = "mini-uart")))]
type ConsoleUart = klastos_bcm283x::Pl011Uart<BCM2835_PERIPHERAL_BASE>;

type BoardTimer = SystemTimer<BCM2835_PERIPHERAL_BASE>;
type BoardFramebuffer = Bcm283xFramebuffer<BCM2835_PERIPHERAL_BASE>;

/// Default kernel heap size reserved above `__heap_start` (16 MiB out of 512 MiB SDRAM).
const KERNEL_HEAP_BYTES: usize = 16 * 1024 * 1024;

/// Short architecture badge rendered in the live top status bar.
const ARCH_BADGE: &str = "ARMv6";

/// Detailed CPU architecture string rendered on the boot splash banner.
const ARCH_DETAIL: &str = "ARMv6K (ARM1176JZF-S, VFPv2 Hard-Float)";

/// Human-readable hardware banner passed to `ShellActor` and `DisplayActor`.
const PLATFORM_DESCRIPTION: &str = "Raspberry Pi Zero W (BCM2835, ARM1176JZF-S ARMv6K)";

unsafe extern "C" {
    static mut __heap_start: u8;
}

fn report_exception(frame: &ExceptionFrame) {
    let mut emergency_uart = ConsoleUart::new();
    let mut writer = UartWriter::new(&mut emergency_uart);
    let _ = writeln!(writer);
    let _ = writeln!(writer, "!!! KLASTOS ARMv6 CPU EXCEPTION !!!");
    let _ = writeln!(writer, "  Kind : {}", frame.kind());
    let _ = writeln!(
        writer,
        "  PC   : {:#010x}   SPSR : {:#010x}",
        frame.pc, frame.spsr
    );
    let _ = writeln!(
        writer,
        "  DFSR : {:#010x}   DFAR : {:#010x}",
        frame.dfsr, frame.dfar
    );
    let _ = writeln!(
        writer,
        "  r0-r3: {:#010x} {:#010x} {:#010x} {:#010x}",
        frame.regs[0], frame.regs[1], frame.regs[2], frame.regs[3]
    );
    emergency_uart.flush();
}

/// Rust kernel entry point invoked from `crates/arch-arm/src/boot.s` after self-relocation,
/// stack setup, VFPv2 enablement, and `.bss` zeroing.
#[unsafe(no_mangle)]
pub extern "C" fn kmain(_r0: u32, _mach_id: u32, _atags_addr: u32) -> ! {
    // 1. Initialize serial console over BCM2835 UART.
    let mut uart = ConsoleUart::new();
    let _ = uart.init();

    // 2. Install ARM CPU exception diagnostic hook.
    set_exception_hook(report_exception);

    // 3. Initialize BCM2835 1 MHz monotonic System Timer.
    let clock = BoardTimer::new();

    // 4. Initialize global coalescing free-list kernel heap.
    let heap_start = &raw mut __heap_start;
    // SAFETY: `__heap_start` marks unallocated physical SDRAM above `.bss` and `.stack`,
    // and `16 MiB` fits well inside BCM2835's 512 MiB SDRAM below GPU memory.
    unsafe {
        init_heap(heap_start, KERNEL_HEAP_BYTES);
    }

    // 5. Initialize VideoCore IV linear 32-bit double-buffered framebuffer via Mailbox (`0x2000_B880`).
    let mut fb = BoardFramebuffer::new();
    let fb_online = match fb.init() {
        Ok(info) => {
            let mut writer = UartWriter::new(&mut uart);
            let _ = writeln!(
                writer,
                "\n[boot] UART online, timer @ {} Hz, heap @ {:#010x} ({} MiB)",
                clock.frequency_hz(),
                heap_start as usize,
                KERNEL_HEAP_BYTES / (1024 * 1024),
            );
            let _ = writeln!(
                writer,
                "[boot] VideoCore IV FB online: {}x{} (virt_h={}, stride={}, {:?}, double_buffered={})",
                info.width,
                info.height,
                info.virtual_height,
                info.stride_bytes,
                info.format,
                info.double_buffered,
            );
            true
        }
        Err(err) => {
            let mut writer = UartWriter::new(&mut uart);
            let _ = writeln!(
                writer,
                "\n[boot] UART online, timer @ {} Hz, heap @ {:#010x} ({} MiB)",
                clock.frequency_hz(),
                heap_start as usize,
                KERNEL_HEAP_BYTES / (1024 * 1024),
            );
            let _ = writeln!(writer, "[boot] VideoCore IV FB unavailable ({err}); continuing headless");
            false
        }
    };

    // 6. Construct cooperative actor scheduler and spawn core system actors.
    let mut scheduler = Scheduler::new();
    let telemetry_id = scheduler.spawn(Box::new(TelemetryActor::new()));
    let display_id = scheduler.spawn(Box::new(DisplayActor::new(
        fb,
        fb_online,
        ARCH_BADGE,
        ARCH_DETAIL,
        PLATFORM_DESCRIPTION,
    )));
    let shell_id = scheduler.spawn(Box::new(ShellActor::new(PLATFORM_DESCRIPTION)));

    scheduler.subscribe_ticks(telemetry_id);
    scheduler.subscribe_ticks(display_id);

    // 7. Cooperative message-passing event loop.
    loop {
        let did_work = scheduler.poll_io_and_step(&mut uart, &clock, shell_id, Some(telemetry_id));
        if !did_work {
            cpu::idle_hint();
        }
    }
}

#[panic_handler]
fn panic(info: &PanicInfo<'_>) -> ! {
    let mut uart = ConsoleUart::new();
    let mut writer = UartWriter::new(&mut uart);
    let _ = writeln!(writer);
    let _ = writeln!(
        writer,
        "============================================================"
    );
    let _ = writeln!(writer, "!!! KLASTOS KERNEL PANIC !!!");
    if let Some(location) = info.location() {
        let _ = writeln!(
            writer,
            "  Location : {}:{}:{}",
            location.file(),
            location.line(),
            location.column()
        );
    }
    let _ = writeln!(writer, "  Message  : {}", info.message());
    let _ = writeln!(
        writer,
        "============================================================"
    );
    uart.flush();
    cpu::halt_forever()
}
