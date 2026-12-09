#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 KlastOS Contributors
"""
Extracts standalone single-language English (`docs/manual/en/`) and Romanian
(`docs/manual/ro/`) Markdown editions from the bilingual KlastScript textbook
(`docs/manual/01_story_and_basics.md`, `02_logic_functions_lists.md`,
`03_math_and_geometry.md`) without losing any lessons, figures, callouts,
challenges, hints, or appendix tables.
"""

from __future__ import annotations

import re
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
MANUAL_DIR = REPO_ROOT / "docs" / "manual"
EN_DIR = MANUAL_DIR / "en"
RO_DIR = MANUAL_DIR / "ro"

CHAPTER_FILES = [
    "01_story_and_basics.md",
    "02_logic_functions_lists.md",
    "03_math_and_geometry.md",
]


def split_bullet_bilingual(text: str, lang: str) -> str:
    """Splits captions or titles containing ' • ' into EN (left) or RO (right)."""
    if " • " in text:
        left, right = text.split(" • ", 1)
        return left.strip() if lang == "en" else right.strip()
    return text


def split_slash_heading(line: str, lang: str) -> str:
    """Turns bilingual headings like `### 1.1 English / *Română*` into single-language headings."""
    m = re.match(r"^(#{1,6})\s+(.*)$", line)
    if not m:
        return line
    hashes, rest = m.group(1), m.group(2).strip()

    # Strip leading flag emojis in column sub-headings
    rest = rest.replace("🇬🇧 ", "").replace("🇷🇴 ", "")

    # Remove trailing inline TOC italic translation `*(Capitolul ...)*`
    if lang == "en":
        rest = re.sub(r"\s*\*\((?:Capitolul|Ce |Pionierii|Primele|Explorarea|Cum |Lecția|Provocările|Ramificații|Combinarea|Mini-aventură|De ce |Bucla |Jocul |Propriile|Mini-mașinării|Convertor|Rucsacuri|Dulăpioare|Măsurarea|Proiectul|Planul|Musca|Pânza|Desenarea|Segmente|Pătrate|Laboratorul|Calculatorul|Stele|Animație|Anexă)[^)]*\)\*", "", rest)

    # Strip `(EN / RO)` tag in standalone single-language editions
    rest = rest.replace(" (EN / RO)", "")

    # `English / *Română*` — preserve leading numbering like `1.1 ` or `2.3 ` if present on left!
    m_ital = re.match(r"^(.*?)\s+/\s+\*(.+)\*\s*$", rest)
    if m_ital:
        left_s, right_s = m_ital.group(1).strip(), m_ital.group(2).strip()
        num_m = re.match(r"^(\d+(?:\.\d+)?\.?\s+)", left_s)
        if lang == "ro" and num_m and not re.match(r"^\d", right_s):
            right_s = num_m.group(1) + right_s
        chosen = left_s if lang == "en" else right_s
        return f"{hashes} {chosen}"

    # `English / Română` (avoid breaking `if / then / else`, `while / for`, `Lists / Vectors`)
    if " / " in rest:
        parts = rest.split(" / ")
        if len(parts) == 2:
            left, right = parts[0].strip(), parts[1].strip()
            skip_tokens = ("then", "else", "Vectors", "RO", "3", "Vectori")
            if not any(tok == right or right.startswith(tok) for tok in skip_tokens):
                num_m = re.match(r"^((?:[^\w\s]+\s+)?\d+(?:\.\d+)?\.?\s+)", left)
                if lang == "ro" and num_m and not re.match(r"^(?:[^\w\s]+\s+)?\d", right):
                    right = num_m.group(1) + right
                chosen = left if lang == "en" else right
                return f"{hashes} {chosen}"

    return f"{hashes} {rest}"


