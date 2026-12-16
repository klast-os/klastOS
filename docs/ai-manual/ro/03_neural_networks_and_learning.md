# Capitolul 3: Cărămida de bază: Ce este o rețea neuronală și cum învață

În Capitolul 1 am văzut că orice model lingvistic mare — de la un Nano-Transformer de `300 KB` rulat pe **klastOS** până la un gigant de `70B` din cloud — este o buclă autoregresivă de predicție care citește un tablou de numere înghețate numite **ponderi (*weights*)**.

Înainte să introducem cuvinte, tokeni sau reflectoare de auto-atenție în această mașinărie, haide să privim la microscop singura piesă fundamentală din care este construită *orice* rețea neuronală din lume: **neuronul artificial**. Capitolul de față desface neuronul mecanism cu mecanism:

1. **Ponderile și pragurile (*bias*)** — numerele reglabile în care stă tot ce „știe” o rețea (Secțiunea 3.2).
2. **Funcțiile de activare** — micile „îndoiri” care împiedică o rețea adâncă să se prăbușească într-o singură linie dreaptă (Secțiunea 3.3).
3. **Funcțiile de pierdere** — un singur număr care măsoară cât de mult greșește rețeaua (Secțiunea 3.4).
4. **Coborârea pe gradient** — regula după care fiecare pondere este împinsă „la vale”, spre o eroare mai mică (Secțiunea 3.5).
5. **Retropropagarea erorii** — tehnica de contabilitate care îi spune fiecărei ponderi cât din greșeală i se datorează (Secțiunea 3.6).

La final, vei fi calculat cu creionul un pas complet de antrenare — iar apoi vei vedea exact aceleași numere ieșind din aproximativ 60 de linii de Rust simplu (Secțiunea 3.7). După asta, niciun strat dintr-un Transformer modern nu va mai părea vreodată misterios.

## 3.1 De la neuronii biologici la aritmetică simplă (Neuronul Artificial)

La sfârșitul anilor 1940 și în anii 1950, pionieri ai informaticii precum Warren McCulloch, Walter Pitts și **Frank Rosenblatt** (creatorul **Perceptronului** în 1957) și-au pus o întrebare fascinantă: *Cum ia o decizie o celulă nervoasă din creier?*

Privit la microscop, un neuron biologic seamănă cu un copăcel microscopic alcătuit din trei zone:
1. **Dendritele** (ramurile de intrare) adună impulsuri electrice sosite de la celulele vecine. Unele conexiuni (*sinapse*) sunt puternice și sensibile (*influență pozitivă mare*), în timp ce altele temperează celula (*influență inhibitoare / negativă*).
2. **Corpul celular (*Soma*)** însumează toate semnalele primite. Cât timp sarcina electrică totală rămâne sub pragul natural de repaus al celulei, neuronul rămâne tăcut.
3. **Axonul** (firul de ieșire) transmite mai departe un impuls electric în clipa în care suma semnalelor depășește acel prag!

Lăsând deoparte biochimia, Rosenblatt a observat că un **neuron artificial** nu este nimic altceva decât **o rețetă aritmetică în patru pași**:

1. **Intrările (`x1, x2, ..., xn`):** Numere venite din lumea exterioară (valori de la senzori, luminozitatea pixelilor sau coordonatele unui cuvânt venite din stratul anterior).
2. **Ponderile (`w1, w2, ..., wn` — *weights*):** Câte un multiplicator reglabil pentru fiecare intrare, care stabilește cât de mult contează acea intrare.
3. **Pragul (`b` — *bias*):** O constantă adunată la total indiferent de intrări, care stabilește cât de ușor „se aprinde” neuronul.
4. **Suma Ponderată (`z`) și Activarea (`y`):** Mai întâi înmulțim fiecare intrare cu ponderea ei și adunăm pragul:
   $$ z = (w_1 \cdot x_1) + (w_2 \cdot x_2) + \dots + (w_n \cdot x_n) + b $$
   Apoi trecem scorul `z` printr-o **Funcție de Activare** $y = f(z)$ — o regulă scurtă care decide ce emite în final neuronul (Secțiunea 3.3 compară cele mai importante patru funcții).

![Anatomia unui Neuron Artificial — Sumă Ponderată, Prag (Bias) și Activare](../../assets/ai-manual/vec_ai_ch2_neuron_model_ro.svg)
*Figura 3.1 — Anatomia unui neuron artificial. Fiecare intrare `x` este înmulțită cu glisorul său de importanță `w`, adunată împreună cu pragul de bază (`bias b`) pentru a forma suma `z`, apoi trecută prin funcția de activare `f(z)` care produce ieșirea `y`.*

> [!TIP]
> **💡 Analogie — Un mixer audio de studio cu potențiometre de volum și prag de zgomot**
> Gândește-te la un neuron artificial ca la o consolă de mixaj audio cu 3 canale:
> - **Intrările (`x`)** sunt trei microfoane de pe scenă (voce, chitară, zgomotul sălii).
> - **Ponderile (`w`)** sunt **glisoarele de volum (*faders*)** pe care inginerul de sunet le ridică (`+3.0` pentru solist), le coboară (`0.0` pentru un microfon nefolosit) sau le inversează faza (`-1.0` pentru a anula un bruiaj).
> - **Pragul (`b` — *bias*)** este **pragul porții de zgomot (*noise gate*, `-2.5`)**, care ține boxele perfect tăcute pe timpul fâșâitului de fond până când muzica reală depășește pragul!

## 3.2 Ponderi și praguri: memoria care se poate învăța

Iată cea mai importantă idee din acest capitol: **codul neuronului nu se schimbă niciodată.** Rețeta „înmulțește, adună, îndoaie” este identică într-o rețea de jucărie și într-un model de `70B` din cloud. Tot ce a *învățat* vreodată o rețea — gramatică, sintaxă de cod, forma urechii unei pisici — este stocat într-un **singur loc: valorile numerice ale ponderilor și pragurilor sale.** Aceste numere *sunt* memoria. A antrena o rețea înseamnă, pur și simplu, a căuta valori bune pentru ele.

### Ponderile ca butoane de sensibilitate

Fiecare intrare `x` contribuie la sumă cu exact `w × x`. Asta face din fiecare pondere un **buton de sensibilitate** pentru o singură intrare:

| Valoarea ponderii | Ce face cu intrarea sa | Contribuția când `x = 1.0` |
| :--- | :--- | :---: |
| **Pozitivă mare** (`+3.0`) | **Amplifică:** „Când intrarea e activă, împinge puternic spre DA.” | `+3.0` |
| **Pozitivă mică** (`+0.5`) | **Sprijin moderat:** „Contează puțin spre DA.” | `+0.5` |
| **Aproape zero** (`0.01`) | **Ignoră:** „Intrarea aceasta aproape că nu contează.” | `+0.01` |
| **Negativă** (`-1.5`) | **Inhibă / veto:** „Când intrarea e activă, împinge spre NU.” | `-1.5` |

Dublarea unei ponderi dublează cât de mult îi pasă neuronului de acea intrare; schimbarea semnului transformă un susținător într-un adversar.

### Pragul ca nivel de declanșare

