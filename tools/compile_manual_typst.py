#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 KlastOS Contributors
"""
Compiles the standalone English (`docs/manual/en/`) and Romanian (`docs/manual/ro/`)
KlastScript textbook sources into Blurb-compliant 5 x 8 in (127 x 203.2 mm) Typst
book manuscripts (`dist/print/build/manual-{en,ro}.typ`) and full-bleed Front Cover
Typst files (`dist/print/build/cover-front-{en,ro}.typ`).
"""

from __future__ import annotations

import re
import shutil
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
MANUAL_DIR = REPO_ROOT / "docs" / "manual"
BUILD_DIR = REPO_ROOT / "dist" / "print" / "build"
ASSETS_DIR = REPO_ROOT / "dist" / "print" / "assets"
TYPST_SYNTAX_DIR = REPO_ROOT / "tools" / "typst"

CHAPTER_FILES = [
    "01_story_and_basics.md",
    "02_logic_functions_lists.md",
    "03_math_and_geometry.md",
]

# Strip decorative emojis from print prose/headings so Typst never warns about missing color-emoji glyphs
EMOJI_STRIP_RE = re.compile(
    r"[\U0001F000-\U0001FAFF\u2600-\u27BF\uFE0F\u200D]"
)


def strip_emojis(text: str) -> str:
    cleaned = EMOJI_STRIP_RE.sub("", text)
    return re.sub(r"  +", " ", cleaned).strip()


def escape_typst_str(s: str) -> str:
    return s.replace("\\", "\\\\").replace('"', '\\"')


def md_inline_to_typst(text: str) -> str:
    """Converts Markdown inline formatting (`**bold**`, `*italic*`, `` `code` ``, `[lbl](url)`, `$math$`)
    into safe Typst markup."""
    s = text.replace("&nbsp;", " ")
    s = EMOJI_STRIP_RE.sub("", s)

    # Tokenize protected spans first: inline code `` `...` `` and inline math `$...$`
    tokens: list[str] = []

    def stash(val: str) -> str:
        idx = len(tokens)
        tokens.append(val)
        return f"\x00TOK{idx}\x00"

    # 1. Inline code `` `...` `` -> `#raw("...")`
    def repl_code(m: re.Match[str]) -> str:
        inner = m.group(1)
        return stash(f'#raw("{escape_typst_str(inner)}")')

    s = re.sub(r"`([^`]+)`", repl_code, s)

    # 2. Inline LaTeX-ish math `$...$` -> readable Typst math/inline notation
    def repl_math(m: re.Match[str]) -> str:
        expr = m.group(1).strip()
        # Convert common textbook LaTeX macros used in Chapters 5, 8, 9, 10 & Appendix
        expr_map = {
            r"\triangle ABC": "triangle A B C",
            r"|n|": "abs(n)",
            r"\lfloor\sqrt{n}\rfloor": "floor(sqrt(n))",
            r"\sqrt{(x_2-x_1)^2 + (y_2-y_1)^2}": "sqrt((x_2 - x_1)^2 + (y_2 - y_1)^2)",
            r"\sqrt{(x_2 - x_1)^2 + (y_2 - y_1)^2}": "sqrt((x_2 - x_1)^2 + (y_2 - y_1)^2)",
            r"\sqrt{3}": "sqrt(3)",
            r"a^2 + b^2 = c^2": "a^2 + b^2 = c^2",
            r"P = 2 \times (L + l)": "P = 2 times (L + l)",
            r"(c \times 9) / 5 + 32": "(c times 9) / 5 + 32",
            r"2^7 = 128 > 100": "2^7 = 128 > 100",
            r"90^\circ": "90 degree",
            r"1 \times 1": "1 times 1",
            r"30^2 + 40^2 = 900 + 1600 = 2500 = 50^2": "30^2 + 40^2 = 900 + 1600 = 2500 = 50^2",
            r"\frac{40 \times 30}{2} = \mathbf{600}": "(40 times 30) / 2 = bold(600)",
            r"\frac{40 \times 30}{2} = 600": "(40 times 30) / 2 = 600",
            r"2 \times (\text{width} + \text{height})": '2 times ("width" + "height")',
            r"2 \times (\text{latime} + \text{inaltime})": '2 times ("lățime" + "înălțime")',
            r"\text{width} \times \text{height}": '"width" times "height"',
            r"\text{latime} \times \text{inaltime}": '"lățime" times "înălțime"',
            r"\pi \approx \frac{314}{100}": "pi approx 314 / 100",
            r"2\pi r \approx (628 \times r) / 100": "2 pi r approx (628 times r) / 100",
            r"\pi r^2 \approx (314 \times r \times r) / 100": "pi r^2 approx (314 times r times r) / 100",
            r"w \cdot h": "w dot h",
            r"2(w+h)": "2 (w + h)",
            r"|AB|, |BC|, |CA|": "abs(A B), abs(B C), abs(C A)",
        }
        if expr in expr_map:
            return stash(f"${expr_map[expr]}$")
        # Fallback clean conversion
        t = expr
        t = (
            t.replace(r"\rightarrow", " arrow.r ")
            .replace(r"\leftarrow", " arrow.l ")
            .replace(r"\geq", " >= ")
            .replace(r"\ge", " >= ")
            .replace(r"\leq", " <= ")
            .replace(r"\le", " <= ")
            .replace(r"\neq", " != ")
        )
        t = t.replace(r"\times", " times ").replace(r"\cdot", " dot ").replace(r"\approx", " approx ")
        t = t.replace(r"\pi", " pi ").replace(r"\triangle", " triangle ").replace(r"^\circ", " degree ")
        t = re.sub(r"\\frac\{([^{}]+)\}\{([^{}]+)\}", r"(\1) / (\2)", t)
        t = re.sub(r"\\sqrt\{([^{}]+)\}", r"sqrt(\1)", t)
        t = re.sub(r"\\text\{([^{}]+)\}", r'"\1"', t)
        t = re.sub(r"\\mathbf\{([^{}]+)\}", r"bold(\1)", t)
        t = t.replace("{", "(").replace("}", ")")
        return stash(f"${t}$")

    s = re.sub(r"\$([^$]+)\$", repl_math, s)

    # 3. Markdown links `[label](href)` -> keep readable label (and URL footnote if http/https)
    def repl_link(m: re.Match[str]) -> str:
        lbl = m.group(1)
        href = m.group(2).strip()
        lbl_typ = md_inline_to_typst(lbl)
        if href.startswith(("http://", "https://")):
            return stash(f'#link("{escape_typst_str(href)}")[{lbl_typ}]')
        return stash(lbl_typ)

    s = re.sub(r"\[([^\]]+)\]\(([^)]+)\)", repl_link, s)

    # 4. Escape Typst special characters in plain text (`#`, `@`, `<`, `>`, `\`, `$`, `*`, `_`, `~`)
    #    Wait: handle `***bold-italic***`, `**bold**`, and `*italic*` BEFORE escaping remaining `*`/`_`!
    def repl_bold_ital(m: re.Match[str]) -> str:
        return stash(f"#strong[#emph[{escape_plain_typst(m.group(1))}]]")

    def repl_bold(m: re.Match[str]) -> str:
        inner_b = re.sub(r"\*([^*\n]+)\*", repl_ital, m.group(1))
        return stash(f"#strong[{escape_plain_typst(inner_b)}]")

    def repl_ital(m: re.Match[str]) -> str:
        return stash(f"#emph[{escape_plain_typst(m.group(1))}]")

    def escape_plain_typst(p: str) -> str:
        out_chars: list[str] = []
        i = 0
        while i < len(p):
            if p[i] == "\x00":
                end = p.find("\x00", i + 1)
                if end != -1:
                    out_chars.append(p[i : end + 1])
                    i = end + 1
                    continue
            ch = p[i]
            if ch in ("\\", "#", "@", "<", ">", "$", "*", "_", "~", "["):
                out_chars.append("\\" + ch)
            elif ch == "]":
                out_chars.append("\\]")
            else:
                out_chars.append(ch)
            i += 1
        return "".join(out_chars)

    s = re.sub(r"\*\*\*([^*]+)\*\*\*", repl_bold_ital, s)
    s = re.sub(r"\*\*(.+?)\*\*", repl_bold, s)
    s = re.sub(r"\*([^*\n]+)\*", repl_ital, s)
    s = escape_plain_typst(s)

    # Unstash tokens (may be nested 2 levels deep)
    for _ in range(4):
        if "\x00TOK" not in s:
            break
        for idx, val in enumerate(tokens):
            s = s.replace(f"\x00TOK{idx}\x00", val)

    return s


