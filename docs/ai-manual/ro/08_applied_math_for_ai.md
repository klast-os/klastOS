# Capitolul 8: Matematica aplicată în dezvoltarea modelelor AI

Capitolul 2 a reîmprospătat, una câte una, șase unelte de liceu. Capitolele 3–7 le-au folosit apoi — uneori pe larg, alteori în treacăt — pentru a explica neuronii, încorporările vectoriale, atenția, eșantionarea, cuantizarea și hardware-ul vectorial. Capitolul de față este puntea dintre această teorie și codul Rust pe care îl vei scrie în Partea a II-a. El adună **cele șase construcții matematice pe care se sprijină inginerii care construiesc modele reale** și, pentru fiecare, răspunde la trei întrebări:

1. **Ce problemă i-a obligat pe ingineri s-o inventeze?**
2. **Cum funcționează matematica?** — construită doar din uneltele Capitolului 2, cu un exemplu complet calculat.
3. **Unde o găsești în `crates/klast-ai`?** — funcția exactă pe care o vei întâlni în Partea a II-a.

| Secțiunea | Construcția | Construită din (Capitolul 2) |
| :---: | :--- | :--- |
| 8.1 | Spații vectoriale și măsuri de similaritate | Vectori, produs scalar, lungime (2.2) |
| 8.2 | Stabilizarea semnalului cu `RMSNorm` | Pătrate, medii, rădăcini pătrate (2.2) |
| 8.3 | Softmax și temperatura | Exponențiala (2.4) |
| 8.4 | Entropia încrucișată și perplexitatea | Logaritmi și exponențiale (2.4), derivate (2.6) |
| 8.5 | Încorporările poziționale rotative `RoPE` | Rotația cu sinus și cosinus (2.5) |
| 8.6 | Aritmetica cuantizării `INT8` | Produse matrice-vector (2.3), rotunjire |

![Matematica Aplicată din klast-ai — Similaritate, RMSNorm, RoPE și Cuantizare INT8](../../assets/ai-manual/vec_ai_applied_math_ro.svg)
*Figura 8.1 — Patru dintre cele șase construcții, dintr-o privire. Stânga-sus: similaritatea cosinus măsoară unghiul dintre vectorii cuvintelor. Dreapta-sus: `RMSNorm` readuce un vector la o mărime tipică de `1`, păstrându-i tiparul. Stânga-jos: `RoPE` rotește `Query` și `Key` după poziția lor, astfel încât distanțe egale dau scoruri egale. Dreapta-jos: cuantizarea `INT8` fixează fiecare pondere pe o grilă de `255` de trepte întregi.*

## 8.1 Spații vectoriale cu multe dimensiuni și măsuri de similaritate

**Problema.** Capitolul 4 a așezat fiecare token pe o „Hartă a Înțelesurilor”. Nano-Transformer-ul nostru folosește `128` de coordonate pe token; un model cu 7 miliarde de parametri folosește `4.096`. Nimeni nu-și poate imagina un spațiu cu 4.096 de dimensiuni — dar nici nu e nevoie. Aritmetica este identică cu cea din 2D sau 3D: un produs scalar în 128 de dimensiuni înseamnă doar 128 de înmulțiri și 127 de adunări. De ce au nevoie inginerii este o metodă de încredere pentru a întreba: **înseamnă acești doi vectori lucruri asemănătoare?**

**Matematica.** Trei măsuri clasice răspund la întrebare în moduri diferite:
- **Produsul scalar** $\vec{a} \cdot \vec{b} = \sum a_i b_i$ (Secțiunea 2.2): mare și pozitiv când vectorii arată în aceeași direcție *și* sunt lungi.
- **Distanța euclidiană** $d = \sqrt{\sum (a_i - b_i)^2}$: distanța în linie dreaptă dintre vârfurile celor doi vectori, ca măsurată cu rigla pe hartă. Mică înseamnă asemănători.
- **Similaritatea cosinus** împarte produsul scalar la ambele lungimi, păstrând doar *unghiul* dintre vectori:

$$ \cos(\theta) = \frac{\vec{a} \cdot \vec{b}}{\|\vec{a}\| \|\vec{b}\|} $$

Similaritatea cosinus este mereu între `-1` și `+1`: `+1` înseamnă exact aceeași direcție, `0` înseamnă perpendiculari (fără legătură), iar `-1` înseamnă direcții exact opuse.

**Exemplu calculat.** Dăm trei tokeni încorporări minuscule de câte 3 numere: `pisică = (0.9, 0.1, 0.3)`, `câine = (0.8, 0.2, 0.4)` și `LED = (-0.2, 0.9, 0.1)`.

| Perechea | Produs scalar | Distanța euclidiană | Similaritatea cosinus |
| :--- | :---: | :---: | :---: |
| `pisică` / `câine` | `0.860` | `0.173` | **`0.984`** |
| `pisică` / `LED` | `-0.060` | `1.375` | **`-0.068`** |
| `câine` / `LED` | `0.060` | `1.257` | **`0.071`** |

Toate trei măsurile sunt de acord: `pisică` și `câine` sunt vecini, iar `LED` nu are legătură cu niciunul. Acum întinde `pisică` de zece ori: `(9.0, 1.0, 3.0)`. *Sensul* (direcția) nu s-a schimbat, iar similaritatea cosinus confirmă asta cu exact `1.0`. Dar produsul scalar dintre `pisică` și copia ei întinsă sare la `9.10`, iar distanța euclidiană dintre ele devine `8.59` — ambele sunt păcălite de lungime. **Similaritatea cosinus măsoară doar direcția**, de aceea motoarele de căutare și sistemele de recomandare o folosesc pentru a compara încorporările.

**De ce folosesc Transformerele totuși produsul scalar simplu.** În interiorul unui model, atenția notează milioane de perechi pe secundă, iar cele două rădăcini pătrate și împărțirea din similaritatea cosinus costă timp. Inginerii ocolesc problema în două feluri. Mai întâi, `RMSNorm` (Secțiunea 8.2) ține toți vectorii la lungimi asemănătoare, așa că produsul scalar se comportă aproape ca un cosinus scalat. Apoi, atenția împarte fiecare scor la $\sqrt{d_k}$, unde $d_k$ este numărul de coordonate dintr-un capăt de atenție. Produsele scalare ale unor vectori aleatori cu `d` dimensiuni cresc de obicei ca $\sqrt{d}$, așa că această împărțire păstrează scorurile cam la aceeași mărime oricare ar fi lățimea — împiedicând saturarea funcției Softmax (Secțiunea 8.3). Nano-Transformer-ul nostru are `head_dim = 32`, deci fiecare scor este împărțit la $\sqrt{32} \approx 5.66$.

**Unde o găsești în `klast-ai`.** În `causal_self_attention_step` (`crates/klast-ai/src/transformer.rs`), linia `let inv_sqrt_hd = 1.0 / sqrt_f32(head_dim as f32);` scalează fiecare produs scalar `Query · Key`. Iar chiar la finalul lui `forward_token`, vectorul final este înmulțit scalar cu fiecare rând din `token_embedding` pentru a produce scorurile vocabularului — întrebând literalmente „vectorul cărui cuvânt arată cel mai mult în direcția a ceea ce vrea modelul să spună în continuare?”

## 8.2 Stabilizarea semnalului și normalizarea (`RMSNorm` / `LayerNorm`)

**Problema.** Vectorul unui token trece prin zeci de înmulțiri matriciale pe drumul său prin model. Să presupunem că fiecare strat face numerele, în medie, de `1,5×` mai mari. După `20` de straturi ele sunt de $1.5^{20} \approx 3325$ ori mai mari. Dacă fiecare strat le micșorează la `0,7×`, după `20` de straturi ajung la $0.7^{20} \approx 0.0008$ din mărimea inițială. Numerele care explodează depășesc capacitatea numerelor pe 32 de biți și saturează Softmax; numerele care dispar se îneacă în zgomotul de rotunjire și opresc curgerea gradienților la antrenare. Rețelele adânci au nevoie de un control automat al volumului.

