#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 KlastOS Contributors
"""
Generates 15 bilingual (30 total: EN & RO) pure-vector SVG electronics, board-comparison,
& breadboard wiring diagrams for Chapter 12 ("Electronics & Physical Computing") of the
KlastScript textbook and Chapter 2 of the KlastOS System Manual, writing them to both
`dist/print/assets/` (for infinite-DPI Blurb 6x9 Typst print embedding) and
`docs/assets/manual/` (for Markdown readers & GitHub Pages).
"""

from __future__ import annotations

import xml.etree.ElementTree as ET
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
PRINT_ASSETS = REPO_ROOT / "dist" / "print" / "assets"
DOC_MANUAL_ASSETS = REPO_ROOT / "docs" / "assets" / "manual"

FONT_SANS = "Helvetica Neue, Inter, Liberation Sans, DejaVu Sans, Arial, sans-serif"
FONT_MONO = "DejaVu Sans Mono, Menlo, Liberation Mono, monospace"


def esc(text: str) -> str:
    return (
        text.replace("&", "&amp;")
        .replace("<", "&lt;")
        .replace(">", "&gt;")
        .replace('"', "&quot;")
    )


def save_svg(name: str, content: str) -> None:
    # Strict XML parse check so Typst never encounters malformed SVG markup
    ET.fromstring(content.encode("utf-8"))
    for folder in (PRINT_ASSETS, DOC_MANUAL_ASSETS):
        folder.mkdir(parents=True, exist_ok=True)
        (folder / name).write_text(content, encoding="utf-8")


def mini_breadboard_bg(x: int, y: int, cols: int = 16) -> str:
    """Renders a crisp top-down solderless breadboard frame (`cols` columns, rows a-e & f-j + +/- rails)."""
    w = 34 + cols * 16
    h = 166
    parts = [
        f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="7" fill="#FAF6EE" stroke="#B8A992" stroke-width="1.4"/>',
        # Top + (red) and - (blue) power rail lines
        f'<line x1="{x+20}" y1="{y+13}" x2="{x+w-14}" y2="{y+13}" stroke="#D9483B" stroke-width="1.3"/>',
        f'<line x1="{x+20}" y1="{y+25}" x2="{x+w-14}" y2="{y+25}" stroke="#2563EB" stroke-width="1.3"/>',
        f'<text x="{x+10}" y="{y+16}" font-family="{FONT_MONO}" font-weight="bold" font-size="8.5" fill="#D9483B">+</text>',
        f'<text x="{x+10}" y="{y+28}" font-family="{FONT_MONO}" font-weight="bold" font-size="8.5" fill="#2563EB">-</text>',
        # Central ravine / IC bridge
        f'<rect x="{x+6}" y="{y+86}" width="{w-12}" height="12" rx="2" fill="#E6DEC8" stroke="#CBBFA6" stroke-width="0.8"/>',
        # Bottom - (blue) link note
        f'<line x1="{x+20}" y1="{y+153}" x2="{x+w-14}" y2="{y+153}" stroke="#2563EB" stroke-width="1.3"/>',
        f'<text x="{x+10}" y="{y+156}" font-family="{FONT_MONO}" font-weight="bold" font-size="8.5" fill="#2563EB">-</text>',
    ]
    for r_idx, lbl in enumerate(("a", "b", "c", "d", "e")):
        ry = y + 40 + r_idx * 10
        parts.append(
            f'<text x="{x+11}" y="{ry+3}" font-family="{FONT_MONO}" font-size="6.8" text-anchor="middle" fill="#7A6B57">{lbl}</text>'
        )
    for r_idx, lbl in enumerate(("f", "g", "h", "i", "j")):
        ry = y + 106 + r_idx * 10
        parts.append(
            f'<text x="{x+11}" y="{ry+3}" font-family="{FONT_MONO}" font-size="6.8" text-anchor="middle" fill="#7A6B57">{lbl}</text>'
        )
    for c in range(cols):
        cx = x + 26 + c * 16
        if (c + 1) in (1, 5, 10, 15, cols):
            parts.append(
                f'<text x="{cx}" y="{y+34}" font-family="{FONT_MONO}" font-size="6.2" text-anchor="middle" fill="#8B7B65">{c+1}</text>'
            )
        # Power rail holes
        for py in (y + 13, y + 25, y + 153):
            parts.append(f'<rect x="{cx-1.7}" y="{py-1.7}" width="3.4" height="3.4" rx="0.6" fill="#52473B"/>')
        # Terminal holes a-e & f-j
        for r_idx in range(5):
            ry1 = y + 40 + r_idx * 10
            ry2 = y + 106 + r_idx * 10
            parts.append(f'<rect x="{cx-1.7}" y="{ry1-1.7}" width="3.4" height="3.4" rx="0.6" fill="#52473B"/>')
            parts.append(f'<rect x="{cx-1.7}" y="{ry2-1.7}" width="3.4" height="3.4" rx="0.6" fill="#52473B"/>')
    return "\n  ".join(parts)


def pi_header_box(x: int, y: int, pins_list: list[tuple[str, str, str]]) -> str:
    """Compact left-hand Raspberry Pi header pin callout block."""
    h = 26 + len(pins_list) * 24
    out = [
        f'<rect x="{x}" y="{y}" width="136" height="{h}" rx="6" fill="#18362B" stroke="#0F241C" stroke-width="1.4"/>',
        f'<text x="{x+68}" y="{y+16}" font-family="{FONT_SANS}" font-weight="bold" font-size="8.6" text-anchor="middle" fill="#ECFDF5">Raspberry Pi GPIO</text>',
    ]
    for idx, (pin_lbl, bcm_lbl, col) in enumerate(pins_list):
        py = y + 26 + idx * 24
        out.append(
            f'<rect x="{x+8}" y="{py}" width="120" height="19" rx="3.5" fill="#0F241C" stroke="{col}" stroke-width="1.2"/>'
            f'<circle cx="{x+18}" cy="{py+9.5}" r="4" fill="{col}"/>'
            f'<text x="{x+27}" y="{py+12.8}" font-family="{FONT_MONO}" font-weight="bold" font-size="7.7" fill="#F8FAFC">{esc(pin_lbl)} {esc(bcm_lbl)}</text>'
        )
    return "\n  ".join(out)


