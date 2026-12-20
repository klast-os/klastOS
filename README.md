<p align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/art/mochi_hero_banner_light.jpg" />
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/art/mochi_hero_banner.jpg" />
    <img src="docs/assets/art/mochi_hero_banner.jpg" alt="KlastOS v0.1.0 &quot;Mochi&quot; — Pure Actor Microkernel in #![no_std] Rust" width="100%" />
  </picture>
</p>

<h1 align="center">KlastOS — <code>v0.1.0 "Mochi"</code></h1>

<p align="center">
  <strong>Experimental, Non-POSIX, Pure Message-Passing Actor Microkernel in <code>#![no_std]</code> Rust</strong><br />
  <sub>ARMv6 (Raspberry Pi Zero / Zero W) &bull; AArch64 (Raspberry Pi Zero 2 W / Pi 3B+) &bull; GNU GPLv3</sub>
</p>

<p align="center">
  <a href="#live-framebuffer-screenshots">Screenshots</a> &bull;
  <a href="#actor-subsystems">Actor Subsystems</a> &bull;
  <a href="#target-hardware-roadmap">Hardware Roadmap</a> &bull;
  <a href="#mascot--official-wallpapers">Mascot &amp; Wallpapers</a> &bull;
  <a href="#building--running-in-qemu">Quick Start</a> &bull;
  <a href="#github-pages-landing-page">Landing Page</a> &bull;
  <a href="../../releases/latest">Print PDFs (latest release)</a>
</p>

---

**KlastOS** is a clean-room operating system written from scratch in `#![no_std]` Rust (Edition 2024) under the **GNU General Public License v3.0 (`GPL-3.0-only`)**. It discards POSIX legacy—no `fork()`, no integer file descriptors, and no shared-memory multi-threading with mutexes—in favor of **strict actor isolation** over bounded typed IPC mailboxes.

In about **1 MiB** per image (`kernel8.img` on 64-bit AArch64, `kernel.img` on 32-bit ARMv6, `klastos-rv2.bin` on RV64), KlastOS boots directly into a double-buffered graphical desktop featuring its own tiling/monocle window compositor (`KlastWM`) with a first-boot **Welcome & Quick-Start Guide**, an embedded educational programming language & physical-computing runtime (**KlastScript** + `GpioActor` for servos, piezo audio, ultrasonic sonar, DHT sensors, and I2C OLED displays), four classic arcade games (`ArcadeActor`), a `smoltcp` + `embedded-tls` **TLS 1.3** network stack seeded by hardware TRNG, a persistent **FAT32** SD/EMMC storage service with orderly **`shutdown` / `FlushAndSync`** protection, a Plan 9 Acme-inspired modal text editor (`KlastEdit`), and a privacy-hardened native HTML/Markdown reader (`KlastBrowser`).

---

## Live Framebuffer Screenshots

All captures below are direct `1024×768` `XRGB8888` VideoCore IV linear framebuffer dumps from `kernel8.img` running bare-metal in QEMU (`-M raspi3b`):

| Native `256×256` Mochi Boot Splash (`splash.rs`) | `KlastWM` 3-Window Master-Stack Tiling Desktop |
| :---: | :---: |
| <img src="docs/assets/screenshots/boot_splash.png" alt="KlastOS native 256x256 Mochi boot splash screen" width="480" /> | <img src="docs/assets/screenshots/desktop_tiling.png" alt="KlastWM tiling ShellActor, KlastEditActor, and KlastBrowserActor" width="480" /> |
| Step-by-step subsystem progress bar (*Midnight Microkernel* Mochi + cyan aura on `#0D1117`) | `ShellActor` (`ps`, `fw status`) + `KlastEditActor` (Acme tag bar) + `KlastBrowserActor` |

| `klastfetch` (`96×96` Mochi Badge & Telemetry) | Live 2 Hz `top` Actor, Heap & Network Monitor |
| :---: | :---: |
| <img src="docs/assets/screenshots/klastfetch.png" alt="klastfetch command inside ShellActor" width="480" /> | <img src="docs/assets/screenshots/live_top_tui.png" alt="Interactive live 2 Hz top dashboard" width="480" /> |
| Renders `klastos_logo_96.alpha` alongside board, `KlastWM`, actor & heap stats | Zero-mutex IPC telemetry with exact per-actor heap ownership tracking |