Pragul `b` se adună indiferent de intrări, așa că stabilește **câte dovezi îi trebuie neuronului ca să se activeze.** Cu regula simplă „activează-te dacă `z > 0`”, neuronul se aprinde atunci când intrările ponderate adunate depășesc valoarea `-b`:
- **`b = -2.5`:** Sceptic — se activează doar dacă dovezile adunate trec de `2.5`.
- **`b = 0`:** Neutru — orice dovadă pozitivă este suficientă.
- **`b = +1.0`:** Nerăbdător — se activează implicit, chiar fără dovezi, dacă intrările negative nu îl conving altfel.

### Exemplu calculat manual: *„Să-mi iau umbrela azi?”*

Să înlocuim literele din Figura 3.1 cu numere concrete și să verificăm fiecare înmulțire cu creionul — fără nicio „cutie neagră”!

Să presupunem că proiectezi pe **klastOS** un mic neuron asistent de dimineață care răspunde la o singură întrebare înainte să ieși pe ușă: **„Merită să iau umbrela cu mine azi?”** (`y = 1` înseamnă *Ia umbrela*, iar `y = 0` înseamnă *Las-o acasă*).

Neuronul citește **trei intrări meteo simple (`0` sau `1`)**:
- **`x1` (`nori_negri`):** `1.0` dacă cerul este acoperit de nori închiși, `0.0` dacă e senin.
- **`x2` (`prognoza_ploaie`):** `1.0` dacă buletinul meteo anunță ploaie, `0.0` dacă anunță timp uscat.
- **`x3` (`vant_puternic`):** `1.0` dacă suflă rafale puternice de vânt, `0.0` dacă atmosfera e calmă.

Privește acum **ponderile și pragul** alese (sau descoperite automat prin antrenare):
- **`w1 = +2.0`** *(Norii negri sunt un indiciu bun, dar nu orice nor aduce ploaie.)*
- **`w2 = +3.0`** *(Prognoza oficială de ploaie cântărește cel mai greu!)*
- **`w3 = -1.0`** *(Observă semnul minus! Pe vânt puternic, umbrela se dă peste cap — mai bine iei o geacă cu glugă dacă ploaia nu e sigură.)*
- **`b = -2.5`** *(Reținerea de bază: nimeni nu vrea să care umbrela degeaba pe soare, așa că dovezile pozitive trebuie să depășească `2.5` pentru ca `z > 0`!)*

Folosim aici cea mai simplă activare posibilă — **activare (`y = 1`) dacă `z > 0`, altfel neuronul rămâne oprit (`y = 0`)**. Să calculăm manual $z = (2.0 \cdot x_1) + (3.0 \cdot x_2) + (-1.0 \cdot x_3) - 2.5$ pentru **trei dimineți complet diferite**:

#### Dimineața A: Nori negri (`1`), Prognoză de ploaie (`1`) și Vânt puternic (`1`)
*(Acesta este exact scenariul ilustrat în Figura 3.1!)*
1. Înmulțim fiecare intrare cu ponderea sa:
   - Votul norilor: `2.0 × 1.0 = +2.0`
   - Votul prognozei: `3.0 × 1.0 = +3.0`
   - Penalizarea vântului: `-1.0 × 1.0 = -1.0`
2. Adunăm termenii împreună cu pragul `b = -2.5`:
   $$ z = 2.0 + 3.0 - 1.0 - 2.5 = \mathbf{+1.5} $$
3. Verificăm activarea (`z > 0`?): **`+1.5 > 0` $\rightarrow$ `y = 1` (*Ia umbrela!*)** Deși bate vântul (`-1.0`), norii negri plus prognoza de ploaie (`+5.0`) depășesc lejer atât penalizarea vântului, cât și pragul `-2.5`.

#### Dimineața B: Nori negri (`1`), Prognoză uscată (`0`), Fără vânt (`0`)
1. Suma ponderată:
   $$ z = (2.0 \cdot 1.0) + (3.0 \cdot 0.0) + (-1.0 \cdot 0.0) - 2.5 = 2.0 - 2.5 = \mathbf{-0.5} $$
2. Verificăm activarea (`z > 0`?): **`-0.5 < 0` $\rightarrow$ `y = 0` (*Lasă umbrela acasă!*)** Simplii nori (`+2.0`) nu reușesc să treacă singuri peste pragul de `2.5`.

#### Dimineața C: Cer încă senin (`0`), Prognoză de ploaie (`1`), Rafale puternice de vânt (`1`)
1. Suma ponderată:
   $$ z = (2.0 \cdot 0.0) + (3.0 \cdot 1.0) + (-1.0 \cdot 1.0) - 2.5 = 3.0 - 1.0 - 2.5 = \mathbf{-0.5} $$
2. Verificăm activarea (`z > 0`?): **`-0.5 < 0` $\rightarrow$ `y = 0` (*Renunță la umbrelă — ia o pelerină rezistentă la vânt!*)**

Ultima coloană a tabelului de mai jos anticipează Secțiunea 3.3: o activare netedă **sigmoidă** transformă același `z` într-un procent de încredere, în locul unui DA/NU brusc.

| Scenariul Dimineții | `(x1, x2, x3)` | Calcul (`2·x1 + 3·x2 - 1·x3 - 2.5`) | Scor Brut `z` | Decizia `y` (`z > 0`) | Încredere Sigmoidă |
| :--- | :---: | :--- | :---: | :--- | :---: |
| **A. Furtună anunțată + nori** | `(1, 1, 1)` | `+2.0 + 3.0 - 1.0 - 2.5` | **`+1.5`** | **`1` — Ia umbrela** | `82%` |
| **B. Înnorat, dar prognoză uscată** | `(1, 0, 0)` | `+2.0 + 0.0 + 0.0 - 2.5` | **`-0.5`** | **`0` — Las-o acasă** | `38%` |
| **C. Prognoză + vijelie puternică** | `(0, 1, 1)` | `+0.0 + 3.0 - 1.0 - 2.5` | **`-0.5`** | **`0` — Fără umbrelă** | `38%` |
| **D. Ploaie anunțată, fără vânt** | `(0, 1, 0)` | `+0.0 + 3.0 + 0.0 - 2.5` | **`+0.5`** | **`1` — Ia umbrela** | `62%` |

### Un singur buton rotit schimbă decizia

Urmează experimentul care arată ce înseamnă cu adevărat „a învăța”. Păstrăm intrările neschimbate și modificăm **un singur număr** pe rând:

1. **Întărim o pondere pozitivă.** Să zicem că locuiești într-un oraș unde norii negri aduc aproape mereu ploaie, deci `w1` ar trebui să fie `3.0`, nu `2.0`. Dimineața B devine $z = 3.0 - 2.5 = +0.5$, iar decizia trece de la **las-o acasă** la **ia umbrela**.
2. **Facem o pondere negativă și mai negativă.** Pornim de la Dimineața A (`z = +1.5`). Cu ponderea vântului `w3 = -2.0` obținem $z = 2.0 + 3.0 - 2.0 - 2.5 = +0.5$: tot *ia umbrela*. Cu `w3 = -3.0` obținem $z = -0.5$: acum vântul blochează umbrela prin veto.
3. **Mutăm pragul.** Păstrăm toate ponderile, dar facem neuronul mai prudent cu `b = -1.5`. Dimineața B devine $z = 2.0 - 1.5 = +0.5$, iar decizia trece la **ia umbrela**.

