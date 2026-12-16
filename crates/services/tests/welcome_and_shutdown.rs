// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! End-to-end host integration tests for:
//! 1. First-Boot `/.welcomed` detection, `640x480` & `800x600` Welcome modal rendering,
//!    dismissal via `Enter` / `Space` / `Esc`, and cold-reboot FAT32 persistence.
//! 2. `welcome` / `guide` CLI commands and `KlastWM` `Alt+Enter`, `Alt+Tab`, `Alt+M`, `Alt+Q` chords.
//! 3. Orderly Safe Shutdown (`shutdown`, `poweroff`, `Alt+Shift+Q`) stopping active `ScriptActor`,
//!    `ArcadeActor`, and `KlastEditActor` instances, flushing `StorageActor` (`FlushAndSync`),
//!    rendering the final Mochi screen, and halting the cooperative `Scheduler`.

use std::cell::Cell;
use std::sync::{Arc, Mutex};

use klast_ai::build_demo_klastai_bytes;
use klastos_hal::{
    BlockDevice, ClockSource, DEFAULT_BLOCK_SIZE, FramebufferDevice, FramebufferInfo, HalError,
    PixelFormat, UartDevice, WouldBlock,
};
use klastos_kernel::{ActorId, Message, Scheduler, StorageCmd};
use klastos_klastscript::parse_program;
use klastos_services::{
    AiActor, ArcadeActor, ArcadeGameKind, COMPOSITOR_ACTOR_NAME, CompositorActor,
    EDITOR_ACTOR_NAME, FIRST_BOOT_MARKER_PATH, KlastEditActor, SAFE_POWEROFF_MESSAGE,
    SCRIPT_ACTOR_NAME, SECONDARY_SHELL_ACTOR_NAME, STORAGE_ACTOR_NAME, ScriptActor, ShellActor,
    StorageActor, TelemetryActor, format_welcome_guide_card,
};

struct MockClock {
    ticks_us: Cell<u64>,
}

impl MockClock {
    const fn new() -> Self {
        Self {
            ticks_us: Cell::new(1_000),
        }
    }

    fn advance_us(&self, delta: u64) {
        self.ticks_us.set(self.ticks_us.get() + delta);
    }
}

impl ClockSource for MockClock {
    fn frequency_hz(&self) -> u64 {
        1_000_000
    }

    fn now_ticks(&self) -> u64 {
        self.ticks_us.get()
    }
}

struct MockUart {
    rx: Vec<u8>,
    rx_pos: usize,
    pub tx_log: String,
}

impl MockUart {
    fn new() -> Self {
        Self {
            rx: Vec::new(),
            rx_pos: 0,
            tx_log: String::new(),
        }
    }

    fn feed_bytes(&mut self, bytes: &[u8]) {
        self.rx.extend_from_slice(bytes);
    }

    fn feed_str(&mut self, s: &str) {
        self.feed_bytes(s.as_bytes());
    }
}

impl UartDevice for MockUart {
    fn init(&mut self) -> Result<(), HalError> {
        Ok(())
    }

    fn try_write_byte(&mut self, byte: u8) -> Result<(), WouldBlock> {
        if byte != b'\r' {
            self.tx_log.push(byte as char);
        }
        Ok(())
    }

    fn try_read_byte(&mut self) -> Option<u8> {
        if self.rx_pos < self.rx.len() {
            let b = self.rx[self.rx_pos];
            self.rx_pos += 1;
            Some(b)
        } else {
            None
        }
    }

    fn flush(&mut self) {}
}

#[derive(Clone)]
struct SharedFb {
    width: u32,
    height: u32,
    pixels: Arc<Mutex<Vec<u32>>>,
    presents: Arc<Mutex<u64>>,
    raw_bytes: Vec<u8>,
}

impl SharedFb {
    fn new(width: u32, height: u32) -> Self {
        let count = (width * height) as usize;
        Self {
            width,
            height,
            pixels: Arc::new(Mutex::new(vec![0u32; count])),
            presents: Arc::new(Mutex::new(0)),
            raw_bytes: vec![0u8; count * 4],
        }
    }

    fn present_count(&self) -> u64 {
        *self.presents.lock().unwrap()
    }
}

struct MockFramebuffer {
    shared: SharedFb,
    local_u32: Vec<u32>,
}

impl MockFramebuffer {
    fn new(width: u32, height: u32) -> (Self, SharedFb) {
        let shared = SharedFb::new(width, height);
        let local_u32 = vec![0u32; (width * height) as usize];
        (Self { shared: shared.clone(), local_u32 }, shared)
    }
}

impl FramebufferDevice for MockFramebuffer {
    fn init(&mut self) -> Result<FramebufferInfo, HalError> {
        Ok(self.info())
    }

