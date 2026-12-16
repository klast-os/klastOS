#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 KlastOS Contributors
"""
Generates 7 bilingual (14 total: EN & RO) pure-vector 300+ DPI SVG diagrams for Part I
(Chapters 1-6) of Volume III ("AI Demystified: Building a Nano-Transformer from Scratch
on klastOS & Orange Pi RV2"), writing them to both:
  - `dist/print/assets/`       (for infinite-DPI Blurb 6x9 Typst PDF embedding)
  - `docs/assets/ai-manual/`   (for Markdown readers & GitHub Pages)
"""

from __future__ import annotations

import xml.etree.ElementTree as ET
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
PRINT_ASSETS = REPO_ROOT / "dist" / "print" / "assets"
DOC_AI_ASSETS = REPO_ROOT / "docs" / "assets" / "ai-manual"

FONT_SANS = "Helvetica Neue, Inter, Liberation Sans, DejaVu Sans, Arial, sans-serif"
FONT_MONO = "DejaVu Sans Mono, Menlo, Liberation Mono, monospace"


def esc(text: str) -> str:
    return (
        text.replace("&", "&amp;")
        .replace("<", "&lt;")
        .replace(">", "&gt;")
        .replace('"', "&quot;")
    )


def save_ai_svg(name: str, content: str) -> None:
    # Strict XML parse check so Typst never encounters malformed SVG markup
    ET.fromstring(content.encode("utf-8"))
    for folder in (PRINT_ASSETS, DOC_AI_ASSETS):
        folder.mkdir(parents=True, exist_ok=True)
        (folder / name).write_text(content, encoding="utf-8")


def generate_ai_svgs() -> None:
    for lang in ("en", "ro"):
        en = lang == "en"

        # =====================================================================
        # 1. Chapter 1: Autoregressive Next-Token Loop + Training vs. Inference
        # =====================================================================
        c1_title = (
            "The Autoregressive Next-Token Loop — One Token Predicted per Step"
            if en
            else "Bucla Autoregresivă — Câte un Singur Token Prezis la Fiecare Pas"
        )
        c1_ctx_hdr = "1. Context Window (Input Tokens)" if en else "1. Fereastra de Context (Intrare)"
        c1_toks = [("Mochi", "#14"), ("blinked", "#89"), ("the", "#05")] if en else [("Mochi", "#14"), ("a", "#21"), ("aprins", "#89")]
        c1_new_tok = ("LED", "#61")
        c1_net_hdr = "2. Nano-Transformer"
        c1_net_sub1 = "300 KB Frozen Weights" if en else "300 KB Ponderi Înghețate"
        c1_net_sub2 = "Embed -> Attention -> FFN" if en else "Embed -> Atenție -> FFN"
        c1_net_lock = "Read-Only Math (No Learning)" if en else "Doar Calcule (Fără Învățare)"
        c1_prob_hdr = "3. Next-Token Probabilities" if en else "3. Probabilități Token Următor"
        c1_cands = (
            [("LED", 74, True), ("green", 15, False), ("screen", 8, False), ("...", 3, False)]
            if en
            else [("LED", 74, True), ("verde", 15, False), ("ecran", 8, False), ("...", 3, False)]
        )
        c1_pick = "Picked" if en else "Ales"
        c1_loop_lbl = (
            "4. Append chosen token 'LED' to context &amp; repeat forward pass for the next token!"
            if en
            else "4. Adaugă tokenul ales „LED” la finalul contextului și repetă bucla pentru următorul token!"
        )
        c1_tr_hdr = "TRAINING (Offline Pattern Compression — Once)" if en else "ANTRENARE (Comprimarea Tiparelor — O Singură Dată)"
        c1_tr_l1 = (
            "Reads millions of phrases &amp; nudges weights to cut error"
            if en
            else "Citește milioane de fraze și ajustează ponderile treptat"
        )
        c1_tr_l2 = (
            "Exports static 300 KB model.bin (patterns distilled into numbers)"
            if en
            else "Exportă fișierul static 300 KB model.bin (tipare comprimate)"
        )
        c1_in_hdr = "INFERENCE (Live Execution on klastOS — Every Prompt)" if en else "INFERENȚĂ (Rulare Live pe klastOS — La Fiecare Prompt)"
        c1_in_l1 = (
            "Loads frozen 300 KB model.bin into embedded RAM"
            if en
            else "Încarcă model.bin (300 KB înghețat) în memoria RAM"
        )
        c1_in_l2 = (
            "Runs fast INT8 multiply-adds forward -> 1 token per loop"
            if en
            else "Execută înmulțiri și adunări INT8 înainte -> 1 token pe pas"
        )

        tok_boxes_c1 = []
        for idx, (tw, tid) in enumerate(c1_toks):
            bx = 22 + idx * 48
            tok_boxes_c1.append(
                f'<rect x="{bx}" y="66" width="44" height="38" rx="4" fill="#EEF4FB" stroke="#1B4D7E" stroke-width="1.3"/>'
                f'<text x="{bx+22}" y="83" font-family="{FONT_MONO}" font-weight="bold" font-size="8.0" text-anchor="middle" fill="#0F223D">{esc(tw)}</text>'
                f'<text x="{bx+22}" y="97" font-family="{FONT_MONO}" font-size="7.1" text-anchor="middle" fill="#4A6482">{esc(tid)}</text>'
            )
        gx = 22 + 3 * 48
        tok_boxes_c1.append(
            f'<rect x="{gx}" y="66" width="42" height="38" rx="4" fill="#FFF7E6" stroke="#D97724" stroke-width="1.4" stroke-dasharray="3,2"/>'
            f'<text x="{gx+21}" y="83" font-family="{FONT_MONO}" font-weight="bold" font-size="8.0" text-anchor="middle" fill="#9A4809">+{c1_new_tok[0]}</text>'
            f'<text x="{gx+21}" y="97" font-family="{FONT_MONO}" font-size="7.0" text-anchor="middle" fill="#B45B12">{c1_new_tok[1]}</text>'
        )

        prob_bars_c1 = []
        for idx, (cw, cpct, picked) in enumerate(c1_cands):
            ry = 63 + idx * 19
            bw = max(5, int(cpct * 0.62))
            bfill = "#D97724" if picked else "#88A8C7"
            tcol = "#7C3205" if picked else "#2D4258"
            fw = "bold" if picked else "normal"
            badge = (
                f'<text x="{424 + bw + 24}" y="{ry+10}" font-family="{FONT_SANS}" font-weight="bold" font-size="7.1" fill="#B45309">✓ {c1_pick}</text>'
                if picked
                else ""
            )
            prob_bars_c1.append(
                f'<text x="417" y="{ry+10}" font-family="{FONT_MONO}" font-weight="{fw}" font-size="7.5" text-anchor="end" fill="{tcol}">{esc(cw)}</text>'
                f'<rect x="421" y="{ry+1}" width="{bw}" height="12" rx="2" fill="{bfill}"/>'
                f'<text x="{424 + bw}" y="{ry+10}" font-family="{FONT_MONO}" font-weight="{fw}" font-size="7.3" fill="{tcol}">{cpct}%</text>'
                f"{badge}"
            )

        svg_ch1 = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 282" width="540" height="282">
  <rect x="1" y="1" width="538" height="280" rx="7" fill="#FFFFFF" stroke="#132B4C" stroke-width="1.4"/>
  <text x="270" y="21" font-family="{FONT_SANS}" font-weight="bold" font-size="10.8" text-anchor="middle" fill="#0F223D">{c1_title}</text>

  <!-- Step 1: Context Window -->
  <rect x="14" y="36" width="202" height="82" rx="5" fill="#F8FAFD" stroke="#94AEC9" stroke-width="1.1"/>
  <text x="115" y="52" font-family="{FONT_SANS}" font-weight="bold" font-size="8.3" text-anchor="middle" fill="#132B4C">{c1_ctx_hdr}</text>
  {"".join(tok_boxes_c1)}

  <!-- Arrow 1 -> 2 -->
  <line x1="216" y1="84" x2="233" y2="84" stroke="#132B4C" stroke-width="1.8"/>
  <polygon points="237,84 230,80 230,88" fill="#132B4C"/>

  <!-- Step 2: Frozen Nano-Transformer -->
  <rect x="239" y="36" width="118" height="88" rx="6" fill="#0F223D" stroke="#0B192C" stroke-width="1.4"/>
  <text x="298" y="54" font-family="{FONT_SANS}" font-weight="bold" font-size="8.7" text-anchor="middle" fill="#FDE68A">{c1_net_hdr}</text>
  <text x="298" y="68" font-family="{FONT_MONO}" font-weight="bold" font-size="7.2" text-anchor="middle" fill="#F4F7FB">{c1_net_sub1}</text>
  <rect x="244" y="76" width="108" height="19" rx="3" fill="#1B3A63" stroke="#38BDF8" stroke-width="0.8"/>
  <text x="298" y="88.5" font-family="{FONT_MONO}" font-size="6.3" text-anchor="middle" fill="#BAE6FD">{c1_net_sub2}</text>
  <text x="298" y="112" font-family="{FONT_SANS}" font-style="italic" font-size="6.9" text-anchor="middle" fill="#CBD5E1">{c1_net_lock}</text>

  <!-- Arrow 2 -> 3 -->
  <line x1="357" y1="84" x2="371" y2="84" stroke="#132B4C" stroke-width="1.8"/>
  <polygon points="375,84 368,80 368,88" fill="#132B4C"/>

  <!-- Step 3: Next-Token Probabilities -->
  <rect x="377" y="36" width="150" height="106" rx="5" fill="#FDF9F1" stroke="#D9A760" stroke-width="1.2"/>
  <text x="452" y="51" font-family="{FONT_SANS}" font-weight="bold" font-size="8.2" text-anchor="middle" fill="#783607">{c1_prob_hdr}</text>
  {"".join(prob_bars_c1)}

  <!-- Step 4: Autoregressive Feedback Loop -->
  <path d="M 452 142 L 452 162 L 187 162 L 187 110" fill="none" stroke="#D97724" stroke-width="2.0" stroke-dasharray="5,3"/>
  <polygon points="187,106 182.5,114 191.5,114" fill="#D97724"/>
  <rect x="112" y="151" width="336" height="20" rx="10" fill="#FFF4E0" stroke="#D97724" stroke-width="1.1"/>
  <text x="280" y="164" font-family="{FONT_SANS}" font-weight="bold" font-size="7.5" text-anchor="middle" fill="#7C3205">{c1_loop_lbl}</text>

  <!-- Divider -->
  <line x1="16" y1="184" x2="524" y2="184" stroke="#CBD5E1" stroke-width="1.0"/>

  <!-- Bottom Comparison Cards: Training vs Inference -->
  <rect x="14" y="194" width="250" height="74" rx="5" fill="#F4F6F9" stroke="#64748B" stroke-width="1.1"/>
  <rect x="20" y="201" width="238" height="18" rx="3" fill="#334155"/>
  <text x="139" y="213" font-family="{FONT_SANS}" font-weight="bold" font-size="7.1" text-anchor="middle" fill="#F8FAFC">{c1_tr_hdr}</text>
  <text x="139" y="236" font-family="{FONT_SANS}" font-size="7.4" text-anchor="middle" fill="#1E293B">{c1_tr_l1}</text>
  <text x="139" y="252" font-family="{FONT_SANS}" font-weight="bold" font-size="7.3" text-anchor="middle" fill="#0F223D">{c1_tr_l2}</text>

  <rect x="276" y="194" width="250" height="74" rx="5" fill="#ECF6F8" stroke="#1B6B7A" stroke-width="1.2"/>
  <rect x="282" y="201" width="238" height="18" rx="3" fill="#1B6B7A"/>
  <text x="401" y="213" font-family="{FONT_SANS}" font-weight="bold" font-size="7.1" text-anchor="middle" fill="#F4F7FB">{c1_in_hdr}</text>
  <text x="401" y="236" font-family="{FONT_SANS}" font-size="7.4" text-anchor="middle" fill="#133B44">{c1_in_l1}</text>
  <text x="401" y="252" font-family="{FONT_SANS}" font-weight="bold" font-size="7.3" text-anchor="middle" fill="#0D313A">{c1_in_l2}</text>
