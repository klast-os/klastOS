// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Core actor primitives: identifiers, typed messages, window compositor protocol,
//! isolated execution context, and [`Actor`] trait.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use klastos_gfx::Rect;
use klastos_hal::{
    DhtModel, DhtReading, GpioPinSnapshot, PinLevel, PinMode, UltrasonicReading,
};

use crate::allocator::HeapStats;

/// Unique opaque address of an actor registered with the cooperative scheduler.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ActorId(pub u32);

impl fmt::Display for ActorId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "actor#{}", self.0)
    }
}

/// Unique opaque identifier of a client window managed by `CompositorActor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WindowId(pub u32);

impl fmt::Display for WindowId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{}", self.0)
    }
}

/// Workspace window arrangement mode in `CompositorActor` (`KlastWM` style).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WmLayoutMode {
    /// Master-Stack tiling: primary master pane on the left, remaining windows stacked vertically on the right.
    Tiling,
    /// Full-screen focused window occupying the entire workspace area below the status bar.
    Monocle,
}

impl fmt::Display for WmLayoutMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Tiling => f.write_str("tiling"),
            Self::Monocle => f.write_str("monocle"),
        }
    }
}

/// High-level 2D drawing command executed within a window's clipped client viewport.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DrawCommand {
    /// Fills the entire window client viewport with `color` (`0x00RRGGBB`).
    Clear {
        /// Fill color (`0x00RRGGBB`).
        color: u32,
    },
    /// Fills window-local `rect` with `color` (`0x00RRGGBB`).
    FillRect {
        /// Window-local rectangle bounds.
        rect: Rect,
        /// Fill color (`0x00RRGGBB`).
        color: u32,
    },
    /// Renders UTF-8 text at window-local `(x, y)` using the built-in 8x16 monospace font.
    DrawText {
        /// Window-local X coordinate in pixels.
        x: u32,
        /// Window-local Y coordinate in pixels.
        y: u32,
        /// UTF-8 string (ASCII + box-drawing/block characters).
        text: String,
        /// Foreground glyph color (`0x00RRGGBB`).
        fg: u32,
        /// Optional opaque background cell color (`None` = transparent background).
        bg: Option<u32>,
    },
    /// Draws a 1-pixel border along the perimeter of window-local `rect`.
    DrawBorder {
        /// Window-local rectangle bounds.
        rect: Rect,
        /// Border stroke color (`0x00RRGGBB`).
        color: u32,
    },
    /// Alpha-blends the compile-time `96x96` Mochi mascot badge (`klastos_logo_96.alpha`)
    /// at window-local `(x, y)` tinted with `fg` (`0x00RRGGBB`).
    DrawLogo96 {
        /// Window-local X coordinate in pixels.
        x: u32,
        /// Window-local Y coordinate in pixels.
        y: u32,
        /// Foreground tint color (`0x00RRGGBB`).
        fg: u32,
    },
    /// Rasterizes a 1-pixel line segment from window-local `(x0, y0)` to `(x1, y1)` via Bresenham.
    DrawLine {
        /// Start X coordinate in window-local pixels.
        x0: i32,
        /// Start Y coordinate in window-local pixels.
        y0: i32,
        /// End X coordinate in window-local pixels.
        x1: i32,
        /// End Y coordinate in window-local pixels.
        y1: i32,
        /// Stroke color (`0x00RRGGBB`).
        color: u32,
    },
    /// Rasterizes a 1-pixel circle centered at window-local `(cx, cy)` via midpoint circle.
    DrawCircle {
        /// Center X coordinate in window-local pixels.
        cx: i32,
        /// Center Y coordinate in window-local pixels.
        cy: i32,
        /// Circle radius in pixels.
        radius: i32,
        /// Stroke color (`0x00RRGGBB`).
        color: u32,
    },
}

/// Retained display list of high-level drawing commands submitted by a client actor to `CompositorActor`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DrawList {
    /// Ordered sequence of commands replayed inside the window's clipped content rect.
    pub commands: Vec<DrawCommand>,
}

impl DrawList {
    /// Creates an empty [`DrawList`].
    pub const fn new() -> Self {
        Self {
            commands: Vec::new(),
        }
    }

    /// Creates an empty [`DrawList`] pre-allocated for `capacity` commands.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            commands: Vec::with_capacity(capacity),
        }
    }

    /// Appends [`DrawCommand::Clear`].
    pub fn clear(&mut self, color: u32) {
        self.commands.push(DrawCommand::Clear { color });
    }

    /// Appends [`DrawCommand::FillRect`].
    pub fn fill_rect(&mut self, rect: Rect, color: u32) {
        self.commands.push(DrawCommand::FillRect { rect, color });
    }

    /// Appends [`DrawCommand::DrawText`].
    pub fn draw_text(
        &mut self,
        x: u32,
        y: u32,
        text: impl Into<String>,
        fg: u32,
        bg: Option<u32>,
    ) {
        self.commands.push(DrawCommand::DrawText {
            x,
            y,
            text: text.into(),
            fg,
            bg,
        });
    }

    /// Appends [`DrawCommand::DrawBorder`].
    pub fn draw_border(&mut self, rect: Rect, color: u32) {
        self.commands.push(DrawCommand::DrawBorder { rect, color });
    }

    /// Appends [`DrawCommand::DrawLogo96`] (`96x96` Mochi mascot badge).
    pub fn draw_logo_96(&mut self, x: u32, y: u32, fg: u32) {
        self.commands.push(DrawCommand::DrawLogo96 { x, y, fg });
    }

    /// Appends [`DrawCommand::DrawLine`].
    pub fn draw_line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, color: u32) {
        self.commands
            .push(DrawCommand::DrawLine { x0, y0, x1, y1, color });
    }

    /// Appends [`DrawCommand::DrawCircle`].
    pub fn draw_circle(&mut self, cx: i32, cy: i32, radius: i32, color: u32) {
        self.commands.push(DrawCommand::DrawCircle {
            cx,
            cy,
            radius,
            color,
        });
    }
}

/// Administrative window-manager control action sent to `CompositorActor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WmAction {
    /// Switches workspace arrangement to a specific [`WmLayoutMode`].
    SetLayout(WmLayoutMode),
    /// Toggles between [`WmLayoutMode::Tiling`] and [`WmLayoutMode::Monocle`].
    ToggleLayout,
    /// Focuses the window identified by [`WindowId`].
    FocusWindow(WindowId),
    /// Cycles focus to the next managed window.
    CycleFocus,
    /// Cycles focus backward to the previous managed window.
    FocusPrev,
    /// Promotes the focused window into the primary Master slot (or swaps Master #1 and #2).
    ZoomMaster,
    /// Increases the Master column width ratio (`mfact`).
    IncMasterWidth,
    /// Decreases the Master column width ratio (`mfact`).
    DecMasterWidth,
    /// Switches active workspace tag (`1..=9`).
    SwitchTag(u8),
    /// Closes the window identified by [`WindowId`] and notifies its owner actor.
    CloseWindow(WindowId),
    /// Queries a human-readable table of open windows and active layout state.
    ListWindows,
    /// Displays the native full-screen Mochi `256x256` boot splash overlay briefly.
    ShowBootSplash,
    /// Opens or re-opens the centered interactive **Welcome & Quick-Start Guide** modal in `CompositorActor`.
    ShowWelcomeGuide,
    /// Spawns a new secondary `ShellActor` terminal window (`Alt + Enter`).
    SpawnTerminal,
    /// Initiates the orderly system-wide shutdown sequence (`shutdown`, `poweroff`, `Alt+Shift+Q`).
    InitiateShutdown,
}

/// System-wide lifecycle control command coordinated across KlastOS actors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemCmd {
    /// Instructs running application, editor, arcade, and script actors to stop cleanly
    /// and flush any pending state prior to [`StorageCmd::FlushAndSync`] and power-off.
    PrepareShutdown,
}

