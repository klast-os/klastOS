#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 KlastOS Contributors
"""
Compiles the English (`docs/ai-manual/en/`) and Romanian (`docs/ai-manual/ro/`)
"AI Demystified: Building a Nano-Transformer from Scratch on klastOS & Orange Pi RV2"
(Volume III) manuscripts into Blurb-compliant 6 x 9 in (152.4 x 228.6 mm) Typst book
files (`dist/print/build/ai-manual-{en,ro}.typ`) and matching 300 DPI Blueprint Indigo
(`#0B192C`) Front Cover Typst files (`dist/print/build/ai-cover-front-{en,ro}.typ`).
"""

from __future__ import annotations

import argparse
import re
import shutil
from pathlib import Path

from compile_manual_typst import (
    EMOJI_STRIP_RE,
    escape_typst_str,
    inject_inline_code_wrap_hints,
    normalize_code_block,
    resolve_print_asset,
    strip_emojis,
)

REPO_ROOT = Path(__file__).resolve().parent.parent
AI_MANUAL_DIR = REPO_ROOT / "docs" / "ai-manual"
BUILD_DIR = REPO_ROOT / "dist" / "print" / "build"
TYPST_SYNTAX_DIR = REPO_ROOT / "tools" / "typst"


def discover_ai_chapters(lang: str) -> list[str]:
    lang_dir = AI_MANUAL_DIR / lang
    files = sorted(p.name for p in lang_dir.glob("[0-9][0-9]_*.md"))
    assert files, f"No numbered chapter Markdown files found in {lang_dir}"
    return files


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


def ai_math_to_typst(expr: str) -> str:
    """Converts common LaTeX math expressions in the AI manual into clean, zero-warning Typst math."""
    e = expr.strip()
    exact_map = {
        r"\sum_{i=0}^{d-1} w_i \cdot x_i": "sum_(i=0)^(d - 1) w_i dot x_i",
        r"\sum_{i=0}^{n-1} w_i \cdot x_i": "sum_(i=0)^(n - 1) w_i dot x_i",
        r"\sum_{i=1}^{n} w_i \cdot x_i": "sum_(i=1)^(n) w_i dot x_i",
        r"\sum_{j} e^{z_j / T}": "sum_(j) e^(z_j / T)",
        r"\sum_{j=1}^{V} e^{z_j / T}": "sum_(j=1)^(V) e^(z_j / T)",
        r"\sum_{j=1}^{V} e^{z_j}": "sum_(j=1)^(V) e^(z_j)",
        r"P(t_i) = \frac{e^{z_i / T}}{\sum_{j=1}^{V} e^{z_j / T}}": "P(t_i) = frac(e^(z_i / T), sum_(j=1)^(V) e^(z_j / T))",
        r"P(t_i) = \frac{e^{z_i}}{\sum_{j=1}^{V} e^{z_j}}": "P(t_i) = frac(e^(z_i), sum_(j=1)^(V) e^(z_j))",
        r"\text{Attention}(Q, K, V) = \text{softmax}\left(\frac{Q K^T}{\sqrt{d_k}}\right) V": 'op("Attention")(Q, K, V) = op("softmax")(frac(Q K^T, sqrt(d_k))) V',
        r"\text{score}(q, k) = \frac{q \cdot k}{\sqrt{d_k}}": 'op("score")(q, k) = frac(q dot k, sqrt(d_k))',
        r"s = \frac{\max(|w|)}{127}": "s = frac(max(abs(w)), 127)",
        r"q_i = \text{round}\left(\frac{w_i}{s}\right)": 'q_i = op("round")(frac(w_i, s))',
        r"\hat{w}_i = q_i \times s": "hat(w)_i = q_i times s",
        r"(s_w \cdot s_x) \times \sum_{i=0}^{31} (q_{w,i} \times q_{x,i})": "(s_w dot s_x) times sum_(i=0)^(31) (q_(w, i) times q_(x, i))",
    }
    if e in exact_map:
        return exact_map[e]

    t = e
    t = t.replace(r"\left(", "(").replace(r"\right)", ")")
    t = t.replace(r"\left[", "[").replace(r"\right]", "]")
    t = (
        t.replace(r"\Leftrightarrow", " arrow.l.r.double ")
        .replace(r"\leftrightarrow", " arrow.l.r ")
        .replace(r"\Longrightarrow", " arrow.r.double.long ")
        .replace(r"\longrightarrow", " arrow.r.long ")
        .replace(r"\longleftarrow", " arrow.l.long ")
        .replace(r"\Rightarrow", " arrow.r.double ")
        .replace(r"\rightarrow", " arrow.r ")
        .replace(r"\leftarrow", " arrow.l ")
        .replace(r"\approx", " approx ")
        .replace(r"\times", " times ")
        .replace(r"\cdot", " dot ")
        .replace(r"\odot", " dot.o ")
        .replace(r"\geq", " >= ")
        .replace(r"\leq", " <= ")
        .replace(r"\neq", " != ")
        .replace(r"\pm", " plus.minus ")
        .replace(r"\infty", " infinity ")
        .replace(r"\ldots", " dots.h ")
        .replace(r"\dots", " dots.h ")
    )
    t = re.sub(r"\\ge\b", " >= ", t)
    t = re.sub(r"\\le\b", " <= ", t)
    for fn_op in (
        "max", "min", "exp", "log", "ln", "sin", "cos",
        "sigma", "Sigma", "alpha", "beta", "gamma", "delta", "Delta",
        "theta", "lambda", "mu", "pi", "Omega", "epsilon",
    ):
        t = re.sub(rf"\\{fn_op}(?![A-Za-z])", fn_op, t)
    t = re.sub(r"\\sum_\{([^{}]+)\}\^\{([^{}]+)\}", r"sum_(\1)^(\2)", t)
    t = re.sub(r"\\sum_\{([^{}]+)\}", r"sum_(\1)", t)
    t = re.sub(r"\\sum_([A-Za-z0-9])", r"sum_(\1)", t)
    t = re.sub(r"\\sum\b", "sum", t)
    t = re.sub(r"\\prod\b", "product", t)
    for _ in range(6):
        prev_t = t
        t = re.sub(r"_\{([^{}]+)\}", r"_(\1)", t)
        t = re.sub(r"\^\{([^{}]+)\}", r"^(\1)", t)
        t = re.sub(r"\\hat\{([^{}]+)\}", r"hat(\1)", t)
        t = re.sub(r"\\vec\{([^{}]+)\}", r"arrow(\1)", t)
        t = re.sub(r"\\text\{([^{}]+)\}", r'"\1"', t)
        t = re.sub(
            r"\\mathbf\{([^{}]+)\}",
            lambda m: "bold(" + re.sub(r"(?<=\d),(?=\d)", '","', m.group(1)) + ")",
            t,
        )
        t = re.sub(r"\\sqrt\{([^{}]+)\}", r"sqrt(\1)", t)
        t = re.sub(r"\\frac\{([^{}]+)\}\{([^{}]+)\}", r"frac(\1, \2)", t)
        if t == prev_t:
            break
    t = re.sub(r"\\\|(.+?)\\\|", r"norm(\1)", t)
    t = re.sub(r"\|([^|]+)\|", r"abs(\1)", t)
    t = t.replace("{,}", '","')
    t = t.replace("{", "(").replace("}", ")")
    t = re.sub(r"\s+", " ", t).strip()
    return t


def ai_inline_to_typst(text: str) -> str:
    """Converts Markdown inline formatting (`**bold**`, `*italic*`, `` `code` ``, `[lbl](url)`, `$math$`)
    into safe Typst markup using `ai_math_to_typst`."""
    s = text.replace("&nbsp;", " ")
    s = EMOJI_STRIP_RE.sub("", s)

    tokens: list[str] = []

    def stash(val: str) -> str:
        idx = len(tokens)
        tokens.append(val)
        return f"\x00TOK{idx}\x00"

    def repl_code(m: re.Match[str]) -> str:
        inner = inject_inline_code_wrap_hints(m.group(1))
        escaped = escape_typst_str(inner).replace("\u200b", "\\u{200b}")
        return stash(f'#raw("{escaped}")')

    s = re.sub(r"`([^`]+)`", repl_code, s)

    def repl_math(m: re.Match[str]) -> str:
        t = ai_math_to_typst(m.group(1))
        is_display = m.group(0).startswith("$$")
        return stash(f"$ {t} $" if is_display else f"${t}$")

    s = re.sub(r"\${1,2}([^$]+)\${1,2}", repl_math, s)

    def repl_link(m: re.Match[str]) -> str:
        lbl = m.group(1)
        href = m.group(2).strip()
        lbl_typ = ai_inline_to_typst(lbl)
        if href.startswith(("http://", "https://")):
            return stash(f'#link("{escape_typst_str(href)}")[{lbl_typ}]')
        return stash(lbl_typ)

    s = re.sub(r"\[([^\]]+)\]\(([^)]+)\)", repl_link, s)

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

    def repl_bold_ital(m: re.Match[str]) -> str:
        return stash(f"#strong[#emph[{escape_plain_typst(m.group(1))}]]")

    def repl_ital(m: re.Match[str]) -> str:
        return stash(f"#emph[{escape_plain_typst(m.group(1))}]")

    def repl_bold(m: re.Match[str]) -> str:
        inner_b = re.sub(r"\*([^*\n]+)\*", repl_ital, m.group(1))
        return stash(f"#strong[{escape_plain_typst(inner_b)}]")

    s = re.sub(r"\*\*\*([^*]+)\*\*\*", repl_bold_ital, s)
    s = re.sub(r"\*\*(.+?)\*\*", repl_bold, s)
    s = re.sub(r"\*([^*\n]+)\*", repl_ital, s)
    s = escape_plain_typst(s)

    for _ in range(4):
        if "\x00TOK" not in s:
            break
        for idx, val in enumerate(tokens):
            s = s.replace(f"\x00TOK{idx}\x00", val)

    return s


