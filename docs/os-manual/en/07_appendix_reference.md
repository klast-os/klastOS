# Appendix: Complete Command, Shortcut & Configuration Reference

## A.1 `ShellActor` CLI Command Reference (`v0.1.0 "Mochi"`)

| Command & Syntax | Target Actor | Summary |
| :--- | :--- | :--- |
| `help` *(or `?`)* | `shell` | Prints categorized command summary. |
| `welcome` *(or `guide`)* | `shell` + `compositor` | Prints Quick-Start cheat-sheet and opens the centered graphical **Welcome Guide** modal. |
| `echo [text...]` | `shell` | Prints arguments to terminal and UART. |
| `clear` *(or `Ctrl+L`)* | `shell` | Clears terminal scrollback viewport. |
| `pwd` / `cd [dir]` | `shell` + `storage` | Displays or changes current working directory (`/` default). |
| `ls [path]` | `storage` | Lists VFAT LFN directory entries, sizes, timestamps, and volume capacity. |
| `cat [--page\|--raw] <file>` | `storage` | Prints UTF-8 file (`--page` 20-line pager; auto-hexdumps binary files). |
| `write <file> <text>` | `storage` | Creates/overwrites FAT32 file (supports `\n`, `\t`, `\"`, `\\`). |
| `append <file> <text>` | `storage` | Appends text line to FAT32 file. |
| `cp <src> <dst>` | `storage` | Copies file on FAT32 volume. |
| `mv <src> <dst>` | `storage` | Moves or renames file on FAT32 volume. |
| `rm [-f] <file>` | `storage` | Deletes file from FAT32 volume. |
| `mkdir [-p] <dir>` | `storage` | Creates FAT32 subdirectory. |
| `edit <file>` | spawns `klastedit` | Opens modal `KlastEdit` window with Plan 9 Acme tag bar. |
| `klast [url\|path]` | spawns `klast` | Opens `KlastBrowser` (`https://`, `http://`, or local `.md`/`.html`; default `/bookmarks.md`). |
| `games` *(or `arcade`)* | `shell` + `storage` | Lists built-in retro arcade games and displays persistent `/highscores.txt` leaderboard. |
| `snake` / `tetris` / `pong` / `batty` | spawns `arcade` | Launches playable tiled `ArcadeActor` game window (auto-saves high scores to `/highscores.txt`). |
| `run [--bg] <file.ks> [&]` | spawns `script` | Executes KlastScript `.ks` program (`--bg` / `&` runs in background). |
| `repl` | spawns `script` | Interactive KlastScript REPL (`ks> ` / `..> `; `exit` to leave). |
| `kill <actor_id>` | `Scheduler` | Sends urgent `TerminateActor` to non-core actor (`7`, `#7`, `actor#7`). |
| `ps` *(or `actors`)* | `telemetry` | Displays actor table (ID, name, STATE, messages, inbox, heap bytes). STATE is derived: `RUN` = the shell itself, `READY` = lifecycle `Ready` with queued messages, `WAIT` = `Ready` and idle, `FW_WT` / `NO_FW` / `INIT` = lifecycle `WaitingForFirmware` / `Failed` / `Uninitialized`. |
| `top` | `telemetry`+`wm`+`net` | Live 2 Hz full-screen system, memory, window & actor dashboard (`q` quits). |
| `klastfetch` *(or `neofetch`)* | `telemetry` | Displays `96×96` Mochi badge, architecture, WM, actor count, and heap usage. |
| `mem` / `uptime` | `telemetry` | Prints `FreeListAllocator` heap stats (`16 MiB`) or `1 MHz` monotonic uptime. |
| `fw [status\|reload]` | `wifi-fw` | Shows CYW43 `/firmware/` blob sizes & CRC-32 status, or reloads asynchronously. |
| `gpio [status\|mode\|write\|read\|trace]` | `gpio` | Controls or traces the 19 user-safe Raspberry Pi GPIO pins. |
| `net [status\|ntp]` | `net` | Displays IPv4/MAC/DNS/TLS clock status or triggers SNTPv4 (`UDP/123`) sync. |
| `settime [unix_epoch]` | `net` | Displays or manually sets `KlastEpochClock` UTC timestamp. |
| `ping [telemetry\|<host>]` | `telemetry` / `net` | Measures kernel actor IPC RTT (`telemetry`) or sends ICMPv4 Echo (`<host>`). |
| `fetch <http(s)://url>` | `net` | Performs HTTP/1.1 GET (over TLS 1.3 for `https://`) and prints response summary. |
| `wm [list\|layout\|focus\|zoom\|mfact\|tag\|close\|splash\|welcome\|term\|shutdown]` | `compositor` | Controls `KlastWM` layout, focus, master zoom/ratio, workspace tags `1..9`, window closure, secondary terminals, Welcome guide, or shutdown. |
| `splash` / `spawn <demo\|snake\|...>` | `compositor` / `app` | Displays Mochi boot splash overlay / spawns `DemoMonitorActor` or `ArcadeActor` window. |
| `shutdown` *(or `poweroff`, `halt`)* | `compositor` + `storage` | Stops user actors (`PrepareShutdown`), syncs FAT32 SD card (`FlushAndSync`), shows safe-unplug screen, and halts CPU. |

