# Capitolul 10: Ciclul 2 — Tensori în Rust Bare-Metal, Formatul `.klastai` și `AiActor`

## 10.1 Demistificarea cuvântului „Tensor”: de ce matricile trăiesc în RAM ca vectori 1D plați

Puțini termeni din informatica modernă sună mai intimidant decât **Tensor**. Dacă deschizi documentația unui framework academic de *deep learning*, ești întâmpinat imediat de abstracții `4D`, descriptori de pas (*strides*) și mii de linii de șabloane C++.

Dacă dăm la o parte vocabularul academic, un **tensor** nu este nimic altceva decât **un tabel ordonat de numere**:
- Un **tensor 0D** este un singur număr (`f32` sau `i8` — un *scalar*).
- Un **tensor 1D** este o listă de numere (`&[f32]` — un *vector*, cum sunt cele `64` de coordonate ale unui token).
- Un **tensor 2D** este un tabel cu `rows × cols` numere (o *matrice*, precum `W_q` de formă `[64, 64]`).

Acum să punem întrebarea esențială a unui programator de sisteme: **cum este stocat un tabel 2D de `rows × cols` numere în cipurile fizice de memorie RAM?**

Memoria RAM fizică nu are „rânduri” și „coloane” — hardware-ul este doar **un bulevard liniar 1D de adrese consecutive de octeți** (`0x0000`, `0x0001`, `0x0002`, ...). Începătorii veniți din limbaje de scripting sunt uneori tentați să reprezinte o matrice 2D în Rust sub forma `Vec<Vec<i8>>` (un vector de pointeri către alocări separate în memoria dinamică pentru fiecare rând). **Nu face niciodată asta într-un motor AI!** Un `Vec<Vec<i8>>` împrăștie rândurile aleatoriu prin `heap`, irosește `24 de octeți` de metadate pe fiecare rând pe arhitecturi de 64 de biți și încetinește procesorul prin **ratări de memorie cache (*cache misses*)** (*momente în care procesorul nu găsește următorul rând în memoria rapidă L1/L2 de pe pastilă și așteaptă sute de cicluri după cipul extern DRAM*) la fiecare salt între rânduri.

În schimb, motoarele profesionale de inferență — inclusiv `crates/klast-ai` — stochează fiecare matrice 2D de dimensiune `[rows, cols]` ca **o singură felie contiguă 1D (`&[i8]`) în ordine Row-Major (rând după rând)**:
- Rândul `0` ocupă pozițiile `0 .. cols`.
- Rândul `1` începe imediat după el, la `cols .. 2 * cols`.
- În general, elementul `(r, c)` se găsește la adresa aritmetică directă:

$$ \text{index}(r, c) = r \times \text{cols} + c $$

Iar extragerea întregului rând `r` pentru un produs scalar este o simplă referință fără copiere (`zero-copy`) și prietenoasă cu memoria cache L1/L2: `&data[r * cols .. (r + 1) * cols]`!

> [!TIP]
> **💡 Analogie — Numerotarea scaunelor dintr-o sală de cinema pe o singură bandă continuă**
> Imaginează-ți o mică sală cu `2` rânduri a câte `4` scaune (`8` locuri în total). În loc să construiești balcoane plutitoare separate legate prin punți suspendate (`Vec<Vec<i8>>`), așezi toate cele `8` scaune cap la cap pe un singur culoar continuu (`0..8`):
> - Locurile `0..4` formează **Rândul 0**.
> - Locurile `4..8` formează **Rândul 1**.
>
> Cauți Locul `c = 2` de pe Rândul `r = 1`? Mergi direct la scaunul `1 * 4 + 2 = 6`. Zero ocolișuri prin pointeri, zero memorie irosită, iar o unitate vectorială (`RVV 1.0`) poate citi întregul rând dintr-o singură rafală de memorie!

Privește în Figura 10.1 cum se îmbină tensorii 1D Row-Major, formatul binar `.klastai` (`KAI1`) și serviciul `AiActor` în Ciclul 2:

![Arhitectura Ciclului 2 — Tensori 1D Row-Major, Formatul .klastai (KAI1) și AiActor](../../assets/ai-manual/vec_ai_ch8_klastai_and_actor_ro.svg)
*Figura 10.1 — Stânga-sus: O matrice cuantizată 2D `[rows, cols]` aplatizată într-un singur vector contiguu 1D `i8`, însoțit de `rows` factori de scală `FP32`. Dreapta-sus: Antetul binar `KAI1` de 32 de octeți al fișierului `.klastai`, urmat de vectorii `RMSNorm`, blocurile `INT8` și vocabularul UTF-8. Jos: `AiActor` încarcă `/models/nano_mochi.klastai` prin `StorageActor` și transmite tokeni în felii cooperative `Message::AiStep` de câte 4 pași.*