    fn info(&self) -> FramebufferInfo {
        FramebufferInfo {
            width: self.shared.width,
            height: self.shared.height,
            virtual_height: self.shared.height,
            stride_bytes: self.shared.width * 4,
            format: PixelFormat::Xrgb8888,
            double_buffered: true,
        }
    }

    fn buffer_mut(&mut self) -> &mut [u8] {
        &mut self.shared.raw_bytes
    }

    fn pixels_u32_mut(&mut self) -> Option<&mut [u32]> {
        Some(&mut self.local_u32)
    }

    fn present(&mut self) -> Result<(), HalError> {
        self.shared.pixels.lock().unwrap().copy_from_slice(&self.local_u32);
        *self.shared.presents.lock().unwrap() += 1;
        Ok(())
    }
}

struct RamDiskInner {
    sectors: Vec<[u8; DEFAULT_BLOCK_SIZE]>,
    sync_calls: usize,
}

#[derive(Clone)]
struct SharedRamDisk {
    inner: Arc<Mutex<RamDiskInner>>,
}

impl SharedRamDisk {
    /// Formats a valid 36 MiB FAT32 superfloppy image (>= 65,525 clusters per Microsoft FAT32 spec).
    fn new_formatted_fat32() -> Self {
        const TOTAL_SECTORS: u32 = 73_728; // 36 MiB
        const RESERVED_SECTORS: u16 = 32;
        const NUM_FATS: u8 = 2;
        const FAT_SECTORS: u32 = 576; // 576 * 128 = 73,728 FAT32 entries

        let mut sectors = vec![[0u8; DEFAULT_BLOCK_SIZE]; TOTAL_SECTORS as usize];

        // Boot Sector (BPB) at LBA 0
        let bpb = &mut sectors[0];
        bpb[0..3].copy_from_slice(&[0xEB, 0x58, 0x90]);
        bpb[3..11].copy_from_slice(b"KLASTOS ");
        bpb[11..13].copy_from_slice(&(DEFAULT_BLOCK_SIZE as u16).to_le_bytes());
        bpb[13] = 1; // 1 sector per cluster
        bpb[14..16].copy_from_slice(&RESERVED_SECTORS.to_le_bytes());
        bpb[16] = NUM_FATS;
        bpb[21] = 0xF8; // Fixed media
        bpb[32..36].copy_from_slice(&TOTAL_SECTORS.to_le_bytes());
        bpb[36..40].copy_from_slice(&FAT_SECTORS.to_le_bytes());
        bpb[44..48].copy_from_slice(&2u32.to_le_bytes()); // Root cluster = 2
        bpb[48..50].copy_from_slice(&1u16.to_le_bytes()); // FSInfo = 1
        bpb[50..52].copy_from_slice(&6u16.to_le_bytes()); // Backup boot = 6
        bpb[66] = 0x29;
        bpb[67..71].copy_from_slice(&0x2026_0100u32.to_le_bytes());
        bpb[71..82].copy_from_slice(b"KLASTOS SD ");
        bpb[82..90].copy_from_slice(b"FAT32   ");
        bpb[510] = 0x55;
        bpb[511] = 0xAA;

        // FSInfo at LBA 1
        let fsi = &mut sectors[1];
        fsi[0..4].copy_from_slice(&0x4161_5252u32.to_le_bytes());
        fsi[484..488].copy_from_slice(&0x6141_7272u32.to_le_bytes());
        fsi[488..492].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        fsi[492..496].copy_from_slice(&3u32.to_le_bytes());
        fsi[510] = 0x55;
        fsi[511] = 0xAA;

        // Initialize FAT #1 and FAT #2 entries 0, 1, and 2 (Root directory EOC)
        for fat_idx in 0..(NUM_FATS as u32) {
            let lba = (RESERVED_SECTORS as u32 + fat_idx * FAT_SECTORS) as usize;
            sectors[lba][0..4].copy_from_slice(&0x0FFF_FFF8u32.to_le_bytes());
            sectors[lba][4..8].copy_from_slice(&0x0FFF_FFFFu32.to_le_bytes());
            sectors[lba][8..12].copy_from_slice(&0x0FFF_FFFFu32.to_le_bytes());
        }

        Self {
            inner: Arc::new(Mutex::new(RamDiskInner {
                sectors,
                sync_calls: 0,
            })),
        }
    }

    fn sync_calls(&self) -> usize {
        self.inner.lock().unwrap().sync_calls
    }
}

impl BlockDevice for SharedRamDisk {
    fn init(&mut self) -> Result<(), HalError> {
        Ok(())
    }

    fn block_count(&self) -> u64 {
        self.inner.lock().unwrap().sectors.len() as u64
    }

