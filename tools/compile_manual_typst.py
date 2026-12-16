#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 KlastOS Contributors
"""
Compiles the standalone English (`docs/manual/en/`) and Romanian (`docs/manual/ro/`)
KlastScript textbook sources into Blurb-compliant 6 x 9 in (152.4 x 228.6 mm) Typst
book manuscripts (`dist/print/build/manual-{en,ro}.typ`) and full-bleed Front Cover
Typst files (`dist/print/build/cover-front-{en,ro}.typ`).
"""

from __future__ import annotations

import argparse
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
    "04_electronics_and_gpio.md",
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


DECO_RUN_RE = re.compile(r"([=\-─═*~#_])\1{3,}")


def clamp_decoration_runs(line: str, max_cols: int) -> str:
    """Shrinks repeated decorative character runs (`=====`, `-----`, `─────`, `*****`, etc.)
    so the line never exceeds `max_cols` and never overflows its parent code/text box."""
    if len(line) <= max_cols or not DECO_RUN_RE.search(line):
        return line
    spans: list[list[int | str]] = [
        [m.start(), m.end(), m.group(1)] for m in DECO_RUN_RE.finditer(line)
    ]
    if not spans:
        return line
    lengths = [int(sp[1]) - int(sp[0]) for sp in spans]
    excess = len(line) - max_cols
    while excess > 0:
        best_idx = -1
        best_len = 4
        for idx, cur_len in enumerate(lengths):
            if cur_len > best_len:
                best_len = cur_len
                best_idx = idx
        if best_idx < 0:
            break
        lengths[best_idx] -= 1
        excess -= 1
    out_parts: list[str] = []
    pos = 0
    for (start, end, ch), new_len in zip(spans, lengths):
        out_parts.append(line[pos : int(start)])
        out_parts.append(str(ch) * new_len)
        pos = int(end)
    out_parts.append(line[pos:])
    return "".join(out_parts)


