# AI Demistificat: Construirea unui Nano-Transformer de la Zero pe klastOS și Orange Pi RV2

**Partea a II-a: Construirea Nano-Transformer-ului pe klastOS**

---

### De la modele mentale clare la cod Rust `#![no_std]` bare-metal

În Partea I (Capitolele 1–8), am înlocuit mitul „magiei” AI cu șase piese limpezi — bucla autoregresivă, neuronul artificial, încorporările vectoriale (*Embeddings*), auto-atenția cauzală (*Self-Attention*), cuantizarea `INT8` și produsele scalare vectoriale RISC-V (`RVV 1.0`) — plus trusa matematică din spatele lor. Acum **construim motorul complet de inferență de la zero în Rust `#![no_std]` fără dependențe** (`crates/klast-ai`), rulând direct în **klastOS**, în patru cicluri incrementale:

- **Ciclul 1 (Capitolul 9):** Un predictor **Bigram (Markov) pe caractere** în ~100 de linii (`bigram.rs`) pentru vocabular, scoruri logaritmice și zarul `Softmax` — fără rețele neuronale.
- **Ciclul 2 (Capitolul 10):** Primitive matematice `INT8` 1D (`ops.rs`), formatul binar **`.klastai` (`KAI1`)** inspectabil cu **`hexdump`** (*afișare hexazecimală pe octeți*) și serviciul cooperativ **`AiActor`** (`KlastWM` fluid la `40 FPS`).
- **Ciclul 3 (Capitolul 11):** Arhitectura completă **Nano-Transformer** (`transformer.rs`) cu `KV-Cache` și **`SwiGLU`** (*rețea pe două ramuri cu poartă*), antrenarea pe laptop (`tools/train_nano/`) și aplicațiile **Mochi Storyteller** (`ai story`) și **KlastScript Helper** (`ai code` + `Ctrl+Space` în `KlastEdit`).
- **Ciclul 4 (Capitolul 12):** Portarea `klastOS` pe RISC-V 64 (`OpenSBI` + `U-Boot` — firmware și încărcător deschis — cu ieșire HDMI **`simplefb`**) și accelerarea **`RVV 1.0` pe `256 biți`** de **`6,41×`** (`> 2.100 tok/s` în `ai bench`)!

# Capitolul 9: Ciclul 1 — Zaruri cu Memorie (Modelul Bigram pe Caractere)

## 9.1 De ce începem fără o rețea neuronală?

Dacă întrebi un inginer cu experiență în sisteme AI cum începe construcția unui motor nou de modele de limbaj, vei auzi o regulă de aur surprinzătoare: **nu începe niciodată în prima zi direct cu o rețea neuronală adâncă.**

De ce? Pentru că jumătate dintr-un motor LLM funcțional nu are nimic de-a face cu straturile ascunse sau matricile de atenție! Înainte ca vreun neuron artificial să calculeze ceva, sistemul tău are deja nevoie de:
1. Un **codificator și decodificator de vocabular** (`char` $\leftrightarrow$ ID numeric `0 .. V-1`).
2. Un **generator de scoruri** care produce `V` valori brute (**logits**) pentru pasul următor.
3. Un **eșantionator categorial cu Temperatură + Softmax** (*care extrage o opțiune discretă proporțional cu procentul ei*) alimentat de un **generator pseudo-aleatoriu determinist** (`PRNG`, `XorShift64` — *o formulă rapidă pe biți care produce aceeași secvență repetabilă de aruncări pornind de la o valoare-sămânță dată*).
4. O **buclă autoregresivă** care trimite caracterele în flux către terminal, cedând cooperativ procesorul sistemului de operare.

Dacă asamblăm toate aceste patru piese folosind mai întâi un simplu **tabel de numărare a frecvențelor** — cunoscut încă din experimentele lui Andrei Markov din 1913 drept **Lanț Markov de Ordinul I** (*un proces al cărui pas următor depinde **exclusiv** de starea prezentă, fără nicio memorie a drumului parcurs — ca un pion pe o tablă de joc a cărui mutare depinde doar de pătrățelul pe care stă acum*), iar în procesarea limbajului drept **Model Bigram** (*din latinescul `bi-` = două + grecescul `-gram` = literă scrisă: o pereche de două simboluri alăturate*) — obținem un generator de text complet funcțional în aproximativ **100 de linii de Rust `#![no_std]`**! Mai mult, observând *unde* strălucește un model Bigram și *unde* se împiedică comic, vei înțelege intuitiv și definitiv de ce a trebuit inventată Auto-Atenția (*Self-Attention*, Capitolul 5).

