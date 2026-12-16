# Capitolul 11: Ciclul 3 — Construirea Nano-Transformer-ului Complet Cuantizat

## 11.1 Asamblarea întregii mașinării în Rust `#![no_std]` (`transformer.rs`)

Oprește-te o clipă și privește bancul de lucru din fața noastră. În Ciclul 1 (`bigram.rs`), am construit bucla autoregresivă exterioară și am văzut de ce un tabel cu memorie de un singur caracter se lovește de un zid combinatorial. În Ciclul 2 (`ops.rs`, `format.rs` și `AiActor`), am făurit fiecare piesă individuală a unui model modern de limbaj: înmulțirea matrice-vector `INT8` pe vectori 1D (`matmul_q8`), `RMSNorm`, `SiLU`, rotațiile poziționale `RoPE`, containerul binar `.klastai` (`KAI1`) și streamingul cooperativ prin `Message::AiStep`.

Acum, în `crates/klast-ai/src/transformer.rs`, **îmbinăm toate aceste piese într-un Nano-Transformer complet în stil Llama** — folosind **încorporări legate** (*Tied Embeddings* — reutilizarea tabelului de intrare pe post de tabelă finală de scoruri, fără a mai stoca o a doua matrice duplicat) și blocuri **`SwiGLU`** (*Swish-Gated Linear Unit*, o rețea cu alimentare înainte pe două ramuri cu poartă de control, detaliată în Secțiunea 11.2) — și descoperim că întreaga parcurgere înainte (`forward_token`) încape în **douăzeci de linii limpezi de Rust `#![no_std]`**!

```rust
pub fn forward_token<'a>(
    model: &KlastAiModel,
    state: &'a mut NanoRunState,
    token_id: usize,
    pos: usize,
) -> &'a mut [f32] {
    let n_heads = model.header.n_heads as usize;
    let seq_len = model.header.seq_len as usize;

    // 1. Coordonatele tokenului (Capitolul 4)
    embed_token(model, token_id, &mut state.x);

    // 2. N straturi Attention + SwiGLU (Cap. 3 și 5)
    for (l_idx, layer) in model.layers.iter().enumerate() {
        causal_self_attention_step(
            l_idx, layer, pos, n_heads, seq_len, state,
        );
        swiglu_ffn_step(layer, state);
    }

    // 3. RMSNorm final + Logits legate (Capitolul 6)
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

Urmărește fiecare linie din `forward_token` în paralel cu Figura 11.1:

![Ciclul 3 — Parcurgerea Completă Nano-Transformer Cuantizat și Aplicațiile Bare-Metal](../../assets/ai-manual/vec_ai_ch9_nano_transformer_ro.svg)
*Figura 11.1 — Stânga: Un pas `forward_token(token_id, pos)` fără nicio alocare pe heap, curgând de-a lungul fluxului rezidual de `128` de coordonate (`embed_token` $\rightarrow$ `4 × [Causal Attention cu RoPE & KV-Cache + SwiGLU FFN]` $\rightarrow$ `RMSNorm` + `logits[192]`). Dreapta: Antrenarea pe laptop cu `tools/train_nano/train.py` exportă modele `.klastai` `INT8` de `394 KiB` care alimentează `ai story`, `ai code` și `Ctrl+Space` în `KlastEdit`.*

Observă două decizii esențiale de inginerie de sisteme chiar din primele linii ale fișierului `transformer.rs`:
1. **Zero alocări în memoria dinamică (*Heap*) la fiecare token (`NanoRunState`):** Înainte de a genera primul token, `NanoGenerator::new` alocă toți vectorii de lucru (`x`, `xb`, `xb2`, `hb`, `hb2`, `q`, `k`, `v`, `att`, `logits`, `q_scratch`) și memoria `KV-Cache` **o singură dată** în structura `NanoRunState`. În timpul generării, `forward_token` nu execută **niciun apel `malloc` sau `free`**, eliminând complet **fragmentarea memoriei dinamice** (*golurile fărâmițate lăsate în RAM de mii de alocări și eliberări mărunte*) pe `bare-metal` în `klastOS`!
2. **Încorporări Legate Intrare-Ieșire (*Tied Embeddings*):** Privește Pasul 3 din `forward_token` — în loc să stocăm o a doua matrice de clasificare `[vocab_size, dim]` la finalul fișierului, comparăm vectorul final normalizat `state.xb` direct cu rândurile din `model.token_embedding`! Deoarece conceptele înrudite locuiesc deja aproape pe *Harta Înțelesurilor* (Capitolul 4), reutilizarea tabelului `token_embedding` ca tabelă de marcaj economisește `24–64 KiB` de RAM și accelerează învățarea modelelor compacte.

> [!TIP]
> **💡 Analogie — Fluxul Rezidual (`x += xb2`) ca o Tablă Albă pe Bandă Rulantă**
> Observă cum fiecare bloc de Atenție și fiecare bloc SwiGLU se încheie cu **`state.x[i] += state.xb2[i]`** (*adunând* corecția peste `state.x`, în loc să suprascrie `state.x`).
>
> Imaginează-ți un mesaj transmis printr-un șir de `8` persoane:
> - Fără conexiuni reziduale, fiecare persoană șterge biletul anterior și îl rescrie din memorie (*jocul „Telefonul fără fir”* — până la stratul 8, cuvântul inițial s-ar pierde!).
> - Cu un **Flux Rezidual**, o singură tablă albă (`state.x`) alunecă pe o bandă rulantă. Stratul 0 citește coordonatele cuvântului și lipește o notiță (`+xb2`: *„precedat de adjectivul `glowing`”*). Stratul 1 citește ambele informații și adaugă `+„subiectul este `Mochi`”`. Fiecare strat îmbogățește tabla comună fără să șteargă faptele deja descoperite!

## 11.2 În interiorul `KV-Cache`, Măștii Cauzale și blocului `SwiGLU`

Hai să deschidem cele două funcții-motor din fiecare strat Transformer al fișierului `crates/klast-ai/src/transformer.rs`:

### 1. Multi-Head Causal Self-Attention cu `KV-Cache`
De ce este **`KV-Cache`** indispensabil pe hardware embedded? Să presupunem că am generat deja `40` de tokeni și îl calculăm pe al `41`-lea. Fără cache, Stratul `l` ar trebui să reînmulțească `wq`, `wk` și `wv` pentru toți cei `40` de tokeni anteriori de la capăt — transformând generarea unei povești de lungime `S` într-un efort pătratic $O(S^2)$!

Deoarece Transformer-ul nostru este **cauzal** (tokenul `5` a avut voie să privească doar pozițiile `0..=5`, deci vectorii săi rotiți `Key` și `Value` *nu se schimbă niciodată* când apare tokenul `40`!), calculăm `k` și `v` pentru poziția `pos` **o singură dată** și îi salvăm direct în `state.key_cache` și `state.value_cache`:

```rust
// 1. Normalizare, proiecții Q/K/V în INT8 și RoPE
rmsnorm(&mut state.xb, &state.x, &layer.rms_att, 1e-5);
matmul_q8(&mut state.q, &state.xb, &mut state.q_scratch,
          &layer.wq.as_view());