/// Error returned when an actor attempts to enqueue a message to another actor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendError {
    /// Target [`ActorId`] does not correspond to a live actor.
    UnknownActor(ActorId),
    /// Target actor's bounded inbox has reached capacity.
    InboxFull(ActorId),
}

impl fmt::Display for SendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownActor(id) => write!(f, "unknown destination {id}"),
            Self::InboxFull(id) => write!(f, "inbox full for {id}"),
        }
    }
}

/// Sub-category of telemetry requested from `TelemetryActor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TelemetryQuery {
    /// Full system report.
    All,
    /// Active actors table and message counters.
    Actors,
    /// Kernel heap memory statistics.
    Memory,
    /// Monotonic clock ticks and formatted uptime.
    Uptime,
}

/// Boot-time and dependency-sequencing lifecycle state of a KlastOS [`Actor`].
///
/// Hardware driver actors (such as `WifiBootstrapActor` and upcoming Milestone 7 `WifiActor`)
/// begin in [`Self::Uninitialized`], transition to [`Self::WaitingForFirmware`] while
/// streaming binary blobs from `StorageActor` via [`StorageCmd::ReadBlob`], and become
/// [`Self::Ready`] once all required firmware/NVRAM bytes arrive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActorLifecycleState {
    /// Newly constructed actor awaiting initial bootstrap or hardware probe.
    Uninitialized,
    /// Asynchronously receiving chunked firmware/NVRAM blobs from `StorageActor`.
    WaitingForFirmware,
    /// Fully initialized and operational.
    Ready,
    /// Degraded or waiting for user firmware provisioning (`make fetch-firmware`).
    Failed,
}

impl fmt::Display for ActorLifecycleState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Uninitialized => f.write_str("UNINIT"),
            Self::WaitingForFirmware => f.write_str("FW_WAIT"),
            Self::Ready => f.write_str("READY"),
            Self::Failed => f.write_str("NO_FW"),
        }
    }
}

/// Value-type snapshot of a single actor's scheduling, lifecycle, message, and heap statistics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActorSummary {
    /// Unique actor identifier.
    pub id: ActorId,
    /// Registered symbolic name (e.g. `"telemetry"`, `"compositor"`, `"net"`, `"storage"`, `"shell"`).
    pub name: &'static str,
    /// Explicit boot/dependency lifecycle state reported by [`Actor::lifecycle_state`].
    pub lifecycle: ActorLifecycleState,
    /// Number of unread messages currently waiting in this actor's inbox.
    pub queued_messages: usize,
    /// Total messages handled by this actor since spawn.
    pub processed_messages: u64,
    /// Total messages sent by this actor to peers since spawn.
    pub sent_messages: u64,
    /// Live heap bytes attributed to this actor (constructor + dynamic turn allocations).
    pub heap_bytes: usize,
}

/// Metadata summary of a managed window returned by `CompositorActor` for live `top` inspection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WmWindowInfo {
    /// Window identifier.
    pub id: WindowId,
    /// Owning client [`ActorId`].
    pub owner: ActorId,
    /// Window title string.
    pub title: String,
    /// Client content viewport width in pixels.
    pub width: u32,
    /// Client content viewport height in pixels.
    pub height: u32,
    /// `true` if currently focused.
    pub focused: bool,
    /// `true` if currently visible on screen.
    pub visible: bool,
}

/// Snapshot of `NetActor` IPv4 configuration, entropy source, epoch clock, and packet counters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetStatusReport {
    /// Physical/virtual link carrier status.
    pub link_up: bool,
    /// Active transport description (e.g. `"SLIP-UART1 (Host Bridge)"`).
    pub transport: &'static str,
    /// Active entropy backend feeding TLS 1.3 (`"BCM283x Hardware TRNG"` or fallback).
    pub rng_backend: &'static str,
    /// Station Ethernet MAC address.
    pub mac: [u8; 6],
    /// Assigned IPv4 address and CIDR prefix length (`([a, b, c, d], prefix_len)`).
    pub ipv4_cidr: Option<([u8; 4], u8)>,
    /// Default IPv4 gateway address.
    pub gateway_ipv4: Option<[u8; 4]>,
    /// Configured DNS resolver IPv4 addresses.
    pub dns_servers: Vec<[u8; 4]>,
    /// Total Ethernet/SLIP frames transmitted.
    pub tx_packets: u64,
    /// Total Ethernet/SLIP frames received.
    pub rx_packets: u64,
    /// Total Layer-2 bytes transmitted.
    pub tx_bytes: u64,
    /// Total Layer-2 bytes received.
    pub rx_bytes: u64,
    /// Current Unix epoch timestamp (seconds since `1970-01-01T00:00:00Z`) for X.509 validation.
    pub epoch_secs: u64,
    /// Origin of the current epoch synchronization (`"SNTPv4"`, `"manual (settime)"`, etc.).
    pub epoch_source: &'static str,
}

/// HTTP request method supported by `NetActor` and [`HttpClient`](../../klastos_services/http/trait.HttpClient.html).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpMethod {
    /// HTTP `GET`.
    Get,
    /// HTTP `HEAD`.
    Head,
}

impl fmt::Display for HttpMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Get => f.write_str("GET"),
            Self::Head => f.write_str("HEAD"),
        }
    }
}

/// Typed HTTP/1.1 request message payload sent by `ShellActor` or future `KlastBrowserActor` to `NetActor`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRequest {
    /// HTTP method (`GET` / `HEAD`).
    pub method: HttpMethod,
    /// Target `http://` or `https://` URL.
    pub url: String,
    /// Optional additional request headers `(name, value)`.
    pub headers: Vec<(String, String)>,
}

impl HttpRequest {
    /// Constructs a `GET` [`HttpRequest`] for `url`.
    pub fn get(url: impl Into<String>) -> Self {
        Self {
            method: HttpMethod::Get,
            url: url.into(),
            headers: Vec::new(),
        }
    }
}

/// Owned HTTP/1.1 response message payload returned asynchronously by `NetActor`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponse {
    /// Effective URL fetched.
    pub url: String,
    /// Resolved remote IPv4 address.
    pub remote_ipv4: [u8; 4],
    /// Remote TCP port (`80`, `443`, or custom).
    pub remote_port: u16,
    /// `true` if fetched over encrypted TLS 1.3 (`embedded-tls`), `false` for plain TCP.
    pub used_tls13: bool,
    /// Numeric HTTP status code (e.g., `200`, `404`).
    pub status_code: u16,
    /// Reason phrase from the HTTP status line (e.g., `"OK"`).
    pub reason: String,
    /// Parsed HTTP response headers `(name, value)`.
    pub headers: Vec<(String, String)>,
    /// Decoded HTTP response body bytes.
    pub body: Vec<u8>,
}

/// Metadata for a single file or subdirectory entry returned by `StorageActor`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageEntry {
    /// Display filename (VFAT Long File Name when present, otherwise lowercase 8.3 name).
    pub name: String,
    /// Underlying MS-DOS 8.3 short filename stored in the FAT directory entry.
    pub short_name: String,
    /// `true` if this entry is a directory, `false` for a regular file.
    pub is_dir: bool,
    /// `true` if the FAT Read-Only attribute bit is set.
    pub read_only: bool,
    /// File size in bytes (`0` for directories).
    pub size_bytes: u32,
    /// Human-readable modification timestamp (`YYYY-MM-DD HH:MM`).
    pub modified: String,
}

