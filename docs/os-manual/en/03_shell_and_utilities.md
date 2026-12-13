# Chapter 3: The Command-Line Shell & Core System Utilities

## 3.1 `ShellActor` Architecture & Line Editing

`ShellActor` (`crates/services/src/shell.rs`, registered under `"shell"` as `ActorId(6)`) is the primary interactive command interpreter in KlastOS. Unlike a UNIX shell (`bash` or `zsh`) that blocks inside `waitpid()` while a child binary owns the TTY, `ShellActor` is a **100% event-driven state machine**:

- At startup, `ShellActor` sends `Message::CreateWindow` to `CompositorActor` to claim `WindowId(1)` (`[#1] shell - KlastOS Terminal`), while simultaneously mirroring formatted output to the hardware UART console (`ctx.emit_console(...)`).
- Every CLI command translates into one or more typed asynchronous `Message` requests (`StorageRequest`, `QueryTelemetry`, `NetQueryStatus`, `GpioRequest`, `WmCommand`, or `ctx.spawn_actor(...)`). While awaiting a reply—or while a foreground `ScriptActor` is running or displaying a TUI dialog—`ShellActor` yields immediately at the end of `handle()`, allowing `CompositorActor` (`40 FPS`), `NetActor`, and background actors to continue uninterrupted.

### Terminal Line-Editing & Control Chords

| Key / Chord | Hex Code | Action in `ShellActor` |
| :--- | :---: | :--- |
| **`Backspace` / `Del`** | `0x08` / `0x7F` | Deletes the character before the cursor on the active input line. |
| **`Ctrl+U`** | `0x15` | Clears the entire current command line buffer. |
| **`Ctrl+L`** | `0x0C` | Clears the terminal viewport and redraws `klastos> `. |
| **`Ctrl+C`** | `0x03` | Cancels current input line, exits `top` / `cat --page`, or sends urgent `Message::ScriptInterrupt` to stop a foreground `.ks` script or TUI dialog. |
| **`Alt+Enter`** | `ESC`+`0x0D` | Intercepted globally by `CompositorActor`: spawns a new tiled `ShellActor` terminal (`shell-2..N`). |
| **`Alt+Tab` / `Ctrl+N`** | `ESC`+`0x09` / `0x0E` | Intercepted globally by `CompositorActor`: cycles focus to the next window. |
| **`Alt+M` / `Ctrl+T`** | `ESC`+`m` / `0x14` | Intercepted globally by `CompositorActor`: toggles `Tiling` ↔ `Monocle` layout. |
| **`Alt+Q`** | `ESC`+`q` | Intercepted globally by `CompositorActor`: closes the active non-primary window. |
| **`Alt+Shift+Q`** | `ESC`+`Q` | Intercepted globally by `CompositorActor`: initiates orderly safe system shutdown. |

---

## 3.2 Complete Command-Line Reference

### File & Directory Commands (`StorageActor` IPC)

All relative paths resolve against `ShellActor`'s working directory (initially `/`, displayed in the window footer and queried via `pwd`):

- **`pwd`** — Prints the current working directory.
- **`cd [dir]`** — Changes working directory (`cd /` or `cd ~` returns to root; verifies directory existence via `StorageCmd::ListDir`).
- **`ls [path]`** — Lists directory contents sorted directories-first, displaying UNIX-style attributes (`drwxr-xr-x` / `-rw-r--r--`), byte size, `YYYY-MM-DD HH:MM` modification timestamp, VFAT long filename, and total volume capacity.
- **`cat [--page|-p|--raw|-r] <file>`** — Reads and displays `<file>`:
  - `--page` / `-p`: Activates the built-in 20-line interactive pager (`Space` next page, `Enter` next line, `q` quit).
  - Binary files (containing non-UTF-8 or null bytes) automatically render as a formatted 512-byte hexadecimal + ASCII dump unless `--raw` is passed.
- **`write <file> <text...>`** — Creates or overwrites `<file>` on the FAT32 SD card (`StorageCmd::WriteFile { append: false }`). Supports escape sequences `\n`, `\r`, `\t`, `\\`, and `\"`.
- **`append <file> <text...>`** — Appends `<text>` (followed by a newline) to an existing or newly created `<file>` (`StorageCmd::WriteFile { append: true }`).
- **`cp <src> <dst>`** — Copies `<src>` to `<dst>` directly inside `StorageActor` (`StorageCmd::Copy`).
- **`mv <src> <dst>`** — Moves or renames `<src>` to `<dst>` (`StorageCmd::Move`).
- **`rm [-f] <file>`** — Removes a file from the FAT32 volume (`StorageCmd::Delete`).
- **`mkdir [-p] <dir>`** — Creates a new FAT32 subdirectory (`StorageCmd::MakeDir`).

### Actor, Memory & System Telemetry Commands (`TelemetryActor` IPC)

