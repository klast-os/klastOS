# KlastOS

**KlastOS** is an experimental, non-POSIX, pure message-passing / actor-based microkernel operating system written from scratch in `#![no_std]` Rust under the **GNU General Public License v3.0 (GPLv3)**.

## Core Architectural Philosophy

- **Zero UNIX/POSIX Legacy:** No `fork()`, no POSIX file descriptors, and no shared-memory multi-threading with mutexes.
- **Everything Is an Actor:** Every subsystem—telemetry, VideoCore IV framebuffer HUD (`DisplayActor`), interactive shell (`ShellActor`), future `smoltcp` + `embedded-tls` (TLS 1.3) networking, `KlastWM`-style tiling/stacking framebuffer compositor, and native `klast` browser actor—is an isolated [`Actor`](crates/kernel/src/actor.rs) with private state and a bounded typed message inbox.
- **Strict Hardware Abstraction (`klastos-hal`):** `crates/kernel` and `crates/services` are 100% architecture-agnostic (containing zero hardware registers or inline assembly). Furthermore, `crates/hal` and `crates/services` enforce `#![forbid(unsafe_code)]`.

## Target Hardware Roadmap

| Milestone | Target Hardware | Architecture / Target | Status |
| :--- | :--- | :--- | :--- |
| **Milestone 1** | Raspberry Pi Zero / Zero W (BCM2835) | ARMv6K (`targets/armv6k-none-eabihf.json`) | Implemented |
| **Milestone 2** | Raspberry Pi Zero 2 W / Pi 3B+ (BCM2837) + VideoCore IV FB | AArch64 (`aarch64-unknown-none`) | Implemented |
| **Future** | Allwinner H3 (Orange Pi PC Plus) | ARMv7-A (`armv7a-none-eabihf`) | Planned |
| **Future** | 64-bit RISC-V SBCs / QEMU `virt` | RV64GC (`riscv64gc-unknown-none-elf`) | Planned |

## Workspace Layout

```text
klastos/
├── .cargo/config.toml          # Target configs + build-std = ["core", "alloc"]
├── targets/
│   └── armv6k-none-eabihf.json # ARM1176JZF-S (ARMv6K + VFPv2 hard-float) target spec
├── crates/
│   ├── hal/                    # Pure no_std traits: UartDevice, ClockSource, RngSource, FramebufferDevice, NetDevice
│   ├── bcm283x/                # Shared BCM2835/BCM2837 drivers (UART, Timer, Mailbox, double-buffered Framebuffer)
│   ├── kernel/                 # Coalescing free-list heap allocator + cooperative Actor Scheduler
│   ├── services/               # TelemetryActor, DisplayActor (splash + live status bar), and ShellActor
│   ├── arch-arm/               # 32-bit ARMv6K/ARMv7-A boot.s, self-relocator, VFPv2 init & exception vectors
│   ├── arch-aarch64/           # 64-bit ARMv8-A boot.s (EL2->EL1, secondary core WFE park, NEON, VBAR_EL1)
│   ├── bsp-rpi-zero/           # BCM2835 BSP (PERIPHERAL_BASE = 0x2000_0000) -> kernel.img
│   └── bsp-rpi3/               # BCM2837 BSP (PERIPHERAL_BASE = 0x3F00_0000) -> kernel8.img
├── Makefile                    # Automated multi-board build & QEMU runner
└── justfile                    # Convenience task aliases
```

## Building & Running in QEMU

### Build Both Targets (`kernel.img` + `kernel8.img`)

```sh
make build
```

Or build an individual target:

```sh
make build-rpi-zero     # ARMv6  -> kernel.img
make build-rpi-zero2    # AArch64 -> kernel8.img
```

### Launch in QEMU (Graphical Framebuffer Window + UART Shell on `stdio`)

```sh
# 64-bit AArch64 (Raspberry Pi Zero 2 W / Pi 3B+ on QEMU -M raspi3b):
make run-rpi-zero2

# 32-bit ARMv6 (Raspberry Pi Zero / Zero W on QEMU -M raspi0):
make run-rpi-zero
```

*(Pass `QEMU_DISPLAY="-display none"` for headless UART-only execution.)*

Inside the `klastos> ` prompt over `-serial stdio`, try:
- `help` — list built-in shell commands
- `actors` — inspect active actors (`telemetry`, `display`, `shell`) and live message queue counters
- `mem` — inspect coalescing free-list kernel heap usage, peak memory, and fragmentation
- `uptime` — read 1 MHz System Timer ticks and formatted uptime
- `ping` — dispatch a typed `Message::Ping` to `TelemetryActor` and measure cooperative round-trip latency in microseconds
- `echo <text>` — echo arbitrary text back over UART
- `clear` — clear terminal screen

*(Press `Ctrl-A` followed by `X` in the terminal to exit QEMU.)*

## License

Copyright (C) 2026 KlastOS Contributors.
Licensed under the [GNU General Public License v3.0](LICENSE) (`GPL-3.0-only`).
