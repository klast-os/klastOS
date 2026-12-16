# Chapter 4: From Text to Coordinates (Tokenization & Embeddings)

## 4.1 Silicon Doesn't Speak Human Languages — It Only Multiplies Numbers

Before our Nano-Transformer can predict `"LED"` after `"Mochi blinked the"`, we immediately hit a fundamental hardware wall: **CPUs have no instruction for multiplying words.** An ARM or RISC-V processor core only knows how to load **integers** (*whole numbers like `42` or `-7`*) and **floating-point numbers** (*numbers with a movable decimal point like `-0.47`*) into registers, add them, and multiply them.

"Wait," a systems programmer might reply, "aren't strings *already* numbers in memory? In UTF-8 / ASCII, `'M'` is byte `77`, `'o'` is `111`, `'c'` is `99`!"

Yes—and that brings us to a crucial insight. **ASCII codes were designed for alphabetical sorting on 1960s teletypes, not for meaning.** Look at what happens if you treat raw ASCII or dictionary alphabetical numbers as mathematical values:

- In ASCII, `"cat"` (`[99, 97, 116]`) looks almost identical to `"car"` (`[99, 97, 114]`) and `"bat"` (`[98, 97, 116]`), yet completely unrelated to `"kitten"` or `"dog"`.
- Even worse, arithmetic on raw IDs is nonsensical: `ID("cat") + ID("small")` does not land anywhere near `ID("kitten")`.

To let pure arithmetic discover relationships between ideas, a Transformer passes incoming text through a two-stage translation airlock:
1. **Tokenization** chops raw characters into compact, reusable vocabulary building blocks called **tokens**, assigning each unique piece an integer **Token ID** (`0 .. V-1`).
2. **An Embedding Table** uses each Token ID to look up a row of geometric coordinates (**a vector** — *simply an ordered list of numbers, like `[x, y]` coordinates on a city map or an array `[f32; 64]` in Rust*). Just as *embedding* a fossil in amber fixes it at a concrete 3D position inside a clear block, an **embedding** places every abstract token onto a multi-dimensional **"Map of Meaning"** where similar concepts literally live in the same neighborhood!

## 4.2 Tokenization: Cutting Text into Subword Puzzle Pieces

How big should a "token" be? Designers have tried three main strategies, and comparing them reveals why modern LLMs split words in such an intriguing way:

| Tokenization Strategy | Vocabulary Size (`V`) | How `"unplugging resistors"` Splits | Pros & Embedded Trade-Offs |
| :--- | :--- | :--- | :--- |
| **1. Whole Words** | `100,000`–`500,000+` | `["unplugging", "resistors"]` | Short sequences, **but** huge memory table; any new typo, variable name, or inflected word falls back to a blind `<UNK>` (*unknown*) token! |
| **2. Raw Characters / Bytes** | `96`–`256` | `["u","n","p","l","u","g", ...]` (`20` tokens) | Tiny `16 KB` lookup table, **zero** unknown words ever, ideal for ultra-tiny experiments—**but** sequences become `4×` longer, forcing Self-Attention to work harder. |
| **3. Subwords (BPE)** | `512`–`4,096` *(nano)* / `32k`–`128k` *(giant)* | `["un", "plug", "ging", " resist", "ors"]` (`5` tokens) | **The Goldilocks sweet spot:** common words (`" the"`, `"LED"`, `"while"`) stay `1` token, while rare words assemble cleanly from familiar roots, prefixes, and suffixes! |

### How Byte-Pair Encoding (BPE) Learns Vocabulary Pieces Automatically

Nobody sits down with an English or Romanian dictionary to hand-craft subword rules. Instead, an algorithm called **Byte-Pair Encoding (BPE)** builds the vocabulary automatically from raw text using a simple compression game:

1. Start with the `256` single bytes (individual characters like `'e'`, `'s'`, `'t'`, `' '`).
2. Scan the training **corpus** (*the collection of sample texts fed into the trainer*) and count which **adjacent pair of tokens** appears most frequently side by side (for example, `' '` + `'t'` = `" t"` appears `42,000` times).
3. Mint a brand-new token ID (`#256 = " t"`), merge every `' '` + `'t'` in the text, and repeat!
4. Next tick, `" t"` + `'h'` + `'e'` merges into `" the"` (`#257`), `'i'` + `'n'` + `'g'` merges into `"ing"` (`#258`), and `'L'` + `'E'` + `'D'` merges into `"LED"` (`#259`).

