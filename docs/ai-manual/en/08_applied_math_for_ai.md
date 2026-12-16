# Chapter 8: Applied Math for Building AI Models

Chapter 2 refreshed six high-school tools one at a time. Chapters 3 through 7 then used them—sometimes quickly, sometimes in passing—to explain neurons, embeddings, attention, sampling, quantization, and vector hardware. This chapter is the bridge between that theory and the Rust you will write in Part II. It gathers the **six mathematical constructs that real model engineers rely on** and, for each one, answers three questions:

1. **What problem forced engineers to invent it?**
2. **How does the math work?**—built only from Chapter 2's tools, with a complete worked example.
3. **Where does it live in `crates/klast-ai`?**—the exact function you will meet in Part II.

| Section | Construct | Built From (Chapter 2) |
| :---: | :--- | :--- |
| 8.1 | Vector spaces & similarity metrics | Vectors, dot product, length (2.2) |
| 8.2 | `RMSNorm` signal stabilization | Squares, averages, square roots (2.2) |
| 8.3 | Softmax & temperature | Exponentials (2.4) |
| 8.4 | Cross-entropy loss & perplexity | Logarithms & exponentials (2.4), derivatives (2.6) |
| 8.5 | `RoPE` rotary position embeddings | Rotation with sine & cosine (2.5) |
| 8.6 | `INT8` quantization arithmetic | Matrix-vector products (2.3), rounding |

![Applied Math Inside klast-ai — Similarity, RMSNorm, RoPE & INT8 Quantization](../../assets/ai-manual/vec_ai_applied_math_en.svg)
*Figure 8.1 — Four of the six constructs at a glance. Top-left: cosine similarity measures the angle between word vectors. Top-right: `RMSNorm` rescales a vector to a typical size of `1` while keeping its pattern. Bottom-left: `RoPE` rotates `Query` and `Key` by their positions, so equal distances give equal scores. Bottom-right: `INT8` quantization snaps each weight onto a grid of `255` integer steps.*

## 8.1 High-Dimensional Vector Spaces & Similarity Metrics

**The problem.** Chapter 4 placed every token on a "Map of Meaning." Our Nano-Transformer uses `128` coordinates per token; a 7B-parameter model uses `4,096`. Nobody can picture a 4,096-dimensional space—but nobody needs to. The arithmetic is identical to 2D or 3D: a dot product in 128 dimensions is just 128 multiplications and 127 additions. What engineers do need is a reliable way to ask: **do these two vectors mean similar things?**

**The math.** Three classic measures answer that question in different ways:
- **Dot product** $\vec{a} \cdot \vec{b} = \sum a_i b_i$ (Section 2.2): large and positive when the vectors point the same way *and* are long.
- **Euclidean distance** $d = \sqrt{\sum (a_i - b_i)^2}$: the straight-line distance between the two tips, as with a ruler on a map. Small means similar.
- **Cosine similarity** divides the dot product by both lengths, leaving only the *angle* between the vectors:

$$ \cos(\theta) = \frac{\vec{a} \cdot \vec{b}}{\|\vec{a}\| \|\vec{b}\|} $$

Cosine similarity always lies between `-1` and `+1`: `+1` means exactly the same direction, `0` means perpendicular (unrelated), and `-1` means exactly opposite.

**Worked example.** Give three tokens tiny 3-number embeddings: `cat = (0.9, 0.1, 0.3)`, `dog = (0.8, 0.2, 0.4)`, and `LED = (-0.2, 0.9, 0.1)`.

| Pair | Dot Product | Euclidean Distance | Cosine Similarity |
| :--- | :---: | :---: | :---: |
| `cat` / `dog` | `0.860` | `0.173` | **`0.984`** |
| `cat` / `LED` | `-0.060` | `1.375` | **`-0.068`** |
| `dog` / `LED` | `0.060` | `1.257` | **`0.071`** |

All three measures agree: `cat` and `dog` are neighbors, while `LED` is unrelated to both. Now stretch `cat` ten times: `(9.0, 1.0, 3.0)`. Its *meaning* (direction) has not changed, and cosine similarity confirms it with exactly `1.0`. But the dot product of `cat` with its stretched copy jumps to `9.10`, and their Euclidean distance becomes `8.59`—both are fooled by length. **Cosine similarity measures direction only**, which is why search engines and recommendation systems use it to compare embeddings.