    fn read_blocks(&mut self, start_lba: u64, buf: &mut [u8]) -> Result<(), HalError> {
        let guard = self.inner.lock().unwrap();
        let n = buf.len() / DEFAULT_BLOCK_SIZE;
        for i in 0..n {
            let lba = start_lba as usize + i;
            buf[i * DEFAULT_BLOCK_SIZE..(i + 1) * DEFAULT_BLOCK_SIZE]
                .copy_from_slice(&guard.sectors[lba]);
        }
        Ok(())
    }

    fn write_blocks(&mut self, start_lba: u64, buf: &[u8]) -> Result<(), HalError> {
        let mut guard = self.inner.lock().unwrap();
        let n = buf.len() / DEFAULT_BLOCK_SIZE;
        for i in 0..n {
            let lba = start_lba as usize + i;
            guard.sectors[lba]
                .copy_from_slice(&buf[i * DEFAULT_BLOCK_SIZE..(i + 1) * DEFAULT_BLOCK_SIZE]);
        }
        Ok(())
    }

    fn sync(&mut self) -> Result<(), HalError> {
        self.inner.lock().unwrap().sync_calls += 1;
        Ok(())
    }
}

fn boot_desktop(
    disk: SharedRamDisk,
    fb_w: u32,
    fb_h: u32,
) -> (Scheduler, MockUart, MockClock, SharedFb, ActorId, ActorId) {
    let mut sched = Scheduler::new();
    let mut uart = MockUart::new();
    let clock = MockClock::new();
    let (mock_fb, shared_fb) = MockFramebuffer::new(fb_w, fb_h);

    let tel_id = sched.spawn(Box::new(TelemetryActor::new()));
    let storage_id = sched.spawn(Box::new(StorageActor::new(disk, true)));
    let ai_id = sched.spawn(Box::new(AiActor::new()));
    let comp_id = sched.spawn(Box::new(CompositorActor::new(mock_fb, true, "TEST")));
    let shell_id = sched.spawn(Box::new(ShellActor::new("Test Board")));

    sched.subscribe_ticks(tel_id);
    sched.subscribe_ticks(storage_id);
    sched.subscribe_ticks(ai_id);
    sched.subscribe_ticks(comp_id);
    sched.subscribe_ticks(shell_id);

    // Pump initial bootstrap and advance past the 48-tick boot splash screen.
    for _ in 0..55 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }

    (sched, uart, clock, shared_fb, comp_id, tel_id)
}

#[test]
fn first_boot_welcome_renders_640x480_and_800x600_and_persists_across_cold_reboot() {
    // 1. Verify crisp 70-column box alignment of the shared Welcome & Quick-Start card.
    let card = format_welcome_guide_card();
    assert!(card.contains("Welcome to KlastOS v0.1.0 \"Mochi\"!"));
    assert!(card.contains("Alt + Enter"));
    assert!(card.contains("Alt + Tab"));
    assert!(card.contains("Alt + M"));
    assert!(card.contains("Alt + Q"));
    assert!(card.contains("run /examples/en/hello.ks"));
    assert!(card.contains("/examples/ro/salut.ks"));
    assert!(card.contains("shutdown (or Alt+Shift+Q)"));
    for line in card.lines() {
        assert_eq!(
            line.chars().count(),
            70,
            "every Welcome box line must be 70 columns wide: {line}"
        );
    }

    // 2. Verify 640x480 First-Boot detection, modal rendering, and Enter dismissal.
    let disk = SharedRamDisk::new_formatted_fat32();
    {
        let (mut sched, mut uart, clock, fb_640, comp_id, tel_id) =
            boot_desktop(disk.clone(), 640, 480);
        assert!(
            uart.tx_log.contains("First-boot Welcome & Quick-Start Guide opened"),
            "expected first-boot welcome notice on UART, got:\n{}",
            uart.tx_log
        );
        assert!(fb_640.present_count() >= 2);
        // Verify modal electric-cyan border / button pixels (0xFF38BDF8) rendered inside 640x480.
        let has_cyan_modal = fb_640
            .pixels
            .lock()
            .unwrap()
            .iter()
            .any(|&px| (px & 0x00FF_FFFF) == 0x38BDF8);
        assert!(has_cyan_modal, "Welcome modal cyan accents missing on 640x480");

        // While modal is open, a regular letter like 'z' must NOT leak into the shell buffer,
        // and pressing Enter dismisses the modal and writes `/.welcomed`!
        uart.feed_str("z\recho after_dismiss\r");
        for _ in 0..8 {
            clock.advance_us(25_000);
            sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
        }
        assert!(
            uart.tx_log.contains("after_dismiss"),
            "expected focus returned to shell after dismissing welcome modal, got:\n{}",
            uart.tx_log
        );
        assert!(
            !uart.tx_log.contains("unknown command: 'z'"),
            "modal should swallow non-dismiss keystrokes while open"
        );
    }

    // 3. Cold Reboot (Boot #2) on 800x600 over the exact same FAT32 disk image:
    //    `/.welcomed` must be found so the modal does NOT pop up again!
    {
        let (mut sched, mut uart, clock, _fb_800, comp_id, tel_id) =
            boot_desktop(disk, 800, 600);
        assert!(
            !uart.tx_log.contains("First-boot Welcome & Quick-Start Guide opened"),
            "Welcome modal should not auto-open on second boot once {} exists:\n{}",
            FIRST_BOOT_MARKER_PATH,
            uart.tx_log
        );

        // Verify `cat /.welcomed` reads the persisted marker file directly!
        uart.feed_str("cat /.welcomed\r");
        for _ in 0..6 {
            clock.advance_us(25_000);
            sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
        }
        assert!(
            uart.tx_log.contains("KlastOS first-boot guide acknowledged"),
            "expected persisted /.welcomed contents on cold reboot, got:\n{}",
            uart.tx_log
        );
    }
}