def resolve_print_asset(md_img_src: str) -> str:
    """Maps Markdown image path (e.g. `../../assets/manual/ch1_history_pioneers.jpg`) to
    300 DPI monochrome/grayscale asset inside `../assets/` relative to `dist/print/build/`."""
    stem = Path(md_img_src).stem
    cand_png = ASSETS_DIR / f"{stem}.png"
    assert cand_png.is_file(), f"Missing 300 DPI print asset for {md_img_src} -> {cand_png}"
    return f"../assets/{stem}.png"


def convert_markdown_chapters_to_typst(lang: str) -> str:
    """Converts all 3 Markdown parts for `lang` ('en' or 'ro') into Typst body markup."""
    typ_blocks: list[str] = []

    for part_idx, fname in enumerate(CHAPTER_FILES, 1):
        md_path = MANUAL_DIR / lang / fname
        lines = md_path.read_text(encoding="utf-8").splitlines()

        i = 0
        while i < len(lines):
            line = lines[i]
            stripped = line.strip()

            # Skip redundant part-level H1 & bold part subtitle at lines 1..4 of each part file;
            # instead emit a clean Part Divider banner!
            if i == 0 and stripped.startswith("# "):
                i += 1
                part_sub = ""
                while i < len(lines) and (not lines[i].strip() or lines[i].strip().startswith("**Part") or lines[i].strip() == "---"):
                    if lines[i].strip().startswith("**Part"):
                        part_sub = lines[i].strip().strip("*")
                    i += 1
                if part_sub:
                    typ_blocks.append(
                        f'#pagebreak(weak: true)\n#part_banner("{escape_typst_str(strip_emojis(part_sub))}")\n'
                    )
                continue

            if not stripped or stripped == "---":
                i += 1
                continue

            # Code block ```lua ... ``` or ```text ... ```
            if stripped.startswith("```"):
                fence_lang = stripped[3:].strip()
                code_lines: list[str] = []
                i += 1
                while i < len(lines) and not lines[i].strip().startswith("```"):
                    code_lines.append(lines[i])
                    i += 1
                i += 1  # closing ```
                code_body = "\n".join(code_lines)
                max_line_len = max((len(cl) for cl in code_lines), default=0)
                tag = "ks" if fence_lang in ("lua", "ks", "klastscript") else "txt"
                is_ascii_diag = tag == "txt" and (
                    "+---" in code_body or "[ / ]" in code_body or max_line_len > 50
                )
                if is_ascii_diag:
                    typ_blocks.append(f'#ascii_diagram("{escape_typst_str(code_body)}")\n')
                else:
                    typ_blocks.append(f"````{tag}\n{code_body}\n````\n")
                continue

            # Display math `$$ ... $$`
            if stripped.startswith("$$") and stripped.endswith("$$") and len(stripped) > 4:
                inner = stripped[2:-2].strip()
                typ_math = md_inline_to_typst(f"${inner}$")
                # Promote `$...$` to display `$ ... $`
                if typ_math.startswith("$") and typ_math.endswith("$"):
                    typ_blocks.append(f"$ {typ_math[1:-1]} $\n")
                else:
                    typ_blocks.append(f"{typ_math}\n")
                i += 1
                continue

            # Image `![alt](src)` followed optionally by `*caption*`
            img_m = re.match(r"^!\[([^\]]*)\]\(([^)]+)\)$", stripped)
            if img_m:
                alt_txt, img_src = img_m.group(1), img_m.group(2)
                print_src = resolve_print_asset(img_src)
                i += 1
                cap_txt = alt_txt
                # Check if next non-empty line is `*caption*`
                j = i
                while j < len(lines) and not lines[j].strip():
                    j += 1
                if j < len(lines) and re.match(r"^\*[^*].+\*$", lines[j].strip()):
                    cap_txt = lines[j].strip()[1:-1].strip()
                    i = j + 1
                cap_typ = md_inline_to_typst(cap_txt)
                # Size boot_splash and TUI dialog screenshots slightly more compactly so pages breathe nicely
                width_pct = "78%" if "tui_dialog" in print_src or "boot_splash" in print_src else "96%"
                typ_blocks.append(f'#book_figure("{print_src}", width: {width_pct})[{cap_typ}]\n')
                continue

            # Callout / Blockquote `> ...` -> Distinct `💡 Did You Know?` vs `🛟 Safety Net` boxes
            if stripped.startswith(">"):
                q_lines: list[str] = []
                while i < len(lines) and lines[i].strip().startswith(">"):
                    q_lines.append(lines[i].strip()[1:].strip())
                    i += 1
                kind = "dyk"
                if q_lines and q_lines[0].startswith("[!"):
                    tag_u = q_lines[0].upper()
                    if "WARN" in tag_u or "IMPORTANT" in tag_u or "CAUTION" in tag_u:
                        kind = "safety"
                    else:
                        kind = "dyk"
                    q_lines = q_lines[1:]

                raw_first = q_lines[0] if q_lines else ""
                if "🛟" in raw_first or "Safety Net" in raw_first or "Plasă de siguranță" in raw_first:
                    kind = "safety"
                elif "💡" in raw_first or "Did You Know" in raw_first or "Știați că" in raw_first:
                    kind = "dyk"

                box_title_raw = ""
                if q_lines:
                    m_bt = re.match(r"^\*\*([^*]+)\*\*\s*(.*)$", q_lines[0])
                    if m_bt:
                        box_title_raw = strip_emojis(m_bt.group(1)).rstrip(":")
                        rest_first = m_bt.group(2).strip()
                        if rest_first:
                            q_lines[0] = rest_first
                        else:
                            q_lines = q_lines[1:]

                default_badge = (
                    ("Safety Net" if lang == "en" else "Plasă de siguranță")
                    if kind == "safety"
                    else ("Did You Know?" if lang == "en" else "Știați că?")
                )

                badge_label = default_badge
                topic_sub = ""
                if box_title_raw:
                    if "—" in box_title_raw:
                        left_b, right_t = box_title_raw.split("—", 1)
                        left_b = left_b.strip()
                        right_t = right_t.strip()
                        if any(
                            k in left_b
                            for k in ("Did You Know", "Știați că", "Safety Net", "Plasă de siguranță")
                        ):
                            badge_label = left_b
                            topic_sub = right_t
                        else:
                            topic_sub = box_title_raw
                    elif any(
                        k in box_title_raw
                        for k in ("Did You Know", "Știați că", "Safety Net", "Plasă de siguranță")
                    ):
                        badge_label = box_title_raw
                    else:
                        topic_sub = box_title_raw

                body_typ = md_inline_to_typst(" ".join(q_lines))
                topic_typ = md_inline_to_typst(topic_sub) if topic_sub else ""
                fn_name = "safety_net_box" if kind == "safety" else "did_you_know_box"
                typ_blocks.append(
                    f'#{fn_name}("{escape_typst_str(badge_label)}", [{topic_typ}])[{body_typ}]\n'
                )
                continue

            # Pipe Table `| ... |`
            if stripped.startswith("|") and stripped.endswith("|"):
                t_rows: list[str] = []
                while i < len(lines) and lines[i].strip().startswith("|") and lines[i].strip().endswith("|"):
                    t_rows.append(lines[i].strip())
                    i += 1
                parsed_rows: list[list[str]] = []
                for r in t_rows:
                    # Split outside backticks & `$`
                    s_in = r[1:-1]
                    cells: list[str] = []
                    cur_c: list[str] = []
                    in_bt = False
                    in_m = False
                    for ch in s_in:
                        if ch == "`":
                            in_bt = not in_bt
                            cur_c.append(ch)
                        elif ch == "$" and not in_bt:
                            in_m = not in_m
                            cur_c.append(ch)
                        elif ch == "|" and not in_bt and not in_m:
                            cells.append("".join(cur_c).strip())
                            cur_c = []
                        else:
                            cur_c.append(ch)
                    cells.append("".join(cur_c).strip())
                    # Skip separator row (`:---`)
                    if all(all(c in ":- " for c in cell) and "-" in cell for cell in cells):
                        continue
                    parsed_rows.append(cells)

                if parsed_rows:
                    ncols = len(parsed_rows[0])
                    if ncols == 2:
                        col_spec = "(38%, 62%)"
                    elif ncols == 3:
                        mid_hdr = parsed_rows[0][1].lower()
                        if "return" in mid_hdr:
                            col_spec = "(32%, 20%, 48%)"
                        else:
                            col_spec = "(26%, 30%, 44%)"
                    else:
                        col_spec = f"({', '.join(['1fr'] * ncols)})"
                    hdr_cells = ", ".join(f"[{md_inline_to_typst(c)}]" for c in parsed_rows[0])
                    body_cells_list: list[str] = []
                    for brow in parsed_rows[1:]:
                        padded = (brow + [""] * ncols)[:ncols]
                        for c in padded:
                            body_cells_list.append(f"[{md_inline_to_typst(c)}]")
                    body_joined = ",\n    ".join(body_cells_list)
                    typ_blocks.append(
                        f"#book_table(columns: {col_spec}, header: ({hdr_cells},),\n    {body_joined}\n)\n"
                    )
                continue

            # Headings `#` .. `#####`
            m_hd = re.match(r"^(#{1,5})\s+(.+)$", stripped)
            if m_hd:
                lvl = len(m_hd.group(1))
                raw_title = strip_emojis(m_hd.group(2))
                title_typ = md_inline_to_typst(raw_title)

                # Detect Challenge / Bonus Challenge sections and wrap them in a styled Challenge Banner!
                is_challenge_item = any(
                    kw in raw_title
                    for kw in (
                        "Challenge 1:",
                        "Challenge 2:",
                        "Challenge 3:",
                        "Provocarea 1:",
                        "Provocarea 2:",
                        "Provocarea 3:",
                    )
                )
                is_hint_item = raw_title.startswith(("Hint for ", "Indiciu pentru "))

                if is_challenge_item:
                    typ_blocks.append(f'#challenge_heading("{escape_typst_str(raw_title)}")\n')
                elif is_hint_item:
                    typ_blocks.append(f'#hint_heading("{escape_typst_str(raw_title)}")\n')
                elif lvl == 1:
                    typ_blocks.append(f"#pagebreak(weak: true)\n= {title_typ}\n")
                elif lvl in (2, 3):
                    typ_blocks.append(f"== {title_typ}\n")
                else:
                    typ_blocks.append(f"=== {title_typ}\n")

                # Inject companion pure-vector SVG diagrams right after key headings!
                if "3.4" in raw_title and ("Tree" in raw_title or "Arborele" in raw_title):
                    vec_cap = (
                        "Visual Diagram: The Upside-Down File System Tree on Your KlastOS microSD Card"
                        if lang == "en"
                        else "Diagramă Vizuală: Arborele Sistemului de Fișiere de pe Cardul microSD KlastOS"
                    )
                    typ_blocks.append(
                        f'#book_figure("../assets/vec_filesystem_tree_{lang}.svg", width: 98%)[{escape_typst_str(vec_cap)}]\n'
                    )
                elif "9.2" in raw_title and ("Braille" in raw_title or "geo_axes" in raw_title):
                    vec_cap = (
                        "Vector Diagram: The Cartesian Plane (X, Y), Quadrants I–IV, and Treasure Trail A → B → C"
                        if lang == "en"
                        else "Diagramă Vectorială: Planul Cartezian (X, Y), Cadranele I–IV și Traseul A → B → C"
                    )
                    typ_blocks.append(
                        f'#book_figure("../assets/vec_cartesian_plane_{lang}.svg", width: 98%)[{escape_typst_str(vec_cap)}]\n'
                    )
                elif "10.2" in raw_title and ("geo_rect" in raw_title or "geo_circle" in raw_title):
                    vec_cap = (
                        "Vector Diagram: 30–40–50 Right Triangle Proof (Left) and Concentric Circles in a 50×50 Square (Right)"
                        if lang == "en"
                        else "Diagramă Vectorială: Triunghiul Dreptunghic 30–40–50 (Stânga) și Cercuri Concentrice în Pătrat 50×50 (Dreapta)"
                    )
                    typ_blocks.append(
                        f'#book_figure("../assets/vec_shapes_plate_{lang}.svg", width: 98%)[{escape_typst_str(vec_cap)}]\n'
                    )
                elif ("Project 2:" in raw_title or "Proiectul 2:" in raw_title) and ("Constellations" in raw_title or "Constelații" in raw_title):
                    vec_cap = (
                        "Vector Diagram: Big Dipper 7-Star Coordinate Plot & Bouncing Ball Wall-Reflection Vectors"
                        if lang == "en"
                        else "Diagramă Vectorială: Cele 7 Stele din Carul Mare și Vectorii Ricoșeului Mingii din Perete"
                    )
                    typ_blocks.append(
                        f'#book_figure("../assets/vec_lab_projects_{lang}.svg", width: 98%)[{escape_typst_str(vec_cap)}]\n'
                    )
                elif ("Project 4:" in raw_title or "Proiectul 4:" in raw_title) and ("Dice" in raw_title or "zarul" in raw_title):
                    vec_cap = (
                        "Probability Pyramid: Out of 36 Two-Dice Pairs, Sum 7 Has 6 Combinations vs. Only 1 for Sum 2 or 12!"
                        if lang == "en"
                        else "Piramida Probabilităților: Din 36 de Perechi de Zaruri, Suma 7 Are 6 Combinații, față de 1 pentru 2 sau 12!"
                    )
                    typ_blocks.append(
                        f'#book_figure("../assets/vec_dice_probability_{lang}.svg", width: 98%)[{escape_typst_str(vec_cap)}]\n'
                    )

                i += 1
                continue

            # Unordered list item (`* ...` or `- ...`, possibly with nested `  1. ` or `  * `)
            if re.match(r"^[-*]\s+", stripped):
                list_lines: list[str] = []
                while i < len(lines):
                    cur_l = lines[i]
                    cur_s = cur_l.strip()
                    if not cur_s:
                        break
                    m_ul = re.match(r"^(\s*)[-*]\s+(.+)$", cur_l)
                    m_ol = re.match(r"^(\s*)\d+\.\s+(.+)$", cur_l)
                    if m_ul:
                        indent = "  " if len(m_ul.group(1)) >= 2 else ""
                        list_lines.append(f"{indent}- {md_inline_to_typst(m_ul.group(2))}")
                        i += 1
                    elif m_ol and len(m_ol.group(1)) >= 2:
                        list_lines.append(f"  + {md_inline_to_typst(m_ol.group(2))}")
                        i += 1
                    elif cur_l.startswith("  ") and list_lines:
                        list_lines[-1] += " " + md_inline_to_typst(cur_s)
                        i += 1
                    else:
                        break
                typ_blocks.append("\n".join(list_lines) + "\n")
                continue

            # Ordered list item (`1. ...`)
            if re.match(r"^\d+\.\s+", stripped):
                olist_lines: list[str] = []
                while i < len(lines):
                    cur_l = lines[i]
                    cur_s = cur_l.strip()
                    if not cur_s:
                        break
                    # Check fenced code block indented inside numbered list item (Chapter 2.3!)
                    if cur_s.startswith("```"):
                        fence_lang = cur_s[3:].strip()
                        c_buf: list[str] = []
                        i += 1
                        while i < len(lines) and not lines[i].strip().startswith("```"):
                            c_buf.append(lines[i].strip())
                            i += 1
                        i += 1
                        tag = "ks" if fence_lang in ("lua", "ks") else "txt"
                        indented_code = "\n".join("  " + cl for cl in [f"````{tag}"] + c_buf + ["````"])
                        olist_lines.append(indented_code)
                        continue
                    m_ol = re.match(r"^(\s*)\d+\.\s+(.+)$", cur_l)
                    m_ul = re.match(r"^(\s*)[-*]\s+(.+)$", cur_l)
                    if m_ol:
                        indent = "  " if len(m_ol.group(1)) >= 2 else ""
                        olist_lines.append(f"{indent}+ {md_inline_to_typst(m_ol.group(2))}")
                        i += 1
                    elif m_ul and len(m_ul.group(1)) >= 2:
                        olist_lines.append(f"  - {md_inline_to_typst(m_ul.group(2))}")
                        i += 1
                    elif cur_l.startswith("  ") and olist_lines:
                        olist_lines[-1] += " " + md_inline_to_typst(cur_s)
                        i += 1
                    else:
                        break
                typ_blocks.append("\n".join(olist_lines) + "\n")
                continue

            # Standard paragraph
            p_lines: list[str] = [stripped]
            i += 1
            while i < len(lines):
                nxt_s = lines[i].strip()
                if (
                    not nxt_s
                    or nxt_s == "---"
                    or nxt_s.startswith(("```", "#", ">", "|", "![", "$$"))
                    or re.match(r"^[-*]\s+", nxt_s)
                    or re.match(r"^\d+\.\s+", nxt_s)
                ):
                    break
                p_lines.append(nxt_s)
                i += 1
            typ_blocks.append(md_inline_to_typst(" ".join(p_lines)) + "\n")

    return "\n".join(typ_blocks)


