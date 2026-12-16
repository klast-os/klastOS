# Chapter 2: High-School Math Refresher

Many readers of this book studied algebra and trigonometry ten, twenty, or thirty years ago—and have not needed a sine or a logarithm since. That is completely fine. Everything inside a modern neural network is built from **six tools you met in high school**, and this chapter rebuilds each one from scratch, in plain language, with numbers you can check on a pocket calculator.

There are no proofs and no exam questions here. Each section follows the same rhythm:
1. **The idea in plain words**, with an everyday picture.
2. **A worked example** you can verify by hand.
3. **Where you will meet it** later in this book.

If a tool still feels fresh, skim its worked example and jump to the next section. If it feels rusty, take your time: every later chapter leans on these six pages of ideas, and Chapter 8 will combine them into the exact mathematics used inside our `klast-ai` Nano-Transformer.

![Four High-School Tools Behind Every Neural Network](../../assets/ai-manual/vec_ai_math_refresher_en.svg)
*Figure 2.1 — Four of the six tools at a glance. Top-left: a linear function (taxi fare) with slope `a = 3` and intercept `b = 5`. Top-right: the exponential `e^x` and its mirror image, the natural logarithm `ln x`. Bottom-left: rotating the point `(3, 4)` by `30°` keeps its length at `5`. Bottom-right: the derivative of `y = x²` at `x = 3` is the slope of the tangent line, `6`.*

## 2.1 Functions & Linear Equations

A **function** is an input-output machine: you feed in a number, and it hands back exactly one number. Mathematicians write this as $y = f(x)$—"`y` is what the machine `f` produces from `x`." A vending machine is a function (button in, snack out); so is a thermostat dial (setting in, temperature out).

The simplest and most important machine is the **linear function**:

$$ y = a \cdot x + b $$

Picture a taxi that charges a `5 RON` start fee plus `3 RON` per kilometer: `fare = 3 × km + 5`.

| Distance `x` (km) | Calculation `3 × x + 5` | Fare `y` (RON) |
| :---: | :--- | :---: |
| `0` | `3 × 0 + 5` | `5` |
| `1` | `3 × 1 + 5` | `8` |
| `2` | `3 × 2 + 5` | `11` |
| `10` | `3 × 10 + 5` | `35` |

The two numbers `a` and `b` have very concrete jobs:
- **The slope `a` controls sensitivity.** It says how much the output changes when the input grows by `1`. Each extra kilometer adds exactly `3 RON`. A taxi with `a = 6` is twice as sensitive to distance; with `a = 0` the fare ignores distance completely (a flat rate); with a negative slope, more input means *less* output—like a phone battery losing `2%` per hour of video.
- **The intercept `b` sets the starting offset.** It is the output when the input is zero: the `5 RON` you pay before the taxi moves. Changing `b` shifts the whole line up or down without changing how steep it is.

Real machines usually read **several inputs**, each with its own slope. If the taxi also charges `0.5 RON` per minute of waiting:

$$ y = a_1 \cdot x_1 + a_2 \cdot x_2 + b = 3 \cdot x_1 + 0.5 \cdot x_2 + 5 $$

A `10 km` trip with `8` minutes of waiting costs `3 × 10 + 0.5 × 8 + 5 = 30 + 4 + 5 = 39 RON`.

**Where you will meet it:** the artificial neuron in Chapter 3 computes exactly this formula, `z = w1·x1 + w2·x2 + ... + b`. The neuron's **weights** are slopes (how sensitive it is to each input) and its **bias** is the intercept (its starting offset).

## 2.2 Vectors & the Dot Product

A **vector** is simply an **ordered list of numbers**. You already use them every day:
- A position on a city map: `(3, 4)`—three blocks east, four blocks north.
- A screen color: `(255, 128, 0)`—the red, green, and blue amounts of orange.
- A shopping list: `(2, 10, 1)`—two LEDs, ten resistors, one breadboard.