**Matematica.** **Normalizarea prin rădăcina mediei pătratice (`RMSNorm`)** măsoară mărimea tipică a elementelor unui vector — le ridică la pătrat, face media, extrage rădăcina — și împarte la ea:

$$ \text{RMS}(x) = \sqrt{\frac{1}{n} \sum_{i=1}^{n} x_i^2 + \epsilon} $$

$$ y_i = \frac{x_i}{\text{RMS}(x)} \cdot g_i $$

Aici $\epsilon = 10^{-5}$ este o constantă minusculă de siguranță care previne împărțirea la zero dacă toate elementele sunt `0`, iar $g_i$ este un **câștig** învățat pentru fiecare coordonată, astfel încât modelul să poată decide în continuare că unele canale trebuie să fie mai „tare” decât altele.

**Exemplu calculat.** Normalizăm $x = (3, -4, 0, 12)$:
1. Ridicăm fiecare element la pătrat: `(9, 16, 0, 144)`.
2. Facem media: `(9 + 16 + 0 + 144) / 4 = 42.25`.
3. Extragem rădăcina: $\sqrt{42.25} = 6.5$. (Termenul $\epsilon$ schimbă rezultatul abia la a șasea zecimală.)
4. Împărțim fiecare element: `(3/6.5, -4/6.5, 0/6.5, 12/6.5) = (0.462, -0.615, 0, 1.846)`.

Verifică rezultatul: ridicând la pătrat, făcând media și extrăgând rădăcina ieșirii obții exact `1.0`. *Tiparul* — `12` este cel mai mare, `-4` este negativ, `0` rămâne `0` — este păstrat perfect; doar mărimea de ansamblu a fost domolită. Înmulțește intrarea cu `1.000` ca să obții `(3000, -4000, 0, 12000)`, iar `RMSNorm` întoarce *exact aceeași* ieșire. Orice s-ar fi întâmplat cu scara mai devreme, fiecare strat primește numere de o mărime previzibilă.

**`LayerNorm` vs. `RMSNorm`.** Mai vechea **normalizare pe strat** (*Layer Normalization*) scade în plus media, apoi împarte la abaterea standard. Pentru aceeași intrare, media este `2.75`, iar rezultatul este `(0.042, -1.146, -0.467, 1.571)` — centrat în zero. `RMSNorm` sare peste scăderea mediei, economisind calcule la fiecare strat, iar modelele din familia Llama (și `klast-ai`) au constatat că se antrenează la fel de bine.

**Unde o găsești în `klast-ai`.** `rmsnorm(out, x, weight, eps)` din `crates/klast-ai/src/ops.rs`, apelată cu `RMSNORM_EPS = 1.0e-5` de trei ori la fiecare parcurgere înainte: înaintea atenției (`rms_att`), înaintea blocului cu alimentare înainte (`rms_ffn`) și o dată la final (`rms_final`). Inima ei are trei linii:

```rust
let mean_sq = sum_sq / (x.len() as f32);
let inv_rms = 1.0 / sqrt_f32(mean_sq + eps);
*dst = w * (val * inv_rms); // pentru fiecare element
```

## 8.3 Distribuții de probabilitate, Softmax și scalarea cu temperatura

**Problema.** Ultimul strat al unui model de limbaj produce câte un scor brut pentru fiecare token din vocabular, numit **logit**. Scorurile brute pot fi orice număr real — `+4.0`, `-3.1`, `0` — și nu au o sumă anume. Ca să alegem următorul token aruncând un zar ponderat, avem nevoie de o **distribuție de probabilitate**: o listă de numere nenegative a căror sumă este exact `1` (`100%`).

**Matematica.** **Softmax** folosește cele două superputeri ale exponențialei din Secțiunea 2.4 — face orice număr pozitiv și mărește diferențele — apoi împarte la total:

$$ p_i = \frac{e^{z_i / T}}{\sum_{j} e^{z_j / T}} $$