#[test]
fn welcome_guide_commands_and_alt_wm_shortcuts_work() {
    let disk = SharedRamDisk::new_formatted_fat32();
    let (mut sched, mut uart, clock, _fb, comp_id, tel_id) = boot_desktop(disk, 800, 600);

    // Dismiss initial first-boot modal with Space (`' '`).
    uart.feed_bytes(b" ");
    for _ in 0..4 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }

    // Re-open with `welcome`, then dismiss via standalone `Esc` (`0x1B` + >=35ms tick).
    uart.tx_log.clear();
    uart.feed_str("welcome\r");
    for _ in 0..4 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }
    assert!(uart.tx_log.contains("Navigating KlastWM"));

    uart.feed_bytes(&[0x1B]);
    clock.advance_us(25_000);
    sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    clock.advance_us(40_000);
    sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));

    // Also test alias `guide`, pump so the modal opens, and then dismiss with Enter.
    uart.tx_log.clear();
    uart.feed_str("guide\r");
    for _ in 0..4 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }
    assert!(uart.tx_log.contains("Essential Terminal Commands"));
    assert!(sched.lookup_by_name(COMPOSITOR_ACTOR_NAME).is_some());

    uart.feed_bytes(b"\r");
    for _ in 0..4 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }

    // Test `Alt + Enter` (`0x1B, b'\r'`) -> spawns secondary terminal `shell-term`!
    assert!(sched.lookup_by_name(SECONDARY_SHELL_ACTOR_NAME).is_none());
    uart.feed_bytes(b"\x1b\r");
    for _ in 0..6 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }
    assert!(
        sched.lookup_by_name(SECONDARY_SHELL_ACTOR_NAME).is_some(),
        "Alt+Enter should spawn a secondary terminal window"
    );

    // Test `Alt + M` (`0x1B, b'm'`) and `Alt + Tab` (`0x1B, b'\t'`), then focus back and `Alt + Q` (`0x1B, b'q'`).
    uart.feed_bytes(b"\x1bm\x1b\t\x1b\t\x1bq");
    for _ in 0..10 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }
    assert!(
        sched.lookup_by_name(SECONDARY_SHELL_ACTOR_NAME).is_none(),
        "Alt+Q should close the focused secondary terminal window cleanly"
    );
}