Order matters: `(3, 4)` and `(4, 3)` are different places. The number of entries is the vector's **dimension**: a map position is 2-dimensional, a color is 3-dimensional, and the word vectors inside our Nano-Transformer are 128-dimensional. We write a vector with a small arrow, $\vec{a} = (a_1, a_2, a_3)$, where $a_1$ is its first entry, $a_2$ its second, and so on.

The single most important operation on two vectors of the same length is the **dot product**: multiply matching entries pair by pair, then add everything up.

$$ \vec{a} \cdot \vec{b} = \sum_{i=1}^{n} a_i b_i = a_1 b_1 + a_2 b_2 + \dots + a_n b_n $$

The big Greek letter $\Sigma$ ("sigma") is just shorthand for "add up the following for every `i` from `1` to `n`." Let's compute one by hand with $\vec{a} = (2, -1, 3)$ and $\vec{b} = (4, 0.5, 1)$:

| Position `i` | `a_i` | `b_i` | Product `a_i × b_i` |
| :---: | :---: | :---: | :---: |
| `1` | `2` | `4` | `8` |
| `2` | `-1` | `0.5` | `-0.5` |
| `3` | `3` | `1` | `3` |
| **Sum** | | | **`10.5`** |

You have computed dot products at every supermarket checkout: quantities `(2, 10, 1)` times unit prices `(1, 0.5, 18)` RON gives `2 + 5 + 18 = 25 RON`—the total on your receipt.

Two more facts complete the picture:
- **Length.** A vector's length comes from Pythagoras' theorem, and it is just the square root of the vector dotted with itself: $\|\vec{a}\| = \sqrt{\vec{a} \cdot \vec{a}}$. For `(3, 4)`: $\sqrt{9 + 16} = \sqrt{25} = 5$.
- **Direction.** The sign of a dot product tells you how two arrows relate. `(1, 1) · (2, 2) = 4`: positive, they point the same way. `(1, 0) · (0, 1) = 0`: zero, they are perpendicular (unrelated). `(1, 1) · (-1, -1) = -2`: negative, they point in opposite directions.

**Where you will meet it:** everywhere. A neuron's weighted sum is a dot product (Chapter 3), words become vectors (Chapter 4), attention compares a `Query` and a `Key` with a dot product (Chapter 5), dot products consume over `95%` of a Transformer's running time (Chapter 7), and Chapter 8 turns the "direction" idea into *cosine similarity*.

## 2.3 Matrices as Number Tables

A **matrix** is a rectangular table of numbers, described by its shape: `rows × columns`. The easiest way to think about it: **a matrix is a stack of vectors, one per row.**

**Matrix-vector multiplication** then needs no new idea at all: take the dot product of **each row** with the input vector. The result is a new vector with **one number per row**. Here is a `2 × 3` matrix $W$ multiplied by the vector $\vec{x} = (2, 1, 1)$:

```text
        W                x            W · x
  [ 1    2    0 ]      [ 2 ]      [ 1·2 + 2·1 + 0·1 ]     [ 4 ]
  [ 0   -1    3 ]  ×   [ 1 ]  =   [ 0·2 - 1·1 + 3·1 ]  =  [ 2 ]
                       [ 1 ]
```

- Row 1: `(1, 2, 0) · (2, 1, 1) = 2 + 2 + 0 = 4`.
- Row 2: `(0, -1, 3) · (2, 1, 1) = 0 - 1 + 3 = 2`.

So $W \cdot \vec{x} = (4, 2)$. The **shape rule** follows directly: a `(rows × columns)` matrix needs an input vector with as many entries as it has columns, and it produces an output with as many entries as it has rows. Here, `3` numbers went in and `2` came out.

Think of a matrix as **a panel of judges**: each row is one judge with personal scoring criteria (the numbers in that row), and every judge scores the same contestant (the input vector) at the same time. The output vector is the list of their scores.

Scale this up and you have a neural network layer. Our Nano-Transformer's `W_q` matrix is `128 × 128`: projecting one token means `128` dot products of length `128`, or `16,384` multiplications—for a single matrix, for a single token.