</svg>
"""
        save_ai_svg(f"vec_ai_ch1_token_loop_{lang}.svg", svg_ch1)

        # =====================================================================
        # 2A. Chapter 2 (NEW): Single Artificial Neuron (Inputs, Weights, Bias, Sum, Activation)
        # =====================================================================
        n_title = (
            "Anatomy of an Artificial Neuron — Weighted Sum, Bias Threshold &amp; Activation"
            if en
            else "Anatomia unui Neuron Artificial — Sumă Ponderată, Prag (Bias) și Activare"
        )
        n_in_hdr = "1. Inputs (x)" if en else "1. Intrări (x)"
        n_w_hdr = "2. Weights (w = Importance)" if en else "2. Ponderi (w = Importanță)"
        n_sum_hdr = "3. Weighted Sum" if en else "3. Sumă Ponderată"
        n_act_hdr = "4. Activation" if en else "4. Activare"
        n_out_hdr = "5. Output (y)" if en else "5. Ieșire (y)"

        n_inputs = (
            [
                ("x1 = 1.0", "dark_clouds", "w1 = +2.0", "+2.0", "#1B4D7E"),
                ("x2 = 1.0", "rain_forecast", "w2 = +3.0", "+3.0", "#1B6B7A"),
                ("x3 = 1.0", "strong_wind", "w3 = -1.0", "-1.0", "#B45309"),
            ]
            if en
            else [
                ("x1 = 1.0", "nori_negri", "w1 = +2.0", "+2.0", "#1B4D7E"),
                ("x2 = 1.0", "prognoza_ploaie", "w2 = +3.0", "+3.0", "#1B6B7A"),
                ("x3 = 1.0", "vant_puternic", "w3 = -1.0", "-1.0", "#B45309"),
            ]
        )
        n_bias_lbl = "Bias b = -2.5 (Threshold)" if en else "Prag (Bias) b = -2.5"
        n_out_yes = "Take Umbrella!" if en else "Ia umbrela!"
        n_foot = (
            "z = (2.0×1.0) + (3.0×1.0) + (-1.0×1.0) + (-2.5) = +1.5   --->   z > 0  =>  Output Active (y = 1)!"
            if en
            else "z = (2.0×1.0) + (3.0×1.0) + (-1.0×1.0) + (-2.5) = +1.5   --->   z > 0  =>  Neuron Activat (y = 1)!"
        )

        in_rows_svg = []
        for idx, (xlbl, xsub, wlbl, prod, col) in enumerate(n_inputs):
            ry = 62 + idx * 56
            cy = ry + 19
            in_rows_svg.append(
                # Input card
                f'<rect x="16" y="{ry}" width="98" height="38" rx="5" fill="#F4F8FC" stroke="{col}" stroke-width="1.3"/>'
                f'<text x="65" y="{ry+15}" font-family="{FONT_MONO}" font-weight="bold" font-size="8.2" text-anchor="middle" fill="#0F223D">{esc(xlbl)}</text>'
                f'<text x="65" y="{ry+29}" font-family="{FONT_MONO}" font-size="7.0" text-anchor="middle" fill="#475569">{esc(xsub)}</text>'
                # Connector to weight slider
                f'<line x1="114" y1="{cy}" x2="136" y2="{cy}" stroke="{col}" stroke-width="1.6"/>'
                # Weight slider pill
                f'<rect x="136" y="{ry+5}" width="84" height="28" rx="14" fill="#FFF6E5" stroke="#D97724" stroke-width="1.3"/>'
                f'<text x="178" y="{ry+18}" font-family="{FONT_MONO}" font-weight="bold" font-size="7.8" text-anchor="middle" fill="#7C2D12">{esc(wlbl)}</text>'
                f'<text x="178" y="{ry+28}" font-family="{FONT_MONO}" font-size="6.8" text-anchor="middle" fill="#9A3412">(w·x = {prod})</text>'
                # Line from weight slider into summation circle (cx=288, cy=137)
                f'<line x1="220" y1="{cy}" x2="256" y2="137" stroke="{col}" stroke-width="1.7"/>'
            )

        svg_ch2_neuron = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 278" width="540" height="278">
  <rect x="1" y="1" width="538" height="276" rx="7" fill="#FFFFFF" stroke="#132B4C" stroke-width="1.4"/>
  <text x="270" y="21" font-family="{FONT_SANS}" font-weight="bold" font-size="10.6" text-anchor="middle" fill="#0F223D">{n_title}</text>

  <!-- Column Headers -->
  <text x="65" y="44" font-family="{FONT_SANS}" font-weight="bold" font-size="8.0" text-anchor="middle" fill="#132B4C">{n_in_hdr}</text>
  <text x="178" y="44" font-family="{FONT_SANS}" font-weight="bold" font-size="8.0" text-anchor="middle" fill="#7C2D12">{n_w_hdr}</text>
  <text x="288" y="44" font-family="{FONT_SANS}" font-weight="bold" font-size="8.0" text-anchor="middle" fill="#0F223D">{n_sum_hdr}</text>
  <text x="392" y="44" font-family="{FONT_SANS}" font-weight="bold" font-size="8.0" text-anchor="middle" fill="#0D434F">{n_act_hdr}</text>
  <text x="488" y="44" font-family="{FONT_SANS}" font-weight="bold" font-size="8.0" text-anchor="middle" fill="#7C2D12">{n_out_hdr}</text>

  {"".join(in_rows_svg)}

  <!-- Summation Circle -->
  <circle cx="288" cy="137" r="33" fill="#0F223D" stroke="#D97724" stroke-width="2.0"/>
  <text x="288" y="130" font-family="{FONT_SANS}" font-weight="bold" font-size="15" text-anchor="middle" fill="#FDE68A">Σ</text>
  <text x="288" y="144" font-family="{FONT_MONO}" font-size="6.9" text-anchor="middle" fill="#BAE6FD">Σ(w·x) + b</text>
  <text x="288" y="156" font-family="{FONT_MONO}" font-weight="bold" font-size="7.6" text-anchor="middle" fill="#FFFFFF">z = +1.5</text>

  <!-- Bias Node feeding from bottom into Summation Circle -->
  <rect x="224" y="198" width="128" height="26" rx="5" fill="#F1F5F9" stroke="#475569" stroke-width="1.2"/>
  <text x="288" y="214" font-family="{FONT_MONO}" font-weight="bold" font-size="7.2" text-anchor="middle" fill="#1E293B">{esc(n_bias_lbl)}</text>
  <line x1="288" y1="198" x2="288" y2="174" stroke="#475569" stroke-width="1.6" stroke-dasharray="3,2"/>
  <polygon points="288,170 284,177 292,177" fill="#475569"/>

  <!-- Arrow Sum -> Activation -->
  <line x1="321" y1="137" x2="345" y2="137" stroke="#0F223D" stroke-width="1.9"/>
  <polygon points="349,137 342,133 342,141" fill="#0F223D"/>

  <!-- Activation Function Box (showing non-linear ReLU / Step curve) -->
  <rect x="351" y="96" width="82" height="82" rx="6" fill="#ECF6F8" stroke="#1B6B7A" stroke-width="1.5"/>
  <line x1="363" y1="146" x2="421" y2="146" stroke="#94A3B8" stroke-width="0.9"/>
  <line x1="392" y1="108" x2="392" y2="160" stroke="#94A3B8" stroke-width="0.9"/>
  <!-- ReLU / Non-linear bent curve -->
  <polyline points="365,146 392,146 418,112" fill="none" stroke="#1B6B7A" stroke-width="2.4"/>
  <circle cx="406" cy="128" r="3.5" fill="#D97724"/>
  <text x="392" y="171" font-family="{FONT_MONO}" font-weight="bold" font-size="7.1" text-anchor="middle" fill="#0D434F">f(z): Step/ReLU</text>

  <!-- Arrow Activation -> Output -->
  <line x1="433" y1="137" x2="447" y2="137" stroke="#D97724" stroke-width="1.9"/>
  <polygon points="451,137 444,133 444,141" fill="#D97724"/>

  <!-- Final Output Card -->
  <rect x="453" y="106" width="73" height="62" rx="6" fill="#FFF3DC" stroke="#D97724" stroke-width="1.7"/>
  <text x="489.5" y="128" font-family="{FONT_MONO}" font-weight="bold" font-size="9.5" text-anchor="middle" fill="#7C2D12">y = 1</text>
  <text x="489.5" y="143" font-family="{FONT_MONO}" font-size="6.9" text-anchor="middle" fill="#9A3412">(σ = 0.82)</text>
  <text x="489.5" y="157" font-family="{FONT_SANS}" font-weight="bold" font-size="7.2" text-anchor="middle" fill="#7C2D12">{esc(n_out_yes)}</text>

  <!-- Bottom Worked Formula Banner -->
  <rect x="14" y="242" width="512" height="22" rx="4" fill="#0F223D"/>
  <text x="270" y="256" font-family="{FONT_MONO}" font-weight="bold" font-size="7.4" text-anchor="middle" fill="#FDE68A">{esc(n_foot)}</text>
</svg>
"""
        save_ai_svg(f"vec_ai_ch2_neuron_model_{lang}.svg", svg_ch2_neuron)

        # =====================================================================
        # 2B. Chapter 2 (NEW): Single Neuron Straight Line vs. 2-Layer XOR Network
        # =====================================================================
        x_title = (
            "Why Hidden Layers &amp; Activation Functions Matter — Solving the XOR Puzzle"
            if en
            else "De ce Contează Straturile Ascunse și Funcțiile de Activare — Enigma XOR"
        )
        x_left_hdr = "1 Neuron = 1 Straight Line (XOR Fails!)" if en else "1 Neuron = 1 Linie Dreaptă (XOR Eșuează!)"
        x_left_sub = (
            "No straight cut separates (0,1) &amp; (1,0) from (0,0) &amp; (1,1)"
            if en
            else "Nicio dreaptă nu separă (0,1) și (1,0) de (0,0) și (1,1)"
        )
        x_right_hdr = "2-Layer Network (Hidden Layer + Non-Linear Bend)" if en else "Rețea pe 2 Straturi (Strat Ascuns + Activare Neliniară)"
        x_right_sub = (
            "Two hidden neurons carve a bent band isolating XOR = 1!"
            if en
            else "Doi neuroni ascunși decupează o bandă ce izolează XOR = 1!"
        )
        x_hid_lbl = "Hidden Layer (h1, h2)" if en else "Strat Ascuns (h1, h2)"
        x_fail_tag = "Collision! (1,1) is on the wrong side" if en else "Coliziune! (1,1) rămâne pe partea greșită"
        x_win_tag = "XOR = 1 Band (y ≈ 0.99)" if en else "Zona XOR = 1 (y ≈ 0.99)"

        svg_ch2_xor = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 288" width="540" height="288">
  <rect x="1" y="1" width="538" height="286" rx="7" fill="#FFFFFF" stroke="#132B4C" stroke-width="1.4"/>
  <text x="270" y="21" font-family="{FONT_SANS}" font-weight="bold" font-size="10.5" text-anchor="middle" fill="#0F223D">{x_title}</text>

  <!-- LEFT PANEL: Single Neuron Straight Line Fails -->
  <rect x="12" y="34" width="248" height="240" rx="5" fill="#FAFBFD" stroke="#94A3B8" stroke-width="1.2"/>
  <text x="136" y="50" font-family="{FONT_SANS}" font-weight="bold" font-size="8.3" text-anchor="middle" fill="#991B1B">{x_left_hdr}</text>
  <text x="136" y="62" font-family="{FONT_SANS}" font-size="6.9" text-anchor="middle" fill="#475569">{x_left_sub}</text>

  <!-- Left 2D Plot Box: origin (0,0) at (64, 224), (1,1) at (194, 94) -->
  <rect x="44" y="74" width="184" height="170" rx="4" fill="#FFFFFF" stroke="#CBD5E1" stroke-width="1.0"/>
  <line x1="64" y1="224" x2="212" y2="224" stroke="#334155" stroke-width="1.4"/>
  <line x1="64" y1="224" x2="64" y2="82" stroke="#334155" stroke-width="1.4"/>
  <text x="214" y="236" font-family="{FONT_MONO}" font-weight="bold" font-size="7.5" text-anchor="end" fill="#334155">x1</text>
  <text x="54" y="88" font-family="{FONT_MONO}" font-weight="bold" font-size="7.5" text-anchor="end" fill="#334155">x2</text>

  <!-- Failed straight separating line -->
  <line x1="48" y1="142" x2="178" y2="240" stroke="#DC2626" stroke-width="2.0" stroke-dasharray="5,3"/>

  <!-- 4 XOR corners on Left Plot -->
  <!-- (0,0) -> 0 -->
  <circle cx="64" cy="224" r="7.5" fill="#FFFFFF" stroke="#1E293B" stroke-width="2.0"/>
  <text x="64" y="226.8" font-family="{FONT_MONO}" font-weight="bold" font-size="7.8" text-anchor="middle" fill="#1E293B">0</text>
  <text x="64" y="240" font-family="{FONT_MONO}" font-size="6.9" text-anchor="middle" fill="#475569">(0,0)</text>

  <!-- (0,1) -> 1 -->
  <circle cx="64" cy="98" r="7.5" fill="#D97724" stroke="#7C2D12" stroke-width="1.6"/>
  <text x="64" y="100.8" font-family="{FONT_MONO}" font-weight="bold" font-size="7.8" text-anchor="middle" fill="#FFFFFF">1</text>
  <text x="86" y="101" font-family="{FONT_MONO}" font-size="6.9" fill="#7C2D12">(0,1)</text>

  <!-- (1,0) -> 1 -->
  <circle cx="190" cy="224" r="7.5" fill="#D97724" stroke="#7C2D12" stroke-width="1.6"/>
  <text x="190" y="226.8" font-family="{FONT_MONO}" font-weight="bold" font-size="7.8" text-anchor="middle" fill="#FFFFFF">1</text>
  <text x="190" y="240" font-family="{FONT_MONO}" font-size="6.9" text-anchor="middle" fill="#7C2D12">(1,0)</text>

  <!-- (1,1) -> 0 (trapped on the 1 side!) -->
  <circle cx="190" cy="98" r="9.5" fill="none" stroke="#DC2626" stroke-width="1.4" stroke-dasharray="2,2"/>
  <circle cx="190" cy="98" r="7.2" fill="#FFFFFF" stroke="#DC2626" stroke-width="2.0"/>
  <text x="190" y="100.8" font-family="{FONT_MONO}" font-weight="bold" font-size="7.8" text-anchor="middle" fill="#DC2626">0?</text>
  <text x="190" y="84" font-family="{FONT_MONO}" font-weight="bold" font-size="6.9" text-anchor="middle" fill="#DC2626">(1,1)</text>

  <text x="136" y="262" font-family="{FONT_SANS}" font-weight="bold" font-size="7.2" text-anchor="middle" fill="#B91C1C">{esc(x_fail_tag)}</text>

  <!-- RIGHT PANEL: 2-Layer Network Solves XOR -->
  <rect x="272" y="34" width="256" height="240" rx="5" fill="#F4F9FB" stroke="#1B6B7A" stroke-width="1.3"/>
  <text x="400" y="50" font-family="{FONT_SANS}" font-weight="bold" font-size="8.1" text-anchor="middle" fill="#0F223D">{x_right_hdr}</text>
  <text x="400" y="62" font-family="{FONT_SANS}" font-size="6.9" text-anchor="middle" fill="#0D434F">{x_right_sub}</text>

  <!-- Mini 2-2-1 Network Diagram at Top of Right Panel -->
  <rect x="284" y="69" width="232" height="54" rx="4" fill="#FFFFFF" stroke="#94AEC9" stroke-width="0.9"/>
  <!-- Edges x -> h and h -> y -->
  <line x1="316" y1="84" x2="386" y2="83" stroke="#64748B" stroke-width="1.1"/>
  <line x1="316" y1="84" x2="386" y2="109" stroke="#64748B" stroke-width="1.1"/>
  <line x1="316" y1="108" x2="386" y2="83" stroke="#64748B" stroke-width="1.1"/>
  <line x1="316" y1="108" x2="386" y2="109" stroke="#64748B" stroke-width="1.1"/>
  <line x1="406" y1="83" x2="474" y2="96" stroke="#1B6B7A" stroke-width="1.5"/>
  <line x1="406" y1="109" x2="474" y2="96" stroke="#1B6B7A" stroke-width="1.5"/>

  <circle cx="308" cy="84" r="8" fill="#EEF4FB" stroke="#1B4D7E" stroke-width="1.2"/>
  <text x="308" y="86.8" font-family="{FONT_MONO}" font-weight="bold" font-size="7.0" text-anchor="middle" fill="#0F223D">x1</text>
  <circle cx="308" cy="108" r="8" fill="#EEF4FB" stroke="#1B4D7E" stroke-width="1.2"/>
  <text x="308" y="110.8" font-family="{FONT_MONO}" font-weight="bold" font-size="7.0" text-anchor="middle" fill="#0F223D">x2</text>

  <rect x="382" y="74" width="28" height="17" rx="4" fill="#ECF6F8" stroke="#1B6B7A" stroke-width="1.3"/>
  <text x="396" y="85.2" font-family="{FONT_MONO}" font-weight="bold" font-size="7.0" text-anchor="middle" fill="#0D434F">h1</text>
  <rect x="382" y="100" width="28" height="17" rx="4" fill="#ECF6F8" stroke="#1B6B7A" stroke-width="1.3"/>
  <text x="396" y="111.2" font-family="{FONT_MONO}" font-weight="bold" font-size="7.0" text-anchor="middle" fill="#0D434F">h2</text>
  <text x="441" y="79" font-family="{FONT_SANS}" font-style="italic" font-size="6.4" text-anchor="middle" fill="#475569">{esc(x_hid_lbl)}</text>

  <circle cx="484" cy="96" r="10" fill="#FFF3DC" stroke="#D97724" stroke-width="1.5"/>
  <text x="484" y="99" font-family="{FONT_MONO}" font-weight="bold" font-size="7.8" text-anchor="middle" fill="#7C2D12">y</text>

  <!-- Right 2D Bent-Space Plot: origin (318, 240), (1,1) at (474, 144) -->
  <rect x="294" y="130" width="212" height="134" rx="4" fill="#FFFFFF" stroke="#94AEC9" stroke-width="1.0"/>
  <!-- Shaded diagonal XOR=1 corridor carved between h1 and h2 -->
  <polygon points="304,178 370,136 496,204 430,256" fill="#FFF3DC" fill-opacity="0.85"/>
  <line x1="304" y1="178" x2="430" y2="256" stroke="#1B6B7A" stroke-width="1.7" stroke-dasharray="4,2"/>
  <line x1="370" y1="136" x2="496" y2="204" stroke="#1B6B7A" stroke-width="1.7" stroke-dasharray="4,2"/>
  <text x="400" y="198" font-family="{FONT_SANS}" font-weight="bold" font-size="7.3" text-anchor="middle" fill="#9A3412">{esc(x_win_tag)}</text>

  <!-- Axes -->
  <line x1="324" y1="242" x2="486" y2="242" stroke="#334155" stroke-width="1.2"/>
  <line x1="324" y1="242" x2="324" y2="138" stroke="#334155" stroke-width="1.2"/>

  <!-- 4 XOR corners cleanly separated! -->
  <circle cx="324" cy="242" r="7.0" fill="#FFFFFF" stroke="#1E293B" stroke-width="1.9"/>
  <text x="324" y="244.6" font-family="{FONT_MONO}" font-weight="bold" font-size="7.4" text-anchor="middle" fill="#1E293B">0</text>
  <text x="310" y="255" font-family="{FONT_MONO}" font-size="6.6" fill="#475569">(0,0)</text>

  <circle cx="324" cy="150" r="7.2" fill="#D97724" stroke="#7C2D12" stroke-width="1.5"/>
  <text x="324" y="152.6" font-family="{FONT_MONO}" font-weight="bold" font-size="7.4" text-anchor="middle" fill="#FFFFFF">1</text>
  <text x="342" y="152" font-family="{FONT_MONO}" font-weight="bold" font-size="6.7" fill="#7C2D12">(0,1)</text>

  <circle cx="472" cy="242" r="7.2" fill="#D97724" stroke="#7C2D12" stroke-width="1.5"/>
  <text x="472" y="244.6" font-family="{FONT_MONO}" font-weight="bold" font-size="7.4" text-anchor="middle" fill="#FFFFFF">1</text>
  <text x="472" y="256" font-family="{FONT_MONO}" font-weight="bold" font-size="6.7" text-anchor="middle" fill="#7C2D12">(1,0)</text>

  <circle cx="472" cy="150" r="7.0" fill="#FFFFFF" stroke="#1E293B" stroke-width="1.9"/>
  <text x="472" y="152.6" font-family="{FONT_MONO}" font-weight="bold" font-size="7.4" text-anchor="middle" fill="#1E293B">0</text>
  <text x="451" y="152" font-family="{FONT_MONO}" font-size="6.7" text-anchor="end" fill="#1E293B">(1,1)</text>
</svg>
"""
        save_ai_svg(f"vec_ai_ch2_xor_layers_{lang}.svg", svg_ch2_xor)

        # =====================================================================
        # 2C. Chapter 2: Four Essential Activation Functions (Step, Sigmoid, ReLU, SiLU)
        # =====================================================================
        import math as _m

        def _sig(v: float) -> float:
            return 1.0 / (1.0 + _m.exp(-v))

        a_title = (
            "Four Essential Activation Functions — How Each One Bends the Weighted Sum z"
            if en
            else "Patru Funcții de Activare Esențiale — Cum Îndoaie Fiecare Suma Ponderată z"
        )
        a_panels = [
            (
                "Step Function" if en else "Funcția Treaptă",
                "f(z) = 1 if z &gt; 0, else 0" if en else "f(z) = 1 dacă z &gt; 0, altfel 0",
                "Slope = 0 everywhere: no hint which way to nudge" if en else "Pantă = 0 peste tot: niciun indiciu de ajustare",
                "step", "#475569", (-0.4, 1.4), (0.0, 1.0),
            ),
            (
                "Sigmoid" if en else "Funcția Sigmoidă",
                "σ(z) = 1 / (1 + e^-z)",
                "Output in (0, 1); steepest slope 0.25 at z = 0" if en else "Ieșire în (0, 1); pantă maximă 0,25 la z = 0",
                "sigmoid", "#1B4D7E", (-0.4, 1.4), (0.0, 0.5, 1.0),
            ),
            (
                "ReLU (Rectified Linear Unit)",
                "f(z) = max(0, z)",
                "Slope 1 if z &gt; 0, else 0: fast and simple" if en else "Pantă 1 dacă z &gt; 0, altfel 0: rapidă și simplă",
                "relu", "#D97724", (-1.0, 4.2), (0.0, 2.0, 4.0),
            ),
            (
                "SiLU / Swish (klast-ai SwiGLU)",
                "f(z) = z · σ(z)",
                "Smooth; gentle dip to -0.28 at z ≈ -1.28" if en else "Netedă; coboară lin la -0,28 la z ≈ -1,28",
                "silu", "#1B6B7A", (-1.0, 4.2), (0.0, 2.0, 4.0),
            ),
        ]

        a_panel_svg = []
        for pidx, (pname, pform, pnote, kind, col, (vmin, vmax), yticks) in enumerate(a_panels):
            x0 = 12 if pidx % 2 == 0 else 276
            y0 = 34 if pidx < 2 else 184
            pw_box, ph_box = 252, 142
            px0, px1 = x0 + 30, x0 + pw_box - 12
            py0, py1 = y0 + 36, y0 + ph_box - 26
            zmin, zmax = -4.0, 4.0

            def mx(z: float) -> float:
                return px0 + (z - zmin) / (zmax - zmin) * (px1 - px0)

            def my(v: float) -> float:
                return py1 - (v - vmin) / (vmax - vmin) * (py1 - py0)

            parts = [
                f'<rect x="{x0}" y="{y0}" width="{pw_box}" height="{ph_box}" rx="5" fill="#FAFBFD" stroke="{col}" stroke-width="1.2"/>',
                f'<text x="{x0 + pw_box / 2}" y="{y0 + 15}" font-family="{FONT_SANS}" font-weight="bold" font-size="8.6" text-anchor="middle" fill="{col}">{pname}</text>',
                f'<text x="{x0 + pw_box / 2}" y="{y0 + 28}" font-family="{FONT_MONO}" font-size="7.2" text-anchor="middle" fill="#1E293B">{pform}</text>',
                f'<rect x="{px0}" y="{py0}" width="{px1 - px0}" height="{py1 - py0}" fill="#FFFFFF" stroke="#E2E8F0" stroke-width="0.8"/>',
            ]
            for yt in yticks:
                parts.append(
                    f'<line x1="{px0}" y1="{my(yt):.1f}" x2="{px1}" y2="{my(yt):.1f}" stroke="#E2E8F0" stroke-width="0.7"/>'
                    f'<text x="{px0 - 4}" y="{my(yt) + 2.5:.1f}" font-family="{FONT_MONO}" font-size="6.4" text-anchor="end" fill="#475569">{yt:g}</text>'
                )
            for xt in (-4, -2, 0, 2, 4):
                parts.append(
                    f'<text x="{mx(xt):.1f}" y="{py1 + 9}" font-family="{FONT_MONO}" font-size="6.4" text-anchor="middle" fill="#475569">{xt}</text>'
                )
            # Axes through the origin
            parts.append(
                f'<line x1="{px0}" y1="{my(0):.1f}" x2="{px1}" y2="{my(0):.1f}" stroke="#334155" stroke-width="1.0"/>'
                f'<line x1="{mx(0):.1f}" y1="{py0}" x2="{mx(0):.1f}" y2="{py1}" stroke="#334155" stroke-width="1.0"/>'
                f'<text x="{px1 - 2}" y="{my(0) - 3:.1f}" font-family="{FONT_MONO}" font-weight="bold" font-size="6.8" text-anchor="end" fill="#334155">z</text>'
            )
            if kind == "step":
                parts.append(
                    f'<line x1="{mx(-4):.1f}" y1="{my(0):.1f}" x2="{mx(0):.1f}" y2="{my(0):.1f}" stroke="{col}" stroke-width="2.4"/>'
                    f'<line x1="{mx(0):.1f}" y1="{my(1):.1f}" x2="{mx(4):.1f}" y2="{my(1):.1f}" stroke="{col}" stroke-width="2.4"/>'
                    f'<line x1="{mx(0):.1f}" y1="{my(0):.1f}" x2="{mx(0):.1f}" y2="{my(1):.1f}" stroke="{col}" stroke-width="1.1" stroke-dasharray="2,2"/>'
                    f'<circle cx="{mx(0):.1f}" cy="{my(0):.1f}" r="2.6" fill="{col}"/>'
                    f'<circle cx="{mx(0):.1f}" cy="{my(1):.1f}" r="2.6" fill="#FFFFFF" stroke="{col}" stroke-width="1.2"/>'
                )
            else:
                if kind == "silu":
                    relu_ghost = f"{mx(-4):.1f},{my(0):.1f} {mx(0):.1f},{my(0):.1f} {mx(4):.1f},{my(4):.1f}"
                    parts.append(
                        f'<polyline points="{relu_ghost}" fill="none" stroke="#D97724" stroke-width="1.0" stroke-dasharray="3,2" opacity="0.7"/>'
                    )
                pts = []
                for k in range(161):
                    z = zmin + (zmax - zmin) * k / 160
                    if kind == "sigmoid":
                        v = _sig(z)
                    elif kind == "relu":
                        v = max(0.0, z)
                    else:
                        v = z * _sig(z)
                    pts.append(f"{mx(z):.1f},{my(v):.1f}")
                parts.append(f'<polyline points="{" ".join(pts)}" fill="none" stroke="{col}" stroke-width="2.4"/>')
                if kind == "sigmoid":
                    parts.append(
                        f'<circle cx="{mx(0):.1f}" cy="{my(0.5):.1f}" r="2.8" fill="#D97724"/>'
                        f'<text x="{mx(0) + 6:.1f}" y="{my(0.5) + 10:.1f}" font-family="{FONT_MONO}" font-size="6.4" fill="#7C2D12">σ(0) = 0.5</text>'
                    )
                elif kind == "silu":
                    parts.append(
                        f'<circle cx="{mx(-1.278):.1f}" cy="{my(-0.278):.1f}" r="2.8" fill="#D97724"/>'
                        f'<text x="{mx(-1.278):.1f}" y="{my(-0.278) + 11:.1f}" font-family="{FONT_MONO}" font-size="6.3" text-anchor="middle" fill="#7C2D12">-0.28</text>'
                    )
            parts.append(
                f'<text x="{x0 + pw_box / 2}" y="{y0 + ph_box - 7}" font-family="{FONT_SANS}" font-style="italic" font-size="6.9" text-anchor="middle" fill="#334155">{pnote}</text>'
            )
            a_panel_svg.append("".join(parts))

        svg_ch2_act = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 338" width="540" height="338">
  <rect x="1" y="1" width="538" height="336" rx="7" fill="#FFFFFF" stroke="#132B4C" stroke-width="1.4"/>
  <text x="270" y="21" font-family="{FONT_SANS}" font-weight="bold" font-size="10.4" text-anchor="middle" fill="#0F223D">{a_title}</text>
  {"".join(a_panel_svg)}
</svg>
"""
        save_ai_svg(f"vec_ai_ch2_activations_{lang}.svg", svg_ch2_act)

        # =====================================================================
        # 2D. Chapter 2: Gradient Descent on a Loss Valley (3 Learning Rates)
        # =====================================================================
        g_title = (
            "Gradient Descent on a Loss Valley — Why the Learning Rate (Step Size) Matters"
            if en
            else "Coborârea pe Gradient într-o Vale a Erorii — De ce Contează Rata de Învățare"
        )
        g_floor = "valley floor: w = 3" if en else "fundul văii: w = 3"
        g_panels = [
            (
                "Just Right (lr = 0.1)" if en else "Potrivită (lr = 0.1)",
                "#1B6B7A", 0.1, 6, (-1.0, 6.0), (0.0, 16.0),
                "Each step shrinks the gap by 20%" if en else "Fiecare pas reduce distanța cu 20%",
                "w: 0 → 0.60 → 1.08 → 1.46 → ...3" if en else "w: 0 → 0,60 → 1,08 → 1,46 → ...3",
            ),
            (
                "Too Large (lr = 1.1)" if en else "Prea Mare (lr = 1.1)",
                "#DC2626", 1.1, 4, (-4.0, 10.0), (0.0, 50.0),
                "Overshoots and bounces ever higher!" if en else "Sare peste și urcă tot mai sus!",
                "w: 0 → 6.60 → -1.32 → 8.18 → ..." if en else "w: 0 → 6,60 → -1,32 → 8,18 → ...",
            ),
            (
                "Too Small (lr = 0.01)" if en else "Prea Mică (lr = 0.01)",
                "#B45309", 0.01, 6, (-1.0, 6.0), (0.0, 16.0),
                "Crawls: still w = 2.60 after 100 steps" if en else "Se târăște: w = 2,60 după 100 de pași",
                "w: 0 → 0.06 → 0.12 → 0.18 → ..." if en else "w: 0 → 0,06 → 0,12 → 0,18 → ...",
            ),
        ]
        g_banner = (
            "Loss L(w) = (w - 3)²   |   slope = 2(w - 3)   |   update:  w_new = w_old - lr × slope"
            if en
            else "Eroare L(w) = (w - 3)²   |   panta = 2(w - 3)   |   pas:  w_nou = w_vechi - lr × panta"
        )

        g_panel_svg = []
        for gidx, (gname, gcol, glr, gsteps, (wmin, wmax), (lmin, lmax), gnote1, gnote2) in enumerate(g_panels):
            x0 = 12 + gidx * 176
            y0 = 34
            bw, bh = 164, 190
            px0, px1 = x0 + 12, x0 + bw - 10
            py0, py1 = y0 + 26, y0 + bh - 46

            def gx(w: float) -> float:
                return px0 + (w - wmin) / (wmax - wmin) * (px1 - px0)

            def gy(l: float) -> float:
                return py1 - (l - lmin) / (lmax - lmin) * (py1 - py0)

            curve = []
            for k in range(121):
                w = wmin + (wmax - wmin) * k / 120
                l = (w - 3.0) ** 2
                if l <= lmax:
                    curve.append(f"{gx(w):.1f},{gy(l):.1f}")
            parts = [
                f'<rect x="{x0}" y="{y0}" width="{bw}" height="{bh}" rx="5" fill="#FAFBFD" stroke="{gcol}" stroke-width="1.3"/>',
                f'<text x="{x0 + bw / 2}" y="{y0 + 16}" font-family="{FONT_SANS}" font-weight="bold" font-size="8.6" text-anchor="middle" fill="{gcol}">{gname}</text>',
                f'<rect x="{px0}" y="{py0}" width="{px1 - px0}" height="{py1 - py0}" fill="#FFFFFF" stroke="#E2E8F0" stroke-width="0.8"/>',
                f'<polyline points="{" ".join(curve)}" fill="none" stroke="#94A3B8" stroke-width="2.0"/>',
                f'<circle cx="{gx(3.0):.1f}" cy="{gy(0.0):.1f}" r="2.6" fill="#16A34A"/>',
                f'<text x="{gx(3.0):.1f}" y="{gy(0.0) + 9:.1f}" font-family="{FONT_MONO}" font-size="6.0" text-anchor="middle" fill="#166534">{g_floor}</text>',
            ]
            w = 0.0
            pts = [(w, (w - 3.0) ** 2)]
            for _ in range(gsteps):
                w = w - glr * 2.0 * (w - 3.0)
                pts.append((w, (w - 3.0) ** 2))
            pts = [(pw_, pl_) for (pw_, pl_) in pts if wmin <= pw_ <= wmax and pl_ <= lmax]
            for (wa, la), (wb, lb) in zip(pts, pts[1:]):
                parts.append(
                    f'<line x1="{gx(wa):.1f}" y1="{gy(la):.1f}" x2="{gx(wb):.1f}" y2="{gy(lb):.1f}" stroke="{gcol}" stroke-width="1.2" stroke-dasharray="3,2"/>'
                )
            for sidx, (wa, la) in enumerate(pts):
                rad = 3.4 if sidx == 0 else 2.6
                fill = "#0F223D" if sidx == 0 else gcol
                parts.append(f'<circle cx="{gx(wa):.1f}" cy="{gy(la):.1f}" r="{rad}" fill="{fill}"/>')
            parts.append(
                f'<text x="{gx(0.0) + 5:.1f}" y="{gy(9.0) - 4:.1f}" font-family="{FONT_MONO}" font-weight="bold" font-size="6.4" fill="#0F223D">{"start" if en else "start"}</text>'
            )
            parts.append(
                f'<text x="{x0 + bw / 2}" y="{y0 + bh - 30}" font-family="{FONT_MONO}" font-size="6.3" text-anchor="middle" fill="#1E293B">{gnote2}</text>'
                f'<text x="{x0 + bw / 2}" y="{y0 + bh - 14}" font-family="{FONT_SANS}" font-weight="bold" font-size="6.9" text-anchor="middle" fill="{gcol}">{gnote1}</text>'
            )
            g_panel_svg.append("".join(parts))

        svg_ch2_gd = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 262" width="540" height="262">
  <rect x="1" y="1" width="538" height="260" rx="7" fill="#FFFFFF" stroke="#132B4C" stroke-width="1.4"/>
  <text x="270" y="21" font-family="{FONT_SANS}" font-weight="bold" font-size="10.2" text-anchor="middle" fill="#0F223D">{g_title}</text>
  {"".join(g_panel_svg)}
  <rect x="14" y="232" width="512" height="20" rx="4" fill="#0F223D"/>
  <text x="270" y="245.5" font-family="{FONT_MONO}" font-weight="bold" font-size="7.3" text-anchor="middle" fill="#FDE68A">{g_banner}</text>
