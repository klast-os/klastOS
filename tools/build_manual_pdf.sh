#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 KlastOS Contributors
#
# Reproducible Blurb.com 6 x 9 in (152.4 x 228.6 mm) Print-Ready PDF & Cover Build Pipeline
#
# Modes:
#   bash tools/build_manual_pdf.sh --all         (default: builds paperback Volumes I, II & III in dist/print/)
#   bash tools/build_manual_pdf.sh --os          (builds paperback Volume I in dist/print/)
#   bash tools/build_manual_pdf.sh --kids        (builds paperback Volume II in dist/print/)
#   bash tools/build_manual_pdf.sh --ai          (builds paperback Volume III in dist/print/)
#   bash tools/build_manual_pdf.sh --wireo       (builds Wire-O Softcover Volumes I, II & III in dist/print/wireo/)
#   bash tools/build_manual_pdf.sh --wireo-os    (builds Wire-O Softcover Volume I in dist/print/wireo/)
#   bash tools/build_manual_pdf.sh --wireo-kids  (builds Wire-O Softcover Volume II in dist/print/wireo/)
#   bash tools/build_manual_pdf.sh --wireo-ai    (builds Wire-O Softcover Volume III in dist/print/wireo/)
#
# Outputs in dist/print/:
#   Volume I (Technical Reference — Inverted #0D1117 Dark Charcoal Cover):
#     - dist/print/klastos-system-manual-en-6x9.pdf
#     - dist/print/klastos-system-manual-ro-6x9.pdf
#     - dist/print/os-cover-front-en.pdf & .png   (6.25 x 9.25 in = 1875 x 2775 px @ 300 DPI)
#     - dist/print/os-cover-front-ro.pdf & .png   (6.25 x 9.25 in = 1875 x 2775 px @ 300 DPI)
#   Volume II (Kids' Educational Edition — Warm Light Cover):
#     - dist/print/klastscript-manual-en-6x9.pdf
#     - dist/print/klastscript-manual-ro-6x9.pdf
#     - dist/print/cover-front-en.pdf & .png      (6.25 x 9.25 in = 1875 x 2775 px @ 300 DPI)
#     - dist/print/cover-front-ro.pdf & .png      (6.25 x 9.25 in = 1875 x 2775 px @ 300 DPI)
#   Volume III (AI & Nano-Transformer Edition — Deep Blueprint Indigo #0B192C Cover):
#     - dist/print/klastos-ai-manual-en-6x9.pdf
#     - dist/print/klastos-ai-manual-ro-6x9.pdf
#     - dist/print/ai-cover-front-en.pdf & .png   (6.25 x 9.25 in = 1875 x 2775 px @ 300 DPI)
#     - dist/print/ai-cover-front-ro.pdf & .png   (6.25 x 9.25 in = 1875 x 2775 px @ 300 DPI)

set -euo pipefail

MODE="${1:---all}"
BUILD_OS=0
BUILD_KIDS=0
BUILD_AI=0
WIREO_MODE=0

case "$MODE" in
    --all)
        BUILD_OS=1
        BUILD_KIDS=1
        BUILD_AI=1
        ;;
    --os)
        BUILD_OS=1
        ;;
    --kids)
        BUILD_KIDS=1
        ;;
    --ai)
        BUILD_AI=1
        ;;
    --wireo)
        BUILD_OS=1
        BUILD_KIDS=1
        BUILD_AI=1
        WIREO_MODE=1
        ;;
    --wireo-os)
        BUILD_OS=1
        WIREO_MODE=1
        ;;
    --wireo-kids)
        BUILD_KIDS=1
        WIREO_MODE=1
        ;;
    --wireo-ai)
        BUILD_AI=1
        WIREO_MODE=1
        ;;
    *)
        echo "[ERROR] Unknown mode '$MODE'. Expected --all, --os, --kids, --ai, --wireo, --wireo-os, --wireo-kids, or --wireo-ai." >&2
        exit 1
        ;;
esac

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

# Locate `typst` binary
if command -v typst >/dev/null 2>&1; then
    TYPST_BIN="$(command -v typst)"
elif [ -x "/opt/homebrew/bin/typst" ]; then
    TYPST_BIN="/opt/homebrew/bin/typst"
elif [ -x "/usr/local/bin/typst" ]; then
    TYPST_BIN="/usr/local/bin/typst"
else
    echo "[ERROR] 'typst' is not installed. Install with: brew install typst" >&2
    exit 1
fi

echo "==> Using Typst: $("$TYPST_BIN" --version) (mode: $MODE)"

