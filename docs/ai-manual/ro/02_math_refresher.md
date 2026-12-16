# Capitolul 2: Matematica de liceu pe șleau

Mulți dintre cititorii acestei cărți au studiat algebra și trigonometria acum zece, douăzeci sau treizeci de ani — și de atunci nu au mai avut nevoie de vreun sinus sau logaritm. Este perfect în regulă. Tot ce se află în interiorul unei rețele neuronale moderne este construit din **șase unelte pe care le-ai întâlnit la liceu**, iar acest capitol le reconstruiește pe fiecare de la zero, pe înțelesul tuturor, cu numere pe care le poți verifica pe un calculator de buzunar.

Nu vei găsi aici demonstrații sau probleme de examen. Fiecare secțiune urmează același ritm:
1. **Ideea în cuvinte simple**, cu o imagine din viața de zi cu zi.
2. **Un exemplu calculat** pe care îl poți verifica de mână.
3. **Unde o vei întâlni** mai departe în carte.

Dacă o unealtă îți este încă proaspătă în minte, aruncă o privire peste exemplu și treci la secțiunea următoare. Dacă a ruginit, ia-ți timp: toate capitolele care urmează se sprijină pe aceste câteva pagini de idei, iar Capitolul 8 le va combina în matematica exactă folosită în Nano-Transformer-ul nostru `klast-ai`.

![Patru Unelte de Liceu din Spatele Oricărei Rețele Neuronale](../../assets/ai-manual/vec_ai_math_refresher_ro.svg)
*Figura 2.1 — Patru dintre cele șase unelte, dintr-o privire. Stânga-sus: o funcție liniară (prețul unui taxi) cu panta `a = 3` și ordonata la origine `b = 5`. Dreapta-sus: exponențiala `e^x` și imaginea ei în oglindă, logaritmul natural `ln x`. Stânga-jos: rotirea punctului `(3, 4)` cu `30°` îi păstrează lungimea `5`. Dreapta-jos: derivata lui `y = x²` în `x = 3` este panta tangentei, adică `6`.*

## 2.1 Funcții și ecuații liniare

O **funcție** este o mașinărie intrare-ieșire: îi dai un număr și îți întoarce exact un număr. Matematicienii scriu asta $y = f(x)$ — „`y` este ce produce mașinăria `f` din `x`”. Un automat de cafea este o funcție (buton la intrare, băutură la ieșire); la fel și butonul unui termostat (reglaj la intrare, temperatură la ieșire).

Cea mai simplă și mai importantă mașinărie este **funcția liniară**:

$$ y = a \cdot x + b $$

Imaginează-ți un taxi care cere `5 RON` taxă de pornire plus `3 RON` pe kilometru: `preț = 3 × km + 5`.

| Distanța `x` (km) | Calculul `3 × x + 5` | Prețul `y` (RON) |
| :---: | :--- | :---: |
| `0` | `3 × 0 + 5` | `5` |
| `1` | `3 × 1 + 5` | `8` |
| `2` | `3 × 2 + 5` | `11` |
| `10` | `3 × 10 + 5` | `35` |

Cele două numere `a` și `b` au roluri foarte concrete:
- **Panta `a` controlează sensibilitatea.** Ea spune cu cât se schimbă ieșirea când intrarea crește cu `1`. Fiecare kilometru în plus adaugă exact `3 RON`. Un taxi cu `a = 6` este de două ori mai sensibil la distanță; cu `a = 0` prețul ignoră complet distanța (tarif fix); cu o pantă negativă, mai multă intrare înseamnă *mai puțină* ieșire — ca bateria unui telefon care pierde `2%` pe oră de film.
- **Ordonata la origine `b` stabilește punctul de plecare.** Este ieșirea atunci când intrarea este zero: cei `5 RON` plătiți înainte ca taxiul să pornească. Schimbarea lui `b` mută toată dreapta în sus sau în jos, fără să-i schimbe înclinarea.

Mașinăriile reale citesc de obicei **mai multe intrări**, fiecare cu propria pantă. Dacă taxiul taxează în plus `0,5 RON` pe minut de așteptare:

$$ y = a_1 \cdot x_1 + a_2 \cdot x_2 + b = 3 \cdot x_1 + 0.5 \cdot x_2 + 5 $$

O cursă de `10 km` cu `8` minute de așteptare costă `3 × 10 + 0.5 × 8 + 5 = 30 + 4 + 5 = 39 RON`.

**Unde o vei întâlni:** neuronul artificial din Capitolul 3 calculează exact această formulă, `z = w1·x1 + w2·x2 + ... + b`. **Ponderile** neuronului sunt pante (cât de sensibil este la fiecare intrare), iar **pragul** (*bias*) este ordonata la origine (punctul lui de plecare).

## 2.2 Vectori și produsul scalar

Un **vector** este pur și simplu **o listă ordonată de numere**. Le folosești zilnic:
- O poziție pe harta orașului: `(3, 4)` — trei străzi spre est, patru spre nord.
- O culoare pe ecran: `(255, 128, 0)` — cantitățile de roșu, verde și albastru ale portocaliului.
- O listă de cumpărături: `(2, 10, 1)` — două LED-uri, zece rezistențe, o placă de test (*breadboard*).

Ordinea contează: `(3, 4)` și `(4, 3)` sunt locuri diferite. Numărul de elemente este **dimensiunea** vectorului: o poziție pe hartă are 2 dimensiuni, o culoare are 3, iar vectorii de cuvinte din Nano-Transformer-ul nostru au 128. Scriem un vector cu o săgeată mică deasupra, $\vec{a} = (a_1, a_2, a_3)$, unde $a_1$ este primul element, $a_2$ al doilea și așa mai departe.

Cea mai importantă operație între doi vectori de aceeași lungime este **produsul scalar** (*dot product*): înmulțești elementele de pe aceleași poziții, pereche cu pereche, apoi aduni totul.

$$ \vec{a} \cdot \vec{b} = \sum_{i=1}^{n} a_i b_i = a_1 b_1 + a_2 b_2 + \dots + a_n b_n $$

Litera grecească mare $\Sigma$ („sigma”) este doar o prescurtare pentru „adună următoarea expresie pentru fiecare `i` de la `1` la `n`”. Să calculăm unul de mână, cu $\vec{a} = (2, -1, 3)$ și $\vec{b} = (4, 0.5, 1)$:

| Poziția `i` | `a_i` | `b_i` | Produsul `a_i × b_i` |
| :---: | :---: | :---: | :---: |
| `1` | `2` | `4` | `8` |
| `2` | `-1` | `0.5` | `-0.5` |
| `3` | `3` | `1` | `3` |
| **Suma** | | | **`10.5`** |

Ai calculat produse scalare la fiecare casă de marcat: cantitățile `(2, 10, 1)` înmulțite cu prețurile unitare `(1, 0.5, 18)` RON dau `2 + 5 + 18 = 25 RON` — totalul de pe bon.

Încă două fapte completează imaginea:
- **Lungimea.** Lungimea unui vector vine din teorema lui Pitagora și este rădăcina pătrată a produsului scalar al vectorului cu el însuși: $\|\vec{a}\| = \sqrt{\vec{a} \cdot \vec{a}}$. Pentru `(3, 4)`: $\sqrt{9 + 16} = \sqrt{25} = 5$.
- **Direcția.** Semnul unui produs scalar îți spune cum se raportează două săgeți. `(1, 1) · (2, 2) = 4`: pozitiv, arată în aceeași direcție. `(1, 0) · (0, 1) = 0`: zero, sunt perpendiculare (fără legătură). `(1, 1) · (-1, -1) = -2`: negativ, arată în direcții opuse.

**Unde îl vei întâlni:** peste tot. Suma ponderată a unui neuron este un produs scalar (Capitolul 3), cuvintele devin vectori (Capitolul 4), atenția compară un `Query` cu un `Key` printr-un produs scalar (Capitolul 5), produsele scalare consumă peste `95%` din timpul de rulare al unui Transformer (Capitolul 7), iar Capitolul 8 transformă ideea de „direcție” în *similaritate cosinus*.