| Experiment | Numărul modificat | Dimineața | `z` înainte | `z` după | Decizia |
| :--- | :--- | :---: | :---: | :---: | :--- |
| **1. Norii contează mai mult** | `w1: 2.0 → 3.0` | B | `-0.5` | `+0.5` | Acasă **→ Ia** |
| **2a. Vântul contează mai mult** | `w3: -1.0 → -2.0` | A | `+1.5` | `+0.5` | Ia (neschimbat) |
| **2b. Vântul are drept de veto** | `w3: -1.0 → -3.0` | A | `+1.5` | `-0.5` | Ia **→ Acasă** |
| **3. O persoană mai prudentă** | `b: -2.5 → -1.5` | B | `-0.5` | `+0.5` | Acasă **→ Ia** |

Nici intrările, nici codul nu s-au schimbat — doar numerele stocate. **Exact asta face antrenarea:** rotește mii (sau miliarde) de asemenea butoane cu cantități infime, până când deciziile rețelei se potrivesc cu răspunsurile corecte din exemplele de antrenare. Restul capitolului explică *cum* își dă seama calculatorul în ce sens să rotească fiecare buton.

> [!NOTE]
> **🔍 Sub capotă — Neuronul-umbrelă în `crates/klast-ai`**
> Suma ponderată este o singură funcție ajutătoare, `neuron_weighted_sum`, din `crates/klast-ai/src/lib.rs`. Schimbarea unei singure ponderi din tablou inversează decizia exact ca în Experimentul 1:
>
> ```rust
> use klast_ai::neuron_weighted_sum;
>
> let x = [1.0, 0.0, 0.0]; // Dimineata B
> let w = [2.0, 3.0, -1.0];
> let z = neuron_weighted_sum(&x, &w, -2.5); // -0.5
> let take_umbrella = z > 0.0;              // false
>
> let w_learned = [3.0, 3.0, -1.0]; // w1: 2 -> 3
> let z2 = neuron_weighted_sum(&x, &w_learned, -2.5);
> // z2 = +0.5 -> take_umbrella = true
> ```

## 3.3 Funcțiile de activare: de ce liniaritatea nu e de ajuns

Un singur neuron poate cântări dovezi, dar are o limită geometrică strictă. Ca s-o vedem — și ca să înțelegem de ce funcția de activare este remediul — avem nevoie de o enigmă celebră.

### Enigma `XOR`: un singur neuron poate trasa doar o linie dreaptă

La începutul anilor 1960, entuziasmul din jurul Perceptronului era atât de mare încât presa vremii anunța mașini gânditoare în câteva luni. Apoi, în 1969, Marvin Minsky și Seymour Papert au publicat o demonstrație matematică celebră care arăta că **un singur neuron artificial eșuează complet pe una dintre cele mai simple porți logice din electronica digitală: `XOR` (*SAU Exclusiv*)!**

Amintește-ți cum funcționează `XOR` — exact ca **lumina de pe casa scării** comandată de două întrerupătoare cap-scară (`x1` la parter, `x2` la etaj). Becul este **APRINS (`1`)** când *doar unul* dintre întrerupătoare este acționat (`(0, 1)` sau `(1, 0)`), dar este **STINS (`0`)** atât când ambele sunt jos `(0, 0)`, **cât și** când ambele sunt sus `(1, 1)`:

![De ce Contează Straturile Ascunse și Funcțiile de Activare — Enigma XOR](../../assets/ai-manual/vec_ai_ch2_xor_layers_ro.svg)
*Figura 3.2 — Stânga: Un singur neuron calculează `w1·x1 + w2·x2 + b = 0`, putând trasa doar o singură linie dreaptă — imposibil de separat `(0,1)` și `(1,0)` simultan de `(0,0)` și `(1,1)`. Dreapta: Adăugarea unui Strat Ascuns cu 2 neuroni (`h1, h2`) și Funcții de Activare neliniare îndoaie frontiera de decizie într-un culoar diagonal care izolează curat `XOR = 1`.*

Privește panoul din stânga al Figurii 3.2. Frontiera de decizie a unui singur neuron cu două intrări (`w1*x1 + w2*x2 + b = 0`) este, geometric, ecuația de gimnaziu a **unei singure linii drepte**. Încearcă să așezi o riglă dreaptă peste acel pătrat astfel încât ambele cercuri portocalii (**`1`**) să rămână de o parte a riglei, iar ambele cercuri albe (**`0`**) de cealaltă parte. **Este imposibil!** Orice tăietură dreaptă care unește `(0, 1)` cu `(1, 0)` lasă fie `(0, 0)`, fie `(1, 1)` pe partea greșită.

### Straturile ascunse: o echipă de neuroni simpli

Soluția începe cu munca în echipă. În loc să cerem unui singur neuron să rezolve totul dintr-un salt, introducem o echipă intermediară de neuroni numită **Strat Ascuns (*Hidden Layer*)** (`h1` și `h2` — numit „ascuns” doar fiindcă se află *între* intrările vizibile și ieșirea finală):
- Neuronul ascuns **`h1`** învață regula *„Cel puțin un întrerupător este pornit”* (poarta `SAU` — linia punctată de jos).
- Neuronul ascuns **`h2`** învață regula *„Nu sunt AMBELE întrerupătoare pornite simultan”* (poarta `NAND` — linia punctată de sus).
- Neuronul final **`y`** verifică simplu *„Sunt `h1` ȘI `h2` de acord?”*, decupând banda diagonală galbenă din mijloc.

Dar în acest plan se ascunde o capcană — și ea este motivul pentru care există funcțiile de activare.

### De ce straturile liniare suprapuse se prăbușesc într-o singură dreaptă

Un strat care doar **înmulțește și adună** se numește **liniar**: dacă îi desenezi ieșirea în funcție de intrare, obții mereu o linie dreaptă. Ce se întâmplă dacă suprapunem trei asemenea straturi, fără nicio funcție de activare între ele?

- Stratul 1: `h1 = 2·x + 1`
- Stratul 2: `h2 = 3·h1 + 4`
- Stratul 3: `y = -0.5·h2 + 2`

Înlocuim fiecare strat în următorul, cu algebră de gimnaziu:

$$ y = -0.5 \cdot (3 \cdot (2x + 1) + 4) + 2 = -0.5 \cdot (6x + 7) + 2 = -3x - 1.5 $$

Trei straturi, nouă numere de reglat — iar rezultatul este **o singură linie dreaptă**, `y = -3x - 1.5`, pe care ar fi putut-o calcula un singur neuron. Verifică pe valori concrete:

| Intrarea `x` | Stratul 1 `h1` | Stratul 2 `h2` | Stratul 3 `y` | Un singur neuron `-3x - 1.5` |
| :---: | :---: | :---: | :---: | :---: |
| `0` | `1` | `7` | **`-1.5`** | **`-1.5`** |
| `1` | `3` | `13` | **`-4.5`** | **`-4.5`** |
| `2` | `5` | `19` | **`-7.5`** | **`-7.5`** |

Nu este o coincidență a acestor numere. **Orice** lanț de straturi care doar înmulțesc și adună — zece straturi sau o mie — se simplifică mereu la forma `y = a·x + c`. (Când fiecare strat are mai multe intrări, ponderile lui formează un tabel numit *matrice*, iar produsul a zece matrici este tot o singură matrice.) O rețea cu zece straturi fără funcții de activare este doar un neuron foarte scump — și tot nu poate rezolva `XOR`.

