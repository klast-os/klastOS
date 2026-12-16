#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
"""Validate and optionally stage the static KlastOS GitHub Pages bundle (`./docs`).

Checks performed (zero third-party dependencies, runs identically on macOS and Linux CI):
  1. Case-sensitive local asset & stylesheet/script link resolution in `index.html`,
     `styles.css`, and `app.js` (catches macOS APFS case mismatches before Linux Pages).
  2. Internal `#anchor` target validation in `index.html`.
  3. 100% English (`en`) / Romanian (`ro`) dictionary key parity in `i18n.js`, non-empty
     values, and full coverage of all `data-i18n*` HTML attributes + `app.js` dynamic keys.
  4. Relative link and SVG/JPEG image verification across `docs/manual/` and `docs/os-manual/`.
  5. Clean `--stage <dir>` export excluding `.DS_Store` / `._*` metadata and normalizing
     directory (`0755`) and file (`0644`) permissions for `actions/upload-pages-artifact`.
"""

from __future__ import annotations

import argparse
import os
import re
import shutil
import stat
import sys
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import unquote, urlsplit


REPO_ROOT = Path(__file__).resolve().parent.parent
DEFAULT_DOCS_DIR = REPO_ROOT / "docs"

JUNK_NAMES = {".DS_Store", "Thumbs.db", "__pycache__"}
EXTERNAL_SCHEMES = ("http://", "https://", "mailto:", "data:", "javascript:")


def is_junk_name(name: str) -> bool:
    return name in JUNK_NAMES or name.startswith("._")


def resolve_exact_case(base_dir: Path, rel_url: str, root_boundary: Path) -> tuple[bool, str]:
    """Resolve `rel_url` from `base_dir` enforcing exact filename case on every segment."""
    parsed = urlsplit(rel_url)
    raw_path = unquote(parsed.path)
    if not raw_path:
        return True, ""
    if raw_path.startswith("/"):
        return False, f"root-relative URL '{rel_url}' breaks project subpath GitHub Pages"

    cur = base_dir.resolve()
    boundary = root_boundary.resolve()
    for seg in raw_path.split("/"):
        if seg in ("", "."):
            continue
        if seg == "..":
            parent = cur.parent
            try:
                parent.relative_to(boundary)
            except ValueError:
                return False, f"path '{rel_url}' escapes Pages root '{boundary}'"
            cur = parent
            continue
        if not cur.is_dir():
            return False, f"'{cur}' is not a directory while resolving '{rel_url}'"
        entries = set(os.listdir(cur))
        if seg not in entries:
            ci_matches = [e for e in entries if e.lower() == seg.lower()]
            if ci_matches:
                return (
                    False,
                    f"case mismatch in '{rel_url}': found '{ci_matches[0]}', expected '{seg}'",
                )
            return False, f"missing target '{rel_url}' (segment '{seg}' not in '{cur}')"
        cur = cur / seg

    if not cur.exists():
        return False, f"resolved target '{cur}' does not exist"
    if cur.is_file() and cur.name != ".nojekyll" and cur.stat().st_size == 0:
        return False, f"referenced asset '{cur}' is empty (0 bytes)"
    return True, ""


class IndexInspector(HTMLParser):
    def __init__(self) -> None:
        super().__init__()
        self.ids: set[str] = set()
        self.anchors: list[str] = []
        self.local_urls: list[tuple[str, str]] = []
        self.i18n_keys: set[str] = set()
        self.shots: list[str] = []

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        attr_map = {k: (v or "") for k, v in attrs}
        if attr_map.get("id"):
            self.ids.add(attr_map["id"])
        if attr_map.get("data-shot"):
            self.shots.append(attr_map["data-shot"])

        for k in ("data-i18n", "data-i18n-html"):
            if attr_map.get(k):
                self.i18n_keys.add(attr_map[k].strip())

        if attr_map.get("data-i18n-attr"):
            for pair in attr_map["data-i18n-attr"].split(";"):
                if ":" in pair:
                    _, key = pair.split(":", 1)
                    if key.strip():
                        self.i18n_keys.add(key.strip())

        for url_attr in ("href", "src", "data-full"):
            val = attr_map.get(url_attr, "").strip()
            if not val:
                continue
            if val.startswith("#"):
                if len(val) > 1:
                    self.anchors.append(val[1:])
                continue
            if val.startswith("?") or val.startswith(EXTERNAL_SCHEMES):
                continue
            self.local_urls.append((f"<{tag} {url_attr}>", val))

        if tag == "meta" and attr_map.get("property") == "og:image" and attr_map.get("content"):
            val = attr_map["content"].strip()
            if not val.startswith(EXTERNAL_SCHEMES):
                self.local_urls.append(("<meta og:image>", val))


