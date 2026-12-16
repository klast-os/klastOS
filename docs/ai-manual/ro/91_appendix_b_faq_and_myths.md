# Anexa B: Întrebări Frecvente și Top 10 Mituri despre AI

Pentru că modelele lingvistice comerciale sunt folosite de obicei printr-o fereastră web conectată la servere ascunse cu zeci de gigaocteți de ponderi, discuțiile populare despre AI sunt pline de mituri și confuzii. Acum că am construit **propriul nostru Nano-Transformer de `~394 KiB` (`386.176` parametri) de la zero** în Rust `#![no_std]` (`crates/klast-ai`) și l-am rulat direct pe hardware bare-metal, putem verifica cele mai răspândite zece mituri despre AI direct cu octeții și registrele pe masă!

---

## Mitul 1: „Modelul stochează o bază de date cu propoziții din care copiază și lipește răspunsuri?”

- **Răspunsul pe scurt:** **Nu.** În interiorul unui fișier `.klastai` nu există nicio propoziție, niciun paragraf și nicio funcție `KlastScript` salvată ca text.
- **Dovada pe modelul nostru:** Rulează `ai info /models/mochi_stories.klastai` și `hexdump /models/mochi_stories.klastai 64` în consola `klastOS`. Din totalul de `403.247` octeți (`393,8 KiB`):
  - `32 B` reprezintă antetul binar `b"KAI1"`,
  - `4.608 B` sunt vectorii float de echilibrare `RMSNorm`,
  - `397.824 B` sunt matricile de numere întregi `INT8` (`-127..+127`) și factorii lor de scală `FP32`, iar
  - doar ultimii `~783 B` conțin cele `192` de piese individuale de vocabular BPE (`"Mochi"`, `"ing"`, `"gpio_"`).
  Fiecare poveste sau funcție de cod este reconstruită matematic pe loc, câte un singur token la fiecare pas, din cele `385.024` de ponderi ajustate la antrenare!

## Mitul 2: „Cum poate un model de ~394 KB să scrie cod KlastScript coerent? Nu ai nevoie de miliarde de parametri?”

- **Răspunsul pe scurt:** **Miliardele de parametri sunt necesare pentru a memora o enciclopedie universală a lumii — nu pentru a stăpâni gramatica și structura unui domeniu bine definit.**
- **Dovada pe modelul nostru:** Un model cloud de 70 de miliarde de parametri își consumă peste 95% din capacitatea blocurilor `SwiGLU` memorând fapte istorice în 80 de limbi, legislație și cultură generală. Când antrenezi un Transformer cu `4` straturi și `dim = 128` (`klastscript_helper.klastai`, `393,9 KiB`) exclusiv pe cod `KlastScript` curat (`tools/train_nano/datasets/klastscript_corpus.txt`), toți cei `386.176` de parametri se specializează pe indentare, perechile `func ... end` și apelurile hardware (`gpio_mode`, `oled_text`, `geo_circle`) — oferind completare offline instantanee prin `Ctrl+Space` în `KlastEdit`!

## Mitul 3: „Ai întotdeauna nevoie de o placă video GPU uriașă (sau de un NPU proprietar) pentru a rula AI?”

- **Răspunsul pe scurt:** **Nu.** O rețea neuronală are nevoie doar de produse scalare rapide (`sum(w[i] * x[i])`) aproape de memorie — iar unitățile vectoriale din procesoarele moderne fac asta excelent pentru modele compacte cuantizate.
- **Dovada pe modelul nostru:** Pe placa **Orange Pi RV2** (`SpacemiT K1`) și în `make run-riscv64`, nucleul `dot_product_i8_rvv` folosește instrucțiunile deschise **RISC-V Vector (`RVV 1.0`) pe 256 de biți** (`vle8.v`, `vwmacc.vv`, `vredsum.vs`) integrate direct în nucleele CPU. Comanda `ai bench` arată o accelerare de **`6,41×`**, de la `329,9 tok/s` (`Scalar Rust`) la **`2.115,8 tok/s`** (`472.649` cicluri/token) — fără placă video dedicată, fără latențe de copiere PCIe și fără drivere NPU închise.