Acum introducem o îndoire. Punem o activare `ReLU` (definită mai jos: „înlocuiește valorile negative cu zero”) după Stratul 1, deci `h1 = max(0, 2·x + 1)`. Aceeași algebră dă acum `y = -1.5·max(0, 2·x + 1)`:
- Pentru orice `x` sub `-0.5`, îndoirea produce `0`, așa că `y` rămâne plat la `0`.
- Pentru `x` peste `-0.5`, `y` coboară cu panta `-3` (`x = 0` dă `-1.5`; `x = 1` dă `-4.5`).

Două pante diferite unite printr-un cot: **nu mai este o linie dreaptă.** Fiecare funcție de activare adaugă o asemenea balama, iar cu suficienți neuroni ascunși aceste balamale pot aproxima aproape orice frontieră curbă — inclusiv culoarul `XOR`.

> [!TIP]
> **💡 Analogie — Foi de sticlă vs. rigle cu balamale**
> Suprapune zece foi plane de sticlă și vei obține tot ceva plat — oricât le-ai stivui, nu iese un bol curbat. Funcțiile de activare sunt **balamalele** dintre foi: leagă zece rigle drepte *cu* balamale între ele și vei putea îndoi lanțul în jurul oricărui colț.

### Cele patru funcții de activare esențiale

Orice funcție de activare primește suma ponderată `z` și întoarce un singur număr. Ele diferă prin *formă* — și, esențial pentru învățare, prin **pantă**: cât de mult se schimbă ieșirea când `z` se modifică puțin. Secțiunea 3.5 va arăta că panta este singurul semnal pe care îl are o rețea pentru a decide în ce sens să-și ajusteze ponderile, deci o funcție fără o pantă utilizabilă nu poate învăța.

![Patru Funcții de Activare Esențiale — Treaptă, Sigmoidă, ReLU și SiLU](../../assets/ai-manual/vec_ai_ch2_activations_ro.svg)
*Figura 3.3 — Cele patru funcții de activare, desenate pentru `z` între `-4` și `+4`. Funcția treaptă sare brusc; sigmoida comprimă lin valorile în `(0, 1)`; ReLU lasă valorile pozitive neschimbate; SiLU (folosită în Nano-Transformer-ul `klast-ai`) urmează forma lui ReLU, dar rămâne netedă, coborând lin la `-0.28` în jurul lui `z = -1.28` (linia portocalie punctată arată ReLU pentru comparație).*

**1. Funcția treaptă — întrerupătorul clasic pornit/oprit.**
$f(z) = 1$ dacă $z > 0$, altfel $f(z) = 0$. Aceasta este regula folosită pentru umbrelă și în Perceptronul original al lui Rosenblatt. Este perfectă pentru a *folosi* un neuron reglat de mână, dar foarte proastă pentru *învățare*: ieșirea este plată peste tot, cu excepția unui singur salt brusc, deci panta ei este `0` de ambele părți. Dacă împingi puțin o pondere, ieșirea nu se schimbă deloc — până când, deodată, sare. Algoritmul de învățare nu primește niciun indiciu de tip „cald / rece” despre direcția care ajută.

**2. Funcția sigmoidă — o curbă netedă în formă de S, pentru probabilități.**
$\sigma(z) = \frac{1}{1 + e^{-z}}$, unde $e \approx 2.718$ este numărul lui Euler. Un `z` foarte negativ dă o ieșire apropiată de `0`, un `z` foarte pozitiv dă o ieșire apropiată de `1`, iar `z = 0` cade exact pe `0.5`. Ieșirea este mereu strict între `0` și `1`, de aceea sigmoida este ideală pentru răspunsuri de tip „cât de sigur sunt?”: scorul umbrelei `z = +1.5` devine `σ(1.5) = 0.82`, adică un vot de 82% pentru umbrelă. Panta ei are o formulă simplă, $\sigma(z) \cdot (1 - \sigma(z))$, cu maximul `0.25` la `z = 0`. Slăbiciunea ei este **saturația**: departe de zero, curba devine aproape plată (la `z = 4` panta este doar `0.018`), așa că în stive foarte adânci semnalul de învățare se stinge — fenomen numit *gradient care dispare* (*vanishing gradient*). Laboratorul nostru `XOR` folosește sigmoida pentru că o rețea cu 2 straturi este mult prea scurtă ca acest lucru să conteze.

**3. ReLU (*Rectified Linear Unit*, unitate liniară rectificată) — rapidă și simplă.**
$f(z) = \max(0, z)$: valorile negative devin `0`, cele pozitive trec neschimbate. Costă o singură comparație (`relu` din `crates/klast-ai/src/lib.rs`), iar panta ei este exact `1` pentru orice intrare pozitivă, așa că semnalele de învățare traversează zeci de straturi fără să se stingă. Această combinație a făcut din ReLU activarea implicită a învățării adânci moderne începând cu aproximativ 2012. Singurul ei defect: un neuron al cărui `z` este negativ pentru toate exemplele emite `0` pentru totdeauna, are panta `0` și nu mai învață nimic — un neuron „mort”.

**4. SiLU / Swish — varianta netedă și modernă a lui ReLU.**
$f(z) = z \cdot \sigma(z)$: intrarea înmulțită cu propria încredere sigmoidă. Pentru `z` mare și pozitiv se comportă ca ReLU (`σ(z) ≈ 1`, deci ieșirea este `≈ z`); pentru `z` mare și negativ scade lin spre `0`. Între ele, lasă să treacă valorile negative mici sub forma unei adâncituri blânde (minimul `-0.28` la `z ≈ -1.28`), în loc să le taie brusc, și are o pantă utilizabilă peste tot — deci niciun neuron nu „moare” brusc. Aceasta este activarea din blocul **`SwiGLU`** al rețelei cu alimentare înainte din Nano-Transformer-ul nostru: funcția `silu` din `crates/klast-ai/src/ops.rs`, apelată în `swiglu_ffn_step` (`crates/klast-ai/src/transformer.rs`), pe care Capitolul 11 o explorează în detaliu.

Compară cele patru funcții cu un calculator de buzunar:

| Intrarea `z` | `-2` | `-1` | `0` | `+1` | `+2` |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **Treaptă** | `0` | `0` | `0` | `1` | `1` |
| **Sigmoidă** | `0.119` | `0.269` | `0.500` | `0.731` | `0.881` |
| **ReLU** | `0` | `0` | `0` | `1` | `2` |
| **SiLU** | `-0.238` | `-0.269` | `0` | `0.731` | `1.762` |

| Funcția | Domeniul ieșirii | Panta (semnalul de învățare) | Unde o găsești în `klastOS` |
| :--- | :--- | :--- | :--- |
| **Treaptă** | `0` sau `1` | `0` peste tot — nu poate învăța prin gradient | Neuronul-umbrelă reglat manual (Secțiunea 3.2) |
| **Sigmoidă** | `(0, 1)` | Maxim `0.25`, se stinge la extreme | `sigmoid` în `tiny_xor.rs` (Secțiunea 3.7) |
| **ReLU** | `[0, ∞)` | `1` dacă `z > 0`, altfel `0` | `relu` în `crates/klast-ai/src/lib.rs` |
| **SiLU** | `[-0.28, ∞)` | Netedă peste tot | `silu` în `ops.rs` → `swiglu_ffn_step` |