**Where you will meet it:** a whole layer of neurons is one matrix, with each row holding one neuron's weights (Chapter 3); the `Query`, `Key`, and `Value` projections are matrices (Chapter 5); and Chapter 10 shows how `matmul_q8` stores matrices in RAM row by row and computes them with integer arithmetic.

## 2.4 Exponentials & Natural Logarithms

The number $e \approx 2.71828$ comes from money. Put `1 RON` in a bank paying `100%` interest per year. Paid once a year, you end with `2 RON`. Paid monthly (`1/12` of the interest each month, compounding), you end with `2.613 RON`; paid daily, `2.7146 RON`. Pay interest *continuously*, every instant, and you end with exactly $e$ RON. That is why $e$ appears wherever growth feeds on itself.

The **exponential function** $e^x$ means "multiply `e` by itself `x` times":

| `x` | `-5` | `-2` | `-1` | `0` | `1` | `2` | `5` | `10` |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| `e^x` | `0.0067` | `0.135` | `0.368` | `1` | `2.718` | `7.389` | `148.4` | `22,026` |

Three properties matter for AI:
- **It is always positive.** Even $e^{-5} = 0.0067$ is above zero. Feed in any score, negative or positive, and $e^x$ returns a positive number—exactly what we need to turn scores into probabilities.
- **It grows explosively.** Each `+1` in `x` multiplies the result by `2.718`. By $x = 89$, $e^x \approx 4.5 \times 10^{38}$, larger than the biggest number a 32-bit float can hold (about $3.4 \times 10^{38}$)—a detail Chapter 8 will have to handle.
- **Adding exponents multiplies results:** $e^{a+b} = e^a \cdot e^b$.

The **natural logarithm** $\ln x$ is the exact reverse. It answers the question *"to what power must I raise `e` to get `x`?"* So $\ln(e^x) = x$, $\ln 1 = 0$, and $\ln e = 1$. Its most useful trick is that it **turns multiplication into addition**:

$$ \ln(a \cdot b) = \ln a + \ln b $$

Check it: $\ln 6 = 1.792$, and $\ln 2 + \ln 3 = 0.693 + 1.099 = 1.792$.

Logarithms also **stretch tiny probabilities** into comfortable negative numbers:

| Probability `p` | `1` | `0.5` | `0.1` | `0.01` | `0.001` |
| :--- | :---: | :---: | :---: | :---: | :---: |
| `ln p` | `0` | `-0.693` | `-2.303` | `-4.605` | `-6.908` |

This rescues computers from a real problem. Suppose a model predicts `100` tokens in a row, each with probability `0.1`. The probability of the whole sentence is $0.1^{100} = 10^{-100}$—far too small for a 32-bit float, which silently rounds anything below about $10^{-38}$ down to zero. In logarithms, the same calculation is a harmless sum: `100 × (-2.303) = -230.26`. That is why language models work with **log-probabilities**.

**Where you will meet it:** the Sigmoid activation uses $e^{-z}$ (Chapter 3), Softmax uses $e^x$ to turn scores into probabilities (Chapters 6 and 8), cross-entropy loss is $-\ln p$ (Chapters 3 and 8), and the Bigram model in Chapter 9 scores characters with `ln(count)`.

## 2.5 Basic Trigonometry & Rotation in 2D

Stand at the center of a circle with radius `1`, facing east. Turn counter-clockwise by an angle $\theta$ ("theta") and walk to the edge. The point where you arrive has coordinates $(\cos \theta, \sin \theta)$: **cosine is how far east you are, sine is how far north.**

| Angle (degrees) | `0°` | `30°` | `45°` | `60°` | `90°` |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **Angle (radians)** | `0` | `0.524` | `0.785` | `1.047` | `1.571` |
| `cos θ` | `1.000` | `0.866` | `0.707` | `0.500` | `0.000` |
| `sin θ` | `0.000` | `0.500` | `0.707` | `0.866` | `1.000` |

Computers measure angles in **radians** rather than degrees: a half-turn of `180°` equals $\pi \approx 3.1416$ radians, so `1` radian is about `57.3°`.