/// Typed filesystem command sent to `StorageActor` (`"storage"`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StorageCmd {
    /// Lists files and subdirectories at `path` (`"/"` or `""` for the root directory).
    ListDir {
        /// Target directory path.
        path: String,
    },
    /// Reads the complete byte contents of the file at `path`.
    ReadFile {
        /// Source file path.
        path: String,
    },
    /// Creates, overwrites (`append = false`), or appends (`append = true`) `data` to `path`.
    WriteFile {
        /// Target file path.
        path: String,
        /// Bytes to write or append.
        data: Vec<u8>,
        /// `true` to append at EOF, `false` to create or truncate.
        append: bool,
    },
    /// Deletes the file at `path`.
    Delete {
        /// File path to remove.
        path: String,
    },
    /// Copies the file at `src` to `dst`.
    Copy {
        /// Source file path.
        src: String,
        /// Destination file path.
        dst: String,
    },
    /// Moves/renames the file at `src` to `dst`.
    Move {
        /// Source file path.
        src: String,
        /// Destination file path.
        dst: String,
    },
    /// Creates a new directory at `path`.
    MakeDir {
        /// Directory path to create.
        path: String,
    },
    /// Cooperatively streams a binary firmware or NVRAM blob (up to 512 KiB, e.g. under
    /// `"/firmware/"`) to `reply_to` in non-blocking [`StorageEvent::BlobChunk`] messages,
    /// yielding between SD block reads so real-time UART and compositor actors stay responsive.
    ReadBlob {
        /// Static firmware file path on the FAT32 volume (e.g. `"/firmware/brcmfmac43430-sdio.bin"`).
        path: &'static str,
        /// Target hardware driver actor receiving [`StorageEvent::BlobChunk`] messages.
        reply_to: ActorId,
    },
    /// Synchronously closes any open streaming handles and flushes all pending FAT32 / SD
    /// controller buffers to non-volatile microSD flash prior to power-off.
    FlushAndSync,
}

/// Typed filesystem response returned asynchronously by `StorageActor`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StorageEvent {
    /// Directory entries returned for [`StorageCmd::ListDir`].
    DirListing {
        /// Canonicalized directory path.
        path: String,
        /// Files and subdirectories inside `path`.
        entries: Vec<StorageEntry>,
        /// Total capacity of the underlying block device in bytes.
        capacity_bytes: u64,
    },
    /// Raw file payload returned for [`StorageCmd::ReadFile`].
    FileData {
        /// Canonicalized file path.
        path: String,
        /// File bytes read from FAT32.
        data: Vec<u8>,
    },
    /// Single cooperative binary chunk streamed by `StorageActor` for [`StorageCmd::ReadBlob`].
    BlobChunk {
        /// Static firmware path requested in [`StorageCmd::ReadBlob`].
        path: &'static str,
        /// Byte offset of `data` within the complete blob (`0..total_bytes`).
        offset: u32,
        /// Total byte length of the complete blob on the FAT32 volume.
        total_bytes: u32,
        /// Raw chunk bytes read during this cooperative scheduler turn.
        data: Vec<u8>,
        /// `true` when this chunk completes the blob transfer (`offset + data.len() == total_bytes`).
        is_last: bool,
    },
    /// Error reported for a [`StorageCmd::ReadBlob`] request (e.g. missing firmware file).
    BlobError {
        /// Static firmware path requested in [`StorageCmd::ReadBlob`].
        path: &'static str,
        /// Human-readable diagnostic error message.
        message: String,
    },
    /// Successful completion of a mutating [`StorageCmd`] (`WriteFile`, `Delete`, `Copy`, `Move`, `MakeDir`).
    Ok {
        /// Human-readable confirmation summary.
        message: String,
    },
    /// Successful completion of [`StorageCmd::FlushAndSync`] prior to system shutdown.
    Flushed {
        /// Human-readable sync confirmation summary.
        message: String,
    },
    /// Filesystem or SD/EMMC hardware error.
    Error {
        /// Human-readable diagnostic error message.
        message: String,
    },
}

/// Typed GPIO operation dispatched to `GpioActor`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GpioCmd {
    /// Configures user-allowed `pin` as [`PinMode::Input`] or [`PinMode::Output`].
    SetMode {
        /// Broadcom (BCM) GPIO number (`0..=53`).
        pin: u8,
        /// Target pin direction.
        mode: PinMode,
    },
    /// Drives user-allowed `pin` to [`PinLevel::Low`] (`0`) or [`PinLevel::High`] (`1`).
    Write {
        /// Broadcom (BCM) GPIO number (`0..=53`).
        pin: u8,
        /// Target digital logic level.
        level: PinLevel,
    },
    /// Samples the digital [`PinLevel`] on user-allowed `pin`.
    Read {
        /// Broadcom (BCM) GPIO number (`0..=53`).
        pin: u8,
    },
    /// Drives a 50 Hz (`20 ms` period) RC servo PWM pulse on hardware PWM0 `pin` (`BCM 12` or `BCM 18`),
    /// clamping `degrees` safely to `0..=180` (`1.0 ms`..`2.0 ms`).
    SetServoAngle {
        /// Broadcom (BCM) GPIO number (`12` or `18`).
        pin: u8,
        /// Target servo horn angle in degrees (`0..=180`).
        degrees: u8,
    },
    /// Generates a 50% duty-cycle square-wave audio tone (`freq_hz` clamped to `50..=8000 Hz`)
    /// on hardware PWM0 (`BCM 12, 18`) or PWM1 (`BCM 13, 19`) for `duration_ms` milliseconds,
    /// yielding cooperatively to the scheduler during playback and silencing the pin afterward.
    StartTone {
        /// Broadcom (BCM) GPIO number (`12`, `13`, `18`, or `19`).
        pin: u8,
        /// Desired square-wave frequency in Hertz (`50..=8000`, or `0` for silence).
        freq_hz: u16,
        /// Playback duration in milliseconds.
        duration_ms: u32,
    },
    /// Immediately stops any active PWM audio tone on `pin` and drives the pin `LOW`.
    StopTone {
        /// Broadcom (BCM) GPIO number (`12`, `13`, `18`, or `19`).
        pin: u8,
    },
    /// Performs a timeout-guarded single-wire `DHT11` / `DHT22` sensor readout on user-allowed `pin`.
    ReadDht {
        /// Broadcom (BCM) GPIO number (`0..=53`, typically `BCM 4`).
        pin: u8,
        /// Sensor family ([`DhtModel::Dht11`] or [`DhtModel::Dht22`]).
        model: DhtModel,
    },
    /// Measures obstacle distance in centimeters (`duration_us / 58`) via an `HC-SR04` ultrasonic sensor.
    ReadUltrasonic {
        /// `TRIG` output BCM GPIO number.
        trig_pin: u8,
        /// `ECHO` input BCM GPIO number (via `3.3V` voltage divider on 5V modules).
        echo_pin: u8,
    },
    /// Initializes the `128×64` **SSD1306** OLED display (`0x3C`) over hardware `I2C1` (`BCM 2/3`).
    OledInit,
    /// Clears the `128×64` off-screen SSD1306 OLED framebuffer.
    OledClear,
    /// Draws `8×8` bitmap text onto the off-screen SSD1306 OLED framebuffer at `(x, y)`.
    OledText {
        /// Horizontal pixel coordinate (`0..128`).
        x: i32,
        /// Vertical pixel coordinate (`0..64`).
        y: i32,
        /// UTF-8 string to render.
        text: String,
    },
    /// Draws an outlined (`filled == false`) or solid (`filled == true`) rectangle onto the OLED buffer.
    OledRect {
        /// Top-left X coordinate.
        x: i32,
        /// Top-left Y coordinate.
        y: i32,
        /// Width in pixels.
        w: i32,
        /// Height in pixels.
        h: i32,
        /// `true` for filled rectangle, `false` for 1-px border.
        filled: bool,
    },
    /// Draws a 1-px Bresenham line segment onto the off-screen SSD1306 OLED buffer.
    OledLine {
        /// Start X coordinate.
        x1: i32,
        /// Start Y coordinate.
        y1: i32,
        /// End X coordinate.
        x2: i32,
        /// End Y coordinate.
        y2: i32,
    },
    /// Flushes the `1024`-byte `128×64` OLED buffer to the physical SSD1306 over I2C1 (and logs an ASCII preview in QEMU).
    OledShow,
    /// Enables or disables QEMU/console live GPIO transition trace logging.
    SetTrace {
        /// `true` to log pin mode/level changes to the console, `false` for silent operation.
        enabled: bool,
    },
    /// Queries a snapshot of all user-allowed 40-pin header GPIOs and trace state.
    QueryStatus,
}