def render_callout_body(q_lines: list[str]) -> str:
    """Renders multi-paragraph, bulleted, and fenced-code callout lines into clean Typst markup."""
    blocks: list[str] = []
    cur_para: list[str] = []
    cur_list: list[str] = []

    def flush_para() -> None:
        if cur_para:
            blocks.append(ai_inline_to_typst(" ".join(cur_para)))
            cur_para.clear()

    def flush_list() -> None:
        if cur_list:
            blocks.append("\n".join(cur_list))
            cur_list.clear()

    idx = 0
    while idx < len(q_lines):
        ql = q_lines[idx]
        s = ql.strip()
        if not s:
            flush_para()
            flush_list()
            idx += 1
            continue
        if s.startswith("```"):
            flush_para()
            flush_list()
            fence_lang = s[3:].strip().lower()
            code_buf: list[str] = []
            idx += 1
            while idx < len(q_lines) and not q_lines[idx].strip().startswith("```"):
                code_buf.append(q_lines[idx])
                idx += 1
            if idx < len(q_lines):
                idx += 1  # skip closing ```
            if fence_lang in ("lua", "ks", "klastscript"):
                tag = "ks"
            elif fence_lang in ("rust", "c", "python", "py", "bash", "sh", "ini", "toml"):
                tag = "py" if fence_lang == "python" else fence_lang
            else:
                tag = "txt"
            norm_code = normalize_code_block(code_buf, tag, max_cols=53)
            blocks.append(f"````{tag}\n{norm_code}\n````")
            continue
        m_ul = re.match(r"^[-*]\s+(.+)$", s)
        m_ol = re.match(r"^\d+\.\s+(.+)$", s)
        if m_ul:
            flush_para()
            cur_list.append(f"- {ai_inline_to_typst(m_ul.group(1))}")
        elif m_ol:
            flush_para()
            cur_list.append(f"+ {ai_inline_to_typst(m_ol.group(1))}")
        else:
            flush_list()
            cur_para.append(s)
        idx += 1

    flush_para()
    flush_list()
    return "\n\n".join(blocks)


def convert_ai_md_slice_to_typst(lines: list[str], lang: str, allow_pagebreaks: bool = True) -> str:
    typ_blocks: list[str] = []
    i = 0
    while i < len(lines):
        line = lines[i]
        stripped = line.strip()

        if not stripped or stripped == "---":
            i += 1
            continue

        # Fenced code blocks
        if stripped.startswith("```"):
            fence_lang = stripped[3:].strip().lower()
            code_lines: list[str] = []
            i += 1
            while i < len(lines) and not lines[i].strip().startswith("```"):
                code_lines.append(lines[i])
                i += 1
            i += 1
            code_body = "\n".join(code_lines)
            max_line_len = max((len(cl.rstrip()) for cl in code_lines), default=0)

            if fence_lang in ("lua", "ks", "klastscript"):
                tag = "ks"
            elif fence_lang in ("rust", "c", "python", "py", "bash", "sh", "ini", "toml", "asm"):
                tag = "py" if fence_lang == "python" else ("txt" if fence_lang == "asm" else fence_lang)
            else:
                tag = "txt"

            is_ascii_diagram = tag == "txt" and (
                max_line_len > 54
                or "+---" in code_body
                or "--->" in code_body
                or "┌" in code_body
                or "╔" in code_body
            )
            if is_ascii_diagram:
                diag_pt = min(6.0, round(504.0 / max(max_line_len, 1), 2))
                typ_blocks.append(f'#ascii_diagram("{escape_typst_str(code_body)}", font_size: {diag_pt}pt)\n')
            else:
                norm_body = normalize_code_block(code_lines, tag, max_cols=57)
                typ_blocks.append(f"````{tag}\n{norm_body}\n````\n")
            continue

        # Single-line or multi-line display math `$$ ... $$`
        if stripped.startswith("$$"):
            if stripped.endswith("$$") and len(stripped) > 4:
                inner = stripped[2:-2].strip()
                i += 1
            else:
                m_lines: list[str] = [stripped[2:].strip()]
                i += 1
                while i < len(lines) and not lines[i].strip().endswith("$$"):
                    m_lines.append(lines[i].strip())
                    i += 1
                if i < len(lines):
                    tail = lines[i].strip()[:-2].strip()
                    if tail:
                        m_lines.append(tail)
                    i += 1
                inner = " ".join(x for x in m_lines if x)
            typ_blocks.append(f"$ {ai_math_to_typst(inner)} $\n")
            continue

        # Standalone Markdown image `![alt](src)` followed optionally by `*caption*`
        img_m = re.match(r"^!\[([^\]]*)\]\(([^)]+)\)$", stripped)
        if img_m:
            alt_txt, img_src = img_m.group(1), img_m.group(2)
            print_src = resolve_print_asset(img_src)
            i += 1
            cap_txt = alt_txt
            j = i
            while j < len(lines) and not lines[j].strip():
                j += 1
            if j < len(lines) and re.match(r"^\*[^*].+\*$", lines[j].strip()):
                cap_txt = lines[j].strip()[1:-1].strip()
                i = j + 1
            cap_typ = ai_inline_to_typst(cap_txt)
            w_pct = "99%" if print_src.endswith(".svg") else "94%"
            typ_blocks.append(f'#ai_figure("{print_src}", width: {w_pct})[{cap_typ}]\n')
            continue

        # Callout / Blockquote `> ...` -> `💡 Analogy / 💡 Analogie`, `🔍 Under the Hood / 🔍 Sub capotă`, or plain `#ai_quote`
        if stripped.startswith(">"):
            q_lines: list[str] = []
            while i < len(lines) and lines[i].lstrip().startswith(">"):
                raw_q = re.sub(r"^>\s?", "", lines[i].lstrip())
                q_lines.append(raw_q.rstrip())
                i += 1

            kind: str | None = None
            if q_lines and q_lines[0].strip().startswith("[!"):
                tag_u = q_lines[0].strip().upper()
                if any(k in tag_u for k in ("NOTE", "IMPORTANT", "WARN", "CAUTION")):
                    kind = "hood"
                else:
                    kind = "analogy"
                q_lines = q_lines[1:]

            while q_lines and not q_lines[0].strip():
                q_lines.pop(0)

            raw_first = q_lines[0].strip() if q_lines else ""
            raw_first_low = raw_first.lower()
            if "🔍" in raw_first or "under the hood" in raw_first_low or "sub capotă" in raw_first_low or "sub capota" in raw_first_low:
                kind = "hood"
            elif "💡" in raw_first or "analogy" in raw_first_low or "analogie" in raw_first_low:
                kind = "analogy"

            if kind is None:
                body_typ = render_callout_body(q_lines)
                typ_blocks.append(f"#ai_quote[\n{body_typ}\n]\n")
                continue

            box_title_raw = ""
            if q_lines:
                m_bt = re.match(r"^\*\*([^*]+)\*\*\s*(.*)$", q_lines[0].strip())
                if m_bt:
                    box_title_raw = strip_emojis(m_bt.group(1)).rstrip(":")
                    rest_first = m_bt.group(2).strip()
                    if rest_first:
                        q_lines[0] = rest_first
                    else:
                        q_lines = q_lines[1:]

            default_badge = (
                ("Under the Hood" if lang == "en" else "Sub capotă")
                if kind == "hood"
                else ("Analogy" if lang == "en" else "Analogie")
            )

            badge_label = default_badge
            topic_sub = ""
            known_prefixes = ("analogy", "analogie", "under the hood", "sub capotă", "sub capota")
            if box_title_raw:
                if "—" in box_title_raw:
                    left_b, right_t = box_title_raw.split("—", 1)
                    left_b, right_t = left_b.strip(), right_t.strip()
                    if any(k in left_b.lower() for k in known_prefixes):
                        badge_label = left_b
                        topic_sub = right_t
                    else:
                        topic_sub = box_title_raw
                elif ":" in box_title_raw:
                    left_b, right_t = box_title_raw.split(":", 1)
                    left_b, right_t = left_b.strip(), right_t.strip()
                    if any(k in left_b.lower() for k in known_prefixes):
                        badge_label = left_b
                        topic_sub = right_t
                    else:
                        topic_sub = box_title_raw
                elif any(k in box_title_raw.lower() for k in known_prefixes):
                    badge_label = box_title_raw
                else:
                    topic_sub = box_title_raw

            body_typ = render_callout_body(q_lines)
            topic_typ = ai_inline_to_typst(topic_sub) if topic_sub else ""
            fn_name = "under_the_hood_box" if kind == "hood" else "analogy_box"
            typ_blocks.append(
                f'#{fn_name}("{escape_typst_str(badge_label)}", [{topic_typ}])[\n{body_typ}\n]\n'
            )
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
                    col_spec = "(27%, 28%, 45%)"
                elif ncols == 4:
                    col_spec = "(23%, 24%, 24%, 29%)"
                elif ncols == 5:
                    col_spec = "(20%, 19%, 19%, 19%, 23%)"
                else:
                    col_spec = f"({', '.join(['1fr'] * ncols)})"
                hdr_cells = ", ".join(f"[{ai_inline_to_typst(c)}]" for c in parsed_rows[0])
                body_cells: list[str] = []
                for brow in parsed_rows[1:]:
                    padded = (brow + [""] * ncols)[:ncols]
                    for c in padded:
                        body_cells.append(f"[{ai_inline_to_typst(c)}]")
                body_joined = ",\n    ".join(body_cells)
                font_sz = "7.8pt" if ncols >= 4 else "8.5pt"
                typ_blocks.append(
                    f"#ai_table(columns: {col_spec}, font_size: {font_sz}, header: ({hdr_cells},),\n    {body_joined}\n)\n"
                )
            continue

        # Headings `#` .. `####`
        m_hd = re.match(r"^(#{1,4})\s+(.+)$", stripped)
        if m_hd:
            lvl = len(m_hd.group(1))
            raw_title = strip_emojis(m_hd.group(2))
            title_typ = ai_inline_to_typst(raw_title)
            if lvl == 1:
                if allow_pagebreaks:
                    typ_blocks.append(f"#pagebreak(weak: true)\n= {title_typ}\n")
                else:
                    typ_blocks.append(f"= {title_typ}\n")
            elif lvl == 2:
                typ_blocks.append(f"== {title_typ}\n")
            else:
                typ_blocks.append(f"=== {title_typ}\n")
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
                m_ol = re.match(r"^(\s*)\d+\.\s+(.+)$", cur_l)
                if m_ul:
                    indent = "  " if len(m_ul.group(1)) >= 2 else ""
                    ul_lines.append(f"{indent}- {ai_inline_to_typst(m_ul.group(2))}")
                    i += 1
                elif m_ol and len(m_ol.group(1)) >= 2:
                    ul_lines.append(f"  + {ai_inline_to_typst(m_ol.group(2))}")
                    i += 1
                elif cur_l.startswith("  ") and ul_lines:
                    ul_lines[-1] += " " + ai_inline_to_typst(cur_s)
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
                    tag = fence_lang if fence_lang in ("ini", "bash", "rust", "ks") else "txt"
                    norm_list_code = normalize_code_block(c_buf, tag, max_cols=50).splitlines()
                    indented = "\n".join("  " + cl for cl in [f"````{tag}"] + norm_list_code + ["````"])
                    ol_lines.append(indented)
                    continue
                m_ol = re.match(r"^(\s*)\d+\.\s+(.+)$", cur_l)
                m_ul = re.match(r"^(\s*)[-*]\s+(.+)$", cur_l)
                if m_ol:
                    indent = "  " if len(m_ol.group(1)) >= 2 else ""
                    ol_lines.append(f"{indent}+ {ai_inline_to_typst(m_ol.group(2))}")
                    i += 1
                elif m_ul and len(m_ul.group(1)) >= 2:
                    ol_lines.append(f"  - {ai_inline_to_typst(m_ul.group(2))}")
                    i += 1
                elif cur_l.startswith("  ") and ol_lines:
                    ol_lines[-1] += " " + ai_inline_to_typst(cur_s)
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
                or nxt_s.startswith(("```", "#", ">", "|", "![", "$$"))
                or re.match(r"^[-*]\s+", nxt_s)
                or re.match(r"^\d+\.\s+", nxt_s)
            ):
                break
            p_lines.append(nxt_s)
            i += 1
        typ_blocks.append(ai_inline_to_typst(" ".join(p_lines)) + "\n")

    return "\n".join(typ_blocks)


