// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! KlastOS Board Support Package entry point for Raspberry Pi Zero 2 W and Pi 3B+
//! (BCM2837, 64-bit ARMv8-A Cortex-A53, QEMU `-M raspi3b`).
//!
//! Brings up the BCM2837 UART console (`0x3F20_1000`), 1 MHz System Timer (`0x3F00_3000`),
//! 16 MiB coalescing free-list kernel heap, VideoCore IV double-buffered linear framebuffer
//! via Property Tag Mailbox (`0x3F00_B880`), and cooperative actor scheduler running
//! `TelemetryActor`, `StorageActor`, `WifiBootstrapActor`, `NetActor`, `GpioActor`,
//! `CompositorActor` (KlastWM), and `ShellActor`.

#![no_std]
#![no_main]

extern crate alloc;

use alloc::boxed::Box;
use core::fmt::Write as _;
use core::panic::PanicInfo;

use klastos_arch_aarch64::{ExceptionFrame, cpu, set_exception_hook};
use klastos_bcm283x::{
    BCM2837_PERIPHERAL_BASE, Bcm283xEmmc, Bcm283xFramebuffer, Bcm283xGpio, Bcm283xRng, MiniUart,
    SystemTimer,
};
use klastos_hal::{
    BlockDevice, ClockSource, FramebufferDevice, RngCore as _, RngSource, UartDevice, UartWriter,
};
use klastos_kernel::{Scheduler, init_heap};
use klastos_services::{
    AiActor, CompositorActor, Cyw43FirmwareProfile, GpioActor, NetActor, ShellActor, SlipNetDevice,
    StorageActor, TelemetryActor, WifiBootstrapActor, present_boot_splash_step,
};

#[cfg(all(feature = "mini-uart", not(feature = "pl011-uart")))]
type ConsoleUart = klastos_bcm283x::MiniUart<BCM2837_PERIPHERAL_BASE>;
#[cfg(any(feature = "pl011-uart", not(feature = "mini-uart")))]
type ConsoleUart = klastos_bcm283x::Pl011Uart<BCM2837_PERIPHERAL_BASE>;

type BoardTimer = SystemTimer<BCM2837_PERIPHERAL_BASE>;
type BoardFramebuffer = Bcm283xFramebuffer<BCM2837_PERIPHERAL_BASE>;
type BoardRng = Bcm283xRng<BCM2837_PERIPHERAL_BASE>;
type BoardEmmc = Bcm283xEmmc<BCM2837_PERIPHERAL_BASE>;
type BoardGpio = Bcm283xGpio<BCM2837_PERIPHERAL_BASE>;
type SlipTransportUart = MiniUart<BCM2837_PERIPHERAL_BASE>;

/// Default kernel heap size reserved above `__heap_start` (16 MiB out of 512 MiB / 1 GiB SDRAM).
const KERNEL_HEAP_BYTES: usize = 16 * 1024 * 1024;

/// Short architecture badge rendered in the KlastWM top status bar.
const ARCH_BADGE: &str = "AArch64";

/// Human-readable hardware banner passed to `ShellActor`.
const PLATFORM_DESCRIPTION: &str = "Raspberry Pi Zero 2 W / 3B+ (BCM2837, Cortex-A53 AArch64)";

unsafe extern "C" {
    static mut __heap_start: u8;
}

fn report_exception(frame: &ExceptionFrame) {
    let mut emergency_uart = ConsoleUart::new();
    let mut writer = UartWriter::new(&mut emergency_uart);
    let _ = writeln!(writer);
    let _ = writeln!(writer, "!!! KLASTOS AArch64 CPU EXCEPTION !!!");
    let _ = writeln!(
        writer,
        "  Kind : {} (slot {}, EC={:#04x})",
        frame.kind(),
        frame.kind_raw,
        frame.exception_class()
    );
    let _ = writeln!(
        writer,
        "  ELR  : {:#018x}   SPSR : {:#018x}",
        frame.elr_el1, frame.spsr_el1
    );
    let _ = writeln!(
        writer,
        "  ESR  : {:#018x}   FAR  : {:#018x}",
        frame.esr_el1, frame.far_el1
    );
    let _ = writeln!(
        writer,
        "  x0-x3: {:#018x} {:#018x} {:#018x} {:#018x}",
        frame.regs[0], frame.regs[1], frame.regs[2], frame.regs[3]
    );
    emergency_uart.flush();
}