**Why Transformers still use the plain dot product.** Inside a model, attention scores millions of pairs per second, and cosine similarity's two square roots and division cost time. Engineers sidestep that in two ways. First, `RMSNorm` (Section 8.2) keeps every vector at a similar length, so the dot product behaves almost like a scaled cosine. Second, attention divides each score by $\sqrt{d_k}$, where $d_k$ is the number of coordinates per attention head. Dot products of random `d`-dimensional vectors typically grow like $\sqrt{d}$, so this division keeps scores near the same size whatever the width—preventing Softmax (Section 8.3) from saturating. Our Nano-Transformer has `head_dim = 32`, so every score is divided by $\sqrt{32} \approx 5.66$.

**Where it lives in `klast-ai`.** In `causal_self_attention_step` (`crates/klast-ai/src/transformer.rs`), `let inv_sqrt_hd = 1.0 / sqrt_f32(head_dim as f32);` scales every `Query · Key` dot product. And at the very end of `forward_token`, the final vector is dotted with every row of `token_embedding` to produce the vocabulary logits—literally asking "which word's vector points most in the same direction as what the model wants to say next?"

## 8.2 Signal Stabilization & Normalization (`RMSNorm` / `LayerNorm`)

**The problem.** A token's vector passes through dozens of matrix multiplications on its way through the model. Suppose each layer happens to make the numbers about `1.5×` bigger on average. After `20` layers they are $1.5^{20} \approx 3{,}325$ times bigger. If each layer shrinks them to `0.7×`, after `20` layers they are $0.7^{20} \approx 0.0008$ times their original size. Exploding numbers overflow 32-bit floats and saturate Softmax; vanishing numbers drown in rounding noise and stop gradients from flowing during training. Deep networks need an automatic volume control.

**The math.** **Root Mean Square Normalization (`RMSNorm`)** measures the typical size of a vector's entries—square them, average, take the square root—and divides by it:

$$ \text{RMS}(x) = \sqrt{\frac{1}{n} \sum_{i=1}^{n} x_i^2 + \epsilon} $$

$$ y_i = \frac{x_i}{\text{RMS}(x)} \cdot g_i $$

Here $\epsilon = 10^{-5}$ is a tiny safety constant that prevents division by zero if every entry is `0`, and $g_i$ is a learned **gain** per coordinate, so the model can still decide that some channels should be louder than others.

**Worked example.** Normalize $x = (3, -4, 0, 12)$:
1. Square each entry: `(9, 16, 0, 144)`.
2. Average: `(9 + 16 + 0 + 144) / 4 = 42.25`.
3. Square root: $\sqrt{42.25} = 6.5$. (The $\epsilon$ changes this only in the sixth decimal place.)
4. Divide each entry: `(3/6.5, -4/6.5, 0/6.5, 12/6.5) = (0.462, -0.615, 0, 1.846)`.

Check the result: squaring, averaging, and square-rooting the output gives exactly `1.0`. The *pattern*—`12` is the biggest, `-4` is negative, `0` stays `0`—is perfectly preserved; only the overall size has been tamed. Multiply the input by `1,000` to get `(3000, -4000, 0, 12000)`, and `RMSNorm` returns *exactly the same* output. Whatever happened to the scale upstream, every layer receives numbers of a predictable size.

**`LayerNorm` vs. `RMSNorm`.** The older **Layer Normalization** also subtracts the mean before dividing by the standard deviation. For the same input, the mean is `2.75` and the result is `(0.042, -1.146, -0.467, 1.571)`—centered on zero. `RMSNorm` skips the mean subtraction, saving work on every layer, and Llama-family models (and `klast-ai`) found that it trains just as well.

**Where it lives in `klast-ai`.** `rmsnorm(out, x, weight, eps)` in `crates/klast-ai/src/ops.rs`, called with `RMSNORM_EPS = 1.0e-5` three times per forward pass: before attention (`rms_att`), before the feed-forward block (`rms_ffn`), and once at the end (`rms_final`). Its heart is three lines:

```rust
let mean_sq = sum_sq / (x.len() as f32);
let inv_rms = 1.0 / sqrt_f32(mean_sq + eps);
*dst = w * (val * inv_rms); // for every element
```

