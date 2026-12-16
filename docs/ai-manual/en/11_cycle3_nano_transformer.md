# Chapter 11: Cycle 3 — Building the Complete Quantized Nano-Transformer

## 11.1 Assembling the Whole Machine in `#![no_std]` Rust (`transformer.rs`)

Pause for a moment and look at the workbench in front of us. In Cycle 1 (`bigram.rs`), we built the outer autoregressive loop and saw why a 1-character lookup table hits an exponential memory wall. In Cycle 2 (`ops.rs`, `format.rs`, and `AiActor`), we forged every individual part of a modern Large Language Model: flat 1D row-major `INT8` matrix multiplication (`matmul_q8`), `RMSNorm`, `SiLU`, `RoPE` clock-hand rotations, the `.klastai` (`KAI1`) binary container, and cooperative `Message::AiStep` actor streaming.

Now, in `crates/klast-ai/src/transformer.rs`, **we bolt all of those parts together into a complete, Llama-style quantized Nano-Transformer**—using **Tied Embeddings** (*reusing the input embedding table as the final output scoreboard rather than storing a duplicate classifier matrix*) and **`SwiGLU`** (*Swish-Gated Linear Unit*, a gated two-branch Feed-Forward block explained in Section 11.2)—and discover that the entire top-level forward pass (`forward_token`) fits in **twenty readable lines of `#![no_std]` Rust**!

```rust
pub fn forward_token<'a>(
    model: &KlastAiModel,
    state: &'a mut NanoRunState,
    token_id: usize,
    pos: usize,
) -> &'a mut [f32] {
    let n_heads = model.header.n_heads as usize;
    let seq_len = model.header.seq_len as usize;

    // 1. Map token ID onto D coordinates (Chapter 4)
    embed_token(model, token_id, &mut state.x);

    // 2. N stacked Attention + SwiGLU blocks (Ch 3 & 5)
    for (l_idx, layer) in model.layers.iter().enumerate() {
        causal_self_attention_step(
            l_idx, layer, pos, n_heads, seq_len, state,
        );
        swiglu_ffn_step(layer, state);
    }

    // 3. Final RMSNorm + Tied Classifier Logits (Ch 6)
    rmsnorm(
        &mut state.xb, &state.x, &model.rms_final, 1e-5,
    );
    matmul_q8(
        &mut state.logits,
        &state.xb,
        &mut state.q_scratch,
        &model.token_embedding.as_view(),
    );
    &mut state.logits
}
```

Compare every single line of `forward_token` against Figure 11.1:

![Cycle 3 — Complete Quantized Nano-Transformer Forward Pass & Bare-Metal Apps](../../assets/ai-manual/vec_ai_ch9_nano_transformer_en.svg)
*Figure 11.1 — Left: One zero-allocation `forward_token(token_id, pos)` step flowing down the `128`-dimensional residual stream (`embed_token` $\rightarrow$ `4 × [Causal Attention w/ RoPE & KV-Cache + SwiGLU FFN]` $\rightarrow$ `RMSNorm` + Tied Classifier `logits[192]`). Right: Laptop training via `tools/train_nano/train.py` exports `394 KiB` `INT8` `.klastai` models powering `ai story`, `ai code`, and `Ctrl+Space` inside `KlastEdit`.*

Notice two crucial systems-engineering choices right at the top of `transformer.rs`:
1. **Zero Heap Allocations per Token (`NanoRunState`):** Before generating a single token, `NanoGenerator::new` allocates all scratch vectors (`x`, `xb`, `xb2`, `hb`, `hb2`, `q`, `k`, `v`, `att`, `logits`, `q_scratch`) and the `KV-Cache` **once** inside `NanoRunState`. During generation, `forward_token` performs **zero `malloc` / `free` calls**, eliminating **heap fragmentation** (*swiss-cheese gaps left behind in RAM by thousands of tiny allocate/free cycles*) on bare-metal `klastOS`!
2. **Tied Input/Output Embeddings:** Look at Step 3 of `forward_token`—instead of storing a second `[vocab_size, dim]` classifier matrix at the end of the file, we score the normalized final vector `state.xb` directly against `model.token_embedding`! Because nearby concepts already share nearby coordinates on Chapter 4's *Map of Meaning*, reusing `token_embedding` as the output scoreboard saves `24–64 KiB` of RAM and helps small models converge faster.