def convert_ai_chapters_to_typst(lang: str) -> str:
    chapter_files = discover_ai_chapters(lang)
    typ_parts: list[str] = []

    for idx, fname in enumerate(chapter_files, 1):
        md_path = AI_MANUAL_DIR / lang / fname
        lines = md_path.read_text(encoding="utf-8").splitlines()

        # Check for optional Part header banner at top of file:
        #   # <Book Title>
        #   **Part I: ...**
        i = 0
        part_sub = ""
        if (
            len(lines) >= 3
            and lines[0].strip().startswith("# ")
            and not re.match(r"^#\s+(Chapter|Capitolul)\b", lines[0].strip(), flags=re.IGNORECASE)
        ):
            probe = 1
            while probe < len(lines) and (
                not lines[probe].strip()
                or lines[probe].strip().startswith(("**Part", "**Partea"))
                or lines[probe].strip() == "---"
            ):
                if lines[probe].strip().startswith(("**Part", "**Partea")):
                    part_sub = strip_emojis(lines[probe].strip().strip("*")).strip()
                probe += 1
            if part_sub:
                i = probe

        if part_sub:
            intro_lines: list[str] = []
            while i < len(lines) and not re.match(r"^#\s+", lines[i].strip()):
                intro_lines.append(lines[i])
                i += 1

            if ":" in part_sub:
                p_kicker, p_title = (seg.strip() for seg in part_sub.split(":", 1))
            else:
                p_kicker = f"Part {idx}" if lang == "en" else f"Partea {idx}"
                p_title = part_sub

            intro_heading_typ = ""
            cleaned_intro: list[str] = []
            saw_first = False
            for il in intro_lines:
                ils = il.strip()
                if not saw_first and not ils:
                    continue
                if not saw_first and ils.startswith("### "):
                    intro_heading_typ = ai_inline_to_typst(strip_emojis(ils[4:].strip()))
                    saw_first = True
                    continue
                saw_first = True
                cleaned_intro.append(il)

            intro_body_typ = convert_ai_md_slice_to_typst(cleaned_intro, lang, allow_pagebreaks=False).strip()
            p_title_typ = ai_inline_to_typst(p_title)
            has_intro_lit = "true" if intro_body_typ else "false"
            intro_arg = f"[\n{intro_body_typ}\n]" if intro_body_typ else "[]"
            typ_parts.append(
                f'#part_title_page("{escape_typst_str(p_kicker)}", [{p_title_typ}], '
                f'[{intro_heading_typ}], has_intro: {has_intro_lit}){intro_arg}\n'
            )

        rest_typ = convert_ai_md_slice_to_typst(lines[i:], lang, allow_pagebreaks=True)
        typ_parts.append(rest_typ)

    return "\n".join(typ_parts)