def parse_i18n_dictionaries(i18n_path: Path) -> tuple[dict[str, str], dict[str, str], list[str]]:
    """Extract `en` and `ro` string tables from `docs/i18n.js` without third-party packages."""
    src = i18n_path.read_text(encoding="utf-8")
    errors: list[str] = []

    m_dict = re.search(r"\bvar\s+DICT\s*=\s*\{", src)
    if not m_dict:
        return {}, {}, [f"{i18n_path}: could not locate `var DICT = {{`"]

    def extract_lang_block(lang: str) -> str | None:
        m = re.search(rf"(?m)^\s*{re.escape(lang)}\s*:\s*\{{", src[m_dict.end() :])
        if not m:
            return None
        start = m_dict.end() + m.end()
        depth = 1
        i = start
        in_str: str | None = None
        while i < len(src) and depth > 0:
            ch = src[i]
            if in_str:
                if ch == "\\":
                    i += 2
                    continue
                if ch == in_str:
                    in_str = None
            else:
                if ch in ('"', "'"):
                    in_str = ch
                elif ch == "/" and i + 1 < len(src) and src[i + 1] == "/":
                    nl = src.find("\n", i)
                    i = len(src) if nl == -1 else nl
                elif ch == "/" and i + 1 < len(src) and src[i + 1] == "*":
                    end_c = src.find("*/", i + 2)
                    i = len(src) if end_c == -1 else end_c + 1
                elif ch == "{":
                    depth += 1
                elif ch == "}":
                    depth -= 1
                    if depth == 0:
                        return src[start:i]
            i += 1
        return None

    def parse_entries(block: str, lang: str) -> dict[str, str]:
        out: dict[str, str] = {}
        # Strip // line comments outside string literals before entry scanning.
        i = 0
        n = len(block)

        def skip_ws_and_comments(idx: int) -> int:
            while idx < n:
                if block[idx].isspace() or block[idx] == ",":
                    idx += 1
                elif block.startswith("//", idx):
                    nl = block.find("\n", idx)
                    idx = n if nl == -1 else nl + 1
                elif block.startswith("/*", idx):
                    end_c = block.find("*/", idx + 2)
                    idx = n if end_c == -1 else end_c + 2
                else:
                    break
            return idx

        def read_js_string(idx: int) -> tuple[str, int]:
            quote = block[idx]
            idx += 1
            chars: list[str] = []
            while idx < n:
                ch = block[idx]
                if ch == "\\":
                    if idx + 1 < n:
                        nxt = block[idx + 1]
                        escapes = {"n": "\n", "t": "\t", "r": "\r", '"': '"', "'": "'", "\\": "\\"}
                        chars.append(escapes.get(nxt, nxt))
                        idx += 2
                        continue
                if ch == quote:
                    return "".join(chars), idx + 1
                chars.append(ch)
                idx += 1
            raise ValueError(f"unterminated string literal in DICT.{lang}")

        while True:
            i = skip_ws_and_comments(i)
            if i >= n:
                break
            if block[i] in ('"', "'"):
                key, i = read_js_string(i)
            else:
                m_ident = re.match(r"[A-Za-z_$][A-Za-z0-9_$]*", block[i:])
                if not m_ident:
                    errors.append(f"DICT.{lang}: unexpected token near `{block[i:i+32]!r}`")
                    break
                key = m_ident.group(0)
                i += len(key)

            i = skip_ws_and_comments(i)
            if i >= n or block[i] != ":":
                errors.append(f"DICT.{lang}: expected ':' after key '{key}'")
                break
            i += 1

            parts: list[str] = []
            while True:
                i = skip_ws_and_comments(i)
                if i >= n or block[i] not in ('"', "'"):
                    errors.append(f"DICT.{lang}: expected string value for key '{key}'")
                    break
                piece, i = read_js_string(i)
                parts.append(piece)
                i = skip_ws_and_comments(i)
                if i < n and block[i] == "+":
                    i += 1
                    continue
                break

            if key in out:
                errors.append(f"DICT.{lang}: duplicate key '{key}'")
            val = "".join(parts)
            if not val.strip():
                errors.append(f"DICT.{lang}: empty translation for key '{key}'")
            out[key] = val

        return out

    en_block = extract_lang_block("en")
    ro_block = extract_lang_block("ro")
    if en_block is None:
        errors.append(f"{i18n_path}: missing `en: {{ ... }}` block")
        return {}, {}, errors
    if ro_block is None:
        errors.append(f"{i18n_path}: missing `ro: {{ ... }}` block")
        return {}, {}, errors

    return parse_entries(en_block, "en"), parse_entries(ro_block, "ro"), errors


