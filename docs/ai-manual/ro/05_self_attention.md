# Capitolul 5: Inima arhitecturii Transformer — Auto-Atenția (*Self-Attention*)

## 5.1 De ce coordonatele statice nu sunt suficiente: enigma contextului

La finalul Capitolului 4, fiecare token din promptul nostru a fost tradus într-un vector de `64` de coordonate pe Harta Înțelesurilor. Este un pas uriaș înainte — însă un simplu tabel static de căutare are un unghi mort evident: **în limbajul viu, cuvintele își schimbă radical înțelesul în funcție de cuvintele din jurul lor.**

Citește cu atenție aceste două fraze aproape identice:

1. `„Mochi a legat un LED, iar el s-a aprins.”`
2. `„Mochi a legat un LED, iar el a zâmbit.”`

În prima frază, pronumele **`„el”`** se referă fără dubiu la **`„LED”`** (pentru că LED-urile se aprind). În a doua frază, exact același cuvânt **`„el”`** se referă la **`„Mochi”`** (pentru că Mochi zâmbește)! Iar dacă oprim fraza chiar după `„Mochi a legat un LED, iar el...”`, cum poate modelul să știe cine este `„el”` pentru a alege un verb potrivit?

Când tokenul `„el”` iese proaspăt din Tabelul de Încorporări Vectoriale din Capitolul 4, coordonatele sale sunt `100%` generice: `[pronume personal, singular, masculin/neutru, ...]`. Nu are **nicio idee** dacă ține locul unui LED, al unui servomotor, al lui Mochi sau al unui pachet TCP! Aceeași ambiguitate apare și la substantive sau verbe obișnuite: `„port”` lângă `„corabie”` este un golf maritim, pe când `„port”` lângă `„GPIO”` sau `„UART0”` este o interfață hardware; `„rulăm”` într-o rețetă de patiserie înseamnă cu totul altceva decât `„rulăm blink.ks în klastOS”`!

Înainte de anul 2017, rețelele neuronale secvențiale — precum **RNN** (*Recurrent Neural Networks* / Rețele Neuronale Recurente) și **LSTM** (*Long Short-Term Memory* / Memorie pe Termen Lung și Scurt), care parcurgeau fraza strict cuvânt după cuvânt — încercau să transmită contextul ca la jocul „telefonul fără fir” și uitau rapid începutul paragrafelor mai lungi. În 2017, articolul istoric *„Attention Is All You Need”* a introdus mecanismul de **Auto-Atenție (*Self-Attention*)**: o arhitectură prin care **fiecare token privește direct înapoi către toți tokenii anteriori simultan**, îndreaptă un reflector exact spre cuvintele care îi clarifică sensul și absoarbe informația lor direct în propriul vector!

## 5.2 Demistificarea trioului `Query`, `Key` și `Value`

Aproape orice material despre Transformere aruncă brusc în pagină trei nume misterioase — **`Query` (`Q` — Interogare)**, **`Key` (`K` — Cheie / Etichetă)** și **`Value` (`V` — Valoare)** — însoțite de înmulțiri matriciale abstracte. Să le demistificăm definitiv, fiindcă ideea din spatele lor este un gest pe care îl faci natural în orice conversație umană.

Când stratul de Auto-Atenție (*Self-Attention*) prelucrează o secvență de tokeni, **fiecare token își construiește trei vectori mici** din coordonatele sale curente:

1. **Interogarea (`Query` / `Q`)** — *„Ce caut eu în acest moment?”*
   Privește-l pe `Q` ca pe o **întrebare de căutare** emisă înapoi spre restul frazei. Pentru pronumele **`„el”`** din secvența `[„Mochi”, „a_legat”, „un”, „LED”, „iar”, „el”]`, vectorul de interogare (`Query`) întreabă: *„Sunt un pronume la singular aflat la începutul unei propoziții coordonate — care substantiv menționat mai devreme este obiectul acțiunii?”*
