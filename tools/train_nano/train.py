#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 KlastOS Contributors
"""
Host-side Nano-Transformer Trainer & Symmetric INT8 `.klastai` (`KAI1` v1) Exporter.

Trains a compact Llama-style Nano-Transformer (`RMSNorm` + `RoPE` + Multi-Head Causal
Self-Attention + `SwiGLU` + Tied `token_embedding` classifier) with a learned BPE subword
vocabulary and exports self-contained `.klastai` binary files ready for bare-metal `klastOS`.

Backends (`--backend auto|torch|c`):
  - `torch`: Uses PyTorch (`cuda` / `mps` / `cpu`) automatically when `torch` is installed.
  - `c`    : Zero-dependency native C99 + Apple Accelerate / `-O3` trainer (`c_trainer.c`),
             requiring zero external Python packages (`pip` not required!).

Examples:
  python3 tools/train_nano/train.py --preset all
  python3 tools/train_nano/train.py --preset story --steps 1000
  python3 tools/train_nano/train.py --preset code  --steps 1000
  python3 tools/train_nano/train.py --dataset my_notes.txt --out models/custom.klastai
"""

from __future__ import annotations

import argparse
import math
import os
import platform
import shutil
import struct
import subprocess
import sys
import tempfile
import time
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO_ROOT = HERE.parent.parent
DATASETS_DIR = HERE / "datasets"
DEFAULT_MODELS_DIR = REPO_ROOT / "models"

KLASTAI_MAGIC = b"KAI1"
KLASTAI_VERSION = 1


# =============================================================================
# 1. BPE Subword Vocabulary Discovery & Greedy Longest-Prefix Tokenizer
# =============================================================================

def base_ascii_vocab() -> list[str]:
    """Slots 0..96: '\\n' at 0, printable ASCII ' '..='~' at 1..=95 (100% ASCII coverage)."""
    return ["\n"] + [chr(c) for c in range(0x20, 0x7F)]


def sanitize_ascii(text: str) -> str:
    """Normalizes smart punctuation/tabs to clean 96-symbol printable ASCII."""
    replacements = {
        "\r\n": "\n",
        "\r": "\n",
        "\t": "    ",
        "—": " - ",
        "–": "-",
        "“": '"',
        "”": '"',
        "‘": "'",
        "’": "'",
        "…": "...",
    }
    for src, dst in replacements.items():
        text = text.replace(src, dst)
    out = []
    for ch in text:
        if ch == "\n" or (" " <= ch <= "~"):
            out.append(ch)
        else:
            out.append(" ")
    return "".join(out)


def _tok_category(s: str) -> int:
    """1 = identifier/word [A-Za-z0-9_], 2 = spaces ' '+, 0 = punctuation/newline (never merged)."""
    if s and all(ch.isalnum() or ch == "_" for ch in s):
        return 1
    if s and all(ch == " " for ch in s):
        return 2
    return 0


def build_bpe_vocab(corpus: str, vocab_size: int) -> list[str]:
    """
    Learns up to `vocab_size - 96` BPE subword merges on top of the 96 printable ASCII symbols.
    GPT-2/tiktoken-style category pre-tokenization keeps words/identifiers (`"Mochi"`, `"glowing"`,
    `"gpio_write"`), indentation runs (`"    "`), and punctuation (`"("`, `"."`) strictly separated
    so user prompts without trailing spaces tokenize identically to training text!
    """
    vocab = base_ascii_vocab()
    if vocab_size <= len(vocab):
        return vocab[:vocab_size]

    char_to_id = {s: idx for idx, s in enumerate(vocab)}
    seq = [char_to_id.get(ch, 1) for ch in corpus]

    while len(vocab) < vocab_size:
        pair_counts: Counter[tuple[int, int]] = Counter()
        for i in range(len(seq) - 1):
            a, b = seq[i], seq[i + 1]
            sa, sb = vocab[a], vocab[b]
            cat_a = _tok_category(sa)
            if cat_a == 0 or cat_a != _tok_category(sb):
                continue
            max_len = 8 if cat_a == 2 else 16
            if len(sa) + len(sb) > max_len:
                continue
            pair_counts[(a, b)] += 1

        if not pair_counts:
            break
        (best_a, best_b), best_cnt = pair_counts.most_common(1)[0]
        if best_cnt < 3:
            break

        new_id = len(vocab)
        vocab.append(vocab[best_a] + vocab[best_b])

        merged_seq: list[int] = []
        i = 0
        n = len(seq)
        while i < n:
            if i + 1 < n and seq[i] == best_a and seq[i + 1] == best_b:
                merged_seq.append(new_id)
                i += 2
            else:
                merged_seq.append(seq[i])
                i += 1
        seq = merged_seq

    # Pad up to exact `vocab_size` if corpus exhausted merges early
    while len(vocab) < vocab_size:
        vocab.append(f"<pad{len(vocab)}>")
    return vocab