def verify_markdown_links(docs_dir: Path) -> tuple[int, list[str]]:
    """Verify relative links and image embeds inside `docs/manual/` and `docs/os-manual/`."""
    errors: list[str] = []
    checked = 0
    link_re = re.compile(r"!?\[[^\]]*\]\(([^)\s]+)(?:\s+\"[^\"]*\")?\)")
    fence_re = re.compile(r"^\s*(```|~~~)")

    for sub in ("manual", "os-manual", "ai-manual"):
        root = docs_dir / sub
        if not root.is_dir():
            continue
        for md_path in sorted(root.rglob("*.md")):
            in_fence = False
            for lineno, line in enumerate(md_path.read_text(encoding="utf-8").splitlines(), 1):
                if fence_re.match(line):
                    in_fence = not in_fence
                    continue
                if in_fence:
                    continue
                for m in link_re.finditer(line):
                    target = m.group(1).strip()
                    if (
                        not target
                        or target.startswith("#")
                        or target.startswith(EXTERNAL_SCHEMES)
                    ):
                        continue
                    checked += 1
                    ok, reason = resolve_exact_case(md_path.parent, target, docs_dir)
                    if not ok:
                        rel_md = md_path.relative_to(docs_dir)
                        errors.append(f"{rel_md}:{lineno}: {reason}")
    return checked, errors


def verify_site(docs_dir: Path, require_clean_junk: bool = False) -> list[str]:
    errors: list[str] = []

    if not docs_dir.is_dir():
        return [f"docs directory '{docs_dir}' does not exist"]

    for required in ("index.html", ".nojekyll", "styles.css", "i18n.js", "app.js"):
        p = docs_dir / required
        if not p.is_file():
            errors.append(f"missing required Pages file '{p}'")

    if errors:
        return errors

    if require_clean_junk:
        for dirpath, dirnames, filenames in os.walk(docs_dir):
            for name in list(dirnames) + filenames:
                if is_junk_name(name):
                    errors.append(f"stray OS metadata file in bundle: {Path(dirpath) / name}")
                full = Path(dirpath) / name
                if full.is_symlink():
                    errors.append(f"symlink not allowed in GitHub Pages bundle: {full}")

    # 1. Inspect index.html
    inspector = IndexInspector()
    inspector.feed((docs_dir / "index.html").read_text(encoding="utf-8"))

    for source, url in inspector.local_urls:
        ok, reason = resolve_exact_case(docs_dir, url, docs_dir)
        if not ok:
            errors.append(f"index.html {source}: {reason}")

    for anchor in inspector.anchors:
        if anchor not in inspector.ids:
            errors.append(f"index.html: broken internal anchor '#{anchor}' (no matching id)")

    # 2. Inspect CSS url(...) references
    css_text = (docs_dir / "styles.css").read_text(encoding="utf-8")
    for m in re.finditer(r"url\(\s*['\"]?([^)'\"\s]+)['\"]?\s*\)", css_text):
        url = m.group(1).strip()
        if url.startswith(("#", "data:")) or url.startswith(EXTERNAL_SCHEMES):
            continue
        ok, reason = resolve_exact_case(docs_dir, url, docs_dir)
        if not ok:
            errors.append(f"styles.css url({url}): {reason}")

    # 3. Inspect app.js asset paths and dynamic i18n keys
    app_text = (docs_dir / "app.js").read_text(encoding="utf-8")
    for m in re.finditer(r"""["'](assets/[^"']+)["']""", app_text):
        ok, reason = resolve_exact_case(docs_dir, m.group(1), docs_dir)
        if not ok:
            errors.append(f"app.js asset '{m.group(1)}': {reason}")

    dynamic_keys: set[str] = set()
    for m in re.finditer(r"""\bt\(\s*["']([A-Za-z0-9_.]+)["']""", app_text):
        dynamic_keys.add(m.group(1))
    for m in re.finditer(r"""\bt\(\s*[^?]+\?\s*["']([A-Za-z0-9_.]+)["']\s*:\s*["']([A-Za-z0-9_.]+)["']""", app_text):
        dynamic_keys.add(m.group(1))
        dynamic_keys.add(m.group(2))
    for shot in inspector.shots:
        for suffix in ("alt", "title", "desc", "b1", "b2", "b3"):
            dynamic_keys.add(f"shot.{shot}.{suffix}")

    # 4. Validate EN / RO dictionaries in i18n.js
    en_dict, ro_dict, dict_errors = parse_i18n_dictionaries(docs_dir / "i18n.js")
    errors.extend(dict_errors)

    en_keys = set(en_dict.keys())
    ro_keys = set(ro_dict.keys())
    only_en = sorted(en_keys - ro_keys)
    only_ro = sorted(ro_keys - en_keys)
    if only_en:
        errors.append(f"i18n.js: keys in EN but missing in RO: {', '.join(only_en)}")
    if only_ro:
        errors.append(f"i18n.js: keys in RO but missing in EN: {', '.join(only_ro)}")

    needed_keys = inspector.i18n_keys | dynamic_keys
    missing_keys = sorted(needed_keys - en_keys)
    if missing_keys:
        errors.append(
            f"i18n.js: HTML/JS references missing translation keys: {', '.join(missing_keys)}"
        )

    # 5. Verify Markdown links across docs/manual and docs/os-manual
    md_checked, md_errors = verify_markdown_links(docs_dir)
    errors.extend(md_errors)

    if not errors:
        print(
            f"[pages-ok] Verified '{docs_dir}': "
            f"{len(inspector.local_urls)} HTML assets, "
            f"{len(inspector.anchors)} anchors, "
            f"{len(en_keys)} EN/RO i18n keys (100% parity), "
            f"{md_checked} manual relative links."
        )
    return errors