def generate_electronics_svgs() -> None:
    for lang in ("en", "ro"):
        en = lang == "en"

        # =====================================================================
        # 0. Hardware Comparison: Pi Zero / Zero 2 W (65x30mm) vs Pi 3 B/B+ (85x56mm)
        #    True 1:1 relative scale (2.40 px/mm), vertical orientation (microSD at top)
        #    matching Section 12.3's 40-pin GPIO map (Pin 1 = top-left of header).
        # =====================================================================
        t0 = (
            "Raspberry Pi Zero / Zero 2 W (65×30 mm) vs. Raspberry Pi 3 Model B / B+ (85×56 mm)"
            if en
            else "Raspberry Pi Zero / Zero 2 W (65×30 mm) vs. Raspberry Pi 3 Model B / B+ (85×56 mm)"
        )
        z_sub = "65 × 30 mm  (Zero W / Zero 2 WH)" if en else "65 × 30 mm  (Zero W / Zero 2 WH)"
        p3_sub = "85 × 56 mm  (Pi 3 A+: 65 × 56 mm)" if en else "85 × 56 mm  (Pi 3 A+: 65 × 56 mm)"
        mhdmi_sub = "(adapter needed)" if en else "(cu adaptor)"
        otg_sub = "(Keyboard / Gadget)" if en else "(Tastatură / Gadget)"
        z_pwr_sub = "(5V Power In)" if en else "(Alimentare 5V)"
        p3_pwr_lbl = "5V / 2.5A PWR" if en else "5V / 2,5A PWR"
        p3_pwr_sub = "(micro-USB)" if en else "(micro-USB)"
        p3_hdmi_lbl = "Full-Size HDMI" if en else "HDMI Normal"
        p3_hdmi_sub = "(direct cable)" if en else "(cablu direct)"
        p3_av_lbl = "3.5mm Audio" if en else "Audio 3,5mm"
        p3_usb_sub = "(Keyboard / Mouse)" if en else "(Tastatură / Mouse)"
        gpio_box_l1 = "Identical" if en else "Conector"
        gpio_box_l2 = "40-Pin GPIO" if en else "40 Pini GPIO"
        gpio_box_l3 = "(Pins 1–40)" if en else "100% Identic!"
        poe_l1 = "4-Pin PoE Header (Pi 3 B+)" if en else "Conector 4 Pini PoE (Pi 3 B+)"
        poe_l2 = "Do not use / Do not wire!" if en else "Nu conecta fire aici!"
        foot_b0 = (
            "True 1:1 Scale  •  Identical 40-Pin GPIO Header = All 11 Wiring Diagrams & .ks Scripts Work Unchanged!"
            if en
            else "Scară Reală 1:1  •  Cei 40 de Pini GPIO Sunt Identici = Toate Cele 11 Proiecte și Programe .ks Merg Neschimbat!"
        )

        # Mounting holes helper (gold ring + dark drill hole)
        def mhole(cx: float, cy: float) -> str:
            return (
                f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="3.8" fill="#EAB308" stroke="#854D0E" stroke-width="0.8"/>'
                f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="2.0" fill="#FFFDF8" stroke="#0C291F" stroke-width="0.6"/>'
            )

        # 40-pin (2x20) vertical header helper: Pin 1 (3.3V) top-left square pad, Pin 2 (5V) top-right
        def gpio40_vertical(hx: float, hy: float) -> str:
            # Shroud width=14.4, height=122.0 (20 * 2.54mm * 2.40px/mm = 121.92px)
            px_odd = hx + 4.1
            px_even = hx + 10.3
            els = [
                f'<rect x="{hx:.1f}" y="{hy:.1f}" width="14.4" height="122.0" rx="1.6" fill="#111827" stroke="#020617" stroke-width="1.0"/>'
            ]
            for r in range(20):
                py = hy + 3.05 + r * 6.10
                if r == 0:
                    # Pin 1 (3.3V): bright square gold pad + red orientation rim
                    els.append(
                        f'<rect x="{px_odd - 2.4:.2f}" y="{py - 2.4:.2f}" width="4.8" height="4.8" rx="0.6" fill="#FBBF24" stroke="#DC2626" stroke-width="1.1"/>'
                    )
                    # Pin 2 (5V): warm red-tinted pin
                    els.append(
                        f'<circle cx="{px_even:.2f}" cy="{py:.2f}" r="1.85" fill="#FCA5A5" stroke="#DC2626" stroke-width="0.75"/>'
                    )
                else:
                    els.append(
                        f'<circle cx="{px_odd:.2f}" cy="{py:.2f}" r="1.6" fill="#FDE047" stroke="#A16207" stroke-width="0.5"/>'
                        f'<circle cx="{px_even:.2f}" cy="{py:.2f}" r="1.6" fill="#FDE047" stroke="#A16207" stroke-width="0.5"/>'
                    )
            return "".join(els)

        z_holes = "".join(
            mhole(cx, cy)
            for cx, cy in ((114.4, 90.4), (169.6, 90.4), (114.4, 229.6), (169.6, 229.6))
        )
        p3_holes = "".join(
            mhole(cx, cy)
            for cx, cy in ((346.4, 90.4), (464.0, 90.4), (346.4, 229.6), (464.0, 229.6))
        )

        svg0 = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 500 356" width="500" height="356">
  <rect x="1" y="1" width="498" height="354" rx="7" fill="#FFFDF8" stroke="#D9A760" stroke-width="1.4"/>
  <text x="250" y="19" font-family="{FONT_SANS}" font-weight="bold" font-size="9.6" text-anchor="middle" fill="#231C18">{esc(t0)}</text>

  <!-- Left Title Pill: Pi Zero / Zero 2 W -->
  <rect x="16" y="28" width="188" height="25" rx="4.5" fill="#EDF7F7" stroke="#2F7D80" stroke-width="1.1"/>
  <text x="110" y="39.5" font-family="{FONT_SANS}" font-weight="bold" font-size="8.1" text-anchor="middle" fill="#134B4E">Raspberry Pi Zero / Zero 2 W</text>
  <text x="110" y="49.5" font-family="{FONT_MONO}" font-size="6.8" text-anchor="middle" fill="#2F7D80">{esc(z_sub)}</text>

  <!-- Right Title Pill: Pi 3 Model B / B+ (& A+) -->
  <rect x="284" y="28" width="202" height="25" rx="4.5" fill="#EDF7F7" stroke="#2F7D80" stroke-width="1.1"/>
  <text x="385" y="39.5" font-family="{FONT_SANS}" font-weight="bold" font-size="8.1" text-anchor="middle" fill="#134B4E">Raspberry Pi 3 Model B / B+</text>
  <text x="385" y="49.5" font-family="{FONT_MONO}" font-size="6.8" text-anchor="middle" fill="#2F7D80">{esc(p3_sub)}</text>

  <!-- ==================== LEFT BOARD: PI ZERO / ZERO 2 W (30x65 mm @ 2.4 px/mm = 72x156 px) ==================== -->
  <!-- microSD card protruding at top-left -->
  <rect x="121" y="74" width="22" height="10" rx="1.6" fill="#334155" stroke="#0F172A" stroke-width="1.0"/>
  <text x="132" y="71" font-family="{FONT_MONO}" font-weight="bold" font-size="6.3" text-anchor="middle" fill="#334155">microSD</text>

  <!-- Pi Zero Green PCB (x=106..178, y=82..238) -->
  <rect x="106" y="82" width="72" height="156" rx="7.0" fill="#1B5E3A" stroke="#0D331E" stroke-width="1.5"/>
  {z_holes}

  <!-- Pi Zero Left-Edge Ports: mini-HDMI, micro-USB OTG, micro-USB PWR -->
  <rect x="102.5" y="101" width="9.5" height="22" rx="1.3" fill="#CBD5E1" stroke="#334155" stroke-width="1.1"/>
  <line x1="88" y1="112" x2="102" y2="112" stroke="#475569" stroke-width="1.1"/>
  <text x="85" y="110" font-family="{FONT_MONO}" font-weight="bold" font-size="7.3" text-anchor="end" fill="#1E293B">mini-HDMI</text>
  <text x="85" y="119" font-family="{FONT_SANS}" font-size="6.4" text-anchor="end" fill="#64748B">{esc(mhdmi_sub)}</text>

  <rect x="103" y="174" width="8" height="15" rx="1.2" fill="#CBD5E1" stroke="#334155" stroke-width="1.1"/>
  <line x1="88" y1="181.5" x2="102.5" y2="181.5" stroke="#475569" stroke-width="1.1"/>
  <text x="85" y="179.5" font-family="{FONT_MONO}" font-weight="bold" font-size="7.1" text-anchor="end" fill="#1E293B">micro-USB OTG</text>
  <text x="85" y="188.5" font-family="{FONT_SANS}" font-size="6.4" text-anchor="end" fill="#64748B">{esc(otg_sub)}</text>

  <rect x="103" y="204" width="8" height="15" rx="1.2" fill="#CBD5E1" stroke="#334155" stroke-width="1.1"/>
  <line x1="88" y1="211.5" x2="102.5" y2="211.5" stroke="#475569" stroke-width="1.1"/>
  <text x="85" y="209.5" font-family="{FONT_MONO}" font-weight="bold" font-size="7.1" text-anchor="end" fill="#1E293B">micro-USB PWR</text>
  <text x="85" y="218.5" font-family="{FONT_SANS}" font-size="6.4" text-anchor="end" fill="#64748B">{esc(z_pwr_sub)}</text>

  <!-- Pi Zero SoC + RF Shield + CSI -->
  <rect x="122" y="128" width="25" height="25" rx="2" fill="#1E293B" stroke="#64748B" stroke-width="0.9"/>
  <text x="134.5" y="139" font-family="{FONT_MONO}" font-weight="bold" font-size="5.1" text-anchor="middle" fill="#F8FAFC">BCM2835</text>
  <text x="134.5" y="146" font-family="{FONT_MONO}" font-size="4.9" text-anchor="middle" fill="#CBD5E1">/ RP3A0</text>
  <rect x="125" y="162" width="19" height="16" rx="1.5" fill="#E2E8F0" stroke="#64748B" stroke-width="0.9"/>
  <text x="134.5" y="172" font-family="{FONT_MONO}" font-weight="bold" font-size="4.8" text-anchor="middle" fill="#334155">Wi-Fi</text>
  <rect x="127" y="232" width="26" height="4.2" rx="1" fill="#E2E8F0" stroke="#475569" stroke-width="0.8"/>

  <!-- Pi Zero 40-Pin GPIO Header (x=162.2, y=99.0, 20 rows -> y=99..221) -->
  {gpio40_vertical(162.2, 99.0)}
  <text x="159.5" y="104.0" font-family="{FONT_MONO}" font-weight="bold" font-size="5.6" text-anchor="end" fill="#FDE68A">1</text>
  <text x="172.5" y="96.5" font-family="{FONT_MONO}" font-weight="bold" font-size="5.6" text-anchor="middle" fill="#FECACA">2</text>
  <text x="160.0" y="220.0" font-family="{FONT_MONO}" font-size="5.2" text-anchor="end" fill="#D1FAE5">39/40</text>

  <!-- Bright Pin 1 (3.3V) Visual Marker for Pi Zero -->
  <rect x="155" y="58" width="84" height="17" rx="4" fill="#FEF3C7" stroke="#D97706" stroke-width="1.4"/>
  <text x="197" y="69.5" font-family="{FONT_MONO}" font-weight="bold" font-size="7.3" text-anchor="middle" fill="#92400E">★ Pin 1 (3.3V)</text>
  <line x1="176" y1="75" x2="167.2" y2="98.2" stroke="#DC2626" stroke-width="1.6"/>
  <polygon points="166.3,100.5 165.6,94.8 170.5,96.7" fill="#DC2626"/>

  <!-- Pi Zero Dimensions: 30 mm horizontal & 65 mm vertical -->
  <line x1="106" y1="250" x2="178" y2="250" stroke="#5C4A3E" stroke-width="1.1"/>
  <line x1="106" y1="246" x2="106" y2="254" stroke="#5C4A3E" stroke-width="1.1"/>
  <line x1="178" y1="246" x2="178" y2="254" stroke="#5C4A3E" stroke-width="1.1"/>
  <text x="142" y="261" font-family="{FONT_MONO}" font-weight="bold" font-size="7.2" text-anchor="middle" fill="#5C4A3E">30 mm</text>

  <line x1="187" y1="82" x2="187" y2="238" stroke="#5C4A3E" stroke-width="1.0" stroke-dasharray="2.5,2"/>
  <line x1="184" y1="82" x2="190" y2="82" stroke="#5C4A3E" stroke-width="1.0"/>
  <line x1="184" y1="238" x2="190" y2="238" stroke="#5C4A3E" stroke-width="1.0"/>
  <rect x="180" y="168" width="27" height="13" rx="2.5" fill="#FFFDF8"/>
  <text x="193.5" y="177" font-family="{FONT_MONO}" font-weight="bold" font-size="6.7" text-anchor="middle" fill="#5C4A3E">65mm</text>

  <!-- Shared 40-Pin GPIO Compatibility Badge in Center -->
  <rect x="197" y="108" width="60" height="40" rx="4.5" fill="#ECFDF5" stroke="#15803D" stroke-width="1.2"/>
  <text x="227" y="120.5" font-family="{FONT_SANS}" font-weight="bold" font-size="6.9" text-anchor="middle" fill="#14532D">{esc(gpio_box_l1)}</text>
  <text x="227" y="130.5" font-family="{FONT_MONO}" font-weight="bold" font-size="6.7" text-anchor="middle" fill="#15803D">{esc(gpio_box_l2)}</text>
  <text x="227" y="140.5" font-family="{FONT_SANS}" font-weight="bold" font-size="6.5" text-anchor="middle" fill="#166534">{esc(gpio_box_l3)}</text>
  <line x1="177" y1="128" x2="197" y2="128" stroke="#15803D" stroke-width="1.2" stroke-dasharray="2.5,2"/>

  <!-- ==================== RIGHT BOARD: PI 3 MODEL B / B+ (56x85 mm @ 2.4 px/mm = 134.4x204 px) ==================== -->
  <!-- Underside microSD card tab at top -->
  <rect x="382" y="75" width="24" height="8" rx="1.5" fill="#475569" stroke="#0F172A" stroke-width="0.9" stroke-dasharray="2,1"/>
  <text x="378" y="80" font-family="{FONT_MONO}" font-weight="bold" font-size="6.2" text-anchor="end" fill="#334155">microSD</text>

  <!-- Pi 3 Green PCB (x=338..472.4, y=82..286) -->
  <rect x="338" y="82" width="134.4" height="204" rx="7.0" fill="#1B5E3A" stroke="#0D331E" stroke-width="1.5"/>
  {p3_holes}

  <!-- Subtle Pi 3 Model A+ (65x56 mm) reference trim line at y=82+156=238 -->
  <line x1="340" y1="238" x2="432" y2="238" stroke="#86EFAC" stroke-width="0.9" stroke-dasharray="3,2.5"/>
  <text x="386" y="246" font-family="{FONT_MONO}" font-size="5.5" text-anchor="middle" fill="#BBF7D0">Pi 3 A+ (65×56 mm)</text>

  <!-- Top DSI ribbon connector + CYW43455 RF Shield + BCM2837B0 Metal Heatspreader + LAN7515 -->
  <rect x="356" y="87" width="38" height="5.2" rx="1" fill="#E2E8F0" stroke="#475569" stroke-width="0.8"/>
  <rect x="355" y="98" width="22" height="25" rx="2" fill="#E2E8F0" stroke="#64748B" stroke-width="1.0"/>
  <text x="366" y="109" font-family="{FONT_MONO}" font-weight="bold" font-size="4.7" text-anchor="middle" fill="#1E293B">CYW</text>
  <text x="366" y="116" font-family="{FONT_MONO}" font-weight="bold" font-size="4.7" text-anchor="middle" fill="#1E293B">43455</text>

  <rect x="382" y="132" width="36" height="36" rx="3" fill="#CBD5E1" stroke="#475569" stroke-width="1.2"/>
  <rect x="385" y="135" width="30" height="30" rx="2" fill="#E2E8F0" stroke="#94A3B8" stroke-width="0.7"/>
  <text x="400" y="149" font-family="{FONT_MONO}" font-weight="bold" font-size="5.3" text-anchor="middle" fill="#0F172A">BCM2837</text>
  <text x="400" y="157" font-family="{FONT_MONO}" font-size="5.0" text-anchor="middle" fill="#334155">64-bit A53</text>

  <!-- CSI camera ribbon + LAN7515 chip -->
  <rect x="348" y="185" width="36" height="5.2" rx="1" fill="#E2E8F0" stroke="#475569" stroke-width="0.8"/>
  <rect x="394" y="196" width="20" height="20" rx="2" fill="#1E293B" stroke="#64748B" stroke-width="0.9"/>
  <text x="404" y="208" font-family="{FONT_MONO}" font-size="4.6" text-anchor="middle" fill="#E2E8F0">LAN7515</text>

  <!-- Pi 3 Left-Edge Ports: 5V/2.5A micro-USB, Full-Size HDMI, 3.5mm Audio -->
  <rect x="335" y="100" width="8.5" height="15" rx="1.2" fill="#CBD5E1" stroke="#334155" stroke-width="1.1"/>
  <line x1="323" y1="107.5" x2="334.5" y2="107.5" stroke="#475569" stroke-width="1.1"/>
  <text x="320" y="105.5" font-family="{FONT_MONO}" font-weight="bold" font-size="7.1" text-anchor="end" fill="#1E293B">{esc(p3_pwr_lbl)}</text>
  <text x="320" y="114.5" font-family="{FONT_SANS}" font-size="6.3" text-anchor="end" fill="#64748B">{esc(p3_pwr_sub)}</text>

  <rect x="334.5" y="142" width="13" height="34" rx="1.6" fill="#CBD5E1" stroke="#334155" stroke-width="1.2"/>
  <line x1="323" y1="159" x2="334" y2="159" stroke="#475569" stroke-width="1.1"/>
  <text x="320" y="157" font-family="{FONT_MONO}" font-weight="bold" font-size="7.2" text-anchor="end" fill="#1E293B">{esc(p3_hdmi_lbl)}</text>
  <text x="320" y="166" font-family="{FONT_SANS}" font-size="6.3" text-anchor="end" fill="#64748B">{esc(p3_hdmi_sub)}</text>

  <rect x="335" y="201" width="13" height="15" rx="1.5" fill="#1E293B" stroke="#475569" stroke-width="1.0"/>
  <rect x="332.5" y="205" width="3" height="7" rx="1" fill="#94A3B8" stroke="#334155" stroke-width="0.8"/>
  <line x1="323" y1="208.5" x2="332" y2="208.5" stroke="#475569" stroke-width="1.1"/>
  <text x="320" y="211" font-family="{FONT_MONO}" font-weight="bold" font-size="7.0" text-anchor="end" fill="#1E293B">{esc(p3_av_lbl)}</text>

  <!-- Pi 3 Identical 40-Pin GPIO Header (x=456.6, y=99.0 -> exact same 122.0px height & row y!) -->
  {gpio40_vertical(456.6, 99.0)}
  <text x="453.5" y="104" font-family="{FONT_MONO}" font-weight="bold" font-size="5.6" text-anchor="end" fill="#FDE68A">1</text>
  <text x="466.9" y="96.5" font-family="{FONT_MONO}" font-weight="bold" font-size="5.6" text-anchor="middle" fill="#FECACA">2</text>

  <!-- Bright Pin 1 (3.3V) Visual Marker for Pi 3 -->
  <rect x="404" y="58" width="84" height="17" rx="4" fill="#FEF3C7" stroke="#D97706" stroke-width="1.4"/>
  <text x="446" y="69.5" font-family="{FONT_MONO}" font-weight="bold" font-size="7.3" text-anchor="middle" fill="#92400E">★ Pin 1 (3.3V)</text>
  <line x1="452" y1="75" x2="459.8" y2="98.2" stroke="#DC2626" stroke-width="1.6"/>
  <polygon points="460.6,100.5 456.4,96.5 461.4,94.8" fill="#DC2626"/>

  <!-- Separate 4-Pin (2x2) PoE Header on Pi 3 B+ (next to lower-left of 40-pin GPIO block) -->
  <rect x="438" y="213" width="13.5" height="13.5" rx="1.6" fill="#111827" stroke="#DC2626" stroke-width="1.3"/>
  <circle cx="442.0" cy="217.0" r="1.5" fill="#FDE047" stroke="#A16207" stroke-width="0.5"/>
  <circle cx="447.6" cy="217.0" r="1.5" fill="#FDE047" stroke="#A16207" stroke-width="0.5"/>
  <circle cx="442.0" cy="222.6" r="1.5" fill="#FDE047" stroke="#A16207" stroke-width="0.5"/>
  <circle cx="447.6" cy="222.6" r="1.5" fill="#FDE047" stroke="#A16207" stroke-width="0.5"/>
  <rect x="435.5" y="210.5" width="18.5" height="18.5" rx="2.5" fill="none" stroke="#EF4444" stroke-width="1.3" stroke-dasharray="2.5,1.8"/>

  <!-- Bold PoE Warning Callout Box in Clear Lower-Center Area (with pure-vector X icon) -->
  <rect x="190" y="222" width="138" height="32" rx="4.5" fill="#FEF2F2" stroke="#DC2626" stroke-width="1.4"/>
  <circle cx="202" cy="238" r="6.2" fill="#DC2626"/>
  <line x1="199.3" y1="235.3" x2="204.7" y2="240.7" stroke="#FFFFFF" stroke-width="1.6" stroke-linecap="round"/>
  <line x1="204.7" y1="235.3" x2="199.3" y2="240.7" stroke="#FFFFFF" stroke-width="1.6" stroke-linecap="round"/>
  <text x="265" y="235" font-family="{FONT_SANS}" font-weight="bold" font-size="7.1" text-anchor="middle" fill="#991B1B">{esc(poe_l1)}</text>
  <text x="265" y="247" font-family="{FONT_SANS}" font-weight="bold" font-size="7.0" text-anchor="middle" fill="#DC2626">{esc(poe_l2)}</text>
  <path d="M328 234 L380 234 L434 221" fill="none" stroke="#DC2626" stroke-width="1.6"/>
  <polygon points="436.2,220.4 429.8,219.3 431.1,224.4" fill="#DC2626"/>

  <!-- Pi 3 Bottom High-Speed Ports: RJ45 Ethernet + 4x USB-A (2 dual stacks) -->
  <rect x="344" y="253" width="33" height="37" rx="2" fill="#CBD5E1" stroke="#334155" stroke-width="1.2"/>
  <rect x="347" y="285" width="6" height="3.5" fill="#FACC15" stroke="#854D0E" stroke-width="0.5"/>
  <rect x="368" y="285" width="6" height="3.5" fill="#22C55E" stroke="#14532D" stroke-width="0.5"/>
  <text x="360.5" y="301" font-family="{FONT_MONO}" font-weight="bold" font-size="7.1" text-anchor="middle" fill="#1E293B">RJ45</text>
  <text x="360.5" y="310" font-family="{FONT_SANS}" font-weight="bold" font-size="6.6" text-anchor="middle" fill="#475569">Ethernet</text>

  <rect x="388" y="255" width="32" height="35" rx="1.8" fill="#E2E8F0" stroke="#334155" stroke-width="1.2"/>
  <line x1="391" y1="272" x2="417" y2="272" stroke="#64748B" stroke-width="0.9"/>
  <rect x="430" y="255" width="32" height="35" rx="1.8" fill="#E2E8F0" stroke="#334155" stroke-width="1.2"/>
  <line x1="433" y1="272" x2="459" y2="272" stroke="#64748B" stroke-width="0.9"/>
  <path d="M388 293 L388 296 L462 296 L462 293" fill="none" stroke="#334155" stroke-width="1.1"/>
  <text x="425" y="306" font-family="{FONT_MONO}" font-weight="bold" font-size="7.3" text-anchor="middle" fill="#1E293B">4 × USB-A</text>
  <text x="425" y="315" font-family="{FONT_SANS}" font-size="6.4" text-anchor="middle" fill="#64748B">{esc(p3_usb_sub)}</text>

  <!-- Pi 3 Dimensions: 56 mm horizontal & 85 mm vertical -->
  <line x1="338" y1="322" x2="472.4" y2="322" stroke="#5C4A3E" stroke-width="1.1"/>
  <line x1="338" y1="318.5" x2="338" y2="325.5" stroke="#5C4A3E" stroke-width="1.1"/>
  <line x1="472.4" y1="318.5" x2="472.4" y2="325.5" stroke="#5C4A3E" stroke-width="1.1"/>
  <rect x="387" y="316" width="36" height="11" fill="#FFFDF8"/>
  <text x="405" y="324.5" font-family="{FONT_MONO}" font-weight="bold" font-size="7.1" text-anchor="middle" fill="#5C4A3E">56 mm</text>

  <line x1="485" y1="82" x2="485" y2="286" stroke="#5C4A3E" stroke-width="1.0" stroke-dasharray="2.5,2"/>
  <line x1="481.5" y1="82" x2="488.5" y2="82" stroke="#5C4A3E" stroke-width="1.0"/>
  <line x1="481.5" y1="286" x2="488.5" y2="286" stroke="#5C4A3E" stroke-width="1.0"/>
  <rect x="474" y="177" width="23" height="13" rx="2" fill="#FFFDF8"/>
  <text x="485.5" y="186" font-family="{FONT_MONO}" font-weight="bold" font-size="6.4" text-anchor="middle" fill="#5C4A3E">85mm</text>

  <!-- Bottom Compatibility Summary Strip -->
  <rect x="12" y="331" width="476" height="18" rx="4" fill="#F0FDF4" stroke="#15803D" stroke-width="1.1"/>
  <text x="250" y="342.8" font-family="{FONT_SANS}" font-weight="bold" font-size="7.2" text-anchor="middle" fill="#14532D">{esc(foot_b0)}</text>
