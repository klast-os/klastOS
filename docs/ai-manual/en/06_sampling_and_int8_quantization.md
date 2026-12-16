# Chapter 6: Sampling, Temperature & `INT8` Quantization

## 6.1 Logits: The Final Vocabulary Scoreboard

We have followed our prompt `["Mochi", "wired", "the", "LED", "and", "it"]` all the way through Tokenization, the Embedding Map of Meaning, and four stacked layers of Multi-Head Self-Attention and Feed-Forward networks. At the exit of the final layer, token `#5` (`"it"`) holds a rich `64`-number summary vector encoding everything the model knows about the sentence so far: *an electronic LED has just been wired up, and we need the verb or adjective describing what that LED did next*.

How do we turn a `64`-number summary vector back into an actual word from our `512`-token vocabulary?

We compare that final vector against every single token row in our vocabulary table (computing `512` dot products—one candidate score per vocabulary piece). The resulting raw, unnormalized array of `512` numbers is called the **Logits** vector (`z`). *(The odd name **logits** comes from statistics—"log-odds units"—and in neural networks it simply means **raw scoreboard points** coming out of the final layer before we convert them into `0%..100%` percentages, much like raw judge totals at an athletic contest before normalizing shares.)*

- `z["glowed"] = +4.0` *(strong positive match!)*
- `z["blinked"] = +2.5` *(solid runner-up!)*
- `z["failed"] = +0.2` *(grammatically possible, low score)*
- `z["banana"] = -0.5` *(nonsensical in this context)*
- `z["while"] = -3.1` *(syntactically broken here)*

Raw logits can be negative, positive, or zero, and they don't add up to `100%`. Before we can roll a fair weighted die to pick our next token, we need a clean mathematical lens that converts arbitrary raw scores into proper probabilities between `0%` and `100%`.

## 6.2 Softmax & Temperature: Shaping the Probability Dice

