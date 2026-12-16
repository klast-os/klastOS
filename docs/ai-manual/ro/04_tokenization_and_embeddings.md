# Capitolul 4: De la text la coordonate (Tokenizare și Încorporări Vectoriale)

## 4.1 Siliciul nu vorbește română sau engleză — el știe doar să înmulțească numere

Înainte ca Nano-Transformer-ul nostru să poată prezice `„LED”` după `„Mochi a aprins”`, ne lovim imediat de o barieră fizică fundamentală: **procesoarele nu au instrucțiuni pentru înmulțirea cuvintelor.** Un nucleu ARM sau RISC-V știe doar să încarce **numere întregi** (*precum `42` sau `-7`*) sau **numere în virgulă mobilă** (*numere cu zecimale precum `-0.47`*) în registre, să le adune și să le înmulțească.

„Stai puțin”, ar putea replica un programator de sistem, „șirurile de caractere nu sunt *deja* numere în memorie? În UTF-8 și ASCII, `'M'` este octetul `77`, `'o'` este `111`, `'c'` este `99`!”

Așa este — și tocmai aici se ascunde o observație esențială. **Codurile ASCII au fost proiectate în anii 1960 pentru ordonare alfabetică pe teleimprimatoare, nu pentru a reprezenta înțelesul cuvintelor.** Privește ce se întâmplă dacă încerci să faci matematică direct pe codurile ASCII sau pe poziția cuvintelor dintr-un dicționar:

- În ASCII, `„cat”` (`[99, 97, 116]`) pare aproape identic cu `„car”` (`[99, 97, 114]`), dar complet străin de `„dog”` sau `„pisică”`.
- Mai rău, aritmetica pe simple numere de ordine nu are niciun sens semantic: `ID(„pisică”) + ID(„mic”)` nu aterizează nici pe departe lângă `ID(„pisoi”)`.

Pentru ca aritmetica pură să poată surprinde înrudirile de sens dintre idei, orice arhitectură Transformer trece textul printr-o ecluză în două trepte:
1. **Tokenizarea** împarte șirul brut de caractere în piese de vocabular reutilizabile numite **tokeni**, atribuind fiecărei piese un număr întreg de ordine (**Token ID**, între `0` și `V - 1`).
2. **Tabelul de Încorporări Vectoriale (*Embedding Table*)** folosește fiecare Token ID ca index pentru a extrage un rând de coordonate geometrice (**un vector** — *adică o simplă listă ordonată de numere, precum coordonatele `[x, y]` de pe o hartă sau un tablou `[f32; 64]` în Rust*). Așa cum încastrarea unei fosile în chihlimbar îi fixează o poziție 3D exactă într-un bloc transparent, o **încorporare sau reprezentare vectorială (*embedding*)** așază fiecare token pe o **„Hartă a Înțelesurilor”** multidimensională, unde conceptele înrudite locuiesc literalmente în același cartier!

## 4.2 Tokenizarea: decuparea textului în piese de puzzle (sub-cuvinte)

Cât de mare ar trebui să fie un „token”? Proiectanții de modele au testat trei strategii principale, iar compararea lor explică imediat de ce modelele LLM moderne despart cuvintele atât de interesant:

| Strategie de Tokenizare | Mărime Vocabular (`V`) | Cum se împarte `„deconectând rezistențele”` | Avantaje și Compromisuri Embedded |
| :--- | :--- | :--- | :--- |
| **1. Cuvinte întregi** | `100.000`–`500.000+` | `[„deconectând”, „rezistențele”]` | Secvențe scurte, **dar** tabel uriaș în RAM; orice greșeală de tastare, nume nou de variabilă sau formă flexionară cade într-un token orb `<UNK>` (*necunoscut*)! |
| **2. Caractere / Octeți bruți** | `96`–`256` | `[„d”,„e”,„c”,„o”,„n”, ...]` (`24` tokeni) | Tabel minuscul (`16 KB`), **zero** cuvinte necunoscute vreodată, excelent pentru micro-experimente — **dar** secvențele devin de `4×` mai lungi pentru Self-Attention. |
| **3. Sub-cuvinte (BPE)** | `512`–`4.096` *(nano)* / `32k`–`128k` *(gigant)* | `[„de”, „conect”, „ând”, „ rezist”, „ențele”]` (`5` tokeni) | **Echilibrul ideal:** cuvintele frecvente (`„LED”`, `„while”`, `„ și”`) rămân `1` singur token, iar cuvintele rare sau flexionate se compun firesc din rădăcini, prefixe și sufixe! |

