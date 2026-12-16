# Capitolul 6: Eșantionare, Temperatură și Cuantizare `INT8`

## 6.1 Scorurile brute (*Logits*): tabela de marcaj finală peste întregul vocabular

Am urmărit promptul nostru `[„Mochi”, „a_legat”, „un”, „LED”, „iar”, „el”]` prin Tokenizare, prin Harta Înțelesurilor (*Încorporări Vectoriale*) și prin cele patru straturi suprapuse de Auto-Atenție cu Mai Multe Capete (*Multi-Head Self-Attention*) și rețele cu alimentare înainte (*Feed-Forward*). La ieșirea din ultimul strat, tokenul de pe ultima poziție (`„el”`) deține un vector rezumat de `64` de numere care codifică tot ce a înțeles modelul despre frază până în acel punct: *un LED electronic tocmai a fost conectat în circuit și urmează acțiunea sau starea acelui LED*.

Cum transformăm un vector rezumat de `64` de numere înapoi într-un cuvânt concret din vocabularul nostru de `512` tokeni?

Comparăm acel vector final cu fiecare rând din tabelul vocabularului (calculând `512` produse scalare — câte un scor brut pentru fiecare candidat din vocabular). Vectorul rezultat, format din `512` scoruri brute nenormalizate, poartă numele de **scoruri brute (`Logits`, `z`)**. *(Termenul **logits** provine din statistică — „log-odds units” — și desemnează în rețelele neuronale **punctajul brut de pe tabela de marcaj** ieșit din ultimul strat, înainte de transformarea lui în procente între `0%` și `100%`.)*

- `z[„LED”] = +4.0` *(sau `z[„luminează”] = +4.0` — potrivire excelentă!)*
- `z[„lampă”] = +2.5` *(candidat secund plauzibil)*
- `z[„fir”] = +0.2` *(posibil gramatical, scor mic)*
- `z[„banană”] = -0.5` *(fără nicio legătură cu contextul)*
- `z[„while”] = -3.1` *(incorect sintactic aici)*

Scorurile brute (*logits*) pot fi pozitive, zero sau negative, iar suma lor nu este `100%`. Înainte să putem arunca un zar ponderat corect pentru a alege următorul token, avem nevoie de o lentilă matematică simplă care să transforme orice scoruri brute în probabilități curate între `0%` și `100%`.

## 6.2 Softmax și Temperatura: reglarea zarului de probabilități

Această lentilă se numește **Softmax** (*„maxim neted”* — spre deosebire de un „maxim rigid” care ar acorda `100%` ocupantului primului loc și `0%` tuturor celorlalți, Softmax oferă partea leului favoritului, dar păstrează procente proporționale netede și pentru urmăritorii apropiați). Împreună cu parametrul reglabil numit **Temperatură (`T`)** (*împrumutat din termodinamică: în gheața rece atomii stau fixați într-o singură stare ordonată, pe când în aburul fierbinte sar imprevizibil între numeroase stări*), formula transformă scorurile brute într-o **distribuție de probabilități** (*o listă completă de șanse a căror sumă este exact `100%`*):

$$ P(t_i) = \frac{e^{z_i / T}}{\sum_{j=1}^{V} e^{z_j / T}} $$

Nu lăsa numărul lui Euler ($e \approx 2.718$) să pară intimidant! Ridicarea lui $e$ la puterea fiecărui scor rezolvă simultan **două nevoi practice**:
1. **Toate numerele devin strict pozitive:** Chiar și un scor negativ precum `-0.5` devine $e^{-0.5} \approx 0.61 > 0$, eliminând probabilitățile negative imposibile.
2. **Favoriții se detașează clar:** Deoarece funcția exponențială crește rapid, un avans de `+1.5` puncte în scoruri brute (`4.0` față de `2.5`) se transformă într-un avantaj de probabilitate de peste **`4.4×`** ($e^{4.0} \approx 54.6$ față de $e^{2.5} \approx 12.2$)! În final, împărțirea fiecărui termen la suma tuturor termenilor garantează că toate cele `512` procente adunate dau fix `1.00` (`100%`).

### Ce efect are, concret, Temperatura (`T`)?

Privește unde stă `T` în formulă: **împărțim fiecare scor brut `z_i` la `T` chiar înainte de Softmax.** Să urmărim pe trei candidați (`LED: +4.0`, `lampă: +2.5`, `banană: -0.5`) cum se schimbă șansele la trei temperaturi diferite:

![Temperatura Softmax și Comprimarea Memoriei de 4× prin Cuantizare INT8](../../assets/ai-manual/vec_ai_ch5_temp_and_int8_ro.svg)
*Figura 6.1 — Sus: Împărțirea acelorași scoruri brute la Temperatura `T` modelează distribuția Softmax — de la precizie deterministă (`T = 0.2`) la echilibru natural (`T = 1.0`) și până la haos supraîncălzit unde `„banană”` primește `13%` șanse (`T = 2.0`). Jos: Cuantizarea simetrică `INT8` comprimă numerele `FP32` pe `32 biți` de `4×` în întregi pe `8 biți` (`-127..+127`) însoțiți de un factor de scală `s`.*

Verifică cifrele din panoul superior al Figurii 6.1 cu orice calculator de buzunar:

| Token Candidat | Scor Brut (`z`) | Rece / Precis (`T = 0.2`) | Echilibrat (`T = 1.0`) | Supraîncălzit (`T = 2.0`) |
| :--- | :---: | :---: | :---: | :---: |
| **`„LED”`** | `+4.0` | `z/T = +20.0` $\rightarrow$ **`99.9%`** | `z/T = +4.0` $\rightarrow$ **`81.0%`** | `z/T = +2.0` $\rightarrow$ **`59.0%`** |
| **`„lampă”`** | `+2.5` | `z/T = +12.5` $\rightarrow$ **`0.1%`** | `z/T = +2.5` $\rightarrow$ **`18.1%`** | `z/T = +1.25` $\rightarrow$ **`27.9%`** |
| **`„banană”`** | `-0.5` | `z/T = -2.5` $\rightarrow$ **`~0.0%`** | `z/T = -0.5` $\rightarrow$ **`0.9%`** | `z/T = -0.25` $\rightarrow$ **`13.1% (!)`** |

- **Temperatură Scăzută (`T = 0.0` .. `0.3` — Mod Determinist / Lacom, *Greedy*):** Împărțirea la `0.2` *înmulțește* toate diferențele de scor cu `5×`! Candidatul de pe primul loc primește aproape `100%` din probabilitate. Folosește temperaturi joase ori de câte ori generezi **cod sursă, comenzi de shell, calcule matematice sau comenzi GPIO** pe `klastOS`. *(La `T = 0`, sărim complet peste tragerea la sorți — decodare lacomă / *greedy* — și alegem direct **`argmax(z)`**, notația matematică pentru „indexul celui mai mare scor brut”.)*
- **Temperatură Medie (`T = 0.7` .. `1.0` — Mod Conversațional Natural):** Păstrează proporțiile învățate la antrenare. Favoritul câștigă de patru ori din cinci, dar alternativele apropiate aduc varietate plăcută exprimării.
- **Temperatură Ridicată (`T > 1.5` — Topirea diferențelor):** Împărțirea la un număr mare turtește toate scorurile (`+2.0`, `+1.25`, `-0.25`). Brusc, cuvinte absurde din coada clasamentului, precum **`„banană”`**, sar de la `0.9%` la **`13.1%`** — adică aproximativ **1 din 8 tokeni generați devine o aberație!**

> [!TIP]
> **💡 Analogie — Redimensionarea feliilor pe o roată a norocului**
> Imaginează-ți o roată de bâlci împărțită în felii colorate, câte una pentru fiecare token din vocabular.
> - Când cobori **`T` spre `0.1`**, felia câștigătorului se lărgește până ocupă `359 de grade` din cerc — aproape fiecare rotire se oprește pe cuvântul cel mai logic.
> - Când urci **`T` spre `2.0`**, felia principală se micșorează și zeci de felii bizare de pe margine se umflă. Rotește o asemenea roată de douăzeci de ori la rând ca să construiești o frază și este aproape garantat că vei nimeri pe o felie absurdă la mijlocul propoziției!
> *(Motoarele moderne adaugă și filtrele **`Top-K`** sau **`Top-P` (eșantionare în nucleu / *Nucleus Sampling*)**, care taie pur și simplu de pe roată toate feliile sub un prag rezonabil — eliminând `„banană”` înainte de rotire, astfel încât creativitatea să nu degenereze în nonsens.)*

## 6.3 De ce „halucinează” modelele LLM (și de ce nu este un bug de cod)

Înțelegerea eșantionării autoregresive demistifică pe loc fenomenul **halucinațiilor AI** (numite mai riguros **confabulații statistice**) — acele momente în care un model inventează cu un ton impecabil și plin de încredere o funcție Rust inexistentă, o dată istorică falsă sau o adresă imaginară de registru hardware (**`MMIO`** — *Memory-Mapped I/O*, registre periferice accesate prin adrese de memorie).

Trei mecanisme structurale se combină pentru a produce halucinațiile:

1. **Plauzibilitatea nu este verificare factuală:** Așa cum am văzut în Capitolul 1, un Transformer nu conține un tabel de fapte verificate și nici un compilator intern. Ponderile sale măsoară doar *plauzibilitatea statistică*: *„Având în vedere stilul tehnic de până acum, ce secvență de tokeni sună cel mai mult a documentație oficială?”* Expresia `„BCM2837_TURBO_REG = 0x3F20_009C”` *arată* impecabil din punct de vedere statistic, chiar dacă inginerii de la Broadcom nu au fabricat niciodată acel registru!
2. **Fiecare pas cere obligatoriu un token:** Dacă modelul nu a fost antrenat special pe exemple de abținere (`„Nu știu”`), suma probabilităților din Softmax este **întotdeauna `100%`**. Chiar și atunci când întrebarea vizează un detaliu obscur absent din datele de antrenare, *un* token tot va câștiga aruncarea zarului.
3. **Efectul bulgărelui de zăpadă autoregresiv:** Să presupunem că la Pasul 6, o aruncare ușor ghinionistă alege `„48 de pini”` în loc de `„40 de pini”` pentru conectorul GPIO al unui Raspberry Pi. La Pasul 7, **`„48 de pini”` face deja parte din contextul de intrare!** Straturile Self-Attention privesc înapoi la `„48 de pini”` și încep să inventeze conștiincios descrierea pinilor `41..48` pentru a rămâne coerente cu propria afirmație anterioară!

## 6.4 Cuantizarea `INT8`: cum încăpem un Transformer în memoria RAM embedded

Până aici, am scris ponderile și coordonatele sub formă de numere zecimale precum `-0.4685` sau `+0.7812`. Pe un procesor obișnuit, un **număr în virgulă mobilă** în simplă precizie IEEE-754 (**`FP32` / `f32`**) ocupă **32 de biți (`4 octeți`)** în memorie — stocând valoarea în notație științifică binară (`1` bit de semn, `8` biți de exponent care fixează poziția virgulei și `23` de biți de mantisă pentru precizie), acoperind un domeniu uriaș între $\pm 10^{-38}$ și $\pm 3.4 \times 10^{38}$.

Iată însă secretul inginerilor hardware: **ponderile unui Transformer antrenat nu ajung niciodată la $\pm 10^{38}$!** În practică, `99.9%` din ponderile unei rețele neuronale sunt grupate ordonat într-un clopot îngust și simetric, aproximativ între **`-1.0` și `+1.0`**, iar rețelele neuronale tolerează excelent micile rotunjiri (fiind antrenate chiar în prezența zgomotului statistic!).

Să cheltuim `32` de biți de memorie RAM bare-metal — și să ocupăm unitatea de virgulă mobilă — ca să păstrăm `-0.4685192`, când `-0.47` produce practic **exact aceleași probabilități pentru următorul token**, ar fi o risipă uriașă pe un sistem embedded.

### Cum funcționează Cuantizarea Simetrică `INT8`

Termenul **cuantizare (*quantization*)** provine din latinescul *quantus* (și din fizica *cuantelor* — trepte discrete fixe): el înseamnă **rotunjirea unor mărimi zecimale continue pe o scară fixă de numere întregi**, exact așa cum o placă de sunet eșantionează o undă sonoră analogică în trepte numerice discrete sau cum o imagine trece de la milioane de nuanțe la o paletă clară de `256` de culori. **Cuantizarea `INT8`** comprimă un bloc întreg (sau un rând de matrice) de numere `f32` pe `32 biți` (`4 octeți` fiecare) în **întregi cu semn pe `8 biți`** (`i8`, `1 octet` fiecare, cu domeniul `-128 .. +127`; folosim intervalul simetric **`-127 .. +127`** astfel încât `0.0` să corespundă exact întregului **`0`**, fără decalaj!) însoțiți de **un singur factor de scală `f32` (`s`)**:

1. **Găsim valoarea maximă în modul** din grupul de ponderi:
   $$ M = \max(|w_i|) $$
2. **Calculăm pasul grilei (`scala` $s$)** împărțind intervalul `[-M .. +M]` în câte `127` de trepte egale de o parte și de alta a lui zero:
   $$ s = \frac{M}{127} $$
3. **Cuantizăm offline** (rotunjim fiecare pondere `f32` la cel mai apropiat întreg `i8` din `[-127, +127]`):
   $$ q_i = \text{round}\left(\frac{w_i}{s}\right) $$
4. **Reconstruim valoarea aproximată** ori de câte ori avem nevoie:
   $$ \hat{w}_i = q_i \times s $$