## Mitul 4: „Un model AI continuă să învețe și să își modifice creierul în timp ce vorbești cu el?”

- **Răspunsul pe scurt:** **Nu.** În timpul inferenței, absolut toate ponderile rețelei neuronale sunt **100% înghețate și nemodificabile (*read-only*)**.
- **Dovada pe modelul nostru:** Privește semnătura funcției `forward_token` din `crates/klast-ai/src/transformer.rs`: modelul `model: &KlastAiModel` este transmis printr-o referință Rust imutabilă (`&`)! Atunci cum își amintește modelul începutul propoziției tale? Exclusiv datorită vectorilor `Key` și `Value` păstrați temporar în cei `384 KiB` de **`KV-Cache`** (`state: &mut NanoRunState`). În clipa în care sesiunea se încheie sau cache-ul este golit (`clear_kv_cache()`), modelul revine exact la starea numerică din secunda în care a fost exportat de `train.py`.

## Mitul 5: „Când un AI «halucinează» o informație falsă sau o funcție inexistentă, s-a stricat ceva în logica lui?”

- **Răspunsul pe scurt:** **Nu.** „Halucinația” provine exact din același mecanism probabilistic de eșantionare a următorului token care îi oferă modelului fluență și creativitate.
- **Dovada pe modelul nostru:** Un Transformer nu posedă un detector intern de adevăr — `forward_token` produce întotdeauna `192` de scoruri `logits`, `Softmax` le transformă în probabilități cu suma `100%`, iar `sample_from_logits` aruncă zarul scalat de `Temperatură`. Încearcă direct pe `klastOS`:
  - `ai code --temp 0 "func blink"` $\rightarrow$ alegerea lacomă `argmax` selectează determinist cel mai probabil token `KlastScript` la fiecare pas.
  - `ai story --temp 1.5 "Mochi found a glowing"` $\rightarrow$ temperatura ridicată mărește șansele tokenilor rari, iar odată ce un cuvânt neobișnuit intră în fereastra de context, **bucla autoregresivă** îl tratează drept fapt cert pentru toți pașii următori!

## Mitul 6: „Citește un LLM literele și cuvintele vizual, așa cum parcurge ochiul uman o pagină?”

- **Răspunsul pe scurt:** **Nu.** În interiorul straturilor Transformer nu există litere sau șiruri de caractere — există doar vectori de coordonate geometrice și unghiuri de rotație.
- **Dovada pe modelul nostru:** Înainte ca Stratul 0 să execute prima înmulțire, `encode_prompt` transformă `"Mochi"` în ID-uri întregi (`#142`), `embed_token` traduce `#142` în `128` de coordonate pe *Harta Înțelesurilor* (Capitolul 4), iar `rope` rotește perechile 2D în funcție de poziția `pos`. De la Stratul 0 până la Stratul 3, procesorul manipulează exclusiv vectori de câte `128` de numere, iar abia la final ID-ul câștigător este tradus înapoi în text prin `model.vocab[next_id]`.

## Mitul 7: „Comprimarea numerelor float pe 32 biți (`FP32`) în întregi pe 8 biți (`INT8`) nu distruge inteligența modelului?”

- **Răspunsul pe scurt:** **Nu — cuantizarea simetrică `INT8` cu factor de scală pe fiecare rând păstrează precizia aproape intactă, micșorând modelul de aproape `4×`.**
- **Dovada pe modelul nostru:** Ponderile unei rețele antrenate sunt grupate strâns în jurul lui zero, fără a avea nevoie de exponentul cosmic `10^{-38} .. 10^{+38}` din `FP32`. Alocând **fiecărui rând din matrice** propriul factor `FP32` `s = max(|rând|) / 127.0` (`QuantizedTensor` în `ops.rs`), cele `255` de trepte (`-127..+127`) aproximează ponderile cu o abatere sub `0,4%` din capătul de scală — comprimând `mochi_stories.klastai` de la `1.508,5 KiB` (`FP32`) la **`393,8 KiB` (de `3,83×` mai mic)**, suficient cât întregul model să încapă în cache-ul L2 al procesorului!

