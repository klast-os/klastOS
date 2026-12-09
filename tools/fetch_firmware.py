#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 KlastOS Contributors
"""
CYW43 / Broadcom `brcmfmac` SDIO Wi-Fi firmware & NVRAM fetcher for KlastOS (`make fetch-firmware`).

Populates `./firmware/` and rebuilds `sd.img` (`/firmware/`) with the standard
redistributable Raspberry Pi Wi-Fi blobs required for Milestone 7 without
bloating `kernel.img` or `kernel8.img`:

  * Raspberry Pi Zero W (`CYW43430` / `BCM43438`):
      - `brcmfmac43430-sdio.bin`
      - `brcmfmac43430-sdio.txt`
  * Raspberry Pi Zero 2 W (`CYW43436` / `SYN43436`):
      - `brcmfmac43436-sdio.bin`
      - `brcmfmac43436-sdio.txt`

Usage modes:
  1. Copy from local firmware directory (e.g., `/lib/firmware/brcm` or mounted RPi OS SD):
       python3 tools/fetch_firmware.py --from-dir /path/to/brcm
     (or set `KLASTOS_FIRMWARE_SRC=/path/to/brcm make fetch-firmware`)
  2. Download official redistributable blobs from `RPi-Distro/firmware-nonfree`:
       make fetch-firmware
  3. Generate deterministic multi-hundred-KiB test blobs for offline QEMU / CI testing:
       python3 tools/fetch_firmware.py --synthetic
"""

from __future__ import annotations

import argparse
import hashlib
import os
import shutil
import sys
import urllib.error
import urllib.request
import zlib
from pathlib import Path

import mkfat32

MAX_BLOB_BYTES = 512 * 1024

RPI_DISTRO_BASE = (
    "https://raw.githubusercontent.com/RPi-Distro/firmware-nonfree/bookworm/debian/config/brcm80211"
)

# `(target_filename, local_candidate_names, upstream_urls, synthetic_size_bytes)`
FIRMWARE_MANIFEST: list[tuple[str, list[str], list[str], int]] = [
    (
        "brcmfmac43430-sdio.bin",
        [
            "brcmfmac43430-sdio.bin",
            "cyfmac43430-sdio.bin",
        ],
        [
            f"{RPI_DISTRO_BASE}/cypress/cyfmac43430-sdio.bin",
            f"{RPI_DISTRO_BASE}/brcm/brcmfmac43430-sdio.bin",
        ],
        384 * 1024,  # 384 KiB (192 x 2 KiB cooperative chunks)
    ),
    (
        "brcmfmac43430-sdio.txt",
        [
            "brcmfmac43430-sdio.txt",
            "brcmfmac43430-sdio.raspberrypi,model-zero-w.txt",
        ],
        [
            f"{RPI_DISTRO_BASE}/brcm/brcmfmac43430-sdio.txt",
            f"{RPI_DISTRO_BASE}/brcm/brcmfmac43430-sdio.raspberrypi,model-zero-w.txt",
        ],
        1344,
    ),
    (
        "brcmfmac43436-sdio.bin",
        [
            "brcmfmac43436-sdio.bin",
            "brcmfmac43436s-sdio.bin",
        ],
        [
            f"{RPI_DISTRO_BASE}/brcm/brcmfmac43436-sdio.bin",
        ],
        448 * 1024,  # 448 KiB (224 x 2 KiB cooperative chunks, <= 512 KiB limit)
    ),
    (
        "brcmfmac43436-sdio.txt",
        [
            "brcmfmac43436-sdio.txt",
            "brcmfmac43436-sdio.raspberrypi,model-zero-2-w.txt",
        ],
        [
            f"{RPI_DISTRO_BASE}/brcm/brcmfmac43436-sdio.txt",
            f"{RPI_DISTRO_BASE}/brcm/brcmfmac43436-sdio.raspberrypi,model-zero-2-w.txt",
        ],
        1472,
    ),
]


def generate_synthetic_blob(name: str, size_bytes: int) -> bytes:
    if name.endswith(".txt"):
        body = (
            f"# KlastOS Synthetic NVRAM Configuration ({name})\n"
            "manfid=0x2d0\n"
            "prodid=0x0726\n"
            "vendid=0x14e4\n"
            "devid=0x43e2\n"
            "boardtype=0x0726\n"
            "boardrev=0x1101\n"
            "boardnum=22\n"
            "xtalfreq=37400\n"
            "sromrev=11\n"
            "boardflags=0x00404201\n"
            "macaddr=02:4b:4c:53:54:77\n"
            "nocrc=1\n"
        ).encode("ascii")
        if len(body) < size_bytes:
            pad_line = b"# calibration-pad=0123456789abcdef\n"
            while len(body) + len(pad_line) <= size_bytes:
                body += pad_line
        return body[:size_bytes]

    # Deterministic pseudo-random binary firmware payload seeded from filename
    out = bytearray()
    header = f"KLASTOS_SYNTH_FW:{name}:SIZE={size_bytes}\x00".encode("ascii")
    out.extend(header)
    blk_idx = 0
    while len(out) < size_bytes:
        digest = hashlib.sha256(f"{name}:{blk_idx}".encode("ascii")).digest()
        take = min(len(digest), size_bytes - len(out))
        out.extend(digest[:take])
        blk_idx += 1
    return bytes(out)