2. **Cheia (`Key` / `K`)** — *„Ce scrie pe ecusonul meu?”*
   Privește-l pe `K` ca pe **eticheta de pe ecusonul** pe care fiecare token anterior îl ține ridicat pentru a răspunde căutărilor. Tokenul `#3` (**`„LED”`**) afișează o cheie (`Key`) care anunță: *„Sunt un substantiv singular, obiect electronic concret tocmai conectat în circuit!”* Între timp, **`„un”`** anunță *„articol nehotărât”*, iar **`„iar”`** anunță *„conjuncție”*.
3. **Valoarea (`Value` / `V`)** — *„Ce conținut util de sens îți transmit dacă mă alegi pe mine?”*
   Odată ce `„el”` descoperă că interogarea sa (`Query`) se potrivește excelent cu cheia (`Key`) lui `„LED”`, `„LED”` nu îi trimite simplul ecuson gramatical, ci îi predă vectorul său de **valoare (`Value`)**: *„Iată trăsăturile mele reale de sens: `[componentă electronică, diodă luminoasă, luminează când primește 3,3V pe GPIO]`!”*

> [!TIP]
> **💡 Analogie — Conversație și reflectoare la o întâlnire a clubului de electronică**
> Imaginează-ți o sală animată a unui club de robotică în care șase persoane au rostit pe rând câte un cuvânt dintr-o frază. Tu ești persoana `#5`, care ține în mână cartonașul **`„el”`**, iar toți așteaptă să ajuți la ghicirea următorului cuvânt.
>
> Îndrepți o **lanternă (`Query`)** înapoi peste sală întrebând: *„La cine mă refer eu?”*
> - Fiecare vorbitor anterior poartă în piept un **ecuson reflectorizant (`Key`)** care îi descrie rolul în frază.
> - Raza lanternei tale abia sclipește pe `„un”` (`2%`) și `„iar”` (`2%`), prinde o reflexie moderată pe `„a_legat”` (`16%`) și `„Mochi”` (`9%`), dar **strălucește puternic (`68%`) pe ecusonul lui `„LED”`**!
> - Acum, fiecare vorbitor îți șoptește **notițele sale (`Value`)** cu un volum proporțional cu strălucirea ecusonului său. Cum `„LED”` se aude cu `68%` din volum, reprezentarea ta internă pentru `„el”` devine **„el (mai precis: LED-ul proaspăt legat)”** — făcând banală predicția că urmează **`„s-a aprins”`**!

## 5.3 Auto-Atenția pas cu pas (cu numere concrete)

Să urmărim în paralel atât **Vederea cu Reflectorul**, cât și **Matricea Ponderilor de Atenție** pe exemplul nostru cu șase tokeni `[„Mochi”, „a_legat”, „un”, „LED”, „iar”, „el”]`:

![Auto-Atenția — Rezolvarea Contextului prin Query/Key și Masca Cauzală](../../assets/ai-manual/vec_ai_ch4_attention_matrix_ro.svg)
*Figura 5.1 — Stânga: Tokenul `„el”` proiectează o interogare (`Query`) înapoi în frază, potrivindu-se cu cheia (`Key`) lui `„LED”` cu ponderea `0.68` (`68%`). Dreapta: Matricea Cauzală `6 × 6` a ponderilor de atenție. Fiecare rând are suma `1.00`, în timp ce triunghiul din dreapta-sus (`×`) este mascat pentru ca niciun token să nu poată trage cu ochiul în viitor.*

Fiecare rând din matricea Figurii 5.1 se calculează prin **patru pași aritmetici limpezi**:

### Pasul 1: Proiecția fiecărui token în `Q`, `K` și `V`
Vectorul de `64` de coordonate al fiecărui token este înmulțit cu trei tabele mici de ponderi învățate (`W_q`, `W_k`, `W_v`) pentru a extrage vectorii `Query`, `Key` și `Value`. De ce trei proiecții diferite în loc să comparăm direct încorporările vectoriale între ele? Fiindcă *ceea ce caută un cuvânt* (`Q`) este complet diferit de *ceea ce oferă altora* (`K` și `V`): `„el”` este un pronume, dar caută un *substantiv* (`„LED”`), nu un alt `„el”`!

