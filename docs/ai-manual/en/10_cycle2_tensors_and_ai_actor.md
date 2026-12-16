# Chapter 10: Cycle 2 — Tensors in Bare-Metal Rust, `.klastai` & `AiActor`

## 10.1 Demystifying "Tensors": Why Matrices Live as Flat 1D Arrays in RAM

Few words in modern software sound more intimidating than **Tensor**. Open an academic deep-learning framework and you are immediately greeted by `4D` tensor abstractions, stride descriptors, and gigabytes of C++ template machinery.

Strip away the academic vocabulary, and a **tensor** is nothing more than a **regular grid of numbers**:
- A **0D tensor** is a single number (`f32` or `i8` — a *scalar*).
- A **1D tensor** is a list of numbers (`&[f32]` — a *vector*, like a `64`-coordinate token embedding).
- A **2D tensor** is a table of `rows × cols` numbers (a *matrix*, like `W_q` of shape `[64, 64]`).

Now ask a bare-metal systems question: **how does physical RAM store a 2D table of `rows × cols` numbers?**

Physical RAM chips do not have "rows" or "columns"—hardware memory is just **one long 1D street of sequential byte addresses** (`0x0000`, `0x0001`, `0x0002`, ...). Beginners coming from scripting languages sometimes represent a 2D matrix in Rust as `Vec<Vec<i8>>` (a vector of heap pointers to separate row allocations). **Never do that inside an inference engine!** A `Vec<Vec<i8>>` scatters rows randomly across the heap, wastes `24 bytes` of metadata per row on 64-bit CPUs, and stalls the CPU with **cache misses** (*forcing the processor to wait hundreds of cycles for slow external DRAM whenever the next row isn't sitting inside its fast on-chip L1/L2 cache*) on every row jump.

Instead, professional inference engines—including `crates/klast-ai`—store every 2D matrix of shape `[rows, cols]` as **one single, flat, contiguous 1D slice (`&[i8]`) in Row-Major order**:
- Row `0` sits at indices `0 .. cols`.
- Row `1` sits immediately after it at `cols .. 2 * cols`.
- In general, cell `(r, c)` lives at the simple arithmetic address:

$$ \text{index}(r, c) = r \times \text{cols} + c $$

And slicing out all of row `r` for a dot product is a zero-copy, cache-friendly Rust range `&data[r * cols .. (r + 1) * cols]`!

> [!TIP]
> **💡 Analogy — Numbering Theater Seats with One Continuous Ribbon**
> Imagine a small cinema with `2` rows of `4` seats (`8` seats total). Instead of building separate floating balconies connected by rope bridges (`Vec<Vec<i8>>`), lay all `8` chairs end-to-end along one straight hallway (`0..8`):
> - Seats `0..4` are **Row 0**.
> - Seats `4..8` are **Row 1**.
>
> Want Seat `c = 2` in Row `r = 1`? Walk straight to chair `1 * 4 + 2 = 6`. Zero pointer detours, zero wasted hallway space, and a wide vector scanner (`RVV 1.0`) can sweep straight down the row at full memory bandwidth!

Look at how flat 1D row-major tensors, our `.klastai` (`KAI1`) binary model file, and `AiActor` fit together across Cycle 2:

![Cycle 2 Architecture — 1D Row-Major Tensors, .klastai (KAI1) & Cooperative AiActor](../../assets/ai-manual/vec_ai_ch8_klastai_and_actor_en.svg)
*Figure 10.1 — Top-left: A 2D `[rows, cols]` quantized matrix flattened into one contiguous 1D `i8` slice paired with `rows` `FP32` scale factors. Top-right: The 32-byte `KAI1` `.klastai` binary header followed by `RMSNorm` gains, `INT8` weight blocks, and UTF-8 vocabulary. Bottom: `AiActor` loads `/models/nano_mochi.klastai` from `StorageActor` and streams tokens in 4-step `Message::AiStep` cooperative slices.*

## 10.2 Inside `ops.rs`: Pure `#![no_std]` Quantized Math Primitives

Open `crates/klast-ai/src/ops.rs`. Because `klast-ai` runs directly inside bare-metal `klastOS` kernels (`#![no_std]`, `#![forbid(unsafe_code)]`, zero external crate dependencies), we do not even link C's `libm` math library! Every single elementary math helper (`sqrt_f32`, `exp_f32`, `ln_f32`, `sin_f32`, `cos_f32`) is written right in front of you in ~80 lines of transparent safe Rust—for instance, `sqrt_f32` halves the IEEE-754 exponent bits for an instant initial estimate and runs four **Newton-Raphson divide-and-average steps** (`g = 0.5 * (g + x / g)`, an ancient recipe that doubles accurate digits on every iteration) to reach full 24-bit `f32` precision (`< 1e-7` error)!

On top of those elementary helpers, `ops.rs` builds the six core primitives of a modern Llama/Qwen-style Nano-Transformer:

### 1. Symmetric `INT8` Dot Product & Matrix-Vector Multiply (`matmul_q8`)
Each quantized matrix is borrowed as a `QuantizedTensor<'a>` holding `data: &'a [i8]` (`rows * cols` weights) and `scales: &'a [f32]` (`rows` per-row scale factors). Notice how `matmul_q8` avoids **any heap allocation** in the hot loop by quantizing the input activation vector `x` once into caller-provided `x_q_scratch`:

```rust
#[inline]
pub fn dot_product_i8_scalar(a: &[i8], b: &[i8]) -> i32 {
    assert_eq!(a.len(), b.len());
    let mut acc: i32 = 0;
    for (&x, &y) in a.iter().zip(b.iter()) {
        acc += (x as i32) * (y as i32);
    }
    acc
}

pub fn matmul_q8(
    out: &mut [f32],
    x: &[f32],
    x_q_scratch: &mut [i8],
    w: &QuantizedTensor<'_>,
) {
    let x_q = &mut x_q_scratch[..w.cols];
    let x_scale = quantize_slice_i8(x, x_q);
    if x_scale == 0.0 {
        out.fill(0.0);
        return;
    }

    for (r, out_slot) in out.iter_mut().enumerate() {
        let off = r * w.cols;
        let w_row = &w.data[off..off + w.cols];
        let acc = dot_product_i8_scalar(w_row, x_q);
        *out_slot = (acc as f32) * (w.scales[r] * x_scale);
    }
}
```

Count how little floating-point work happens here: across an entire `64`-column row, **all `64` multiply-accumulates run in pure integer `i32` arithmetic**, followed by **one single float rescale** `(acc as f32) * (w.scales[r] * x_scale)` at the end of the row! And in Cycle 4, swapping `dot_product_i8_scalar` for `dot_product_i8_rvv` on the **Orange Pi RV2** accelerates every single matrix in the model at once!

### 2. `RMSNorm`, `SiLU`, and Rotary Position Embeddings (`RoPE`)
Modern Transformers add three lightweight vector operations around `matmul_q8`:
- **`rmsnorm(out, x, weight, eps)` (*Root-Mean-Square Layer Normalization*):** As a token's coordinate vector passes through dozens of matrix multiplications, its numbers could easily drift wildly too large or shrink toward zero. **`RMSNorm` acts like an automatic studio audio leveler** right before each layer: it measures the vector's average root-mean-square energy, divides every coordinate by that energy (adding a tiny safety constant $\epsilon = 10^{-5}$ so an all-zero vector never divides by zero), and multiplies each slot by a learned gain slider $w_i$:
  $$\text{RMSNorm}(x)_i = \frac{x_i}{\sqrt{\frac{1}{D}\sum_{j=0}^{D-1} x_j^2 + \epsilon}} \cdot w_i$$
- **`silu(x)` (*Sigmoid Linear Unit*, `x / (1.0 + exp_f32(-x))`):** A smooth, curved cousin of Chapter 3's `ReLU` used inside `SwiGLU` feed-forward layers so gradients flow cleanly during training.
- **`rope(q, k, pos, head_dim)` (*Rotary Position Embeddings*):** Remember from Chapter 5 that Self-Attention compares `Query` and `Key` vectors via dot products, which by themselves don't know *word order* (`"dog bit cat"` vs. `"cat bit dog"`). Instead of adding fixed position offsets to token embeddings, **RoPE pairs adjacent coordinates `(v[2i], v[2i+1])` like hands on a row of clocks** and rotates them by angle $\theta = \text{pos} \cdot 10000^{-2i / d_{\text{head}}}$:

```rust
let v0 = head[c0];
let v1 = head[c1];
head[c0] = v0 * cos_a - v1 * sin_a;
head[c1] = v0 * sin_a + v1 * cos_a;
```

Because rotating two 2D clock hands by `pos_q` and `pos_k` leaves an angle of **`(pos_q - pos_k)`** between them, their attention dot product `q · k` **automatically depends only on relative distance between tokens**—a geometric gem verified directly in `ops.rs`'s unit test `rope_preserves_vector_norms_and_encodes_relative_position`!

## 10.3 Inspecting `.klastai` (`KAI1`) Byte-by-Byte with `hexdump` and `ai info`

Commercial AI formats often bury weights inside complex protobufs or multi-megabyte JSON metadata trees. For `klastOS` (`crates/klast-ai/src/format.rs`), we designed **`.klastai` (`KAI1` v1)** around one guiding rule: **any learner should be able to decode a model's entire architecture by hand from two lines of `hexdump`!**

Every `.klastai` file begins with an exact **32-byte (`0x20`-byte) little-endian (`LE`) header** (*"little-endian" means multi-byte integers store their least-significant byte at the lowest address first—native to ARM, x86, and RISC-V—and **`magic` bytes** are a 4-byte signature at offset `0`, like `%PDF` or `\x89PNG`, identifying the file format immediately*):

| Byte Offset | Size | Type | Field | Demo Value (`/models/nano_mochi.klastai`) |
| :--- | :--- | :--- | :--- | :--- |
| `0x00..0x04` | `4 B` | `[u8; 4]` | `magic` | `b"KAI1"` (`4b 41 49 31`) |
| `0x04..0x08` | `4 B` | `u32 LE` | `version` | `1` (`01 00 00 00`) |
| `0x08..0x0C` | `4 B` | `u32 LE` | `vocab_size` | `96` (`60 00 00 00`, since `0x60 = 96`) |
| `0x0C..0x10` | `4 B` | `u32 LE` | `dim` | `64` (`40 00 00 00`, since `0x40 = 64`) |
| `0x10..0x14` | `4 B` | `u32 LE` | `hidden_dim` | `128` (`80 00 00 00`, since `0x80 = 128`) |
| `0x14..0x18` | `4 B` | `u32 LE` | `n_layers` | `2` (`02 00 00 00`) |
| `0x18..0x1C` | `4 B` | `u32 LE` | `n_heads` | `4` (`04 00 00 00` $\rightarrow$ `head_dim = 16`) |
| `0x1C..0x20` | `4 B` | `u32 LE` | `seq_len` | `128` (`80 00 00 00`) |

Boot `klastOS` and run `hexdump /models/nano_mochi.klastai 32` right at the prompt:

```txt
klastos> hexdump /models/nano_mochi.klastai 32
[hexdump: 94560 total bytes; showing 32 B]
0000: 4b 41 49 31 01 00 00 00 60 00 00 00 40 00 00 00  KAI1....`...@...
0010: 80 00 00 00 02 00 00 00 04 00 00 00 80 00 00 00  ................
```

Look at those two rows—**zero hidden mysteries!** In little-endian order (least-significant byte first), `60 00 00 00` is `0x00000060 = 96` (`vocab_size`), `40 00 00 00` is `0x40 = 64` (`dim`), `80 00 00 00` is `0x80 = 128` (`hidden_dim`), followed by `02` (`2` layers), `04` (`4` heads), and `80` (`128` max sequence length)!

Now run `ai info /models/nano_mochi.klastai` to watch `AiActor` fetch the file asynchronously from `StorageActor`, validate every tensor bound, and print the complete byte-offset map:

```txt
klastos> ai info /models/nano_mochi.klastai
KlastAI Binary Model Inspector (.klastai / magic: b"KAI1" v1):
  File Path        : /models/nano_mochi.klastai
  File Size        : 94560 B (92.3 KiB)  vs  353536 B FP32 (3.73x smaller)
  Architecture     : Nano-Transformer (RMSNorm + RoPE + MHA + SwiGLU)
  Dimensions       : vocab_size=96 | dim=64 | hidden_dim=128
  Attention & Ctx  : n_layers=2 | n_heads=4 (head_dim=16) | seq_len=128
  Parameters       : 88384 total (88064 INT8 weights + 320 FP32 RMSNorm)
  Quantization     : Symmetric INT8 + 1248 per-row FP32 scales (4992 B)
  Vocabulary       : 96 decoded UTF-8 tokens
  OFFSET      TENSOR               SHAPE        SCALES(FP32)  WEIGHTS(INT8)
  -------------------------------------------------------------------------
  0x00000000  <KAI1 header>        [32 B]                0 B            0 B
  0x00000020  layer0.rms_att       [64]                256 B            0 B
  0x00000120  layer0.rms_ffn       [64]                256 B            0 B
  0x00000220  layer1.rms_att       [64]                256 B            0 B
  0x00000320  layer1.rms_ffn       [64]                256 B            0 B
  0x00000420  rms_final            [64]                256 B            0 B
  0x00000520  token_embedding      [96, 64]            384 B         6144 B
  0x00001ea0  layer0.wq            [64, 64]            256 B         4096 B
  ...
```

> [!NOTE]
> **🔍 Under the Hood — Why `#![forbid(unsafe_code)]` Uses `from_le_bytes` Instead of `transmute`**
> C programs often load binary model files by `mmap`-ing a raw byte pointer and casting `(const float*)(buf + offset)` directly. On `32-bit` **`ARMv6` (Raspberry Pi Zero)** and strict embedded RISC-V profiles, **memory alignment** rules require every 4-byte `f32` to sit at a RAM address divisible by `4`—**dereferencing an unaligned `f32` pointer triggers an immediate hardware Data Abort crash!** Worse, casting arbitrary disk bytes via `unsafe { core::mem::transmute }` risks undefined behavior if a corrupted SD file is truncated.
>
> In `crates/klast-ai/src/format.rs`, `KlastAiModel::from_bytes` verifies `bytes.len() >= header.min_file_bytes()` up front and decodes every float safely via `f32::from_le_bytes([b0, b1, b2, b3])`—**`100%` immune to alignment traps, endianness bugs, and buffer over-reads, with zero `unsafe` blocks anywhere in the crate!**

## 10.4 Cooperative Streaming: How `AiActor` Keeps `KlastWM` at `40 FPS`

Remember `klastOS`'s golden architectural rule from Volume II: **the kernel is a single-core cooperative message-passing microkernel without preemptive thread time-slicing** (*unlike desktop OSes where a hardware timer forcibly interrupts threads mid-function, cooperative actors run one quick turn and politely hand the CPU back at well-defined checkpoints*). Every subsystem—`CompositorActor` (`KlastWM`), `ShellActor`, `StorageActor`, `NetActor`, `GpioActor`, and now **`AiActor`** (`crates/services/src/ai.rs`)—runs one `Actor::handle(&mut self, msg, ctx)` turn to completion and returns control to the round-robin `Scheduler`.

Think about what would happen if `AiActor` generated `500` tokens inside a single giant `for _ in 0..500` loop before returning from `handle`:
1. `CompositorActor` could not present `40 FPS` graphical frames until all `500` tokens finished—freezing window tiling (`Ctrl+T`) and clock updates!
2. `ShellActor` could not read UART/keyboard input—meaning **`Ctrl+C` could never interrupt a runaway prompt**!
3. Sending `500` individual token messages in one burst would overflow `ShellActor`'s `256`-slot bounded **`FIFO` inbox** (*First-In, First-Out message queue, processed in arrival order like a bakery ticket line*)!

How does `AiActor` solve all three problems cleanly? **Self-scheduled cooperative continuation slices (`Message::AiStep`) with inbox backpressure** (*"backpressure" means pausing production for a tick whenever the receiver's mailbox is nearly full—like a barista waiting when the pickup counter has no room for more cups*):

```rust
fn step_active_job(&mut self, ctx: &mut Context<'_>) {
    let Some(mut job) = self.active_job.take() else {
        return;
    };

    // 1. Backpressure: keep headroom in ShellActor inbox
    if ctx.available_inbox_slots(job.reply_to) < 3 {
        job.stalled_on_inbox = true;
        self.active_job = Some(job);
        return;
    }

    // 2. Generate a small bounded slice (4 tokens/chars)
    let count = job.remaining.min(4).max(1);
    let mut chunk = String::with_capacity(8);
    for _ in 0..count {
        let next = self.sample_step(&mut job);
        chunk.push(next);
    }
    job.remaining -= count;

    // 3. Stream chunk immediately to ShellActor
    let _ = ctx.send(
        job.reply_to,
        Message::AiResponse(AiEvent::StreamChunk {
            text: chunk,
        }),
    );

    // 4. Yield to Scheduler & queue next slice!
    if job.remaining == 0 {
        self.finish_job(job, ctx);
    } else {
        let _ = ctx.send(ctx.self_id(), Message::AiStep);
        self.active_job = Some(job);
    }
}
```

Watch the cooperative dance in Figure 10.1's bottom panel when you run `ai bigram --len 200 Mochi` and press `Ctrl+T` or `Ctrl+C` mid-stream:
1. `AiActor` computes just **`4` steps** (`< 0.1 ms`), pushes one `StreamChunk` to `ShellActor`, drops `Message::AiStep` at the *back* of its own inbox, and yields immediately.
2. On the very next scheduler ticks, `ShellActor` paints the new characters onto the terminal window, and `CompositorActor` composites the screen smoothly at `40 FPS`—so pressing `Ctrl+T` toggles `KlastWM` between Master-Stack Tiling and Monocle live while text streams!
3. If you press **`Ctrl+C` (`0x03`)**, `ShellActor` dispatches `AiCmd::Cancel`. Because `Message::is_urgent_control()` marks `AiCmd::Cancel` as urgent, the kernel scheduler pushes it straight to the **front** of `AiActor`'s inbox ahead of `Message::AiStep`, halting generation on the very next turn and returning `klastos>` cleanly!

With our zero-dependency `#![no_std]` quantized math engine (`ops.rs`), our `hexdump`-friendly `.klastai` model loader (`format.rs`), and our cooperative `AiActor` streaming pipeline all verified and tested on bare metal, every single systems and mathematical foundation is in place—ready to assemble the full multi-layer Nano-Transformer forward pass in Cycle 3!