def encode_greedy(vocab: list[str], text: str) -> list[int]:
    """
    Exact Python mirror of `klast_ai::transformer::encode_prompt`:
    greedy longest-prefix match over `vocab` (`0..len(vocab)`).
    """
    raw = text.encode("utf-8")
    vocab_bytes = [t.encode("utf-8") for t in vocab]
    # Bucket by leading byte, sorted longest-first (ties broken by lowest tok_id)
    by_first: dict[int, list[tuple[int, bytes]]] = {}
    for tid, tb in enumerate(vocab_bytes):
        if tb:
            by_first.setdefault(tb[0], []).append((tid, tb))
    for b in by_first:
        by_first[b].sort(key=lambda item: (-len(item[1]), item[0]))

    space_id = vocab.index(" ") if " " in vocab else 0
    ids: list[int] = []
    cursor = 0
    n = len(raw)
    while cursor < n:
        cands = by_first.get(raw[cursor], ())
        matched = False
        for tid, tb in cands:
            tlen = len(tb)
            if raw[cursor : cursor + tlen] == tb:
                ids.append(tid)
                cursor += tlen
                matched = True
                break
        if not matched:
            ids.append(space_id)
            cursor += 1
    return ids


# =============================================================================
# 2. Symmetric INT8 Quantization & `.klastai` (`KAI1` v1) Exporter
# =============================================================================

def quantize_matrix_q8(flat_f32: list[float], rows: int, cols: int) -> tuple[list[float], bytes]:
    """Quantizes `[rows, cols]` row-by-row into `(per_row_f32_scales, row_major_i8_bytes)`."""
    assert len(flat_f32) == rows * cols
    scales: list[float] = []
    q_bytes = bytearray(rows * cols)

    for r in range(rows):
        base = r * cols
        row = flat_f32[base : base + cols]
        max_abs = max((abs(v) for v in row), default=0.0)
        if max_abs == 0.0:
            scales.append(0.0)
        else:
            scales.append(max_abs / 127.0)
            inv = 127.0 / max_abs
            for c, val in enumerate(row):
                sv = val * inv
                q = int(sv + 0.5) if sv >= 0.0 else int(sv - 0.5)
                q = max(-127, min(127, q))
                q_bytes[base + c] = q & 0xFF

    return scales, bytes(q_bytes)


