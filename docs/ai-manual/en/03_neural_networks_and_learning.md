# Chapter 3: The Building Block: What a Neural Network Is and How It Learns

In Chapter 1, we saw that every Large Language Model—from a `300 KB` Nano-Transformer on **klastOS** to a `70B` cloud giant—is an autoregressive prediction loop reading an array of frozen numbers called **weights**.

Before we feed words, tokens, or Self-Attention spotlights into that machine, let's zoom all the way in to the single microscopic Lego brick from which *every* neural network on Earth is built: **the artificial neuron**. This chapter takes the neuron apart one mechanism at a time:

1. **Weights and biases** — the adjustable numbers where everything a network "knows" is stored (Section 3.2).
2. **Activation functions** — the small bends that stop a deep network from collapsing into one straight line (Section 3.3).
3. **Loss functions** — a single number that scores how wrong the network is (Section 3.4).
4. **Gradient descent** — the rule for nudging every weight downhill toward a smaller loss (Section 3.5).
5. **Backpropagation** — the bookkeeping trick that tells each weight how much of the mistake was its fault (Section 3.6).

By the end, you will have computed one complete training step by hand with a pencil—and then watched the very same numbers come out of about 60 lines of plain Rust (Section 3.7). After that, not a single layer inside a modern Transformer will ever intimidate you again.

## 3.1 From Biological Neurons to Simple Arithmetic (The Artificial Neuron)

In the late 1940s and 1950s, early computing pioneers like Warren McCulloch, Walter Pitts, and **Frank Rosenblatt** (who built the **Perceptron** in 1957) asked a playful question: *How does a biological brain cell make a decision?*

Under a microscope, a biological neuron looks like a tiny tree with three parts:
1. **Dendrites** (input branches) gather electrical pulses arriving from neighboring cells. Some connections are thick and sensitive (*strong positive influence*); others actively calm the cell down (*inhibitory / negative influence*).
2. **The Cell Body (*Soma*)** adds all incoming signals together. If the combined electrical charge stays below the cell's natural resting threshold, the cell stays quiet.
3. **The Axon** (output wire) fires an output pulse downstream the moment the combined charge crosses that threshold!

Strip away the biology textbooks and chemistry, and Rosenblatt realized that an **artificial neuron** is nothing more than a **four-step arithmetic recipe**:

1. **Inputs (`x1, x2, ..., xn`):** Numbers coming in from the outside world (sensor readings, pixel brightnesses, or word coordinates from a previous layer).
2. **Weights (`w1, w2, ..., wn`):** One tunable multiplier per input, controlling how strongly that input matters.
3. **Bias (`b`):** A single constant added to the total regardless of the inputs, setting how easily the neuron fires.
4. **Weighted Sum (`z`) & Activation (`y`):** First, multiply each input by its weight and add the bias:
   $$ z = (w_1 \cdot x_1) + (w_2 \cdot x_2) + \dots + (w_n \cdot x_n) + b $$
   Then pass `z` through an **Activation Function** $y = f(z)$—a small rule that decides what the neuron finally outputs (Section 3.3 compares the four most important ones).

![Anatomy of an Artificial Neuron — Weighted Sum, Bias Threshold & Activation](../../assets/ai-manual/vec_ai_ch2_neuron_model_en.svg)
*Figure 3.1 — A single artificial neuron. Each input `x` is multiplied by its importance slider `w`, summed together with the baseline threshold (`bias b`) to form `z`, and passed through an activation step `f(z)` to produce output `y`.*

> [!TIP]
> **💡 Analogy — An Audio Mixing Desk With Volume Sliders and a Noise Gate**
> Think of an artificial neuron as a 3-channel studio mixing console:
> - **Inputs (`x`)** are three microphones on stage (vocals, guitar, background crowd).
> - **Weights (`w`)** are the **channel faders** the sound engineer slides up (`+3.0` for lead vocals), down (`0.0` for an unused mic), or even phase-inverted (`-1.0` to cancel unwanted hum).
> - **Bias (`b`)** is the **master noise-gate threshold** (`-2.5`) keeping the speakers silent during quiet room hiss until real music crosses the threshold!

## 3.2 Weights and Biases: The Network's Learnable Memory

Here is the single most important idea in this chapter: **the neuron's code never changes.** The recipe "multiply, add, bend" is identical in a beginner's toy network and in a `70B` cloud model. Everything a network has ever *learned*—grammar, code syntax, the shape of a cat's ear—is stored in **one place only: the numeric values of its weights and biases.** These numbers *are* the memory. Training a network simply means searching for good values for them.

### Weights as Sensitivity Knobs

Each input `x` contributes exactly `w × x` to the sum. That makes a weight a **sensitivity knob** for one input:

| Weight Value | What It Does to Its Input | Contribution When `x = 1.0` |
| :--- | :--- | :---: |
| **Large positive** (`+3.0`) | **Amplifies:** "When this input is on, push strongly toward YES." | `+3.0` |
| **Small positive** (`+0.5`) | **Mild support:** "Counts a little toward YES." | `+0.5` |
| **Near zero** (`0.01`) | **Ignores:** "This input barely matters." | `+0.01` |
| **Negative** (`-1.5`) | **Inhibits / vetoes:** "When this input is on, push toward NO." | `-1.5` |

Doubling a weight doubles how much the neuron cares about that input; flipping its sign turns a supporter into an opponent.

### Bias as the Firing Threshold

The bias `b` is added no matter what the inputs are, so it sets **how much evidence the neuron needs before it fires.** With a simple "fire if `z > 0`" rule, the neuron fires when the weighted inputs add up to more than `-b`:
- **`b = -2.5`:** Skeptical—fires only if the evidence adds up to more than `2.5`.
- **`b = 0`:** Neutral—any positive evidence at all is enough.
- **`b = +1.0`:** Eager—fires by default, even with no evidence, unless negative inputs talk it out of it.

### Worked Example: *"Should I Take an Umbrella?"*

Let's put real numbers into Figure 3.1 and verify every single multiplication by hand—zero black boxes allowed!