## 8.3 Probability Distributions, Softmax & Temperature Scaling

**The problem.** The final layer of a language model produces one raw score per vocabulary token, called a **logit**. Logits can be any real number—`+4.0`, `-3.1`, `0`—and they do not add up to anything in particular. To pick the next token by rolling a weighted die, we need a **probability distribution**: a list of non-negative numbers that add up to exactly `1` (`100%`).

**The math.** **Softmax** uses the exponential's two superpowers from Section 2.4—it turns any number positive, and it magnifies differences—then divides by the total:

$$ p_i = \frac{e^{z_i / T}}{\sum_{j} e^{z_j / T}} $$

**Worked example.** Take three logits, $z = (2.0, 1.0, 0.1)$, at temperature $T = 1$:
1. **Divide by `T`:** at `T = 1`, nothing changes.
2. **Subtract the largest logit** (`2.0`): `(0, -1.0, -1.9)`. This is a pure safety step. Section 2.4 showed that $e^{89}$ already overflows a 32-bit float; after subtracting the maximum, the biggest exponent is always $e^0 = 1$. It does not change the answer, because $e^{z - m} = e^z / e^m$, and the common factor $e^m$ cancels between the top and the bottom of the fraction.
3. **Exponentiate:** $(e^0, e^{-1}, e^{-1.9}) = (1, 0.368, 0.150)$.
4. **Add them up:** `1 + 0.368 + 0.150 = 1.517`.
5. **Divide each by the total:** `(0.659, 0.242, 0.099)`, which sums to `1.000`.

**Temperature.** Dividing by `T` before exponentiating stretches or squeezes the gaps between logits. With `T = 0.5`, the gap between `2.0` and `1.0` doubles to `4.0` versus `2.0`, and the exponential magnifies it further; with `T = 2`, the gap halves:

| Temperature `T` | `p(token A)` | `p(token B)` | `p(token C)` | Character |
| :---: | :---: | :---: | :---: | :--- |
| `→ 0` | `1.000` | `0.000` | `0.000` | Always the top token (*argmax*) |
| `0.5` | `0.864` | `0.117` | `0.019` | Sharp and focused |
| `1.0` | `0.659` | `0.242` | `0.099` | The model's own proportions |
| `2.0` | `0.502` | `0.304` | `0.194` | Flat and adventurous |

**Where it lives in `klast-ai`.** `softmax` in `crates/klast-ai/src/ops.rs` subtracts the maximum before calling `exp_f32`, exactly as in step 2. `sample_from_logits` multiplies every logit by `1.0 / temperature`, calls `softmax`, and rolls the `XorShift64` die—or jumps straight to `argmax` when `temperature` is `1e-5` or less. The same `softmax` also turns attention scores into attention weights inside `causal_self_attention_step`. Chapter 6 explains how temperature connects to creativity and hallucination.

## 8.4 Information Theory: Cross-Entropy Loss & Perplexity

**The problem.** During training we need one number that says how well the model predicts real text—a number that rewards confident correct predictions and punishes confident wrong ones especially hard.

**The math.** Information theory measures the **surprise** of an event that had probability `p` as $-\ln p$: a certain event (`p = 1`) carries zero surprise, and a one-in-a-hundred event carries `4.6` units. **Cross-entropy loss** is the model's average surprise at the tokens that actually came next:

$$ L = -\frac{1}{N} \sum_{i=1}^{N} \ln(p_i) $$

where $p_i$ is the probability the model gave to the correct token at step $i$. **Perplexity** turns that average back into an intuitive count:

$$ \text{PPL} = e^{L} $$

Perplexity is **"how many equally likely words the model is torn between, on average."**

**Worked example.** A model reads a four-token sentence and gives the correct next tokens probabilities `0.5`, `0.25`, `0.8`, and `0.1`:

| Step | Probability of the Correct Token | Surprise `-ln p` |
| :---: | :---: | :---: |
| 1 | `0.50` | `0.693` |
| 2 | `0.25` | `1.386` |
| 3 | `0.80` | `0.223` |
| 4 | `0.10` | `2.303` |
| **Average** | | **`L = 1.151`** |