def build_ai_interior_typst(lang: str, wireo: bool = False) -> str:
    body_markup = convert_ai_chapters_to_typst(lang)
    lang_iso = "en" if lang == "en" else "ro"
    body_fill = "black" if wireo else "luma(14)"
    code_fill = "black" if wireo else "luma(15)"

    if wireo:
        trim_spec_en = "*Trim Specification:* Blurb Wire-O Softcover 6 × 9 in (152.4 × 228.6 mm), 22 mm Punch-Safe Gutter \\\\"
        trim_spec_ro = "*Format tipar:* Blurb Wire-O Softcover 6 × 9 in (152.4 × 228.6 mm), Margine Spirală 22 mm \\\\"
        margin_block = """    inside: 22mm,
    outside: 14.5mm,
    top: 15.5mm,
    bottom: 15.5mm,"""
    else:
        trim_spec_en = "*Trim Specification:* Blurb Trade Book 6 × 9 in (152.4 × 228.6 mm), Asymmetric Duplex Margins \\\\"
        trim_spec_ro = "*Format tipar:* Blurb Trade Book 6 × 9 in (152.4 × 228.6 mm), Margini Oglindă Duplex \\\\"
        margin_block = """    inside: 20mm,
    outside: 15mm,
    top: 16mm,
    bottom: 16mm,"""

    if lang == "en":
        vol_tag = "VOLUME III  •  AI SYSTEMS & EMBEDDED TRANSFORMERS"
        main_title = "AI Demystified"
        sub_title = "Building a Nano-Transformer from Scratch on klastOS & Orange Pi RV2"
        running_title = "AI Demystified: Nano-Transformers on klastOS & Orange Pi RV2"
        series_badge = "klastOS AI & RISC-V Systems Edition"
        toc_title = "Contents"
        notes_title = "AI & Tensor Architecture Lab Notes"
        notes_hint = "Reserved dot-grid worksheet for token embeddings, attention matrices, INT8 scales, and RVV 1.0 vector lanes."
        lab_notes_title = "AI & Vector Hardware Lab Notes"
        lab_proj_lbl = "Model / Layer:"
        lab_date_lbl = "Date:"
        lab_grid_lbl = "Embedding Map, Self-Attention Matrix & RVV 256-Bit Register Sketch Grid"
        lab_obs_lbl = "Quantization Scales, Perplexity & Hardware Cycle Notes:"
        lab_footer_lbl = "Mochi's Nano-Transformer & RISC-V Lab Notebook"
        colophon = """
#text(size: 11.2pt, weight: "bold")[AI Demystified: Building a Nano-Transformer from Scratch on klastOS & Orange Pi RV2] \\
#text(size: 8.8pt, style: "italic", fill: luma(60))[Volume III of the klastOS Open Documentation Suite • Release v0.1.0 "Mochi"]

#v(2.5mm)
#text(size: 8.2pt)[
  *First Print Edition* — Companion Volume to *KlastOS System Manual* & *Discovering Programming with KlastScript* \\
  """ + trim_spec_en + """
  *Target Hardware:* RISC-V (`RV64GCV` / SpacemiT K1 Orange Pi RV2, 256-bit RVV 1.0) & ARM (`BCM2835` / `BCM2837`)
]

#v(3mm)
#line(length: 100%, stroke: 0.5pt + luma(150))
#v(2.5mm)

#text(size: 9pt, weight: "bold")[Dual Open-Source & Open-Documentation Licensing]

#v(1.5mm)
#block(fill: luma(245), stroke: 0.5pt + luma(170), radius: 3pt, inset: 3mm, width: 100%)[
  #text(size: 8.2pt)[
    *1. Book Prose, Pedagogical Analogies & Vector Diagrams — CC BY-SA 4.0* \\
    © 2026 KlastOS Project Contributors. All instructional text, tables, and 300 DPI vector SVG diagrams in this volume are licensed under the *Creative Commons Attribution-ShareAlike 4.0 International License (`CC BY-SA 4.0`)*: \\
    #link("https://creativecommons.org/licenses/by-sa/4.0/")[#raw("https://creativecommons.org/licenses/by-sa/4.0/")] \\
    `CC BY-SA 4.0` is officially certified compatible with `GNU GPLv3`, allowing open educational manuals and free operating system source code to evolve together.
  ]
]

#v(1.8mm)
#block(fill: luma(245), stroke: 0.5pt + luma(170), radius: 3pt, inset: 3mm, width: 100%)[
  #text(size: 8.2pt)[
    *2. klastOS Kernel, Nano-Transformer Code & Examples — GNU GPLv3* \\
    © 2026 KlastOS Project Contributors. The *klastOS* operating system microkernel, `INT8` tensor & RVV 1.0 inference routines, KlastScript/Rust code listings, and official *Mochi* mascot software assets are free software licensed under the *GNU General Public License v3.0 or later (`GNU GPLv3`)*: \\
    #link("https://www.gnu.org/licenses/gpl-3.0.html")[#raw("https://www.gnu.org/licenses/gpl-3.0.html")]
  ]
]

#v(2.2mm)
#text(size: 8pt, fill: luma(35))[
  *Freedom to Share, Teach & Remix:* You are encouraged to redistribute, print study editions, translate, and adapt both this book and the klastOS codebase—for university labs, developer workshops, or self-study—provided you credit the *KlastOS Project* and official mascot *Mochi* under the `CC BY-SA 4.0` and `GNU GPLv3+` licenses. Orange Pi is a trademark of Shenzhen Xunlong Software Co., Ltd.; RISC-V is a trademark of RISC-V International.
]
"""
    else:
        vol_tag = "VOLUMUL III  •  INTELIGENȚĂ ARTIFICIALĂ ȘI TRANSFORMERE EMBEDDED"
        main_title = "AI Demistificat"
        sub_title = "Construirea unui Nano-Transformer de la Zero pe klastOS și Orange Pi RV2"
        running_title = "AI Demistificat: Nano-Transformere pe klastOS și Orange Pi RV2"
        series_badge = "klastOS AI & RISC-V Systems Edition"
        toc_title = "Cuprins"
        notes_title = "Note de Laborator: AI și Arhitecturi Tensoriale"
        notes_hint = "Grilă tehnică rezervată pentru hărți de embeddings, matrice Self-Attention, factori de scală INT8 și registre RVV 1.0."
        lab_notes_title = "Notițe de Laborator AI și Vectori RISC-V"
        lab_proj_lbl = "Model / Strat:"
        lab_date_lbl = "Data:"
        lab_grid_lbl = "Grilă pentru Embeddings, Matrice Self-Attention și Registre RVV 256 Biți"
        lab_obs_lbl = "Factori de Cuantizare INT8, Temperatură și Cicluri Procesor:"
        lab_footer_lbl = "Caietul de Laborator Nano-Transformer & RISC-V Mochi"
        colophon = """
#text(size: 11.2pt, weight: "bold")[AI Demistificat: Construirea unui Nano-Transformer de la Zero pe klastOS și Orange Pi RV2] \\
#text(size: 8.8pt, style: "italic", fill: luma(60))[Volumul III al Colecției Deschise de Documentație klastOS • Versiunea v0.1.0 „Mochi”]

#v(2.5mm)
#text(size: 8.2pt)[
  *Prima ediție tipărită* — Volum pereche cu *Manualul de Sistem KlastOS* și *Descoperă Programarea cu KlastScript* \\
  """ + trim_spec_ro + """
  *Arhitecturi țintă:* RISC-V (`RV64GCV` / SpacemiT K1 Orange Pi RV2, RVV 1.0 pe 256 biți) și ARM (`BCM2835` / `BCM2837`)
]

#v(3mm)
#line(length: 100%, stroke: 0.5pt + luma(150))
#v(2.5mm)

#text(size: 9pt, weight: "bold")[Licențiere Deschisă Dublă — Documentație și Software Liber]

#v(1.5mm)
#block(fill: luma(245), stroke: 0.5pt + luma(170), radius: 3pt, inset: 3mm, width: 100%)[
  #text(size: 8.2pt)[
    *1. Textul Cărții, Analogiile și Diagramele Vectoriale — CC BY-SA 4.0* \\
    © 2026 Contribuitorii Proiectului KlastOS. Întregul text explicativ, tabelele și diagramele vectoriale SVG la 300 DPI din acest volum sunt distribuite sub licența *Creative Commons Atribuire–Distribuire în Condiții Identice 4.0 Internațional (`CC BY-SA 4.0`)*: \\
    #link("https://creativecommons.org/licenses/by-sa/4.0/")[#raw("https://creativecommons.org/licenses/by-sa/4.0/")] \\
    Licența `CC BY-SA 4.0` este compatibilă oficial cu `GNU GPLv3`.
  ]
]

#v(1.8mm)
#block(fill: luma(245), stroke: 0.5pt + luma(170), radius: 3pt, inset: 3mm, width: 100%)[
  #text(size: 8.2pt)[
    *2. Nucleul klastOS, Codul Nano-Transformer și Exemplele — GNU GPLv3* \\
    © 2026 Contribuitorii Proiectului KlastOS. Sistemul de operare *klastOS*, rutinele de inferență `INT8` și RVV 1.0, listările de cod Rust/KlastScript și resursele software ale mascotei oficiale *Mochi* sunt software liber sub *GNU General Public License v3.0 sau orice versiune ulterioară (`GNU GPLv3`)*: \\
    #link("https://www.gnu.org/licenses/gpl-3.0.html")[#raw("https://www.gnu.org/licenses/gpl-3.0.html")]
  ]
]

#v(2.2mm)
#text(size: 8pt, fill: luma(35))[
  *Atribuire și Libertatea de Remixare:* Aveți libertatea deplină de a redistribui, tipări, traduce și adapta atât acest manual, cât și codul sursă klastOS — pentru cursuri, ateliere tehnice sau studiu individual — păstrând atribuirea către *Proiectul KlastOS* și mascota oficială *Mochi* sub aceleași licențe libere (`CC BY-SA 4.0` și `GNU GPLv3+`). Orange Pi este marcă a Shenzhen Xunlong Software Co., Ltd.; RISC-V este marcă a RISC-V International.
]
"""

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
      [#text(size: 10.2pt, weight: "bold", fill: black)[{escape_typst_str(lab_notes_title)}]],
      [#text(size: 7.5pt, fill: luma(60))[*{escape_typst_str(lab_proj_lbl)}* #box(width: 23mm, stroke: (bottom: 0.45pt + luma(120)))[] #h(2mm) *{escape_typst_str(lab_date_lbl)}* #box(width: 15mm, stroke: (bottom: 0.45pt + luma(120)))[]]],
    )
    #v(1.6mm)
    #text(size: 7.5pt, style: "italic", fill: luma(75))[{escape_typst_str(lab_grid_lbl)}]
    #v(1.4mm)
    #box(width: 100%, height: 98mm, stroke: 0.55pt + luma(145), radius: 2.2pt, inset: 3.2mm, fill: white)[
      #grid(
        columns: (1fr,) * 18,
        rows: (1fr,) * 16,
        ..range(18 * 16).map(_ => align(center + horizon)[#circle(radius: 0.38pt, fill: luma(160))])
      )
    ]
    #v(3.0mm)
    #text(size: 7.9pt, weight: "bold", fill: luma(35))[{escape_typst_str(lab_obs_lbl)}]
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
    cur_pg
  }}
  let needed = target_pg - cur_pg
  for _ in range(needed) {{
    wireo_lab_notes_page()
  }}
}}
"""
    else:
        padding_section = """// ============================================================================