## 2.3 Matricile ca tabele de numere

O **matrice** este un tabel dreptunghiular de numere, descris prin forma sa: `rânduri × coloane`. Cel mai ușor mod de a o privi: **o matrice este o stivă de vectori, câte unul pe fiecare rând.**

**Înmulțirea matrice-vector** nu mai cere apoi nicio idee nouă: faci produsul scalar dintre **fiecare rând** și vectorul de intrare. Rezultatul este un vector nou, cu **câte un număr pentru fiecare rând**. Iată o matrice $W$ de `2 × 3` înmulțită cu vectorul $\vec{x} = (2, 1, 1)$:

```text
        W                x            W · x
  [ 1    2    0 ]      [ 2 ]      [ 1·2 + 2·1 + 0·1 ]     [ 4 ]
  [ 0   -1    3 ]  ×   [ 1 ]  =   [ 0·2 - 1·1 + 3·1 ]  =  [ 2 ]
                       [ 1 ]
```

- Rândul 1: `(1, 2, 0) · (2, 1, 1) = 2 + 2 + 0 = 4`.
- Rândul 2: `(0, -1, 3) · (2, 1, 1) = 0 - 1 + 3 = 2`.

Deci $W \cdot \vec{x} = (4, 2)$. **Regula formei** rezultă direct: o matrice `(rânduri × coloane)` are nevoie de un vector de intrare cu atâtea elemente câte coloane are și produce o ieșire cu atâtea elemente câte rânduri are. Aici au intrat `3` numere și au ieșit `2`.

Privește o matrice ca pe **un juriu**: fiecare rând este un jurat cu propriile criterii de notare (numerele de pe acel rând), iar toți jurații notează în același timp același concurent (vectorul de intrare). Vectorul de ieșire este lista notelor lor.

Mărește scara și obții un strat de rețea neuronală. Matricea `W_q` din Nano-Transformer-ul nostru are `128 × 128`: proiecția unui singur token înseamnă `128` de produse scalare de lungime `128`, adică `16.384` de înmulțiri — pentru o singură matrice și un singur token.

**Unde le vei întâlni:** un strat întreg de neuroni este o singură matrice, fiecare rând conținând ponderile unui neuron (Capitolul 3); proiecțiile `Query`, `Key` și `Value` sunt matrici (Capitolul 5); iar Capitolul 10 arată cum `matmul_q8` păstrează matricile în RAM rând după rând și le calculează cu aritmetică pe numere întregi.

## 2.4 Exponențiala și logaritmul natural

Numărul $e \approx 2.71828$ vine din lumea banilor. Depune `1 RON` la o bancă ce plătește o dobândă de `100%` pe an. Cu dobânda plătită o dată pe an, ajungi la `2 RON`. Plătită lunar (câte `1/12` din dobândă în fiecare lună, capitalizată), ajungi la `2,613 RON`; plătită zilnic, la `2,7146 RON`. Plătește dobânda *continuu*, în fiecare clipă, și ajungi la exact $e$ lei. De aceea $e$ apare oriunde creșterea se hrănește din ea însăși.

**Funcția exponențială** $e^x$ înseamnă „înmulțește `e` cu el însuși de `x` ori”:

| `x` | `-5` | `-2` | `-1` | `0` | `1` | `2` | `5` | `10` |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| `e^x` | `0.0067` | `0.135` | `0.368` | `1` | `2.718` | `7.389` | `148.4` | `22.026` |

Trei proprietăți contează pentru AI:
- **Este mereu pozitivă.** Chiar și $e^{-5} = 0.0067$ este peste zero. Dă-i orice scor, negativ sau pozitiv, și $e^x$ întoarce un număr pozitiv — exact ce ne trebuie pentru a transforma scorurile în probabilități.
- **Crește exploziv.** Fiecare `+1` la `x` înmulțește rezultatul cu `2,718`. La $x = 89$, $e^x \approx 4.5 \times 10^{38}$, mai mult decât cel mai mare număr pe care îl poate păstra un număr în virgulă mobilă pe 32 de biți (aproximativ $3.4 \times 10^{38}$) — un detaliu de care Capitolul 8 va trebui să țină cont.
- **Adunarea exponenților înmulțește rezultatele:** $e^{a+b} = e^a \cdot e^b$.