### Pasul 2: Calculul scorului de potrivire dintre `Query` și `Key`-urile anterioare
Pentru a măsura cât de bine se potrivește interogarea `Query` a tokenului `i` cu cheia `Key` a tokenului `j`, folosim un indicator simplu de compatibilitate numit **produsul scalar (*dot product*)**: înmulțim glisoarele lor pereche cu pereche și adunăm rezultatele (de exemplu, `[2, 3] · [4, 1] = 2×4 + 3×1 = 11` — operație pe care o vom accelera masiv în hardware în Capitolul 7). Apoi împărțim la $\sqrt{d_k}$ — unde $d_k$ este numărul de coordonate dintr-un vector `Key` (aici $d_k = 16$, deci $\sqrt{16} = 4$) — pentru a păstra scorurile într-un interval echilibrat:

$$ \text{score}(q_i, k_j) = \frac{q_i \cdot k_j}{\sqrt{d_k}} $$

Când doi vectori indică trăsături compatibile, produsul lor scalar este **mare și pozitiv** (`„el”` $\leftrightarrow$ `„LED”` = `+3.1`). Când nu au legătură, scorul rămâne aproape de zero sau negativ (`„el”` $\leftrightarrow$ `„un”` = `-0.4`).

### Pasul 3: Masca Cauzală și transformarea scorurilor în procente
Privește căsuțele gri marcate cu **`×`** în triunghiul din dreapta-sus al Figurii 5.1. De ce nu are voie tokenul `#1` (`„a_legat”`) să privească înainte către tokenul `#3` (`„LED”`)?

Pentru că, în timpul generării, **viitorul nu a fost scris încă!** Dacă în timpul antrenării tokenul `#1` ar putea trage cu ochiul înainte la tokenul `#3`, modelul nu ar mai învăța să prezică nimic — ar trișa copiind direct răspunsul! Setând toate celulele din viitor (`j > i`) la $-\infty$ înainte de **Softmax** (*„maxim neted”* — formula detaliată în Capitolul 6 care transformă scorurile brute în ponderi între `0.00` și `1.00` a căror sumă pe fiecare rând este fix `1.00`), garantăm ponderea `0.00` pentru orice token viitor. Fiindcă în timp cauza precede întotdeauna efectul, această regulă triunghiulară poartă numele de **Auto-Atenție Cauzală (*Causal Self-Attention*)**.

### Pasul 4: Combinarea vectorilor `Value` și adunarea la fluxul rezidual
La final, tokenul `#5` (`„el”`) calculează o medie ponderată a tuturor vectorilor `Value` vizibili, folosind procentele de pe rândul său:

```text
context("el") = 0.09 * V("Mochi") + 0.16 * V("a_legat") + 0.02 * V("un")
              + 0.68 * V("LED")   + 0.02 * V("iar")     + 0.03 * V("el")
```

Observă pasul imediat următor: **adunăm** `context("el")` direct peste vectorul inițial al lui `„el”` (`x = x + context`). Această „autostradă” se numește **Conexiune Reziduală (*Residual Connection*)**: în loc să șteargă faptul că pe poziția `#5` se află pronumele `„el”`, ea *îmbogățește* vectorul lui `„el”` adăugându-i deasupra proprietățile lui `„LED”` și `„a_legat”`!

## 5.4 Atenția cu Mai Multe Capete (*Multi-Head Attention*) și pauza de „gândire” Feed-Forward

Într-o frază reală sau într-o bucată de cod, un cuvânt are adesea nevoie să pună **mai multe întrebări diferite în același timp**. Gândește-te la propoziția: `„Când Mochi a apăsat butonul roșu, el a comutat LED-ul.”`

- O primă întrebare este: *„Cine este `el` / cine a declanșat acțiunea?”* (`-> „Mochi”` sau `„butonul”`).
- O a doua întrebare este: *„La ce timp verbal se petrece acțiunea?”* (`-> „a apăsat”` = trecut).
- O a treia întrebare (în cod KlastScript sau Rust) este: *„În interiorul cărui bloc `while` sau `if` mă aflu?”*