</svg>
"""
        save_svg(f"vec_elec_boards_{lang}.svg", svg0)

        # =====================================================================
        # 1. Section 1: Breadboard X-Ray Internal Hidden Metal Clips
        # =====================================================================
        t1 = (
            "Inside a Solderless Breadboard — Hidden Metal Spring Clips"
            if en
            else "În Interiorul unui Breadboard — Clemele Metalice Ascunse"
        )
        rail_note = (
            "Power Rails (+ 3.3V & - GND): entire horizontal row is connected end-to-end!"
            if en
            else "Șine de Alimentare (+ 3.3V și - GND): tot rândul orizontal este conectat cap-coadă!"
        )
        col_note = (
            "5-Hole Columns (a-e & f-j): connected vertically in groups of 5; the central ravine separates top & bottom!"
            if en
            else "Coloane de 5 Găuri (a-e și f-j): conectate vertical câte 5; șanțul central separă partea de sus de cea de jos!"
        )
        rav_lbl = "Central Ravine (NO connection across!)" if en else "Șanțul Central (NU trece curentul peste el!)"

        clips = []
        for c in range(18):
            cx = 92 + c * 20
            hi = c in (2, 7, 12)
            fill_c = "#F59E0B" if hi else "#CBD5E1"
            str_c = "#B45309" if hi else "#64748B"
            clips.append(
                f'<rect x="{cx-4}" y="78" width="8" height="46" rx="3" fill="{fill_c}" stroke="{str_c}" stroke-width="1.1"/>'
                f'<rect x="{cx-4}" y="144" width="8" height="46" rx="3" fill="{fill_c}" stroke="{str_c}" stroke-width="1.1"/>'
            )
            for ry in (82, 92, 102, 112, 122, 148, 158, 168, 178, 188):
                clips.append(f'<circle cx="{cx}" cy="{ry}" r="1.9" fill="#1E293B"/>')

        svg1 = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 500 236" width="500" height="236">
  <rect x="1" y="1" width="498" height="234" rx="7" fill="#FFFDF8" stroke="#D9A760" stroke-width="1.4"/>
  <text x="250" y="20" font-family="{FONT_SANS}" font-weight="bold" font-size="10.4" text-anchor="middle" fill="#231C18">{esc(t1)}</text>
  <text x="250" y="34" font-family="{FONT_SANS}" font-size="8.0" text-anchor="middle" fill="#8F3524">{esc(rail_note)}</text>

  <rect x="52" y="42" width="416" height="164" rx="8" fill="#FAF6EE" stroke="#A6957C" stroke-width="1.5"/>
  <!-- Highlighted full-width power rail clips -->
  <rect x="86" y="50" width="352" height="7" rx="3" fill="#FCA5A5" stroke="#DC2626" stroke-width="1.2"/>
  <rect x="86" y="62" width="352" height="7" rx="3" fill="#93C5FD" stroke="#2563EB" stroke-width="1.2"/>
  <text x="70" y="57" font-family="{FONT_MONO}" font-weight="bold" font-size="9" text-anchor="middle" fill="#DC2626">+3V3</text>
  <text x="70" y="69" font-family="{FONT_MONO}" font-weight="bold" font-size="9" text-anchor="middle" fill="#2563EB">GND</text>

  <!-- Central ravine -->
  <rect x="60" y="128" width="400" height="12" rx="2" fill="#E4DAC4" stroke="#BFB197" stroke-width="0.9"/>
  <text x="260" y="137" font-family="{FONT_SANS}" font-weight="bold" font-size="7.5" text-anchor="middle" fill="#633206">{esc(rav_lbl)}</text>

  {''.join(clips)}
  <text x="72" y="104" font-family="{FONT_MONO}" font-weight="bold" font-size="8" text-anchor="middle" fill="#5C4A3E">a..e</text>
  <text x="72" y="170" font-family="{FONT_MONO}" font-weight="bold" font-size="8" text-anchor="middle" fill="#5C4A3E">f..j</text>

  <text x="250" y="222" font-family="{FONT_SANS}" font-weight="bold" font-size="7.7" text-anchor="middle" fill="#134B4E">{esc(col_note)}</text>
</svg>
"""
        save_svg(f"vec_elec_breadboard_{lang}.svg", svg1)

        # =====================================================================
        # 2. Section 2: 4-Band Resistor Color Code & LED Polarity
        # =====================================================================
        t2 = (
            "Reading a 4-Band Resistor (220 Ω Example) & LED Leg Polarity"
            if en
            else "Citirea unei Rezistențe cu 4 Inele (Exemplu 220 Ω) și Polaritatea LED-ului"
        )
        b1_lbl = "Band 1: Red (2)" if en else "Inel 1: Roșu (2)"
        b2_lbl = "Band 2: Red (2)" if en else "Inel 2: Roșu (2)"
        b3_lbl = "Multiplier: Brown (×10)" if en else "Multiplicator: Maro (×10)"
        b4_lbl = "Tolerance: Gold (±5%)" if en else "Toleranță: Auriu (±5%)"
        led_hdr = "5mm LED Polarity" if en else "Polaritatea LED-ului 5mm"
        anode_l = "Long Leg = Anode (+) -> Resistor/GPIO" if en else "Picior Lung = Anod (+) -> Rezistență/GPIO"
        cath_l = "Short Leg (Flat Rim) = Cathode (-) -> GND" if en else "Picior Scurt (Teșit) = Catod (-) -> GND"

        colors_row = [
            ("0", "BLK" if en else "NEG", "#111827", "#FFF"),
            ("1", "BRN" if en else "MAR", "#78350F", "#FFF"),
            ("2", "RED" if en else "ROȘ", "#DC2626", "#FFF"),
            ("3", "ORG" if en else "POR", "#EA580C", "#FFF"),
            ("4", "YEL" if en else "GAL", "#FACC15", "#111"),
            ("5", "GRN" if en else "VER", "#16A34A", "#FFF"),
            ("6", "BLU" if en else "ALB", "#2563EB", "#FFF"),
            ("7", "VIO" if en else "VIO", "#7C3AED", "#FFF"),
            ("8", "GRY" if en else "GRI", "#6B7280", "#FFF"),
            ("9", "WHT" if en else "ALB", "#F8FAFC", "#111"),
        ]
        swatches = []
        for idx_c, (dig, cname, bg, fg) in enumerate(colors_row):
            sx = 16 + idx_c * 47
            swatches.append(
                f'<rect x="{sx}" y="176" width="43" height="44" rx="4" fill="{bg}" stroke="#334155" stroke-width="1"/>'
                f'<text x="{sx+21.5}" y="194" font-family="{FONT_MONO}" font-weight="bold" font-size="10" text-anchor="middle" fill="{fg}">{dig}</text>'
                f'<text x="{sx+21.5}" y="208" font-family="{FONT_MONO}" font-weight="bold" font-size="7.2" text-anchor="middle" fill="{fg}">{esc(cname)}</text>'
                f'<text x="{sx+21.5}" y="230" font-family="{FONT_MONO}" font-size="6.6" text-anchor="middle" fill="#475569">×10^{dig}</text>'
            )

        svg2 = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 500 242" width="500" height="242">
  <rect x="1" y="1" width="498" height="240" rx="7" fill="#FFFDF8" stroke="#D9A760" stroke-width="1.4"/>
  <text x="250" y="20" font-family="{FONT_SANS}" font-weight="bold" font-size="10.2" text-anchor="middle" fill="#231C18">{esc(t2)}</text>

  <!-- Left: 220 Ohm 4-Band Resistor -->
  <line x1="22" y1="74" x2="278" y2="74" stroke="#94A3B8" stroke-width="5" stroke-linecap="round"/>
  <rect x="64" y="50" width="172" height="48" rx="16" fill="#E7CFA2" stroke="#8C6B3C" stroke-width="1.6"/>
  <rect x="92" y="51" width="14" height="46" fill="#DC2626"/>
  <rect x="122" y="51" width="14" height="46" fill="#DC2626"/>
  <rect x="152" y="51" width="14" height="46" fill="#78350F"/>
  <rect x="198" y="51" width="14" height="46" fill="#D4AF37"/>

  <text x="99" y="42" font-family="{FONT_SANS}" font-weight="bold" font-size="7.4" text-anchor="middle" fill="#B91C1C">{esc(b1_lbl)}</text>
  <text x="129" y="114" font-family="{FONT_SANS}" font-weight="bold" font-size="7.4" text-anchor="middle" fill="#B91C1C">{esc(b2_lbl)}</text>
  <text x="159" y="42" font-family="{FONT_SANS}" font-weight="bold" font-size="7.4" text-anchor="middle" fill="#78350F">{esc(b3_lbl)}</text>
  <text x="205" y="114" font-family="{FONT_SANS}" font-weight="bold" font-size="7.4" text-anchor="middle" fill="#92400E">{esc(b4_lbl)}</text>
  <rect x="42" y="124" width="216" height="24" rx="5" fill="#FCE3B4" stroke="#C97A1E" stroke-width="1.2"/>
  <text x="150" y="140" font-family="{FONT_MONO}" font-weight="bold" font-size="9.2" text-anchor="middle" fill="#633206">22 × 10 = 220 Ω  (±5%)</text>

  <!-- Right: LED Polarity Box -->
  <rect x="292" y="34" width="194" height="122" rx="6" fill="#EDF7F7" stroke="#2F7D80" stroke-width="1.3"/>
  <text x="389" y="50" font-family="{FONT_SANS}" font-weight="bold" font-size="9.2" text-anchor="middle" fill="#134B4E">{esc(led_hdr)}</text>
  <!-- LED dome + legs -->
  <path d="M320 92 L320 68 A16 16 0 0 1 352 68 L352 92 Z" fill="#EF4444" stroke="#991B1B" stroke-width="1.5"/>
  <rect x="316" y="90" width="36" height="5" rx="1.5" fill="#B91C1C"/>
  <!-- Long leg (+) vs Short leg (-) -->
  <line x1="327" y1="95" x2="327" y2="146" stroke="#64748B" stroke-width="2.6" stroke-linecap="round"/>
  <line x1="345" y1="95" x2="345" y2="128" stroke="#64748B" stroke-width="2.6" stroke-linecap="round"/>
  <text x="320" y="146" font-family="{FONT_MONO}" font-weight="bold" font-size="10" text-anchor="end" fill="#DC2626">+</text>
  <text x="352" y="130" font-family="{FONT_MONO}" font-weight="bold" font-size="10" fill="#2563EB">-</text>
  <text x="364" y="80" font-family="{FONT_SANS}" font-weight="bold" font-size="7.0" fill="#7F1D1D">{esc(anode_l[:22])}</text>
  <text x="364" y="91" font-family="{FONT_SANS}" font-size="6.8" fill="#7F1D1D">{esc(anode_l[22:].strip())}</text>
  <text x="364" y="112" font-family="{FONT_SANS}" font-weight="bold" font-size="7.0" fill="#1E3A8A">{esc(cath_l[:23])}</text>
  <text x="364" y="123" font-family="{FONT_SANS}" font-size="6.8" fill="#1E3A8A">{esc(cath_l[23:].strip())}</text>

  <!-- Bottom 0..9 Color Strip -->
  <text x="250" y="170" font-family="{FONT_SANS}" font-weight="bold" font-size="8.2" text-anchor="middle" fill="#231C18">{esc('Digit & Multiplier Color Key (0 – 9)' if en else 'Tabelul Culorilor pentru Cifre și Multiplicator (0 – 9)')}</text>
  {''.join(swatches)}