Stop after `512` or `2,048` merges for an embedded Nano-Transformer (or `100,000` merges for a cloud LLM), and you get a remarkably resilient vocabulary: frequent words occupy **1 token**, while a brand-new identifier like `GpioActor` splits gracefully into `["Gpio", "Actor"]` without ever crashing on an unknown word!

> [!TIP]
> **💡 Analogy — Pre-Glued Statues vs. Sand Grains vs. Standard LEGO Bricks**
> - **Whole-word tokenization** is like buying pre-glued plastic statues: fast to place on a table, until you need a purple spaceship and your toy box doesn't have one (`<UNK>`!).
> - **Character tokenization** is like building everything out of individual grains of sand: you can sculpt anything, but even a small castle takes ten thousand pieces.
> - **Subword (BPE) tokenization** is a classic box of **LEGO bricks**: ready-made wheels and cockpit canopies for things you build every day, plus small `1×2` plates so you can still snap together any new invention imaginable.

Notice one quirk every developer hits when inspecting LLM tokens: **leading spaces are glued onto the front of words** (e.g., `" LED"` is a single token, distinct from `"LED"` at the start of a line). Gluing the space onto the word avoids wasting `20%` of the model's context window on standalone space tokens!

## 4.3 Why Token IDs Are Coat-Check Tickets, Not Coordinates

Once our tokenizer chops `"Mochi wired the LED"` into integer Token IDs—say `[14, 203, 5, 61]`—why can't we feed `[14, 203, 5, 61]` straight into neural-network equations?

Because a Token ID is just a **coat-check ticket number**. If you hand your winter coat to a theater attendant and receive plastic tag `#61`, while your friend hands over a heavy umbrella and gets tag `#62`, that does *not* mean a coat plus `1` equals an umbrella, nor that tag `#30` is "half a coat"! There is no meaningful "between" along a single 1D ID line: you cannot place `"cat"` near `"dog"`, *and* `"cat"` near `"Mochi"`, *and* `"Mochi"` near `"klastOS"`, without trapping unrelated words in the middle.

To escape a single crowded line, we give every token **multiple coordinates**—turning a 1D ticket number into a location on a rich map!

## 4.4 The Embedding Table: Placing Words on a "Map of Meaning"

Suppose we give every token in our vocabulary just **two coordinates** `(x, y)` so we can draw the result flat on a printed page. During training, whenever two words appear in interchangeable roles across thousands of sentences—like *"pet the **cat**"*, *"pet the **dog**"*, *"greet **Mochi**"*, or *"solder the **LED**"*, *"solder the **resistor**"*, *"connect the **wire**"*—the training nudges pull their coordinates closer together so the rest of the network can handle them similarly!

Look at the 2D **"Map of Meaning"** that emerges automatically after training:

![The 2D Map of Meaning — How Embeddings Place Similar Concepts Together](../../assets/ai-manual/vec_ai_ch3_map_of_meaning_en.svg)
*Figure 4.1 — Left: The Embedding Table maps each integer Token ID (`#14`, `#19`, `#61`, `#93`) to a row vector of coordinates. Right: Projected onto a 2D "Map of Meaning", related concepts automatically form tight geographic neighborhoods—`cat / dog / Mochi`, `LED / resistor / wire`, and `run / print / while`.*

Pause for a moment and appreciate what Figure 4.1 accomplishes:

- **Neighborhood 1 (Pets & Companions):** `cat`, `dog`, and `Mochi` cluster tightly in the upper-right region. If the model learns a rule that applies to playful companions, that rule automatically generalizes across the whole cluster.
- **Neighborhood 2 (Breadboard Electronics):** `LED`, `resistor`, and `wire` live close together in the upper-left hardware district—far away from `cat`, because you never limit current through a cat with a `220 Ω` resistor!
- **Neighborhood 3 (Code & Control Flow):** Programming verbs and keywords like `run`, `print`, and `while` form their own tight island in the lower logic region.

> [!TIP]
> **💡 Analogy — Supermarket Aisles vs. Barcode Serial Numbers**
> Every product in a grocery store has a 13-digit barcode (`5941234...`), which is just an arbitrary ID like a Token ID. Nobody arranges a supermarket numerically by barcode—otherwise olive oil would sit next to AA batteries and laundry soap!
>
> Instead, a store manager lays products out in **physical `(Aisle, Shelf)` coordinates**: espresso beans sit right beside tea and filters; bread sits beside butter and jam. An **Embedding Table** is the neural network's store layout: it converts a meaningless barcode (`Token ID #61`) into physical `(Aisle, Shelf, Height, ...)` coordinates where neighbors share real-world purpose.

