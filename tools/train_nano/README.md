# `tools/train_nano/` — Host Nano-Transformer Trainer & `INT8` `.klastai` Exporter

Self-contained training and symmetric `INT8` quantization suite for **klastOS** (`crates/klast-ai` & `AiActor`, Volume III Chapter 11 / Cycle 3).

## Quick Start

Train both bundled bare-metal models (`models/mochi_stories.klastai` and `models/klastscript_helper.klastai`, each ~`394 KiB` quantized `INT8`, `dim=128, n_heads=4, n_layers=4, hidden_dim=64`):

```bash
python3 tools/train_nano/train.py --preset all
```

Or train your own custom `.klastai` model from any plain-text or code file:

```bash
python3 tools/train_nano/train.py \
  --dataset my_notes.txt \
  --out models/my_notes.klastai \
  --prompt "Hello Mochi" \
  --steps 1000
```

Rebuild `sd.img` so `StorageActor` mounts `/models/*.klastai` inside `klastOS`:

```bash
python3 tools/mkfat32.py sd.img --firmware-dir firmware
```

## Dual Automatic Backend (Zero `pip` Setup Required)

- **PyTorch (`--backend torch`):** Automatically used when `torch` is installed (`cuda`, `mps`, or `cpu`).
- **Native C99 / BLAS (`--backend c`):** Automatically compiles `c_trainer.c` (`cc -O3 -ffast-math`, using Apple `Accelerate` on macOS or portable ISO C99 everywhere else) when PyTorch is absent—training a 4-layer `dim=128` Nano-Transformer in ~7 seconds with zero external Python packages!