matmul_q8(&mut state.k, &state.xb, &mut state.q_scratch,
          &layer.wk.as_view());
matmul_q8(&mut state.v, &state.xb, &mut state.q_scratch,
          &layer.wv.as_view());
rope(&mut state.q, &mut state.k, pos, head_dim);

// 2. Salvăm K și V în slotul KV-Cache (layer, pos)
let base = layer_idx * seq_len * dim;
let slot = base + pos * dim;
state.key_cache[slot..slot + dim]
    .copy_from_slice(&state.k);
state.value_cache[slot..slot + dim]
    .copy_from_slice(&state.v);
```

Acum privește cât de curat se realizează **Mascarea Cauzală** (triunghiul `×` din dreapta-sus din Capitolul 5) în timpul inferenței — nu alocăm nicio matrice $S \times S$ și nu adunăm $-\infty$! Simpla buclă **`for t in 0..=pos`** garantează prin construcție că reflectorul `h` nu privește niciodată în viitor dincolo de `pos`:

```rust
let scale = 1.0 / sqrt_f32(head_dim as f32);
for h in 0..n_heads {
    let h_off = h * head_dim;
    let q_h = &state.q[h_off..h_off + head_dim];

    // Reflector cauzal: scorăm DOAR pașii t in 0..=pos!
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

    // Combinăm vectorii Value 0..=pos ponderați cu att[t]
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

Câtă memorie RAM ocupă întregul `KV-Cache` pentru un model cu `4` straturi, `dim = 128` și `seq_len = 96`?
`2 tabele (K + V) × 4 straturi × 96 tokeni × 128 float-uri × 4 B = 393.216 octeți` (**`384 KiB`**) — mai puțin de `2,5%` din `heap`-ul de `16 MiB` al nucleului `klastOS`! Iar dacă o poveste lungă atinge limita `pos == seq_len`, `NanoGenerator::next_token` glisează automat fereastra prin **re-preîncărcare** (*re-prefill* — parcurgerea rapidă a tokenilor recenți existenți pentru a popula sloturi proaspete în `KV-Cache` înainte de a continua generarea) peste ultimii `seq_len / 2` tokeni, păstrând unghiurile `RoPE` `100%` exacte oricât de lungă ar fi generarea.

### 2. Rețeaua cu Alimentare Înainte cu Poartă `SwiGLU`
După ce Auto-Atenția (*Self-Attention*) a adunat contextul din cuvintele anterioare pe tabla comună (`state.x += wo * xb`), `swiglu_ffn_step` procesează tokenul curent printr-o rețea **`SwiGLU`** (*Swish-Gated Linear Unit* — combinația dintre curba netedă `Swish`/`SiLU` și o *unitate liniară cu poartă*). Spre deosebire de un strat ascuns clasic cu o singură ramură, `SwiGLU` împarte calculul în două ramuri paralele — **Ramura de Conținut (`w3`)** și **Ramura Poartă (`w1`)**, trecută prin `SiLU`, care înmulțește element cu element valorile pentru a lăsa să treacă trăsăturile relevante și a le stinge pe cele irelevante:

```rust
rmsnorm(&mut state.xb, &state.x, &layer.rms_ffn, 1e-5);
matmul_q8(&mut state.hb, &state.xb, &mut state.q_scratch,
          &layer.w1.as_view()); // Ramura Poartă (Gate)
matmul_q8(&mut state.hb2, &state.xb, &mut state.q_scratch,
          &layer.w3.as_view()); // Ramura Conținut (Up)

for i in 0..hidden_dim {
    state.hb[i] = silu(state.hb[i]) * state.hb2[i];
}

matmul_q8(&mut state.xb2, &state.hb, &mut state.q_scratch,
          &layer.w2.as_view()); // Reproiecție la dim
for i in 0..dim {
    state.x[i] += state.xb2[i];
}
```

Poți privi ramura `w1` trecută prin `silu` ca pe un **variator inteligent de lumină** care decide *ce* trăsături din `w3` trebuie activate în acel moment (de exemplu, deschizând neuronii de *„corp de buclă KlastScript”* imediat după `while i < times do` și stingând neuronii de *„basm cu licurici”*!).

> [!NOTE]
> **🔍 Sub capotă — Pre-tokenizarea BPE pe granițe de cuvânt (Capcana spațiului final!)**
> Atunci când construiești un tokenizator BPE în `tools/train_nano/train.py`, apare o capcană subtilă: dacă lași algoritmul BPE să lipească literele de spațiul de după cuvânt, cuvintele frecvente din corpus devin tokeni precum **`"glowing "`** (cu spațiul lipit la coadă!).
>
> Ce se întâmplă la inferență când utilizatorul tastează `ai story "Mochi found a glowing"` — *fără* spațiu la final? Tokenizatorul greedy nu poate potrivi `"glowing "`, așa că sparge `"glowing"` în bucăți (`"gl" + "ow" + "ing"`) pe care modelul **nu le-a văzut niciodată în această formă la antrenare**!
>
> Exact ca `GPT-2` și `tiktoken`, `train.py` aplică **pre-tokenizare pe categorii lexicale**: BPE unește doar litere/identificatori între ele (`"Mochi"`, `"glowing"`, `"gpio_write"`) și spații de indentare între ele (`"    "`), păstrând punctuația (`"("`, `"."`) separată. Astfel, `"Mochi found a glowing"` se codifică identic indiferent dacă urmează sau nu un spațiu, iar `encode_prompt` în `#![no_std]` Rust are nevoie doar de o scanare greedy de 20 de linii!

## 11.3 Antrenarea propriilor modele `.klastai` pe laptop (`tools/train_nano/`)

Cum transformăm un fișier text cu povești sau cod `KlastScript` într-un model cuantizat `.klastai` de `~394 KiB`? Deschide `tools/train_nano/train.py`!

Am proiectat `train.py` cu **două motoare automate de antrenare**, astfel încât să funcționeze instantaneu pe orice laptop — chiar și complet offline, fără `pip` sau placă grafică dedicată:
- **Motorul PyTorch (`--backend torch`):** Selectat automat dacă `import torch` este instalat (`CUDA`, Apple `MPS` sau `CPU`), rulând o clasă clară `NanoModel(nn.Module)` cu optimizatorul **`AdamW`** (*Adaptive Moment Estimation with Weight Decay* — varianta modernă standard a coborârii pe gradient care oferă fiecărei ponderi inerție netezită și pas adaptiv propriu) și **plafonarea gradientului (*gradient clipping*)** (*limitarea salturilor bruște de eroare*).
- **Motorul Nativ C99 / BLAS fără dependențe (`--backend c`):** Dacă PyTorch nu este instalat, `train.py` compilează automat `tools/train_nano/c_trainer.c` (`cc -O3 -ffast-math`, apelând rutinele **`BLAS`** — *Basic Linear Algebra Subprograms*, biblioteci de algebră liniară optimizate pentru procesor — din Apple `Accelerate` pe macOS sau bucle C99 portabile pe Linux/BSD) și antrenează un Nano-Transformer cu `4` straturi, `dim = 128`, `n_heads = 4` (`386.176` parametri) până la **`loss < 0.06` în mai puțin de `7 secunde`**!

Rulează `train.py --preset all` pe calculatorul gazdă pentru a antrena și cuantiza ambele modele preinstalate în `klastOS`:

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

Vrei să-ți antrenezi propriul model `.klastai` pe notițele, poeziile sau scripturile tale și să-l incluzi pe cardul `sd.img`? Ai nevoie de doar două comenzi:

```bash
$ python3 tools/train_nano/train.py \
    --dataset textul_meu.txt \
    --out models/modelul_meu.klastai \
    --steps 1000
$ python3 tools/mkfat32.py sd.img --firmware-dir firmware
```

Deoarece `tools/mkfat32.py` copiază automat orice fișier `.klastai` din `./models/` în directorul `/models/` de pe imaginea FAT32, poți porni imediat `klastOS` și îl poți testa cu `ai run /models/modelul_meu.klastai "Promptul tau"`!

## 11.4 Mochi Storyteller și KlastScript Helper în acțiune pe `klastOS`

Ambele modele Nano-Transformer cu `4` straturi sunt preinstalate pe imaginea SD `klastOS` (`/models/mochi_stories.klastai` și `/models/klastscript_helper.klastai`). Hai să le vedem la lucru!

### 1. Mochi Storyteller (`ai story`)
În terminalul `klastos>`, lansează comanda `ai story` cu un început de poveste:

```txt
klastos> ai story "Mochi found a glowing"
[AiActor Nano-Transformer | /models/mochi_stories.klastai | L=4 D=128 V=192]
Mochi found a glowing lantern under the old oak tree beside the workshop.
Inside the glass globe danced a tiny blue spark that hummed a gentle tune
whenever Mochi purred.
[AiActor: 56 tokens generated across 61 cooperative slices in 42.180 ms]
```

Compară această scenă fluentă cu modelul Bigram pe un singur caracter din Ciclul 1! De-a lungul a `56` de tokeni generați, cele `4` capete de Self-Attention rețin fără efort `"glowing lantern"`, leagă `"Inside the glass globe"` de felinarul menționat cu `14` cuvinte mai devreme și păstrează firul narativ coerent — totul în doar `394 KiB` de ponderi `INT8`!

### 2. KlastScript Helper (`ai code` și `Ctrl+Space` în editorul `KlastEdit`)
Ai nevoie de un asistent offline pentru sintaxa `KlastScript` (`GPIO`, `OLED` sau geometrie 2D)? Rulează `ai code` direct în consolă:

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

Și mai spectaculos, deschide editorul grafic **`KlastEdit`** într-o fereastră `KlastWM`:
1. Tastează `edit /my_blink.ks` la promptul `klastos>`.
2. Apasă **`i`** pentru a intra în modul `INSERT` și scrie `func blink` (sau `func show_oled_card` ori `func draw_rings`).
3. Apasă **`Ctrl+Space`** (sau comanda `:ai` din modul Normal)!
4. `KlastEditActor` trimite liniile dinaintea cursorului către `AiActor` (`echo_prompt: false, stop_at_block_end: true`). Token cu token, `AiActor` inserează corpul indentat al funcției `KlastScript` direct la cursorul activ și se oprește automat după `end` — păstrând modelul `klastscript_helper.klastai` în memoria cache RAM a lui `AiActor`, astfel încât următoarele sugestii `Ctrl+Space` pornesc instantaneu, **cu zero timp de așteptare după cardul SD**!
5. Salvează cu `:wq` și rulează imediat programul generat cu `run /my_blink.ks`!