## Mitul 8: „Ai nevoie de milioane de linii de Python, CUDA și C++ pentru a construi un Transformer adevărat?”

- **Răspunsul pe scurt:** **Nu.** Bibliotecile gigantice există pentru a coordona antrenarea distribuită pe mii de plăci grafice și sute de variante arhitecturale — nu pentru că matematica de bază a unui Transformer ar fi stufoasă.
- **Dovada pe modelul nostru:** Întregul nostru motor `#![no_std]` fără nicio dependență externă (`crates/klast-ai`) — incluzând `sqrt_f32`, `exp_f32`, `ln_f32`, `sin_f32`, `cos_f32`, `BigramModel`, parserul binar `.klastai`, `matmul_q8`, `RMSNorm`, `RoPE`, `KV-Cache`, `SwiGLU` și asamblarea `RVV 1.0` — are aproximativ **1.500 de linii de Rust clar comentat**, iar funcția centrală `forward_token` are **20 de linii**!

## Mitul 9: „Rularea unei rețele neuronale pe un sistem bare-metal nu blochează ecranul grafic și tastatura?”

- **Răspunsul pe scurt:** **Doar dacă o închizi într-o buclă monolitică blocantă — felierea cooperativă în actori păstrează întregul desktop perfect fluid.**
- **Dovada pe modelul nostru:** În `crates/services/src/ai.rs`, serviciul `AiActor` nu monopolizează niciodată procesorul pentru o frază întreagă. El procesează maximum `2` tokeni de prompt sau generează `1` singur token pe tură `Message::AiStep`, cedând imediat controlul planificatorului `klastOS`. Între fiecare doi tokeni generați, `CompositorActor` redesenează `KlastWM` la `40 FPS`, iar `Ctrl+C` (`AiCmd::Cancel`) oprește fluxul instantaneu.

## Mitul 10: „Este un LLM cloud de 70 de miliarde de parametri o tehnologie complet diferită față de Nano-Transformer-ul nostru?”

- **Răspunsul pe scurt:** **Arhitectural, sunt frați construiți după exact același plan — diferă lățimea bulevardelor și numărul de etaje, nu legile de funcționare.**
- **Dovada pe modelul nostru:** Compară față în față modelul nostru bare-metal `mochi_stories.klastai` cu un model de clasă Llama `70B`:

| Componentă Arhitecturală | Nano-Transformer `klastOS` (`~394 KiB`) | Model Cloud de Frontieră (Clasa Llama `70B`) | Același Mecanism Fundamental? |
| :--- | :---: | :---: | :---: |
| **Tokenizare** | Sub-cuvinte `BPE` (`V = 192`) | Sub-cuvinte `BPE` (`V = 128.256`) | **Da** (tabel de ID-uri) |
| **Lățime Încorporare (`dim`)** | `128` coordonate | `8.192` coordonate | **Da** (hartă `[V, dim]`) |
| **Straturi Suprapuse (`n_layers`)** | `4` straturi (`4` capete) | `80` straturi (`64` capete) | **Da** (`Pre-RMSNorm`) |
| **Poziție și Context** | `RoPE` + `KV-Cache` Cauzal | `RoPE` + `KV-Cache` Cauzal | **Da** (rotații + cache) |
| **Rețea cu Alimentare Înainte** | `SwiGLU` cu poartă `SiLU` | `SwiGLU` cu poartă `SiLU` | **Da** (FFN cu poartă) |
| **Dimensiune Cuantizată** | **`393,8 KiB`** (`INT8`) | `~70 GiB` (`INT8`) | **Da** (produs scalar SIMD) |

Odată ce poți urmări fiecare înmulțire dintr-un model de `394 KiB` pe `klastOS` și **Orange Pi RV2**, deții cheia mentală exactă a oricărui Transformer modern din lume.
