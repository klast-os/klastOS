#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 KlastOS Contributors
"""
Inspects the exact page count and MediaBox trim dimensions of the generated
Blurb 5 x 8 in (127 x 203.2 mm) interior PDFs and prints exact Blurb Cover Wrap
dimensions (Back Cover + Spine + Front Cover + 0.125 in Bleeds on all outer edges)
in inches, millimeters, PDF points, and 300 DPI pixels.

Usage:
    python3 tools/blurb_spine.py
    python3 tools/blurb_spine.py dist/print/klastscript-manual-en-5x8.pdf
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
DEFAULT_PDFS = [
    REPO_ROOT / "dist" / "print" / "klastos-system-manual-en-5x8.pdf",
    REPO_ROOT / "dist" / "print" / "klastos-system-manual-ro-5x8.pdf",
    REPO_ROOT / "dist" / "print" / "klastscript-manual-en-5x8.pdf",
    REPO_ROOT / "dist" / "print" / "klastscript-manual-ro-5x8.pdf",
]

# Blurb 5 x 8 in Trade Book physical constants
TRIM_W_IN = 5.000
TRIM_H_IN = 8.000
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


def print_report(pdf_path: Path) -> int:
    if not pdf_path.is_file():
        print(f"[ERROR] PDF not found: {pdf_path}", file=sys.stderr)
        return 1

    pages, mbox = inspect_pdf(pdf_path)
    size_kb = pdf_path.stat().st_size / 1024.0

    print("=" * 78)
    print(f"  BLURB 5x8 TRADE BOOK PREFLIGHT & COVER WRAP CALCULATOR")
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
        f"Divisible by 6 (5x8 signature rule) [{'OK' if mod6_ok else f'WARN: {pages} % 6 = {pages % 6}'}]"
    )
    print("-" * 78)

    # Front cover standalone (already exported at `dist/print/cover-front-{en,ro}.{pdf,png}`)
    fc_w_in = TRIM_W_IN + 2 * BLEED_IN  # 5.250 in
    fc_h_in = TRIM_H_IN + 2 * BLEED_IN  # 8.250 in
    print(
        f"  Single Front Cover (with 0.125\" bleed all edges):\n"
        f"    {fc_w_in:.3f} x {fc_h_in:.3f} in  |  "
        f"{fc_w_in * INCH_TO_MM:.2f} x {fc_h_in * INCH_TO_MM:.2f} mm  |  "
        f"{round(fc_w_in * DPI)} x {round(fc_h_in * DPI)} px @ 300 DPI"
    )
    print("-" * 78)
    print("  Full Softcover Wrap (0.125\" Bleed + 5.000\" Back + Spine + 5.000\" Front + 0.125\" Bleed):")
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
    targets = [Path(a) for a in sys.argv[1:]] if len(sys.argv) > 1 else DEFAULT_PDFS
    rc = 0
    for p in targets:
        rc |= print_report(p)
    return rc


if __name__ == "__main__":
    sys.exit(main())