Perplexity is $e^{1.151} = 3.16$: on this sentence, the model was about as uncertain as someone choosing among three equally likely words. Sanity check: a model that guesses uniformly over our `192`-token vocabulary has $L = \ln 192 = 5.257$, and $e^{5.257} = 192$ exactly—torn between all 192 tokens.

Now read the real training log from Chapter 11:

| Training Step | Cross-Entropy `L` | Perplexity `e^L` | Interpretation |
| :---: | :---: | :---: | :--- |
| `1` | `5.8187` | `337` | Worse than uniform guessing (random weights are confidently wrong) |
| `400` | `0.6369` | `1.89` | Torn between about two candidates |
| `800` | `0.0584` | `1.06` | Nearly certain on its training stories |

A perplexity close to `1` on the *training* text means our tiny model has largely memorized its small corpus. Serious evaluations measure perplexity on held-out text the model has never seen.

**Why not just use squared error?** A confident wrong guess (`p = 0.01`) costs `4.6` under cross-entropy, but squared error could never charge more than `1`. Cross-entropy also pairs with Softmax to give one of the most elegant results in machine learning: the derivative (Section 2.6) of the loss with respect to each logit is simply

$$ \frac{\Delta L}{\Delta z_i} = p_i - y_i $$

where $y_i$ is `1` for the correct token and `0` for all others. For the Softmax output `(0.659, 0.242, 0.099)` from Section 8.3 with token A correct, the gradient is `(-0.341, 0.242, 0.099)`: push the correct logit up, and push each wrong logit down in proportion to how much probability it stole.

**Where it lives.** Cross-entropy and its gradient are computed only during training, in `tools/train_nano/train.py` and `tools/train_nano/c_trainer.c`. Inference on `klastOS` never computes a loss—it only runs the model forward.

## 8.5 Encoding Word Order via 2D Rotations (`RoPE`)

**The problem.** Attention compares tokens with dot products, and a dot product has no idea where a word sits in the sentence. Without help, "dog bites man" and "man bites dog" look like the same bag of vectors (Chapters 4 and 5).

**The math.** **Rotary Position Embeddings (`RoPE`)** treat the coordinates of every `Query` and `Key` as consecutive 2D pairs, $(v_0, v_1), (v_2, v_3), \dots$, and **rotate each pair by an angle proportional to the token's position** $m$, using the rotation formula from Section 2.5. Pair number $i$ turns by $m \cdot \theta_i$, with its own speed:

$$ \theta_i = 10000^{-2i/d} $$

where $d$ is the head dimension. The magic comes from Section 2.5's key property: rotating two vectors by the same angle leaves their dot product unchanged. If the `Query` at position $m$ is rotated by $m \theta$ and the `Key` at position $n$ by $n \theta$, the common part of the rotation cancels out, and their dot product depends only on the **difference** $(m - n) \theta$. Attention automatically sees *how far apart* two words are, not where they sit in absolute terms.

**Worked example.** Use a toy speed of `30°` per position, and start both `Query` and `Key` as the arrow `(1, 0)`:
- **Positions `m = 5`, `n = 3`:** the `Query` turns to `150°`, giving `(-0.866, 0.5)`; the `Key` turns to `90°`, giving `(0, 1)`. Dot product: `0 + 0.5 = 0.5`.
- **Positions `m = 12`, `n = 10`:** the `Query` turns to `360°`, back to `(1, 0)`; the `Key` turns to `300°`, giving `(0.5, -0.866)`. Dot product: `0.5 + 0 = 0.5`.

Both pairs are two positions apart, so both score exactly `0.5` (the cosine of `60°`). The same word at distance `0` scores `1.0`; at distance `4` (`120°` apart) it scores `-0.5`. Figure 8.1 (bottom-left) shows the two cases side by side.

**Many speeds, like clock hands.** A single fast rotation would repeat itself every `12` positions in our toy example. Real `RoPE` gives each pair a different speed, from fast to very slow. For our `head_dim = 32`:

| Pair `i` | `0` | `1` | `2` | `4` | `8` | `15` |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| `θ_i` (radians per position) | `1.0` | `0.562` | `0.316` | `0.1` | `0.01` | `0.000178` |

Like the second, minute, and hour hands of a clock, fast pairs distinguish neighboring words precisely, while slow pairs keep track of long distances without wrapping around.

