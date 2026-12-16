# Appendix B: FAQ & Top 10 Myths About AI

Because commercial Large Language Models are usually experienced behind a web browser backed by gigabytes of hidden server weights, popular conversations about AI are filled with mystique and half-truths. Having built **our own `~394 KiB` (`386,176`-parameter) Nano-Transformer from scratch** in `#![no_std]` Rust (`crates/klast-ai`) and run it on bare metal, we can test the ten most common AI myths directly against inspectable bytes and silicon!

---

## Myth 1: "Does the model store a database of sentences and copy-paste answers?"

- **Short Answer:** **No.** There is not a single phrase, sentence, or `KlastScript` function stored as text anywhere inside a `.klastai` model file.
- **Proof from Our Model:** Run `ai info /models/mochi_stories.klastai` and `hexdump /models/mochi_stories.klastai 64` at the `klastOS` prompt. Out of `403,247` total bytes (`393.8 KiB`):
  - `32 B` are the `b"KAI1"` header integers,
  - `4,608 B` are `RMSNorm` floating-point gain sliders,
  - `397,824 B` are `INT8` matrix rows (`-127..+127`) and per-row `FP32` scales, and
  - only the final `~783 B` hold the `192` individual BPE subword pieces (`"Mochi"`, `"ing"`, `"gpio_"`).
  Every story or code snippet emerges dynamically, one token per forward pass, from `385,024` numerical weights nudged during training!

## Myth 2: "Why can a ~394 KB model write coherent KlastScript code? Don't you need billions of parameters?"

- **Short Answer:** **Billions of parameters are needed to memorize an encyclopedia of human trivia—not to master the grammar and structure of one focused domain.**
- **Proof from Our Model:** A 70-billion-parameter cloud model spends the vast majority of its `SwiGLU` feed-forward capacity memorizing obscure facts in 80 languages, 19th-century novels, and tax law. When you train a `4`-layer, `128`-dimensional Transformer (`klastscript_helper.klastai`, `393.9 KiB`) exclusively on clean, idiomatic `KlastScript` (`tools/train_nano/datasets/klastscript_corpus.txt`), all `386,176` parameters specialize in indentation, `func ... end` block pairing, and hardware builtins (`gpio_mode`, `oled_text`, `geo_circle`)—delivering instant offline `Ctrl+Space` completions inside `KlastEdit`!

## Myth 3: "Do you always need a massive discrete GPU (or proprietary NPU) to run AI?"

- **Short Answer:** **No.** Neural networks only care about executing fast dot products (`sum(w[i] * x[i])`) close to memory—and modern vector CPUs do that brilliantly for compact quantized models.
- **Proof from Our Model:** On the **Orange Pi RV2** (`SpacemiT K1`) and `make run-riscv64`, our `dot_product_i8_rvv` kernel uses ratified **256-bit RISC-V Vector (`RVV 1.0`)** instructions (`vle8.v`, `vwmacc.vv`, `vredsum.vs`) built directly into the CPU cores. Typing `ai bench` shows inference jumping **`6.41×`** from `329.9 tok/s` (`Scalar Rust`) to **`2,115.8 tok/s`** (`472,649` cycles/token)—with zero discrete GPU, zero PCIe copy latency, and zero closed-source NPU firmware blobs.

## Myth 4: "Does an AI model keep learning and updating its brain while chatting with you?"

- **Short Answer:** **No.** During inference, every single weight in the neural network is **100% frozen and read-only**.
- **Proof from Our Model:** Look at `forward_token` in `crates/klast-ai/src/transformer.rs`: `model: &KlastAiModel` is passed as an immutable shared Rust reference (`&`)! Why, then, does the model remember what you typed ten words ago? Only because past tokens' rotated `Key` and `Value` vectors sit temporarily inside the `384 KiB` **`KV-Cache`** (`state: &mut NanoRunState`). The instant a generation session finishes or resets (`clear_kv_cache()`), the model reverts to the exact mathematical state it had the day `train.py` exported it.

## Myth 5: "When an AI 'hallucinates' a wrong fact or fake function, is a software bug corrupting its logic?"

- **Short Answer:** **No.** "Hallucination" is the exact same next-token probability sampling mechanism that makes language models fluent and creative.
- **Proof from Our Model:** A Transformer has no built-in fact-checker or truth database—`forward_token` always emits `192` `logits`, `Softmax` turns them into probabilities summing to `100%`, and `sample_from_logits` rolls a `Temperature`-scaled die. Try running:
  - `ai code --temp 0 "func blink"` $\rightarrow$ deterministic greedy `argmax` picks the single highest-probability `KlastScript` token every step.
  - `ai story --temp 1.5 "Mochi found a glowing"` $\rightarrow$ high temperature inflates low-probability tail tokens, and once an unusual word is appended to the context window, **autoregressive feedback** treats that word as ground truth for every subsequent step!