</svg>
"""
        save_ai_svg(f"vec_ai_ch2_gradient_descent_{lang}.svg", svg_ch2_gd)

        # =====================================================================
        # 2E. Chapter 2: Forward Pass & Backpropagation on the 2-2-1 XOR Network
        # =====================================================================
        b_title = (
            "One Training Step on the XOR Network — Forward Pass, Then Blame Flows Backward"
            if en
            else "Un Pas de Antrenare în Rețeaua XOR — Propagare Înainte, Apoi Vina Curge Înapoi"
        )
        b_fwd = "1. FORWARD PASS: compute the prediction" if en else "1. PROPAGARE ÎNAINTE: calculăm predicția"
        b_bwd = "2. BACKWARD PASS: assign each weight its share of blame" if en else "2. RETROPROPAGARE: fiecare pondere primește partea ei de vină"
        b_line1 = (
            "dy = 2(y - t)·y(1 - y) = -0.164  |  dh[i] = dy·wo[i]·h[i](1 - h[i])  |  grad wo[0] = dy·h[0] = -0.101"
        )
        b_line2 = (
            "3. UPDATE (lr = 0.8): wo[0] = 1.15 - 0.8 × (-0.101) = 1.231  |  y: 0.642 → 0.693  |  loss: 0.128 → 0.094"
            if en
            else "3. ACTUALIZARE (lr = 0.8): wo[0] = 1.15 - 0.8 × (-0.101) = 1.231  |  y: 0.642 → 0.693  |  loss: 0.128 → 0.094"
        )
        b_target = "target" if en else "țintă"

        def pill(cx: float, cy: float, label: str, w: int = 56) -> str:
            return (
                f'<rect x="{cx - w / 2:.1f}" y="{cy - 6:.1f}" width="{w}" height="12" rx="6" fill="#FFFFFF" stroke="#94A3B8" stroke-width="0.7"/>'
                f'<text x="{cx:.1f}" y="{cy + 2.4:.1f}" font-family="{FONT_MONO}" font-size="6.5" text-anchor="middle" fill="#1E293B">{label}</text>'
            )

        svg_ch2_bp = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 300" width="540" height="300">
  <rect x="1" y="1" width="538" height="298" rx="7" fill="#FFFFFF" stroke="#132B4C" stroke-width="1.4"/>
  <text x="270" y="21" font-family="{FONT_SANS}" font-weight="bold" font-size="10.2" text-anchor="middle" fill="#0F223D">{b_title}</text>

  <!-- Forward arrow -->
  <text x="30" y="42" font-family="{FONT_SANS}" font-weight="bold" font-size="7.8" fill="#1B4D7E">{b_fwd}</text>
  <line x1="30" y1="49" x2="504" y2="49" stroke="#1B4D7E" stroke-width="1.5"/>
  <polygon points="510,49 502,45 502,53" fill="#1B4D7E"/>

  <!-- Edges input -> hidden -->
  <line x1="81" y1="98" x2="178" y2="98" stroke="#64748B" stroke-width="1.3"/>
  <line x1="81" y1="98" x2="178" y2="182" stroke="#64748B" stroke-width="1.3"/>
  <line x1="81" y1="182" x2="178" y2="98" stroke="#CBD5E1" stroke-width="1.1" stroke-dasharray="3,2"/>
  <line x1="81" y1="182" x2="178" y2="182" stroke="#CBD5E1" stroke-width="1.1" stroke-dasharray="3,2"/>
  <!-- Edges hidden -> output -> target -->
  <line x1="282" y1="98" x2="340" y2="140" stroke="#1B6B7A" stroke-width="1.6"/>
  <line x1="282" y1="182" x2="340" y2="140" stroke="#1B6B7A" stroke-width="1.6"/>
  <line x1="450" y1="140" x2="466" y2="140" stroke="#D97724" stroke-width="1.6"/>

  {pill(130, 90, "wh[0][0]=0.71")}
  {pill(108, 120, "wh[1][0]=-0.64", 60)}
  {pill(108, 160, "wh[0][1]=-0.83", 60)}
  {pill(130, 192, "wh[1][1]=0.79")}
  {pill(311, 110, "wo[0]=1.15", 48)}
  {pill(311, 170, "wo[1]=1.08", 48)}

  <!-- Inputs -->
  <rect x="19" y="80" width="62" height="36" rx="5" fill="#EEF4FB" stroke="#1B4D7E" stroke-width="1.3"/>
  <text x="50" y="102" font-family="{FONT_MONO}" font-weight="bold" font-size="7.8" text-anchor="middle" fill="#0F223D">x[0] = 1</text>
  <rect x="19" y="164" width="62" height="36" rx="5" fill="#EEF4FB" stroke="#1B4D7E" stroke-width="1.3"/>
  <text x="50" y="186" font-family="{FONT_MONO}" font-weight="bold" font-size="7.8" text-anchor="middle" fill="#0F223D">x[1] = 0</text>

  <!-- Hidden neurons -->
  <rect x="178" y="76" width="104" height="44" rx="6" fill="#ECF6F8" stroke="#1B6B7A" stroke-width="1.4"/>
  <text x="230" y="91" font-family="{FONT_MONO}" font-weight="bold" font-size="7.6" text-anchor="middle" fill="#0D434F">h[0] (bh[0]=-0.25)</text>
  <text x="230" y="104" font-family="{FONT_MONO}" font-size="7.0" text-anchor="middle" fill="#1B4D7E">z_h[0] = 0.460</text>
  <text x="230" y="115" font-family="{FONT_MONO}" font-weight="bold" font-size="7.0" text-anchor="middle" fill="#1B4D7E">h[0] = σ(z) = 0.613</text>
  <rect x="178" y="160" width="104" height="44" rx="6" fill="#ECF6F8" stroke="#1B6B7A" stroke-width="1.4"/>
  <text x="230" y="175" font-family="{FONT_MONO}" font-weight="bold" font-size="7.6" text-anchor="middle" fill="#0D434F">h[1] (bh[1]=-0.18)</text>
  <text x="230" y="188" font-family="{FONT_MONO}" font-size="7.0" text-anchor="middle" fill="#1B4D7E">z_h[1] = -0.820</text>
  <text x="230" y="199" font-family="{FONT_MONO}" font-weight="bold" font-size="7.0" text-anchor="middle" fill="#1B4D7E">h[1] = σ(z) = 0.306</text>

  <!-- Output neuron -->
  <rect x="340" y="116" width="110" height="48" rx="6" fill="#FFF3DC" stroke="#D97724" stroke-width="1.6"/>
  <text x="395" y="131" font-family="{FONT_MONO}" font-weight="bold" font-size="7.6" text-anchor="middle" fill="#7C2D12">y (bo = -0.45)</text>
  <text x="395" y="144" font-family="{FONT_MONO}" font-size="7.0" text-anchor="middle" fill="#1B4D7E">z_o = 0.585</text>
  <text x="395" y="156" font-family="{FONT_MONO}" font-weight="bold" font-size="7.0" text-anchor="middle" fill="#1B4D7E">y = σ(z_o) = 0.642</text>

  <!-- Target & loss -->
  <rect x="466" y="118" width="62" height="44" rx="5" fill="#F1F5F9" stroke="#475569" stroke-width="1.2"/>
  <text x="497" y="133" font-family="{FONT_SANS}" font-weight="bold" font-size="7.0" text-anchor="middle" fill="#334155">{b_target}</text>
  <text x="497" y="145" font-family="{FONT_MONO}" font-size="7.0" text-anchor="middle" fill="#0F223D">t = 1</text>
  <text x="497" y="157" font-family="{FONT_MONO}" font-weight="bold" font-size="6.8" text-anchor="middle" fill="#B91C1C">loss=0.128</text>

  <!-- Backward blame annotations -->
  <text x="230" y="70" font-family="{FONT_MONO}" font-weight="bold" font-size="7.2" text-anchor="middle" fill="#B45309">dh[0] = -0.045</text>
  <text x="230" y="216" font-family="{FONT_MONO}" font-weight="bold" font-size="7.2" text-anchor="middle" fill="#B45309">dh[1] = -0.038</text>
  <text x="395" y="178" font-family="{FONT_MONO}" font-weight="bold" font-size="7.2" text-anchor="middle" fill="#B45309">dy = -0.164</text>

  <!-- Backward arrow -->
  <line x1="510" y1="230" x2="36" y2="230" stroke="#B45309" stroke-width="1.5"/>
  <polygon points="30,230 38,226 38,234" fill="#B45309"/>
  <text x="510" y="243" font-family="{FONT_SANS}" font-weight="bold" font-size="7.8" text-anchor="end" fill="#B45309">{b_bwd}</text>

  <!-- Bottom banner -->
  <rect x="14" y="252" width="512" height="38" rx="4" fill="#0F223D"/>
  <text x="270" y="266" font-family="{FONT_MONO}" font-size="6.7" text-anchor="middle" fill="#FDE68A">{b_line1}</text>
  <text x="270" y="282" font-family="{FONT_MONO}" font-weight="bold" font-size="6.7" text-anchor="middle" fill="#FFFFFF">{b_line2}</text>
</svg>
"""
        save_ai_svg(f"vec_ai_ch2_backprop_{lang}.svg", svg_ch2_bp)

        # =====================================================================
        # 2F. Chapter 2 (Math Refresher): Four High-School Tools at a Glance
        # =====================================================================
        def panel_frame(x0: float, y0: float, w: float, h: float, col: str, title: str, sub: str, note: str) -> str:
            return (
                f'<rect x="{x0}" y="{y0}" width="{w}" height="{h}" rx="5" fill="#FAFBFD" stroke="{col}" stroke-width="1.2"/>'
                f'<text x="{x0 + w / 2}" y="{y0 + 15}" font-family="{FONT_SANS}" font-weight="bold" font-size="8.6" text-anchor="middle" fill="{col}">{title}</text>'
                f'<text x="{x0 + w / 2}" y="{y0 + 28}" font-family="{FONT_MONO}" font-size="7.0" text-anchor="middle" fill="#1E293B">{sub}</text>'
                f'<text x="{x0 + w / 2}" y="{y0 + h - 7}" font-family="{FONT_SANS}" font-style="italic" font-size="6.9" text-anchor="middle" fill="#334155">{note}</text>'
            )

        def axes_box(px0: float, py0: float, px1: float, py1: float, ox: float, oy: float, xl: str, yl: str) -> str:
            return (
                f'<rect x="{px0}" y="{py0}" width="{px1 - px0}" height="{py1 - py0}" fill="#FFFFFF" stroke="#E2E8F0" stroke-width="0.8"/>'
                f'<line x1="{px0}" y1="{oy:.1f}" x2="{px1}" y2="{oy:.1f}" stroke="#334155" stroke-width="1.0"/>'
                f'<line x1="{ox:.1f}" y1="{py0}" x2="{ox:.1f}" y2="{py1}" stroke="#334155" stroke-width="1.0"/>'
                f'<text x="{px1 - 2}" y="{oy - 3:.1f}" font-family="{FONT_MONO}" font-weight="bold" font-size="6.6" text-anchor="end" fill="#334155">{xl}</text>'
                f'<text x="{ox + 3:.1f}" y="{py0 + 8}" font-family="{FONT_MONO}" font-weight="bold" font-size="6.6" fill="#334155">{yl}</text>'
            )

        m_title = (
            "Four High-School Tools Behind Every Neural Network" if en else "Patru Unelte de Liceu din Spatele Oricărei Rețele Neuronale"
        )
        mparts: list[str] = []

        # Panel 1: Linear function (taxi fare y = 3x + 5)
        x0, y0, pw_, ph_ = 12, 34, 252, 142
        mparts.append(panel_frame(
            x0, y0, pw_, ph_, "#1B4D7E",
            "1. Linear Function" if en else "1. Funcția Liniară",
            "fare = 3 × km + 5" if en else "preț = 3 × km + 5",
            "slope a = 3 per km, intercept b = 5 (start fee)" if en else "panta a = 3 pe km, ordonata b = 5 (taxa de pornire)",
        ))
        px0, py0, px1, py1 = x0 + 30, y0 + 36, x0 + pw_ - 12, y0 + ph_ - 26

        def lx(v: float) -> float:
            return px0 + v / 10.0 * (px1 - px0)

        def ly(v: float) -> float:
            return py1 - v / 40.0 * (py1 - py0)

        mparts.append(axes_box(px0, py0, px1, py1, lx(0), ly(0), "km", "RON" if True else ""))
        mparts.append(f'<line x1="{lx(0):.1f}" y1="{ly(5):.1f}" x2="{lx(10):.1f}" y2="{ly(35):.1f}" stroke="#1B4D7E" stroke-width="2.4"/>')
        mparts.append(
            f'<line x1="{lx(4):.1f}" y1="{ly(17):.1f}" x2="{lx(5):.1f}" y2="{ly(17):.1f}" stroke="#D97724" stroke-width="1.4"/>'
            f'<line x1="{lx(5):.1f}" y1="{ly(17):.1f}" x2="{lx(5):.1f}" y2="{ly(20):.1f}" stroke="#D97724" stroke-width="1.4"/>'
            f'<text x="{lx(4.5):.1f}" y="{ly(17) + 9:.1f}" font-family="{FONT_MONO}" font-size="6.3" text-anchor="middle" fill="#9A3412">+1 km</text>'
            f'<text x="{lx(5) + 4:.1f}" y="{ly(18.5) + 2:.1f}" font-family="{FONT_MONO}" font-size="6.3" fill="#9A3412">+3 RON</text>'
            f'<circle cx="{lx(0):.1f}" cy="{ly(5):.1f}" r="2.8" fill="#D97724"/>'
            f'<text x="{lx(0) - 4:.1f}" y="{ly(5) + 2:.1f}" font-family="{FONT_MONO}" font-size="6.3" text-anchor="end" fill="#9A3412">b = 5</text>'
            f'<circle cx="{lx(10):.1f}" cy="{ly(35):.1f}" r="2.6" fill="#1B4D7E"/>'
            f'<text x="{lx(10) - 4:.1f}" y="{ly(35) + 26:.1f}" font-family="{FONT_MONO}" font-size="6.3" text-anchor="end" fill="#1B4D7E">10 km → 35 RON</text>'
        )
        for tv in (0, 5, 10):
            mparts.append(f'<text x="{lx(tv):.1f}" y="{py1 + 9}" font-family="{FONT_MONO}" font-size="6.3" text-anchor="middle" fill="#475569">{tv}</text>')

        # Panel 2: e^x and ln x mirrored across y = x
        x0, y0 = 276, 34
        mparts.append(panel_frame(
            x0, y0, pw_, ph_, "#1B6B7A",
            "2. Exponential &amp; Natural Logarithm" if en else "2. Exponențiala și Logaritmul Natural",
            "e^x  ↔  ln x   (mirror images)" if en else "e^x  ↔  ln x   (imagini în oglindă)",
            "e^x is always positive; ln of a tiny probability is very negative" if en else "e^x e mereu pozitivă; ln dintr-o probabilitate mică e foarte negativ",
        ))
        px0, py0, px1, py1 = x0 + 30, y0 + 36, x0 + pw_ - 12, y0 + ph_ - 26

        def ex(v: float) -> float:
            return px0 + (v + 3.0) / 7.0 * (px1 - px0)

        def ey(v: float) -> float:
            return py1 - (v + 3.0) / 7.0 * (py1 - py0)

        mparts.append(axes_box(px0, py0, px1, py1, ex(0), ey(0), "x", "y"))
        mparts.append(f'<line x1="{ex(-3):.1f}" y1="{ey(-3):.1f}" x2="{ex(4):.1f}" y2="{ey(4):.1f}" stroke="#94A3B8" stroke-width="0.9" stroke-dasharray="3,2"/>')
        exp_pts = []
        for k in range(141):
            v = -3.0 + 7.0 * k / 140
            yv = _m.exp(v)
            if yv <= 4.0:
                exp_pts.append(f"{ex(v):.1f},{ey(yv):.1f}")
        ln_pts = []
        for k in range(1, 401):
            v = 0.05 + 3.95 * k / 400
            yv = _m.log(v)
            if yv >= -3.0:
                ln_pts.append(f"{ex(v):.1f},{ey(yv):.1f}")
        mparts.append(
            f'<polyline points="{" ".join(exp_pts)}" fill="none" stroke="#D97724" stroke-width="2.3"/>'
            f'<polyline points="{" ".join(ln_pts)}" fill="none" stroke="#1B6B7A" stroke-width="2.3"/>'
            f'<circle cx="{ex(0):.1f}" cy="{ey(1):.1f}" r="2.6" fill="#D97724"/>'
            f'<text x="{ex(0) - 4:.1f}" y="{ey(1) - 3:.1f}" font-family="{FONT_MONO}" font-size="6.3" text-anchor="end" fill="#9A3412">e^0 = 1</text>'
            f'<circle cx="{ex(1):.1f}" cy="{ey(0):.1f}" r="2.6" fill="#1B6B7A"/>'
            f'<text x="{ex(1) + 3:.1f}" y="{ey(0) + 9:.1f}" font-family="{FONT_MONO}" font-size="6.3" fill="#0D434F">ln 1 = 0</text>'
            f'<text x="{ex(1.55):.1f}" y="{ey(3.5):.1f}" font-family="{FONT_MONO}" font-weight="bold" font-size="7.0" fill="#D97724">e^x</text>'
            f'<text x="{ex(3.2):.1f}" y="{ey(1.55):.1f}" font-family="{FONT_MONO}" font-weight="bold" font-size="7.0" fill="#1B6B7A">ln x</text>'
            f'<text x="{ex(3.0):.1f}" y="{ey(2.35):.1f}" font-family="{FONT_MONO}" font-size="6.0" fill="#64748B">y = x</text>'
        )

        # Panel 3: 2D rotation of (3,4) by 30 degrees
        x0, y0 = 12, 184
        mparts.append(panel_frame(
            x0, y0, pw_, ph_, "#7C3AED",
            "3. Rotation with sin &amp; cos" if en else "3. Rotația cu sin și cos",
            "x' = x·cos θ - y·sin θ ;  y' = x·sin θ + y·cos θ",
            "(3, 4) rotated 30° → (0.60, 4.96): length stays 5" if en else "(3, 4) rotit cu 30° → (0,60; 4,96): lungimea rămâne 5",
        ))
        cx, cy, rr = x0 + 126, y0 + 110, 11.0

        def rxy(x: float, y: float) -> tuple[float, float]:
            return cx + x * rr, cy - y * rr

        mparts.append(
            f'<line x1="{cx - 72}" y1="{cy}" x2="{cx + 72}" y2="{cy}" stroke="#334155" stroke-width="1.0"/>'
            f'<line x1="{cx}" y1="{cy + 6}" x2="{cx}" y2="{cy - 62}" stroke="#334155" stroke-width="1.0"/>'
            f'<path d="M {cx - 5 * rr} {cy} A {5 * rr} {5 * rr} 0 0 1 {cx + 5 * rr} {cy}" fill="none" stroke="#CBD5E1" stroke-width="1.0" stroke-dasharray="3,2"/>'
        )
        p1 = rxy(3, 4)
        p2 = rxy(3 * _m.cos(_m.radians(30)) - 4 * _m.sin(_m.radians(30)), 3 * _m.sin(_m.radians(30)) + 4 * _m.cos(_m.radians(30)))
        a1 = _m.atan2(4, 3)
        a2 = a1 + _m.radians(30)
        arc_r = 30
        ax1, ay1 = cx + arc_r * _m.cos(a1), cy - arc_r * _m.sin(a1)
        ax2, ay2 = cx + arc_r * _m.cos(a2), cy - arc_r * _m.sin(a2)
        am = (a1 + a2) / 2
        tlx, tly = cx + 41 * _m.cos(am), cy - 41 * _m.sin(am)
        mparts.append(
            f'<line x1="{cx}" y1="{cy}" x2="{p1[0]:.1f}" y2="{p1[1]:.1f}" stroke="#1B4D7E" stroke-width="2.2"/>'
            f'<circle cx="{p1[0]:.1f}" cy="{p1[1]:.1f}" r="3.0" fill="#1B4D7E"/>'
            f'<text x="{p1[0] + 5:.1f}" y="{p1[1] + 3:.1f}" font-family="{FONT_MONO}" font-weight="bold" font-size="6.8" fill="#1B4D7E">(3, 4)</text>'
            f'<line x1="{cx}" y1="{cy}" x2="{p2[0]:.1f}" y2="{p2[1]:.1f}" stroke="#7C3AED" stroke-width="2.2"/>'
            f'<circle cx="{p2[0]:.1f}" cy="{p2[1]:.1f}" r="3.0" fill="#7C3AED"/>'
            f'<text x="{p2[0] - 5:.1f}" y="{p2[1] + 2:.1f}" font-family="{FONT_MONO}" font-weight="bold" font-size="6.8" text-anchor="end" fill="#6D28D9">(0.60, 4.96)</text>'
            f'<path d="M {ax1:.1f} {ay1:.1f} A {arc_r} {arc_r} 0 0 0 {ax2:.1f} {ay2:.1f}" fill="none" stroke="#D97724" stroke-width="1.4"/>'
            f'<text x="{tlx:.1f}" y="{tly + 2:.1f}" font-family="{FONT_MONO}" font-weight="bold" font-size="6.4" text-anchor="middle" fill="#9A3412">30°</text>'
        )

        # Panel 4: derivative as slope of the tangent on y = x^2
        x0, y0 = 276, 184
        mparts.append(panel_frame(
            x0, y0, pw_, ph_, "#B45309",
            "4. Derivative = Slope (Sensitivity)" if en else "4. Derivata = Panta (Sensibilitatea)",
            "y = x²  →  dy/dx = 2x  →  slope 6 at x = 3" if en else "y = x²  →  dy/dx = 2x  →  panta 6 la x = 3",
            "Nudge x: 3 → 3.001 and y: 9 → 9.006, so Δy/Δx ≈ 6" if en else "Împinge x: 3 → 3,001 și y: 9 → 9,006, deci Δy/Δx ≈ 6",
        ))
        px0, py0, px1, py1 = x0 + 30, y0 + 36, x0 + pw_ - 12, y0 + ph_ - 26

        def dx_(v: float) -> float:
            return px0 + v / 4.5 * (px1 - px0)

        def dy_(v: float) -> float:
            return py1 - v / 20.0 * (py1 - py0)

        mparts.append(axes_box(px0, py0, px1, py1, dx_(0), dy_(0), "x", "y"))
        par = " ".join(f"{dx_(4.5 * k / 100):.1f},{dy_((4.5 * k / 100) ** 2):.1f}" for k in range(101) if (4.5 * k / 100) ** 2 <= 20)
        t0, t1 = 1.6, 4.3
        mparts.append(
            f'<polyline points="{par}" fill="none" stroke="#B45309" stroke-width="2.3"/>'
            f'<line x1="{dx_(t0):.1f}" y1="{dy_(9 + 6 * (t0 - 3)):.1f}" x2="{dx_(t1):.1f}" y2="{dy_(9 + 6 * (t1 - 3)):.1f}" stroke="#1B4D7E" stroke-width="1.5" stroke-dasharray="4,2"/>'
            f'<circle cx="{dx_(3):.1f}" cy="{dy_(9):.1f}" r="3.0" fill="#1B4D7E"/>'
            f'<text x="{dx_(3) - 5:.1f}" y="{dy_(9) - 3:.1f}" font-family="{FONT_MONO}" font-weight="bold" font-size="6.6" text-anchor="end" fill="#1B4D7E">(3, 9)</text>'
            f'<text x="{dx_(3.75):.1f}" y="{dy_(15.5):.1f}" font-family="{FONT_MONO}" font-size="6.3" text-anchor="end" fill="#1B4D7E">{"tangent slope = 6" if en else "panta tangentei = 6"}</text>'
        )
        for tv in (0, 1, 2, 3, 4):
            mparts.append(f'<text x="{dx_(tv):.1f}" y="{py1 + 9}" font-family="{FONT_MONO}" font-size="6.3" text-anchor="middle" fill="#475569">{tv}</text>')

        svg_math = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 338" width="540" height="338">
  <rect x="1" y="1" width="538" height="336" rx="7" fill="#FFFFFF" stroke="#132B4C" stroke-width="1.4"/>
  <text x="270" y="21" font-family="{FONT_SANS}" font-weight="bold" font-size="10.4" text-anchor="middle" fill="#0F223D">{m_title}</text>
  {"".join(mparts)}
