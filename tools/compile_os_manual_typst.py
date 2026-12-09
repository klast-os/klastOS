#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 KlastOS Contributors
"""
Compiles the English (`docs/os-manual/en/`) and Romanian (`docs/os-manual/ro/`)
KlastOS System Architecture & User Manual (Volume I) into Blurb-compliant
5 x 8 in (127 x 203.2 mm) Typst book manuscripts (`dist/print/build/os-manual-{en,ro}.typ`)
and inverted `#0D1117` / `#F0F6FC` dark charcoal Front Cover Typst files
(`dist/print/build/os-cover-front-{en,ro}.typ`).
"""

from __future__ import annotations

import re
import shutil
from pathlib import Path

from compile_manual_typst import escape_typst_str, md_inline_to_typst, strip_emojis

REPO_ROOT = Path(__file__).resolve().parent.parent
OS_MANUAL_DIR = REPO_ROOT / "docs" / "os-manual"
BUILD_DIR = REPO_ROOT / "dist" / "print" / "build"
TYPST_SYNTAX_DIR = REPO_ROOT / "tools" / "typst"

OS_CHAPTER_FILES = [
    "00_preface_and_history.md",
    "01_philosophy_and_architecture.md",
    "02_hardware_boot_and_install.md",
    "03_shell_and_utilities.md",
    "04_klastwm_and_graphical_apps.md",
    "05_networking_web_and_mail.md",
    "06_gpio_and_extending_klast.md",
    "07_appendix_reference.md",
]


def split_pipe_cells(row_str: str) -> list[str]:
    s_in = row_str.strip()[1:-1]
    cells: list[str] = []
    cur: list[str] = []
    in_bt = False
    in_m = False
    for idx, ch in enumerate(s_in):
        if ch == "`":
            in_bt = not in_bt
            cur.append(ch)
        elif ch == "$" and not in_bt:
            in_m = not in_m
            cur.append(ch)
        elif ch == "\\" and idx + 1 < len(s_in) and s_in[idx + 1] == "|":
            # Escaped `\|` inside Markdown table cell -> literal `|`
            continue
        elif ch == "|" and idx > 0 and s_in[idx - 1] == "\\":
            cur.append("|")
        elif ch == "|" and not in_bt and not in_m:
            cells.append("".join(cur).strip())
            cur = []
        else:
            cur.append(ch)
    cells.append("".join(cur).strip())
    return cells