#[test]
fn safe_shutdown_stops_active_actors_syncs_sd_and_halts_cpu_loop() {
    let disk = SharedRamDisk::new_formatted_fat32();
    let (mut sched, mut uart, clock, fb, comp_id, tel_id) =
        boot_desktop(disk.clone(), 800, 600);

    // Dismiss first-boot modal.
    uart.feed_bytes(b"\r");
    for _ in 0..4 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }

    // Spawn live `KlastEditActor`, `ArcadeActor`, and an infinite-loop `ScriptActor`!
    let _edit_id = sched.spawn(Box::new(KlastEditActor::new(String::from("/notes.ks"))));
    let _arcade_id = sched.spawn(Box::new(ArcadeActor::new(ArcadeGameKind::Snake, 12345)));
    let ast = parse_program("while true do let x = 1 + 1 end").expect("valid loop script");
    let script_id = sched.spawn(Box::new(ScriptActor::new_file(
        String::from("/loop.ks"),
        ast,
        None,
        true,
    )));
    sched.subscribe_ticks(script_id);

    for _ in 0..8 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }
    assert!(sched.lookup_by_name(EDITOR_ACTOR_NAME).is_some());
    assert!(sched.lookup_by_name("snake").is_some());
    assert!(sched.lookup_by_name(SCRIPT_ACTOR_NAME).is_some());
    assert_eq!(disk.sync_calls(), 0);
    assert!(!sched.is_halted());

    // Trigger safe shutdown via `Alt + Shift + Q` (`ESC Q`) while all three apps are running!
    uart.tx_log.clear();
    uart.feed_bytes(b"\x1bQ");
    for _ in 0..10 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }

    assert!(
        sched.is_halted(),
        "Scheduler must enter halted state after safe shutdown"
    );
    assert_eq!(
        sched.lookup_by_name(SCRIPT_ACTOR_NAME),
        None,
        "ScriptActor must stop cleanly on PrepareShutdown"
    );
    assert_eq!(
        sched.lookup_by_name("snake"),
        None,
        "ArcadeActor must stop cleanly on PrepareShutdown"
    );
    assert_eq!(
        sched.lookup_by_name(EDITOR_ACTOR_NAME),
        None,
        "KlastEditActor must stop cleanly on PrepareShutdown"
    );
    assert!(
        disk.sync_calls() >= 1,
        "StorageCmd::FlushAndSync must flush the underlying BlockDevice"
    );
    assert!(
        uart.tx_log.contains(SAFE_POWEROFF_MESSAGE),
        "UART output must include safe unplug message, got:\n{}",
        uart.tx_log
    );
    // Verify final Mochi safe-poweroff emerald badge color (`0x4ADE80`) painted on screen!
    let has_safe_mint = fb
        .pixels
        .lock()
        .unwrap()
        .iter()
        .any(|&px| (px & 0x00FF_FFFF) == 0x4ADE80);
    assert!(
        has_safe_mint,
        "Final Mochi safe-poweroff confirmation screen must be presented"
    );

    // Also verify the `shutdown` / `poweroff` CLI command from `ShellActor` directly!
    let disk2 = SharedRamDisk::new_formatted_fat32();
    let (mut sched2, mut uart2, clock2, _fb2, comp_id2, tel_id2) =
        boot_desktop(disk2.clone(), 640, 480);
    // Dismiss welcome modal first, pump, then type `shutdown`!
    uart2.feed_bytes(b"\r");
    for _ in 0..4 {
        clock2.advance_us(25_000);
        sched2.poll_io_and_step(&mut uart2, &clock2, comp_id2, Some(tel_id2));
    }
    uart2.feed_str("shutdown\r");
    for _ in 0..10 {
        clock2.advance_us(25_000);
        sched2.poll_io_and_step(&mut uart2, &clock2, comp_id2, Some(tel_id2));
    }
    assert!(sched2.is_halted());
    assert!(disk2.sync_calls() >= 1);
    assert!(uart2.tx_log.contains(SAFE_POWEROFF_MESSAGE));
}