</svg>
"""
        save_svg(f"vec_elec_resistor_{lang}.svg", svg2)

        # =====================================================================
        # 3. Section 3: Simplified Kid-Friendly Raspberry Pi 40-Pin Safe Header
        # =====================================================================
        t3 = (
            "Raspberry Pi Zero / Zero 2 / Pi 3 Safe 40-Pin Header Map (GpioActor)"
            if en
            else "Harta Sigură cu 40 de Pini: Raspberry Pi Zero / Zero 2 / Pi 3 (GpioActor)"
        )
        # First 20 pins (Pins 1..20) + key lower pins (32=GPIO12 PWM0, 39=GND) shown in two clean columns:
        # Actually all 40 pins in 20 clean compact rows fit cleanly in 500x340!
        left_pins = [
            (1, "3.3V POWER", "pwr3"),
            (3, "GPIO 2 [I2C SDA]", "safe2"),
            (5, "GPIO 3 [I2C SCL]", "safe2"),
            (7, "GPIO 4  [DHT]", "dht"),
            (9, "GND (0V)", "gnd"),
            (11, "GPIO 17 [LED/PIR]", "safe"),
            (13, "GPIO 27 [LED]", "safe"),
            (15, "GPIO 22 [LED/KEY]", "safe"),
            (17, "3.3V POWER", "pwr3"),
            (19, "SPI0 (Blocked)" if en else "SPI0 (Blocat)", "sys"),
            (21, "SPI0 (Blocked)" if en else "SPI0 (Blocat)", "sys"),
            (23, "SPI0 (Blocked)" if en else "SPI0 (Blocat)", "sys"),
            (25, "GND (0V)", "gnd"),
            (27, "EEPROM (Blocked)" if en else "EEPROM (Blocat)", "sys"),
            (29, "GPIO 5", "safe2"),
            (31, "GPIO 6", "safe2"),
            (33, "GPIO 13 [PWM1]", "pwm"),
            (35, "GPIO 19 [PWM1]", "pwm"),
            (37, "GPIO 26", "safe2"),
            (39, "GND (0V)", "gnd"),
        ]
        right_pins = [
            (2, "5V (Servo/Sonar)", "pwr5"),
            (4, "5V POWER (PIR)", "pwr5"),
            (6, "GND (0V)", "gnd"),
            (8, "UART TX (Blocked)" if en else "UART TX (Blocat)", "sys"),
            (10, "UART RX (Blocked)" if en else "UART RX (Blocat)", "sys"),
            (12, "GPIO 18 [PWM0]", "pwm"),
            (14, "GND (0V)", "gnd"),
            (16, "GPIO 23 [BTN]", "safe"),
            (18, "GPIO 24 [TRIG]", "safe"),
            (20, "GND (0V)", "gnd"),
            (22, "GPIO 25 [ECHO]", "safe"),
            (24, "SPI0 (Blocked)" if en else "SPI0 (Blocat)", "sys"),
            (26, "SPI0 (Blocked)" if en else "SPI0 (Blocat)", "sys"),
            (28, "EEPROM (Blocked)" if en else "EEPROM (Blocat)", "sys"),
            (30, "GND (0V)", "gnd"),
            (32, "GPIO 12 [PWM0]", "pwm"),
            (34, "GND (0V)", "gnd"),
            (36, "GPIO 16", "safe2"),
            (38, "GPIO 20", "safe2"),
            (40, "GPIO 21", "safe2"),
        ]

        def style_for(kind: str) -> tuple[str, str, str]:
            return {
                "pwr3": ("#FDE68A", "#D97706", "#78350F"),
                "pwr5": ("#FECACA", "#DC2626", "#7F1D1D"),
                "gnd": ("#1E293B", "#0F172A", "#F8FAFC"),
                "safe": ("#BBF7D0", "#15803D", "#14532D"),
                "dht": ("#BAE6FD", "#0284C7", "#0C4A6E"),
                "pwm": ("#FED7AA", "#EA580C", "#7C2D12"),
                "safe2": ("#ECFCCB", "#65A30D", "#365314"),
                "sys": ("#E2E8F0", "#94A3B8", "#64748B"),
            }[kind]

        rows_svg = []
        for r in range(20):
            ry = 36 + r * 14
            lp_num, lp_txt, lp_k = left_pins[r]
            rp_num, rp_txt, rp_k = right_pins[r]
            lf, ls, lt = style_for(lp_k)
            rf, rs, rt = style_for(rp_k)
            rows_svg.append(
                f'<rect x="28" y="{ry}" width="174" height="12.2" rx="2.5" fill="{lf}" stroke="{ls}" stroke-width="0.9"/>'
                f'<text x="196" y="{ry+9.2}" font-family="{FONT_MONO}" font-weight="bold" font-size="7.3" text-anchor="end" fill="{lt}">{esc(lp_txt)}</text>'
                f'<circle cx="228" cy="{ry+6.1}" r="5.1" fill="{lf}" stroke="{ls}" stroke-width="1.1"/>'
                f'<text x="228" y="{ry+8.5}" font-family="{FONT_MONO}" font-weight="bold" font-size="6.4" text-anchor="middle" fill="{lt}">{lp_num}</text>'
                f'<circle cx="272" cy="{ry+6.1}" r="5.1" fill="{rf}" stroke="{rs}" stroke-width="1.1"/>'
                f'<text x="272" y="{ry+8.5}" font-family="{FONT_MONO}" font-weight="bold" font-size="6.4" text-anchor="middle" fill="{rt}">{rp_num}</text>'
                f'<rect x="298" y="{ry}" width="174" height="12.2" rx="2.5" fill="{rf}" stroke="{rs}" stroke-width="0.9"/>'
                f'<text x="304" y="{ry+9.2}" font-family="{FONT_MONO}" font-weight="bold" font-size="7.3" fill="{rt}">{esc(rp_txt)}</text>'
            )

        leg_p3 = (
            "Green = Safe Digital GPIO  |  Blue = GPIO 4 (DHT)  |  Orange = Hardware PWM (Servo/Tone)  |  Black = GND  |  Gray = Protected"
            if en
            else "Verde = GPIO Sigur  |  Albastru = GPIO 4 (DHT)  |  Portocaliu = PWM Hardware (Servo/Sunet)  |  Negru = GND  |  Gri = Protejat"
        )
        svg3 = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 500 342" width="500" height="342">
  <rect x="1" y="1" width="498" height="340" rx="7" fill="#FFFDF8" stroke="#D9A760" stroke-width="1.4"/>
  <text x="250" y="20" font-family="{FONT_SANS}" font-weight="bold" font-size="10.0" text-anchor="middle" fill="#231C18">{esc(t3)}</text>
  <rect x="214" y="31" width="72" height="288" rx="5" fill="#18362B" stroke="#0F241C" stroke-width="1.5"/>
  {''.join(rows_svg)}
  <text x="250" y="333" font-family="{FONT_SANS}" font-weight="bold" font-size="7.1" text-anchor="middle" fill="#5C4A3E">{esc(leg_p3)}</text>
</svg>
"""
        save_svg(f"vec_elec_pinout_{lang}.svg", svg3)

        # =====================================================================
        # 4. Project 1 Wiring: Morse Code SOS (Single LED + 220 Ohm on GPIO 17)
        # =====================================================================
        t4 = (
            "Project 1 Wiring: Single LED + 220 Ω Resistor on GPIO 17 (Morse SOS)"
            if en
            else "Conectare Proiectul 1: Un LED + Rezistență 220 Ω pe GPIO 17 (SOS Morse)"
        )
        svg4 = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 500 220" width="500" height="220">
  <rect x="1" y="1" width="498" height="218" rx="7" fill="#FFFDF8" stroke="#D9A760" stroke-width="1.4"/>
  <text x="250" y="20" font-family="{FONT_SANS}" font-weight="bold" font-size="10.0" text-anchor="middle" fill="#231C18">{esc(t4)}</text>
  {pi_header_box(14, 46, [("Pin 11", "GPIO 17", "#16A34A"), ("Pin 9", "GND (0V)", "#2563EB")])}
  {mini_breadboard_bg(186, 34, 16)}
  <!-- Jumper wires -->
  <path d="M142 82 L170 82 L170 94 L244 94" fill="none" stroke="#16A34A" stroke-width="2.6" stroke-linecap="round"/>
  <path d="M142 106 L162 106 L162 187 L212 187" fill="none" stroke="#2563EB" stroke-width="2.6" stroke-linecap="round"/>
  <!-- 220 Ohm resistor bridging col 4 (x=244) to col 9 (x=324) on row c (y=94) -->
  <line x1="244" y1="94" x2="324" y2="94" stroke="#64748B" stroke-width="2.4"/>
  <rect x="266" y="88" width="36" height="12" rx="4" fill="#E7CFA2" stroke="#8C6B3C" stroke-width="1.1"/>
  <rect x="273" y="89" width="3" height="10" fill="#DC2626"/>
  <rect x="280" y="89" width="3" height="10" fill="#DC2626"/>
  <rect x="287" y="89" width="3" height="10" fill="#78350F"/>
  <text x="284" y="84" font-family="{FONT_MONO}" font-weight="bold" font-size="7.5" text-anchor="middle" fill="#78350F">220 Ω</text>
  <!-- Red LED: Anode (+) at col 9 row b (324, 84), Cathode (-) at col 11 row b (356, 84) -> GND rail (356, 187) -->
  <line x1="324" y1="84" x2="334" y2="66" stroke="#64748B" stroke-width="2.2"/>
  <line x1="356" y1="84" x2="346" y2="66" stroke="#64748B" stroke-width="2.2"/>
  <circle cx="340" cy="60" r="10" fill="#EF4444" stroke="#991B1B" stroke-width="1.5"/>
  <text x="320" y="79" font-family="{FONT_MONO}" font-weight="bold" font-size="8" fill="#DC2626">+</text>
  <text x="361" y="79" font-family="{FONT_MONO}" font-weight="bold" font-size="8" fill="#2563EB">-</text>
  <!-- Jumper from Cathode col 11 row d (356, 104) to bottom GND rail (356, 187) -->
  <line x1="356" y1="104" x2="356" y2="187" stroke="#1E293B" stroke-width="2.4" stroke-linecap="round"/>
</svg>
"""
        save_svg(f"vec_proj1_morse_led_{lang}.svg", svg4)

        # =====================================================================
        # 5. Project 2 Wiring: Pedestrian Traffic Light (GPIO 17, 27, 22)
        # =====================================================================
        t5 = (
            "Project 2 Wiring: 3-LED Traffic Light (Red=17, Yellow=27, Green=22)"
            if en
            else "Conectare Proiectul 2: Semafor cu 3 LED-uri (Roșu=17, Galben=27, Verde=22)"
        )
        leds_p2 = [
            (0, "#DC2626", "#991B1B", "228", "260", "R"),
            (1, "#FACC15", "#A16207", "308", "340", "Y"),
            (2, "#22C55E", "#15803D", "388", "420", "G"),
        ]
        p2_parts = []
        for idx_l, lcol, lstr, ax, cx_k, lbl in leds_p2:
            ax_i, cx_i = int(ax), int(cx_k)
            wy = 76 + idx_l * 24
            p2_parts.append(
                f'<path d="M142 {wy} L{164+idx_l*6} {wy} L{164+idx_l*6} 150 L{ax_i} 150" fill="none" stroke="{lcol}" stroke-width="2.2"/>'
                # Vertical 220-ohm resistor across ravine from row g (y=150) to row d (y=104)
                f'<line x1="{ax_i}" y1="150" x2="{ax_i}" y2="104" stroke="#64748B" stroke-width="2.2"/>'
                f'<rect x="{ax_i-5}" y="116" width="10" height="22" rx="3" fill="#E7CFA2" stroke="#8C6B3C" stroke-width="1"/>'
                # LED from Anode (ax_i, 84) to Cathode (cx_i, 84)
                f'<line x1="{ax_i}" y1="84" x2="{ax_i+8}" y2="66" stroke="#64748B" stroke-width="2"/>'
                f'<line x1="{cx_i}" y1="84" x2="{cx_i-8}" y2="66" stroke="#64748B" stroke-width="2"/>'
                f'<circle cx="{(ax_i+cx_i)//2}" cy="60" r="9.5" fill="{lcol}" stroke="{lstr}" stroke-width="1.4"/>'
                f'<text x="{(ax_i+cx_i)//2}" y="63" font-family="{FONT_MONO}" font-weight="bold" font-size="7.5" text-anchor="middle" fill="#111">{lbl}</text>'
                # Cathode to top blue GND rail (y=59)
                f'<line x1="{cx_i}" y1="74" x2="{cx_i}" y2="59" stroke="#2563EB" stroke-width="2.1"/>'
            )
        svg5 = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 500 220" width="500" height="220">
  <rect x="1" y="1" width="498" height="218" rx="7" fill="#FFFDF8" stroke="#D9A760" stroke-width="1.4"/>
  <text x="250" y="20" font-family="{FONT_SANS}" font-weight="bold" font-size="10.0" text-anchor="middle" fill="#231C18">{esc(t5)}</text>
  {pi_header_box(14, 38, [("Pin 11", "GPIO 17 (R)", "#DC2626"), ("Pin 13", "GPIO 27 (Y)", "#EAB308"), ("Pin 15", "GPIO 22 (G)", "#16A34A"), ("Pin 9", "GND (0V)", "#2563EB")])}
  {mini_breadboard_bg(186, 34, 16)}
  <path d="M142 148 L156 148 L156 59 L212 59" fill="none" stroke="#2563EB" stroke-width="2.4"/>
  {''.join(p2_parts)}
</svg>
"""
        save_svg(f"vec_proj2_traffic_{lang}.svg", svg5)

        # =====================================================================
        # 6. Project 3 Wiring: Tactile Push-Button + 10k Pull-Down + LED
        # =====================================================================
        t6 = (
            "Project 3 Wiring: Push-Button + 10 kΩ Pull-Down (GPIO 23) & LED (GPIO 17)"
            if en
            else "Conectare Proiectul 3: Buton + Rezistență 10 kΩ Pull-Down (GPIO 23) și LED (GPIO 17)"
        )
        btn_note = (
            "10 kΩ pull-down keeps GPIO 23 at 0V until button connects 3.3V!"
            if en
            else "Rezistența de 10 kΩ ține GPIO 23 la 0V până când butonul trimite 3.3V!"
        )
        svg6 = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 500 228" width="500" height="228">
  <rect x="1" y="1" width="498" height="226" rx="7" fill="#FFFDF8" stroke="#D9A760" stroke-width="1.4"/>
  <text x="250" y="19" font-family="{FONT_SANS}" font-weight="bold" font-size="9.8" text-anchor="middle" fill="#231C18">{esc(t6)}</text>
  {pi_header_box(14, 36, [("Pin 1", "3.3V", "#D97706"), ("Pin 11", "GPIO 17", "#16A34A"), ("Pin 16", "GPIO 23", "#0284C7"), ("Pin 14", "GND (0V)", "#2563EB")])}
  {mini_breadboard_bg(186, 34, 16)}
  <!-- Power & GND rails -->
  <path d="M142 72 L166 72 L166 47 L212 47" fill="none" stroke="#D97706" stroke-width="2.4"/>
  <path d="M142 144 L158 144 L158 187 L212 187" fill="none" stroke="#2563EB" stroke-width="2.4"/>
  <!-- LED on Left of Breadboard (col 3..5) -->
  <path d="M142 96 L174 96 L174 150 L228 150" fill="none" stroke="#16A34A" stroke-width="2.2"/>
  <line x1="228" y1="150" x2="228" y2="104" stroke="#64748B" stroke-width="2.2"/>
  <rect x="223" y="116" width="10" height="22" rx="3" fill="#E7CFA2" stroke="#8C6B3C" stroke-width="1"/>
  <circle cx="244" cy="62" r="8.5" fill="#EF4444" stroke="#991B1B" stroke-width="1.4"/>
  <line x1="228" y1="84" x2="238" y2="68" stroke="#64748B" stroke-width="2"/>
  <line x1="260" y1="84" x2="250" y2="68" stroke="#64748B" stroke-width="2"/>
  <line x1="260" y1="104" x2="260" y2="187" stroke="#2563EB" stroke-width="2.1"/>

  <!-- Tactile Button straddling central ravine (cols 10..12: x=340..372, y=114..140) -->
  <rect x="334" y="110" width="44" height="32" rx="5" fill="#334155" stroke="#0F172A" stroke-width="1.5"/>
  <circle cx="356" cy="126" r="9.5" fill="#DC2626" stroke="#7F1D1D" stroke-width="1.2"/>
  <!-- 3.3V rail (y=47) -> left button col (340, 84) -->
  <line x1="340" y1="47" x2="340" y2="84" stroke="#D97706" stroke-width="2.4"/>
  <!-- Right button col (372, 150) -> GPIO 23 wire & 10k pull-down to GND rail (y=187) -->
  <path d="M142 120 L180 120 L180 160 L372 160" fill="none" stroke="#0284C7" stroke-width="2.4"/>
  <line x1="372" y1="150" x2="372" y2="187" stroke="#64748B" stroke-width="2.2"/>
  <rect x="367" y="162" width="10" height="20" rx="3" fill="#E7CFA2" stroke="#8C6B3C" stroke-width="1"/>
  <text x="412" y="175" font-family="{FONT_MONO}" font-weight="bold" font-size="7.6" fill="#78350F">10 kΩ</text>
  <text x="250" y="218" font-family="{FONT_SANS}" font-weight="bold" font-size="7.7" text-anchor="middle" fill="#134B4E">{esc(btn_note)}</text>