def stage_site(docs_dir: Path, stage_dir: Path) -> None:
    """Copy `docs_dir` to `stage_dir`, stripping OS junk and normalizing POSIX modes."""
    if stage_dir.exists():
        shutil.rmtree(stage_dir)

    for dirpath, dirnames, filenames in os.walk(docs_dir):
        dirnames[:] = [d for d in dirnames if not is_junk_name(d)]
        rel_dir = Path(dirpath).relative_to(docs_dir)
        dst_dir = stage_dir / rel_dir
        dst_dir.mkdir(parents=True, exist_ok=True)
        os.chmod(dst_dir, 0o755)

        for fname in filenames:
            if is_junk_name(fname):
                continue
            src_file = Path(dirpath) / fname
            if src_file.is_symlink():
                continue
            dst_file = dst_dir / fname
            shutil.copyfile(src_file, dst_file)
            os.chmod(
                dst_file,
                stat.S_IRUSR | stat.S_IWUSR | stat.S_IRGRP | stat.S_IROTH,  # 0644
            )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--docs-dir",
        type=Path,
        default=DEFAULT_DOCS_DIR,
        help="Source docs directory (default: ./docs)",
    )
    parser.add_argument(
        "--stage",
        type=Path,
        default=None,
        help="Optional output directory to stage a clean GitHub Pages artifact",
    )
    args = parser.parse_args()

    errors = verify_site(args.docs_dir.resolve(), require_clean_junk=False)
    if errors:
        for err in errors:
            print(f"[pages-error] {err}", file=sys.stderr)
        return 1

    if args.stage is not None:
        stage_path = args.stage.resolve()
        stage_site(args.docs_dir.resolve(), stage_path)
        stage_errors = verify_site(stage_path, require_clean_junk=True)
        if stage_errors:
            for err in stage_errors:
                print(f"[pages-stage-error] {err}", file=sys.stderr)
            return 1
        total_bytes = sum(p.stat().st_size for p in stage_path.rglob("*") if p.is_file())
        total_files = sum(1 for p in stage_path.rglob("*") if p.is_file())
        print(
            f"[pages-ok] Staged clean GitHub Pages bundle at '{stage_path}' "
            f"({total_files} files, {total_bytes / (1024 * 1024):.2f} MiB, modes 0755/0644)."
        )

    return 0


if __name__ == "__main__":
    sys.exit(main())