## Myth 6: "Does an LLM read words and letters visually the way human eyes scan a page?"

- **Short Answer:** **No.** Inside the Transformer layers, letters and strings do not exist at all—only geometric coordinate vectors and rotation angles.
- **Proof from Our Model:** Before Layer 0 runs a single multiplication, `encode_prompt` turns `"Mochi"` into integer IDs (e.g. `#142`), `embed_token` maps `#142` to `128` floating-point coordinates on Chapter 4's *Map of Meaning*, and `rope` rotates 2D coordinate pairs by position `pos`. From Layer 0 through Layer 3, the CPU only transforms `128`-number vectors until the very end when the winning token ID is looked up back in `model.vocab[next_id]`.

## Myth 7: "Doesn't shrinking 32-bit floats (`FP32`) into 8-bit integers (`INT8`) destroy the model's intelligence?"

- **Short Answer:** **No—per-row symmetric `INT8` quantization preserves near-`FP32` accuracy while shrinking the model nearly `4×`.**
- **Proof from Our Model:** Neural-network weights naturally cluster smoothly around zero rather than spanning `10^{-38} .. 10^{+38}`. By giving **every individual matrix row** its own `FP32` scale factor `s = max(|row|) / 127.0` (`QuantizedTensor` in `ops.rs`), `255` evenly spaced steps (`-127..+127`) capture weight relationships within `< 0.4%` full-scale step error—compressing `mochi_stories.klastai` from `1,508.5 KiB` (`FP32`) down to **`393.8 KiB` (`3.83×` smaller)** so the entire model fits comfortably inside L2 CPU cache!

## Myth 8: "Do you need millions of lines of Python, CUDA, and C++ frameworks to build a real Transformer?"

- **Short Answer:** **No.** Massive frameworks exist to orchestrate multi-datacenter distributed training and hundreds of model variants—not because the core Transformer math is huge.
- **Proof from Our Model:** Our entire `#![no_std]`, zero-dependency `crates/klast-ai` engine—including custom IEEE-754 `sqrt_f32`, `exp_f32`, `ln_f32`, `sin_f32`, `cos_f32`, `BigramModel`, `.klastai` binary parser, `matmul_q8`, `RMSNorm`, `RoPE`, `KV-Cache`, `SwiGLU`, and `RVV 1.0` SIMD assembly—is roughly **1,500 lines of heavily commented Rust**, and `forward_token` itself is **20 lines**!

## Myth 9: "Won't running AI inference on a bare-metal single-core OS freeze the GUI and keyboard?"

- **Short Answer:** **Only if you run inference inside a blocking monolithic loop—cooperative actor time-slicing keeps the entire desktop silky smooth.**
- **Proof from Our Model:** Inside `crates/services/src/ai.rs`, `AiActor` never hogs the CPU for an entire paragraph. It prefills at most `2` prompt tokens or generates `1` output token per `Message::AiStep` turn, immediately returning control to the `klastOS` scheduler. Between every single token, `CompositorActor` repaints `KlastWM` at `40 FPS` and `ShellActor` processes `Ctrl+C` (`AiCmd::Cancel`) with zero lag.

## Myth 10: "Is a 70-billion-parameter cloud LLM a totally different kind of technology from our Nano-Transformer?"

- **Short Answer:** **Architecturally, they are siblings built from the exact same blueprint—differing in highway width and skyscraper height, not in physics.**
- **Proof from Our Model:** Compare our bare-metal `mochi_stories.klastai` model side-by-side against a frontier Llama-class 70B model:

| Architectural Component | Our `klastOS` Nano-Transformer (`~394 KiB`) | Frontier Cloud LLM (`70B` Llama-Class) | Same Core Mechanism? |
| :--- | :---: | :---: | :---: |
| **Tokenization** | Subword `BPE` (`V = 192`) | Subword `BPE` (`V = 128,256`) | **Yes** (ID lookup) |
| **Embedding Width (`dim`)** | `128` coordinates | `8,192` coordinates | **Yes** (`[V, dim]` map) |
| **Stacked Layers (`n_layers`)** | `4` layers (`4` heads) | `80` layers (`64` heads) | **Yes** (`Pre-RMSNorm`) |
| **Position & Context** | `RoPE` + Causal `KV-Cache` | `RoPE` + Causal `KV-Cache` | **Yes** (rotations + cache) |
| **Feed-Forward Block** | Gated `SwiGLU` (`SiLU`) | Gated `SwiGLU` (`SiLU`) | **Yes** (gated FFN) |
| **Quantized Weight Size** | **`393.8 KiB`** (`INT8`) | `~70 GiB` (`INT8`) | **Yes** (dot-product SIMD) |

Once you can trace every multiplication inside `394 KiB` on `klastOS` and **Orange Pi RV2**, you hold the exact mental key to every Transformer running in the world today.