def build_interior_typst(lang: str) -> str:
    body_content = convert_markdown_chapters_to_typst(lang)

    if lang == "en":
        book_title = "Discovering Programming with KlastScript & Mochi"
        book_subtitle = "A Hands-On Guide to Algorithms, Geometry, and Creative Coding on KlastOS"
        age_tag = "FOR YOUNG EXPLORERS AGED 9–14 • BARE-METAL RASPBERRY PI EDITION"
        toc_title = "Contents"
        edition_badge = "KlastOS Educational Edition"
        sketch_title = "Mochi's Explorer Notes & Coordinate Sketchpad"
        sketch_hint = "Use this dotted coordinate grid to sketch algorithms, variables, and (X, Y) plane shapes!"
        colophon_markup = """
#text(size: 11.5pt, weight: "bold")[Discovering Programming with KlastScript & Mochi] \\
#text(size: 9pt, style: "italic", fill: luma(60))[A Hands-On Guide to Algorithms, Geometry, and Creative Coding on KlastOS]

#v(2.5mm)
#text(size: 8.3pt)[
  *First Print Edition* — KlastOS v0.1 "Mochi" Educational Series \\
  *Print Format:* Blurb Trade Book 5 × 8 in (127 × 203.2 mm), 300 DPI Illustrated Edition \\
  *Published by:* The KlastOS Open-Source Project Contributors
]

#v(3mm)
#line(length: 100%, stroke: 0.5pt + luma(150))
#v(2.5mm)

#text(size: 9pt, weight: "bold")[Dual Open Licensing — Built to Be Shared, Printed & Remixed]

#v(1.5mm)
#block(fill: luma(245), stroke: 0.5pt + luma(170), radius: 3pt, inset: 3mm, width: 100%)[
  #text(size: 8.3pt)[
    *1. Book Text, Diagrams & Original Illustrations — CC BY-SA 4.0* \\
    © 2026 KlastOS Project Contributors. Except where otherwise noted, all instructional text, diagrams, and Mochi textbook illustrations in this volume are licensed under the *Creative Commons Attribution-ShareAlike 4.0 International License (`CC BY-SA 4.0`)*: \\
    #link("https://creativecommons.org/licenses/by-sa/4.0/")[#raw("https://creativecommons.org/licenses/by-sa/4.0/")] \\
    `CC BY-SA 4.0` is officially one-way compatible with `GNU GPLv3`, allowing seamless integration between educational documentation and free software projects.
  ]
]

#v(1.8mm)
#block(fill: luma(245), stroke: 0.5pt + luma(170), radius: 3pt, inset: 3mm, width: 100%)[
  #text(size: 8.3pt)[
    *2. Source Code, KlastScript Examples & KlastOS — GNU GPLv3* \\
    © 2026 KlastOS Project Contributors. All *KlastScript* (`.ks`) example programs printed in this book, the *KlastOS* operating system microkernel, and the official *Mochi* mascot software assets are free software licensed under the *GNU General Public License v3.0 or later (`GNU GPLv3`)*: \\
    #link("https://www.gnu.org/licenses/gpl-3.0.html")[#raw("https://www.gnu.org/licenses/gpl-3.0.html")]
  ]
]

#v(2.2mm)
#text(size: 8.1pt, fill: luma(35))[
  *Your Freedoms as a Reader, Teacher, or Student:* You are warmly encouraged to copy, print classroom handouts, translate, adapt, and remix both this textbook and every `.ks` program inside it—for school clubs, Makerspaces, or commercial editions—provided you credit the *KlastOS Project & Mochi Mascot* and share your adaptations under the same free licenses (`CC BY-SA 4.0` for text/art and `GNU GPLv3+` for code).

  #v(1.5mm)
  *Trademarks:* Raspberry Pi is a trademark of Raspberry Pi Ltd. ZX Spectrum and Commodore 64 are historical trademarks of their respective holders, referenced solely for educational computing history.
]
"""
    else:
        book_title = "Descoperă Programarea cu KlastScript și Mochi"
        book_subtitle = "Ghid practic de algoritmi, geometrie și programare creativă pe KlastOS"
        age_tag = "PENTRU TINERI EXPLORATORI (9–14 ANI) • EDIȚIA RASPBERRY PI"
        toc_title = "Cuprins"
        edition_badge = "KlastOS Educational Edition"
        sketch_title = "Jurnalul Exploratorului și Rețea de Coordonate"
        sketch_hint = "Folosește această rețea punctată pentru a schița algoritmi, variabile și figuri în planul (X, Y)!"
        colophon_markup = """
#text(size: 11.5pt, weight: "bold")[Descoperă Programarea cu KlastScript și Mochi] \\
#text(size: 9pt, style: "italic", fill: luma(60))[Ghid practic de algoritmi, geometrie și programare creativă pe KlastOS]

#v(2.5mm)
#text(size: 8.3pt)[
  *Prima ediție tipărită* — Seria Educațională KlastOS v0.1 „Mochi” \\
  *Format tipar:* Blurb Trade Book 5 × 8 in (127 × 203.2 mm), Ediție Ilustrată 300 DPI \\
  *Publicat de:* Contribuitorii Proiectului Open-Source KlastOS
]

#v(3mm)
#line(length: 100%, stroke: 0.5pt + luma(150))
#v(2.5mm)

#text(size: 9pt, weight: "bold")[Licențiere Deschisă Dublă — Creat pentru a fi Distribuit, Tipărit și Remixat]

#v(1.5mm)
#block(fill: luma(245), stroke: 0.5pt + luma(170), radius: 3pt, inset: 3mm, width: 100%)[
  #text(size: 8.3pt)[
    *1. Textul Cărții, Diagramele și Ilustrațiile — CC BY-SA 4.0* \\
    © 2026 Contribuitorii Proiectului KlastOS. Cu excepția cazurilor menționate explicit, întregul text educațional, diagramele și ilustrațiile cu Mochi din acest volum sunt distribuite sub licența *Creative Commons Atribuire–Distribuire în Condiții Identice 4.0 Internațional (`CC BY-SA 4.0`)*: \\
    #link("https://creativecommons.org/licenses/by-sa/4.0/")[#raw("https://creativecommons.org/licenses/by-sa/4.0/")] \\
    Licența `CC BY-SA 4.0` a fost aleasă special pentru compatibilitatea sa oficială cu `GNU GPLv3`.
  ]
]

#v(1.8mm)
#block(fill: luma(245), stroke: 0.5pt + luma(170), radius: 3pt, inset: 3mm, width: 100%)[
  #text(size: 8.3pt)[
    *2. Codul Sursă, Programele KlastScript și KlastOS — GNU GPLv3* \\
    © 2026 Contribuitorii Proiectului KlastOS. Toate programele exemplu *KlastScript* (`.ks`) tipărite în această carte, sistemul de operare *KlastOS* și resursele software ale mascotei oficiale *Mochi* sunt software liber, licențiat sub *GNU General Public License v3.0 sau orice versiune ulterioară (`GNU GPLv3`)*: \\
    #link("https://www.gnu.org/licenses/gpl-3.0.html")[#raw("https://www.gnu.org/licenses/gpl-3.0.html")]
  ]
]

#v(2.2mm)
#text(size: 8.1pt, fill: luma(35))[
  *Libertățile tale ca cititor, profesor sau elev:* Ești încurajat cu căldură să copiezi, să tipărești fișe pentru clasă sau cercuri de informatică, să traduci, să adaptezi și să remixezi atât acest manual, cât și toate programele `.ks` din el, cu condiția menționării *Proiectului KlastOS și a mascotei Mochi* și a păstrării acelorași licențe libere (`CC BY-SA 4.0` pentru text/ilustrații și `GNU GPLv3+` pentru cod).

  #v(1.5mm)
  *Mărci comerciale:* Raspberry Pi este marcă înregistrată a Raspberry Pi Ltd. ZX Spectrum, Commodore 64 și HC-85/HC-90 sunt menționate exclusiv în scop istoric și educațional.
]
"""

    lang_iso = "en" if lang == "en" else "ro"

    template = f"""// Auto-generated Blurb 5x8 in (127 x 203.2 mm) Print-Ready Typst Book Manuscript
// Edition: {lang_iso.upper()}

#let body_font = sys.inputs.at("body_font", default: "Helvetica Neue")
#let emoji_font = sys.inputs.at("emoji_font", default: "Apple Color Emoji")
#let use_native_emoji = sys.inputs.at("has_emoji", default: "1") == "1"
#let book_title_str = "{escape_typst_str(book_title)}"

#set document(
  title: "{escape_typst_str(book_title)}",
  author: "KlastOS Project Contributors",
)

#set text(
  font: if use_native_emoji {{ (body_font, emoji_font) }} else {{ body_font }},
  size: 10.5pt,
  fill: luma(14),
  lang: "{lang_iso}",
  hyphenate: true,
)

#set par(
  leading: 0.56em,
  spacing: 1.0em,
  justify: true,
)

#set list(indent: 3mm, body-indent: 2mm, marker: ([#text(fill: luma(40))[•]], [#text(fill: luma(80))[◦]]))
#set enum(indent: 3mm, body-indent: 2mm)

// State tracking whether we have entered the main chapters (enables running headers/footers)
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
    // Suppress running header on pages where a new Level-1 Chapter opens
    let chap_here = query(selector(heading.where(level: 1))).any(h => h.location().page() == pg)
    if chap_here {{
      return
    }}
    let prev_chaps = query(selector(heading.where(level: 1)).before(here()))
    let cur_chap = if prev_chaps.len() > 0 {{ prev_chaps.last().body }} else {{ [] }}

    set text(size: 7.8pt, fill: luma(95))
    if calc.even(pg) {{
      grid(
        columns: (1fr,),
        align(left)[#emph(book_title_str)],
      )
    }} else {{
      grid(
        columns: (1fr,),
        align(right)[#strong(cur_chap)],
      )
    }}
    v(-2.2mm)
    line(length: 100%, stroke: 0.35pt + luma(195))
  }},
  footer: context {{
    let pg = here().page()
    if pg <= 2 {{
      return
    }}
    set text(size: 8.5pt, fill: luma(70), weight: "medium")
    if calc.even(pg) {{
      align(left)[#pg]
    }} else {{
      align(right)[#pg]
    }}
  }},
)

// Custom KlastScript syntax highlighting for `.ks` raw blocks
#show raw: set text(font: "DejaVu Sans Mono", size: 8.8pt)

#show raw.where(lang: "ks"): set raw(
  syntaxes: "klastscript.sublime-syntax",
  theme: "klast_print.tmTheme",
)

#show raw.where(block: false): box.with(
  fill: luma(242),
  stroke: 0.35pt + luma(205),
  inset: (x: 1.2mm, y: 0.2mm),
  outset: (y: 0.7mm),
  radius: 1.8pt,
)

#show raw.where(block: true): it => {{
  if it.lang == "diagram" {{
    return it
  }}
  set par(justify: false, leading: 0.46em)
  block(
    width: 100%,
    fill: luma(247),
    stroke: (left: 2.2pt + rgb("#2F7D80"), top: 0.45pt + luma(185), right: 0.45pt + luma(185), bottom: 0.45pt + luma(185)),
    radius: (right: 2.5pt, left: 0.8pt),
    inset: (x: 3mm, y: 2.6mm),
    breakable: true,
    [#set text(font: "DejaVu Sans Mono", size: 8.6pt, fill: luma(16)); #it],
  )
}}

#let ascii_diagram(content_str) = {{
  set par(justify: false, leading: 0.36em)
  block(
    width: 100%,
    fill: rgb("#FBF7EE"),
    stroke: 0.6pt + rgb("#D9B88C"),
    radius: 3pt,
    inset: (x: 2.2mm, y: 2.4mm),
    above: 3mm,
    below: 3.4mm,
    breakable: false,
  )[
    #show raw: set text(font: "DejaVu Sans Mono", size: 5.3pt, fill: rgb("#231C18"))
    #raw(content_str, block: true, lang: "diagram")
  ]
}}

// Heading hierarchy (never hyphenate display titles or TOC entries)
#show heading: set text(hyphenate: false)
#show outline.entry: set text(hyphenate: false)

// Every Chapter (Level 1) explicitly starts at the very top of a fresh page!
#show heading.where(level: 1): it => {{
  pagebreak(weak: true)
  set par(justify: false)
  block(width: 100%, breakable: false, above: 0mm, below: 4.5mm)[
    #text(size: 15.5pt, weight: "bold", fill: rgb("#231C18"))[#it.body]
    #v(1.8mm)
    #line(length: 100%, stroke: 1.4pt + rgb("#D8654F"))
  ]
}}

#show heading.where(level: 2): it => {{
  set par(justify: false)
  block(breakable: false, above: 5.5mm, below: 2.6mm)[
    #text(size: 12pt, weight: "bold", fill: luma(20))[#it.body]
  ]
}}

#show heading.where(level: 3): it => {{
  set par(justify: false)
  block(breakable: false, above: 4.2mm, below: 2mm)[
    #text(size: 10.6pt, weight: "bold", fill: luma(30))[#it.body]
  ]
}}

// Helper macros for Part Banners, Figures, Tables, and Callout Boxes
#let part_banner(label_str) = {{
  block(
    width: 100%,
    fill: rgb("#FDF3DF"),
    stroke: 0.8pt + rgb("#D99B38"),
    radius: 4pt,
    inset: (x: 3.5mm, y: 2.4mm),
    above: 0mm,
    below: 3.8mm,
    breakable: false,
  )[
    #align(center)[#text(size: 8.8pt, weight: "bold", tracking: 0.4pt, fill: rgb("#6B370A"))[#upper(label_str)]]
  ]
}}

#let book_figure(path, width: 95%, caption_body) = {{
  block(width: 100%, breakable: false, above: 3.5mm, below: 4mm)[
    #align(center)[
      #box(stroke: 0.5pt + rgb("#D2C4AE"), radius: 3pt, clip: true, inset: 1mm, fill: white)[
        #image(path, width: width)
      ]
      #v(1.4mm)
      #set par(justify: false, leading: 0.45em)
      #text(size: 8.5pt, style: "italic", fill: luma(65))[#caption_body]
    ]
  ]
}}

// Distinct, Eye-Catching Callout Box 1: 💡 Did You Know? / 💡 Știați că? (Warm Amber & Honey Cream)
#let did_you_know_box(badge_str, topic_body, body) = {{
  let icon_el = if use_native_emoji {{
    text(font: (emoji_font, body_font), size: 9.2pt)[💡]
  }} else {{
    box(baseline: 15%, circle(radius: 3.2pt, fill: rgb("#E5A446"), stroke: 0.5pt + rgb("#8A450D")))
  }}
  block(
    width: 100%,
    fill: rgb("#FDF6E7"),
    stroke: (
      left: 3.2pt + rgb("#D97724"),
      top: 0.65pt + rgb("#E6BE86"),
      right: 0.65pt + rgb("#E6BE86"),
      bottom: 0.65pt + rgb("#E6BE86"),
    ),
    radius: 4.5pt,
    inset: (x: 3.4mm, y: 2.8mm),
    above: 3.6mm,
    below: 3.8mm,
    breakable: false,
  )[
    #set par(justify: false)
    #box(
      fill: rgb("#FCE3B4"),
      stroke: 0.6pt + rgb("#D97724"),
      radius: 10pt,
      inset: (x: 2.5mm, y: 0.9mm),
    )[
      #icon_el #h(0.8mm) #text(size: 8.6pt, weight: "bold", fill: rgb("#783607"))[#badge_str]
    ]
    #if topic_body != [] {{
      h(1.6mm)
      text(size: 9.1pt, weight: "bold", fill: rgb("#632E08"))[#topic_body]
    }}
    #v(1.4mm)
    #set par(justify: true, leading: 0.5em)
    #set text(size: 9.4pt, fill: rgb("#2B2118"))
    #body
  ]
}}

// Distinct, Eye-Catching Callout Box 2: 🛟 Safety Net / 🛟 Plasă de siguranță (Calm Teal & Soft Seafoam)
#let safety_net_box(badge_str, topic_body, body) = {{
  let icon_el = if use_native_emoji {{
    text(font: (emoji_font, body_font), size: 9.2pt)[🛟]
  }} else {{
    box(baseline: 15%, circle(radius: 3.2pt, fill: rgb("#D8654F"), stroke: 0.6pt + rgb("#1F7A7E")))
  }}
  block(
    width: 100%,
    fill: rgb("#ECF7F7"),
    stroke: (
      left: 3.2pt + rgb("#1F7A7E"),
      top: 0.65pt + rgb("#8AC3C5"),
      right: 0.65pt + rgb("#8AC3C5"),
      bottom: 0.65pt + rgb("#8AC3C5"),
    ),
    radius: 4.5pt,
    inset: (x: 3.4mm, y: 2.8mm),
    above: 3.6mm,
    below: 3.8mm,
    breakable: false,
  )[
    #set par(justify: false)
    #box(
      fill: rgb("#CFECEC"),
      stroke: 0.6pt + rgb("#1F7A7E"),
      radius: 10pt,
      inset: (x: 2.5mm, y: 0.9mm),
    )[
      #icon_el #h(0.8mm) #text(size: 8.6pt, weight: "bold", fill: rgb("#0E4A4D"))[#badge_str]
    ]
    #if topic_body != [] {{
      h(1.6mm)
      text(size: 9.1pt, weight: "bold", fill: rgb("#114B4E"))[#topic_body]
    }}
    #v(1.4mm)
    #set par(justify: true, leading: 0.5em)
    #set text(size: 9.4pt, fill: rgb("#182829"))
    #body
  ]
}}

#let challenge_heading(title_str) = {{
  block(
    width: 100%,
    fill: rgb("#2F7D80"),
    radius: 3pt,
    inset: (x: 3.2mm, y: 2mm),
    above: 4.5mm,
    below: 2.5mm,
    breakable: false,
  )[
    #text(size: 9.8pt, weight: "bold", fill: rgb("#FFFDF8"))[★ #title_str]
  ]
}}

#let hint_heading(title_str) = {{
  block(breakable: false, above: 2.8mm, below: 1.5mm)[
    #text(size: 9.3pt, weight: "bold", style: "italic", fill: luma(55))[▸ #title_str]
  ]
}}

#let book_table(columns: (), header: (), ..cells) = {{
  set text(size: 8.4pt)
  show raw: set text(font: "DejaVu Sans Mono", size: 7.7pt)
  set par(justify: false, leading: 0.42em)
  block(width: 100%, above: 3mm, below: 3.8mm, breakable: true)[
    #table(
      columns: columns,
      inset: (x: 2.1mm, y: 1.7mm),
      stroke: 0.4pt + luma(175),
      fill: (_, row) => if row == 0 {{ luma(232) }} else if calc.odd(row) {{ white }} else {{ luma(249) }},
      table.header(..header.map(h => strong(h))),
      ..cells,
    )
  ]
}}

#let sketchpad_page() = {{
  pagebreak()
  set par(justify: false)
  block(width: 100%)[
    #text(size: 10.5pt, weight: "bold", fill: luma(35))[{escape_typst_str(sketch_title)}]
    #v(0.8mm)
    #text(size: 8.3pt, style: "italic", fill: luma(85))[{escape_typst_str(sketch_hint)}]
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
// PAGE 1 (RECTO): TITLE PAGE
// ============================================================================
#block(width: 100%, height: 100%)[
  #set par(justify: false)
  #set text(hyphenate: false)
  #align(center)[
    #v(4mm)
    #text(size: 6.1pt, weight: "bold", tracking: 0.65pt, fill: rgb("#2F7D80"))[{escape_typst_str(age_tag)}]
    #v(3mm)
    #line(length: 44mm, stroke: 0.9pt + rgb("#E5A446"))
    #v(5mm)
    #text(size: 19pt, weight: "bold", fill: rgb("#231C18"))[{escape_typst_str(book_title)}]
    #v(3.5mm)
    #text(size: 10.5pt, style: "italic", fill: rgb("#5C4A3E"))[{escape_typst_str(book_subtitle)}]
    #v(8mm)
    #image("../assets/klastos_logo_300dpi.png", width: 54mm)
    #v(1fr)
    #box(
      stroke: 0.9pt + rgb("#D8654F"),
      radius: 12pt,
      inset: (x: 4.5mm, y: 1.8mm),
      fill: rgb("#FDF3DF"),
    )[
      #text(size: 8.5pt, weight: "bold", tracking: 0.5pt, fill: rgb("#7C311F"))[{escape_typst_str(edition_badge)}]
    ]
    #v(2mm)
  ]
]

// ============================================================================
// PAGE 2 (VERSO): FORMAL COLOPHON & DUAL LICENSING (CC BY-SA 4.0 + GNU GPLv3)
// ============================================================================
#pagebreak()
#block(width: 100%, height: 100%)[
  #set par(justify: false, leading: 0.46em, spacing: 0.75em)
  #v(1fr)
  {colophon_markup}
]

// ============================================================================
// PAGE 3+: AUTOMATIC TABLE OF CONTENTS
// ============================================================================
#pagebreak()
#block(width: 100%)[
  #set par(justify: false)
  #text(size: 15pt, weight: "bold")[{escape_typst_str(toc_title)}]
  #v(1.5mm)
  #line(length: 100%, stroke: 1.1pt + luma(25))
  #v(3mm)
  #set text(size: 9.3pt)
  #outline(
    title: none,
    indent: 4mm,
    depth: 2,
  )
]

// ============================================================================
// MAIN BOOK CHAPTERS (START ON FRESH PAGE WITH RUNNING HEADERS ENABLED)
// ============================================================================
#pagebreak()
#in_main_body.update(true)

{body_content}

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
      sketchpad_page()
    }}
  }}
}}
"""
    return template