/// Typed GPIO outcome returned by `GpioActor`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GpioEvent {
    /// Successful pin configuration, write, read, or trace update.
    Ok {
        /// Target BCM GPIO number (`0` for global trace updates).
        pin: u8,
        /// Sampled or driven [`PinLevel`] when applicable.
        level: Option<PinLevel>,
        /// Human-readable confirmation summary.
        message: String,
    },
    /// Successful 50 Hz servo PWM update on `BCM 12` or `BCM 18`.
    ServoOk {
        /// Target BCM GPIO number (`12` or `18`).
        pin: u8,
        /// Clamped servo angle (`0..=180`).
        degrees: u8,
        /// Driven pulse width in microseconds (`1000..=2000 µs`).
        pulse_us: u16,
        /// `true` when logged in QEMU mock mode.
        simulated: bool,
        /// Human-readable confirmation summary.
        message: String,
    },
    /// Completed cooperative piezo buzzer tone playback or `no_tone` silence operation.
    ToneOk {
        /// Target BCM GPIO number (`12`, `13`, `18`, or `19`).
        pin: u8,
        /// Applied frequency in Hertz (`0` when silenced).
        freq_hz: u16,
        /// Elapsed tone duration in milliseconds.
        duration_ms: u32,
        /// `true` when logged in QEMU mock mode.
        simulated: bool,
        /// Human-readable confirmation summary.
        message: String,
    },
    /// Completed single-wire `DHT11` / `DHT22` readout (`reading == None` when unplugged or checksum fails).
    DhtSample {
        /// Target BCM GPIO number.
        pin: u8,
        /// Sensor model queried.
        model: DhtModel,
        /// Validated `[temperature_c, humidity_pct]` sample, or `None` on timeout/checksum mismatch.
        reading: Option<DhtReading>,
        /// Human-readable status summary.
        message: String,
    },
    /// Completed `HC-SR04` ultrasonic distance measurement (`reading == None` on timeout/out-of-range).
    UltrasonicSample {
        /// `TRIG` BCM GPIO number.
        trig_pin: u8,
        /// `ECHO` BCM GPIO number.
        echo_pin: u8,
        /// Measured distance in centimeters (`2..=400 cm`), or `None` on timeout.
        reading: Option<UltrasonicReading>,
        /// Human-readable status summary.
        message: String,
    },
    /// Completed **SSD1306** `128×64` I2C OLED operation.
    OledOk {
        /// `true` when the OLED module responded on I2C1 (`0x3C`) or is active in QEMU mock mode.
        connected: bool,
        /// `true` when running in QEMU mock mode.
        simulated: bool,
        /// Human-readable confirmation summary.
        message: String,
    },
    /// Safety allowlist rejection or hardware configuration error.
    Error {
        /// Requested BCM GPIO number.
        pin: u8,
        /// Educational diagnostic explanation (e.g., why UART/SPI/SD pins are protected).
        message: String,
    },
    /// Snapshot of all user-accessible 40-pin header GPIOs.
    StatusReport {
        /// Whether live QEMU/UART pin trace logging is currently enabled.
        trace_enabled: bool,
        /// State of every user-allowed BCM GPIO pin.
        pins: Vec<GpioPinSnapshot>,
        /// Static allowlist of user-accessible BCM header pins.
        allowed_pins: &'static [u8],
    },
}

/// Interactive TUI dialog box descriptor requested by a `ScriptActor` (`dialog_msg`,
/// `dialog_ask`, or `dialog_choice`) and rendered inside `ShellActor`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScriptDialogRequest {
    /// Framed message box with word-wrapped body and `[ OK ]` confirmation button.
    Msg {
        /// Dialog header title.
        title: String,
        /// Body text (word-wrapped automatically).
        message: String,
    },
    /// Framed text-entry prompt returning the user's entered string on `Enter`.
    Ask {
        /// Dialog header title.
        title: String,
        /// Question text shown above the input field.
        question: String,
    },
    /// Framed arrow/number-selectable option menu returning the 0-based chosen index.
    Choice {
        /// Dialog header title.
        title: String,
        /// Question text shown above the menu list.
        question: String,
        /// Non-empty option labels.
        options: Vec<String>,
    },
}

/// User response emitted by `ShellActor` when an interactive [`ScriptDialogRequest`] completes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScriptDialogResponse {
    /// User acknowledged [`ScriptDialogRequest::Msg`] via `Enter` or `Space`.
    Ack,
    /// User submitted text in [`ScriptDialogRequest::Ask`].
    Text(String),
    /// User confirmed 0-based option index in [`ScriptDialogRequest::Choice`].
    Selected(usize),
}

/// Typed inference or model-inspection request dispatched to `AiActor` (`"ai"`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AiCmd {
    /// Streams character-level Bigram/Markov predictions cooperatively from `prompt`.
    BigramGenerate {
        /// Initial UTF-8 prompt string.
        prompt: String,
        /// Number of characters to generate (`1..=2048`).
        max_chars: u16,
        /// Sampling temperature in hundredths (`0` = greedy, `80` = `0.80`).
        temp_centi: u16,
        /// Optional explicit deterministic RNG seed (`None` mixes monotonic hardware ticks).
        seed: Option<u64>,
    },
    /// Loads a `.klastai` (`KAI1`) binary model from FAT32 (`StorageActor`) and inspects its
    /// header hyperparameters, byte offsets, parameter counts, and `INT8` memory footprint.
    InspectModel {
        /// Canonicalized FAT32 path (e.g. `"/models/nano_mochi.klastai"`).
        path: String,
    },
    /// Loads (or reuses cached) quantized `.klastai` Nano-Transformer at `model_path` and streams
    /// `max_tokens` tokens cooperatively (`Message::AiStep`) from `prompt`.
    TransformerGenerate {
        /// Canonicalized FAT32 `.klastai` path (e.g. `"/models/mochi_stories.klastai"`).
        model_path: String,
        /// Initial UTF-8 prompt context.
        prompt: String,
        /// Maximum subword/character tokens to generate (`1..=512`).
        max_tokens: u16,
        /// Sampling temperature in hundredths (`0` = greedy, `45` = `0.45`).
        temp_centi: u16,
        /// Optional explicit deterministic RNG seed (`None` mixes monotonic hardware ticks).
        seed: Option<u64>,
        /// `true` to emit an info banner and echo `prompt` (for interactive shell commands);
        /// `false` to emit strictly newly generated continuation tokens (for `KlastEdit` `Ctrl+Space`).
        echo_prompt: bool,
        /// `true` to halt cleanly at a double-newline (`"\n\n"`) block boundary (ideal for code functions).
        stop_at_block_end: bool,
    },
    /// Runs a deterministic inference benchmark (`Scalar Rust` vs. `RISC-V RVV 1.0` when available)
    /// over `steps` full Nano-Transformer forward passes on `model_path`.
    Benchmark {
        /// Canonicalized FAT32 `.klastai` path (defaults to `"/models/mochi_stories.klastai"`).
        model_path: String,
        /// Number of token forward passes to execute per backend (`1..=64`).
        steps: u16,
    },
    /// Urgent `Ctrl+C` cancellation halting any active cooperative generation stream.
    Cancel,
}