## 10.2 În interiorul `ops.rs`: matematică cuantizată în `#![no_std]` pur

Deschide fișierul `crates/klast-ai/src/ops.rs`. Deoarece `klast-ai` rulează direct în nucleul `bare-metal` `klastOS` (`#![no_std]`, `#![forbid(unsafe_code)]`, zero crate-uri externe), nu depindem nici măcar de biblioteca C `libm`! Toate funcțiile matematice elementare (`sqrt_f32`, `exp_f32`, `ln_f32`, `sin_f32`, `cos_f32`) sunt scrise limpede în ~80 de linii de Rust sigur — de exemplu, `sqrt_f32` înjumătățește exponentul IEEE-754 pentru o estimare instantanee și execută patru **iterații Newton-Raphson de împărțire și mediere** (`g = 0.5 * (g + x / g)`, o rețetă clasică ce dublează numărul de cifre exacte la fiecare pas), atingând precizia completă pe 24 de biți a tipului `f32` (eroare `< 1e-7`)!

Peste aceste fundații, `ops.rs` construiește cele șase operații esențiale ale unui Nano-Transformer modern (în stil Llama / Qwen):

### 1. Produsul scalar `INT8` și înmulțirea matrice-vector (`matmul_q8`)
Fiecare matrice cuantizată este văzută prin structura `QuantizedTensor<'a>`, care împrumută `data: &'a [i8]` (`rows * cols` ponderi) și `scales: &'a [f32]` (`rows` factori de scală). Observă cum `matmul_q8` nu face **nicio alocare pe heap** în bucla critică, cuantizând vectorul de intrare `x` o singură dată în tamponul `x_q_scratch` primit de la apelant:

```rust
#[inline]
pub fn dot_product_i8_scalar(a: &[i8], b: &[i8]) -> i32 {
    assert_eq!(a.len(), b.len());
    let mut acc: i32 = 0;
    for (&x, &y) in a.iter().zip(b.iter()) {
        acc += (x as i32) * (y as i32);
    }
    acc
}

pub fn matmul_q8(
    out: &mut [f32],
    x: &[f32],
    x_q_scratch: &mut [i8],
    w: &QuantizedTensor<'_>,
) {
    let x_q = &mut x_q_scratch[..w.cols];
    let x_scale = quantize_slice_i8(x, x_q);
    if x_scale == 0.0 {
        out.fill(0.0);
        return;
    }

    for (r, out_slot) in out.iter_mut().enumerate() {
        let off = r * w.cols;
        let w_row = &w.data[off..off + w.cols];
        let acc = dot_product_i8_scalar(w_row, x_q);
        *out_slot = (acc as f32) * (w.scales[r] * x_scale);
    }
}
```

Numără cât de puțină virgulă mobilă rămâne aici: pe un rând întreg de `64` de coloane, **toate cele `64` de înmulțiri și adunări se execută în aritmetică întreagă `i32`**, urmate de **o singură rescalare `f32`** `(acc as f32) * (w.scales[r] * x_scale)` la capătul rândului! Iar în Ciclul 4, înlocuirea funcției `dot_product_i8_scalar` cu rutina vectorială `RVV 1.0` pe **Orange Pi RV2** accelerează instantaneu toate matricile din model!

### 2. Normalizarea `RMSNorm`, Activarea `SiLU` și Rotațiile Poziționale (`RoPE`)
În jurul operației `matmul_q8`, arhitectura Transformer folosește trei operații vectoriale suple:
- **`rmsnorm(out, x, weight, eps)` (*Normalizare prin Rădăcina Mediei Pătratice / Root-Mean-Square Layer Normalization*):** Pe măsură ce vectorul unui token trece prin zeci de înmulțiri matriciale, valorile lui ar putea exploda sau s-ar putea stinge spre zero. **`RMSNorm` funcționează ca un egalizator automat de volum audio** înaintea fiecărui strat: măsoară energia medie pătratică a vectorului, împarte fiecare coordonată la această energie (adăugând un prag minuscul de siguranță $\epsilon = 10^{-5}$ pentru a evita împărțirea la zero) și înmulțește fiecare canal cu un reglaj învățat $w_i$:
  $$\text{RMSNorm}(x)_i = \frac{x_i}{\sqrt{\frac{1}{D}\sum_{j=0}^{D-1} x_j^2 + \epsilon}} \cdot w_i$$
