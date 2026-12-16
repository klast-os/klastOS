#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 KlastOS Contributors
"""
Pure-Python MBR + FAT32 SD card image generator for KlastOS (`sd.img`).

Generates a standard 64 MiB (power-of-two for QEMU `-sd`) MBR-partitioned FAT32
disk image pre-populated with VFAT Long File Name (LFN) + 8.3 entries for:
  - `/welcome.txt`
  - `/bookmarks.md`
  - `/examples/en/` and `/examples/ro/` (localized KlastScript `.ks` sample programs from
    `./examples/en/` and `./examples/ro/`)
  - `/manual/` (Bilingual KlastScript textbook chapters from `./docs/manual/`)
  - `/os-manual/` (English & Romanian KlastOS System Architecture & User Manual from `./docs/os-manual/`)
  - `/firmware/` (including `/firmware/README.txt` and any CYW43 firmware/NVRAM
    blobs staged in `./firmware/` by `make fetch-firmware`, such as
    `brcmfmac43430-sdio.bin`, `brcmfmac43430-sdio.txt`, `brcmfmac43436-sdio.bin`,
    and `brcmfmac43436-sdio.txt`).

Compatible with `embedded-sdmmc` inside KlastOS (`StorageActor`), QEMU (`-sd sd.img`),
and macOS / Linux / Windows SD card mounts without requiring root or external tools.
"""

from __future__ import annotations

import argparse
import math
import os
import struct
import zlib
from pathlib import Path

SECTOR_SIZE = 512
TOTAL_BYTES = 64 * 1024 * 1024  # 64 MiB (exact power of 2 required by QEMU sd-card)
TOTAL_SECTORS = TOTAL_BYTES // SECTOR_SIZE  # 131,072 sectors

PART_LBA_START = 2048  # 1 MiB alignment
PART_SECTORS = TOTAL_SECTORS - PART_LBA_START  # 129,024 sectors
RESERVED_SECTORS = 32
NUM_FATS = 2
SEC_PER_CLUS = 1  # -> 126,976 data clusters (>= 65,525 required by FAT32 spec)
FAT_SECTORS = 1008
ROOT_CLUSTER = 2

WELCOME_TXT = """\
============================================================
  Welcome to KlastOS Persistent FAT32 Storage (Milestone 5+)
============================================================

This file lives on a standard MBR + FAT32 microSD volume
managed exclusively by `StorageActor` via typed actor IPC.

Architecture highlights:
  * Hardware Driver : BCM283x Arasan EMMC/SDHC (`crates/bcm283x/src/emmc.rs`)
  * HAL Trait       : `klastos_hal::BlockDevice` (`#![forbid(unsafe_code)]`)
  * Filesystem      : Pure `#![no_std]` FAT32 (`embedded-sdmmc` + VFAT LFN)
  * Firmware Loader : Non-blocking chunked `StorageCmd::ReadBlob` (`/firmware/`)

Try these shell commands (or press Enter/Space/Esc on first boot to dismiss the Welcome Guide):
  welcome                    (or 'guide' — re-open the Quick-Start Cheat-Sheet window anytime)
  ai story "Mochi found a glowing"
  ai code "func blink"       (or press Ctrl+Space inside 'edit /my_app.ks' for inline AI code!)
  ai bench                   (Cycle 4: benchmark Scalar Rust vs. 256-bit RISC-V RVV 1.0!)
  ai bigram Mochi            (Cycle 1: cooperative character-level Markov token streaming)
  ai info /models/mochi_stories.klastai
  hexdump /models/nano_mochi.klastai 64
  klast /ai-manual/index.md
  ls /os-manual
  klast /os-manual/index.md
  ls /manual/en
  klast /manual/en/01_story_and_basics.md
  klast /manual/en/02_logic_functions_lists.md
  klast /manual/en/03_math_and_geometry.md
  klast /manual/en/04_electronics_and_gpio.md
  klast /manual/ro/04_electronics_and_gpio.md
  ls /examples/en
  run /examples/en/hello.ks
  run /examples/en/morse_sos.ks
  run /examples/en/traffic_light.ks
  run /examples/en/button_game.ks
  run /examples/en/led_bar.ks
  run /examples/en/servo_gate.ks
  run /examples/en/weather_station.ks
  run /examples/en/music_box.ks
  run /examples/en/ultrasonic_radar.ks
  run /examples/en/room_alarm.ks
  run /examples/en/smart_lamp.ks
  run /examples/en/pocket_oled.ks
  games
  snake
  tetris
  pong
  batty
  run /examples/en/greet.ks
  run /examples/en/guess_number.ks
  run /examples/en/riddles.ks
  run /examples/en/geometry.ks
  run /examples/en/dice.ks
  run /examples/en/blink.ks
  run /examples/en/canvas.ks
  ls /examples/ro
  run /examples/ro/salut.ks
  run /examples/ro/sos_morse.ks
  run /examples/ro/semafor.ks
  run /examples/ro/joc_buton.ks
  run /examples/ro/bara_led.ks
  run /examples/ro/bariera_servo.ks
  run /examples/ro/statie_meteo.ks
  run /examples/ro/cutiuta_muzicala.ks
  run /examples/ro/radar_ultrasonic.ks
  run /examples/ro/alarma_camera.ks
  run /examples/ro/lampa_automata.ks
  run /examples/ro/consola_oled.ks
  run /examples/ro/bun_venit.ks
  run /examples/ro/ghiceste_numarul.ks
  run /examples/ro/ghicitori.ks
  run /examples/ro/geometrie.ks
  run /examples/ro/zaruri.ks
  run /examples/ro/led_intermitent.ks
  run /examples/ro/panza.ks
  repl
  gpio status
  edit welcome.txt
  klast
  ps
  top
  shutdown                   (or Alt+Shift+Q — flush FAT32 SD card & park CPU before unplugging!)
"""