**Exemplu calculat.** Luăm trei scoruri brute, $z = (2.0, 1.0, 0.1)$, la temperatura $T = 1$:
1. **Împărțim la `T`:** la `T = 1`, nu se schimbă nimic.
2. **Scădem cel mai mare scor** (`2.0`): `(0, -1.0, -1.9)`. Este un pas pur de siguranță. Secțiunea 2.4 a arătat că $e^{89}$ depășește deja capacitatea unui număr pe 32 de biți; după scăderea maximului, cel mai mare exponent este mereu $e^0 = 1$. Rezultatul nu se schimbă, pentru că $e^{z - m} = e^z / e^m$, iar factorul comun $e^m$ se simplifică între numărătorul și numitorul fracției.
3. **Aplicăm exponențiala:** $(e^0, e^{-1}, e^{-1.9}) = (1, 0.368, 0.150)$.
4. **Le adunăm:** `1 + 0.368 + 0.150 = 1.517`.
5. **Împărțim fiecare valoare la total:** `(0.659, 0.242, 0.099)`, cu suma `1.000`.

**Temperatura.** Împărțirea la `T` înainte de exponențială întinde sau strânge distanțele dintre scorurile brute. Cu `T = 0.5`, distanța dintre `2.0` și `1.0` se dublează (`4.0` față de `2.0`), iar exponențiala o mărește și mai mult; cu `T = 2`, distanța se înjumătățește:

| Temperatura `T` | `p(token A)` | `p(token B)` | `p(token C)` | Caracter |
| :---: | :---: | :---: | :---: | :--- |
| `→ 0` | `1.000` | `0.000` | `0.000` | Mereu tokenul de pe primul loc (*argmax*) |
| `0.5` | `0.864` | `0.117` | `0.019` | Ascuțită și concentrată |
| `1.0` | `0.659` | `0.242` | `0.099` | Proporțiile proprii ale modelului |
| `2.0` | `0.502` | `0.304` | `0.194` | Plată și aventuroasă |

**Unde o găsești în `klast-ai`.** Funcția `softmax` din `crates/klast-ai/src/ops.rs` scade maximul înainte de a apela `exp_f32`, exact ca la pasul 2. `sample_from_logits` înmulțește fiecare scor brut cu `1.0 / temperature`, apelează `softmax` și aruncă zarul `XorShift64` — sau sare direct la `argmax` când `temperature` este `1e-5` sau mai mică. Aceeași funcție `softmax` transformă și scorurile de atenție în ponderi de atenție în `causal_self_attention_step`. Capitolul 6 explică legătura dintre temperatură, creativitate și halucinații.

## 8.4 Teoria informației: entropia încrucișată și perplexitatea

**Problema.** În timpul antrenării avem nevoie de un singur număr care spune cât de bine prezice modelul textul real — un număr care răsplătește predicțiile corecte făcute cu încredere și pedepsește deosebit de aspru greșelile făcute cu încredere.

**Matematica.** Teoria informației măsoară **surpriza** unui eveniment care avea probabilitatea `p` prin $-\ln p$: un eveniment sigur (`p = 1`) nu aduce nicio surpriză, iar unul din o sută aduce `4,6` unități. **Pierderea prin entropie încrucișată** (*cross-entropy loss*) este surpriza medie a modelului față de tokenii care au urmat cu adevărat:

$$ L = -\frac{1}{N} \sum_{i=1}^{N} \ln(p_i) $$

unde $p_i$ este probabilitatea pe care modelul a acordat-o tokenului corect la pasul $i$. **Perplexitatea** transformă această medie înapoi într-un număr intuitiv:

$$ \text{PPL} = e^{L} $$

Perplexitatea înseamnă **„între câte cuvinte la fel de probabile ezită modelul, în medie”**.

**Exemplu calculat.** Un model citește o propoziție de patru tokeni și acordă tokenilor corecți probabilitățile `0.5`, `0.25`, `0.8` și `0.1`:

| Pasul | Probabilitatea tokenului corect | Surpriza `-ln p` |
| :---: | :---: | :---: |
| 1 | `0.50` | `0.693` |
| 2 | `0.25` | `1.386` |
| 3 | `0.80` | `0.223` |
| 4 | `0.10` | `2.303` |
| **Media** | | **`L = 1.151`** |

