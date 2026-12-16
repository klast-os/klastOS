# Chapter 2: Hardware Targets, Boot Process & Installation

## 2.1 Supported Hardware Platforms & Portability Matrix

KlastOS separates CPU instruction-set bring-up (`crates/arch-*`), System-on-Chip peripheral drivers (`crates/bcm283x`), and board memory/pin wiring (`crates/bsp-*`) so the exact same kernel and actor services compile unmodified across 32-bit and 64-bit architectures:

| Platform / Board | SoC & CPU Core | Rust Target Triple | Kernel Image & Load Addr | MMIO Base | Status |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Raspberry Pi Zero / Zero W / Pi 1** | Broadcom **BCM2835**, ARM1176JZF-S (`1 GHz`, ARMv6K + VFPv2) | `targets/armv6k-none-eabihf.json` | `kernel.img` @ `0x0000_8000` | `0x2000_0000` | **Tier 1 Supported** (Hardware & QEMU `-M raspi0`) |
| **Raspberry Pi Zero 2 W / Pi 3 (B, B+, A+)** | Broadcom **BCM2837 / 2837B0**, Quad Cortex-A53 (`64-bit` ARMv8-A + NEON) | `aarch64-unknown-none` | `kernel8.img` @ `0x0008_0000` | `0x3F00_0000` | **Tier 1 Supported** (Hardware & QEMU `-M raspi3b`) |
| **Milk-V Duo S / QEMU `virt` (RISC-V)** | Sophgo **SG2000** (C906 `64-bit` RV64GC) / Generic Virt | `riscv64gc-unknown-none-elf` (`-C code-model=medany`) | `Image` @ `0x8020_0000` | Board DTB | **Portability Target** (`.cargo/config.toml` & HAL ready) |

### Raspberry Pi Zero / Zero 2 W vs. Raspberry Pi 3 (Model B, B+ & A+) Hardware Comparison

Because `klastos-bsp-rpi3` (`kernel8.img`) targets the `BCM2837` / `BCM2837B0` SoC peripheral base (`0x3F00_0000`) directly via VideoCore IV Mailbox, PL011/MiniUART, Arasan EMMC, and GPIO registers, the exact same `kernel8.img` binary boots unmodified across **Raspberry Pi Zero 2 W** (`1.0 GHz`, `512 MB` RAM), **Raspberry Pi 3 Model B** (`1.2 GHz`, `1 GB` RAM), **Raspberry Pi 3 Model B+** (`1.4 GHz`, `1 GB` RAM), and **Raspberry Pi 3 Model A+** (`1.4 GHz`, `512 MB` RAM):

![Side-by-Side Scale Comparison: Raspberry Pi Zero / Zero 2 W vs. Raspberry Pi 3 Model B / B+](../../assets/manual/vec_elec_boards_en.svg)
*Figure 2.0 — True `1:1` physical scale comparison between **Raspberry Pi Zero / Zero 2 W** (`65 × 30 mm`) and **Raspberry Pi 3 Model B / B+** (`85 × 56 mm`; Model A+ trims the Ethernet/4-USB bay at `65 × 56 mm`), oriented vertically with `microSD` at the top to match Pin 1 (`3.3V`, top-left square pad) across all GPIO wiring diagrams.*

#### Identical 40-Pin GPIO Pinout & Pi 3 B+ PoE Header Caution

Across **Raspberry Pi Zero / Zero W**, **Raspberry Pi Zero 2 W**, and **Raspberry Pi 3 (Model B, B+, and A+)**:
- **100% Identical 40-Pin GPIO Header:** The `2 × 20` (`2.54 mm` pitch) header layout is physically and electrically identical on every board. Every power rail (`3.3V` on `Pins 1, 17`; `5V` on `Pins 2, 4`; `GND` on `Pins 6, 9, 14, 20, 25, 30, 34, 39`) and every `GpioActor`-allowlisted BCM channel (`17, 27, 22, 23, 24, 25, 18, 12, 4, 2, 3`, plus `5, 6, 13, 16, 19, 20, 21, 26`) occupies the exact same physical pin position. Consequently, **all 11 breadboard wiring diagrams and all `.ks` programs in the KlastScript manual run without changing a single wire or line of code**.

