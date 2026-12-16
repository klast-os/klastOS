#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 KlastOS Contributors
"""
Prepares 300 DPI monochrome/grayscale raster artwork and pure-vector SVG geometry
diagrams under `dist/print/assets/` for the Blurb 6x9 in (152.4 x 228.6 mm) print
editions of the KlastScript & Mochi manual.

Uses macOS `/usr/bin/sips` for BMP decoding/resizing and a deterministic pure-Python
8-bit Grayscale (`DeviceGray`, PNG color_type=0) encoder writing an explicit 300 DPI
`pHYs` chunk (`11811` pixels/meter).
"""

from __future__ import annotations

from collections import deque
import math
import struct
import subprocess
import tempfile
import zlib
from pathlib import Path

from generate_ai_svgs import generate_ai_svgs
from generate_electronics_svgs import generate_electronics_svgs

REPO_ROOT = Path(__file__).resolve().parent.parent
OUT_ASSETS = REPO_ROOT / "dist" / "print" / "assets"
PPM_300_DPI = 11811  # round(300 / 0.0254) = 11,811 pixels per meter (exact 300 DPI)


def png_chunk(tag: bytes, data: bytes) -> bytes:
    crc = zlib.crc32(tag + data) & 0xFFFFFFFF
    return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)


def write_grayscale_300dpi_png(dest: Path, width: int, height: int, gray_rows: list[bytes]) -> None:
    """Writes an 8-bit grayscale PNG (`color_type = 0`) with explicit 300 DPI `pHYs` metadata."""
    assert len(gray_rows) == height
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 0, 0, 0, 0)
    phys = struct.pack(">IIB", PPM_300_DPI, PPM_300_DPI, 1)  # unit=1 (meter) -> 300 DPI

    raw = bytearray()
    for row in gray_rows:
        assert len(row) == width
        raw.append(0)  # Filter type 0 (None)
        raw.extend(row)

    compressed = zlib.compress(bytes(raw), level=9)
    png_bytes = (
        b"\x89PNG\r\n\x1a\n"
        + png_chunk(b"IHDR", ihdr)
        + png_chunk(b"pHYs", phys)
        + png_chunk(b"IDAT", compressed)
        + png_chunk(b"IEND", b"")
    )
    dest.parent.mkdir(parents=True, exist_ok=True)
    dest.write_bytes(png_bytes)