Perplexitatea este $e^{1.151} = 3.16$: pe această propoziție, modelul a fost cam la fel de nesigur ca cineva care alege între trei cuvinte la fel de probabile. Verificare: un model care ghicește uniform din vocabularul nostru de `192` de tokeni are $L = \ln 192 = 5.257$, iar $e^{5.257} = 192$ exact — ezită între toți cei 192 de tokeni.

Acum citește jurnalul real de antrenare din Capitolul 11:

| Pasul de antrenare | Entropia încrucișată `L` | Perplexitatea `e^L` | Interpretarea |
| :---: | :---: | :---: | :--- |
| `1` | `5.8187` | `337` | Mai rău decât ghicirea uniformă (ponderile aleatorii greșesc cu încredere) |
| `400` | `0.6369` | `1.89` | Ezită cam între doi candidați |
| `800` | `0.0584` | `1.06` | Aproape sigur pe poveștile de antrenare |

O perplexitate apropiată de `1` pe textul de *antrenare* înseamnă că modelul nostru mic și-a memorat în mare parte corpusul restrâns. Evaluările serioase măsoară perplexitatea pe text pe care modelul nu l-a văzut niciodată.

**De ce nu folosim pur și simplu eroarea pătratică?** O greșeală făcută cu încredere (`p = 0.01`) costă `4,6` la entropia încrucișată, pe când eroarea pătratică n-ar putea cere niciodată mai mult de `1`. În plus, entropia încrucișată, combinată cu Softmax, dă unul dintre cele mai elegante rezultate din învățarea automată: derivata (Secțiunea 2.6) pierderii în raport cu fiecare scor brut este pur și simplu

$$ \frac{\Delta L}{\Delta z_i} = p_i - y_i $$

unde $y_i$ este `1` pentru tokenul corect și `0` pentru toți ceilalți. Pentru ieșirea Softmax `(0.659, 0.242, 0.099)` din Secțiunea 8.3, cu tokenul A corect, gradientul este `(-0.341, 0.242, 0.099)`: împinge în sus scorul corect și împinge în jos fiecare scor greșit, proporțional cu probabilitatea pe care a „furat-o”.

**Unde o găsești.** Entropia încrucișată și gradientul ei se calculează doar la antrenare, în `tools/train_nano/train.py` și `tools/train_nano/c_trainer.c`. Inferența pe `klastOS` nu calculează niciodată o pierdere — doar rulează modelul înainte.

## 8.5 Codificarea ordinii cuvintelor prin rotații în plan (`RoPE`)

**Problema.** Atenția compară tokenii prin produse scalare, iar un produs scalar habar nu are unde se află un cuvânt în propoziție. Fără ajutor, „câinele mușcă omul” și „omul mușcă câinele” arată ca același sac de vectori (Capitolele 4 și 5).

**Matematica.** **Încorporările poziționale rotative (`RoPE` — *Rotary Position Embeddings*)** privesc coordonatele fiecărui `Query` și `Key` ca perechi 2D consecutive, $(v_0, v_1), (v_2, v_3), \dots$, și **rotesc fiecare pereche cu un unghi proporțional cu poziția** $m$ a tokenului, folosind formula de rotație din Secțiunea 2.5. Perechea cu numărul $i$ se rotește cu $m \cdot \theta_i$, cu propria viteză:

$$ \theta_i = 10000^{-2i/d} $$

unde $d$ este dimensiunea unui capăt de atenție. Magia vine din proprietatea-cheie din Secțiunea 2.5: rotirea a doi vectori cu același unghi le lasă produsul scalar neschimbat. Dacă `Query` de pe poziția $m$ este rotit cu $m \theta$, iar `Key` de pe poziția $n$ cu $n \theta$, partea comună a rotației se anulează, iar produsul lor scalar depinde doar de **diferența** $(m - n) \theta$. Atenția vede automat *cât de departe* sunt două cuvinte, nu unde se află în termeni absoluți.