- **`silu(x)` (*Sigmoid Linear Unit*, `x / (1.0 + exp_f32(-x))`):** Varianta netedă a funcției `ReLU` din Capitolul 3, folosită în blocurile `SwiGLU` pentru o învățare mult mai fină la antrenare.
- **`rope(q, k, pos, head_dim)` (*Rotary Position Embeddings*):** Îți amintești din Capitolul 5 că produsul scalar `q · k` nu știe singur *ordinea cuvintelor* (`„câinele mușcă pisica”` vs. `„pisica mușcă câinele”`). În loc să adune constante fixe peste embeddings, **RoPE grupează coordonatele vecine `(v[2i], v[2i+1])` ca limbile unor ceasuri 2D** și le rotește cu unghiul $\theta = \text{pos} \cdot 10000^{-2i / d_{\text{head}}}$:

```rust
let v0 = head[c0];
let v1 = head[c1];
head[c0] = v0 * cos_a - v1 * sin_a;
head[c1] = v0 * sin_a + v1 * cos_a;
```

Deoarece rotirea a două ace de ceasornic cu unghiurile `pos_q` și `pos_k` lasă între ele exact diferența **`(pos_q - pos_k)`**, produsul scalar de atenție `q · k` **ajunge să depindă natural doar de distanța relativă dintre cele două cuvinte** — o proprietate geometrică verificată direct în testul unitar `rope_preserves_vector_norms_and_encodes_relative_position` din `ops.rs`!

## 10.3 Inspectarea antetului `.klastai` (`KAI1`) octet cu octet prin `hexdump` și `ai info`

Formatele comerciale ascund adesea ponderile în spatele unor arbori JSON sau Protobuf greu de citit. Pentru `klastOS` (`crates/klast-ai/src/format.rs`), am proiectat formatul **`.klastai` (`KAI1` v1)** pornind de la o regulă didactică simplă: **orice cititor trebuie să poată descifra întreaga arhitectură a modelului direct din două linii de `hexdump`!**

Fiecare fișier `.klastai` începe cu un **antet fix de 32 de octeți (`0x20` octeți) în ordine `little-endian` (`LE`)** (*„little-endian” înseamnă că întregii pe mai mulți octeți își păstrează octetul cel mai puțin semnificativ la prima adresă din memorie — ordinea nativă pe ARM, x86 și RISC-V — iar octeții **`magic`** reprezintă o semnătură de 4 octeți la începutul fișierului, precum `%PDF` sau `\x89PNG`, care identifică instantaneu formatul*):

| Offset | Mărime | Tip | Câmp | Valoare Demo (`/models/nano_mochi.klastai`) |
| :--- | :--- | :--- | :--- | :--- |
| `0x00..0x04` | `4 B` | `[u8; 4]` | `magic` | `b"KAI1"` (`4b 41 49 31`) |
| `0x04..0x08` | `4 B` | `u32 LE` | `version` | `1` (`01 00 00 00`) |
| `0x08..0x0C` | `4 B` | `u32 LE` | `vocab_size` | `96` (`60 00 00 00`, deoarece `0x60 = 96`) |
| `0x0C..0x10` | `4 B` | `u32 LE` | `dim` | `64` (`40 00 00 00`, deoarece `0x40 = 64`) |
| `0x10..0x14` | `4 B` | `u32 LE` | `hidden_dim` | `128` (`80 00 00 00`, deoarece `0x80 = 128`) |
| `0x14..0x18` | `4 B` | `u32 LE` | `n_layers` | `2` (`02 00 00 00`) |
| `0x18..0x1C` | `4 B` | `u32 LE` | `n_heads` | `4` (`04 00 00 00` $\rightarrow$ `head_dim = 16`) |
| `0x1C..0x20` | `4 B` | `u32 LE` | `seq_len` | `128` (`80 00 00 00`) |

Pornește `klastOS` și rulează comanda `hexdump /models/nano_mochi.klastai 32`:

