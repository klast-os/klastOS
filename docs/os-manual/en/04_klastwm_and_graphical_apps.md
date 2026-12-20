# Chapter 4: `KlastWM` Compositor & Graphical Applications

## 4.1 Zero-X11/Wayland Declarative Graphics Architecture

Traditional graphical desktops layer an application toolkit atop Wayland or X11 sockets, shared-memory pixel buffers (`shm_open`), kernel DRM/KMS drivers, and GPU shader pipelines—easily exceeding ten million lines of code before drawing a single rectangle.

KlastOS achieves a crisp, tear-free `1024 × 768` (`32 bpp`) graphical workspace in a few thousand lines of `#![forbid(unsafe_code)]` Rust through **`CompositorActor<F: FramebufferDevice>`** (`crates/services/src/compositor.rs`, `ActorId(5)`), **`klastos-gfx`**, and the shared **`klastwm-core`** window-manager engine (`vendor/klastwm/crates/klastwm-core`, maintained in the standalone `https://github.com/klast-os/klastwm` submodule and reused by `klastwm` on Linux/BSD X11 & Wayland):

1. **Retained Declarative `DrawList` IPC:** Application actors (`ShellActor`, `KlastEditActor`, `KlastBrowserActor`, `ArcadeActor`, `ScriptActor`, `DemoMonitorActor`) never touch framebuffer memory or allocate megabyte per-window bitmaps. Instead, each window owner builds a lightweight `DrawList` (`Vec<DrawCommand>`) using window-local `(0, 0)` coordinates and sends `Message::SubmitDrawList { window_id, draw_list }` to `CompositorActor`.
2. **Seven Vector & Glyph `DrawCommand` Primitives (`crates/kernel/src/actor.rs`):**
   - `DrawCommand::Clear { color: u32 }` — Fills the window's content viewport with `0x00RRGGBB`.
   - `DrawCommand::FillRect { rect: Rect, color: u32 }` — Draws a clipped solid rectangle.
   - `DrawCommand::DrawBorder { rect: Rect, color: u32 }` — Draws a 1-pixel or framed outline.
   - `DrawCommand::DrawText { x: u32, y: u32, text: String, fg: u32, bg: Option<u32> }` — Renders UTF-8 text using KlastOS's built-in **`8 × 16` monospace bitmap font** (covering printable ASCII, single & double Unicode box-drawing `U+2500..U+256C`, all 256 ISO 11548-1 Unicode Braille patterns `U+2800..=U+28FF`, Romanian diacritics `ă, â, î, ș, ț`, and math symbols).
   - `DrawCommand::DrawLogo96 { x: u32, y: u32, fg: u32 }` — Alpha-blends the `96 × 96` Mochi mascot mask (`klastos_logo_96.alpha`) against the underlying surface color.
   - `DrawCommand::DrawLine { x0, y0, x1, y1, color }` & `DrawCommand::DrawCircle { cx, cy, radius, color }` — Integer Bresenham line and Midpoint circle rasterizers used by KlastScript's geometry engine.
3. **Hardware Page-Flipped Double Buffering:** Whenever any window submits a new `DrawList`, changes focus, or updates status telemetry, `CompositorActor` marks the frame dirty, rasterizes visible windows onto the hidden back page of VideoCore IV's `1024 × 1536` virtual framebuffer (`pixels_u32_mut()`), and calls `FramebufferDevice::present()` (`TAG_SET_VIRT_OFFSET = 0x0004_8009`) on the next `40 Hz` tick—eliminating all tearing or flicker.

---

## 4.2 Tiling (Master-Stack) vs. Monocle Layouts & Status Bar Telemetry