### Cum învață algoritmul Byte-Pair Encoding (BPE) piesele de vocabular

Nimeni nu stă cu dicționarul limbii române sau engleze pe masă ca să scrie manual reguli de despărțire în silabe. În schimb, un algoritm elegant numit **Byte-Pair Encoding (BPE)** construiește vocabularul automat, direct din textul brut, printr-un joc simplu de compresie:

1. Pornim de la cei `256` de octeți individuali (`'a'`, `'e'`, `'r'`, `' '` etc.).
2. Parcurgem **corpusul de antrenare** (*colecția de texte sursă din care învață modelul*) și numărăm care **pereche de tokeni alăturați** apare cel mai des împreună (de exemplu, `' '` + `'d'` = `„ d”` sau `'r'` + `'e'` = `„re”` apare de zeci de mii de ori).
3. Creăm un ID nou de token (`#256 = „re”`), înlocuim toate aparițiile lui `'r'` + `'e'` cu `#256` și repetăm!
4. La pașii următori, bucățile frecvente fuzionează în sufixe, prefixe și cuvinte întregi: `'L'` + `'E'` + `'D'` devine `„LED”`, `'i'` + `'n'` + `'g'` devine `„ing”`, `'e'` + `'n'` + `'ț'` + `'ă'` devine `„ență”`.

Oprindu-ne după `512` sau `2.048` de fuziuni pentru un Nano-Transformer embedded (sau `100.000` pentru un model mare), obținem un vocabular remarcabil de suplu — deosebit de valoros pentru o limbă bogată morfologic precum româna (`rezistență`, `rezistenței`, `rezistențele` împart aceeași rădăcină `„rezist”`), dar și pentru codul sursă, unde un identificator nou ca `GpioActor` se descompune curat în `[„Gpio”, „Actor”]` fără să eșueze niciodată în `<UNK>`!

> [!TIP]
> **💡 Analogie — Statuete turnate dintr-o bucată vs. fire de nisip vs. piese LEGO**
> - **Tokenizarea pe cuvinte întregi** seamănă cu o cutie de statuete din plastic gata lipite: le așezi rapid pe masă, până când ai nevoie de o navă spațială mov care nu există în cutie (`<UNK>`!).
> - **Tokenizarea pe caractere** seamănă cu sculptatul din fire individuale de nisip: poți modela orice, dar chiar și o căsuță mică îți cere zece mii de piese.
> - **Tokenizarea pe sub-cuvinte (BPE)** este o cutie clasică de **cărămizi LEGO**: ai roți și cabine gata făcute pentru obiectele uzuale, plus plăcuțe mici `1×2` din care poți asambla orice cuvânt sau identificator nou inventat pe loc.

Observă și un detaliu practic pe care îl descoperă orice dezvoltator când inspectează tokenii unui LLM: **spațiul de dinaintea unui cuvânt este lipit direct de începutul cuvântului** (de pildă, `„ LED”` este un singur token, diferit de `„LED”` aflat la început de rând). Astfel, modelul nu irosește `20%` din fereastra de context pe tokeni separați pentru spațiu!

## 4.3 De ce ID-urile de token sunt tichete de garderobă, nu coordonate

După ce tokenizatorul transformă `„Mochi a legat un LED”` într-o listă de numere întregi — să zicem `[14, 21, 203, 9, 61]` — de ce nu putem introduce `[14, 21, 203, 9, 61]` direct în ecuațiile rețelei neuronale?

Pentru că un Token ID este doar **un număr de tichet la garderobă**. Dacă îți lași paltonul la intrarea în teatru și primești jetonul `#61`, iar prietenul tău lasă o umbrelă și primește jetonul `#62`, asta *nu* înseamnă că un palton plus `1` este egal cu o umbrelă, nici că jetonul `#30` ar fi „jumătate de palton”! Pe o singură axă numerică 1D nu poți așeza simultan `„pisică”` lângă `„câine”`, *și* `„pisică”` lângă `„Mochi”`, *și* `„Mochi”` lângă `„klastOS”`, fără să prinzi cuvinte complet străine la mijloc.

Ca să evadăm de pe o singură linie înghesuită, îi oferim fiecărui token **mai multe coordonate** — transformând un număr sec de tichet într-o poziție precisă pe o hartă bogată!

