# AI Demystified: Building a Nano-Transformer from Scratch on klastOS & Orange Pi RV2

**Part II: Building the Nano-Transformer on klastOS**

---

### From Mental Models to Bare-Metal `#![no_std]` Rust

In Part I (Chapters 1–8), we dismantled the illusion of AI magic and replaced it with six concrete building blocks—the autoregressive next-token loop, artificial neurons, token embeddings, causal self-attention, temperature-scaled `INT8` quantization, and wide RISC-V Vector (`RVV 1.0`) dot products—plus the math toolkit behind them. Now it is time to get our hands dirty and **build the actual inference engine from scratch in pure, zero-dependency `#![no_std]` Rust** (`crates/klast-ai`) running natively inside **klastOS**!

Rather than dumping two thousand lines of Transformer math onto the screen all at once, Part II follows an **incremental engineering spiral**:
- **Cycle 1 (Chapter 9):** Build a tiny ~100-line **character-level Bigram (Markov)** statistical predictor (`bigram.rs`) to prove out vocabulary encoding, log-probability logits, temperature dice-rolling, and live streaming—with zero neural networks.
- **Cycle 2 (Chapter 10):** Build our flat 1D `#![no_std]` quantized math primitives (`ops.rs`), design the **`.klastai` (`KAI1`)** binary model format (`format.rs`) inspectable directly with **`hexdump`** (*a byte-by-byte hexadecimal file viewer*), and wire up **`AiActor`** (`crates/services/src/ai.rs`) so `klastOS` loads models from FAT32 (`/models/`) and streams tokens cooperatively without dropping a single `40 FPS` `KlastWM` frame.
- **Cycle 3 (Chapter 11):** Assemble the complete 4-layer Llama-style quantized **Nano-Transformer** (`transformer.rs`) with `KV-Cache`, causal masking, and **`SwiGLU`** (*a gated two-branch Feed-Forward neuron block*), train two `~394 KiB` models on a laptop (`tools/train_nano/`), and run **Mochi Storyteller** (`ai story`) and **KlastScript Helper** (`ai code` + `Ctrl+Space` inside `KlastEdit`) live on `klastOS`!
- **Cycle 4 (Chapter 12):** Port `klastOS` to 64-bit RISC-V (`crates/arch-riscv64` and `crates/bsp-orangepi-rv2`, booting via **`OpenSBI` + `U-Boot`**—open RISC-V boot firmware and bootloader—with a plug-and-play **`simplefb`** HDMI pixel buffer), unlock `256-bit` **RISC-V Vector (`RVV 1.0`)** registers (`sstatus.VS`), and accelerate `dot_product_i8_rvv` **`6.41×`** (`> 2,100 tok/s`) verified live via `ai bench`!

# Chapter 9: Cycle 1 — Dice with Memory (The Character Bigram Baseline)

## 9.1 Why Start Without a Neural Network?

Ask any seasoned machine-learning systems engineer how they start building a brand-new language model pipeline, and you will hear a surprising rule of thumb: **never start with a deep neural network on day one.**

Why? Because half of any working LLM engine has nothing to do with hidden layers or attention matrices at all! Before a single neuron fires, your system already needs:
1. A bidirectional **vocabulary encoder/decoder** (`char` $\leftrightarrow$ integer token ID `0 .. V-1`).
2. A **scoring table** that produces `V` unnormalized next-token **logits** at each step.
3. A **temperature + Softmax categorical sampler** (*picking one discrete bucket according to its percentage share*) driven by a **deterministic pseudo-random number generator** (`PRNG`, `XorShift64` — *a fast bit-shifting formula that deals a repeatable sequence of "random" rolls from any starting seed*).
4. An **autoregressive loop** that streams tokens to your terminal and yields cooperatively to the operating system.