---

## A.2 Keyboard Shortcuts (`KlastWM`, `KlastEdit`, `KlastBrowser` & `ArcadeActor`)

| Scope | Key / Chord | Function |
| :--- | :--- | :--- |
| **Global (`KlastWM`)** | `Alt+Enter` (`ESC`+`CR`) | Spawn a new tiled secondary `ShellActor` terminal window (`shell-2..N`). |
| **Global (`KlastWM`)** | `Alt+Tab`, `Alt+j`, or `Ctrl+N` | Cycle keyboard focus forward across open windows (`*1:shell` $\rightarrow$ `*2:klastedit` $\rightarrow$ ...). |
| **Global (`KlastWM`)** | `Alt+k` / `Alt+z` | Focus previous window (`Alt+k`) / Promote focused window to Master pane (`Alt+z`). |
| **Global (`KlastWM`)** | `Alt+h` / `Alt+l` / `Alt+1..9` | Shrink or widen Master pane (`mfact`) / Switch active workspace tag (`1..=9`). |
| **Global (`KlastWM`)** | `Alt+M` or `Ctrl+T` (`0x14`) | Toggle layout between **Master-Stack Tiling** (`56:44`) and **Monocle** (`[M]`). |
| **Global (`KlastWM`)** | `Alt+Q` (`ESC`+`q`) | Close currently focused non-primary window (`WindowId(1)` is protected). |
| **Global (`KlastWM`)** | `Alt+Shift+Q` or `Ctrl+Alt+Del` | Initiate orderly system shutdown (`PrepareShutdown` $\rightarrow$ `FlushAndSync` $\rightarrow$ safe power-off). |
| **Welcome Modal** | `Enter` / `Space` / `Esc` | Dismiss centered **Welcome & Quick-Start Guide** (writes `/.welcomed` on first boot). |
| **Shell / Script** | `Ctrl+C` (`0x03`) | Interrupt foreground `.ks` script / TUI dialog (`ScriptInterrupt`) or exit `top`. |
| **Shell** | `Ctrl+U` / `Ctrl+L` | Clear current input line (`Ctrl+U`) / clear terminal viewport (`Ctrl+L`). |
| **`KlastEdit` (Any)** | `Ctrl+S` / `Ctrl+R` | Save buffer to FAT32 / Reload buffer from FAT32. |
| **`KlastEdit` (Any)** | `Ctrl+E` / `Ctrl+Q` | Execute Acme verb (`wc`, `sort`, `trim`, `upper`, `lower`) / Close window. |
| **`KlastEdit` (Normal)** | `i` `a` `o` `O` / `Esc` | Enter `INSERT` mode / Return to `NORMAL` mode. |
| **`KlastEdit` (Normal)** | `h j k l` `0 $` `gg G` `x` `dd` | Cursor navigation, line start/end, file top/bottom, delete char, delete line. |
| **`KlastEdit` (Normal)** | `Tab` / `:w` `:wq` `:q!` `:e!` | Focus top Acme `[ Save \| Reload \| Exec \| Close ]` bar / Colon file commands. |
| **`KlastBrowser`** | `j`/`k`, `Space`/`u`, `gg`/`G` | Scroll 2 lines, page down/up, jump to top/bottom. |
| **`KlastBrowser`** | `g <num> Enter` / `o <target>` | Follow `[num]` hyperlink badge / Open new URL or local FAT32 `.md` path. |
| **`KlastBrowser`** | `b` / `r` / `s` / `q` | Back in history / Reload / Save clean Markdown to `/bookmarks/<slug>.md` / Quit. |
| **`ArcadeActor`** | `Arrows`/`WASD`, `Space`, `Enter` | Move/steer (`snake`, `tetris`, `pong`, `batty`), rotate/launch (`Space`), hard drop (`Enter`). |
| **`ArcadeActor`** | `P` / `R` / `Q` or `Esc` | Pause or resume game (`P`) / Restart match (`R`) / Close game window (`Q` or `Esc`). |

---

## A.3 Configuration File Schemas (`FAT32` Root)