> [!TIP]
> **💡 Analogy — The Residual Stream (`x += xb2`) as a Shared Conveyor Whiteboard**
> Look at how every Attention sub-block and every SwiGLU sub-block finishes with **`state.x[i] += state.xb2[i]`** (*adding* its update onto `state.x` rather than overwriting `state.x`).
>
> Imagine passing a message down a line of `8` people:
> - Without residual connections, each person erases the previous note and rewrites it from memory (*the childhood game of Telephone*—by layer 8, the original word is garbled!).
> - With a **Residual Stream**, a single whiteboard (`state.x`) glides down a conveyor belt. Layer 0 reads the token's raw coordinates and jots a sticky note (`+xb2`: *"preceded by adjective `glowing`"*). Layer 1 reads both notes and adds `+"subject is `Mochi`"`. Every layer refines the shared whiteboard while keeping earlier facts crystal clear!

## 11.2 Inside `KV-Cache`, Causal Masking, and `SwiGLU`

Let's open the two workhorse functions inside each Transformer layer of `crates/klast-ai/src/transformer.rs`:

### 1. Multi-Head Causal Self-Attention with `KV-Cache`
Why is a **`KV-Cache`** indispensable on embedded hardware? Suppose we have generated `40` tokens so far and want token `41`. Without a cache, Layer `l` would have to re-multiply `wq`, `wk`, and `wv` across all `40` earlier tokens all over again—turning generation of an `S`-token story into slow $O(S^2)$ matrix multiplications!