def build_front_cover_typst(lang: str) -> str:
    """Generates a warm, welcoming, kid-friendly Light Front Cover matching the book's
    interior watercolor-and-ink palette (warm cream `#FBF5E8`, soft amber `#E5A446`,
    coral/terracotta `#D8654F`, calm teal `#2F7D80`, and warm charcoal ink `#231C18`)
    with Blurb 0.125 in (3.175 mm) bleed on all four edges:
      Trim  : 127.00 x 203.20 mm (5.00 x 8.00 in)
      Bleed :   3.175 mm (0.125 in) on top, bottom, left, right
      Total : 133.35 x 209.55 mm (5.25 x 8.25 in -> 1575 x 2475 px @ 300 DPI)
    """
    if lang == "en":
        kicker = "KLASTOS EDUCATIONAL SERIES  •  AGES 9–14"
        title_line1 = "Discovering Programming"
        title_line2 = "with KlastScript & Mochi"
        subtitle = "A Hands-On Guide to Algorithms, Geometry,\nand Creative Coding on KlastOS"
        tag_chips = ("Algorithms", "Geometry Lab", "Games & Dice")
    else:
        kicker = "SERIA EDUCAȚIONALĂ KLASTOS  •  9–14 ANI"
        title_line1 = "Descoperă Programarea"
        title_line2 = "cu KlastScript și Mochi"
        subtitle = "Ghid practic de algoritmi, geometrie\nși programare creativă pe KlastOS"
        tag_chips = ("Algoritmi", "Geometrie", "Jocuri și Zaruri")

    lang_iso = "en" if lang == "en" else "ro"
    sub_escaped = escape_typst_str(subtitle).replace("\\n", " \\ ")

    return f"""// Auto-generated Blurb 5x8 in Warm Light Front Cover with 0.125 in (3.175 mm) Full Bleed
// Canvas: 133.35 mm x 209.55 mm (5.25 in x 8.25 in = 1575 x 2475 px @ 300 DPI)

#let body_font = sys.inputs.at("body_font", default: "Helvetica Neue")

#let bg_cream     = rgb("#FBF5E8")
#let grid_line    = rgb("#EFE5D0")
#let ink_charcoal = rgb("#231C18")
#let ink_cocoa    = rgb("#5A483C")
#let warm_amber   = rgb("#E5A446")
#let soft_amber   = rgb("#FCE5B8")
#let coral_terra  = rgb("#D8654F")
#let calm_teal    = rgb("#2F7D80")
#let soft_teal    = rgb("#DCEFEF")
#let card_cream   = rgb("#FFFDF8")

#set page(
  width: 133.35mm,
  height: 209.55mm,
  margin: 12.7mm, // 3.175mm bleed + 9.525mm (>0.25in) safe zone on all 4 edges!
  fill: bg_cream,
  background: {{
    // Subtle full-bleed notebook coordinate grid matching Mochi's interior illustrations!
    for gx in range(1, 22) {{
      place(top + left, dx: gx * 6.35mm, line(angle: 90deg, length: 209.55mm, stroke: 0.32pt + grid_line))
    }}
    for gy in range(1, 33) {{
      place(top + left, dy: gy * 6.35mm, line(length: 133.35mm, stroke: 0.32pt + grid_line))
    }}
    // Warm top & bottom full-bleed ribbon accents
    place(top + left, rect(width: 100%, height: 4.4mm, fill: warm_amber))
    place(bottom + left, rect(width: 100%, height: 4.4mm, fill: calm_teal))
  }},
)

#set text(
  font: body_font,
  fill: ink_charcoal,
  lang: "{lang_iso}",
  hyphenate: false,
)

// Double-framed warm notebook card safely inside the Blurb trim area
#box(
  width: 100%,
  height: 100%,
  fill: rgb(255, 253, 248, 215),
  stroke: 1.7pt + coral_terra,
  radius: 5pt,
  inset: 1.7mm,
)[
  #box(
    width: 100%,
    height: 100%,
    stroke: 0.75pt + calm_teal,
    radius: 3.6pt,
    inset: (x: 5.5mm, y: 6.5mm),
  )[
    #align(center)[
      // Top calm-teal series ribbon pill
      #box(
        fill: calm_teal,
        radius: 10pt,
        inset: (x: 4mm, y: 1.5mm),
      )[
        #text(size: 6.9pt, weight: "bold", tracking: 1.0pt, fill: card_cream)[{escape_typst_str(kicker)}]
      ]

      #v(5.5mm)
      #set par(justify: false, leading: 0.34em)
      #text(size: 16.5pt, weight: "bold", fill: ink_charcoal)[{escape_typst_str(title_line1)}] \\
      #v(1.2mm)
      #text(size: 17.6pt, weight: "bold", fill: coral_terra)[{escape_typst_str(title_line2)}]

      #v(3.2mm)
      // Playful tri-color divider (amber — coral dot — teal)
      #grid(
        columns: (20mm, 5mm, 20mm),
        align: center + horizon,
        line(length: 100%, stroke: 1.2pt + warm_amber),
        circle(radius: 1.5pt, fill: coral_terra),
        line(length: 100%, stroke: 1.2pt + calm_teal),
      )

      #v(3.2mm)
      #set par(leading: 0.45em)
      #text(size: 9.5pt, style: "italic", fill: ink_cocoa)[
        {sub_escaped}
      ]

      #v(1fr)
      // Prominent Mochi Medallion with warm amber & teal accent rings
      #box(
        fill: soft_amber,
        stroke: 2.0pt + warm_amber,
        radius: 50%,
        inset: 2.3mm,
      )[
        #box(
          fill: card_cream,
          stroke: 0.9pt + calm_teal,
          radius: 50%,
          inset: 4.2mm,
          clip: true,
        )[
          #image("../assets/klastos_logo_300dpi_warmcover.png", width: 54mm)
        ]
      ]
      #v(1fr)

      // Three playful topic chips matching the interior palette
      #stack(
        dir: ltr,
        spacing: 2.4mm,
        box(fill: soft_amber, stroke: 0.6pt + warm_amber, radius: 8pt, inset: (x: 3mm, y: 1.1mm))[
          #text(size: 7.3pt, weight: "bold", fill: rgb("#703A08"))[{escape_typst_str(tag_chips[0])}]
        ],
        box(fill: soft_teal, stroke: 0.6pt + calm_teal, radius: 8pt, inset: (x: 3mm, y: 1.1mm))[
          #text(size: 7.3pt, weight: "bold", fill: rgb("#114B4E"))[{escape_typst_str(tag_chips[1])}]
        ],
        box(fill: rgb("#FCEAE6"), stroke: 0.6pt + coral_terra, radius: 8pt, inset: (x: 3mm, y: 1.1mm))[
          #text(size: 7.3pt, weight: "bold", fill: rgb("#8A2F1E"))[{escape_typst_str(tag_chips[2])}]
        ],
      )

      #v(4mm)
      #box(
        fill: coral_terra,
        stroke: 0.7pt + rgb("#A33F2B"),
        radius: 3.5pt,
        inset: (x: 5mm, y: 2.0mm),
      )[
        #text(size: 8.2pt, weight: "bold", tracking: 0.7pt, fill: card_cream)[KlastOS Educational Edition]
      ]
      #v(2.2mm)
      #text(size: 7pt, weight: "medium", fill: ink_cocoa)[CC BY-SA 4.0  •  GNU GPLv3  •  Raspberry Pi]
    ]
  ]
]
"""


def main() -> None:
    BUILD_DIR.mkdir(parents=True, exist_ok=True)
    # Copy syntax highlighting files into `dist/print/build/` so Typst resolves them cleanly
    for syn_name in ("klastscript.sublime-syntax", "klast_print.tmTheme"):
        shutil.copyfile(TYPST_SYNTAX_DIR / syn_name, BUILD_DIR / syn_name)

    for lang in ("en", "ro"):
        interior_typ = build_interior_typst(lang)
        cover_typ = build_front_cover_typst(lang)

        int_path = BUILD_DIR / f"manual-{lang}.typ"
        cov_path = BUILD_DIR / f"cover-front-{lang}.typ"
        int_path.write_text(interior_typ, encoding="utf-8")
        cov_path.write_text(cover_typ, encoding="utf-8")
        print(f"[typst-gen] Wrote {int_path.relative_to(REPO_ROOT)} and {cov_path.relative_to(REPO_ROOT)}")


if __name__ == "__main__":
    main()