// BLURB 6x9 SIGNATURE PADDING (ENSURE TOTAL PAGE COUNT IS DIVISIBLE BY 6 & >= 24)
// ============================================================================
#metadata("end-of-content") <end-of-content>
#context {
  let cur_pg = locate(<end-of-content>).page()
  let target_pg = if cur_pg < 24 {
    24
  } else {
    let rem = calc.rem(cur_pg, 6)
    if rem == 0 { cur_pg } else { cur_pg + (6 - rem) }
  }
  let needed = target_pg - cur_pg
  for _ in range(needed) {
    notes_grid_page()
  }
}
"""

    return f"""// Auto-generated Blurb 6x9 in (152.4 x 228.6 mm) Volume III AI & Nano-Transformer Manuscript
// Edition: {lang_iso.upper()} ({'Wire-O Softcover' if wireo else 'Trade Paperback'})

#let body_font = sys.inputs.at("body_font", default: "Helvetica Neue")
#let emoji_font = sys.inputs.at("emoji_font", default: "Apple Color Emoji")
#let use_native_emoji = sys.inputs.at("has_emoji", default: "1") == "1"
#let book_title_str = "{escape_typst_str(running_title)}"

#set document(
  title: "{escape_typst_str(running_title)}",
  author: "KlastOS Project Contributors",
)

#set text(
  font: if use_native_emoji {{ (body_font, emoji_font) }} else {{ body_font }},
  size: 10pt,
  fill: {body_fill},
  lang: "{lang_iso}",
  hyphenate: true,
)

#set par(
  leading: 0.54em,
  spacing: 0.94em,
  justify: true,
)

#set list(indent: 2.8mm, body-indent: 1.8mm, marker: ([#text(fill: rgb("#132B4C"))[•]], [#text(fill: luma(80))[–]]))
#set enum(indent: 2.8mm, body-indent: 1.8mm)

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
    let chap_here = query(selector(heading.where(level: 1))).any(h => h.location().page() == pg)
    if (chap_here or is_part) and not is_lab {{
      return
    }}
    let prev_chaps = query(selector(heading.where(level: 1)).before(here()))
    let cur_chap = if is_lab {{ [{escape_typst_str(lab_notes_title)}] }} else if prev_chaps.len() > 0 {{ prev_chaps.last().body }} else {{ [] }}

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
    let is_lab = query(selector(<lab-notes-pg>)).any(m => m.location().page() == pg)
    set text(size: 8.3pt, fill: luma(65), weight: "medium")
    if is_lab {{
      let mochi_badge = box()[
        #box(baseline: 28%, image("../assets/klastos_logo_300dpi.png", height: 4.8mm))
        #h(1.4mm)
        #text(size: 7.3pt, style: "italic", fill: luma(78))[{escape_typst_str(lab_footer_lbl)}]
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

// Monospace styling (`8.5pt` DejaVu Sans Mono matching Volumes I & II)
#show raw: set text(font: "DejaVu Sans Mono", size: 8.5pt)
#show raw: set raw(theme: "klast_print.tmTheme")
#show raw.where(lang: "ks"): set raw(
  syntaxes: "klastscript.sublime-syntax",
  theme: "klast_print.tmTheme",
)

#show raw.where(block: false): it => {{
  if it.text.len() <= 11 and not it.text.contains(" ") {{
    box(
      fill: luma(242),
      stroke: 0.35pt + luma(205),
      inset: (x: 1.1mm, y: 0.15mm),
      outset: (y: 0.65mm),
      radius: 1.6pt,
      it,
    )
  }} else {{
    highlight(
      fill: luma(242),
      stroke: 0.35pt + luma(205),
      radius: 1.6pt,
      extent: 0.8pt,
      it,
    )
  }}
}}

#show raw.where(block: true): it => {{
  if it.lang == "diagram" {{
    return it
  }}
  set par(justify: false, leading: 0.45em)
  block(
    width: 100%,
    fill: luma(247),
    stroke: (left: 2.2pt + rgb("#1B4D7E"), top: 0.45pt + luma(185), right: 0.45pt + luma(185), bottom: 0.45pt + luma(185)),
    radius: (right: 2.2pt, left: 0.6pt),
    inset: (x: 2.8mm, y: 2.4mm),
    breakable: true,
    [#set text(font: "DejaVu Sans Mono", size: 8.2pt, fill: {code_fill}); #it],
  )
}}

#let ascii_diagram(content_str, font_size: 6.0pt) = {{
  set par(justify: false, leading: 0.35em)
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
    #show raw: set text(font: "DejaVu Sans Mono", size: font_size, fill: luma(15))
    #raw(content_str, block: true, lang: "diagram")
  ]
}}

#show heading: set text(hyphenate: false)
#show outline.entry: set text(hyphenate: false)

#show heading.where(level: 1): it => {{
  pagebreak(weak: true)
  set par(justify: false)
  v(1mm)
  block(width: 100%, breakable: false, below: 4.2mm)[
    #text(size: 15pt, weight: "bold", fill: rgb("#0F223D"))[#it.body]
    #v(1.7mm)
    #line(length: 100%, stroke: 1.3pt + rgb("#D97724"))
  ]
}}

#show heading.where(level: 2): it => {{
  set par(justify: false)
  block(breakable: false, above: 5.2mm, below: 2.4mm)[
    #text(size: 11.6pt, weight: "bold", fill: rgb("#132B4C"))[#it.body]
  ]
}}

#show heading.where(level: 3): it => {{
  set par(justify: false)
  block(breakable: false, above: 3.8mm, below: 1.8mm)[
    #text(size: 10.2pt, weight: "bold", fill: luma(28))[#it.body]
  ]
}}

// Full-Page Part Divider Page
#let part_title_page(kicker_str, title_body, intro_heading_body, has_intro: false, intro_body) = {{
  pagebreak(weak: true)
  block(width: 100%, height: 100%, breakable: false)[
    #metadata("part-divider") <part-divider-pg>
    #set text(hyphenate: false)
    #v(1fr)
    #align(center)[
      #box(
        fill: rgb("#132B4C"),
        stroke: 0.8pt + rgb("#0B192C"),
        radius: 14pt,
        inset: (x: 5.5mm, y: 2.1mm),
      )[
        #text(size: 9.8pt, weight: "bold", tracking: 1.3pt, fill: rgb("#F4F7FB"))[#upper(kicker_str)]
      ]
      #v(5.2mm)
      #block(width: 94%)[
        #set par(justify: false, leading: 0.38em)
        #text(size: 20pt, weight: "bold", fill: rgb("#0F223D"))[#title_body]
      ]
      #v(4.5mm)
      #grid(
        columns: (26mm, 7mm, 26mm),
        align: center + horizon,
        line(length: 100%, stroke: 1.3pt + rgb("#D97724")),
        circle(radius: 2.0pt, fill: rgb("#1F7A7E")),
        line(length: 100%, stroke: 1.3pt + rgb("#132B4C")),
      )
    ]
    #if has_intro {{
      v(6.2mm)
      block(
        width: 100%,
        fill: rgb("#F5F8FC"),
        stroke: (
          left: 3.0pt + rgb("#132B4C"),
          top: 0.6pt + rgb("#C6D4E6"),
          right: 0.6pt + rgb("#C6D4E6"),
          bottom: 0.6pt + rgb("#C6D4E6"),
        ),
        radius: 4.5pt,
        inset: (x: 4.6mm, y: 4.0mm),
      )[
        #if intro_heading_body != [] {{
          set par(justify: false)
          text(size: 10.8pt, weight: "bold", fill: rgb("#132B4C"))[#intro_heading_body]
          v(1.6mm)
        }}
        #set text(size: 9.4pt, fill: luma(22), hyphenate: true)
        #set par(justify: true, leading: 0.51em, spacing: 0.8em)
        #intro_body
      ]
    }}
    #v(1.2fr)
  ]
}}