> [!TIP]
> **💡 Analogie — Măsurarea pieselor în milimetri întregi în loc de metri cu șase zecimale**
> Imaginează-ți că trebuie să notezi într-un caiet lățimea a 300.000 de piese electronice mici, niciuna mai lată de `12,7 cm`. Ai *putea* scrie fiecare măsurătoare în metri științifici cu virgulă mobilă (`0.0468519 metri` — lung și greoi), **sau** ai putea scrie o singură dată în antetul paginii `„Unitate = 0,1 mm”` și nota fiecare piesă ca un simplu număr întreg între `-127` și `+127` (`47`!). Economisești pe loc `75%` din paginile caietului, iar o rotunjire de `0,1 mm` nu va împiedica nicio piesă să intre în breadboard!

Să comparăm amprenta exactă de memorie RAM a Nano-Transformer-ului nostru de `307.200` de parametri în `klastOS` — incluzând formatele în jumătate de precizie **`FP16` / `BF16`** (*virgulă mobilă pe 16 biți*) și măsurând calitatea prin **perplexitate (*perplexity*)** (*gradul de incertitudine al modelului pe un text de test, unde o diferență `< 0.5%` este practic insesizabilă*):

| Format Numeric | Biți / Pondere | Octeți pt. `307.200` Ponderi | Cost Factori Scală | Total RAM Model | Impact Calitate (Perplexitate) |
| :--- | :---: | :---: | :---: | :---: | :--- |
| **`FP32` (`f32`)** | `32 biți` | `1.228.800 B` (`1.200 KB`) | `0 KB` | **`1.200 KB`** | Referință (`100%`) |
| **`FP16` / `BF16`** | `16 biți` | `614.400 B` (`600 KB`) | `0 KB` | **`600 KB`** (`2×` mai mic) | Insesizabil (`< 0.02%` diferență) |
| **`INT8` (`i8` + scală/grup)** | **`8 biți`** | **`307.200 B` (`300 KB`)** | `~4.8 KB` *(1 `f32` la 64 ponderi)* | **`~305 KB` (`4×` mai mic!)** | **Practic identic (`< 0.5%` diferență!)** |

Reducerea modelului de la `1,2 MB` la **`~300 KB`** aduce un câștig mult mai mare decât spațiul pe cardul microSD FAT32: **`300 KB` încap integral în memoria cache rapidă de pe pastila procesorului** pe un Orange Pi RV2 sau Raspberry Pi 3 / Zero 2, reducând de `4×` așteptările după cipurile externe de memorie **DRAM** (*memoria RAM principală a plăcii*) la fiecare token generat!

> [!NOTE]
> **🔍 Sub capotă — Calcul complet `FP32` $\rightarrow$ `INT8` în 12 linii de Rust**
> Să verificăm exemplul numeric din Figura 6.1 (`w = -0.4685` într-un grup a cărui pondere maximă este `M = 0.9500`):
> - Factorul de scală: `s = 0.9500 / 127.0 = 0.0074803`
> - Octetul cuantizat `i8`: `q = round(-0.4685 / 0.0074803) = round(-62.63) = -63` (`1 singur octet`!)
> - Valoarea reconstruită: `w_hat = -63.0 * 0.0074803 = -0.4713` (o abatere minusculă de `0.0028`!)
>
> Și mai important: în timpul inferenței **nu convertim fiecare `i8` înapoi în `f32` element cu element!** Dacă cuantizăm în `INT8` atât vectorul de ponderi `q_w` (scala `s_w`), cât și vectorul de intrare `q_x` (scala `s_x`), algebra ne permite să adunăm toate produsele întregi într-un **acumulator** larg pe `32 de biți` (`acc_i32`, prevenind orice depășire pe `8 biți`) și să scoatem ambii factori `f32` **complet în afara buclei interne**:
>
> ```rust
> pub fn dot_int8_block64(q_w: &[i8; 64], s_w: f32, q_x: &[i8; 64], s_x: f32) -> f32 {
>     let mut acc_i32: i32 = 0; // Bucla interna 100% pe intregi — zero float inauntru!
>     for i in 0..64 {
>         acc_i32 += (q_w[i] as i32) * (q_x[i] as i32);
>     }
>     (acc_i32 as f32) * (s_w * s_x) // O SINGURA inmultire float la finalul blocului!
> }
> ```
> Privește cu atenție acea buclă internă pe numere întregi: `acc_i32 += q_w[i] * q_x[i]`. În **Capitolul 7**, vom trimite exact această buclă `INT8` către unitatea **RISC-V Vector (`RVV 1.0`) pe 256 biți a plăcii Orange Pi RV2** și vom vedea cum `32` de înmulțiri se execută într-o singură instrucțiune hardware!
