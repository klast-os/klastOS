# Chapter 1: Philosophy & Architecture Overview

## 1.1 Why a `#![no_std]` Rust Actor Microkernel Instead of POSIX/UNIX?

POSIX and UNIX were designed in an era of multi-user time-sharing minicomputers equipped with hardware Memory Management Units (MMUs), swap disks, and C compilers without static ownership verification. Importing the full POSIX model onto a single-user embedded board such as the **Raspberry Pi Zero W** (a single-core `1 GHz` ARM1176JZF-S with `512 MiB` RAM) introduces three structural costs:

1. **Ambient Authority & Shared-State Fragility:** In a monolithic C kernel, a bug in a filesystem parser, USB descriptor handler, or display routine executes in ring-0 supervisor mode with unrestricted pointers to all kernel memory.
2. **Blocking Syscall Complexity:** Supporting synchronous blocking syscalls (`read()`, `select()`, `futex()`) forces preemptive kernel stacks per thread, re-entrant interrupt locking, and subtle race conditions across drivers.
3. **MMU Context-Switch & TLB Overhead on ARMv6:** Isolating small drivers (`UART`, `GPIO`, `FAT32`, `TCP/IP`, `WM`) into separate POSIX user-space processes requires flushing or tagging ARMv6 virtual address spaces and copying payloads across `copy_to_user` / `copy_from_user` syscall boundaries on every I/O event.

**KlastOS** takes a fundamentally different path—combining the **single-address-space efficiency of a unikernel** with the **strict modular decomposition of a message-passing microkernel**:

- **Compile-Time Software Isolation (`#![forbid(unsafe_code)]`):** Instead of relying on hardware page faults to catch wild pointers at runtime, Rust's borrow checker forbids wild pointers, dangling references, buffer overruns, and aliased mutable state at compile time. All application and service crates (`klastos-hal`, `klastos-gfx`, `klastos-services`, `klastos-klastscript`) compile with `#![forbid(unsafe_code)]`.
- **Zero-Copy Ownership Transfer:** Sending a `Vec<u8>` file buffer (`StorageEvent::FileData`) or a 2D `DrawList` (`Message::SubmitDrawList`) from one actor to another moves three machine words (`ptr`, `len`, `cap`) through the recipient's ring-buffer mailbox in $O(1)$ time—with Rust statically guaranteeing the sender can never touch that buffer again!
- **Deterministic Run-to-Completion Turns:** Every actor processes one `Message` at a time via `Actor::handle(&mut self, msg: Message, ctx: &mut Context<'_>)` and returns cleanly to the cooperative scheduler. There are no preemptive data races, no mutex deadlocks between actors, and no per-thread kernel stacks consuming RAM.

---

## 1.2 Workspace Crate Layering, Shared Submodule Cores & Hardware Abstraction

The KlastOS workspace (`Cargo.toml`, Rust Edition `2024`, `GPL-3.0-only`) is organized into **10 strictly layered workspace crates plus 2 shared `#![no_std]` Git submodule cores** (`vendor/klast` and `vendor/klastwm`) so portable kernel logic, UI engines, and user services never depend on board-specific registers:

```text
+-----------------------------------------------------------------------------+
|                        Board Support Packages (BSPs)                        |
|   crates/bsp-rpi-zero (kernel.img)    |    crates/bsp-rpi3 (kernel8.img)    |
+-------------------+-------------------+-------------------+-----------------+
                    |                                       |
        +-----------+-----------+               +-----------+-----------+
        |   crates/arch-arm     |               |  crates/arch-aarch64  |
        | (ARMv6K/v7 boot & CPU)|               | (ARMv8 EL3->EL1 boot) |
        +-----------+-----------+               +-----------+-----------+
                    \                                       /
                     +------------------+------------------+
                                        |
                    +-------------------+-------------------+
                    |           crates/services             |
                    |  shell, compositor, storage, net,     |
                    |  browser, editor, arcade, script, gpio|
                    |        #![forbid(unsafe_code)]        |
                    +--+----------+-----+------+---------+--+
                       |          |            |         |
   +-------------------+          |            |         +------------------+
   |                              |            |                            |
+--v------------------+  +--------v--------+ +-v---------------+ +----------v--------+
| Shared Submodules   |  |  crates/kernel  | |   crates/gfx    | |crates/klastscript |
| - klastwm-core      |  | Actor,Scheduler | | 2D Rasterizer,  | | Lexer, Parser, VM |
| - klast-core        |  | FreeListAlloc   | | Braille, OLED   | | #![forbid(unsafe)]|
| #![forbid(unsafe)]  |  +--------+--------+ +--------+--------+ +----------+--------+
+---------------------+           \                   |                    /
                                   +------------------+-------------------+
                                                      |
                                         +------------v------------+
                                         |  crates/bcm283x -> hal  |
                                         | SoC MMIO Drivers & Pure |
                                         | #![forbid(unsafe)] HAL  |
                                         +-------------------------+
```

### Shared Cross-Platform Submodule Cores (`klast-os` Organization)

Both the window manager (`KlastWM`) and the distraction-free web/Markdown reader (`klast`) originated as standalone projects before KlastOS and are maintained as independent repositories under the **`klast-os` GitHub Organization**, mounted inside KlastOS as Git submodules under `vendor/` (with `exclude = ["vendor/klast", "vendor/klastwm"]` in the root `Cargo.toml` so desktop host crates stay decoupled from bare-metal kernel builds):

- **`klastwm-core` (`vendor/klastwm/crates/klastwm-core` — `https://github.com/klast-os/klastwm`):** Pure `#![no_std]` + `alloc` (`#![forbid(unsafe_code)]`) window-management engine shared between `CompositorActor` on bare-metal KlastOS and standalone `klastwm` on Linux/BSD (X11 & Wayland). Provides the `MasterStack` & `Monocle` tiling solver, 9 virtual workspace tags (`1..=9`), dynamic master-width (`mfact`) and zoom controls, the `35 ms` `AnsiChordDecoder` for UART/HID keyboard chords, `WelcomeGuideSpec`, and the `MIDNIGHT_SLATE` color palette.
- **`klast-core` (`vendor/klast/crates/klast-core` — `https://github.com/klast-os/klast`):** Pure `#![no_std]` + `alloc` (`#![forbid(unsafe_code)]`) document and privacy engine shared between `KlastBrowserActor` on KlastOS and the standalone cross-platform `klast` reader (Linux, BSD, macOS, Windows). Provides URL tracker stripping (`utm_*`, `fbclid`, `gclid`), lightweight frontend rewriting (`wikipedia.org` $\rightarrow$ `m.wikipedia.org`, `reddit.com` $\rightarrow$ `old.reddit.com`), single-pass HTML/Markdown/Gemtext parsing (`DomNode`), Markdown archival (`dom_to_markdown`), pixel-accurate viewport layout (`layout_document`), and the `MIDNIGHT_READER` palette.

### The Seven Pure HAL Traits (`crates/hal`)

`klastos-hal` defines seven hardware-independent traits using `#![no_std]` and `#![forbid(unsafe_code)]`, returning structured `HalError` variants (`NotInitialized`, `InvalidConfig`, `WouldBlock`, `BufferExhausted`, `Timeout`, `IoFault`, `Unsupported`):