---

## Core Architectural Philosophy

- **Zero UNIX/POSIX Legacy:** No `fork()`, no `errno`, no global mutable VFS locks, and no shared-memory threads. Concurrency is modeled purely through asynchronous message passing.
- **Everything Is an Actor (`klastos-kernel`):** Every driver, filesystem, network stack, compositor, and GUI application implements [`Actor`](crates/kernel/src/actor.rs) with 100% private state and a bounded ring-buffer mailbox of typed [`Message`](crates/kernel/src/actor.rs) variants.
- **Per-Actor Heap Attribution:** The coalescing free-list global allocator (`16 MiB` arena) attributes every allocation to the active actor and transfers byte credit across IPC boundaries (`Message::owned_heap_bytes()`) so retained `DrawList` buffers never cause accounting drift. Attribution is measured as the per-turn heap delta plus transferred message bytes (with a 64-byte floor per actor), so an allocation created and freed within the same turn nets to zero — read `ps`/`top` heap numbers as ownership, not as allocation counts.

### Design Boundaries (Non-Goals)

- **No MMU-based isolation:** the MMU stays off; actor isolation comes from Rust's type system and `#![forbid(unsafe_code)]` in `hal`/`gfx`/`services`/`klastscript`, not from page faults. `unsafe` exists only in `kernel` (allocator), `bcm283x` (MMIO), `arch-*`, and the BSPs.
- **Single core, polling instead of interrupts:** secondary cores are parked in `boot.s` and IRQs stay masked at the CPU; the scheduler polls non-blocking hardware FIFOs in `Scheduler::poll_io_and_step`.
- **One address space, one 16 MiB heap** carved from SDRAM above the boot stack; there is no virtual memory, swap, or `fork()` — only actors and owned message passing.
- **One monolithic `Message` enum** in `klastos-kernel` shared by all actors — a deliberate trade-off for fully typed IPC; every actor either matches the variants it cares about or ignores the rest with a catch-all arm.

See the bilingual [OS manual](docs/os-manual) (EN/RO) for the full rationale.
- **Strict Hardware Abstraction & Memory Safety:** `crates/kernel` and `crates/services` contain **zero** inline assembly or MMIO register addresses. Furthermore, `crates/hal`, `crates/gfx`, and `crates/services` enforce `#![forbid(unsafe_code)]` and `#![deny(missing_docs)]`.

---

## Actor Subsystems