#[test]
fn klast_core_browser_and_klastwm_core_compositor_end_to_end() {
    use klastos_services::{
        BROWSER_ACTOR_NAME, parse_html_to_dom, render_dom_to_markdown, resolve_href, rewrite_url,
    };

    // 1. Verify `klast-core` URL sanitizer, relative resolution, bloat-filtering HTML parser, and Markdown export.
    assert_eq!(
        rewrite_url("https://en.wikipedia.org/wiki/Microkernel?utm_source=test&fbclid=123#Hist"),
        "https://en.m.wikipedia.org/wiki/Microkernel"
    );
    assert_eq!(
        rewrite_url("https://www.reddit.com/r/osdev?utm_campaign=klast&gclid=999"),
        "https://old.reddit.com/r/osdev"
    );
    assert_eq!(
        resolve_href("/os-manual/index.md", "en/01_philosophy_and_architecture.md"),
        Some(String::from("/os-manual/en/01_philosophy_and_architecture.md"))
    );

    let html_doc = parse_html_to_dom(
        "<html><head><title>Klast Core</title><script>evil()</script></head>\
         <body><div class=\"cookie-banner\">Accept cookies</div>\
         <h1>Hello KlastOS</h1><p>Read <a href=\"https://reddit.com/r/rust?utm_medium=x\">Rust</a>.</p></body></html>",
        "fallback",
    );
    assert_eq!(html_doc.title, "Klast Core");
    assert_eq!(html_doc.links.len(), 1);
    assert_eq!(html_doc.links[0].href, "https://old.reddit.com/r/rust");
    let exported_md = render_dom_to_markdown(&html_doc, "https://example.org/doc");
    assert!(exported_md.contains("# Klast Core"));
    assert!(!exported_md.contains("evil()"));
    assert!(!exported_md.contains("Accept cookies"));

    // 2. Boot full actor desktop, write a local Markdown page + linked page on FAT32,
    //    launch `klast /index.md`, follow `[1]` via `g1\r`, save bookmark via `s`,
    //    and exercise `klastwm-core` zoom/mfact/tag chords in `CompositorActor`!
    let disk = SharedRamDisk::new_formatted_fat32();
    let (mut sched, mut uart, clock, _fb, comp_id, tel_id) = boot_desktop(disk, 800, 600);

    // Dismiss first-boot welcome modal.
    uart.feed_bytes(b"\r");
    for _ in 0..4 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }

    uart.tx_log.clear();
    uart.feed_str(
        "write /guide.md # Klast Guide\rwrite /index.md # Home\\nSee [Guide](/guide.md) and [Wiki](https://en.wikipedia.org/wiki/Rust?utm_source=x)\rklast /index.md\r",
    );
    for _ in 0..15 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }
    assert!(
        sched.lookup_by_name(BROWSER_ACTOR_NAME).is_some(),
        "klast browser actor should be running"
    );
    assert!(
        uart.tx_log.contains("[KlastBrowser] rendered '/index.md'"),
        "expected klast-core render log, got:\n{}",
        uart.tx_log
    );

    // Exercise `klastwm-core` shortcuts while 2 windows (`shell` + `klast`) are open:
    // Alt+z (ZoomMaster), Alt+l (IncMasterWidth), Alt+h (DecMasterWidth), Alt+2 -> Alt+1 (SwitchTag).
    uart.feed_bytes(b"\x1bz\x1bl\x1bh\x1b2\x1b1");
    for _ in 0..10 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }

    // Export `/index.md` to `/bookmarks/home.md` with `s` (pumping async StorageActor round-trips),
    // then quit `klast` with `q`!
    uart.tx_log.clear();
    uart.feed_bytes(b"s");
    for _ in 0..10 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }
    assert!(
        uart.tx_log.contains("[KlastBrowser] saved Markdown -> '/bookmarks/"),
        "expected Markdown export via klast-core, got:\n{}",
        uart.tx_log
    );

    uart.feed_bytes(b"q");
    for _ in 0..8 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }
    assert_eq!(sched.lookup_by_name(BROWSER_ACTOR_NAME), None);

    // Verify `wm status` reflects `klastwm-core` tag & mfact telemetry!
    uart.tx_log.clear();
    uart.feed_str("wm status\r");
    for _ in 0..6 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }
    assert!(
        uart.tx_log.contains("KlastWM Tag: 1") && uart.tx_log.contains("mfact 56%"),
        "expected klastwm-core status summary, got:\n{}",
        uart.tx_log
    );
}

#[test]
fn klastfetch_long_lines_wrap_with_hanging_indent_outside_logo_column() {
    let disk = SharedRamDisk::new_formatted_fat32();
    let mut sched = Scheduler::new();
    let mut uart = MockUart::new();
    let clock = MockClock::new();
    let (mock_fb, _shared_fb) = MockFramebuffer::new(1024, 768);

    let tel_id = sched.spawn(Box::new(TelemetryActor::new()));
    let storage_id = sched.spawn(Box::new(StorageActor::new(disk, true)));
    let comp_id = sched.spawn(Box::new(CompositorActor::new(mock_fb, true, "AArch64")));
    let shell_id = sched.spawn(Box::new(ShellActor::new(
        "Raspberry Pi Zero 2 W / 3B+ (BCM2837, Cortex-A53 AArch64)",
    )));

    sched.subscribe_ticks(tel_id);
    sched.subscribe_ticks(storage_id);
    sched.subscribe_ticks(comp_id);
    sched.subscribe_ticks(shell_id);

    for _ in 0..55 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }

    // Dismiss Welcome modal, spawn a second terminal (`Alt+Enter`) so Master narrows to 561px (68 cols),
    // pump until `shell-2` registers its window, then focus Master (`Alt+Tab`) and run `klastfetch`.
    uart.feed_bytes(b"\r\x1b\r");
    for _ in 0..8 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }
    uart.feed_bytes(b"\x1b\t");
    for _ in 0..4 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }

    uart.tx_log.clear();
    uart.feed_str("klastfetch\r");
    for _ in 0..10 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }

    // Decode raw UART UTF-8 byte stream (`MockUart` stores `byte as char`) and verify 80-col wrapping.
    let raw_bytes: Vec<u8> = uart.tx_log.chars().map(|c| c as u8).collect();
    let utf8_log = String::from_utf8_lossy(&raw_bytes);
    let fetch_lines: Vec<&str> = utf8_log
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with("klastos>"))
        .collect();
    assert!(
        fetch_lines.len() >= 11,
        "expected wrapped Board continuation line in klastfetch output, got:\n{utf8_log}"
    );
    for line in &fetch_lines {
        assert!(
            line.chars().count() <= 79,
            "UART klastfetch line exceeded 79 columns ({} cols): '{line}'",
            line.chars().count()
        );
    }
    assert!(
        utf8_log.contains("AArch64)") && !utf8_log.contains("Cort\nex-A53"),
        "expected clean word-boundary continuation in klastfetch, got:\n{utf8_log}"
    );
}