</svg>
"""
        save_ai_svg(f"vec_ai_math_refresher_{lang}.svg", svg_math)

        # =====================================================================
        # 2G. Chapter 8 (Applied Math): Similarity, RMSNorm, RoPE & Quantization
        # =====================================================================
        q_title = (
            "Applied Math Inside klast-ai — Similarity, RMSNorm, RoPE &amp; INT8 Quantization"
            if en
            else "Matematica Aplicată din klast-ai — Similaritate, RMSNorm, RoPE și Cuantizare INT8"
        )
        qparts: list[str] = []

        # Panel 1: cosine similarity in 2D
        x0, y0 = 12, 34
        vecs = [
            ("cat" if en else "pisică", (0.90, 0.30), "#1B4D7E"),
            ("dog" if en else "câine", (0.80, 0.45), "#1B6B7A"),
            ("LED", (-0.15, 0.95), "#D97724"),
        ]

        def _cos(a: tuple[float, float], b: tuple[float, float]) -> float:
            return (a[0] * b[0] + a[1] * b[1]) / (_m.hypot(*a) * _m.hypot(*b))

        c_cd = _cos(vecs[0][1], vecs[1][1])
        c_cl = _cos(vecs[0][1], vecs[2][1])
        qparts.append(panel_frame(
            x0, y0, pw_, ph_, "#1B4D7E",
            "1. Cosine Similarity = Angle Between Meanings" if en else "1. Similaritatea Cosinus = Unghiul dintre Sensuri",
            "cos = (a · b) / (|a| · |b|)",
            (f"cat/dog: cos = {c_cd:.2f} (same direction)  |  cat/LED: cos = {c_cl:.2f}" if en
             else f"pisică/câine: cos = {c_cd:.2f} (aceeași direcție)  |  pisică/LED: cos = {c_cl:.2f}"),
        ))
        ox, oy, sc = x0 + 112, y0 + 112, 72.0
        qparts.append(
            f'<line x1="{ox - 40}" y1="{oy}" x2="{ox + 84}" y2="{oy}" stroke="#334155" stroke-width="1.0"/>'
            f'<line x1="{ox}" y1="{oy + 6}" x2="{ox}" y2="{oy - 76}" stroke="#334155" stroke-width="1.0"/>'
        )
        for name, (vx, vy), col in vecs:
            ex2, ey2 = ox + vx * sc, oy - vy * sc
            anchor = "end" if vx < 0 else "start"
            dxl = -4 if vx < 0 else 4
            qparts.append(
                f'<line x1="{ox}" y1="{oy}" x2="{ex2:.1f}" y2="{ey2:.1f}" stroke="{col}" stroke-width="2.2"/>'
                f'<circle cx="{ex2:.1f}" cy="{ey2:.1f}" r="2.8" fill="{col}"/>'
                f'<text x="{ex2 + dxl:.1f}" y="{ey2 + 3:.1f}" font-family="{FONT_MONO}" font-weight="bold" font-size="7.0" text-anchor="{anchor}" fill="{col}">{name}</text>'
            )

        # Panel 2: RMSNorm before / after bars
        x0, y0 = 276, 34
        qparts.append(panel_frame(
            x0, y0, pw_, ph_, "#1B6B7A",
            "2. RMSNorm Rescales, Keeps the Pattern" if en else "2. RMSNorm Rescalează, Păstrează Tiparul",
            "x / sqrt(mean(x²) + ε)  |  rms(3, -4, 0, 12) = 6.5",
            "Before: rms 6.5  →  after: rms 1.0 (same shape, tamed size)" if en else "Înainte: rms 6,5  →  după: rms 1,0 (aceeași formă, mărime domolită)",
        ))
        before = (3.0, -4.0, 0.0, 12.0)
        after = tuple(v / 6.5 for v in before)
        base_y = y0 + 88
        bsc = 3.6
        for idx, (bv, av) in enumerate(zip(before, after)):
            bx = x0 + 28 + idx * 26
            ax3 = x0 + 150 + idx * 22
            h1 = bv * bsc
            h2 = av * bsc * 6.0
            qparts.append(
                f'<rect x="{bx}" y="{min(base_y, base_y - h1):.1f}" width="16" height="{abs(h1):.1f}" fill="#94A3B8"/>'
                f'<text x="{bx + 8}" y="{(base_y - h1 - 3) if bv >= 0 else (base_y - h1 + 8):.1f}" font-family="{FONT_MONO}" font-size="6.2" text-anchor="middle" fill="#334155">{bv:g}</text>'
                f'<rect x="{ax3}" y="{min(base_y, base_y - h2):.1f}" width="14" height="{abs(h2):.1f}" fill="#1B6B7A"/>'
                f'<text x="{ax3 + 7}" y="{(base_y - h2 - 3) if av >= 0 else (base_y - h2 + 8):.1f}" font-family="{FONT_MONO}" font-size="6.0" text-anchor="middle" fill="#0D434F">{av:.2f}</text>'
            )
        qparts.append(
            f'<line x1="{x0 + 20}" y1="{base_y}" x2="{x0 + 132}" y2="{base_y}" stroke="#334155" stroke-width="1.0"/>'
            f'<line x1="{x0 + 142}" y1="{base_y}" x2="{x0 + 240}" y2="{base_y}" stroke="#334155" stroke-width="1.0"/>'
            f'<text x="{x0 + 76}" y="{y0 + 124}" font-family="{FONT_SANS}" font-weight="bold" font-size="6.8" text-anchor="middle" fill="#475569">{"before" if en else "înainte"}</text>'
            f'<text x="{x0 + 192}" y="{y0 + 124}" font-family="{FONT_SANS}" font-weight="bold" font-size="6.8" text-anchor="middle" fill="#1B6B7A">{"after (×6 zoom)" if en else "după (zoom ×6)"}</text>'
        )

        # Panel 3: RoPE — same relative gap at two different positions
        x0, y0 = 12, 184
        qparts.append(panel_frame(
            x0, y0, pw_, ph_, "#7C3AED",
            "3. RoPE: Rotate by Position, Compare by Distance" if en else "3. RoPE: Rotim după Poziție, Comparăm după Distanță",
            "angle = position × 30°  (toy θ)" if en else "unghi = poziție × 30°  (θ demonstrativ)",
            "Positions (5, 3) and (12, 10): same 60° gap, same q · k = 0.5" if en else "Pozițiile (5, 3) și (12, 10): același unghi de 60°, același q · k = 0,5",
        ))
        for cidx, (mq, nk) in enumerate(((5, 3), (12, 10))):
            ccx, ccy, cr = x0 + 70 + cidx * 112, y0 + 76, 30
            qparts.append(
                f'<circle cx="{ccx}" cy="{ccy}" r="{cr}" fill="none" stroke="#CBD5E1" stroke-width="1.0"/>'
                f'<line x1="{ccx - cr - 4}" y1="{ccy}" x2="{ccx + cr + 4}" y2="{ccy}" stroke="#E2E8F0" stroke-width="0.8"/>'
            )
            for (pos, col, lbl) in ((mq, "#7C3AED", "q"), (nk, "#D97724", "k")):
                ang = _m.radians(30 * pos)
                vx, vy = ccx + cr * _m.cos(ang), ccy - cr * _m.sin(ang)
                lx2, ly2 = ccx + (cr + 9) * _m.cos(ang), ccy - (cr + 9) * _m.sin(ang)
                qparts.append(
                    f'<line x1="{ccx}" y1="{ccy}" x2="{vx:.1f}" y2="{vy:.1f}" stroke="{col}" stroke-width="2.2"/>'
                    f'<circle cx="{vx:.1f}" cy="{vy:.1f}" r="2.6" fill="{col}"/>'
                    f'<text x="{lx2:.1f}" y="{ly2 + 3:.1f}" font-family="{FONT_MONO}" font-weight="bold" font-size="6.8" text-anchor="middle" fill="{col}">{lbl}@{pos}</text>'
                )
            qparts.append(
                f'<text x="{ccx}" y="{ccy + cr + 15}" font-family="{FONT_MONO}" font-size="6.5" text-anchor="middle" fill="#334155">m={mq}, n={nk} → gap 60°</text>'
            )

        # Panel 4: Quantization grid
        x0, y0 = 276, 184
        qparts.append(panel_frame(
            x0, y0, pw_, ph_, "#B45309",
            "4. INT8 Quantization: Snap to a 255-Step Grid" if en else "4. Cuantizare INT8: Fixare pe o Grilă de 255 de Trepte",
            "s = max|w| / 127 = 0.95 / 127 = 0.00748",
            "w = 0.42 → q = round(0.42 / s) = 56 → 56 × s = 0.4189" if en else "w = 0,42 → q = round(0,42 / s) = 56 → 56 × s = 0,4189",
        ))
        lx0, lx1, ly_ = x0 + 22, x0 + pw_ - 22, y0 + 82

        def qx_(v: float) -> float:
            return lx0 + (v + 0.95) / 1.9 * (lx1 - lx0)

        qparts.append(f'<line x1="{lx0}" y1="{ly_}" x2="{lx1}" y2="{ly_}" stroke="#334155" stroke-width="1.2"/>')
        for qi in range(-127, 128, 8):
            xx = qx_(qi * 0.95 / 127)
            qparts.append(f'<line x1="{xx:.1f}" y1="{ly_ - 3}" x2="{xx:.1f}" y2="{ly_ + 3}" stroke="#94A3B8" stroke-width="0.7"/>')
        for qi, lbl in ((-127, "-127"), (0, "0"), (127, "+127")):
            xx = qx_(qi * 0.95 / 127)
            qparts.append(
                f'<line x1="{xx:.1f}" y1="{ly_ - 6}" x2="{xx:.1f}" y2="{ly_ + 6}" stroke="#334155" stroke-width="1.2"/>'
                f'<text x="{xx:.1f}" y="{ly_ + 16}" font-family="{FONT_MONO}" font-weight="bold" font-size="6.6" text-anchor="middle" fill="#334155">{lbl}</text>'
                f'<text x="{xx:.1f}" y="{ly_ + 25}" font-family="{FONT_MONO}" font-size="6.0" text-anchor="middle" fill="#64748B">{qi * 0.95 / 127:+.2f}</text>'
            )
        wv = qx_(0.42)
        qparts.append(
            f'<line x1="{wv:.1f}" y1="{ly_ - 24}" x2="{wv:.1f}" y2="{ly_ - 4}" stroke="#B45309" stroke-width="1.4"/>'
            f'<polygon points="{wv:.1f},{ly_ - 2} {wv - 3:.1f},{ly_ - 8} {wv + 3:.1f},{ly_ - 8}" fill="#B45309"/>'
            f'<text x="{wv:.1f}" y="{ly_ - 28}" font-family="{FONT_MONO}" font-weight="bold" font-size="6.8" text-anchor="middle" fill="#9A3412">w = 0.42 → q = 56</text>'
            f'<text x="{(lx0 + lx1) / 2:.1f}" y="{y0 + 44}" font-family="{FONT_SANS}" font-size="6.6" text-anchor="middle" fill="#475569">{"4 bytes (FP32) become 1 byte (INT8) + 1 scale per row" if en else "4 octeți (FP32) devin 1 octet (INT8) + 1 scală pe rând"}</text>'
        )

        svg_applied = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 338" width="540" height="338">
  <rect x="1" y="1" width="538" height="336" rx="7" fill="#FFFFFF" stroke="#132B4C" stroke-width="1.4"/>
  <text x="270" y="21" font-family="{FONT_SANS}" font-weight="bold" font-size="10.2" text-anchor="middle" fill="#0F223D">{q_title}</text>
  {"".join(qparts)}
</svg>
"""
        save_ai_svg(f"vec_ai_applied_math_{lang}.svg", svg_applied)

        # =====================================================================
        # 3. Chapter 3 (renumbered from Ch 2): 2D "Map of Meaning" (Embeddings)
        # =====================================================================
        c2_title = (
            "The 2D 'Map of Meaning' — How Embeddings Place Similar Concepts Together"
            if en
            else "„Harta Înțelesurilor” 2D — Cum Așază Embeddings Conceptele Înrudite Aproape"
        )
        c2_tbl_hdr = "Embedding Table" if en else "Tabel Embeddings"
        c2_tbl_sub = "(Token ID -> Vector)" if en else "(ID Token -> Vector)"
        c2_cl_pets = "Pets &amp; Mascot Cluster" if en else "Grup Animale &amp; Mascotă"
        c2_cl_elec = "Electronics &amp; GPIO Cluster" if en else "Grup Electronică &amp; GPIO"
        c2_cl_code = "Code &amp; Control Cluster" if en else "Grup Cod &amp; Instrucțiuni"
        c2_w_pets = [("cat", 408, 80), ("dog", 464, 103), ("Mochi", 418, 125)] if en else [("pisică", 408, 80), ("câine", 464, 103), ("Mochi", 418, 125)]
        c2_w_elec = [("LED", 222, 80), ("resistor", 270, 104), ("wire", 216, 126)] if en else [("LED", 222, 80), ("rezistență", 270, 104), ("fir", 216, 126)]
        c2_w_code = [("run", 316, 208), ("print", 382, 218), ("while", 344, 245)]
        c2_near = "Close = Similar meaning!" if en else "Aproape = Sens înrudit!"
        c2_far = "Large distance = Unrelated" if en else "Distanță mare = Sens diferit"
        c2_ax_x = "Dimension 1 (Hardware  <--->  Living / Agency)" if en else "Dimensiunea 1 (Hardware  <--->  Ființe / Acțiune)"
        c2_ax_y = "Dim 2 (Physical <-> Logic)" if en else "Dim 2 (Fizic <-> Logic)"
        c2_cat_lbl = '#19 "cat"' if en else '#19 "pisică"'

        grid_c2 = []
        for gx in range(185, 520, 33):
            grid_c2.append(f'<line x1="{gx}" y1="42" x2="{gx}" y2="266" stroke="#E5ECF4" stroke-width="0.8"/>')
        for gy in range(52, 266, 30):
            grid_c2.append(f'<line x1="178" y1="{gy}" x2="522" y2="{gy}" stroke="#E5ECF4" stroke-width="0.8"/>')

        def render_cluster_points(pts: list[tuple[str, int, int]], dot_col: str, pill_bg: str, pill_stroke: str) -> str:
            out_p = []
            for lbl, px, py in pts:
                pw = max(36, len(lbl) * 5.5 + 10)
                out_p.append(
                    f'<circle cx="{px}" cy="{py}" r="4.4" fill="{dot_col}" stroke="#FFFFFF" stroke-width="1.2"/>'
                    f'<rect x="{px - pw/2:.1f}" y="{py - 20}" width="{pw:.1f}" height="14" rx="3" fill="{pill_bg}" stroke="{pill_stroke}" stroke-width="0.9"/>'
                    f'<text x="{px}" y="{py - 10.3}" font-family="{FONT_MONO}" font-weight="bold" font-size="7.5" text-anchor="middle" fill="#0F223D">{esc(lbl)}</text>'
                )
            return "".join(out_p)

        svg_ch3_map = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 298" width="540" height="298">
  <rect x="1" y="1" width="538" height="296" rx="7" fill="#FFFFFF" stroke="#132B4C" stroke-width="1.4"/>
  <text x="270" y="21" font-family="{FONT_SANS}" font-weight="bold" font-size="10.7" text-anchor="middle" fill="#0F223D">{c2_title}</text>

  <!-- Left Panel: Embedding Lookup Table -->
  <rect x="12" y="38" width="150" height="236" rx="5" fill="#F6F9FC" stroke="#94AEC9" stroke-width="1.1"/>
  <text x="87" y="55" font-family="{FONT_SANS}" font-weight="bold" font-size="8.8" text-anchor="middle" fill="#0F223D">{c2_tbl_hdr}</text>
  <text x="87" y="67" font-family="{FONT_MONO}" font-size="7.2" text-anchor="middle" fill="#4A6482">{c2_tbl_sub}</text>

  <rect x="19" y="78" width="136" height="36" rx="3.5" fill="#FFF5E4" stroke="#D97724" stroke-width="1.0"/>
  <text x="87" y="92" font-family="{FONT_MONO}" font-weight="bold" font-size="7.6" text-anchor="middle" fill="#7C3205">#14 "Mochi"</text>
  <text x="87" y="106" font-family="{FONT_MONO}" font-size="7.2" text-anchor="middle" fill="#5A3008">[+0.78, +0.64, ...]</text>

  <rect x="19" y="120" width="136" height="36" rx="3.5" fill="#FFF5E4" stroke="#D97724" stroke-width="0.9"/>
  <text x="87" y="134" font-family="{FONT_MONO}" font-weight="bold" font-size="7.6" text-anchor="middle" fill="#7C3205">{esc(c2_cat_lbl)}</text>
  <text x="87" y="148" font-family="{FONT_MONO}" font-size="7.2" text-anchor="middle" fill="#5A3008">[+0.73, +0.82, ...]</text>

  <rect x="19" y="164" width="136" height="36" rx="3.5" fill="#EAF7F8" stroke="#1B6B7A" stroke-width="1.0"/>
  <text x="87" y="178" font-family="{FONT_MONO}" font-weight="bold" font-size="7.6" text-anchor="middle" fill="#0D434F">#61 "LED"</text>
  <text x="87" y="192" font-family="{FONT_MONO}" font-size="7.2" text-anchor="middle" fill="#154D57">[-0.72, +0.80, ...]</text>

  <rect x="19" y="208" width="136" height="36" rx="3.5" fill="#EDF2FA" stroke="#1B4D7E" stroke-width="1.0"/>
  <text x="87" y="222" font-family="{FONT_MONO}" font-weight="bold" font-size="7.6" text-anchor="middle" fill="#132B4C">#93 "while"</text>
  <text x="87" y="236" font-family="{FONT_MONO}" font-size="7.2" text-anchor="middle" fill="#234168">[+0.14, -0.84, ...]</text>

  <text x="87" y="262" font-family="{FONT_SANS}" font-style="italic" font-size="7.2" text-anchor="middle" fill="#475569">d = 64..4096 coords</text>

  <!-- Right Panel: 2D Coordinate Plane -->
  <rect x="174" y="38" width="352" height="236" rx="5" fill="#FFFFFF" stroke="#334155" stroke-width="1.2"/>
  {"".join(grid_c2)}

  <!-- Axes -->
  <line x1="184" y1="264" x2="514" y2="264" stroke="#1E293B" stroke-width="1.5"/>
  <polygon points="518,264 510,260 510,268" fill="#1E293B"/>
  <line x1="184" y1="264" x2="184" y2="48" stroke="#1E293B" stroke-width="1.5"/>
  <polygon points="184,44 180,52 188,52" fill="#1E293B"/>
  <text x="350" y="287" font-family="{FONT_SANS}" font-weight="bold" font-size="8.0" text-anchor="middle" fill="#1E293B">{esc(c2_ax_x)}</text>
  <text x="191" y="54" font-family="{FONT_SANS}" font-weight="bold" font-size="7.3" fill="#475569">{esc(c2_ax_y)}</text>

  <!-- Cluster Halos -->
  <ellipse cx="238" cy="103" rx="53" ry="43" fill="#ECF8F8" fill-opacity="0.75" stroke="#1B6B7A" stroke-width="1.3" stroke-dasharray="4,3"/>
  <text x="238" y="157" font-family="{FONT_SANS}" font-weight="bold" font-size="7.7" text-anchor="middle" fill="#0D434F">{c2_cl_elec}</text>

  <ellipse cx="434" cy="101" rx="56" ry="44" fill="#FFF6E5" fill-opacity="0.80" stroke="#D97724" stroke-width="1.3" stroke-dasharray="4,3"/>
  <text x="434" y="156" font-family="{FONT_SANS}" font-weight="bold" font-size="7.7" text-anchor="middle" fill="#8A3B08">{c2_cl_pets}</text>

  <ellipse cx="348" cy="222" rx="58" ry="37" fill="#EEF3FB" fill-opacity="0.80" stroke="#1B4D7E" stroke-width="1.3" stroke-dasharray="4,3"/>
  <text x="348" y="178" font-family="{FONT_SANS}" font-weight="bold" font-size="7.7" text-anchor="middle" fill="#132B4C">{c2_cl_code}</text>

  <!-- Long Unrelated Distance Line -->
  <line x1="270" y1="104" x2="408" y2="80" stroke="#94A3B8" stroke-width="1.2" stroke-dasharray="3,3"/>
  <text x="340" y="84" font-family="{FONT_SANS}" font-style="italic" font-size="7.1" text-anchor="middle" fill="#64748B">{c2_far}</text>

  <!-- Short Intra-Cluster Similarity Link -->
  <line x1="408" y1="80" x2="418" y2="125" stroke="#D97724" stroke-width="1.7"/>
  <text x="434" y="168" font-family="{FONT_SANS}" font-style="italic" font-size="7.1" text-anchor="middle" fill="#B45309">{c2_near}</text>

  <!-- Plotted Word Points -->
  {render_cluster_points(c2_w_elec, "#1B6B7A", "#E6F6F7", "#1B6B7A")}
  {render_cluster_points(c2_w_pets, "#D97724", "#FFF3DC", "#D97724")}
  {render_cluster_points(c2_w_code, "#1B4D7E", "#E8F0FC", "#1B4D7E")}