**Exemplu calculat.** Folosim o viteză demonstrativă de `30°` pe poziție și pornim atât `Query`, cât și `Key` de la săgeata `(1, 0)`:
- **Pozițiile `m = 5`, `n = 3`:** `Query` se rotește la `150°`, devenind `(-0.866, 0.5)`; `Key` se rotește la `90°`, devenind `(0, 1)`. Produsul scalar: `0 + 0.5 = 0.5`.
- **Pozițiile `m = 12`, `n = 10`:** `Query` se rotește la `360°`, revenind la `(1, 0)`; `Key` se rotește la `300°`, devenind `(0.5, -0.866)`. Produsul scalar: `0.5 + 0 = 0.5`.

Ambele perechi sunt la două poziții distanță, deci ambele primesc exact `0.5` (cosinusul lui `60°`). Același cuvânt la distanța `0` primește `1.0`; la distanța `4` (`120°` între ele) primește `-0.5`. Figura 8.1 (stânga-jos) arată cele două cazuri alăturat.

**Mai multe viteze, ca acele unui ceas.** O singură rotație rapidă s-ar repeta, în exemplul nostru, la fiecare `12` poziții. `RoPE` real dă fiecărei perechi o altă viteză, de la rapidă la foarte lentă. Pentru `head_dim = 32`:

| Perechea `i` | `0` | `1` | `2` | `4` | `8` | `15` |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| `θ_i` (radiani pe poziție) | `1.0` | `0.562` | `0.316` | `0.1` | `0.01` | `0.000178` |

Ca secundarul, minutarul și orarul unui ceas, perechile rapide disting precis cuvintele vecine, iar cele lente urmăresc distanțele mari fără să „dea ture complete”.

**Unde o găsești în `klast-ai`.** `rope(q, k, pos, head_dim)` din `crates/klast-ai/src/ops.rs`. Pentru fiecare pereche calculează viteza cu `exp_f32(-exponent * LN_10000)` (aceeași valoare ca $10000^{-2i/d}$, folosind regula logaritmilor din Secțiunea 2.4), o înmulțește cu poziția și aplică ad litteram rotația din Secțiunea 2.5:

```rust
let angle = pos_f * freq;
head[c0] = v0 * cos_a - v1 * sin_a;
head[c1] = v0 * sin_a + v1 * cos_a;
```

Testul unitar `rope_preserves_vector_norms_and_encodes_relative_position` verifică ambele proprietăți: lungimile nu se schimbă niciodată, iar scorurile depind doar de distanța relativă.

## 8.6 Aritmetica cuantizării (`FP32` → `INT8` în virgulă fixă)

**Problema.** Un număr în virgulă mobilă pe 32 de biți consumă `4` octeți pe pondere, deși ponderile antrenate stau grupate strâns între aproximativ `-1` și `+1` (Capitolul 6). Stocarea lor ca **întregi pe 8 biți** reduce memoria de `4×` și îi permite procesorului să înmulțească întregi mici în loc de numere în virgulă mobilă — câte `32` deodată cu instrucțiunile vectoriale RISC-V (Capitolul 12).

**Matematica.** **Cuantizarea simetrică pe rânduri** tratează câte un rând de matrice pe rând:

1. **Factorul de scală:** $s = \frac{\max(|W|)}{127}$ — mărimea unei trepte întregi, aleasă astfel încât cea mai mare pondere din rând să cadă exact pe `±127`.
2. **Cuantizarea:** $W_{q} = \text{round}(W / s)$ — fiecare pondere este fixată pe cea mai apropiată treaptă întreagă.
3. **Reconstruirea, la nevoie:** $\hat{W} = W_{q} \cdot s$.

**Exemplu calculat: un rând de ponderi.** Luăm $w = (0.42, -0.95, 0.07, 0.61)$. Cea mai mare valoare absolută este `0.95`, deci $s = 0.95 / 127 = 0.00748$.

| Ponderea `w` | `w / s` | `INT8` stocat `q` | Reconstruit `q × s` | Eroarea |
| :---: | :---: | :---: | :---: | :---: |
| `0.42` | `56.15` | `56` | `0.4189` | `0.0011` |
| `-0.95` | `-127.00` | `-127` | `-0.9500` | `0.0000` |
| `0.07` | `9.36` | `9` | `0.0673` | `0.0027` |
| `0.61` | `81.55` | `82` | `0.6134` | `0.0034` |