| HAL Trait | Responsibility & Core Methods | BCM283x Driver (`crates/bcm283x`) |
| :--- | :--- | :--- |
| **`UartDevice`** | Non-blocking serial byte I/O (`init`, `try_read_byte`, `try_write_byte`, `flush`, `UartWriter`). | `Pl011Uart<BASE>` (`UART0`) & `MiniUart<BASE>` (`UART1`) |
| **`ClockSource`** | Monotonic 64-bit counter (`frequency_hz`, `now_ticks`, `now_micros`, `spin_delay_micros`). | `SystemTimer<BASE>` (`1 MHz` rollover-safe 64-bit `CHI:CLO`) |
| **`FramebufferDevice`** | Linear/page-flipped scanout (`init`, `info`, `buffer_mut`, `pixels_u32_mut`, `present`). | `Bcm283xFramebuffer<BASE>` (`1024×768×32bpp`, `virtual_height=1536`) |
| **`BlockDevice`** | 512-byte LBA sector storage (`init`, `block_size`, `block_count`, `read_blocks`, `write_blocks`, `sync`). | `Bcm283xEmmc<BASE>` (Arasan SDHCI/EMMC, SDSC & SDHC/SDXC) |
| **`RngSource`** | Hardware entropy (`RngCore + CryptoRng`: `init`, `try_next_u32`, `fill_entropy`). | `Bcm283xRng<BASE>` (HRNG + 20-round ChaCha20 CSPRNG) |
| **`GpioDevice`** | Digital pin I/O, 50 Hz servo/audio PWM & I2C1 (`set_mode`, `write`, `read`, `Bcm283xI2c1`). | `Bcm283xGpio<BASE>` (`GPFSELn`/`GPSETn`/`GPCLRn`/`GPLEVn`) |
| **`NetDevice`** | L2 Ethernet frame TX/RX (`init`, `mac_address`, `mtu`, `link_state`, `transmit`, `receive`). | `SlipNetDevice<MiniUart>` (RFC 1055 SLIP + virtual L2 gateway) |

Notice an intentional architectural omission: **there is no global `InterruptController` callback soup in `klastos-hal`.** Hardware IRQs remain masked at the CPU level (`cpsid if` on ARMv6; `msr daifset, #0xf` on AArch64), while the cooperative scheduler polls non-blocking hardware FIFOs at sub-millisecond cadence. Eliminating asynchronous ISR preemption removes an entire class of bare-metal concurrency bugs while achieving crisp 40 FPS compositing and responsive 115,200-baud UART/SLIP throughput.

---

## 1.3 Kernel Memory Model & Per-Actor Heap Attribution

Even without an MMU on ARMv6 (or with the MMU disabled in flat physical mode on AArch64 during Milestone 1–6), KlastOS maintains strict dynamic memory accounting inside `crates/kernel/src/allocator.rs`:

- **Coalescing `FreeListAllocator` (`KERNEL_HEAP`):** At boot, `kmain` initializes a dedicated **`16 MiB`** heap region (`KERNEL_HEAP_BYTES = 16 * 1024 * 1024`) immediately above the `128 KiB` boot stack (`__heap_start`). `FreeListAllocator` manages memory in `FreeBlock`-aligned granules (`8 B` on 32-bit ARMv6, `16 B` on 64-bit AArch64) with **zero per-allocation header overhead** (Rust's `GlobalAlloc::dealloc` supplies the exact `Layout` on free) and immediate bidirectional coalescing of adjacent free blocks to prevent fragmentation.
- **Exact Ownership-Aware Heap Attribution:** Whenever the scheduler executes `actor.handle(msg, &mut ctx)`, it measures the live heap delta before and after the turn and attributes net allocations to that `ActorId`. Furthermore, when Actor A sends a heap-owning message (such as a `DrawList`, `FileData`, or `HttpFetchResponse`) to Actor B, `Scheduler` invokes `Message::owned_heap_bytes()` to **transfer byte attribution from sender A to recipient B**. Running `ps` or `top` therefore reveals each actor's true resident memory footprint with zero drift over millions of messages.

---

## 1.4 Actor Topology & Message-Passing Concurrency

At boot, `kmain` spawns **seven core system actors** (`ActorId(0)` through `ActorId(6)`) and registers five periodic `40 Hz` (`25 ms`) `Message::Tick` subscribers. User commands dynamically spawn isolated application actors (`ActorId(7+)`):

```text
                       [ Physical UART0 / USB HID Keyboard ]
                                         |
                                 Message::SerialRx(u8)
                                         v
             +-------------------------------------------------------+
             |          CompositorActor ("compositor", #5)           |
             |  KlastWM Tiling/Monocle + VideoCore IV Double Buffer  |
             |  Alt+Enter/Tab/M/Q, Ctrl+T/N, Welcome & Safe Shutdown |
             +----+----------------------+----------------------+----+
                  | Focused SerialRx     | SubmitDrawList       | Focused SerialRx
                  v                      | / CreateWindow       v
     +------------------------+          |         +-----------------------------+
     | ShellActor ("shell",#6)|----------+         | Dynamic GUI / App Actors    |
     | CLI, Pager, TUI Host   |                    | - KlastEditActor ("edit")   |
     +--+----+----+----+---+--+                    | - KlastBrowserActor("klast")|
        |    |    |    |   |                       | - ArcadeActor ("arcade")    |
        |    |    |    |   +---- spawns ---------->| - ScriptActor ("script")    |
        |    |    |    |                           +------+---------------+------+
        |    |    |    |                                  |               |
        v    |    |    +------------------+               | GpioRequest   | HttpFetch
  +----------+--+ |                       |               v               v
  |TelemetryAct.| | StorageRequest        |        +-------------+ +-------------+
  |("telemetry",| v                       |        | GpioActor   | | NetActor    |
  |    #0)      | +---------------------+ |        | ("gpio",#4) | | ("net", #3) |
  | KernelStats | | StorageActor        | |        | 19-Pin Safe | | smoltcp +   |
  +-------------+ | ("storage", #1)     |<+        | Allowlist   | | HRNG/TLS1.3 |
                  | Arasan EMMC + FAT32 |          +-------------+ +-------------+
                  +----------+----------+
                             ^
                             | StorageCmd::ReadBlob (2 KiB cooperative chunks)
                  +----------+----------+
                  | WifiBootstrapActor  |
                  | ("wifi-fw", #2)     |
                  | Lifecycle: FW_WAIT  |
                  | -> CRC32 -> READY   |
                  +---------------------+
```

### Cooperative Scheduler Invariants (`crates/kernel/src/scheduler.rs`)

1. **Bounded Mailboxes (`DEFAULT_INBOX_CAPACITY = 256`):** No runaway producer can exhaust the 16 MiB kernel heap by flooding a slow consumer; `ctx.send(target, msg)` returns `Err(SendError::InboxFull(target))` when full.
2. **In-Place `Tick` Coalescing:** If an actor has not yet consumed a queued `Message::Tick` at the tail of its mailbox when the next 25 ms timer elapses, the scheduler updates `now_ticks` in place rather than queuing stale ticks.
3. **Urgent Control Preemption (`is_urgent_control()`):** `Message::TerminateActor` (`kill <id>`), `Message::ScriptInterrupt` (`Ctrl+C`), and `Message::SystemControl(SystemCmd::PrepareShutdown)` (`shutdown`) bypass normal FIFO queuing and push directly to the **front** of the target actor's inbox, guaranteeing immediate responsiveness even under heavy load. If the inbox is already full, the urgent message evicts the oldest queued message (`pop_back` + `push_front`), so control signals are never dropped — at the cost of losing one stale data message.
4. **Boot-Time Dependency Sequencing (`ActorLifecycleState`):** Hardware actors requiring external binary assets—such as `WifiBootstrapActor` (`"wifi-fw"`)—boot in `ActorLifecycleState::WaitingForFirmware` (`FW_WT`), stream `/firmware/brcmfmac4343*.{bin,txt}` asynchronously from `StorageActor` in `2,048`-byte bursts without blocking UART or `CompositorActor`, verify IEEE 802.3 CRC-32 checksums, and transition cleanly to `ActorLifecycleState::Ready` (`READY`).