### Raspberry Pi `config.txt`
```ini
enable_uart=1
core_freq=250
hdmi_force_hotplug=1
hdmi_group=2
hdmi_mode=16
framebuffer_width=1024
framebuffer_height=768
framebuffer_depth=32
```

### `/firmware/` Directory Layout (Loaded by `WifiBootstrapActor`)
- `/firmware/brcmfmac43430-sdio.bin` & `/firmware/brcmfmac43430-sdio.txt` — Raspberry Pi Zero W (`CYW43430`).
- `/firmware/brcmfmac43436-sdio.bin` & `/firmware/brcmfmac43436-sdio.txt` — Raspberry Pi Zero 2 W (`CYW43436`).

### System Marker & Persistent Application Files (`FAT32` Root)
- `/.welcomed` *(stored on FAT32 as `WELCOMED.KDF` + VFAT LFN)* — Created automatically when the user dismisses the First-Boot Welcome & Quick-Start Guide (`rm /.welcomed` re-enables first-boot presentation).
- `/highscores.txt` — Persistent key-value high-score table maintained by `ArcadeActor` (`snake`, `tetris`, `pong`, `batty`).
- `/alarm_log.txt` — Motion-event log created by Volume II's PIR Room Intruder Alarm (`room_alarm.ks` / `alarma_camera.ks`).

### `/wifi.conf` & `/mail.conf` (Milestone 7 Wireless & Mail Services)
```ini
# /wifi.conf
ssid = "NetworkName"
psk  = "Passphrase"
country = "RO"
dhcp = true

# /mail.conf
real_name = "User Name"
address   = "user@example.org"
imap_host = "imap.example.org"
imap_port = 993
smtp_host = "smtp.example.org"
smtp_port = 465
username  = "user@example.org"
password  = "app-token"
```

---

## A.4 Physical Memory & BCM283x Peripheral Address Map

| Region / Peripheral | ARMv6 (`BCM2835` Pi Zero W) | AArch64 (`BCM2837` Pi Zero 2 W / 3B+) | Notes & Key Registers |
| :--- | :---: | :---: | :--- |
| **Kernel Entry (`__image_start`)** | `0x0000_8000` (`32 KiB`) | `0x0008_0000` (`512 KiB`) | `kernel.img` vs `kernel8.img` `.text.boot` |
| **Boot Stack (`.stack`)** | `128 KiB` (`16 B` aligned) | `128 KiB` (`16 B` aligned) | Ends at `__stack_top` below `__heap_start` |
| **`KERNEL_HEAP` (`FreeListAllocator`)** | `__heap_start` + `16 MiB` | `__heap_start` + `16 MiB` | Coalescing free-list, per-actor byte attribution |
| **VC4 Bus-to-Physical Mask** | `& 0x3FFF_FFFF` | `& 0x3FFF_FFFF` | Translates Mailbox framebuffer bus ptr to ARM phys |
| **`PERIPHERAL_BASE`** | **`0x2000_0000`** | **`0x3F00_0000`** | Const generic `BASE` across `klastos-bcm283x` |
| **System Timer (`1 MHz`)** | `0x2000_3000` | `0x3F00_3000` | `CLO=+0x04`, `CHI=+0x08` (`ClockSource`) |
| **VideoCore Mailbox** | `0x2000_B880` | `0x3F00_B880` | `READ=+0x00`, `STATUS=+0x18`, `WRITE=+0x20`, Ch `8` |
| **Hardware RNG (`HRNG`)** | `0x2010_4000` | `0x3F10_4000` | `CTRL=+0x00`, `STATUS=+0x04`, `DATA=+0x08` + ChaCha20 |
| **GPIO Controller (`54` lines)** | `0x2020_0000` | `0x3F20_0000` | `GPFSEL0..5=+0x00..14`, `GPSET0=+0x1C`, `GPCLR0=+0x28`, `GPLEV0=+0x34` |
| **PL011 `UART0` (Console)** | `0x2020_1000` | `0x3F20_1000` | `115200 8N1` (`IBRD=26`, `FBRD=3` @ `48 MHz`), GPIO 14/15 `ALT0` |
| **Auxiliary / `MiniUart` (`UART1`)** | `0x2021_5000` | `0x3F21_5000` | `AUX_ENABLES=+0x04`, `MU_IO=+0x40`; drives RFC 1055 `SlipNetDevice` |
| **Arasan `EMMC` / SDHCI** | `0x2030_0000` | `0x3F30_0000` | `BLKSIZECNT=+0x04`, `CMDTM=+0x0C`, `DATA=+0x20` (`StorageActor` FAT32) |