**Logaritmul natural** $\ln x$ este operația exact inversă. El răspunde la întrebarea *„la ce putere trebuie ridicat `e` ca să obțin `x`?”* Așadar $\ln(e^x) = x$, $\ln 1 = 0$ și $\ln e = 1$. Cel mai util truc al lui este că **transformă înmulțirea în adunare**:

$$ \ln(a \cdot b) = \ln a + \ln b $$

Verifică: $\ln 6 = 1.792$, iar $\ln 2 + \ln 3 = 0.693 + 1.099 = 1.792$.

Logaritmii **întind probabilitățile minuscule** în numere negative ușor de mânuit:

| Probabilitatea `p` | `1` | `0.5` | `0.1` | `0.01` | `0.001` |
| :--- | :---: | :---: | :---: | :---: | :---: |
| `ln p` | `0` | `-0.693` | `-2.303` | `-4.605` | `-6.908` |

Asta salvează calculatoarele de o problemă reală. Să presupunem că un model prezice `100` de tokeni la rând, fiecare cu probabilitatea `0,1`. Probabilitatea întregii propoziții este $0.1^{100} = 10^{-100}$ — mult prea mică pentru un număr pe 32 de biți, care rotunjește tacit la zero orice valoare sub aproximativ $10^{-38}$. În logaritmi, același calcul devine o sumă inofensivă: `100 × (-2.303) = -230.26`. De aceea modelele de limbaj lucrează cu **log-probabilități**.

**Unde le vei întâlni:** activarea sigmoidă folosește $e^{-z}$ (Capitolul 3), Softmax folosește $e^x$ pentru a transforma scorurile în probabilități (Capitolele 6 și 8), pierderea prin entropie încrucișată este $-\ln p$ (Capitolele 3 și 8), iar modelul Bigram din Capitolul 9 notează caracterele cu `ln(count)`.

## 2.5 Trigonometrie de bază și rotația în plan

Stai în centrul unui cerc cu raza `1`, cu fața spre est. Rotește-te în sens invers acelor de ceasornic cu un unghi $\theta$ („theta”) și mergi până la marginea cercului. Punctul în care ajungi are coordonatele $(\cos \theta, \sin \theta)$: **cosinusul spune cât de departe ești spre est, sinusul cât de departe spre nord.**

| Unghiul (grade) | `0°` | `30°` | `45°` | `60°` | `90°` |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **Unghiul (radiani)** | `0` | `0.524` | `0.785` | `1.047` | `1.571` |
| `cos θ` | `1.000` | `0.866` | `0.707` | `0.500` | `0.000` |
| `sin θ` | `0.000` | `0.500` | `0.707` | `0.866` | `1.000` |

Calculatoarele măsoară unghiurile în **radiani**, nu în grade: o jumătate de tură, `180°`, înseamnă $\pi \approx 3.1416$ radiani, deci `1` radian are aproximativ `57,3°`.

Sinusul și cosinusul sunt exact ce îți trebuie pentru a **roti** un punct. Ca să rotești punctul $(x, y)$ în jurul originii, în sens invers acelor de ceasornic, cu unghiul $\theta$:

$$ x' = x \cos \theta - y \sin \theta $$
$$ y' = x \sin \theta + y \cos \theta $$

Încearcă pe punctul `(3, 4)`:
- **Rotire cu `90°`** (`cos = 0`, `sin = 1`): `x' = 3·0 - 4·1 = -4` și `y' = 3·1 + 4·0 = 3`, adică `(-4, 3)` — un sfert de tură.
- **Rotire cu `30°`** (`cos = 0.866`, `sin = 0.5`): `x' = 3·0.866 - 4·0.5 = 0.598` și `y' = 3·0.5 + 4·0.866 = 4.964`, adică `(0.598, 4.964)`.

Verifică lungimea cu Pitagora: $0.598^2 + 4.964^2 = 0.358 + 24.642 = 25.0$, deci lungimea rămâne $\sqrt{25} = 5$. **Rotația întoarce un punct fără să-l întindă.**