</svg>
"""
        save_ai_svg(f"vec_ai_ch3_map_of_meaning_{lang}.svg", svg_ch3_map)

        # =====================================================================
        # 4. Chapter 4 (renumbered from Ch 3): Self-Attention Matrix
        # =====================================================================
        c3_title = (
            "Self-Attention — Resolving Context via Query/Key Spotlights &amp; Causal Mask"
            if en
            else "Self-Attention — Rezolvarea Contextului prin Query/Key și Masca Cauzală"
        )
        c3_left_hdr = "Spotlight View: Token 'it' Looks Back" if en else "Reflectorul: Tokenul „el” Privește în Urmă"
        c3_right_hdr = "Causal Attention-Weight Matrix (Row Sum = 1.00)" if en else "Matricea Cauzală a Ponderilor de Atenție (Suma = 1.00)"
        c3_toks = ["Mochi", "wired", "the", "LED", "and", "it"] if en else ["Mochi", "a_legat", "un", "LED", "iar", "el"]
        c3_q_lbl = "Query (Q): 'What glowed?'" if en else "Query (Q): „Cine s-a aprins?”"
        c3_v_lbl = (
            "Blended Value for 'it':  0.68·V(LED) + 0.16·V(wired) + 0.09·V(Mochi) + 0.07·V(rest)"
            if en
            else "Valoare Compusă pentru „el”:  0.68·V(LED) + 0.16·V(a_legat) + 0.09·V(Mochi) + 0.07·V(restul)"
        )
        c3_mask_lbl = "× = Causal Mask (Future Hidden)" if en else "× = Mască Cauzală (Viitor Ascuns)"
        c3_row_ax = "Query Token (Current Position)" if en else "Token Query (Poziția Curentă)"
        c3_col_ax = "Key Token (Past &amp; Present Context)" if en else "Token Key (Context Trecut și Prezent)"

        attn_mat = [
            [1.00, None, None, None, None, None],
            [0.42, 0.58, None, None, None, None],
            [0.14, 0.26, 0.60, None, None, None],
            [0.12, 0.31, 0.15, 0.42, None, None],
            [0.18, 0.22, 0.06, 0.34, 0.20, None],
            [0.09, 0.16, 0.02, 0.68, 0.02, 0.03],
        ]

        left_nodes = []
        row5_weights = [0.09, 0.16, 0.02, 0.68, 0.02, 0.03]
        y_it = 62 + 5 * 31 + 11
        for idx, tok in enumerate(c3_toks):
            ny = 62 + idx * 31
            is_it = idx == 5
            is_led = idx == 3
            bfill = "#FFF3DC" if is_it else ("#DCEFF4" if is_led else "#F4F7FA")
            bstrk = "#D97724" if is_it else ("#1B6B7A" if is_led else "#94A3B8")
            sw = "1.7" if (is_it or is_led) else "1.1"
            left_nodes.append(
                f'<rect x="20" y="{ny}" width="72" height="22" rx="4" fill="{bfill}" stroke="{bstrk}" stroke-width="{sw}"/>'
                f'<text x="56" y="{ny+14.5}" font-family="{FONT_MONO}" font-weight="bold" font-size="8.0" text-anchor="middle" fill="#0F223D">{esc(tok)}</text>'
            )
            w_val = row5_weights[idx]
            beam_w = max(0.8, w_val * 6.5)
            beam_col = "#D97724" if is_led else ("#1B6B7A" if w_val >= 0.09 else "#CBD5E1")
            left_nodes.append(
                f'<path d="M 184 {y_it} C 150 {y_it}, 136 {ny+11}, 94 {ny+11}" fill="none" stroke="{beam_col}" stroke-width="{beam_w:.2f}"/>'
                f'<rect x="97" y="{ny+2}" width="24" height="11" rx="2" fill="#FAFBFD" fill-opacity="0.92"/>'
                f'<text x="109" y="{ny+10}" font-family="{FONT_MONO}" font-weight="{"bold" if is_led else "normal"}" font-size="7.0" text-anchor="middle" fill="{"#9A3412" if is_led else "#475569"}">{w_val:.2f}</text>'
            )

        mat_cells = []
        mx0, my0 = 290, 84
        cw_m, ch_m = 37, 27
        for ci, tok in enumerate(c3_toks):
            cx = mx0 + ci * cw_m + cw_m / 2
            mat_cells.append(
                f'<text x="{cx:.1f}" y="{my0 - 7}" font-family="{FONT_MONO}" font-weight="bold" font-size="7.3" text-anchor="middle" fill="#132B4C">{esc(tok)}</text>'
            )
        for ri, row_vals in enumerate(attn_mat):
            ry = my0 + ri * ch_m
            mat_cells.append(
                f'<text x="{mx0 - 5}" y="{ry + 17}" font-family="{FONT_MONO}" font-weight="{"bold" if ri == 5 else "normal"}" font-size="7.3" text-anchor="end" fill="{"#9A3412" if ri == 5 else "#1E293B"}">{esc(c3_toks[ri])}</text>'
            )
            for ci, val in enumerate(row_vals):
                cx = mx0 + ci * cw_m
                if val is None:
                    mat_cells.append(
                        f'<rect x="{cx}" y="{ry}" width="{cw_m}" height="{ch_m}" fill="#F1F5F9" stroke="#CBD5E1" stroke-width="0.8"/>'
                        f'<text x="{cx + cw_m/2:.1f}" y="{ry + 17}" font-family="{FONT_MONO}" font-size="8.2" text-anchor="middle" fill="#94A3B8">×</text>'
                    )
                else:
                    if ri == 5 and ci == 3:
                        cfill, tfill, cstrk, csw = "#D97724", "#FFFFFF", "#7C2D12", "1.8"
                    elif val >= 0.55:
                        cfill, tfill, cstrk, csw = "#132B4C", "#FFFFFF", "#0F223D", "0.9"
                    elif val >= 0.30:
                        cfill, tfill, cstrk, csw = "#3B6E9C", "#FFFFFF", "#1E3A5F", "0.8"
                    elif val >= 0.14:
                        cfill, tfill, cstrk, csw = "#BFD8EC", "#0F223D", "#94AEC9", "0.8"
                    else:
                        cfill, tfill, cstrk, csw = "#EDF4FA", "#334155", "#CBD5E1", "0.8"
                    mat_cells.append(
                        f'<rect x="{cx}" y="{ry}" width="{cw_m}" height="{ch_m}" fill="{cfill}" stroke="{cstrk}" stroke-width="{csw}"/>'
                        f'<text x="{cx + cw_m/2:.1f}" y="{ry + 17}" font-family="{FONT_MONO}" font-weight="bold" font-size="7.6" text-anchor="middle" fill="{tfill}">{val:.2f}</text>'
                    )

        svg_ch4_attn = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 304" width="540" height="304">
  <rect x="1" y="1" width="538" height="302" rx="7" fill="#FFFFFF" stroke="#132B4C" stroke-width="1.4"/>
  <text x="270" y="21" font-family="{FONT_SANS}" font-weight="bold" font-size="10.5" text-anchor="middle" fill="#0F223D">{c3_title}</text>

  <!-- Left Panel: Spotlight -->
  <rect x="12" y="34" width="206" height="236" rx="5" fill="#FAFBFD" stroke="#94AEC9" stroke-width="1.1"/>
  <text x="115" y="49" font-family="{FONT_SANS}" font-weight="bold" font-size="8.2" text-anchor="middle" fill="#132B4C">{c3_left_hdr}</text>
  {"".join(left_nodes)}
  <circle cx="186" cy="{y_it}" r="5.5" fill="#D97724" stroke="#7C2D12" stroke-width="1.2"/>
  <rect x="78" y="246" width="132" height="17" rx="3" fill="#FFF3DC" stroke="#D97724" stroke-width="0.9"/>
  <text x="144" y="257.5" font-family="{FONT_SANS}" font-weight="bold" font-size="7.0" text-anchor="middle" fill="#7C2D12">{c3_q_lbl}</text>

  <!-- Right Panel: Causal Matrix -->
  <rect x="228" y="34" width="300" height="236" rx="5" fill="#FAFBFD" stroke="#94AEC9" stroke-width="1.1"/>
  <text x="378" y="49" font-family="{FONT_SANS}" font-weight="bold" font-size="8.2" text-anchor="middle" fill="#132B4C">{c3_right_hdr}</text>
  <text x="401" y="65" font-family="{FONT_SANS}" font-size="7.3" text-anchor="middle" fill="#475569">{c3_col_ax}</text>
  <text x="240" y="165" font-family="{FONT_SANS}" font-size="7.2" text-anchor="middle" fill="#475569" transform="rotate(-90 240 165)">{c3_row_ax}</text>
  {"".join(mat_cells)}
  <text x="401" y="261" font-family="{FONT_SANS}" font-style="italic" font-size="7.2" text-anchor="middle" fill="#64748B">{c3_mask_lbl}</text>

  <!-- Bottom Blended Value Banner -->
  <rect x="12" y="276" width="516" height="19" rx="4" fill="#FFF4E0" stroke="#D97724" stroke-width="1.0"/>
  <text x="270" y="288.5" font-family="{FONT_MONO}" font-weight="bold" font-size="7.4" text-anchor="middle" fill="#7C2D12">{c3_v_lbl}</text>
</svg>
"""
        save_ai_svg(f"vec_ai_ch4_attention_matrix_{lang}.svg", svg_ch4_attn)

        # =====================================================================
        # 5. Chapter 5 (renumbered from Ch 4): Softmax Temperature & INT8 Quantization
        # =====================================================================
        c4_title = (
            "Temperature Scaling (Softmax Dice) &amp; 4× Memory Compression via INT8 Quantization"
            if en
            else "Temperatura Softmax și Comprimarea Memoriei de 4× prin Cuantizare INT8"
        )
        c4_t_panels = (
            [
                ("T = 0.2 (Deterministic)", [("LED", 99), ("lamp", 1), ("banana", 0)], "#1B6B7A"),
                ("T = 1.0 (Balanced)", [("LED", 81), ("lamp", 18), ("banana", 1)], "#132B4C"),
                ("T = 2.0 (Hallucination Risk!)", [("LED", 59), ("lamp", 28), ("banana", 13)], "#C2410C"),
            ]
            if en
            else [
                ("T = 0.2 (Determinist)", [("LED", 99), ("lampă", 1), ("banană", 0)], "#1B6B7A"),
                ("T = 1.0 (Echilibrat)", [("LED", 81), ("lampă", 18), ("banană", 1)], "#132B4C"),
                ("T = 2.0 (Risc Halucinație!)", [("LED", 59), ("lampă", 28), ("banană", 13)], "#C2410C"),
            ]
        )
        c4_q_hdr = (
            "Symmetric INT8 Quantization: 32-Bit Float (4 Bytes)  --->  8-Bit Integer (1 Byte + Scale s)"
            if en
            else "Cuantizare Simetrică INT8: Float 32 Biți (4 Octeți)  --->  Întreg 8 Biți (1 Octet + Scală s)"
        )
        c4_fp_lbl = "FP32 Weight (32 bits = 4 Bytes)" if en else "Pondere FP32 (32 biți = 4 Octeți)"
        c4_i8_lbl = "INT8 Weight (8 bits = 1 Byte)" if en else "Pondere INT8 (8 biți = 1 Octet)"
        c4_ram_fp = "307,200 params × 4 B = 1,200 KB" if en else "307.200 param × 4 B = 1.200 KB"
        c4_ram_i8 = "307,200 params × 1 B = 300 KB (4× Smaller!)" if en else "307.200 param × 1 B = 300 KB (De 4× Mai Mic!)"

        t_cards_svg = []
        for pidx, (ptitle, pbars, pcol) in enumerate(c4_t_panels):
            px = 14 + pidx * 174
            bars_inner = []
            for bidx, (bw_lbl, bpct) in enumerate(pbars):
                by = 65 + bidx * 22
                bar_len = max(3, int(bpct * 0.68))
                is_halluc = pidx == 2 and bidx == 2
                bf = "#DC2626" if is_halluc else pcol
                bars_inner.append(
                    f'<text x="{px+52}" y="{by+11}" font-family="{FONT_MONO}" font-size="7.3" text-anchor="end" fill="#1E293B">{esc(bw_lbl)}</text>'
                    f'<rect x="{px+56}" y="{by+2}" width="{bar_len}" height="12" rx="2" fill="{bf}"/>'
                    f'<text x="{px+60+bar_len}" y="{by+11}" font-family="{FONT_MONO}" font-weight="bold" font-size="7.3" fill="{bf}">{bpct}%</text>'
                )
            t_cards_svg.append(
                f'<rect x="{px}" y="34" width="164" height="102" rx="5" fill="#F8FAFC" stroke="{pcol}" stroke-width="1.2"/>'
                f'<rect x="{px+6}" y="40" width="152" height="17" rx="3" fill="{pcol}"/>'
                f'<text x="{px+82}" y="51.5" font-family="{FONT_SANS}" font-weight="bold" font-size="7.2" text-anchor="middle" fill="#FFFFFF">{esc(ptitle)}</text>'
                + "".join(bars_inner)
            )

        fp_bits = "".join(
            f'<rect x="{26 + b*5.9:.1f}" y="190" width="5.1" height="16" fill="{"#D97724" if b==0 else ("#1B6B7A" if b<9 else "#64748B")}"/>'
            for b in range(32)
        )
        i8_bits = "".join(
            f'<rect x="{366 + b*14:.1f}" y="190" width="12" height="16" rx="1.5" fill="{"#D97724" if b==0 else "#132B4C"}"/>'
            for b in range(8)
        )

        svg_ch5_temp = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 286" width="540" height="286">
  <rect x="1" y="1" width="538" height="284" rx="7" fill="#FFFFFF" stroke="#132B4C" stroke-width="1.4"/>
  <text x="270" y="21" font-family="{FONT_SANS}" font-weight="bold" font-size="10.4" text-anchor="middle" fill="#0F223D">{c4_title}</text>

  <!-- Top Row: 3 Temperature Panels -->
  {"".join(t_cards_svg)}

  <!-- Bottom Half: INT8 Quantization -->
  <rect x="14" y="146" width="512" height="128" rx="5" fill="#FDFBF7" stroke="#D9A760" stroke-width="1.2"/>
  <text x="270" y="163" font-family="{FONT_SANS}" font-weight="bold" font-size="8.5" text-anchor="middle" fill="#783607">{c4_q_hdr}</text>

  <!-- Left FP32 Box -->
  <rect x="20" y="171" width="206" height="94" rx="4" fill="#FFFFFF" stroke="#64748B" stroke-width="1.1"/>
  <text x="123" y="184" font-family="{FONT_SANS}" font-weight="bold" font-size="7.7" text-anchor="middle" fill="#1E293B">{c4_fp_lbl}</text>
  {fp_bits}
  <text x="123" y="219" font-family="{FONT_MONO}" font-size="7.2" text-anchor="middle" fill="#334155">w = -0.4685  ([-0.95 .. +0.95])</text>
  <line x1="32" y1="232" x2="214" y2="232" stroke="#475569" stroke-width="1.2"/>
  <text x="32" y="243" font-family="{FONT_MONO}" font-size="6.8" fill="#475569">-0.95</text>
  <text x="123" y="243" font-family="{FONT_MONO}" font-size="6.8" text-anchor="middle" fill="#475569">0.0</text>
  <text x="214" y="243" font-family="{FONT_MONO}" font-size="6.8" text-anchor="end" fill="#475569">+0.95</text>
  <text x="123" y="258" font-family="{FONT_MONO}" font-weight="bold" font-size="7.3" text-anchor="middle" fill="#475569">{c4_ram_fp}</text>

  <!-- Center Quantize Formula Arrow -->
  <rect x="233" y="188" width="86" height="54" rx="4" fill="#FFF3DC" stroke="#D97724" stroke-width="1.2"/>
  <text x="276" y="203" font-family="{FONT_MONO}" font-weight="bold" font-size="7.1" text-anchor="middle" fill="#7C2D12">s = 0.95 / 127</text>
  <text x="276" y="216" font-family="{FONT_MONO}" font-size="6.9" text-anchor="middle" fill="#9A3412">q = round(w/s)</text>
  <line x1="244" y1="229" x2="306" y2="229" stroke="#D97724" stroke-width="1.8"/>
  <polygon points="310,229 303,225 303,233" fill="#D97724"/>

  <!-- Right INT8 Box -->
  <rect x="322" y="171" width="196" height="94" rx="4" fill="#ECF6F8" stroke="#1B6B7A" stroke-width="1.3"/>
  <text x="420" y="184" font-family="{FONT_SANS}" font-weight="bold" font-size="7.7" text-anchor="middle" fill="#0D434F">{c4_i8_lbl}</text>
  {i8_bits}
  <text x="420" y="219" font-family="{FONT_MONO}" font-weight="bold" font-size="7.2" text-anchor="middle" fill="#0F223D">q = -63   (w ≈ -63 × s = -0.471)</text>
  <line x1="336" y1="232" x2="504" y2="232" stroke="#1B6B7A" stroke-width="1.2"/>
  <text x="336" y="243" font-family="{FONT_MONO}" font-size="6.8" fill="#0D434F">-127</text>
  <text x="420" y="243" font-family="{FONT_MONO}" font-size="6.8" text-anchor="middle" fill="#0D434F">0</text>
  <text x="504" y="243" font-family="{FONT_MONO}" font-size="6.8" text-anchor="end" fill="#0D434F">+127</text>
  <text x="420" y="258" font-family="{FONT_MONO}" font-weight="bold" font-size="6.6" text-anchor="middle" fill="#0D434F">{c4_ram_i8}</text>
