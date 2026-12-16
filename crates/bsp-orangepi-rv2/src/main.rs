// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! KlastOS Board Support Package entry point for **Orange Pi RV2** (`SpacemiT K1`, octa-core X60
//! `rv64gcv` with 256-bit RISC-V Vector 1.0) and **QEMU `riscv64 -machine virt`**.
//!
//! Booted in S-mode at `0x8020_0000` by OpenSBI / U-Boot (`_start(hart_id, dtb_ptr)`):
//! 1. Parses the Flattened Device Tree (`dtb_ptr`) to discover `timebase-frequency` (`24 MHz` on
//!    SpacemiT K1, `10 MHz` on QEMU `virt`), debug UART0 (`0xD401_7000` / `0x1000_0000`), U-Boot
//!    `simple-framebuffer` (`simplefb` HDMI) or QEMU `ramfb`, and `virtio-blk` storage.
//! 2. Probes hardware **RISC-V Vector 1.0 (`RVV 1.0`)** register width (`VLEN = 256-bit` = `32 × INT8`
//!    lanes per instruction) and activates [`klast_ai::DotBackend::Rvv10`] automatically!
//! 3. Initializes a `24 MiB` coalescing free-list kernel heap and launches all cooperative `klastOS`
//!    actors (`TelemetryActor`, `StorageActor`, `WifiBootstrapActor`, `NetActor`, `GpioActor`,
//!    `AiActor`, `CompositorActor` / `KlastWM`, and `ShellActor`).

#![no_std]
#![no_main]

extern crate alloc;

mod drivers;
mod fdt;

use alloc::boxed::Box;
use core::fmt::Write as _;
use core::panic::PanicInfo;

use klast_ai::{DotBackend, set_dot_backend};
use klastos_arch_riscv64::{ExceptionFrame, cpu, set_exception_hook};
use klastos_hal::{
    BlockDevice, ClockSource, FramebufferDevice, RngCore as _, RngSource, UartDevice, UartWriter,
};
use klastos_kernel::{Scheduler, init_heap};
use klastos_services::{
    AiActor, AiHardwareCaps, CompositorActor, Cyw43FirmwareProfile, GpioActor, NetActor,
    ShellActor, SlipNetDevice, StorageActor, TelemetryActor, WifiBootstrapActor,
    present_boot_splash_step,
};

use crate::drivers::{
    NullSlipUart, OrangePiRv2Gpio, RiscvConsoleUart, RiscvJitterRng, RiscvLinearFramebuffer,
    RiscvTimer, VirtioMmioBlk,
};
use crate::fdt::PlatformFdtInfo;

/// Kernel heap size reserved above `__heap_start` (`24 MiB`, comfortably holding double-buffered
/// `1024×768` / `1080p` scanout buffers plus cached `.klastai` Nano-Transformer models).
const KERNEL_HEAP_BYTES: usize = 24 * 1024 * 1024;

/// Short architecture badge rendered in the KlastWM top status bar.
const ARCH_BADGE: &str = "RV64GCV";

/// Human-readable platform banner when booted on physical Orange Pi RV2 (`SpacemiT K1`).
const DESC_ORANGEPI_RV2: &str = "Orange Pi RV2 (SpacemiT K1 X60, RISC-V RV64GCV + 256-bit RVV 1.0)";

/// Human-readable platform banner when booted on QEMU `riscv64 -machine virt`.
const DESC_QEMU_RISCV64: &str = "QEMU virt / Orange Pi RV2 Profile (RISC-V RV64GCV + RVV 1.0)";

unsafe extern "C" {
    static mut __heap_start: u8;
}

fn report_exception(frame: &ExceptionFrame) {
    let mut emergency_uart = RiscvConsoleUart::emergency();
    let mut writer = UartWriter::new(&mut emergency_uart);
    let _ = writeln!(writer);
    let _ = writeln!(writer, "!!! KLASTOS RISC-V 64 S-MODE TRAP !!!");
    let _ = writeln!(
        writer,
        "  Cause   : {} (scause={:#018x})",
        frame.description(),
        frame.scause
    );
    let _ = writeln!(
        writer,
        "  sepc    : {:#018x}   stval   : {:#018x}",
        frame.sepc, frame.stval
    );
    let _ = writeln!(writer, "  sstatus : {:#018x}", frame.sstatus);
    let _ = writeln!(
        writer,
        "  a0-a3   : {:#018x} {:#018x} {:#018x} {:#018x}",
        frame.regs[10], frame.regs[11], frame.regs[12], frame.regs[13]
    );
    emergency_uart.flush();
}