#let ai_figure(path, width: 99%, caption_body) = {{
  block(width: 100%, breakable: false, above: 3.2mm, below: 3.8mm)[
    #align(center)[
      #box(stroke: 0.5pt + luma(175), radius: 2.5pt, clip: true, inset: 0.9mm, fill: white)[
        #image(path, width: width)
      ]
      #v(1.3mm)
      #set par(justify: false, leading: 0.43em)
      #text(size: 8.2pt, style: "italic", fill: luma(65))[#caption_body]
    ]
  ]
}}

// Callout Box 1: 💡 Analogy / 💡 Analogie (Warm Amber & Honey Cream)
#let analogy_box(badge_str, topic_body, body) = {{
  let icon_el = if use_native_emoji {{
    text(font: (emoji_font, body_font), size: 9.0pt)[💡]
  }} else {{
    box(baseline: 15%, circle(radius: 3.1pt, fill: rgb("#E5A446"), stroke: 0.5pt + rgb("#8A450D")))
  }}
  block(
    width: 100%,
    fill: rgb("#FDF6E7"),
    stroke: (
      left: 3.1pt + rgb("#D97724"),
      top: 0.6pt + rgb("#E6BE86"),
      right: 0.6pt + rgb("#E6BE86"),
      bottom: 0.6pt + rgb("#E6BE86"),
    ),
    radius: 4pt,
    inset: (x: 3.3mm, y: 2.6mm),
    above: 3.3mm,
    below: 3.5mm,
    breakable: false,
  )[
    #set par(justify: false)
    #box(
      fill: rgb("#FCE3B4"),
      stroke: 0.6pt + rgb("#D97724"),
      radius: 10pt,
      inset: (x: 2.4mm, y: 0.85mm),
    )[
      #icon_el #h(0.8mm) #text(size: 8.4pt, weight: "bold", fill: rgb("#783607"))[#badge_str]
    ]
    #if topic_body != [] {{
      h(1.5mm)
      text(size: 8.9pt, weight: "bold", fill: rgb("#632E08"))[#topic_body]
    }}
    #v(1.3mm)
    #set par(justify: true, leading: 0.49em, spacing: 0.72em)
    #set text(size: 9.1pt, fill: rgb("#2B2118"))
    #body
  ]
}}

// Callout Box 2: 🔍 Under the Hood / 🔍 Sub capotă (Crisp Blueprint Teal-Slate)
#let under_the_hood_box(badge_str, topic_body, body) = {{
  let icon_el = if use_native_emoji {{
    text(font: (emoji_font, body_font), size: 9.0pt)[🔍]
  }} else {{
    box(baseline: 15%, circle(radius: 3.1pt, fill: rgb("#1F7A7E"), stroke: 0.6pt + rgb("#0E4A4D")))
  }}
  block(
    width: 100%,
    fill: rgb("#ECF6F8"),
    stroke: (
      left: 3.1pt + rgb("#1B6B7A"),
      top: 0.6pt + rgb("#8EC3CE"),
      right: 0.6pt + rgb("#8EC3CE"),
      bottom: 0.6pt + rgb("#8EC3CE"),
    ),
    radius: 4pt,
    inset: (x: 3.3mm, y: 2.6mm),
    above: 3.3mm,
    below: 3.5mm,
    breakable: true,
  )[
    #set par(justify: false)
    #box(
      fill: rgb("#CFE8EE"),
      stroke: 0.6pt + rgb("#1B6B7A"),
      radius: 10pt,
      inset: (x: 2.4mm, y: 0.85mm),
    )[
      #icon_el #h(0.8mm) #text(size: 8.4pt, weight: "bold", fill: rgb("#0D434F"))[#badge_str]
    ]
    #if topic_body != [] {{
      h(1.5mm)
      text(size: 8.9pt, weight: "bold", fill: rgb("#0F3D4C"))[#topic_body]
    }}
    #v(1.3mm)
    #set par(justify: true, leading: 0.49em, spacing: 0.72em)
    #set text(size: 9.1pt, fill: rgb("#14262E"))
    #body
  ]
}}

#let ai_quote(body) = {{
  block(
    width: 100%,
    fill: rgb("#F5F8FC"),
    stroke: (left: 2.6pt + rgb("#132B4C")),
    radius: (right: 3pt),
    inset: (x: 3.4mm, y: 2.3mm),
    above: 2.8mm,
    below: 3.0mm,
  )[
    #set text(size: 9.4pt, style: "italic", fill: rgb("#0F223D"))
    #body
  ]
}}

#let ai_table(columns: (), font_size: 8.3pt, header: (), ..cells) = {{
  set text(size: font_size)
  set par(justify: false, leading: 0.40em)
  block(width: 100%, above: 2.8mm, below: 3.5mm, breakable: true)[
    #table(
      columns: columns,
      inset: (x: 1.9mm, y: 1.6mm),
      stroke: 0.4pt + luma(175),
      fill: (_, row) => if row == 0 {{ rgb("#E6EEF7") }} else if calc.odd(row) {{ white }} else {{ luma(249) }},
      table.header(..header.map(h => strong(h))),
      ..cells,
    )
  ]
}}

#let notes_grid_page() = {{
  pagebreak()
  set par(justify: false)
  block(width: 100%)[
    #text(size: 10.5pt, weight: "bold", fill: rgb("#132B4C"))[{escape_typst_str(notes_title)}]
    #v(0.8mm)
    #text(size: 8.3pt, style: "italic", fill: luma(85))[{escape_typst_str(notes_hint)}]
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
// PAGE 1 (RECTO): VOLUME III TITLE PAGE
// ============================================================================
#block(width: 100%, height: 100%)[
  #set par(justify: false)
  #set text(hyphenate: false)
  #align(center)[
    #v(4mm)
    #text(size: 6.6pt, weight: "bold", tracking: 0.85pt, fill: rgb("#1B6B7A"))[{escape_typst_str(vol_tag)}]
    #v(3mm)
    #line(length: 44mm, stroke: 0.8pt + rgb("#D97724"))
    #v(5.5mm)
    #text(size: 25pt, weight: "bold", tracking: 0.4pt, fill: rgb("#0F223D"))[{escape_typst_str(main_title)}]
    #v(3.5mm)
    #block(width: 90%)[
      #set par(leading: 0.44em)
      #text(size: 11.2pt, style: "italic", fill: luma(50))[{escape_typst_str(sub_title)}]
    ]
    #v(10mm)
    #image("../assets/klastos_logo_300dpi.png", width: 62mm)
    #v(1fr)
    #box(
      fill: rgb("#0F223D"),
      stroke: 0.8pt + rgb("#D97724"),
      radius: 2.8pt,
      inset: (x: 4.8mm, y: 2.0mm),
    )[
      #text(size: 8.2pt, weight: "bold", tracking: 0.45pt, fill: rgb("#F4F7FB"))[{escape_typst_str(series_badge)}]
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
  #text(size: 14.5pt, weight: "bold", fill: rgb("#0F223D"))[{escape_typst_str(toc_title)}]
  #v(1.5mm)
  #line(length: 100%, stroke: 1.1pt + rgb("#D97724"))
  #v(3mm)
  #set text(size: 8.9pt)
  #outline(
    title: none,
    indent: 3.8mm,
    depth: 2,
  )
]

// ============================================================================
// MAIN VOLUME CHAPTERS
// ============================================================================
#pagebreak()
#in_main_body.update(true)

{body_markup}