#[test]
fn ai_actor_bigram_streaming_ctrl_c_and_klastai_model_info_work() {
    let disk = SharedRamDisk::new_formatted_fat32();
    let (mut sched, mut uart, clock, fb, comp_id, tel_id) = boot_desktop(disk, 800, 600);

    // Dismiss First-Boot Welcome overlay with Enter.
    uart.feed_str("\r");
    for _ in 0..8 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }

    // 1. Run `ai bigram --temp 0 --len 24 Mochi` and verify cooperative multi-slice streaming.
    let fb_before = fb.present_count();
    uart.tx_log.clear();
    uart.feed_str("ai bigram --temp 0 --len 24 Mochi\r");
    for _ in 0..20 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }
    assert!(
        uart.tx_log.contains("[AiActor Cycle-1 Bigram"),
        "missing Bigram header in:\n{}",
        uart.tx_log
    );
    assert!(
        uart.tx_log
            .contains("[AiActor: 24 chars streamed across 6 cooperative slices"),
        "expected 24 chars across 6 slices in:\n{}",
        uart.tx_log
    );
    assert!(
        fb.present_count() > fb_before,
        "CompositorActor must continue presenting frames during AiActor slices"
    );

    // 2. Stage `/models/nano_mochi.klastai` on FAT32 and verify `ai info` + `hexdump`.
    let storage_id = sched
        .lookup_by_name(STORAGE_ACTOR_NAME)
        .expect("storage actor registered");
    let _ = sched.post(
        storage_id,
        Message::StorageRequest {
            reply_to: tel_id,
            cmd: StorageCmd::MakeDir {
                path: String::from("/models"),
            },
        },
    );
    let _ = sched.post(
        storage_id,
        Message::StorageRequest {
            reply_to: tel_id,
            cmd: StorageCmd::WriteFile {
                path: String::from("/models/nano_mochi.klastai"),
                data: build_demo_klastai_bytes(),
                append: false,
            },
        },
    );
    for _ in 0..10 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }

    uart.tx_log.clear();
    uart.feed_str("ai info /models/nano_mochi.klastai\r");
    for _ in 0..16 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }
    assert!(
        uart.tx_log
            .contains("KlastAI Binary Model Inspector (.klastai / magic: b\"KAI1\" v1):"),
        "missing model inspector header in:\n{}",
        uart.tx_log
    );
    assert!(
        uart.tx_log
            .contains("vocab_size=96 | dim=64 | hidden_dim=128"),
        "missing model dimensions in:\n{}",
        uart.tx_log
    );
    assert!(
        uart.tx_log
            .contains("88384 total (88064 INT8 weights + 320 FP32 RMSNorm)"),
        "missing parameter count breakdown in:\n{}",
        uart.tx_log
    );

    uart.tx_log.clear();
    uart.feed_str("hexdump /models/nano_mochi.klastai 32\r");
    for _ in 0..12 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }
    assert!(
        uart.tx_log
            .contains("0000: 4b 41 49 31 01 00 00 00 60 00 00 00 40 00 00 00  KAI1"),
        "expected KAI1 32-byte header row 0 in hexdump:\n{}",
        uart.tx_log
    );
    assert!(
        uart.tx_log
            .contains("0010: 80 00 00 00 02 00 00 00 04 00 00 00 80 00 00 00"),
        "expected KAI1 32-byte header row 1 in hexdump:\n{}",
        uart.tx_log
    );

    // 3. Verify `Ctrl+C` (`0x03`) interrupts an active long `ai bigram` stream cleanly.
    uart.tx_log.clear();
    uart.feed_str("ai bigram --len 800 Mochi\r");
    // Step just 3 pump cycles so it starts streaming, then send Ctrl+C!
    for _ in 0..3 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }
    uart.feed_bytes(&[0x03]);
    for _ in 0..8 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }
    assert!(
        uart.tx_log.contains("[AiActor: interrupted after "),
        "expected Ctrl+C interruption trailer in:\n{}",
        uart.tx_log
    );
}

