// SPDX-License-Identifier: GPL-3.0-only
// KlastOS landing page — zero-dependency client-side English / Romanian translation engine.
//
// How it works:
//   * Elements carry `data-i18n="key"` (plain text), `data-i18n-html="key"` (trusted markup from
//     the dictionaries below), or `data-i18n-attr="attr:key;attr:key"` (alt, aria-label, placeholder…).
//   * English is the strict default. The language only changes when the visitor clicks EN | RO,
//     opens the page with `?lang=ro` / `?lang=en`, or has previously chosen one (stored in
//     localStorage under `klastos_lang`). The browser language is never used to auto-switch.
//   * Switching is instant: every tagged element is updated in place, with no page reload.
//   * `window.KlastI18n` exposes `t()`, `getLang()`, `setLang()`, and `onChange()` for app.js,
//     which renders dynamic content (screenshot tabs, theme label, shell messages).

(function () {
  "use strict";

  var STORAGE_KEY = "klastos_lang";
  var DEFAULT_LANG = "en";
  var SUPPORTED = ["en", "ro"];

  var DICT = {
    en: {
      // Document
      "meta.title": "KlastOS v0.1.0 \"Mochi\" — Pure Actor Microkernel in #![no_std] Rust",
      "meta.description":
        "KlastOS is an experimental, non-POSIX, pure message-passing actor microkernel written from scratch in #![no_std] Rust for ARMv6 and AArch64 Raspberry Pi hardware under GNU GPLv3.",

      // Header & navigation
      "brand.logoAlt": "Mochi mascot emblem",
      "nav.aria": "Primary navigation",
      "nav.desktop": "Live Desktop",
      "nav.actors": "Actors",
      "nav.architecture": "Architecture",
      "nav.roadmap": "Roadmap",
      "nav.mascot": "Mascot",
      "nav.quickstart": "Quick Start",
      "nav.menuOpen": "Open menu",
      "nav.menuClose": "Close menu",
      "lang.aria": "Choose language",
      "lang.en": "English",
      "lang.ro": "Romanian",
      "theme.prefix": "Theme:",
      "theme.dark": "Dark",
      "theme.acme": "Plan 9",
      "theme.aria": "Switch between the Dark and Plan 9 Acme themes",

      // Hero
      "hero.title": "Pure Actor Microkernel.<br><span class=\"accent\">Zero POSIX Legacy.</span>",
      "hero.lead":
        "<strong>KlastOS</strong> discards <code>fork()</code>, file descriptors, and shared-memory mutexes. Every subsystem—from the <strong>KlastWM</strong> tiling compositor (<code>klastwm-core</code>), <strong>TLS&nbsp;1.3</strong> network stack, and <strong>FAT32</strong> storage to <strong>KlastEdit</strong>, <strong>KlastBrowser</strong> (<code>klast-core</code>), the <strong>KlastScript</strong> language &amp; safe <strong>GPIO/OLED</strong> labs, and four <strong>Arcade</strong> classics—runs as an isolated message-passing actor on bare-metal ARMv6 &amp; AArch64 silicon.",
      "hero.ctaBuild": "Build & Boot in QEMU",
      "hero.ctaCaptures": "Explore Framebuffer Captures",
      "hero.ctaGithub": "GitHub (klast-os) ↗",
      "hero.ctaWallpapers": "Mochi Wallpapers",
      "hero.bannerAlt":
        "KlastOS v0.1.0 Mochi mascot hero illustration surrounded by tiling windows, silicon traces, and actor nodes",
      "hero.captionMascot": "Official Mascot: Mochi (GPL-3.0-only)",
      "hero.captionArch": "ARMv6K + AArch64 Bare-Metal",

      // Metrics
      "metric.kernel.label": "Stripped 64-bit <code>kernel8.img</code> (~848 KiB; ~917 KiB ARMv6 <code>kernel.img</code>)",
      "metric.mutexes.value": "0 Mutexes",
      "metric.mutexes.label": "100% bounded typed IPC inboxes with per-actor heap attribution",
      "metric.unsafe.label":
        "Enforced across <code>hal</code>, <code>gfx</code>, <code>services</code>, <code>klastscript</code>, <code>klastwm-core</code> &amp; <code>klast-core</code>",
      "metric.net.label":
        "Pure <code>no_std</code> <code>smoltcp</code>, <code>embedded-tls</code>, Hardware TRNG &amp; SDHC",
      "metric.display.label": "Double-buffered VideoCore IV <code>KlastWM</code> tiling &amp; monocle desktop",

      // Live desktop captures
      "desktop.kicker": "Real Bare-Metal Framebuffer Captures",
      "desktop.title": "Native Graphical Desktop Under 1 MiB",
      "desktop.lead":
        "Captured directly from the VideoCore IV linear framebuffer running <code>kernel8.img</code> in QEMU (<code>-M raspi3b</code>). Client actors never touch pixel memory—they submit retained <code>DrawList</code> commands to <code>CompositorActor</code>.",
      "desktop.tabsAria": "KlastOS framebuffer screenshots",
      "desktop.tab.tiling": "1. KlastWM 3-Window Tiling",
      "desktop.tab.splash": "2. Mochi 256×256 Boot Splash",
      "desktop.tab.klastfetch": "3. klastfetch System Badge",
      "desktop.tab.top": "4. Live 2 Hz top Dashboard",
      "desktop.zoomHint": "Click any screenshot to inspect full 1024×768 pixel capture ↗",

      // Screenshot tab details (rendered by app.js; `code` and *emphasis* markers are converted)
      "shot.tiling.alt":
        "KlastWM 3-window Master-Stack tiling workspace running ShellActor, KlastEditActor, and KlastBrowserActor",
      "shot.tiling.title": "KlastWM Master-Stack Tiling Desktop",
      "shot.tiling.desc":
        "Three isolated `#![no_std]` actors rendering concurrently via retained `DrawList` IPC messages over the double-buffered 1024×768 VideoCore IV framebuffer.",
      "shot.tiling.b1":
        "Master Pane (#1): `ShellActor` inspecting live actor states (`ps`) and `CYW43` firmware streamer (`fw status`).",
      "shot.tiling.b2":
        "Top Stack (#2): `KlastEditActor` modal text editor with Plan 9 Acme `[ Save | Reload | Exec | Close ]` tag bar.",
      "shot.tiling.b3":
        "Bottom Stack (#3): `KlastBrowserActor` rendering `/bookmarks.md` with tracker stripping and `[1]..[5]` link jumping.",
      "shot.splash.alt": "KlastOS v0.1.0 Mochi native 256x256 Midnight Microkernel VideoCore IV boot splash screen",
      "shot.splash.title": "Native 256×256 Midnight Mochi Boot Splash (`splash.rs`)",
      "shot.splash.desc":
        "Immediately after `FramebufferDevice::init()` in `kmain()`, KlastOS renders the compile-time Lanczos3 *Midnight Microkernel* Mochi sprite (`klastos_logo_256_midnight.rgb`) onto `#0D1117`.",
      "shot.splash.b1":
        "Synthesized at build time by `crates/gfx/build.rs` from `assets/klastos_logo.jpeg` with cool ice-white fur, glossy dark eyes, white sticker rim, and isotropic electric-cyan (`#28C8F4`) glow.",
      "shot.splash.b2":
        "Step-by-step 1px-bordered progress bar fills (`1/5`..`5/5`) as `TelemetryActor`, `StorageActor`, `NetActor`, and `CompositorActor` come online.",
      "shot.splash.b3":
        "Supports both `SplashTheme::DARK` (`LOGO_256_MIDNIGHT_RGB` on `#0D1117`) and `SplashTheme::LIGHT` (`LOGO_256_ALPHA` on `#F5F5F0`).",
      "shot.klastfetch.alt": "klastfetch command rendering the 96x96 Mochi badge inside ShellActor",
      "shot.klastfetch.title": "`klastfetch` System Telemetry & 96×96 Mochi Badge",
      "shot.klastfetch.desc":
        "Running `klastfetch` emits `DrawCommand::DrawLogo96` inside `ShellActor`'s retained `DrawList` alongside live hardware and scheduler stats.",
      "shot.klastfetch.b1":
        "Displays release codename `KlastOS (v0.1.0 \"Mochi\")`, official mascot `Mochi`, CPU architecture, and Raspberry Pi board info.",
      "shot.klastfetch.b2":
        "Reports live `KlastWM` window dimensions, microsecond timer uptime, active actor turns/IPC counts, and heap usage.",
      "shot.klastfetch.b3": "Simultaneously prints ASCII Mochi art over `-serial stdio` UART0 for headless sessions.",
      "shot.top.alt": "KlastOS interactive 2 Hz live top system dashboard",
      "shot.top.title": "Interactive 2 Hz `top` Actor & Heap Monitor",
      "shot.top.desc":
        "Full-screen Monocle TUI refreshing at 2 Hz with zero mutexes—collecting snapshots via typed IPC messages across the microkernel.",
      "shot.top.b1":
        "Per-actor heap attribution tracks every byte allocated or transferred across IPC (`owned_heap_bytes()`) with zero drift.",
      "shot.top.b2":
        "Lists all open `KlastWM` windows, layout mode (`tiling` / `monocle`), visibility, and pixel geometry.",
      "shot.top.b3":
        "Displays `NetActor` link state, IPv4 lease, packet TX/RX counters, and BCM283x Hardware TRNG entropy source.",

      // Actor subsystems
      "actors.kicker": "Everything Is an Actor",
      "actors.title": "Isolated Subsystems, Zero Shared Mutable State",
      "actors.lead":
        "Every driver, filesystem, network socket, and desktop application owns its private state and communicates strictly by passing typed Rust enums through bounded ring-buffer mailboxes.",
      "actor.compositor.desc":
        "<code>KlastWM</code> compositor powered by the shared <code>klastwm-core</code> submodule: <strong>Master-Stack</strong> &amp; <strong>Monocle</strong> layouts, 9 workspace tags (<code>Alt+1..9</code>), <code>Alt+Enter/Tab/z/M/Q</code>, First-Boot Welcome Guide, and Mochi Safe Power-Off.",
      "actor.compositor.tag3": "Double-Buffered",
      "actor.shell.desc":
        "Dual-head interactive terminal mirrored across UART0 and tiled <code>KlastWM</code> windows. Includes <code>welcome</code>, <code>klastfetch</code>, FAT32 utilities (<code>ls</code>, <code>cat</code>, <code>cp</code>, <code>mv</code>, <code>rm</code>, <code>mkdir</code>), <code>run</code>/<code>repl</code>, <code>games</code>, and 2&nbsp;Hz <code>top</code>.",
      "actor.shell.tag2": "Live 2 Hz top",
      "actor.edit.desc":
        "Lightweight modal text editor (<code>edit &lt;file&gt;</code>) combining Normal/Insert/Command modes (<code>h/j/k/l</code>, <code>i</code>, <code>a</code>, <code>o</code>, <code>dd</code>, <code>:wq</code>) with a Plan&nbsp;9 Acme-inspired <code>[ Save | Reload | Exec | Close ]</code> tag bar.",
      "actor.edit.tag1": "Modal Vi Keys",
      "actor.edit.tag2": "Plan 9 Acme Tag Bar",
      "actor.edit.tag3": "FAT32 Persist",
      "actor.browser.desc":
        "Distraction-free HTML, Markdown &amp; Gemtext reader (<code>klast &lt;url|file&gt;</code>) powered by the shared <code>klast-core</code> submodule. Strips <code>&lt;script&gt;</code>, cookie banners, and <code>utm_*</code>/<code>fbclid</code> trackers, rewrites bloated sites, and archives Markdown bookmarks.",
      "actor.browser.tag2": "Privacy Rewriter",
      "actor.script.desc":
        "Executes <strong>KlastScript</strong> (<code>.ks</code>) bytecode in cooperative 256-step slices so infinite loops never freeze KlastOS (<code>Ctrl+C</code> interrupts). Features TUI dialogs, 2&times;4 Braille &amp; pixel plane geometry (<code>geo_*</code>), and SD file I/O.",
      "actor.script.tag2": "2D Geometry",
      "actor.script.tag3": "38 EN/RO Demos",
      "actor.gpio.desc":
        "Physical-computing service enforcing a 19-pin safe 40-pin header allowlist. Drives digital LEDs/buttons, 50&nbsp;Hz <code>SG90</code> servo PWM, piezo audio tones, <code>DHT11/22</code> climate sensors, <code>HC-SR04</code> sonar, and <code>SSD1306</code> 128&times;64 I2C1 OLEDs.",
      "actor.gpio.tag1": "19-Pin Allowlist",
      "actor.arcade.desc":
        "Built-in 40&nbsp;Hz cooperative retro arcade suite running natively inside tiled <code>KlastWM</code> windows: Nokia-style <code>snake</code>, 10&times;20 <code>tetris</code>, 1P/2P <code>pong</code>, and <code>batty</code> brick-breaker with persistent FAT32 <code>/highscores.txt</code>.",
      "actor.arcade.tag3": "FAT32 Scores",
      "actor.net.desc":
        "Pure <code>no_std</code> TCP/IPv4 stack powered by <code>smoltcp</code> (DHCPv4, DNS, ICMPv4, SNTPv4, TCP) and <code>embedded-tls</code> TLS&nbsp;1.3 seeded by BCM283x Hardware TRNG, bridged via SLIP-over-UART1.",
      "actor.net.tag3": "Hardware TRNG",
      "actor.storage.desc":
        "Owns Arasan EMMC/SDHC and <code>embedded-sdmmc</code> FAT32 + VFAT LFN. Streams <code>/firmware/</code> blobs in 2&nbsp;KiB <code>ReadBlob</code> chunks, persists <code>/.welcomed</code> &amp; <code>/highscores.txt</code>, and executes <code>FlushAndSync</code> on orderly <code>shutdown</code>.",
      "actor.storage.tag2": "FlushAndSync",

      // Architecture & shell preview
      "arch.kicker": "Clean-Room Workspace Design",
      "arch.title": "Layered Architecture & Interactive Shell Preview",
      "arch.lead":
        "<code>crates/kernel</code> and <code>crates/services</code> contain zero inline assembly or MMIO register addresses, keeping the entire OS portable across ARMv6, AArch64, and upcoming ARMv7-A / RISC-V targets.",
      "arch.diagramTitle": "▶ [workspace] KlastOS Crate Topology",
      "arch.diagramBadge": "10 Crates + 2 Submodules • Rust 2024",
      "arch.layer.sharedTag": "Git Submodules + VM",
      "arch.layer.shared":
        "Shared <code>#![no_std]</code> engines from <code>vendor/klastwm</code> (Linux/BSD WM) &amp; <code>vendor/klast</code> (cross-platform reader), plus the zero-dependency <code>klastos-klastscript</code> lexer, AST parser &amp; bytecode VM.",
      "arch.layer.gfx":
        "Zero-dependency 2D software rasterizer, 8×16 bitmap &amp; Braille font, 128×64 OLED canvas, <code>splash.rs</code> blitter, and compile-time JPEG → Lanczos3 generator.",
      "arch.layer.kernelTag": "16 MiB Arena + 7 HAL Traits",
      "arch.layer.kernel":
        "Cooperative actor scheduler, bounded typed IPC queues, per-actor heap attribution, and 7 pure HAL traits (<code>Uart</code>, <code>Clock</code>, <code>Rng</code>, <code>Framebuffer</code>, <code>Gpio</code>, <code>Net</code>, <code>BlockDevice</code>).",
      "arch.layer.siliconTag": "Silicon & Boot",
      "arch.layer.silicon":
        "Self-relocating <code>boot.s</code>, VFPv2/NEON init, EL2→EL1 drop, PL011/Mini-UART, 1&nbsp;MHz Timer, TRNG, VideoCore IV FB, GPIO/PWM/I2C1 &amp; Arasan EMMC.",
      "repl.title": "▶ [#1] shell - KlastOS Interactive Preview",
      "repl.intro": "Click a command chip above or type below (e.g. 'welcome', 'klastfetch', 'games'):",
      "repl.placeholder": "Type welcome, klastfetch, ps, games, fw status, ls, net status, help...",
      "repl.inputAria": "Simulated KlastOS shell input",
      "repl.cleared": "Type 'help' or click a command chip above.",
      "repl.unknown": "shell: unknown demo command '{cmd}' (try: help, welcome, klastfetch, ps, games, fw status, ls, net status)",

      // Hardware roadmap
      "hw.kicker": "Silicon Targets & Progress",
      "hw.title": "Hardware Support & Milestone Status",
      "hw.lead":
        "Every completed milestone builds 100% offline from source and runs identically across both 32-bit ARMv6 (<code>qemu-system-arm -M raspi0</code>) and 64-bit AArch64 (<code>qemu-system-aarch64 -M raspi3b</code>).",
      "hw.th.milestone": "Milestone",
      "hw.th.subsystem": "Subsystem / Capability",
      "hw.th.target": "Target Architecture & Silicon",
      "hw.th.status": "Status",
      "hw.m1.label": "Milestone 1",
      "hw.m1.sub": "ARMv6 Bare-Metal Boot, Coalescing Heap, Cooperative Actor Scheduler & UART CLI",
      "hw.m2.label": "Milestone 2",
      "hw.m2.sub": "64-bit AArch64 Port (EL2→EL1, Core Parking) &amp; VideoCore IV Double-Buffered Framebuffer",
      "hw.m3.label": "Milestone 3",
      "hw.m3.sub":
        "<code>klastos-gfx</code> 2D Rasterizer, Native Mochi Boot Splash &amp; <code>KlastWM</code> Tiling/Monocle Compositor",
      "hw.m3.target": "ARMv6K &amp; AArch64 (<code>kernel.img</code> + <code>kernel8.img</code>)",
      "hw.m4.label": "Milestone 4",
      "hw.m4.sub":
        "<code>NetActor</code> (<code>smoltcp</code> DHCP/DNS/ICMP/SNTP/TCP, BCM283x TRNG &amp; <code>embedded-tls</code> TLS 1.3)",
      "hw.m4.target": "ARMv6K & AArch64 + Host SLIP-over-UART1 Bridge",
      "hw.m5.label": "Milestone 5",
      "hw.m5.sub":
        "Arasan EMMC/SDHC Driver, <code>StorageActor</code> FAT32 + Chunked <code>ReadBlob</code> Firmware Streamer &amp; <code>top</code>",
      "hw.m5.target": "ARMv6K &amp; AArch64 (64 MiB FAT32 <code>sd.img</code> + real microSD)",
      "hw.m6.label": "Milestone 6",
      "hw.m6.sub":
        "<code>KlastEditActor</code> (Modal + Plan 9 Acme Tag Bar), <code>KlastBrowserActor</code> &amp; <code>klastfetch</code>",
      "hw.m6.target": "ARMv6K & AArch64",
      "hw.m7.label": "Milestone 7",
      "hw.m7.sub":
        "<code>KlastScript</code> VM, <code>GpioActor</code> (PWM/Sensors/OLED), 4-Game <code>ArcadeActor</code> &amp; <code>klastwm</code>/<code>klast</code> Submodules",
      "hw.m7.target": "ARMv6K &amp; AArch64 + Cross-Platform <code>klast-os</code> Org Cores",
      "hw.m8.label": "Milestone 8",
      "hw.m8.sub":
        "Native <code>CYW43430</code> / <code>CYW43436</code> SDIO Wi-Fi Driver Actor (<code>ReadBlob</code> sequencer ready)",
      "hw.m8.target": "Raspberry Pi Zero W & Pi Zero 2 W On-Board Wi-Fi",
      "hw.future.label": "Future",
      "hw.future.sub": "Allwinner H3 BSP & 64-bit RISC-V Port",
      "hw.future.target":
        "Orange Pi PC Plus (<code>armv7a-none-eabihf</code>) &amp; RV64GC (<code>virt</code> / SBCs)",
      "hw.status.done": "Implemented",
      "hw.status.next": "Firmware Pipeline Ready",
      "hw.status.planned": "Planned",

      // Mascot & wallpapers
      "art.kicker": "Official Mascot & Press Kit",
      "art.title": "Meet Mochi — Artwork & 1080p Wallpapers",
      "art.lead":
        "<strong>Mochi</strong> is the official mascot of KlastOS and the namesake of <code>v0.1.0 \"Mochi\"</code>. All Mochi artwork, compile-time alpha masks, banners, and desktop wallpapers are freely licensed under the <strong>GNU General Public License v3.0 (GPLv3)</strong>.",
      "art.logoAlt": "Official KlastOS Mochi monochrome logo",
      "art.pipelineTitle": "From 2048×2048 Ink Linework to Bare-Metal Boot Splash",
      "art.pipelineDesc":
        "During <code>cargo build</code>, <code>crates/gfx/build.rs</code> decodes <code>assets/klastos_logo.jpeg</code> with a self-contained baseline JPEG decoder, topologically flood-fills Mochi's ice-white fur &amp; white sticker rim with an isotropic electric-cyan (<code>#28C8F4</code>) aura, and resamples via a separable <strong>Lanczos3</strong> kernel into <code>klastos_logo_256_midnight.rgb</code> (boot splash), <code>klastos_logo_256.alpha</code> (light theme), and <code>klastos_logo_96.alpha</code> (<code>klastfetch</code>).",
      "art.dl.logo": "Original Logo (.jpeg)",
      "art.dl.dark": "Dark Transparent (.png)",
      "art.dl.light": "Light Transparent (.png)",
      "art.dl.heroDark": "Hero Dark (.jpg)",
      "art.dl.heroLight": "Hero Acme Light (.jpg)",
      "wp.midnight.alt": "Mochi Midnight Microkernel dark widescreen wallpaper",
      "wp.midnight.sub": "16:9 Widescreen • Obsidian & Cyan Glow",
      "wp.parchment.alt": "Mochi Plan-9 Parchment 1920x1080 light desktop wallpaper",
      "wp.parchment.sub": "1920×1080 PNG • Acme Ivory & Aqua Grid",
      "wp.blueprint.alt": "Mochi Kernel Blueprint 1920x1080 engineering grid wallpaper",
      "wp.blueprint.sub": "1920×1080 PNG • Architectural Grid",
      "wp.download": "Download",

      // Quick start
      "qs.kicker": "Build & Run in Seconds",
      "qs.title": "Quick Start (QEMU & Real Raspberry Pi)",
      "qs.lead":
        "Requires a Rust toolchain with <code>rust-src</code>, <code>lld</code> / <code>llvm-objcopy</code>, <code>python3</code> (for <code>mkfat32.py</code> &amp; <code>slip_gateway.py</code>), and QEMU.",
      "qs.build.title": "1. Clone with Submodules & Build ARMv6 + AArch64 Kernels",
      "qs.build.code":
        "# Clone KlastOS together with vendor/klast & vendor/klastwm submodules\n" +
        "git clone --recurse-submodules https://github.com/klast-os/klastOS.git\n" +
        "cd klastOS\n\n" +
        "# Compiles kernel.img (ARMv6) + kernel8.img (AArch64) + 64 MiB FAT32 sd.img\n" +
        "make build\n\n" +
        "# Optional: populate /firmware/ on sd.img with CYW43430/43436 blobs\n" +
        "make fetch-firmware",
      "qs.run.title": "2. Launch Graphical Desktop + Live TLS 1.3 Bridge",
      "qs.run.code":
        "# 64-bit Raspberry Pi Zero 2 W / 3B+ with host SLIP gateway\n" +
        "make run-net-rpi-zero2\n\n" +
        "# 32-bit Raspberry Pi Zero / Zero W with host SLIP gateway\n" +
        "make run-net-rpi-zero\n\n" +
        "# Headless UART-only mode\n" +
        "make run-rpi-zero2 QEMU_DISPLAY=\"-display none\"",
      "qs.copy": "Copy",
      "qs.copied": "Copied!",
      "eco.os.badge": "Microkernel",
      "eco.os.desc":
        "Complete bare-metal operating system repository integrating <code>vendor/klastwm</code> and <code>vendor/klast</code> as Git submodules alongside <code>KlastScript</code>, <code>GpioActor</code>, and <code>ArcadeActor</code>.",
      "eco.os.link": "klastOS Repository ↗",
      "eco.sub.badge": "Submodules",
      "eco.sub.desc":
        "Standalone cross-platform repositories sharing their <code>#![no_std]</code> engines (<code>klastwm-core</code> &amp; <code>klast-core</code>) between KlastOS and Linux, BSD, macOS, and Windows desktops.",
      "eco.docs.name": "2-Volume Manuals",
      "eco.docs.desc":
        "Bilingual <strong>System Architecture &amp; User Manual</strong> (Vol.&nbsp;I) and <strong>KlastScript &amp; Electronics Textbook</strong> (Vol.&nbsp;II)—bundled on <code>sd.img</code> and published as 6&times;9 print-ready PDFs.",
      "eco.docs.read": "Read Online ↗",
      "eco.docs.link": "Download Print PDFs ↗",

      // Footer & lightbox
      "footer.tagline":
        "<strong>KlastOS <code>v0.1.0 \"Mochi\"</code></strong> — Pure Actor-Based Microkernel in <code>#![no_std]</code> Rust.",
      "footer.license":
        "Code &amp; <strong>Mochi</strong> mascot artwork licensed under <strong>GNU GPLv3 (<code>GPL-3.0-only</code>)</strong>.",
      "lightbox.aria": "Full resolution image preview",
      "lightbox.close": "Close [Esc]",
      "lightbox.imgAlt": "Full size preview"
    },

    ro: {
      // Document
      "meta.title": "KlastOS v0.1.0 „Mochi” — Microkernel pur bazat pe actori, scris în Rust #![no_std]",
      "meta.description":
        "KlastOS este un microkernel experimental, fără POSIX, bazat exclusiv pe actori care comunică prin mesaje, scris de la zero în Rust #![no_std] pentru plăcile Raspberry Pi ARMv6 și AArch64, sub licența GNU GPLv3.",

      // Header & navigation
      "brand.logoAlt": "Emblema mascotei Mochi",
      "nav.aria": "Navigare principală",
      "nav.desktop": "Desktop live",
      "nav.actors": "Actori",
      "nav.architecture": "Arhitectură",
      "nav.roadmap": "Etape",
      "nav.mascot": "Mascotă",
      "nav.quickstart": "Start rapid",
      "nav.menuOpen": "Deschide meniul",
      "nav.menuClose": "Închide meniul",
      "lang.aria": "Alege limba",
      "lang.en": "Engleză",
      "lang.ro": "Română",
      "theme.prefix": "Temă:",
      "theme.dark": "Noapte",
      "theme.acme": "Plan 9",
      "theme.aria": "Comută între tema Noapte și tema Plan 9 Acme",

      // Hero
      "hero.title": "Microkernel pur, bazat pe actori.<br><span class=\"accent\">Zero moștenire POSIX.</span>",
      "hero.lead":
        "<strong>KlastOS</strong> renunță la <code>fork()</code>, la descriptorii de fișiere și la mutexurile pe memorie partajată. Fiecare subsistem — de la compozitorul tiling <strong>KlastWM</strong> (<code>klastwm-core</code>), stiva <strong>TLS&nbsp;1.3</strong> și stocarea <strong>FAT32</strong> până la <strong>KlastEdit</strong>, <strong>KlastBrowser</strong> (<code>klast-core</code>), limbajul <strong>KlastScript</strong> cu laboratoare sigure <strong>GPIO/OLED</strong> și cele patru jocuri <strong>Arcade</strong> — rulează ca un actor izolat pe procesoare ARMv6 și AArch64.",
      "hero.ctaBuild": "Compilează și pornește în QEMU",
      "hero.ctaCaptures": "Vezi capturile de ecran",
      "hero.ctaGithub": "GitHub (klast-os) ↗",
      "hero.ctaWallpapers": "Imagini de fundal cu Mochi",
      "hero.bannerAlt":
        "Ilustrația principală KlastOS v0.1.0 cu mascota Mochi, înconjurată de ferestre tiling, trasee de circuit și noduri de actori",
      "hero.captionMascot": "Mascota oficială: Mochi (GPL-3.0-only)",
      "hero.captionArch": "ARMv6K + AArch64, direct pe hardware",

      // Metrics
      "metric.kernel.label":
        "<code>kernel8.img</code> pe 64 de biți (~848 KiB; ~917 KiB pentru <code>kernel.img</code> ARMv6)",
      "metric.mutexes.value": "0 mutexuri",
      "metric.mutexes.label": "100% cozi IPC tipizate și limitate, cu memoria heap contabilizată pe fiecare actor",
      "metric.unsafe.label":
        "Impus în <code>hal</code>, <code>gfx</code>, <code>services</code>, <code>klastscript</code>, <code>klastwm-core</code> și <code>klast-core</code>",
      "metric.net.label":
        "<code>smoltcp</code> și <code>embedded-tls</code> pur <code>no_std</code>, TRNG hardware și SDHC",
      "metric.display.label": "Desktop <code>KlastWM</code> tiling și monocle, cu dublu tampon VideoCore IV",

      // Live desktop captures
      "desktop.kicker": "Capturi reale din framebuffer, direct pe hardware",
      "desktop.title": "Desktop grafic nativ sub 1 MiB",
      "desktop.lead":
        "Capturate direct din framebuffer-ul liniar VideoCore IV, cu <code>kernel8.img</code> rulând în QEMU (<code>-M raspi3b</code>). Actorii-client nu ating niciodată memoria de pixeli — ei trimit comenzi <code>DrawList</code> păstrate către <code>CompositorActor</code>.",
      "desktop.tabsAria": "Capturi de ecran din framebuffer-ul KlastOS",
      "desktop.tab.tiling": "1. KlastWM cu 3 ferestre tiling",
      "desktop.tab.splash": "2. Ecranul de pornire Mochi 256×256",
      "desktop.tab.klastfetch": "3. Insigna de sistem klastfetch",
      "desktop.tab.top": "4. Panoul top live, la 2 Hz",
      "desktop.zoomHint": "Apasă pe orice captură pentru a o vedea la rezoluția completă 1024×768 ↗",

      // Screenshot tab details
      "shot.tiling.alt":
        "Spațiu de lucru KlastWM cu 3 ferestre Master-Stack tiling, rulând ShellActor, KlastEditActor și KlastBrowserActor",
      "shot.tiling.title": "Desktopul tiling Master-Stack din KlastWM",
      "shot.tiling.desc":
        "Trei actori izolați `#![no_std]` desenează simultan prin mesaje IPC `DrawList` păstrate, pe framebuffer-ul VideoCore IV de 1024×768 cu dublu tampon.",
      "shot.tiling.b1":
        "Panoul Master (#1): `ShellActor` inspectează stările actorilor (`ps`) și încărcătorul de firmware `CYW43` (`fw status`).",
      "shot.tiling.b2":
        "Stiva de sus (#2): editorul modal `KlastEditActor`, cu bara de etichete Acme din Plan 9 `[ Save | Reload | Exec | Close ]`.",
      "shot.tiling.b3":
        "Stiva de jos (#3): `KlastBrowserActor` afișează `/bookmarks.md`, elimină parametrii de urmărire și sare la linkuri cu `[1]..[5]`.",
      "shot.splash.alt":
        "Ecranul nativ de pornire KlastOS v0.1.0 Mochi, 256x256 Midnight Microkernel, pe VideoCore IV",
      "shot.splash.title": "Ecranul nativ de pornire Midnight Mochi 256×256 (`splash.rs`)",
      "shot.splash.desc":
        "Imediat după `FramebufferDevice::init()` din `kmain()`, KlastOS desenează sprite-ul Mochi *Midnight Microkernel*, generat la compilare cu Lanczos3 (`klastos_logo_256_midnight.rgb`), pe fundalul `#0D1117`.",
      "shot.splash.b1":
        "Generat la compilare de `crates/gfx/build.rs` din `assets/klastos_logo.jpeg`, cu blană alb-gheață, ochi întunecați lucioși, margine albă de autocolant și o aură uniformă cyan electric (`#28C8F4`).",
      "shot.splash.b2":
        "Bara de progres cu chenar de 1px se umple pas cu pas (`1/5`..`5/5`) pe măsură ce pornesc `TelemetryActor`, `StorageActor`, `NetActor` și `CompositorActor`.",
      "shot.splash.b3":
        "Suportă atât `SplashTheme::DARK` (`LOGO_256_MIDNIGHT_RGB` pe `#0D1117`), cât și `SplashTheme::LIGHT` (`LOGO_256_ALPHA` pe `#F5F5F0`).",
      "shot.klastfetch.alt": "Comanda klastfetch afișând insigna Mochi de 96x96 în ShellActor",
      "shot.klastfetch.title": "Telemetria de sistem `klastfetch` și insigna Mochi 96×96",
      "shot.klastfetch.desc":
        "Comanda `klastfetch` emite `DrawCommand::DrawLogo96` în `DrawList`-ul păstrat al `ShellActor`, alături de statistici live despre hardware și planificator.",
      "shot.klastfetch.b1":
        "Afișează numele versiunii `KlastOS (v0.1.0 \"Mochi\")`, mascota oficială `Mochi`, arhitectura procesorului și informații despre placa Raspberry Pi.",
      "shot.klastfetch.b2":
        "Raportează dimensiunile live ale ferestrei `KlastWM`, timpul de funcționare măsurat în microsecunde, turele actorilor, numărul de mesaje IPC și memoria heap folosită.",
      "shot.klastfetch.b3":
        "În paralel, desenează Mochi în ASCII pe UART0 (`-serial stdio`), pentru sesiunile fără ecran.",
      "shot.top.alt": "Panoul interactiv top al KlastOS, reîmprospătat live la 2 Hz",
      "shot.top.title": "Monitorul interactiv `top` pentru actori și heap, la 2 Hz",
      "shot.top.desc":
        "Interfață TUI Monocle pe tot ecranul, reîmprospătată la 2 Hz fără niciun mutex — colectează instantanee prin mesaje IPC tipizate din tot microkernelul.",
      "shot.top.b1":
        "Contabilizarea heap-ului pe fiecare actor urmărește fiecare octet alocat sau transferat prin IPC (`owned_heap_bytes()`), fără nicio abatere.",
      "shot.top.b2":
        "Listează toate ferestrele `KlastWM` deschise, modul de aranjare (`tiling` / `monocle`), vizibilitatea și geometria în pixeli.",
      "shot.top.b3":
        "Afișează starea legăturii `NetActor`, adresa IPv4 alocată, contoarele de pachete TX/RX și sursa de entropie TRNG hardware din BCM283x.",

      // Actor subsystems
      "actors.kicker": "Totul este un actor",
      "actors.title": "Subsisteme izolate, zero stare mutabilă partajată",
      "actors.lead":
        "Fiecare driver, sistem de fișiere, socket de rețea și aplicație de desktop își păstrează propria stare privată și comunică exclusiv prin enum-uri Rust tipizate, trimise prin cutii poștale circulare de dimensiune fixă.",
      "actor.compositor.desc":
        "Compozitorul <code>KlastWM</code> bazat pe submodulul partajat <code>klastwm-core</code>: aranjamente <strong>Master-Stack</strong> și <strong>Monocle</strong>, 9 etichete de spațiu (<code>Alt+1..9</code>), <code>Alt+Enter/Tab/z/M/Q</code>, Ghid de Bun-Venit și ecranul Mochi de Oprire Sigură.",
      "actor.compositor.tag3": "Dublu tampon",
      "actor.shell.desc":
        "Terminal interactiv oglindit pe UART0 și în ferestrele tiling <code>KlastWM</code>. Include <code>welcome</code>, <code>klastfetch</code>, utilitare FAT32 (<code>ls</code>, <code>cat</code>, <code>cp</code>, <code>mv</code>, <code>rm</code>, <code>mkdir</code>), <code>run</code>/<code>repl</code>, <code>games</code> și panoul <code>top</code> la 2&nbsp;Hz.",
      "actor.shell.tag2": "top live, la 2 Hz",
      "actor.edit.desc":
        "Editor de text modal și ușor (<code>edit &lt;fișier&gt;</code>), cu modurile Normal/Insert/Command (<code>h/j/k/l</code>, <code>i</code>, <code>a</code>, <code>o</code>, <code>dd</code>, <code>:wq</code>) și o bară de etichete <code>[ Save | Reload | Exec | Close ]</code> inspirată de Acme din Plan&nbsp;9.",
      "actor.edit.tag1": "Taste Vi modale",
      "actor.edit.tag2": "Bara Acme din Plan 9",
      "actor.edit.tag3": "Salvare pe FAT32",
      "actor.browser.desc":
        "Cititor HTML, Markdown și Gemtext fără distrageri (<code>klast &lt;url|fișier&gt;</code>), propulsat de submodulul <code>klast-core</code>. Elimină <code>&lt;script&gt;</code>, bannerele cookie și parametrii <code>utm_*</code>/<code>fbclid</code>, rescrie portalurile greoaie și arhivează Markdown.",
      "actor.browser.tag2": "Filtru de confidențialitate",
      "actor.script.desc":
        "Execută bytecode <strong>KlastScript</strong> (<code>.ks</code>) în felii cooperative de 256 de pași, astfel încât buclele infinite nu blochează sistemul (<code>Ctrl+C</code> oprește scriptul). Include dialoguri TUI, geometrie plană Braille 2&times;4 &amp; pixeli (<code>geo_*</code>) și fișiere SD.",
      "actor.script.tag2": "Geometrie 2D",
      "actor.script.tag3": "38 Exemple EN/RO",
      "actor.gpio.desc":
        "Serviciu de electronică cu listă albă de 19 pini GPIO siguri. Controlează LED-uri/butoane, PWM 50&nbsp;Hz pentru servomotoare <code>SG90</code>, tonuri audio piezo, senzori <code>DHT11/22</code>, radar ultrasonic <code>HC-SR04</code> și ecrane OLED I2C1 <code>SSD1306</code> 128&times;64.",
      "actor.gpio.tag1": "19 Pini Permiși",
      "actor.arcade.desc":
        "Suită retro arcade cooperativă la 40&nbsp;Hz rulând nativ în ferestre tiling <code>KlastWM</code>: <code>snake</code> în stil Nokia, <code>tetris</code> 10&times;20, <code>pong</code> 1P/2P și <code>batty</code> (Arkanoid), cu scoruri salvate pe cardul FAT32 în <code>/highscores.txt</code>.",
      "actor.arcade.tag3": "Scoruri FAT32",
      "actor.net.desc":
        "Stivă TCP/IPv4 pur <code>no_std</code>, bazată pe <code>smoltcp</code> (DHCPv4, DNS, ICMPv4, SNTPv4, TCP), plus TLS&nbsp;1.3 prin <code>embedded-tls</code>, alimentat de generatorul hardware TRNG din BCM283x și conectat prin SLIP peste UART1.",
      "actor.net.tag3": "TRNG hardware",
      "actor.storage.desc":
        "Deține driverul Arasan EMMC/SDHC și FAT32 + VFAT LFN. Transmite blob-uri <code>/firmware/</code> în bucăți de 2&nbsp;KiB (<code>ReadBlob</code>), salvează <code>/.welcomed</code> &amp; <code>/highscores.txt</code> și execută <code>FlushAndSync</code> la comanda <code>shutdown</code>.",
      "actor.storage.tag2": "FlushAndSync",

      // Architecture & shell preview
      "arch.kicker": "Un spațiu de lucru proiectat de la zero",
      "arch.title": "Arhitectură pe straturi și shell interactiv",
      "arch.lead":
        "<code>crates/kernel</code> și <code>crates/services</code> nu conțin deloc asamblare inline sau adrese de registre MMIO, așa că întregul sistem rămâne portabil pe ARMv6, AArch64 și pe viitoarele ținte ARMv7-A / RISC-V.",
      "arch.diagramTitle": "▶ [workspace] Topologia pachetelor KlastOS",
      "arch.diagramBadge": "10 pachete + 2 submodule • Rust 2024",
      "arch.layer.sharedTag": "Submodule Git + VM",
      "arch.layer.shared":
        "Motoare <code>#![no_std]</code> partajate din <code>vendor/klastwm</code> (WM Linux/BSD) și <code>vendor/klast</code> (cititor multiplatformă), alături de lexerul, parserul AST și VM-ul <code>klastos-klastscript</code>.",
      "arch.layer.gfx":
        "Rasterizator 2D software fără dependențe, font bitmap 8×16 și Braille, pânză OLED 128×64, blitter <code>splash.rs</code> și generator Lanczos3 la compilare.",
      "arch.layer.kernelTag": "Arenă 16 MiB + 7 Trăsături HAL",
      "arch.layer.kernel":
        "Planificator cooperativ de actori, cozi IPC tipizate, atribuire heap pe actor și cele 7 trăsături pure HAL (<code>Uart</code>, <code>Clock</code>, <code>Rng</code>, <code>Framebuffer</code>, <code>Gpio</code>, <code>Net</code>, <code>BlockDevice</code>).",
      "arch.layer.siliconTag": "Cip și pornire",
      "arch.layer.silicon":
        "<code>boot.s</code> cu auto-relocare, inițializare VFPv2/NEON, coborâre EL2→EL1, PL011/Mini-UART, temporizator 1&nbsp;MHz, TRNG, VideoCore IV FB, GPIO/PWM/I2C1 și Arasan EMMC.",
      "repl.title": "▶ [#1] shell - Previzualizare interactivă KlastOS",
      "repl.intro": "Apasă pe o comandă de mai sus sau scrie mai jos (de ex. 'welcome', 'klastfetch', 'games'):",
      "repl.placeholder": "Scrie welcome, klastfetch, ps, games, fw status, ls, net status, help...",
      "repl.inputAria": "Intrare pentru shell-ul KlastOS simulat",
      "repl.cleared": "Scrie 'help' sau apasă pe o comandă de mai sus.",
      "repl.unknown":
        "shell: comandă demo necunoscută '{cmd}' (încearcă: help, welcome, klastfetch, ps, games, fw status, ls, net status)",

      // Hardware roadmap
      "hw.kicker": "Ținte hardware și progres",
      "hw.title": "Suport hardware și stadiul etapelor",
      "hw.lead":
        "Fiecare etapă încheiată se compilează 100% offline din surse și rulează identic atât pe ARMv6 pe 32 de biți (<code>qemu-system-arm -M raspi0</code>), cât și pe AArch64 pe 64 de biți (<code>qemu-system-aarch64 -M raspi3b</code>).",
      "hw.th.milestone": "Etapă",
      "hw.th.subsystem": "Subsistem / Capabilitate",
      "hw.th.target": "Arhitectură și cip țintă",
      "hw.th.status": "Stadiu",
      "hw.m1.label": "Etapa 1",
      "hw.m1.sub":
        "Pornire direct pe hardware ARMv6, heap cu unirea blocurilor libere, planificator cooperativ de actori și linie de comandă UART",
      "hw.m2.label": "Etapa 2",
      "hw.m2.sub":
        "Portare pe AArch64 pe 64 de biți (EL2→EL1, parcarea nucleelor) și framebuffer VideoCore IV cu dublu tampon",
      "hw.m3.label": "Etapa 3",
      "hw.m3.sub":
        "Rasterizatorul 2D <code>klastos-gfx</code>, ecranul nativ de pornire Mochi și compozitorul <code>KlastWM</code> tiling/monocle",
      "hw.m3.target": "ARMv6K și AArch64 (<code>kernel.img</code> + <code>kernel8.img</code>)",
      "hw.m4.label": "Etapa 4",
      "hw.m4.sub":
        "<code>NetActor</code> (<code>smoltcp</code> DHCP/DNS/ICMP/SNTP/TCP, TRNG BCM283x și <code>embedded-tls</code> TLS 1.3)",
      "hw.m4.target": "ARMv6K și AArch64 + punte SLIP peste UART1 către calculatorul gazdă",
      "hw.m5.label": "Etapa 5",
      "hw.m5.sub":
        "Driver Arasan EMMC/SDHC, <code>StorageActor</code> FAT32 + încărcare de firmware pe bucăți prin <code>ReadBlob</code> și <code>top</code>",
      "hw.m5.target": "ARMv6K și AArch64 (<code>sd.img</code> FAT32 de 64 MiB + card microSD real)",
      "hw.m6.label": "Etapa 6",
      "hw.m6.sub":
        "<code>KlastEditActor</code> (modal + bara Acme din Plan 9), <code>KlastBrowserActor</code> și <code>klastfetch</code>",
      "hw.m6.target": "ARMv6K și AArch64",
      "hw.m7.label": "Etapa 7",
      "hw.m7.sub":
        "VM-ul <code>KlastScript</code>, <code>GpioActor</code> (PWM/senzori/OLED), <code>ArcadeActor</code> (4 jocuri) și submodulele <code>klastwm</code>/<code>klast</code>",
      "hw.m7.target": "ARMv6K &amp; AArch64 + motoare multiplatformă în organizația <code>klast-os</code>",
      "hw.m8.label": "Etapa 8",
      "hw.m8.sub":
        "Actor-driver nativ Wi-Fi SDIO pentru <code>CYW43430</code> / <code>CYW43436</code> (secvențiatorul <code>ReadBlob</code> este gata)",
      "hw.m8.target": "Wi-Fi-ul integrat al plăcilor Raspberry Pi Zero W și Pi Zero 2 W",
      "hw.future.label": "Viitor",
      "hw.future.sub": "BSP pentru Allwinner H3 și portare pe RISC-V pe 64 de biți",
      "hw.future.target":
        "Orange Pi PC Plus (<code>armv7a-none-eabihf</code>) și RV64GC (<code>virt</code> / plăci SBC)",
      "hw.status.done": "Implementat",
      "hw.status.next": "Firmware pregătit",
      "hw.status.planned": "Planificat",

      // Mascot & wallpapers
      "art.kicker": "Mascota oficială și kit de presă",
      "art.title": "Fă cunoștință cu Mochi — ilustrații și imagini de fundal 1080p",
      "art.lead":
        "<strong>Mochi</strong> este mascota oficială KlastOS și dă numele versiunii <code>v0.1.0 \"Mochi\"</code>. Toate ilustrațiile cu Mochi, măștile alfa generate la compilare, bannerele și imaginile de fundal sunt licențiate liber sub <strong>GNU General Public License v3.0 (GPLv3)</strong>.",
      "art.logoAlt": "Logo-ul oficial monocrom KlastOS cu Mochi",
      "art.pipelineTitle": "De la desenul în tuș de 2048×2048 la ecranul de pornire pe hardware",
      "art.pipelineDesc":
        "În timpul <code>cargo build</code>, <code>crates/gfx/build.rs</code> decodează <code>assets/klastos_logo.jpeg</code> cu un decodor JPEG baseline integrat, umple topologic blana alb-gheață a lui Mochi și marginea albă a autocolantului cu o aură uniformă cyan electric (<code>#28C8F4</code>) și le reeșantionează cu un nucleu <strong>Lanczos3</strong> separabil în <code>klastos_logo_256_midnight.rgb</code> (ecranul de pornire), <code>klastos_logo_256.alpha</code> (tema luminoasă) și <code>klastos_logo_96.alpha</code> (<code>klastfetch</code>).",
      "art.dl.logo": "Logo original (.jpeg)",
      "art.dl.dark": "Transparent, închis (.png)",
      "art.dl.light": "Transparent, deschis (.png)",
      "art.dl.heroDark": "Banner închis (.jpg)",
      "art.dl.heroLight": "Banner Acme deschis (.jpg)",
      "wp.midnight.alt": "Imagine de fundal panoramică, închisă: Mochi Midnight Microkernel",
      "wp.midnight.sub": "16:9 panoramic • obsidian și strălucire cyan",
      "wp.parchment.alt": "Imagine de fundal luminoasă 1920x1080: Mochi Plan-9 Parchment",
      "wp.parchment.sub": "1920×1080 PNG • fildeș Acme și grilă acvamarin",
      "wp.blueprint.alt": "Imagine de fundal 1920x1080 cu grilă tehnică: Mochi Kernel Blueprint",
      "wp.blueprint.sub": "1920×1080 PNG • grilă arhitecturală",
      "wp.download": "Descarcă",

      // Quick start
      "qs.kicker": "Compilează și rulează în câteva secunde",
      "qs.title": "Start rapid (QEMU și Raspberry Pi real)",
      "qs.lead":
        "Ai nevoie de un toolchain Rust cu <code>rust-src</code>, de <code>lld</code> / <code>llvm-objcopy</code>, de <code>python3</code> (pentru <code>mkfat32.py</code> și <code>slip_gateway.py</code>) și de QEMU.",
      "qs.build.title": "1. Clonează cu submodule și compilează nucleele ARMv6 + AArch64",
      "qs.build.code":
        "# Clonează KlastOS împreună cu submodulele vendor/klast și vendor/klastwm\n" +
        "git clone --recurse-submodules https://github.com/klast-os/klastOS.git\n" +
        "cd klastOS\n\n" +
        "# Compilează kernel.img (ARMv6) + kernel8.img (AArch64) + sd.img FAT32 (64 MiB)\n" +
        "make build\n\n" +
        "# Opțional: adaugă în /firmware/ de pe sd.img fișierele CYW43430/43436\n" +
        "make fetch-firmware",
      "qs.run.title": "2. Pornește desktopul grafic + puntea TLS 1.3 live",
      "qs.run.code":
        "# Raspberry Pi Zero 2 W / 3B+ pe 64 de biți, cu gateway SLIP pe calculatorul gazdă\n" +
        "make run-net-rpi-zero2\n\n" +
        "# Raspberry Pi Zero / Zero W pe 32 de biți, cu gateway SLIP pe calculatorul gazdă\n" +
        "make run-net-rpi-zero\n\n" +
        "# Mod fără ecran, doar prin UART\n" +
        "make run-rpi-zero2 QEMU_DISPLAY=\"-display none\"",
      "qs.copy": "Copiază",
      "qs.copied": "Copiat!",
      "eco.os.badge": "Microkernel",
      "eco.os.desc":
        "Depozitul principal al sistemului de operare bare-metal, care integrează <code>vendor/klastwm</code> și <code>vendor/klast</code> ca submodule Git, alături de <code>KlastScript</code>, <code>GpioActor</code> și <code>ArcadeActor</code>.",
      "eco.os.link": "Depozitul klastOS ↗",
      "eco.sub.badge": "Submodule",
      "eco.sub.desc":
        "Proiecte multiplatformă independente care își partajează motoarele <code>#![no_std]</code> (<code>klastwm-core</code> și <code>klast-core</code>) între KlastOS și desktopurile Linux, BSD, macOS și Windows.",
      "eco.docs.name": "Manuale în 2 Volume",
      "eco.docs.desc":
        "<strong>Manualul de Arhitectură și Utilizare KlastOS</strong> (Vol.&nbsp;I) și <strong>Manualul KlastScript și Electronică</strong> (Vol.&nbsp;II) în EN &amp; RO — incluse pe <code>sd.img</code> și publicate ca PDF-uri 6&times;9.",
      "eco.docs.read": "Citește online ↗",
      "eco.docs.link": "Descarcă PDF-urile ↗",

      // Footer & lightbox
      "footer.tagline":
        "<strong>KlastOS <code>v0.1.0 \"Mochi\"</code></strong> — microkernel pur bazat pe actori, scris în Rust <code>#![no_std]</code>.",
      "footer.license":
        "Codul și ilustrațiile mascotei <strong>Mochi</strong> sunt licențiate sub <strong>GNU GPLv3 (<code>GPL-3.0-only</code>)</strong>.",
      "lightbox.aria": "Previzualizare la rezoluție completă",
      "lightbox.close": "Închide [Esc]",
      "lightbox.imgAlt": "Previzualizare la dimensiune completă"
    }
  };

  var current = DEFAULT_LANG;
  var listeners = [];

  function isSupported(lang) {
    return SUPPORTED.indexOf(lang) !== -1;
  }

  function lookup(lang, key) {
    var table = DICT[lang];
    if (table && Object.prototype.hasOwnProperty.call(table, key)) return table[key];
    if (Object.prototype.hasOwnProperty.call(DICT[DEFAULT_LANG], key)) return DICT[DEFAULT_LANG][key];
    return null;
  }

  // Translate `key` in the active language; `{name}` placeholders are filled from `vars`.
  function t(key, vars) {
    var value = lookup(current, key);
    if (value === null) return key;
    if (vars) {
      value = value.replace(/\{(\w+)\}/g, function (match, name) {
        return Object.prototype.hasOwnProperty.call(vars, name) ? String(vars[name]) : match;
      });
    }
    return value;
  }

  function readQueryLang() {
    try {
      var value = new URLSearchParams(window.location.search).get("lang");
      value = value ? value.toLowerCase() : null;
      return isSupported(value) ? value : null;
    } catch (_) {
      return null;
    }
  }

  function readStoredLang() {
    try {
      var value = window.localStorage.getItem(STORAGE_KEY);
      return isSupported(value) ? value : null;
    } catch (_) {
      return null;
    }
  }

  function storeLang(lang) {
    try {
      window.localStorage.setItem(STORAGE_KEY, lang);
    } catch (_) {
      /* Private mode or storage disabled: the choice simply isn't remembered. */
    }
  }

  // Keep the address bar shareable: `?lang=ro` for Romanian, no parameter for the English default.
  function syncUrl(lang) {
    try {
      var url = new URL(window.location.href);
      if (lang === DEFAULT_LANG) url.searchParams.delete("lang");
      else url.searchParams.set("lang", lang);
      if (url.href !== window.location.href) window.history.replaceState(window.history.state, "", url.href);
    } catch (_) {
      /* Some browsers refuse history changes on file:// pages; the page still works. */
    }
  }

  function forEach(selector, fn) {
    var nodes = document.querySelectorAll(selector);
    for (var i = 0; i < nodes.length; i++) fn(nodes[i]);
  }

  function apply(lang) {
    current = lang;
    document.documentElement.setAttribute("lang", lang);

    forEach("[data-i18n]", function (el) {
      var value = lookup(lang, el.getAttribute("data-i18n"));
      if (value !== null) el.textContent = value;
    });

    forEach("[data-i18n-html]", function (el) {
      var value = lookup(lang, el.getAttribute("data-i18n-html"));
      if (value !== null) el.innerHTML = value;
    });

    forEach("[data-i18n-attr]", function (el) {
      el.getAttribute("data-i18n-attr").split(";").forEach(function (pair) {
        var sep = pair.indexOf(":");
        if (sep < 1) return;
        var attr = pair.slice(0, sep).trim();
        var value = lookup(lang, pair.slice(sep + 1).trim());
        if (attr && value !== null) el.setAttribute(attr, value);
      });
    });

    forEach("[data-lang-switch]", function (btn) {
      var active = btn.getAttribute("data-lang-switch") === lang;
      btn.classList.toggle("active", active);
      btn.setAttribute("aria-pressed", active ? "true" : "false");
    });

    listeners.forEach(function (fn) {
      try {
        fn(lang);
      } catch (err) {
        if (window.console) window.console.error(err);
      }
    });
  }

  function setLang(lang, options) {
    if (!isSupported(lang)) return;
    var opts = options || {};
    if (opts.persist !== false) storeLang(lang);
    if (opts.updateUrl !== false) syncUrl(lang);
    apply(lang);
  }

  function onChange(fn) {
    if (typeof fn === "function") listeners.push(fn);
  }

  // Initial language: explicit ?lang= first (remembered as a choice), then a stored choice, else English.
  var fromQuery = readQueryLang();
  if (fromQuery) storeLang(fromQuery);
  var initial = fromQuery || readStoredLang() || DEFAULT_LANG;

  forEach("[data-lang-switch]", function (btn) {
    btn.addEventListener("click", function () {
      setLang(btn.getAttribute("data-lang-switch"));
    });
  });

  window.KlastI18n = {
    t: t,
    getLang: function () {
      return current;
    },
    setLang: setLang,
    onChange: onChange,
    supported: SUPPORTED.slice(),
    dictionaries: DICT
  };

  apply(initial);
})();