{padding_section}
"""


def build_ai_front_cover_typst(lang: str, wireo: bool = False) -> str:
    """Generates the Volume III Deep Blueprint Indigo (`#0B192C`) Front Cover with RISC-V Amber
    (`#F59E0B`) & Vector Cyan-Teal (`#38BDF8`) accents, crisp `#F4F7FB` Mochi contour, and Blurb
    0.125 in (3.175 mm) full bleed (`158.75 x 234.95 mm` = `6.25 x 9.25 in` = `1875 x 2775 px @ 300 DPI`)."""
    if lang == "en":
        kicker = "KLASTOS COMPUTING SERIES  •  VOLUME III"
        hero_title = "AI Demystified"
        subtitle = "Building a Nano-Transformer from Scratch\non klastOS & Orange Pi RV2"
        chips = ("Transformers & QKV", "INT8 Quantization", "RISC-V RVV 1.0")
        badge = "klastOS AI & RISC-V Systems Edition"
        footer = "CC BY-SA 4.0  •  GNU GPLv3  •  SpacemiT K1 (RV64GCV) & ARM"
    else:
        kicker = "SERIA KLASTOS  •  VOLUMUL III"
        hero_title = "AI Demistificat"
        subtitle = "Construirea unui Nano-Transformer de la Zero\npe klastOS și Orange Pi RV2"
        chips = ("Transformere & QKV", "Cuantizare INT8", "RISC-V RVV 1.0")
        badge = "klastOS AI & RISC-V Systems Edition"
        footer = "CC BY-SA 4.0  •  GNU GPLv3  •  SpacemiT K1 (RV64GCV) & ARM"

    lang_iso = "en" if lang == "en" else "ro"
    sub_typ = " \\ ".join(escape_typst_str(part) for part in subtitle.split("\n"))
    if wireo:
        page_margin = "(left: 23.2mm, right: 13.5mm, top: 14.5mm, bottom: 14.5mm)"
        inner_x = "5.0mm"
        hero_sz = "24.2pt"
        sub_sz = "9.8pt"
        scene_w = "88mm"
        scene_h = "76mm"
        mochi_w = "46mm"
        mochi_dy = "31mm"
        chip_sp = "2.0mm"
        chip_sz = "7.0pt"
    else:
        page_margin = "14.5mm"
        inner_x = "6.5mm"
        hero_sz = "26.2pt"
        sub_sz = "10.4pt"
        scene_w = "98mm"
        scene_h = "84mm"
        mochi_w = "52mm"
        mochi_dy = "34mm"
        chip_sp = "2.5mm"
        chip_sz = "7.4pt"

    return f"""// Auto-generated Volume III Deep Blueprint Indigo (#0B192C) Front Cover w/ 0.125" Bleed
// Canvas: 158.75 mm x 234.95 mm (6.25 in x 9.25 in = 1875 x 2775 px @ 300 DPI)

#let body_font    = sys.inputs.at("body_font", default: "Helvetica Neue")
#let bg_indigo    = rgb("#0B192C")
#let grid_subtle  = rgb("#132946")
#let fg_ivory     = rgb("#F4F7FB")
#let fg_muted     = rgb("#A5B8D0")
#let accent_amber = rgb("#F59E0B")
#let accent_cyan  = rgb("#38BDF8")
#let pill_dark    = rgb("#132B4C")

#set page(
  width: 158.75mm,
  height: 234.95mm,
  margin: {page_margin},
  fill: bg_indigo,
  background: {{
    // Subtle blueprint vector coordinate grid
    for gx in range(1, 25) {{
      place(top + left, dx: gx * 6.35mm, line(angle: 90deg, length: 234.95mm, stroke: 0.3pt + grid_subtle))
    }}
    for gy in range(1, 37) {{
      place(top + left, dy: gy * 6.35mm, line(length: 158.75mm, stroke: 0.3pt + grid_subtle))
    }}
    place(top + left, rect(width: 100%, height: 4.5mm, fill: accent_amber))
    place(bottom + left, rect(width: 100%, height: 4.5mm, fill: accent_cyan))
  }},
)

#set text(
  font: body_font,
  fill: fg_ivory,
  lang: "{lang_iso}",
  hyphenate: false,
)

// Double-frame geometry matching Volume I (#0D1117) and Volume II (#FBF5E8)
#box(
  width: 100%,
  height: 100%,
  stroke: 1.5pt + fg_ivory,
  inset: 1.8mm,
)[
  #box(
    width: 100%,
    height: 100%,
    stroke: 0.6pt + accent_cyan,
    inset: (x: {inner_x}, y: 8.0mm),
  )[
    #align(center)[
      #text(size: 7.5pt, weight: "bold", tracking: 1.15pt, fill: accent_cyan)[{escape_typst_str(kicker)}]
      #v(3.8mm)
      #grid(
        columns: (22mm, 6mm, 22mm),
        align: center + horizon,
        line(length: 100%, stroke: 1.0pt + accent_amber),
        circle(radius: 1.7pt, fill: accent_cyan),
        line(length: 100%, stroke: 1.0pt + accent_amber),
      )
      #v(5.8mm)

      #set par(justify: false, leading: 0.34em)
      #text(size: {hero_sz}, weight: "bold", tracking: 0.6pt, fill: fg_ivory)[{escape_typst_str(hero_title)}]

      #v(4.2mm)
      #set par(leading: 0.46em)
      #text(size: {sub_sz}, style: "italic", fill: rgb("#D5E2F2"))[
        {sub_typ}
      ]

      #v(1fr)
      #box(width: {scene_w}, height: {scene_h})[
        #place(top + center, image("../assets/vec_ai_cover_constellation_{lang_iso}.svg", width: {scene_w}))
        #place(top + center, dy: {mochi_dy}, image("../assets/klastos_logo_300dpi_aicover_rgba.png", width: {mochi_w}))
      ]
      #v(1fr)

      #stack(
        dir: ltr,
        spacing: {chip_sp},
        box(fill: pill_dark, stroke: 0.6pt + accent_amber, radius: 9pt, inset: (x: 3.0mm, y: 1.2mm))[
          #text(size: {chip_sz}, weight: "bold", fill: rgb("#FDE68A"))[{escape_typst_str(chips[0])}]
        ],
        box(fill: pill_dark, stroke: 0.6pt + accent_cyan, radius: 9pt, inset: (x: 3.0mm, y: 1.2mm))[
          #text(size: {chip_sz}, weight: "bold", fill: rgb("#BAE6FD"))[{escape_typst_str(chips[1])}]
        ],
        box(fill: pill_dark, stroke: 0.6pt + fg_ivory, radius: 9pt, inset: (x: 3.0mm, y: 1.2mm))[
          #text(size: {chip_sz}, weight: "bold", fill: fg_ivory)[{escape_typst_str(chips[2])}]
        ],
      )

      #v(4.2mm)
      #box(
        fill: accent_amber,
        radius: 2.8pt,
        inset: (x: 4.6mm, y: 2.1mm),
      )[
        #text(size: 8.1pt, weight: "bold", tracking: 0.4pt, fill: bg_indigo)[{escape_typst_str(badge)}]
      ]
      #v(2.4mm)
      #text(size: 7.0pt, fill: fg_muted)[{escape_typst_str(footer)}]
    ]
  ]
]
"""


def build_ai_wireo_back_cover_typst(lang: str) -> str:
    """Generates the spineless Volume III `#0B192C` Wire-O Back Cover (`6.25 x 9.25 in` with `0.125 in`
    bleed and `23.2 mm` right binding-edge punch-hole safe zone)."""
    if lang == "en":
        kicker = "AI DEMYSTIFIED ON KLASTOS  •  WIRE-O LAB EDITION"
        headline = "Understand Modern LLMs by Building One on Bare Metal."
        blurb_p1 = (
            "Large Language Models often look like inscrutable multi-gigabyte black boxes. "
            "_AI Demystified_ strips away the hype—and the heavy calculus—to show how every modern "
            "Transformer rests on intuitive ideas you can trace with pen, paper, and clean systems code."
        )
        blurb_p2 = (
            "Step by step, you will follow a token from text into embedding coordinates, watch "
            "`Query`, `Key`, and `Value` spotlights resolve context through Self-Attention, compress "
            "weights `4x` with `INT8` quantization, and execute `32` parallel multiplications per "
            "instruction on the *Orange Pi RV2*'s `256-bit` RISC-V Vector (`RVV 1.0`) CPU."
        )
        feat_hdr = "INSIDE THIS HANDS-ON VOLUME"
        feats = (
            ("Zero Calculus Prerequisite", "Every equation is paired with an everyday analogy and concrete numbers."),
            ("300 DPI Vector Diagrams", "Token loops, 2D Maps of Meaning, QKV attention matrices & RVV registers."),
            ("Embedded INT8 Quantization", "Fit real Transformer weights inside kilobytes of bare-metal klastOS RAM."),
            ("SpacemiT K1 RV64GCV Focus", "Why in-core 256-bit RVV 1.0 vector units beat proprietary NPU blobs."),
        )
        lic_hdr = "DUAL OPEN-SOURCE & OPEN-DOCUMENTATION LICENSING"
        cc_sub = "Prose, Analogies & 300 DPI Diagrams"
        gpl_sub = "klastOS Kernel & Nano-Transformer Code"
        arch_footer = "RISC-V (RV64GCV • SpacemiT K1 Orange Pi RV2)  •  ARM (BCM283x)"
    else:
        kicker = "AI DEMISTIFICAT PE KLASTOS  •  EDIȚIE WIRE-O DE LABORATOR"
        headline = "Înțelege Modelele LLM Construind Unul de la Zero."
        blurb_p1 = (
            "Modelele lingvistice moderne par adesea cutii negre impenetrabile de zeci de gigaocteți. "
            "_AI Demistificat_ înlătură misterul și formulele intimidante, arătând cum orice arhitectură "
            "Transformer se bazează pe mecanisme clare pe care le poți urmări pas cu pas."
        )
        blurb_p2 = (
            "Vei transforma textul în coordonate într-o hartă a înțelesurilor, vei vedea cum reflectoarele "
            "`Query`, `Key` și `Value` rezolvă contextul prin Auto-Atenție (_Self-Attention_), vei comprima ponderile de `4x` "
            "prin cuantizare `INT8` și vei accelera produsul scalar cu unitatea vectorială RISC-V `RVV 1.0` "
            "pe `256 biți` a plăcii *Orange Pi RV2*."
        )
        feat_hdr = "REPERE DIN ACEST VOLUM"
        feats = (
            ("Fără Calcul Diferențial Avansat", "Fiecare concept este explicat prin analogii concrete și aritmetică simplă."),
            ("Diagrame Vectoriale 300 DPI", "Bucla autoregresivă, Harta Înțelesurilor, matricea QKV și registre RVV."),
            ("Cuantizare INT8 Embedded", "Modele compacte care rulează direct în memoria RAM bare-metal din klastOS."),
            ("Focus pe SpacemiT K1 RV64GCV", "De ce instrucțiunile vectoriale RVV 1.0 în CPU depășesc NPU-urile închise."),
        )
        lic_hdr = "LICENȚIERE DESCHISĂ DUBLĂ — DOCUMENTAȚIE ȘI COD SURSĂ"
        cc_sub = "Text, Analogii și Diagrame 300 DPI"
        gpl_sub = "Nucleul klastOS și Codul Nano-Transformer"
        arch_footer = "RISC-V (RV64GCV • SpacemiT K1 Orange Pi RV2)  •  ARM (BCM283x)"

    lang_iso = "en" if lang == "en" else "ro"
    feat_items_typ = "\n".join(
        f'        #block(above: 0mm, below: 2.1mm)[#text(size: 8.0pt, weight: "bold", fill: accent_amber)[▸ {escape_typst_str(ft)}] #text(size: 7.8pt, fill: rgb("#D5E2F2"))[— {escape_typst_str(fd)}]]'
        for ft, fd in feats
    )

    return f"""// Auto-generated Volume III Deep Blueprint Indigo (#0B192C) Wire-O Back Cover w/ 0.125" Bleed