def export_klastai(
    out_path: Path,
    vocab: list[str],
    dim: int,
    hidden_dim: int,
    n_layers: int,
    n_heads: int,
    seq_len: int,
    flat_params: list[float],
) -> bytes:
    """Packs flat FP32 parameters (in canonical KAI1 layout) + vocab into `.klastai` bytes."""
    V = len(vocab)
    D = dim
    H = hidden_dim
    L = n_layers

    rms_total = (2 * L + 1) * D
    expected_total = rms_total + V * D + L * (4 * D * D + 3 * H * D)
    assert len(flat_params) == expected_total, f"got {len(flat_params)} floats, expected {expected_total}"

    blob = bytearray()
    # 32-byte little-endian KAI1 header (`0x00..0x20`)
    blob.extend(
        struct.pack(
            "<4sIIIIIII",
            KLASTAI_MAGIC,
            KLASTAI_VERSION,
            V,
            D,
            H,
            L,
            n_heads,
            seq_len,
        )
    )

    # 1. FP32 RMSNorm gain vectors (`layer0.rms_att, layer0.rms_ffn, ..., rms_final`)
    blob.extend(struct.pack(f"<{rms_total}f", *flat_params[:rms_total]))
    cursor = rms_total

    # 2. Symmetric INT8 quantized matrices (`[f32 scales][i8 weights]`)
    def pack_next_matrix(rows: int, cols: int) -> None:
        nonlocal cursor
        count = rows * cols
        mat = flat_params[cursor : cursor + count]
        cursor += count
        scales, q_bytes = quantize_matrix_q8(mat, rows, cols)
        blob.extend(struct.pack(f"<{rows}f", *scales))
        blob.extend(q_bytes)

    pack_next_matrix(V, D)  # token_embedding [V, D]
    for _ in range(L):
        pack_next_matrix(D, D)  # wq
        pack_next_matrix(D, D)  # wk
        pack_next_matrix(D, D)  # wv
        pack_next_matrix(D, D)  # wo
        pack_next_matrix(H, D)  # w1
        pack_next_matrix(D, H)  # w2
        pack_next_matrix(H, D)  # w3

    assert cursor == expected_total

    # 3. Trailing UTF-8 vocabulary table (`[u8 len][utf8 bytes] * V`)
    for tok in vocab:
        tb = tok.encode("utf-8")[:255]
        blob.append(len(tb))
        blob.extend(tb)

    out_path.parent.mkdir(parents=True, exist_ok=True)
    data = bytes(blob)
    out_path.write_bytes(data)
    return data


# =============================================================================
# 3A. PyTorch Training Backend (Used Automatically When `torch` Is Installed)
# =============================================================================