- **`ps`** *(alias: **`actors`**)* — Queries `TelemetryActor` (`TelemetryQuery::Actors` -> `KernelStatsSnapshot`) and prints a formatted process table of every live actor:
  ```text
  ID        NAME          STATE    MSGS       INBOX     HEAP (B)
  --------------------------------------------------------------
  actor#0   telemetry     READY    42         0/256     1024
  actor#1   storage       READY    18         0/256     12480
  actor#2   wifi-fw       READY    409        0/256     512
  actor#3   net           READY    380        0/256     94208
  actor#4   gpio          READY    2          0/256     640
  actor#5   compositor    READY    412        0/256     48640
  actor#6   shell         READY    95         0/256     16384
  ```
- **`top`** — Launches a full-screen **2 Hz live system monitor** inside the shell window, polling `TelemetryActor`, `CompositorActor` (`WmQueryState`), and `NetActor` (`NetQueryStatus`) every `500 ms` to display uptime, scheduler ticks, total routed messages, `KERNEL_HEAP` utilization bar, network link/IP/clock state, open windows, and the live per-actor table. Press **`q`** or **`Ctrl+C`** to exit.
- **`klastfetch`** *(alias: **`neofetch`**)* — Renders the official **`96 × 96` alpha-blended Mochi badge** (`DrawCommand::DrawLogo96`) inside the graphical terminal (plus an ASCII Mochi portrait on UART) alongside OS version (`KlastOS v0.1.0 "Mochi"`), official mascot & license (`GNU GPLv3`), CPU architecture, window manager state, uptime, actor count, and heap usage.
- **`mem`** — Displays detailed `FreeListAllocator` statistics (`total_bytes = 16 MiB`, `used_bytes`, `free_bytes`, `peak_used_bytes`, active allocation count, and free-list block count).
- **`uptime`** — Prints high-resolution monotonic uptime from `SystemTimer` (`1 MHz` ticks and `HH:MM:SS.mmm`) plus total scheduler ticks and routed IPC message count.
- **`kill <actor_id>`** — Sends an urgent `Message::TerminateActor` to `<actor_id>` (accepts `7`, `#7`, or `actor#7`). Built-in safety logic refuses to terminate core system services (`telemetry`, `storage`, `wifi-fw`, `net`, `gpio`, `compositor`, `shell`), protecting system stability while allowing instant cleanup of background scripts (`run --bg`) or GUI apps.
- **`ping [telemetry|<host|ip>]`** — Dual-purpose diagnostic probe:
  - `ping` or `ping telemetry`: Sends a kernel-level `Message::Ping` to `TelemetryActor` (`actor#0`) and measures exact round-trip actor IPC latency in microseconds (`Pong`).
  - `ping <ip|hostname>`: Resolves `<hostname>` via DNS (if needed) and dispatches an ICMPv4 Echo Request via `NetActor` (`Message::NetIcmpPing`).

> **Developer Note — Actor Introspection & Direct Message Injection (`inspect` / `send`):** In `v0.1.0`, `ps`, `top`, `mem`, `wm status`, `net status`, `fw status`, `gpio status`, and `ping telemetry` expose complete per-actor state and IPC RTT without breaking Rust's type-safe closed `Message` enum. When extending `ShellActor` during driver development (see Chapter 6), developers frequently add custom debug verbs (such as `inspect <id>` filtering `KernelStatsSnapshot::actors` or `send <id> ping` dispatching `Message::Ping { reply_to: ctx.self_id(), .. }`) in `crates/services/src/shell.rs`.

### Application, Scripting, Arcade, Firmware, GPIO, Window & Lifecycle Commands

- **`welcome`** *(alias: **`guide`**)* — Prints the Quick-Start Cheat-Sheet to the terminal/UART and re-opens the centered graphical **Welcome & Quick-Start Guide** modal in `CompositorActor` (`WmAction::ShowWelcomeGuide`).
- **`edit <file>`** — Spawns `KlastEditActor` (`"klastedit"`) in a new tiled `KlastWM` window bound to `<file>`.
- **`klast [url|path]`** *(alias: **`browser`**)* — Spawns `KlastBrowserActor` opening an `http://` / `https://` URL or local FAT32 `.md` / `.txt` / `.html` document (defaults to `/bookmarks.md`, which links directly to `/manual/` and `/os-manual/`).
- **`games`** *(alias: **`arcade`**)* & **`snake` | `tetris` | `pong` | `batty`** — Displays the built-in retro arcade catalog and persistent FAT32 `/highscores.txt` leaderboard, or spawns an isolated `ArcadeActor` (`"arcade"`) window running Nokia-style *Snake*, `10×20` *Tetris*, 1P/2P *Pong*, or *Batty* (*Breakout*).
- **`run [--bg|-b] <file.ks> [&]`** — Loads `<file.ks>` from `StorageActor` and spawns an isolated `ScriptActor` executing KlastScript bytecode (`--bg` or trailing `&` runs asynchronously in the background and prints its `ActorId`).
- **`repl`** — Launches an interactive multi-line KlastScript session (`ks> ` / `..> `; type `exit`, `quit`, or `:q` to leave).
- **`fw [status|reload]`** *(alias: **`firmware`**)* — Queries `WifiBootstrapActor` (`"wifi-fw"`) for CYW43 firmware/NVRAM blob streaming progress, byte counts, and IEEE 802.3 CRC-32 checksums, or triggers a fresh non-blocking reload from `/firmware/`.
- **`gpio [status|mode|write|read|trace]`** — Inspects or controls the 19 user-safe Raspberry Pi GPIO header pins (covered in detail in Chapter 6).
- **`net [status|ntp]`**, **`settime [epoch]`**, **`fetch <url>`** — Network interface inspection, SNTPv4 clock synchronization, manual UTC epoch configuration, and HTTP/1.1 + TLS 1.3 command-line fetching (Chapter 5).
- **`wm [list|layout|focus|zoom|mfact|tag|close|splash|welcome|term|shutdown]`** & **`splash`** — Command-line control of `CompositorActor` (`klastwm-core`) windows, layouts, master zoom/ratio, workspace tags (`1..9`), secondary terminal spawning (`wm term`), Welcome guide, and the Mochi boot splash screen (Chapter 4).
- **`spawn <demo|snake|tetris|pong|batty>`** — Launches `DemoMonitorActor` (`"demo-mon"`) or any built-in `ArcadeActor` game in a tiled window.
- **`shutdown`** *(aliases: **`poweroff`**, **`halt`**)* — Executes the orderly actor-coordinated power-off sequence: broadcasts `SystemCmd::PrepareShutdown` to stop running scripts, arcade games, editors, and active GPIO tones, waits for pending writes via `ShutdownSyncBarrier`, sends `StorageCmd::FlushAndSync` to flush FAT32 metadata and SD controller buffers (`BlockDevice::sync`), displays Mochi's *"SD card synced. It is now safe to unplug your Raspberry Pi."* confirmation screen, and parks the CPU cleanly (`cpu::park_for_poweroff()`).