def clean_code_block_for_lang(code: str, lang: str) -> str:
    """Keeps KlastScript code 100% valid while making bilingual `-- EN / RO` comments clean."""
    out_lines: list[str] = []
    lines = code.splitlines()
    i = 0
    while i < len(lines):
        line = lines[i]
        stripped = line.strip()

        # Detect consecutive paired EN + RO comment lines:
        #   -- 1. English explanation
        #   -- 1. Explicație în română
        if i + 1 < len(lines) and stripped.startswith("--") and lines[i + 1].strip().startswith("--"):
            c1 = stripped[2:].strip()
            c2 = lines[i + 1].strip()[2:].strip()
            # Check if c2 has Romanian diacritics or Romanian keywords while c1 is English
            ro_markers = ("ă", "â", "î", "ș", "ț", "Ă", "Â", "Î", "Ș", "Ț", "Funcție", "Parcurgem", "Liste paralele", "Afișăm", "Creăm", "Marcăm", "Unim", "Presărăm", "Adăugăm", "La mulți ani", "Modernizăm", "Rulează cu", "Încearcă acum")
            c1_en_markers = ("Happy birthday", "Upgrade locker", "Run with", "Try this right now", "1. Function", "2. Function", "3. Parallel", "4. Loop", "5. Present", "1. Create", "2. Plot", "3. Draw", "1. Scatter", "3. Add", "Now reuse")
            if any(m in c2 for m in ro_markers) and any(m in c1 for m in c1_en_markers):
                out_lines.append(line if lang == "en" else lines[i + 1])
                i += 2
                continue

        # Clean `-- EN / RO` single-line comments ONLY when right half clearly contains Romanian words/diacritics
        if stripped.startswith("--") and " / " in stripped and "/examples/" not in stripped:
            prefix_ws = line[: len(line) - len(line.lstrip())]
            body = stripped[2:].strip()
            left, right = body.split(" / ", 1)
            ro_comment_clues = ("ă", "â", "î", "ș", "ț", "Ă", "Â", "Î", "Ș", "Ț", "Lecția", "Cutiuțele", "Conversație", "Generatorul", "Ghicește", "Duelul", "Rucsacul", "Proiect", "Vânătoarea", "Cercuri", "Calculatorul", "Constelația", "Mingea", "câștigă", "Egalitate")
            if any(clue in right for clue in ro_comment_clues):
                chosen = left.strip() if lang == "en" else right.strip()
                out_lines.append(f"{prefix_ws}-- {chosen}")
                i += 1
                continue

        out_lines.append(line)
        i += 1
    return "\n".join(out_lines)


def transform_callout_block(quote_lines: list[str], lang: str) -> list[str]:
    """Filters bilingual `> **EN:** ...` / `> **RO:** ...` alert callouts to the target language."""
    out: list[str] = []
    for ql in quote_lines:
        s = ql.strip()
        if s.startswith("> [!"):
            out.append(s)
            continue
        m_body = re.match(r"^>\s*(.*)$", s)
        if not m_body:
            out.append(ql)
            continue
        content = m_body.group(1)

        if content.startswith("**EN:**"):
            if lang == "en":
                out.append("> " + content[len("**EN:**") :].strip())
            continue
        if content.startswith("**RO:**"):
            if lang == "ro":
                out.append("> " + content[len("**RO:**") :].strip())
            continue

        # Bilingual title line inside callout: `> **🐾 EN Title / Titlu RO:**`
        if " / " in content and content.startswith("**"):
            m_b = re.match(r"^\*\*([^*]+)\*\*(.*)$", content)
            if m_b:
                inner, tail = m_b.group(1), m_b.group(2)
                if " / " in inner:
                    left, right = inner.split(" / ", 1)
                    # Preserve leading emoji if present on left when picking right
                    emoji_m = re.match(r"^([^\w\s«„\"'`]+)\s+(.*)$", left)
                    if lang == "en":
                        picked = left.strip()
                    else:
                        picked = right.strip()
                        if emoji_m and not picked.endswith(":"):
                            picked = f"{emoji_m.group(1)} {picked}"
                        elif emoji_m:
                            picked = f"{emoji_m.group(1)} {picked}"
                    if picked.endswith((":", "!", "?")):
                        out.append(f"> **{picked}**{tail}")
                    else:
                        out.append(f"> **{picked}:**{tail}")
                    continue

        if "Every keyword, operator, dialog window" in content:
            if lang == "en":
                out.append('> Every keyword, operator, dialog window, list helper, and `geo_*` command in **KlastScript v0.1 "Mochi"** is summarized below.')
            else:
                out.append('> Toate cuvintele-cheie, operatorii, ferestrele de dialog, funcțiile pentru liste și comenzile `geo_*` din **KlastScript v0.1 „Mochi”** sunt rezumate mai jos.')
            continue
        out.append("> " + split_bullet_bilingual(content, lang).replace("::", ":"))
    return out


