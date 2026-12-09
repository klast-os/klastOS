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
        "<strong>KlastOS</strong> discards <code>fork()</code>, file descriptors, and shared-memory mutexes. Every subsystem—from the <strong>KlastWM</strong> tiling framebuffer compositor and <strong>TLS&nbsp;1.3</strong> network stack to <strong>FAT32</strong> storage, the Plan&nbsp;9 Acme-inspired <strong>KlastEdit</strong> modal editor, and <strong>KlastBrowser</strong>—runs as an isolated message-passing actor on bare-metal ARMv6 &amp; AArch64 silicon.",
      "hero.ctaBuild": "Build & Boot in QEMU",
      "hero.ctaCaptures": "Explore Framebuffer Captures",
      "hero.ctaWallpapers": "Mochi Wallpapers",
      "hero.bannerAlt":
        "KlastOS v0.1.0 Mochi mascot hero illustration surrounded by tiling windows, silicon traces, and actor nodes",
      "hero.captionMascot": "Official Mascot: Mochi (GPL-3.0-only)",
      "hero.captionArch": "ARMv6K + AArch64 Bare-Metal",

      // Metrics
      "metric.kernel.label": "Stripped 64-bit <code>kernel8.img</code> (682 KiB ARMv6 <code>kernel.img</code>)",
      "metric.mutexes.value": "0 Mutexes",
      "metric.mutexes.label": "100% bounded typed IPC inboxes with per-actor heap attribution",
      "metric.unsafe.label":
        "Enforced across <code>klastos-hal</code>, <code>klastos-gfx</code> &amp; <code>klastos-services</code>",
      "metric.net.label":
        "Pure <code>no_std</code> <code>smoltcp</code>, <code>embedded-tls</code>, Hardware TRNG &amp; SDHC",
      "metric.display.label": "Double-buffered VideoCore IV <code>KlastWM</code> tiling &amp; monocle desktop",

      // Live desktop captures
      "desktop.kicker": "Real Bare-Metal Framebuffer Captures",
      "desktop.title": "Native Graphical Desktop in ~640 KiB",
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
        "<code>KlastWM</code> window manager supporting <strong>Master-Stack Tiling</strong> and <strong>Monocle</strong> layouts, hardware Y-offset page-flipping, global shortcuts (<code>Ctrl+T</code>, <code>Ctrl+N</code>), and the step-by-step Mochi boot splash.",
      "actor.compositor.tag3": "Double-Buffered",
      "actor.shell.desc":
        "Dual-head interactive terminal mirrored across UART0 and its <code>KlastWM</code> window. Includes <code>klastfetch</code>, UNIX-inspired file utilities (<code>ls</code>, <code>cat</code>, <code>cp</code>, <code>mv</code>, <code>rm</code>, <code>mkdir</code>), and the 2&nbsp;Hz <code>top</code> TUI.",
      "actor.shell.tag2": "Live 2 Hz top",
      "actor.edit.desc":
        "Lightweight modal text editor (<code>edit &lt;file&gt;</code>) combining Normal/Insert/Command modes (<code>h/j/k/l</code>, <code>i</code>, <code>a</code>, <code>o</code>, <code>dd</code>, <code>:wq</code>) with a Plan&nbsp;9 Acme-inspired <code>[ Save | Reload | Exec | Close ]</code> tag bar.",
      "actor.edit.tag1": "Modal Vi Keys",
      "actor.edit.tag2": "Plan 9 Acme Tag Bar",
      "actor.edit.tag3": "FAT32 Persist",
      "actor.browser.desc":
        "Native distraction-free HTML &amp; Markdown reader (<code>klast &lt;url|file&gt;</code>). Builds a clean <code>DomNode</code> AST, strips <code>&lt;script&gt;</code>, cookie banners, and <code>utm_*</code>/<code>fbclid</code> trackers, rewrites bloated sites, and exports Markdown bookmarks.",
      "actor.browser.tag2": "Privacy Rewriter",
      "actor.net.desc":
        "Pure <code>no_std</code> TCP/IPv4 stack powered by <code>smoltcp</code> (DHCPv4, DNS, ICMPv4, SNTPv4, TCP) and <code>embedded-tls</code> TLS&nbsp;1.3 seeded by BCM283x Hardware TRNG, bridged via SLIP-over-UART1.",
      "actor.net.tag3": "Hardware TRNG",
      "actor.storage.desc":
        "Owns the Arasan EMMC/SDHC block driver and <code>embedded-sdmmc</code> FAT32 + VFAT LFN filesystem. Cooperatively streams up to 512&nbsp;KiB <code>/firmware/</code> blobs in 2&nbsp;KiB chunks via <code>StorageCmd::ReadBlob</code> without stalling UI frames.",
      "actor.storage.tag2": "Chunked ReadBlob",

      // Architecture & shell preview
      "arch.kicker": "Clean-Room Workspace Design",
      "arch.title": "Layered Architecture & Interactive Shell Preview",
      "arch.lead":
        "<code>crates/kernel</code> and <code>crates/services</code> contain zero inline assembly or MMIO register addresses, keeping the entire OS portable across ARMv6, AArch64, and upcoming ARMv7-A / RISC-V targets.",
      "arch.diagramTitle": "▶ [workspace] KlastOS Crate Topology",
      "arch.diagramBadge": "9 Crates • Edition 2024",
      "arch.layer.gfx":
        "Zero-dependency 2D software rasterizer, 8×16 bitmap font, <code>splash.rs</code> theme-aware alpha blitter, and compile-time JPEG → Lanczos3 <code>.alpha</code> generator.",
      "arch.layer.kernelTag": "16 MiB Arena + Scheduler",
      "arch.layer.kernel":
        "Cooperative actor scheduler, typed bounded IPC queues, and coalescing free-list global allocator with exact per-actor heap attribution & IPC byte transfer.",
      "arch.layer.hal":
        "Pure hardware traits: <code>UartDevice</code>, <code>ClockSource</code>, <code>RngSource</code>, <code>FramebufferDevice</code>, <code>NetDevice</code>, <code>BlockDevice</code>.",
      "arch.layer.siliconTag": "Silicon & Boot",
      "arch.layer.silicon":
        "Self-relocating <code>boot.s</code>, VFPv2/NEON init, EL2→EL1 drop, PL011/Mini-UART, 1&nbsp;MHz System Timer, Hardware TRNG, VideoCore IV Mailbox FB &amp; Arasan EMMC.",
      "repl.title": "▶ [#1] shell - KlastOS Interactive Preview",
      "repl.intro": "Click a command chip above or type below (e.g. 'klastfetch', 'ps'):",
      "repl.placeholder": "Type klastfetch, ps, fw status, ls, net status, help...",
      "repl.inputAria": "Simulated KlastOS shell input",
      "repl.cleared": "Type 'help' or click a command chip above.",
      "repl.unknown": "shell: unknown demo command '{cmd}' (try: help, klastfetch, ps, fw status, ls, net status)",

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
        "Native <code>CYW43430</code> / <code>CYW43436</code> SDIO Wi-Fi Driver Actor (<code>ReadBlob</code> sequencer ready)",
      "hw.m7.target": "Raspberry Pi Zero W & Pi Zero 2 W On-Board Wi-Fi",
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
      "qs.build.title": "1. Build ARMv6 + AArch64 Kernels & FAT32 SD Image",
      "qs.build.code":
        "# Compiles kernel.img (ARMv6) + kernel8.img (AArch64)\n" +
        "# and generates Mochi alpha masks via crates/gfx/build.rs\n" +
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
        "<strong>KlastOS</strong> renunță la <code>fork()</code>, la descriptorii de fișiere și la mutexurile pe memorie partajată. Fiecare subsistem — de la compozitorul tiling <strong>KlastWM</strong> și stiva de rețea <strong>TLS&nbsp;1.3</strong> până la stocarea <strong>FAT32</strong>, editorul modal <strong>KlastEdit</strong> inspirat de Acme din Plan&nbsp;9 și <strong>KlastBrowser</strong> — rulează ca un actor izolat care comunică prin mesaje, direct pe procesoare ARMv6 și AArch64.",
      "hero.ctaBuild": "Compilează și pornește în QEMU",
      "hero.ctaCaptures": "Vezi capturile de ecran",
      "hero.ctaWallpapers": "Imagini de fundal cu Mochi",
      "hero.bannerAlt":
        "Ilustrația principală KlastOS v0.1.0 cu mascota Mochi, înconjurată de ferestre tiling, trasee de circuit și noduri de actori",
      "hero.captionMascot": "Mascota oficială: Mochi (GPL-3.0-only)",
      "hero.captionArch": "ARMv6K + AArch64, direct pe hardware",

      // Metrics
      "metric.kernel.label":
        "<code>kernel8.img</code> pe 64 de biți, fără simboluri (682 KiB pentru <code>kernel.img</code> ARMv6)",
      "metric.mutexes.value": "0 mutexuri",
      "metric.mutexes.label": "100% cozi IPC tipizate și limitate, cu memoria heap contabilizată pe fiecare actor",
      "metric.unsafe.label":
        "Impus în <code>klastos-hal</code>, <code>klastos-gfx</code> și <code>klastos-services</code>",
      "metric.net.label":
        "<code>smoltcp</code> și <code>embedded-tls</code> pur <code>no_std</code>, TRNG hardware și SDHC",
      "metric.display.label": "Desktop <code>KlastWM</code> tiling și monocle, cu dublu tampon VideoCore IV",

      // Live desktop captures
      "desktop.kicker": "Capturi reale din framebuffer, direct pe hardware",
      "desktop.title": "Desktop grafic nativ în ~640 KiB",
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
        "Managerul de ferestre <code>KlastWM</code>, cu aranjamentele <strong>Master-Stack Tiling</strong> și <strong>Monocle</strong>, comutare hardware a paginii prin deplasare pe axa Y, scurtături globale (<code>Ctrl+T</code>, <code>Ctrl+N</code>) și ecranul de pornire Mochi afișat pas cu pas.",
      "actor.compositor.tag3": "Dublu tampon",
      "actor.shell.desc":
        "Terminal interactiv cu două ieșiri, oglindit pe UART0 și în fereastra sa <code>KlastWM</code>. Include <code>klastfetch</code>, utilitare de fișiere inspirate din UNIX (<code>ls</code>, <code>cat</code>, <code>cp</code>, <code>mv</code>, <code>rm</code>, <code>mkdir</code>) și interfața TUI <code>top</code>, reîmprospătată la 2&nbsp;Hz.",
      "actor.shell.tag2": "top live, la 2 Hz",
      "actor.edit.desc":
        "Editor de text modal și ușor (<code>edit &lt;fișier&gt;</code>), cu modurile Normal/Insert/Command (<code>h/j/k/l</code>, <code>i</code>, <code>a</code>, <code>o</code>, <code>dd</code>, <code>:wq</code>) și o bară de etichete <code>[ Save | Reload | Exec | Close ]</code> inspirată de Acme din Plan&nbsp;9.",
      "actor.edit.tag1": "Taste Vi modale",
      "actor.edit.tag2": "Bara Acme din Plan 9",
      "actor.edit.tag3": "Salvare pe FAT32",
      "actor.browser.desc":
        "Cititor nativ de HTML și Markdown, fără distrageri (<code>klast &lt;url|fișier&gt;</code>). Construiește un arbore <code>DomNode</code> curat, elimină <code>&lt;script&gt;</code>, bannerele de cookie-uri și parametrii de urmărire <code>utm_*</code>/<code>fbclid</code>, rescrie site-urile încărcate inutil și exportă semne de carte în Markdown.",
      "actor.browser.tag2": "Filtru de confidențialitate",
      "actor.net.desc":
        "Stivă TCP/IPv4 pur <code>no_std</code>, bazată pe <code>smoltcp</code> (DHCPv4, DNS, ICMPv4, SNTPv4, TCP), plus TLS&nbsp;1.3 prin <code>embedded-tls</code>, alimentat de generatorul hardware TRNG din BCM283x și conectat prin SLIP peste UART1.",
      "actor.net.tag3": "TRNG hardware",
      "actor.storage.desc":
        "Deține driverul de bloc Arasan EMMC/SDHC și sistemul de fișiere FAT32 + VFAT LFN din <code>embedded-sdmmc</code>. Transmite cooperativ fișiere <code>/firmware/</code> de până la 512&nbsp;KiB, în bucăți de 2&nbsp;KiB, prin <code>StorageCmd::ReadBlob</code>, fără să blocheze cadrele interfeței.",
      "actor.storage.tag2": "ReadBlob pe bucăți",

      // Architecture & shell preview
      "arch.kicker": "Un spațiu de lucru proiectat de la zero",
      "arch.title": "Arhitectură pe straturi și shell interactiv",
      "arch.lead":
        "<code>crates/kernel</code> și <code>crates/services</code> nu conțin deloc asamblare inline sau adrese de registre MMIO, așa că întregul sistem rămâne portabil pe ARMv6, AArch64 și pe viitoarele ținte ARMv7-A / RISC-V.",
      "arch.diagramTitle": "▶ [workspace] Topologia pachetelor KlastOS",
      "arch.diagramBadge": "9 pachete • Ediția 2024",
      "arch.layer.gfx":
        "Rasterizator 2D software fără dependențe, font bitmap 8×16, blitter alfa <code>splash.rs</code> adaptat temei și generator <code>.alpha</code> la compilare (JPEG → Lanczos3).",
      "arch.layer.kernelTag": "Arenă de 16 MiB + planificator",
      "arch.layer.kernel":
        "Planificator cooperativ de actori, cozi IPC tipizate și limitate și un alocator global cu listă liberă care unește blocurile adiacente, cu contabilizarea exactă a memoriei heap pe fiecare actor și la transferul prin IPC.",
      "arch.layer.hal":
        "Doar trăsături (traits) hardware: <code>UartDevice</code>, <code>ClockSource</code>, <code>RngSource</code>, <code>FramebufferDevice</code>, <code>NetDevice</code>, <code>BlockDevice</code>.",
      "arch.layer.siliconTag": "Cip și pornire",
      "arch.layer.silicon":
        "<code>boot.s</code> cu auto-relocare, inițializare VFPv2/NEON, coborâre EL2→EL1, PL011/Mini-UART, temporizator de sistem la 1&nbsp;MHz, TRNG hardware, framebuffer prin VideoCore IV Mailbox și Arasan EMMC.",
      "repl.title": "▶ [#1] shell - Previzualizare interactivă KlastOS",
      "repl.intro": "Apasă pe o comandă de mai sus sau scrie mai jos (de ex. 'klastfetch', 'ps'):",
      "repl.placeholder": "Scrie klastfetch, ps, fw status, ls, net status, help...",
      "repl.inputAria": "Intrare pentru shell-ul KlastOS simulat",
      "repl.cleared": "Scrie 'help' sau apasă pe o comandă de mai sus.",
      "repl.unknown":
        "shell: comandă demo necunoscută '{cmd}' (încearcă: help, klastfetch, ps, fw status, ls, net status)",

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
        "Actor-driver nativ Wi-Fi SDIO pentru <code>CYW43430</code> / <code>CYW43436</code> (secvențiatorul <code>ReadBlob</code> este gata)",
      "hw.m7.target": "Wi-Fi-ul integrat al plăcilor Raspberry Pi Zero W și Pi Zero 2 W",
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
      "qs.build.title": "1. Compilează nucleele ARMv6 + AArch64 și imaginea SD FAT32",
      "qs.build.code":
        "# Compilează kernel.img (ARMv6) + kernel8.img (AArch64)\n" +
        "# și generează măștile alfa Mochi prin crates/gfx/build.rs\n" +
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