Nicio eroare nu poate depăși o jumătate de treaptă, $s / 2 = 0.0037$, pentru că rotunjirea nu mută niciodată un număr cu mai mult de jumătate de diviziune.

**Exemplu calculat: un produs scalar pe întregi.** Vectorul de activări care sosește este cuantizat la fel, în timpul rulării. Pentru $x = (1.5, -0.2, 3.0, 0.8)$, scala este $s_x = 3.0 / 127 = 0.02362$, iar întregii sunt `(64, -8, 127, 34)`. Acum partea costisitoare — produsul scalar — rulează în întregime pe numere întregi:

```text
56·64 + (-127)·(-8) + 9·127 + 82·34
  = 3584 + 1016 + 1143 + 2788 = 8531      (intreg pe 32 de biti)
8531 × s_w × s_x = 8531 × 0.0001767 = 1.507  (o singura inmultire float)
```

Răspunsul exact în virgulă mobilă este `0.42·1.5 + 0.95·0.2 + 0.07·3.0 + 0.61·0.8 = 1.518`, deci scurtătura pe întregi greșește cu `0.011` (`0,7%`) în acest exemplu minuscul cu 4 elemente. În rândurile reale de 128 de elemente, erorile de rotunjire se compensează parțial, iar diferența de calitate măsurată pentru întregul nostru model rămâne sub `0,5%` (Capitolul 6).

De ce ajunge o singură înmulțire în virgulă mobilă la final? Pentru că scalele sunt comune întregului rând, iar algebra ne permite să le scoatem în afara sumei:

$$ \sum_i (s_w q_{w,i}) (s_x q_{x,i}) = (s_w \cdot s_x) \times \sum_i (q_{w,i} \times q_{x,i}) $$

**De ce un acumulator pe 32 de biți?** Fiecare produs a două valori `INT8` este cel mult `127 × 127 = 16.129`. Un rând de 128 de elemente poate ajunge, în cel mai rău caz, la `2.064.512` — mult prea mult pentru un întreg pe 16 biți (maximum `32.767`), dar infim față de limita de aproximativ `2,1` miliarde a unui întreg pe 32 de biți.

**Câștigul de memorie.** Un rând de 128 de ponderi costă `512` octeți în `FP32`, dar doar `128 + 4 = 132` octeți în `INT8` plus o scală `f32`: de `3,88×` mai puțin. Pentru întregul fișier `.klastai`, reducerea măsurată este de `3,83×` (`1.508,5 KiB → 393,8 KiB`).

**Unde o găsești în `klast-ai`.** `quantize_slice_i8` (calculează `scale = max_abs / 127.0` și rotunjește), `QuantizedTensor` (păstrează `data: &[i8]` plus câte o valoare `scales` pentru fiecare rând) și `matmul_q8`, a cărei buclă interioară acumulează produsele `i8 × i8` într-un `i32` și încheie fiecare rând cu o singură rescalare: `(acc as f32) * (w.scales[r] * x_scale)`. Pe Orange Pi RV2, `dot_product_i8_rvv` face aceeași acumulare pe întregi, câte `32` de culoare odată (Capitolul 12).

## 8.7 Trusa de matematică aplicată dintr-o privire

| Construcția | Formula de bază | De ce a fost inventată | Unde o găsești în `klast-ai` |
| :--- | :--- | :--- | :--- |
| **Similaritatea cosinus** | `a·b / (‖a‖·‖b‖)` | Compară sensul după direcție, ignorând lungimea | Produsul scalar scalat din `causal_self_attention_step` |
| **`RMSNorm`** | `x / sqrt(mean(x²) + ε) · g` | Oprește explozia sau dispariția semnalelor | `rmsnorm` din `ops.rs` |
| **Softmax și temperatura** | `e^(z/T) / Σ e^(z/T)` | Transformă scorurile brute în probabilități | `softmax`, `sample_from_logits` |
| **Entropia încrucișată și perplexitatea** | `L = -medie(ln p)`, `PPL = e^L` | Notează predicțiile; pedepsește greșelile sigure | `train.py`, `c_trainer.c` |
| **`RoPE`** | Rotește perechea `i` cu `m·θ_i` | Atenția simte ordinea relativă a cuvintelor | `rope` din `ops.rs` |
| **Cuantizarea `INT8`** | `s = max/127`, `q = round(w/s)` | Micșorează modelul de `4×`, calcule pe întregi | `quantize_slice_i8`, `matmul_q8` |