/// Typed asynchronous response or token-stream event emitted by `AiActor` (`"ai"`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AiEvent {
    /// Incremental token/character slice emitted during cooperative generation.
    StreamChunk {
        /// Newly generated UTF-8 fragment.
        text: String,
    },
    /// Final completion trailer emitted once cooperative generation finishes or is cancelled.
    StreamFinished {
        /// Human-readable throughput / token-count trailer line.
        summary: String,
    },
    /// Formatted `.klastai` model architecture and byte-offset report.
    ModelInfo {
        /// Multi-line inspection table.
        report: String,
    },
    /// Diagnostic error description (e.g. missing `.klastai` file or corrupt `KAI1` header).
    Error {
        /// Human-readable diagnostic error message.
        message: String,
    },
}

/// Verification summary for a single loaded binary firmware or NVRAM blob.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FirmwareBlobSummary {
    /// FAT32 path under `/firmware/`.
    pub path: &'static str,
    /// Total assembled blob size in bytes.
    pub size_bytes: usize,
    /// Number of cooperative [`StorageEvent::BlobChunk`] messages received.
    pub chunks_received: u32,
    /// IEEE 802.3 CRC-32 checksum verified across the assembled bytes.
    pub crc32: u32,
}

/// Boot-time firmware dependency status snapshot reported by `WifiBootstrapActor`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FirmwareStatusReport {
    /// Target Wi-Fi chipset profile (`"CYW43430 (Pi Zero W)"` or `"CYW43436 (Pi Zero 2 W)"`).
    pub chip_name: &'static str,
    /// Current actor lifecycle state (`Uninitialized`, `WaitingForFirmware`, `Ready`, `Failed`).
    pub lifecycle: ActorLifecycleState,
    /// Path currently streaming when `lifecycle == WaitingForFirmware`.
    pub active_path: Option<&'static str>,
    /// In-flight `(received_bytes, total_bytes)` progress when streaming.
    pub inflight_progress: Option<(u32, u32)>,
    /// Elapsed wall-clock load time in microseconds across cooperative chunks.
    pub load_elapsed_us: u64,
    /// Completed and checksummed firmware/NVRAM blobs.
    pub loaded_blobs: Vec<FirmwareBlobSummary>,
    /// Diagnostic error description if firmware loading failed.
    pub error: Option<String>,
}

/// Complete value-type telemetry report passed by message from `TelemetryActor` to requesters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TelemetryReport {
    /// Raw hardware timer ticks elapsed since boot.
    pub uptime_ticks: u64,
    /// Hardware clock frequency in Hz.
    pub clock_hz: u64,
    /// Computed monotonic uptime in microseconds.
    pub uptime_micros: u64,
    /// Cooperative turns executed by the kernel scheduler.
    pub scheduler_ticks: u64,
    /// Total typed messages delivered across all actor inboxes.
    pub total_messages_routed: u64,
    /// Live kernel heap allocator statistics.
    pub heap: HeapStats,
    /// Per-actor state and message counters.
    pub actors: Vec<ActorSummary>,
}