</svg>
"""
        save_ai_svg(f"vec_ai_ch5_temp_and_int8_{lang}.svg", svg_ch5_temp)

        # =====================================================================
        # 6. Chapter 6 (renumbered from Ch 5): Scalar vs. Orange Pi RV2 RVV 1.0
        # =====================================================================
        c5_title = (
            "Dot Product Execution: Scalar CPU Loop vs. Orange Pi RV2 256-Bit RVV 1.0"
            if en
            else "Execuția Produsului Scalar: Buclă Scalară vs. Orange Pi RV2 RVV 1.0 (256 Biți)"
        )
        c5_sc_hdr = "Scalar Loop (1 × INT8 Pair per Step)" if en else "Execuție Scalară (1 × Pereche INT8 pe Pas)"
        c5_sc_sub = "32 Sequential Loop Iterations (i = 0 .. 31)" if en else "32 Iterații Secvențiale în Buclă (i = 0 .. 31)"
        c5_sc_dots = "... (28 more steps) ..." if en else "... (încă 28 de pași) ..."
        c5_sc_note = "CPU fetches, multiplies &amp; branches 32 times" if en else "CPU-ul încarcă, înmulțește și sare de 32 de ori"

        c5_vec_hdr = (
            "Orange Pi RV2 — SpacemiT K1 (rv64gcv • VLEN = 256-Bit RVV 1.0)"
            if en
            else "Orange Pi RV2 — SpacemiT K1 (rv64gcv • VLEN = 256 Biți RVV 1.0)"
        )
        c5_vec_sub = (
            "32 × INT8 Parallel Lanes in ONE Vector Instruction!"
            if en
            else "32 × Înmulțiri INT8 în Paralel într-o SINGURĂ Instrucțiune!"
        )
        c5_foot = (
            "In-Core RVV 1.0 Advantage: Runs directly inside all 8 X60 CPU cores — zero proprietary NPU driver blobs or DMA copies!"
            if en
            else "Avantajul RVV 1.0 în CPU: Rulează direct în cele 8 nuclee X60 — zero drivere NPU proprietare și zero copieri DMA!"
        )

        sc_steps = []
        for sidx, lbl in enumerate(["i = 0: w[0]·x[0]", "i = 1: w[1]·x[1]", "i = 2: w[2]·x[2]", c5_sc_dots, "i = 31: w[31]·x[31]"]):
            sy = 78 + sidx * 30
            if sidx == 3:
                sc_steps.append(
                    f'<text x="108" y="{sy+13}" font-family="{FONT_MONO}" font-size="7.4" text-anchor="middle" fill="#64748B">{lbl}</text>'
                )
            else:
                sc_steps.append(
                    f'<rect x="28" y="{sy}" width="160" height="22" rx="3.5" fill="#F1F5F9" stroke="#64748B" stroke-width="1.0"/>'
                    f'<text x="108" y="{sy+14}" font-family="{FONT_MONO}" font-weight="bold" font-size="7.5" text-anchor="middle" fill="#1E293B">{lbl} -> acc</text>'
                )

        vec_lanes = []
        vx0 = 228
        lw = 8.8
        for lane in range(32):
            lx = vx0 + lane * lw
            c_w = "#132B4C" if lane % 2 == 0 else "#1E3F6E"
            c_x = "#1B6B7A" if lane % 2 == 0 else "#238394"
            vec_lanes.append(
                f'<rect x="{lx:.1f}" y="82" width="{lw - 0.8:.1f}" height="19" fill="{c_w}"/>'
                f'<rect x="{lx:.1f}" y="114" width="{lw - 0.8:.1f}" height="19" fill="{c_x}"/>'
                f'<line x1="{lx + (lw-0.8)/2:.1f}" y1="101" x2="{lx + (lw-0.8)/2:.1f}" y2="114" stroke="#D97724" stroke-width="1.0"/>'
                f'<line x1="{lx + (lw-0.8)/2:.1f}" y1="133" x2="{lx + (lw-0.8)/2:.1f}" y2="152" stroke="#D97724" stroke-width="1.1"/>'
                f'<rect x="{lx:.1f}" y="152" width="{lw - 0.8:.1f}" height="15" rx="1" fill="#FCE3B4" stroke="#D97724" stroke-width="0.7"/>'
                f'<line x1="{lx + (lw-0.8)/2:.1f}" y1="167" x2="368" y2="206" stroke="#E5A446" stroke-width="0.65"/>'
            )

        svg_ch6_rvv = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 296" width="540" height="296">
  <rect x="1" y="1" width="538" height="294" rx="7" fill="#FFFFFF" stroke="#132B4C" stroke-width="1.4"/>
  <text x="270" y="21" font-family="{FONT_SANS}" font-weight="bold" font-size="10.4" text-anchor="middle" fill="#0F223D">{c5_title}</text>

  <!-- Left Panel: Scalar CPU -->
  <rect x="12" y="34" width="192" height="226" rx="5" fill="#F8FAFC" stroke="#94A3B8" stroke-width="1.1"/>
  <text x="108" y="50" font-family="{FONT_SANS}" font-weight="bold" font-size="8.0" text-anchor="middle" fill="#334155">{c5_sc_hdr}</text>
  <text x="108" y="63" font-family="{FONT_MONO}" font-size="6.3" text-anchor="middle" fill="#64748B">{c5_sc_sub}</text>
  {"".join(sc_steps)}
  <text x="108" y="247" font-family="{FONT_SANS}" font-style="italic" font-size="7.0" text-anchor="middle" fill="#475569">{c5_sc_note}</text>

  <!-- Right Panel: RVV 1.0 256-Bit SIMD/Vector -->
  <rect x="214" y="34" width="314" height="226" rx="5" fill="#F4F9FB" stroke="#1B6B7A" stroke-width="1.3"/>
  <text x="371" y="50" font-family="{FONT_SANS}" font-weight="bold" font-size="8.0" text-anchor="middle" fill="#0F223D">{c5_vec_hdr}</text>
  <text x="371" y="63" font-family="{FONT_SANS}" font-weight="bold" font-size="7.4" text-anchor="middle" fill="#B45309">{c5_vec_sub}</text>

  {"".join(vec_lanes)}
  <text x="228" y="77" font-family="{FONT_MONO}" font-weight="bold" font-size="7.0" fill="#0F223D">v0: 32 × INT8 weights w[0..31] (256 bits)</text>
  <rect x="226" y="102.5" width="176" height="10.5" rx="2" fill="#F4F9FB" fill-opacity="0.94"/>
  <text x="228" y="110.5" font-family="{FONT_MONO}" font-weight="bold" font-size="6.8" fill="#0D434F">v1: 32 × INT8 inputs x[0..31] (256 bits)</text>
  <rect x="226" y="138.5" width="186" height="11" rx="2" fill="#F4F9FB" fill-opacity="0.94"/>
  <text x="228" y="147" font-family="{FONT_MONO}" font-weight="bold" font-size="6.8" fill="#7C2D12">vwmul.vv: 32 × Parallel INT16 Products</text>

  <!-- Reduction Accumulator -->
  <rect x="272" y="206" width="194" height="28" rx="5" fill="#0F223D" stroke="#D97724" stroke-width="1.4"/>
  <text x="369" y="223.5" font-family="{FONT_MONO}" font-weight="bold" font-size="7.8" text-anchor="middle" fill="#FDE68A">INT32 Sum (vredsum.vs): Σ w[i]·x[i]</text>
  <text x="371" y="248" font-family="{FONT_MONO}" font-size="7.1" text-anchor="middle" fill="#0D434F">32 MACs / instruction  •  8 × X60 Cores</text>

  <!-- Bottom Advantage Strip -->
  <rect x="12" y="267" width="516" height="20" rx="4" fill="#0F223D"/>
  <text x="270" y="280" font-family="{FONT_SANS}" font-weight="bold" font-size="7.3" text-anchor="middle" fill="#F4F7FB">{c5_foot}</text>
</svg>
"""
        save_ai_svg(f"vec_ai_ch6_scalar_vs_rvv_{lang}.svg", svg_ch6_rvv)

        # =====================================================================
        # 7. Chapter 7 (Cycle 1): Bigram Transition Matrix & 1-Char Markov Dice
        # =====================================================================
        c7_title = (
            "Cycle 1 Bigram Predictor — Pair-Frequency Table &amp; 1-Character Markov Dice"
            if en
            else "Ciclul 1 Predictor Bigram — Tabelul Frecvențelor și Zarul Markov cu 1 Caracter"
        )
        c7_left_hdr = (
            "1. Count Character Pairs: counts[prev][next]"
            if en
            else "1. Numărarea Perechilor: counts[prev][next]"
        )
        c7_left_sub = (
            "96 × 96 u16 Grid (Boxed 18 KiB on klastOS Heap)"
            if en
            else "Tabel 96 × 96 u16 (18 KiB alocați pe Heap-ul klastOS)"
        )
        c7_row_lbl = "prev char" if en else "prev"
        c7_col_lbl = "next char ->" if en else "next ->"
        c7_right_hdr = (
            "2. Sample Next Char from Row prev = 'o'"
            if en
            else "2. Extragere Caracter din Rândul prev = 'o'"
        )
        c7_right_sub = (
            "logit = ln(count) -> Softmax(logit / T) -> XorShift64"
            if en
            else "logit = ln(count) -> Softmax(logit / T) -> XorShift64"
        )
        c7_pick_lbl = "Picked!" if en else "Ales!"
        c7_chain_lbl = (
            "3. Advance Window by 1 Char:  prev = 'c'  ->  next lookup uses row 'c' ('c' -> 'h' -> 'i' -> ' ')!"
            if en
            else "3. Avansează cu 1 Caracter:  prev = 'c'  ->  pasul următor caută rândul 'c' ('c' -> 'h' -> 'i' -> ' ')!"
        )
        c7_foot = (
            "Why Cycle 1 Hits a Wall: prev = 'o' forgets everything before 'o'! Self-Attention (Cycles 2-3) unlocks full context."
            if en
            else "Limita Ciclului 1: prev = 'o' uită tot ce a fost înainte de 'o'! Self-Attention (Ciclurile 2-3) vede întregul context."
        )

        bg_syms = ["'M'", "'o'", "'c'", "'h'", "'i'", "'_'"]
        bg_grid = [
            [0, 5, 0, 0, 0, 0],  # 'M' -> 'o' (5)
            [0, 1, 5, 0, 0, 0],  # 'o' -> 'o' (1), 'c' (5) (+ 'n':3, 't':2 in full 96 cols)
            [0, 0, 0, 6, 0, 0],  # 'c' -> 'h' (6)
            [0, 0, 0, 0, 5, 0],  # 'h' -> 'i' (5)
            [0, 1, 0, 0, 0, 6],  # 'i' -> 'o' (1), ' ' (6)
            [3, 2, 0, 0, 2, 0],  # ' ' -> 'M' (3), 'o' (2), 'i' (2)
        ]
        bg_cells = []
        gx0, gy0 = 56, 86
        gcw, gch = 31, 24
        for ci, sym in enumerate(bg_syms):
            cx = gx0 + ci * gcw + gcw / 2
            bg_cells.append(
                f'<text x="{cx:.1f}" y="{gy0 - 6}" font-family="{FONT_MONO}" font-weight="bold" font-size="7.4" text-anchor="middle" fill="#132B4C">{sym}</text>'
            )
        for ri, rvals in enumerate(bg_grid):
            ry = gy0 + ri * gch
            is_active_row = ri == 1
            if is_active_row:
                bg_cells.append(
                    f'<rect x="{gx0 - 28}" y="{ry - 1}" width="{gcw * 6 + 30}" height="{gch + 2}" rx="3" fill="#FFF3DC" stroke="#D97724" stroke-width="1.3"/>'
                )
            bg_cells.append(
                f'<text x="{gx0 - 6}" y="{ry + 15.5}" font-family="{FONT_MONO}" font-weight="{"bold" if is_active_row else "normal"}" font-size="7.5" text-anchor="end" fill="{"#9A3412" if is_active_row else "#1E293B"}">{bg_syms[ri]}</text>'
            )
            for ci, val in enumerate(rvals):
                cx = gx0 + ci * gcw
                if ri == 1 and ci == 2:
                    cfill, tfill, cstrk = "#D97724", "#FFFFFF", "#7C2D12"
                elif val >= 5:
                    cfill, tfill, cstrk = "#132B4C", "#FFFFFF", "#0F223D"
                elif val >= 2:
                    cfill, tfill, cstrk = "#2B648E", "#FFFFFF", "#1E3A5F"
                elif val == 1:
                    cfill, tfill, cstrk = "#CFE3F2", "#0F223D", "#94AEC9"
                else:
                    cfill, tfill, cstrk = "#F8FAFC", "#94A3B8", "#CBD5E1"
                bg_cells.append(
                    f'<rect x="{cx}" y="{ry}" width="{gcw}" height="{gch}" fill="{cfill}" stroke="{cstrk}" stroke-width="0.8"/>'
                    f'<text x="{cx + gcw/2:.1f}" y="{ry + 15.5}" font-family="{FONT_MONO}" font-weight="{"bold" if val > 0 else "normal"}" font-size="7.6" text-anchor="middle" fill="{tfill}">{val}</text>'
                )

        row_o_cands = [
            ("'c'", "cnt=5", 45, True),
            ("'n'", "cnt=3", 27, False),
            ("'t'", "cnt=2", 18, False),
            ("'o'", "cnt=1", 10, False),
        ]
        c7_bars = []
        for bidx, (csym, ccnt, cpct, picked) in enumerate(row_o_cands):
            by = 88 + bidx * 31
            bw = int(cpct * 2.1)
            bfill = "#D97724" if picked else "#1B6B7A"
            badge = (
                f'<text x="{354 + bw + 30}" y="{by + 14}" font-family="{FONT_SANS}" font-weight="bold" font-size="7.3" fill="#B45309">✓ {c7_pick_lbl}</text>'
                if picked
                else ""
            )
            c7_bars.append(
                f'<text x="300" y="{by + 14}" font-family="{FONT_MONO}" font-weight="bold" font-size="7.8" text-anchor="end" fill="#0F223D">{csym}</text>'
                f'<text x="344" y="{by + 14}" font-family="{FONT_MONO}" font-size="7.0" text-anchor="end" fill="#475569">{ccnt}</text>'
                f'<rect x="350" y="{by + 3}" width="{bw}" height="15" rx="2.5" fill="{bfill}"/>'
                f'<text x="{354 + bw}" y="{by + 14}" font-family="{FONT_MONO}" font-weight="bold" font-size="7.4" fill="{bfill}">{cpct}%</text>'
                f"{badge}"
            )

        svg_ch7 = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 296" width="540" height="296">
  <rect x="1" y="1" width="538" height="294" rx="7" fill="#FFFFFF" stroke="#132B4C" stroke-width="1.4"/>
  <text x="270" y="21" font-family="{FONT_SANS}" font-weight="bold" font-size="10.4" text-anchor="middle" fill="#0F223D">{c7_title}</text>

  <!-- Left Panel: 6x6 Slice of 96x96 Bigram Count Table -->
  <rect x="12" y="34" width="244" height="206" rx="5" fill="#FAFBFD" stroke="#94AEC9" stroke-width="1.1"/>
  <text x="134" y="49" font-family="{FONT_SANS}" font-weight="bold" font-size="8.0" text-anchor="middle" fill="#132B4C">{c7_left_hdr}</text>
  <text x="134" y="61" font-family="{FONT_MONO}" font-size="6.5" text-anchor="middle" fill="#475569">{c7_left_sub}</text>
  <text x="149" y="73" font-family="{FONT_SANS}" font-size="6.8" text-anchor="middle" fill="#64748B">{c7_col_lbl}</text>
  <text x="22" y="158" font-family="{FONT_SANS}" font-size="6.8" text-anchor="middle" fill="#64748B" transform="rotate(-90 22 158)">{c7_row_lbl}</text>
  {"".join(bg_cells)}

  <!-- Arrow Left -> Right -->
  <line x1="246" y1="122" x2="266" y2="122" stroke="#D97724" stroke-width="2.0"/>
  <polygon points="270,122 263,118 263,126" fill="#D97724"/>

  <!-- Right Panel: Row Sampling -->
  <rect x="272" y="34" width="256" height="206" rx="5" fill="#FDF9F1" stroke="#D9A760" stroke-width="1.2"/>
  <text x="400" y="49" font-family="{FONT_SANS}" font-weight="bold" font-size="8.0" text-anchor="middle" fill="#783607">{c7_right_hdr}</text>
  <text x="400" y="62" font-family="{FONT_MONO}" font-size="6.5" text-anchor="middle" fill="#9A3412">{c7_right_sub}</text>
  {"".join(c7_bars)}
  <rect x="284" y="212" width="232" height="20" rx="3.5" fill="#FFF3DC" stroke="#D97724" stroke-width="0.9"/>
  <text x="400" y="225" font-family="{FONT_MONO}" font-weight="bold" font-size="7.2" text-anchor="middle" fill="#7C2D12">"M" + "o"  --->  +"c"  ("Moc...")</text>

  <!-- Step 3 Strip -->
  <rect x="12" y="246" width="516" height="19" rx="4" fill="#EEF4FB" stroke="#1B4D7E" stroke-width="1.0"/>
  <text x="270" y="258.5" font-family="{FONT_MONO}" font-weight="bold" font-size="7.0" text-anchor="middle" fill="#0F223D">{c7_chain_lbl}</text>

  <!-- Bottom Limitation Strip -->
  <rect x="12" y="270" width="516" height="19" rx="4" fill="#0F223D"/>
  <text x="270" y="282.5" font-family="{FONT_SANS}" font-weight="bold" font-size="7.1" text-anchor="middle" fill="#FDE68A">{c7_foot}</text>