> **Hardware Warning — 4-Pin PoE Header on Raspberry Pi 3 Model B+:** Immediately adjacent to `Pins 37–40` of the 40-pin GPIO block on the **Pi 3 Model B+** sits a separate **`2 × 2` (4-pin) PoE header** carrying raw `RJ45` Ethernet transformer center-taps for an official PoE HAT. **Do not connect breadboard jumper wires or sensors to this 4-pin PoE header**; always orient wires from **Pin 1 (`3.3V`, square pad near the `microSD` end)** on the main 40-pin header.

| Specification | Pi Zero / Zero W | Pi Zero 2 W | Pi 3 Model B / B+ *(and A+)* |
| :--- | :--- | :--- | :--- |
| **Dimensions** | `65 × 30 mm` | `65 × 30 mm` | `85 × 56 mm` (`3B` / `3B+`); `65 × 56 mm` (`3A+`) |
| **Video, USB & LAN Ports** | `mini-HDMI` + `1 × micro-USB OTG` + `micro-USB PWR` | `mini-HDMI` + `1 × micro-USB OTG` + `micro-USB PWR` | Full-size `HDMI` + `4 × USB-A` + `RJ45` (`3B` `100M` / `3B+` `GbE-USB2`); `1 × USB-A`, no `RJ45` (`3A+`) |
| **Factory-Soldered 40-Pin GPIO** | Pre-soldered on **`WH`** SKUs (unpopulated on base SKUs) | Pre-soldered on **`Zero 2 WH`** (unpopulated on base SKU) | **Always factory-soldered** on `3B`, `3B+`, `3A+` *(separate 4-pin PoE header on `3B+` — do not use!)* |
| **Kernel Image & SoC** | **`kernel.img`** (`BCM2835` `32-bit` ARMv6K @ `0x8000`) | **`kernel8.img`** (`BCM2837` `64-bit` AArch64 @ `0x80000`) | **`kernel8.img`** (`BCM2837` `1.2 GHz` on `3B`; `BCM2837B0` `1.4 GHz` on `3B+`/`3A+` @ `0x80000`) |
| **USB Host vs. USB Gadget** | Direct `DWC2` OTG: **USB Host** (keyboard via OTG) & **USB Gadget** (`CDC-ECM`) | Direct `DWC2` OTG: **USB Host** (keyboard via OTG) & **USB Gadget** (`CDC-ECM`) | **USB Host-only** on `3B`/`3B+` via onboard `LAN9514`/`LAN7515` hub (direct `USB-A` keyboard; `3A+` retains direct OTG) |
| **Wi-Fi Chipset & Firmware** | `CYW43438` / `43430` (`2.4 GHz`, `brcmfmac43430-sdio`) | `CYW43436` (`2.4 GHz`, `brcmfmac43436-sdio`) | `CYW43438` (`brcmfmac43430-sdio`) on `3B`; **`CYW43455`** (`2.4/5 GHz` 802.11ac, `brcmfmac43455-sdio`) on `3B+` & `3A+` |
| **Recommended Power Supply** | `5V / 1.2A+` adapter or `≥2,000 mAh` USB power bank | `5V / 2.0A` adapter or `≥2,000 mAh` (`2A`) power bank | **`5V / 2.5A` regulated micro-USB supply** (provides high `5V` servo headroom; `≥5,000 mAh` `2A+` bank for portable use) |

### How `const BASE: usize` Unifies BCM2835 and BCM2837

Every peripheral driver in `crates/bcm283x` is parameterized over a compile-time Rust const generic base address (`Pl011Uart<const BASE: usize>`, `SystemTimer<const BASE: usize>`, `Bcm283xEmmc<const BASE: usize>`, `Bcm283xGpio<const BASE: usize>`, `Bcm283xRng<const BASE: usize>`, `Mailbox<const BASE: usize>`). Switching between `BCM2835_PERIPHERAL_BASE` (`0x2000_0000`) and `BCM2837_PERIPHERAL_BASE` (`0x3F00_0000`) incurs zero runtime pointer indirection while enforcing architectural memory barriers (`mmio::peripheral_barrier()` — CP15 `DMB` on ARMv6 and `dmb sy` on AArch64) whenever crossing between distinct SoC peripherals.