/// Strongly-typed message envelope exchanged between isolated KlastOS actors.
///
/// KlastOS forbids shared mutable state between actors: all inter-actor coordination
/// occurs exclusively by passing owned [`Message`] values through bounded FIFO inboxes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// Lifecycle initialization signal delivered once immediately after an actor is spawned.
    Bootstrap,

    /// Periodic cooperative timer pulse carrying monotonic hardware ticks and clock frequency.
    Tick {
        /// Monotonic ticks read from the platform [`klastos_hal::ClockSource`].
        now_ticks: u64,
        /// Nominal frequency of the platform clock in Hz.
        clock_hz: u64,
    },

    /// Single raw byte received from a hardware serial console device.
    SerialRx(u8),

    /// UTF-8 text payload addressed to a console sink actor.
    ConsoleWrite(String),

    /// Diagnostic round-trip liveness probe.
    Ping {
        /// Actor expecting the [`Message::Pong`] response.
        reply_to: ActorId,
        /// Caller-chosen sequence number.
        seq: u64,
        /// Monotonic tick count when [`Message::Ping`] was emitted.
        sent_ticks: u64,
    },

    /// Diagnostic round-trip liveness reply.
    Pong {
        /// Actor that answered the ping.
        from: ActorId,
        /// Echoed sequence number.
        seq: u64,
        /// Original monotonic tick count from the request.
        sent_ticks: u64,
    },

    /// Requests a typed telemetry report from `TelemetryActor`.
    QueryTelemetry {
        /// Actor inbox that should receive [`Message::TelemetryResponse`].
        reply_to: ActorId,
        /// Specific telemetry view requested by the caller.
        kind: TelemetryQuery,
    },

    /// Typed telemetry report delivered to a requesting actor.
    TelemetryResponse {
        /// Echoed query selector.
        kind: TelemetryQuery,
        /// Owned snapshot of system telemetry.
        report: TelemetryReport,
    },

    /// Authoritative kernel scheduler and heap snapshot delivered by the scheduler.
    KernelStatsSnapshot {
        /// Raw monotonic clock ticks since boot.
        uptime_ticks: u64,
        /// Clock frequency in Hz.
        clock_hz: u64,
        /// Cooperative actor turns executed so far.
        scheduler_ticks: u64,
        /// Total messages routed across actor inboxes.
        total_messages_routed: u64,
        /// Live kernel heap allocator statistics.
        heap: HeapStats,
        /// Per-actor scheduling and message metrics.
        actors: Vec<ActorSummary>,
    },

    /// Requests allocation of a new managed window in `CompositorActor`.
    CreateWindow {
        /// Client actor that owns the new window.
        owner: ActorId,
        /// Human-readable window title displayed in the window header and top bar.
        title: String,
        /// `true` if this window accepts keyboard focus (`Message::SerialRx`),
        /// `false` for passive monitor widgets (e.g., `DemoMonitorActor`).
        accepts_input: bool,
    },

    /// Updates the title string of an existing managed window in `CompositorActor`.
    SetWindowTitle {
        /// Target [`WindowId`].
        window_id: WindowId,
        /// Updated human-readable window title.
        title: String,
    },

    /// Confirms window creation and delivers initial client content viewport dimensions.
    WindowCreated {
        /// Newly assigned [`WindowId`].
        window_id: WindowId,
        /// Usable client viewport width in pixels.
        content_width: u32,
        /// Usable client viewport height in pixels.
        content_height: u32,
        /// Whether this window currently holds input/visual focus.
        focused: bool,
    },

    /// Notifies a window owner that layout or focus changes altered its client viewport.
    WindowResized {
        /// Affected [`WindowId`].
        window_id: WindowId,
        /// Updated usable client viewport width in pixels.
        content_width: u32,
        /// Updated usable client viewport height in pixels.
        content_height: u32,
        /// Whether this window currently holds focus.
        focused: bool,
    },

    /// Notifies a window owner that its window was closed by the window manager.
    WindowClosed {
        /// Closed [`WindowId`].
        window_id: WindowId,
    },

    /// Submits a retained [`DrawList`] to `CompositorActor` for `window_id`.
    SubmitDrawList {
        /// Target [`WindowId`].
        window_id: WindowId,
        /// Complete high-level drawing commands for this window's client area.
        draw_list: DrawList,
    },

    /// Sends a window-management control command (`layout`, `focus`, `close`, `list`) to `CompositorActor`.
    WmCommand {
        /// Actor that should receive [`Message::WmResponse`] (`None` for fire-and-forget shortcuts).
        reply_to: Option<ActorId>,
        /// Requested window manager action.
        action: WmAction,
    },

    /// Human-readable outcome of a [`Message::WmCommand`] returned by `CompositorActor`.
    WmResponse {
        /// Status or diagnostic text.
        message: String,
    },

    /// Queries `NetActor` for IPv4 lease, gateway, DNS, RNG backend, epoch clock, and packet counters.
    NetQueryStatus {
        /// Actor receiving [`Message::NetStatusResponse`].
        reply_to: ActorId,
    },

    /// Typed network status snapshot returned by `NetActor`.
    NetStatusResponse(NetStatusReport),

    /// Sets or queries the system Unix epoch timestamp in `NetActor` (used for TLS 1.3 X.509 validation).
    NetSetEpoch {
        /// Actor receiving [`Message::NetCommandResponse`].
        reply_to: ActorId,
        /// New Unix epoch in seconds, or `None` to query the current epoch without modifying it.
        epoch_secs: Option<u64>,
    },

    /// Requests an SNTPv4 wall-clock synchronization over UDP port 123 via `NetActor`.
    NetSyncNtp {
        /// Actor receiving [`Message::NetCommandResponse`].
        reply_to: ActorId,
    },

    /// Requests an ICMPv4 Echo (`ping`) probe to `target` (IPv4 literal or DNS hostname) via `NetActor`.
    NetIcmpPing {
        /// Actor receiving [`Message::NetCommandResponse`].
        reply_to: ActorId,
        /// Destination IPv4 address or hostname.
        target: String,
        /// Sequence number for the ICMP echo probe.
        seq: u16,
    },

    /// Human-readable diagnostic reply for `ping`, `settime`, or `net ntp` operations.
    NetCommandResponse {
        /// Formatted result line(s).
        message: String,
    },

    /// Asynchronous HTTP/1.1 or HTTPS (TLS 1.3) fetch request dispatched to `NetActor`.
    HttpFetchRequest {
        /// Actor receiving [`Message::HttpFetchResponse`].
        reply_to: ActorId,
        /// Caller-assigned correlation ID.
        request_id: u64,
        /// HTTP request descriptor.
        request: HttpRequest,
    },

    /// Asynchronous HTTP/1.1 or HTTPS (TLS 1.3) fetch result delivered by `NetActor`.
    HttpFetchResponse {
        /// Echoed correlation ID from [`Message::HttpFetchRequest`].
        request_id: u64,
        /// Owned HTTP response or human-readable transport/TLS error description.
        result: Result<HttpResponse, String>,
    },

    /// Dispatches a typed FAT32 filesystem operation ([`StorageCmd`]) to `StorageActor`.
    StorageRequest {
        /// Actor receiving [`Message::StorageResponse`].
        reply_to: ActorId,
        /// Requested storage operation.
        cmd: StorageCmd,
    },

    /// Delivers the typed [`StorageEvent`] result of a [`Message::StorageRequest`].
    StorageResponse(StorageEvent),

    /// Self-scheduled continuation pulse allowing `StorageActor` to yield between chunked SD reads.
    StoragePumpBlob,

    /// Queries `WifiBootstrapActor` (or hardware firmware loader) for [`FirmwareStatusReport`].
    FirmwareQueryStatus {
        /// Actor receiving [`Message::FirmwareStatusResponse`].
        reply_to: ActorId,
    },

    /// Re-triggers asynchronous chunked firmware/NVRAM loading from `/firmware/` on FAT32.
    FirmwareReload {
        /// Optional actor receiving [`Message::FirmwareStatusResponse`] once reloading completes.
        reply_to: Option<ActorId>,
    },

    /// Typed firmware lifecycle & checksum snapshot returned by `WifiBootstrapActor`.
    FirmwareStatusResponse(FirmwareStatusReport),

    /// Queries `CompositorActor` for structured window and layout metadata (used by `top`).
    WmQueryState {
        /// Actor receiving [`Message::WmStateResponse`].
        reply_to: ActorId,
    },

    /// Structured snapshot of `CompositorActor` windows and active layout mode.
    WmStateResponse {
        /// Active layout mode (`tiling` or `monocle`).
        layout: WmLayoutMode,
        /// Open client windows.
        windows: Vec<WmWindowInfo>,
    },

    /// Dispatches a safe GPIO operation ([`GpioCmd`]) to `GpioActor`.
    GpioRequest {
        /// Actor receiving [`Message::GpioResponse`].
        reply_to: ActorId,
        /// Requested GPIO operation.
        cmd: GpioCmd,
    },

    /// Delivers the [`GpioEvent`] outcome of a [`Message::GpioRequest`].
    GpioResponse(GpioEvent),

    /// Self-scheduled continuation pulse allowing `ScriptActor` to yield after each 256-step budget.
    ScriptStep,

    /// Submits a line or multi-line block of KlastScript code to an interactive REPL `ScriptActor`.
    ScriptEvalLine {
        /// KlastScript source fragment to compile and execute inside the persistent REPL environment.
        code: String,
    },

    /// Delivers a line of user terminal input to a `ScriptActor` suspended inside `input(prompt)`.
    ScriptInputLine {
        /// Trimmed UTF-8 line entered by the user.
        line: String,
    },

    /// Urgent `Ctrl+C` interrupt sent to a running `ScriptActor` (aborts current execution cleanly).
    ScriptInterrupt {
        /// Human-readable interrupt cause.
        reason: String,
    },

    /// Urgent administrative termination signal (`kill <actor_id>`) instructing a user actor to
    /// release any owned windows/resources and call [`Context::exit_self`].
    TerminateActor {
        /// Optional requester actor notified on termination.
        reply_to: Option<ActorId>,
        /// Human-readable termination reason.
        reason: String,
    },

    /// Notifies `ShellActor` of a newly bootstrapped `ScriptActor`'s assigned [`ActorId`].
    ScriptStarted {
        /// Newly spawned `ScriptActor` ID.
        from: ActorId,
        /// Script path or `"<repl>"` label.
        label: String,
        /// `true` if this actor is an interactive REPL session.
        repl_mode: bool,
        /// `true` if launched detached in the background (`run --bg <file.ks>`).
        background: bool,
    },

    /// Console text chunk emitted by a `ScriptActor` (`print(...)` or `input(prompt)`).
    ScriptOutput {
        /// Emitting `ScriptActor` ID.
        from: ActorId,
        /// Formatted UTF-8 output text.
        text: String,
        /// `true` when `ScriptActor` is now waiting for a [`Message::ScriptInputLine`] reply.
        awaiting_input: bool,
    },

    /// Opens an interactive box-drawn TUI dialog inside `ShellActor` on behalf of `ScriptActor`.
    ScriptDialogOpen {
        /// Requesting `ScriptActor` ID expecting [`Message::ScriptDialogReply`].
        from: ActorId,
        /// Dialog specification (`Msg`, `Ask`, or `Choice`).
        dialog: ScriptDialogRequest,
    },

    /// Delivers the user's TUI dialog confirmation, text answer, or chosen menu index to `ScriptActor`.
    ScriptDialogReply {
        /// User dialog result.
        response: ScriptDialogResponse,
    },

    /// Notifies `ShellActor` that an interactive REPL `ScriptActor` finished evaluating a snippet
    /// and is ready for the next `ks> ` line.
    ScriptReplReady {
        /// REPL `ScriptActor` ID.
        from: ActorId,
    },

    /// Notifies `ShellActor` that a `ScriptActor` has terminated (completed, interrupted, or errored).
    ScriptExited {
        /// Terminating `ScriptActor` ID.
        from: ActorId,
        /// Optional diagnostic or completion message.
        summary: Option<String>,
    },

    /// Urgent system-wide lifecycle broadcast (e.g., [`SystemCmd::PrepareShutdown`]).
    SystemControl(SystemCmd),

    /// Self-scheduled barrier pulse sent by `CompositorActor` after broadcasting
    /// [`SystemCmd::PrepareShutdown`] so peers finish enqueueing any final writes before
    /// [`StorageCmd::FlushAndSync`] runs.
    ShutdownSyncBarrier,

    /// Dispatches a typed language-model command ([`AiCmd`]) to `AiActor`.
    AiRequest {
        /// Actor receiving [`Message::AiResponse`] events.
        reply_to: ActorId,
        /// Requested AI operation.
        cmd: AiCmd,
    },

    /// Delivers an incremental token chunk, model inspection report, or error from `AiActor`.
    AiResponse(AiEvent),

    /// Self-scheduled continuation pulse allowing `AiActor` to yield between cooperative token
    /// slices so `CompositorActor` (`KlastWM`) and keyboard input never stall.
    AiStep,
}