That lens is called **Softmax** (*"soft maximum"* — unlike a rigid "hard maximum" that hands `100%` to `#1` and `0%` to everyone else, Softmax awards the lion's share to the leader while preserving smooth proportional shares for close runners-up). Paired with a user-tunable knob called **Temperature (`T`)** (*named after thermodynamics: in cold ice, atoms lock rigidly into one lowest-energy state; in hot steam, atoms bounce unpredictably across many states*), its formula turns raw logits into a **probability distribution** (*a complete list of chances across all outcomes summing to `100%`*):

$$ P(t_i) = \frac{e^{z_i / T}}{\sum_{j=1}^{V} e^{z_j / T}} $$

Don't let Euler's number ($e \approx 2.718$) intimidate you! Raising $e$ to each score does **two super practical things**:
1. **Everything becomes strictly positive:** Even a negative logit like `-0.5` becomes $e^{-0.5} \approx 0.61 > 0$, so nothing produces an illegal negative probability.
2. **Winners stand out clearly:** Because $e^x$ grows exponentially, a `+1.5`-point lead in raw logits (`4.0` vs. `2.5`) turns into more than a **`4.4×` probability advantage** ($e^{4.0} \approx 54.6$ vs. $e^{2.5} \approx 12.2$)! Dividing every entry by the total sum guarantees all `512` percentages add up to `1.00` (`100%`).

### What Does Temperature (`T`) Actually Do?

Look at where `T` sits in the equation: **we divide every raw logit `z_i` by `T` right before Softmax.** Let's watch what happens to a simplified three-token race (`LED: +4.0`, `lamp: +2.5`, `banana: -0.5`) at three different temperatures:

![Temperature Scaling (Softmax Dice) & 4× Memory Compression via INT8 Quantization](../../assets/ai-manual/vec_ai_ch5_temp_and_int8_en.svg)
*Figure 6.1 — Top: Dividing identical raw logits by Temperature `T` reshapes the Softmax probability distribution—from deterministic certainty (`T = 0.2`) to balanced variety (`T = 1.0`) to flattened chaos where `"banana"` grabs a `13%` chance (`T = 2.0`). Bottom: Symmetric `INT8` quantization compresses `32-bit` floats `4×` into `8-bit` signed integers (`-127..+127`) plus a shared scale factor `s`.*

Check the numbers in Figure 6.1's top panels with a pocket calculator:

| Candidate Token | Raw Logit (`z`) | Cool / Focused (`T = 0.2`) | Default Balanced (`T = 1.0`) | Overheated / Wild (`T = 2.0`) |
| :--- | :---: | :---: | :---: | :---: |
| **`"LED"`** | `+4.0` | `z/T = +20.0` $\rightarrow$ **`99.9%`** | `z/T = +4.0` $\rightarrow$ **`81.0%`** | `z/T = +2.0` $\rightarrow$ **`59.0%`** |
| **`"lamp"`** | `+2.5` | `z/T = +12.5` $\rightarrow$ **`0.1%`** | `z/T = +2.5` $\rightarrow$ **`18.1%`** | `z/T = +1.25` $\rightarrow$ **`27.9%`** |
| **`"banana"`** | `-0.5` | `z/T = -2.5` $\rightarrow$ **`~0.0%`** | `z/T = -0.5` $\rightarrow$ **`0.9%`** | `z/T = -0.25` $\rightarrow$ **`13.1% (!)`** |

- **Low Temperature (`T = 0.0` to `0.3` — Deterministic / Greedy Mode):** Dividing by `0.2` *multiplies* every gap by `5×`! The top contender claims almost `100%` of the probability pie. Use low temperature whenever you want **code generation, shell commands, math, or deterministic GPIO control** on `klastOS`. *(Setting `T = 0` skips the random die roll altogether—called **greedy decoding**—and simply picks **`argmax(z)`**, math shorthand for "the index of the single largest score" every time.)*
- **Medium Temperature (`T = 0.7` to `1.0` — Natural Conversational Mode):** Preserves the model's learned proportions. `"LED"` wins four times out of five, while `"lamp"` occasionally spices up phrasing so stories don't sound robotic.
- **High Temperature (`T > 1.5` — Melting the Differences):** Dividing by a big number squashes all logits closer together (`+2.0`, `+1.25`, `-0.25`). Suddenly, absurd tail words like **`"banana"`** surge from `0.9%` to **`13.1%`**—meaning roughly **1 in every 8 tokens rolls pure nonsense!**

> [!TIP]
> **💡 Analogy — Resizing the Slices on a Carnival Spinning Wheel**
> Imagine a carnival prize wheel whose wedge widths represent next-token probabilities.
> - Turning **`T` down toward `0.1`** expands the `#1` wedge until it covers `359 degrees` of the wheel—almost every spin lands cleanly on the most logical word.
> - Turning **`T` up to `2.0`** shrinks the winning wedge and inflates dozens of tiny joke wedges around the rim. Spin that wheel twenty times in a row to build a sentence, and you are practically guaranteed to land on a weird wedge halfway through!
> *(Modern engines also apply **`Top-K`** or **`Top-P` (Nucleus) Sampling**, which simply saw off every wedge below a sane threshold—like `"banana"`—before spinning the wheel, keeping creative variety without letting obvious garbage onto the board.)*

## 6.3 Why LLMs "Hallucinate" (And Why It Isn't a Software Bug)

Understanding autoregressive sampling immediately demystifies **AI hallucinations** (more accurately called **statistical confabulations**)—those moments when an LLM confidently invents a nonexistent Rust crate method, a fake historical date, or an imaginary GPIO register address.

Three structural mechanics combine to produce hallucinations:

1. **Plausibility Is Not Fact-Checking:** Remember Chapter 1—a Transformer has no lookup table of verified facts and no built-in compiler or web search. Its weights only score *statistical plausibility*: *"Given the style of technical prose so far, what token sequence sounds most like documentation?"* `"BCM2837_TURBO_REG = 0x3F20_009C"` *looks* extraordinarily plausible token-by-token, even if Broadcom never built that register!
2. **Every Prompt Demands a Next Token:** Unless specifically trained on refusal examples (`"I don't know"`), the Softmax equation **must** sum to `100%` on every single tick. Even when the model has zero real knowledge about an obscure topic, *some* token still wins the probability roll.
3. **Autoregressive Snowballing:** Suppose on Tick 6, a slightly unlucky random sample (or uncertain prompt) picks `"48-pin"` instead of `"40-pin"` for a Raspberry Pi header. On Tick 7, **`"48-pin"` is now part of the input prompt!** Self-Attention looks back at `"48-pin"` and faithfully invents pin numbers `41` through `48` to stay consistent with its own earlier slip!

## 6.4 `INT8` Quantization: Fitting Transformers Inside Tiny Embedded RAM

Up to now, we have written model weights and embeddings as decimal numbers like `-0.4685` or `+0.7812`. On a standard CPU or GPU, a single-precision IEEE-754 **floating-point number** (**`FP32` / `f32`**) consumes **32 bits (`4 bytes`)** of memory—storing numbers in binary scientific notation (`1` sign bit, `8` exponent bits positioning the movable decimal point, and `23` fraction bits of precision), capable of spanning $\pm 10^{-38}$ up to $\pm 3.4 \times 10^{38}$.

Here is the hardware engineer's secret: **trained neural network weights never span $\pm 10^{38}$!** In fact, `99.9%` of weights inside a Transformer cluster smoothly inside a tiny, symmetric bell curve between roughly **`-1.0` and `+1.0`**, and neural networks are naturally resilient to microscopic rounding noise (after all, they were trained with noisy mini-batches!).

Spending `32` bits of precious bare-metal RAM—and burning `32`-bit floating-point multiplier silicon—to store `-0.4685192` when `-0.47` produces virtually the **exact same next-token probabilities** is an enormous waste on embedded boards.

### How Symmetric `INT8` Quantization Works

The word **quantization** comes from the Latin *quantus* (and physics' *quantum*, meaning a discrete fixed step): it means **snapping continuous, smooth decimal values onto a fixed staircase of whole-number ticks**—just like a digital audio recorder rounding a smooth analog sound wave onto discrete integer samples, or converting a true-color photo to a crisp 256-color palette. **`INT8` Quantization** compresses an entire block (or row/channel) of `32-bit` floats (`f32`, `4 bytes` each) into **`8-bit` signed integers** (`i8`, `1 byte` each, spanning `-128 .. +127`; we use the symmetric range **`-127 .. +127`** so `0.0` maps cleanly to integer **`0`** without any zero-point offset!) accompanied by **one single `f32` scale factor `s`**:

1. **Find the peak magnitude** in the weight group:
   $$ M = \max(|w_i|) $$
2. **Compute the step size (`scale` $s$)** dividing `[-M .. +M]` into `127` equal integer ticks on each side of zero:
   $$ s = \frac{M}{127} $$
3. **Quantize offline** (round each `f32` weight to its nearest `i8` integer tick in `[-127, +127]`):
   $$ q_i = \text{round}\left(\frac{w_i}{s}\right) $$
4. **Approximate value at runtime** whenever needed:
   $$ \hat{w}_i = q_i \times s $$

> [!TIP]
> **💡 Analogy — Measuring Desk Furniture in Integer Millimeters Instead of Six-Decimal Meters**
> Suppose you need to write down the widths of 300,000 tiny electronic parts, none wider than `12.7 cm`. You *could* store every measurement in scientific floating-point meters (`0.0468519 meters` — heavy and awkward), **or** you could write `"Unit = 0.1 mm"` once at the top of the page and store every single part as a compact whole integer between `-127` and `+127` (`47`!). You save `75%` of your notebook pages immediately, and `0.1 mm` rounding never changes whether a part fits on your breadboard!

Let's compare the exact RAM footprint of our `307,200`-parameter Nano-Transformer across numeric formats inside `klastOS`—including **`FP16` / `BF16`** (*16-bit half-precision / "Brain Float" decimals*) and measuring quality via **perplexity** (*how "surprised" or uncertain a model is on held-out test text, where `< 0.5%` drift is virtually imperceptible to humans*):

| Numeric Format | Bits / Weight | Bytes for `307,200` Weights | Scale Overhead | Total Model RAM | Quality Impact (Perplexity) |
| :--- | :---: | :---: | :---: | :---: | :--- |
| **`FP32` (`f32`)** | `32 bits` | `1,228,800 B` (`1,200 KB`) | `0 KB` | **`1,200 KB`** | Baseline (`100%` reference) |
| **`FP16` / `BF16`** | `16 bits` | `614,400 B` (`600 KB`) | `0 KB` | **`600 KB`** (`2×` smaller) | Indistinguishable (`< 0.02%` drift) |
| **`INT8` (`i8` + group scale)** | **`8 bits`** | **`307,200 B` (`300 KB`)** | `~4.8 KB` *(1 `f32` per 64 weights)* | **`~305 KB` (`4×` smaller!)** | **Virtually identical (`< 0.5%` drift!)** |

Shrinking `1.2 MB` down to **`~300 KB`** does far more than save disk space on a FAT32 microSD card: **`300 KB` fits completely inside the fast on-chip CPU cache** of an Orange Pi RV2 or Raspberry Pi 3/Zero 2, slashing slow off-chip **DRAM** (*main board memory chip*) stalls by `4×` on every single generated token!

> [!NOTE]
> **🔍 Under the Hood — Exact `FP32` $\rightarrow$ `INT8` Walkthrough in 12 Lines of Rust**
> Let's trace the exact number from Figure 6.1 (`w = -0.4685` inside a block whose largest weight is `M = 0.9500`):
> - Scale factor: `s = 0.9500 / 127.0 = 0.0074803`
> - Quantized `i8` byte: `q = round(-0.4685 / 0.0074803) = round(-62.63) = -63` (`1 byte`!)
> - Reconstructed value: `w_hat = -63.0 * 0.0074803 = -0.4713` (an error of just `0.0028`!)
>
> Even better, during inference we **do not convert every `i8` back to `f32` one by one!** If we quantize both the weight vector `q_w` (scale `s_w`) and the incoming activation vector `q_x` (scale `s_x`) to `INT8`, algebra lets us add all `64` integer products inside a wide `32-bit` integer **accumulator** (`acc_i32`, preventing `8-bit` overflow) and factor both floating-point scales **completely outside the inner loop**:
>
> ```rust
> pub fn dot_int8_block64(q_w: &[i8; 64], s_w: f32, q_x: &[i8; 64], s_x: f32) -> f32 {
>     let mut acc_i32: i32 = 0; // Pure integer inner loop — zero floats inside!
>     for i in 0..64 {
>         acc_i32 += (q_w[i] as i32) * (q_x[i] as i32);
>     }
>     (acc_i32 as f32) * (s_w * s_x) // Only ONE float multiply at the very end!
> }
> ```
> Look closely at that inner `for i in 0..64` integer loop: `acc_i32 += q_w[i] * q_x[i]`. In **Chapter 7**, we are going to feed that exact `INT8` loop into the **Orange Pi RV2's 256-bit RISC-V Vector (`RVV 1.0`)** engine and watch `32` multiplications execute in a single CPU instruction!
