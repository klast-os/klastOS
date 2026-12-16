# Chapter 5: The Heart of the Transformer — Self-Attention

## 5.1 Why Static Coordinates Aren't Enough: The Context Puzzle

At the end of Chapter 4, every token in our prompt was translated into a `64`-coordinate vector on the Map of Meaning. That is a huge leap forward—but by itself, a static lookup table has a glaring blind spot: **in real language, words constantly change their meaning depending on neighboring words.**

Read these two almost identical sentences closely:

1. `"Mochi wired the LED, and it glowed."`
2. `"Mochi wired the LED, and he smiled."`

Or compare two even trickier twin sentences using the *exact same* pronoun **`"it"`**:

- `"Mochi dropped the LED on the concrete floor because it was slippery."` (*`"it"` = Mochi's paw / the floor / the LED?*)
- `"Mochi wired the LED and it..."` $\rightarrow$ What comes next? **`"glowed"`** (because `"it"` refers to **`"LED"`**!).

When `"it"` first exits the Chapter 4 Embedding Table, its coordinates are `100%` generic: `[singular, inanimate pronoun, neutral, ...]`. It has **no idea** whether it stands for an LED, a resistor, a file on a FAT32 SD card, or a TCP packet! Even normal nouns face the same ambiguity: `"apple"` next to `"orchard"` is a fruit, whereas `"apple"` next to `"silicon"` is a microprocessor company; `"run"` inside `"morning run"` is cardio exercise, whereas `"run"` inside `"klastos> run blink.ks"` launches `ScriptActor`!

Before 2017, sequential neural networks—such as **RNNs** (*Recurrent Neural Networks*) and **LSTMs** (*Long Short-Term Memory* networks), which read text strictly one word after another—tried to pass context forward like a game of broken telephone, and promptly forgot the beginning of long paragraphs. In 2017, the landmark paper *"Attention Is All You Need"* introduced **Self-Attention**: a mechanism that lets **every token look directly backward across all previous tokens simultaneously**, shine a targeted spotlight on whichever earlier words resolve its ambiguity, and absorb their meaning directly into its own vector!

## 5.2 Demystifying `Query`, `Key`, and `Value`

Almost every tutorial on Transformers suddenly drops three mysterious variable names onto the page—**`Query` (`Q`)**, **`Key` (`K`)**, and **`Value` (`V`)**—accompanied by dense matrix notation. Let's demystify them once and for all, because the underlying idea is something you do effortlessly in every human conversation.

When Self-Attention runs on a sequence of tokens, **every token generates three small vectors** from its current coordinates:

1. **The `Query` (`Q`)** — *"What am I searching for right now?"*
   Think of `Q` as a **search request** broadcast backward into the sentence. For the pronoun **`"it"`** in `"Mochi wired the LED and it"`, its `Query` asks: *"I am an inanimate singular pronoun looking for the concrete object that was just acted upon!"*
2. **The `Key` (`K`)** — *"What label do I advertise on my name badge?"*
   Think of `K` as the **index tag or name badge** each earlier token holds up so incoming Queries can check if there is a match. Token `#3` (**`"LED"`**) holds up a `Key` advertising: *"I am a singular inanimate electronic object (specifically, a light-emitting diode)!"* Meanwhile, **`"the"`** holds up *"definite article"*, and **`"Mochi"`** holds up *"animate mascot / subject"*.
3. **The `Value` (`V`)** — *"What actual meaning payload do I share if you pick me?"*
   Once `"it"` sees that its `Query` strongly matches `"LED"`'s `Key`, `"LED"` doesn't hand over its name badge—it hands over its **`Value`** vector: *"Here are my actual semantic traits: `[electronic component, emits light, glows when powered, 3.3V GPIO]`!"*

> [!TIP]
> **💡 Analogy — A Spotlight Conversation at a Maker-Club Party**
> Imagine standing in a lively electronics club room where six people have each spoken one word of a sentence in order. You are person `#5`, holding the word **`"it"`**, and everyone turns to you expecting you to help predict the next word.
>
> You sweep a **flashlight (`Query`)** backward across the room asking, *"Who am I referring to?"*
> - Every earlier speaker wears a **reflective badge (`Key`)** describing their grammatical role.
> - Your beam barely glints off `"the"` (`2%`) and `"and"` (`2%`), catches a modest reflection off `"wired"` (`16%`) and `"Mochi"` (`9%`), and **blazes brightly (`68%`) off `"LED"`'s badge**!
> - Now every speaker whispers their **notes (`Value`)** to you at a volume proportional to how brightly their badge lit up. Because `"LED"` is coming through at `68%` volume, your own mental representation of `"it"` transforms into **"it (specifically: the wired LED)"**—making it effortless to predict **`"glowed"`** next!

## 5.3 Walking Through Self-Attention Step by Step

Let's watch both the **Spotlight View** and the **Attention-Weight Matrix** side by side on our six-token example `["Mochi", "wired", "the", "LED", "and", "it"]`:

![Self-Attention — Resolving Context via Query/Key Spotlights & Causal Mask](../../assets/ai-manual/vec_ai_ch4_attention_matrix_en.svg)
*Figure 5.1 — Left: Token `"it"` projects a `Query` backward, matching `"LED"`'s `Key` with weight `0.68` (`68%`). Right: The full `6 × 6` Causal Attention-Weight Matrix. Every row sums to `1.00`, while upper-right cells (`×`) are masked out so no token can peek into the future.*

Every single row of Figure 5.1's matrix is computed using **four straightforward arithmetic steps**:

### Step 1: Project Each Token into `Q`, `K`, and `V`
Each token's `64`-number embedding vector is multiplied by three small learned weight tables (`W_q`, `W_k`, `W_v`) to extract its `Query`, `Key`, and `Value` vectors. Why three separate projections instead of comparing raw embeddings directly? Because *what a word searches for* (`Q`) is completely different from *what it offers to others* (`K` and `V`): `"it"` is a pronoun, yet it is searching for a *noun* (`"LED"`), not for another `"it"`!

### Step 2: Score Every `Query` Against Earlier `Keys`
To check how well token `i`'s `Query` matches token `j`'s `Key`, we compute a simple compatibility meter called the **dot product**: multiply matching sliders pair-by-pair and add them up (for example, `[2, 3] · [4, 1] = 2×4 + 3×1 = 11`—an operation we will supercharge in hardware in Chapter 7). We then divide gently by $\sqrt{d_k}$—where $d_k$ is the number of coordinates in one `Key` vector (here $d_k = 16$, so $\sqrt{16} = 4$)—so wider vectors don't produce overly extreme scores:

$$ \text{score}(q_i, k_j) = \frac{q_i \cdot k_j}{\sqrt{d_k}} $$

When two vectors point in the same direction (positive sliders align with positive sliders), their dot product is **large and positive** (`"it"` $\leftrightarrow$ `"LED"` = `+3.1`). When they are unrelated or opposite, the score is near zero or negative (`"it"` $\leftrightarrow$ `"the"` = `-0.4`).

### Step 3: Apply the Causal Mask & Turn Scores into Percentages
Look at the gray **`×`** cells in the upper-right triangle of Figure 5.1. Why isn't token `#1` (`"wired"`) allowed to look forward at token `#3` (`"LED"`)?

Because during next-token prediction, **the future hasn't been written yet!** If token `#1` could peek ahead at token `#3` during training, it wouldn't learn to predict—it would simply cheat by copying the answer key! Setting all future cells (`j > i`) to $-\infty$ before running **Softmax** (*"soft maximum"* — a smooth scaling formula, opened in Chapter 6, that turns raw positive or negative scores into `0.00 .. 1.00` percentages summing to `1.00` across each row) guarantees `0.00` weight on every future token. Because cause must always precede effect in time, this lower-triangular rule is called **Causal Self-Attention**.

### Step 4: Blend the `Values` & Add Back to the Residual Stream
Finally, token `#5` (`"it"`) computes a weighted average of all visible `Value` vectors using its row of percentages:

```text
context("it") = 0.09 * V("Mochi") + 0.16 * V("wired") + 0.02 * V("the")
              + 0.68 * V("LED")   + 0.02 * V("and")   + 0.03 * V("it")
```

Notice what happens next: we **add** `context("it")` directly onto `"it"`'s original vector (`x = x + context`). Engineers call this highway a **Residual Connection**: instead of erasing the fact that token `#5` was originally the pronoun `"it"`, it *enriches* `"it"` with `"LED"` and `"wired"` right on top!

## 5.4 Multi-Head Attention & the Feed-Forward "Thinking Pause"

In real sentences, a single word often needs to ask **more than one question at the same time**. Consider the line of code or prose: `"When Mochi pressed the red button, it toggled the LED."`

- One question `"toggled"` wants to ask is: *"Who performed the action?"* (`-> "it" -> "button"`).
- A second question is: *"What tense is this clause written in?"* (`-> "pressed"` = past tense).
- A third question (in KlastScript code) might be: *"Which `while` or `if` block am I indented inside?"*

If we only had **one** spotlight, averaging all three answers together would blur their coordinates into mud. Instead, a Transformer splits its `64` coordinates into **`4` parallel `16`-coordinate mini-spotlights** called **Attention Heads** (**Multi-Head Attention**):

| Head # | Example Specialization Learned Automatically During Training |
| :--- | :--- |
| **Head 0** | **Pronoun & Subject Resolution** (linking `"it"` $\rightarrow$ `"LED"`, `"he"` $\rightarrow$ `"Mochi"`). |
| **Head 1** | **Local Grammar & Adjectives** (binding `"220-ohm"` + `"red"` $\rightarrow$ `"resistor"` / `"LED"`). |
| **Head 2** | **Verb Tense & Delimiter Matching** (matching opening `"("` or `"if"` with closing `")"` or `"end"`). |
| **Head 3** | **Previous-Token Bigram Flow** (keeping smooth local phrase rhythm from the immediately preceding word). |

Once all `4` heads concatenate their `16`-number results back into a single `64`-number context-enriched vector, the Transformer block finishes with a second crucial sub-layer: the **Feed-Forward Network (FFN)** (also called an **MLP** — *Multi-Layer Perceptron*, meaning a two-layer stack of Chapter 3 Perceptrons).

- **Self-Attention** is where tokens **communicate** across positions (*gathering clues from neighbors*).
- **The Feed-Forward Network** is where each token **thinks privately** about the clues it just gathered—using a 2-layer stack of **Chapter 3's artificial neurons and `SiLU`/`ReLU` activation bends** to recall facts stored in its weights (for example, recognizing `[electronic component + LED + powered] => [likely verbs: glowed, blinked, lit]`).

Stack **4** of these `(Multi-Head Self-Attention + Feed-Forward)` blocks one on top of another (or **80** of them in a 70B model!), and initial isolated word coordinates progressively refine into a crystal-clear portrait of what must come next.

> [!NOTE]
> **🔍 Under the Hood — The `KV Cache`: Why Embedded Engines Don't Re-Read the Whole Prompt**
> Look back at Figure 5.1's causal triangle. Because earlier tokens can **never** look forward at newer tokens, the `Key` and `Value` vectors for `"Mochi"`, `"wired"`, `"the"`, and `"LED"` **never change** when `"and"` or `"it"` arrives later!
>
> Recomputing `K` and `V` for all 100 previous tokens on step 101 would waste `99%` of our CPU cycles. Instead, every practical inference engine—including our bare-metal `klastOS` runner—allocates a small fast memory scratchpad (a **cache**) called a **`KV Cache`** (*Key-Value Cache*):
>
> ```rust
> // Static KV Cache for 4 layers, 256 max context tokens, 64 INT8 dims = 128 KiB total!
> pub struct KvCache {
>     pub k: [[[i8; 64]; 256]; 4],
>     pub v: [[[i8; 64]; 256]; 4],
> }
> ```
> At step `pos`, we compute `Q`, `K`, and `V` **only for the single newest token**, store `K` and `V` into `cache.k[layer][pos]` and `cache.v[layer][pos]`, and sweep our `Query` spotlight across `0..=pos` in the cache! Without a `KV Cache`, total work grows **quadratically** (*`10×` longer text costing `100×` more math*); with a `KV Cache`, each new token takes one tiny, predictable slice of time on a `$15–$35` embedded board.