#[inline]
const fn granule_bytes(raw: usize) -> usize {
    const GRANULE: usize = core::mem::size_of::<[usize; 2]>();
    if raw == 0 {
        0
    } else {
        (raw + GRANULE - 1) & !(GRANULE - 1)
    }
}

#[inline]
pub(crate) fn string_heap_bytes(s: &String) -> usize {
    granule_bytes(s.capacity())
}

#[inline]
fn vec_buf_bytes<T>(v: &Vec<T>) -> usize {
    granule_bytes(v.capacity() * core::mem::size_of::<T>())
}

impl Message {
    /// Exact kernel-heap bytes owned by this [`Message`] envelope, used by the scheduler
    /// to transfer heap attribution cleanly from sender to receiver across actor IPC.
    pub(crate) fn owned_heap_bytes(&self) -> usize {
        match self {
            Self::Bootstrap
            | Self::Tick { .. }
            | Self::SerialRx(_)
            | Self::Ping { .. }
            | Self::Pong { .. }
            | Self::QueryTelemetry { .. }
            | Self::WindowCreated { .. }
            | Self::WindowResized { .. }
            | Self::WindowClosed { .. }
            | Self::WmCommand { .. }
            | Self::WmQueryState { .. }
            | Self::NetQueryStatus { .. }
            | Self::NetSetEpoch { .. }
            | Self::NetSyncNtp { .. }
            | Self::StoragePumpBlob
            | Self::FirmwareQueryStatus { .. }
            | Self::FirmwareReload { .. }
            | Self::ScriptStep
            | Self::ScriptReplReady { .. }
            | Self::SystemControl(_)
            | Self::ShutdownSyncBarrier
            | Self::AiStep => 0,

            Self::GpioRequest { cmd, .. } => match cmd {
                GpioCmd::OledText { text, .. } => string_heap_bytes(text),
                _ => 0,
            },

            Self::ConsoleWrite(s) => string_heap_bytes(s),

            Self::TelemetryResponse { report, .. } => vec_buf_bytes(&report.actors),

            Self::KernelStatsSnapshot { actors, .. } => vec_buf_bytes(actors),

            Self::CreateWindow { title, .. } | Self::SetWindowTitle { title, .. } => {
                string_heap_bytes(title)
            }

            Self::SubmitDrawList { draw_list, .. } => {
                let mut total = vec_buf_bytes(&draw_list.commands);
                for cmd in &draw_list.commands {
                    if let DrawCommand::DrawText { text, .. } = cmd {
                        total += string_heap_bytes(text);
                    }
                }
                total
            }

            Self::WmResponse { message } | Self::NetCommandResponse { message } => {
                string_heap_bytes(message)
            }

            Self::NetStatusResponse(rep) => vec_buf_bytes(&rep.dns_servers),

            Self::NetIcmpPing { target, .. } => string_heap_bytes(target),

            Self::HttpFetchRequest { request, .. } => {
                let mut total = string_heap_bytes(&request.url) + vec_buf_bytes(&request.headers);
                for (k, v) in &request.headers {
                    total += string_heap_bytes(k) + string_heap_bytes(v);
                }
                total
            }

            Self::HttpFetchResponse { result, .. } => match result {
                Ok(resp) => {
                    let mut total = string_heap_bytes(&resp.url)
                        + string_heap_bytes(&resp.reason)
                        + vec_buf_bytes(&resp.headers)
                        + vec_buf_bytes(&resp.body);
                    for (k, v) in &resp.headers {
                        total += string_heap_bytes(k) + string_heap_bytes(v);
                    }
                    total
                }
                Err(e) => string_heap_bytes(e),
            },

            Self::StorageRequest { cmd, .. } => match cmd {
                StorageCmd::ReadBlob { .. } | StorageCmd::FlushAndSync => 0,
                StorageCmd::ListDir { path }
                | StorageCmd::ReadFile { path }
                | StorageCmd::Delete { path }
                | StorageCmd::MakeDir { path } => string_heap_bytes(path),
                StorageCmd::WriteFile { path, data, .. } => {
                    string_heap_bytes(path) + vec_buf_bytes(data)
                }
                StorageCmd::Copy { src, dst } | StorageCmd::Move { src, dst } => {
                    string_heap_bytes(src) + string_heap_bytes(dst)
                }
            },

            Self::StorageResponse(ev) => match ev {
                StorageEvent::DirListing { path, entries, .. } => {
                    let mut total = string_heap_bytes(path) + vec_buf_bytes(entries);
                    for e in entries {
                        total += string_heap_bytes(&e.name)
                            + string_heap_bytes(&e.short_name)
                            + string_heap_bytes(&e.modified);
                    }
                    total
                }
                StorageEvent::FileData { path, data } => {
                    string_heap_bytes(path) + vec_buf_bytes(data)
                }
                StorageEvent::BlobChunk { data, .. } => vec_buf_bytes(data),
                StorageEvent::BlobError { message, .. }
                | StorageEvent::Ok { message }
                | StorageEvent::Flushed { message }
                | StorageEvent::Error { message } => string_heap_bytes(message),
            },

            Self::FirmwareStatusResponse(rep) => {
                vec_buf_bytes(&rep.loaded_blobs)
                    + rep.error.as_ref().map_or(0, string_heap_bytes)
            }

            Self::WmStateResponse { windows, .. } => {
                let mut total = vec_buf_bytes(windows);
                for w in windows {
                    total += string_heap_bytes(&w.title);
                }
                total
            }

            Self::GpioResponse(ev) => match ev {
                GpioEvent::Ok { message, .. }
                | GpioEvent::ServoOk { message, .. }
                | GpioEvent::ToneOk { message, .. }
                | GpioEvent::DhtSample { message, .. }
                | GpioEvent::UltrasonicSample { message, .. }
                | GpioEvent::OledOk { message, .. }
                | GpioEvent::Error { message, .. } => string_heap_bytes(message),
                GpioEvent::StatusReport { pins, .. } => vec_buf_bytes(pins),
            },

            Self::ScriptEvalLine { code } => string_heap_bytes(code),
            Self::ScriptInputLine { line } => string_heap_bytes(line),
            Self::ScriptInterrupt { reason } | Self::TerminateActor { reason, .. } => {
                string_heap_bytes(reason)
            }
            Self::ScriptStarted { label, .. } => string_heap_bytes(label),
            Self::ScriptOutput { text, .. } => string_heap_bytes(text),
            Self::ScriptDialogOpen { dialog, .. } => match dialog {
                ScriptDialogRequest::Msg { title, message } => {
                    string_heap_bytes(title) + string_heap_bytes(message)
                }
                ScriptDialogRequest::Ask { title, question } => {
                    string_heap_bytes(title) + string_heap_bytes(question)
                }
                ScriptDialogRequest::Choice {
                    title,
                    question,
                    options,
                } => {
                    let mut total = string_heap_bytes(title)
                        + string_heap_bytes(question)
                        + vec_buf_bytes(options);
                    for opt in options {
                        total += string_heap_bytes(opt);
                    }
                    total
                }
            },
            Self::ScriptDialogReply { response } => match response {
                ScriptDialogResponse::Ack | ScriptDialogResponse::Selected(_) => 0,
                ScriptDialogResponse::Text(s) => string_heap_bytes(s),
            },
            Self::ScriptExited { summary, .. } => summary.as_ref().map_or(0, string_heap_bytes),

            Self::AiRequest { cmd, .. } => match cmd {
                AiCmd::BigramGenerate { prompt, .. } => string_heap_bytes(prompt),
                AiCmd::InspectModel { path } => string_heap_bytes(path),
                AiCmd::TransformerGenerate {
                    model_path, prompt, ..
                } => string_heap_bytes(model_path) + string_heap_bytes(prompt),
                AiCmd::Benchmark { model_path, .. } => string_heap_bytes(model_path),
                AiCmd::Cancel => 0,
            },

            Self::AiResponse(ev) => match ev {
                AiEvent::StreamChunk { text } => string_heap_bytes(text),
                AiEvent::StreamFinished { summary } => string_heap_bytes(summary),
                AiEvent::ModelInfo { report } => string_heap_bytes(report),
                AiEvent::Error { message } => string_heap_bytes(message),
            },
        }
    }