```txt
klastos> hexdump /models/nano_mochi.klastai 32
[hexdump: 94560 total bytes; showing 32 B]
0000: 4b 41 49 31 01 00 00 00 60 00 00 00 40 00 00 00  KAI1....`...@...
0010: 80 00 00 00 02 00 00 00 04 00 00 00 80 00 00 00  ................
```

Privește cele două rânduri — **zero magie ascunsă!** În reprezentare *little-endian* (octetul cel mai puțin semnificativ primul), `60 00 00 00` înseamnă `0x00000060 = 96` (`vocab_size`), `40 00 00 00` este `0x40 = 64` (`dim`), `80 00 00 00` este `0x80 = 128` (`hidden_dim`), urmate de `02` (`2` straturi), `04` (`4` capete de atenție) și `80` (`128` fereastră maximă de context)!

Rulează acum `ai info /models/nano_mochi.klastai` pentru a vedea cum `AiActor` încarcă fișierul asincron prin `StorageActor`, validează toți tensorii și afișează harta completă a offset-urilor din fișier:

```txt
klastos> ai info /models/nano_mochi.klastai
KlastAI Binary Model Inspector (.klastai / magic: b"KAI1" v1):
  File Path        : /models/nano_mochi.klastai
  File Size        : 94560 B (92.3 KiB)  vs  353536 B FP32 (3.73x smaller)
  Architecture     : Nano-Transformer (RMSNorm + RoPE + MHA + SwiGLU)
  Dimensions       : vocab_size=96 | dim=64 | hidden_dim=128
  Attention & Ctx  : n_layers=2 | n_heads=4 (head_dim=16) | seq_len=128
  Parameters       : 88384 total (88064 INT8 weights + 320 FP32 RMSNorm)
  Quantization     : Symmetric INT8 + 1248 per-row FP32 scales (4992 B)
  Vocabulary       : 96 decoded UTF-8 tokens
  OFFSET      TENSOR               SHAPE        SCALES(FP32)  WEIGHTS(INT8)
  -------------------------------------------------------------------------
  0x00000000  <KAI1 header>        [32 B]                0 B            0 B
  0x00000020  layer0.rms_att       [64]                256 B            0 B
  0x00000120  layer0.rms_ffn       [64]                256 B            0 B
  0x00000220  layer1.rms_att       [64]                256 B            0 B
  0x00000320  layer1.rms_ffn       [64]                256 B            0 B
  0x00000420  rms_final            [64]                256 B            0 B
  0x00000520  token_embedding      [96, 64]            384 B         6144 B
  0x00001ea0  layer0.wq            [64, 64]            256 B         4096 B
  ...
```

> [!NOTE]
> **🔍 Sub capotă — De ce `#![forbid(unsafe_code)]` citește octeți Little-Endian în loc de `transmute`**
> Programele în C obișnuiesc să încarce fișierele binare convertind direct un pointer de octeți la `(const float*)(buf + offset)`. Pe arhitecturile pe `32 de biți` precum **`ARMv6` (Raspberry Pi Zero)** sau pe profiluri RISC-V stricte, regulile de **aliniere în memorie** cer ca fiecare `f32` de 4 octeți să înceapă la o adresă divizibilă cu `4` — **citirea unui `f32` nealiniat declanșează instantaneu o excepție hardware fatală (*Data Abort*)!** În plus, `unsafe { core::mem::transmute }` pe date citite de pe un card SD corupt poate produce comportament nedefinit.
>
> În `crates/klast-ai/src/format.rs`, funcția `KlastAiModel::from_bytes` verifică mai întâi lungimea exactă (`bytes.len() >= header.min_file_bytes()`) și reconstruiește fiecare număr prin `f32::from_le_bytes([b0, b1, b2, b3])` — **100% imună la erori de aliniere, diferențe de ordine a octeților (*endianness*) sau fișiere trunchiate, cu zero blocuri `unsafe` în întregul crate!**

## 10.4 Transmiterea cooperativă în flux (*Streaming*): cum păstrează `AiActor` interfața `KlastWM` la `40 FPS`

Amintește-ți regula fundamentală a arhitecturii `klastOS` din Volumul II: **nucleul este un microkernel cooperativ bazat exclusiv pe schimbul de mesaje între actori izolați, fără întreruperi preemptive de fire de execuție** (*spre deosebire de sistemele desktop unde un cronometru hardware întrerupe forțat programele la mijlocul unei funcții, actorii cooperativi execută un pas scurt și cedează politicos procesorul în puncte clare*). Fiecare subsistem — `CompositorActor` (`KlastWM`), `ShellActor`, `StorageActor`, `NetActor`, `GpioActor` și acum **`AiActor`** (`crates/services/src/ai.rs`) — procesează câte un mesaj în `Actor::handle(&mut self, msg, ctx)` și cedează imediat controlul planificatorului `Scheduler`.