BOOKMARKS_MD = """\
# KlastOS Browser Bookmarks

Welcome to `KlastBrowserActor` — a pure `#![no_std]` distraction-free HTML & Markdown reader.

> Privacy rewriter active: `utm_*`, `fbclid`, and `gclid` trackers are stripped automatically, and bloated sites rewrite to lightweight frontends!

## KlastOS System Architecture & User Manual (Volume I — EN / RO)

- [KlastOS System Manual Hub (English & Romanian)](/os-manual/index.md)
- [Starter How-To: First 10 Minutes in KlastOS & Installation (EN)](/os-manual/en/02_hardware_boot_and_install.md)
- [Ghid Practic de Început: Primele 10 Minute în KlastOS (RO)](/os-manual/ro/02_hardware_boot_and_install.md)
- [KlastWM, KlastEdit & Classic Arcade Games Suite (EN)](/os-manual/en/04_klastwm_and_graphical_apps.md)
- [Preface & History of Actor Operating Systems (EN)](/os-manual/en/00_preface_and_history.md)
- [Prefață și Istoria Sistemelor Bazate pe Actori (RO)](/os-manual/ro/00_preface_and_history.md)

## KlastScript & Mochi Bilingual Manual (Volume II — EN / RO)

- [Part 1 (EN): Stories, Pioneers, KlastWM, Files & Basics](/manual/en/01_story_and_basics.md)
- [Part 2 (EN): Decisions, Loops, Functions & Lists](/manual/en/02_logic_functions_lists.md)
- [Part 3 (EN): Visual Math, Plane Geometry & Dice Lab](/manual/en/03_math_and_geometry.md)
- [Part 4 (EN): Electronics, Breadboards, Sensors, Radar & OLED](/manual/en/04_electronics_and_gpio.md)
- [Partea 1 (RO): Povești, Pionieri, KlastWM, Fișiere și Baze](/manual/ro/01_story_and_basics.md)
- [Partea a 2-a (RO): Decizii, Bucle, Funcții și Liste](/manual/ro/02_logic_functions_lists.md)
- [Partea a 3-a (RO): Matematică Vizuală, Geometrie și Zaruri](/manual/ro/03_math_and_geometry.md)
- [Partea a 4-a (RO): Electronică, Breadboard-uri, Senzori, Radar și OLED](/manual/ro/04_electronics_and_gpio.md)

## Saved Endpoints

- [KlastOS Local HTTP Portal](http://klastos.host/?utm_source=bookmarks&fbclid=stripme)
- [KlastOS Local TLS 1.3 Portal](https://klastos.host/?utm_medium=bookmarks&gclid=stripme)
- [Wikipedia: Microkernel](https://en.wikipedia.org/wiki/Microkernel?utm_campaign=klast&fbclid=12345)
- [Reddit: OS Development](https://www.reddit.com/r/osdev?utm_source=klast&gclid=99999)
- [Local FAT32 Welcome Guide](/welcome.txt)

## Keyboard Controls

```
j / k / PgUp / PgDn : Scroll viewport
g <num> + Enter     : Follow numbered link [1], [2], ...
b                   : Back in navigation history
s                   : Export current page as Markdown to /bookmarks/
q                   : Close KlastBrowser window
```
"""

HIGHSCORES_TXT = """\
# KlastOS Arcade Persistent High Scores
snake=0
tetris=0
pong=0
batty=0
"""

FIRMWARE_README_TXT = """\
KlastOS /firmware/ Directory (Milestone 7 CYW43 Wi-Fi Preparation)
==================================================================

Place redistributable Cypress/Broadcom SDIO Wi-Fi blobs here (or run
`make fetch-firmware` on the host machine before booting):

  * Raspberry Pi Zero W (BCM2835 + CYW43430 / BCM43438):
      /firmware/brcmfmac43430-sdio.bin
      /firmware/brcmfmac43430-sdio.txt

  * Raspberry Pi Zero 2 W (BCM2837 + CYW43436 / SYN43436):
      /firmware/brcmfmac43436-sdio.bin
      /firmware/brcmfmac43436-sdio.txt

At boot, `WifiBootstrapActor` starts in `WaitingForFirmware` (`FW_WT`) and
streams these blobs cooperatively via `StorageCmd::ReadBlob` (`2 KiB` chunks)
without blocking UART or `CompositorActor`, transitioning to `Ready` once
CRC-32 verification completes. Run `fw status` or `fw reload` in the shell.
"""