    /// Returns `true` for urgent interrupt/termination signals that bypass normal FIFO queueing
    /// so infinite loops in `ScriptActor` or streaming runs in `AiActor` respond immediately.
    pub(crate) const fn is_urgent_control(&self) -> bool {
        matches!(
            self,
            Self::ScriptInterrupt { .. }
                | Self::TerminateActor { .. }
                | Self::SystemControl(_)
                | Self::AiRequest {
                    cmd: AiCmd::Cancel,
                    ..
                }
        )
    }
}

/// Directory entry mapping a symbolic service name to its [`ActorId`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirectoryEntry {
    /// Registered actor identifier.
    pub id: ActorId,
    /// Symbolic actor name.
    pub name: &'static str,
    /// Remaining capacity in the target actor's inbox at the start of the turn.
    pub available_slots: usize,
}

/// Scoped execution environment provided to [`Actor::handle`] during a cooperative turn.
///
/// Stages outgoing messages, newly spawned actors, and console output without holding borrows across actor slots.
pub struct Context<'a> {
    self_id: ActorId,
    self_name: &'static str,
    now_ticks: u64,
    clock_hz: u64,
    directory: &'a [DirectoryEntry],
    pub(crate) staged_sends: &'a mut Vec<(ActorId, Message)>,
    pub(crate) staged_console: &'a mut Vec<String>,
    pub(crate) staged_spawns: &'a mut Vec<(Box<dyn Actor>, bool)>,
    pub(crate) request_stats: bool,
    pub(crate) exit_self: bool,
    pub(crate) request_halt: bool,
}

impl<'a> Context<'a> {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        self_id: ActorId,
        self_name: &'static str,
        now_ticks: u64,
        clock_hz: u64,
        directory: &'a [DirectoryEntry],
        staged_sends: &'a mut Vec<(ActorId, Message)>,
        staged_console: &'a mut Vec<String>,
        staged_spawns: &'a mut Vec<(Box<dyn Actor>, bool)>,
    ) -> Self {
        Self {
            self_id,
            self_name,
            now_ticks,
            clock_hz,
            directory,
            staged_sends,
            staged_console,
            staged_spawns,
            request_stats: false,
            exit_self: false,
            request_halt: false,
        }
    }

    /// Returns the [`ActorId`] of the currently executing actor.
    pub const fn self_id(&self) -> ActorId {
        self.self_id
    }

    /// Returns the registered symbolic name of the currently executing actor.
    pub const fn self_name(&self) -> &'static str {
        self.self_name
    }

    /// Monotonic hardware tick timestamp captured at the start of this turn.
    pub const fn now_ticks(&self) -> u64 {
        self.now_ticks
    }

    /// Nominal frequency in Hz of the platform clock source.
    pub const fn clock_hz(&self) -> u64 {
        self.clock_hz
    }

    /// Converts a tick count or delta into microseconds using overflow-safe 128-bit arithmetic.
    pub const fn ticks_to_micros(&self, ticks: u64) -> u64 {
        if self.clock_hz == 0 {
            return 0;
        }
        if self.clock_hz == 1_000_000 {
            return ticks;
        }
        ((ticks as u128 * 1_000_000u128) / self.clock_hz as u128) as u64
    }

    /// Monotonic uptime in microseconds at the start of this turn.
    pub const fn now_micros(&self) -> u64 {
        self.ticks_to_micros(self.now_ticks)
    }

    /// Returns a read-only view of all currently registered actor directory entries.
    pub const fn directory_entries(&self) -> &'a [DirectoryEntry] {
        self.directory
    }

    /// Resolves a live actor's [`ActorId`] by symbolic service name (e.g. `"compositor"`).
    pub fn lookup_actor(&self, name: &str) -> Option<ActorId> {
        self.directory
            .iter()
            .find(|entry| entry.name == name)
            .map(|entry| entry.id)
    }

    /// Resolves an [`ActorId`] back to its symbolic service name if registered.
    pub fn actor_name(&self, id: ActorId) -> Option<&'static str> {
        self.directory
            .iter()
            .find(|entry| entry.id == id)
            .map(|entry| entry.name)
    }

    /// Returns the number of remaining free message slots in `target`'s inbox after
    /// accounting for messages already staged during this turn (used for cooperative backpressure).
    pub fn available_inbox_slots(&self, target: ActorId) -> usize {
        let Some(entry) = self.directory.iter().find(|entry| entry.id == target) else {
            return 0;
        };
        let already_staged = self
            .staged_sends
            .iter()
            .filter(|(dest, _)| *dest == target)
            .count();
        entry.available_slots.saturating_sub(already_staged)
    }

    /// Enqueues a typed [`Message`] for asynchronous delivery to `target`.
    pub fn send(&mut self, target: ActorId, msg: Message) -> Result<(), SendError> {
        let Some(entry) = self.directory.iter().find(|entry| entry.id == target) else {
            return Err(SendError::UnknownActor(target));
        };
        let already_staged = self
            .staged_sends
            .iter()
            .filter(|(dest, _)| *dest == target)
            .count();
        if !msg.is_urgent_control() && already_staged >= entry.available_slots {
            return Err(SendError::InboxFull(target));
        }
        self.staged_sends.push((target, msg));
        Ok(())
    }

    /// Dynamically spawns a new isolated actor at the end of the current cooperative turn.
    ///
    /// When `subscribe_ticks` is `true`, the scheduler subscribes the new actor to periodic
    /// [`Message::Tick`] pulses alongside its initial [`Message::Bootstrap`].
    pub fn spawn_actor(&mut self, actor: Box<dyn Actor>, subscribe_ticks: bool) {
        self.staged_spawns.push((actor, subscribe_ticks));
    }

    /// Requests that the scheduler terminate and unregister this actor after the current turn completes.
    pub fn exit_self(&mut self) {
        self.exit_self = true;
    }

    /// Requests that the scheduler deliver an authoritative [`Message::KernelStatsSnapshot`]
    /// to this actor's inbox at the end of the current turn.
    pub fn request_kernel_stats(&mut self) {
        self.request_stats = true;
    }

    /// Requests that the scheduler enter a permanent halted state after completing the current
    /// turn and draining any final staged UART console output (used after safe SD card sync).
    pub fn request_system_halt(&mut self) {
        self.request_halt = true;
    }

    /// Queues UTF-8 console output to be drained asynchronously by the kernel's UART console sink.
    pub fn emit_console(&mut self, text: impl Into<String>) {
        self.staged_console.push(text.into());
    }
}

/// Fundamental isolation unit of KlastOS.
///
/// Every subsystem—drivers, telemetry, shell, TCP/TLS stack, window compositor, and applications—
/// implements [`Actor`] with private state and communicates solely via [`Message`] passing.
pub trait Actor {
    /// Symbolic name registered in the kernel actor directory.
    fn name(&self) -> &'static str;

    /// Reports this actor's current boot/dependency-sequencing [`ActorLifecycleState`].
    fn lifecycle_state(&self) -> ActorLifecycleState {
        ActorLifecycleState::Ready
    }

    /// Cooperatively processes one [`Message`] to completion without blocking.
    fn handle(&mut self, msg: Message, ctx: &mut Context<'_>);
}