def split_pipe_row_outside_backticks(row_line: str) -> list[str]:
    """Splits a Markdown `| a | b |` row on `|` outside backtick spans."""
    s = row_line.strip()
    if s.startswith("|"):
        s = s[1:]
    if s.endswith("|"):
        s = s[:-1]
    cells: list[str] = []
    cur: list[str] = []
    in_bt = False
    in_math = False
    for ch in s:
        if ch == "`":
            in_bt = not in_bt
            cur.append(ch)
        elif ch == "$" and not in_bt:
            in_math = not in_math
            cur.append(ch)
        elif ch == "|" and not in_bt and not in_math:
            cells.append("".join(cur).strip())
            cur = []
        else:
            cur.append(ch)
    cells.append("".join(cur).strip())
    return cells


def split_cell_outside_backticks(cell: str) -> tuple[str, str] | None:
    """Splits `EN / RO` in a table cell only when ` / ` occurs outside backtick code spans."""
    in_bt = False
    for idx in range(len(cell) - 2):
        if cell[idx] == "`":
            in_bt = not in_bt
        elif not in_bt and cell[idx : idx + 3] == " / ":
            return cell[:idx].strip(), cell[idx + 3 :].strip()
    return None


RO_CONCEPT_MAP = {
    "**Comment**": "**Comentariu**",
    "**Create variable**": "**Creare variabilă**",
    "**Update variable**": "**Modificare variabilă**",
    "**Data types**": "**Tipuri de date**",
    "**Math operators**": "**Operatori matematici**",
    "**Comparisons**": "**Comparare**",
    "**Logic**": "**Operatori logici**",
    "**Decision (`if`)**": "**Decizie (`if`)**",
    "**`while` loop**": "**Bucla `while`**",
    "**`for` range**": "**Bucla `for` (interval)**",
    "**`for` each**": "**Bucla `for` (listă)**",
    "**Loop controls**": "**Controlul buclei**",
    "**Function (`func`)**": "**Funcție (`func`)**",
}

RO_SHORTCUT_DETAIL_MAP = {
    "Press **`i`** (`-- INSERT --`), type code, press **`Esc`** (`-- NORMAL --`)": "Apasă **`i`** (`-- INSERT --`), scrie codul, apoi **`Esc`** (`-- NORMAL --`)",
    "Type **`:wq`** + **`Enter`** *(or `:w` to save, `:q` to close, `Tab` for top bar)*": "Tastează **`:wq`** + **`Enter`** *(sau `:w` salvare, `:q` ieșire, `Tab` bara de sus)*",
    "`run my_program.ks` *(or `run --bg my_program.ks` in background)*": "`run my_program.ks` *(sau `run --bg my_program.ks` în fundal)*",
    "`repl` *(type `exit` to return to `klastos>`)*": "`repl` *(scrie `exit` pentru a reveni la `klastos>`)*",
    "Add, subtract, multiply, integer divide, remainder (modulo)": "Adunare, scădere, înmulțire, împărțire întreagă, rest (`%`)",
    "Equal, not equal, less, greater, less/equal, greater/equal": "Egal, diferit, mai mic, mai mare, mai mic/egal, mai mare/egal",
    "Both true (*și*), at least one true (*sau*), invert (*nu*)": "Ambele adevărate (*și*), cel puțin una (*sau*), negare (*nu*)",
    "Exit loop early / Skip to next turn (*ieșire / pasul următor*)": "Ieșire anticipată din buclă / Salt la pasul următor",
}