Dacă am avea **un singur** reflector, amestecarea tuturor celor trei răspunsuri într-o singură medie ar încețoșa coordonatele. De aceea, un Transformer își împarte cele `64` de coordonate în **`4` mini-reflectoare paralele a câte `16` coordonate**, numite **Capete de Atenție** (**Multi-Head Attention**):

| Capăt # | Exemplu de specializare descoperită automat la antrenare |
| :--- | :--- |
| **Head 0** | **Rezolvarea pronumelor și a subiectului** (leagă `„el”` $\rightarrow$ `„LED”` sau `„Mochi”`). |
| **Head 1** | **Acordul gramatical și adjectivele locale** (leagă `„roșu”` și `„220 ohmi”` de piesa descrisă). |
| **Head 2** | **Timpul verbal și perechile de delimitatori** (împerechează `„(”` cu `„)”` și `„if”` cu `„end”`). |
| **Head 3** | **Continuitatea locală (bigrame)** (urmărește ritmul expresiilor față de cuvântul imediat precedent). |

După ce toate cele `4` capete își lipesc la loc rezultatele de câte `16` numere într-un vector îmbogățit de `64` de numere, blocul Transformer se încheie cu al doilea substrat esențial: **Rețeaua cu Alimentare Înainte (*Feed-Forward Network* — `FFN`)** (numită și **MLP** — *Multi-Layer Perceptron* / Perceptron Multi-Strat, adică o stivă cu două straturi de neuroni din Capitolul 3).

- **Auto-Atenția (*Self-Attention*)** este etapa în care tokenii **comunică între ei** pe orizontală (*adunând indicii din context*).
- **Rețeaua cu Alimentare Înainte (`FFN`)** este etapa în care fiecare token **procesează individual** indiciile proaspăt adunate — folosind o rețea pe 2 straturi formată exact din **neuronii artificiali și funcțiile de activare `SiLU`/`ReLU` din Capitolul 3** pentru a extrage cunoștințe stocate în ponderi (de pildă: `[obiect electronic + LED + conectat] => [verbe probabile: s-a aprins, a clipit, luminează]`).

Stivuind **4** asemenea blocuri `(Multi-Head Self-Attention + Feed-Forward)` unul peste altul (sau **80** într-un model de 70B!), coordonatele izolate de la intrare se rafinează treptat într-un portret limpede al următorului token.

> [!NOTE]
> **🔍 Sub capotă — Memoria `KV-Cache`: de ce motoarele embedded nu recitesc tot promptul la fiecare pas**
> Privește din nou triunghiul cauzal din Figura 5.1. Deoarece tokenii mai vechi nu au voie **niciodată** să privească înainte către tokenii noi, vectorii `Key` și `Value` calculați pentru `„Mochi”`, `„a_legat”`, `„un”` și `„LED”` **nu se schimbă absolut deloc** atunci când apar `„iar”` sau `„el”`!
>
> Dacă la pasul 101 am recalcula `K` și `V` pentru toți cei 100 de tokeni anteriori, am irosi `99%` din ciclurile procesorului. De aceea, orice motor de inferență bine scris — inclusiv cel de pe `klastOS` — păstrează în RAM o mică **memorie cache** (*un spațiu rapid de păstrare a rezultatelor deja calculate pentru a nu le mai socoti a doua oară*), numită **`KV-Cache`** (*memorie cache Cheie-Valoare*):
>
> ```rust
> // KV-Cache static: 4 straturi, context max 256 tokeni, 64 dim INT8 = doar 128 KiB!
> pub struct KvCache {
>     pub k: [[[i8; 64]; 256]; 4],
>     pub v: [[[i8; 64]; 256]; 4],
> }
> ```
> La pasul `pos`, calculăm `Q`, `K` și `V` **exclusiv pentru ultimul token sosit**, salvăm `K` și `V` în `cache.k[strat][pos]` și `cache.v[strat][pos]`, apoi plimbăm reflectorul `Query` peste pozițiile `0..=pos` deja salvate în cache! Fără `KV-Cache`, efortul total ar crește **pătratic** (*un text de `10×` mai lung ar cere de `100×` mai multe calcule*); cu `KV-Cache`, fiecare token nou se generează fluid, în timp real, pe o placă embedded de `15–35 $`.