/// Rust kernel entry point invoked from `crates/arch-aarch64/src/boot.s` on Core 0 at EL1
/// after parking secondary cores, setting up SP_EL1, enabling NEON/FP, and zeroing `.bss`.
#[unsafe(no_mangle)]
pub extern "C" fn kmain(_dtb_ptr: usize, _x1: usize, _x2: usize, _x3: usize) -> ! {
    // 1. Initialize serial console over BCM2837 UART0 (`0x3F20_1000`).
    let mut uart = ConsoleUart::new();
    let _ = uart.init();

    // 2. Install AArch64 EL1 CPU exception diagnostic hook.
    set_exception_hook(report_exception);

    // 3. Initialize BCM2837 1 MHz monotonic System Timer (`0x3F00_3000`).
    let clock = BoardTimer::new();

    // 4. Initialize global coalescing free-list kernel heap.
    let heap_start = &raw mut __heap_start;
    // SAFETY: `__heap_start` marks unallocated physical SDRAM above `.bss` and `.stack`,
    // and `16 MiB` fits comfortably within BCM2837 SDRAM below VideoCore memory.
    unsafe {
        init_heap(heap_start, KERNEL_HEAP_BYTES);
    }

    // 5. Initialize VideoCore IV linear 32-bit double-buffered framebuffer via Mailbox (`0x3F00_B880`).
    let mut fb = BoardFramebuffer::new();
    let fb_online = match fb.init() {
        Ok(info) => {
            let mut writer = UartWriter::new(&mut uart);
            let _ = writeln!(
                writer,
                "\n[boot] AArch64 Core 0 @ EL{}, UART online, timer @ {} Hz, heap @ {:#010x} ({} MiB)",
                cpu::current_el(),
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
                "\n[boot] AArch64 Core 0 @ EL{}, UART online, timer @ {} Hz, heap @ {:#010x} ({} MiB)",
                cpu::current_el(),
                clock.frequency_hz(),
                heap_start as usize,
                KERNEL_HEAP_BYTES / (1024 * 1024),
            );
            let _ = writeln!(writer, "[boot] VideoCore IV FB unavailable ({err}); continuing headless");
            false
        }
    };

    // Immediately clear to #0D1117 and present the centered 256x256 Mochi boot splash (Step 1/5).
    present_boot_splash_step(
        &mut fb,
        fb_online,
        ARCH_BADGE,
        1,
        5,
        "VideoCore IV Framebuffer online — probing HRNG & SD/EMMC...",
    );

    // 6. Initialize BCM2837 Hardware RNG (`0x3F10_4000`) with timer-jitter ChaCha20 fallback.
    let mut rng = BoardRng::new();
    let _ = rng.init();
    {
        let mut writer = UartWriter::new(&mut uart);
        let rng_mode = if rng.is_hardware_backed() {
            "BCM2837 Hardware TRNG"
        } else {
            "Timer-Jitter ChaCha20 CSPRNG fallback"
        };
        let _ = writeln!(
            writer,
            "[boot] Entropy online: {} (sample={:#010x})",
            rng_mode,
            rng.next_u32()
        );
    }

    // 7. Initialize BCM2837 Arasan EMMC SD/SDHC/SDXC controller (`0x3F30_0000`).
    let mut emmc = BoardEmmc::new();
    let sd_online = match emmc.init() {
        Ok(()) => {
            let blocks = emmc.block_count();
            let mib = (blocks * emmc.block_size() as u64) / (1024 * 1024);
            let mode = if emmc.is_high_capacity() {
                "SDHC/SDXC"
            } else {
                "SDSC"
            };
            let mut writer = UartWriter::new(&mut uart);
            let _ = writeln!(
                writer,
                "[boot] EMMC/SD online: {} blocks ({} MiB, mode={})",
                blocks, mib, mode
            );
            true
        }
        Err(err) => {
            let mut writer = UartWriter::new(&mut uart);
            let _ = writeln!(
                writer,
                "[boot] EMMC/SD unavailable ({err}); StorageActor starting unmounted"
            );
            false
        }
    };

    // 8. Initialize SLIP-over-UART1 (`MiniUart` @ `0x3F21_5000`) network device.
    let slip_dev = SlipNetDevice::new(SlipTransportUart::new_transport());

    // 9. Construct cooperative actor scheduler and advance the boot splash step-by-step
    //    as TelemetryActor, StorageActor, NetActor, and CompositorActor come online.
    let mut scheduler = Scheduler::new();

    let telemetry_id = scheduler.spawn_with(|| Box::new(TelemetryActor::new()));
    present_boot_splash_step(&mut fb, fb_online, ARCH_BADGE, 2, 5, "TelemetryActor ready");

    let storage_id = scheduler.spawn_with(|| Box::new(StorageActor::new(emmc, sd_online)));
    let _wifi_fw_id = scheduler.spawn_with(|| {
        Box::new(WifiBootstrapActor::new(Cyw43FirmwareProfile::RPI_ZERO_2W))
    });
    present_boot_splash_step(
        &mut fb,
        fb_online,
        ARCH_BADGE,
        3,
        5,
        "StorageActor (FAT32) & FirmwareSequencer ready",
    );

    let net_id = scheduler.spawn_with(|| {
        Box::new(NetActor::new(
            slip_dev,
            rng,
            clock,
            "SLIP-UART1 (smoltcp + TLS 1.3)",
        ))
    });
    present_boot_splash_step(
        &mut fb,
        fb_online,
        ARCH_BADGE,
        4,
        5,
        "NetActor (smoltcp + TLS 1.3) ready",
    );

    let gpio_id = scheduler.spawn_with(|| Box::new(GpioActor::new(BoardGpio::new(), true)));
    let ai_id = scheduler.spawn_with(|| Box::new(AiActor::new()));
    present_boot_splash_step(
        &mut fb,
        fb_online,
        ARCH_BADGE,
        5,
        5,
        "GpioActor, AiActor, CompositorActor & KlastWM ready",
    );
    let compositor_id =
        scheduler.spawn_with(|| Box::new(CompositorActor::new(fb, fb_online, ARCH_BADGE)));
    let shell_id = scheduler.spawn_with(|| Box::new(ShellActor::new(PLATFORM_DESCRIPTION)));

    scheduler.subscribe_ticks(telemetry_id);
    scheduler.subscribe_ticks(compositor_id);
    scheduler.subscribe_ticks(net_id);
    scheduler.subscribe_ticks(storage_id);
    scheduler.subscribe_ticks(gpio_id);
    scheduler.subscribe_ticks(ai_id);
    scheduler.subscribe_ticks(shell_id);

    let _ = shell_id;

    // 10. Cooperative message-passing event loop (`CompositorActor` routes keyboard focus).
    loop {
        let did_work =
            scheduler.poll_io_and_step(&mut uart, &clock, compositor_id, Some(telemetry_id));
        if scheduler.is_halted() {
            uart.flush();
            cpu::park_for_poweroff();
        }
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