# Auto-detect best installed sans-serif body font with full Romanian diacritic coverage
AVAILABLE_FONTS="$("$TYPST_BIN" fonts)"
BODY_FONT=""
for candidate in "Helvetica Neue" "Inter" "Liberation Sans" "DejaVu Sans" "Arial"; do
    if printf '%s\n' "$AVAILABLE_FONTS" | grep -Fxq "$candidate"; then
        BODY_FONT="$candidate"
        break
    fi
done
if [ -z "$BODY_FONT" ]; then
    echo "[ERROR] No suitable sans-serif font found in 'typst fonts'." >&2
    exit 1
fi
EMOJI_FONT=""
HAS_EMOJI="0"
for ecand in "Apple Color Emoji" "Noto Color Emoji" "Noto Emoji"; do
    if printf '%s\n' "$AVAILABLE_FONTS" | grep -Fxq "$ecand"; then
        EMOJI_FONT="$ecand"
        HAS_EMOJI="1"
        break
    fi
done
echo "==> Selected Body Sans-Serif Font: $BODY_FONT | Emoji Font: ${EMOJI_FONT:-vector-fallback} (Code: DejaVu Sans Mono)"

compile_typst_strict() {
    local err_log
    err_log="$(mktemp)"
    if ! "$TYPST_BIN" compile "$@" 2>"$err_log"; then
        cat "$err_log" >&2
        rm -f "$err_log"
        exit 1
    fi
    if [ -s "$err_log" ]; then
        echo "[ERROR] Typst emitted warnings during compilation:" >&2
        cat "$err_log" >&2
        rm -f "$err_log"
        exit 1
    fi
    rm -f "$err_log"
}

echo "==> Preparing 300 DPI print assets, dark-cover Mochi contour & monochrome vector SVG diagrams..."
python3 tools/prepare_print_assets.py