Încă o proprietate este cheia unui truc ingenios din Capitolul 8: **rotirea a doi vectori cu același unghi nu le schimbă produsul scalar.** Ia $\vec{a} = (3, 4)$ și $\vec{b} = (2, 1)$: produsul lor scalar este `6 + 4 = 10`. Rotește-i pe amândoi cu `30°` și recalculează — obții tot exact `10`. Produsul scalar depinde doar de lungimile vectorilor și de **unghiul dintre ei**, nu de direcția în care este orientată perechea.

> [!TIP]
> **💡 Analogie — Rotirea unei fotografii pe masă**
> Rotește o fotografie tipărită pe birou. Toate persoanele din imagine se rotesc odată cu ea, dar distanțele dintre ele și unghiurile dintre brațele lor întinse rămân exact la fel. Rotația schimbă *încotro* arată lucrurile, niciodată *cum se raportează unele la altele*.

**Unde o vei întâlni:** încorporările poziționale rotative (`RoPE`) rotesc perechi de numere din fiecare `Query` și `Key` cu un unghi care crește odată cu poziția cuvântului, astfel încât atenția să poată spune cât de departe sunt două cuvinte unul de altul (Capitolele 8 și 10, funcția `rope` din `crates/klast-ai/src/ops.rs`).

## 2.6 Derivata ca pantă și regula lanțului

O **derivată** este un **indicator de sensibilitate**. Ea răspunde la o singură întrebare: *dacă împing intrarea cu o cantitate infimă, cu cât se schimbă ieșirea și în ce sens?* O scriem $\frac{d y}{d x}$ și o citim „schimbarea lui `y` raportată la schimbarea lui `x`”. Pentru o împingere foarte mică este pur și simplu un raport:

$$ \frac{d y}{d x} \approx \frac{\Delta y}{\Delta x} $$

unde $\Delta$ („delta”) înseamnă „variația lui”. Hai să măsurăm una. Luăm $y = x^2$ în $x = 3$, deci $y = 9$. Împingem intrarea la $x = 3.001$: acum $y = 9.006001$. Ieșirea s-a schimbat cu `0,006001` pentru o schimbare a intrării de `0,001`, adică un raport de `6,001`. Cu o împingere și mai mică, raportul se stabilizează la exact `6`. Pe grafic, acest număr este **panta tangentei** — dreapta care doar atinge curba în acel punct (Figura 2.1, dreapta-jos).

Semnul derivatei este la fel de grăitor ca mărimea ei:
- **Pozitiv:** ieșirea crește când crește intrarea.
- **Negativ:** ieșirea scade când crește intrarea.
- **Zero:** curba este plată aici — vârful unui deal sau fundul unei văi. Capitolul 3 folosește exact acest lucru pentru a găsi fundul unei „văi a erorii”.

Nu va trebui niciodată să le deduci de la zero; iată singurele derivate folosite în această carte:

| Funcția | Derivata (panta) | Semnificația pe șleau |
| :--- | :--- | :--- |
| Constantă, `y = 5` | `0` | O constantă nu se schimbă niciodată |
| `y = a·x` | `a` | Panta unei drepte este chiar `a` (Secțiunea 2.1) |
| `y = x²` | `2x` | Tot mai abruptă pe măsură ce te depărtezi de `0` |
| `y = e^x` | `e^x` | Exponențiala este propria ei pantă |
| `y = ln x` | `1/x` | Foarte abruptă lângă `0`, tot mai plată pentru `x` mare |
| `y = σ(z)` (sigmoida) | `σ(z)·(1 - σ(z))` | Folosită la retropropagarea din Capitolul 3 |

Când o funcție are **mai multe intrări**, împingem **câte o singură intrare pe rând**, ținându-le pe celelalte pe loc. Aceasta se numește **derivată parțială**. Pentru un neuron $z = w_1 x_1 + w_2 x_2 + b$, împingerea doar a lui $w_1$ schimbă $z$ cu rata $x_1$ — oricare ar fi valoarea curentă a primei intrări. Lista tuturor derivatelor parțiale, câte una pentru fiecare pondere, se numește **gradient**.