If we wire up all four of those pieces first using a simple **frequency-counting table**—known since Andrey Markov's 1913 poetry experiments as a **First-Order Markov Chain** (*a process whose next step depends **only** on its current state, with zero memory of how it arrived there—like a board-game piece whose next roll depends only on the square it stands on right now*), or in natural-language processing as a **Bigram Model** (*from Latin `bi-` = two + Greek `-gram` = written letter: a pair of two adjacent symbols*)—we get a working, testable text generator in roughly **100 lines of `#![no_std]` Rust**! Even better, watching *where* a Bigram model succeeds and *where* it comically falls apart gives you visceral, unforgettable intuition for why Self-Attention (Chapter 5) had to be invented.

> [!TIP]
> **💡 Analogy — Guessing the Next Letter Through a Cardboard Keyhole**
> Imagine sliding a strip of cardboard with a **1-letter keyhole** across an English page. You are not allowed to see the sentence, the paragraph, or even the current word—only the **single letter currently visible inside the keyhole**:
> - If the keyhole shows **`'q'`**, you don't need a supercomputer to bet `99%` on **`'u'`**.
> - If the keyhole shows **`'M'`** inside a `klastOS` manual, **`'o'`** (as in `"Mochi"`) is an overwhelmingly strong bet!
> - If the keyhole shows **`'o'`**, several plausible continuations compete: `'c'` (`"Mochi"`), `'n'` (`"on"`), `'t'` (`"boots"`), or `'o'` (`"boots"`).
>
> A Bigram model is simply a pocket notebook recording the exact historical odds for every single keyhole letter, paired with a weighted 96-sided die!

## 9.2 Counting Character Pairs: From Text Corpus to a `96 × 96` Grid

To keep Cycle 1 tiny and dependency-free inside `crates/klast-ai/src/bigram.rs`, we define a compact **96-symbol printable ASCII alphabet** (`BIGRAM_VOCAB_SIZE = 96`):
- Token **`0`** represents newline (`'\n'`).
- Tokens **`1 ..= 95`** represent the `95` standard printable ASCII characters from space (`' '`, `0x20`) through tilde (`'~'`, `0x7E`).

```rust
pub const BIGRAM_VOCAB_SIZE: usize = 96;

#[inline]
pub const fn encode_ascii(ch: char) -> usize {
    match ch {
        '\n' => 0,
        ' '..='~' => (ch as usize) - (' ' as usize) + 1,
        _ => 1, // Map tabs/non-ASCII safely to ' '
    }
}

#[inline]
pub const fn decode_ascii(idx: usize) -> char {
    if idx == 0 {
        '\n'
    } else if idx < BIGRAM_VOCAB_SIZE {
        ((idx - 1) as u8 + b' ') as char
    } else {
        ' '
    }
}
```

How does "training" work on our embedded 10-sentence `DEFAULT_CORPUS` (`"Mochi boots klastOS on bare metal..."`)? There is zero gradient descent and zero backpropagation—just **one linear `O(N)` pass** (*scanning the `N`-character text once from start to finish*) sliding a two-character window `(prev, next)` across the string and incrementing cell `counts[prev][next]` in a `96 × 96` grid of `u16` counters!

Look at how that `96 × 96` frequency grid turns immediately into temperature-controlled next-character predictions:

![Cycle 1 Bigram Predictor — Pair-Frequency Table & 1-Character Markov Dice](../../assets/ai-manual/vec_ai_ch7_bigram_matrix_en.svg)
*Figure 9.1 — Left: A `6 × 6` window into our `96 × 96` (`18 KiB`) character pair-count matrix trained on `DEFAULT_CORPUS`. Right: Given current character `prev = 'o'`, `sample_next` reads row `'o'`, converts observed counts into `ln(count)` logits, scales by temperature `T`, normalizes via `Softmax`, and rolls `XorShift64` to emit `'c'` (`"Moc..."`).*