# In paperback mode, remove legacy 5x8 interior PDFs; in Wire-O mode, never touch dist/print/*.pdf!
if [ "$WIREO_MODE" -eq 0 ]; then
    rm -f dist/print/*-5x8.pdf
else
    mkdir -p dist/print/wireo
fi

PREFLIGHT_PDFS=()
COVER_PNGS=()

if [ "$WIREO_MODE" -eq 1 ]; then
    if [ "$BUILD_OS" -eq 1 ]; then
        echo "==> [Volume I • Wire-O] Generating KlastOS Wire-O Typst manuscripts (>=72 even pages, 22mm gutter) & front/back covers..."
        python3 tools/compile_os_manual_typst.py --wireo

        echo "==> [Volume I • Wire-O] Compiling Blurb 6x9 Wire-O interior PDFs & spineless #0D1117 Front/Back Covers..."
        for lang in en ro; do
            compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" \
                "dist/print/build/os-manual-${lang}-wireo.typ" \
                "dist/print/wireo/klastos-system-manual-${lang}-wireo-6x9.pdf"

            compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" \
                "dist/print/build/os-cover-front-${lang}-wireo.typ" \
                "dist/print/wireo/os-cover-front-${lang}-wireo.pdf"

            compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" --ppi 300 \
                "dist/print/build/os-cover-front-${lang}-wireo.typ" \
                "dist/print/wireo/os-cover-front-${lang}-wireo.png"

            compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" \
                "dist/print/build/os-cover-back-${lang}-wireo.typ" \
                "dist/print/wireo/os-cover-back-${lang}-wireo.pdf"

            compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" --ppi 300 \
                "dist/print/build/os-cover-back-${lang}-wireo.typ" \
                "dist/print/wireo/os-cover-back-${lang}-wireo.png"

            PREFLIGHT_PDFS+=("dist/print/wireo/klastos-system-manual-${lang}-wireo-6x9.pdf")
            COVER_PNGS+=(
                "dist/print/wireo/os-cover-front-${lang}-wireo.png"
                "dist/print/wireo/os-cover-back-${lang}-wireo.png"
            )
        done
    fi

    if [ "$BUILD_KIDS" -eq 1 ]; then
        echo "==> [Volume II • Wire-O] Generating KlastScript & Mochi Wire-O Typst manuscripts (22mm gutter) & front/back covers..."
        python3 tools/compile_manual_typst.py --wireo

        echo "==> [Volume II • Wire-O] Compiling Blurb 6x9 Wire-O interior PDFs & spineless Warm Light Front/Back Covers..."
        for lang in en ro; do
            compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" \
                --input "emoji_font=$EMOJI_FONT" --input "has_emoji=$HAS_EMOJI" \
                "dist/print/build/manual-${lang}-wireo.typ" \
                "dist/print/wireo/klastscript-manual-${lang}-wireo-6x9.pdf"

            compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" \
                "dist/print/build/cover-front-${lang}-wireo.typ" \
                "dist/print/wireo/cover-front-${lang}-wireo.pdf"

            compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" --ppi 300 \
                "dist/print/build/cover-front-${lang}-wireo.typ" \
                "dist/print/wireo/cover-front-${lang}-wireo.png"

            compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" \
                "dist/print/build/cover-back-${lang}-wireo.typ" \
                "dist/print/wireo/cover-back-${lang}-wireo.pdf"

            compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" --ppi 300 \
                "dist/print/build/cover-back-${lang}-wireo.typ" \
                "dist/print/wireo/cover-back-${lang}-wireo.png"

            PREFLIGHT_PDFS+=("dist/print/wireo/klastscript-manual-${lang}-wireo-6x9.pdf")
            COVER_PNGS+=(
                "dist/print/wireo/cover-front-${lang}-wireo.png"
                "dist/print/wireo/cover-back-${lang}-wireo.png"
            )
        done
    fi

    if [ "$BUILD_AI" -eq 1 ]; then
        echo "==> [Volume III • Wire-O] Generating AI Demystified Wire-O Typst manuscripts (22mm gutter) & front/back covers..."
        python3 tools/compile_ai_manual_typst.py --wireo

        echo "==> [Volume III • Wire-O] Compiling Blurb 6x9 Wire-O interior PDFs & spineless #0B192C Front/Back Covers..."
        for lang in en ro; do
            compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" \
                --input "emoji_font=$EMOJI_FONT" --input "has_emoji=$HAS_EMOJI" \
                "dist/print/build/ai-manual-${lang}-wireo.typ" \
                "dist/print/wireo/klastos-ai-manual-${lang}-wireo-6x9.pdf"

            compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" \
                "dist/print/build/ai-cover-front-${lang}-wireo.typ" \
                "dist/print/wireo/ai-cover-front-${lang}-wireo.pdf"

            compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" --ppi 300 \
                "dist/print/build/ai-cover-front-${lang}-wireo.typ" \
                "dist/print/wireo/ai-cover-front-${lang}-wireo.png"

            compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" \
                "dist/print/build/ai-cover-back-${lang}-wireo.typ" \
                "dist/print/wireo/ai-cover-back-${lang}-wireo.pdf"

            compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" --ppi 300 \
                "dist/print/build/ai-cover-back-${lang}-wireo.typ" \
                "dist/print/wireo/ai-cover-back-${lang}-wireo.png"

            PREFLIGHT_PDFS+=("dist/print/wireo/klastos-ai-manual-${lang}-wireo-6x9.pdf")
            COVER_PNGS+=(
                "dist/print/wireo/ai-cover-front-${lang}-wireo.png"
                "dist/print/wireo/ai-cover-back-${lang}-wireo.png"
            )
        done
    fi
else
    if [ "$BUILD_OS" -eq 1 ]; then
        echo "==> [Volume I] Generating KlastOS System Architecture & User Manual Typst manuscripts & dark covers..."
        python3 tools/compile_os_manual_typst.py

        echo "==> [Volume I] Compiling Blurb 6x9 interior PDFs & 300 DPI #0D1117 Front Covers (zero-warning mode)..."
        compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" \
            dist/print/build/os-manual-en.typ dist/print/klastos-system-manual-en-6x9.pdf

        compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" \
            dist/print/build/os-manual-ro.typ dist/print/klastos-system-manual-ro-6x9.pdf

        compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" \
            dist/print/build/os-cover-front-en.typ dist/print/os-cover-front-en.pdf

        compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" --ppi 300 \
            dist/print/build/os-cover-front-en.typ dist/print/os-cover-front-en.png

        compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" \
            dist/print/build/os-cover-front-ro.typ dist/print/os-cover-front-ro.pdf

        compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" --ppi 300 \
            dist/print/build/os-cover-front-ro.typ dist/print/os-cover-front-ro.png

        PREFLIGHT_PDFS+=("dist/print/klastos-system-manual-en-6x9.pdf" "dist/print/klastos-system-manual-ro-6x9.pdf")
        COVER_PNGS+=("dist/print/os-cover-front-en.png" "dist/print/os-cover-front-ro.png")
    fi

    if [ "$BUILD_KIDS" -eq 1 ]; then
        echo "==> [Volume II] Generating KlastScript & Mochi Typst manuscripts & warm light front covers..."
        python3 tools/compile_manual_typst.py

        echo "==> [Volume II] Compiling Blurb 6x9 interior PDFs & 300 DPI Warm Light Front Covers (zero-warning mode)..."
        compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" \
            --input "emoji_font=$EMOJI_FONT" --input "has_emoji=$HAS_EMOJI" \
            dist/print/build/manual-en.typ dist/print/klastscript-manual-en-6x9.pdf

        compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" \
            --input "emoji_font=$EMOJI_FONT" --input "has_emoji=$HAS_EMOJI" \
            dist/print/build/manual-ro.typ dist/print/klastscript-manual-ro-6x9.pdf

        compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" \
            dist/print/build/cover-front-en.typ dist/print/cover-front-en.pdf

        compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" --ppi 300 \
            dist/print/build/cover-front-en.typ dist/print/cover-front-en.png

        compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" \
            dist/print/build/cover-front-ro.typ dist/print/cover-front-ro.pdf

        compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" --ppi 300 \
            dist/print/build/cover-front-ro.typ dist/print/cover-front-ro.png

        PREFLIGHT_PDFS+=("dist/print/klastscript-manual-en-6x9.pdf" "dist/print/klastscript-manual-ro-6x9.pdf")
        COVER_PNGS+=("dist/print/cover-front-en.png" "dist/print/cover-front-ro.png")
    fi

    if [ "$BUILD_AI" -eq 1 ]; then
        echo "==> [Volume III] Generating AI Demystified & Nano-Transformer Typst manuscripts & #0B192C front covers..."
        python3 tools/compile_ai_manual_typst.py

        echo "==> [Volume III] Compiling Blurb 6x9 interior PDFs & 300 DPI #0B192C Front Covers (zero-warning mode)..."
        compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" \
            --input "emoji_font=$EMOJI_FONT" --input "has_emoji=$HAS_EMOJI" \
            dist/print/build/ai-manual-en.typ dist/print/klastos-ai-manual-en-6x9.pdf

        compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" \
            --input "emoji_font=$EMOJI_FONT" --input "has_emoji=$HAS_EMOJI" \
            dist/print/build/ai-manual-ro.typ dist/print/klastos-ai-manual-ro-6x9.pdf

        compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" \
            dist/print/build/ai-cover-front-en.typ dist/print/ai-cover-front-en.pdf

        compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" --ppi 300 \
            dist/print/build/ai-cover-front-en.typ dist/print/ai-cover-front-en.png

        compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" \
            dist/print/build/ai-cover-front-ro.typ dist/print/ai-cover-front-ro.pdf

        compile_typst_strict --root dist/print --input "body_font=$BODY_FONT" --ppi 300 \
            dist/print/build/ai-cover-front-ro.typ dist/print/ai-cover-front-ro.png

        PREFLIGHT_PDFS+=("dist/print/klastos-ai-manual-en-6x9.pdf" "dist/print/klastos-ai-manual-ro-6x9.pdf")
        COVER_PNGS+=("dist/print/ai-cover-front-en.png" "dist/print/ai-cover-front-ro.png")
    fi
fi

# Stamp explicit 300 DPI PNG `pHYs` chunk (11811 px/m) onto all rendered cover PNGs
python3 - "${COVER_PNGS[@]}" <<'PY'
import struct, sys, zlib
from pathlib import Path

def stamp_300dpi_phys(png_path: Path) -> None:
    data = png_path.read_bytes()
    assert data[:8] == b"\x89PNG\r\n\x1a\n"
    phys_payload = struct.pack(">IIB", 11811, 11811, 1)
    phys_crc = zlib.crc32(b"pHYs" + phys_payload) & 0xFFFFFFFF
    phys_chunk = struct.pack(">I", 9) + b"pHYs" + phys_payload + struct.pack(">I", phys_crc)

    out = bytearray(data[:8])
    pos = 8
    inserted = False
    while pos < len(data):
        length = struct.unpack_from(">I", data, pos)[0]
        ctype = data[pos + 4 : pos + 8]
        chunk_end = pos + 12 + length
        if ctype == b"pHYs":
            pos = chunk_end
            continue
        out.extend(data[pos:chunk_end])
        if ctype == b"IHDR" and not inserted:
            out.extend(phys_chunk)
            inserted = True
        pos = chunk_end
    png_path.write_bytes(bytes(out))

for arg in sys.argv[1:]:
    stamp_300dpi_phys(Path(arg))
PY

echo "==> Running Blurb 6x9 Preflight & Spine/Cover Wrap Calculator..."
python3 tools/blurb_spine.py "${PREFLIGHT_PDFS[@]}"