## 8.8 Concluzia Părții I: acum vezi întreaga mașinărie!

Privește în urmă cât de mult teren ai acoperit în opt capitole fundamentale — fără niciun framework opac:

1. **Capitolul 1 — Bucla Exterioară:** Ai văzut că un model LLM este un **predictor al următorului token** condus de o simplă buclă autoregresivă `while`, în care **Antrenarea** comprimă offline tiparele limbii în numere înghețate, iar **Inferența** doar rulează acele numere înainte.
2. **Capitolul 2 — Matematica de liceu pe șleau:** Ai reconstruit șase unelte de liceu — **funcțiile liniare, vectorii și produsul scalar, matricile, exponențiala și logaritmul, rotațiile în plan și derivatele cu regula lanțului** — cu numere verificate de mână.
3. **Capitolul 3 — Neuronul și Învățarea:** Ai calculat pe hârtie un **neuron artificial** (`z = Σ w·x + b`), ai schimbat decizia umbrelei rotind o singură pondere, ai comparat activările **treaptă, sigmoidă, ReLU și SiLU**, ai măsurat greșelile cu **eroarea pătratică medie și entropia încrucișată** și ai calculat de mână un pas de **retropropagare și coborâre pe gradient**, apoi ai urmărit în aproximativ 60 de linii de Rust (`tiny_xor.rs`) cum rețeaua învață `XOR`.
4. **Capitolul 4 — Coordonatele Înțelesului:** Ai urmărit cum **tokenizarea BPE pe sub-cuvinte** decupează textul în cărămizi reutilizabile și cum **Tabelul de Încorporări Vectoriale** plasează fiecare token pe o **Hartă a Înțelesurilor** multidimensională.
5. **Capitolul 5 — Rezolvarea Contextului:** Ai deschis inima arhitecturii Transformer — **Auto-Atenția Cauzală** — văzând cum interogările `Query` caută cheile `Key` anterioare și combină valorile `Value` cu ajutorul memoriei `KV-Cache`.
6. **Capitolul 6 — Zarul Probabilităților și Compresia de `4×`:** Ai transformat scorurile brute **Logits** în procente prin **Softmax și Temperatură**, ai înțeles de ce apar halucinațiile și ai comprimat numerele pe `32 de biți` în **întregi `INT8` + factori de scală**.
7. **Capitolul 7 — Accelerația în Siliciu:** Ai redus `95%` din efortul unui Transformer la **produsul scalar** și ai văzut cum procesorul **SpacemiT K1 de pe Orange Pi RV2** execută **`32` de înmulțiri `INT8` în paralel** în registrele deschise **RISC-V Vector (`RVV 1.0`) pe `256 de biți`**.
8. **Capitolul 8 — Trusa de Matematică Aplicată:** Ai lucrat cu numere reale **similaritatea cosinus, `RMSNorm`, Softmax, entropia încrucișată și perplexitatea, `RoPE` și aritmetica cuantizării `INT8`**, legând fiecare construcție de funcția ei din `crates/klast-ai`.

„Cutia neagră” a Inteligenței Artificiale moderne este acum complet deschisă — dă pagina către **Partea a II-a**, unde vom transforma fiecare concept într-un motor real scris în Rust `#![no_std]` fără dependențe (`crates/klast-ai` și `AiActor`), rulând live pe `klastOS`! (Iar ori de câte ori vrei o recapitulare rapidă a unui termen, consultă direct **Anexa A: Glosar Explicat de Termeni AI și Hardware**.)