</svg>
"""
        save_ai_svg(f"vec_ai_ch7_bigram_matrix_{lang}.svg", svg_ch7)

        # =====================================================================
        # 8. Chapter 8 (Cycle 2): 1D Row-Major Tensors, .klastai Header & AiActor
        # =====================================================================
        c8_title = (
            "Cycle 2 Architecture — 1D Row-Major Tensors, .klastai (KAI1) &amp; Cooperative AiActor"
            if en
            else "Arhitectura Ciclului 2 — Tensori 1D Row-Major, Formatul .klastai (KAI1) și AiActor"
        )
        c8_tl_hdr = (
            "1. 2D Matrix [rows, cols] -> Flat 1D RAM Slice"
            if en
            else "1. Matrice 2D [rows, cols] -> Vector 1D în RAM"
        )
        c8_tl_sub = (
            "index = r * cols + c  (Zero Nested Vec Pointers!)"
            if en
            else "index = r * cols + c  (Zero Pointeri Vec Imbricați!)"
        )
        c8_tr_hdr = (
            "2. .klastai Binary Format (32-Byte KAI1 Header)"
            if en
            else "2. Formatul Binar .klastai (Antet KAI1 de 32 Octeți)"
        )
        c8_tr_sub = (
            "Inspectable via 'hexdump /models/nano_mochi.klastai 64'"
            if en
            else "Inspectabil cu 'hexdump /models/nano_mochi.klastai 64'"
        )
        c8_bot_hdr = (
            "3. Cooperative Non-Blocking Inference inside klastOS (4 Chars/Tokens per AiStep Slice)"
            if en
            else "3. Inferență Cooperativă Non-Blocantă în klastOS (4 Caractere/Tokeni pe Felie AiStep)"
        )
        c8_wm_note = (
            "KlastWM CompositorActor (40 FPS) &amp; Ctrl+C stay 100% responsive between AiStep slices!"
            if en
            else "CompositorActor (KlastWM la 40 FPS) și Ctrl+C rămân 100% fluide între feliile AiStep!"
        )

        # Build 2x4 logical matrix -> 8-cell flat 1D row-major strip
        row_colors = ["#132B4C", "#1B6B7A"]
        mat2d_boxes = []
        flat1d_boxes = []
        vals_demo = [19, -42, 108, 7, -63, 91, -12, 54]
        for r in range(2):
            for c in range(4):
                idx = r * 4 + c
                mx = 24 + c * 36
                my = 74 + r * 22
                mat2d_boxes.append(
                    f'<rect x="{mx}" y="{my}" width="34" height="19" rx="2.5" fill="{row_colors[r]}"/>'
                    f'<text x="{mx+17}" y="{my+12.5}" font-family="{FONT_MONO}" font-weight="bold" font-size="7.0" text-anchor="middle" fill="#FFFFFF">{vals_demo[idx]}</text>'
                )
                fx = 22 + idx * 27.5
                flat1d_boxes.append(
                    f'<rect x="{fx:.1f}" y="136" width="25.5" height="20" rx="2" fill="{row_colors[r]}"/>'
                    f'<text x="{fx+12.75:.1f}" y="149" font-family="{FONT_MONO}" font-weight="bold" font-size="6.7" text-anchor="middle" fill="#FFFFFF">{vals_demo[idx]}</text>'
                    f'<text x="{fx+12.75:.1f}" y="166" font-family="{FONT_MONO}" font-size="6.1" text-anchor="middle" fill="#475569">[{idx}]</text>'
                )
            sy = 74 + r * 22
            mat2d_boxes.append(
                f'<rect x="176" y="{sy}" width="64" height="19" rx="2.5" fill="#FFF3DC" stroke="#D97724" stroke-width="1.0"/>'
                f'<text x="208" y="{sy+12.5}" font-family="{FONT_MONO}" font-weight="bold" font-size="6.7" text-anchor="middle" fill="#7C2D12">s[{r}]=0.00{r+2}</text>'
            )

        hdr_fields = [
            ("0x00", 'b"KAI1"', "#D97724"),
            ("0x04", "ver = 1", "#132B4C"),
            ("0x08", "vocab=96", "#132B4C"),
            ("0x0C", "dim = 64", "#132B4C"),
            ("0x10", "hid = 128", "#1B6B7A"),
            ("0x14", "layers=2", "#1B6B7A"),
            ("0x18", "heads = 4", "#1B6B7A"),
            ("0x1C", "seq = 128", "#1B6B7A"),
        ]
        hdr_cells = []
        for hidx, (hoff, htxt, hcol) in enumerate(hdr_fields):
            hr = hidx // 4
            hc = hidx % 4
            hx = 274 + hc * 61.5
            hy = 72 + hr * 29
            hdr_cells.append(
                f'<rect x="{hx:.1f}" y="{hy}" width="58.5" height="24" rx="3" fill="{hcol}"/>'
                f'<text x="{hx+29.25:.1f}" y="{hy+10}" font-family="{FONT_MONO}" font-size="6.0" text-anchor="middle" fill="#BAE6FD">{hoff} (4B)</text>'
                f'<text x="{hx+29.25:.1f}" y="{hy+20}" font-family="{FONT_MONO}" font-weight="bold" font-size="6.7" text-anchor="middle" fill="#FFFFFF">{esc(htxt)}</text>'
            )

        svg_ch8 = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 310" width="540" height="310">
  <rect x="1" y="1" width="538" height="308" rx="7" fill="#FFFFFF" stroke="#132B4C" stroke-width="1.4"/>
  <text x="270" y="21" font-family="{FONT_SANS}" font-weight="bold" font-size="10.2" text-anchor="middle" fill="#0F223D">{c8_title}</text>

  <!-- Top-Left: 2D -> 1D Row-Major Tensor -->
  <rect x="12" y="34" width="242" height="142" rx="5" fill="#FAFBFD" stroke="#94AEC9" stroke-width="1.1"/>
  <text x="133" y="49" font-family="{FONT_SANS}" font-weight="bold" font-size="7.9" text-anchor="middle" fill="#132B4C">{c8_tl_hdr}</text>
  <text x="133" y="61" font-family="{FONT_MONO}" font-size="6.4" text-anchor="middle" fill="#475569">{c8_tl_sub}</text>
  {"".join(mat2d_boxes)}
  <line x1="115" y1="119" x2="115" y2="131" stroke="#D97724" stroke-width="1.6"/>
  <polygon points="115,134 111.5,128.5 118.5,128.5" fill="#D97724"/>
  <text x="182" y="128.5" font-family="{FONT_MONO}" font-size="6.4" text-anchor="middle" fill="#7C2D12">row 0  |  row 1</text>
  {"".join(flat1d_boxes)}

  <!-- Top-Right: .klastai KAI1 Binary Layout -->
  <rect x="264" y="34" width="264" height="142" rx="5" fill="#FDF9F1" stroke="#D9A760" stroke-width="1.2"/>
  <text x="396" y="49" font-family="{FONT_SANS}" font-weight="bold" font-size="7.9" text-anchor="middle" fill="#783607">{c8_tr_hdr}</text>
  <text x="396" y="61" font-family="{FONT_MONO}" font-size="6.3" text-anchor="middle" fill="#9A3412">{c8_tr_sub}</text>
  {"".join(hdr_cells)}
  <rect x="274" y="133" width="76" height="34" rx="3" fill="#EEF4FB" stroke="#1B4D7E" stroke-width="0.9"/>
  <text x="312" y="147" font-family="{FONT_MONO}" font-weight="bold" font-size="6.5" text-anchor="middle" fill="#0F223D">0x20: RMSNorm</text>
  <text x="312" y="159" font-family="{FONT_MONO}" font-size="6.2" text-anchor="middle" fill="#475569">320 × FP32</text>
  <rect x="354" y="133" width="104" height="34" rx="3" fill="#ECF6F8" stroke="#1B6B7A" stroke-width="1.0"/>
  <text x="406" y="147" font-family="{FONT_MONO}" font-weight="bold" font-size="6.5" text-anchor="middle" fill="#0D434F">Q8 Blocks (×15)</text>
  <text x="406" y="159" font-family="{FONT_MONO}" font-size="6.1" text-anchor="middle" fill="#0D434F">scales + 88K INT8</text>
  <rect x="462" y="133" width="56" height="34" rx="3" fill="#FFF3DC" stroke="#D97724" stroke-width="0.9"/>
  <text x="490" y="147" font-family="{FONT_MONO}" font-weight="bold" font-size="6.5" text-anchor="middle" fill="#7C2D12">Vocab</text>
  <text x="490" y="159" font-family="{FONT_MONO}" font-size="6.1" text-anchor="middle" fill="#9A3412">92.3 KiB</text>

  <!-- Bottom Panel: Cooperative AiActor IPC -->
  <rect x="12" y="184" width="516" height="116" rx="5" fill="#F8FAFC" stroke="#132B4C" stroke-width="1.2"/>
  <text x="270" y="200" font-family="{FONT_SANS}" font-weight="bold" font-size="8.2" text-anchor="middle" fill="#0F223D">{c8_bot_hdr}</text>

  <!-- ShellActor Box -->
  <rect x="24" y="212" width="114" height="54" rx="5" fill="#EEF4FB" stroke="#1B4D7E" stroke-width="1.3"/>
  <text x="81" y="229" font-family="{FONT_MONO}" font-weight="bold" font-size="8.0" text-anchor="middle" fill="#0F223D">ShellActor</text>
  <text x="81" y="242" font-family="{FONT_MONO}" font-size="6.5" text-anchor="middle" fill="#334155">ai bigram / info</text>
  <text x="81" y="254" font-family="{FONT_MONO}" font-size="6.3" text-anchor="middle" fill="#64748B">UART + KlastWM</text>

  <!-- Arrows Shell <-> AiActor -->
  <line x1="138" y1="227" x2="196" y2="227" stroke="#132B4C" stroke-width="1.5"/>
  <polygon points="200,227 193,223.5 193,230.5" fill="#132B4C"/>
  <text x="169" y="222" font-family="{FONT_MONO}" font-weight="bold" font-size="6.2" text-anchor="middle" fill="#132B4C">AiRequest</text>

  <line x1="200" y1="251" x2="142" y2="251" stroke="#D97724" stroke-width="1.6"/>
  <polygon points="138,251 145,247.5 145,254.5" fill="#D97724"/>
  <text x="169" y="262" font-family="{FONT_MONO}" font-weight="bold" font-size="6.2" text-anchor="middle" fill="#9A3412">StreamChunk</text>

  <!-- AiActor Center Box -->
  <rect x="202" y="210" width="144" height="58" rx="6" fill="#0F223D" stroke="#D97724" stroke-width="1.5"/>
  <text x="274" y="227" font-family="{FONT_MONO}" font-weight="bold" font-size="8.4" text-anchor="middle" fill="#FDE68A">AiActor ("ai")</text>
  <text x="274" y="240" font-family="{FONT_MONO}" font-size="6.6" text-anchor="middle" fill="#F4F7FB">klast-ai (#![no_std])</text>
  <rect x="214" y="246" width="120" height="16" rx="3" fill="#1B3A63" stroke="#38BDF8" stroke-width="0.8"/>
  <text x="274" y="256.5" font-family="{FONT_MONO}" font-weight="bold" font-size="6.3" text-anchor="middle" fill="#BAE6FD">Self-Send: Message::AiStep</text>

  <!-- Arrows AiActor <-> StorageActor -->
  <line x1="346" y1="227" x2="398" y2="227" stroke="#1B6B7A" stroke-width="1.5"/>
  <polygon points="402,227 395,223.5 395,230.5" fill="#1B6B7A"/>
  <text x="374" y="222" font-family="{FONT_MONO}" font-size="6.1" text-anchor="middle" fill="#0D434F">ReadFile</text>

  <line x1="402" y1="251" x2="350" y2="251" stroke="#1B6B7A" stroke-width="1.5"/>
  <polygon points="346,251 353,247.5 353,254.5" fill="#1B6B7A"/>
  <text x="374" y="262" font-family="{FONT_MONO}" font-size="6.1" text-anchor="middle" fill="#0D434F">.klastai</text>

  <!-- StorageActor Box -->
  <rect x="404" y="212" width="112" height="54" rx="5" fill="#ECF6F8" stroke="#1B6B7A" stroke-width="1.3"/>
  <text x="460" y="229" font-family="{FONT_MONO}" font-weight="bold" font-size="7.8" text-anchor="middle" fill="#0D434F">StorageActor</text>
  <text x="460" y="242" font-family="{FONT_MONO}" font-size="6.4" text-anchor="middle" fill="#1E293B">FAT32 /models/</text>
  <text x="460" y="254" font-family="{FONT_MONO}" font-size="6.2" text-anchor="middle" fill="#475569">nano_mochi.klastai</text>

  <!-- Responsiveness Strip -->
  <rect x="24" y="275" width="492" height="18" rx="3.5" fill="#FFF4E0" stroke="#D97724" stroke-width="0.9"/>
  <text x="270" y="287" font-family="{FONT_SANS}" font-weight="bold" font-size="7.0" text-anchor="middle" fill="#7C2D12">{c8_wm_note}</text>
</svg>
"""
        save_ai_svg(f"vec_ai_ch8_klastai_and_actor_{lang}.svg", svg_ch8)

        # =====================================================================
        # 9. Chapter 9 (Cycle 3): Complete Nano-Transformer Forward Pass & Apps
        # =====================================================================
        c9_title = (
            "Cycle 3 — Complete Quantized Nano-Transformer Forward Pass &amp; Bare-Metal Apps"
            if en
            else "Ciclul 3 — Parcurgerea Completă Nano-Transformer Cuantizat și Aplicațiile Bare-Metal"
        )
        c9_left_hdr = (
            "1. forward_token(token_id, pos) — Zero-Alloc Step"
            if en
            else "1. forward_token(token_id, pos) — Zero Alocări"
        )
        c9_blk_hdr = (
            "4 × Stacked Transformer Block (l = 0 .. 3)"
            if en
            else "4 × Blocuri Transformer Suprapuse (l = 0 .. 3)"
        )
        c9_att_lbl = (
            "RMSNorm -> Q,K,V (matmul_q8) -> RoPE"
            if en
            else "RMSNorm -> Q,K,V (matmul_q8) -> RoPE"
        )
        c9_mha_lbl = (
            "4-Head Causal Attn (0..=pos) + wo"
            if en
            else "Atenție Cauzală 4H (0..=pos) + wo"
        )
        c9_ffn_lbl = (
            "RMSNorm -> SwiGLU: w2 · (SiLU(w1·x) * (w3·x))"
            if en
            else "RMSNorm -> SwiGLU: w2 · (SiLU(w1·x) * (w3·x))"
        )
        c9_res_lbl = "+ Residual" if en else "+ Rezidual"
        c9_cls_lbl = (
            "RMSNorm(rms_final) + Tied Embedding -> logits[192]"
            if en
            else "RMSNorm(rms_final) + Embedding Legat -> logits[192]"
        )
        c9_rt_hdr = (
            "2. Laptop Training &amp; INT8 Export (tools/train_nano/)"
            if en
            else "2. Antrenare pe Laptop și Export INT8 (tools/train_nano/)"
        )
        c9_rt_l1 = (
            "datasets/*.txt  ->  192-Token Word-Boundary BPE"
            if en
            else "datasets/*.txt  ->  BPE pe 192 Tokeni (Cuvinte &amp; Cod)"
        )
        c9_rt_l2 = (
            "4-Layer AdamW (D=128, H=64)  ->  loss &lt; 0.06 in ~7s"
            if en
            else "4 Straturi AdamW (D=128, H=64)  ->  loss &lt; 0.06 în ~7s"
        )
        c9_rt_l3 = (
            "FP32 (1.51 MiB) -> .klastai INT8 (394 KiB, 3.83×)"
            if en
            else "FP32 (1,51 MiB) -> .klastai INT8 (394 KiB, 3,83×)"
        )
        c9_rb_hdr = (
            "3. Two Pre-Trained Models Live on klastOS (/models/)"
            if en
            else "3. Două Modele Pre-Antrenate Live pe klastOS (/models/)"
        )
        c9_app1_sub = (
            "Whimsical Mochi tales &amp; riddles streamed slice-by-slice"
            if en
            else "Povești și ghicitori cu Mochi redate cooperativ"
        )
        c9_app2_sub = (
            "Offline KlastScript completion + Ctrl+Space in KlastEdit!"
            if en
            else "Completare offline KlastScript + Ctrl+Space în KlastEdit!"
        )

        svg_ch9 = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 320" width="540" height="320">
  <rect x="1" y="1" width="538" height="318" rx="7" fill="#FFFFFF" stroke="#132B4C" stroke-width="1.4"/>
  <text x="270" y="21" font-family="{FONT_SANS}" font-weight="bold" font-size="10.2" text-anchor="middle" fill="#0F223D">{c9_title}</text>

  <!-- Left Panel: Nano-Transformer Forward Pass -->
  <rect x="12" y="32" width="268" height="276" rx="5" fill="#FAFBFD" stroke="#132B4C" stroke-width="1.2"/>
  <text x="146" y="47" font-family="{FONT_SANS}" font-weight="bold" font-size="7.9" text-anchor="middle" fill="#0F223D">{c9_left_hdr}</text>

  <!-- Step A: embed_token -->
  <rect x="28" y="55" width="180" height="24" rx="4" fill="#EEF4FB" stroke="#1B4D7E" stroke-width="1.1"/>
  <text x="118" y="70" font-family="{FONT_MONO}" font-weight="bold" font-size="6.8" text-anchor="middle" fill="#0F223D">embed_token(id) -> x[128] (INT8×s)</text>
  <line x1="118" y1="79" x2="118" y2="91" stroke="#132B4C" stroke-width="1.5"/>
  <polygon points="118,94 114.5,88.5 121.5,88.5" fill="#132B4C"/>

  <!-- Step B: 4x Layer Block -->
  <rect x="20" y="95" width="252" height="162" rx="5" fill="#F1F6FA" stroke="#1B6B7A" stroke-width="1.3"/>
  <text x="146" y="109" font-family="{FONT_SANS}" font-weight="bold" font-size="7.6" text-anchor="middle" fill="#0D434F">{c9_blk_hdr}</text>

  <!-- Attention Sub-Block -->
  <rect x="28" y="116" width="166" height="22" rx="3" fill="#0F223D"/>
  <text x="111" y="130" font-family="{FONT_MONO}" font-weight="bold" font-size="6.3" text-anchor="middle" fill="#BAE6FD">{c9_att_lbl}</text>

  <!-- KV-Cache Side Box -->
  <rect x="202" y="116" width="64" height="54" rx="3.5" fill="#FFF3DC" stroke="#D97724" stroke-width="1.2"/>
  <text x="234" y="129" font-family="{FONT_MONO}" font-weight="bold" font-size="6.5" text-anchor="middle" fill="#7C2D12">KV-Cache</text>
  <text x="234" y="141" font-family="{FONT_MONO}" font-size="5.9" text-anchor="middle" fill="#9A3412">[4×96×128]</text>
  <text x="234" y="152" font-family="{FONT_MONO}" font-size="5.8" text-anchor="middle" fill="#7C2D12">0..=pos</text>
  <text x="234" y="163" font-family="{FONT_MONO}" font-weight="bold" font-size="5.8" text-anchor="middle" fill="#B45309">384 KiB</text>
  <line x1="194" y1="127" x2="202" y2="127" stroke="#D97724" stroke-width="1.3"/>
  <line x1="202" y1="154" x2="194" y2="154" stroke="#D97724" stroke-width="1.3"/>

  <line x1="111" y1="138" x2="111" y2="145" stroke="#132B4C" stroke-width="1.3"/>
  <rect x="28" y="145" width="166" height="24" rx="3" fill="#1B6B7A"/>
  <text x="111" y="160" font-family="{FONT_MONO}" font-weight="bold" font-size="6.1" text-anchor="middle" fill="#FFFFFF">{c9_mha_lbl}</text>

  <line x1="111" y1="169" x2="111" y2="177" stroke="#132B4C" stroke-width="1.3"/>
  <rect x="57" y="177" width="108" height="16" rx="8" fill="#FCE3B4" stroke="#D97724" stroke-width="1.0"/>
  <text x="111" y="188" font-family="{FONT_MONO}" font-weight="bold" font-size="6.1" text-anchor="middle" fill="#7C2D12">x += xb2 ({c9_res_lbl})</text>

  <!-- SwiGLU Sub-Block -->
  <line x1="111" y1="193" x2="111" y2="202" stroke="#132B4C" stroke-width="1.3"/>
  <rect x="28" y="202" width="224" height="24" rx="3" fill="#132B4C"/>
  <text x="140" y="217" font-family="{FONT_MONO}" font-weight="bold" font-size="6.3" text-anchor="middle" fill="#FDE68A">{c9_ffn_lbl}</text>

  <line x1="111" y1="226" x2="111" y2="234" stroke="#132B4C" stroke-width="1.3"/>
  <rect x="57" y="234" width="108" height="16" rx="8" fill="#FCE3B4" stroke="#D97724" stroke-width="1.0"/>
  <text x="111" y="245" font-family="{FONT_MONO}" font-weight="bold" font-size="6.1" text-anchor="middle" fill="#7C2D12">x += xb2 ({c9_res_lbl})</text>

  <!-- Step C: Final RMSNorm & Tied Logits -->
  <line x1="118" y1="257" x2="118" y2="269" stroke="#132B4C" stroke-width="1.5"/>
  <polygon points="118,272 114.5,266.5 121.5,266.5" fill="#132B4C"/>
  <rect x="20" y="273" width="252" height="26" rx="4" fill="#0F223D" stroke="#D97724" stroke-width="1.3"/>
  <text x="146" y="289" font-family="{FONT_MONO}" font-weight="bold" font-size="6.5" text-anchor="middle" fill="#FDE68A">{c9_cls_lbl}</text>

  <!-- Right-Top Panel: Host Training & INT8 Export -->
  <rect x="290" y="32" width="238" height="114" rx="5" fill="#FDF9F1" stroke="#D9A760" stroke-width="1.2"/>
  <text x="409" y="47" font-family="{FONT_SANS}" font-weight="bold" font-size="7.7" text-anchor="middle" fill="#783607">{c9_rt_hdr}</text>
  <rect x="300" y="56" width="218" height="22" rx="3" fill="#FFFFFF" stroke="#CBD5E1" stroke-width="0.9"/>
  <text x="409" y="70" font-family="{FONT_MONO}" font-size="6.3" text-anchor="middle" fill="#1E293B">{c9_rt_l1}</text>
  <rect x="300" y="84" width="218" height="22" rx="3" fill="#FFFFFF" stroke="#CBD5E1" stroke-width="0.9"/>
  <text x="409" y="98" font-family="{FONT_MONO}" font-size="6.3" text-anchor="middle" fill="#0D434F">{c9_rt_l2}</text>
  <rect x="300" y="112" width="218" height="24" rx="3" fill="#FFF3DC" stroke="#D97724" stroke-width="1.1"/>
  <text x="409" y="127" font-family="{FONT_MONO}" font-weight="bold" font-size="5.9" text-anchor="middle" fill="#7C2D12">{c9_rt_l3}</text>

  <!-- Arrow Right-Top -> Right-Bottom -->
  <line x1="409" y1="146" x2="409" y2="160" stroke="#D97724" stroke-width="1.8"/>
  <polygon points="409,164 405,157.5 413,157.5" fill="#D97724"/>

  <!-- Right-Bottom Panel: Two Pre-Trained Models on klastOS -->
  <rect x="290" y="165" width="238" height="143" rx="5" fill="#F4F9FB" stroke="#1B6B7A" stroke-width="1.2"/>
  <text x="409" y="180" font-family="{FONT_SANS}" font-weight="bold" font-size="7.7" text-anchor="middle" fill="#0F223D">{c9_rb_hdr}</text>

  <!-- App 1: Mochi Storyteller -->
  <rect x="300" y="189" width="218" height="52" rx="4" fill="#FFFFFF" stroke="#1B4D7E" stroke-width="1.1"/>
  <text x="409" y="203" font-family="{FONT_MONO}" font-weight="bold" font-size="6.9" text-anchor="middle" fill="#0F223D">mochi_stories.klastai (394 KiB)</text>
  <text x="409" y="216" font-family="{FONT_MONO}" font-weight="bold" font-size="6.4" text-anchor="middle" fill="#B45309">ai story "Mochi found a glowing"</text>
  <text x="409" y="231" font-family="{FONT_SANS}" font-size="6.7" text-anchor="middle" fill="#475569">{c9_app1_sub}</text>

  <!-- App 2: KlastScript Helper -->
  <rect x="300" y="248" width="218" height="52" rx="4" fill="#FFFFFF" stroke="#1B6B7A" stroke-width="1.2"/>
  <text x="409" y="262" font-family="{FONT_MONO}" font-weight="bold" font-size="6.9" text-anchor="middle" fill="#0D434F">klastscript_helper.klastai (394 KiB)</text>
  <text x="409" y="275" font-family="{FONT_MONO}" font-weight="bold" font-size="6.4" text-anchor="middle" fill="#0369A1">ai code "func blink"  |  Ctrl+Space</text>
  <text x="409" y="290" font-family="{FONT_SANS}" font-size="6.7" text-anchor="middle" fill="#475569">{c9_app2_sub}</text>