#[test]
fn cycle3_nano_transformer_story_code_and_klastedit_ctrl_space_work_end_to_end() {
    let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let story_bytes = std::fs::read(repo_root.join("models/mochi_stories.klastai"))
        .expect("models/mochi_stories.klastai must exist");
    let code_bytes = std::fs::read(repo_root.join("models/klastscript_helper.klastai"))
        .expect("models/klastscript_helper.klastai must exist");

    // Verify 4-layer dim=128 architecture (< 512 KiB ReadFile cap).
    assert!(story_bytes.len() < 512 * 1024);
    assert!(code_bytes.len() < 512 * 1024);

    let disk = SharedRamDisk::new_formatted_fat32();
    let (mut sched, mut uart, clock, fb, comp_id, tel_id) = boot_desktop(disk, 800, 600);

    // Dismiss First-Boot Welcome modal.
    uart.feed_str("\r");
    for _ in 0..8 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }

    // Stage both pre-trained Cycle-3 `.klastai` models onto FAT32 `/models/`.
    let storage_id = sched
        .lookup_by_name(STORAGE_ACTOR_NAME)
        .expect("storage actor registered");
    let _ = sched.post(
        storage_id,
        Message::StorageRequest {
            reply_to: tel_id,
            cmd: StorageCmd::MakeDir {
                path: String::from("/models"),
            },
        },
    );
    let _ = sched.post(
        storage_id,
        Message::StorageRequest {
            reply_to: tel_id,
            cmd: StorageCmd::WriteFile {
                path: String::from("/models/mochi_stories.klastai"),
                data: story_bytes,
                append: false,
            },
        },
    );
    let _ = sched.post(
        storage_id,
        Message::StorageRequest {
            reply_to: tel_id,
            cmd: StorageCmd::WriteFile {
                path: String::from("/models/klastscript_helper.klastai"),
                data: code_bytes,
                append: false,
            },
        },
    );
    for _ in 0..16 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }

    // 1. Test `ai story --temp 0 --len 16 "Mochi found a glowing"`
    let fb_before = fb.present_count();
    uart.tx_log.clear();
    uart.feed_str("ai story --temp 0 --len 16 \"Mochi found a glowing\"\r");
    for _ in 0..45 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }
    assert!(
        uart.tx_log.contains("Mochi found a glowing lantern"),
        "expected fluent story continuation from mochi_stories.klastai, got:\n{}",
        uart.tx_log
    );
    assert!(
        uart.tx_log.contains("L=4 H=4 D=128 V=192"),
        "expected 4-layer D=128 model banner in:\n{}",
        uart.tx_log
    );
    assert!(
        fb.present_count() > fb_before,
        "KlastWM CompositorActor must stay smooth at 40 FPS during Nano-Transformer slices"
    );

    // 2. Test `ai code --temp 0 --len 28 "func blink"`
    uart.tx_log.clear();
    uart.feed_str("ai code --temp 0 --len 28 \"func blink\"\r");
    for _ in 0..60 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }
    assert!(
        uart.tx_log.contains("gpio_mode("),
        "expected idiomatic KlastScript completion in:\n{}",
        uart.tx_log
    );

    // 3. Test `KlastEdit` `Ctrl+Space` (`0x00`) inline code suggestion -> `:wq` -> `cat /ai_blink.ks`!
    uart.tx_log.clear();
    uart.feed_str("edit /ai_blink.ks\r");
    for _ in 0..12 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }

    // Enter Insert mode (`i`), type `func blink`, press `Ctrl+Space` (`0x00`)!
    uart.feed_str("ifunc blink");
    uart.feed_bytes(&[0x00]);
    for _ in 0..80 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }

    // Return to Normal mode (`Esc` + >40ms timeout) and save & quit (`:wq\r`).
    uart.feed_bytes(&[0x1B]);
    for _ in 0..4 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }
    uart.feed_str(":wq\r");
    for _ in 0..16 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }

    uart.tx_log.clear();
    uart.feed_str("cat /ai_blink.ks\r");
    for _ in 0..12 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }
    assert!(
        uart.tx_log.contains("func blink") && uart.tx_log.contains("gpio_mode("),
        "expected Ctrl+Space AI code suggestion saved in /ai_blink.ks, got:\n{}",
        uart.tx_log
    );

    // 4. Test `ai bench --steps 6` cooperative benchmark report!
    uart.tx_log.clear();
    uart.feed_str("ai bench --steps 6\r");
    for _ in 0..30 {
        clock.advance_us(25_000);
        sched.poll_io_and_step(&mut uart, &clock, comp_id, Some(tel_id));
    }
    assert!(
        uart.tx_log.contains("KlastAI Bare-Metal Nano-Transformer Benchmark")
            && uart.tx_log.contains("Scalar Rust (i8->i32 loop)")
            && uart.tx_log.contains("385024 INT8 MACs/tok"),
        "expected formatted ai bench table in:\n{}",
        uart.tx_log
    );
}