> [!NOTE]
> **🔍 Sub capotă — Toate cele patru funcții de activare în Rust**
> Fiecare activare este o funcție minusculă. (`silu` din `ops.rs` este scrisă ca `x / (1.0 + exp_f32(-x))`, care dă exact aceeași valoare ca `z * sigmoid(z)`.)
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

## 3.4 Funcțiile de pierdere: cât de mult greșim?

În Secțiunea 3.2 am ales *noi* ponderile umbrelei, după bunul-simț. Un Nano-Transformer are **`386.176`** de parametri, iar un LLM din cloud are miliarde — niciun om nu ar putea regla manual atâtea butoane. Ca să se poată îmbunătăți singură, o rețea are nevoie mai întâi de un arbitru cinstit: o **funcție de pierdere** (*loss function*, numită și *funcție de eroare*), care comprimă toate greșelile rețelei într-un **singur număr nenegativ**. O pierdere de `0` înseamnă predicții perfecte; o pierdere mai mare înseamnă predicții mai proaste. De aici înainte, „a învăța” are un sens precis: **modifică ponderile astfel încât acest număr să scadă.**

Două funcții de pierdere acoperă tot ce găsești în această carte.

### Eroarea pătratică medie (MSE): pentru predicția numerelor

Când răspunsul rețelei este un număr — cum este ieșirea noastră `XOR`, care ar trebui să fie `0` sau `1` — măsurăm diferența dintre predicția `y` și ținta corectă `t`, o ridicăm la pătrat și facem media pe toate cele `N` exemple (*Mean Squared Error*, MSE):

$$ \text{MSE} = \frac{1}{N} \sum_{i=1}^{N} (y_i - t_i)^2 $$

Să presupunem că o rețea `XOR` neantrenată face aceste patru estimări:

| Intrarea | Predicția `y` | Ținta `t` | Eroarea `y - t` | Eroarea la pătrat |
| :---: | :---: | :---: | :---: | :---: |
| `(0, 0)` | `0.72` | `0` | `+0.72` | `0.5184` |
| `(0, 1)` | `0.40` | `1` | `-0.60` | `0.3600` |
| `(1, 0)` | `0.55` | `1` | `-0.45` | `0.2025` |
| `(1, 1)` | `0.30` | `0` | `+0.30` | `0.0900` |
| **Total** | | | | **`1.1709`** |

Împărțind totalul la `4` obținem **`MSE = 0.293`**. De ce ridicăm erorile la pătrat în loc să le adunăm simplu?
- **Semnele nu se pot anula.** Erorile brute `+0.72` și `-0.60` s-ar anula parțial, ascunzând două greșeli reale. Pătratele sunt mereu pozitive.
- **Greșelile mari costă mult mai mult.** O eroare de `0.1` costă `0.01`, dar o eroare de `0.9` costă `0.81` — de nouă ori eroarea, de optzeci și una de ori penalizarea. Rețeaua este împinsă să-și corecteze mai întâi cele mai grave greșeli.

Programul nostru `XOR` din Secțiunea 3.7 calculează exact acest lucru: `loss = (y - t) * (y - t)` pentru fiecare exemplu, și afișează `total_loss`, suma pe toate cele patru exemple (de patru ori MSE — același obiectiv, doar fără împărțirea finală).

### Pierderea prin entropie încrucișată (*Cross-Entropy*): pentru alegerea următorului token

Un model de limbaj nu emite un singur număr — el emite o **probabilitate pentru fiecare token din vocabular** (`192` pentru Nano-Transformer-ul nostru; Capitolul 6 arată cum produce *Softmax* aceste procente). Exact unul dintre acești tokeni este următorul token adevărat din textul de antrenare. **Pierderea prin entropie încrucișată** se uită doar la probabilitatea `p` pe care modelul a acordat-o acelui token corect:

$$ L = -\ln(p_{\text{corect}}) $$

Aici `ln` este *logaritmul natural*, operația inversă ridicării lui $e$ la o putere (`ln(1) = 0`, iar valoarea devine enorm de negativă pe măsură ce intrarea se apropie de `0`). Numele vine din teoria informației, unde *entropia* măsoară surpriza medie: entropia încrucișată arată cât de surprins a fost modelul de răspunsul corect. (Atenție la o confuzie frecventă: termenul este *entropie*, nu *entalpie* — entalpia este o mărime din termodinamică.)

| Probabilitatea dată tokenului corect | Pierderea `-ln(p)` | Verdict |
| :---: | :---: | :--- |
| `0.99` | `0.010` | Sigur și corect — penalizare aproape nulă |
| `0.70` | `0.357` | Corect, cu oarecare îndoială |
| `0.50` | `0.693` | Dat cu banul |
| `0.20` | `1.609` | Mai degrabă greșit |
| `0.01` | `4.605` | Sigur pe sine și greșit — penalizare mare |
| `1/192 = 0.0052` | `5.257` | Ghicire pur aleatorie între 192 de tokeni |

Ultimul rând te ajută să citești un jurnal real de antrenare. Când pornește `tools/train_nano/train.py` (Capitolul 11), pierderea este `5.8187` — puțin *mai rea* decât ghicirea aleatorie, pentru că ponderile inițiale aleatorii sunt sigure pe ele și greșite pentru câțiva tokeni. După `800` de pași ajunge la `0.0584`, iar cum `e^(-0.0584) ≈ 0.94`, modelul acordă acum tokenului corect în medie o probabilitate de aproximativ **94%** pe poveștile de antrenare.

> [!TIP]
> **💡 Analogie — Notarea unui meteorolog**
> Judecă un meteorolog după câtă probabilitate a acordat vremii care *chiar a venit*. A spune „70% ploaie” într-o zi ploioasă aduce o penalizare mică. A spune „99% soare” în ziua unei averse aduce una uriașă. Entropia încrucișată este exact această regulă de notare: răsplătește încrederea bine calibrată și pedepsește cel mai aspru greșelile făcute cu prea multă siguranță.

| | Eroarea pătratică medie | Entropia încrucișată |
| :--- | :--- | :--- |
| **Se folosește când răspunsul este…** | Un număr (de ex. `0` sau `1`) | O alegere din mai multe (următorul token) |
| **Formula** | `(y - t)²`, mediată | `-ln(p_corect)` |
| **Unde o găsești** | `crates/klast-ai/examples/tiny_xor.rs` | `tools/train_nano/train.py` și `c_trainer.c` |

## 3.5 Coborârea pe gradient: căutarea fundului văii legat la ochi

Acum avem un arbitru. Următoarea întrebare: **în ce sens trebuie mutată fiecare pondere pentru ca pierderea să scadă, și cu cât?**

### Muntele în ceață

Imaginează-ți pierderea ca pe un relief. Fiecare reglaj posibil al ponderilor este un punct pe teren, iar altitudinea în acel punct este pierderea. A antrena înseamnă a găsi fundul celei mai joase văi. Problema: stai într-o ceață deasă, fără hartă. Nu poți vedea valea — dar *poți* simți înclinarea terenului sub tălpi.