def convert_os_chapters_to_typst(lang: str) -> str:
    typ_blocks: list[str] = []

    for fname in OS_CHAPTER_FILES:
        md_path = OS_MANUAL_DIR / lang / fname
        lines = md_path.read_text(encoding="utf-8").splitlines()
        i = 0
        while i < len(lines):
            line = lines[i]
            stripped = line.strip()

            if not stripped or stripped == "---":
                i += 1
                continue

            # Fenced code blocks (```rust, ```bash, ```ini, ```lua, ```text)
            if stripped.startswith("```"):
                fence_lang = stripped[3:].strip().lower()
                code_lines: list[str] = []
                i += 1
                while i < len(lines) and not lines[i].strip().startswith("```"):
                    code_lines.append(lines[i])
                    i += 1
                i += 1  # skip closing ```
                code_body = "\n".join(code_lines)
                max_line_len = max((len(cl) for cl in code_lines), default=0)

                if fence_lang in ("lua", "ks", "klastscript"):
                    tag = "ks"
                elif fence_lang in ("rust", "bash", "sh", "ini", "toml"):
                    tag = fence_lang
                else:
                    tag = "txt"

                # Detect wide/box-art ASCII architecture diagrams (`+---+` or `┌`) so they scale cleanly without wrapping
                is_ascii_diagram = tag == "txt" and (
                    max_line_len > 48
                    or "+---" in code_body
                    or "--->" in code_body
                    or "┌" in code_body
                    or "╔" in code_body
                )
                if is_ascii_diagram:
                    escaped_body = escape_typst_str(code_body)
                    typ_blocks.append(f'#ascii_diagram("{escaped_body}")\n')
                else:
                    typ_blocks.append(f"````{tag}\n{code_body}\n````\n")
                continue

            # Blockquote / Callout `> ...`
            if stripped.startswith(">"):
                q_lines: list[str] = []
                while i < len(lines) and lines[i].strip().startswith(">"):
                    q_lines.append(lines[i].strip()[1:].strip())
                    i += 1
                joined_q = " ".join(q_lines)
                m_bt = re.match(r"^\*\*([^*]+)\*\*\s*(.*)$", joined_q)
                if m_bt:
                    b_title = strip_emojis(m_bt.group(1)).rstrip(":")
                    b_rest = md_inline_to_typst(m_bt.group(2).strip())
                    typ_blocks.append(f'#tech_note("{escape_typst_str(b_title)}")[{b_rest}]\n')
                else:
                    q_typ = md_inline_to_typst(joined_q)
                    lbl = "Architectural Quote" if lang == "en" else "Reper Arhitectural"
                    typ_blocks.append(f'#tech_quote("{lbl}")[{q_typ}]\n')
                continue

            # Markdown pipe table `| ... |`
            if stripped.startswith("|") and stripped.endswith("|"):
                t_rows: list[str] = []
                while i < len(lines) and lines[i].strip().startswith("|") and lines[i].strip().endswith("|"):
                    t_rows.append(lines[i].strip())
                    i += 1
                parsed_rows: list[list[str]] = []
                for r in t_rows:
                    cells = split_pipe_cells(r)
                    if all(all(c in ":- " for c in cell) and "-" in cell for cell in cells):
                        continue
                    parsed_rows.append(cells)

                if parsed_rows:
                    ncols = len(parsed_rows[0])
                    if ncols == 2:
                        col_spec = "(34%, 66%)"
                    elif ncols == 3:
                        col_spec = "(30%, 24%, 46%)"
                    elif ncols == 4:
                        col_spec = "(26%, 22%, 22%, 30%)"
                    elif ncols == 6:
                        col_spec = "(18%, 18%, 18%, 17%, 13%, 16%)"
                    else:
                        col_spec = f"({', '.join(['1fr'] * ncols)})"
                    hdr_cells = ", ".join(f"[{md_inline_to_typst(c)}]" for c in parsed_rows[0])
                    body_cells: list[str] = []
                    for brow in parsed_rows[1:]:
                        padded = (brow + [""] * ncols)[:ncols]
                        for c in padded:
                            body_cells.append(f"[{md_inline_to_typst(c)}]")
                    body_joined = ",\n    ".join(body_cells)
                    font_sz = "7.3pt" if ncols >= 4 else "8.1pt"
                    typ_blocks.append(
                        f"#os_table(columns: {col_spec}, font_size: {font_sz}, header: ({hdr_cells},),\n    {body_joined}\n)\n"
                    )
                continue

            # Headings `#` .. `####`
            m_hd = re.match(r"^(#{1,4})\s+(.+)$", stripped)
            if m_hd:
                lvl = len(m_hd.group(1))
                raw_title = strip_emojis(m_hd.group(2))
                title_typ = md_inline_to_typst(raw_title)

                if lvl == 1:
                    typ_blocks.append(f"#pagebreak(weak: true)\n= {title_typ}\n")
                elif lvl == 2:
                    typ_blocks.append(f"== {title_typ}\n")
                else:
                    typ_blocks.append(f"=== {title_typ}\n")

                # Inject crisp high-DPI vector diagrams & real KlastOS figures at key architectural sections
                if "1.4" in raw_title:
                    cap = (
                        "Figure 1.1 — KlastOS Single-Address-Space Actor Topology & Zero-Copy IPC Bus"
                        if lang == "en"
                        else "Figura 1.1 — Topologia Actorilor KlastOS și Magistrala IPC Zero-Copy"
                    )
                    typ_blocks.append(
                        f'#os_figure("../assets/vec_os_actor_topology_{lang}.svg", width: 99%)[{escape_typst_str(cap)}]\n'
                    )
                elif "2.2" in raw_title:
                    cap = (
                        "Figure 2.1 — BCM2835/BCM2837 Physical Memory Map & Four-Stage Bare-Metal Boot Pipeline"
                        if lang == "en"
                        else "Figura 2.1 — Harta Memoriei Fizice BCM2835/BCM2837 și Fluxul de Boot în 4 Etape"
                    )
                    typ_blocks.append(
                        f'#os_figure("../assets/vec_os_boot_memory_{lang}.svg", width: 99%)[{escape_typst_str(cap)}]\n'
                    )
                elif "4.2" in raw_title:
                    cap = (
                        "Figure 4.1 — KlastWM Master-Stack Tiling (56% : 44%) Running ShellActor, KlastEdit, and KlastBrowser"
                        if lang == "en"
                        else "Figura 4.1 — KlastWM în Modul Tiling Master-Stack (56% : 44%) cu ShellActor, KlastEdit și KlastBrowser"
                    )
                    typ_blocks.append(
                        f'#os_figure("../assets/desktop_tiling.png", width: 92%)[{escape_typst_str(cap)}]\n'
                    )

                i += 1
                continue

            # Unordered list (`- ...` or `* ...`)
            if re.match(r"^[-*]\s+", stripped):
                ul_lines: list[str] = []
                while i < len(lines):
                    cur_l = lines[i]
                    cur_s = cur_l.strip()
                    if not cur_s:
                        break
                    m_ul = re.match(r"^(\s*)[-*]\s+(.+)$", cur_l)
                    if m_ul:
                        indent = "  " if len(m_ul.group(1)) >= 2 else ""
                        ul_lines.append(f"{indent}- {md_inline_to_typst(m_ul.group(2))}")
                        i += 1
                    elif cur_l.startswith("  ") and ul_lines:
                        ul_lines[-1] += " " + md_inline_to_typst(cur_s)
                        i += 1
                    else:
                        break
                typ_blocks.append("\n".join(ul_lines) + "\n")
                continue

            # Ordered list (`1. ...`)
            if re.match(r"^\d+\.\s+", stripped):
                ol_lines: list[str] = []
                while i < len(lines):
                    cur_l = lines[i]
                    cur_s = cur_l.strip()
                    if not cur_s:
                        break
                    if cur_s.startswith("```"):
                        fence_lang = cur_s[3:].strip().lower()
                        c_buf: list[str] = []
                        i += 1
                        while i < len(lines) and not lines[i].strip().startswith("```"):
                            c_buf.append(lines[i])
                            i += 1
                        i += 1
                        tag = fence_lang if fence_lang in ("ini", "bash", "rust") else "txt"
                        indented = "\n".join("  " + cl for cl in [f"````{tag}"] + c_buf + ["````"])
                        ol_lines.append(indented)
                        continue
                    m_ol = re.match(r"^(\s*)\d+\.\s+(.+)$", cur_l)
                    m_ul = re.match(r"^(\s*)[-*]\s+(.+)$", cur_l)
                    if m_ol:
                        indent = "  " if len(m_ol.group(1)) >= 2 else ""
                        ol_lines.append(f"{indent}+ {md_inline_to_typst(m_ol.group(2))}")
                        i += 1
                    elif m_ul and len(m_ul.group(1)) >= 2:
                        ol_lines.append(f"  - {md_inline_to_typst(m_ul.group(2))}")
                        i += 1
                    elif cur_l.startswith("  ") and ol_lines:
                        ol_lines[-1] += " " + md_inline_to_typst(cur_s)
                        i += 1
                    else:
                        break
                typ_blocks.append("\n".join(ol_lines) + "\n")
                continue

            # Standard paragraph
            p_lines: list[str] = [stripped]
            i += 1
            while i < len(lines):
                nxt_s = lines[i].strip()
                if (
                    not nxt_s
                    or nxt_s == "---"
                    or nxt_s.startswith(("```", "#", ">", "|"))
                    or re.match(r"^[-*]\s+", nxt_s)
                    or re.match(r"^\d+\.\s+", nxt_s)
                ):
                    break
                p_lines.append(nxt_s)
                i += 1
            typ_blocks.append(md_inline_to_typst(" ".join(p_lines)) + "\n")

    return "\n".join(typ_blocks)