def split_overlong_token(tok: str, limit: int) -> list[str]:
    """Splits a single unbroken token exceeding `limit` at safe punctuation boundaries."""
    if len(tok) <= limit or limit < 8:
        return [tok]
    chunks: list[str] = []
    rem = tok
    while len(rem) > limit:
        cut = -1
        # Prefer breaking right after safe punctuation delimiters within [limit//3 .. limit]
        for idx in range(limit - 1, max(limit // 3, 4) - 1, -1):
            ch = rem[idx]
            if ch in ("(", ",", "/", "|", ";", "+"):
                cut = idx + 1
                break
            if ch == ":" and idx > 0 and rem[idx - 1] == ":":
                cut = idx + 1
                break
            if ch in ("_", "-") and idx + 1 < len(rem) and rem[idx + 1] not in ("_", "-"):
                cut = idx + 1
                break
        if cut <= 0:
            cut = limit
        chunks.append(rem[:cut])
        rem = rem[cut:]
    if rem:
        chunks.append(rem)
    return chunks


def wrap_comment_line(indent: str, marker: str, body: str, max_cols: int) -> list[str]:
    """Word-wraps a single-line code comment to `max_cols`, keeping the comment marker on
    every continuation line so multiline project headers stay neatly framed."""
    first_prefix = f"{indent}{marker}" + (" " if body else "")
    if len(first_prefix) + len(body) <= max_cols:
        return [f"{first_prefix}{body}".rstrip()]

    # Preserve extra hanging alignment for numbered step comments like `-- 1. ...`
    extra_hang = "  " if re.match(r"^(\d+\.|[-*])\s+", body) else ""
    cont_prefix = f"{indent}{marker} {extra_hang}"
    if len(cont_prefix) > max_cols // 2:
        cont_prefix = f"{indent}{marker} "

    words: list[str] = []
    for raw_w in body.split():
        avail = max(12, max_cols - len(cont_prefix))
        words.extend(split_overlong_token(raw_w, avail))

    wrapped: list[str] = []
    cur_prefix = first_prefix
    cur_words: list[str] = []
    cur_len = len(cur_prefix)

    for w in words:
        sep = 1 if cur_words else 0
        if cur_words and cur_len + sep + len(w) > max_cols:
            wrapped.append(cur_prefix + " ".join(cur_words))
            cur_prefix = cont_prefix
            cur_words = [w]
            cur_len = len(cur_prefix) + len(w)
        else:
            cur_words.append(w)
            cur_len += sep + len(w)

    if cur_words:
        wrapped.append(cur_prefix + " ".join(cur_words))
    return wrapped if wrapped else [first_prefix.rstrip()]


def normalize_code_block(code_lines: list[str], tag: str, max_cols: int = 56) -> str:
    """Normalizes a fenced code block so decorative banners (`=====`, `-----`, etc.),
    wide comments, and overlong unbroken tokens always fit strictly inside the PDF code box."""
    out_lines: list[str] = []
    for raw_line in code_lines:
        line = raw_line.expandtabs(4).rstrip()
        line = clamp_decoration_runs(line, max_cols)

        if len(line) <= max_cols:
            out_lines.append(line)
            continue

        # Check language-appropriate single-line comment prefix
        comment_m: re.Match[str] | None = None
        if tag == "ks":
            comment_m = re.match(r"^(\s*)(--)\s?(.*)$", line)
        elif tag == "rust":
            comment_m = re.match(r"^(\s*)(///|//!|//)\s?(.*)$", line)
        elif tag in ("bash", "sh", "ini", "toml"):
            if not line.lstrip().startswith(("#[", "#![")):
                comment_m = re.match(r"^(\s*)(#)\s?(.*)$", line)
        elif tag == "txt":
            comment_m = re.match(r"^(\s*)(--|#)\s?(.*)$", line)

        if comment_m:
            indent, marker, body = comment_m.group(1), comment_m.group(2), comment_m.group(3)
            body = clamp_decoration_runs(body, max(12, max_cols - len(indent) - len(marker) - 1))
            out_lines.extend(wrap_comment_line(indent, marker, body, max_cols))
            continue

        # Non-comment code line: check if `indent + first_token` or any unbroken token overflows
        indent_m = re.match(r"^(\s*)(.*)$", line)
        indent = indent_m.group(1) if indent_m else ""
        rest = indent_m.group(2) if indent_m else line
        raw_tokens = rest.split(" ")
        has_overlong_tok = any(
            (len(indent) + len(t) > max_cols if ti == 0 else len(t) > max_cols - 4)
            for ti, t in enumerate(raw_tokens)
        )
        if not has_overlong_tok:
            out_lines.append(line)
            continue

        cont_indent = indent + "    "
        if len(cont_indent) > max_cols // 2:
            cont_indent = "    "
        cur = indent
        for tok in raw_tokens:
            if not tok:
                if len(cur) + 1 <= max_cols:
                    cur += " "
                continue
            avail = max(12, max_cols - len(cont_indent))
            pieces = split_overlong_token(tok, avail if cur.strip() else max(12, max_cols - len(indent)))
            for pi, piece in enumerate(pieces):
                sep = " " if (pi == 0 and cur.strip()) else ""
                if cur.strip() and len(cur) + len(sep) + len(piece) > max_cols:
                    out_lines.append(cur.rstrip())
                    cur = cont_indent + piece
                else:
                    cur = cur + sep + piece
        if cur.strip():
            out_lines.append(cur.rstrip())

    return "\n".join(out_lines)


def inject_inline_code_wrap_hints(inner: str) -> str:
    """Clamps excessive inline decorative runs and inserts zero-width wrap hints (`\\u200b`)
    after `|`, `/`, `::`, `,`, `-`, and `_` inside long unbroken inline-code tokens so narrow table
    cells and margins never overflow."""
    s = clamp_decoration_runs(inner, 44)
    if len(s) <= 11:
        return s

    def hint_token(tok: str) -> str:
        if len(tok) <= 11:
            return tok
        t = re.sub(r"(\||::|/|,|-|_)(?=\S)", "\\1\u200b", tok)
        return t

    return " ".join(hint_token(part) for part in s.split(" "))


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

    # 1. Inline code `` `...` `` -> `#raw("...")` (with zero-width wrap hints for long tokens)
    def repl_code(m: re.Match[str]) -> str:
        inner = inject_inline_code_wrap_hints(m.group(1))
        escaped = escape_typst_str(inner).replace("\u200b", "\\u{200b}")
        return stash(f'#raw("{escaped}")')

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
        t = (
            t.replace(r"\pi", " pi ")
            .replace(r"\mu", " mu ")
            .replace(r"\Omega", " Omega ")
            .replace(r"\triangle", " triangle ")
            .replace(r"^\circ", " degree ")
        )
        t = re.sub(r"\\text\{([^{}]+)\}", r'"\1"', t)
        t = re.sub(r"\\mathbf\{([^{}]+)\}", r"bold(\1)", t)
        t = re.sub(r"\\sqrt\{([^{}]+)\}", r"sqrt(\1)", t)
        t = re.sub(r"\\frac\{([^{}]+)\}\{([^{}]+)\}", r"frac(\1, \2)", t)
        t = t.replace("{", "(").replace("}", ")")
        t = re.sub(r"\s+", " ", t).strip()
        is_display = m.group(0).startswith("$$")
        return stash(f"$ {t} $" if is_display else f"${t}$")

    s = re.sub(r"\${1,2}([^$]+)\${1,2}", repl_math, s)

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
            if ch in ("\\", "#", "@", "<", ">", "$", "*", "_", "~", "[", ";"):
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
    """Maps Markdown image path (e.g. `../../assets/manual/ch1_history_pioneers.jpg` or `.svg`) to
    300 DPI monochrome/RGB asset or infinite-DPI vector SVG inside `../assets/`."""
    stem = Path(md_img_src).stem
    cand_svg = ASSETS_DIR / f"{stem}.svg"
    if cand_svg.is_file():
        return f"../assets/{stem}.svg"
    cand_png = ASSETS_DIR / f"{stem}.png"
    assert cand_png.is_file(), f"Missing 300 DPI print asset for {md_img_src} -> {cand_png}"
    return f"../assets/{stem}.png"


def convert_md_lines_to_typst(lines: list[str], lang: str, allow_pagebreaks: bool = True) -> str:
    """Converts a slice of Markdown lines for `lang` ('en' or 'ro') into Typst markup.
    Page breaks are emitted strictly for Parts, Chapters (H1), and Projects (not Lessons)."""
    typ_blocks: list[str] = []
    blocks_since_major_hd = 0
    in_project = False

    i = 0
    while i < len(lines):
        line = lines[i]
        stripped = line.strip()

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
            code_body_raw = "\n".join(code_lines)
            max_line_len = max((len(cl.rstrip()) for cl in code_lines), default=0)
            tag = "ks" if fence_lang in ("lua", "ks", "klastscript") else "txt"
            is_ascii_diag = tag == "txt" and (
                "+---" in code_body_raw or "[ / ]" in code_body_raw or max_line_len > 50
            )
            if is_ascii_diag:
                diag_pt = min(6.2, round(504.0 / max(max_line_len, 1), 2))
                typ_blocks.append(
                    f'#ascii_diagram("{escape_typst_str(code_body_raw)}", font_size: {diag_pt}pt)\n'
                )
            else:
                norm_body = normalize_code_block(code_lines, tag, max_cols=56)
                typ_blocks.append(f"````{tag}\n{norm_body}\n````\n")
            blocks_since_major_hd += 1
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
            blocks_since_major_hd += 1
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
            # Scale vector SVGs cleanly to 98% of the 117.4mm column; keep raster illustrations >300 DPI at 96%
            if "tui_dialog" in print_src or "boot_splash" in print_src:
                width_pct = "78%"
            elif print_src.endswith(".svg"):
                width_pct = "98%"
            else:
                width_pct = "96%"
            typ_blocks.append(f'#book_figure("{print_src}", width: {width_pct})[{cap_typ}]\n')
            blocks_since_major_hd += 1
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
            blocks_since_major_hd += 1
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
                is_compact = ncols >= 5
                if ncols == 2:
                    col_spec = "(38%, 62%)"
                elif ncols == 3:
                    mid_hdr = parsed_rows[0][1].lower()
                    if "return" in mid_hdr or "returnează" in mid_hdr:
                        col_spec = "(32%, 20%, 48%)"
                    else:
                        col_spec = "(26%, 30%, 44%)"
                elif ncols == 4:
                    col_spec = "(22%, 24%, 24%, 30%)"
                elif ncols == 6:
                    col_spec = "(6.5%, 33.0%, 11.5%, 19.0%, 12.5%, 17.5%)"
                else:
                    col_spec = f"({', '.join(['1fr'] * ncols)})"

                def fmt_table_cell(raw_cell: str, col_idx: int) -> str:
                    stripped_cb = raw_cell.strip().strip("*").strip("`").strip()
                    if ncols == 6 and col_idx == 0 and stripped_cb == "[ ]":
                        return "[#align(center + horizon)[#box(width: 2.9mm, height: 2.9mm, stroke: 0.65pt + luma(40), radius: 0.5pt, fill: white)]]"
                    return f"[{md_inline_to_typst(raw_cell)}]"

                hdr_cells = ", ".join(
                    fmt_table_cell(c, ci) for ci, c in enumerate(parsed_rows[0])
                )
                body_cells_list: list[str] = []
                for brow in parsed_rows[1:]:
                    padded = (brow + [""] * ncols)[:ncols]
                    for ci, c in enumerate(padded):
                        body_cells_list.append(fmt_table_cell(c, ci))
                body_joined = ",\n    ".join(body_cells_list)
                compact_arg = "compact: true, " if is_compact else ("font_size: 7.9pt, " if ncols == 4 else "")
                typ_blocks.append(
                    f"#book_table({compact_arg}columns: {col_spec}, header: ({hdr_cells},),\n    {body_joined}\n)\n"
                )
                blocks_since_major_hd += 1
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
            is_project_item = raw_title.startswith(("Project ", "Proiectul "))
            is_projects_umbrella = lvl == 2 and raw_title.startswith("12.4 ")
            is_capstone_h1 = lvl == 1 and (
                "Capstone Project" in raw_title or "Proiectul Final" in raw_title
            )

            if is_challenge_item:
                typ_blocks.append(f'#challenge_heading("{escape_typst_str(raw_title)}")\n')
            elif is_hint_item:
                typ_blocks.append(f'#hint_heading("{escape_typst_str(raw_title)}")\n')
            elif lvl == 1:
                if allow_pagebreaks:
                    typ_blocks.append(f"#pagebreak(weak: true)\n= {title_typ}\n")
                else:
                    typ_blocks.append(f"= {title_typ}\n")
                blocks_since_major_hd = 0
                in_project = is_capstone_h1
            elif lvl == 2:
                if allow_pagebreaks and (is_projects_umbrella or in_project):
                    typ_blocks.append("#pagebreak(weak: true)\n")
                typ_blocks.append(f"== {title_typ}\n")
                if is_projects_umbrella:
                    blocks_since_major_hd = 0
                in_project = False
            elif lvl == 3:
                if is_project_item:
                    if allow_pagebreaks and blocks_since_major_hd > 0:
                        typ_blocks.append("#pagebreak(weak: true)\n")
                    blocks_since_major_hd = 0
                    in_project = True
                elif in_project:
                    # Close preceding project cleanly before trailing non-project H3 (e.g. Answers)
                    if allow_pagebreaks:
                        typ_blocks.append("#pagebreak(weak: true)\n")
                    in_project = False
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
                blocks_since_major_hd += 1
            elif "9.2" in raw_title and ("Braille" in raw_title or "geo_axes" in raw_title):
                vec_cap = (
                    "Vector Diagram: The Cartesian Plane (X, Y), Quadrants I–IV, and Treasure Trail A → B → C"
                    if lang == "en"
                    else "Diagramă Vectorială: Planul Cartezian (X, Y), Cadranele I–IV și Traseul A → B → C"
                )
                typ_blocks.append(
                    f'#book_figure("../assets/vec_cartesian_plane_{lang}.svg", width: 98%)[{escape_typst_str(vec_cap)}]\n'
                )
                blocks_since_major_hd += 1
            elif "10.2" in raw_title and ("geo_rect" in raw_title or "geo_circle" in raw_title):
                vec_cap = (
                    "Vector Diagram: 30–40–50 Right Triangle Proof (Left) and Concentric Circles in a 50×50 Square (Right)"
                    if lang == "en"
                    else "Diagramă Vectorială: Triunghiul Dreptunghic 30–40–50 (Stânga) și Cercuri Concentrice în Pătrat 50×50 (Dreapta)"
                )
                typ_blocks.append(
                    f'#book_figure("../assets/vec_shapes_plate_{lang}.svg", width: 98%)[{escape_typst_str(vec_cap)}]\n'
                )
                blocks_since_major_hd += 1
            elif ("Project 2:" in raw_title or "Proiectul 2:" in raw_title) and ("Constellations" in raw_title or "Constelații" in raw_title):
                vec_cap = (
                    "Vector Diagram: Big Dipper 7-Star Coordinate Plot & Bouncing Ball Wall-Reflection Vectors"
                    if lang == "en"
                    else "Diagramă Vectorială: Cele 7 Stele din Carul Mare și Vectorii Ricoșeului Mingii din Perete"
                )
                typ_blocks.append(
                    f'#book_figure("../assets/vec_lab_projects_{lang}.svg", width: 98%)[{escape_typst_str(vec_cap)}]\n'
                )
                blocks_since_major_hd += 1
            elif ("Project 4:" in raw_title or "Proiectul 4:" in raw_title) and ("Dice" in raw_title or "zarul" in raw_title):
                vec_cap = (
                    "Probability Pyramid: Out of 36 Two-Dice Pairs, Sum 7 Has 6 Combinations vs. Only 1 for Sum 2 or 12!"
                    if lang == "en"
                    else "Piramida Probabilităților: Din 36 de Perechi de Zaruri, Suma 7 Are 6 Combinații, față de 1 pentru 2 sau 12!"
                )
                typ_blocks.append(
                    f'#book_figure("../assets/vec_dice_probability_{lang}.svg", width: 98%)[{escape_typst_str(vec_cap)}]\n'
                )
                blocks_since_major_hd += 1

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
            blocks_since_major_hd += 1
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
                    norm_list_code = normalize_code_block(c_buf, tag, max_cols=50).splitlines()
                    indented_code = "\n".join("  " + cl for cl in [f"````{tag}"] + norm_list_code + ["````"])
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
            blocks_since_major_hd += 1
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
        blocks_since_major_hd += 1

    return "\n".join(typ_blocks)


def convert_markdown_chapters_to_typst(lang: str) -> str:
    """Converts all 4 Markdown parts for `lang` ('en' or 'ro') into Typst body markup,
    emitting a dedicated full-page Part Title Page at the beginning of each Part."""
    typ_parts: list[str] = []

    for part_idx, fname in enumerate(CHAPTER_FILES, 1):
        md_path = MANUAL_DIR / lang / fname
        lines = md_path.read_text(encoding="utf-8").splitlines()

        i = 0
        part_sub = ""
        if lines and lines[0].strip().startswith("# "):
            i = 1
            while i < len(lines) and (
                not lines[i].strip()
                or lines[i].strip().startswith(("**Part", "**Partea"))
                or lines[i].strip() == "---"
            ):
                if lines[i].strip().startswith(("**Part", "**Partea")):
                    part_sub = strip_emojis(lines[i].strip().strip("*")).strip()
                i += 1

        # Collect any Part-level welcome/overview lines before the first `# Chapter` H1
        intro_lines: list[str] = []
        while i < len(lines) and not re.match(r"^#\s+", lines[i].strip()):
            intro_lines.append(lines[i])
            i += 1

        if part_sub:
            if ":" in part_sub:
                p_kicker, p_title = (seg.strip() for seg in part_sub.split(":", 1))
            else:
                p_kicker = f"Part {part_idx}" if lang == "en" else f"Partea {part_idx}"
                p_title = part_sub

            intro_heading_typ = ""
            cleaned_intro: list[str] = []
            saw_first = False
            for il in intro_lines:
                ils = il.strip()
                if not saw_first and not ils:
                    continue
                if not saw_first and ils.startswith("### "):
                    intro_heading_typ = md_inline_to_typst(strip_emojis(ils[4:].strip()))
                    saw_first = True
                    continue
                saw_first = True
                cleaned_intro.append(il)

            intro_body_typ = convert_md_lines_to_typst(
                cleaned_intro, lang, allow_pagebreaks=False
            ).strip()

            p_title_typ = md_inline_to_typst(p_title)
            fallback_scope = (
                "Chapter 12: Breadboards, Sensors, Servos, Audio & OLED  •  Quick Reference Appendix"
                if lang == "en"
                else "Capitolul 12: Breadboard, Senzori, Servomotoare, Sunet și OLED  •  Anexa Rapidă"
            )
            has_intro_lit = "true" if intro_body_typ else "false"
            intro_arg = f"[\n{intro_body_typ}\n]" if intro_body_typ else "[]"
            typ_parts.append(
                f'#part_title_page("{escape_typst_str(p_kicker)}", [{p_title_typ}], '
                f'[{intro_heading_typ}], "{escape_typst_str(fallback_scope)}", has_intro: {has_intro_lit}){intro_arg}\n'
            )

        rest_typ = convert_md_lines_to_typst(lines[i:], lang, allow_pagebreaks=True)
        typ_parts.append(rest_typ)

    return "\n".join(typ_parts)


def build_interior_typst(lang: str, wireo: bool = False) -> str:
    body_content = convert_markdown_chapters_to_typst(lang)
    if wireo:
        fmt_line_en = "*Print Format:* Blurb Wire-O Softcover 6 × 9 in (152.4 × 228.6 mm), 22 mm Punch-Safe Gutter, 300 DPI \\\\"
        fmt_line_ro = "*Format tipar:* Blurb Wire-O Softcover 6 × 9 in (152.4 × 228.6 mm), Margine Spirală 22 mm, 300 DPI \\\\"
    else:
        fmt_line_en = "*Print Format:* Blurb Trade Book 6 × 9 in (152.4 × 228.6 mm), 300 DPI Illustrated Edition \\\\"
        fmt_line_ro = "*Format tipar:* Blurb Trade Book 6 × 9 in (152.4 × 228.6 mm), Ediție Ilustrată 300 DPI \\\\"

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
  """ + fmt_line_en + """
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
  """ + fmt_line_ro + """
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
    body_fill = "black" if wireo else "luma(14)"
    code_fill = "black" if wireo else "luma(16)"
    if wireo:
        margin_block = """    inside: 22mm,
    outside: 14.5mm,
    top: 15.5mm,
    bottom: 15.5mm,"""
    else:
        margin_block = """    inside: 20mm,
    outside: 15mm,
    top: 16mm,
    bottom: 16mm,"""

    if lang == "en":
        lab_notes_title = "Lab Notes & Breadboard Sketches"
        lab_proj_lbl = "Project:"
        lab_date_lbl = "Date:"
        lab_grid_lbl = "Breadboard & GPIO Circuit Sketch Grid (3.3V • 5V • GND • GPIO)"
        lab_obs_lbl = "Experiment Observations, Pin Mapping & KlastScript Notes:"
        lab_footer_lbl = "Mochi's Hardware Lab & Circuit Sketchbook"
    else:
        lab_notes_title = "Notițe de Laborator și Scheme"
        lab_proj_lbl = "Proiect:"
        lab_date_lbl = "Data:"
        lab_grid_lbl = "Grilă Breadboard și Scheme GPIO (3.3V • 5V • GND • GPIO)"
        lab_obs_lbl = "Observații Experimentale, Mapare Pini și Notițe KlastScript:"
        lab_footer_lbl = "Caietul de Laborator și Scheme al lui Mochi"

    if wireo:
        padding_section = f"""// ============================================================================
// BLURB 6x9 WIRE-O PADDING (ENSURE >= 72 PAGES & EVEN PAGE COUNT)
// ============================================================================
#let wireo_lab_notes_page() = {{
  pagebreak()
  [#metadata("lab-notes-marker") <lab-notes-pg>]
  set par(justify: false)
  block(width: 100%, breakable: false)[
    #grid(
      columns: (1fr, auto),
      align: (left + bottom, right + bottom),
      [#text(size: 10.5pt, weight: "bold", fill: black)[{escape_typst_str(lab_notes_title)}]],
      [#text(size: 7.8pt, fill: luma(60))[*{escape_typst_str(lab_proj_lbl)}* #box(width: 26mm, stroke: (bottom: 0.45pt + luma(120)))[] #h(2mm) *{escape_typst_str(lab_date_lbl)}* #box(width: 16mm, stroke: (bottom: 0.45pt + luma(120)))[]]],
    )
    #v(1.6mm)
    #text(size: 7.6pt, style: "italic", fill: luma(75))[{escape_typst_str(lab_grid_lbl)}]
    #v(1.4mm)
    #box(width: 100%, height: 98mm, stroke: 0.55pt + luma(145), radius: 2.5pt, inset: 3.2mm, fill: white)[
      #grid(
        columns: (1fr,) * 18,
        rows: (1fr,) * 16,
        ..range(18 * 16).map(_ => align(center + horizon)[#circle(radius: 0.38pt, fill: luma(160))])
      )
    ]
    #v(3.0mm)
    #text(size: 8.0pt, weight: "bold", fill: luma(40))[{escape_typst_str(lab_obs_lbl)}]
    #v(6.5mm)
    #stack(
      dir: ttb,
      spacing: 7.4mm,
      ..range(7).map(_ => line(length: 100%, stroke: 0.4pt + luma(175))),
    )
  ]
}}

#metadata("end-of-content") <end-of-content>
#context {{
  let cur_pg = locate(<end-of-content>).page()
  let target_pg = if cur_pg < 72 {{
    72
  }} else if calc.odd(cur_pg) {{
    cur_pg + 1
  }} else {{
    cur_pg + 2
  }}
  let needed = target_pg - cur_pg
  for _ in range(needed) {{
    wireo_lab_notes_page()
  }}
}}
"""
    else:
        padding_section = """// ============================================================================
// BLURB 6x9 SIGNATURE PADDING (ENSURE TOTAL PAGE COUNT IS DIVISIBLE BY 6)
// ============================================================================
#metadata("end-of-content") <end-of-content>
#context {
  let cur_pg = locate(<end-of-content>).page()
  let rem = calc.rem(cur_pg, 6)
  if rem != 0 {
    let needed = 6 - rem
    for _ in range(needed) {
      sketchpad_page()
    }
  }
}
"""

    template = f"""// Auto-generated Blurb 6x9 in (152.4 x 228.6 mm) Print-Ready Typst Book Manuscript
// Edition: {lang_iso.upper()} ({'Wire-O Softcover' if wireo else 'Trade Paperback'})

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
  fill: {body_fill},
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
  width: 152.4mm,
  height: 228.6mm,
  margin: (
{margin_block}
  ),
  header-ascent: 5.5mm,
  footer-descent: 5.5mm,
  header: context {{
    if not in_main_body.get() {{
      return
    }}
    let pg = here().page()
    let is_lab = query(selector(<lab-notes-pg>)).any(m => m.location().page() == pg)
    let is_part = query(selector(<part-divider-pg>)).any(m => m.location().page() == pg)
    // Suppress running header on Part Divider pages and pages where a new Level-1 Chapter opens
    let chap_here = query(selector(heading.where(level: 1))).any(h => h.location().page() == pg)
    if (chap_here or is_part) and not is_lab {{
      return
    }}
    let prev_chaps = query(selector(heading.where(level: 1)).before(here()))
    let cur_chap = if is_lab {{ [{escape_typst_str(lab_notes_title)}] }} else if prev_chaps.len() > 0 {{ prev_chaps.last().body }} else {{ [] }}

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
    let is_lab = query(selector(<lab-notes-pg>)).any(m => m.location().page() == pg)
    set text(size: 8.5pt, fill: luma(70), weight: "medium")
    if is_lab {{
      let mochi_badge = box()[
        #box(baseline: 28%, image("../assets/klastos_logo_300dpi.png", height: 4.8mm))
        #h(1.4mm)
        #text(size: 7.4pt, style: "italic", fill: luma(80))[{escape_typst_str(lab_footer_lbl)}]
      ]
      if calc.even(pg) {{
        grid(columns: (auto, 1fr, auto), align: (left + horizon, center, right + horizon), [#pg], [], mochi_badge)
      }} else {{
        grid(columns: (auto, 1fr, auto), align: (left + horizon, center, right + horizon), mochi_badge, [], [#pg])
      }}
    }} else if calc.even(pg) {{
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

#show raw.where(block: false): it => {{
  if it.text.len() <= 11 {{
    box(
      fill: luma(242),
      stroke: 0.35pt + luma(205),
      inset: (x: 1.2mm, y: 0.2mm),
      outset: (y: 0.7mm),
      radius: 1.8pt,
      it,
    )
  }} else {{
    highlight(
      fill: luma(242),
      stroke: 0.35pt + luma(205),
      radius: 1.8pt,
      extent: 0.8pt,
      it,
    )
  }}
}}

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
    [#set text(font: "DejaVu Sans Mono", size: 8.4pt, fill: {code_fill}); #it],
  )
}}

#let ascii_diagram(content_str, font_size: 6.2pt) = {{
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
    #show raw: set text(font: "DejaVu Sans Mono", size: font_size, fill: rgb("#231C18"))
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

// Helper macros for Full-Page Part Divider Pages, Figures, Tables, and Callout Boxes
#let part_title_page(kicker_str, title_body, intro_heading_body, scope_str, has_intro: false, intro_body) = {{
  pagebreak(weak: true)
  block(width: 100%, height: 100%, breakable: false)[
    #metadata("part-divider") <part-divider-pg>
    #set text(hyphenate: false)
    #v(1fr)
    #align(center)[
      #box(
        fill: rgb("#2F7D80"),
        stroke: 0.8pt + rgb("#1F5A5C"),
        radius: 14pt,
        inset: (x: 5.5mm, y: 2.1mm),
      )[
        #text(size: 10.2pt, weight: "bold", tracking: 1.4pt, fill: rgb("#FFFDF8"))[#upper(kicker_str)]
      ]
      #v(5.5mm)
      #block(width: 94%)[
        #set par(justify: false, leading: 0.38em)
        #text(size: 21pt, weight: "bold", fill: rgb("#231C18"))[#title_body]
      ]
      #v(4.8mm)
      #grid(
        columns: (26mm, 7mm, 26mm),
        align: center + horizon,
        line(length: 100%, stroke: 1.4pt + rgb("#E5A446")),
        circle(radius: 2.0pt, fill: rgb("#D8654F")),
        line(length: 100%, stroke: 1.4pt + rgb("#2F7D80")),
      )
    ]
    #if has_intro {{
      v(6.5mm)
      block(
        width: 100%,
        fill: rgb("#FDF8EE"),
        stroke: (
          left: 3.0pt + rgb("#E5A446"),
          top: 0.6pt + rgb("#E5CFA6"),
          right: 0.6pt + rgb("#E5CFA6"),
          bottom: 0.6pt + rgb("#E5CFA6"),
        ),
        radius: 5pt,
        inset: (x: 4.8mm, y: 4.2mm),
      )[
        #if intro_heading_body != [] {{
          set par(justify: false)
          text(size: 11.2pt, weight: "bold", fill: rgb("#C2513C"))[#intro_heading_body]
          v(1.8mm)
        }}
        #set text(size: 9.7pt, fill: rgb("#2B2118"), hyphenate: true)
        #set par(justify: true, leading: 0.52em, spacing: 0.82em)
        #intro_body
      ]
    }} else {{
      v(9mm)
      align(center)[
        #box(
          fill: rgb("#FCE5B8"),
          stroke: 1.8pt + rgb("#E5A446"),
          radius: 50%,
          inset: 2.2mm,
        )[
          #box(
            fill: rgb("#FFFDF8"),
            stroke: 0.9pt + rgb("#2F7D80"),
            radius: 50%,
            inset: 3.8mm,
            clip: true,
          )[
            #image("../assets/klastos_logo_300dpi_warmcover.png", width: 42mm)
          ]
        ]
        #v(6mm)
        #block(width: 88%)[
          #set par(justify: false, leading: 0.46em)
          #text(size: 9.8pt, style: "italic", fill: rgb("#5A483C"))[#scope_str]
        ]
      ]
    }}
    #v(1.2fr)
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

#let book_table(compact: false, font_size: none, columns: (), header: (), ..cells) = {{
  let eff_sz = if font_size != none {{ font_size }} else if compact {{ 7.9pt }} else {{ 8.7pt }}
  let eff_raw = if font_size != none {{ 7.2pt }} else if compact {{ 7.2pt }} else {{ 8.0pt }}
  set text(size: eff_sz, hyphenate: not compact)
  show raw: set text(font: "DejaVu Sans Mono", size: eff_raw)
  set par(justify: false, leading: if (compact or font_size != none) {{ 0.40em }} else {{ 0.44em }})
  block(width: 100%, above: 3mm, below: 3.8mm, breakable: true)[
    #table(
      columns: columns,
      inset: if (compact or font_size != none) {{ (x: 1.5mm, y: 1.5mm) }} else {{ (x: 2.2mm, y: 1.8mm) }},
      align: if compact {{ (center + horizon, left + horizon, center + horizon, left + horizon, center + horizon, left + horizon) }} else {{ auto }},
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
    #text(size: 11pt, weight: "bold", fill: luma(35))[{escape_typst_str(sketch_title)}]
    #v(0.8mm)
    #text(size: 8.6pt, style: "italic", fill: luma(85))[{escape_typst_str(sketch_hint)}]
    #v(3mm)
    #box(width: 100%, height: 172mm, stroke: 0.5pt + luma(160), radius: 2pt, inset: 3.5mm)[
      #grid(
        columns: (1fr,) * 18,
        rows: (1fr,) * 26,
        ..range(18 * 26).map(_ => align(center + horizon)[#circle(radius: 0.35pt, fill: luma(175))])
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
    #text(size: 21pt, weight: "bold", fill: rgb("#231C18"))[{escape_typst_str(book_title)}]
    #v(4mm)
    #text(size: 11pt, style: "italic", fill: rgb("#5C4A3E"))[{escape_typst_str(book_subtitle)}]
    #v(10mm)
    #image("../assets/klastos_logo_300dpi.png", width: 62mm)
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

{padding_section}
"""
    return template


def build_front_cover_typst(lang: str, wireo: bool = False) -> str:
    """Generates a warm, welcoming, kid-friendly Light Front Cover matching the book's
    interior watercolor-and-ink palette (warm cream `#FBF5E8`, soft amber `#E5A446`,
    coral/terracotta `#D8654F`, calm teal `#2F7D80`, and warm charcoal ink `#231C18`)
    with Blurb 0.125 in (3.175 mm) bleed on all four edges:
      Trim  : 152.40 x 228.60 mm (6.00 x 9.00 in)
      Bleed :   3.175 mm (0.125 in) on top, bottom, left, right
      Total : 158.75 x 234.95 mm (6.25 x 9.25 in -> 1875 x 2775 px @ 300 DPI)
    When `wireo=True`, shifts the card, title, and Mochi artwork toward the outer (right)
    edge with a `23.2 mm` left margin (`3.175 mm` bleed + `20.025 mm` punch-hole safe zone).
    """
    if lang == "en":
        kicker = "KLASTOS EDUCATIONAL SERIES  •  AGES 9–14"
        title_line1 = "Discovering Programming"
        title_line2 = "with KlastScript & Mochi"
        subtitle = "A Hands-On Guide to Algorithms, Geometry,\nElectronics, and Creative Coding on KlastOS"
        tag_chips = ("Algorithms", "Geometry & Games", "Electronics")
    else:
        kicker = "SERIA EDUCAȚIONALĂ KLASTOS  •  9–14 ANI"
        title_line1 = "Descoperă Programarea"
        title_line2 = "cu KlastScript și Mochi"
        subtitle = "Ghid practic de algoritmi, geometrie,\nelectronică și programare creativă pe KlastOS"
        tag_chips = ("Algoritmi", "Geometrie & Jocuri", "Electronică")

    lang_iso = "en" if lang == "en" else "ro"
    sub_escaped = escape_typst_str(subtitle).replace("\\n", " \\ ")
    if wireo:
        page_margin = "(left: 23.2mm, right: 13.5mm, top: 14.5mm, bottom: 14.5mm)"
        inner_inset_x = "4.8mm"
        t1_sz = "18.2pt"
        t2_sz = "19.2pt"
        sub_sz = "9.9pt"
        mochi_w = "59mm"
        chip_sp = "2.1mm"
        chip_in = "(x: 2.8mm, y: 1.2mm)"
        chip_sz = "7.5pt"
    else:
        page_margin = "14.5mm"
        inner_inset_x = "6.5mm"
        t1_sz = "19pt"
        t2_sz = "20.2pt"
        sub_sz = "10.5pt"
        mochi_w = "64mm"
        chip_sp = "2.8mm"
        chip_in = "(x: 3.5mm, y: 1.25mm)"
        chip_sz = "7.9pt"

    return f"""// Auto-generated Blurb 6x9 in Warm Light Front Cover with 0.125 in (3.175 mm) Full Bleed
// Canvas: 158.75 mm x 234.95 mm (6.25 in x 9.25 in = 1875 x 2775 px @ 300 DPI)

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
  width: 158.75mm,
  height: 234.95mm,
  margin: {page_margin},
  fill: bg_cream,
  background: {{
    // Subtle full-bleed notebook coordinate grid matching Mochi's interior illustrations!
    for gx in range(1, 25) {{
      place(top + left, dx: gx * 6.35mm, line(angle: 90deg, length: 234.95mm, stroke: 0.34pt + grid_line))
    }}
    for gy in range(1, 37) {{
      place(top + left, dy: gy * 6.35mm, line(length: 158.75mm, stroke: 0.34pt + grid_line))
    }}
    // Warm top & bottom full-bleed ribbon accents
    place(top + left, rect(width: 100%, height: 5.0mm, fill: warm_amber))
    place(bottom + left, rect(width: 100%, height: 5.0mm, fill: calm_teal))
  }},
)

#set text(
  font: body_font,
  fill: ink_charcoal,
  lang: "{lang_iso}",
  hyphenate: false,
)

// Double-framed warm notebook card safely inside the Blurb trim & punch-hole safe area
#box(
  width: 100%,
  height: 100%,
  fill: rgb(255, 253, 248, 215),
  stroke: 1.8pt + coral_terra,
  radius: 5.5pt,
  inset: 1.9mm,
)[
  #box(
    width: 100%,
    height: 100%,
    stroke: 0.8pt + calm_teal,
    radius: 4pt,
    inset: (x: {inner_inset_x}, y: 7.5mm),
  )[
    #align(center)[
      // Top calm-teal series ribbon pill
      #box(
        fill: calm_teal,
        radius: 11pt,
        inset: (x: 4.2mm, y: 1.7mm),
      )[
        #text(size: 7.3pt, weight: "bold", tracking: 1.0pt, fill: card_cream)[{escape_typst_str(kicker)}]
      ]

      #v(6.5mm)
      #set par(justify: false, leading: 0.34em)
      #text(size: {t1_sz}, weight: "bold", fill: ink_charcoal)[{escape_typst_str(title_line1)}] \\
      #v(1.4mm)
      #text(size: {t2_sz}, weight: "bold", fill: coral_terra)[{escape_typst_str(title_line2)}]

      #v(3.8mm)
      // Playful tri-color divider (amber — coral dot — teal)
      #grid(
        columns: (24mm, 6mm, 24mm),
        align: center + horizon,
        line(length: 100%, stroke: 1.3pt + warm_amber),
        circle(radius: 1.7pt, fill: coral_terra),
        line(length: 100%, stroke: 1.3pt + calm_teal),
      )

      #v(3.8mm)
      #set par(leading: 0.46em)
      #text(size: {sub_sz}, style: "italic", fill: ink_cocoa)[
        {sub_escaped}
      ]

      #v(1fr)
      // Prominent Mochi Medallion with warm amber & teal accent rings
      #box(
        fill: soft_amber,
        stroke: 2.2pt + warm_amber,
        radius: 50%,
        inset: 2.6mm,
      )[
        #box(
          fill: card_cream,
          stroke: 1.0pt + calm_teal,
          radius: 50%,
          inset: 4.8mm,
          clip: true,
        )[
          #image("../assets/klastos_logo_300dpi_warmcover.png", width: {mochi_w})
        ]
      ]
      #v(1fr)

      // Three playful topic chips matching the interior palette
      #stack(
        dir: ltr,
        spacing: {chip_sp},
        box(fill: soft_amber, stroke: 0.65pt + warm_amber, radius: 9pt, inset: {chip_in})[
          #text(size: {chip_sz}, weight: "bold", fill: rgb("#703A08"))[{escape_typst_str(tag_chips[0])}]
        ],
        box(fill: soft_teal, stroke: 0.65pt + calm_teal, radius: 9pt, inset: {chip_in})[
          #text(size: {chip_sz}, weight: "bold", fill: rgb("#114B4E"))[{escape_typst_str(tag_chips[1])}]
        ],
        box(fill: rgb("#FCEAE6"), stroke: 0.65pt + coral_terra, radius: 9pt, inset: {chip_in})[
          #text(size: {chip_sz}, weight: "bold", fill: rgb("#8A2F1E"))[{escape_typst_str(tag_chips[2])}]
        ],
      )

      #v(4.5mm)
      #box(
        fill: coral_terra,
        stroke: 0.75pt + rgb("#A33F2B"),
        radius: 3.8pt,
        inset: (x: 5.5mm, y: 2.2mm),
      )[
        #text(size: 8.8pt, weight: "bold", tracking: 0.7pt, fill: card_cream)[KlastOS Educational Edition]
      ]
      #v(2.4mm)
      #text(size: 7.4pt, weight: "medium", fill: ink_cocoa)[CC BY-SA 4.0  •  GNU GPLv3  •  Raspberry Pi]
    ]
  ]
]
"""


def build_wireo_back_cover_typst(lang: str) -> str:
    """Generates the spineless Blurb Wire-O Back Cover (`6.25 x 9.25 in` / `158.75 x 234.95 mm`
    with `0.125 in` bleed on all sides) and a `23.2 mm` (`3.175 mm` bleed + `20.025 mm` safe zone)
    margin on the RIGHT binding edge where the back cover's Wire-O twin-loop holes are punched."""
    if lang == "en":
        kicker = "DISCOVERING KLASTOS & KLASTSCRIPT  •  WIRE-O LAB EDITION"
        headline = "Real Code. Real Circuits. Instant Bare-Metal Magic."
        blurb_p1 = (
            "What happens when you strip away gigabytes of distractions and boot a pocket-sized "
            "Raspberry Pi straight into a warm, joyful creative studio? Meet *KlastOS* and *Mochi*—an "
            "open-source bare-metal operating system and friendly mascot built so young explorers can "
            "understand how computers truly think from the first keystroke."
        )
        blurb_p2 = (
            "With *KlastScript*, beginners progress step by step from variables, loops, and functions "
            "to plotting live Cartesian geometry and wiring *11 hands-on breadboard electronics projects* "
            "with LEDs, sensors, servos, buzzers, ultrasonic radar, and a mini I2C OLED console."
        )
        feat_hdr = "INSIDE THIS LAY-FLAT WORKBENCH MANUAL"
        feats = (
            ("Instant Bare-Metal Studio", "Boots in under 2 seconds into ShellActor, KlastEdit, and KlastWM."),
            ("KlastScript & 2D Geometry", "Clean beginner syntax with built-in math and live Braille/pixel plotting."),
            ("11 Physical Computing Labs", "Full 300 DPI vector breadboard diagrams, safety nets & shopping checklist."),
            ("Lay-Flat Wire-O Lab Binding", "Stays open flat on your desk right beside your Raspberry Pi & breadboard."),
        )
        lic_hdr = "100% FREE SOFTWARE & OPEN EDUCATIONAL CONTENT"
        cc_sub = "Book Text, Vector Diagrams & Mochi Art"
        gpl_sub = "KlastOS Microkernel & All .ks Scripts"
        hw_footer = "Runs on Raspberry Pi Zero / Zero W / Zero 2 W / 3B+ & QEMU"
    else:
        kicker = "DESCOPERĂ KLASTOS ȘI KLASTSCRIPT  •  EDIȚIE WIRE-O DE LABORATOR"
        headline = "Cod Real. Circuite Reale. Magie Instantanee pe Hardware."
        blurb_p1 = (
            "Ce se întâmplă când elimini gigaocteții de distrageri și pornești un Raspberry Pi "
            "de buzunar direct într-un atelier creativ, prietenos și rapid? Fă cunoștință cu *KlastOS* și "
            "*Mochi* — un sistem de operare bare-metal open-source creat special pentru ca tinerii "
            "exploratori să înțeleagă cum gândește cu adevărat un calculator."
        )
        blurb_p2 = (
            "Cu *KlastScript*, copiii avansează pas cu pas de la variabile, bucle și funcții la "
            "geometrie carteziană interactivă și *11 proiecte practice de electronică pe breadboard* "
            "cu LED-uri, butoane, servomotoare, radar ultrasonic, senzor PIR și ecran OLED I2C."
        )
        feat_hdr = "CE GĂSEȘTI ÎN ACEST MANUAL PRACTIC DE BANC"
        feats = (
            ("Studio Bare-Metal Instantaneu", "Pornește în sub 2 secunde în ShellActor, KlastEdit și KlastWM."),
            ("KlastScript și Geometrie 2D", "Sintaxă clară în română/engleză și grafică Carteziană pe ecran."),
            ("11 Proiecte de Electronică", "Scheme vectoriale 300 DPI pe breadboard, protecții GPIO și listă piese."),
            ("Legătorie Spirală Wire-O", "Stă perfect deschis pe birou, chiar lângă Raspberry Pi și breadboard."),
        )
        lic_hdr = "SOFTWARE LIBER ȘI EDUCAȚIE DESCHISĂ"
        cc_sub = "Textul Cărții, Diagrame & Ilustrații Mochi"
        gpl_sub = "Nucleul KlastOS & Toate Programele .ks"
        hw_footer = "Compatibil cu Raspberry Pi Zero / Zero W / Zero 2 W / 3B+ & QEMU"

    lang_iso = "en" if lang == "en" else "ro"
    feat_items_typ = "\n".join(
        f'        #block(above: 0mm, below: 2.1mm)[#text(size: 8.1pt, weight: "bold", fill: calm_teal)[▸ {escape_typst_str(ft)}] #text(size: 7.9pt, fill: ink_charcoal)[— {escape_typst_str(fd)}]]'
        for ft, fd in feats
    )

    return f"""// Auto-generated Blurb 6x9 in Spineless Wire-O Back Cover with 0.125 in (3.175 mm) Bleed
// Canvas: 158.75 mm x 234.95 mm (6.25 in x 9.25 in = 1875 x 2775 px @ 300 DPI)
// Right Binding Edge Safe Zone: 23.2 mm (3.175 mm bleed + 20.025 mm Wire-O punch safe zone)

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
  width: 158.75mm,
  height: 234.95mm,
  margin: (left: 13.5mm, right: 23.2mm, top: 14.5mm, bottom: 14.5mm),
  fill: bg_cream,
  background: {{
    for gx in range(1, 25) {{
      place(top + left, dx: gx * 6.35mm, line(angle: 90deg, length: 234.95mm, stroke: 0.34pt + grid_line))
    }}
    for gy in range(1, 37) {{
      place(top + left, dy: gy * 6.35mm, line(length: 158.75mm, stroke: 0.34pt + grid_line))
    }}
    place(top + left, rect(width: 100%, height: 5.0mm, fill: warm_amber))
    place(bottom + left, rect(width: 100%, height: 5.0mm, fill: calm_teal))
  }},
)

#set text(
  font: body_font,
  fill: ink_charcoal,
  lang: "{lang_iso}",
  hyphenate: false,
)

#box(
  width: 100%,
  height: 100%,
  fill: rgb(255, 253, 248, 222),
  stroke: 1.8pt + coral_terra,
  radius: 5.5pt,
  inset: 1.9mm,
)[
  #box(
    width: 100%,
    height: 100%,
    stroke: 0.8pt + calm_teal,
    radius: 4pt,
    inset: (x: 5.2mm, y: 6.2mm),
  )[
    #align(center)[
      #box(fill: calm_teal, radius: 10pt, inset: (x: 3.6mm, y: 1.5mm))[
        #text(size: 6.5pt, weight: "bold", tracking: 0.75pt, fill: card_cream)[{escape_typst_str(kicker)}]
      ]
    ]

    #v(4.2mm)
    #grid(
      columns: (auto, 1fr),
      gutter: 3.4mm,
      align: horizon,
      box(fill: soft_amber, stroke: 1.2pt + warm_amber, radius: 50%, inset: 1.4mm)[
        #box(fill: card_cream, radius: 50%, inset: 1.8mm, clip: true)[
          #image("../assets/klastos_logo_300dpi_warmcover.png", width: 14mm)
        ]
      ],
      [
        #set par(leading: 0.36em)
        #text(size: 11.8pt, weight: "bold", fill: coral_terra)[{escape_typst_str(headline)}]
      ],
    )

    #v(3.5mm)
    #line(length: 100%, stroke: 0.7pt + warm_amber)
    #v(3.2mm)

    #set par(justify: true, leading: 0.48em, spacing: 0.75em)
    #text(size: 8.6pt, fill: ink_charcoal)[{blurb_p1}]

    #text(size: 8.6pt, fill: ink_charcoal)[{blurb_p2}]

    #v(3.5mm)
    #set par(justify: false, leading: 0.42em)
    #box(
      width: 100%,
      fill: rgb("#FDF6E7"),
      stroke: (left: 2.6pt + calm_teal, rest: 0.6pt + rgb("#E6BE86")),
      radius: 4pt,
      inset: (x: 3.4mm, y: 2.8mm),
    )[
      #text(size: 7.4pt, weight: "bold", tracking: 0.7pt, fill: rgb("#783607"))[{escape_typst_str(feat_hdr)}]
      #v(2.0mm)
{feat_items_typ}
    ]

    #v(1fr)
    #align(center)[
      #text(size: 6.9pt, weight: "bold", tracking: 0.65pt, fill: ink_cocoa)[{escape_typst_str(lic_hdr)}]
    ]
    #v(2.0mm)
    #grid(
      columns: (1fr, 1fr),
      gutter: 2.8mm,
      box(width: 100%, fill: soft_amber, stroke: 0.7pt + warm_amber, radius: 3.5pt, inset: (x: 2.6mm, y: 2.0mm))[
        #align(center)[
          #text(size: 8.3pt, weight: "bold", fill: rgb("#703A08"))[CC BY-SA 4.0] \\
          #v(0.6mm)
          #text(size: 6.7pt, fill: ink_cocoa)[{escape_typst_str(cc_sub)}]
        ]
      ],
      box(width: 100%, fill: soft_teal, stroke: 0.7pt + calm_teal, radius: 3.5pt, inset: (x: 2.6mm, y: 2.0mm))[
        #align(center)[
          #text(size: 8.3pt, weight: "bold", fill: rgb("#0E4A4D"))[GNU GPLv3] \\
          #v(0.6mm)
          #text(size: 6.7pt, fill: ink_cocoa)[{escape_typst_str(gpl_sub)}]
        ]
      ],
    )
    #v(2.8mm)
    #align(center)[
      #text(size: 7.1pt, weight: "medium", fill: ink_cocoa)[{escape_typst_str(hw_footer)}]
    ]
  ]
]
"""


def main() -> None:
    parser = argparse.ArgumentParser(description="Generate Volume II Typst book & cover files.")
    parser.add_argument(
        "--wireo",
        action="store_true",
        help="Generate Blurb 6x9 Wire-O Softcover interior (22mm gutter, >=72 even pages) & front/back covers.",
    )
    args = parser.parse_args()

    BUILD_DIR.mkdir(parents=True, exist_ok=True)
    # Copy syntax highlighting files into `dist/print/build/` so Typst resolves them cleanly
    for syn_name in ("klastscript.sublime-syntax", "klast_print.tmTheme"):
        shutil.copyfile(TYPST_SYNTAX_DIR / syn_name, BUILD_DIR / syn_name)

    for lang in ("en", "ro"):
        if args.wireo:
            interior_typ = build_interior_typst(lang, wireo=True)
            front_typ = build_front_cover_typst(lang, wireo=True)
            back_typ = build_wireo_back_cover_typst(lang)

            int_path = BUILD_DIR / f"manual-{lang}-wireo.typ"
            fc_path = BUILD_DIR / f"cover-front-{lang}-wireo.typ"
            bc_path = BUILD_DIR / f"cover-back-{lang}-wireo.typ"
            int_path.write_text(interior_typ, encoding="utf-8")
            fc_path.write_text(front_typ, encoding="utf-8")
            bc_path.write_text(back_typ, encoding="utf-8")
            print(
                f"[typst-gen:wireo] Wrote {int_path.relative_to(REPO_ROOT)}, "
                f"{fc_path.relative_to(REPO_ROOT)}, and {bc_path.relative_to(REPO_ROOT)}"
            )
        else:
            interior_typ = build_interior_typst(lang, wireo=False)
            cover_typ = build_front_cover_typst(lang, wireo=False)

            int_path = BUILD_DIR / f"manual-{lang}.typ"
            cov_path = BUILD_DIR / f"cover-front-{lang}.typ"
            int_path.write_text(interior_typ, encoding="utf-8")
            cov_path.write_text(cover_typ, encoding="utf-8")
            print(f"[typst-gen] Wrote {int_path.relative_to(REPO_ROOT)} and {cov_path.relative_to(REPO_ROOT)}")


if __name__ == "__main__":
    main()