Sine and cosine are exactly what you need to **rotate** a point. To turn the point $(x, y)$ counter-clockwise around the origin by $\theta$:

$$ x' = x \cos \theta - y \sin \theta $$
$$ y' = x \sin \theta + y \cos \theta $$

Try it on the point `(3, 4)`:
- **Rotate by `90°`** (`cos = 0`, `sin = 1`): `x' = 3·0 - 4·1 = -4` and `y' = 3·1 + 4·0 = 3`, giving `(-4, 3)`—a quarter-turn.
- **Rotate by `30°`** (`cos = 0.866`, `sin = 0.5`): `x' = 3·0.866 - 4·0.5 = 0.598` and `y' = 3·0.5 + 4·0.866 = 4.964`, giving `(0.598, 4.964)`.

Check the length with Pythagoras: $0.598^2 + 4.964^2 = 0.358 + 24.642 = 25.0$, so the length is still $\sqrt{25} = 5$. **Rotation turns a point without stretching it.**

One more property is the key to a clever trick in Chapter 8: **rotating two vectors by the same angle does not change their dot product.** Take $\vec{a} = (3, 4)$ and $\vec{b} = (2, 1)$: their dot product is `6 + 4 = 10`. Rotate both by `30°` and recompute—you still get exactly `10`. The dot product depends only on the vectors' lengths and the **angle between them**, not on which way the pair is facing.

> [!TIP]
> **💡 Analogy — Turning a Photograph on the Table**
> Rotate a printed photo on your desk. Every person in the picture turns with it, but the distances between them, and the angles between their outstretched arms, stay exactly the same. Rotation changes *where* things point, never *how they relate to each other*.

**Where you will meet it:** Rotary Position Embeddings (`RoPE`) rotate pairs of numbers inside every `Query` and `Key` by an angle that grows with the word's position, so that attention can tell how far apart two words are (Chapters 8 and 10, function `rope` in `crates/klast-ai/src/ops.rs`).

## 2.6 Derivatives as Slope & the Chain Rule

A **derivative** is a **sensitivity gauge**. It answers one question: *if I nudge the input by a tiny amount, how much does the output change, and in which direction?* We write it as $\frac{d y}{d x}$ and read it as "the change in `y` per change in `x`." For a tiny nudge it is simply a ratio:

$$ \frac{d y}{d x} \approx \frac{\Delta y}{\Delta x} $$

where $\Delta$ ("delta") means "change in". Let's measure one. Take $y = x^2$ at $x = 3$, so $y = 9$. Nudge the input to $x = 3.001$: now $y = 9.006001$. The output changed by `0.006001` for an input change of `0.001`, a ratio of `6.001`. Make the nudge smaller and the ratio settles on exactly `6`. On a graph, this number is the **slope of the tangent line**—the straight line that just touches the curve at that point (Figure 2.1, bottom-right).

The sign of a derivative is as informative as its size:
- **Positive:** the output rises when the input rises.
- **Negative:** the output falls when the input rises.
- **Zero:** the curve is flat here—the top of a hill or the bottom of a valley. Chapter 3 uses exactly this to find the bottom of a "loss valley."

You will never need to derive these from scratch; here are the only ones this book uses:

| Function | Derivative (Slope) | Plain Meaning |
| :--- | :--- | :--- |
| Constant, `y = 5` | `0` | A constant never changes |
| `y = a·x` | `a` | The slope of a line is its `a` (Section 2.1) |
| `y = x²` | `2x` | Steeper the farther you are from `0` |
| `y = e^x` | `e^x` | The exponential is its own slope |
| `y = ln x` | `1/x` | Very steep near `0`, flatter for big `x` |
| `y = σ(z)` (Sigmoid) | `σ(z)·(1 - σ(z))` | Used in Chapter 3's backpropagation |

When a function has **several inputs**, we nudge **one input at a time** while holding the others still. That is called a **partial derivative**. For a neuron $z = w_1 x_1 + w_2 x_2 + b$, nudging only $w_1$ changes $z$ at the rate $x_1$—whatever value the first input currently has. The list of all partial derivatives, one per weight, is called the **gradient**.