> [!TIP]
> **💡 Analogie — Ghicirea următoarei litere printr-o gaură de cheie din carton**
> Imaginează-ți că plimbi un carton cu o **decupare cât o singură literă** peste pagina unei cărți. Nu ai voie să vezi propoziția, paragraful și nici măcar începutul cuvântului curent — vezi **exclusiv singura literă aflată chiar acum în fereastra cartonului**:
> - Dacă prin decupaj vezi litera **`'q'`**, într-un text englezesc poți paria `99%` că urmează **`'u'`**.
> - Dacă vezi **`'M'`** într-un manual `klastOS`, litera **`'o'`** (din `"Mochi"`) este favorita detașată!
> - Dacă vezi **`'o'`**, mai multe continuări plauzibile intră în cursă: `'c'` (`"Mochi"`), `'n'` (`"on"`), `'t'` (`"boots"`) sau `'o'` (`"boots"`).
>
> Un model Bigram nu este altceva decât un carnețel cu frecvențele istorice exacte pentru fiecare literă văzută prin gaura cheii, combinat cu un zar măsluit cu `96` de fețe!

## 9.2 Numărarea perechilor de caractere: de la text la o matrice `96 × 96`

Pentru a păstra Ciclul 1 suplu și fără dependențe în `crates/klast-ai/src/bigram.rs`, definim un **alfabet ASCII tipăribil compact de 96 de simboluri** (`BIGRAM_VOCAB_SIZE = 96`):
- Indexul **`0`** reprezintă trecerea la linie nouă (`'\n'`).
- Indecșii **`1 ..= 95`** reprezintă cele `95` de caractere ASCII vizibile de la spațiu (`' '`, `0x20`) până la tildă (`'~'`, `0x7E`).