def fat_checksum(short_11: bytes) -> int:
    assert len(short_11) == 11
    chk = 0
    for b in short_11:
        chk = (((chk & 1) << 7) + (chk >> 1) + b) & 0xFF
    return chk


def encode_fat_datetime(
    year: int = 2026, month: int = 12, day: int = 8, hour: int = 7, minute: 20 = 20, second: int = 0
) -> tuple[int, int]:
    fat_date = ((year - 1980) << 9) | (month << 5) | day
    fat_time = (hour << 11) | (minute << 5) | (second // 2)
    return fat_date, fat_time


def derive_short_11(long_name: str, used: set[bytes]) -> bytes:
    """Derives a unique collision-free MS-DOS 8.3 11-byte name for `long_name`."""
    if "." in long_name and not long_name.startswith("."):
        raw_base, raw_ext = long_name.rsplit(".", 1)
    else:
        raw_base, raw_ext = long_name, ""

    def clean(s: str, limit: int) -> str:
        out = []
        for ch in s.upper():
            if len(out) >= limit:
                break
            if ch.isalnum() or ch in ("_", "-", "$", "~", "!"):
                out.append(ch)
            elif ch not in (" ", "."):
                out.append("_")
        return "".join(out)

    ext3 = clean(raw_ext, 3).ljust(3, " ")
    exact_ok = (
        1 <= len(raw_base) <= 8
        and len(raw_ext) <= 3
        and "." not in raw_base
        and clean(raw_base, 8) == raw_base.upper()
        and clean(raw_ext, 3) == raw_ext.upper()
    )
    if exact_ok:
        cand = (raw_base.upper().ljust(8, " ") + ext3).encode("ascii")
        if cand not in used:
            used.add(cand)
            return cand

    prefix = clean(raw_base, 6) or "FILE"
    for idx in range(1, 1000):
        suffix = f"~{idx}"
        base_part = (prefix[: 8 - len(suffix)] + suffix).ljust(8, " ")
        cand = (base_part + ext3).encode("ascii")
        if cand not in used:
            used.add(cand)
            return cand
    raise RuntimeError(f"Could not allocate 8.3 short filename for {long_name!r}")


def build_dot_entry(name_11: bytes, first_cluster: int) -> bytes:
    assert len(name_11) == 11
    fat_date, fat_time = encode_fat_datetime()
    clus_hi = (first_cluster >> 16) & 0xFFFF
    clus_lo = first_cluster & 0xFFFF
    sfn = bytearray(32)
    sfn[0:11] = name_11
    sfn[11] = 0x10  # ATTR_DIRECTORY
    struct.pack_into("<H", sfn, 14, fat_time)
    struct.pack_into("<H", sfn, 16, fat_date)
    struct.pack_into("<H", sfn, 18, fat_date)
    struct.pack_into("<H", sfn, 20, clus_hi)
    struct.pack_into("<H", sfn, 22, fat_time)
    struct.pack_into("<H", sfn, 24, fat_date)
    struct.pack_into("<H", sfn, 26, clus_lo)
    struct.pack_into("<I", sfn, 28, 0)
    return bytes(sfn)


def build_lfn_and_sfn_entries(
    long_name: str, short_11: bytes, first_cluster: int, size_bytes: int, is_dir: bool = False
) -> bytes:
    """Builds VFAT LFN 32-byte directory slots followed by the 32-byte 8.3 entry."""
    chk = fat_checksum(short_11)
    utf16_chars = [ord(c) for c in long_name]

    padded = list(utf16_chars)
    if len(padded) % 13 != 0:
        padded.append(0x0000)
        while len(padded) % 13 != 0:
            padded.append(0xFFFF)
    elif len(padded) == 0:
        padded = [0x0000] + [0xFFFF] * 12

    num_slots = len(padded) // 13
    entries = bytearray()

    for slot_idx in range(num_slots, 0, -1):
        chunk = padded[(slot_idx - 1) * 13 : slot_idx * 13]
        seq = slot_idx | (0x40 if slot_idx == num_slots else 0x00)
        slot = bytearray(32)
        slot[0] = seq
        struct.pack_into("<5H", slot, 1, *chunk[0:5])
        slot[11] = 0x0F  # ATTR_LONG_NAME
        slot[12] = 0x00  # LDIR_Type
        slot[13] = chk
        struct.pack_into("<6H", slot, 14, *chunk[5:11])
        struct.pack_into("<H", slot, 26, 0)  # LDIR_FstClusLO must be 0
        struct.pack_into("<2H", slot, 28, *chunk[11:13])
        entries.extend(slot)

    fat_date, fat_time = encode_fat_datetime()
    attr = 0x10 if is_dir else 0x20
    clus_hi = (first_cluster >> 16) & 0xFFFF
    clus_lo = first_cluster & 0xFFFF

    sfn = bytearray(32)
    sfn[0:11] = short_11
    sfn[11] = attr
    struct.pack_into("<H", sfn, 14, fat_time)
    struct.pack_into("<H", sfn, 16, fat_date)
    struct.pack_into("<H", sfn, 18, fat_date)
    struct.pack_into("<H", sfn, 20, clus_hi)
    struct.pack_into("<H", sfn, 22, fat_time)
    struct.pack_into("<H", sfn, 24, fat_date)
    struct.pack_into("<H", sfn, 26, clus_lo)
    struct.pack_into("<I", sfn, 28, 0 if is_dir else size_bytes)
    entries.extend(sfn)
    return bytes(entries)


def collect_manual_files(repo_root: Path) -> list[tuple[str, bytes]]:
    manual_dir = repo_root / "docs" / "manual"
    files: dict[str, bytes] = {}
    if manual_dir.is_dir():
        for entry in sorted(manual_dir.iterdir(), key=lambda p: p.name.lower()):
            if entry.name.startswith(".") or not entry.is_file():
                continue
            files[entry.name] = entry.read_bytes()
    return list(files.items())


def collect_dir_files(dir_path: Path) -> list[tuple[str, bytes]]:
    files: dict[str, bytes] = {}
    if dir_path.is_dir():
        for entry in sorted(dir_path.iterdir(), key=lambda p: p.name.lower()):
            if entry.name.startswith(".") or not entry.is_file():
                continue
            files[entry.name] = entry.read_bytes()
    return list(files.items())


def build_demo_klastai_bytes() -> bytes:
    """
    Constructs a valid `KAI1` v1 `.klastai` binary Nano-Transformer model
    (`vocab_size=96, dim=64, hidden_dim=128, n_layers=2, n_heads=4, seq_len=128`,
    88,384 parameters, 94,560 bytes) staged at `/models/nano_mochi.klastai`.
    """
    vocab_size = 96
    dim = 64
    hidden_dim = 128
    n_layers = 2
    n_heads = 4
    seq_len = 128

    out = bytearray()
    out.extend(
        struct.pack(
            "<4sIIIIIII",
            b"KAI1",
            1,
            vocab_size,
            dim,
            hidden_dim,
            n_layers,
            n_heads,
            seq_len,
        )
    )

    ones_row = struct.pack(f"<{dim}f", *([1.0] * dim))
    for _ in range(2 * n_layers + 1):
        out.extend(ones_row)

    def append_q8_matrix(rows: int, cols: int, phase_seed: int) -> None:
        scales: list[float] = []
        q_bytes = bytearray(rows * cols)
        for r in range(rows):
            row_vals = [
                0.25 * math.sin((((r * cols + c) * 17 + phase_seed) % 1024) * 0.012271847)
                for c in range(cols)
            ]
            max_abs = max(abs(v) for v in row_vals)
            if max_abs == 0.0:
                scales.append(0.0)
            else:
                scales.append(max_abs / 127.0)
                inv = 127.0 / max_abs
                base = r * cols
                for c, val in enumerate(row_vals):
                    sv = val * inv
                    q = int(sv + 0.5) if sv >= 0.0 else int(sv - 0.5)
                    q = max(-127, min(127, q))
                    q_bytes[base + c] = q & 0xFF
        out.extend(struct.pack(f"<{rows}f", *scales))
        out.extend(q_bytes)

    append_q8_matrix(vocab_size, dim, 11)
    for layer in range(n_layers):
        bseed = 100 + layer * 97
        append_q8_matrix(dim, dim, bseed + 1)
        append_q8_matrix(dim, dim, bseed + 2)
        append_q8_matrix(dim, dim, bseed + 3)
        append_q8_matrix(dim, dim, bseed + 4)
        append_q8_matrix(hidden_dim, dim, bseed + 5)
        append_q8_matrix(dim, hidden_dim, bseed + 6)
        append_q8_matrix(hidden_dim, dim, bseed + 7)

    out.extend(b"\x01\n")
    for code in range(0x20, 0x7F):
        out.append(1)
        out.append(code)

    return bytes(out)


def collect_firmware_staging_files(firmware_dir: Path | None) -> list[tuple[str, bytes]]:
    files: dict[str, bytes] = {"README.txt": FIRMWARE_README_TXT.encode("utf-8")}
    if firmware_dir is not None and firmware_dir.is_dir():
        for entry in sorted(firmware_dir.iterdir(), key=lambda p: p.name.lower()):
            if entry.name.startswith(".") or not entry.is_file():
                continue
            files[entry.name] = entry.read_bytes()
    return list(files.items())


def build_fat32_image(output_path: Path, firmware_dir: Path | None = None) -> None:
    data_start_sec = PART_LBA_START + RESERVED_SECTORS + NUM_FATS * FAT_SECTORS
    data_sectors = PART_SECTORS - (RESERVED_SECTORS + NUM_FATS * FAT_SECTORS)
    total_clusters = data_sectors // SEC_PER_CLUS
    assert total_clusters >= 65525, f"FAT32 requires >= 65525 clusters, got {total_clusters}"

    clus_bytes = SEC_PER_CLUS * SECTOR_SIZE
    fat_entries: dict[int, int] = {
        0: 0x0FFFFFF8,
        1: 0x0FFFFFFF,
    }
    cluster_payloads: dict[int, bytes] = {}
    next_cluster = 3  # Cluster 2 is reserved as ROOT_CLUSTER start

    def alloc_chain(n_clus: int, fixed_first: int | None = None) -> list[int]:
        nonlocal next_cluster
        assert n_clus >= 1
        if fixed_first is not None:
            chain = [fixed_first]
            if n_clus > 1:
                chain.extend(range(next_cluster, next_cluster + (n_clus - 1)))
                next_cluster += n_clus - 1
        else:
            chain = list(range(next_cluster, next_cluster + n_clus))
            next_cluster += n_clus
        for idx, c in enumerate(chain):
            fat_entries[c] = chain[idx + 1] if idx + 1 < len(chain) else 0x0FFFFFFF
        return chain

    def store_bytes(payload: bytes, min_clusters: int = 0, fixed_first: int | None = None) -> int:
        if not payload and min_clusters == 0:
            return 0
        n_clus = max(min_clusters, (len(payload) + clus_bytes - 1) // clus_bytes, 1)
        chain = alloc_chain(n_clus, fixed_first=fixed_first)
        for idx, clus in enumerate(chain):
            chunk = payload[idx * clus_bytes : (idx + 1) * clus_bytes]
            cluster_payloads[clus] = chunk.ljust(clus_bytes, b"\x00")
        return chain[0]

    # 1. Populate `/firmware/` subdirectory (supports arbitrary multi-cluster dir & blob sizes)
    fw_files = collect_firmware_staging_files(firmware_dir)
    fw_dir_first_clus = alloc_chain(1)[0]  # Reserve first cluster ID for `.` entry

    fw_used_sfn: set[bytes] = set()
    fw_dir_entries = bytearray()
    fw_dir_entries.extend(build_dot_entry(b".          ", fw_dir_first_clus))
    # FAT32 specification: `..` pointing to Root Directory MUST store cluster 0.
    fw_dir_entries.extend(build_dot_entry(b"..         ", 0))

    staged_summary: list[str] = []
    for fname, fbytes in fw_files:
        short_11 = derive_short_11(fname, fw_used_sfn)
        f_clus = store_bytes(fbytes)
        fw_dir_entries.extend(build_lfn_and_sfn_entries(fname, short_11, f_clus, len(fbytes)))
        crc = zlib.crc32(fbytes) & 0xFFFFFFFF
        staged_summary.append(f"/firmware/{fname} ({len(fbytes)} B, crc32=0x{crc:08x})")

    # Store `/firmware/` directory bytes across `1..N` clusters starting at `fw_dir_first_clus`
    fw_n_clus = max(1, (len(fw_dir_entries) + clus_bytes - 1) // clus_bytes)
    fw_dir_chain = [fw_dir_first_clus]
    if fw_n_clus > 1:
        extra = list(range(next_cluster, next_cluster + (fw_n_clus - 1)))
        next_cluster += fw_n_clus - 1
        fw_dir_chain.extend(extra)
    for idx, c in enumerate(fw_dir_chain):
        fat_entries[c] = fw_dir_chain[idx + 1] if idx + 1 < len(fw_dir_chain) else 0x0FFFFFFF
        chunk = bytes(fw_dir_entries[idx * clus_bytes : (idx + 1) * clus_bytes])
        cluster_payloads[c] = chunk.ljust(clus_bytes, b"\x00")

    # 1b. Populate `/examples/` with localized KlastScript programs: `/examples/en/` + `/examples/ro/`
    repo_root = Path(__file__).resolve().parent.parent
    ex_root = repo_root / "examples"
    ex_dir_first_clus = alloc_chain(1)[0]
    ex_used_sfn: set[bytes] = set()
    ex_dir_entries = bytearray()
    ex_dir_entries.extend(build_dot_entry(b".          ", ex_dir_first_clus))
    ex_dir_entries.extend(build_dot_entry(b"..         ", 0))

    ex_total = 0
    for sub_lang in ("en", "ro"):
        sub_files = collect_dir_files(ex_root / sub_lang)
        if not sub_files:
            continue
        sub_first_clus = alloc_chain(1)[0]
        sub_used_sfn: set[bytes] = set()
        sub_entries = bytearray()
        sub_entries.extend(build_dot_entry(b".          ", sub_first_clus))
        # FAT32 rule: `..` inside `/examples/<lang>/` points to the parent `/examples/` cluster.
        sub_entries.extend(build_dot_entry(b"..         ", ex_dir_first_clus))
        for fname, fbytes in sub_files:
            short_11 = derive_short_11(fname, sub_used_sfn)
            f_clus = store_bytes(fbytes)
            sub_entries.extend(build_lfn_and_sfn_entries(fname, short_11, f_clus, len(fbytes)))
            staged_summary.append(f"/examples/{sub_lang}/{fname} ({len(fbytes)} B)")
            ex_total += 1
        store_bytes(bytes(sub_entries), min_clusters=1, fixed_first=sub_first_clus)
        sub_short = derive_short_11(sub_lang, ex_used_sfn)
        ex_dir_entries.extend(
            build_lfn_and_sfn_entries(sub_lang, sub_short, sub_first_clus, 0, is_dir=True)
        )

    store_bytes(bytes(ex_dir_entries), min_clusters=1, fixed_first=ex_dir_first_clus)

    # 1c. Populate `/manual/` tree (`01..03.md` + `/manual/en/*.md` + `/manual/ro/*.md`)
    man_root = repo_root / "docs" / "manual"
    man_files = collect_manual_files(repo_root)
    man_dir_first_clus = alloc_chain(1)[0]
    man_used_sfn: set[bytes] = set()
    man_dir_entries = bytearray()
    man_dir_entries.extend(build_dot_entry(b".          ", man_dir_first_clus))
    man_dir_entries.extend(build_dot_entry(b"..         ", 0))

    for sub_lang in ("en", "ro"):
        sub_files = collect_dir_files(man_root / sub_lang)
        if not sub_files:
            continue
        sub_first_clus = alloc_chain(1)[0]
        sub_used_sfn: set[bytes] = set()
        sub_entries = bytearray()
        sub_entries.extend(build_dot_entry(b".          ", sub_first_clus))
        sub_entries.extend(build_dot_entry(b"..         ", man_dir_first_clus))
        for fname, fbytes in sub_files:
            short_11 = derive_short_11(fname, sub_used_sfn)
            f_clus = store_bytes(fbytes)
            sub_entries.extend(build_lfn_and_sfn_entries(fname, short_11, f_clus, len(fbytes)))
            staged_summary.append(f"/manual/{sub_lang}/{fname} ({len(fbytes)} B)")
        store_bytes(bytes(sub_entries), min_clusters=1, fixed_first=sub_first_clus)
        sub_short = derive_short_11(sub_lang, man_used_sfn)
        man_dir_entries.extend(
            build_lfn_and_sfn_entries(sub_lang, sub_short, sub_first_clus, 0, is_dir=True)
        )

    for fname, fbytes in man_files:
        short_11 = derive_short_11(fname, man_used_sfn)
        f_clus = store_bytes(fbytes)
        man_dir_entries.extend(build_lfn_and_sfn_entries(fname, short_11, f_clus, len(fbytes)))
        staged_summary.append(f"/manual/{fname} ({len(fbytes)} B)")

    store_bytes(bytes(man_dir_entries), min_clusters=1, fixed_first=man_dir_first_clus)

    # 1d. Populate `/os-manual/` tree (`index.md` + `/os-manual/en/*.md` + `/os-manual/ro/*.md`)
    os_man_root = repo_root / "docs" / "os-manual"
    os_man_top_files = collect_dir_files(os_man_root)
    os_man_dir_first_clus = alloc_chain(1)[0]
    os_man_used_sfn: set[bytes] = set()
    os_man_dir_entries = bytearray()
    os_man_dir_entries.extend(build_dot_entry(b".          ", os_man_dir_first_clus))
    os_man_dir_entries.extend(build_dot_entry(b"..         ", 0))

    os_man_total_files = 0
    for sub_lang in ("en", "ro"):
        sub_files = collect_dir_files(os_man_root / sub_lang)
        sub_first_clus = alloc_chain(1)[0]
        sub_used_sfn: set[bytes] = set()
        sub_entries = bytearray()
        sub_entries.extend(build_dot_entry(b".          ", sub_first_clus))
        # FAT32 rule: `..` inside `/os-manual/<lang>/` points to parent `/os-manual/` cluster!
        sub_entries.extend(build_dot_entry(b"..         ", os_man_dir_first_clus))

        for fname, fbytes in sub_files:
            short_11 = derive_short_11(fname, sub_used_sfn)
            f_clus = store_bytes(fbytes)
            sub_entries.extend(build_lfn_and_sfn_entries(fname, short_11, f_clus, len(fbytes)))
            staged_summary.append(f"/os-manual/{sub_lang}/{fname} ({len(fbytes)} B)")
            os_man_total_files += 1

        store_bytes(bytes(sub_entries), min_clusters=1, fixed_first=sub_first_clus)
        sub_short = derive_short_11(sub_lang, os_man_used_sfn)
        os_man_dir_entries.extend(
            build_lfn_and_sfn_entries(sub_lang, sub_short, sub_first_clus, 0, is_dir=True)
        )

    for fname, fbytes in os_man_top_files:
        short_11 = derive_short_11(fname, os_man_used_sfn)
        f_clus = store_bytes(fbytes)
        os_man_dir_entries.extend(build_lfn_and_sfn_entries(fname, short_11, f_clus, len(fbytes)))
        staged_summary.append(f"/os-manual/{fname} ({len(fbytes)} B)")
        os_man_total_files += 1

    store_bytes(bytes(os_man_dir_entries), min_clusters=1, fixed_first=os_man_dir_first_clus)

    # 1e. Populate `/ai-manual/` tree (`index.md` + `/ai-manual/en/*.md` + `/ai-manual/ro/*.md`)
    ai_man_root = repo_root / "docs" / "ai-manual"
    ai_man_top_files = collect_dir_files(ai_man_root)
    ai_man_dir_first_clus = alloc_chain(1)[0]
    ai_man_used_sfn: set[bytes] = set()
    ai_man_dir_entries = bytearray()
    ai_man_dir_entries.extend(build_dot_entry(b".          ", ai_man_dir_first_clus))
    ai_man_dir_entries.extend(build_dot_entry(b"..         ", 0))

    ai_man_total_files = 0
    for sub_lang in ("en", "ro"):
        sub_files = collect_dir_files(ai_man_root / sub_lang)
        if not sub_files:
            continue
        sub_first_clus = alloc_chain(1)[0]
        sub_used_sfn: set[bytes] = set()
        sub_entries = bytearray()
        sub_entries.extend(build_dot_entry(b".          ", sub_first_clus))
        sub_entries.extend(build_dot_entry(b"..         ", ai_man_dir_first_clus))

        for fname, fbytes in sub_files:
            short_11 = derive_short_11(fname, sub_used_sfn)
            f_clus = store_bytes(fbytes)
            sub_entries.extend(build_lfn_and_sfn_entries(fname, short_11, f_clus, len(fbytes)))
            staged_summary.append(f"/ai-manual/{sub_lang}/{fname} ({len(fbytes)} B)")
            ai_man_total_files += 1

        store_bytes(bytes(sub_entries), min_clusters=1, fixed_first=sub_first_clus)
        sub_short = derive_short_11(sub_lang, ai_man_used_sfn)
        ai_man_dir_entries.extend(
            build_lfn_and_sfn_entries(sub_lang, sub_short, sub_first_clus, 0, is_dir=True)
        )

    for fname, fbytes in ai_man_top_files:
        short_11 = derive_short_11(fname, ai_man_used_sfn)
        f_clus = store_bytes(fbytes)
        ai_man_dir_entries.extend(build_lfn_and_sfn_entries(fname, short_11, f_clus, len(fbytes)))
        staged_summary.append(f"/ai-manual/{fname} ({len(fbytes)} B)")
        ai_man_total_files += 1

    store_bytes(bytes(ai_man_dir_entries), min_clusters=1, fixed_first=ai_man_dir_first_clus)

    # 1f. Populate `/models/` directory (`/models/nano_mochi.klastai` + any local `./models/*.klastai`)
    models_dir_first_clus = alloc_chain(1)[0]
    models_used_sfn: set[bytes] = set()
    models_dir_entries = bytearray()
    models_dir_entries.extend(build_dot_entry(b".          ", models_dir_first_clus))
    models_dir_entries.extend(build_dot_entry(b"..         ", 0))

    model_blobs: dict[str, bytes] = {"nano_mochi.klastai": build_demo_klastai_bytes()}
    local_models_dir = repo_root / "models"
    if local_models_dir.is_dir():
        for fname, fbytes in collect_dir_files(local_models_dir):
            model_blobs[fname] = fbytes

    for fname, fbytes in sorted(model_blobs.items()):
        short_11 = derive_short_11(fname, models_used_sfn)
        f_clus = store_bytes(fbytes)
        models_dir_entries.extend(build_lfn_and_sfn_entries(fname, short_11, f_clus, len(fbytes)))
        staged_summary.append(f"/models/{fname} ({len(fbytes)} B)")

    store_bytes(bytes(models_dir_entries), min_clusters=1, fixed_first=models_dir_first_clus)

    # 2. Populate Root Directory (`/` @ ROOT_CLUSTER = 2)
    root_used_sfn: set[bytes] = set()
    root_dir_bytes = bytearray()

    fw_short = derive_short_11("firmware", root_used_sfn)
    root_dir_bytes.extend(
        build_lfn_and_sfn_entries("firmware", fw_short, fw_dir_first_clus, 0, is_dir=True)
    )

    ex_short = derive_short_11("examples", root_used_sfn)
    root_dir_bytes.extend(
        build_lfn_and_sfn_entries("examples", ex_short, ex_dir_first_clus, 0, is_dir=True)
    )

    man_short = derive_short_11("manual", root_used_sfn)
    root_dir_bytes.extend(
        build_lfn_and_sfn_entries("manual", man_short, man_dir_first_clus, 0, is_dir=True)
    )

    os_man_short = derive_short_11("os-manual", root_used_sfn)
    root_dir_bytes.extend(
        build_lfn_and_sfn_entries("os-manual", os_man_short, os_man_dir_first_clus, 0, is_dir=True)
    )

    ai_man_short = derive_short_11("ai-manual", root_used_sfn)
    root_dir_bytes.extend(
        build_lfn_and_sfn_entries("ai-manual", ai_man_short, ai_man_dir_first_clus, 0, is_dir=True)
    )

    models_short = derive_short_11("models", root_used_sfn)
    root_dir_bytes.extend(
        build_lfn_and_sfn_entries("models", models_short, models_dir_first_clus, 0, is_dir=True)
    )

    seed_files = [
        ("welcome.txt", WELCOME_TXT.encode("utf-8")),
        ("bookmarks.md", BOOKMARKS_MD.encode("utf-8")),
        ("highscores.txt", HIGHSCORES_TXT.encode("utf-8")),
    ]
    for long_name, raw_bytes in seed_files:
        short_11 = derive_short_11(long_name, root_used_sfn)
        first_clus = store_bytes(raw_bytes)
        root_dir_bytes.extend(
            build_lfn_and_sfn_entries(long_name, short_11, first_clus, len(raw_bytes))
        )

    store_bytes(bytes(root_dir_bytes), min_clusters=1, fixed_first=ROOT_CLUSTER)

    # 3. Construct MBR sector (LBA 0)
    mbr = bytearray(SECTOR_SIZE)
    struct.pack_into("<I", mbr, 440, 0x4B4C5354)  # Disk signature "KLST"
    part_entry = struct.pack(
        "<BBBBBBBBII",
        0x80,
        0x20,
        0x21,
        0x00,
        0x0C,  # Partition type 0x0C = FAT32 LBA
        0xFE,
        0xFF,
        0xFF,
        PART_LBA_START,
        PART_SECTORS,
    )
    mbr[446 : 446 + 16] = part_entry
    mbr[510:512] = b"\x55\xAA"

    # 4. Construct FAT32 VBR / BPB sector
    bpb = bytearray(SECTOR_SIZE)
    bpb[0:3] = b"\xEB\x58\x90"
    bpb[3:11] = b"KLASTOS "
    struct.pack_into("<H", bpb, 11, SECTOR_SIZE)
    bpb[13] = SEC_PER_CLUS
    struct.pack_into("<H", bpb, 14, RESERVED_SECTORS)
    bpb[16] = NUM_FATS
    struct.pack_into("<H", bpb, 17, 0)
    struct.pack_into("<H", bpb, 19, 0)
    bpb[21] = 0xF8
    struct.pack_into("<H", bpb, 22, 0)
    struct.pack_into("<H", bpb, 24, 63)
    struct.pack_into("<H", bpb, 26, 255)
    struct.pack_into("<I", bpb, 28, PART_LBA_START)
    struct.pack_into("<I", bpb, 32, PART_SECTORS)
    struct.pack_into("<I", bpb, 36, FAT_SECTORS)
    struct.pack_into("<H", bpb, 40, 0)
    struct.pack_into("<H", bpb, 42, 0)
    struct.pack_into("<I", bpb, 44, ROOT_CLUSTER)
    struct.pack_into("<H", bpb, 48, 1)
    struct.pack_into("<H", bpb, 50, 6)
    bpb[64] = 0x80
    bpb[66] = 0x29
    struct.pack_into("<I", bpb, 67, 0x20260601)
    bpb[71:82] = b"KLASTOS_SD "
    bpb[82:90] = b"FAT32   "
    bpb[510:512] = b"\x55\xAA"

    # 5. Construct FSInfo sector
    used_clusters = next_cluster - 2
    free_clusters = total_clusters - used_clusters
    fsinfo = bytearray(SECTOR_SIZE)
    struct.pack_into("<I", fsinfo, 0, 0x41615252)
    struct.pack_into("<I", fsinfo, 484, 0x61417272)
    struct.pack_into("<I", fsinfo, 488, free_clusters)
    struct.pack_into("<I", fsinfo, 492, next_cluster)
    struct.pack_into("<I", fsinfo, 508, 0xAA550000)

    # 6. Construct FAT table buffer
    fat_buf = bytearray(FAT_SECTORS * SECTOR_SIZE)
    for clus_idx, val in fat_entries.items():
        struct.pack_into("<I", fat_buf, clus_idx * 4, val)

    # 7. Write 64 MiB image atomically
    output_path.parent.mkdir(parents=True, exist_ok=True)
    tmp_path = output_path.with_suffix(output_path.suffix + ".tmp")
    with open(tmp_path, "wb") as f:
        f.truncate(TOTAL_BYTES)
        f.seek(0)
        f.write(mbr)

        f.seek(PART_LBA_START * SECTOR_SIZE)
        f.write(bpb)
        f.write(fsinfo)
        f.seek((PART_LBA_START + 6) * SECTOR_SIZE)
        f.write(bpb)
        f.write(fsinfo)

        for fat_idx in range(NUM_FATS):
            fat_lba = PART_LBA_START + RESERVED_SECTORS + fat_idx * FAT_SECTORS
            f.seek(fat_lba * SECTOR_SIZE)
            f.write(fat_buf)

        for clus_idx, payload in cluster_payloads.items():
            clus_lba = data_start_sec + (clus_idx - 2) * SEC_PER_CLUS
            f.seek(clus_lba * SECTOR_SIZE)
            f.write(payload)

    os.replace(tmp_path, output_path)
    print(
        f"[mkfat32] Created {output_path} ({TOTAL_BYTES // (1024 * 1024)} MiB MBR+FAT32, "
        f"{total_clusters} clusters, /welcome.txt, /bookmarks.md, "
        f"/models/ [{len(model_blobs)} models], "
        f"/ai-manual/ [{ai_man_total_files} files], "
        f"/os-manual/ [{os_man_total_files} files], "
        f"/manual/ [{len(man_files)} chapters], "
        f"/examples/{{en,ro}}/ [{ex_total} scripts], /firmware/ [{len(fw_files)} files])"
    )
    for item in staged_summary:
        print(f"  + {item}")


def main() -> None:
    parser = argparse.ArgumentParser(description="Generate KlastOS FAT32 SD card image.")
    parser.add_argument("output", nargs="?", default="sd.img", help="Output image path (default: sd.img)")
    parser.add_argument(
        "--firmware-dir",
        default="firmware",
        help="Optional local staging folder copied into /firmware/ on sd.img (default: ./firmware)",
    )
    args = parser.parse_args()
    fw_dir = Path(args.firmware_dir) if args.firmware_dir else None
    build_fat32_image(Path(args.output), fw_dir)


if __name__ == "__main__":
    main()
