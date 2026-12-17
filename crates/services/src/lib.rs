// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! # `klastos-services`
//!
//! Pure `#![no_std]`, unsafe-free system service actors for KlastOS:
//! - [`TelemetryActor`]: tracks monotonic uptime ticks, kernel heap metrics, active actors,
//!   and per-actor message counters.
//! - [`CompositorActor`]: `KlastWM`-style Master-Stack tiling & Monocle window manager
//!   compositing client [`klastos_kernel::DrawList`]s into a double-buffered framebuffer.
//! - [`NetActor`]: `smoltcp` TCP/IP (DHCPv4, DNS, ICMP, SNTPv4, TCP) + `embedded-tls`
//!   TLS 1.3 client + asynchronous [`HttpClient`] message service.
//! - [`StorageActor`]: `embedded-sdmmc` FAT32 persistent storage actor backed by
//!   [`klastos_hal::BlockDevice`] with 100% isolated filesystem state and cooperative
//!   chunked binary firmware streaming (`StorageCmd::ReadBlob`).
//! - [`WifiBootstrapActor`]: boot-time CYW43430/CYW43436 firmware & NVRAM dependency
//!   sequencer (`Uninitialized` -> `WaitingForFirmware` -> `Ready`) ahead of Milestone 7.
//! - [`KlastEditActor`]: modal text editor actor (`edit <file>`) with Normal/Insert/Command
//!   modes and a Plan 9 Acme-inspired tag bar (`[ Save | Reload | Exec | Close ]`).
//! - [`klastedit`]: pure `#![no_std]` + `alloc` editing core behind `KlastEditActor`
//!   (Acme `Buffer` model with dirty/revision tracking, transactional undo/redo, global
//!   `SnarfBuffer`, editable tag bar with `Tag`/`Body` focus zones).
//! - [`KlastBrowserActor`]: native `klast` web & Markdown browser actor (`klast [url|file]`)
//!   with `DomNode` AST, tracker/cookie stripping, smart URL rewriting, and `/bookmarks/` export.
//! - [`ShellActor`]: dual-mode interactive CLI mirroring I/O across UART and a graphical
//!   terminal window (`edit`, `klast`, `fw`, `ls`, `cat`, `write`, `ps`, `top`, `net`, `fetch`, `wm`).
//! - [`DemoMonitorActor`]: live graphical system monitor actor spawned on demand via `spawn demo`.

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

extern crate alloc;

pub mod ai;
pub mod arcade;
pub mod browser;
pub mod compositor;
pub mod demo;
pub mod editor;
pub mod firmware;
pub mod gpio;
pub mod http;
pub mod klastedit;
pub mod net;
pub mod script;
pub mod shell;
pub mod slip;
pub mod storage;
pub mod telemetry;

pub use ai::{
    AI_ACTOR_NAME, AiActor, AiHardwareCaps, BIGRAM_CHARS_PER_SLICE, CODE_MODEL_PATH,
    DEFAULT_BENCH_STEPS, DEFAULT_MODEL_PATH, STORY_MODEL_PATH, TRANSFORMER_PREFILL_PER_SLICE,
    format_klastai_info_report,
};
pub use arcade::{ArcadeActor, ArcadeGameKind, ArcadeRng, HIGHSCORES_PATH, HighScoreTable};
pub use browser::{
    BROWSER_ACTOR_NAME, DEFAULT_START_TARGET, DomNode, KlastBrowserActor, ParsedDocument,
    parse_html_to_dom, parse_markdown_to_dom, render_dom_to_markdown, resolve_href, rewrite_url,
};
pub use compositor::{
    COMPOSITOR_ACTOR_NAME, CompositorActor, SAFE_POWEROFF_MESSAGE, format_welcome_guide_card,
    present_boot_splash_step,
};
pub use demo::{DEMO_ACTOR_NAME, DemoMonitorActor};
pub use editor::{EDITOR_ACTOR_NAME, KlastEditActor};
pub use klastedit::{
    Buffer, BufferKind, Delta, EditCommand, EditView, EditorManager, FocusZone, GapText,
    SnarfBuffer, TagBar, TextField, UndoStack,
};
pub use firmware::{
    Cyw43FirmwareProfile, FW_BCM43430_BIN, FW_BCM43430_TXT, FW_BCM43436_BIN, FW_BCM43436_TXT,
    FirmwareSequencer, LoadedFirmwareBlob, WIFI_FIRMWARE_ACTOR_NAME, WifiBootstrapActor,
};
pub use gpio::{
    GPIO_ACTOR_NAME, GpioActor, USER_SAFE_GPIO_PINS, USER_SERVO_PWM_PINS, USER_TONE_PWM_PINS,
    freq_to_note_name, validate_servo_pwm_pin, validate_tone_pwm_pin, validate_user_gpio_pin,
};
pub use http::{
    ActorHttpClient, HttpClient, HttpClientError, NET_ACTOR_NAME, ParsedUrl,
    parse_http_response, render_body_as_plain_text,
};
pub use net::{KlastEpochClock, KlastTlsTimeValidator, NetActor, format_unix_utc};
pub use script::{REPL_ACTOR_NAME, SCRIPT_ACTOR_NAME, ScriptActor};
pub use shell::{SECONDARY_SHELL_ACTOR_NAME, SHELL_ACTOR_NAME, ShellActor};
pub use slip::SlipNetDevice;
pub use storage::{
    BLOB_CHUNK_BYTES, FIRST_BOOT_MARKER_PATH, FatWallClock, MAX_BLOB_SIZE_BYTES,
    STORAGE_ACTOR_NAME, StorageActor,
};
pub use telemetry::{TELEMETRY_ACTOR_NAME, TelemetryActor};