Așa că faci singurul lucru rezonabil: **simți în ce parte coboară terenul, faci un pas în acea direcție și repeți.** Acesta este întregul algoritm. Înclinarea de sub tălpi se numește **gradient** (panta pierderii în raport cu o pondere), iar procedura se numește **coborâre pe gradient** (*gradient descent*). O rețea reală are câte o direcție pentru fiecare pondere — `386.176` pentru Nano-Transformer-ul nostru — dar regula este aceeași pentru fiecare: *dacă împing această pondere puțin în sus, pierderea crește sau scade, și cât de abrupt?*

### Regula de actualizare

Fiecare pondere este actualizată cu aceeași formulă de o linie:

$$ w_{\text{nou}} = w_{\text{vechi}} - \text{lr} \times \text{gradient} $$

- Dacă gradientul este **pozitiv** (creșterea lui `w` ar crește pierderea), scăderea lui mută `w` **în jos**.
- Dacă gradientul este **negativ** (creșterea lui `w` ar reduce pierderea), scăderea unui număr negativ mută `w` **în sus**.
- **`lr`**, **rata de învățare** (*learning rate*), este lungimea pasului: cât de departe mergi de fiecare dată.

Semnul minus înseamnă pur și simplu „mergi în sens opus urcușului”.

### Exemplu calculat: o singură pondere, o singură vale

Să folosim cel mai mic relief posibil: o singură pondere `w`, cu pierderea $L(w) = (w - 3)^2$. Fundul văii este evident la `w = 3` (pierdere `0`), dar să ne prefacem că nu-l vedem și să-l lăsăm pe algoritm să-l găsească. Panta acestei curbe este `2·(w - 3)`. O poți verifica „pipăind terenul”: la `w = 0` pierderea este `9`; mută-te la `w = 0.01` și pierderea scade la `8.9401`, o schimbare de `-0.0599` pentru un pas de `0.01` — o pantă de aproximativ `-6`, exact cât dă `2·(0 - 3)`.

Pornim de la `w = 0`, cu rata de învățare `lr = 0.1`:

| Pasul | `w` curent | Panta `2(w - 3)` | Actualizarea `w - 0.1 × pantă` | Pierderea după |
| :---: | :---: | :---: | :---: | :---: |
| 1 | `0.000` | `-6.000` | `0.000 + 0.600 = 0.600` | `5.76` |
| 2 | `0.600` | `-4.800` | `0.600 + 0.480 = 1.080` | `3.69` |
| 3 | `1.080` | `-3.840` | `1.080 + 0.384 = 1.464` | `2.36` |
| 4 | `1.464` | `-3.072` | `1.464 + 0.307 = 1.771` | `1.51` |
| 5 | `1.771` | `-2.458` | `1.771 + 0.246 = 2.017` | `0.97` |

Observă că pașii se micșorează singuri: pe măsură ce terenul se aplatizează lângă fundul văii, panta scade, deci și pasul devine mai scurt. Fiecare pas acoperă exact 20% din distanța rămasă până la `w = 3`.

![Coborârea pe Gradient într-o Vale a Erorii — De ce Contează Rata de Învățare](../../assets/ai-manual/vec_ai_ch2_gradient_descent_ro.svg)
*Figura 3.4 — Coborârea pe gradient în valea erorii `L(w) = (w - 3)²`, pornind mereu de la `w = 0`. Stânga: `lr = 0.1` coboară constant până pe fundul văii. Mijloc: `lr = 1.1` sare peste fundul văii și aterizează tot mai sus pe peretele opus. Dreapta: `lr = 0.01` face pași atât de mici încât abia se mișcă.*

### Alegerea ratei de învățare: prea mare, prea mică, potrivită

| Rata de învățare | Primele valori ale lui `w` | `w` după 100 de pași | Ce se întâmplă |
| :---: | :--- | :---: | :--- |
| **`1.1`** (prea mare) | `0 → 6.60 → -1.32 → 8.18 → -3.22` | Explodează | Fiecare salt depășește fundul văii și aterizează mai sus pe peretele opus — de 1,2 ori mai departe de fiecare dată. Pierderea *crește* la nesfârșit. |
| **`0.1`** (potrivită) | `0 → 0.60 → 1.08 → 1.46 → 1.77` | `3.0000` | Pași fermi, tot mai scurți, care se opresc exact pe fundul văii. |
| **`0.01`** (prea mică) | `0 → 0.06 → 0.12 → 0.18 → 0.23` | `2.6021` | Fiecare pas merge în direcția bună, dar după 100 de pași tot n-am ajuns. |

Reliefurile reale ale erorii au milioane de dimensiuni și sunt mult mai accidentate decât acest bol ordonat, așa că rata de învățare se reglează experimental. Laboratorul nostru `XOR` folosește `lr = 0.8` (pantele sigmoidei sunt mici, deci un pas mai mare funcționează bine acolo), în timp ce `train.py` pornește Nano-Transformer-ul cu o rată de învățare minusculă, o „încălzește” până la circa `0.002`, apoi o „răcește” din nou — poți urmări coloana `lr` schimbându-se în jurnalul de antrenare din Capitolul 11. Optimizatorul folosit acolo, **`AdamW`**, este o coborâre pe gradient rafinată care adaptează lungimea pasului separat pentru fiecare pondere.

> [!TIP]
> **💡 Analogie — Coborârea unei văi de munte prin ceață**
> - **Rată de învățare prea mare:** faci salturi uriașe, treci în zbor peste pârâul din fundul văii și aterizezi mai sus pe versantul opus — apoi sari înapoi și mai sus.
> - **Rată de învățare prea mică:** înaintezi câte un centimetru. Mergi în direcția bună, dar se lasă noaptea înainte să ajungi în vale.
> - **Rată potrivită:** pași hotărâți pe pantele abrupte de sus, care se scurtează firesc pe măsură ce terenul se netezește lângă pârâu.

## 3.6 Retropropagarea erorii: împărțirea vinei de la coadă spre cap

Coborârea pe gradient are nevoie de o pantă pentru **fiecare** pondere. Pentru o singură pondere într-un bol ordonat a fost ușor. Dar rețeaua noastră `XOR` are nouă parametri, împărțiți pe două straturi. Când ieșirea este greșită, de unde știm cât a contribuit fiecare — mai ales ponderile din stratul ascuns, care nu ating direct ieșirea?

### Problema: care dintre cele nouă butoane a provocat greșeala?

Soluția „cu forța” ar fi să împingi fiecare pondere separat și să rulezi din nou toată rețeaua, ca să vezi cum se schimbă pierderea. Asta costă cam o parcurgere completă în plus pentru fiecare pondere: acceptabil pentru `9` ponderi, imposibil pentru `386.176` (sute de mii de parcurgeri complete pentru *un singur* pas de antrenare) și absurd pentru un model de `70B`. **Retropropagarea erorii** (*backpropagation* — propagarea înapoi a erorilor, popularizată în 1986 de Rumelhart, Hinton și Williams) calculează **toate** pantele într-o singură parcurgere înapoi, care costă aproximativ cât o parcurgere înainte. Ea este motivul pentru care antrenarea rețelelor mari este posibilă.

### Regula lanțului: ratele se înmulțesc de-a lungul drumului

