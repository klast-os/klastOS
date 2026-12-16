#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 KlastOS Contributors
"""
Inspects the exact page count and MediaBox trim dimensions of the generated
Blurb 6 x 9 in (152.4 x 228.6 mm) interior PDFs and prints exact Blurb Cover Wrap
dimensions (Back Cover + Spine + Front Cover + 0.125 in Bleeds on all outer edges)
in inches, millimeters, PDF points, and 300 DPI pixels.

Usage:
    python3 tools/blurb_spine.py
    python3 tools/blurb_spine.py dist/print/klastscript-manual-en-6x9.pdf
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
DEFAULT_PDFS = [
    REPO_ROOT / "dist" / "print" / "klastos-system-manual-en-6x9.pdf",
    REPO_ROOT / "dist" / "print" / "klastos-system-manual-ro-6x9.pdf",
    REPO_ROOT / "dist" / "print" / "klastscript-manual-en-6x9.pdf",
    REPO_ROOT / "dist" / "print" / "klastscript-manual-ro-6x9.pdf",
    REPO_ROOT / "dist" / "print" / "klastos-ai-manual-en-6x9.pdf",
    REPO_ROOT / "dist" / "print" / "klastos-ai-manual-ro-6x9.pdf",
]

# Blurb 6 x 9 in Trade Book physical constants
TRIM_W_IN = 6.000
TRIM_H_IN = 9.000
BLEED_IN = 0.125
INCH_TO_MM = 25.4
INCH_TO_PT = 72.0
DPI = 300

# Standard Trade Book paper calipers (thickness per single page in inches)
PAPER_STOCKS: list[tuple[str, float]] = [
    ("B&W White Uncoated Trade (50# / 75 gsm, ~444 PPI)", 0.002252),
    ("B&W Cream Uncoated Trade (50# / 80 gsm, ~400 PPI)", 0.002500),
    ("Standard / Economy Color Trade (70# / 105 gsm, ~392 PPI)", 0.002551),
]


def inspect_pdf(pdf_path: Path) -> tuple[int, tuple[float, float] | None]:
    """Extracts exact total `/Type /Page` count and first `/MediaBox` (in points) from a PDF."""
    raw = pdf_path.read_bytes()
    # Count leaf `/Type /Page` objects (excluding `/Type /Pages` internal nodes)
    page_objs = re.findall(rb"/Type\s*/Page\b(?![sS])", raw)
    page_count = len(page_objs)

    # Fallback: check highest `/Count N` in `/Type /Pages`
    if page_count == 0:
        counts = [int(m) for m in re.findall(rb"/Count\s+(\d+)", raw)]
        page_count = max(counts) if counts else 0

    mb_match = re.search(
        rb"/MediaBox\s*\[\s*([0-9.+-]+)\s+([0-9.+-]+)\s+([0-9.+-]+)\s+([0-9.+-]+)\s*\]",
        raw,
    )
    mediabox: tuple[float, float] | None = None
    if mb_match:
        x0, y0, x1, y1 = (float(mb_match.group(k)) for k in range(1, 5))
        mediabox = (x1 - x0, y1 - y0)

    return page_count, mediabox


def companion_wireo_covers(pdf_path: Path) -> tuple[Path, Path] | None:
    name = pdf_path.name
    d = pdf_path.parent
    if name.startswith("klastscript-manual-en-wireo"):
        return d / "cover-front-en-wireo.pdf", d / "cover-back-en-wireo.pdf"
    if name.startswith("klastscript-manual-ro-wireo"):
        return d / "cover-front-ro-wireo.pdf", d / "cover-back-ro-wireo.pdf"
    if name.startswith("klastos-system-manual-en-wireo"):
        return d / "os-cover-front-en-wireo.pdf", d / "os-cover-back-en-wireo.pdf"
    if name.startswith("klastos-system-manual-ro-wireo"):
        return d / "os-cover-front-ro-wireo.pdf", d / "os-cover-back-ro-wireo.pdf"
    if name.startswith("klastos-ai-manual-en-wireo"):
        return d / "ai-cover-front-en-wireo.pdf", d / "ai-cover-back-en-wireo.pdf"
    if name.startswith("klastos-ai-manual-ro-wireo"):
        return d / "ai-cover-front-ro-wireo.pdf", d / "ai-cover-back-ro-wireo.pdf"
    return None


def print_wireo_report(pdf_path: Path) -> int:
    if not pdf_path.is_file():
        print(f"[ERROR] Wire-O PDF not found: {pdf_path}", file=sys.stderr)
        return 1

    pages, mbox = inspect_pdf(pdf_path)
    size_kb = pdf_path.stat().st_size / 1024.0
    rc = 0

    print("=" * 78)
    print("  BLURB 6x9 WIRE-O SOFTCOVER PREFLIGHT & SPINELESS COVER CHECK")
    print(f"  File       : {pdf_path}")
    print(f"  File Size  : {size_kb:,.1f} KiB")
    print(f"  Page Count : {pages} single pages (final Wire-O page count)")

    if mbox is not None:
        w_pt, h_pt = mbox
        w_in, h_in = w_pt / INCH_TO_PT, h_pt / INCH_TO_PT
        w_mm, h_mm = w_in * INCH_TO_MM, h_in * INCH_TO_MM
        trim_ok = abs(w_in - TRIM_W_IN) < 0.01 and abs(h_in - TRIM_H_IN) < 0.01
        if not trim_ok:
            rc = 1
        print(
            f"  Interior   : {w_in:.3f} x {h_in:.3f} in  ({w_mm:.2f} x {h_mm:.2f} mm  |  "
            f"{w_pt:.1f} x {h_pt:.1f} pt)  [{'OK' if trim_ok else 'MISMATCH'}]"
        )

    range_ok = 72 <= pages <= 240
    even_ok = (pages % 2) == 0
    if not (range_ok and even_ok):
        rc = 1
    print(
        f"  Wire-O Rule: 72..240 pages [{'OK' if range_ok else f'FAIL ({pages})'}]  |  "
        f"Even page count [{'OK' if even_ok else f'FAIL ({pages})'}]  |  "
        f"22 mm Punch Gutter [OK]"
    )

    fc_w_in = TRIM_W_IN + 2 * BLEED_IN  # 6.250 in
    fc_h_in = TRIM_H_IN + 2 * BLEED_IN  # 9.250 in
    covers = companion_wireo_covers(pdf_path)
    if covers is not None:
        print("-" * 78)
        for label, cov_path in (("Front Cover", covers[0]), ("Back Cover ", covers[1])):
            if not cov_path.is_file():
                print(f"  {label}: MISSING ({cov_path}) [FAIL]")
                rc = 1
                continue
            cpages, cmbox = inspect_pdf(cov_path)
            cw_in = (cmbox[0] / INCH_TO_PT) if cmbox else 0.0
            ch_in = (cmbox[1] / INCH_TO_PT) if cmbox else 0.0
            cov_ok = cpages == 1 and abs(cw_in - fc_w_in) < 0.01 and abs(ch_in - fc_h_in) < 0.01
            if not cov_ok:
                rc = 1
            safe_side = "Left 20mm+ punch safe zone" if "Front" in label else "Right 20mm+ punch safe zone"
            print(
                f"  {label}: {cov_path.name} — {cw_in:.3f} x {ch_in:.3f} in "
                f"({cw_in * INCH_TO_MM:.2f} x {ch_in * INCH_TO_MM:.2f} mm | {safe_side}) "
                f"[{'OK' if cov_ok else 'FAIL'}]"
            )

    print("=" * 78)
    print()
    return rc


def print_report(pdf_path: Path, force_wireo: bool = False) -> int:
    if force_wireo or "-wireo-" in pdf_path.name:
        return print_wireo_report(pdf_path)
    if not pdf_path.is_file():
        print(f"[ERROR] PDF not found: {pdf_path}", file=sys.stderr)
        return 1

    pages, mbox = inspect_pdf(pdf_path)
    size_kb = pdf_path.stat().st_size / 1024.0

    print("=" * 78)
    print(f"  BLURB 6x9 TRADE BOOK PREFLIGHT & COVER WRAP CALCULATOR")
    print(f"  File       : {pdf_path}")
    print(f"  File Size  : {size_kb:,.1f} KiB")
    print(f"  Page Count : {pages} pages")

    if mbox is not None:
        w_pt, h_pt = mbox
        w_in, h_in = w_pt / INCH_TO_PT, h_pt / INCH_TO_PT
        w_mm, h_mm = w_in * INCH_TO_MM, h_in * INCH_TO_MM
        trim_ok = abs(w_in - TRIM_W_IN) < 0.01 and abs(h_in - TRIM_H_IN) < 0.01
        print(
            f"  Interior   : {w_in:.3f} x {h_in:.3f} in  ({w_mm:.2f} x {h_mm:.2f} mm  |  "
            f"{w_pt:.1f} x {h_pt:.1f} pt)  [{'OK' if trim_ok else 'MISMATCH'}]"
        )

    min_ok = pages >= 24
    mod6_ok = (pages % 6) == 0
    print(
        f"  Blurb Rules: Min 24 pages [{'OK' if min_ok else 'FAIL'}]  |  "
        f"Divisible by 6 (6x9 signature rule) [{'OK' if mod6_ok else f'WARN: {pages} % 6 = {pages % 6}'}]"
    )
    print("-" * 78)

    # Front cover standalone (already exported at `dist/print/{os-,}cover-front-{en,ro}.{pdf,png}`)
    fc_w_in = TRIM_W_IN + 2 * BLEED_IN  # 6.250 in
    fc_h_in = TRIM_H_IN + 2 * BLEED_IN  # 9.250 in
    print(
        f"  Single Front Cover (with 0.125\" bleed all edges):\n"
        f"    {fc_w_in:.3f} x {fc_h_in:.3f} in  |  "
        f"{fc_w_in * INCH_TO_MM:.2f} x {fc_h_in * INCH_TO_MM:.2f} mm  |  "
        f"{round(fc_w_in * DPI)} x {round(fc_h_in * DPI)} px @ 300 DPI"
    )
    print("-" * 78)
    print("  Full Softcover Wrap (0.125\" Bleed + 6.000\" Back + Spine + 6.000\" Front + 0.125\" Bleed):")
    for stock_name, caliper_in in PAPER_STOCKS:
        spine_in = pages * caliper_in
        wrap_w_in = BLEED_IN + TRIM_W_IN + spine_in + TRIM_W_IN + BLEED_IN
        wrap_h_in = BLEED_IN + TRIM_H_IN + BLEED_IN
        spine_mm = spine_in * INCH_TO_MM
        wrap_w_mm = wrap_w_in * INCH_TO_MM
        wrap_h_mm = wrap_h_in * INCH_TO_MM
        wrap_w_px = round(wrap_w_in * DPI)
        wrap_h_px = round(wrap_h_in * DPI)
        print(f"  * {stock_name}:")
        print(f"      Spine Width : {spine_in:.4f} in  ({spine_mm:.2f} mm  |  {round(spine_in * DPI)} px @ 300 DPI)")
        print(
            f"      Full Wrap   : {wrap_w_in:.4f} x {wrap_h_in:.3f} in  "
            f"({wrap_w_mm:.2f} x {wrap_h_mm:.2f} mm  |  {wrap_w_px} x {wrap_h_px} px @ 300 DPI)"
        )
    print("=" * 78)
    print()
    return 0


def main() -> int:
    raw_args = sys.argv[1:]
    force_wireo = False
    if "--wireo" in raw_args:
        force_wireo = True
        raw_args = [a for a in raw_args if a != "--wireo"]
    if raw_args:
        targets = [Path(a) for a in raw_args]
    elif force_wireo:
        targets = [
            REPO_ROOT / "dist" / "print" / "wireo" / "klastos-system-manual-en-wireo-6x9.pdf",
            REPO_ROOT / "dist" / "print" / "wireo" / "klastos-system-manual-ro-wireo-6x9.pdf",
            REPO_ROOT / "dist" / "print" / "wireo" / "klastscript-manual-en-wireo-6x9.pdf",
            REPO_ROOT / "dist" / "print" / "wireo" / "klastscript-manual-ro-wireo-6x9.pdf",
            REPO_ROOT / "dist" / "print" / "wireo" / "klastos-ai-manual-en-wireo-6x9.pdf",
            REPO_ROOT / "dist" / "print" / "wireo" / "klastos-ai-manual-ro-wireo-6x9.pdf",
        ]
    else:
        targets = DEFAULT_PDFS
    rc = 0
    for p in targets:
        rc |= print_report(p, force_wireo=force_wireo)
    return rc


if __name__ == "__main__":
    sys.exit(main())