// Canvas: 158.75 mm x 234.95 mm (6.25 in x 9.25 in = 1875 x 2775 px @ 300 DPI)

#let body_font    = sys.inputs.at("body_font", default: "Helvetica Neue")
#let bg_indigo    = rgb("#0B192C")
#let card_dark    = rgb("#132B4C")
#let fg_ivory     = rgb("#F4F7FB")
#let fg_muted     = rgb("#A5B8D0")
#let accent_amber = rgb("#F59E0B")
#let accent_cyan  = rgb("#38BDF8")

#set page(
  width: 158.75mm,
  height: 234.95mm,
  margin: (left: 13.5mm, right: 23.2mm, top: 14.5mm, bottom: 14.5mm),
  fill: bg_indigo,
)

#set text(
  font: body_font,
  fill: fg_ivory,
  lang: "{lang_iso}",
  hyphenate: false,
)

#box(
  width: 100%,
  height: 100%,
  stroke: 1.5pt + fg_ivory,
  inset: 1.8mm,
)[
  #box(
    width: 100%,
    height: 100%,
    stroke: 0.6pt + accent_cyan,
    inset: (x: 5.4mm, y: 6.5mm),
  )[
    #align(center)[
      #text(size: 6.7pt, weight: "bold", tracking: 0.9pt, fill: accent_cyan)[{escape_typst_str(kicker)}]
    ]

    #v(4.2mm)
    #grid(
      columns: (auto, 1fr),
      gutter: 3.4mm,
      align: horizon,
      box(stroke: 0.8pt + accent_cyan, radius: 4pt, inset: 1.6mm, fill: card_dark)[
        #image("../assets/klastos_logo_300dpi_aicover_rgba.png", width: 14mm)
      ],
      [
        #set par(leading: 0.36em)
        #text(size: 11.4pt, weight: "bold", fill: fg_ivory)[{escape_typst_str(headline)}]
      ],
    )

    #v(3.5mm)
    #line(length: 100%, stroke: 0.6pt + accent_amber)
    #v(3.2mm)

    #set par(justify: true, leading: 0.48em, spacing: 0.75em)
    #text(size: 8.5pt, fill: rgb("#DCE6F2"))[{blurb_p1}]

    #text(size: 8.5pt, fill: rgb("#DCE6F2"))[{blurb_p2}]

    #v(3.6mm)
    #set par(justify: false, leading: 0.42em)
    #box(
      width: 100%,
      fill: card_dark,
      stroke: (left: 2.2pt + accent_amber, rest: 0.5pt + accent_cyan),
      radius: 3pt,
      inset: (x: 3.4mm, y: 2.8mm),
    )[
      #text(size: 7.2pt, weight: "bold", tracking: 0.8pt, fill: accent_cyan)[{escape_typst_str(feat_hdr)}]
      #v(2.0mm)
{feat_items_typ}
    ]

    #v(1fr)
    #align(center)[
      #text(size: 6.7pt, weight: "bold", tracking: 0.7pt, fill: fg_muted)[{escape_typst_str(lic_hdr)}]
    ]
    #v(2.0mm)
    #grid(
      columns: (1fr, 1fr),
      gutter: 2.8mm,
      box(width: 100%, fill: card_dark, stroke: 0.65pt + accent_cyan, radius: 3pt, inset: (x: 2.5mm, y: 2.0mm))[
        #align(center)[
          #text(size: 8.2pt, weight: "bold", fill: fg_ivory)[CC BY-SA 4.0] \\
          #v(0.6mm)
          #text(size: 6.6pt, fill: fg_muted)[{escape_typst_str(cc_sub)}]
        ]
      ],
      box(width: 100%, fill: accent_amber, stroke: 0.65pt + accent_amber, radius: 3pt, inset: (x: 2.5mm, y: 2.0mm))[
        #align(center)[
          #text(size: 8.2pt, weight: "bold", fill: bg_indigo)[GNU GPLv3] \\
          #v(0.6mm)
          #text(size: 6.6pt, fill: rgb("#1E293B"))[{escape_typst_str(gpl_sub)}]
        ]
      ],
    )
    #v(2.8mm)
    #align(center)[
      #text(size: 7.0pt, fill: fg_muted)[{escape_typst_str(arch_footer)}]
    ]
  ]
]
"""


def main() -> None:
    parser = argparse.ArgumentParser(description="Generate Volume III AI Manual Typst book & cover files.")
    parser.add_argument(
        "--wireo",
        action="store_true",
        help="Generate Blurb 6x9 Wire-O Softcover interior (22mm gutter, >=72 even pages) & front/back covers.",
    )
    args = parser.parse_args()

    en_chaps = discover_ai_chapters("en")
    ro_chaps = discover_ai_chapters("ro")
    assert en_chaps == ro_chaps, f"EN/RO chapter filename mismatch: {en_chaps} vs {ro_chaps}"

    BUILD_DIR.mkdir(parents=True, exist_ok=True)
    for syn_name in ("klastscript.sublime-syntax", "klast_print.tmTheme"):
        shutil.copyfile(TYPST_SYNTAX_DIR / syn_name, BUILD_DIR / syn_name)

    for lang in ("en", "ro"):
        if args.wireo:
            int_typ = build_ai_interior_typst(lang, wireo=True)
            fc_typ = build_ai_front_cover_typst(lang, wireo=True)
            bc_typ = build_ai_wireo_back_cover_typst(lang)

            int_path = BUILD_DIR / f"ai-manual-{lang}-wireo.typ"
            fc_path = BUILD_DIR / f"ai-cover-front-{lang}-wireo.typ"
            bc_path = BUILD_DIR / f"ai-cover-back-{lang}-wireo.typ"
            int_path.write_text(int_typ, encoding="utf-8")
            fc_path.write_text(fc_typ, encoding="utf-8")
            bc_path.write_text(bc_typ, encoding="utf-8")
            print(
                f"[ai-typst-gen:wireo] Wrote {int_path.relative_to(REPO_ROOT)}, "
                f"{fc_path.relative_to(REPO_ROOT)}, and {bc_path.relative_to(REPO_ROOT)}"
            )
        else:
            int_typ = build_ai_interior_typst(lang, wireo=False)
            cov_typ = build_ai_front_cover_typst(lang, wireo=False)

            int_path = BUILD_DIR / f"ai-manual-{lang}.typ"
            cov_path = BUILD_DIR / f"ai-cover-front-{lang}.typ"
            int_path.write_text(int_typ, encoding="utf-8")
            cov_path.write_text(cov_typ, encoding="utf-8")
            print(f"[ai-typst-gen] Wrote {int_path.relative_to(REPO_ROOT)} and {cov_path.relative_to(REPO_ROOT)}")


if __name__ == "__main__":
    main()