### RISC-V (`RV64GC`) Portability Layer

KlastOS's `.cargo/config.toml` pre-configures `[target.riscv64gc-unknown-none-elf]` (`-C code-model=medany`), and `ShellActor` (`klastfetch`) includes RV64GC architecture telemetry. Porting KlastOS to **Milk-V Duo S** or QEMU `-M virt` requires zero changes to `klastos-kernel`, `klastos-gfx`, `klastos-klastscript`, or `klastos-services`—only implementing `crates/arch-riscv64` (`_start`, `mstatus`/`sstatus`, `stvec`, `.bss` clear) and binding `ClockSource` to the RISC-V `mtime` CSR, `UartDevice` to DesignWare 16550A UART, and `BlockDevice` to Cvitek SDHCI / VirtIO-Blk.

---

## 2.2 Stage-by-Stage Bare-Metal Boot Sequence

Unlike desktop PCs that boot via UEFI/BIOS on the main CPU, Broadcom BCM283x Raspberry Pi boards boot **GPU-first**:

```text
 [ Power On ]
      |
      v
 1. VideoCore IV On-Chip ROM  ---> Reads FAT32 partition 1 on microSD
      |
      v
 2. bootcode.bin + start.elf  ---> Initializes SDRAM, reads config.txt,
      |                            loads kernel.img (0x8000) or kernel8.img (0x80000),
      |                            releases ARM core 0 from reset
      v
 3. arch-*/src/boot.s (_start)---> Masks IRQs/FIQs, parks cores 1..3 (wfe),
      |                            drops EL3/EL2 -> EL1h (AArch64) or SVC (ARMv6),
      |                            runs PIC self-relocator, enables VFPv2 / NEON,
      |                            sets VBAR exception table, sets 128 KiB SP, zeroes .bss
      v
 4. kmain (bsp-rpi-*/main.rs) ---> Initializes 16 MiB FreeListAllocator (KERNEL_HEAP),
      |                            brings up PL011 UART0 (115200 8N1) & 1 MHz SystemTimer,
      |                            allocates 1024x768x32bpp double-buffered VC4 Framebuffer
      v
 5. Mochi Native Boot Splash  ---> Renders 256x256 Midnight Mochi sprite + 5-step progress bar
      |                            while initializing EMMC, FAT32, RNG, SLIP, and GPIO
      v
 6. Actor Spawn & Event Loop  ---> Spawns Actors #0..#6, enters cooperative poll_io_and_step()
      |
      v
 7. First-Boot Welcome Check  ---> Probes /.welcomed via StorageActor; if absent, opens Mochi
                                   Quick-Start Guide modal (Enter/Space/Esc writes /.welcomed)
```

### Key Low-Level Bring-Up Details