def decode_via_sips_bmp(src: Path, resize_wh: tuple[int, int] | None = None) -> tuple[int, int, list[bytes]]:
    """Decodes any JPEG/PNG image via macOS `/usr/bin/sips` (with a cross-platform Pillow
    `PIL.Image` fallback on Linux CI) into `(width, height, top_down_rgb_rows)`."""
    if not Path("/usr/bin/sips").is_file():
        from PIL import Image

        with Image.open(src) as im:
            rgb_im = im.convert("RGB")
            if resize_wh is not None:
                rgb_im = rgb_im.resize(resize_wh, Image.Resampling.LANCZOS)
            width, height = rgb_im.size
            raw_rgb = rgb_im.tobytes()
            stride = width * 3
            rows = [raw_rgb[y * stride : (y + 1) * stride] for y in range(height)]
            return width, height, rows

    with tempfile.TemporaryDirectory() as tmpdir:
        bmp_path = Path(tmpdir) / "decoded.bmp"
        cmd = ["/usr/bin/sips"]
        if resize_wh is not None:
            # Note: `sips -z H W` takes height first, then width!
            cmd.extend(["-z", str(resize_wh[1]), str(resize_wh[0])])
        cmd.extend(["-s", "format", "bmp", str(src), "--out", str(bmp_path)])
        subprocess.run(cmd, check=True, capture_output=True)

        buf = bmp_path.read_bytes()
        assert buf[:2] == b"BM", f"Unexpected BMP header in {src}"
        pixel_offset = struct.unpack_from("<I", buf, 10)[0]
        dib_size = struct.unpack_from("<I", buf, 14)[0]
        assert dib_size >= 40
        width, raw_height = struct.unpack_from("<ii", buf, 18)
        bpp = struct.unpack_from("<H", buf, 28)[0]
        assert bpp in (24, 32), f"Unsupported BMP bpp={bpp} for {src}"

        top_down = raw_height < 0
        height = abs(raw_height)
        bytes_per_px = bpp // 8
        stride = ((width * bytes_per_px + 3) // 4) * 4

        rgb_rows: list[bytes] = []
        for row_idx in range(height):
            src_row = row_idx if top_down else (height - 1 - row_idx)
            off = pixel_offset + src_row * stride
            line = buf[off : off + width * bytes_per_px]
            # Convert BGR(A) -> RGB bytes (3 bytes per pixel)
            rgb = bytearray(width * 3)
            for x in range(width):
                b = line[x * bytes_per_px]
                g = line[x * bytes_per_px + 1]
                r = line[x * bytes_per_px + 2]
                rgb[x * 3] = r
                rgb[x * 3 + 1] = g
                rgb[x * 3 + 2] = b
            rgb_rows.append(bytes(rgb))
        return width, height, rgb_rows


def build_lut_logo() -> list[int]:
    """High-contrast monochrome LUT for `klastos_logo.jpeg`: pure white paper (#FF) & rich black ink."""
    lut: list[int] = []
    for lum in range(256):
        if lum >= 242:
            lut.append(255)
        elif lum <= 28:
            lut.append(0)
        else:
            t = (lum - 28) / (242 - 28)
            # Crisp S-curve preserving anti-aliased edges
            s = t * t * (3.0 - 2.0 * t)
            lut.append(int(round(s * 255.0)))
    return lut


def build_lut_illustration() -> list[int]:
    """Print-calibrated grayscale LUT for Mochi watercolor-and-ink illustrations on uncoated paper."""
    lut: list[int] = []
    for lum in range(256):
        if lum >= 247:
            lut.append(255)
        elif lum <= 14:
            lut.append(10)
        else:
            t = (lum - 14) / (247 - 14)
            # Gentle gamma lift (0.88) so midtones never print muddy on B&W trade paper
            lifted = math.pow(t, 0.88)
            lut.append(max(10, min(255, int(round(10 + lifted * 245.0)))))
    return lut


def convert_to_gray_rows(width: int, rgb_rows: list[bytes], lut: list[int]) -> list[bytes]:
    out: list[bytes] = []
    for row in rgb_rows:
        g_row = bytearray(width)
        for x in range(width):
            r = row[x * 3]
            g = row[x * 3 + 1]
            b = row[x * 3 + 2]
            lum = (54 * r + 183 * g + 19 * b) >> 8
            g_row[x] = lut[lum]
        out.append(bytes(g_row))
    return out


def convert_terminal_screenshot_print_friendly(
    width: int, height: int, rgb_rows: list[bytes], invert_for_paper: bool = True
) -> tuple[int, int, list[bytes]]:
    """Converts a 1024x768 KlastOS screenshot to a 2x pixel-sharp (2048x1536, >530 DPI) grayscale PNG.
    When `invert_for_paper=True`, dark terminal navy (#080D17) becomes crisp light paper (#F7F7F7)
    and bright cyan/white glyphs become sharp charcoal/black ink—saving toner and maximizing legibility
    in B&W book printing!"""
    up_w = width * 2
    up_h = height * 2
    out: list[bytes] = []

    for row in rgb_rows:
        g1 = bytearray(up_w)
        for x in range(width):
            r = row[x * 3]
            g = row[x * 3 + 1]
            b = row[x * 3 + 2]
            lum = (54 * r + 183 * g + 19 * b) >> 8
            if invert_for_paper:
                # Dark background (lum <= 24) -> clean light tint (247)
                if lum <= 22:
                    val = 247
                elif lum >= 210:
                    val = 12
                else:
                    t = (lum - 22) / (210 - 22)
                    val = int(round(238 - math.pow(t, 0.78) * 224))
            else:
                # Boot splash: preserve dark midnight frame with lifted midtone clarity
                if lum <= 16:
                    val = 22
                else:
                    t = (lum - 16) / (255 - 16)
                    val = int(round(22 + math.pow(t, 0.85) * 233))
            g1[2 * x] = val
            g1[2 * x + 1] = val
        b_row = bytes(g1)
        out.append(b_row)
        out.append(b_row)

    return up_w, up_h, out


def write_rgb_300dpi_png(dest: Path, width: int, height: int, rgb_rows: list[bytes]) -> None:
    """Writes an 8-bit truecolor RGB PNG (`color_type = 2`) with explicit 300 DPI `pHYs` metadata."""
    assert len(rgb_rows) == height
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    phys = struct.pack(">IIB", PPM_300_DPI, PPM_300_DPI, 1)

    raw = bytearray()
    for row in rgb_rows:
        assert len(row) == width * 3
        raw.append(0)
        raw.extend(row)

    compressed = zlib.compress(bytes(raw), level=9)
    png_bytes = (
        b"\x89PNG\r\n\x1a\n"
        + png_chunk(b"IHDR", ihdr)
        + png_chunk(b"pHYs", phys)
        + png_chunk(b"IDAT", compressed)
        + png_chunk(b"IEND", b"")
    )
    dest.parent.mkdir(parents=True, exist_ok=True)
    dest.write_bytes(png_bytes)


def write_rgba_300dpi_png(dest: Path, width: int, height: int, rgba_rows: list[bytes]) -> None:
    """Writes an 8-bit truecolor+alpha RGBA PNG (`color_type = 6`) with explicit 300 DPI `pHYs` metadata."""
    assert len(rgba_rows) == height
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    phys = struct.pack(">IIB", PPM_300_DPI, PPM_300_DPI, 1)

    raw = bytearray()
    for row in rgba_rows:
        assert len(row) == width * 4
        raw.append(0)
        raw.extend(row)

    compressed = zlib.compress(bytes(raw), level=9)
    png_bytes = (
        b"\x89PNG\r\n\x1a\n"
        + png_chunk(b"IHDR", ihdr)
        + png_chunk(b"pHYs", phys)
        + png_chunk(b"IDAT", compressed)
        + png_chunk(b"IEND", b"")
    )
    dest.parent.mkdir(parents=True, exist_ok=True)
    dest.write_bytes(png_bytes)


def build_ai_cover_logo_rgba_rows(width: int, rgb_rows: list[bytes]) -> list[bytes]:
    """Renders `assets/klastos_logo.jpeg` as a 300 DPI RGBA centerpiece for Volume III's cover:
    - Exterior paper outside Mochi's outer badge contour & `klastOS` wordmark is flood-filled to
      `alpha = 0` (transparent) so the blueprint grid and neural constellation shine seamlessly around Mochi.
    - Interior fill inside Mochi's body stays opaque `#0B192C` so background lines never cut across Mochi's face.
    - Mochi's crisp contour lines, raised paws, upturned eyes, and `klastOS` lettering render in `#F4F7FB` ivory.
    """
    height = len(rgb_rows)
    bg_r, bg_g, bg_b = 0x0B, 0x19, 0x2C
    fg_r, fg_g, fg_b = 0xF4, 0xF7, 0xFB

    # 1. Precompute luminance grid (0..255)
    lum_grid = bytearray(width * height)
    for y, row in enumerate(rgb_rows):
        base = y * width
        for x in range(width):
            r = row[x * 3]
            g = row[x * 3 + 1]
            b = row[x * 3 + 2]
            lum_grid[base + x] = (54 * r + 183 * g + 19 * b) >> 8

    # 2. 4-connected BFS flood-fill from image border over bright paper pixels (`lum >= 210`)
    exterior = bytearray(width * height)
    q: deque[int] = deque()
    for x in range(width):
        for y in (0, height - 1):
            idx = y * width + x
            if not exterior[idx] and lum_grid[idx] >= 210:
                exterior[idx] = 1
                q.append(idx)
    for y in range(height):
        for x in (0, width - 1):
            idx = y * width + x
            if not exterior[idx] and lum_grid[idx] >= 210:
                exterior[idx] = 1
                q.append(idx)

    while q:
        cur = q.popleft()
        cx = cur % width
        cy = cur // width
        if cx > 0:
            nb = cur - 1
            if not exterior[nb] and lum_grid[nb] >= 210:
                exterior[nb] = 1
                q.append(nb)
        if cx + 1 < width:
            nb = cur + 1
            if not exterior[nb] and lum_grid[nb] >= 210:
                exterior[nb] = 1
                q.append(nb)
        if cy > 0:
            nb = cur - width
            if not exterior[nb] and lum_grid[nb] >= 210:
                exterior[nb] = 1
                q.append(nb)
        if cy + 1 < height:
            nb = cur + width
            if not exterior[nb] and lum_grid[nb] >= 210:
                exterior[nb] = 1
                q.append(nb)

    # 3. Compose anti-aliased RGBA rows
    out: list[bytes] = []
    for y in range(height):
        base = y * width
        dst = bytearray(width * 4)
        for x in range(width):
            idx = base + x
            lum = lum_grid[idx]
            if lum >= 242:
                ink_a = 0.0
            elif lum <= 28:
                ink_a = 1.0
            else:
                t = (242 - lum) / (242 - 28)
                ink_a = t * t * (3.0 - 2.0 * t)

            if exterior[idx]:
                # Smooth anti-aliased alpha along outer silhouette edge
                dst[x * 4] = fg_r
                dst[x * 4 + 1] = fg_g
                dst[x * 4 + 2] = fg_b
                dst[x * 4 + 3] = int(round(ink_a * 255.0))
            else:
                # Opaque interior (`#0B192C` blended to `#F4F7FB` ivory contour)
                dst[x * 4] = int(round(bg_r + (fg_r - bg_r) * ink_a))
                dst[x * 4 + 1] = int(round(bg_g + (fg_g - bg_g) * ink_a))
                dst[x * 4 + 2] = int(round(bg_b + (fg_b - bg_b) * ink_a))
                dst[x * 4 + 3] = 255
        out.append(bytes(dst))
    return out


def build_dark_cover_logo_rows(width: int, rgb_rows: list[bytes]) -> list[bytes]:
    """Renders `assets/klastos_logo.jpeg` as a crisp `#F0F6FC` white contour blended smoothly
    onto the Volume I `#0D1117` dark charcoal cover background (`alpha = 255 - luminance`)."""
    bg_r, bg_g, bg_b = 0x0D, 0x11, 0x17
    fg_r, fg_g, fg_b = 0xF0, 0xF6, 0xFC
    out: list[bytes] = []
    for row in rgb_rows:
        dst = bytearray(width * 3)
        for x in range(width):
            r = row[x * 3]
            g = row[x * 3 + 1]
            b = row[x * 3 + 2]
            lum = (54 * r + 183 * g + 19 * b) >> 8
            if lum >= 242:
                alpha = 0.0
            elif lum <= 28:
                alpha = 1.0
            else:
                t = (242 - lum) / (242 - 28)
                alpha = t * t * (3.0 - 2.0 * t)
            dst_r = int(round(bg_r + (fg_r - bg_r) * alpha))
            dst_g = int(round(bg_g + (fg_g - bg_g) * alpha))
            dst_b = int(round(bg_b + (fg_b - bg_b) * alpha))
            dst[x * 3] = dst_r
            dst[x * 3 + 1] = dst_g
            dst[x * 3 + 2] = dst_b
        out.append(bytes(dst))
    return out


def build_ai_cover_logo_rows(width: int, rgb_rows: list[bytes]) -> list[bytes]:
    """Renders `assets/klastos_logo.jpeg` as a crisp `#F4F7FB` white-ivory contour blended smoothly
    onto the Volume III `#0B192C` deep blueprint indigo cover background."""
    bg_r, bg_g, bg_b = 0x0B, 0x19, 0x2C
    fg_r, fg_g, fg_b = 0xF4, 0xF7, 0xFB
    out: list[bytes] = []
    for row in rgb_rows:
        dst = bytearray(width * 3)
        for x in range(width):
            r = row[x * 3]
            g = row[x * 3 + 1]
            b = row[x * 3 + 2]
            lum = (54 * r + 183 * g + 19 * b) >> 8
            if lum >= 242:
                alpha = 0.0
            elif lum <= 28:
                alpha = 1.0
            else:
                t = (242 - lum) / (242 - 28)
                alpha = t * t * (3.0 - 2.0 * t)
            dst[x * 3] = int(round(bg_r + (fg_r - bg_r) * alpha))
            dst[x * 3 + 1] = int(round(bg_g + (fg_g - bg_g) * alpha))
            dst[x * 3 + 2] = int(round(bg_b + (fg_b - bg_b) * alpha))
        out.append(bytes(dst))
    return out


def build_warm_cover_logo_rows(width: int, rgb_rows: list[bytes]) -> list[bytes]:
    """Renders `assets/klastos_logo.jpeg` in rich warm espresso-charcoal ink (`#231C18`)
    seamlessly blended onto the Volume II warm-cream medallion paper (`#FFFDF8`)."""
    bg_r, bg_g, bg_b = 0xFF, 0xFD, 0xF8
    fg_r, fg_g, fg_b = 0x23, 0x1C, 0x18
    out: list[bytes] = []
    for row in rgb_rows:
        dst = bytearray(width * 3)
        for x in range(width):
            r = row[x * 3]
            g = row[x * 3 + 1]
            b = row[x * 3 + 2]
            lum = (54 * r + 183 * g + 19 * b) >> 8
            if lum >= 242:
                alpha = 0.0
            elif lum <= 28:
                alpha = 1.0
            else:
                t = (242 - lum) / (242 - 28)
                alpha = t * t * (3.0 - 2.0 * t)
            dst[x * 3] = int(round(bg_r + (fg_r - bg_r) * alpha))
            dst[x * 3 + 1] = int(round(bg_g + (fg_g - bg_g) * alpha))
            dst[x * 3 + 2] = int(round(bg_b + (fg_b - bg_b) * alpha))
        out.append(bytes(dst))
    return out


def write_os_manual_vector_svgs() -> None:
    """Writes crisp monochrome vector SVG technical architecture diagrams for Volume I (EN & RO)."""
    font_family = "Helvetica Neue, Liberation Sans, DejaVu Sans, Arial, sans-serif"
    mono_family = "DejaVu Sans Mono, Menlo, monospace"

    for lang in ("en", "ro"):
        t_title = (
            "KlastOS Single-Address-Space Actor Microkernel Topology"
            if lang == "en"
            else "Topologia Microkernel-ului de Actori KlastOS (Un Singur Spațiu Fizic)"
        )
        t_sched = (
            "Cooperative Scheduler (40 Hz Tick • 256-Slot Mailboxes • Per-Actor Heap Attribution)"
            if lang == "en"
            else "Planificator Cooperativ (Ceas 40 Hz • Cutii Poștale 256 • Atribuire Heap per Actor)"
        )
        t_hal = (
            "klastos-hal (#![forbid(unsafe_code)])  •  klastos-bcm283x (BCM2835 0x2000_0000 / BCM2837 0x3F00_0000)"
            if lang == "en"
            else "klastos-hal (#![forbid(unsafe_code)])  •  klastos-bcm283x (BCM2835 0x2000_0000 / BCM2837 0x3F00_0000)"
        )

        svg_topo = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 500 286" width="500" height="286">
  <rect x="1" y="1" width="498" height="284" rx="6" fill="#FFFFFF" stroke="#1A1A1A" stroke-width="1.3"/>
  <text x="250" y="21" font-family="{font_family}" font-weight="bold" font-size="11" text-anchor="middle" fill="#111">{t_title}</text>

  <!-- Top Row: User-Facing & Dynamic GUI Actors -->
  <rect x="16" y="34" width="110" height="44" rx="4" fill="#F4F4F4" stroke="#222" stroke-width="1.3"/>
  <text x="71" y="52" font-family="{mono_family}" font-weight="bold" font-size="9.5" text-anchor="middle" fill="#000">ShellActor (#6)</text>
  <text x="71" y="66" font-family="{font_family}" font-size="8.2" text-anchor="middle" fill="#444">CLI • Pager • top</text>

  <rect x="136" y="34" width="112" height="44" rx="4" fill="#EAEAEA" stroke="#111" stroke-width="1.7"/>
  <text x="192" y="52" font-family="{mono_family}" font-weight="bold" font-size="9.2" text-anchor="middle" fill="#000">Compositor (#5)</text>
  <text x="192" y="66" font-family="{font_family}" font-size="8.2" text-anchor="middle" fill="#333">KlastWM • DrawList</text>

  <rect x="258" y="34" width="108" height="44" rx="4" fill="#F8F8F8" stroke="#333" stroke-width="1.1" stroke-dasharray="4,2"/>
  <text x="312" y="52" font-family="{mono_family}" font-weight="bold" font-size="9" text-anchor="middle" fill="#000">KlastEdit / klast</text>
  <text x="312" y="66" font-family="{font_family}" font-size="8.2" text-anchor="middle" fill="#444">Modal Editor &amp; Web</text>

  <rect x="376" y="34" width="108" height="44" rx="4" fill="#F8F8F8" stroke="#333" stroke-width="1.1" stroke-dasharray="4,2"/>
  <text x="430" y="52" font-family="{mono_family}" font-weight="bold" font-size="9.2" text-anchor="middle" fill="#000">ScriptActor</text>
  <text x="430" y="66" font-family="{font_family}" font-size="8.2" text-anchor="middle" fill="#444">256-Step Bytecode</text>

  <!-- Connectors down to Message Bus -->
  <line x1="71" y1="78" x2="71" y2="104" stroke="#222" stroke-width="1.3"/>
  <line x1="192" y1="78" x2="192" y2="104" stroke="#222" stroke-width="1.5"/>
  <line x1="312" y1="78" x2="312" y2="104" stroke="#222" stroke-width="1.3"/>
  <line x1="430" y1="78" x2="430" y2="104" stroke="#222" stroke-width="1.3"/>

  <!-- Central Kernel Message Bus & Scheduler -->
  <rect x="16" y="104" width="468" height="36" rx="4" fill="#181818"/>
  <text x="250" y="119" font-family="{mono_family}" font-weight="bold" font-size="9.5" text-anchor="middle" fill="#FFFFFF">klastos_kernel::Message  (Zero-Copy Typed IPC Bus)</text>
  <text x="250" y="132" font-family="{font_family}" font-size="8" text-anchor="middle" fill="#DCDCDC">{t_sched}</text>

  <!-- Connectors to Core Service Actors -->
  <line x1="60" y1="140" x2="60" y2="166" stroke="#222" stroke-width="1.3"/>
  <line x1="154" y1="140" x2="154" y2="166" stroke="#222" stroke-width="1.3"/>
  <line x1="250" y1="140" x2="250" y2="166" stroke="#222" stroke-width="1.3"/>
  <line x1="346" y1="140" x2="346" y2="166" stroke="#222" stroke-width="1.3"/>
  <line x1="440" y1="140" x2="440" y2="166" stroke="#222" stroke-width="1.3"/>

  <!-- Bottom Service Actors -->
  <rect x="16" y="166" width="88" height="46" rx="4" fill="#F4F4F4" stroke="#222" stroke-width="1.2"/>
  <text x="60" y="184" font-family="{mono_family}" font-weight="bold" font-size="8.6" text-anchor="middle" fill="#000">Telemetry(#0)</text>
  <text x="60" y="198" font-family="{font_family}" font-size="7.8" text-anchor="middle" fill="#444">16 MiB Heap</text>

  <rect x="110" y="166" width="88" height="46" rx="4" fill="#F4F4F4" stroke="#222" stroke-width="1.2"/>
  <text x="154" y="184" font-family="{mono_family}" font-weight="bold" font-size="8.6" text-anchor="middle" fill="#000">Storage (#1)</text>
  <text x="154" y="198" font-family="{font_family}" font-size="7.8" text-anchor="middle" fill="#444">FAT32 + LFN</text>

  <rect x="206" y="166" width="88" height="46" rx="4" fill="#F4F4F4" stroke="#222" stroke-width="1.2"/>
  <text x="250" y="184" font-family="{mono_family}" font-weight="bold" font-size="8.6" text-anchor="middle" fill="#000">WifiBoot(#2)</text>
  <text x="250" y="198" font-family="{font_family}" font-size="7.8" text-anchor="middle" fill="#444">2 KiB Blobs</text>

  <rect x="302" y="166" width="88" height="46" rx="4" fill="#F4F4F4" stroke="#222" stroke-width="1.2"/>
  <text x="346" y="184" font-family="{mono_family}" font-weight="bold" font-size="8.6" text-anchor="middle" fill="#000">NetActor(#3)</text>
  <text x="346" y="198" font-family="{font_family}" font-size="7.8" text-anchor="middle" fill="#444">smoltcp+TLS1.3</text>

  <rect x="396" y="166" width="88" height="46" rx="4" fill="#F4F4F4" stroke="#222" stroke-width="1.2"/>
  <text x="440" y="184" font-family="{mono_family}" font-weight="bold" font-size="8.6" text-anchor="middle" fill="#000">GpioActor(#4)</text>
  <text x="440" y="198" font-family="{font_family}" font-size="7.8" text-anchor="middle" fill="#444">19-Pin Guard</text>

  <!-- Bottom HAL + Hardware Bar -->
  <line x1="154" y1="212" x2="154" y2="234" stroke="#555" stroke-width="1.1"/>
  <line x1="192" y1="78" x2="192" y2="104" stroke="#222" stroke-width="1.5"/>
  <line x1="346" y1="212" x2="346" y2="234" stroke="#555" stroke-width="1.1"/>
  <line x1="440" y1="212" x2="440" y2="234" stroke="#555" stroke-width="1.1"/>
  <rect x="16" y="234" width="468" height="38" rx="4" fill="#EBEBEB" stroke="#111" stroke-width="1.3"/>
  <text x="250" y="250" font-family="{mono_family}" font-weight="bold" font-size="7.3" text-anchor="middle" fill="#111">{t_hal}</text>
  <text x="250" y="263" font-family="{mono_family}" font-size="7.3" text-anchor="middle" fill="#444">PL011 UART0 • MiniUart SLIP • VC4 Framebuffer • Arasan EMMC • HRNG • SystemTimer</text>
</svg>
"""
        (OUT_ASSETS / f"vec_os_actor_topology_{lang}.svg").write_text(svg_topo, encoding="utf-8")

        m_title = (
            "Physical Memory Layout &amp; Bare-Metal Boot Flow (BCM2835 ARMv6 vs. BCM2837 AArch64)"
            if lang == "en"
            else "Harta Memoriei Fizice și Secvența de Boot (BCM2835 ARMv6 vs. BCM2837 AArch64)"
        )
        svg_mem = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 500 210" width="500" height="210">
  <rect x="1" y="1" width="498" height="208" rx="6" fill="#FFFFFF" stroke="#1A1A1A" stroke-width="1.3"/>
  <text x="250" y="21" font-family="{font_family}" font-weight="bold" font-size="10.2" text-anchor="middle" fill="#111">{m_title}</text>

  <!-- Memory Map Strip -->
  <rect x="20" y="38" width="68" height="62" fill="#F7F7F7" stroke="#333" stroke-width="1.1"/>
  <text x="54" y="61" font-family="{mono_family}" font-size="8" text-anchor="middle" fill="#333">0x0000_0000</text>
  <text x="54" y="76" font-family="{font_family}" font-size="8" text-anchor="middle" fill="#555">ATAGs / DTB</text>

  <rect x="88" y="38" width="96" height="62" fill="#E6E6E6" stroke="#111" stroke-width="1.4"/>
  <text x="136" y="56" font-family="{mono_family}" font-weight="bold" font-size="8.2" text-anchor="middle" fill="#000">.text / .rodata</text>
  <text x="136" y="70" font-family="{mono_family}" font-size="7.6" text-anchor="middle" fill="#333">0x8000 / 0x80000</text>
  <text x="136" y="84" font-family="{font_family}" font-size="7.8" text-anchor="middle" fill="#333">~800 KiB Kernel</text>

  <rect x="184" y="38" width="74" height="62" fill="#F2F2F2" stroke="#222" stroke-width="1.2"/>
  <text x="221" y="58" font-family="{mono_family}" font-weight="bold" font-size="8.2" text-anchor="middle" fill="#000">.bss + .stack</text>
  <text x="221" y="74" font-family="{mono_family}" font-size="7.8" text-anchor="middle" fill="#333">128 KiB SP</text>

  <rect x="258" y="38" width="114" height="62" fill="#1F1F1F" stroke="#111" stroke-width="1.4"/>
  <text x="315" y="58" font-family="{mono_family}" font-weight="bold" font-size="8.5" text-anchor="middle" fill="#FFF">KERNEL_HEAP</text>
  <text x="315" y="73" font-family="{mono_family}" font-size="8" text-anchor="middle" fill="#DDD">16 MiB FreeList</text>
  <text x="315" y="87" font-family="{font_family}" font-size="7.5" text-anchor="middle" fill="#CCC">Coalescing Alloc</text>

  <rect x="372" y="38" width="108" height="62" fill="#EDEDED" stroke="#111" stroke-width="1.4"/>
  <text x="426" y="55" font-family="{mono_family}" font-weight="bold" font-size="8.2" text-anchor="middle" fill="#000">VC4 + MMIO</text>
  <text x="426" y="70" font-family="{mono_family}" font-size="7.5" text-anchor="middle" fill="#222">0x2000_0000 (Pi0)</text>
  <text x="426" y="83" font-family="{mono_family}" font-size="7.5" text-anchor="middle" fill="#222">0x3F00_0000 (Pi3)</text>

  <!-- Boot Pipeline Chevron Boxes -->
  <rect x="20" y="124" width="104" height="64" rx="4" fill="#F5F5F5" stroke="#222" stroke-width="1.2"/>
  <text x="72" y="143" font-family="{font_family}" font-weight="bold" font-size="8.8" text-anchor="middle" fill="#000">1. GPU Firmware</text>
  <text x="72" y="158" font-family="{mono_family}" font-size="7.6" text-anchor="middle" fill="#333">bootcode.bin</text>
  <text x="72" y="171" font-family="{mono_family}" font-size="7.6" text-anchor="middle" fill="#333">start.elf + config</text>

  <line x1="124" y1="156" x2="138" y2="156" stroke="#111" stroke-width="1.6"/>
  <polygon points="141,156 134,152 134,160" fill="#111"/>

  <rect x="142" y="124" width="108" height="64" rx="4" fill="#F5F5F5" stroke="#222" stroke-width="1.2"/>
  <text x="196" y="143" font-family="{font_family}" font-weight="bold" font-size="8.8" text-anchor="middle" fill="#000">2. arch-*/boot.s</text>
  <text x="196" y="158" font-family="{mono_family}" font-size="7.6" text-anchor="middle" fill="#333">EL3/EL2 -&gt; EL1h</text>
  <text x="196" y="171" font-family="{mono_family}" font-size="7.6" text-anchor="middle" fill="#333">VFP/NEON + .bss</text>

  <line x1="250" y1="156" x2="264" y2="156" stroke="#111" stroke-width="1.6"/>
  <polygon points="267,156 260,152 260,160" fill="#111"/>

  <rect x="268" y="124" width="102" height="64" rx="4" fill="#F5F5F5" stroke="#222" stroke-width="1.2"/>
  <text x="319" y="143" font-family="{font_family}" font-weight="bold" font-size="8.8" text-anchor="middle" fill="#000">3. Mochi Splash</text>
  <text x="319" y="158" font-family="{mono_family}" font-size="7.6" text-anchor="middle" fill="#333">1024x768x32 VC4</text>
  <text x="319" y="171" font-family="{mono_family}" font-size="7.6" text-anchor="middle" fill="#333">EMMC + FAT32</text>

  <line x1="370" y1="156" x2="384" y2="156" stroke="#111" stroke-width="1.6"/>
  <polygon points="387,156 380,152 380,160" fill="#111"/>

  <rect x="388" y="124" width="92" height="64" rx="4" fill="#EAEAEA" stroke="#111" stroke-width="1.5"/>
  <text x="434" y="143" font-family="{font_family}" font-weight="bold" font-size="8.8" text-anchor="middle" fill="#000">4. Actors #0..6</text>
  <text x="434" y="158" font-family="{mono_family}" font-size="7.6" text-anchor="middle" fill="#222">KlastWM 40 FPS</text>
  <text x="434" y="171" font-family="{mono_family}" font-size="7.6" text-anchor="middle" fill="#222">klastos&gt; ready</text>
</svg>
"""
        (OUT_ASSETS / f"vec_os_boot_memory_{lang}.svg").write_text(svg_mem, encoding="utf-8")


def write_vector_geometry_svgs() -> None:
    """Writes crisp, monochrome 100% vector SVG diagrams for Chapters 8, 9, and 10 (EN & RO)."""
    font_family = "Helvetica Neue, Liberation Sans, DejaVu Sans, Arial, sans-serif"
    mono_family = "DejaVu Sans Mono, Menlo, monospace"

    # 1. Chapter 8: Cartesian Plane & Treasure Trail A(-30,-10) -> B(10,0) -> C(30,15)
    for lang in ("en", "ro"):
        q1 = "Quadrant I (+x, +y)" if lang == "en" else "Cadranul I (+x, +y)"
        q2 = "Quadrant II (-x, +y)" if lang == "en" else "Cadranul II (-x, +y)"
        q3 = "Quadrant III (-x, -y)" if lang == "en" else "Cadranul III (-x, -y)"
        q4 = "Quadrant IV (+x, -y)" if lang == "en" else "Cadranul IV (+x, -y)"
        origin_lbl = "Origin (0, 0)" if lang == "en" else "Originea (0, 0)"

        grid_lines = []
        # Map x in [-50..50] -> svg x in [40..440] (4 px per unit, origin at 240)
        # Map y in [-30..30] -> svg y in [250..10] (4 px per unit, origin at 130)
        for gx in range(-50, 51, 10):
            sx = 240 + gx * 4
            grid_lines.append(f'<line x1="{sx}" y1="14" x2="{sx}" y2="246" stroke="#DCDCDC" stroke-width="0.8"/>')
            if gx != 0 and gx % 20 == 0:
                grid_lines.append(f'<line x1="{sx}" y1="126" x2="{sx}" y2="134" stroke="#111" stroke-width="1.3"/>')
                grid_lines.append(f'<text x="{sx}" y="147" font-family="{mono_family}" font-size="9" text-anchor="middle" fill="#333">{gx}</text>')
        for gy in range(-30, 31, 10):
            sy = 130 - gy * 4
            grid_lines.append(f'<line x1="36" y1="{sy}" x2="444" y2="{sy}" stroke="#DCDCDC" stroke-width="0.8"/>')
            if gy != 0 and gy % 10 == 0:
                grid_lines.append(f'<line x1="236" y1="{sy}" x2="244" y2="{sy}" stroke="#111" stroke-width="1.3"/>')
                grid_lines.append(f'<text x="231" y="{sy + 3}" font-family="{mono_family}" font-size="9" text-anchor="end" fill="#333">{gy}</text>')

        # Points: A(-30,-10) -> (120, 170), B(10,0) -> (280, 130), C(30,15) -> (360, 70)
        svg_ch8 = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 480 264" width="480" height="264">
  <rect x="1" y="1" width="478" height="262" rx="6" fill="#FFFFFF" stroke="#222222" stroke-width="1.2"/>
  {''.join(grid_lines)}
  <!-- Axes -->
  <line x1="30" y1="130" x2="452" y2="130" stroke="#111111" stroke-width="1.8"/>
  <polygon points="456,130 447,125.5 447,134.5" fill="#111111"/>
  <line x1="240" y1="250" x2="240" y2="12" stroke="#111111" stroke-width="1.8"/>
  <polygon points="240,8 235.5,17 244.5,17" fill="#111111"/>
  <text x="463" y="134" font-family="{font_family}" font-weight="bold" font-size="12" fill="#000">+X</text>
  <text x="248" y="18" font-family="{font_family}" font-weight="bold" font-size="12" fill="#000">+Y</text>
  <!-- Quadrant hints -->
  <text x="436" y="30" font-family="{font_family}" font-size="9" text-anchor="end" fill="#666">{q1}</text>
  <text x="44" y="30" font-family="{font_family}" font-size="9" fill="#666">{q2}</text>
  <text x="44" y="242" font-family="{font_family}" font-size="9" fill="#666">{q3}</text>
  <text x="436" y="242" font-family="{font_family}" font-size="9" text-anchor="end" fill="#666">{q4}</text>
  <!-- Treasure trail A -> B -> C -->
  <polyline points="120,170 280,130 360,70" fill="none" stroke="#111111" stroke-width="2.2" stroke-dasharray="6,4"/>
  <!-- Origin & Plotted Points -->
  <circle cx="240" cy="130" r="3.2" fill="#FFFFFF" stroke="#111111" stroke-width="1.6"/>
  <text x="234" y="122" font-family="{font_family}" font-size="9.5" text-anchor="end" fill="#222">{origin_lbl}</text>
  <circle cx="120" cy="170" r="4.8" fill="#111111"/>
  <rect x="66" y="180" width="96" height="18" rx="3" fill="#F2F2F2" stroke="#444" stroke-width="0.9"/>
  <text x="114" y="193" font-family="{mono_family}" font-weight="bold" font-size="10" text-anchor="middle" fill="#000">A(-30, -10)</text>
  <circle cx="280" cy="130" r="4.8" fill="#111111"/>
  <rect x="260" y="102" width="76" height="18" rx="3" fill="#F2F2F2" stroke="#444" stroke-width="0.9"/>
  <text x="298" y="115" font-family="{mono_family}" font-weight="bold" font-size="10" text-anchor="middle" fill="#000">B(10, 0)</text>
  <circle cx="360" cy="70" r="4.8" fill="#111111"/>
  <rect x="336" y="42" width="84" height="18" rx="3" fill="#F2F2F2" stroke="#444" stroke-width="0.9"/>
  <text x="378" y="55" font-family="{mono_family}" font-weight="bold" font-size="10" text-anchor="middle" fill="#000">C(30, 15)</text>
</svg>
"""
        (OUT_ASSETS / f"vec_cartesian_plane_{lang}.svg").write_text(svg_ch8, encoding="utf-8")

    # 2. Chapter 9.1: Right Triangle 30-40-50 & Concentric Circles + Framing Square side-by-side vector plate
    for lang in ("en", "ro"):
        tri_title = "Pythagoras 30–40–50 Right Triangle" if lang == "en" else "Triunghiul Dreptunghic 30–40–50 (Pitagora)"
        hyp_lbl = "Hypotenuse |BC| = 50" if lang == "en" else "Ipotenuza |BC| = 50"
        area_lbl = "Area = (40 × 30) / 2 = 600" if lang == "en" else "Aria = (40 × 30) / 2 = 600"
        con_title = "Concentric Circles (r = 5..25) in 50×50 Square" if lang == "en" else "Cercuri Concentrice (r = 5..25) în Pătrat 50×50"

        rings_svg = "".join(
            f'<circle cx="364" cy="134" r="{r * 3.1:.1f}" fill="none" stroke="#111111" stroke-width="{1.7 if r == 25 else 1.15}" stroke-dasharray="{"" if r in (15, 25) else "3,2"}"/>'
            for r in (5, 10, 15, 20, 25)
        )
        sq_half = 25 * 3.1  # 77.5
        svg_ch9 = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 480 242" width="480" height="242">
  <rect x="1" y="1" width="478" height="240" rx="6" fill="#FFFFFF" stroke="#222222" stroke-width="1.2"/>
  <line x1="246" y1="14" x2="246" y2="228" stroke="#CCCCCC" stroke-width="1"/>
  <!-- Left Panel: 30-40-50 Right Triangle -->
  <text x="123" y="24" font-family="{font_family}" font-weight="bold" font-size="10.5" text-anchor="middle" fill="#111">{tri_title}</text>
  <!-- A(52, 188), B(204, 188) [40*3.8=152], C(52, 74) [30*3.8=114] -->
  <polygon points="52,188 204,188 52,74" fill="#F3F3F3" stroke="#111111" stroke-width="2.2"/>
  <!-- 90-degree square marker at A -->
  <polyline points="52,174 66,174 66,188" fill="none" stroke="#111111" stroke-width="1.4"/>
  <circle cx="52" cy="188" r="3.8" fill="#111"/>
  <circle cx="204" cy="188" r="3.8" fill="#111"/>
  <circle cx="52" cy="74" r="3.8" fill="#111"/>
  <text x="44" y="203" font-family="{mono_family}" font-weight="bold" font-size="10" text-anchor="end" fill="#000">A(0,0)</text>
  <text x="208" y="203" font-family="{mono_family}" font-weight="bold" font-size="10" text-anchor="middle" fill="#000">B(40,0)</text>
  <text x="52" y="64" font-family="{mono_family}" font-weight="bold" font-size="10" text-anchor="middle" fill="#000">C(0,30)</text>
  <text x="128" y="204" font-family="{mono_family}" font-size="9.5" text-anchor="middle" fill="#222">|AB| = 40</text>
  <text x="44" y="135" font-family="{mono_family}" font-size="9.5" text-anchor="end" fill="#222">30</text>
  <text x="142" y="122" font-family="{font_family}" font-weight="bold" font-size="9.5" fill="#111">{hyp_lbl}</text>
  <text x="123" y="226" font-family="{mono_family}" font-size="9.5" text-anchor="middle" fill="#333">{area_lbl}</text>

  <!-- Right Panel: Concentric Circles inside 50x50 Square -->
  <text x="364" y="24" font-family="{font_family}" font-weight="bold" font-size="10" text-anchor="middle" fill="#111">{con_title}</text>
  <line x1="272" y1="134" x2="456" y2="134" stroke="#BBBBBB" stroke-width="1"/>
  <line x1="364" y1="42" x2="364" y2="222" stroke="#BBBBBB" stroke-width="1"/>
  <rect x="{364 - sq_half:.1f}" y="{134 - sq_half:.1f}" width="{2 * sq_half:.1f}" height="{2 * sq_half:.1f}" fill="none" stroke="#111111" stroke-width="1.8"/>
  {rings_svg}
  <circle cx="364" cy="134" r="3.2" fill="#111"/>
  <line x1="364" y1="134" x2="{364 + sq_half:.1f}" y2="134" stroke="#111" stroke-width="1.4"/>
  <text x="404" y="129" font-family="{mono_family}" font-size="9" text-anchor="middle" fill="#000">r=25</text>
  <text x="357" y="147" font-family="{mono_family}" font-weight="bold" font-size="9.5" text-anchor="end" fill="#000">O(0,0)</text>
</svg>
"""
        (OUT_ASSETS / f"vec_shapes_plate_{lang}.svg").write_text(svg_ch9, encoding="utf-8")

    # 3. Chapter 10: Big Dipper Constellation + Bouncing Ball Reflection Vector Diagram
    for lang in ("en", "ro"):
        dip_title = "Project 2: Big Dipper (7 Coordinate Pairs)" if lang == "en" else "Proiectul 2: Carul Mare (7 Perechi X, Y)"
        ball_title = "Project 3: Wall Bounce (vx = -vx)" if lang == "en" else "Proiectul 3: Ricoșeu din Perete (vx = -vx)"
        wall_lbl = "Right Arena Wall" if lang == "en" else "Peretele Drept"

        star_x = [14, 28, 40, 52, 55, 76, 79]
        star_y = [26, 22, 25, 29, 44, 46, 27]
        # Scale (0..108, 0..64) into box (20..226, 38..198)
        pts = [(20 + x * 1.9, 38 + y * 2.4) for x, y in zip(star_x, star_y)]
        lines_dip = []
        for idx in range(6):
            x1, y1 = pts[idx]
            x2, y2 = pts[idx + 1]
            lines_dip.append(f'<line x1="{x1:.1f}" y1="{y1:.1f}" x2="{x2:.1f}" y2="{y2:.1f}" stroke="#111" stroke-width="1.7"/>')
        lines_dip.append(f'<line x1="{pts[6][0]:.1f}" y1="{pts[6][1]:.1f}" x2="{pts[3][0]:.1f}" y2="{pts[3][1]:.1f}" stroke="#111" stroke-width="1.4" stroke-dasharray="4,3"/>')
        dots_dip = []
        for idx, (px, py) in enumerate(pts, 1):
            dots_dip.append(f'<circle cx="{px:.1f}" cy="{py:.1f}" r="3.8" fill="#111"/>')
            dots_dip.append(f'<text x="{px + 6:.1f}" y="{py - 5:.1f}" font-family="{mono_family}" font-size="8.5" fill="#222">#{idx}</text>')

        svg_ch10 = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 480 216" width="480" height="216">
  <rect x="1" y="1" width="478" height="214" rx="6" fill="#FFFFFF" stroke="#222222" stroke-width="1.2"/>
  <line x1="242" y1="14" x2="242" y2="202" stroke="#CCCCCC" stroke-width="1"/>
  <!-- Left: Big Dipper -->
  <text x="122" y="23" font-family="{font_family}" font-weight="bold" font-size="10" text-anchor="middle" fill="#111">{dip_title}</text>
  <rect x="18" y="34" width="208" height="166" rx="4" fill="#FAFAFA" stroke="#555" stroke-width="1"/>
  {''.join(lines_dip)}
  {''.join(dots_dip)}
  <!-- Right: Bouncing Ball Velocity Reflection -->
  <text x="360" y="23" font-family="{font_family}" font-weight="bold" font-size="10" text-anchor="middle" fill="#111">{ball_title}</text>
  <rect x="260" y="34" width="200" height="166" rx="4" fill="#FAFAFA" stroke="#222" stroke-width="1.8"/>
  <!-- Hatched right wall -->
  <line x1="452" y1="36" x2="452" y2="198" stroke="#111" stroke-width="2.2"/>
  <text x="444" y="50" font-family="{font_family}" font-size="8.5" text-anchor="end" fill="#444">{wall_lbl}</text>
  <!-- Incoming ball -> Wall impact -> Reflected ball -->
  <circle cx="316" cy="76" r="14" fill="#EAEAEA" stroke="#555" stroke-width="1.3" stroke-dasharray="3,2"/>
  <circle cx="434" cy="118" r="17" fill="#DDDDDD" stroke="#111" stroke-width="2.1"/>
  <circle cx="434" cy="118" r="2.5" fill="#111"/>
  <circle cx="324" cy="164" r="14" fill="#FFFFFF" stroke="#111" stroke-width="1.6"/>
  <!-- Vectors -->
  <line x1="332" y1="82" x2="413" y2="111" stroke="#111" stroke-width="1.8"/>
  <polygon points="417,112.5 407.5,113.5 410.5,105.5" fill="#111"/>
  <text x="366" y="88" font-family="{mono_family}" font-size="8.5" fill="#111">(+vx, +vy)</text>
  <line x1="415" y1="126" x2="341" y2="157" stroke="#111" stroke-width="1.8"/>
  <polygon points="337,158.8 346.5,159.2 343.2,151.4" fill="#111"/>
  <text x="364" y="168" font-family="{mono_family}" font-weight="bold" font-size="8.5" fill="#111">(-vx, +vy)</text>
</svg>
"""
        (OUT_ASSETS / f"vec_lab_projects_{lang}.svg").write_text(svg_ch10, encoding="utf-8")

        # 4. Chapter 3.4: Kid-Friendly Upside-Down File System Tree (warm cream/amber/teal/coral)
        fs_title = (
            "The KlastOS File System Tree (Root, Folder Branches &amp; File Leaves)"
            if lang == "en"
            else "Arborele Sistemului de Fișiere KlastOS (Rădăcină, Dosare și Fișiere)"
        )
        root_lbl = "/   (Root of SD Card)" if lang == "en" else "/   (Rădăcina Cardului SD)"
        leg_dir = "Folder (Branch)" if lang == "en" else "Dosar (Ramură)"
        leg_file = "File (.ks, .md, .txt = Leaf)" if lang == "en" else "Fișier (.ks, .md, .txt = Frunză)"
        path_ex = (
            "Path: /examples/en/dice.ks"
            if lang == "en"
            else "Cale: /examples/ro/zaruri.ks"
        )
        # Leaves shown under /examples/ (own-language subfolder first, highlighted in coral)
        ex_leaves = (
            ("en/hello.ks", "en/dice.ks", "ro/zaruri.ks")
            if lang == "en"
            else ("ro/salut.ks", "ro/zaruri.ks", "en/dice.ks")
        )
        svg_fs = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 500 242" width="500" height="242">
  <rect x="1" y="1" width="498" height="240" rx="7" fill="#FFFDF8" stroke="#D9A760" stroke-width="1.4"/>
  <text x="250" y="21" font-family="{font_family}" font-weight="bold" font-size="10.8" text-anchor="middle" fill="#231C18">{fs_title}</text>

  <!-- Root Node at Top -->
  <rect x="172" y="32" width="156" height="28" rx="14" fill="#D8654F" stroke="#8F3524" stroke-width="1.4"/>
  <text x="250" y="50" font-family="{mono_family}" font-weight="bold" font-size="9.5" text-anchor="middle" fill="#FFFDF8">{root_lbl}</text>

  <!-- Trunk & Main Branches -->
  <line x1="250" y1="60" x2="250" y2="76" stroke="#5C4A3E" stroke-width="1.8"/>
  <line x1="64" y1="76" x2="436" y2="76" stroke="#5C4A3E" stroke-width="1.8"/>
  <line x1="64" y1="76" x2="64" y2="92" stroke="#5C4A3E" stroke-width="1.6"/>
  <line x1="188" y1="76" x2="188" y2="92" stroke="#5C4A3E" stroke-width="1.6"/>
  <line x1="312" y1="76" x2="312" y2="92" stroke="#5C4A3E" stroke-width="1.6"/>
  <line x1="436" y1="76" x2="436" y2="92" stroke="#5C4A3E" stroke-width="1.6"/>

  <!-- Branch 1: Root Files -->
  <rect x="14" y="92" width="100" height="24" rx="4" fill="#EDF7F7" stroke="#2F7D80" stroke-width="1.2"/>
  <text x="64" y="108" font-family="{mono_family}" font-size="8.4" text-anchor="middle" fill="#134B4E">welcome.txt</text>
  <line x1="64" y1="116" x2="64" y2="128" stroke="#84C1C3" stroke-width="1.2" stroke-dasharray="2,2"/>
  <rect x="14" y="128" width="100" height="24" rx="4" fill="#EDF7F7" stroke="#2F7D80" stroke-width="1.2"/>
  <text x="64" y="144" font-family="{mono_family}" font-size="8.4" text-anchor="middle" fill="#134B4E">bookmarks.md</text>

  <!-- Branch 2: /examples/ Folder -->
  <rect x="136" y="92" width="104" height="26" rx="5" fill="#FCE3B4" stroke="#C97A1E" stroke-width="1.5"/>
  <text x="188" y="109" font-family="{mono_family}" font-weight="bold" font-size="9" text-anchor="middle" fill="#633206">/examples/</text>
  <line x1="188" y1="118" x2="188" y2="132" stroke="#8A6A4A" stroke-width="1.4"/>
  <rect x="136" y="132" width="104" height="58" rx="4" fill="#EDF7F7" stroke="#2F7D80" stroke-width="1.2"/>
  <text x="188" y="147" font-family="{mono_family}" font-size="8.2" text-anchor="middle" fill="#134B4E">{ex_leaves[0]}</text>
  <text x="188" y="161" font-family="{mono_family}" font-weight="bold" font-size="8.3" text-anchor="middle" fill="#B5442E">{ex_leaves[1]}</text>
  <text x="188" y="175" font-family="{mono_family}" font-size="8.2" text-anchor="middle" fill="#134B4E">{ex_leaves[2]}</text>

  <!-- Branch 3: /bookmarks/ Folder -->
  <rect x="260" y="92" width="104" height="26" rx="5" fill="#FCE3B4" stroke="#C97A1E" stroke-width="1.5"/>
  <text x="312" y="109" font-family="{mono_family}" font-weight="bold" font-size="9" text-anchor="middle" fill="#633206">/bookmarks/</text>
  <line x1="312" y1="118" x2="312" y2="132" stroke="#8A6A4A" stroke-width="1.4"/>
  <rect x="260" y="132" width="104" height="38" rx="4" fill="#EDF7F7" stroke="#2F7D80" stroke-width="1.2"/>
  <text x="312" y="149" font-family="{mono_family}" font-size="8.1" text-anchor="middle" fill="#134B4E">saved_page.md</text>
  <text x="312" y="162" font-family="{mono_family}" font-size="7.8" text-anchor="middle" fill="#4B7B7D">notes.txt</text>

  <!-- Branch 4: /manual/ Folder -->
  <rect x="384" y="92" width="102" height="26" rx="5" fill="#FCE3B4" stroke="#C97A1E" stroke-width="1.5"/>
  <text x="435" y="109" font-family="{mono_family}" font-weight="bold" font-size="9" text-anchor="middle" fill="#633206">/manual/</text>
  <line x1="435" y1="118" x2="435" y2="132" stroke="#8A6A4A" stroke-width="1.4"/>
  <rect x="384" y="132" width="102" height="58" rx="4" fill="#EDF7F7" stroke="#2F7D80" stroke-width="1.2"/>
  <text x="435" y="147" font-family="{mono_family}" font-size="7.7" text-anchor="middle" fill="#134B4E">01_story...md</text>
  <text x="435" y="161" font-family="{mono_family}" font-size="7.7" text-anchor="middle" fill="#134B4E">02_logic...md</text>
  <text x="435" y="175" font-family="{mono_family}" font-size="7.7" text-anchor="middle" fill="#134B4E">03_math...md</text>

  <!-- Bottom Legend Bar -->
  <rect x="14" y="204" width="472" height="26" rx="5" fill="#F6EFE2" stroke="#D9C8AE" stroke-width="1"/>
  <rect x="24" y="211" width="14" height="12" rx="2.5" fill="#FCE3B4" stroke="#C97A1E" stroke-width="1.2"/>
  <text x="43" y="220" font-family="{font_family}" font-weight="bold" font-size="8.2" fill="#5A330B">{leg_dir}</text>
  <rect x="138" y="211" width="14" height="12" rx="2.5" fill="#EDF7F7" stroke="#2F7D80" stroke-width="1.2"/>
  <text x="157" y="220" font-family="{font_family}" font-weight="bold" font-size="8.2" fill="#134B4E">{leg_file}</text>
  <text x="476" y="220" font-family="{mono_family}" font-weight="bold" font-size="8.0" text-anchor="end" fill="#8F3524">{path_ex}</text>
</svg>
"""
        (OUT_ASSETS / f"vec_filesystem_tree_{lang}.svg").write_text(svg_fs, encoding="utf-8")

        # 5. Chapter 11 Project 4: Two-Dice Probability Pyramid (36 Combinations -> Why 7 Wins!)
        d_title = (
            "Why Sum 7 Wins: Number of Ways to Roll Each Two-Dice Sum (36 Total Pairs)"
            if lang == "en"
            else "De Ce Câștigă Suma 7: Numărul de Perechi pentru Fiecare Sumă (36 Perechi Total)"
        )
        d_sub7 = (
            "6 ways to roll 7: (1,6) (2,5) (3,4) (4,3) (5,2) (6,1)  =  6 / 36  (1 in 6!)"
            if lang == "en"
            else "6 moduri pentru 7: (1,6) (2,5) (3,4) (4,3) (5,2) (6,1)  =  6 / 36  (1 din 6!)"
        )
        d_axis = "Two-Dice Sum (die1 + die2)" if lang == "en" else "Suma celor două zaruri (zar1 + zar2)"
        ways_lbl = "ways" if lang == "en" else "moduri"
        way1_lbl = "1 way" if lang == "en" else "1 mod"

        bars_svg: list[str] = []
        ways_counts = [1, 2, 3, 4, 5, 6, 5, 4, 3, 2, 1]
        for idx_s, ways in enumerate(ways_counts):
            s_val = idx_s + 2
            bx = 34 + idx_s * 40
            bh = ways * 19
            by = 172 - bh
            if s_val == 7:
                bfill, bstroke, tfill = "#D8654F", "#8F3524", "#8F3524"
            elif s_val in (6, 8):
                bfill, bstroke, tfill = "#F4C578", "#C97A1E", "#633206"
            else:
                bfill, bstroke, tfill = "#CDE8E8", "#2F7D80", "#134B4E"
            w_txt = way1_lbl if ways == 1 else f"{ways}"
            bars_svg.append(
                f'  <rect x="{bx}" y="{by}" width="28" height="{bh}" rx="3" fill="{bfill}" stroke="{bstroke}" stroke-width="1.3"/>\n'
                f'  <text x="{bx + 14}" y="{by - 5}" font-family="{mono_family}" font-weight="bold" font-size="8.2" text-anchor="middle" fill="{tfill}">{w_txt}</text>\n'
                f'  <text x="{bx + 14}" y="187" font-family="{mono_family}" font-weight="bold" font-size="9" text-anchor="middle" fill="#231C18">{s_val}</text>'
            )
        bars_joined = "\n".join(bars_svg)

        svg_dice = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 500 226" width="500" height="226">
  <rect x="1" y="1" width="498" height="224" rx="7" fill="#FFFDF8" stroke="#D9A760" stroke-width="1.4"/>
  <text x="250" y="20" font-family="{font_family}" font-weight="bold" font-size="10.2" text-anchor="middle" fill="#231C18">{d_title}</text>
  <text x="250" y="35" font-family="{mono_family}" font-weight="bold" font-size="8.3" text-anchor="middle" fill="#8F3524">{d_sub7}</text>

  <line x1="24" y1="172" x2="476" y2="172" stroke="#5C4A3E" stroke-width="1.4"/>
{bars_joined}
  <text x="250" y="203" font-family="{font_family}" font-weight="bold" font-size="8.6" text-anchor="middle" fill="#5C4A3E">{d_axis}</text>
  <text x="472" y="54" font-family="{font_family}" font-style="italic" font-size="7.8" text-anchor="end" fill="#633206">({ways_lbl} / 36)</text>
</svg>
"""
        (OUT_ASSETS / f"vec_dice_probability_{lang}.svg").write_text(svg_dice, encoding="utf-8")


def main() -> None:
    OUT_ASSETS.mkdir(parents=True, exist_ok=True)

    # 1. Official Mochi mascot logo (`assets/klastos_logo.jpeg`) -> 1200x1200 300 DPI crisp monochrome PNG
    logo_src = REPO_ROOT / "assets" / "klastos_logo.jpeg"
    w, h, rgb_rows = decode_via_sips_bmp(logo_src, resize_wh=(1200, 1200))
    gray_logo = convert_to_gray_rows(w, rgb_rows, build_lut_logo())
    logo_out = OUT_ASSETS / "klastos_logo_300dpi.png"
    write_grayscale_300dpi_png(logo_out, w, h, gray_logo)
    print(f"[assets] {logo_out.relative_to(REPO_ROOT)}: {w}x{h} 8-bit Grayscale @ 300 DPI")

    # 1b. Inverted Volume I Dark-Cover Mochi Logo (`#F0F6FC` white contour on `#0D1117` charcoal @ 300 DPI)
    dark_logo_rows = build_dark_cover_logo_rows(w, rgb_rows)
    dark_logo_out = OUT_ASSETS / "klastos_logo_300dpi_darkcover.png"
    write_rgb_300dpi_png(dark_logo_out, w, h, dark_logo_rows)
    print(f"[assets] {dark_logo_out.relative_to(REPO_ROOT)}: {w}x{h} Inverted #F0F6FC on #0D1117 @ 300 DPI")

    # 1c. Warm Cream Volume II Cover Mochi Logo (`#231C18` warm charcoal ink on `#FFFDF8` cream @ 300 DPI)
    warm_logo_rows = build_warm_cover_logo_rows(w, rgb_rows)
    warm_logo_out = OUT_ASSETS / "klastos_logo_300dpi_warmcover.png"
    write_rgb_300dpi_png(warm_logo_out, w, h, warm_logo_rows)
    print(f"[assets] {warm_logo_out.relative_to(REPO_ROOT)}: {w}x{h} Warm Charcoal #231C18 on #FFFDF8 @ 300 DPI")

    # 1d. Blueprint Indigo Volume III Cover Mochi Logo (`#F4F7FB` crisp contour on `#0B192C` indigo @ 300 DPI)
    ai_logo_rows = build_ai_cover_logo_rows(w, rgb_rows)
    ai_logo_out = OUT_ASSETS / "klastos_logo_300dpi_aicover.png"
    write_rgb_300dpi_png(ai_logo_out, w, h, ai_logo_rows)
    print(f"[assets] {ai_logo_out.relative_to(REPO_ROOT)}: {w}x{h} Crisp Ivory #F4F7FB on #0B192C @ 300 DPI")

    ai_rgba_rows = build_ai_cover_logo_rgba_rows(w, rgb_rows)
    ai_rgba_out = OUT_ASSETS / "klastos_logo_300dpi_aicover_rgba.png"
    write_rgba_300dpi_png(ai_rgba_out, w, h, ai_rgba_rows)
    print(f"[assets] {ai_rgba_out.relative_to(REPO_ROOT)}: {w}x{h} Transparent-Exterior Ivory #F4F7FB RGBA @ 300 DPI")

    # 2. Six custom Mochi textbook illustrations (`1344x756` warm color RGB @ 300 DPI)
    manual_imgs = [
        "ch1_history_pioneers.jpg",
        "ch3_memory_boxes.jpg",
        "ch6_function_machine.jpg",
        "ch7_list_lockers.jpg",
        "ch8_treasure_axes.jpg",
        "ch9_shapes_compass.jpg",
    ]
    for img_name in manual_imgs:
        src = REPO_ROOT / "docs" / "assets" / "manual" / img_name
        iw, ih, irgb = decode_via_sips_bmp(src)
        stem = Path(img_name).stem + ".png"
        dest = OUT_ASSETS / stem
        write_rgb_300dpi_png(dest, iw, ih, irgb)
        print(f"[assets] {dest.relative_to(REPO_ROOT)}: {iw}x{ih} Warm Color RGB @ 300 DPI")

    # 3. Seven live KlastOS QEMU screenshots (`1024x768` -> `2048x1536` 2x nearest-neighbor >530 DPI!)
    screenshots = [
        ("boot_splash.png", False),
        ("desktop_tiling.png", True),
        ("tui_dialog_ask.png", True),
        ("tui_dialog_msg.png", True),
        ("tui_dialog_choice.png", True),
        ("geo_braille_and_pixel_window.png", True),
        ("geo_dialog_and_window.png", True),
    ]
    for s_name, inv in screenshots:
        src = REPO_ROOT / "docs" / "assets" / "screenshots" / s_name
        sw, sh, srgb = decode_via_sips_bmp(src)
        uw, uh, ugray = convert_terminal_screenshot_print_friendly(sw, sh, srgb, invert_for_paper=inv)
        dest = OUT_ASSETS / s_name
        write_grayscale_300dpi_png(dest, uw, uh, ugray)
        mode_lbl = "ink-on-paper grayscale" if inv else "midnight grayscale"
        print(f"[assets] {dest.relative_to(REPO_ROOT)}: {uw}x{uh} ({mode_lbl}) @ 300 DPI")

    # 4. Vector SVG geometry, file-tree, probability, electronics, OS & AI architecture plates (infinite DPI)
    write_vector_geometry_svgs()
    write_os_manual_vector_svgs()
    generate_electronics_svgs()
    generate_ai_svgs()
    print("[assets] Generated 52 vector SVG geometry, file-tree, dice, electronics, OS & AI plates (EN & RO)")


if __name__ == "__main__":
    main()