def train_with_pytorch(
    token_ids: list[int],
    V: int,
    D: int,
    H: int,
    L: int,
    NH: int,
    S: int,
    steps: int,
    batch_size: int,
    lr: float,
    seed: int,
) -> list[float]:
    import torch
    import torch.nn as nn
    import torch.nn.functional as F

    torch.manual_seed(seed)
    device = (
        "cuda"
        if torch.cuda.is_available()
        else ("mps" if getattr(torch.backends, "mps", None) and torch.backends.mps.is_available() else "cpu")
    )
    print(f"[train_nano] Backend: PyTorch ({torch.__version__}) on device='{device}'")

    head_dim = D // NH
    inv_freq = 1.0 / (10000.0 ** (torch.arange(0, head_dim, 2, device=device).float() / head_dim))
    positions = torch.arange(S, device=device).float()
    angles = torch.outer(positions, inv_freq)  # [S, head_dim/2]
    cos_cache = angles.cos().view(1, S, 1, head_dim // 2)
    sin_cache = angles.sin().view(1, S, 1, head_dim // 2)

    def apply_rope(x: torch.Tensor) -> torch.Tensor:
        # x: [B, T, NH, head_dim]
        T = x.shape[1]
        x_pairs = x.view(x.shape[0], T, NH, head_dim // 2, 2)
        v0, v1 = x_pairs[..., 0], x_pairs[..., 1]
        c, s = cos_cache[:, :T], sin_cache[:, :T]
        out0 = v0 * c - v1 * s
        out1 = v0 * s + v1 * c
        return torch.stack([out0, out1], dim=-1).flatten(-2)

    class RMSNorm(nn.Module):
        def __init__(self, dim: int) -> None:
            super().__init__()
            self.weight = nn.Parameter(torch.ones(dim))

        def forward(self, x: torch.Tensor) -> torch.Tensor:
            rms = torch.rsqrt(x.pow(2).mean(dim=-1, keepdim=True) + 1e-5)
            return x * rms * self.weight

    class Block(nn.Module):
        def __init__(self) -> None:
            super().__init__()
            self.rms_att = RMSNorm(D)
            self.rms_ffn = RMSNorm(D)
            self.wq = nn.Linear(D, D, bias=False)
            self.wk = nn.Linear(D, D, bias=False)
            self.wv = nn.Linear(D, D, bias=False)
            self.wo = nn.Linear(D, D, bias=False)
            self.w1 = nn.Linear(D, H, bias=False)
            self.w2 = nn.Linear(H, D, bias=False)
            self.w3 = nn.Linear(D, H, bias=False)

        def forward(self, x: torch.Tensor) -> torch.Tensor:
            B, T, _ = x.shape
            xn = self.rms_att(x)
            q = apply_rope(self.wq(xn).view(B, T, NH, head_dim)).transpose(1, 2)
            k = apply_rope(self.wk(xn).view(B, T, NH, head_dim)).transpose(1, 2)
            v = self.wv(xn).view(B, T, NH, head_dim).transpose(1, 2)
            att = F.scaled_dot_product_attention(q, k, v, is_causal=True)
            x = x + self.wo(att.transpose(1, 2).contiguous().view(B, T, D))
            xf = self.rms_ffn(x)
            x = x + self.w2(F.silu(self.w1(xf)) * self.w3(xf))
            return x

    class NanoModel(nn.Module):
        def __init__(self) -> None:
            super().__init__()
            self.tok_emb = nn.Embedding(V, D)
            self.layers = nn.ModuleList([Block() for _ in range(L)])
            self.rms_final = RMSNorm(D)

        def forward(self, idx: torch.Tensor) -> torch.Tensor:
            x = self.tok_emb(idx)
            for layer in self.layers:
                x = layer(x)
            x = self.rms_final(x)
            return F.linear(x, self.tok_emb.weight)

    model = NanoModel().to(device)
    opt = torch.optim.AdamW(model.parameters(), lr=lr, betas=(0.9, 0.98), weight_decay=0.01)
    data_t = torch.tensor(token_ids, dtype=torch.long, device=device)
    max_start = len(token_ids) - S - 1

    for step in range(1, steps + 1):
        starts = torch.randint(0, max_start + 1, (batch_size,), device=device)
        offsets = torch.arange(S + 1, device=device)
        chunk = data_t[starts.unsqueeze(1) + offsets.unsqueeze(0)]
        logits = model(chunk[:, :-1])
        loss = F.cross_entropy(logits.reshape(-1, V), chunk[:, 1:].reshape(-1))
        opt.zero_grad()
        loss.backward()
        torch.nn.utils.clip_grad_norm_(model.parameters(), 1.0)
        opt.step()
        if step == 1 or step % 100 == 0 or step == steps:
            print(f"  [step {step:4d}/{steps:4d}] loss = {loss.item():.4f}")

    flat: list[float] = []
    with torch.no_grad():
        for layer in model.layers:
            flat.extend(layer.rms_att.weight.detach().cpu().tolist())
            flat.extend(layer.rms_ffn.weight.detach().cpu().tolist())
        flat.extend(model.rms_final.weight.detach().cpu().tolist())
        flat.extend(model.tok_emb.weight.detach().cpu().flatten().tolist())
        for layer in model.layers:
            for lin in (layer.wq, layer.wk, layer.wv, layer.wo, layer.w1, layer.w2, layer.w3):
                flat.extend(lin.weight.detach().cpu().flatten().tolist())
    return flat


# =============================================================================
# 3B. Zero-Dependency Native C99 / BLAS Backend (`c_trainer.c`)
# =============================================================================

def compile_c_trainer() -> Path:
    c_src = HERE / "c_trainer.c"
    bin_path = Path(tempfile.gettempdir()) / "klast_nano_c_trainer"
    if bin_path.exists() and bin_path.stat().st_mtime >= c_src.stat().st_mtime:
        return bin_path

    cc = os.environ.get("CC") or shutil.which("cc") or shutil.which("clang") or shutil.which("gcc")
    if not cc:
        raise RuntimeError("No C compiler ('cc'/'clang'/'gcc') or PyTorch installation found.")

    cmd = [cc, "-O3", "-ffast-math", str(c_src), "-lm", "-o", str(bin_path)]
    if platform.system() == "Darwin":
        cmd.extend(["-framework", "Accelerate"])

    print(f"[train_nano] Compiling native C99/BLAS trainer: {' '.join(cmd)}")
    subprocess.run(cmd, check=True)
    return bin_path


def train_with_c_backend(
    token_ids: list[int],
    V: int,
    D: int,
    H: int,
    L: int,
    NH: int,
    S: int,
    steps: int,
    batch_size: int,
    lr: float,
    seed: int,
) -> list[float]:
    bin_path = compile_c_trainer()
    with tempfile.TemporaryDirectory() as tmpdir:
        tmp = Path(tmpdir)
        tok_file = tmp / "tokens.bin"
        out_file = tmp / "weights.bin"
        tok_file.write_bytes(struct.pack(f"<{len(token_ids)}H", *token_ids))

        cmd = [
            str(bin_path),
            str(tok_file),
            str(out_file),
            str(V),
            str(D),
            str(H),
            str(L),
            str(NH),
            str(S),
            str(steps),
            str(batch_size),
            f"{lr:.6f}",
            str(seed),
        ]
        subprocess.run(cmd, check=True)
        raw_weights = out_file.read_bytes()

    n_floats = len(raw_weights) // 4
    return list(struct.unpack(f"<{n_floats}f", raw_weights))


# =============================================================================
# 4. Pure-Python Quantized INT8 Forward Verification Preview
# =============================================================================

def preview_int8_klastai(klastai_bytes: bytes, prompt: str, max_tokens: int = 36) -> str:
    """Runs a greedy (`temp=0.0`) symmetric INT8 forward pass directly on the exported `.klastai` bytes."""
    magic, ver, V, D, H, L, NH, S = struct.unpack_from("<4sIIIIIII", klastai_bytes, 0)
    assert magic == KLASTAI_MAGIC and ver == KLASTAI_VERSION
    head_dim = D // NH
    cursor = 32

    def read_floats(n: int) -> list[float]:
        nonlocal cursor
        vals = list(struct.unpack_from(f"<{n}f", klastai_bytes, cursor))
        cursor += n * 4
        return vals

    def read_q8(rows: int, cols: int) -> tuple[list[float], list[int]]:
        nonlocal cursor
        sc = read_floats(rows)
        n = rows * cols
        qs = [b - 256 if b >= 128 else b for b in klastai_bytes[cursor : cursor + n]]
        cursor += n
        return sc, qs

    rms_att, rms_ffn = [], []
    for _ in range(L):
        rms_att.append(read_floats(D))
        rms_ffn.append(read_floats(D))
    rms_final = read_floats(D)

    emb_s, emb_q = read_q8(V, D)
    layers_w = []
    for _ in range(L):
        layers_w.append(
            {
                "wq": read_q8(D, D),
                "wk": read_q8(D, D),
                "wv": read_q8(D, D),
                "wo": read_q8(D, D),
                "w1": read_q8(H, D),
                "w2": read_q8(D, H),
                "w3": read_q8(H, D),
            }
        )

    vocab: list[str] = []
    for _ in range(V):
        tlen = klastai_bytes[cursor]
        cursor += 1
        vocab.append(klastai_bytes[cursor : cursor + tlen].decode("utf-8"))
        cursor += tlen

    def rmsnorm(x: list[float], w: list[float]) -> list[float]:
        ms = sum(v * v for v in x) / len(x)
        inv = 1.0 / math.sqrt(ms + 1e-5)
        return [wi * (xi * inv) for xi, wi in zip(x, w)]

    def matmul_q8(x: list[float], w_sc_q: tuple[list[float], list[int]], rows: int, cols: int) -> list[float]:
        w_sc, w_q = w_sc_q
        mx = max(abs(v) for v in x)
        if mx == 0.0:
            return [0.0] * rows
        xs = mx / 127.0
        inv = 127.0 / mx
        xq = [max(-127, min(127, int(v * inv + (0.5 if v >= 0 else -0.5)))) for v in x]
        out = [0.0] * rows
        for r in range(rows):
            base = r * cols
            acc = sum(w_q[base + c] * xq[c] for c in range(cols))
            out[r] = acc * (w_sc[r] * xs)
        return out

    key_cache = [[[0.0] * D for _ in range(S)] for _ in range(L)]
    val_cache = [[[0.0] * D for _ in range(S)] for _ in range(L)]

    def step_token(tok_id: int, pos: int) -> list[float]:
        x = [emb_q[tok_id * D + i] * emb_s[tok_id] for i in range(D)]
        for l_idx in range(L):
            lw = layers_w[l_idx]
            xb = rmsnorm(x, rms_att[l_idx])
            q = matmul_q8(xb, lw["wq"], D, D)
            k = matmul_q8(xb, lw["wk"], D, D)
            v = matmul_q8(xb, lw["wv"], D, D)
            for pair in range(head_dim // 2):
                freq = math.exp(-(2.0 * pair / head_dim) * math.log(10000.0))
                ang = pos * freq
                ca, sa = math.cos(ang), math.sin(ang)
                for h in range(NH):
                    i0 = h * head_dim + 2 * pair
                    q[i0], q[i0 + 1] = q[i0] * ca - q[i0 + 1] * sa, q[i0] * sa + q[i0 + 1] * ca
                    k[i0], k[i0 + 1] = k[i0] * ca - k[i0 + 1] * sa, k[i0] * sa + k[i0 + 1] * ca
            key_cache[l_idx][pos] = k
            val_cache[l_idx][pos] = v
            att_cat = [0.0] * D
            inv_hd = 1.0 / math.sqrt(head_dim)
            for h in range(NH):
                ho = h * head_dim
                qh = q[ho : ho + head_dim]
                scores = [
                    sum(qh[i] * key_cache[l_idx][t][ho + i] for i in range(head_dim)) * inv_hd
                    for t in range(pos + 1)
                ]
                msc = max(scores)
                exps = [math.exp(sc - msc) for sc in scores]
                se = sum(exps)
                probs = [e / se for e in exps]
                for t in range(pos + 1):
                    vh = val_cache[l_idx][t]
                    pt = probs[t]
                    for i in range(head_dim):
                        att_cat[ho + i] += pt * vh[ho + i]
            xo = matmul_q8(att_cat, lw["wo"], D, D)
            x = [a + b for a, b in zip(x, xo)]
            xf = rmsnorm(x, rms_ffn[l_idx])
            g1 = matmul_q8(xf, lw["w1"], H, D)
            u3 = matmul_q8(xf, lw["w3"], H, D)
            hs = [(g / (1.0 + math.exp(-max(-40.0, min(40.0, g))))) * u for g, u in zip(g1, u3)]
            x2 = matmul_q8(hs, lw["w2"], D, H)
            x = [a + b for a, b in zip(x, x2)]
        xn = rmsnorm(x, rms_final)
        return matmul_q8(xn, (emb_s, emb_q), V, D)

    p_ids = encode_greedy(vocab, prompt)
    pos = 0
    logits = [0.0] * V
    for tid in p_ids:
        logits = step_token(tid, pos)
        pos += 1
    out = prompt
    for _ in range(max_tokens):
        if pos >= S:
            break
        nxt = max(range(V), key=lambda idx: logits[idx])
        out += vocab[nxt]
        logits = step_token(nxt, pos)
        pos += 1
    return out


# =============================================================================
# 5. CLI Entry Point & Preset Orchestration
# =============================================================================

def train_one_model(
    dataset_path: Path,
    out_path: Path,
    sample_prompt: str,
    vocab_size: int = 192,
    dim: int = 128,
    hidden_dim: int = 64,
    n_layers: int = 4,
    n_heads: int = 4,
    seq_len: int = 96,
    steps: int = 900,
    batch_size: int = 4,
    lr: float = 3.0e-3,
    backend: str = "auto",
    seed: int = 20260401,
) -> None:
    t0 = time.time()
    raw_text = sanitize_ascii(dataset_path.read_text(encoding="utf-8"))
    print(f"\n==> Training '{out_path.name}' from '{dataset_path.name}' ({len(raw_text)} chars)")

    vocab = build_bpe_vocab(raw_text, vocab_size)
    # Repeat corpus cleanly with `\n\n` boundary so sliding windows cover start/end seamlessly
    tiled_text = (raw_text.strip() + "\n\n") * max(4, (seq_len * 20) // max(1, len(raw_text)) + 2)
    token_ids = encode_greedy(vocab, tiled_text)
    sample_merges = [repr(t) for t in vocab[96:112]]
    print(
        f"  [tokenizer] BPE vocab_size={len(vocab)} (96 ASCII + {len(vocab)-96} merges, e.g. {', '.join(sample_merges[:8])})"
    )
    print(
        f"  [arch]      dim={dim}, hidden_dim={hidden_dim}, n_layers={n_layers}, n_heads={n_heads}, seq_len={seq_len}"
    )

    use_torch = False
    if backend == "torch":
        use_torch = True
    elif backend == "auto":
        try:
            import torch as _t  # noqa: F401
            use_torch = True
        except ImportError:
            use_torch = False

    if use_torch:
        flat_params = train_with_pytorch(
            token_ids, len(vocab), dim, hidden_dim, n_layers, n_heads, seq_len, steps, batch_size, lr, seed
        )
    else:
        flat_params = train_with_c_backend(
            token_ids, len(vocab), dim, hidden_dim, n_layers, n_heads, seq_len, steps, batch_size, lr, seed
        )

    klastai_bytes = export_klastai(
        out_path, vocab, dim, hidden_dim, n_layers, n_heads, seq_len, flat_params
    )
    fp32_bytes = len(flat_params) * 4
    elapsed = time.time() - t0
    print(
        f"  [export]    Wrote {out_path} ({len(klastai_bytes)} B = {len(klastai_bytes)/1024:.1f} KiB "
        f"vs {fp32_bytes/1024:.1f} KiB FP32, {fp32_bytes/len(klastai_bytes):.2f}x smaller) in {elapsed:.1f}s"
    )
    preview = preview_int8_klastai(klastai_bytes, sample_prompt, max_tokens=32)
    print(f"  [INT8 preview] {preview!r}")


def main() -> None:
    parser = argparse.ArgumentParser(description="Train Nano-Transformer & export INT8 .klastai models.")
    parser.add_argument(
        "--preset",
        choices=("story", "code", "all"),
        default=None,
        help="Train Mochi Storyteller ('story'), KlastScript Helper ('code'), or both ('all').",
    )
    parser.add_argument("--dataset", type=Path, default=None, help="Custom UTF-8/ASCII training text file.")
    parser.add_argument("--out", type=Path, default=None, help="Output .klastai path.")
    parser.add_argument("--prompt", default="Mochi ", help="Sample prompt for post-quantization preview.")
    parser.add_argument("--vocab-size", type=int, default=192)
    parser.add_argument("--dim", type=int, default=128)
    parser.add_argument("--hidden-dim", type=int, default=64)
    parser.add_argument("--layers", type=int, default=4)
    parser.add_argument("--heads", type=int, default=4)
    parser.add_argument("--seq-len", type=int, default=96)
    parser.add_argument("--steps", type=int, default=900)
    parser.add_argument("--batch-size", type=int, default=4)
    parser.add_argument("--lr", type=float, default=3.0e-3)
    parser.add_argument("--backend", choices=("auto", "torch", "c"), default="auto")
    parser.add_argument("--seed", type=int, default=20260401)
    args = parser.parse_args()

    if args.preset in ("story", "all") or (args.preset is None and args.dataset is None):
        train_one_model(
            DATASETS_DIR / "mochi_stories.txt",
            DEFAULT_MODELS_DIR / "mochi_stories.klastai",
            sample_prompt="Mochi found a glowing",
            vocab_size=args.vocab_size,
            dim=args.dim,
            hidden_dim=args.hidden_dim,
            n_layers=args.layers,
            n_heads=args.heads,
            seq_len=args.seq_len,
            steps=args.steps,
            batch_size=args.batch_size,
            lr=args.lr,
            backend=args.backend,
            seed=args.seed,
        )

    if args.preset in ("code", "all") or (args.preset is None and args.dataset is None):
        train_one_model(
            DATASETS_DIR / "klastscript_corpus.txt",
            DEFAULT_MODELS_DIR / "klastscript_helper.klastai",
            sample_prompt="func blink",
            vocab_size=args.vocab_size,
            dim=args.dim,
            hidden_dim=args.hidden_dim,
            n_layers=args.layers,
            n_heads=args.heads,
            seq_len=args.seq_len,
            steps=args.steps,
            batch_size=args.batch_size,
            lr=args.lr,
            backend=args.backend,
            seed=args.seed + 7,
        )

    if args.dataset is not None:
        out_p = args.out or (DEFAULT_MODELS_DIR / (args.dataset.stem + ".klastai"))
        train_one_model(
            args.dataset,
            out_p,
            sample_prompt=args.prompt,
            vocab_size=args.vocab_size,
            dim=args.dim,
            hidden_dim=args.hidden_dim,
            n_layers=args.layers,
            n_heads=args.heads,
            seq_len=args.seq_len,
            steps=args.steps,
            batch_size=args.batch_size,
            lr=args.lr,
            backend=args.backend,
            seed=args.seed,
        )


if __name__ == "__main__":
    main()