</svg>
"""
        save_svg(f"vec_proj3_button_{lang}.svg", svg6)

        # =====================================================================
        # 7. Project 4 Wiring: 4-LED Bar Graph [17, 27, 22, 24]
        # =====================================================================
        t7 = (
            "Project 4 Wiring: 4-LED Bar Graph using a List [17, 27, 22, 24]"
            if en
            else "Conectare Proiectul 4: Bară cu 4 LED-uri Folosind o Listă [17, 27, 22, 24]"
        )
        bar_leds = [
            (0, 17, "#22C55E", 228),
            (1, 27, "#84CC16", 292),
            (2, 22, "#FACC15", 356),
            (3, 24, "#EF4444", 420),
        ]
        p4_items = []
        for idx_b, bcm, lcol, ax in bar_leds:
            cx_k = ax + 16
            wy = 66 + idx_b * 24
            p4_items.append(
                f'<path d="M142 {wy} L{158+idx_b*5} {wy} L{158+idx_b*5} 150 L{ax} 150" fill="none" stroke="{lcol}" stroke-width="2.1"/>'
                f'<line x1="{ax}" y1="150" x2="{ax}" y2="104" stroke="#64748B" stroke-width="2.2"/>'
                f'<rect x="{ax-5}" y="116" width="10" height="22" rx="3" fill="#E7CFA2" stroke="#8C6B3C" stroke-width="1"/>'
                f'<circle cx="{ax+8}" cy="64" r="8.5" fill="{lcol}" stroke="#1E293B" stroke-width="1.2"/>'
                f'<text x="{ax+8}" y="50" font-family="{FONT_MONO}" font-weight="bold" font-size="6.8" text-anchor="middle" fill="#231C18">[{idx_b}]={bcm}</text>'
                f'<line x1="{ax}" y1="84" x2="{ax+4}" y2="71" stroke="#64748B" stroke-width="1.8"/>'
                f'<line x1="{cx_k}" y1="84" x2="{cx_k-4}" y2="71" stroke="#64748B" stroke-width="1.8"/>'
                f'<line x1="{cx_k}" y1="104" x2="{cx_k}" y2="187" stroke="#2563EB" stroke-width="2.0"/>'
            )
        svg7 = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 500 222" width="500" height="222">
  <rect x="1" y="1" width="498" height="220" rx="7" fill="#FFFDF8" stroke="#D9A760" stroke-width="1.4"/>
  <text x="250" y="20" font-family="{FONT_SANS}" font-weight="bold" font-size="10.0" text-anchor="middle" fill="#231C18">{esc(t7)}</text>
  {pi_header_box(14, 30, [("Pin 11", "GPIO 17 [0]", "#22C55E"), ("Pin 13", "GPIO 27 [1]", "#84CC16"), ("Pin 15", "GPIO 22 [2]", "#EAB308"), ("Pin 18", "GPIO 24 [3]", "#EF4444"), ("Pin 20", "GND (0V)", "#2563EB")])}
  {mini_breadboard_bg(186, 34, 16)}
  <path d="M142 162 L152 162 L152 187 L212 187" fill="none" stroke="#2563EB" stroke-width="2.3"/>
  {''.join(p4_items)}
</svg>
"""
        save_svg(f"vec_proj4_led_bar_{lang}.svg", svg7)

        # =====================================================================
        # 8. Project 5 Wiring: TowerPro SG90 Micro-Servo on GPIO 18 (50 Hz PWM)
        # =====================================================================
        t8 = (
            "Project 5 Wiring: TowerPro SG90 Micro-Servo (5V, GND & GPIO 18 PWM0)"
            if en
            else "Conectare Proiectul 5: Micro-Servomotor TowerPro SG90 (5V, GND și GPIO 18 PWM0)"
        )
        w_sig = "Orange/Yellow = PWM Signal (GPIO 18, 50 Hz)" if en else "Portocaliu/Galben = Semnal PWM (GPIO 18, 50 Hz)"
        w_vcc = "Red = 5V Power (Pin 2 — 1 unloaded SG90)" if en else "Roșu = Alimentare 5V (Pin 2 — 1 SG90 fără sarcină)"
        w_gnd = "Brown/Black = GND (Pin 6)" if en else "Maro/Negru = GND (Pin 6)"
        pwm_note = (
            "50 Hz Pulses (every 20 ms):   1.0 ms = 0°   |   1.5 ms = 90°   |   2.0 ms = 180°"
            if en
            else "Impulsuri 50 Hz (la 20 ms):   1.0 ms = 0°   |   1.5 ms = 90°   |   2.0 ms = 180°"
        )
        svg8 = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 500 222" width="500" height="222">
  <rect x="1" y="1" width="498" height="220" rx="7" fill="#FFFDF8" stroke="#D9A760" stroke-width="1.4"/>
  <text x="250" y="20" font-family="{FONT_SANS}" font-weight="bold" font-size="10.0" text-anchor="middle" fill="#231C18">{esc(t8)}</text>
  {pi_header_box(16, 42, [("Pin 2", "5V POWER", "#DC2626"), ("Pin 6", "GND (0V)", "#78350F"), ("Pin 12", "GPIO 18 PWM", "#EA580C")])}

  <!-- 3-pin Dupont junction -->
  <rect x="196" y="72" width="26" height="58" rx="3" fill="#1E293B" stroke="#0F172A" stroke-width="1.3"/>
  <path d="M144 78 L196 84" fill="none" stroke="#DC2626" stroke-width="3.2"/>
  <path d="M144 102 L196 101" fill="none" stroke="#78350F" stroke-width="3.2"/>
  <path d="M144 126 L196 118" fill="none" stroke="#F59E0B" stroke-width="3.2"/>

  <path d="M222 84 L326 84" fill="none" stroke="#DC2626" stroke-width="3.2"/>
  <path d="M222 101 L326 101" fill="none" stroke="#78350F" stroke-width="3.2"/>
  <path d="M222 118 L326 118" fill="none" stroke="#F59E0B" stroke-width="3.2"/>

  <text x="228" y="48" font-family="{FONT_SANS}" font-weight="bold" font-size="7.7" fill="#B91C1C">{esc(w_vcc)}</text>
  <text x="228" y="61" font-family="{FONT_SANS}" font-weight="bold" font-size="7.7" fill="#78350F">{esc(w_gnd)}</text>
  <text x="228" y="146" font-family="{FONT_SANS}" font-weight="bold" font-size="7.7" fill="#C2410C">{esc(w_sig)}</text>

  <!-- Translucent Blue SG90 Servo Body + White Horn Arc (0..90..180 deg) -->
  <rect x="326" y="66" width="116" height="72" rx="7" fill="#2563EB" stroke="#1E3A8A" stroke-width="1.8"/>
  <rect x="314" y="84" width="12" height="36" rx="2" fill="#1D4ED8" stroke="#1E3A8A" stroke-width="1.2"/>
  <rect x="442" y="84" width="12" height="36" rx="2" fill="#1D4ED8" stroke="#1E3A8A" stroke-width="1.2"/>
  <text x="372" y="126" font-family="{FONT_MONO}" font-weight="bold" font-size="9.5" fill="#EFF6FF">SG90 9g</text>

  <!-- Gear hub & 0/90/180 angle fan -->
  <path d="M366 88 A44 44 0 0 1 454 88" fill="none" stroke="#F59E0B" stroke-width="1.5" stroke-dasharray="3,2"/>
  <!-- 90 deg vertical barrier arm -->
  <rect x="405" y="38" width="10" height="52" rx="5" fill="#F8FAFC" stroke="#334155" stroke-width="1.4"/>
  <!-- 0 deg ghost arm -->
  <rect x="364" y="83" width="46" height="9" rx="4.5" fill="#E2E8F0" fill-opacity="0.7" stroke="#64748B" stroke-width="1" stroke-dasharray="2,2"/>
  <circle cx="410" cy="88" r="8" fill="#F8FAFC" stroke="#1E293B" stroke-width="1.5"/>
  <circle cx="410" cy="88" r="2.5" fill="#1E293B"/>
  <text x="356" y="90" font-family="{FONT_MONO}" font-weight="bold" font-size="7.5" text-anchor="end" fill="#334155">0°</text>
  <text x="410" y="33" font-family="{FONT_MONO}" font-weight="bold" font-size="7.8" text-anchor="middle" fill="#C2410C">90°</text>
  <text x="462" y="90" font-family="{FONT_MONO}" font-weight="bold" font-size="7.5" fill="#334155">180°</text>

  <rect x="24" y="186" width="452" height="24" rx="5" fill="#FCE3B4" stroke="#C97A1E" stroke-width="1.2"/>
  <text x="250" y="202" font-family="{FONT_MONO}" font-weight="bold" font-size="8.2" text-anchor="middle" fill="#633206">{esc(pwm_note)}</text>
</svg>
"""
        save_svg(f"vec_proj5_servo_{lang}.svg", svg8)

        # =====================================================================
        # 9. Project 6 Wiring: DHT11/DHT22 3-Pin Sensor (GPIO 4) + SG90 Dial (GPIO 18)
        # =====================================================================
        t9 = (
            "Project 6 Wiring: DHT11/DHT22 Sensor (GPIO 4) + Analog Servo Dial (GPIO 18)"
            if en
            else "Conectare Proiectul 6: Senzor DHT11/DHT22 (GPIO 4) + Termometru cu Servo (GPIO 18)"
        )
        dht_sub = "3-Pin Module (Built-in Pull-Up)" if en else "Modul cu 3 Pini (Pull-Up Integrat)"
        dial_sub = "Analog Servo Thermometer (15°C..35°C)" if en else "Termometru Analogic cu Servo (15°C..35°C)"
        svg9 = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 500 232" width="500" height="232">
  <rect x="1" y="1" width="498" height="230" rx="7" fill="#FFFDF8" stroke="#D9A760" stroke-width="1.4"/>
  <text x="250" y="20" font-family="{FONT_SANS}" font-weight="bold" font-size="9.8" text-anchor="middle" fill="#231C18">{esc(t9)}</text>
  {pi_header_box(14, 34, [("Pin 1", "3.3V (DHT)", "#D97706"), ("Pin 7", "GPIO 4 DATA", "#0284C7"), ("Pin 9", "GND (DHT)", "#2563EB"), ("Pin 2", "5V (SG90)", "#DC2626"), ("Pin 6", "GND (SG90)", "#78350F"), ("Pin 12", "GPIO 18 PWM", "#EA580C")])}

  <!-- Center: 3-Pin DHT11 / DHT22 Sensor Module -->
  <rect x="190" y="38" width="128" height="168" rx="7" fill="#EDF7F7" stroke="#2F7D80" stroke-width="1.3"/>
  <text x="254" y="54" font-family="{FONT_SANS}" font-weight="bold" font-size="8.4" text-anchor="middle" fill="#134B4E">DHT11 / DHT22</text>
  <text x="254" y="65" font-family="{FONT_SANS}" font-size="7.1" text-anchor="middle" fill="#2F7D80">{esc(dht_sub)}</text>
  <!-- Blue grid sensor housing on PCB -->
  <rect x="220" y="74" width="68" height="74" rx="5" fill="#0EA5E9" stroke="#0369A1" stroke-width="1.5"/>
  <line x1="234" y1="82" x2="234" y2="140" stroke="#BAE6FD" stroke-width="1.2"/>
  <line x1="254" y1="82" x2="254" y2="140" stroke="#BAE6FD" stroke-width="1.2"/>
  <line x1="274" y1="82" x2="274" y2="140" stroke="#BAE6FD" stroke-width="1.2"/>
  <line x1="226" y1="98" x2="282" y2="98" stroke="#BAE6FD" stroke-width="1.2"/>
  <line x1="226" y1="118" x2="282" y2="118" stroke="#BAE6FD" stroke-width="1.2"/>
  <!-- 3 module pins: VCC (+), DATA (OUT), GND (-) -->
  <text x="228" y="162" font-family="{FONT_MONO}" font-weight="bold" font-size="7.2" text-anchor="middle" fill="#B45309">VCC</text>
  <text x="254" y="162" font-family="{FONT_MONO}" font-weight="bold" font-size="7.2" text-anchor="middle" fill="#0369A1">DATA</text>
  <text x="280" y="162" font-family="{FONT_MONO}" font-weight="bold" font-size="7.2" text-anchor="middle" fill="#1E40AF">GND</text>
  <line x1="228" y1="166" x2="228" y2="184" stroke="#64748B" stroke-width="2.6"/>
  <line x1="254" y1="166" x2="254" y2="184" stroke="#64748B" stroke-width="2.6"/>
  <line x1="280" y1="166" x2="280" y2="184" stroke="#64748B" stroke-width="2.6"/>
  <!-- Wires to Pi Pins 1, 7, 9 -->
  <path d="M142 70 L172 70 L172 184 L228 184" fill="none" stroke="#D97706" stroke-width="2.3"/>
  <path d="M142 94 L164 94 L164 191 L254 191 L254 184" fill="none" stroke="#0284C7" stroke-width="2.3"/>
  <path d="M142 118 L156 118 L156 198 L280 198 L280 184" fill="none" stroke="#2563EB" stroke-width="2.3"/>

  <!-- Right: Analog SG90 Thermometer Dial Card -->
  <rect x="332" y="38" width="154" height="168" rx="7" fill="#FFF7ED" stroke="#EA580C" stroke-width="1.3"/>
  <text x="409" y="54" font-family="{FONT_SANS}" font-weight="bold" font-size="8.0" text-anchor="middle" fill="#9A3412">{esc(dial_sub)}</text>
  <!-- Semicircle Temperature Gauge -->
  <path d="M356 142 A53 53 0 0 1 462 142" fill="none" stroke="#FDBA74" stroke-width="9" stroke-linecap="round"/>
  <path d="M356 142 A53 53 0 0 1 462 142" fill="none" stroke="#9A3412" stroke-width="1.4"/>
  <!-- Needle pointing to ~23 C (72 deg) -->
  <line x1="409" y1="142" x2="394" y2="96" stroke="#DC2626" stroke-width="3.0" stroke-linecap="round"/>
  <circle cx="409" cy="142" r="6" fill="#2563EB" stroke="#1E3A8A" stroke-width="1.4"/>
  <text x="349" y="156" font-family="{FONT_MONO}" font-weight="bold" font-size="7.3" fill="#0369A1">15°C (0°)</text>
  <text x="409" y="80" font-family="{FONT_MONO}" font-weight="bold" font-size="7.6" text-anchor="middle" fill="#15803D">25°C (90°)</text>
  <text x="469" y="156" font-family="{FONT_MONO}" font-weight="bold" font-size="7.3" text-anchor="end" fill="#DC2626">35°C (180°)</text>
  <!-- Servo wires -->
  <path d="M142 142 L182 142 L182 214 L388 214 L388 184" fill="none" stroke="#DC2626" stroke-width="2.0"/>
  <path d="M142 166 L176 166 L176 219 L409 219 L409 184" fill="none" stroke="#78350F" stroke-width="2.0"/>
  <path d="M142 190 L170 190 L170 224 L430 224 L430 184" fill="none" stroke="#F59E0B" stroke-width="2.0"/>
  <rect x="376" y="164" width="66" height="22" rx="4" fill="#2563EB" stroke="#1E3A8A" stroke-width="1.2"/>
  <text x="409" y="178" font-family="{FONT_MONO}" font-weight="bold" font-size="7.8" text-anchor="middle" fill="#FFF">SG90</text>
</svg>
"""
        save_svg(f"vec_proj6_weather_{lang}.svg", svg9)

        # =====================================================================
        # 10. Project 7 Wiring: Piezo Buzzer (GPIO 18) + 4-Key Mini-Piano (17, 27, 22, 23)
        # =====================================================================
        t10 = (
            "Project 7 Wiring: Piezo Buzzer (GPIO 18) & 4-Key Mini-Piano (GPIO 17, 27, 22, 23)"
            if en
            else "Conectare Proiectul 7: Buzzer Piezo (GPIO 18) și Mini-Pian cu 4 Clape (GPIO 17, 27, 22, 23)"
        )
        p7_footer = (
            "Each key connects 3.3V when pressed, while a 10 kΩ pull-down resistor holds the GPIO input at 0V when released"
            if en
            else "Fiecare clapă trimite 3,3V când este apăsată, iar rezistența pull-down de 10 kΩ ține intrarea GPIO la 0V în repaus"
        )
        # Breadboard at x=184, y=34, cols=16 -> width=290 (x=184..474, cleanly inside 500px frame!)
        # Column centers: cx(c) = 184 + 26 + c*16 = 210 + c*16
        #   Buzzer: Col 2 (226) & Col 3 (242)
        #   Key C4: Col 5 (274) & Col 6 (290)
        #   Key D4: Col 8 (322) & Col 9 (338)
        #   Key E4: Col 11 (370) & Col 12 (386)
        #   Key G4: Col 14 (418) & Col 15 (434)
        piano_keys = [
            ("C4" if en else "Do4", 262, 17, "#16A34A", 274),
            ("D4" if en else "Re4", 294, 27, "#0284C7", 322),
            ("E4" if en else "Mi4", 330, 22, "#7C3AED", 370),
            ("G4" if en else "Sol4", 392, 23, "#E11D48", 418),
        ]
        p7_items = []
        for idx_k, (note_lbl, hz, bcm, kcol, kx) in enumerate(piano_keys):
            rx = kx + 16
            py_hdr = 136 + idx_k * 24
            wy_bus = 141 + idx_k * 3
            p7_items.append(
                # 3.3V top rail (y=47) -> row 'a' (y=74) on column kx; internal 5-hole clip carries 3.3V to row 'e' (y=114)!
                f'<line x1="{kx}" y1="47" x2="{kx}" y2="74" stroke="#D97706" stroke-width="2.2" stroke-linecap="round"/>'
                f'<circle cx="{kx}" cy="47" r="2.2" fill="#D97706"/>'
                # Crisp label badge over rows b..d (y=79..103) — completely clear of wires!
                f'<rect x="{kx-5}" y="79" width="36" height="23" rx="3.5" fill="#FFFDF8" stroke="{kcol}" stroke-width="1.0"/>'
                f'<text x="{kx+13}" y="89.5" font-family="{FONT_MONO}" font-weight="bold" font-size="7.1" text-anchor="middle" fill="#231C18">{esc(note_lbl)}</text>'
                f'<text x="{kx+13}" y="98.5" font-family="{FONT_MONO}" font-size="5.9" text-anchor="middle" fill="#475569">{hz}Hz</text>'
                # Tactile push-button straddling central ravine (y=110..140)
                f'<rect x="{kx-5}" y="110" width="26" height="28" rx="4" fill="#334155" stroke="#0F172A" stroke-width="1.3"/>'
                f'<circle cx="{kx+8}" cy="124" r="7.5" fill="{kcol}" stroke="#0F172A" stroke-width="1.0"/>'
                # Right leg -> 10k pull-down resistor (Brn-Blk-Org) down to bottom GND rail (y=187)
                f'<line x1="{rx}" y1="138" x2="{rx}" y2="187" stroke="#64748B" stroke-width="2.1"/>'
                f'<rect x="{rx-4.5}" y="156" width="9" height="20" rx="2.5" fill="#E7CFA2" stroke="#8C6B3C" stroke-width="0.9"/>'
                f'<rect x="{rx-3.5}" y="160" width="7" height="2" fill="#78350F"/>'
                f'<rect x="{rx-3.5}" y="165" width="7" height="2" fill="#111827"/>'
                f'<rect x="{rx-3.5}" y="170" width="7" height="2" fill="#EA580C"/>'
                # Signal wire back to Pi GPIO header
                f'<path d="M140 {py_hdr} L{156+idx_k*5} {py_hdr} L{156+idx_k*5} {wy_bus} L{rx} {wy_bus}" fill="none" stroke="{kcol}" stroke-width="1.9" stroke-linecap="round"/>'
                f'<circle cx="{rx}" cy="{wy_bus}" r="2.1" fill="{kcol}"/>'
            )

        svg10 = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 500 246" width="500" height="246">
  <rect x="1" y="1" width="498" height="244" rx="7" fill="#FFFDF8" stroke="#D9A760" stroke-width="1.4"/>
  <text x="250" y="19" font-family="{FONT_SANS}" font-weight="bold" font-size="9.6" text-anchor="middle" fill="#231C18">{esc(t10)}</text>
  {pi_header_box(12, 28, [("Pin 1", "3.3V RAIL", "#D97706"), ("Pin 6", "GND (0V)", "#2563EB"), ("Pin 12", "GPIO 18 BUZ", "#EA580C"), ("Pin 11", "GPIO 17 C4", "#16A34A"), ("Pin 13", "GPIO 27 D4", "#0284C7"), ("Pin 15", "GPIO 22 E4", "#7C3AED"), ("Pin 16", "GPIO 23 G4", "#E11D48")])}
  {mini_breadboard_bg(184, 34, 16)}

  <!-- 3.3V & GND feeder wires -->
  <path d="M140 64 L176 64 L176 47 L210 47" fill="none" stroke="#D97706" stroke-width="2.4" stroke-linecap="round"/>
  <path d="M140 88 L170 88 L170 187 L210 187" fill="none" stroke="#2563EB" stroke-width="2.4" stroke-linecap="round"/>

  <!-- Passive Piezo Buzzer cylinder on Cols 2 (226) & 3 (242), label inside housing so zero wires cross text! -->
  <path d="M140 112 L226 112 L226 94" fill="none" stroke="#EA580C" stroke-width="2.4" stroke-linecap="round"/>
  <line x1="242" y1="94" x2="242" y2="187" stroke="#2563EB" stroke-width="2.1" stroke-linecap="round"/>
  <circle cx="234" cy="79" r="18.5" fill="#1E293B" stroke="#0F172A" stroke-width="1.6"/>
  <circle cx="234" cy="75" r="4.8" fill="#94A3B8"/>
  <text x="223" y="73" font-family="{FONT_MONO}" font-weight="bold" font-size="7.5" fill="#FDBA74">+</text>
  <text x="244" y="73" font-family="{FONT_MONO}" font-weight="bold" font-size="7.5" fill="#93C5FD">-</text>
  <text x="234" y="91" font-family="{FONT_MONO}" font-weight="bold" font-size="6.1" text-anchor="middle" fill="#F8FAFC">PIEZO</text>

  {''.join(p7_items)}
  <rect x="278" y="205" width="160" height="16" rx="4" fill="#FEF3C7" stroke="#D97706" stroke-width="0.9"/>
  <text x="358" y="216" font-family="{FONT_MONO}" font-weight="bold" font-size="7.1" text-anchor="middle" fill="#78350F">4 × 10 kΩ pull-down -> GND</text>
  <text x="250" y="236" font-family="{FONT_SANS}" font-weight="bold" font-size="7.4" text-anchor="middle" fill="#134B4E">{esc(p7_footer)}</text>