def build_os_interior_typst(lang: str) -> str:
    body_markup = convert_os_chapters_to_typst(lang)
    lang_iso = "en" if lang == "en" else "ro"

    if lang == "en":
        vol_tag = "VOLUME I  •  SYSTEM ARCHITECTURE & TECHNICAL REFERENCE"
        main_title = "KlastOS"
        sub_title = "System Architecture, Installation & User Manual"
        running_title = "KlastOS: System Architecture & User Manual"
        series_badge = "KlastOS Technical Reference • v0.1.0 'Mochi'"
        toc_title = "Contents"
        notes_title = "System Engineering Notes & Register Worksheet"
        notes_hint = "Reserved engineering grid for custom Actor message protocols, GPIO pinouts, and MMIO offsets."
        colophon = """
#text(size: 11.5pt, weight: "bold")[KlastOS: System Architecture, Installation & User Manual] \\
#text(size: 8.8pt, style: "italic", fill: luma(60))[Volume I of the KlastOS Documentation Set • Release v0.1.0 "Mochi"]

#v(2.5mm)
#text(size: 8.2pt)[
  *First Print Edition* — Companion Volume to *Discovering Programming with KlastScript & Mochi* \\
  *Trim Specification:* Blurb Trade Book 5 × 8 in (127 × 203.2 mm), Asymmetric Duplex Margins \\
  *Target Architectures:* ARMv6 (`BCM2835`), AArch64 (`BCM2837`), and RISC-V (`RV64GC`)
]

#v(3mm)
#line(length: 100%, stroke: 0.5pt + luma(150))
#v(2.5mm)

#text(size: 9pt, weight: "bold")[Dual Open-Source & Open-Documentation Licensing]

#v(1.5mm)
#block(fill: luma(245), stroke: 0.5pt + luma(170), radius: 3pt, inset: 3mm, width: 100%)[
  #text(size: 8.2pt)[
    *1. Documentation, Prose & Architectural Diagrams — CC BY-SA 4.0* \\
    © 2026 KlastOS Project Contributors. All technical prose, architectural tables, and system diagrams in this volume are licensed under the *Creative Commons Attribution-ShareAlike 4.0 International License (`CC BY-SA 4.0`)*: \\
    #link("https://creativecommons.org/licenses/by-sa/4.0/")[#raw("https://creativecommons.org/licenses/by-sa/4.0/")] \\
    `CC BY-SA 4.0` is officially certified compatible with `GNU GPLv3`, allowing documentation and software sources to evolve together freely.
  ]
]

#v(1.8mm)
#block(fill: luma(245), stroke: 0.5pt + luma(170), radius: 3pt, inset: 3mm, width: 100%)[
  #text(size: 8.2pt)[
    *2. Kernel, Drivers, Shell, Services & Code Examples — GNU GPLv3* \\
    © 2026 KlastOS Project Contributors. The *KlastOS* operating system kernel, BCM283x drivers, `ShellActor`, `KlastWM`, `KlastEdit`, `KlastBrowser`, `KlastScript`, all printed Rust/KlastScript code listings, and the *Mochi* mascot software assets are free software licensed under the *GNU General Public License v3.0 or later (`GNU GPLv3`)*: \\
    #link("https://www.gnu.org/licenses/gpl-3.0.html")[#raw("https://www.gnu.org/licenses/gpl-3.0.html")]
  ]
]

#v(2.2mm)
#text(size: 8pt, fill: luma(35))[
  *Attribution & Freedom to Remix:* You are free to redistribute, print, translate, and modify both this manual and the KlastOS source tree, provided you retain attribution to the *KlastOS Project* and official mascot *Mochi* and distribute derivative works under the respective `CC BY-SA 4.0` and `GNU GPLv3+` licenses.
]
"""
    else:
        vol_tag = "VOLUMUL I  •  ARHITECTURA SISTEMULUI ȘI REFERINȚĂ TEHNICĂ"
        main_title = "KlastOS"
        sub_title = "Arhitectura Sistemului, Instalare și Manual de Utilizare"
        running_title = "KlastOS: Arhitectura Sistemului și Manual de Utilizare"
        series_badge = "KlastOS Technical Reference • v0.1.0 'Mochi'"
        toc_title = "Cuprins"
        notes_title = "Note de Inginerie de Sistem și Caiet de Registre"
        notes_hint = "Grilă tehnică rezervată pentru protocoale proprii de mesaje Actor, scheme de pini GPIO și adrese MMIO."
        colophon = """
#text(size: 11.5pt, weight: "bold")[KlastOS: Arhitectura Sistemului, Instalare și Manual de Utilizare] \\
#text(size: 8.8pt, style: "italic", fill: luma(60))[Volumul I al Colecției de Documentație KlastOS • Versiunea v0.1.0 „Mochi”]

#v(2.5mm)
#text(size: 8.2pt)[
  *Prima ediție tipărită* — Volum pereche cu *Descoperă Programarea cu KlastScript și Mochi* \\
  *Format tipar:* Blurb Trade Book 5 × 8 in (127 × 203.2 mm), Margini Oglindă Duplex \\
  *Arhitecturi țintă:* ARMv6 (`BCM2835`), AArch64 (`BCM2837`) și RISC-V (`RV64GC`)
]

#v(3mm)
#line(length: 100%, stroke: 0.5pt + luma(150))
#v(2.5mm)

#text(size: 9pt, weight: "bold")[Licențiere Deschisă Dublă — Documentație și Software Liber]

#v(1.5mm)
#block(fill: luma(245), stroke: 0.5pt + luma(170), radius: 3pt, inset: 3mm, width: 100%)[
  #text(size: 8.2pt)[
    *1. Documentație, Text Tehnic și Diagrame — CC BY-SA 4.0* \\
    © 2026 Contribuitorii Proiectului KlastOS. Întregul text tehnic, tabelele de arhitectură și diagramele din acest volum sunt licențiate sub *Creative Commons Atribuire–Distribuire în Condiții Identice 4.0 Internațional (`CC BY-SA 4.0`)*: \\
    #link("https://creativecommons.org/licenses/by-sa/4.0/")[#raw("https://creativecommons.org/licenses/by-sa/4.0/")] \\
    Licența `CC BY-SA 4.0` este compatibilă oficial cu `GNU GPLv3`.
  ]
]

#v(1.8mm)
#block(fill: luma(245), stroke: 0.5pt + luma(170), radius: 3pt, inset: 3mm, width: 100%)[
  #text(size: 8.2pt)[
    *2. Nucleu, Drivere, Shell, Servicii și Exemple de Cod — GNU GPLv3* \\
    © 2026 Contribuitorii Proiectului KlastOS. Nucleul *KlastOS*, driverele BCM283x, `ShellActor`, `KlastWM`, `KlastEdit`, `KlastBrowser`, `KlastScript`, toate listările de cod Rust/KlastScript și resursele software ale mascotei oficiale *Mochi* sunt software liber sub *GNU General Public License v3.0 sau orice versiune ulterioară (`GNU GPLv3`)*: \\
    #link("https://www.gnu.org/licenses/gpl-3.0.html")[#raw("https://www.gnu.org/licenses/gpl-3.0.html")]
  ]
]

#v(2.2mm)
#text(size: 8pt, fill: luma(35))[
  *Atribuire și Libertatea de Remixare:* Aveți libertatea deplină de a redistribui, tipări, traduce și extinde atât acest manual, cât și codul sursă KlastOS, păstrând atribuirea către *Proiectul KlastOS* și mascota oficială *Mochi* sub aceleași licențe libere (`CC BY-SA 4.0` și `GNU GPLv3+`).
]
"""

    return f"""// Auto-generated Blurb 5x8 in (127 x 203.2 mm) Volume I Technical Reference Manuscript
// Edition: {lang_iso.upper()}

#let body_font = sys.inputs.at("body_font", default: "Helvetica Neue")
#let book_title_str = "{escape_typst_str(running_title)}"

#set document(
  title: "{escape_typst_str(running_title)}",
  author: "KlastOS Project Contributors",
)

#set text(
  font: body_font,
  size: 10pt,
  fill: luma(14),
  lang: "{lang_iso}",
  hyphenate: true,
)

#set par(
  leading: 0.53em,
  spacing: 0.92em,
  justify: true,
)

#set list(indent: 2.8mm, body-indent: 1.8mm, marker: ([#text(fill: luma(35))[•]], [#text(fill: luma(80))[–]]))
#set enum(indent: 2.8mm, body-indent: 1.8mm)

#let in_main_body = state("in_main_body", false)

#set page(
  width: 127mm,
  height: 203.2mm,
  margin: (
    inside: 18mm,
    outside: 12mm,
    top: 14mm,
    bottom: 14mm,
  ),
  header-ascent: 5mm,
  footer-descent: 5mm,
  header: context {{
    if not in_main_body.get() {{
      return
    }}
    let pg = here().page()
    let chap_here = query(selector(heading.where(level: 1))).any(h => h.location().page() == pg)
    if chap_here {{
      return
    }}
    let prev_chaps = query(selector(heading.where(level: 1)).before(here()))
    let cur_chap = if prev_chaps.len() > 0 {{ prev_chaps.last().body }} else {{ [] }}

    set text(size: 7.5pt, fill: luma(95))
    if calc.even(pg) {{
      align(left)[#emph(book_title_str)]
    }} else {{
      align(right)[#strong(cur_chap)]
    }}
    v(-2.2mm)
    line(length: 100%, stroke: 0.35pt + luma(195))
  }},
  footer: context {{
    let pg = here().page()
    if pg <= 2 {{
      return
    }}
    set text(size: 8.3pt, fill: luma(65), weight: "medium")
    if calc.even(pg) {{
      align(left)[#pg]
    }} else {{
      align(right)[#pg]
    }}
  }},
)

// Monospace styling (`8.5pt` DejaVu Sans Mono per spec)
#show raw: set text(font: "DejaVu Sans Mono", size: 8.5pt)
#show raw: set raw(theme: "klast_print.tmTheme")
#show raw.where(lang: "ks"): set raw(
  syntaxes: "klastscript.sublime-syntax",
  theme: "klast_print.tmTheme",
)

#show raw.where(block: false): box.with(
  fill: luma(242),
  stroke: 0.35pt + luma(205),
  inset: (x: 1.1mm, y: 0.15mm),
  outset: (y: 0.65mm),
  radius: 1.6pt,
)

#show raw.where(block: true): it => {{
  if it.lang == "diagram" {{
    return it
  }}
  set par(justify: false, leading: 0.44em)
  block(
    width: 100%,
    fill: luma(247),
    stroke: (left: 2.1pt + luma(30), top: 0.45pt + luma(185), right: 0.45pt + luma(185), bottom: 0.45pt + luma(185)),
    radius: (right: 2.2pt, left: 0.6pt),
    inset: (x: 2.8mm, y: 2.4mm),
    breakable: true,
    [#set text(font: "DejaVu Sans Mono", size: 8.2pt, fill: luma(15)); #it],
  )
}}

#let ascii_diagram(content_str) = {{
  set par(justify: false, leading: 0.34em)
  block(
    width: 100%,
    fill: luma(248),
    stroke: 0.5pt + luma(165),
    radius: 2.2pt,
    inset: (x: 2mm, y: 2.2mm),
    above: 2.8mm,
    below: 3.2mm,
    breakable: false,
  )[
    #show raw: set text(font: "DejaVu Sans Mono", size: 4.85pt, fill: luma(15))
    #raw(content_str, block: true, lang: "diagram")
  ]
}}

// Non-hyphenated headings & outline
#show heading: set text(hyphenate: false)
#show outline.entry: set text(hyphenate: false)

#show heading.where(level: 1): it => {{
  set par(justify: false)
  v(1mm)
  block(width: 100%, breakable: false, below: 4mm)[
    #text(size: 14.5pt, weight: "bold", fill: luma(10))[#it.body]
    #v(1.6mm)
    #line(length: 100%, stroke: 1.15pt + luma(20))
  ]
}}

#show heading.where(level: 2): it => {{
  set par(justify: false)
  block(breakable: false, above: 5mm, below: 2.4mm)[
    #text(size: 11.4pt, weight: "bold", fill: luma(20))[#it.body]
  ]
}}

#show heading.where(level: 3): it => {{
  set par(justify: false)
  block(breakable: false, above: 3.8mm, below: 1.8mm)[
    #text(size: 10pt, weight: "bold", fill: luma(30))[#it.body]
  ]
}}

#let os_figure(path, width: 98%, caption_body) = {{
  block(width: 100%, breakable: false, above: 3.2mm, below: 3.8mm)[
    #align(center)[
      #box(stroke: 0.45pt + luma(175), radius: 2.2pt, clip: true, inset: 0.8mm, fill: white)[
        #image(path, width: width)
      ]
      #v(1.2mm)
      #set par(justify: false, leading: 0.43em)
      #text(size: 8.2pt, style: "italic", fill: luma(68))[#caption_body]
    ]
  ]
}}

#let tech_note(title_str, body) = {{
  block(
    width: 100%,
    fill: luma(245),
    stroke: (left: 2.3pt + luma(25), rest: 0.45pt + luma(175)),
    radius: 2.2pt,
    inset: (x: 3mm, y: 2.4mm),
    above: 3mm,
    below: 3.2mm,
    breakable: true,
  )[
    #text(size: 8.9pt, weight: "bold", fill: luma(12))[◆ #title_str]
    #v(0.9mm)
    #set text(size: 9pt, fill: luma(24))
    #body
  ]
}}

#let tech_quote(title_str, body) = {{
  block(
    width: 100%,
    fill: luma(248),
    stroke: (left: 2pt + luma(70)),
    inset: (x: 3.2mm, y: 2mm),
    above: 2.8mm,
    below: 3mm,
  )[
    #set text(size: 9.2pt, style: "italic", fill: luma(30))
    #body
  ]
}}

#let os_table(columns: (), font_size: 8.1pt, header: (), ..cells) = {{
  set text(size: font_size)
  set par(justify: false, leading: 0.39em)
  block(width: 100%, above: 2.6mm, below: 3.4mm, breakable: true)[
    #table(
      columns: columns,
      inset: (x: 1.8mm, y: 1.5mm),
      stroke: 0.4pt + luma(175),
      fill: (_, row) => if row == 0 {{ luma(230) }} else if calc.odd(row) {{ white }} else {{ luma(249) }},
      table.header(..header.map(h => strong(h))),
      ..cells,
    )
  ]
}}

#let notes_grid_page() = {{
  pagebreak()
  set par(justify: false)
  block(width: 100%)[
    #text(size: 10pt, weight: "bold", fill: luma(35))[{escape_typst_str(notes_title)}]
    #v(0.8mm)
    #text(size: 8pt, style: "italic", fill: luma(85))[{escape_typst_str(notes_hint)}]
    #v(2.5mm)
    #box(width: 100%, height: 152mm, stroke: 0.5pt + luma(160), radius: 2pt, inset: 3mm)[
      #grid(
        columns: (1fr,) * 16,
        rows: (1fr,) * 24,
        ..range(16 * 24).map(_ => align(center + horizon)[#circle(radius: 0.35pt, fill: luma(175))])
      )
    ]
  ]
}}

// ============================================================================
// PAGE 1 (RECTO): VOLUME I TITLE PAGE
// ============================================================================
#block(width: 100%, height: 100%)[
  #set par(justify: false)
  #set text(hyphenate: false)
  #align(center)[
    #v(4mm)
    #text(size: 6.7pt, weight: "bold", tracking: 0.85pt, fill: luma(75))[{escape_typst_str(vol_tag)}]
    #v(3mm)
    #line(length: 44mm, stroke: 0.6pt + luma(150))
    #v(6mm)
    #text(size: 25pt, weight: "bold", tracking: 0.6pt, fill: luma(10))[{escape_typst_str(main_title)}]
    #v(3mm)
    #text(size: 11pt, style: "italic", fill: luma(50))[{escape_typst_str(sub_title)}]
    #v(9mm)
    #image("../assets/klastos_logo_300dpi.png", width: 54mm)
    #v(1fr)
    #box(
      fill: luma(18),
      radius: 2.5pt,
      inset: (x: 4.5mm, y: 1.9mm),
    )[
      #text(size: 8.2pt, weight: "bold", tracking: 0.5pt, fill: white)[{escape_typst_str(series_badge)}]
    ]
    #v(2mm)
  ]
]

// ============================================================================
// PAGE 2 (VERSO): FORMAL COLOPHON & DUAL LICENSING (CC BY-SA 4.0 + GNU GPLv3)
// ============================================================================
#pagebreak()
#block(width: 100%, height: 100%)[
  #set par(justify: false, leading: 0.45em, spacing: 0.72em)
  #v(1fr)
  {colophon}
]

// ============================================================================
// PAGE 3+: AUTOMATIC TABLE OF CONTENTS
// ============================================================================
#pagebreak()
#block(width: 100%)[
  #set par(justify: false)
  #text(size: 14.5pt, weight: "bold")[{escape_typst_str(toc_title)}]
  #v(1.5mm)
  #line(length: 100%, stroke: 1.1pt + luma(25))
  #v(3mm)
  #set text(size: 8.9pt)
  #outline(
    title: none,
    indent: 3.8mm,
    depth: 2,
  )
]

// ============================================================================
// MAIN VOLUME CHAPTERS (PREFACE, CHAPTER 0, CHAPTERS 1-6, APPENDIX)
// ============================================================================
#pagebreak()
#in_main_body.update(true)

{body_markup}

// ============================================================================
// BLURB 5x8 SIGNATURE PADDING (ENSURE TOTAL PAGE COUNT IS DIVISIBLE BY 6)
// ============================================================================
#metadata("end-of-content") <end-of-content>
#context {{
  let cur_pg = locate(<end-of-content>).page()
  let rem = calc.rem(cur_pg, 6)
  if rem != 0 {{
    let needed = 6 - rem
    for _ in range(needed) {{
      notes_grid_page()
    }}
  }}
}}
"""


