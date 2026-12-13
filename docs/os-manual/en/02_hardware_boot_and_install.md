# Chapter 2: Hardware Targets, Boot Process & Installation

## 2.1 Supported Hardware Platforms & Portability Matrix

KlastOS separates CPU instruction-set bring-up (`crates/arch-*`), System-on-Chip peripheral drivers (`crates/bcm283x`), and board memory/pin wiring (`crates/bsp-*`) so the exact same kernel and actor services compile unmodified across 32-bit and 64-bit architectures:

| Platform / Board | SoC & CPU Core | Rust Target Triple | Kernel Image & Load Addr | MMIO Base | Status |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Raspberry Pi Zero / Zero W / Pi 1** | Broadcom **BCM2835**, ARM1176JZF-S (`1 GHz`, ARMv6K + VFPv2) | `targets/armv6k-none-eabihf.json` | `kernel.img` @ `0x0000_8000` | `0x2000_0000` | **Tier 1 Supported** (Hardware & QEMU `-M raspi0`) |
| **Raspberry Pi Zero 2 W / Pi 3 B+** | Broadcom **BCM2837**, Quad Cortex-A53 (`64-bit` ARMv8-A + NEON) | `aarch64-unknown-none` | `kernel8.img` @ `0x0008_0000` | `0x3F00_0000` | **Tier 1 Supported** (Hardware & QEMU `-M raspi3b`) |
| **Milk-V Duo S / QEMU `virt` (RISC-V)** | Sophgo **SG2000** (C906 `64-bit` RV64GC) / Generic Virt | `riscv64gc-unknown-none-elf` (`-C code-model=medany`) | `Image` @ `0x8020_0000` | Board DTB | **Portability Target** (`.cargo/config.toml` & HAL ready) |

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

### Compiling Both Kernel Images & the 64 MiB FAT32 Image

```bash
# Build ARMv6 (kernel.img), AArch64 (kernel8.img), and 64 MiB MBR+FAT32 sd.img
make build

# Optional: Stage redistributable Cypress/Broadcom CYW43430 & CYW43436 Wi-Fi blobs into ./firmware/ and sd.img
make fetch-firmware
```

`make build` produces three artifacts in the repository root:
- `kernel.img` (~917 KiB) — 32-bit ARMv6K hard-float binary for **Raspberry Pi Zero / Zero W**.
- `kernel8.img` (~848 KiB) — 64-bit AArch64 binary for **Raspberry Pi Zero 2 W / Pi 3 B+**.
- `sd.img` (64 MiB) — standard MBR + FAT32 image pre-populated with `/welcome.txt`, `/bookmarks.md`, `/examples/en/*.ks` (English examples), `/examples/ro/*.ks` (Romanian examples), `/manual/*`, `/os-manual/*`, and `/firmware/*` (left clean without `/.welcomed` so the First-Boot Welcome Guide appears automatically on initial boot).

### Flashing & Configuring a Physical Raspberry Pi microSD Card

1. Format a microSD card (2 GB–32 GB) as **MBR + FAT32** (`MS-DOS (FAT32)` in macOS Disk Utility or `mkfs.vfat -F 32` on Linux).
2. Copy the official Raspberry Pi VideoCore GPU firmware files onto the FAT32 root:
   - `bootcode.bin`, `start.elf`, and `fixup.dat` (from the official `raspberrypi/firmware` `boot/` repository).
3. Copy `kernel.img` (Pi Zero / Zero W) **and/or** `kernel8.img` (Pi Zero 2 W / Pi 3 B+) onto the root of the SD card, along with `/examples/`, `/manual/`, `/os-manual/`, `/bookmarks.md`, and `/firmware/` (`brcmfmac43430-sdio.{bin,txt}` for Pi Zero W; `brcmfmac43436-sdio.{bin,txt}` for Pi Zero 2 W).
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
   # arm_64bit=1         # Uses kernel8.img on Pi Zero 2 W / Pi 3B+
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
- **USB Ethernet Gadget (`CDC-ECM` over Synopsys DWC2 OTG — Hardware Deployment):** Because `NetActor<D: NetDevice, R, C>` is generic over `klastos_hal::NetDevice`, plugging the Raspberry Pi Zero's `USB` data micro-USB port into a macOS or Linux laptop (with a DWC2 `CDC-ECM` `NetDevice` implementation) exposes a standard plug-and-play virtual Ethernet NIC (`usb0` on Linux, `enX` USB LAN on macOS). Simply enable Internet Sharing on macOS (*System Settings -> General -> Sharing -> Internet Sharing*) or `nmcli connection modify usb0 ipv4.method shared` on Linux, and KlastOS automatically acquires an IPv4 lease and NTP timestamp via `smoltcp` DHCPv4.