</svg>
"""
        save_svg(f"vec_proj7_music_box_{lang}.svg", svg10)

        # =====================================================================
        # 11. Project 8 Wiring: HC-SR04 Ultrasonic Sensor + 1k/2k Voltage Divider + Optional SG90
        # =====================================================================
        t11 = (
            "Project 8 Wiring: HC-SR04 Ultrasonic Bat-Radar & 1 kΩ + 2 kΩ Voltage Divider"
            if en
            else "Conectare Proiectul 8: Radar Ultrasonic HC-SR04 și Divizor 1 kΩ + 2 kΩ"
        )
        div_title = "Breadboard 5V -> 3.3V Divider" if en else "Divizor pe Breadboard 5V -> 3,3V"
        div_safe_1 = "SAFE 3.33V" if en else "3,33V SIGUR"
        div_safe_2 = "-> GPIO 25"
        r1_bands = "(Brn-Blk-Red)" if en else "(Maro-Negru-Roșu)"
        r2_bands = "(Red-Blk-Red)" if en else "(Roșu-Negru-Roșu)"
        opt_servo = "Optional: Mount HC-SR04 on SG90 (GPIO 18)" if en else "Opțional: HC-SR04 pe SG90 (GPIO 18)"
        div_rule = (
            "NEVER wire 5V ECHO straight to a Pi pin! R1 (1 kΩ) + R2 (2 kΩ) steps 5V safely down to 3.33V."
            if en
            else "NU lega niciodată ECHO (5V) direct la Pi! R1 (1 kΩ) + R2 (2 kΩ) coboară 5V în siguranță la 3,33V."
        )
        svg11 = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 500 242" width="500" height="242">
  <rect x="1" y="1" width="498" height="240" rx="7" fill="#FFFDF8" stroke="#D9A760" stroke-width="1.4"/>
  <text x="250" y="19" font-family="{FONT_SANS}" font-weight="bold" font-size="9.8" text-anchor="middle" fill="#231C18">{esc(t11)}</text>
  {pi_header_box(12, 30, [("Pin 2", "5V (VCC)", "#DC2626"), ("Pin 6", "GND (0V)", "#2563EB"), ("Pin 18", "GPIO 24 TRG", "#0284C7"), ("Pin 22", "GPIO 25 ECH", "#16A34A"), ("Pin 12", "GPIO 18 SRV", "#EA580C")])}

  <!-- Center: HC-SR04 Ultrasonic Transducer Module -->
  <rect x="172" y="32" width="140" height="84" rx="6" fill="#0369A1" stroke="#0C4A6E" stroke-width="1.6"/>
  <text x="242" y="47" font-family="{FONT_MONO}" font-weight="bold" font-size="8.6" text-anchor="middle" fill="#E0F2FE">HC-SR04 SONAR</text>
  <!-- Left "T" & Right "R" aluminum ultrasonic cylinders -->
  <circle cx="207" cy="76" r="20" fill="#E2E8F0" stroke="#475569" stroke-width="1.8"/>
  <circle cx="207" cy="76" r="13" fill="#94A3B8" stroke="#475569" stroke-width="1.0"/>
  <text x="207" y="79" font-family="{FONT_MONO}" font-weight="bold" font-size="8.0" text-anchor="middle" fill="#1E293B">T</text>
  <circle cx="277" cy="76" r="20" fill="#E2E8F0" stroke="#475569" stroke-width="1.8"/>
  <circle cx="277" cy="76" r="13" fill="#94A3B8" stroke="#475569" stroke-width="1.0"/>
  <text x="277" y="79" font-family="{FONT_MONO}" font-weight="bold" font-size="8.0" text-anchor="middle" fill="#1E293B">R</text>

  <!-- 4 pins at bottom of HC-SR04: VCC(200), TRIG(228), ECHO(256), GND(284) -->
  <text x="200" y="112" font-family="{FONT_MONO}" font-weight="bold" font-size="6.7" text-anchor="middle" fill="#FEF08A">VCC</text>
  <text x="228" y="112" font-family="{FONT_MONO}" font-weight="bold" font-size="6.7" text-anchor="middle" fill="#BAE6FD">TRIG</text>
  <text x="256" y="112" font-family="{FONT_MONO}" font-weight="bold" font-size="6.7" text-anchor="middle" fill="#BBF7D0">ECHO</text>
  <text x="284" y="112" font-family="{FONT_MONO}" font-weight="bold" font-size="6.7" text-anchor="middle" fill="#DDD6FE">GND</text>
  <line x1="200" y1="116" x2="200" y2="130" stroke="#64748B" stroke-width="2.6"/>
  <line x1="228" y1="116" x2="228" y2="130" stroke="#64748B" stroke-width="2.6"/>
  <line x1="256" y1="116" x2="256" y2="130" stroke="#64748B" stroke-width="2.6"/>
  <line x1="284" y1="116" x2="284" y2="130" stroke="#64748B" stroke-width="2.6"/>

  <!-- Wires from Pi to HC-SR04 (all routed cleanly in y=134..156 channel above optional servo badge!) -->
  <path d="M140 66 L163 66 L163 135 L200 135 L200 130" fill="none" stroke="#DC2626" stroke-width="2.3" stroke-linecap="round"/>
  <path d="M140 114 L157 114 L157 143 L228 143 L228 130" fill="none" stroke="#0284C7" stroke-width="2.3" stroke-linecap="round"/>
  <path d="M140 90 L151 90 L151 154 L284 154 L284 130" fill="none" stroke="#2563EB" stroke-width="2.3" stroke-linecap="round"/>

  <!-- Optional SG90 sweep note badge at x=155..301, y=166..186 (100% clear of x=308 GND wire!) -->
  <rect x="155" y="166" width="146" height="20" rx="4" fill="#FFF7ED" stroke="#EA580C" stroke-width="1.1" stroke-dasharray="3,2"/>
  <path d="M140 162 L149 162 L149 176 L155 176" fill="none" stroke="#EA580C" stroke-width="1.9" stroke-dasharray="3,2"/>
  <text x="228" y="179" font-family="{FONT_SANS}" font-weight="bold" font-size="6.5" text-anchor="middle" fill="#9A3412">{esc(opt_servo)}</text>

  <!-- Right: Highlighted Breadboard Voltage Divider Card (x=326..488, y=32..198) -->
  <rect x="326" y="32" width="162" height="166" rx="7" fill="#ECFDF5" stroke="#059669" stroke-width="1.5"/>
  <text x="407" y="47" font-family="{FONT_SANS}" font-weight="bold" font-size="7.9" text-anchor="middle" fill="#065F46">{esc(div_title)}</text>

  <!-- Mini breadboard tie-row strips illustrating the 3 breadboard rows (ECHO row, shared 3.3V row, GND rail) -->
  <rect x="342" y="57" width="38" height="130" rx="4" fill="#FAF6EE" stroke="#B8A992" stroke-width="1.0"/>
  <rect x="346" y="62" width="30" height="7" rx="2" fill="#FDE68A" stroke="#D97706" stroke-width="0.7"/>
  <rect x="346" y="114" width="30" height="8" rx="2" fill="#BBF7D0" stroke="#16A34A" stroke-width="0.8"/>
  <rect x="346" y="174" width="30" height="7" rx="2" fill="#BFDBFE" stroke="#2563EB" stroke-width="0.7"/>

  <!-- ECHO 5V enters top node of R1 (1 kOhm) at x=362 -->
  <path d="M256 130 L256 148 L314 148 L314 65 L362 65" fill="none" stroke="#D97706" stroke-width="2.4" stroke-linecap="round"/>
  <circle cx="362" cy="65" r="2.8" fill="#D97706"/>
  <text x="386" y="68" font-family="{FONT_MONO}" font-weight="bold" font-size="7.1" fill="#B45309">ECHO (5V)</text>

  <!-- R1 = 1 kOhm (Brown - Black - Red - Gold) -->
  <line x1="362" y1="65" x2="362" y2="118" stroke="#475569" stroke-width="2.3"/>
  <rect x="355" y="75" width="14" height="30" rx="3.5" fill="#E7CFA2" stroke="#8C6B3C" stroke-width="1.2"/>
  <rect x="356" y="80" width="12" height="2.6" fill="#78350F"/>
  <rect x="356" y="86" width="12" height="2.6" fill="#111827"/>
  <rect x="356" y="92" width="12" height="2.6" fill="#DC2626"/>
  <rect x="356" y="99" width="12" height="2.2" fill="#D4AF37"/>
  <text x="386" y="88" font-family="{FONT_MONO}" font-weight="bold" font-size="7.8" fill="#78350F">R1 = 1 kΩ</text>
  <text x="386" y="98" font-family="{FONT_SANS}" font-size="6.6" fill="#92400E">{esc(r1_bands)}</text>

  <!-- Center tap (362, 118) -> GPIO 25 (3.33V safe!) routed along y=195 clear of all badges -->
  <circle cx="362" cy="118" r="4.0" fill="#16A34A"/>
  <path d="M362 118 L320 118 L320 194 L146 194 L146 138 L140 138" fill="none" stroke="#16A34A" stroke-width="2.5" stroke-linecap="round"/>
  <rect x="384" y="107" width="96" height="23" rx="4" fill="#DCFCE7" stroke="#16A34A" stroke-width="1.1"/>
  <text x="432" y="117" font-family="{FONT_MONO}" font-weight="bold" font-size="7.0" text-anchor="middle" fill="#14532D">{esc(div_safe_1)}</text>
  <text x="432" y="126.5" font-family="{FONT_MONO}" font-weight="bold" font-size="7.0" text-anchor="middle" fill="#15803D">{esc(div_safe_2)}</text>

  <!-- R2 = 2 kOhm (Red - Black - Red - Gold) from center tap down to GND -->
  <line x1="362" y1="118" x2="362" y2="178" stroke="#475569" stroke-width="2.3"/>
  <rect x="355" y="135" width="14" height="30" rx="3.5" fill="#E7CFA2" stroke="#8C6B3C" stroke-width="1.2"/>
  <rect x="356" y="140" width="12" height="2.6" fill="#DC2626"/>
  <rect x="356" y="146" width="12" height="2.6" fill="#111827"/>
  <rect x="356" y="152" width="12" height="2.6" fill="#DC2626"/>
  <rect x="356" y="159" width="12" height="2.2" fill="#D4AF37"/>
  <text x="386" y="148" font-family="{FONT_MONO}" font-weight="bold" font-size="7.8" fill="#78350F">R2 = 2 kΩ</text>
  <text x="386" y="158" font-family="{FONT_SANS}" font-size="6.6" fill="#92400E">{esc(r2_bands)}</text>

  <path d="M284 154 L308 154 L308 178 L362 178" fill="none" stroke="#2563EB" stroke-width="2.3" stroke-linecap="round"/>
  <circle cx="362" cy="178" r="2.8" fill="#2563EB"/>
  <text x="386" y="181" font-family="{FONT_MONO}" font-weight="bold" font-size="7.3" fill="#1D4ED8">GND (0V)</text>

  <!-- Bottom safety banner -->
  <rect x="14" y="208" width="472" height="23" rx="5" fill="#FEF3C7" stroke="#D97706" stroke-width="1.2"/>
  <text x="250" y="222.5" font-family="{FONT_SANS}" font-weight="bold" font-size="7.5" text-anchor="middle" fill="#78350F">{esc(div_rule)}</text>
</svg>
"""
        save_svg(f"vec_proj8_ultrasonic_radar_{lang}.svg", svg11)

        # =====================================================================
        # 12. Project 9 Wiring: HC-SR501 PIR Motion Sensor + Red LED + Buzzer + /alarm_log.txt
        # =====================================================================
        t12 = (
            "Project 9 Wiring: HC-SR501 PIR Sensor, Breadboard LED + Buzzer & SD Logger"
            if en
            else "Conectare Proiectul 9: Senzor PIR HC-SR501, LED + Buzzer și Jurnal pe Cardul SD"
        )
        pir_dome = "White Fresnel Dome" if en else "Dom Alb Fresnel"
        pir_safe = "OUT = 3.3V Native (Safe!)" if en else "OUT = 3,3V Nativ (Sigur!)"
        alarm_stage = "Breadboard Alarm Outputs" if en else "Ieșiri Alarmă pe Breadboard"
        sd_label = "FAT32 SD Log: /alarm_log.txt" if en else "Jurnal Card SD: /alarm_log.txt"
        p9_note = (
            "State Machine:  ARMED (quiet)  ->  TRIGGERED (LED + siren + file_append '/alarm_log.txt')  ->  COOLDOWN"
            if en
            else "Automat de Stări:  ARMAT (liniște)  ->  DECLANȘAT (LED + sirenă + file_append '/alarm_log.txt')  ->  PAUZĂ"
        )
        svg12 = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 500 242" width="500" height="242">
  <rect x="1" y="1" width="498" height="240" rx="7" fill="#FFFDF8" stroke="#D9A760" stroke-width="1.4"/>
  <text x="250" y="19" font-family="{FONT_SANS}" font-weight="bold" font-size="9.5" text-anchor="middle" fill="#231C18">{esc(t12)}</text>
  {pi_header_box(12, 30, [("Pin 4", "5V (PIR)", "#DC2626"), ("Pin 6", "GND (0V)", "#2563EB"), ("Pin 11", "GPIO 17 PIR", "#16A34A"), ("Pin 13", "GPIO 27 LED", "#E11D48"), ("Pin 12", "GPIO 18 BUZ", "#EA580C")])}

  <!-- Center: HC-SR501 PIR Sensor Module (x=174..308, y=32..172) -->
  <rect x="174" y="32" width="134" height="140" rx="7" fill="#DCFCE7" stroke="#15803D" stroke-width="1.4"/>
  <text x="241" y="46" font-family="{FONT_MONO}" font-weight="bold" font-size="8.5" text-anchor="middle" fill="#14532D">HC-SR501 PIR</text>
  <!-- Green PCB + White Faceted Fresnel Dome -->
  <rect x="195" y="52" width="92" height="68" rx="5" fill="#15803D" stroke="#14532D" stroke-width="1.4"/>
  <circle cx="241" cy="82" r="25" fill="#F8FAFC" stroke="#CBD5E1" stroke-width="1.6"/>
  <circle cx="241" cy="82" r="16" fill="none" stroke="#E2E8F0" stroke-width="1.1"/>
  <circle cx="241" cy="82" r="7.5" fill="none" stroke="#CBD5E1" stroke-width="1.1"/>
  <text x="241" y="116" font-family="{FONT_SANS}" font-size="6.4" text-anchor="middle" fill="#ECFDF5">{esc(pir_dome)}</text>
  <!-- Two orange adjustment trimmers -->
  <circle cx="205" cy="110" r="4.5" fill="#F97316" stroke="#9A3412" stroke-width="0.9"/>
  <circle cx="277" cy="110" r="4.5" fill="#F97316" stroke="#9A3412" stroke-width="0.9"/>

  <!-- Safe 3.3V Pill placed ABOVE the pin legs so zero wires ever cross it! -->
  <rect x="182" y="124" width="118" height="15" rx="3.5" fill="#FEFCE8" stroke="#16A34A" stroke-width="0.9"/>
  <text x="241" y="134" font-family="{FONT_SANS}" font-weight="bold" font-size="6.7" text-anchor="middle" fill="#166534">{esc(pir_safe)}</text>

  <!-- 3 PIR Pins exiting cleanly at bottom of PIR card: VCC (213), OUT 3.3V (241), GND (269) -->
  <text x="213" y="149" font-family="{FONT_MONO}" font-weight="bold" font-size="6.9" text-anchor="middle" fill="#B91C1C">VCC</text>
  <text x="241" y="149" font-family="{FONT_MONO}" font-weight="bold" font-size="6.9" text-anchor="middle" fill="#15803D">OUT</text>
  <text x="269" y="149" font-family="{FONT_MONO}" font-weight="bold" font-size="6.9" text-anchor="middle" fill="#1D4ED8">GND</text>
  <line x1="213" y1="152" x2="213" y2="172" stroke="#64748B" stroke-width="2.6"/>
  <line x1="241" y1="152" x2="241" y2="172" stroke="#64748B" stroke-width="2.6"/>
  <line x1="269" y1="152" x2="269" y2="172" stroke="#64748B" stroke-width="2.6"/>

  <!-- Wires from Pi to PIR routed cleanly in y=176..188 channel -->
  <path d="M140 66 L165 66 L165 177 L213 177 L213 172" fill="none" stroke="#DC2626" stroke-width="2.2" stroke-linecap="round"/>
  <path d="M140 114 L159 114 L159 183 L241 183 L241 172" fill="none" stroke="#16A34A" stroke-width="2.3" stroke-linecap="round"/>
  <path d="M140 90 L153 90 L153 189 L269 189 L269 172" fill="none" stroke="#2563EB" stroke-width="2.2" stroke-linecap="round"/>

  <!-- Top-Right Panel: Breadboard Output Stage (x=326..488, y=32..162) -->
  <rect x="326" y="32" width="162" height="130" rx="7" fill="#FAF6EE" stroke="#B8A992" stroke-width="1.4"/>
  <text x="407" y="46" font-family="{FONT_SANS}" font-weight="bold" font-size="7.9" text-anchor="middle" fill="#9A3412">{esc(alarm_stage)}</text>
  <!-- Breadboard blue '-' GND rail inside output card at y=148 -->
  <line x1="340" y1="148" x2="472" y2="148" stroke="#2563EB" stroke-width="1.8"/>
  <text x="479" y="151" font-family="{FONT_MONO}" font-weight="bold" font-size="7.5" text-anchor="middle" fill="#2563EB">-</text>
  <path d="M269 189 L312 189 L312 148 L340 148" fill="none" stroke="#2563EB" stroke-width="2.2" stroke-linecap="round"/>

  <!-- Red LED + 220 Ohm on GPIO 27 (routed via left channel x=318 -> enters panel at y=60 BELOW title!) -->
  <path d="M140 138 L170 138 L170 194 L318 194 L318 60 L362 60 L362 66" fill="none" stroke="#E11D48" stroke-width="2.1" stroke-linecap="round"/>
  <rect x="356" y="66" width="12" height="24" rx="3" fill="#E7CFA2" stroke="#8C6B3C" stroke-width="1.0"/>
  <rect x="357" y="70" width="10" height="2.3" fill="#DC2626"/>
  <rect x="357" y="75" width="10" height="2.3" fill="#DC2626"/>
  <rect x="357" y="80" width="10" height="2.3" fill="#78350F"/>
  <text x="373" y="81" font-family="{FONT_MONO}" font-weight="bold" font-size="6.8" fill="#78350F">220 Ω</text>
  <line x1="362" y1="90" x2="362" y2="104" stroke="#64748B" stroke-width="2.1"/>
  <circle cx="362" cy="114" r="10.5" fill="#EF4444" stroke="#991B1B" stroke-width="1.4"/>
  <text x="362" y="117" font-family="{FONT_MONO}" font-weight="bold" font-size="6.6" text-anchor="middle" fill="#FFF">LED</text>
  <text x="348" y="104" font-family="{FONT_MONO}" font-weight="bold" font-size="7.5" fill="#DC2626">+</text>
  <text x="348" y="134" font-family="{FONT_MONO}" font-weight="bold" font-size="7.5" fill="#2563EB">-</text>
  <line x1="362" y1="125" x2="362" y2="148" stroke="#2563EB" stroke-width="2.1"/>
  <circle cx="362" cy="148" r="2.3" fill="#2563EB"/>

  <!-- Passive Piezo Buzzer on GPIO 18 (label inside housing so zero wires cross text!) -->
  <path d="M140 162 L147 162 L147 199 L322 199 L322 54 L436 54 L436 92" fill="none" stroke="#EA580C" stroke-width="2.1" stroke-linecap="round"/>
  <line x1="452" y1="118" x2="452" y2="148" stroke="#2563EB" stroke-width="2.1"/>
  <circle cx="452" cy="148" r="2.3" fill="#2563EB"/>
  <circle cx="444" cy="103" r="18.5" fill="#1E293B" stroke="#0F172A" stroke-width="1.5"/>
  <circle cx="444" cy="99" r="4.8" fill="#94A3B8"/>
  <text x="433" y="97" font-family="{FONT_MONO}" font-weight="bold" font-size="7.4" fill="#FDBA74">+</text>
  <text x="453" y="97" font-family="{FONT_MONO}" font-weight="bold" font-size="7.4" fill="#93C5FD">-</text>
  <text x="444" y="115" font-family="{FONT_MONO}" font-weight="bold" font-size="5.9" text-anchor="middle" fill="#F8FAFC">BUZZER</text>

  <!-- Separate Bottom-Right SD Log Card (x=326..488, y=170..198) — 100% free of wires! -->
  <rect x="326" y="170" width="162" height="28" rx="5" fill="#1E293B" stroke="#0F172A" stroke-width="1.2"/>
  <text x="407" y="187" font-family="{FONT_MONO}" font-weight="bold" font-size="7.2" text-anchor="middle" fill="#38BDF8">{esc(sd_label)}</text>

  <!-- Bottom State-Machine Banner -->
  <rect x="14" y="208" width="472" height="23" rx="5" fill="#EDE9FE" stroke="#7C3AED" stroke-width="1.2"/>
  <text x="250" y="222.5" font-family="{FONT_MONO}" font-weight="bold" font-size="7.1" text-anchor="middle" fill="#4C1D95">{esc(p9_note)}</text>