Retropropagarea se sprijină pe o singură idee din analiza matematică, numită **regula lanțului** (*chain rule*), cel mai ușor de înțeles cu ajutorul unor roți dințate. Dacă roata A învârte roata B de două ori mai repede, iar roata B învârte roata C de trei ori mai repede, atunci roata A învârte roata C de `2 × 3 = 6` ori mai repede. **Când un efect se transmite de-a lungul unui lanț, ratele se înmulțesc.**

O pondere influențează pierderea exact printr-un asemenea lanț: pondere → sumă ponderată → activare → stratul următor → … → predicție → pierdere. Fiecare verigă are o rată (pantă) locală simplă. Le înmulțim de-a lungul drumului și obținem gradientul acelei ponderi. Iată toate verigile rețelei noastre `XOR` de tip 2-2-1:

| Veriga din lanț | Rata locală (panta) | De ce |
| :--- | :--- | :--- |
| `loss = (y - t)²` → `y` | `2(y - t)` | Panta unui pătrat |
| `y = σ(z_o)` → `z_o` | `y(1 - y)` | Formula pantei sigmoidei (Secțiunea 3.3) |
| `z_o = wo[0]·h[0] + wo[1]·h[1] + bo` → `wo[i]` | `h[i]` | Într-un produs, rata este celălalt factor |
| `z_o` → `h[i]` | `wo[i]` | Aceeași regulă, invers |
| `h[i] = σ(z_h[i])` → `z_h[i]` | `h[i](1 - h[i])` | Din nou formula pantei sigmoidei |
| `z_h[i] = wh[i][0]·x[0] + wh[i][1]·x[1] + bh[i]` → `wh[i][j]` | `x[j]` | Celălalt factor |
| Orice sumă → pragul ei (`bo`, `bh[i]`) | `1` | O constantă adunată mută suma unu-la-unu |

De aici înainte folosim exact numele variabilelor din programul Rust din Secțiunea 3.7: intrările `x[0]` și `x[1]`, ponderile ascunse `wh[i][j]` și pragurile `bh[i]`, sumele ascunse `z_h[i]` și ieșirile `h[i]`, ponderile de ieșire `wo[i]` și pragul `bo`, suma de ieșire `z_o`, predicția `y`, ținta `t` și rata de învățare `lr`.

### Pasul 1: Propagarea înainte (*Forward Pass*)

Luăm un singur exemplu de antrenare, `x = (1, 0)` cu ținta `t = 1`, și ponderile inițiale ale rețelei din `tiny_xor.rs`. **Propagarea înainte** rulează pur și simplu rețeaua de la stânga la dreapta:

1. **Neuronul ascuns 0:** `z_h[0] = 0.71·1 + (-0.83)·0 + (-0.25) = 0.460`, deci `h[0] = σ(0.460) = 0.613`.
2. **Neuronul ascuns 1:** `z_h[1] = (-0.64)·1 + 0.79·0 + (-0.18) = -0.820`, deci `h[1] = σ(-0.820) = 0.306`.
3. **Neuronul de ieșire:** `z_o = 1.15·0.613 + 1.08·0.306 + (-0.45) = 0.585`, deci `y = σ(0.585) = 0.642`.
4. **Pierderea:** `loss = (0.642 - 1)² = 0.128`.

Rețeaua spune `0.642` acolo unde răspunsul este `1`: prea puțin.

![Un Pas de Antrenare în Rețeaua XOR — Propagare Înainte, Apoi Vina Curge Înapoi](../../assets/ai-manual/vec_ai_ch2_backprop_ro.svg)
*Figura 3.5 — Un pas complet de antrenare pe exemplul `x = (1, 0)`, cu ținta `t = 1`. Propagarea înainte (săgeata de sus) calculează `y = 0.642` și `loss = 0.128`; retropropagarea (săgeata de jos) trimite vina `dy` către ieșire și `dh[0]`, `dh[1]` către neuronii ascunși. Conexiunile punctate poartă intrarea `x[1] = 0`, așa că ponderile lor nu primesc nicio vină la acest exemplu.*

### Pasul 2: Retropropagarea (*Backward Pass*)

Acum parcurgem lanțul de la dreapta la stânga, înmulțind ratele locale pe drum.

1. **Vina la ieșire.** Înmulțim primele două verigi: `dy = 2(y - t)·y(1 - y) = 2(-0.358)·0.230 = -0.164`. Acesta este cât se schimbă pierderea la o creștere cu o unitate a lui `z_o`. Semnul minus spune că *creșterea lui `z_o` ar reduce pierderea* — rețeaua vrea aici o ieșire mai mare.
2. **Ponderile de ieșire.** Gradientul fiecărei ponderi de ieșire este `dy` înmulțit cu semnalul care trece prin ea: `grad wo[0] = dy·h[0] = -0.164·0.613 = -0.101` și `grad wo[1] = -0.164·0.306 = -0.050`. Pragul de ieșire primește `grad bo = dy = -0.164`. Observă **vina proporțională**: `h[0]` era activ de aproximativ două ori mai puternic decât `h[1]`, deci `wo[0]` primește cam de două ori mai multă vină.
3. **Vina la neuronii ascunși.** Trimitem vina ieșirii înapoi prin fiecare conexiune, apoi prin fiecare sigmoidă ascunsă: `dh[0] = dy·wo[0]·h[0](1 - h[0]) = -0.164·1.15·0.237 = -0.045` și `dh[1] = -0.164·1.08·0.212 = -0.038`.
4. **Ponderile ascunse.** Gradientul fiecărei ponderi ascunse este vina neuronului ei înmulțită cu intrarea: `grad wh[i][j] = dh[i]·x[j]`. Cum `x[0] = 1`, ponderile de la intrarea `0` primesc `-0.045` și `-0.038`. Cum `x[1] = 0`, ponderile de la intrarea `1` primesc **exact zero**: o intrare tăcută nu poate fi vinovată de greșeală. Pragurile ascunse primesc `grad bh[i] = dh[i]`.

### Pasul 3: Actualizarea tuturor ponderilor

În final, coborârea pe gradient aplică `w_nou = w_vechi - lr × gradient` tuturor celor nouă parametri, cu `lr = 0.8`:

| Parametrul | Valoarea veche | Gradientul | Valoarea nouă (`vechi - 0.8 × grad`) |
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

Rulăm din nou propagarea înainte cu noile ponderi: predicția crește de la `0.642` la **`0.693`**, iar pierderea scade de la `0.128` la **`0.094`** — o îmbunătățire de 26% după un singur pas. Repetă asta pentru fiecare exemplu, de mii de ori, și rețeaua învață `XOR`.

O regulă practică este esențială: **calculează mai întâi toată vina, cu ponderile vechi, și abia apoi actualizează.** Vina ascunsă `dh[i]` are nevoie de valoarea *veche* a lui `wo[i]`; dacă ai actualiza `wo` mai întâi, ai împărți vina folosind numere greșite. Programul Rust de mai jos calculează `dy` și `dh` înainte de bucla de actualizare exact din acest motiv.

> [!TIP]
> **💡 Analogie — Împărțirea proporțională a vinei într-o firmă**
> O reclamație de la un client (pierderea) ajunge la managerul de departament (neuronul de ieșire). Managerul nu îi învinovățește pe toți în mod egal: fiecare șef de echipă răspunde proporțional cu cât a influențat munca echipei sale produsul final (`wo[i]` înmulțit cu cât de activ a fost `h[i]`). Fiecare șef de echipă împarte apoi partea *sa* de vină între propriii colegi, după aceeași regulă (`x[j]`). Cine nu a contribuit deloc la produs (o intrare egală cu `0`) nu primește nicio vină.