**Where it lives in `klast-ai`.** `rope(q, k, pos, head_dim)` in `crates/klast-ai/src/ops.rs`. For each pair it computes the speed with `exp_f32(-exponent * LN_10000)` (the same value as $10000^{-2i/d}$, using Section 2.4's logarithm rule), multiplies by the position, and applies Section 2.5's rotation verbatim:

```rust
let angle = pos_f * freq;
head[c0] = v0 * cos_a - v1 * sin_a;
head[c1] = v0 * sin_a + v1 * cos_a;
```

The unit test `rope_preserves_vector_norms_and_encodes_relative_position` checks both properties: lengths never change, and scores depend only on relative distance.

## 8.6 Quantization Arithmetic (`FP32` → `INT8` Fixed-Point Math)

**The problem.** A 32-bit float spends `4` bytes per weight, yet trained weights cluster tightly between about `-1` and `+1` (Chapter 6). Storing them as **8-bit integers** cuts memory by `4×` and lets the CPU multiply small integers instead of floats—`32` at a time with RISC-V vector instructions (Chapter 12).

**The math.** **Symmetric row-wise quantization** handles one matrix row at a time:

1. **Scale factor:** $s = \frac{\max(|W|)}{127}$ — the size of one integer step, chosen so the largest weight in the row lands exactly on `±127`.
2. **Quantize:** $W_{q} = \text{round}(W / s)$ — snap every weight to the nearest integer step.
3. **Reconstruct when needed:** $\hat{W} = W_{q} \cdot s$.

**Worked example: one row of weights.** Take $w = (0.42, -0.95, 0.07, 0.61)$. The largest magnitude is `0.95`, so $s = 0.95 / 127 = 0.00748$.

| Weight `w` | `w / s` | Stored `INT8` `q` | Reconstructed `q × s` | Error |
| :---: | :---: | :---: | :---: | :---: |
| `0.42` | `56.15` | `56` | `0.4189` | `0.0011` |
| `-0.95` | `-127.00` | `-127` | `-0.9500` | `0.0000` |
| `0.07` | `9.36` | `9` | `0.0673` | `0.0027` |
| `0.61` | `81.55` | `82` | `0.6134` | `0.0034` |

No error can exceed half a step, $s / 2 = 0.0037$, because rounding never moves a number by more than half a tick.

**Worked example: an integer dot product.** The incoming activation vector is quantized the same way at run time. For $x = (1.5, -0.2, 3.0, 0.8)$, the scale is $s_x = 3.0 / 127 = 0.02362$, and the integers are `(64, -8, 127, 34)`. Now the expensive part—the dot product—runs entirely on integers:

```text
56·64 + (-127)·(-8) + 9·127 + 82·34
  = 3584 + 1016 + 1143 + 2788 = 8531      (32-bit integer)
8531 × s_w × s_x = 8531 × 0.0001767 = 1.507  (one float multiply)
```

The exact float answer is `0.42·1.5 + 0.95·0.2 + 0.07·3.0 + 0.61·0.8 = 1.518`, so the integer shortcut is off by `0.011` (`0.7%`) on this tiny 4-element example. In real 128-element rows, rounding errors partly cancel each other, and the measured quality drift of our whole model stays below `0.5%` (Chapter 6).

Why is one float multiply at the end enough? Because the scales are shared by the whole row, algebra lets us pull them out of the sum:

$$ \sum_i (s_w q_{w,i}) (s_x q_{x,i}) = (s_w \cdot s_x) \times \sum_i (q_{w,i} \times q_{x,i}) $$

**Why a 32-bit accumulator?** Each product of two `INT8` values is at most `127 × 127 = 16,129`. A 128-element row can sum to `2,064,512` in the worst case—far too much for a 16-bit integer (maximum `32,767`), but tiny compared with the 32-bit limit of about `2.1` billion.

**The memory payoff.** A 128-weight row costs `512` bytes in `FP32`, but only `128 + 4 = 132` bytes in `INT8` plus one `f32` scale: `3.88×` smaller. Across the whole `.klastai` file, the measured shrink is `3.83×` (`1,508.5 KiB → 393.8 KiB`).

**Where it lives in `klast-ai`.** `quantize_slice_i8` (computes `scale = max_abs / 127.0` and rounds), `QuantizedTensor` (holds `data: &[i8]` plus one `scales` entry per row), and `matmul_q8`, whose inner loop accumulates `i8 × i8` products in an `i32` and finishes each row with a single rescale: `(acc as f32) * (w.scales[r] * x_scale)`. On the Orange Pi RV2, `dot_product_i8_rvv` performs the same integer accumulation `32` lanes at a time (Chapter 12).

## 8.7 The Applied Math Toolkit at a Glance

| Construct | Core Formula | Why Engineers Invented It | Where It Lives in `klast-ai` |
| :--- | :--- | :--- | :--- |
| **Cosine similarity** | `a·b / (‖a‖·‖b‖)` | Compare meaning by direction, ignoring length | Scaled dot product in `causal_self_attention_step` |
| **`RMSNorm`** | `x / sqrt(mean(x²) + ε) · g` | Stop signals exploding or vanishing | `rmsnorm` in `ops.rs` |
| **Softmax & temperature** | `e^(z/T) / Σ e^(z/T)` | Turn raw logits into probabilities | `softmax`, `sample_from_logits` |
| **Cross-entropy & perplexity** | `L = -mean(ln p)`, `PPL = e^L` | Score predictions; punish confident errors | `train.py`, `c_trainer.c` |
| **`RoPE`** | Rotate pair `i` by `m·θ_i` | Make attention sense relative word order | `rope` in `ops.rs` |
| **`INT8` quantization** | `s = max/127`, `q = round(w/s)` | Shrink models `4×`, compute with integers | `quantize_slice_i8`, `matmul_q8` |

## 8.8 Part I Wrap-Up: You Now Understand the Whole Machine!

Step back and look at how far you have traveled in eight foundational chapters—without needing a single opaque machine-learning framework:

1. **Chapter 1 — The Outer Loop:** You learned that an LLM is a stateless **next-token predictor** driven by an autoregressive `while` loop, where **Training** compresses language patterns offline into frozen numbers and **Inference** simply runs those frozen numbers forward.
2. **Chapter 2 — The Math Refresher:** You rebuilt six high-school tools—**linear functions, vectors and dot products, matrices, exponentials and logarithms, 2D rotations, and derivatives with the chain rule**—with numbers you checked by hand.
3. **Chapter 3 — Neurons & Learning:** You opened a single **artificial neuron** (`z = Σ w·x + b`), flipped an umbrella decision by turning one weight, compared the **Step, Sigmoid, ReLU, and SiLU** activations, scored mistakes with **MSE and Cross-Entropy Loss**, and computed one **Backpropagation + Gradient Descent** step by hand before watching about 60 lines of Rust (`tiny_xor.rs`) learn `XOR`.
4. **Chapter 4 — Coordinates of Meaning:** You saw how **BPE subword tokenization** slices text into reusable bricks and how an **Embedding Table** places every token ID onto a multi-dimensional **Map of Meaning**.
5. **Chapter 5 — Resolving Context:** You opened the heart of the Transformer—**Causal Self-Attention**—watching `Query` spotlights match past `Key` badges and blend `Value` payloads via a `KV Cache`.
6. **Chapter 6 — Rolling the Dice & Shrinking `4×`:** You traced raw **Logits** through **Softmax & Temperature**, understood why hallucinations happen, and compressed `32-bit` floats into **`INT8` integers + scales**.
7. **Chapter 7 — Silicon Acceleration:** You traced `95%` of Transformer runtime down to the **dot product** and saw how the **Orange Pi RV2's SpacemiT K1** executes **`32` `INT8` multiplications in parallel** inside open `256-bit` **RISC-V Vector (`RVV 1.0`)** registers.
8. **Chapter 8 — The Applied Math Toolkit:** You worked through **cosine similarity, `RMSNorm`, Softmax, cross-entropy and perplexity, `RoPE`, and `INT8` quantization arithmetic** with real numbers, and mapped each one to its function in `crates/klast-ai`.

The "black box" of modern AI is wide open—now turn the page to **Part II**, where we translate every single concept into pure, zero-dependency `#![no_std]` Rust (`crates/klast-ai` and `AiActor`) running live on `klastOS`! (And whenever you want a quick refresher on any term, flip straight to **Appendix A: Glossary of AI & Hardware Terms**.)