def build_os_front_cover_typst(lang: str) -> str:
    """Generates the matching Volume I inverted Dark Charcoal (`#0D1117`) Front Cover with
    crisp `#F0F6FC` Mochi contour and 0.125 in (3.175 mm) full bleed (`133.35 x 209.55 mm`)."""
    if lang == "en":
        kicker = "KLASTOS COMPUTING SERIES  •  VOLUME I"
        subtitle = "System Architecture, Installation\n& User Manual"
    else:
        kicker = "SERIA KLASTOS  •  VOLUMUL I"
        subtitle = "Arhitectura Sistemului, Instalare\nși Manual de Utilizare"

    lang_iso = "en" if lang == "en" else "ro"
    sub_typ = escape_typst_str(subtitle).replace("\\n", " \\ ")

    return f"""// Auto-generated Volume I Inverted Dark Charcoal (#0D1117) Front Cover w/ 0.125" Bleed
// Canvas: 133.35 mm x 209.55 mm (5.25 in x 8.25 in = 1575 x 2475 px @ 300 DPI)

#let body_font = sys.inputs.at("body_font", default: "Helvetica Neue")
#let bg_charcoal = rgb("#0D1117")
#let fg_crisp    = rgb("#F0F6FC")
#let fg_muted    = rgb("#9CA8B8")
#let rule_subtle = rgb("#3B4654")

#set page(
  width: 133.35mm,
  height: 209.55mm,
  margin: 12.7mm, // 3.175mm bleed + 9.525mm (>0.25in) safe zone on all 4 edges
  fill: bg_charcoal,
)

#set text(
  font: body_font,
  fill: fg_crisp,
  lang: "{lang_iso}",
)

// Exact matching double-frame geometry pairing with Volume II's white cover
#box(
  width: 100%,
  height: 100%,
  stroke: 1.4pt + fg_crisp,
  inset: 1.6mm,
)[
  #box(
    width: 100%,
    height: 100%,
    stroke: 0.45pt + rule_subtle,
    inset: (x: 6.5mm, y: 7.5mm),
  )[
    #align(center)[
      #text(size: 7.4pt, weight: "bold", tracking: 1.3pt, fill: fg_muted)[{escape_typst_str(kicker)}]
      #v(3.5mm)
      #line(length: 36mm, stroke: 0.7pt + rule_subtle)
      #v(6mm)

      #set par(justify: false, leading: 0.34em)
      #text(size: 27pt, weight: "bold", tracking: 0.8pt, fill: fg_crisp)[KlastOS]

      #v(4.2mm)
      #set par(leading: 0.46em)
      #text(size: 10.5pt, style: "italic", fill: rgb("#C9D1D9"))[
        {sub_typ}
      ]

      #v(1fr)
      #image("../assets/klastos_logo_300dpi_darkcover.png", width: 64mm)
      #v(1fr)

      #line(length: 62mm, stroke: 0.45pt + rule_subtle)
      #v(3.5mm)
      #box(
        fill: fg_crisp,
        radius: 2.5pt,
        inset: (x: 4.5mm, y: 2.1mm),
      )[
        #text(size: 7.9pt, weight: "bold", tracking: 0.5pt, fill: bg_charcoal)[KlastOS Technical Reference • v0.1.0 'Mochi']
      ]
      #v(2.2mm)
      #text(size: 7pt, fill: fg_muted)[CC BY-SA 4.0  •  GNU GPLv3  •  ARMv6 / AArch64 / RISC-V]
    ]
  ]
]
"""


def main() -> None:
    BUILD_DIR.mkdir(parents=True, exist_ok=True)
    for syn_name in ("klastscript.sublime-syntax", "klast_print.tmTheme"):
        shutil.copyfile(TYPST_SYNTAX_DIR / syn_name, BUILD_DIR / syn_name)

    for lang in ("en", "ro"):
        int_typ = build_os_interior_typst(lang)
        cov_typ = build_os_front_cover_typst(lang)

        int_path = BUILD_DIR / f"os-manual-{lang}.typ"
        cov_path = BUILD_DIR / f"os-cover-front-{lang}.typ"
        int_path.write_text(int_typ, encoding="utf-8")
        cov_path.write_text(cov_typ, encoding="utf-8")
        print(f"[os-typst-gen] Wrote {int_path.relative_to(REPO_ROOT)} and {cov_path.relative_to(REPO_ROOT)}")


if __name__ == "__main__":
    main()