</svg>
"""
        save_ai_svg(f"vec_ai_ch9_nano_transformer_{lang}.svg", svg_ch9)

        # =====================================================================
        # 10. Chapter 10 (Cycle 4): Orange Pi RV2 Board, OpenSBI/U-Boot & RVV 1.0
        # =====================================================================
        c10_title = (
            "Cycle 4 — Orange Pi RV2 (SpacemiT K1) Hardware, S-Mode Boot &amp; 256-Bit RVV 1.0"
            if en
            else "Ciclul 4 — Placa Orange Pi RV2 (SpacemiT K1), Boot S-Mode și RVV 1.0 pe 256 Biți"
        )
        c10_pcb_hdr = (
            "1. Orange Pi RV2 Hardware Layout &amp; 3.3V Debug Wiring"
            if en
            else "1. Arhitectura Plăcii Orange Pi RV2 și Conectarea UART 3,3V"
        )
        c10_gpio_lbl = (
            "26-Pin 3.3V GPIO Header (I2C / SPI / PWM — GpioActor)"
            if en
            else "Conector GPIO 26 Pini 3,3V (I2C / SPI / PWM — GpioActor)"
        )
        c10_soc_sub1 = "8 × X60 RISC-V Cores (rv64gcv)" if en else "8 × Nuclee RISC-V X60 (rv64gcv)"
        c10_soc_sub2 = "256-Bit RVV 1.0 (32 × INT8)" if en else "RVV 1.0 256-Bit (32 × INT8)"
        c10_uart_hdr = (
            "3-Pin Debug UART0 (115200 8N1)"
            if en
            else "UART0 Debug 3 Pini (115200 8N1)"
        )
        c10_uart_warn = (
            "3.3V TTL ONLY — Cross TX ↔ RX (Never connect 5V!)"
            if en
            else "DOAR 3,3V TTL — Încrucișează TX ↔ RX (Fără 5V!)"
        )
        c10_sd_lbl = (
            "microSD (FAT32): boot.scr + klastos-rv2.bin + /models/"
            if en
            else "microSD (FAT32): boot.scr + klastos-rv2.bin + /models/"
        )
        c10_usbc_lbl = "USB-C 5V/3A" if en else "USB-C 5V/3A"
        c10_hdmi_lbl = "HDMI (simplefb)"
        c10_boot_hdr = (
            "2. OpenSBI + U-Boot -> klastOS"
            if en
            else "2. Lanțul OpenSBI + U-Boot"
        )
        c10_b1_sub = "0x8000_0000 | M-mode SBI (DBCN/SRST)"
        c10_b2_sub = (
            "fatload klastos-rv2.bin + HDMI DTB"
            if en
            else "fatload klastos-rv2.bin + DTB HDMI"
        )
        c10_b3_sub = "0x8020_0000 | FS+VS=0x2200 + AiActor"
        c10_bench_hdr = (
            "3. Live 'ai bench' (385K INT8 MACs/tok)"
            if en
            else "3. Rezultat 'ai bench' (385K MAC/tok)"
        )
        c10_par_lbl = (
            "Bit-Exact INT32 Parity: PASS (6.41× Speedup!)"
            if en
            else "Paritate Exactă INT32: PASS (6,41× Mai Rapid!)"
        )

        gpio_pins_svg = []
        for col_i in range(13):
            px = 50 + col_i * 14
            gpio_pins_svg.append(
                f'<circle cx="{px}" cy="76" r="2.7" fill="#FBBF24" stroke="#78350F" stroke-width="0.6"/>'
                f'<circle cx="{px}" cy="85" r="2.7" fill="#FBBF24" stroke="#78350F" stroke-width="0.6"/>'
            )

        svg_ch10 = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 540 328" width="540" height="328">
  <rect x="1" y="1" width="538" height="326" rx="7" fill="#FFFFFF" stroke="#132B4C" stroke-width="1.4"/>
  <text x="270" y="21" font-family="{FONT_SANS}" font-weight="bold" font-size="10.0" text-anchor="middle" fill="#0F223D">{c10_title}</text>

  <!-- Left Panel: Orange Pi RV2 Board Diagram -->
  <rect x="12" y="32" width="286" height="284" rx="5" fill="#FAFBFD" stroke="#132B4C" stroke-width="1.2"/>
  <text x="155" y="47" font-family="{FONT_SANS}" font-weight="bold" font-size="7.8" text-anchor="middle" fill="#0F223D">{c10_pcb_hdr}</text>

  <!-- PCB Silhouette -->
  <rect x="24" y="56" width="262" height="210" rx="9" fill="#0F3D33" stroke="#062820" stroke-width="1.6"/>
  <!-- 4 Gold Mounting Holes -->
  <circle cx="35" cy="67" r="4.5" fill="#FAFBFD" stroke="#F59E0B" stroke-width="2.0"/>
  <circle cx="275" cy="67" r="4.5" fill="#FAFBFD" stroke="#F59E0B" stroke-width="2.0"/>
  <circle cx="35" cy="255" r="4.5" fill="#FAFBFD" stroke="#F59E0B" stroke-width="2.0"/>
  <circle cx="275" cy="255" r="4.5" fill="#FAFBFD" stroke="#F59E0B" stroke-width="2.0"/>

  <!-- 26-Pin GPIO Header along top edge -->
  <rect x="42" y="70" width="192" height="21" rx="2.5" fill="#1E293B" stroke="#94A3B8" stroke-width="0.9"/>
  {"".join(gpio_pins_svg)}
  <text x="138" y="101" font-family="{FONT_SANS}" font-weight="bold" font-size="6.3" text-anchor="middle" fill="#A7F3D0">{c10_gpio_lbl}</text>

  <!-- Left Edge Connectors: USB-C 5V & HDMI -->
  <rect x="18" y="116" width="58" height="26" rx="3" fill="#334155" stroke="#E2E8F0" stroke-width="1.1"/>
  <text x="47" y="132" font-family="{FONT_MONO}" font-weight="bold" font-size="6.3" text-anchor="middle" fill="#FDE68A">{c10_usbc_lbl}</text>

  <rect x="18" y="156" width="68" height="28" rx="3" fill="#1E293B" stroke="#38BDF8" stroke-width="1.1"/>
  <text x="52" y="173" font-family="{FONT_MONO}" font-weight="bold" font-size="6.1" text-anchor="middle" fill="#BAE6FD">{c10_hdmi_lbl}</text>

  <!-- Center SpacemiT K1 SoC + LPDDR4X -->
  <rect x="93" y="112" width="124" height="76" rx="5" fill="#0F172A" stroke="#F59E0B" stroke-width="1.5"/>
  <text x="155" y="131" font-family="{FONT_MONO}" font-weight="bold" font-size="8.6" text-anchor="middle" fill="#FDE68A">SpacemiT K1</text>
  <text x="155" y="146" font-family="{FONT_SANS}" font-weight="bold" font-size="6.3" text-anchor="middle" fill="#E2E8F0">{c10_soc_sub1}</text>
  <text x="155" y="159" font-family="{FONT_MONO}" font-weight="bold" font-size="6.0" text-anchor="middle" fill="#38BDF8">{c10_soc_sub2}</text>
  <rect x="108" y="166" width="94" height="15" rx="2.5" fill="#1E293B" stroke="#64748B" stroke-width="0.8"/>
  <text x="155" y="176" font-family="{FONT_MONO}" font-size="5.9" text-anchor="middle" fill="#CBD5E1">LPDDR4X @ 0x8000_0000</text>

  <!-- Right-Side Dedicated 3-Pin 3.3V Debug UART0 Header -->
  <rect x="224" y="114" width="54" height="74" rx="4" fill="#1E293B" stroke="#F59E0B" stroke-width="1.2"/>
  <text x="251" y="126" font-family="{FONT_MONO}" font-weight="bold" font-size="6.0" text-anchor="middle" fill="#FDE68A">UART0</text>
  <circle cx="236" cy="140" r="3.6" fill="#0F172A" stroke="#94A3B8" stroke-width="1.0"/>
  <text x="257" y="142.5" font-family="{FONT_MONO}" font-weight="bold" font-size="6.2" text-anchor="middle" fill="#E2E8F0">GND</text>
  <circle cx="236" cy="156" r="3.6" fill="#0EA5E9" stroke="#BAE6FD" stroke-width="1.0"/>
  <text x="257" y="158.5" font-family="{FONT_MONO}" font-weight="bold" font-size="6.2" text-anchor="middle" fill="#7DD3FC">RX</text>
  <circle cx="236" cy="172" r="3.6" fill="#D97724" stroke="#FDE68A" stroke-width="1.0"/>
  <text x="257" y="174.5" font-family="{FONT_MONO}" font-weight="bold" font-size="6.2" text-anchor="middle" fill="#FDBA74">TX</text>

  <!-- Bottom Edge microSD Boot Slot -->
  <rect x="44" y="202" width="222" height="44" rx="4" fill="#1E293B" stroke="#A7F3D0" stroke-width="1.1"/>
  <text x="155" y="219" font-family="{FONT_MONO}" font-weight="bold" font-size="6.9" text-anchor="middle" fill="#A7F3D0">microSD Boot Slot (MMC0)</text>
  <text x="155" y="234" font-family="{FONT_MONO}" font-size="5.9" text-anchor="middle" fill="#E2E8F0">{c10_sd_lbl}</text>

  <!-- Bottom Safety Callout Strip -->
  <rect x="20" y="273" width="270" height="35" rx="4" fill="#FFF4E0" stroke="#D97724" stroke-width="1.1"/>
  <text x="155" y="287" font-family="{FONT_MONO}" font-weight="bold" font-size="6.6" text-anchor="middle" fill="#7C2D12">{c10_uart_hdr} @ 0xD401_7000</text>
  <text x="155" y="300" font-family="{FONT_SANS}" font-weight="bold" font-size="6.3" text-anchor="middle" fill="#9A3412">{c10_uart_warn}</text>

  <!-- Right-Top Panel: OpenSBI -> U-Boot -> klastOS Boot Flow -->
  <rect x="308" y="32" width="220" height="162" rx="5" fill="#F8FAFC" stroke="#132B4C" stroke-width="1.2"/>
  <text x="418" y="47" font-family="{FONT_SANS}" font-weight="bold" font-size="7.8" text-anchor="middle" fill="#0F223D">{c10_boot_hdr}</text>

  <rect x="318" y="55" width="200" height="30" rx="4" fill="#EEF4FB" stroke="#1B4D7E" stroke-width="1.1"/>
  <text x="418" y="67" font-family="{FONT_MONO}" font-weight="bold" font-size="6.8" text-anchor="middle" fill="#0F223D">Stage 1: OpenSBI (M-Mode)</text>
  <text x="418" y="79" font-family="{FONT_MONO}" font-size="5.8" text-anchor="middle" fill="#475569">{c10_b1_sub}</text>

  <line x1="418" y1="85" x2="418" y2="95" stroke="#132B4C" stroke-width="1.4"/>
  <polygon points="418,98 414.5,92.5 421.5,92.5" fill="#132B4C"/>

  <rect x="318" y="99" width="200" height="30" rx="4" fill="#ECF6F8" stroke="#1B6B7A" stroke-width="1.1"/>
  <text x="418" y="111" font-family="{FONT_MONO}" font-weight="bold" font-size="6.8" text-anchor="middle" fill="#0D434F">Stage 2: U-Boot (boot.scr)</text>
  <text x="418" y="123" font-family="{FONT_MONO}" font-size="5.8" text-anchor="middle" fill="#334155">{c10_b2_sub}</text>

  <line x1="418" y1="129" x2="418" y2="140" stroke="#D97724" stroke-width="1.5"/>
  <polygon points="418,143 414.5,137.5 421.5,137.5" fill="#D97724"/>

  <rect x="318" y="144" width="200" height="40" rx="4" fill="#0F223D" stroke="#D97724" stroke-width="1.4"/>
  <text x="418" y="159" font-family="{FONT_MONO}" font-weight="bold" font-size="7.0" text-anchor="middle" fill="#FDE68A">Stage 3: klastos-rv2.bin (S-Mode)</text>
  <text x="418" y="174" font-family="{FONT_MONO}" font-size="5.8" text-anchor="middle" fill="#BAE6FD">{c10_b3_sub}</text>

  <!-- Right-Bottom Panel: Live RVV 1.0 Speedup -->
  <rect x="308" y="202" width="220" height="114" rx="5" fill="#FDF9F1" stroke="#D9A760" stroke-width="1.2"/>
  <text x="418" y="217" font-family="{FONT_SANS}" font-weight="bold" font-size="7.6" text-anchor="middle" fill="#783607">{c10_bench_hdr}</text>

  <!-- Scalar Bar -->
  <text x="318" y="234" font-family="{FONT_MONO}" font-weight="bold" font-size="6.1" fill="#334155">Scalar Rust (1× i8)</text>
  <rect x="318" y="238" width="146" height="14" rx="2.5" fill="#94A3B8"/>
  <text x="470" y="248" font-family="{FONT_MONO}" font-weight="bold" font-size="6.0" fill="#334155">3.03M cyc</text>

  <!-- RVV 1.0 Bar (146 / 6.41 = 23 px!) -->
  <text x="318" y="266" font-family="{FONT_MONO}" font-weight="bold" font-size="6.1" fill="#0D434F">RVV 1.0 (32× i8 vwmacc.vv)</text>
  <rect x="318" y="270" width="24" height="14" rx="2.5" fill="#D97724"/>
  <text x="348" y="280" font-family="{FONT_MONO}" font-weight="bold" font-size="6.2" fill="#9A3412">473K cyc  (2,116 tok/s)</text>

  <rect x="318" y="291" width="200" height="18" rx="3" fill="#ECFDF5" stroke="#059669" stroke-width="1.0"/>
  <text x="418" y="303" font-family="{FONT_SANS}" font-weight="bold" font-size="6.3" text-anchor="middle" fill="#065F46">{c10_par_lbl}</text>
</svg>
"""
        save_ai_svg(f"vec_ai_ch10_orangepi_rv2_board_{lang}.svg", svg_ch10)

        # =====================================================================
        # 11. Front Cover Celestial Neural & Self-Attention Constellation Overlay
        # =====================================================================
        cov_zenith_lbl = "Softmax -> Next Token" if en else "Softmax -> Token Următor"
        cov_tok_lbl = 'Token "Mochi"' if en else 'Token "Mochi"'

        # Scattered background starfield across the upper constellation dome
        bg_stars = [
            (24, 52, 1.1, "#BAE6FD", "0.55"),
            (52, 26, 1.4, "#FDE68A", "0.70"),
            (88, 22, 0.9, "#F4F7FB", "0.45"),
            (62, 86, 1.0, "#38BDF8", "0.50"),
            (30, 128, 1.3, "#FDE68A", "0.60"),
            (118, 16, 1.0, "#BAE6FD", "0.50"),
            (154, 58, 0.9, "#F4F7FB", "0.45"),
            (206, 58, 0.9, "#F4F7FB", "0.45"),
            (242, 16, 1.1, "#FDE68A", "0.60"),
            (272, 22, 0.9, "#BAE6FD", "0.50"),
            (308, 28, 1.4, "#38BDF8", "0.65"),
            (336, 54, 1.1, "#FDE68A", "0.55"),
            (298, 86, 1.0, "#BAE6FD", "0.50"),
            (330, 128, 1.2, "#38BDF8", "0.60"),
            (72, 178, 1.1, "#FDE68A", "0.55"),
            (288, 178, 1.1, "#BAE6FD", "0.55"),
            (94, 146, 0.9, "#38BDF8", "0.45"),
            (266, 146, 0.9, "#F59E0B", "0.45"),
        ]
        bg_stars_svg = "".join(
            f'<circle cx="{sx}" cy="{sy}" r="{sr}" fill="{sc}" opacity="{so}"/>'
            for sx, sy, sr, sc, so in bg_stars
        )

        # Neural constellation nodes: (x, y, core_r, halo_col, core_col, label, sublabel, lbl_dx, lbl_dy, anchor)
        c_nodes = [
            (38, 162, 3.6, "#38BDF8", "#E0F2FE", "Embed", "[128D]", 0, 14, "middle"),
            (74, 114, 4.0, "#F59E0B", "#FEF3C7", cov_tok_lbl, "#142", -8, -8, "end"),
            (286, 114, 4.0, "#38BDF8", "#E0F2FE", "INT8", "394 KiB", 8, -8, "start"),
            (322, 162, 3.6, "#F59E0B", "#FEF3C7", "RVV 1.0", "32× SIMD", 0, 14, "middle"),
            (108, 76, 4.2, "#F59E0B", "#FEF3C7", "Query", "Q", -8, -6, "end"),
            (150, 98, 3.6, "#38BDF8", "#F4F7FB", "RoPE θ", "", 0, 13, "middle"),
            (210, 98, 3.6, "#38BDF8", "#F4F7FB", "KV-Cache", "", 0, 13, "middle"),
            (252, 76, 4.2, "#F59E0B", "#FEF3C7", "SwiGLU", "FFN", 8, -6, "start"),
            (134, 44, 3.8, "#38BDF8", "#E0F2FE", "Key", "", -8, -4, "end"),
            (226, 44, 3.8, "#38BDF8", "#E0F2FE", "Value", "", 8, -4, "start"),
        ]

        # Synaptic & Self-Attention constellation edges: (n_a, n_b, color, width, opacity, dashed)
        all_pts = [(n[0], n[1]) for n in c_nodes] + [(180, 32)]  # index 10 = Zenith Star
        c_edges = [
            (0, 1, "#38BDF8", "0.9", "0.55", False),
            (0, 5, "#38BDF8", "0.75", "0.40", True),
            (1, 4, "#F59E0B", "1.35", "0.80", False),
            (1, 5, "#38BDF8", "1.0", "0.55", False),
            (3, 2, "#F59E0B", "0.9", "0.55", False),
            (3, 6, "#38BDF8", "0.75", "0.40", True),
            (2, 7, "#38BDF8", "1.25", "0.75", False),
            (2, 6, "#38BDF8", "1.0", "0.55", False),
            (4, 5, "#38BDF8", "0.9", "0.50", False),
            (5, 6, "#38BDF8", "1.0", "0.55", True),
            (6, 7, "#38BDF8", "0.9", "0.50", False),
            (4, 8, "#F59E0B", "1.4", "0.85", False),
            (5, 8, "#38BDF8", "0.95", "0.55", False),
            (6, 9, "#38BDF8", "0.95", "0.55", False),
            (7, 9, "#F59E0B", "1.3", "0.80", False),
            (4, 9, "#F59E0B", "0.75", "0.38", True),
            (8, 9, "#38BDF8", "0.9", "0.50", True),
            (8, 10, "#F59E0B", "1.6", "0.92", False),
            (9, 10, "#F59E0B", "1.6", "0.92", False),
            (5, 10, "#38BDF8", "0.9", "0.48", True),
            (6, 10, "#38BDF8", "0.9", "0.48", True),
        ]

        edges_svg = []
        for ia, ib, ecol, ew, eop, edash in c_edges:
            x1, y1 = all_pts[ia]
            x2, y2 = all_pts[ib]
            dash_attr = ' stroke-dasharray="2.5,2.5"' if edash else ""
            edges_svg.append(
                f'<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{ecol}" stroke-width="{ew}" opacity="{eop}"{dash_attr}/>'
            )

        nodes_svg = []
        for nx, ny, nr, hcol, ccol, nlbl, nsub, ldx, ldy, anc in c_nodes:
            nodes_svg.append(
                f'<circle cx="{nx}" cy="{ny}" r="{nr * 2.5:.1f}" fill="{hcol}" opacity="0.18"/>'
                f'<circle cx="{nx}" cy="{ny}" r="{nr * 1.55:.1f}" fill="{hcol}" opacity="0.38"/>'
                f'<circle cx="{nx}" cy="{ny}" r="{nr:.1f}" fill="{ccol}" stroke="{hcol}" stroke-width="0.9"/>'
                f'<text x="{nx + ldx}" y="{ny + ldy}" font-family="{FONT_MONO}" font-weight="bold" font-size="6.1" text-anchor="{anc}" fill="#E2E8F0">{esc(nlbl)}</text>'
            )
            if nsub:
                nodes_svg.append(
                    f'<text x="{nx + ldx}" y="{ny + ldy + 7.8}" font-family="{FONT_MONO}" font-size="5.3" text-anchor="{anc}" fill="{hcol}">{esc(nsub)}</text>'
                )

        svg_cover = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 360 308" width="360" height="308">
  <!-- Subtle Celestial Coordinate Orbitals -->
  <path d="M 24 176 A 164 146 0 0 1 336 176" fill="none" stroke="#1E3A5F" stroke-width="0.9" stroke-dasharray="3,4"/>
  <path d="M 62 146 A 122 104 0 0 1 298 146" fill="none" stroke="#1B4D7E" stroke-width="0.8" stroke-dasharray="2,3.5"/>

  {bg_stars_svg}

  <!-- Upward Gaze & Raised-Paw Attention Rays from Mochi toward the Neural Constellation -->
  <line x1="112" y1="194" x2="74" y2="114" stroke="#F59E0B" stroke-width="0.95" stroke-dasharray="2,3" opacity="0.62"/>
  <line x1="248" y1="194" x2="286" y2="114" stroke="#38BDF8" stroke-width="0.95" stroke-dasharray="2,3" opacity="0.62"/>
  <line x1="166" y1="146" x2="180" y2="38" stroke="#FDE68A" stroke-width="0.85" stroke-dasharray="1.8,3.2" opacity="0.50"/>
  <line x1="194" y1="146" x2="180" y2="38" stroke="#BAE6FD" stroke-width="0.85" stroke-dasharray="1.8,3.2" opacity="0.50"/>

  {"".join(edges_svg)}
  {"".join(nodes_svg)}

  <!-- Radiant Zenith Next-Token Star at (180, 32) -->
  <circle cx="180" cy="32" r="21" fill="#F59E0B" opacity="0.12"/>
  <circle cx="180" cy="32" r="13" fill="#F59E0B" opacity="0.26"/>
  <circle cx="180" cy="32" r="7.2" fill="#38BDF8" opacity="0.36"/>
  <polygon points="180,16 182.2,29.8 196,32 182.2,34.2 180,48 177.8,34.2 164,32 177.8,29.8" fill="#FEF3C7"/>
  <circle cx="180" cy="32" r="3.5" fill="#FFFFFF" stroke="#F59E0B" stroke-width="1.0"/>
  <rect x="125" y="1.5" width="110" height="11.5" rx="5.5" fill="#0F223D" stroke="#F59E0B" stroke-width="0.75" opacity="0.94"/>
  <text x="180" y="9.3" font-family="{FONT_MONO}" font-weight="bold" font-size="5.7" text-anchor="middle" fill="#FDE68A">{esc(cov_zenith_lbl)}</text>
</svg>
"""
        save_ai_svg(f"vec_ai_cover_constellation_{lang}.svg", svg_cover)


if __name__ == "__main__":
    generate_ai_svgs()
    print("[ai-svgs] Generated 24 pure-vector 300+ DPI SVG diagrams (Chapters 1-10 + Cover, EN & RO).")