1. **Exception Level & Mode Transitions:**
   - **AArch64 (`crates/arch-aarch64/src/boot.s`):** Masks `DAIF` (`msr daifset, #0xf`), checks `mpidr_el1 & 0xff` to park secondary Cortex-A53 cores (`1..3`) in a low-power `wfe` loop, drops cleanly from `EL3` (if entered at EL3) to `EL2` (`SCR_EL3 = 0x05b1`) and from `EL2` to **`EL1h`** (`HCR_EL2.RW = 1 << 31`, `CNTHCTL_EL2 |= 0x3` granting EL1 physical timer access, `SPSR_EL2 = 0x03c5`, `eret`). Enables hardware FP/NEON (`CPACR_EL1.FPEN = 3 << 20`) so compiler vectorization never traps, installs a 2,048-byte aligned `_exception_vectors` table in `VBAR_EL1`, zeroes `.bss` via 16-byte `stp xzr, xzr`, and branches to `kmain`.
   - **ARMv6 (`crates/arch-arm/src/boot.s`):** Masks IRQ/FIQ (`cpsid if`), transitions into `SVC` mode (`0x13`), runs a **position-independent self-relocator** (so `kernel.img` boots identically whether loaded at `0x0000_8000` by real Raspberry Pi firmware or at `0x0001_0000` by QEMU's `-M raspi0` loader, flushing D-cache and invalidating I-cache), enables **VFPv2** hardware floating-point (`CPACR` CP10/CP11 `0x00F0_0000`, `FPEXC.EN = 0x4000_0000`), configures `128 KiB` stack `__stack_top`, zeroes `.bss`, and branches to `kmain`.
2. **VideoCore IV Framebuffer & Mochi Boot Splash (`crates/bcm283x/src/framebuffer.rs` & `crates/gfx/src/splash.rs`):**
   - `Bcm283xFramebuffer` exchanges a 16-byte-aligned `PropertyBuffer` over VideoCore Mailbox Channel `8` (`MBOX_CH_PROP`), requesting `1024 × 768` physical pixels with `1024 × 1536` virtual height (`2 × 768` pages for tear-free double-buffered page flipping via `TAG_SET_VIRT_OFFSET = 0x0004_8009`) at `32 bpp` (`Xrgb8888` / `Xbgr8888`) and translating the returned VideoCore bus address via `& 0x3FFF_FFFF`.
   - At compile time, `crates/gfx/build.rs` resamples `assets/klastos_logo.jpeg` using Lanczos3 filtering into `klastos_logo_256_midnight.rgb` (boot splash), `klastos_logo_256.alpha`, and `klastos_logo_96.alpha` (`klastfetch` badge). During boot, `present_boot_splash_step` renders Mochi centered over the Midnight Microkernel palette (`#0D1117` background, `#F0F6FC` foreground, `#38BDF8` progress bar) across 5 hardware-init milestones.
3. **Deterministic Actor Spawn Order (`ActorId(0)..ActorId(6)`):**
   - `ActorId(0)` `TelemetryActor` (`"telemetry"`) -> `ActorId(1)` `StorageActor` (`"storage"`) -> `ActorId(2)` `WifiBootstrapActor` (`"wifi-fw"`) -> `ActorId(3)` `NetActor` (`"net"`) -> `ActorId(4)` `GpioActor` (`"gpio"`) -> `ActorId(5)` `CompositorActor` (`"compositor"`) -> `ActorId(6)` `ShellActor` (`"shell"`).
4. **First-Boot Welcome Modal & Orderly Safe Power-Off (`/.welcomed` & `cpu::park_for_poweroff()`):**
   - Upon bootstrap, `CompositorActor` sends `StorageCmd::ReadFile { path: "/.welcomed" }` to `StorageActor`. On a fresh SD card where `/.welcomed` does not yet exist, `CompositorActor` automatically presents a centered `584 × 370 px` **Welcome & Quick-Start Guide** modal featuring Mochi, `KlastWM` shortcuts, starter commands, and safe shutdown instructions. Dismissing the card with `Enter`, `Space`, or `Esc` writes `/.welcomed` via `StorageActor` so subsequent boots go straight to the terminal (users can re-open it anytime via `welcome` or `guide`).
   - Running `shutdown` (or `poweroff`, `halt`, `Alt+Shift+Q`, or `Ctrl+Alt+Del`) triggers an orderly actor-coordinated halt: `CompositorActor` broadcasts `SystemCmd::PrepareShutdown` to stop running scripts, arcade games, editors, and PWM tones, waits for in-flight file operations via `ShutdownSyncBarrier`, sends `StorageCmd::FlushAndSync` (`BlockDevice::sync`) to `StorageActor`, renders the full-screen Mochi *"SD card synced. It is now safe to unplug your Raspberry Pi."* confirmation screen, and calls `Context::request_system_halt()` so the BSP parks the ARM core in a low-power `wfi`/`wfe` loop (`cpu::park_for_poweroff()`).

---

## 2.3 Building from Source & Preparing a Bootable microSD Card

### Prerequisites (macOS & Linux)

- **Rust Toolchain** with `rust-src` (for `-Z build-std=core,alloc`), **LLVM `ld.lld`** and **`llvm-objcopy`**, **Python 3.9+**, and **QEMU** (`qemu-system-arm` and `qemu-system-aarch64`) for local emulation:
  ```bash
  # macOS (Homebrew)
  brew install rust lld llvm qemu python3 typst
  ```

### Cloning with Submodules & Compiling Both Kernel Images

Because KlastOS pulls in `klast-core` (`vendor/klast`) and `klastwm-core` (`vendor/klastwm`) as Git submodules from the `klast-os` GitHub Organization, clone recursively (or initialize submodules in an existing checkout) before building:

```bash
# Clone KlastOS together with vendor/klast and vendor/klastwm submodules
git clone --recurse-submodules https://github.com/klast-os/klastOS.git
cd klastOS

# (If you already cloned without --recurse-submodules:)
git submodule update --init --recursive

# Build ARMv6 (kernel.img), AArch64 (kernel8.img), and 64 MiB MBR+FAT32 sd.img
make build

# Optional: Stage redistributable Cypress/Broadcom CYW43430 & CYW43436 Wi-Fi blobs into ./firmware/ and sd.img
make fetch-firmware
```

`make build` produces three artifacts in the repository root:
- `kernel.img` (~917 KiB) — 32-bit ARMv6K hard-float binary for **Raspberry Pi Zero / Zero W**.
- `kernel8.img` (~848 KiB) — 64-bit AArch64 binary for **Raspberry Pi Zero 2 W / Pi 3 (Model B, B+, and A+)**.
- `sd.img` (64 MiB) — standard MBR + FAT32 image pre-populated with `/welcome.txt`, `/bookmarks.md`, `/examples/en/*.ks` (English examples), `/examples/ro/*.ks` (Romanian examples), `/manual/*`, `/os-manual/*`, and `/firmware/*` (left clean without `/.welcomed` so the First-Boot Welcome Guide appears automatically on initial boot).

### Flashing & Configuring a Physical Raspberry Pi microSD Card

1. Format a microSD card (2 GB–32 GB) as **MBR + FAT32** (`MS-DOS (FAT32)` in macOS Disk Utility or `mkfs.vfat -F 32` on Linux).
2. Copy the official Raspberry Pi VideoCore GPU firmware files onto the FAT32 root:
   - `bootcode.bin`, `start.elf`, and `fixup.dat` (from the official `raspberrypi/firmware` `boot/` repository).
3. Copy `kernel.img` (Pi Zero / Zero W) **and/or** `kernel8.img` (Pi Zero 2 W / Pi 3 B, B+, A+) onto the root of the SD card, along with `/examples/`, `/manual/`, `/os-manual/`, `/bookmarks.md`, and `/firmware/` (`brcmfmac43430-sdio.{bin,txt}` for Pi Zero W & Pi 3 B; `brcmfmac43436-sdio.{bin,txt}` for Pi Zero 2 W; `brcmfmac43455-sdio.{bin,txt}` for Pi 3 B+ & Pi 3 A+).
4. Create **`config.txt`** in the root of the SD card:
   ```ini
   # KlastOS Bare-Metal Raspberry Pi config.txt
   enable_uart=1
   core_freq=250
   hdmi_force_hotplug=1
   hdmi_group=2
   hdmi_mode=16          # 1024x768 @ 60 Hz
   framebuffer_width=1024
   framebuffer_height=768
   framebuffer_depth=32
   # Automatically selected by start.elf, or pin explicitly:
   # arm_64bit=1         # Uses kernel8.img on Pi Zero 2 W / Pi 3 (B, B+, A+)
   ```
5. *(Optional Configuration Files for Milestone 7 Wireless & Mail Services)*: You may pre-create `/wifi.conf` and `/mail.conf` on the FAT32 root (schemas documented in Chapter 5 and the Appendix).

---

## 2.4 Host Networking (SLIP Gateway & USB `CDC-ECM`) and Running in QEMU

### Running KlastOS in QEMU

```bash
# Boot 64-bit AArch64 (Pi Zero 2 W / Pi 3B+) with graphical window + serial terminal
make run-rpi-zero2

# Boot 32-bit ARMv6 (Pi Zero / Zero W)
make run-rpi-zero

# Boot with live host Internet & TLS 1.3 bridge via tools/slip_gateway.py over UART1
make run-net-rpi-zero2
```

### Serial SLIP & USB Ethernet Gadget (`CDC-ECM`) Connectivity

- **Live SLIP Transport (`v0.1.0` Built-in):** `NetActor` binds `SlipNetDevice` over `MiniUart` (`UART1`) at 115,200 8N1 (`MAC 02:4b:4c:53:54:01`, IPv4 `10.0.2.15/24`, gateway `10.0.2.2`, DNS `10.0.2.3`). When paired with `python3 tools/slip_gateway.py` over a host USB-UART cable or QEMU named pipe, KlastOS performs live DNS lookups, SNTPv4 clock synchronization, ICMP ping, HTTP/1.1, and full **TLS 1.3** HTTPS fetches (`klast https://en.wikipedia.org/wiki/Microkernel`). Even with zero host cable attached, `SlipNetDevice` includes an embedded virtual responder answering `klastos.host` over HTTP and TLS 1.3 for offline verification!
- **USB Ethernet Gadget (`CDC-ECM` over Synopsys DWC2 OTG — Hardware Deployment):** Because `NetActor<D: NetDevice, R, C>` is generic over `klastos_hal::NetDevice`, plugging the `USB` OTG data port of a **Raspberry Pi Zero / Zero 2 W** (or **Pi 3 Model A+**) into a macOS or Linux laptop (with a DWC2 `CDC-ECM` `NetDevice` implementation) exposes a standard plug-and-play virtual Ethernet NIC (`usb0` on Linux, `enX` USB LAN on macOS). Simply enable Internet Sharing on macOS (*System Settings -> General -> Sharing -> Internet Sharing*) or `nmcli connection modify usb0 ipv4.method shared` on Linux, and KlastOS automatically acquires an IPv4 lease and NTP timestamp via `smoltcp` DHCPv4. *(Note: On **Raspberry Pi 3 Model B and B+**, the SoC's DWC2 USB channel sits behind the onboard `LAN9514` / `LAN7515` 4-port USB Host hub & Ethernet bridge, so USB Gadget mode is unavailable on the four `USB-A` ports—use direct `USB-A` keyboard input alongside `SLIP` over `UART1` for host networking.)*

---

## 2.5 Starter How-To: Your First 10 Minutes in KlastOS

Once KlastOS finishes its 1.2-second Mochi boot splash on QEMU (`make run-net-rpi-zero2`) or physical Raspberry Pi hardware, everything in the operating system is driven smoothly from the keyboard without mouse clutter or overlapping pop-ups. Follow this five-step tour to navigate **`KlastWM`**, read manuals and web pages in **`klast`**, write code in **`KlastEdit`**, launch **Arcade games**, and power off safely:

### Step 1 — First-Boot Welcome Guide & System Overview

1. **Dismiss (or Re-Open) the Welcome Modal:** On a fresh SD card (`/.welcomed` absent), **Mochi's Welcome & Quick-Start Guide** appears centered over the desktop. Read the shortcut summary, then press **`Enter`**, **`Space`**, or **`Esc`** to dismiss it and focus `[#1] shell - KlastOS Terminal`. You can re-open this cheat-sheet anytime by typing `welcome` (or `guide`).
2. **Inspect Your Running Machine:** At the `klastos> ` prompt, run:
   ```text
   klastos> klastfetch
   klastos> ps
   klastos> ls
   ```
   `klastfetch` displays Mochi's `96 × 96` emblem alongside board, window, actor, and heap stats; `ps` lists all live actors (`telemetry`, `storage`, `wifi-fw`, `net`, `gpio`, `compositor`, `shell`) and their exact heap ownership; `ls` shows the FAT32 root (`/examples`, `/manual`, `/os-manual`, `/firmware`, `bookmarks.md`, `highscores.txt`, `welcome.txt`). Type `top` for a live 2 Hz dashboard (`q` to return).

### Step 2 — Navigating Tiles, Layouts & Workspaces in `KlastWM`

`KlastWM` arranges every application automatically so windows never hide behind one another:

- **Open Multiple Windows Side-by-Side (`56% : 44%` Master-Stack):** Press **`Alt+Enter`** (or run `wm term`) to spawn a second terminal. Window `#1` takes the left `56%` **Master** column while newer windows stack cleanly on the right `44%` **Stack** column.
- **Move Keyboard Focus & Promote Windows:**
  - Press **`Alt+Tab`**, **`Alt+j` / `Alt+k`**, or serial-safe **`Ctrl+N`** to move the glowing cyan focus border between open tiles (the active tab is marked with `*` in the top `26 px` bar).
  - Press **`Alt+z`** (`wm zoom`) to swap the currently focused stack window into the large left Master pane, or **`Alt+h` / `Alt+l`** (`wm mfact -/+`) to shrink or widen the Master column dynamically.
- **Full-Screen Monocle & Virtual Workspace Tags (`1..9`):**
  - Press **`Alt+M`** (or **`Ctrl+T`**) whenever you want the focused editor, manual, or game to fill 100% of the screen (`[M] MONOCLE`); press **`Alt+M`** again to return to side-by-side tiling (`[]= TILING`).
  - Press **`Alt+1` .. `Alt+9`** (`wm tag <1..9>`) to switch across nine independent workspace tags, and press **`Alt+Q`** to close any focused secondary window (the primary shell `WindowId(1)` is protected against accidental closure).

### Step 3 — Reading Manuals & Browsing the Web Coherently with `klast`

`klast` unifies offline SD-card documentation and encrypted TLS 1.3 web browsing inside one distraction-free reader:

1. **Launch `klast` Beside Your Terminal:** Run `klast` (opens `/bookmarks.md` in a new tiled window and focuses it automatically) or pass a target directly:
   ```text
   klastos> klast /os-manual/index.md
   ```
2. **Scroll & Follow Numbered Links:** Scroll with **`j` / `k`** (or `Up` / `Down`), page through chapters with **`Space`** / **`u`**, and jump to any `[1]`, `[2]`, ... badge by pressing **`g`**, typing the link number, and pressing **`Enter`**. Press **`b`** (or `Backspace`) to step back in history.
3. **Browse Live HTTPS Sites & Save Offline Bookmarks:** When booted with SLIP/network connectivity (`make run-net-rpi-zero2`), press **`o`**, enter a URL such as `https://en.wikipedia.org/wiki/Actor_model`, and press **`Enter`**. `klast-core` automatically strips tracking parameters, rewrites heavy portals to mobile/semantic HTML, and renders clean typography. Press **`s`** on any page to archive a clean Markdown copy under `/bookmarks/<slug>.md`, or **`q`** to close `klast` and return to your shell.

### Step 4 — Editing Code (`KlastEdit`), Running KlastScript & Playing Arcade Games

1. **Edit & Run a Program Side-by-Side:** Run `edit hello.ks` to tile `KlastEdit` next to your shell. Press **`i`** to enter `INSERT` mode, type `print("Hello from KlastOS!")`, press **`Esc`** to return to `NORMAL` mode, and save with **`Ctrl+S`** or `:w` (or press **`Tab`** to highlight the top Plan 9 Acme `[ Save | Reload | Exec | Close ]` bar!). Switch back to the shell with **`Alt+Tab`** and run `run hello.ks` — or try an interactive geometry lab with `run /examples/en/geometry.ks` (`Ctrl+C` stops any running script immediately).
2. **Play Built-In Arcade Classics:** Run `games` to view your persistent `/highscores.txt` leaderboard, then launch **`snake`**, **`tetris`**, **`pong`**, or **`batty`**. Because each game runs as a cooperative 40 Hz `ArcadeActor`, you can play *Tetris* in the right tile while background actors and terminals keep humming smoothly (`P` pauses, `Q` or `Esc` quits).

### Step 5 — Orderly Shutdown Before Unplugging Power

Never pull the power cord while FAT32 writes may be in flight. From any terminal, run **`shutdown`** (or **`poweroff`**, or press **`Alt+Shift+Q`**): KlastOS stops active scripts and games, flushes the SD controller via `StorageActor`, and displays Mochi's confirmation screen (*"SD card synced. It is now safe to unplug your Raspberry Pi."*) before parking the CPU.