Trace the highlighted amber row `prev = 'o'` in Figure 9.1 by hand:
1. Across our embedded `DEFAULT_CORPUS`, `'o'` is followed by `'c'` `5` times (`"Mochi"`), `'n'` `3` times (`"on"`), `'t'` `2` times (`"boots"`), and `'o'` `1` time (`"boots"`).
2. Why do we feed the **natural logarithm** **`logit = ln(count)`** (*the inverse of $e^x$, asking "to what power must we raise $e \approx 2.718$ to get `count`?"*) into Softmax instead of feeding `count` directly? Remember Chapter 6: Softmax exponentiates every logit ($e^{\text{logit}}$)! Because $e^{\ln(\text{count})} = \text{count}$, setting `logit[i] = ln(count[i])` ensures that **at `Temperature = 1.0`, Softmax recovers the exact empirical corpus probabilities**:
   - `'c'`: $5 / (5 + 3 + 2 + 1) = 5 / 11 \approx \mathbf{45.5\%}$
   - `'n'`: $3 / 11 \approx \mathbf{27.3\%}$
   - `'t'`: $2 / 11 \approx \mathbf{18.2\%}$
   - `'o'`: $1 / 11 \approx \mathbf{9.1\%}$
3. Lowering `T` toward `0.0` sharpens the distribution toward the single most frequent continuation (`'c'`), while raising `T` above `1.0` flattens the bars so rarer branches get explored!

> [!NOTE]
> **🔍 Under the Hood — Why Box an `18 KiB` Table on the Bare-Metal Heap?**
> Look at the field type inside `BigramModel` in `crates/klast-ai/src/bigram.rs`:
> ```rust
> pub struct BigramModel {
>     counts: Box<[[u16; 96]; 96]>,
>     total_pairs: u32,
> }
> ```
> A `96 × 96` array of `16-bit` (`2-byte`) integers occupies `96 × 96 × 2 = 18,432 bytes` (`18 KiB`). Programs split working RAM into two regions: the **call stack** (*a small, fast scratchpad for temporary local function variables*) and the **heap** (*a large shared warehouse for long-lived `Box` and `Vec` allocations*). On a bare-metal microkernel like **klastOS**—where the entire kernel runs on a compact fixed boot stack and moves actor structs into boxed `ActorSlot`s—copying an `18 KiB` value across stack frames during `BigramModel::train()` could needlessly spike stack usage!
>
> Allocating `vec![[0u16; 96]; 96].into_boxed_slice()` places all `18 KiB` directly onto `klastOS`'s `16 MiB` coalescing free-list heap (`KERNEL_HEAP`), keeping `BigramModel` itself a tiny **16-byte struct** on the stack!

## 9.3 Walking Through `bigram.rs` Line by Line

Let's read the heart of `crates/klast-ai/src/bigram.rs`—training the frequency table in a single pass (using **`saturating_add(1)`**, which stops safely at a `u16` counter's `65,535` ceiling like a speedometer hitting its top peg instead of wrapping back to `0`) and sampling the next character from any prompt state:

```rust
impl BigramModel {
    /// Trains a 96x96 Bigram table in one O(N) pass.
    pub fn train(corpus: &str) -> Self {
        let mut grid: Box<[[u16; 96]; 96]> =
            vec![[0u16; 96]; 96]
                .into_boxed_slice()
                .try_into()
                .expect("96x96 bigram grid");

        let mut total_pairs = 0u32;
        let mut iter = corpus.chars();
        if let Some(first) = iter.next() {
            let mut prev = encode_ascii(first);
            for ch in iter {
                let next = encode_ascii(ch);
                grid[prev][next] =
                    grid[prev][next].saturating_add(1);
                total_pairs += 1;
                prev = next;
            }
        }
        Self { counts: grid, total_pairs }
    }
```

Look how clean `train` is:
- `saturating_add(1)` guarantees that even if you feed a multi-megabyte book where `"th"` or `"e "` appears more than `65,535` times, a `u16` cell clamps safely at `65,535` instead of wrapping around to `0`!
- Now look at `sample_next`, which takes the single most recent character `prev`, masks out impossible zero-count transitions so our output never picks random ASCII noise like `'~'` or `'@'`, and calls `sample_from_logits`:

```rust
    /// Samples 1 next character from row `prev`.
    pub fn sample_next(
        &self,
        prev: char,
        temperature: f32,
        rng: &mut XorShift64,
    ) -> char {
        let mut row_idx = encode_ascii(prev);
        let row_sum: u32 = self.counts[row_idx]
            .iter()
            .map(|&c| c as u32)
            .sum();
        if row_sum == 0 {
            // Unseen prompt char: fall back to space
            row_idx = encode_ascii(' ');
        }

        let mut logits = [-1.0e9f32; 96];
        for (idx, &cnt) in
            self.counts[row_idx].iter().enumerate()
        {
            if cnt > 0 {
                logits[idx] = ln_f32(cnt as f32);
            }
        }
        let next_idx = sample_from_logits(
            &mut logits,
            temperature,
            rng,
        );
        decode_ascii(next_idx)
    }
}
```

Notice what happens to any character with `cnt == 0`: its logit stays at `-1.0e9` (negative one billion). Inside `softmax`, $e^{-10^9 - \text{max}} = \mathbf{0.0}$, assigning **strictly zero probability** to character pairs that never occurred in the training corpus, while every observed character pair competes fairly according to `ln(cnt) / temperature`!

## 9.4 Running `ai bigram` on `klastOS` & Hitting the 1-Character Memory Wall

Boot `klastOS` (in QEMU or on real hardware) and try Cycle 1 right inside the terminal using the new `ai bigram` shell command:

```txt
klastos> ai bigram --temp 0.0 --len 64 Mochi 
[AiActor Cycle-1 Bigram | vocab=96 (209 transitions / 688 pairs) | temp=0.00]
Mochi boots on bare metal in KlastWM at forty frames per second.
Mochi
[AiActor: 64 chars streamed across 16 cooperative slices in 0.412 ms]

klastos> ai bigram --temp 0.85 --len 90 Mochi 
[AiActor Cycle-1 Bigram | vocab=96 (209 transitions / 688 pairs) | temp=0.85]
Mochi purrs happily when every unit test passes on bare metal in pure no_std Rust.
klastOS ren
[AiActor: 90 chars streamed across 23 cooperative slices in 0.580 ms]
```

Pause and admire two things happening in those few lines:
1. **Zero neural networks, yet genuine words and phrases emerge!** Simply counting adjacent character pairs and rolling temperature-scaled Softmax dice already captures syllable spelling, spaces, capitalization after newlines, and common phrases!
2. **Why Cycle 1 Hits a Brick Wall:** Watch what happens when you give a longer corpus where many sentences share common letters. Because `sample_next` only inspects **one character (`prev`)**, the moment it reaches the space after `"Mochi "`, it **completely forgets that the subject of the sentence was `"Mochi"`**! After `' '`, any word starting after a space in the corpus is equally fair game—so a Bigram model happily splices `"Mochi "` onto `"frames per second"` or `"thirty-two INT8 multiplications"`, producing whimsical Markov "word salad."

And why can't we fix a Bigram table simply by counting 10-character (`10-gram`) or 32-character (`32-gram`) combinations instead of 2-character pairs?
Do the pocket-calculator math:
- `2-gram` table: $96^2 = \mathbf{9,216}$ cells (`18 KiB`).
- `4-gram` table: $96^4 = \mathbf{84,934,656}$ cells (`162 MiB` — already bigger than a microcontroller's entire RAM!).
- `32-gram` table: $96^{32} \approx \mathbf{2.7 \times 10^{63}}$ cells — **more entries than atoms in our solar system!**

Counting raw symbol combinations explodes exponentially ($V^N$). To look across `128` or `4,096` tokens of context inside `~300 KB` of embedded RAM, we **must** replace exponential lookup tables with continuous **1D/2D Tensors**, **Quantized `INT8` Matrix Multiplications**, and **Self-Attention**. In Chapter 10 (Cycle 2), let's build that exact bare-metal tensor engine and `.klastai` model loader!