Because our Transformer is **causal** (token `5` could only ever look at tokens `0..=5`, so token `5`'s rotated `Key` and `Value` vectors *never change* when token `40` arrives later!), we compute `k` and `v` for position `pos` **once** and park them inside `state.key_cache` and `state.value_cache`:

```rust
// 1. Normalize, project Q/K/V in INT8, and apply RoPE
rmsnorm(&mut state.xb, &state.x, &layer.rms_att, 1e-5);
matmul_q8(&mut state.q, &state.xb, &mut state.q_scratch,
          &layer.wq.as_view());
matmul_q8(&mut state.k, &state.xb, &mut state.q_scratch,
          &layer.wk.as_view());
matmul_q8(&mut state.v, &state.xb, &mut state.q_scratch,
          &layer.wv.as_view());
rope(&mut state.q, &mut state.k, pos, head_dim);

// 2. Park rotated K and V into KV-Cache slot (l, pos)
let base = layer_idx * seq_len * dim;
let slot = base + pos * dim;
state.key_cache[slot..slot + dim]
    .copy_from_slice(&state.k);
state.value_cache[slot..slot + dim]
    .copy_from_slice(&state.v);
```

Now look at how **Causal Masking** (Chapter 5's upper-right `×` triangle) works at inference time—we don't even allocate an $S \times S$ mask matrix or add $-\infty$! Simply looping **`for t in 0..=pos`** guarantees by construction that head `h` never peeks past `pos`:

```rust
let scale = 1.0 / sqrt_f32(head_dim as f32);
for h in 0..n_heads {
    let h_off = h * head_dim;
    let q_h = &state.q[h_off..h_off + head_dim];

    // Causal spotlight: score ONLY steps t in 0..=pos!
    for t in 0..=pos {
        let k_off = base + t * dim + h_off;
        let k_h = &state.key_cache[k_off..k_off + head_dim];
        let mut dot = 0.0f32;
        for i in 0..head_dim {
            dot += q_h[i] * k_h[i];
        }
        state.att[t] = dot * scale;
    }
    softmax(&mut state.att[0..=pos]);

    // Blend cached Values 0..=pos weighted by att[t]
    let out_h = &mut state.xb[h_off..h_off + head_dim];
    out_h.fill(0.0);
    for t in 0..=pos {
        let a = state.att[t];
        let v_off = base + t * dim + h_off;
        let v_h = &state.value_cache[v_off..v_off + head_dim];
        for i in 0..head_dim {
            out_h[i] += a * v_h[i];
        }
    }
}
```

How much RAM does our entire `KV-Cache` consume for a `4`-layer, `dim = 128`, `seq_len = 96` model?
`2 caches (K + V) × 4 layers × 96 tokens × 128 floats × 4 B = 393,216 bytes` (**`384 KiB`**)—less than `2.5%` of `klastOS`'s `16 MiB` kernel heap! And if a marathon story ever reaches `pos == seq_len`, `NanoGenerator::next_token` cleanly slides the context window by **re-prefilling** (*running existing prompt tokens forward once to populate fresh `KV-Cache` slots before resuming new-token decoding*) the most recent `seq_len / 2` tokens from its history ring so `RoPE` clock angles stay `100%` exact forever.

### 2. The `SwiGLU` Feed-Forward Thinking Block
Once Self-Attention has gathered context from earlier tokens onto the whiteboard (`state.x += wo * xb`), `swiglu_ffn_step` runs a **`SwiGLU`** (*Swish-Gated Linear Unit* — named after combining the smooth `Swish`/`SiLU` curve with a *Gated Linear Unit*) two-branch MLP on the current token. Unlike a classic single-branch hidden layer, `SwiGLU` splits into a **Value branch (`w3`)** proposing candidate features and a **Gate branch (`w1`)** acting as a dimmer knob that multiplies element-by-element to pass relevant features and mute irrelevant ones:

```rust
rmsnorm(&mut state.xb, &state.x, &layer.rms_ffn, 1e-5);
matmul_q8(&mut state.hb, &state.xb, &mut state.q_scratch,
          &layer.w1.as_view()); // Gate branch
matmul_q8(&mut state.hb2, &state.xb, &mut state.q_scratch,
          &layer.w3.as_view()); // Value branch

for i in 0..hidden_dim {
    state.hb[i] = silu(state.hb[i]) * state.hb2[i];
}

matmul_q8(&mut state.xb2, &state.hb, &mut state.q_scratch,
          &layer.w2.as_view()); // Project back to dim
for i in 0..dim {
    state.x[i] += state.xb2[i];
}
```

Think of `w1` passed through `silu` as an **intelligent dimmer switch** deciding *which* hidden features inside `w3` are relevant right now (e.g., turning on the `"KlastScript loop body"` neurons after seeing `while i < times do` while dimming the `"story fairytale"` neurons to zero!).

> [!NOTE]
> **🔍 Under the Hood — Word-Boundary BPE Pre-Tokenization (Avoiding the Trailing-Space Trap!)**
> When you build your own subword tokenizer in `tools/train_nano/train.py`, a subtle trap awaits naive Byte-Pair Encoding (`BPE`): if you allow BPE to merge letters with trailing spaces, common words in your training corpus become tokens like **`"glowing "`** (with a space glued onto the end!).
>
> What happens at inference time when a user types `ai story "Mochi found a glowing"`—*without* a trailing space? Greedy tokenization cannot match `"glowing "`, so it chops `"glowing"` into sub-pieces (`"gl" + "ow" + "ing"`) that **never appeared once in the encoded training set**!
>
> Just like `GPT-2` and `tiktoken`, `train.py` enforces **lexical category pre-tokenization**: BPE merges identifier letters with identifier letters (`"Mochi"`, `"glowing"`, `"gpio_write"`) and indentation spaces with spaces (`"    "`), while keeping punctuation (`"("`, `"."`) separate. As a result, `"Mochi found a glowing"` tokenizes identically whether or not a space follows—and `encode_prompt` in `#![no_std]` Rust needs only a 20-line greedy longest-prefix scan!

## 11.3 Training Custom `.klastai` Models on Your Laptop (`tools/train_nano/`)

How do we turn plain-text stories or `KlastScript` programs into `~394 KiB` quantized `.klastai` models? Open `tools/train_nano/train.py`!

We designed `train.py` with a **dual automatic backend** so it runs out of the box on *any* developer laptop—even offline without `pip` or a GPU:
- **PyTorch Backend (`--backend torch`):** Automatically selected whenever `import torch` is available (`CUDA`, Apple `MPS`, or `CPU`), executing a clean ~90-line `NanoModel(nn.Module)` with **`AdamW`** (*Adaptive Moment Estimation with Weight Decay* — the industry-standard Gradient Descent optimizer that gives every weight its own smoothed momentum and adaptive step size) and **gradient clipping** (*capping sudden huge error spikes so one unusual sentence never destabilizes weights*).
- **Zero-Dependency Native C99 / BLAS Backend (`--backend c`):** When PyTorch is not installed, `train.py` automatically compiles `tools/train_nano/c_trainer.c` (`cc -O3 -ffast-math`, linking Apple's `Accelerate` **`BLAS`**—*Basic Linear Algebra Subprograms*, vendor-tuned CPU matrix routines—on macOS or portable ISO C99 loops on Linux/BSD) and trains a `4`-layer, `dim = 128`, `n_heads = 4`, `386,176`-parameter Nano-Transformer to **`loss < 0.06` in under `7 seconds`**!

Run `train.py --preset all` on your host computer to train and quantize both bundled `klastOS` models from `tools/train_nano/datasets/`:

```bash
$ python3 tools/train_nano/train.py --preset all --steps 900

==> Training 'mochi_stories.klastai' from 'mochi_stories.txt'
  [tokenizer] BPE vocab_size=192 (96 ASCII + 96 merges)
  [arch]      dim=128, hidden_dim=64, n_layers=4, n_heads=4
  [step    1/ 900] loss = 5.8187 | lr = 0.00007
  [step  400/ 900] loss = 0.6369 | lr = 0.00201
  [step  800/ 900] loss = 0.0584 | lr = 0.00039
  [export]    Wrote models/mochi_stories.klastai
              (393.8 KiB vs 1508.5 KiB FP32, 3.83x smaller)

==> Training 'klastscript_helper.klastai'
  [step    1/ 900] loss = 5.7175 | lr = 0.00007
  [step  900/ 900] loss = 0.0459 | lr = 0.00030
  [export]    Wrote models/klastscript_helper.klastai
              (393.9 KiB vs 1508.5 KiB FP32, 3.83x smaller)
```

Want to train your own custom bare-metal model on your favorite notes, poems, or shell recipes and pack it onto `sd.img`? It takes two commands:

```bash
$ python3 tools/train_nano/train.py \
    --dataset my_corpus.txt \
    --out models/my_custom.klastai \
    --steps 1000
$ python3 tools/mkfat32.py sd.img --firmware-dir firmware
```

Because `tools/mkfat32.py` automatically stages every `.klastai` file inside `./models/` into `/models/` on the FAT32 image, you can immediately boot `klastOS` and query it with `ai run /models/my_custom.klastai "Your prompt"`!

## 11.4 Mochi Storyteller & KlastScript Helper Live on `klastOS`

Both pre-trained `4`-layer Nano-Transformers ship ready to run on every `klastOS` SD image (`/models/mochi_stories.klastai` and `/models/klastscript_helper.klastai`). Let's take both for a spin!

### 1. Mochi Storyteller (`ai story`)
At the `klastos>` shell prompt, run `ai story` with an opening phrase:

```txt
klastos> ai story "Mochi found a glowing"
[AiActor Nano-Transformer | /models/mochi_stories.klastai | L=4 D=128 V=192]
Mochi found a glowing lantern under the old oak tree beside the workshop.
Inside the glass globe danced a tiny blue spark that hummed a gentle tune
whenever Mochi purred.
[AiActor: 56 tokens generated across 61 cooperative slices in 42.180 ms]
```

Compare that coherent, multi-sentence scene against Cycle 1's 1-character Bigram predictor! Across `56` generated subword tokens, the `4` causal Self-Attention heads effortlessly remember `"glowing lantern"`, connect `"Inside the glass globe"` back to the lantern `14` words earlier, and keep `"Mochi"` as the purring protagonist—all inside `394 KiB` of `INT8` weights!

### 2. KlastScript Helper (`ai code` & `Ctrl+Space` Inside `KlastEdit`)
Need offline help remembering `KlastScript` GPIO, `OLED`, or 2D geometry syntax without an internet connection? Run `ai code` right in the terminal:

```txt
klastos> ai code "func blink"
[AiActor Nano-Transformer | /models/klastscript_helper.klastai | temp=0.15]
func blink_fast(pin, count, delay_ms)
    gpio_mode(pin, "OUTPUT")
    for step in 1..=count do
        gpio_write(pin, 1)
        sleep_ms(delay_ms)
        gpio_write(pin, 0)
        sleep_ms(delay_ms)
    end
end
[AiActor: 49 tokens generated across 52 cooperative slices in 36.840 ms]
```

Even better, open **`KlastEdit`** in its own tiled `KlastWM` window to write a brand-new script:
1. Run `edit /my_blink.ks` at the `klastos>` prompt.
2. Press **`i`** to enter `INSERT` mode and type `func blink` (or `func show_oled_card` or `func draw_rings`).
3. Press **`Ctrl+Space`** (or `:ai` from Normal mode)!
4. `KlastEditActor` sends your preceding buffer lines to `AiActor` (`echo_prompt: false, stop_at_block_end: true`). Token by token, `AiActor` streams the indented `KlastScript` function body directly at your live cursor, halting automatically at the closing `end`—while `AiActor` keeps `klastscript_helper.klastai` cached in RAM so your second `Ctrl+Space` triggers with **zero SD-card load latency**!
5. Save with `:wq` and execute your AI-assisted script immediately via `run /my_blink.ks`!