Finally, the **chain rule** handles machines connected in a row. If `x` feeds machine `u`, and `u` feeds machine `y`, the overall sensitivity is the product of the two individual sensitivities:

$$ \frac{d y}{d x} = \frac{d y}{d u} \cdot \frac{d u}{d x} $$

Worked example: $y = (3x + 1)^2$ at $x = 1$. Split it into two machines: the inner one $u = 3x + 1$ (here $u = 4$, slope $\frac{d u}{d x} = 3$), and the outer one $y = u^2$ (slope $\frac{d y}{d u} = 2u = 8$). The chain rule gives $8 \times 3 = 24$. Check it by nudging: at $x = 1.001$, $u = 4.003$ and $y = 16.024009$, so $\frac{\Delta y}{\Delta x} = \frac{0.024009}{0.001} \approx 24.009$. It works.

> [!TIP]
> **💡 Analogy — Gear Ratios in a Gearbox**
> If the first gear turns the second gear 3 times for every turn, and the second turns the third 8 times for every turn, then one turn of the first gear spins the third gear `3 × 8 = 24` times. The chain rule is nothing more than multiplying gear ratios along the chain.

**Where you will meet it:** gradient descent uses derivatives to decide which way to adjust every weight (Chapter 3, Section 3.5), backpropagation is the chain rule applied layer by layer (Section 3.6), and Chapter 8 shows the remarkably simple derivative of Softmax combined with cross-entropy.

## 2.7 Your Math Toolkit at a Glance

| Tool | Formula | Everyday Picture | Where It Appears |
| :--- | :--- | :--- | :--- |
| **Linear function** | `y = a·x + b` | Taxi fare: per-km rate plus start fee | Neuron weighted sum (Ch. 3) |
| **Dot product** | `a·b = Σ a_i·b_i` | Supermarket receipt total | Neurons, attention, hardware (Ch. 3–7) |
| **Matrix × vector** | One dot product per row | A panel of judges scoring one contestant | Every layer (Ch. 3, 5, 10) |
| **Exponential & log** | `e^x`, `ln x`, `ln(a·b) = ln a + ln b` | Compound interest; stretching tiny odds | Sigmoid, Softmax, loss (Ch. 3, 6, 8) |
| **2D rotation** | `x' = x·cos θ - y·sin θ` | Turning a photo on the table | `RoPE` word order (Ch. 8, 10) |
| **Derivative & chain rule** | `dy/dx = (dy/du)·(du/dx)` | Sensitivity gauge; gear ratios | Gradient descent, backprop (Ch. 3, 8) |

> [!NOTE]
> **🔍 Under the Hood — The Whole Toolkit in Twelve Lines of Rust**
> Every tool in this chapter is a tiny function. The `slope` helper measures a derivative exactly the way we did by hand: nudge, measure, divide.
>
> ```rust
> fn line(a: f32, x: f32, b: f32) -> f32 { a * x + b }
> fn dot(a: &[f32], b: &[f32]) -> f32 {
>     a.iter().zip(b).map(|(p, q)| p * q).sum()
> }
> fn rotate(x: f32, y: f32, t: f32) -> (f32, f32) {
>     let (c, s) = (t.cos(), t.sin());
>     (x * c - y * s, x * s + y * c)
> }
> fn slope(f: fn(f32) -> f32, x: f32) -> f32 {
>     let h = 0.001;
>     (f(x + h) - f(x)) / h
> }
> ```
> `dot(&[2.0, -1.0, 3.0], &[4.0, 0.5, 1.0])` returns `10.5`, `rotate(3.0, 4.0, 0.5236)` returns about `(0.598, 4.964)`, and `slope(|x| x * x, 3.0)` returns about `6.0`—the same three answers you just worked out by hand.

With these six tools refreshed, you are ready for Chapter 3, where they snap together into the artificial neuron and the learning algorithm that trains it.