## 4.5 Why 64 or 4,096 Dimensions? (Sliders, Not Sci-Fi Hyperspace!)

Hearing that our Nano-Transformer uses **`64`-dimensional embeddings** (`d = 64`), or that a 7B LLM uses **`4,096`-dimensional embeddings**, often makes people picture mind-bending science-fiction geometry.

Forget trying to visualize a 64-dimensional cube! In software engineering, a `64`-number vector is nothing more than a **character sheet with 64 attribute sliders** (each running from `-1.0` to `+1.0`), just like an RPG game character or a JSON product filter:

| Token | Slider 0 (`Living?`) | Slider 1 (`Electronics?`) | Slider 2 (`Code Keyword?`) | Slider 3 (`Emits Light?`) | ... (`Sliders 4..63`) |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **`Mochi`** | `+0.88` | `+0.15` | `-0.60` | `-0.10` | `...` |
| **`cat`** | `+0.94` | `-0.85` | `-0.78` | `-0.40` | `...` |
| **`LED`** | `-0.91` | `+0.95` | `-0.35` | **`+0.92`** | `...` |
| **`resistor`** | `-0.93` | `+0.94` | `-0.42` | `-0.80` | `...` |
| **`while`** | `-0.89` | `-0.40` | **`+0.96`** | `-0.75` | `...` |

*(In a real trained model, nobody labels Slider 1 `"Electronics?"` by hand—training invents its own 64 blended trait sliders automatically, but the intuition is identical!)*

Look at **`LED`** and **`resistor`** in that table: they match closely on Slider 0 (`not living`) and Slider 1 (`electronics`), so the network knows both belong on a breadboard—yet Slider 3 (`Emits Light?`: `+0.92` vs. `-0.80`) still lets the network distinguish *which* component glows when current flows! More dimensions (`64` vs. `4,096`) simply give each token more trait sliders to capture subtler shades of grammar, tone, and technical detail.

### Adding Word Order: Positional Coordinates

There is one last detail before our coordinates enter Chapter 5. Look at these two sentences:
- `"Mochi chased the dog"`
- `"The dog chased Mochi"`

Both sentences contain the **exact same four tokens**! Unlike a human reading left to right, a Transformer looks at all input tokens in parallel—so without extra help, those two sentences would look like an identical bag of words.

To preserve word order, the Transformer mixes a **Positional Stamp** into every token's coordinate vector based on its slot index (`pos = 0, 1, 2, ...`)—either by adding a learned `position_embedding[pos]` vector, or (in modern Llama/Nano architectures) by gently rotating pairs of coordinate sliders by an angle proportional to `pos` (**RoPE** — *Rotary Positional Embeddings*). Now `"Mochi at slot 0"` and `"Mochi at slot 3"` carry unmistakably distinct coordinates!

> [!NOTE]
> **🔍 Under the Hood — Embedding Lookup Costs Zero Multiplications in RAM**
> Academic textbooks often write an embedding lookup as multiplying a giant **"one-hot vector"** `[0, 0, ..., 1, ..., 0]` (*a list of all zeros except a single `1` marking the active token's slot*) by a **matrix** $E$ (*a 2D rectangular table of rows and columns*). In real systems code, **nobody ever executes that multiplication!**
>
> In `klastOS`, an Embedding Table of `V = 512` tokens with `d = 64` **`INT8` (`i8`)** coordinates (*compact signed 8-bit integers `-128..127`, whose quantization trick we unlock in Chapter 6*) is a flat, contiguous `32,768`-byte (`32 KB`) array in memory (`[i8; 512 * 64]`). Turning Token ID `#61` (`"LED"`) into its 64 coordinates is a single **zero-copy slice** (*borrowing a direct read-only window into existing RAM without copying a single byte*) taking **nanoseconds**:
>
> ```rust
> pub const VOCAB_SIZE: usize = 512;
> pub const DIM: usize = 64; // 512 * 64 * 1 byte = 32 KiB total!
>
> pub fn embed_token(embed_table: &[i8], token_id: u16) -> &[i8] {
>     let start = (token_id as usize) * DIM;
>     &embed_table[start .. start + DIM]
> }
> ```
> Our raw text string is now an ordered sequence of `64`-number coordinate vectors. Still, each vector only knows its *dictionary* meaning in isolation. In **Chapter 5**, we will see how **Self-Attention** lets these vectors talk to one another to unlock the full meaning of a sentence!
