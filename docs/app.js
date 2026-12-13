// SPDX-License-Identifier: GPL-3.0-only
// KlastOS v0.1.0 "Mochi" — Interactive Landing Page Controller
// Zero external dependencies, trackers, or network calls.
// User-facing strings come from i18n.js (window.KlastI18n) so everything follows EN | RO.

(function () {
  "use strict";

  var i18n = window.KlastI18n || {
    t: function (key) {
      return key;
    },
    getLang: function () {
      return "en";
    },
    onChange: function () {}
  };
  var t = i18n.t;

  // Renders a dictionary string that uses `code` and *emphasis* markers as safe HTML.
  function richText(str) {
    var escaped = String(str)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;");
    return escaped
      .replace(/`([^`]+)`/g, "<code>$1</code>")
      .replace(/\*([^*]+)\*/g, "<em>$1</em>");
  }

  // 1. Theme Toggle (Dark #0D1117 <-> Plan 9 Acme Parchment #F6F5EE)
  var root = document.documentElement;
  var themeBtn = document.getElementById("theme-toggle");
  var themeName = document.getElementById("theme-label-name");
  var brandLogo = document.getElementById("brand-logo");
  var heroBanner = document.getElementById("hero-banner-img");
  var currentTheme = "dark";

  function renderThemeLabel() {
    if (themeName) themeName.textContent = t(currentTheme === "acme" ? "theme.acme" : "theme.dark");
  }

  function applyTheme(theme) {
    currentTheme = theme === "acme" ? "acme" : "dark";
    if (currentTheme === "acme") {
      root.setAttribute("data-theme", "acme");
      if (brandLogo) brandLogo.setAttribute("href", "assets/mochi_mark_light.png");
      if (heroBanner) {
        heroBanner.src = "assets/art/mochi_hero_banner_light.jpg";
        heroBanner.setAttribute("data-full", "assets/art/mochi_hero_banner_light.jpg");
      }
    } else {
      root.removeAttribute("data-theme");
      if (brandLogo) brandLogo.setAttribute("href", "assets/mochi_mark_dark.png");
      if (heroBanner) {
        heroBanner.src = "assets/art/mochi_hero_banner.jpg";
        heroBanner.setAttribute("data-full", "assets/art/mochi_hero_banner.jpg");
      }
    }
    renderThemeLabel();
  }

  try {
    applyTheme(localStorage.getItem("klastos-theme") === "acme" ? "acme" : "dark");
  } catch (_) {
    applyTheme("dark");
  }

  if (themeBtn) {
    themeBtn.addEventListener("click", function () {
      var next = currentTheme === "acme" ? "dark" : "acme";
      applyTheme(next);
      try {
        localStorage.setItem("klastos-theme", next);
      } catch (_) {}
    });
  }

  // 2. Mobile navigation drawer (hamburger button is only visible below 960px)
  var header = document.getElementById("site-header");
  var menuBtn = document.getElementById("menu-toggle");
  var navLinks = document.getElementById("nav-links");

  function setMenuOpen(open) {
    if (!header || !menuBtn) return;
    header.classList.toggle("nav-open", open);
    menuBtn.setAttribute("aria-expanded", open ? "true" : "false");
    menuBtn.setAttribute("aria-label", t(open ? "nav.menuClose" : "nav.menuOpen"));
  }

  if (menuBtn) {
    setMenuOpen(false);
    menuBtn.addEventListener("click", function () {
      setMenuOpen(!header.classList.contains("nav-open"));
    });
  }
  if (navLinks) {
    navLinks.addEventListener("click", function (e) {
      if (e.target && e.target.closest && e.target.closest("a")) setMenuOpen(false);
    });
  }
  if (window.matchMedia) {
    var desktopQuery = window.matchMedia("(min-width: 960px)");
    var onViewportChange = function (e) {
      if (e.matches) setMenuOpen(false);
    };
    if (desktopQuery.addEventListener) desktopQuery.addEventListener("change", onViewportChange);
    else if (desktopQuery.addListener) desktopQuery.addListener(onViewportChange);
  }

  // 3. Live QEMU Framebuffer Screenshot Tabs (text comes from the "shot.<key>.*" dictionary entries)
  var SHOT_IMAGES = {
    tiling: "assets/screenshots/desktop_tiling.png",
    splash: "assets/screenshots/boot_splash.png",
    klastfetch: "assets/screenshots/klastfetch.png",
    top: "assets/screenshots/live_top_tui.png"
  };

  var tabBtns = document.querySelectorAll("[data-shot]");
  var shotImg = document.getElementById("showcase-img");
  var shotTitle = document.getElementById("showcase-title");
  var shotDesc = document.getElementById("showcase-desc");
  var shotBullets = document.getElementById("showcase-bullets");
  var activeShot = "tiling";

  function renderShot(key) {
    if (!SHOT_IMAGES[key]) return;
    activeShot = key;
    var prefix = "shot." + key + ".";

    tabBtns.forEach(function (b) {
      var selected = b.getAttribute("data-shot") === key;
      b.classList.toggle("active", selected);
      b.setAttribute("aria-selected", selected ? "true" : "false");
    });

    if (shotImg) {
      if (shotImg.getAttribute("src") !== SHOT_IMAGES[key]) shotImg.src = SHOT_IMAGES[key];
      shotImg.alt = t(prefix + "alt");
    }
    if (shotTitle) shotTitle.innerHTML = richText(t(prefix + "title"));
    if (shotDesc) shotDesc.innerHTML = richText(t(prefix + "desc"));
    if (shotBullets) {
      shotBullets.innerHTML = "";
      ["b1", "b2", "b3"].forEach(function (b) {
        var li = document.createElement("li");
        li.innerHTML = richText(t(prefix + b));
        shotBullets.appendChild(li);
      });
    }
  }

  tabBtns.forEach(function (btn) {
    btn.addEventListener("click", function () {
      renderShot(btn.getAttribute("data-shot"));
    });
  });
  renderShot(activeShot);

  // 4. Click-to-Zoom Lightbox for Screenshots & Wallpapers
  var lightbox = document.getElementById("lightbox");
  var lightboxImg = document.getElementById("lightbox-img");
  var lightboxClose = document.getElementById("lightbox-close");

  document.querySelectorAll("[data-zoomable]").forEach(function (img) {
    img.addEventListener("click", function () {
      if (!lightbox || !lightboxImg) return;
      lightboxImg.src = img.getAttribute("data-full") || img.src;
      lightboxImg.alt = img.alt || t("lightbox.imgAlt");
      lightbox.classList.add("open");
    });
  });

  function closeLightbox() {
    if (lightbox) lightbox.classList.remove("open");
  }

  if (lightboxClose) lightboxClose.addEventListener("click", closeLightbox);
  if (lightbox) {
    lightbox.addEventListener("click", function (e) {
      if (e.target === lightbox) closeLightbox();
    });
  }
  document.addEventListener("keydown", function (e) {
    if (e.key === "Escape") {
      closeLightbox();
      setMenuOpen(false);
    }
  });

  // 5. Interactive KlastOS Actor Shell Mini-Simulator
  // Command output mirrors the real KlastOS shell, which prints English, so it is not translated.
  var REPL_RESPONSES = {
    help: [
      "KlastOS v0.1.0 \"Mochi\" — Actor Shell Commands:",
      "  welcome             Open Quick-Start Cheat-Sheet Guide (Alt+... & CLI)",
      "  klastfetch          Display 96x96 Mochi badge & live system telemetry",
      "  ps                  Inspect active actors, states, queues & heap share",
      "  games               List built-in Arcade classics & /highscores.txt",
      "  fw status           Check CYW43430/43436 SDIO firmware streaming state",
      "  ls                  List files on FAT32 SD/EMMC volume (StorageActor)",
      "  net status          Inspect smoltcp IPv4, DNS, TLS 1.3 & BCM283x TRNG",
      "  edit /welcome.txt   Open modal KlastEditActor with Plan 9 Acme tag bar",
      "  klast /bookmarks.md Open native KlastBrowserActor (klast-core) reader",
      "  shutdown            Flush FAT32 SD card & park CPU for safe power-off",
      "  clear               Clear terminal output"
    ].join("\n"),
    games: [
      "KlastOS Classic Arcade Suite (40 Hz ArcadeActor | /highscores.txt):",
      "  snake    [High:  140]  Nokia-style grid Snake (Tab: walls, C: LCD green)",
      "  tetris   [High: 2400]  10x20 Falling Tetrominoes (Space: rot, Enter: drop)",
      "  pong     [High:   11]  1P vs Smart AI or 2P Local (M: 1P/2P, Tab: AI tier)",
      "  batty    [High: 1850]  Arkanoid Brick-Breaker (multi-hit bricks, 4 stages)"
    ].join("\n"),
    snake:
      "[KlastWM] spawned Window #4 ('KlastArcade — SNAKE') via klastwm-core Master-Stack layout (56:44)",
    tetris:
      "[KlastWM] spawned Window #4 ('KlastArcade — TETRIS') via klastwm-core Master-Stack layout (56:44)",
    pong:
      "[KlastWM] spawned Window #4 ('KlastArcade — PONG') via klastwm-core Master-Stack layout (56:44)",
    batty:
      "[KlastWM] spawned Window #4 ('KlastArcade — BATTY') via klastwm-core Master-Stack layout (56:44)",
    welcome: [
      "╔════════════════════════════════════════════════════════════════════╗",
      "║  (=^.^=)  Welcome to KlastOS v0.1.0 \"Mochi\"!  (Mascot: Mochi)      ║",
      "╠─ Navigating KlastWM (Tiling Window Manager) ───────────────────────╣",
      "║  Alt + Enter               Open a new terminal window              ║",
      "║  Alt + Tab                 Switch focus to next window  (Ctrl+N)   ║",
      "║  Alt + M                   Toggle full-screen Monocle   (Ctrl+T)   ║",
      "║  Alt + Q                   Close the active window                 ║",
      "╠─ Essential Terminal Commands ──────────────────────────────────────╣",
      "║  ls / cat <file>           List files and read documents           ║",
      "║  edit <file.ks>            Open the KlastEdit text editor          ║",
      "║  run /examples/en/hello.ks Run a KlastScript program               ║",
      "║  games / help              Built-in arcade games or CLI commands   ║",
      "╠─ Safe Power-Off ───────────────────────────────────────────────────╣",
      "║  shutdown (or Alt+Shift+Q) Flush SD card data & safe power-off     ║",
      "╚════════════════════════════════════════════════════════════════════╝"
    ].join("\n"),
    shutdown:
      "[shutdown] Stopping active actors and syncing FAT32 microSD card...\n[shutdown] SD card synced. It is now safe to unplug your Raspberry Pi.",
    klastfetch: [
      "   /\\___/\\     klast@klastos",
      "  /  o o  \\    ────────────────────────────────────────",
      " ( == ^ == )   OS       : KlastOS (v0.1.0 \"Mochi\")",
      "  )  (o)  (    Mascot   : Mochi",
      " (         )   Arch     : AArch64 (64-bit ARMv8-A)",
      "( (  ) (  ) )  Board    : Raspberry Pi Zero 2 W / 3B+ (BCM2837)",
      "(__(__)___(__) Display  : 1024x768 FB (KlastWM 1010x707 win)",
      "    MOCHI      Uptime   : 00:00:04.128 (1000000 Hz)",
      "   klastOS     Actors   : 8 active (1842 turns, 1910 msgs)",
      "               Memory   : 571.1 KiB / 16.0 MiB (3.4%)"
    ].join("\n"),
    ps: [
      "ID       NAME         STATE   QUEUED  PROCESSED    HEAP",
      "─────────────────────────────────────────────────────────",
      "actor#0  telemetry    WAIT         0        118   5.1 KiB",
      "actor#1  storage      WAIT         0        319   5.5 KiB",
      "actor#2  wifi-fw      READY        0        226 449.5 KiB",
      "actor#3  net          WAIT         0        113  76.8 KiB",
      "actor#4  compositor   READY        0        292  23.8 KiB",
      "actor#5  shell        RUN          0        198  12.0 KiB",
      "actor#6  edit         WAIT         0        114   6.0 KiB",
      "actor#7  klast        WAIT         0         83  16.7 KiB"
    ].join("\n"),
    "fw status": [
      "CYW43 Boot Firmware Sequencer (wifi-fw <-> StorageActor::ReadBlob):",
      "  Hardware Profile : CYW43436 / SYN43436 (Pi Zero 2 W)",
      "  Lifecycle State  : Ready",
      "  Firmware Blob    : /firmware/brcmfmac43436-sdio.bin (458752 B, 224 chunks, CRC32 OK)",
      "  NVRAM Config     : /firmware/brcmfmac43436-sdio.txt (1471 B, CRC32 OK)"
    ].join("\n"),
    ls: [
      "drwxr-xr-x         0  2026-12-13 07:31  firmware/",
      "drwxr-xr-x         0  2026-12-13 07:31  examples/",
      "drwxr-xr-x         0  2026-12-13 07:31  manual/",
      "drwxr-xr-x         0  2026-12-13 07:31  os-manual/",
      "drwxr-xr-x         0  2026-12-13 07:31  bookmarks/",
      "-rw-r--r--      1942  2026-12-13 07:31  welcome.txt",
      "-rw-r--r--      1890  2026-12-13 07:31  bookmarks.md",
      "-rw-r--r--        76  2026-12-13 07:31  highscores.txt"
    ].join("\n"),
    "net status": [
      "NetActor (smoltcp 0.12 + embedded-tls 0.17 TLS 1.3):",
      "  Transport : SLIP-over-UART1 (115200 8N1) / Virtual Gateway",
      "  IPv4      : 10.0.2.15/24 (gw 10.0.2.2, dns 10.0.2.3)",
      "  Entropy   : BCM2837 Hardware TRNG (CryptoRng online)",
      "  TLS 1.3   : AES-128-GCM-SHA256 / P-256 ECDHE ready"
    ].join("\n"),
    "edit /welcome.txt":
      "[KlastWM] spawned Window #2 ('KlastEdit - /welcome.txt') with Plan 9 Acme tag bar [ Save | Reload | Exec | Close ]",
    "klast /bookmarks.md":
      "[KlastWM] spawned Window #3 ('klast - KlastOS Browser Bookmarks') — 5 indexed links, 0 trackers permitted"
  };

  var replOut = document.getElementById("repl-output");
  var replForm = document.getElementById("repl-form");
  var replIn = document.getElementById("repl-input");

  function runReplCommand(raw) {
    if (!replOut) return;
    var cmd = raw.trim();
    if (!cmd) return;
    if (cmd === "clear") {
      replOut.textContent = t("repl.cleared") + "\n";
      return;
    }
    var resp = REPL_RESPONSES[cmd] || t("repl.unknown", { cmd: cmd });
    replOut.textContent += "\nklastos> " + cmd + "\n" + resp + "\n";
    replOut.scrollTop = replOut.scrollHeight;
  }

  document.querySelectorAll("[data-cmd]").forEach(function (chip) {
    chip.addEventListener("click", function () {
      var cmd = chip.getAttribute("data-cmd");
      if (cmd) runReplCommand(cmd);
    });
  });

  if (replForm && replIn) {
    replForm.addEventListener("submit", function (e) {
      e.preventDefault();
      runReplCommand(replIn.value);
      replIn.value = "";
    });
  }

  // 6. One-Click Copy Buttons for Quick Start Snippets
  document.querySelectorAll("[data-copy-target]").forEach(function (btn) {
    btn.addEventListener("click", function () {
      var id = btn.getAttribute("data-copy-target");
      var el = id ? document.getElementById(id) : null;
      if (!el || !navigator.clipboard) return;
      navigator.clipboard.writeText(el.textContent.trim()).then(function () {
        btn.textContent = t("qs.copied");
        setTimeout(function () {
          btn.textContent = t("qs.copy");
        }, 1400);
      });
    });
  });

  var l0 = i18n.getLang(), wt;
  i18n.onChange(function (lang) {
    renderThemeLabel();
    renderShot(activeShot);
    if (header) setMenuOpen(header.classList.contains("nav-open"));
    if (lang !== l0) {
      root.classList.remove("mwk"); void root.offsetWidth; root.classList.add("mwk");
      clearTimeout(wt); wt = setTimeout(function(){root.classList.remove("mwk");}, 610);
    }
    l0 = lang;
  });
})();