| Actor | Module | Responsibilities |
| :--- | :--- | :--- |
| **`CompositorActor`** | [`compositor.rs`](crates/services/src/compositor.rs) | `KlastWM` tiling (**Master-Stack**) & full-screen (**Monocle**) window manager powered by the shared [`klastwm-core`](https://github.com/klast-os/klastwm) (`vendor/klastwm`) engine over the double-buffered VideoCore IV framebuffer. Replays retained client `DrawList` commands, decodes global keyboard chords (`Alt+Enter`, `Alt+Tab`/`Alt+j`/`k`/`Ctrl+N`, `Alt+z`, `Alt+h`/`l`, `Alt+1..9`, `Alt+M`/`Ctrl+T`, `Alt+Q`, `Alt+Shift+Q`/`Ctrl+Alt+Del`), displays the centered first-boot **Welcome & Quick-Start Guide** (`/.welcomed`), and coordinates the **Safe Power-Off** Mochi confirmation screen. |
| **`ShellActor`** | [`shell.rs`](crates/services/src/shell.rs) | Dual-head interactive CLI mirrored live across UART0 (`-serial stdio`) and `KlastWM` terminal windows (supports multiple tiled terminals via `Alt+Enter`). Implements `welcome`/`guide`, `shutdown`/`poweroff`/`halt`, `klastfetch`, FAT32 utilities (`ls`, `cat`, `write`, `append`, `cp`, `mv`, `rm`, `mkdir`, `cd`, `pwd`), `run`/`repl`, `games`, `gpio`, networking commands, and the 2 Hz `top` dashboard. |
| **`KlastEditActor`** | [`editor.rs`](crates/services/src/editor.rs) | Modal text editor (`edit <file>`) running in its own `KlastWM` window with **Normal** (`h/j/k/l`, `i`, `a`, `o`, `x`, `dd`, `yy`, `p`, `u`/`U`, `:w`, `:q`, `:wq`, `:undo`, `:redo`) and **Insert** modes plus a Plan 9 Acme-inspired `[ Save \| Reload \| Exec \| Close ]` top tag bar (`Tab` to focus). Backed by the pure `#![no_std]` + `alloc` [`klastedit/`](crates/services/src/klastedit/) editing core: Acme `Buffer` model (UTF-8 gap buffer, monotonic `rev`/`saved_rev` dirty tracking, FNV-1a `disk_stamp`), transactional undo/redo, `SnarfBuffer` clipboard, and the Phase 1 multi-view editable Acme `TagBar` / `EditView` / `EditorManager` model (window tiling stays in `klastwm-core`). |
| **`KlastBrowserActor`** | [`browser.rs`](crates/services/src/browser.rs) | Native HTML, Markdown & Gemtext reader (`klast [url\|file]`) powered by the shared [`klast-core`](https://github.com/klast-os/klast) (`vendor/klast`) engine. Parses content into a `DomNode` AST, strips `<script>`, `<style>`, cookie banners, and `utm_*`/`fbclid`/`gclid` trackers, rewrites bloated Wikipedia/Reddit URLs, supports `[1]`..`[n]` link jumping (`g <num>`), history (`b`), and Markdown bookmarking (`s` -> `/bookmarks/`). |
| **`ArcadeActor`** | [`arcade/mod.rs`](crates/services/src/arcade/mod.rs) | Classic graphical arcade suite (`games`, `snake`, `tetris`, `pong`, `batty`) running inside dedicated `KlastWM` windows with persistent FAT32 high-score tracking (`/highscores.txt`). |
| **`NetActor`** | [`net.rs`](crates/services/src/net.rs) | Pure `no_std` TCP/IPv4 stack (`smoltcp` DHCPv4, DNS, ICMPv4, SNTPv4, TCP) + **TLS 1.3** client (`embedded-tls` AES-128-GCM / P-256 ECDHE) seeded by the BCM283x Hardware TRNG, operating over SLIP-over-UART1 (`tools/slip_gateway.py`) with a built-in virtual gateway fallback. |
| **`StorageActor`** | [`storage.rs`](crates/services/src/storage.rs) | Exclusive owner of the BCM283x Arasan EMMC/SDHC block driver and `embedded-sdmmc` FAT32 + VFAT LFN filesystem (including persistent dot-file markers such as `/.welcomed`), cooperative `2 KiB` chunked binary streaming (`StorageCmd::ReadBlob`), and synchronous shutdown flushing (`StorageCmd::FlushAndSync`). |
| **`WifiBootstrapActor`** | [`firmware.rs`](crates/services/src/firmware.rs) | Boot-time dependency sequencer (`Uninitialized` -> `WaitingForFirmware` -> `Ready`) that streams `/firmware/brcmfmac43430-sdio.{bin,txt}` (Pi Zero W) or `brcmfmac43436-sdio.{bin,txt}` (Pi Zero 2 W) from FAT32 with IEEE CRC-32 verification while keeping UI & UART actors responsive. |
| **`TelemetryActor`** | [`telemetry.rs`](crates/services/src/telemetry.rs) | Periodic kernel heartbeat emitter and microsecond IPC `Ping`/`Pong` round-trip latency profiler. |
| **`GpioActor`** | [`gpio.rs`](crates/services/src/gpio.rs) | Isolated physical-computing service enforcing a 19-pin user-safe 40-pin header allowlist (protecting UART/SPI/SD-EMMC/Wi-Fi buses), supporting digital I/O, `50 Hz` `SG90` servo PWM, passive piezo buzzer tones (`50..8000 Hz`), `DHT11`/`DHT22` sensors, `HC-SR04` ultrasonic sonar, and `128×64` `SSD1306` I2C1 OLED displays. |
| **`ScriptActor`** | [`script.rs`](crates/services/src/script.rs) | Hosts the KlastScript VM (`run <file.ks>`, `repl`) with a 256-step cooperative budget per turn, resumable host calls (`input`, `sleep_ms`, `gpio_*`, `servo_write`, `tone`, `dht_read`, `ultrasonic_cm`, `oled_*`, `geo_*`, `canvas_*`), TUI dialogs, and `Ctrl+C` / `kill` / `PrepareShutdown` cleanup. |
| **`DemoMonitorActor`** | [`demo.rs`](crates/services/src/demo.rs) | Live system-monitor window spawned via `spawn demo`: heap gauges, message-routing activity bars, and the active actor table. |

---

## Target Hardware Roadmap

| Milestone | Target Hardware & Subsystems | Architecture / Target | Status |
| :--- | :--- | :--- | :--- |
| **Milestone 1** | Raspberry Pi Zero / Zero W (BCM2835) + Actor Scheduler + UART CLI | ARMv6K (`targets/armv6k-none-eabihf.json`) | **Implemented** |
| **Milestone 2** | Raspberry Pi Zero 2 W / Pi 3B+ (BCM2837) + VideoCore IV Double-Buffered FB | AArch64 (`aarch64-unknown-none`) | **Implemented** |
| **Milestone 3** | `klastos-gfx` 2D Rasterizer, Mochi Boot Splash & `KlastWM` Tiling/Monocle WM | ARMv6K & AArch64 | **Implemented** |
| **Milestone 4** | `NetActor` (`smoltcp` + BCM283x HRNG + `embedded-tls` TLS 1.3 + HTTP/HTTPS) | ARMv6K & AArch64 | **Implemented** |
| **Milestone 5** | Persistent Storage (`StorageActor`, EMMC/SD, FAT32, `ReadBlob`) + CLI & `top` | ARMv6K & AArch64 | **Implemented** |
| **Milestone 6** | Modal Editor (`KlastEdit` + Acme Tag Bar), `KlastBrowserActor` & `klastfetch` | ARMv6K & AArch64 | **Implemented** |
| **Milestone 7** | Native `CYW43430` / `CYW43436` SDIO Wi-Fi Driver (`ReadBlob` sequencer ready) | Pi Zero W & Pi Zero 2 W | **Pipeline Ready** |
| **Milestone 8** | Orange Pi RV2 (SpacemiT K1, RV64GCV + RVV 1.0) + `AiActor` / `klast-ai` INT8 Nano-Transformer, QEMU `virt` | RV64GC (`riscv64gc-unknown-none-elf`) | **Implemented** |
| **Milestone 9** | x86-64 Legacy BIOS PC port (`crates/arch-x86_64` + `crates/bsp-x86-pc`): Limine boot protocol, GDT/IDT/8259 PIC, 8254 PIT 1 kHz tick, i8042 PS/2 keyboard, ATA PIO LBA28 storage, PC speaker, ACPI S5 power-off — boots `KlastWM` + `KlastScript` + `ArcadeActor` + `klast` browser + `AiActor` on a Lenovo ThinkPad T61 or `qemu-system-x86_64` | x86-64 (`x86_64-unknown-none`) | **Implemented** |
| **Future** | Allwinner H3 BSP (Orange Pi PC Plus) | ARMv7-A (`armv7a-none-eabihf`) | Planned |

---

## Mascot & Official Wallpapers

<img src="assets/klastos_logo.jpeg" alt="Mochi — Official Mascot of KlastOS" width="180" align="right" />

**Mochi** (`assets/klastos_logo.jpeg`) is the official mascot of **KlastOS** and gives the inaugural release line its codename, **`v0.1.0 "Mochi"`**. Like the rest of KlastOS, all Mochi artwork, alpha masks, banners, and wallpapers are distributed under the **GNU General Public License v3.0 (`GPL-3.0-only`)**.

At compile time, [`crates/gfx/build.rs`](crates/gfx/build.rs) watches `../../assets/klastos_logo.jpeg`, decodes baseline JPEG luminance with zero external dependencies, and resamples via a separable **Lanczos3** filter into three bare-metal assets embedded into `klastos-gfx`:
- `klastos_logo_256_midnight.rgb` (`256×256×3`, 192 KiB) — *Midnight Microkernel* Mochi sprite (ice-white fur, glossy dark eyes & woodcut ink, white sticker rim, isotropic electric-cyan `#28C8F4` aura, and white `klastOS` wordmark) rendered on the native `#0D1117` boot splash by [`crates/gfx/src/splash.rs`](crates/gfx/src/splash.rs).
- `klastos_logo_256.alpha` (`256×256`, 64 KiB) — 8-bit alpha mask (`alpha = 255 - luminance`) used for `SplashTheme::LIGHT` (`#1A1A1A` on `#F5F5F0`).
- `klastos_logo_96.alpha` (`96×96`, 9 KiB) — rendered inside `ShellActor` when invoking `klastfetch`.

<br clear="both" />

### Official Desktop Wallpapers (`docs/assets/wallpapers/`)

| Mochi Midnight Microkernel (Dark) | Mochi Plan-9 Parchment (1080p Light) | Mochi Kernel Blueprint (1080p Grid) |
| :---: | :---: | :---: |
| <a href="docs/assets/wallpapers/mochi_midnight_dark.jpg"><img src="docs/assets/wallpapers/mochi_midnight_dark.jpg" alt="Mochi Midnight Microkernel dark wallpaper" width="300" /></a> | <a href="docs/assets/wallpapers/mochi_acme_parchment.png"><img src="docs/assets/wallpapers/mochi_acme_parchment.png" alt="Mochi Plan-9 Parchment 1080p wallpaper" width="300" /></a> | <a href="docs/assets/wallpapers/mochi_blueprint_1080p.png"><img src="docs/assets/wallpapers/mochi_blueprint_1080p.png" alt="Mochi Kernel Blueprint 1080p wallpaper" width="300" /></a> |
| [`mochi_midnight_dark.jpg`](docs/assets/wallpapers/mochi_midnight_dark.jpg) | [`mochi_acme_parchment.png`](docs/assets/wallpapers/mochi_acme_parchment.png) | [`mochi_blueprint_1080p.png`](docs/assets/wallpapers/mochi_blueprint_1080p.png) |

*(Transparent PNG brand marks for dark and light surfaces are also available in [`docs/assets/mochi_mark_dark.png`](docs/assets/mochi_mark_dark.png) and [`docs/assets/mochi_mark_light.png`](docs/assets/mochi_mark_light.png).)*

---

## Workspace Layout

```text
klastos/
├── .cargo/config.toml              # Target configs + build-std = ["core", "alloc"]
├── .github/workflows/pages.yml     # Automated GitHub Pages deployment from ./docs
├── assets/
│   └── klastos_logo.jpeg           # Canonical 2048x2048 Mochi logo read by crates/gfx/build.rs
├── docs/                           # Self-contained GitHub Pages landing page (.nojekyll)
│   ├── index.html                  # Landing page (Midnight/Acme themes, screenshots & shell preview)
│   ├── styles.css                  # Zero-tracker responsive stylesheet
│   ├── app.js                      # Theme switcher, lightbox, copy buttons & mini-REPL
│   └── assets/                     # Hero banner, 1080p Mochi wallpapers, brand marks & QEMU captures
├── vendor/                         # GitHub Organization submodules (`git clone --recurse-submodules`)
│   ├── klast/                      # Standalone cross-platform Klast browser repo (`crates/klast-core`)
│   └── klastwm/                    # Standalone Linux/BSD KlastWM repo (`crates/klastwm-core`)
├── targets/
│   └── armv6k-none-eabihf.json     # ARM1176JZF-S (ARMv6K + VFPv2 hard-float) target spec
├── crates/
│   ├── hal/                        # Pure no_std traits: Uart, Clock, Rng, Framebuffer, Gpio, Net, BlockDevice
│   ├── gfx/                        # Software 2D rasterizer, 8x16 font, OLED 128x64, splash.rs & Lanczos3 build.rs
│   ├── bcm283x/                    # BCM2835/BCM2837 drivers (UART, Timer, HRNG, Mailbox FB, GPIO/PWM/I2C1, EMMC)
│   ├── kernel/                     # Coalescing free-list heap (per-actor attribution) + Actor Scheduler + IPC
│   ├── klastscript/                # Bilingual-ready educational language (lexer, AST parser, bytecode VM)
│   ├── services/                   # Telemetry, Compositor, Net, Storage, Firmware, GPIO, Arcade, Edit, Browser, Shell
│   ├── arch-arm/                   # 32-bit ARMv6K/ARMv7-A boot.s, self-relocator, VFPv2 init, vectors & WFI halt
│   ├── arch-aarch64/               # 64-bit ARMv8-A boot.s (EL2->EL1, secondary core WFE park, NEON, VBAR_EL1)
│   ├── arch-x86_64/                # x86-64 Long Mode: port I/O, GDT/IDT/8259 PIC, 8254 PIT, RDTSC, ACPI S5 power-off
│   ├── bsp-rpi-zero/               # BCM2835 BSP (PERIPHERAL_BASE = 0x2000_0000) -> kernel.img
│   ├── bsp-rpi3/                   # BCM2837 BSP (PERIPHERAL_BASE = 0x3F00_0000) -> kernel8.img
│   ├── bsp-orangepi-rv2/           # SpacemiT K1 BSP (OpenSBI + ramfb + virtio-blk) -> klastos-rv2.bin
│   └── bsp-x86-pc/                 # x86-64 PC BSP (Limine, COM1+kbd, ATA PIO, PC speaker) -> klastos-x86-pc ELF + T61 ISO
├── examples/
│   ├── en/                         # 19 English KlastScript (.ks) demos & 11 breadboard electronics projects
│   └── ro/                         # 19 matching Romanian KlastScript (.ks) demos & electronics projects
├── tools/
│   ├── fetch_firmware.py           # Downloads or copies brcmfmac43430/43436 SDIO Wi-Fi blobs into /firmware/
│   ├── mkfat32.py                  # Pure-Python 64 MiB MBR+FAT32 sd.img generator (/examples, /manual, /os-manual)
│   ├── slip_gateway.py             # Host SLIP-over-UART1 DHCPv4/DNS/SNTPv4/HTTP/TLS 1.3 bridge
│   └── build_manual_pdf.sh + compile_*_typst.py + blurb_spine.py  # Blurb 6x9 Paperback & Wire-O PDF pipeline -> dist/print/
├── Makefile                        # Multi-board build, no_std audit, FAT32 sd.img & QEMU runner
└── justfile                        # Convenience task aliases
```

---

## Building & Running in QEMU

### 0. Clone with Submodules (`klast` & `klastwm`)

KlastOS shares its `#![no_std]` + `alloc` window manager engine (`klastwm-core`) and web/Markdown browser engine (`klast-core`) with the standalone [**klastwm**](https://github.com/klast-os/klastwm) (Linux/BSD X11 & Wayland) and [**klast**](https://github.com/klast-os/klast) (Linux/BSD/macOS/Windows) repositories via Git submodules in `vendor/klast` and `vendor/klastwm`:

```sh
git clone --recurse-submodules https://github.com/klast-os/klastOS.git
# Or inside an existing clone:
git submodule update --init --recursive
```

Submodules are pinned by commit SHA; `vendor/klastwm` is additionally tagged `v0.2.0` upstream — when updating a submodule, prefer moving the pin to a release tag.

### 1. Build All Targets (`kernel.img` + `kernel8.img` + `klastos-rv2.bin` + x86-64 ELF)

During `cargo build`, `crates/gfx/build.rs` watches `../../assets/klastos_logo.jpeg` and automatically generates `klastos_logo_256.alpha` and `klastos_logo_96.alpha` in Cargo's `OUT_DIR`:

```sh
make build              # Builds ARMv6 kernel.img + AArch64 kernel8.img + RV64 klastos-rv2.bin (~1 MiB each) + x86-64 klastos-x86-pc ELF
make fetch-firmware     # Optional: populates /firmware/ on sd.img with CYW43430 & CYW43436 blobs
make check-nostd        # Verifies 100% #![no_std] dependency graph across all four targets
```

### 1b. x86-64 PC: Bootable Hybrid ISO/USB + QEMU

The x86-64 port boots via the **Limine** boot protocol (Legacy BIOS). `make build-t61-iso` produces a bootable hybrid ISO/USB image at `dist/klastos-x86_64-t61.iso` (requires `limine` + `xorriso`, e.g. `brew install limine xorriso`); flash it to a USB stick with `dd` and boot it on real hardware (e.g. a ThinkPad T61) via the `F12` boot menu:

```sh
make build-t61-iso      # -> dist/klastos-x86_64-t61.iso (El Torito + isohybrid MBR, Limine bios-install)
make run-x86_64         # Boot the ISO in qemu-system-x86_64 (-M pc) with sd.img as ATA primary master
```

On x86-64, `GpioActor` runs in a safe mock/simulation mode (PC speaker tones, simulated DHT/sonar/OLED) while `klast-ai` CPU inference stays fully active; `shutdown` flushes FAT32 and powers off via ACPI S5 (QEMU `0x604` fallback).

### 2. Launch Graphical Desktop + UART Shell in QEMU

Immediately after `FramebufferDevice::init()`, KlastOS clears the screen to `#0D1117`, renders the centered **`256×256` Mochi boot splash** with a live subsystem progress bar, and transitions into the `KlastWM` workspace:

```sh
# 64-bit AArch64 (Pi Zero 2 W / 3B+) with live host SLIP-over-UART1 TCP & TLS 1.3 gateway:
make run-net-rpi-zero2

# 32-bit ARMv6 (Pi Zero / Zero W) with live host SLIP-over-UART1 TCP & TLS 1.3 gateway:
make run-net-rpi-zero

# Standalone mode (built-in virtual gateway fallback without host SLIP daemon):
make run-rpi-zero2
make run-rpi-zero

# x86-64 Legacy BIOS PC (Limine boot ISO, ThinkPad T61 / qemu-system-x86_64 -M pc):
make run-x86_64
```

*(Pass `QEMU_DISPLAY="-display none"` for headless UART-only execution, or press `Ctrl-A` then `X` in the terminal to exit QEMU.)*

### 3. First-Boot Guide, `KlastWM` Shortcuts & Interactive Commands Inside `klastos> `

On your **first boot** (whenever `/.welcomed` is not yet present on the FAT32 microSD card), `CompositorActor` automatically opens a centered **Welcome & Quick-Start Guide** modal featuring **Mochi** (`640×480` and `800×600+` compatible). Press `Enter`, `Space`, or `Esc` to dismiss it and save `/.welcomed`, or type `welcome` (alias `guide`) at any time to re-open it.

- `welcome` / `guide` — print the 70-column Quick-Start Cheat-Sheet card and re-open the graphical Welcome modal
- `klastfetch` — render the `96×96` **Mochi** badge (`klastos_logo_96.alpha`) alongside OS, mascot, architecture, board, `KlastWM` geometry, uptime, actor turns, and heap usage
- `splash` (or `wm splash`) — re-display the full-screen `256×256` **Mochi** boot splash overlay
- `run [--bg] <file.ks>` / `repl` — execute a **KlastScript** program (e.g., `run /examples/en/hello.ks` or `run /examples/ro/salut.ks`) in an isolated `ScriptActor`, or open the interactive `ks> ` REPL
- `edit <filename>` — open `KlastEditActor` with Normal/Insert/Command modes and Plan 9 Acme `[ Save | Reload | Exec | Close ]` tag bar
- `klast [url_or_md_file]` — open `KlastBrowserActor` (defaults to `/bookmarks.md`) over HTTP/TLS 1.3 or FAT32 with tracker stripping, `j`/`k` scrolling, `g <num>` link jumping, `b` back, and `s` Markdown export
- `games` / `snake` / `tetris` / `pong` / `batty` — browse and launch built-in graphical arcade games with persistent `/highscores.txt`
- `gpio [status|mode|write|read|trace]` — inspect or drive the 19 user-safe Raspberry Pi GPIO header pins
- `ls [path]` / `cat <file>` / `write <file> <text>` / `append <file> <text>` / `cp` / `mv` / `rm` / `mkdir` / `pwd` / `cd` — persistent FAT32 file management via `StorageActor`
- `fw [status|reload]` — inspect or reload chunked `/firmware/` `CYW43` SDIO blobs via `StorageCmd::ReadBlob`
- `ps` / `top` / `mem` / `uptime` — inspect actor states, inbox depths, per-actor heap usage, or launch the live 2 Hz `top` dashboard (`q` to exit)
- `net status` / `net ntp` / `ping [host]` / `fetch <http(s)://...>` — query IPv4/TLS 1.3 state, sync SNTPv4 clock, send ICMPv4 echo, or fetch web pages
- `wm` & global `KlastWM` shortcuts — `Alt+Enter` (`wm term`, spawn new terminal window), `Alt+Tab` / `Alt+j` / `Ctrl+N` (`wm focus next`), `Alt+k` (`wm focus prev`), `Alt+z` (`wm zoom`, promote to Master), `Alt+h` / `Alt+l` (`wm mfact -/+`), `Alt+1..9` (`wm tag <1..9>`), `Alt+M` / `Ctrl+T` (`wm layout toggle`), `Alt+Q` (`wm close <id>`), `spawn demo`
- `shutdown` / `poweroff` / `halt` (or `Alt+Shift+Q` / `Ctrl+Alt+Del`) — broadcast `SystemCmd::PrepareShutdown` to stop running scripts/apps, execute `StorageCmd::FlushAndSync` on `StorageActor`, display Mochi's *"SD card synced. It is now safe to unplug your Raspberry Pi."* screen, and park the CPU in low-power `WFI`/`WFE` halt

### 4. Tests & Print Manuals (`6 × 9 in` Paperback & Wire-O Softcover)

```sh
make test-examples      # Host-side: every examples/en|ro/*.ks must parse & match manual listings
make test-services      # Host-side: First-Boot /.welcomed modal, Alt+... WM chords & safe shutdown
make manual-pdf         # Volume II (6x9 Paperback): KlastScript & Electronics manual (EN/RO) -> dist/print/
make os-manual-pdf      # Volume I  (6x9 Paperback): KlastOS System manual (EN/RO) -> dist/print/
make wireo-pdf          # Both volumes (6x9 Wire-O Softcover, 22mm punch gutter, >=72 even pp) -> dist/print/wireo/
make all-docs           # Both 6x9 Paperback manuals + regenerate 64 MiB FAT32 sd.img
```

The print pipeline (`tools/build_manual_pdf.sh` driving `tools/compile_os_manual_typst.py`, `tools/compile_manual_typst.py`, `tools/prepare_print_assets.py`, `tools/generate_electronics_svgs.py`, and `tools/blurb_spine.py`) supports both **Blurb `6 × 9 in` (`152.4 × 228.6 mm`) Trade Paperback** (`dist/print/*-6x9.pdf`) and **Blurb `6 × 9 in` Wire-O Lay-Flat Softcover** (`dist/print/wireo/*-wireo-6x9.pdf`, with a `22 mm` punch-hole safe inner gutter, automatic `>= 72` even-page *Lab Notes & Breadboard Sketches* padding, and spineless full-bleed front/back covers). It needs only `python3`, a `typst` binary, and a sans-serif font with Romanian diacritics (DejaVu Sans / Liberation Sans / Helvetica Neue). The `dist/` output folder is git-ignored; print-ready PDFs are built in CI and published as assets of each GitHub release — see [Print PDFs](../../releases/latest).

### 5. Booting on Real Raspberry Pi Hardware

Format a microSD card as MBR + FAT32 (`bootfs`), place standard Raspberry Pi firmware (`bootcode.bin`, `start.elf`, `fixup.dat`) alongside either `kernel.img` (**Pi Zero / Zero W**) or `kernel8.img` (**Pi Zero 2 W / Pi 3B+**, with `arm_64bit=1` in `config.txt`), and optionally copy `/welcome.txt`, `/bookmarks.md`, and `/firmware/brcmfmac4343*-sdio.{bin,txt}` to the root directory.

---

## GitHub Pages Landing Page

A zero-dependency static landing page lives in [`docs/`](docs/index.html) and works out-of-the-box with both GitHub Pages deployment modes:
1. **GitHub Actions (Automatic):** [`.github/workflows/pages.yml`](.github/workflows/pages.yml) deploys `./docs` whenever changes land on `main` (set *Settings -> Pages -> Source* to **GitHub Actions**).
2. **Branch `/docs` Folder:** Set *Settings -> Pages -> Source* to **Deploy from a branch (`main` / `/docs`)**; [`docs/.nojekyll`](docs/.nojekyll) ensures assets are served untouched.

To preview the landing page locally:

```sh
python3 -m http.server 8000 -d docs
```

---

## Contributors

- **Dragoş Iorgulescu** — lead developer and project author
- **Google Antigravity (Gemini, "Carbon 4 High")** — AI pair-programming assistant (design and implementation aid)
- **Mistral Vibe** — AI coding agent (code review, documentation fixes, release CI)

## License

Copyright (C) 2026 KlastOS Contributors.  
KlastOS, its source code, and the **Mochi** mascot artwork (`assets/klastos_logo.jpeg`, banners, and wallpapers) are licensed under the [GNU General Public License v3.0](LICENSE) (`GPL-3.0-only`).