## 4.4 Tabelul de Încorporări Vectoriale (*Embeddings*): așezarea cuvintelor pe o „Hartă a Înțelesurilor”

Să presupunem pentru o clipă că îi dăm fiecărui token doar **două coordonate** `(x, y)`, ca să putem desena rezultatul direct pe foaia tipărită a cărții. În timpul antrenării, ori de câte ori mai multe cuvinte apar în contexte similare în mii de propoziții — precum *„mângâie **pisica**”*, *„mângâie **câinele**”*, *„salută-l pe **Mochi**”*, sau *„conectează **LED**-ul”*, *„conectează **rezistența**”*, *„conectează **firul**”* — ajustările antrenării le apropie coordonatele unele de altele, astfel încât straturile următoare să le poată prelucra unitar!

Privește **„Harta Înțelesurilor”** 2D care iese la iveală automat în urma antrenării:

![„Harta Înțelesurilor” 2D — Cum Așază Încorporările Vectoriale Conceptele Înrudite Aproape](../../assets/ai-manual/vec_ai_ch3_map_of_meaning_ro.svg)
*Figura 4.1 — Stânga: Tabelul de Încorporări Vectoriale (`Embedding Table`) asociază fiecărui ID întreg de token (`#14`, `#19`, `#61`, `#93`) un vector-rând de coordonate. Dreapta: Proiectate pe o „Hartă a Înțelesurilor” 2D, conceptele înrudite formează automat cartiere bine conturate — `pisică / câine / Mochi`, `LED / rezistență / fir` și `run / print / while`.*

Oprește-te o secundă asupra Figurii 4.1 și observă ce am câștigat:

- **Cartierul 1 (Animale de companie și Mascota):** `pisică`, `câine` și `Mochi` locuiesc la câțiva milimetri distanță în colțul din dreapta-sus. Orice regulă învățată despre ființe prietenoase se generalizează natural la întregul grup.
- **Cartierul 2 (Electronică și GPIO):** `LED`, `rezistență` și `fir` formează un grup compact în stânga-sus — la mare distanță de `pisică`, fiindcă nimeni nu înseriază o pisică cu o rezistență de `220 Ω` pe breadboard!
- **Cartierul 3 (Cod și Flux de Execuție):** Cuvintele-cheie și comenzile de programare `run`, `print` și `while` își au propria insulă bine definită în jumătatea inferioară dedicată logicii.

> [!TIP]
> **💡 Analogie — Raioanele unui supermarket vs. codurile de bare**
> Fiecare produs dintr-un magazin alimentar are un cod de bare din 13 cifre (`5941234...`), care este doar un identificator arbitrar, exact ca un Token ID. Niciun magazin nu își aranjează marfa pe rafturi în ordinea numerică a codului de bare — altfel uleiul de măsline ar sta lângă bateriile AA și detergent!
>
> În schimb, magazinul așază produsele la **coordonate fizice `(Raion, Raft)`**: cafeaua stă lângă ceai și filtre, iar pâinea lângă unt și dulceață. Un **Tabel de Încorporări Vectoriale (*Embedding Table*)** este exact planul raioanelor din rețeaua neuronală: el traduce un cod de bare lipsit de sens (`Token ID #61`) în coordonate `(Raion, Raft, Înălțime, ...)` unde vecinii împărtășesc aceeași utilitate practică.

## 4.5 De ce 64 sau 4.096 de dimensiuni? (Potențiometre de trăsături, nu SF!)

Când aud că Nano-Transformer-ul nostru lucrează cu **vectori de `64` de dimensiuni** (`d = 64`), iar un model 7B cu **`4.096` de dimensiuni**, mulți cititori încearcă să-și imagineze un hipercub SF imposibil de desenat.

Uită complet de hipercuburi! În ingineria software, un vector de `64` de numere nu este nimic altceva decât **o fișă de personaj cu 64 de glisoare (*sliders*) de atribute** (fiecare între `-1.0` și `+1.0`), exact ca atributele dintr-un joc RPG sau filtrele unui catalog online:

| Token | Glisor 0 (`Ființă?`) | Glisor 1 (`Electronică?`) | Glisor 2 (`Instrucțiune Cod?`) | Glisor 3 (`Emite Lumină?`) | ... (`Glisoarele 4..63`) |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **`Mochi`** | `+0.88` | `+0.15` | `-0.60` | `-0.10` | `...` |
| **`pisică`** | `+0.94` | `-0.85` | `-0.78` | `-0.40` | `...` |
| **`LED`** | `-0.91` | `+0.95` | `-0.35` | **`+0.92`** | `...` |
| **`rezistență`** | `-0.93` | `+0.94` | `-0.42` | `-0.80` | `...` |
| **`while`** | `-0.89` | `-0.40` | **`+0.96`** | `-0.75` | `...` |