`KlastWM` is inspired by classic keyboard-driven tiling window managers (`dwm`, `rio`, and Plan 9's *Acme*): windows arrange themselves automatically without overlapping title-bar drag clutter.

```text
+--------------------------------------------------------------------------+
|  1:klast   []= TILING   *1:shell   2:KlastEdit   AArch64 | Heap | Uptime | <- 26px Bar
+----------------------------------------+---------------------------------+
| > [#1] shell - KlastOS Terminal  FOCUS | [#2] KlastEdit - /hello.ks      |
|----------------------------------------|---------------------------------|
| klastos> run /examples/en/geometry.ks  | /hello.ks [ Save|Reload|Exec ]  |
|                                        |---------------------------------|
|        56% Master Pane                 |   1 | -- KlastScript Demo       |
|        (windows[0])                    |   2 | print("Hello, Mochi!")    |
|                                        +---------------------------------+
|                                        | [#3] klast - /bookmarks.md      |
|                                        |---------------------------------|
|                                        |        44% Vertical Stack       |
|                                        |        (windows[1..N])          |
+----------------------------------------+---------------------------------+
```

### Layout Modes (`WmLayoutMode`)

- **`WmLayoutMode::Tiling` (Master-Stack — Default):**
  - With **1 window open**, that window occupies 100% of the workspace (`6 px` outer margin, `1012 × 730` pixels on `1024 × 768`).
  - With **$N \ge 2$ windows open**, `klastos_gfx::layout` splits the workspace horizontally at a **`56% : 44%`** ratio (`split_h_ratio(56, 100, 6)`): `windows[0]` occupies the left Master column, while `windows[1..N]` divide the right Stack column evenly with `6 px` inner gaps. Every resize automatically notifies affected owners via `Message::WindowResized { window_id, content_width, content_height, focused }` so editors and browsers reflow text columns dynamically.
- **`WmLayoutMode::Monocle` (Fullscreen Focus):**
  - The currently focused window expands to 100% of the workspace while background windows remain alive and selectable via window-focus cycling (`[M] MONOCLE (N)` badge in the top bar).

### Top Status Bar Telemetry (`26 px`)

- **Left Cluster:** Workspace tag (`1:klast`), active layout pill (`[]= TILING` or `[M] MONOCLE (N)`), and per-window tabs (`*1:shell`, `2:KlastEdit`, `3:klast` — active window marked with `*` and a `#38BDF8` cyan underline).
- **Right Cluster:** Refreshed at `2 Hz` (`20` ticks) and on every second rollover, displaying `<ARCH> │ Heap <used>/<total> KiB │ Up HH:MM:SS`.

---

## 4.3 Input Routing & Global Window Manager Shortcuts

All keyboard bytes (`Message::SerialRx(u8)` from UART0 or USB HID keyboard translation) enter **`CompositorActor`** first. Using `klastwm_core::AnsiChordDecoder` (`35 ms` `ESC` disambiguation window), `CompositorActor` checks for global window-management chords before forwarding remaining bytes exclusively to the **currently focused window's owner actor**:

| Active Binding (`v0.1.0`) | Serial / Escape Encoding | CLI Equivalent | Action |
| :--- | :--- | :--- | :--- |
| **`Alt+Enter`** | `ESC` + `CR` (`0x1B 0x0D`) | `wm term` | Spawns a new tiled secondary `ShellActor` terminal window (`shell-2..N`). |
| **`Alt+Tab`**, **`Alt+j`**, or **`Ctrl+N`** | `ESC` + `Tab`/`j` / `0x0E` | `wm focus next` | Cycles keyboard focus forward to the next open window on the active tag. |
| **`Alt+k`** | `ESC` + `k` (`0x1B 0x6B`) | `wm focus prev` | Cycles keyboard focus backward to the previous open window. |
| **`Alt+z`** | `ESC` + `z` (`0x1B 0x7A`) | `wm zoom` | Promotes (swaps) the currently focused stack window into the left Master pane. |
| **`Alt+h`** / **`Alt+l`** | `ESC` + `h` / `ESC` + `l` | `wm mfact -` / `+` | Shrinks or expands the Master pane split width ratio dynamically. |
| **`Alt+1` .. `Alt+9`** | `ESC` + `1`..`9` | `wm tag <1..9>` | Switches active virtual workspace tag (`1..=9` managed by `klastwm-core`). |
| **`Alt+M`** or **`Ctrl+T`** | `ESC` + `m` / `0x14` | `wm layout toggle` | Toggles between **Master-Stack Tiling** (`[]=`) and **Monocle** (`[M]`) layouts. |
| **`Alt+Q`** | `ESC` + `q` (`0x1B 0x71`) | `wm close <id>` | Closes the focused window (`WindowId(1)` primary shell is protected against accidental closure). |
| **`Alt+Shift+Q`** or **`Ctrl+Alt+Del`** | `ESC` + `Q` / `ESC[3;7~` | `shutdown` / `poweroff` | Broadcasts `PrepareShutdown`, flushes FAT32 via `FlushAndSync`, and shows Mochi safe-unplug screen. |
| **`Enter` / `Space` / `Esc`** *(modal)* | `0x0D` / `0x20` / `0x1B` | `welcome` / `guide` | Dismisses the **Welcome & Quick-Start Guide** modal (writing `/.welcomed` on first boot). |
| — | — | `wm focus <id>` / `splash` | Focuses a specific `WindowId` directly / re-displays the `256 × 256` Mochi boot splash overlay. |

> **Dual `Alt+...` and `Ctrl+...` Shortcut Support:** `klastwm_core::AnsiChordDecoder` decodes both standard desktop `Alt+...` chords (emitted natively by USB HID keyboard adapters and terminal `ESC`-prefix sequences within a `35 ms` disambiguation window) and single-byte ASCII control chords (`Ctrl+T = 0x14`, `Ctrl+N = 0x0E`). This guarantees effortless window management even when a host OS terminal emulator intercepts `Alt+Tab` locally before bytes reach a 3-wire serial UART cable.

### First-Boot Welcome Modal & Safe Power-Off Screen

- **First-Boot Welcome & Quick-Start Guide (`/.welcomed`):** On initial boot (whenever `/.welcomed` is absent on the FAT32 volume) or whenever the user runs `welcome` / `guide` (`WmAction::ShowWelcomeGuide`), `CompositorActor` renders a centered, high-contrast **`584 × 370 px`** cheat-sheet modal—sized to fit comfortably inside `640 × 480`, `800 × 600`, and `1024 × 768` framebuffers alike—summarizing `KlastWM` navigation, essential CLI commands, and safe power-off. Pressing `Enter`, `Space`, or `Esc` closes the overlay, persists `/.welcomed` via `StorageActor`, and restores keyboard focus to the active terminal.
- **Safe Power-Off Confirmation Screen (`WmAction::InitiateShutdown`):** Once `StorageActor` confirms `StorageEvent::Flushed` after `ShutdownSyncBarrier` drains in-flight state, `CompositorActor` clears the display to `#0D1117`, renders the Mochi mascot badge, and presents *"SD card synced. It is now safe to unplug your Raspberry Pi."* right before the CPU parks in `wfi`/`wfe`.

---

## 4.4 User Guide: `KlastEdit` Modal Text & Code Editor

Launched via **`edit <filepath>`**, **`KlastEditActor`** (`crates/services/src/editor.rs`, actor name `"klastedit"`) combines **Vi-style modal keyboard speed** with **Rob Pike's Plan 9 *Acme* command tag bar**, running in pure `#![no_std]` Rust with line numbers, dirty-buffer protection, and direct FAT32 persistence via `StorageActor`.

### The Four Editor Modes

1. **`NORMAL` Mode (Default on Open):** Navigation, line operations, entering commands (`:`), or jumping to the Acme tag bar (`Tab`).
2. **`INSERT` Mode:** Direct text entry (`0x20..=0x7E`, `Enter` splits lines, `Backspace` joins lines, `Tab` inserts 4 spaces). Press **`Esc`** (`40 ms` disambiguation window `ESC_DISAMBIG_US`) to return to `NORMAL` mode.
3. **`COMMAND` Mode (`:`):** Bottom prompt for `:w`, `:wq`, `:q`, `:q!`, `:e!`, `:<line_num>`, and `:exec <verb>`.
4. **`ACME TAG` Mode (`Tab` from `NORMAL`):** Highlights the top `[ Save | Reload | Exec | Close ]` bar so buttons can be triggered purely from the keyboard (`Tab` / `h` / `l` / Left / Right to select, `Enter` or `Space` to execute, `Esc` to return to buffer).

### Complete `KlastEdit` Keybinding & Command Table

| Mode | Key / Command | Effect |
| :--- | :--- | :--- |
| **Any Mode** | **`Ctrl+S`** / **`Ctrl+R`** | **Save** buffer to FAT32 immediately / **Reload** buffer from disk (`StorageActor`). |
| **Any Mode** | **`Ctrl+E`** / **`Ctrl+Q`** | **Exec** Acme verb on current line (default `wc`) / **Close** editor (warns once if unsaved `*`). |
| **Normal** | `h` `j` `k` `l` / Arrows | Move cursor Left, Down, Up, Right. |
| **Normal** | `0` / `$` / `Home` / `End` | Jump to start (`col 0`) or end of current line. |
| **Normal** | `gg` / `G` / `PgUp` / `PgDn` | Jump to first line, last line, or scroll viewport by one page. |
| **Normal** | `i` / `I` / `a` / `A` | Enter `INSERT` mode at cursor, line start, after cursor, or line end. |
| **Normal** | `o` / `O` | Open a new blank line below (`o`) or above (`O`) and enter `INSERT` mode. |
| **Normal** | `x` / `Delete` / `dd` | Cut character under cursor (`x`) or cut entire current line (`dd`) into the `SnarfBuffer`. |
| **Normal** | `yy` / `p` | Snarf (copy) current line (`yy`) or paste the `SnarfBuffer` (`p`). |
| **Normal** | `u` / `U` (`Ctrl+Y`) | Transactional **Undo** (`u`) or **Redo** (`U` / `Ctrl+Y`); undoing back to `saved_rev` clears `*`. |
| **Normal** | `Tab` | Focus the top **Plan 9 Acme Tag Bar** (`[ Save \| Reload \| Exec \| Close ]`). |
| **Command** | `:w [path]` / `:wq` | Write buffer to FAT32 (optionally to a new `path`); `:wq` (or `:x`) writes and closes. |
| **Command** | `:q` / `:q!` / `:e!` | Close window (`:q!` discards unsaved edits); `:e!` reloads file from FAT32 disk. |
| **Command** | `:u` / `:redo` / `:snarf` / `:paste` | Undo, redo, snarf current line, or paste from the `SnarfBuffer`. |
| **Command** | `:<number>` | Jump directly to 1-based line `<number>` (e.g., `:42`). |
| **Command** | `:exec <verb>` | Runs built-in Acme buffer/WM verbs: **`wc`** (line/word/byte stats), **`sort`** (lexicographical line sort), **`trim`** (strip trailing whitespace), **`upper`** / **`lower`** (transform current line case), **`undo`** / **`redo`**, or **`toggle`** (toggle `KlastWM` tiling/monocle layout). |

> **Acme Contextual `Exec` Trick:** If the cursor sits on a line inside your document containing a recognized Acme verb (`|sort`, `|trim`, `|upper`, `|lower`, `Save`, `Reload`, or `Close`) and you press **`Ctrl+E`** (or trigger `[ Exec ]` in the top tag bar), `KlastEdit` executes that verb directly—bringing Plan 9's "text as interface" workflow to bare-metal Raspberry Pi!

### Pure `#![no_std]` Editing Core: `klastedit` (Phase 1 MVP)

`KlastEditActor` delegates buffer storage, dirty/revision tracking, disk-stamp external-change detection, transactional undo/redo, and `SnarfBuffer` operations to the dedicated pure **`klastedit`** module (`crates/services/src/klastedit/`): `#![no_std]` + `alloc`, with **no framebuffer calls and no window geometry** — tiling/placement stays with `klastwm-core` inside `CompositorActor` (`REQ-KLAST-01`, Option A). Layout: `gap.rs` (UTF-8 gap buffer + FNV-1a disk stamp), `undo.rs` (transactional deltas), `field.rs` (`TextField`: text + `dot` + monotonic revision + undo), `buffer.rs` (`Buffer`), `tag.rs` (`TagBar`), `snarf.rs` (`SnarfBuffer`), and `mod.rs` (`EditView` / `EditorManager` / `FocusZone` / `EditCommand`).

- **`Buffer` model (`REQ-BUF-01`):** a gap buffer (`GapText`) that snaps every offset to a UTF-8 char boundary and never panics on invalid input (lossy U+FFFD on load), tracking `path: Option<String>` (`None` = untitled `New`), `is_directory` / `is_errors_buf`, the monotonic `rev` / `saved_rev` pair — `is_dirty()` is `rev != saved_rev && !is_directory && !is_errors_buf` — and a lightweight FNV-1a `disk_stamp` (size + content hash) for external-change detection on `Get`/`Put`.
- **Transactional `Undo` / `Redo` (`REQ-BUF-03`):** compact `(pos, removed, inserted)` delta entries, coalesced so consecutive single-character typing is a single undo step (sealed across `Put`/saves, newlines, and `Esc` mode exits); `undo()` / `redo()` restore valid cursor/selection ranges and the revision identifier (undoing back to `saved_rev` clears the dirty flag, while branching edits after undo never collide with `saved_rev`).
- **Editable Acme tag bar (`REQ-UI-02` / `REQ-UI-03`):** in the multi-view Acme model, each [`EditView`] holds two editable fields — `tag` and `body` — each with its own `dot: (start, end)` selection, plus an `active_zone: FocusZone` (`Tag` | `Body`). Tag format: `<path_or_dir><□/■> [system builtins] | [user scratchpad]` — e.g. file: `/foo/bar.txt□ Del Snarf Get | Put Undo Redo Look` (square filled `■` when dirty), directory: `/dir/□ Del Snarf Get | `, `+Errors`: `/dir/+Errors□ Del Snarf | `. The user scratchpad right of `|` (along with its `dot` and undo history) is preserved across `Get`/`Put` refreshes, and `TagBar::working_dir()` derives the shell working directory (`REQ-SH-01`) from the path before the first whitespace or square indicator in the tag.
- **Shared `SnarfBuffer` & commands (`REQ-CMD-02`):** `EditorManager` assigns stable view IDs and owns one shared clipboard across all managed `EditView`s, so `Cut` / `Snarf` / `Paste` work seamlessly across views and between `Tag` and `Body` (ignoring empty `Cut`/`Snarf` selections); `Undo` / `Redo` run on whichever zone has focus.

Host-side `#[cfg(test)]` unit tests (`cargo test -p klastos-services --lib`, wired into `make test-services`) cover UTF-8 boundary safety, dirty-flag flipping + undo back to `saved_rev`, tag left/right splitting with user-scratchpad preservation, `working_dir()` extraction, snarf round-trips across windows/zones, undo grouping, and disk-stamp external-change detection.

---

## 4.5 Built-In Classic Arcade Games Suite (`ArcadeActor`)

To showcase cooperative multi-actor responsiveness and give makers and students a joyful break right inside `KlastWM`, KlastOS ships four zero-dependency `#![no_std]` graphical classics implemented in **`ArcadeActor<R: RngSource>`** (`crates/services/src/arcade/`).

### Cooperative Timer-Driven Architecture & Persistent High Scores

- **Non-Blocking 40 Hz Game Loop:** Each launched game registers its own `WindowId` in `CompositorActor`, receives `Message::SerialRx` keyboard input only while focused, and advances game physics on `Message::Tick` (`40 Hz`) before submitting a lightweight `DrawList`. Adjacent tiled terminals, background scripts, and network services remain 100% responsive even during fast-paced gameplay.
- **Persistent FAT32 Leaderboard (`/highscores.txt`):** Typing **`games`** (or **`arcade`**) in `ShellActor` lists all four games alongside their current record scores stored in `/highscores.txt`. Whenever a player beats a record (or exits/shuts down cleanly), `ArcadeActor` serializes the updated `HighScoreTable` to `StorageActor` (`StorageCmd::WriteFile`).

### Catalog of Built-In Games & Controls

| CLI Command | Game & Mechanics | Game-Specific & Shared Controls |
| :--- | :--- | :--- |
| **`snake`** | **Nokia-Style Grid Snake:** Growing block snake, `RngSource` food spawning, progressive speedups, solid vs. wrap-around arena walls, and classic monochrome green LCD mode. | `WASD` / `Arrows` steer; **`Tab`** toggles wrap/solid walls; **`C`** toggles Green LCD / Midnight palette. |
| **`tetris`** | **10 × 20 Falling Blocks:** Standard 7-bag tetromino generator (`I, O, T, S, Z, J, L`), wall-kick rotation, landing ghost piece, next-piece preview box, and Single/Double/Triple/Tetris line-clear level scaling. | `Left`/`Right` (`A`/`D`) shift; `Up`/`W`/`Space` rotate; `Down`/`S` soft drop; **`Enter`** hard drop. |
| **`pong`** | **Paddle Tennis (1P & 2P):** Supports **1-Player vs. Smart AI** (3 difficulty levels) and **2-Player Local** on one keyboard, angle deflection by paddle hit offset, first-to-11 match rules. | **`Space`** serve; **`M`** toggles 1P / 2P mode; **`Tab`** cycles AI difficulty; `W`/`S` Left Paddle, `Up`/`Down` Right Paddle. |
| **`batty`** *(or `breakout`)* | **Arkanoid Brick-Breaker:** Multi-row colored brick wall with multi-hit armored bricks, paddle-offset ball reflection physics, 3 lives, and 4 progressive brick layouts. | `Left`/`Right` (`A`/`D`) move paddle; **`Space`** launches ball from paddle. |
| *(All 4 Games)* | **Universal `ArcadeActor` Bindings:** Work identically across UART and USB HID keyboards, and respond cleanly to `SystemCmd::PrepareShutdown`. | **`P`** Pause / Resume • **`R`** Restart match • **`Q`** or **`Esc`** Close window (`Alt+M` toggles fullscreen). |