def copy_from_local_dir(src_dir: Path, dest_dir: Path) -> None:
    if not src_dir.is_dir():
        raise FileNotFoundError(f"Firmware source directory not found: {src_dir}")

    dest_dir.mkdir(parents=True, exist_ok=True)
    for target_name, candidates, _urls, _sz in FIRMWARE_MANIFEST:
        matched: Path | None = None
        for cand in candidates:
            for probe in (src_dir / cand, src_dir / "brcm" / cand, src_dir / "cypress" / cand):
                if probe.is_file():
                    matched = probe
                    break
            if matched is not None:
                break
        if matched is None:
            raise FileNotFoundError(
                f"Could not find {target_name} (tried {candidates}) inside {src_dir}"
            )
        payload = matched.read_bytes()
        if len(payload) > MAX_BLOB_BYTES:
            print(
                f"[fetch-firmware] WARNING: {target_name} is {len(payload)} B (> 512 KiB ReadBlob cap)",
                file=sys.stderr,
            )
        dst = dest_dir / target_name
        dst.write_bytes(payload)
        crc = zlib.crc32(payload) & 0xFFFFFFFF
        print(f"[fetch-firmware] Copied {matched} -> {dst} ({len(payload)} B, crc32=0x{crc:08x})")


def download_upstream(dest_dir: Path, timeout_sec: float = 20.0) -> None:
    dest_dir.mkdir(parents=True, exist_ok=True)
    headers = {"User-Agent": "KlastOS-FirmwareFetcher/0.6"}
    for target_name, _candidates, urls, _sz in FIRMWARE_MANIFEST:
        last_err: Exception | None = None
        payload: bytes | None = None
        used_url = ""
        for url in urls:
            req = urllib.request.Request(url, headers=headers)
            try:
                with urllib.request.urlopen(req, timeout=timeout_sec) as resp:
                    if resp.status == 200:
                        payload = resp.read()
                        used_url = url
                        break
            except (urllib.error.URLError, TimeoutError, OSError) as exc:
                last_err = exc
        if payload is None or len(payload) == 0:
            raise RuntimeError(
                f"Failed to download {target_name} from RPi-Distro/firmware-nonfree ({last_err}).\n"
                f"Tip: Pass KLASTOS_FIRMWARE_SRC=/path/to/local/firmware or --synthetic for offline tests."
            )
        dst = dest_dir / target_name
        dst.write_bytes(payload)
        crc = zlib.crc32(payload) & 0xFFFFFFFF
        print(f"[fetch-firmware] Downloaded {target_name} ({len(payload)} B, crc32=0x{crc:08x}) <- {used_url}")


def write_synthetic(dest_dir: Path) -> None:
    dest_dir.mkdir(parents=True, exist_ok=True)
    for target_name, _cands, _urls, sz in FIRMWARE_MANIFEST:
        payload = generate_synthetic_blob(target_name, sz)
        dst = dest_dir / target_name
        dst.write_bytes(payload)
        crc = zlib.crc32(payload) & 0xFFFFFFFF
        print(f"[fetch-firmware] Generated synthetic {dst} ({len(payload)} B, crc32=0x{crc:08x})")


def main() -> None:
    parser = argparse.ArgumentParser(
        description="Populate ./firmware/ and /firmware/ on sd.img with CYW43430/CYW43436 blobs."
    )
    parser.add_argument(
        "--dest-dir",
        default="firmware",
        help="Staging folder for firmware blobs (default: ./firmware)",
    )
    parser.add_argument(
        "--sd-img",
        default="sd.img",
        help="FAT32 SD card image to update with /firmware/ blobs (default: sd.img)",
    )
    parser.add_argument(
        "--from-dir",
        default=os.environ.get("KLASTOS_FIRMWARE_SRC", ""),
        help="Copy firmware blobs from a local directory instead of downloading",
    )
    parser.add_argument(
        "--synthetic",
        action="store_true",
        help="Generate deterministic synthetic 384 KiB / 448 KiB firmware & NVRAM blobs (offline test mode)",
    )
    parser.add_argument(
        "--no-sd-rebuild",
        action="store_true",
        help="Stage files into --dest-dir without regenerating --sd-img",
    )
    args = parser.parse_args()

    dest_dir = Path(args.dest_dir)
    if args.synthetic:
        write_synthetic(dest_dir)
    elif args.from_dir:
        copy_from_local_dir(Path(args.from_dir), dest_dir)
    else:
        download_upstream(dest_dir)

    if not args.no_sd_rebuild:
        mkfat32.build_fat32_image(Path(args.sd_img), dest_dir)


if __name__ == "__main__":
    main()