---

## 3.3 File System Architecture (`StorageActor` & VFAT FAT32)

All persistent storage in KlastOS is owned exclusively by **`StorageActor<B: BlockDevice>`** (`crates/services/src/storage.rs`, `ActorId(1)`), layered atop `Bcm283xEmmc` (`crates/bcm283x/src/emmc.rs`) and `embedded-sdmmc`:

1. **Hardware Block Layer (`Bcm283xEmmc`):** Drives the BCM283x Arasan SDHCI controller at offset `+0x0030_0000`, negotiating card voltage and capacity (`CMD0 -> CMD8 -> ACMD41 -> CMD2 -> CMD3 -> CMD9 -> CMD7 -> CMD16`) with automatic support for both standard SDSC (byte-addressed) and high-capacity SDHC/SDXC (512-byte LBA block-addressed) cards, using multi-block transfers (`CMD18` / `CMD25` with Auto-`CMD12`).
2. **Transparent MBR & Superfloppy Adapter (`HalSdmmcAdapter`):** At mount time, `HalSdmmcAdapter` inspects LBA `0`. Standard MBR-partitioned SD cards mount directly; if LBA `0` instead contains a partitionless FAT32 BIOS Parameter Block ("superfloppy" image), `HalSdmmcAdapter` synthesizes a virtual 512-byte MBR at LBA `0` in RAM so both card formats mount seamlessly without external host formatting quirks.
3. **VFAT Long File Name (LFN) Interoperability:** While `embedded-sdmmc` natively indexes classic MS-DOS `8.3` directory entries, `StorageActor::read_vfat_lfn` inspects preceding `32`-byte VFAT LFN directory slots (`attr == 0x0F`, verifying the 8.3 checksum across sector boundaries) to display full mixed-case UTF-16LE filenames (`01_story_and_basics.md`, `brcmfmac43430-sdio.bin`). When creating new files with names longer than `8.3`, `derive_create_sfn` allocates collision-free `BASE6~N.EXT` entries while caching exact display casing in `lfn_aliases`.
4. **Wall-Clock FAT32 Timestamps (`FatWallClock`):** Bridges `KlastEpochClock` (synchronized via `net ntp` SNTPv4 or `settime`) directly into `embedded-sdmmc::TimeSource` so newly saved `.ks` scripts and exported `.md` bookmarks carry accurate calendar timestamps when inspected on macOS, Linux, or Windows.
5. **Cooperative Chunked Binary Streaming (`StorageCmd::ReadBlob`):** Supports up to `512 KiB` (`MAX_BLOB_SIZE_BYTES`) raw driver firmware blobs by reading only `BLOB_CHUNK_BYTES = 2048` (`4` sectors) per scheduler turn and self-scheduling `Message::StoragePumpBlob`, keeping audio/UART/GUI frame times below a millisecond throughout heavy SD I/O.
6. **Leading-Dot Marker Persistence & Shutdown Flush (`/.welcomed` & `StorageCmd::FlushAndSync`):** Maps leading-dot root marker files such as `/.welcomed` deterministically to collision-free `8.3` entries (`WELCOMED.KDF`) paired with VFAT LFN alias recovery so first-boot state survives reboots cleanly. During system shutdown, `StorageCmd::FlushAndSync` closes any open blob streams and calls `BlockDevice::sync()` (`Bcm283xEmmc::sync`, waiting for `SR_CMD_INHIBIT | SR_DAT_INHIBIT` clear) before replying with `StorageEvent::Flushed`.