</svg>
"""
        save_svg(f"vec_proj9_room_alarm_{lang}.svg", svg12)

        # =====================================================================
        # 13. Project 10 Wiring: LM393 3.3V LDR Light Sensor (GPIO 22) + Smart LED (GPIO 17)
        # =====================================================================
        t13 = (
            "Project 10 Wiring: LM393 LDR Light Sensor (GPIO 22) & Smart LED (GPIO 17)"
            if en
            else "Conectare Proiectul 10: Senzor de Lumină LM393 (GPIO 22) și LED (GPIO 17)"
        )
        ldr_title = "LM393 LDR SENSOR" if en else "MODUL LDR LM393"
        trim_lbl = "Threshold" if en else "Prag"
        do_pill = "DO: 0 = Bright | 1 = Dark" if en else "DO: 0 = Lumină | 1 = Întuneric"
        lamp_title = "Breadboard Smart Lamp" if en else "Lampa pe Breadboard"
        mode_pill = "Mode 1: Lamp | Mode 2: Counter" if en else "Mod 1: Lampă | Mod 2: Contor"
        p10_note = (
            "LM393 Comparator converts smooth LDR light into crisp 3.3V digital 0/1 (tune threshold via blue screw!)"
            if en
            else "Comparatorul LM393 transformă lumina analogică în semnal digital 3,3V 0/1 (reglează pragul din șurub!)"
        )
        svg13 = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 500 242" width="500" height="242">
  <rect x="1" y="1" width="498" height="240" rx="7" fill="#FFFDF8" stroke="#D9A760" stroke-width="1.4"/>
  <text x="250" y="19" font-family="{FONT_SANS}" font-weight="bold" font-size="9.6" text-anchor="middle" fill="#231C18">{esc(t13)}</text>
  {pi_header_box(12, 34, [("Pin 1", "3.3V (VCC)", "#D97706"), ("Pin 9", "GND (0V)", "#2563EB"), ("Pin 15", "GPIO 22 DO", "#0284C7"), ("Pin 11", "GPIO 17 LED", "#16A34A")])}

  <!-- Center: LM393 3.3V LDR Light Sensor Module (x=172..312, y=32..172) -->
  <rect x="172" y="32" width="140" height="140" rx="7" fill="#EFF6FF" stroke="#1D4ED8" stroke-width="1.4"/>
  <text x="242" y="46" font-family="{FONT_MONO}" font-weight="bold" font-size="8.3" text-anchor="middle" fill="#1E3A8A">{esc(ldr_title)}</text>

  <!-- Blue PCB with LDR CdS cell, LM393 comparator IC & blue multi-turn potentiometer -->
  <rect x="192" y="52" width="100" height="68" rx="5" fill="#1E40AF" stroke="#172554" stroke-width="1.4"/>
  <!-- LDR Photoresistor capsule + light rays -->
  <line x1="210" y1="60" x2="220" y2="65" stroke="#F59E0B" stroke-width="1.5" stroke-linecap="round"/>
  <line x1="208" y1="68" x2="219" y2="69" stroke="#F59E0B" stroke-width="1.5" stroke-linecap="round"/>
  <line x1="211" y1="76" x2="221" y2="73" stroke="#F59E0B" stroke-width="1.5" stroke-linecap="round"/>
  <circle cx="236" cy="69" r="11" fill="#FDBA74" stroke="#C2410C" stroke-width="1.4"/>
  <path d="M230 65 L242 65 L230 69 L242 69 L230 73 L242 73" fill="none" stroke="#9A3412" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"/>
  <text x="268" y="72" font-family="{FONT_MONO}" font-weight="bold" font-size="6.8" text-anchor="middle" fill="#FEF08A">LDR</text>

  <!-- LM393 Comparator Chip (left) & Blue Potentiometer (right) -->
  <rect x="200" y="88" width="36" height="18" rx="2" fill="#0F172A" stroke="#475569" stroke-width="1.0"/>
  <text x="218" y="100" font-family="{FONT_MONO}" font-weight="bold" font-size="6.2" text-anchor="middle" fill="#F8FAFC">LM393</text>
  <rect x="252" y="84" width="28" height="24" rx="2.5" fill="#0284C7" stroke="#E0F2FE" stroke-width="1.0"/>
  <circle cx="266" cy="96" r="6.5" fill="#FDE68A" stroke="#92400E" stroke-width="1.0"/>
  <line x1="262" y1="96" x2="270" y2="96" stroke="#78350F" stroke-width="1.2"/>
  <line x1="266" y1="92" x2="266" y2="100" stroke="#78350F" stroke-width="1.2"/>
  <text x="266" y="116" font-family="{FONT_SANS}" font-size="5.9" text-anchor="middle" fill="#BAE6FD">{esc(trim_lbl)}</text>

  <!-- Digital Output polarity pill placed ABOVE pins so zero wires cross it -->
  <rect x="180" y="124" width="124" height="15" rx="3.5" fill="#FEFCE8" stroke="#0284C7" stroke-width="0.9"/>
  <text x="242" y="134" font-family="{FONT_MONO}" font-weight="bold" font-size="6.3" text-anchor="middle" fill="#0C4A6E">{esc(do_pill)}</text>

  <!-- 3 Module Pins: VCC (212), GND (242), DO (272) -->
  <text x="212" y="149" font-family="{FONT_MONO}" font-weight="bold" font-size="6.9" text-anchor="middle" fill="#B45309">VCC</text>
  <text x="242" y="149" font-family="{FONT_MONO}" font-weight="bold" font-size="6.9" text-anchor="middle" fill="#1D4ED8">GND</text>
  <text x="272" y="149" font-family="{FONT_MONO}" font-weight="bold" font-size="6.9" text-anchor="middle" fill="#0369A1">DO</text>
  <line x1="212" y1="152" x2="212" y2="172" stroke="#64748B" stroke-width="2.6"/>
  <line x1="242" y1="152" x2="242" y2="172" stroke="#64748B" stroke-width="2.6"/>
  <line x1="272" y1="152" x2="272" y2="172" stroke="#64748B" stroke-width="2.6"/>

  <!-- Wires from Pi to LM393 routed cleanly in y=177..191 channel -->
  <path d="M140 70 L164 70 L164 177 L212 177 L212 172" fill="none" stroke="#D97706" stroke-width="2.3" stroke-linecap="round"/>
  <path d="M140 94 L157 94 L157 184 L242 184 L242 172" fill="none" stroke="#2563EB" stroke-width="2.3" stroke-linecap="round"/>
  <path d="M140 118 L150 118 L150 191 L272 191 L272 172" fill="none" stroke="#0284C7" stroke-width="2.3" stroke-linecap="round"/>

  <!-- Right: Breadboard Smart Streetlight Stage (x=328..488, y=32..196) -->
  <rect x="328" y="32" width="160" height="164" rx="7" fill="#FAF6EE" stroke="#B8A992" stroke-width="1.4"/>
  <text x="408" y="47" font-family="{FONT_SANS}" font-weight="bold" font-size="8.0" text-anchor="middle" fill="#9A3412">{esc(lamp_title)}</text>

  <!-- GPIO 17 green wire routed cleanly into 220 Ohm resistor at y=68 -->
  <path d="M140 142 L144 142 L144 198 L320 198 L320 68 L358 68" fill="none" stroke="#16A34A" stroke-width="2.3" stroke-linecap="round"/>
  <line x1="358" y1="68" x2="430" y2="68" stroke="#64748B" stroke-width="2.3"/>
  <rect x="376" y="61" width="36" height="14" rx="4" fill="#E7CFA2" stroke="#8C6B3C" stroke-width="1.1"/>
  <rect x="383" y="62" width="3" height="12" fill="#DC2626"/>
  <rect x="390" y="62" width="3" height="12" fill="#DC2626"/>
  <rect x="397" y="62" width="3" height="12" fill="#78350F"/>
  <rect x="404" y="62" width="2.5" height="12" fill="#D4AF37"/>
  <text x="394" y="86" font-family="{FONT_MONO}" font-weight="bold" font-size="7.2" text-anchor="middle" fill="#78350F">220 Ω</text>

  <!-- Warm Streetlight LED + glow halo -> blue GND rail at y=158 -->
  <line x1="430" y1="68" x2="430" y2="100" stroke="#64748B" stroke-width="2.2"/>
  <circle cx="430" cy="115" r="18" fill="#FEF3C7" stroke="#FDE68A" stroke-width="1.0"/>
  <circle cx="430" cy="115" r="11.5" fill="#F59E0B" stroke="#B45309" stroke-width="1.5"/>
  <text x="430" y="118" font-family="{FONT_MONO}" font-weight="bold" font-size="6.8" text-anchor="middle" fill="#FFF">LED</text>
  <text x="410" y="102" font-family="{FONT_MONO}" font-weight="bold" font-size="8.0" fill="#DC2626">+</text>
  <text x="410" y="140" font-family="{FONT_MONO}" font-weight="bold" font-size="8.0" fill="#2563EB">-</text>
  <line x1="430" y1="127" x2="430" y2="158" stroke="#2563EB" stroke-width="2.2"/>
  <circle cx="430" cy="158" r="2.4" fill="#2563EB"/>

  <!-- Shared blue '-' GND rail at y=158 -->
  <line x1="344" y1="158" x2="470" y2="158" stroke="#2563EB" stroke-width="1.9"/>
  <text x="478" y="161" font-family="{FONT_MONO}" font-weight="bold" font-size="7.8" text-anchor="middle" fill="#2563EB">-</text>
  <path d="M242 184 L314 184 L314 158 L344 158" fill="none" stroke="#2563EB" stroke-width="2.2" stroke-linecap="round"/>

  <!-- Dual-mode badge at bottom of breadboard card (y=170..188, zero wire overlap!) -->
  <rect x="338" y="170" width="140" height="18" rx="4" fill="#ECFDF5" stroke="#059669" stroke-width="1.0"/>
  <text x="408" y="182" font-family="{FONT_MONO}" font-weight="bold" font-size="6.5" text-anchor="middle" fill="#065F46">{esc(mode_pill)}</text>

  <!-- Bottom concept banner -->
  <rect x="14" y="208" width="472" height="23" rx="5" fill="#FEF3C7" stroke="#D97706" stroke-width="1.2"/>
  <text x="250" y="222.5" font-family="{FONT_SANS}" font-weight="bold" font-size="7.3" text-anchor="middle" fill="#78350F">{esc(p10_note)}</text>
</svg>
"""
        save_svg(f"vec_proj10_smart_lamp_{lang}.svg", svg13)

        # =====================================================================
        # 14. Project 11 Wiring: 0.96" 128x64 I2C OLED (GPIO 2/3) + DHT11 (GPIO 4) + Button (GPIO 23)
        # =====================================================================
        t14 = (
            'Project 11 Wiring: 0.96" I2C OLED (GPIO 2/3), DHT11 (GPIO 4) & Button (GPIO 23)'
            if en
            else 'Conectare Proiectul 11: OLED I2C 0,96" (GPIO 2/3), DHT11 (GPIO 4) și Buton (GPIO 23)'
        )
        oled_sub = "Addr 0x3C (2-Wire I2C Bus)" if en else "Adresa 0x3C (Magistrală I2C)"
        oled_hdr = "MOCHI POCKET 1/2" if en else "MOCHI OLED  1/2"
        oled_hum = "Hum : 48%" if en else "Umid: 48%"
        sens_hdr = "Sensors & Page Button" if en else "Senzor Meteo și Buton"
        btn_page = "PAGE" if en else "PAGINĂ"
        p11_note = (
            "Standalone Pocket Console: Power Pi from a USB battery bank — OLED shows weather & Mochi with no HDMI!"
            if en
            else "Consolă Portabilă: Alimentat de la o baterie USB, ecranul OLED afișează vremea și pe Mochi fără HDMI!"
        )
        svg14 = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 500 248" width="500" height="248">
  <rect x="1" y="1" width="498" height="246" rx="7" fill="#FFFDF8" stroke="#D9A760" stroke-width="1.4"/>
  <text x="250" y="19" font-family="{FONT_SANS}" font-weight="bold" font-size="9.4" text-anchor="middle" fill="#231C18">{esc(t14)}</text>
  {pi_header_box(12, 28, [("Pin 1", "3.3V RAIL", "#D97706"), ("Pin 6", "GND (0V)", "#2563EB"), ("Pin 3", "GPIO 2 SDA", "#0D9488"), ("Pin 5", "GPIO 3 SCL", "#7C3AED"), ("Pin 7", "GPIO 4 DHT", "#0284C7"), ("Pin 16", "GPIO 23 BTN", "#E11D48")])}

  <!-- Center: 0.96" 128x64 SSD1306 I2C OLED Display Card (x=172..324, y=30..176) -->
  <rect x="172" y="30" width="152" height="146" rx="7" fill="#F0FDFA" stroke="#0F766E" stroke-width="1.4"/>
  <text x="248" y="43" font-family="{FONT_MONO}" font-weight="bold" font-size="8.1" text-anchor="middle" fill="#134E4A">SSD1306 128×64 OLED</text>
  <text x="248" y="53" font-family="{FONT_SANS}" font-size="6.6" text-anchor="middle" fill="#0F766E">{esc(oled_sub)}</text>

  <!-- Blue OLED Breakout PCB & Crisp 128x64 Glowing Screen Preview with Pixel-Art Mochi! -->
  <rect x="186" y="58" width="124" height="84" rx="5" fill="#1E3A8A" stroke="#172554" stroke-width="1.4"/>
  <rect x="193" y="64" width="110" height="72" rx="3" fill="#070B14" stroke="#38BDF8" stroke-width="1.2"/>
  <!-- Simulated 128x64 OLED UI: Top yellow/cyan header + Temp/Hum + Bar Gauge + Pixel Mochi -->
  <text x="198" y="74" font-family="{FONT_MONO}" font-weight="bold" font-size="6.4" fill="#FACC15">{esc(oled_hdr)}</text>
  <line x1="196" y1="78" x2="300" y2="78" stroke="#38BDF8" stroke-width="0.9"/>
  <text x="198" y="91" font-family="{FONT_MONO}" font-weight="bold" font-size="6.8" fill="#38BDF8">Temp: 23°C</text>
  <text x="198" y="103" font-family="{FONT_MONO}" font-weight="bold" font-size="6.8" fill="#38BDF8">{esc(oled_hum)}</text>
  <!-- Graphical bar gauge -->
  <rect x="198" y="114" width="64" height="9" fill="none" stroke="#38BDF8" stroke-width="1.0"/>
  <rect x="200" y="116" width="38" height="5" fill="#38BDF8"/>
  <!-- Cute Pixel-Art Mochi Mascot Icon on right of OLED screen (x=270..296, y=84..120) -->
  <polygon points="273,92 273,83 280,92" fill="#38BDF8"/>
  <polygon points="295,92 295,83 288,92" fill="#38BDF8"/>
  <rect x="272" y="92" width="24" height="19" rx="2" fill="#070B14" stroke="#38BDF8" stroke-width="1.2"/>
  <rect x="277" y="98" width="3" height="3" fill="#38BDF8"/>
  <rect x="288" y="98" width="3" height="3" fill="#38BDF8"/>
  <rect x="283" y="103" width="2" height="2" fill="#38BDF8"/>
  <line x1="279" y1="107" x2="289" y2="107" stroke="#38BDF8" stroke-width="1.2"/>
  <text x="284" y="124" font-family="{FONT_MONO}" font-weight="bold" font-size="5.8" text-anchor="middle" fill="#38BDF8">OK!</text>

  <!-- 4 I2C OLED Pins exiting at bottom: VCC (203), GND (233), SCL (263), SDA (293) -->
  <text x="203" y="153" font-family="{FONT_MONO}" font-weight="bold" font-size="6.6" text-anchor="middle" fill="#B45309">VCC</text>
  <text x="233" y="153" font-family="{FONT_MONO}" font-weight="bold" font-size="6.6" text-anchor="middle" fill="#1D4ED8">GND</text>
  <text x="263" y="153" font-family="{FONT_MONO}" font-weight="bold" font-size="6.6" text-anchor="middle" fill="#6D28D9">SCL</text>
  <text x="293" y="153" font-family="{FONT_MONO}" font-weight="bold" font-size="6.6" text-anchor="middle" fill="#0F766E">SDA</text>
  <line x1="203" y1="156" x2="203" y2="176" stroke="#64748B" stroke-width="2.5"/>
  <line x1="233" y1="156" x2="233" y2="176" stroke="#64748B" stroke-width="2.5"/>
  <line x1="263" y1="156" x2="263" y2="176" stroke="#64748B" stroke-width="2.5"/>
  <line x1="293" y1="156" x2="293" y2="176" stroke="#64748B" stroke-width="2.5"/>

  <!-- Right: Breadboard Sensors Stage — DHT11 (GPIO 4) + Page Button (GPIO 23) (x=338..488, y=30..176) -->
  <rect x="338" y="30" width="150" height="146" rx="7" fill="#FAF6EE" stroke="#B8A992" stroke-width="1.4"/>
  <text x="413" y="43" font-family="{FONT_SANS}" font-weight="bold" font-size="7.8" text-anchor="middle" fill="#9A3412">{esc(sens_hdr)}</text>

  <!-- Breadboard +3.3V top rail (y=52) & -GND bottom rail (y=164) -->
  <line x1="350" y1="52" x2="474" y2="52" stroke="#D97706" stroke-width="1.7"/>
  <text x="481" y="55" font-family="{FONT_MONO}" font-weight="bold" font-size="7.4" text-anchor="middle" fill="#D97706">+</text>
  <line x1="350" y1="164" x2="474" y2="164" stroke="#2563EB" stroke-width="1.7"/>
  <text x="481" y="167" font-family="{FONT_MONO}" font-weight="bold" font-size="7.4" text-anchor="middle" fill="#2563EB">-</text>

  <!-- Left of Breadboard Card: 3-Pin DHT11 Sensor (x=354..402) -->
  <rect x="354" y="68" width="48" height="48" rx="4" fill="#0EA5E9" stroke="#0369A1" stroke-width="1.4"/>
  <text x="378" y="90" font-family="{FONT_MONO}" font-weight="bold" font-size="7.2" text-anchor="middle" fill="#FFF">DHT11</text>
  <text x="378" y="101" font-family="{FONT_MONO}" font-size="5.8" text-anchor="middle" fill="#E0F2FE">GPIO 4</text>
  <!-- DHT11 VCC (364) -> +3.3V rail, DATA (378) -> tap (378, 132), GND (392) -> -GND rail -->
  <line x1="364" y1="52" x2="364" y2="68" stroke="#D97706" stroke-width="2.0"/>
  <circle cx="364" cy="52" r="2.2" fill="#D97706"/>
  <line x1="378" y1="116" x2="378" y2="132" stroke="#0284C7" stroke-width="2.2"/>
  <circle cx="378" cy="132" r="2.4" fill="#0284C7"/>
  <line x1="392" y1="116" x2="392" y2="164" stroke="#2563EB" stroke-width="2.0"/>
  <circle cx="392" cy="164" r="2.2" fill="#2563EB"/>

  <!-- Right of Breadboard Card: Page Switch Push-Button + 10k Pull-Down (x=428..472) -->
  <text x="464" y="65" font-family="{FONT_MONO}" font-weight="bold" font-size="6.3" text-anchor="middle" fill="#9F1239">{esc(btn_page)}</text>
  <rect x="433" y="72" width="30" height="28" rx="4" fill="#334155" stroke="#0F172A" stroke-width="1.3"/>
  <circle cx="448" cy="86" r="8" fill="#E11D48" stroke="#881337" stroke-width="1.0"/>
  <!-- Left leg (439) -> +3.3V rail (y=52), completely left of PAGE/PAGINA label! -->
  <line x1="439" y1="52" x2="439" y2="72" stroke="#D97706" stroke-width="2.0"/>
  <circle cx="439" cy="52" r="2.2" fill="#D97706"/>
  <!-- Right leg (458) -> tap (458, 112) -> 10k pull-down resistor -> -GND rail (y=164) -->
  <line x1="458" y1="100" x2="458" y2="164" stroke="#64748B" stroke-width="2.0"/>
  <circle cx="458" cy="112" r="2.4" fill="#E11D48"/>
  <rect x="453.5" y="124" width="9" height="22" rx="2.5" fill="#E7CFA2" stroke="#8C6B3C" stroke-width="0.9"/>
  <rect x="454.5" y="128" width="7" height="2" fill="#78350F"/>
  <rect x="454.5" y="133" width="7" height="2" fill="#111827"/>
  <rect x="454.5" y="138" width="7" height="2" fill="#EA580C"/>
  <text x="438" y="138" font-family="{FONT_MONO}" font-weight="bold" font-size="6.1" text-anchor="end" fill="#78350F">10k</text>

  <!-- Clean Horizontal Wire Bus Channel (y=181..206 — zero overlap with cards or labels!) -->
  <!-- 3.3V -->
  <path d="M140 64 L167 64 L167 181 L330 181 L330 52 L350 52" fill="none" stroke="#D97706" stroke-width="2.1" stroke-linecap="round"/>
  <line x1="203" y1="176" x2="203" y2="181" stroke="#D97706" stroke-width="2.1"/>
  <circle cx="203" cy="181" r="2.2" fill="#D97706"/>
  <!-- GND -->
  <path d="M140 88 L162 88 L162 186 L334 186 L334 164 L350 164" fill="none" stroke="#2563EB" stroke-width="2.1" stroke-linecap="round"/>
  <line x1="233" y1="176" x2="233" y2="186" stroke="#2563EB" stroke-width="2.1"/>
  <circle cx="233" cy="186" r="2.2" fill="#2563EB"/>
  <!-- GPIO 2 SDA -->
  <path d="M140 112 L157 112 L157 191 L293 191 L293 176" fill="none" stroke="#0D9488" stroke-width="2.1" stroke-linecap="round"/>
  <!-- GPIO 3 SCL -->
  <path d="M140 136 L153 136 L153 196 L263 196 L263 176" fill="none" stroke="#7C3AED" stroke-width="2.1" stroke-linecap="round"/>
  <!-- GPIO 4 DHT DATA (rises cleanly along x=378 without crossing any rail or label) -->
  <path d="M140 160 L149 160 L149 201 L378 201 L378 132" fill="none" stroke="#0284C7" stroke-width="2.1" stroke-linecap="round"/>
  <!-- GPIO 23 Button (rises up empty channel x=414 between DHT11 and Button!) -->
  <path d="M140 184 L145 184 L145 206 L414 206 L414 112 L458 112" fill="none" stroke="#E11D48" stroke-width="2.1" stroke-linecap="round"/>

  <!-- Bottom Standalone Gadget Banner -->
  <rect x="14" y="214" width="472" height="23" rx="5" fill="#F0FDFA" stroke="#0D9488" stroke-width="1.2"/>
  <text x="250" y="228.5" font-family="{FONT_SANS}" font-weight="bold" font-size="7.2" text-anchor="middle" fill="#134E4A">{esc(p11_note)}</text>
</svg>
"""
        save_svg(f"vec_proj11_pocket_oled_{lang}.svg", svg14)


if __name__ == "__main__":
    generate_electronics_svgs()
    print("[electronics-svgs] Generated 30 validated bilingual vector SVG diagrams (EN & RO).")