## 3.7 Prima ta rețea neuronală în Rust: învățarea porții `XOR`

Să demonstrăm că nu există nicio vrajă ascunsă în spatele bibliotecilor uriașe precum PyTorch sau TensorFlow. În acest depozit, la calea `crates/klast-ai/examples/tiny_xor.rs`, găsești o **rețea neuronală completă pe 2 straturi** (`2 intrări → 2 neuroni ascunși → 1 ieșire`, `9` ponderi și praguri în total), scrisă în aproximativ 60 de linii de Rust fără nicio dependență externă. Fiecare variabilă corespunde unu-la-unu ecuațiilor pe care tocmai le-ai calculat de mână:

| Simbolul din carte | Variabila Rust | Semnificația | Secțiunea |
| :--- | :--- | :--- | :---: |
| `x[j]`, `t` | `x`, `t` | Intrările și răspunsul-țintă | 2.4 |
| `wh[i][j]`, `bh[i]` | `wh`, `bh` | Ponderile și pragurile stratului ascuns | 2.2 |
| `z_h[i]`, `h[i] = σ(z_h[i])` | `z_h`, `h` | Sumele ponderate și activările ascunse | 2.3 |
| `wo[i]`, `bo` | `wo`, `bo` | Ponderile și pragul de ieșire | 2.2 |
| `z_o`, `y = σ(z_o)` | `z_o`, `y` | Suma ponderată de ieșire și predicția | 2.6 |
| `(y - t)²` | `loss`, `total_loss` | Eroarea la pătrat (și suma ei pe o epocă) | 2.4 |
| `2(y - t)·y(1 - y)` | `dy` | Vina la ieșire | 2.6 |
| `dy·wo[i]·h[i](1 - h[i])` | `dh` | Vina la fiecare neuron ascuns | 2.6 |
| `w - lr × gradient` | `lr`, liniile cu `-=` | Actualizarea prin coborâre pe gradient | 2.5 |

În cod apar doi termeni mărunți: **`f32`** este tipul standard Rust pentru numere zecimale în virgulă mobilă pe `32 de biți` (precum `0.71`), iar o **epocă (`epoch`)** este o parcurgere completă a tuturor celor patru exemple de antrenare. Observă și că programul actualizează ponderile după *fiecare exemplu în parte*, nu o dată pe epocă — o variantă des întâlnită, numită coborâre pe gradient *stocastică*.

```rust
// crates/klast-ai/examples/tiny_xor.rs
fn sigmoid(z: f32) -> f32 { 1.0 / (1.0 + (-z).exp()) }

fn main() {
  // Cele 4 cazuri XOR: ([x[0], x[1]], tinta t)
  let data = [
    ([0.0, 0.0], 0.0), ([0.0, 1.0], 1.0),
    ([1.0, 0.0], 1.0), ([1.0, 1.0], 0.0),
  ];
  // wh/bh: intrare -> ascuns, wo/bo: ascuns -> iesire
  let mut wh = [[0.71_f32, -0.83], [-0.64, 0.79]];
  let mut bh = [-0.25_f32, -0.18];
  let (mut wo, mut bo) = ([1.15_f32, 1.08], -0.45_f32);
  let lr = 0.8_f32; // rata de invatare (lungimea pasului)

  for epoch in 0..=4000 {
    let mut total_loss = 0.0;
    for &(x, t) in &data {
      // 1. PROPAGARE INAINTE: x -> z_h -> h -> z_o -> y
      let z_h = [
        wh[0][0] * x[0] + wh[0][1] * x[1] + bh[0],
        wh[1][0] * x[0] + wh[1][1] * x[1] + bh[1],
      ];
      let h = [sigmoid(z_h[0]), sigmoid(z_h[1])];
      let z_o = wo[0] * h[0] + wo[1] * h[1] + bo;
      let y = sigmoid(z_o);
      let loss = (y - t) * (y - t); // eroarea la patrat
      total_loss += loss;

      // 2. RETROPROPAGARE: regula lantului, spre stanga
      let dy = 2.0 * (y - t) * y * (1.0 - y);
      let dh = [
        dy * wo[0] * h[0] * (1.0 - h[0]),
        dy * wo[1] * h[1] * (1.0 - h[1]),
      ];

      // 3. COBORARE PE GRADIENT: w = w - lr * gradient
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

Citește cele trei blocuri numerotate în paralel cu Secțiunea 3.6: blocul 1 este propagarea înainte (Pasul 1), blocul 2 calculează `dy` și `dh` cu ponderile vechi (Pasul 2), iar blocul 3 aplică `w_nou = w_vechi - lr × gradient` tuturor celor nouă parametri (Pasul 3). De exemplu, `wo[i] -= lr * dy * h[i]` înseamnă literalmente „grad `wo[i]` = `dy · h[i]`”, iar linia `wh[i][1] -= lr * dh[i] * x[1]` nu schimbă nimic atunci când `x[1] = 0`, exact cum am constatat de mână.

Rulează exemplul pe calculatorul tău în mai puțin de o secundă. Pentru că setările Cargo ale depozitului țintesc implicit plăcile bare-metal, lansează-l din afara depozitului, cu `--manifest-path`:

```text
$ cd /tmp
$ cargo run --manifest-path <repo>/crates/klast-ai/Cargo.toml \
    --example tiny_xor
```

Urmărește cum nouă numere inițiale zgomotoase descoperă singure poarta `XOR`:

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
> **🔍 Sub capotă — Privește ce tocmai ai construit!**
> Mai citește o dată rezultatul din consolă:
> - **Nu există nicio regulă `if x[0] != x[1]` nicăieri în `tiny_xor.rs`.** Comportamentul `XOR` trăiește în întregime în nouă numere învățate.
> - La `Epoch 0`, ponderile inițiale greșesc masiv (`loss = 1.20601`). După `4.000` de epoci de mici ajustări „la vale” (mult sub o secundă pe un procesor modern), pierderea scade de aproximativ **`1.400×`**, până la `0.00084`, iar cei doi neuroni ascunși decupează culoarul îndoit din Figura 3.2.
> - Vrei să vezi Secțiunea 3.6 desfășurându-se live? Mută `([1.0, 0.0], 1.0)` la începutul lui `data` și adaugă `println!("{y:.3} {loss:.3}");` după linia cu `loss`: prima linie afișată este `0.642 0.128`, exact numerele calculate de mână.
>
> **Iar puntea directă către restul cărții este aceasta:** fiecare **rețea cu alimentare înainte** (*Feed-Forward Network*, `FFN` — un bloc de straturi de neuroni prin care semnalul curge strict înainte, fără bucle) și fiecare **proiecție liniară** (înmulțirea unui vector de intrare cu un tabel de ponderi) dintr-un Nano-Transformer de `300 KB` — sau dintr-un LLM de `70 de miliarde` de parametri — este alcătuită exact din acești neuroni `w·x + b`, îndoiți de funcții de activare și antrenați prin retropropagare și coborâre pe gradient. Acum că știi cum calculează și cum învață neuronii, **Capitolul 4** îți va arăta cum transformăm cuvintele umane în intrările numerice (`x`) pe care neuronii le pot prelucra.