Suppose you build a pocket morning-assistant neuron on **klastOS** to answer one yes/no question before you walk out the front door: **"Should I carry an umbrella today?"** (`y = 1` means *Take umbrella*, `y = 0` means *Leave it at home*).

Your neuron reads **three `0`-or-`1` weather inputs**:
- **`x1` (`dark_clouds`):** `1.0` if dark clouds cover the sky, `0.0` if clear.
- **`x2` (`rain_forecast`):** `1.0` if the weather report predicts rain, `0.0` if dry.
- **`x3` (`strong_wind`):** `1.0` if gusty gale-force wind is blowing, `0.0` if calm.

Now look at the **weights and bias** we assign (or that training discovers automatically):
- **`w1 = +2.0`** *(Dark clouds are a solid clue, though clouds alone don't always rain.)*
- **`w2 = +3.0`** *(A rain forecast is very strong evidence!)*
- **`w3 = -1.0`** *(Notice the minus sign! In strong wind, a flimsy umbrella flips inside-out—better to wear a hooded jacket unless rain is guaranteed.)*
- **`b = -2.5`** *(Baseline reluctance: carrying an umbrella on a dry day is annoying, so total evidence must beat `2.5` before `z > 0`!)*

We use the simplest possible activation here—**fire (`y = 1`) if `z > 0`, otherwise stay off (`y = 0`)**. Let's hand-calculate $z = (2.0 \cdot x_1) + (3.0 \cdot x_2) + (-1.0 \cdot x_3) - 2.5$ across **three completely different mornings**:

#### Morning A: Dark Clouds (`1`), Rain Forecast (`1`), and Strong Wind (`1`)
*(This is the exact scenario illustrated in Figure 3.1!)*
1. Multiply inputs by weights:
   - Clouds vote: `2.0 × 1.0 = +2.0`
   - Forecast vote: `3.0 × 1.0 = +3.0`
   - Wind penalty: `-1.0 × 1.0 = -1.0`
2. Add them together with the bias `b = -2.5`:
   $$ z = 2.0 + 3.0 - 1.0 - 2.5 = \mathbf{+1.5} $$
3. Check activation (`z > 0`?): **`+1.5 > 0` $\rightarrow$ `y = 1` (*Take the umbrella!*)** Even though it is windy (`-1.0`), dark clouds plus a rain forecast (`+5.0`) easily overcome both the wind and the `-2.5` threshold.

#### Morning B: Dark Clouds (`1`), Dry Forecast (`0`), Calm Air (`0`)
1. Weighted sum:
   $$ z = (2.0 \cdot 1.0) + (3.0 \cdot 0.0) + (-1.0 \cdot 0.0) - 2.5 = 2.0 - 2.5 = \mathbf{-0.5} $$
2. Check activation (`z > 0`?): **`-0.5 < 0` $\rightarrow$ `y = 0` (*Leave the umbrella at home!*)** Clouds alone (`+2.0`) fall just short of our `2.5` skepticism threshold.

#### Morning C: Clear Sky (`0`), Rain Forecast (`1`), Strong Gale Wind (`1`)
1. Weighted sum:
   $$ z = (2.0 \cdot 0.0) + (3.0 \cdot 1.0) + (-1.0 \cdot 1.0) - 2.5 = 3.0 - 1.0 - 2.5 = \mathbf{-0.5} $$
2. Check activation (`z > 0`?): **`-0.5 < 0` $\rightarrow$ `y = 0` (*Skip the umbrella—grab a windproof raincoat!*)**

The last column of the table below previews Section 3.3: a smooth **Sigmoid** activation turns the same `z` into a confidence percentage instead of a hard yes/no.

| Morning Scenario | `(x1, x2, x3)` | Calculation (`2·x1 + 3·x2 - 1·x3 - 2.5`) | Raw Score `z` | Decision `y` (`z > 0`) | Sigmoid Confidence |
| :--- | :---: | :--- | :---: | :--- | :---: |
| **A. Stormy & Forecasted** | `(1, 1, 1)` | `+2.0 + 3.0 - 1.0 - 2.5` | **`+1.5`** | **`1` — Take Umbrella** | `82%` |
| **B. Overcast but Dry Report** | `(1, 0, 0)` | `+2.0 + 0.0 + 0.0 - 2.5` | **`-0.5`** | **`0` — Leave at Home** | `38%` |
| **C. Forecasted + Gale Wind** | `(0, 1, 1)` | `+0.0 + 3.0 - 1.0 - 2.5` | **`-0.5`** | **`0` — Skip Umbrella** | `38%` |
| **D. Calm Rainy Forecast** | `(0, 1, 0)` | `+0.0 + 3.0 + 0.0 - 2.5` | **`+0.5`** | **`1` — Take Umbrella** | `62%` |

### Turning One Knob Flips the Decision

Now for the experiment that reveals what "learning" really means. Keep the inputs fixed and change **just one number** at a time:

1. **Strengthen a positive weight.** Suppose you live in a city where dark clouds almost always mean rain, so `w1` should be `3.0` instead of `2.0`. Morning B becomes $z = 3.0 - 2.5 = +0.5$, and the decision flips from **leave it** to **take it**.
2. **Make a negative weight more negative.** Start from Morning A (`z = +1.5`). Set the wind weight to `w3 = -2.0` and you get $z = 2.0 + 3.0 - 2.0 - 2.5 = +0.5$: still *take it*. Push it to `w3 = -3.0` and $z = -0.5$: the wind now vetoes the umbrella.
3. **Move the threshold.** Keep every weight unchanged but make the neuron more cautious with `b = -1.5`. Morning B becomes $z = 2.0 - 1.5 = +0.5$, and the decision flips to **take it**.

| Experiment | Changed Number | Morning | `z` Before | `z` After | Decision |
| :--- | :--- | :---: | :---: | :---: | :--- |
| **1. Clouds matter more** | `w1: 2.0 → 3.0` | B | `-0.5` | `+0.5` | Leave **→ Take** |
| **2a. Wind matters more** | `w3: -1.0 → -2.0` | A | `+1.5` | `+0.5` | Take (unchanged) |
| **2b. Wind vetoes** | `w3: -1.0 → -3.0` | A | `+1.5` | `-0.5` | Take **→ Leave** |
| **3. More cautious person** | `b: -2.5 → -1.5` | B | `-0.5` | `+0.5` | Leave **→ Take** |

Nothing about the inputs or the code changed—only the stored numbers. **That is exactly what training does:** it turns thousands (or billions) of these knobs by tiny amounts until the network's decisions match the correct answers in its training examples. The rest of this chapter explains *how* the computer figures out which way to turn each knob.

> [!NOTE]
> **🔍 Under the Hood — The Umbrella Neuron in `crates/klast-ai`**
> The weighted sum is a single helper, `neuron_weighted_sum`, in `crates/klast-ai/src/lib.rs`. Changing one weight in the array flips the decision exactly as in Experiment 1:
>
> ```rust
> use klast_ai::neuron_weighted_sum;
>
> let x = [1.0, 0.0, 0.0]; // Morning B
> let w = [2.0, 3.0, -1.0];
> let z = neuron_weighted_sum(&x, &w, -2.5); // -0.5
> let take_umbrella = z > 0.0;              // false
>
> let w_learned = [3.0, 3.0, -1.0]; // w1: 2 -> 3
> let z2 = neuron_weighted_sum(&x, &w_learned, -2.5);
> // z2 = +0.5 -> take_umbrella = true
> ```

## 3.3 Activation Functions: Why Linearity Breaks Down

A single neuron can weigh evidence, but it has a hard geometric limit. To see it—and to see why the activation function is the cure—we need a famous puzzle.

### The XOR Puzzle: One Neuron Can Only Draw a Straight Line

In the early 1960s, excitement around single Perceptrons ran so high that newspapers predicted thinking machines were just months away. Then, in 1969, Marvin Minsky and Seymour Papert published a famous mathematical proof showing that **a single artificial neuron fails completely on one of the simplest logic gates in digital electronics: `XOR` (*Exclusive OR*)!**

Recall how `XOR` works—for example, a **two-way staircase hallway light** controlled by an upstairs switch (`x1`) and a downstairs switch (`x2`). The lamp turns **ON (`1`)** when *either* switch is flipped (`(0, 1)` or `(1, 0)`), but turns **OFF (`0`)** when *both* switches are down `(0, 0)` **or** *both* switches are up `(1, 1)`:

![Why Hidden Layers & Activation Functions Matter — Solving the XOR Puzzle](../../assets/ai-manual/vec_ai_ch2_xor_layers_en.svg)
*Figure 3.2 — Left: A single neuron computes `w1·x1 + w2·x2 + b = 0`, which can only draw a single straight dividing line—impossible to separate `(0,1)` and `(1,0)` from both `(0,0)` and `(1,1)`. Right: Adding a 2-neuron Hidden Layer (`h1, h2`) with non-linear Activation Functions bends the decision boundary into a diagonal corridor that isolates `XOR = 1` cleanly.*

Look at the left panel of Figure 3.2. Setting a two-input neuron's boundary `w1*x1 + w2*x2 + b = 0` is literally the school algebra equation of **one straight line**. Pick up a ruler and try laying a single straight edge across that square so both orange **`1`** dots sit on one side and both white **`0`** dots sit on the other. **You can't!** Any straight cut that captures `(0, 1)` and `(1, 0)` inevitably traps `(0, 0)` or `(1, 1)` on the wrong side.

### Hidden Layers: A Team of Simple Neurons

The fix starts with teamwork. Instead of forcing one overworked neuron to solve the whole puzzle in a single jump, we place an intermediate team of neurons—called a **Hidden Layer** (`h1` and `h2`, "hidden" simply because they sit *between* the external inputs and the final output):
- Hidden neuron **`h1`** learns `"At least one switch is ON"` (`OR` gate — draws the lower dashed line).
- Hidden neuron **`h2`** learns `"Not BOTH switches are ON"` (`NAND` gate — draws the upper dashed line).
- Output neuron **`y`** simply checks `"Both h1 AND h2 agree!"`, carving out the amber diagonal corridor in the middle.

But there is a catch hiding in that plan—and it is the whole reason activation functions exist.

### Why Stacking Linear Layers Collapses into One Straight Line

A layer that only **multiplies and adds** is called **linear**: plot its output against its input and you always get a straight line. What happens if we stack three of them, with no activation function in between?

- Layer 1: `h1 = 2·x + 1`
- Layer 2: `h2 = 3·h1 + 4`
- Layer 3: `y = -0.5·h2 + 2`

Substitute each layer into the next using school algebra:

$$ y = -0.5 \cdot (3 \cdot (2x + 1) + 4) + 2 = -0.5 \cdot (6x + 7) + 2 = -3x - 1.5 $$

Three layers, nine numbers to tune—and the result is **one single straight line**, `y = -3x - 1.5`, which a single neuron could have computed alone. Check it with real inputs:

| Input `x` | Layer 1 `h1` | Layer 2 `h2` | Layer 3 `y` | One Neuron `-3x - 1.5` |
| :---: | :---: | :---: | :---: | :---: |
| `0` | `1` | `7` | **`-1.5`** | **`-1.5`** |
| `1` | `3` | `13` | **`-4.5`** | **`-4.5`** |
| `2` | `5` | `19` | **`-7.5`** | **`-7.5`** |

This is not a coincidence of these particular numbers. **Any** chain of multiply-and-add layers—ten layers, or a thousand—always simplifies to the form `y = a·x + c`. (With many inputs per layer, each layer is a table of weights called a *matrix*, and multiplying ten matrices together still produces just one matrix.) A ten-layer network without activation functions is a very expensive single neuron, and it still cannot solve `XOR`.

Now insert a bend. Put a `ReLU` activation (defined below: "replace negatives with zero") after Layer 1, so `h1 = max(0, 2·x + 1)`. The same algebra now gives `y = -1.5·max(0, 2·x + 1)`:
- For any `x` below `-0.5`, the bend outputs `0`, so `y` stays flat at `0`.
- For `x` above `-0.5`, `y` falls with slope `-3` (`x = 0` gives `-1.5`; `x = 1` gives `-4.5`).

Two different slopes joined at an elbow: **no longer a straight line.** Each activation function adds one such hinge, and with enough hidden neurons those hinges can approximate almost any curved boundary—including the `XOR` corridor.

> [!TIP]
> **💡 Analogy — Sheets of Glass vs. Hinged Rulers**
> Stack ten flat sheets of glass on top of each other and you still have something flat—no amount of stacking produces a curved bowl. Activation functions are the **hinges** between the sheets: tape ten straight rulers together *with* hinges between them, and you can bend the chain around any corner you like.

### The Four Essential Activation Functions

Every activation function takes the weighted sum `z` and returns one output number. They differ in *shape*—and, crucially for learning, in their **slope**: how much the output changes when `z` changes a little. Section 3.5 will show that the slope is the only signal a network has for deciding which way to adjust its weights, so a function with no usable slope cannot learn.

![Four Essential Activation Functions — Step, Sigmoid, ReLU & SiLU](../../assets/ai-manual/vec_ai_ch2_activations_en.svg)
*Figure 3.3 — The four activation functions plotted for `z` from `-4` to `+4`. The Step function jumps abruptly; Sigmoid squashes smoothly into `(0, 1)`; ReLU passes positive values unchanged; SiLU (used inside the `klast-ai` Nano-Transformer) follows ReLU's shape but stays smooth, dipping gently to `-0.28` near `z = -1.28` (the dashed orange line shows ReLU for comparison).*

**1. Step Function — the classic on/off switch.**
$f(z) = 1$ if $z > 0$, otherwise $f(z) = 0$. This is the rule we used for the umbrella, and Rosenblatt's original Perceptron. It is perfectly fine for *using* a hand-tuned neuron, but terrible for *learning*: the output is flat everywhere except for one sudden jump, so its slope is `0` on both sides. Nudge a weight slightly and the output does not change at all—until it suddenly flips. The learning algorithm gets no "warmer / colder" hint about which direction helps.

**2. Sigmoid — a smooth S-curve for probabilities.**
$\sigma(z) = \frac{1}{1 + e^{-z}}$, where $e \approx 2.718$ is Euler's number. Large negative `z` gives an output near `0`, large positive `z` gives an output near `1`, and `z = 0` lands exactly on `0.5`. Its output always lies strictly between `0` and `1`, which is why it is ideal for "how confident am I?" answers: the umbrella's `z = +1.5` becomes `σ(1.5) = 0.82`, an 82% vote for the umbrella. Its slope has a simple formula, $\sigma(z) \cdot (1 - \sigma(z))$, which peaks at `0.25` when `z = 0`. Its weakness is **saturation**: far from zero the curve goes almost flat (at `z = 4` the slope is only `0.018`), so in very deep stacks the learning signal fades away—a problem known as the *vanishing gradient*. Our `XOR` lab uses Sigmoid because a 2-layer network is far too shallow for that to matter.

**3. ReLU (Rectified Linear Unit) — fast and simple.**
$f(z) = \max(0, z)$: negatives become `0`, positives pass through unchanged. It costs a single comparison (`relu` in `crates/klast-ai/src/lib.rs`), and its slope is a clean `1` for every positive input, so learning signals flow through dozens of layers without fading. That combination made ReLU the default activation of modern deep learning from about 2012 onward. Its one flaw: a neuron whose `z` is negative for every example outputs `0` forever, has slope `0`, and stops learning—a "dead" neuron.

**4. SiLU / Swish — the smooth modern ReLU.**
$f(z) = z \cdot \sigma(z)$: the input multiplied by its own Sigmoid confidence. For large positive `z` it behaves like ReLU (`σ(z) ≈ 1`, so the output is `≈ z`); for large negative `z` it fades smoothly to `0`. In between, it lets small negative values through as a gentle dip (minimum `-0.28` at `z ≈ -1.28`) instead of cutting them off, and it has a usable slope everywhere—so no neuron can die abruptly. This is the activation inside the **`SwiGLU`** feed-forward block of our Nano-Transformer: `silu` in `crates/klast-ai/src/ops.rs`, called in `swiglu_ffn_step` (`crates/klast-ai/src/transformer.rs`), which Chapter 11 explores in full.

Check the four functions against each other with a pocket calculator:

| Input `z` | `-2` | `-1` | `0` | `+1` | `+2` |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **Step** | `0` | `0` | `0` | `1` | `1` |
| **Sigmoid** | `0.119` | `0.269` | `0.500` | `0.731` | `0.881` |
| **ReLU** | `0` | `0` | `0` | `1` | `2` |
| **SiLU** | `-0.238` | `-0.269` | `0` | `0.731` | `1.762` |

| Function | Output Range | Slope (Learning Signal) | Where It Lives in `klastOS` |
| :--- | :--- | :--- | :--- |
| **Step** | `0` or `1` | `0` everywhere — cannot learn by gradient | The hand-tuned umbrella neuron (Section 3.2) |
| **Sigmoid** | `(0, 1)` | Max `0.25`, fades at the extremes | `sigmoid` in `tiny_xor.rs` (Section 3.7) |
| **ReLU** | `[0, ∞)` | `1` if `z > 0`, else `0` | `relu` in `crates/klast-ai/src/lib.rs` |
| **SiLU** | `[-0.28, ∞)` | Smooth everywhere | `silu` in `ops.rs` → `swiglu_ffn_step` |

> [!NOTE]
> **🔍 Under the Hood — All Four Activation Functions in Rust**
> Each activation is a tiny function. (`silu` in `ops.rs` is written as `x / (1.0 + exp_f32(-x))`, which is the same value as `z * sigmoid(z)`.)
>
> ```rust
> fn step(z: f32) -> f32 {
>     if z > 0.0 { 1.0 } else { 0.0 }
> }
> fn sigmoid(z: f32) -> f32 {
>     1.0 / (1.0 + (-z).exp())
> }
> fn relu(z: f32) -> f32 { z.max(0.0) }
> fn silu(z: f32) -> f32 { z * sigmoid(z) }
> ```

## 3.4 Loss Functions: Measuring How Wrong We Are

In Section 3.2, *we* picked the umbrella weights by common sense. A Nano-Transformer has **`386,176`** parameters and a cloud LLM has billions—no human could ever tune those knobs by hand. To improve on its own, a network first needs an honest scorekeeper: a **loss function**, which boils all of the network's mistakes down to **one non-negative number**. A loss of `0` means perfect predictions; a bigger loss means worse predictions. From here on, "learning" has a precise meaning: **change the weights so this number gets smaller.**

Two loss functions cover everything in this book.

### Mean Squared Error (MSE): For Predicting Numbers

When the network's answer is a number—like our `XOR` output, which should be `0` or `1`—we measure the gap between the prediction `y` and the true target `t`, square it, and average over all `N` examples:

$$ \text{MSE} = \frac{1}{N} \sum_{i=1}^{N} (y_i - t_i)^2 $$

Suppose an untrained `XOR` network makes these four guesses:

| Input | Prediction `y` | Target `t` | Error `y - t` | Squared Error |
| :---: | :---: | :---: | :---: | :---: |
| `(0, 0)` | `0.72` | `0` | `+0.72` | `0.5184` |
| `(0, 1)` | `0.40` | `1` | `-0.60` | `0.3600` |
| `(1, 0)` | `0.55` | `1` | `-0.45` | `0.2025` |
| `(1, 1)` | `0.30` | `0` | `+0.30` | `0.0900` |
| **Total** | | | | **`1.1709`** |

Dividing the total by `4` gives **`MSE = 0.293`**. Why square the errors instead of just adding them?
- **Signs can't cancel.** Raw errors `+0.72` and `-0.60` would partly cancel each other out, hiding two real mistakes. Squares are always positive.
- **Big mistakes cost much more.** An error of `0.1` costs `0.01`, but an error of `0.9` costs `0.81`—nine times the error, eighty-one times the penalty. The network is pushed hardest to fix its worst mistakes first.

Our `XOR` program in Section 3.7 computes exactly this: `loss = (y - t) * (y - t)` for each example, and it prints `total_loss`, the sum over all four (four times the MSE—the same goal, just without the final division).

### Cross-Entropy Loss: For Choosing the Next Token

A language model does not output one number—it outputs a **probability for every token in its vocabulary** (`192` of them for our Nano-Transformer; Chapter 6 shows how *Softmax* produces these percentages). Exactly one of those tokens is the true next token in the training text. **Cross-entropy loss** looks only at the probability `p` the model gave to that correct token:

$$ L = -\ln(p_{\text{correct}}) $$

Here `ln` is the *natural logarithm*, the reverse of raising $e$ to a power (`ln(1) = 0`, and it grows hugely negative as its input approaches `0`). The name comes from information theory, where *entropy* measures average surprise: cross-entropy is how surprised the model was by the right answer.

| Probability Given to the Correct Token | Cross-Entropy Loss `-ln(p)` | Verdict |
| :---: | :---: | :--- |
| `0.99` | `0.010` | Confident and correct — almost no penalty |
| `0.70` | `0.357` | Right, with some doubt |
| `0.50` | `0.693` | A coin flip |
| `0.20` | `1.609` | Mostly wrong |
| `0.01` | `4.605` | Confidently wrong — heavy penalty |
| `1/192 = 0.0052` | `5.257` | Pure random guessing over 192 tokens |

That last row lets you read a real training log. When `tools/train_nano/train.py` (Chapter 11) starts, its loss is `5.8187`—slightly *worse* than random guessing, because random starting weights are confidently wrong about a few tokens. After `800` steps it reaches `0.0584`, and since `e^(-0.0584) ≈ 0.94`, the model is now giving the correct next token about **94%** probability on average across its training stories.

> [!TIP]
> **💡 Analogy — Scoring a Weather Forecaster**
> Judge a forecaster by how much probability they gave to the weather that *actually happened*. Saying "70% rain" on a rainy day earns a small penalty. Saying "99% sunshine" on the day of a downpour earns a huge one. Cross-entropy is exactly this scoring rule: it rewards calibrated confidence and punishes overconfident mistakes hardest.

| | Mean Squared Error | Cross-Entropy |
| :--- | :--- | :--- |
| **Use when the answer is…** | A number (e.g., `0` or `1`) | One choice out of many (the next token) |
| **Formula** | `(y - t)²`, averaged | `-ln(p_correct)` |
| **Where it lives** | `crates/klast-ai/examples/tiny_xor.rs` | `tools/train_nano/train.py` & `c_trainer.c` |

## 3.5 Gradient Descent: Finding the Bottom of the Valley Blindfolded

We now have a scorekeeper. The next question: **which way should each weight move to make the loss smaller, and by how much?**

### The Foggy Mountain

Imagine the loss as a landscape. Every possible setting of the weights is a spot on the ground, and the altitude at that spot is the loss. Training means finding the lowest valley floor. The catch: you are standing in thick fog with no map. You cannot see the valley—but you *can* feel the slope of the ground under your boots.

So you do the only sensible thing: **feel which way the ground tilts downhill, take one step that way, and repeat.** That is the whole algorithm. The tilt under your boots is called the **gradient** (the slope of the loss with respect to a weight), and the procedure is called **gradient descent**. A real network has one direction per weight—`386,176` of them for our Nano-Transformer—but the rule is the same for each: *if I nudge this one weight up a tiny bit, does the loss go up or down, and how steeply?*

### The Update Rule

Every weight is updated with the same one-line formula:

$$ w_{\text{new}} = w_{\text{old}} - \text{lr} \times \text{gradient} $$

- If the gradient is **positive** (raising `w` would raise the loss), subtracting it moves `w` **down**.
- If the gradient is **negative** (raising `w` would lower the loss), subtracting a negative moves `w` **up**.
- **`lr`**, the **learning rate**, is the length of your stride: how far you step each time.

The minus sign simply means "walk opposite to uphill."

### Worked Example: One Weight, One Valley

Let's use the smallest possible landscape: a single weight `w` with loss $L(w) = (w - 3)^2$. The valley floor is obviously at `w = 3` (loss `0`), but let's pretend we can't see that and let gradient descent find it. The slope of this curve is `2·(w - 3)`. You can check that by "feeling the ground": at `w = 0` the loss is `9`; nudge to `w = 0.01` and the loss drops to `8.9401`, a change of `-0.0599` for a `0.01` step—a slope of about `-6`, exactly what `2·(0 - 3)` gives.

Start at `w = 0` with learning rate `lr = 0.1`:

| Step | Current `w` | Slope `2(w - 3)` | Update `w - 0.1 × slope` | Loss After |
| :---: | :---: | :---: | :---: | :---: |
| 1 | `0.000` | `-6.000` | `0.000 + 0.600 = 0.600` | `5.76` |
| 2 | `0.600` | `-4.800` | `0.600 + 0.480 = 1.080` | `3.69` |
| 3 | `1.080` | `-3.840` | `1.080 + 0.384 = 1.464` | `2.36` |
| 4 | `1.464` | `-3.072` | `1.464 + 0.307 = 1.771` | `1.51` |
| 5 | `1.771` | `-2.458` | `1.771 + 0.246 = 2.017` | `0.97` |

Notice that the steps shrink by themselves: as the ground flattens near the valley floor, the slope gets smaller, so each stride gets shorter. Every step closes exactly 20% of the remaining distance to `w = 3`.

![Gradient Descent on a Loss Valley — Why the Learning Rate Matters](../../assets/ai-manual/vec_ai_ch2_gradient_descent_en.svg)
*Figure 3.4 — Gradient descent on the loss valley `L(w) = (w - 3)²`, always starting at `w = 0`. Left: `lr = 0.1` walks steadily down to the floor. Middle: `lr = 1.1` overshoots the floor, landing higher on the opposite wall each time. Right: `lr = 0.01` takes such tiny steps that it barely moves.*

### Choosing the Learning Rate: Too Big, Too Small, Just Right

| Learning Rate | First Values of `w` | `w` After 100 Steps | What Happens |
| :---: | :--- | :---: | :--- |
| **`1.1`** (too large) | `0 → 6.60 → -1.32 → 8.18 → -3.22` | Explodes | Every jump overshoots the floor and lands farther up the opposite wall—1.2× farther each time. The loss *grows* forever. |
| **`0.1`** (just right) | `0 → 0.60 → 1.08 → 1.46 → 1.77` | `3.0000` | Steady, shrinking steps settle exactly on the floor. |
| **`0.01`** (too small) | `0 → 0.06 → 0.12 → 0.18 → 0.23` | `2.6021` | Every step is in the right direction, but after 100 steps we still haven't arrived. |

Real loss landscapes have millions of dimensions and are far bumpier than this tidy bowl, so practitioners tune the learning rate experimentally. Our `XOR` lab uses `lr = 0.8` (Sigmoid's slopes are small, so a bigger stride works well there), while `train.py` starts the Nano-Transformer with a tiny learning rate, warms it up to about `0.002`, and then cools it down again—you can watch the `lr` column change in its training log in Chapter 11. Its optimizer, **`AdamW`**, is a refined gradient descent that adapts the stride separately for every weight.

> [!TIP]
> **💡 Analogy — Walking Down a Foggy Mountain Valley**
> - **Learning rate too large:** you take giant leaps, sail right over the stream at the bottom, and land higher on the opposite slope—then leap back even higher.
> - **Learning rate too small:** you shuffle forward one centimeter at a time. You are heading the right way, but night falls before you reach the valley.
> - **Just right:** confident strides on the steep upper slopes, naturally shortening as the ground levels out near the stream.

## 3.6 Backpropagation: Assigning Blame Backward

Gradient descent needs a slope for **every** weight. For one weight in a tidy bowl, that was easy. But our `XOR` network has nine parameters, spread across two layers. When its output is wrong, how do we know how much each one contributed—especially the hidden-layer weights that never touch the output directly?

### The Problem: Which of Nine Knobs Caused the Mistake?

The brute-force answer is to nudge each weight separately and re-run the whole network to see how the loss changes. That costs about one extra forward pass per weight: fine for `9` weights, hopeless for `386,176` (hundreds of thousands of full passes for a *single* training step), and absurd for a `70B` model. **Backpropagation** (short for *backward propagation of errors*, popularized in 1986 by Rumelhart, Hinton, and Williams) computes **all** the slopes in one backward sweep that costs roughly the same as one forward pass. It is the reason training large networks is possible at all.

### The Chain Rule: Multiplying Rates Along a Path

Backpropagation rests on one idea from calculus called the **chain rule**, which is easiest to see with gears. If gear A turns gear B twice as fast, and gear B turns gear C three times as fast, then gear A turns gear C `2 × 3 = 6` times as fast. **When effects pass along a chain, their rates multiply.**

A weight affects the loss through exactly such a chain: weight → weighted sum → activation → next layer → … → prediction → loss. Every link in the chain has a simple local rate (slope). Multiply them along the path and you get that weight's gradient. Here are all the links in our 2-2-1 `XOR` network:

| Link in the Chain | Local Rate (Slope) | Why |
| :--- | :--- | :--- |
| `loss = (y - t)²` → `y` | `2(y - t)` | The slope of a square |
| `y = σ(z_o)` → `z_o` | `y(1 - y)` | Sigmoid's slope formula (Section 3.3) |
| `z_o = wo[0]·h[0] + wo[1]·h[1] + bo` → `wo[i]` | `h[i]` | In a product, the rate is the other factor |
| `z_o` → `h[i]` | `wo[i]` | Same rule, the other way round |
| `h[i] = σ(z_h[i])` → `z_h[i]` | `h[i](1 - h[i])` | Sigmoid's slope formula again |
| `z_h[i] = wh[i][0]·x[0] + wh[i][1]·x[1] + bh[i]` → `wh[i][j]` | `x[j]` | The other factor |
| Any sum → its bias (`bo`, `bh[i]`) | `1` | Adding a constant shifts the sum one-for-one |

From here on we use the exact variable names of the Rust program in Section 3.7: inputs `x[0]` and `x[1]`, hidden weights `wh[i][j]` and biases `bh[i]`, hidden sums `z_h[i]` and outputs `h[i]`, output weights `wo[i]` and bias `bo`, output sum `z_o`, prediction `y`, target `t`, and learning rate `lr`.

### Step 1: The Forward Pass

Take one training example, `x = (1, 0)` with target `t = 1`, and the network's starting weights from `tiny_xor.rs`. The **forward pass** simply runs the network from left to right:

1. **Hidden neuron 0:** `z_h[0] = 0.71·1 + (-0.83)·0 + (-0.25) = 0.460`, so `h[0] = σ(0.460) = 0.613`.
2. **Hidden neuron 1:** `z_h[1] = (-0.64)·1 + 0.79·0 + (-0.18) = -0.820`, so `h[1] = σ(-0.820) = 0.306`.
3. **Output neuron:** `z_o = 1.15·0.613 + 1.08·0.306 + (-0.45) = 0.585`, so `y = σ(0.585) = 0.642`.
4. **Loss:** `loss = (0.642 - 1)² = 0.128`.

The network says `0.642` where the answer is `1`: too low.

![One Training Step on the XOR Network — Forward Pass, Then Blame Flows Backward](../../assets/ai-manual/vec_ai_ch2_backprop_en.svg)
*Figure 3.5 — One full training step on the example `x = (1, 0)`, target `t = 1`. The forward pass (top arrow) computes `y = 0.642` and `loss = 0.128`; the backward pass (bottom arrow) sends blame `dy` to the output and `dh[0]`, `dh[1]` to the hidden neurons. Dashed connections carry input `x[1] = 0`, so their weights receive zero blame on this example.*

### Step 2: The Backward Pass

Now we walk the chain from right to left, multiplying local rates as we go.

1. **Blame at the output.** Multiply the first two links: `dy = 2(y - t)·y(1 - y) = 2(-0.358)·0.230 = -0.164`. This is how much the loss changes per unit change in `z_o`. The minus sign says *raising `z_o` would lower the loss*—the network wants a bigger output here.
2. **Output weights.** Each output weight's gradient is `dy` times the signal flowing through it: `grad wo[0] = dy·h[0] = -0.164·0.613 = -0.101` and `grad wo[1] = -0.164·0.306 = -0.050`. The output bias gets `grad bo = dy = -0.164`. Notice the **proportional blame**: `h[0]` was firing about twice as strongly as `h[1]`, so `wo[0]` receives about twice the blame.
3. **Blame at the hidden neurons.** Pass the output blame back through each connection, then through each hidden Sigmoid: `dh[0] = dy·wo[0]·h[0](1 - h[0]) = -0.164·1.15·0.237 = -0.045` and `dh[1] = -0.164·1.08·0.212 = -0.038`.
4. **Hidden weights.** Each hidden weight's gradient is its neuron's blame times its input: `grad wh[i][j] = dh[i]·x[j]`. With `x[0] = 1`, the weights from input `0` get `-0.045` and `-0.038`. With `x[1] = 0`, the weights from input `1` get **exactly zero**: an input that was silent cannot have caused the mistake. The hidden biases get `grad bh[i] = dh[i]`.

### Step 3: Update Every Weight

Finally, gradient descent applies `w_new = w_old - lr × gradient` to all nine parameters, with `lr = 0.8`:

| Parameter | Old Value | Gradient | New Value (`old - 0.8 × grad`) |
| :--- | :---: | :---: | :---: |
| `wo[0]` | `1.150` | `-0.101` | `1.231` |
| `wo[1]` | `1.080` | `-0.050` | `1.120` |
| `bo` | `-0.450` | `-0.164` | `-0.318` |
| `wh[0][0]` | `0.710` | `-0.045` | `0.746` |
| `wh[0][1]` | `-0.830` | `0` | `-0.830` |
| `wh[1][0]` | `-0.640` | `-0.038` | `-0.610` |
| `wh[1][1]` | `0.790` | `0` | `0.790` |
| `bh[0]` | `-0.250` | `-0.045` | `-0.214` |
| `bh[1]` | `-0.180` | `-0.038` | `-0.150` |

Run the forward pass again with the new weights and the prediction rises from `0.642` to **`0.693`**, while the loss drops from `0.128` to **`0.094`**—a 26% improvement from a single step. Repeat this for every example, thousands of times, and the network learns `XOR`.

One practical rule matters: **compute all the blame first, using the old weights, and only then update.** The hidden blame `dh[i]` needs the *old* `wo[i]`; if you updated `wo` first, you would be assigning blame with the wrong numbers. The Rust program below computes `dy` and `dh` before its update loop for exactly this reason.

> [!TIP]
> **💡 Analogy — Passing Proportional Blame Down a Company**
> A customer complaint (the loss) reaches the department manager (the output neuron). The manager does not blame everyone equally: each team lead is held responsible in proportion to how much their team's work influenced the final product (`wo[i]` times how active `h[i]` was). Each team lead then splits *their* share among their own staff in the same way (`x[j]`). Someone who contributed nothing to the product (an input of `0`) receives no blame at all.

## 3.7 Your First Neural Network in Rust: The `XOR` Learner

Let's prove that there is zero mystery hiding behind libraries like PyTorch or TensorFlow. Inside this repository at `crates/klast-ai/examples/tiny_xor.rs` sits a complete, self-contained **2-layer neural network** (`2 inputs → 2 hidden neurons → 1 output`, `9` weights and biases in total) written in about 60 lines of dependency-free Rust. Every variable maps one-to-one onto the equations you just worked through by hand:

| Book Symbol | Rust Variable | Meaning | Section |
| :--- | :--- | :--- | :---: |
| `x[j]`, `t` | `x`, `t` | Inputs and target answer | 2.4 |
| `wh[i][j]`, `bh[i]` | `wh`, `bh` | Hidden-layer weights and biases | 2.2 |
| `z_h[i]`, `h[i] = σ(z_h[i])` | `z_h`, `h` | Hidden weighted sums and activations | 2.3 |
| `wo[i]`, `bo` | `wo`, `bo` | Output weights and bias | 2.2 |
| `z_o`, `y = σ(z_o)` | `z_o`, `y` | Output weighted sum and prediction | 2.6 |
| `(y - t)²` | `loss`, `total_loss` | Squared error (and its sum per epoch) | 2.4 |
| `2(y - t)·y(1 - y)` | `dy` | Blame at the output | 2.6 |
| `dy·wo[i]·h[i](1 - h[i])` | `dh` | Blame at each hidden neuron | 2.6 |
| `w - lr × gradient` | `lr`, the `-=` lines | Gradient-descent update | 2.5 |

Two small terms appear in the code: **`f32`** is Rust's standard `32-bit` floating-point decimal type (like `0.71`), and an **`epoch`** is one complete pass through all four training examples. Note also that the program updates the weights after *every single example* rather than once per epoch—a common variant called *stochastic* gradient descent.

```rust
// crates/klast-ai/examples/tiny_xor.rs
fn sigmoid(z: f32) -> f32 { 1.0 / (1.0 + (-z).exp()) }

fn main() {
  // Four XOR cases: ([x[0], x[1]], target t)
  let data = [
    ([0.0, 0.0], 0.0), ([0.0, 1.0], 1.0),
    ([1.0, 0.0], 1.0), ([1.0, 1.0], 0.0),
  ];
  // wh/bh: input -> hidden, wo/bo: hidden -> output
  let mut wh = [[0.71_f32, -0.83], [-0.64, 0.79]];
  let mut bh = [-0.25_f32, -0.18];
  let (mut wo, mut bo) = ([1.15_f32, 1.08], -0.45_f32);
  let lr = 0.8_f32; // learning rate (step size)

  for epoch in 0..=4000 {
    let mut total_loss = 0.0;
    for &(x, t) in &data {
      // 1. FORWARD PASS: x -> z_h -> h -> z_o -> y
      let z_h = [
        wh[0][0] * x[0] + wh[0][1] * x[1] + bh[0],
        wh[1][0] * x[0] + wh[1][1] * x[1] + bh[1],
      ];
      let h = [sigmoid(z_h[0]), sigmoid(z_h[1])];
      let z_o = wo[0] * h[0] + wo[1] * h[1] + bo;
      let y = sigmoid(z_o);
      let loss = (y - t) * (y - t); // squared error
      total_loss += loss;

      // 2. BACKWARD PASS: chain rule, output -> hidden
      let dy = 2.0 * (y - t) * y * (1.0 - y);
      let dh = [
        dy * wo[0] * h[0] * (1.0 - h[0]),
        dy * wo[1] * h[1] * (1.0 - h[1]),
      ];

      // 3. GRADIENT DESCENT: w = w - lr * gradient
      for i in 0..2 {
        wo[i] -= lr * dy * h[i];
        wh[i][0] -= lr * dh[i] * x[0];
        wh[i][1] -= lr * dh[i] * x[1];
        bh[i] -= lr * dh[i];
      }
      bo -= lr * dy;
    }
    if epoch % 1000 == 0 {
      println!(
        "Epoch {epoch:4} | loss = {total_loss:.5}"
      );
    }
  }

  println!("\nTrained XOR predictions:");
  for &(x, t) in &data {
    let z_h = [
      wh[0][0] * x[0] + wh[0][1] * x[1] + bh[0],
      wh[1][0] * x[0] + wh[1][1] * x[1] + bh[1],
    ];
    let h = [sigmoid(z_h[0]), sigmoid(z_h[1])];
    let y = sigmoid(wo[0] * h[0] + wo[1] * h[1] + bo);
    println!("  {x:?} -> y = {y:.3}  (target {t})");
  }
}
```

Read the three numbered blocks against Section 3.6: block 1 is the forward pass (Step 1), block 2 computes `dy` and `dh` with the old weights (Step 2), and block 3 applies `w_new = w_old - lr × gradient` to all nine parameters (Step 3). For instance, `wo[i] -= lr * dy * h[i]` is literally "grad `wo[i]` = `dy · h[i]`", and the line `wh[i][1] -= lr * dh[i] * x[1]` changes nothing whenever `x[1] = 0`, just as we found by hand.

Run it yourself on your host machine in under a second. Because the repository's Cargo configuration targets bare-metal boards by default, run it from outside the repository with `--manifest-path`:

```text
$ cd /tmp
$ cargo run --manifest-path <repo>/crates/klast-ai/Cargo.toml \
    --example tiny_xor
```

Watch nine noisy starting numbers teach themselves the `XOR` gate:

```txt
Epoch    0 | loss = 1.20601
Epoch 1000 | loss = 0.00406
Epoch 2000 | loss = 0.00180
Epoch 3000 | loss = 0.00115
Epoch 4000 | loss = 0.00084

Trained XOR predictions:
  [0.0, 0.0] -> y = 0.016  (target 0)
  [0.0, 1.0] -> y = 0.986  (target 1)
  [1.0, 0.0] -> y = 0.986  (target 1)
  [1.0, 1.0] -> y = 0.014  (target 0)
```

> [!NOTE]
> **🔍 Under the Hood — Look at What You Just Built!**
> Read that console output one more time:
> - **Not a single `if x[0] != x[1]` rule exists anywhere in `tiny_xor.rs`.** The `XOR` behavior lives entirely in nine learned numbers.
> - At `Epoch 0`, the random starting weights fail badly (`loss = 1.20601`). Over `4,000` epochs of tiny downhill nudges (well under a second on modern hardware), the loss drops about **`1,400×`** to `0.00084`, and the two hidden neurons carve out the bent corridor from Figure 3.2.
> - Want to see Section 3.6 happen live? Move `([1.0, 0.0], 1.0)` to the front of `data` and add `println!("{y:.3} {loss:.3}");` after the `loss` line: the very first line printed is `0.642 0.128`, exactly the numbers we computed by hand.
>
> **And here is the punchline connecting Chapter 3 to the rest of this book:** every **Feed-Forward Network (`FFN` — a block of neuron layers where signals flow strictly forward, without loops)** and every **linear projection** (multiplying an input vector by a table of neuron weights) inside a `300 KB` Nano-Transformer—or a `70-billion`-parameter frontier LLM—is made of exactly these `w·x + b` neurons, bent by activation functions and trained by backpropagation and gradient descent. Now that you know how neurons compute and learn, **Chapter 4** will show how we turn human words into the numerical inputs (`x`) that neurons can eat.