def transform_pipe_table(table_lines: list[str], lang: str) -> list[str]:
    """Localizes bilingual Appendix Cheat Sheet pipe tables cleanly for EN vs RO."""
    header = table_lines[0]
    cells = split_pipe_row_outside_backticks(header)

    has_separate_lang_cols = False
    # Case A: 4-column table with separate EN and RO description columns
    if len(cells) == 4 and "(EN)" in cells[2] and "(RO)" in cells[3]:
        keep_indices = [0, 1, 2] if lang == "en" else [0, 1, 3]
        has_separate_lang_cols = True
    # Case B: 3-column table with separate EN and RO description columns
    elif len(cells) == 3 and "(EN)" in cells[1] and "(RO)" in cells[2]:
        keep_indices = [0, 1] if lang == "en" else [0, 2]
        has_separate_lang_cols = True
    else:
        keep_indices = list(range(len(cells)))

    out: list[str] = []
    for row_idx, rline in enumerate(table_lines):
        raw_cells = split_pipe_row_outside_backticks(rline)
        if len(raw_cells) < max(keep_indices) + 1:
            out.append(rline)
            continue
        picked = [raw_cells[idx] for idx in keep_indices]
        new_cells: list[str] = []
        for c_idx, cell in enumerate(picked):
            # Divider row (`:---`, `:---:`)
            if all(ch in ":- " for ch in cell) and "-" in cell:
                new_cells.append(cell)
                continue
            if row_idx == 0:
                c_clean = cell.replace(" (EN)", "").replace(" (RO)", "").replace(" (EN / RO)", "")
                if " / " in c_clean:
                    l_part, r_part = c_clean.split(" / ", 1)
                    c_clean = l_part.strip() if lang == "en" else r_part.strip()
                if lang == "ro" and c_clean == "Returns":
                    c_clean = "Returnează"
                if lang == "ro" and c_clean == "Explanation":
                    c_clean = "Explicație"
                new_cells.append(c_clean)
            else:
                if lang == "ro" and cell in RO_CONCEPT_MAP:
                    new_cells.append(RO_CONCEPT_MAP[cell])
                    continue
                if lang == "ro" and cell in RO_SHORTCUT_DETAIL_MAP:
                    new_cells.append(RO_SHORTCUT_DETAIL_MAP[cell])
                    continue
                if lang == "en" and "(*și*)" in cell:
                    new_cells.append("Both true (`and`), at least one true (`or`), invert (`not`)")
                    continue
                if lang == "en" and "(*ieșire / pasul următor*)" in cell:
                    new_cells.append("Exit loop early / Skip to next turn")
                    continue
                if not has_separate_lang_cols:
                    sp = split_cell_outside_backticks(cell)
                    if sp is not None and (c_idx == 0 or c_idx == len(picked) - 1):
                        new_cells.append(sp[0] if lang == "en" else sp[1])
                        continue
                new_cells.append(cell)
        out.append("| " + " | ".join(new_cells) + " |")
    return out