/// Rust S-mode kernel entry point invoked from `crates/arch-riscv64/src/boot.s` after enabling
/// `sstatus.FS` and `sstatus.VS`, installing `stvec`, setting up `sp`, and zeroing `.bss`.
#[unsafe(no_mangle)]
pub extern "C" fn kmain(hart_id: usize, dtb_ptr: usize) -> ! {
    // 1. Parse OpenSBI / U-Boot Flattened Device Tree (`dtb_ptr`) before heap bring-up.
    let fdt_info = PlatformFdtInfo::parse(dtb_ptr);

    // 2. Bring up serial console (`16550A` / SpacemiT K1 UART0 MMIO + OpenSBI fallback).
    let mut uart = RiscvConsoleUart::from_fdt(fdt_info.uart);
    let _ = uart.init();

    // 3. Install S-mode trap diagnostic hook and calibrate `rdtime` clock source.
    set_exception_hook(report_exception);
    let clock = RiscvTimer::new(fdt_info.timebase_hz);

    // 4. Probe hardware RISC-V Vector 1.0 (`RVV 1.0`) width (`VLEN`) and enable `DotBackend::Rvv10`!
    let rvv_vlen_bits = cpu::probe_rvv_vlen_bits();
    if rvv_vlen_bits >= 128 {
        set_dot_backend(DotBackend::Rvv10);
    } else {
        set_dot_backend(DotBackend::Scalar);
    }

    // 5. Initialize global coalescing free-list kernel heap (`24 MiB` above `__heap_start`).
    let heap_start = &raw mut __heap_start;
    // SAFETY: `__heap_start` marks free physical DRAM above `.bss` and `.stack` at `0x8020_0000+`,
    // well within both QEMU `virt` (`256 MiB`) and Orange Pi RV2 (`2 GiB..8 GiB`) DRAM.
    unsafe {
        init_heap(heap_start, KERNEL_HEAP_BYTES);
    }

    {
        let mut writer = UartWriter::new(&mut uart);
        let _ = writeln!(
            writer,
            "\n[boot] RISC-V 64 S-mode Hart {} online (DTB @ {:#010x}: '{}')",
            hart_id,
            dtb_ptr,
            fdt_info.model_str()
        );
        let _ = writeln!(
            writer,
            "[boot] sstatus={:#010x} (FS+VS enabled), timer @ {} Hz, heap @ {:#010x} ({} MiB)",
            cpu::sstatus(),
            clock.frequency_hz(),
            heap_start as usize,
            KERNEL_HEAP_BYTES / (1024 * 1024),
        );
        if rvv_vlen_bits >= 128 {
            let _ = writeln!(
                writer,
                "[boot] RISC-V Vector 1.0 (RVV 1.0) active: VLEN={}-bit ({}x INT8 lanes/instruction)",
                rvv_vlen_bits,
                rvv_vlen_bits / 8
            );
        } else {
            let _ = writeln!(
                writer,
                "[boot] RISC-V Vector 1.0 unavailable (sstatus.VS=0); falling back to Scalar Rust"
            );
        }
    }

    // 6. Initialize U-Boot `simplefb` HDMI framebuffer (Orange Pi RV2) or QEMU `fw_cfg` `ramfb`.
    let mut fb = RiscvLinearFramebuffer::new(fdt_info.simplefb, fdt_info.fw_cfg_base);
    let fb_online = match fb.init() {
        Ok(info) => {
            let mut writer = UartWriter::new(&mut uart);
            let _ = writeln!(
                writer,
                "[boot] Framebuffer online ({}): {}x{} (stride={}, {:?}, double_buffered={})",
                fb.backend_name(),
                info.width,
                info.height,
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
                "[boot] Linear framebuffer unavailable ({err}); continuing in headless UART mode"
            );
            false
        }
    };

    present_boot_splash_step(
        &mut fb,
        fb_online,
        ARCH_BADGE,
        1,
        5,
        "RV64GCV S-mode & RVV 1.0 online — probing entropy & FAT32 storage...",
    );

    // 7. Initialize `rdcycle`/`rdtime` jitter-seeded CSPRNG (`RngSource`).
    let mut rng = RiscvJitterRng::new();
    let _ = rng.init();
    {
        let mut writer = UartWriter::new(&mut uart);
        let _ = writeln!(
            writer,
            "[boot] Entropy online: RISC-V rdcycle/rdtime Jitter CSPRNG (sample={:#010x})",
            rng.next_u32()
        );
    }

    // 8. Initialize VirtIO-MMIO block storage (`sd.img` FAT32 with `/models/*.klastai`).
    let mut blk = VirtioMmioBlk::from_candidates(&fdt_info.virtio_mmio[..fdt_info.virtio_count]);
    let sd_online = match blk.init() {
        Ok(()) => {
            let blocks = blk.block_count();
            let mib = (blocks * blk.block_size() as u64) / (1024 * 1024);
            let mut writer = UartWriter::new(&mut uart);
            let _ = writeln!(
                writer,
                "[boot] FAT32 block storage online: {} blocks ({} MiB)",
                blocks, mib
            );
            true
        }
        Err(err) => {
            let mut writer = UartWriter::new(&mut uart);
            let _ = writeln!(
                writer,
                "[boot] Block storage unavailable ({err}); StorageActor starting unmounted"
            );
            false
        }
    };

    // 9. Spawn all cooperative KlastOS actors, wiring `AiActor` to real `rdtime`, `rdcycle`, and `VLEN`!
    let is_rv2 = fdt_info.is_spacemit_k1();
    let platform_desc = if is_rv2 {
        DESC_ORANGEPI_RV2
    } else {
        DESC_QEMU_RISCV64
    };
    let ai_hw_caps = AiHardwareCaps {
        cpu_label: if is_rv2 {
            "SpacemiT K1 X60 (RISC-V 64-bit rv64gcv)"
        } else {
            "QEMU RISC-V 64 virt (rv64gcv / SpacemiT K1 profile)"
        },
        rvv_vlen_bits,
        read_ticks: Some(cpu::rdtime),
        read_cycles: Some(cpu::rdcycle),
    };

    let slip_dev = SlipNetDevice::new(NullSlipUart);
    let mut scheduler = Scheduler::new();

    let telemetry_id = scheduler.spawn_with(|| Box::new(TelemetryActor::new()));
    present_boot_splash_step(&mut fb, fb_online, ARCH_BADGE, 2, 5, "TelemetryActor ready");

    let storage_id = scheduler.spawn_with(|| Box::new(StorageActor::new(blk, sd_online)));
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
            "SLIP-Idle (smoltcp + TLS 1.3)",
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

    let gpio_id = scheduler.spawn_with(|| Box::new(GpioActor::new(OrangePiRv2Gpio::new(), true)));
    let ai_id = scheduler.spawn_with(|| Box::new(AiActor::with_hw_caps(ai_hw_caps)));
    present_boot_splash_step(
        &mut fb,
        fb_online,
        ARCH_BADGE,
        5,
        5,
        "GpioActor, AiActor (RVV 1.0), CompositorActor & KlastWM ready",
    );

    let compositor_id =
        scheduler.spawn_with(|| Box::new(CompositorActor::new(fb, fb_online, ARCH_BADGE)));
    let shell_id = scheduler.spawn_with(|| Box::new(ShellActor::new(platform_desc)));

    scheduler.subscribe_ticks(telemetry_id);
    scheduler.subscribe_ticks(compositor_id);
    scheduler.subscribe_ticks(net_id);
    scheduler.subscribe_ticks(storage_id);
    scheduler.subscribe_ticks(gpio_id);
    scheduler.subscribe_ticks(ai_id);
    scheduler.subscribe_ticks(shell_id);

    // 10. Cooperative message-passing event loop.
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
    let mut uart = RiscvConsoleUart::emergency();
    let mut writer = UartWriter::new(&mut uart);
    let _ = writeln!(writer);
    let _ = writeln!(
        writer,
        "============================================================"
    );
    let _ = writeln!(writer, "!!! KLASTOS RISC-V 64 KERNEL PANIC !!!");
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