```rust
pub const BIGRAM_VOCAB_SIZE: usize = 96;

#[inline]
pub const fn encode_ascii(ch: char) -> usize {
    match ch {
        '\n' => 0,
        ' '..='~' => (ch as usize) - (' ' as usize) + 1,
        _ => 1, // Tab sau non-ASCII -> spațiu (' ')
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

Cum decurge „antrenarea” pe micul nostru corpus încorporat `DEFAULT_CORPUS` (`"Mochi boots klastOS on bare metal..."`)? Zero derivate și zero propagare înapoi a erorii — **o singură parcurgere liniară `O(N)`** (*citirea textului de `N` caractere o singură dată de la cap la coadă*) cu o fereastră glisantă de două caractere `(prev, next)` care incrementează celula `counts[prev][next]` într-un tabel `96 × 96` de contoare `u16`!

Privește cum acel tabel `96 × 96` se transformă direct în predicții controlate prin temperatură:

![Ciclul 1 Predictor Bigram — Tabelul Frecvențelor și Zarul Markov cu 1 Caracter](../../assets/ai-manual/vec_ai_ch7_bigram_matrix_ro.svg)
*Figura 9.1 — Stânga: O secțiune `6 × 6` din matricea noastră `96 × 96` (`18 KiB`) de frecvențe ale perechilor de caractere numărate în `DEFAULT_CORPUS`. Dreapta: Pornind de la caracterul curent `prev = 'o'`, funcția `sample_next` citește rândul `'o'`, transformă aparițiile în scoruri `ln(count)`, împarte la temperatura `T`, aplică `Softmax` și aruncă zarul `XorShift64` alegând `'c'` (`"Moc..."`).*

Hai să verificăm pe hârtie rândul evidențiat `prev = 'o'` din Figura 9.1:
1. În corpusul demonstrativ, litera `'o'` este urmată de `'c'` de `5` ori (`"Mochi"`), de `'n'` de `3` ori (`"on"`), de `'t'` de `2` ori (`"boots"`) și de `'o'` o dată (`"boots"`).
2. De ce trimitem în `Softmax` **logaritmul natural** **`logit = ln(count)`** (*operația inversă ridicării la putere $e^x$, care răspunde la întrebarea „la ce putere trebuie ridicat $e \approx 2.718$ pentru a obține `count`?”*) în loc să trimitem numărul brut `count`? Amintește-ți din Capitolul 6 că `Softmax` ridică baza $e$ la puterea fiecărui scor ($e^{\text{logit}}$)! Deoarece $e^{\ln(\text{count})} = \text{count}$, alegerea `logit[i] = ln(count[i])` garantează matematic că **la `Temperatura = 1.0`, Softmax reconstituie exact proporțiile reale din text**:
   - `'c'`: $5 / (5 + 3 + 2 + 1) = 5 / 11 \approx \mathbf{45.5\%}$
   - `'n'`: $3 / 11 \approx \mathbf{27.3\%}$
   - `'t'`: $2 / 11 \approx \mathbf{18.2\%}$
   - `'o'`: $1 / 11 \approx \mathbf{9.1\%}$
3. Când coborâm `T` spre `0.0`, distribuția se ascute spre cea mai frecventă continuare (`'c'`); când urcăm `T` peste `1.0`, barele se nivelează, permițând explorarea ramurilor mai rare!

> [!NOTE]
> **🔍 Sub capotă — De ce alocăm tabelul de `18 KiB` în `Box<...>` pe Heap și nu pe Stivă?**
> Observă tipul câmpului `counts` din `crates/klast-ai/src/bigram.rs`:
> ```rust
> pub struct BigramModel {
>     counts: Box<[[u16; 96]; 96]>,
>     total_pairs: u32,
> }
> ```
> O matrice `96 × 96` de întregi `u16` (`2 octeți`) ocupă `96 × 96 × 2 = 18.432 octeți` (`18 KiB`). Programele își împart memoria RAM de lucru în două regiuni: **stiva de apeluri (*call stack*)** (*un spațiu mic și rapid pentru variabilele locale temporare ale funcțiilor*) și **memoria dinamică (*heap*)** (*un depozit mare partajat pentru structuri `Box` și `Vec` cu viață lungă*). Pe un microkernel `bare-metal` precum **klastOS** — unde nucleul rulează pe o stivă fixă compactă și mută actorii în sloturi `ActorSlot` — copierea prin valoare a `18 KiB` pe stiva apelurilor ar irosi inutil spațiul de execuție!
>
> Alocând `vec![[0u16; 96]; 96].into_boxed_slice()`, toți cei `18 KiB` stau ordonat în memoria dinamică (*heap*) de `16 MiB` a nucleului (`KERNEL_HEAP`), în timp ce structura `BigramModel` de pe stivă are doar **16 octeți** (un pointer + un contor `u32`)!

## 9.3 Parcurgerea codului `bigram.rs` linie cu linie

Să citim miezul modulului `crates/klast-ai/src/bigram.rs` — antrenarea tabelului într-o singură trecere (folosind **`saturating_add(1)`**, adunare cu plafonare care se oprește în siguranță la limita maximă `65.535` a unui `u16`, ca acul vitezometrului la capăt de scală, în loc să se dea peste cap înapoi la `0`) și eșantionarea următorului caracter:

```rust
impl BigramModel {
    /// Construiește tabelul 96x96 într-o trecere O(N).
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

Remarcă detaliul de siguranță `saturating_add(1)`: chiar dacă am antrena modelul pe un roman întreg în care perechea `"e "` apare de peste `65.535` de ori, contorul `u16` rămâne plafonat în siguranță la `65.535`, fără riscul de *integer overflow* înapoi la `0`!

Acum privește funcția `sample_next`, care primește ultimul caracter `prev`, blochează tranzițiile inexistente (`cnt == 0`) la `-1.0e9` (pentru a nu genera niciodată simboluri parazite precum `'~'` sau `'@'`) și apelează `sample_from_logits`:

```rust
    /// Extrage următorul caracter din rândul `prev`.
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
            // Caracter necunoscut în prompt -> spațiu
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

În interiorul funcției `softmax`, orice intrare lăsată la `-1.0e9` devine $e^{-10^9 - \text{max}} = \mathbf{0.0}$ — deci perechile neîntâlnite în corpus primesc **probabilitate strict zero**, în timp ce continuările reale concurează proporțional cu `ln(cnt) / temperature`!

## 9.4 Comanda `ai bigram` live în `klastOS` și zidul memoriei de 1 caracter

Pornește `klastOS` (în QEMU sau pe placă) și testează Ciclul 1 direct din linia de comandă cu utilitarul `ai bigram`:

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

Oprește-te o clipă și observă două lucruri fascinante:
1. **Zero rețele neuronale, dar apar cuvinte și expresii coerente!** Simpla numărare a perechilor adiacente de caractere, urmată de zarul `Softmax`, surprinde deja silabele, spațiile, majusculele după `\n` și expresiile uzuale!
2. **De ce Ciclul 1 se lovește de un zid:** Pentru că `sample_next` privește **un singur caracter în urmă (`prev`)**, în clipa în care ajunge la spațiul de după `"Mochi "`, modelul **uită complet că subiectul propoziției era `"Mochi"`**! După `' '`, orice cuvânt care a urmat vreodată unui spațiu în corpus devine eligibil, amestecând comic începutul unei propoziții cu finalul alteia.

Și de ce nu putem rezolva problema numărând pur și simplu secvențe de `10` caractere (`10-gram`) sau `32` de caractere (`32-gram`)?
Un calcul rapid ne arată explozia combinatorială:
- Tabel `2-gram`: $96^2 = \mathbf{9.216}$ celule (`18 KiB`).
- Tabel `4-gram`: $96^4 = \mathbf{84.934.656}$ celule (`162 MiB` — depășește deja memoria multor plăci embedded!).
- Tabel `32-gram`: $96^{32} \approx \mathbf{2,7 \times 10^{63}}$ celule — **mai multe intrări decât atomii din întregul Sistem Solar!**

Tabelele brute de frecvențe explodează exponențial ($V^N$). Ca să putem privi simultan `128` sau `4.096` de tokeni în urmă în doar `~300 KB` de RAM bare-metal, **trebuie** să înlocuim tabelele exponențiale cu **Tensori continui 1D/2D**, **înmulțiri matriceale cuantizate `INT8`** și **Self-Attention**. În Capitolul 10 (Ciclul 2), vom construi exact acest motor matematic și formatul binar `.klastai`!