Ce s-ar întâmpla dacă `AiActor` ar calcula `500` de tokeni într-o singură buclă blocantă `for _ in 0..500` fără să iasă din `handle`?
1. `CompositorActor` nu ar mai putea desena cadre la `40 FPS` până la terminarea celor `500` de tokeni — înghețând comutarea ferestrelor (`Ctrl+T`) și ceasul din bara de sus!
2. `ShellActor` nu ar mai putea citi tastatura sau portul serial — deci **`Ctrl+C` nu ar putea opri niciodată o generare lungă**!
3. Trimiterea a `500` de mesaje dintr-un foc ar umple **coada `FIFO`** limitată (`256` de sloturi, *First-In, First-Out* — mesaje servite strict în ordinea sosirii, ca la un ghișeu cu bonuri de ordine) din cutia de mesaje (*inbox*) a actorului `ShellActor`!

Cum rezolvă `AiActor` elegant toate cele trei probleme? Prin **felii cooperative auto-planificate (`Message::AiStep`) cu control de contrapresiune (*backpressure*)** (*„contrapresiunea” înseamnă amânarea producerii de noi bucăți pentru o tură ori de câte ori cutia de mesaje a destinatarului este aproape plină — exact ca un barista care așteaptă câteva secunde când tejgheaua de livrare nu mai are loc pentru cești noi*):

```rust
fn step_active_job(&mut self, ctx: &mut Context<'_>) {
    let Some(mut job) = self.active_job.take() else {
        return;
    };

    // 1. Backpressure: păstrăm loc în inbox-ul ShellActor
    if ctx.available_inbox_slots(job.reply_to) < 3 {
        job.stalled_on_inbox = true;
        self.active_job = Some(job);
        return;
    }

    // 2. Generăm o felie scurtă (4 caractere/tokeni)
    let count = job.remaining.min(4).max(1);
    let mut chunk = String::with_capacity(8);
    for _ in 0..count {
        let next = self.sample_step(&mut job);
        chunk.push(next);
    }
    job.remaining -= count;

    // 3. Trimitem fragmentul imediat către ShellActor
    let _ = ctx.send(
        job.reply_to,
        Message::AiResponse(AiEvent::StreamChunk {
            text: chunk,
        }),
    );

    // 4. Cedăm procesorul și programăm felia următoare!
    if job.remaining == 0 {
        self.finish_job(job, ctx);
    } else {
        let _ = ctx.send(ctx.self_id(), Message::AiStep);
        self.active_job = Some(job);
    }
}
```

Urmărește dansul cooperativ din panoul inferior al Figurii 10.1 atunci când rulezi `ai bigram --len 200 Mochi` și apeși `Ctrl+T` sau `Ctrl+C` chiar în timpul generării:
1. `AiActor` calculează doar **`4` pași** (`< 0.1 ms`), trimite un `StreamChunk` către `ShellActor`, pune `Message::AiStep` la *coada* propriului inbox și iese imediat din `handle`.
2. În turele imediat următoare ale planificatorului, `ShellActor` afișează noile caractere pe ecran, iar `CompositorActor` randează fereastra impecabil la `40 FPS` — poți apăsa `Ctrl+T` în timp ce textul curge pe ecran și vei vedea `KlastWM` comutând instantaneu între Tiling și Monocle!
3. Iar dacă apeși **`Ctrl+C` (`0x03`)**, `ShellActor` trimite `AiCmd::Cancel`. Deoarece `Message::is_urgent_control()` marchează `AiCmd::Cancel` drept semnal urgent, planificatorul îl inserează direct în **fruntea** cozii lui `AiActor` (înaintea lui `Message::AiStep`), oprind generarea în următoarea fracțiune de milisecundă și readucând promptul `klastos>`!

Având acum motorul matematic cuantizat `#![no_std]` (`ops.rs`), încărcătorul binar `.klastai` (`format.rs`) și arhitectura cooperativă `AiActor` verificate și testate pe bare-metal, toată infrastructura este pregătită pentru asamblarea buclei complete Nano-Transformer cu Self-Attention în Ciclul 3!