def extract_language_markdown(md_text: str, lang: str, filename: str) -> str:
    """Extracts a clean, complete single-language Markdown document (`en` or `ro`)."""
    # 1. Replace two-column `<table>...</table>` blocks first:
    #    - If it's a side-by-side EN/RO prose table, keep `<td> #0` for `en` and `<td> #1` for `ro`!
    #    - If it's a side-by-side 2-screenshot figure gallery (`align="center"` with `<img ...>`),
    #      keep BOTH screenshots cleanly as consecutive figure blocks with localized captions!
    def replace_table(match: re.Match[str]) -> str:
        block = match.group(0)
        tds = re.findall(r"<td\b[^>]*>(.*?)</td>", block, flags=re.DOTALL)
        if len(tds) != 2:
            return block

        # Side-by-side dual screenshot showcase (`<img src="...">` in both cells)
        if "<img " in tds[0] and "<img " in tds[1]:
            figs: list[str] = []
            for td in tds:
                img_m = re.search(r'<img\s+src="([^"]+)"\s+alt="([^"]*)"', td)
                cap_m = re.search(r"\*([^*]+)\*", td)
                if img_m:
                    src = img_m.group(1).replace("../assets/", "../../assets/")
                    alt = img_m.group(2)
                    cap = split_bullet_bilingual(cap_m.group(1).strip(), lang) if cap_m else alt
                    figs.append(f"![{cap}]({src})\n\n*{cap}*")
            return "\n\n".join(figs)

        chosen = tds[0].strip() if lang == "en" else tds[1].strip()
        # Strip redundant `#### 🇬🇧 English` / `#### 🇷🇴 Română` sub-headers inside table cells
        chosen_lines: list[str] = []
        for ln in chosen.splitlines():
            s = ln.strip()
            if s in ("#### 🇬🇧 English", "#### 🇷🇴 Română", "**🇬🇧 Mission:**", "**🇷🇴 Misiune:**"):
                if "Mission" in s:
                    chosen_lines.append("**Mission:**")
                elif "Misiune" in s:
                    chosen_lines.append("**Misiune:**")
                continue
            chosen_lines.append(ln)
        return "\n".join(chosen_lines).strip()

    processed = re.sub(r"<table>.*?</table>", replace_table, md_text, flags=re.DOTALL)

    # 2. Unwrap `<details><summary>...</summary> ... </details>` into clean print-friendly Hint subsections
    def replace_details(match: re.Match[str]) -> str:
        sum_text = re.sub(r"<[^>]+>", "", match.group(1)).strip()
        sum_clean = split_slash_heading("#### " + sum_text, lang)
        inner = match.group(2).strip()
        return f"{sum_clean}\n\n{inner}"

    processed = re.sub(
        r"<details>\s*<summary>(.*?)</summary>(.*?)</details>",
        replace_details,
        processed,
        flags=re.DOTALL,
    )

    # 3. Line-by-line pass for hero blocks, `<div align="center">` figures, bilingual `#` + `## *...*` chapter titles,
    #    code blocks, callouts, TOC items, and pipe tables.
    raw_lines = processed.splitlines()
    out_lines: list[str] = []
    i = 0
    in_hero_div = False
    in_code = False
    code_fence = ""
    code_buf: list[str] = []

    while i < len(raw_lines):
        line = raw_lines[i]
        stripped = line.strip()

        # Code fences
        if stripped.startswith("```"):
            if not in_code:
                in_code = True
                code_fence = stripped
                code_buf = []
            else:
                in_code = False
                cleaned_code = clean_code_block_for_lang("\n".join(code_buf), lang)
                out_lines.append(code_fence)
                out_lines.append(cleaned_code)
                out_lines.append("```")
            i += 1
            continue

        if in_code:
            code_buf.append(line)
            i += 1
            continue

        # Top `<div align="center">` hero header or bottom navigation `<div>`
        if stripped == '<div align="center">':
            # Collect until matching `</div>`
            div_lines: list[str] = []
            i += 1
            while i < len(raw_lines) and raw_lines[i].strip() != "</div>":
                div_lines.append(raw_lines[i])
                i += 1
            i += 1  # skip `</div>`
            div_joined = "\n".join(div_lines)

            # Case 1: Figure `<div align="center"><img src="..." alt="..."><p><em>caption</em></p></div>`
            img_m = re.search(r'<img\s+src="([^"]+)"\s+alt="([^"]*)"', div_joined)
            if img_m and "<picture>" not in div_joined:
                src = img_m.group(1).replace("../assets/", "../../assets/")
                alt = img_m.group(2)
                em_m = re.search(r"<p><em>(.*?)</em></p>", div_joined, flags=re.DOTALL)
                raw_cap = re.sub(r"<[^>]+>", "`", em_m.group(1)).replace("``", "`") if em_m else alt
                # Better: convert `<code>x</code>` to `` `x` `` cleanly
                if em_m:
                    c_html = em_m.group(1)
                    c_html = re.sub(r"<code>(.*?)</code>", r"`\1`", c_html)
                    c_html = re.sub(r"<[^>]+>", "", c_html)
                    cap = split_bullet_bilingual(c_html.strip(), lang)
                else:
                    cap = alt
                out_lines.append(f"![{cap}]({src})")
                out_lines.append("")
                out_lines.append(f"*{cap}*")
                continue

            # Case 2: Top book hero block (`<picture>...`) -> emit clean front header for this part
            if "<picture>" in div_joined:
                part_titles = {
                    ("01_story_and_basics.md", "en"): (
                        "# Discovering Programming with KlastScript & Mochi",
                        "**Part 1: Stories, Pioneers & Your First Interactive Programs**",
                    ),
                    ("01_story_and_basics.md", "ro"): (
                        "# Descoperă Programarea cu KlastScript și Mochi",
                        "**Partea 1: Povești, Pionieri și Primele Tale Programe Interactive**",
                    ),
                    ("02_logic_functions_lists.md", "en"): (
                        "# Discovering Programming with KlastScript & Mochi",
                        "**Part 2: Decisions, Loops, Functions & Lists**",
                    ),
                    ("02_logic_functions_lists.md", "ro"): (
                        "# Descoperă Programarea cu KlastScript și Mochi",
                        "**Partea a 2-a: Decizii, Bucle, Funcții și Liste**",
                    ),
                    ("03_math_and_geometry.md", "en"): (
                        "# Discovering Programming with KlastScript & Mochi",
                        "**Part 3: Visual Mathematics & Plane Geometry (`geo_*` Canvas)**",
                    ),
                    ("03_math_and_geometry.md", "ro"): (
                        "# Descoperă Programarea cu KlastScript și Mochi",
                        "**Partea a 3-a: Matematică Vizuală și Geometrie Plană (Pânza `geo_*`)**",
                    ),
                }
                h1, sub = part_titles[(filename, lang)]
                out_lines.append(h1)
                out_lines.append("")
                out_lines.append(sub)
                continue

            # Case 3: Bottom navigation `<div>` -> omit in standalone book chapters
            continue

        # Skip HTML anchor tags `<a id="..."></a>` and web-only `### 📖 Contents / Cuprins` mini-TOCs
        if stripped.startswith('<a id="'):
            i += 1
            continue

        if stripped.startswith("### 📖 Contents / Cuprins"):
            i += 1
            while i < len(raw_lines) and raw_lines[i].strip() != "---":
                i += 1
            if i < len(raw_lines) and raw_lines[i].strip() == "---":
                i += 1
            continue

        # Paired Chapter / Major Section headings:
        #   Line i  : `# Chapter 1: English Title`  (or `### Lesson 3.3: English`)
        #   Line i+1: `## *Capitolul 1: Romanian Title*` (or `### *Lecția 3.3: Română*`)
        m_h1 = re.match(r"^(#{1,4})\s+(.+)$", stripped)
        if m_h1 and i + 1 < len(raw_lines):
            nxt = raw_lines[i + 1].strip()
            m_h2 = re.match(r"^(#{1,4})\s+\*(.+)\*\s*$", nxt)
            if m_h2:
                hashes = m_h1.group(1)
                en_title = m_h1.group(2).strip().replace(" (EN / RO)", "")
                ro_title = m_h2.group(2).strip().replace(" (EN / RO)", "")
                # Preserve leading icon emoji on RO title if EN title had one (e.g. `🏆 `, `📋 `)
                lead_icon = re.match(r"^([^\w\s«„\"'`#]+)\s+", en_title)
                if lang == "ro" and lead_icon and not ro_title.startswith(lead_icon.group(1)):
                    ro_title = f"{lead_icon.group(1)} {ro_title}"
                chosen_title = en_title if lang == "en" else ro_title
                out_lines.append(f"{hashes} {chosen_title}")
                i += 2
                continue

        # Single bilingual heading (`### 1.1 What Is an Algorithm? / *Ce este un algoritm?*`)
        if m_h1:
            out_lines.append(split_slash_heading(stripped, lang))
            i += 1
            continue

        # Blockquote / Alert callout block (`> ...`)
        if stripped.startswith(">"):
            q_block: list[str] = []
            while i < len(raw_lines) and raw_lines[i].strip().startswith(">"):
                q_block.append(raw_lines[i])
                i += 1
            out_lines.extend(transform_callout_block(q_block, lang))
            continue

        # Markdown pipe table (`| ... |`)
        if stripped.startswith("|") and stripped.endswith("|"):
            t_block: list[str] = []
            while i < len(raw_lines) and raw_lines[i].strip().startswith("|") and raw_lines[i].strip().endswith("|"):
                t_block.append(raw_lines[i])
                i += 1
            out_lines.extend(transform_pipe_table(t_block, lang))
            continue

        # Adjust relative asset paths `../assets/` -> `../../assets/` since files live in `docs/manual/{en,ro}/`
        fixed_line = line.replace("](../assets/", "](../../assets/")
        if lang == "ro" and "*(Bonus Hardware Preview:" in fixed_line:
            fixed_line = '*(Avanpremieră Hardware: Ești gata să conectezi LED-uri și butoane reale la Raspberry Pi? KlastScript include și `gpio_mode(pin, "OUTPUT")`, `gpio_write(pin, 1)` și `gpio_read(pin)` — încearcă `run /examples/ro/led_intermitent.ks`!)*'
        out_lines.append(fixed_line)
        i += 1

    # Collapse 3+ consecutive blank lines down to 2
    text = "\n".join(out_lines)
    text = re.sub(r"\n{3,}", "\n\n", text).strip() + "\n"
    return text


def main() -> None:
    EN_DIR.mkdir(parents=True, exist_ok=True)
    RO_DIR.mkdir(parents=True, exist_ok=True)

    for fname in CHAPTER_FILES:
        src_path = MANUAL_DIR / fname
        raw_md = src_path.read_text(encoding="utf-8")

        en_md = extract_language_markdown(raw_md, "en", fname)
        ro_md = extract_language_markdown(raw_md, "ro", fname)

        en_out = EN_DIR / fname
        ro_out = RO_DIR / fname
        en_out.write_text(en_md, encoding="utf-8")
        ro_out.write_text(ro_md, encoding="utf-8")
        print(f"[split] {fname}: EN -> {en_out.relative_to(REPO_ROOT)} ({len(en_md)} B), RO -> {ro_out.relative_to(REPO_ROOT)} ({len(ro_md)} B)")


if __name__ == "__main__":
    main()