În sfârșit, **regula lanțului** se ocupă de mașinăriile legate una după alta. Dacă `x` alimentează mașinăria `u`, iar `u` alimentează mașinăria `y`, sensibilitatea totală este produsul celor două sensibilități individuale:

$$ \frac{d y}{d x} = \frac{d y}{d u} \cdot \frac{d u}{d x} $$

Exemplu calculat: $y = (3x + 1)^2$ în $x = 1$. Îl împărțim în două mașinării: cea interioară $u = 3x + 1$ (aici $u = 4$, cu panta $\frac{d u}{d x} = 3$) și cea exterioară $y = u^2$ (cu panta $\frac{d y}{d u} = 2u = 8$). Regula lanțului dă $8 \times 3 = 24$. Verifică prin împingere: la $x = 1.001$, $u = 4.003$ și $y = 16.024009$, deci $\frac{\Delta y}{\Delta x} = \frac{0.024009}{0.001} \approx 24.009$. Funcționează.

> [!TIP]
> **💡 Analogie — Rapoartele de transmisie dintr-o cutie de viteze**
> Dacă prima roată dințată o învârte pe a doua de 3 ori la fiecare tură, iar a doua o învârte pe a treia de 8 ori la fiecare tură, atunci o tură a primei roți o învârte pe a treia de `3 × 8 = 24` de ori. Regula lanțului nu este altceva decât înmulțirea rapoartelor de transmisie de-a lungul lanțului.

**Unde o vei întâlni:** coborârea pe gradient folosește derivatele pentru a decide în ce sens se ajustează fiecare pondere (Capitolul 3, Secțiunea 3.5), retropropagarea erorii este regula lanțului aplicată strat cu strat (Secțiunea 3.6), iar Capitolul 8 arată derivata surprinzător de simplă a combinației Softmax plus entropie încrucișată.

## 2.7 Trusa ta de matematică dintr-o privire

| Unealta | Formula | Imaginea din viața de zi cu zi | Unde apare |
| :--- | :--- | :--- | :--- |
| **Funcția liniară** | `y = a·x + b` | Taxiul: tarif pe km plus taxă de pornire | Suma ponderată a neuronului (Cap. 3) |
| **Produsul scalar** | `a·b = Σ a_i·b_i` | Totalul de pe bonul de cumpărături | Neuroni, atenție, hardware (Cap. 3–7) |
| **Matrice × vector** | Câte un produs scalar pe rând | Un juriu care notează un concurent | Fiecare strat (Cap. 3, 5, 10) |
| **Exponențiala și logaritmul** | `e^x`, `ln x`, `ln(a·b) = ln a + ln b` | Dobânda compusă; întinderea șanselor mici | Sigmoidă, Softmax, pierdere (Cap. 3, 6, 8) |
| **Rotația în plan** | `x' = x·cos θ - y·sin θ` | Rotirea unei fotografii pe masă | Ordinea cuvintelor cu `RoPE` (Cap. 8, 10) |
| **Derivata și regula lanțului** | `dy/dx = (dy/du)·(du/dx)` | Indicator de sensibilitate; roți dințate | Coborâre pe gradient, retropropagare (Cap. 3, 8) |

> [!NOTE]
> **🔍 Sub capotă — Toată trusa în douăsprezece linii de Rust**
> Fiecare unealtă din acest capitol este o funcție minusculă. Funcția `slope` măsoară o derivată exact cum am făcut-o de mână: împinge, măsoară, împarte.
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
> `dot(&[2.0, -1.0, 3.0], &[4.0, 0.5, 1.0])` întoarce `10.5`, `rotate(3.0, 4.0, 0.5236)` întoarce aproximativ `(0.598, 4.964)`, iar `slope(|x| x * x, 3.0)` întoarce aproximativ `6.0` — exact cele trei răspunsuri calculate mai devreme de mână.

Cu aceste șase unelte reîmprospătate, ești pregătit pentru Capitolul 3, unde ele se îmbină în neuronul artificial și în algoritmul care îl antrenează.