*(Într-un model antrenat real, nimeni nu botează manual Glisorul 1 `„Electronică?”` — antrenarea își descoperă singură cele 64 de axe de trăsături combinate, dar mecanismul intuitiv este identic!)*

Compară rândurile pentru **`LED`** și **`rezistență`**: ambele au scoruri aproape identice pe Glisorul 0 (`nu este ființă`) și pe Glisorul 1 (`componentă electronică`), deci rețeaua știe că amândouă aparțin unui circuit — însă Glisorul 3 (`Emite Lumină?`: `+0.92` față de `-0.80`) îi permite să distingă instantaneu *care* dintre cele două piese luminează când primește curent! Mai multe dimensiuni (`64` vs. `4.096`) înseamnă pur și simplu mai multe glisoare de finețe pentru nuanțe gramaticale, ton și detalii tehnice.

### Ordinea cuvintelor contează: Coordonatele Poziționale

Mai rămâne un ultim detaliu esențial înainte să intrăm în Capitolul 5. Privește aceste două propoziții:
- `„Mochi a urmărit câinele”`
- `„Câinele a urmărit Mochi”`

Ambele conțin **exact aceiași tokeni**! Spre deosebire de un cititor uman care parcurge rândul de la stânga la dreapta, un Transformer privește toți tokenii ferestrei în paralel — așa că, fără un indiciu suplimentar, cele două propoziții ar părea un sac identic de cuvinte.

Pentru a păstra ordinea, Transformer-ul adaugă o **Amprentă Pozițională** peste coordonatele fiecărui token, în funcție de poziția sa în frază (`pos = 0, 1, 2, ...`) — fie adunând un vector învățat `position_embedding[pos]`, fie (în arhitecturile moderne Llama și Nano) rotind ușor perechile de coordonate cu un unghi proporțional cu `pos` (**RoPE** — *Rotary Positional Embeddings* / **Încorporări Poziționale Rotative**). Astfel, `„Mochi pe poziția 0”` și `„Mochi pe poziția 3”` capătă coordonate clar distincte!

> [!NOTE]
> **🔍 Sub capotă — Căutarea în Tabelul de Încorporări costă ZERO înmulțiri în RAM**
> Manualele universitare scriu adesea extragerea unei reprezentări vectoriale (*embedding*) ca înmulțirea unui vector uriaș *one-hot* `[0, 0, ..., 1, ..., 0]` (*o listă plină cu zerouri și un singur `1` pe poziția tokenului activ*) cu o **matrice** $E$ (*un tabel dreptunghiular 2D cu rânduri și coloane*). În codul de sistem real, **nimeni nu execută vreodată acea înmulțire!**
>
> În `klastOS`, un Tabel de Încorporări pentru `V = 512` tokeni cu `d = 64` coordonate **`INT8` (`i8`)** (*întregi compacți cu semn pe 8 biți între `-128` și `127`, a căror cuantizare o explicăm în Capitolul 6*) este un simplu tablou liniar de `32.768` octeți (`32 KB`) în memorie (`[i8; 512 * 64]`). Transformarea lui Token ID `#61` (`„LED”`) în cele 64 de coordonate ale sale este o simplă secțiune fără copiere (**`zero-copy`** — *împrumutarea unei ferestre directe către RAM fără a duplica niciun octet*), care durează **nanosecunde**:
>
> ```rust
> pub const VOCAB_SIZE: usize = 512;
> pub const DIM: usize = 64; // 512 * 64 * 1 octet = 32 KiB in total!
>
> pub fn embed_token(embed_table: &[i8], token_id: u16) -> &[i8] {
>     let start = (token_id as usize) * DIM;
>     &embed_table[start .. start + DIM]
> }
> ```
> Textul nostru brut a devenit acum o secvență ordonată de vectori cu câte `64` de coordonate. Totuși, fiecare vector își cunoaște deocamdată doar sensul *de dicționar*, izolat de vecini. În **Capitolul 5**, vom vedea cum mecanismul de **Auto-Atenție (*Self-Attention*)** îi lasă pe acești vectori să comunice între ei pentru a descifra înțelesul complet al frazei!
