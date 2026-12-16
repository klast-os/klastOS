# Capitolul 7: Hardware pentru AI — De ce contează unitățile vectoriale (ARM vs. RISC-V Orange Pi RV2)

## 7.1 Atomul fundamental al rețelelor neuronale: Produsul Scalar (*Dot Product*)

Dacă măsori cu un **instrument de profilare (*profiler*)** (*un cronometru de diagnostic care măsoară unde își petrece procesorul ciclurile de ceas*) execuția unui Transformer — fie că este Nano-Transformer-ul nostru de `300 KB` pe `klastOS`, fie un model de `70B` într-un centru de date — vei descoperi unul dintre cele mai surprinzătoare adevăruri din întreaga inginerie a calculatoarelor:

**Peste `95%` din timpul total de execuție este consumat repetând o singură operație aritmetică minusculă: *produsul scalar* (*dot product*).**

Nici urmă de integrale sau ecuații diferențiale. Funcțiile exponențiale din Softmax și normalizările ocupă împreună sub `3%` din timp. Aproape fiecare casetă desenată în Capitolele 3–6 este, sub capotă, o colecție de produse scalare:

- **Suma ponderată a fiecărui Neuron Artificial (Capitolul 3):** Calculul `w1*x1 + w2*x2 + ...` înainte de adunarea pragului `b` = **un produs scalar**.
- **Proiecțiile `Query`, `Key` și `Value` (Capitolul 5):** Înmulțirea unui vector de `64` de coordonate cu fiecare rând din `W_q`, `W_k` și `W_v` = **`192` produse scalare**.
- **Potrivirea reflectorului Self-Attention (Capitolul 5):** Compararea lui `Query` cu fiecare `Key` din cache (`q · k`) = **produse scalare**.
- **Stratul „de gândire” Feed-Forward (Capitolul 5):** Expansiunea de la `64` la `256` de neuroni ascunși și revenirea la `64` = **`320` produse scalare** pe fiecare strat.
- **Tabela finală de scoruri Logits (Capitolul 6):** Compararea vectorului final de `64` de numere cu toți cei `512` tokeni din vocabular = **`512` produse scalare**.

Și ce este, mai exact, produsul scalar dintre două liste de numere `w[0..N]` (ponderi) și `x[0..N]` (intrări)? Nimic altceva decât **înmulțirea elementelor de pe aceleași poziții și adunarea tuturor produselor**:

$$ \text{dot}(w, x) = \sum_{i=0}^{N-1} w_i \cdot x_i = (w_0 \cdot x_0) + (w_1 \cdot x_1) + \dots + (w_{N-1} \cdot x_{N-1}) $$

În arhitectura procesoarelor, fiecare pas `acc += w[i] * x[i]` poartă numele de **MAC** (*Multiply-Accumulate* — Înmulțire-Acumulare). Cum Nano-Transformer-ul nostru cu `4` straturi are aproximativ `307.200` de parametri `INT8`, generarea **unui singur token** presupune executarea a circa **`307.200` de operații Multiply-Accumulate**!

> [!TIP]
> **💡 Analogie — Calcularea unui bon de cumpărături cu 32 de produse**
> Imaginează-ți că iei de la magazinul de electronică `32` de repere diferite:
> - Lista cantităților `x`: `[2 LED-uri, 10 rezistențe, 1 breadboard, 4 butoane, ...]`
> - Lista prețurilor unitare `w`: `[1 RON, 0.5 RON, 18 RON, 1.2 RON, ...]`
>
> Suma totală de pe bon (`2×1 + 10×0.5 + 1×18 + 4×1.2 + ...`) este, matematic, **un produs scalar de 32 de elemente**!
> - Un **procesor scalar** este un singur casier care scanează cele `32` de produse pe rând, câte un *bip* pe secundă.
> - Un **procesor vectorial pe `256 biți`** deschide **32 de cititoare sincronizate în paralel**, care scanează toate cele `32` de perechi `INT8` într-o **singură sclipire simultană** și afișează totalul pe bon!

## 7.2 Execuția Scalară vs. Vectorială: depășirea gâtuirii „câte o pereche pe rând”

De ce este o buclă **scalară** tradițională (*care prelucrează o singură pereche de numere pe instrucțiune*) atât de ineficientă când are de parcurs `307.200` de înmulțiri `INT8`?

Gândește-te ce se petrece într-un **registru** de `64 de biți` al procesorului (*o celulă minusculă de lucru cu latență zero, cablată direct în nucleul CPU*) atunci când prelucrezi câte un singur octet `i8` (`8 biți`) pe iterație:
- **`56` dintre cei `64` de biți ai registrului stau complet nefolosiți** la fiecare încărcare pe `8 biți`!
- Doar pentru un grup de `32` de ponderi (`w[0..31]`), unitatea de control a procesorului trebuie să aducă, să decodifice și să execute `32` de instrucțiuni de încărcare pentru `w`, `32` pentru `x`, `32` de înmulțiri-adunări, plus `32` de incrementări de contor și salturi condiționate în buclă.

**Procesarea vectorială** — introdusă istoric prin extensii **SIMD** (*Single Instruction, Multiple Data* / *O Singură Instrucțiune, Date Multiple*, adică aplicarea unei singure comenzi CPU peste un șir întreg de numere simultan) și dusă la maturitate de **seturi moderne de instrucțiuni (`ISA` — *Instruction Set Architecture*, vocabularul de cod-mașină înțeles de siliciu)** precum **RISC-V Vector `RVV 1.0`** — elimină această risipă de la rădăcină: procesorul pune la dispoziție **registre vectoriale late** (`128 biți` sau **`256 biți`**), împărțite dinamic în culoare paralele de calcul de `8`, `16` sau `32` de biți!

Privește contrastul arhitectural dintre o buclă scalară și motorul **RISC-V Vector (`RVV 1.0`) pe `256 biți` al plăcii Orange Pi RV2** în timpul unui produs scalar de `32` de elemente `INT8`:

![Execuția Produsului Scalar: Buclă Scalară vs. Orange Pi RV2 RVV 1.0 (256 Biți)](../../assets/ai-manual/vec_ai_ch6_scalar_vs_rvv_ro.svg)
*Figura 7.1 — Stânga: O buclă scalară parcurge `w[i] * x[i]` secvențial, în `32` de pași separați. Dreapta: Pe procesorul SpacemiT K1 (`rv64gcv`, `VLEN = 256 biți` RVV 1.0) de pe Orange Pi RV2, registrele vectoriale `v0` și `v1` încarcă `32 × INT8` ponderi și `32 × INT8` intrări dintr-o singură citire lată și execută toate cele `32` de înmulțiri în paralel, direct în nucleul CPU.*

Verifică aritmetica din panoul drept al Figurii 7.1:
- Lățimea fizică a unui registru vectorial (**`VLEN`** — *Vector Register Length*) = **`256 biți`**.
- Fiecare pondere sau activare cuantizată `INT8` ocupă **`8 biți`**:

$$ \frac{256\text{ biți}}{8\text{ biți / element}} = \mathbf{32\text{ înmulțiri INT8 paralele per registru}} $$

Și nu uita: cipul integrat (**`SoC`** — *System-on-Chip*, o singură pastilă de siliciu care reunește nucleele CPU, memoria cache, controlerul RAM și interfețele video) SpacemiT K1 de pe **Orange Pi RV2** integrează **opt** nuclee RISC-V `X60` — fiecare dintre cele opt nuclee având propria sa unitate vectorială `RVV 1.0` pe `256 biți`!

## 7.3 NPU separat („cutie neagră”) vs. abordarea Orange Pi RV2 cu `RVV 1.0` direct în CPU

Dacă răsfoiești fișele tehnice ale plăcilor moderne de dezvoltare (*Single-Board Computers* — SBC), vei întâlni două filozofii radical diferite pentru accelerarea calculelor AI la marginea rețelei (*edge AI*):

### Abordarea A: Acceleratoare NPU separate în afara procesorului
Multe cipuri comerciale ARM lipesc lângă nucleele CPU obișnuite (cu SIMD `128-bit` NEON) un bloc **NPU** (*Neural Processing Unit* / unitate de procesare neuronală) separat, licențiat de la o terță parte, promovat prin etichete precum `„2 TOPS”` sau `„6 TOPS”` (**`TOPS`** înseamnă *Tera Operations Per Second* — un bilion, $10^{12}$, de operații aritmetice pe secundă). Într-o cameră de supraveghere Android care rulează un singur detector de imagine fixat de producător, un NPU dedicat își face treaba — **dar pentru programatorii de sistem, educație și sisteme `bare-metal`, NPU-urile externe vin cu trei costuri ascunse majore**:

1. **Drivere binare proprietare (*binary blobs*):** Aproape niciun NPU de pe plăcile SBC accesibile nu are specificații publice la nivel de registre `MMIO`; el necesită module binare închise pentru kernelul Linux și un compilator proprietar. Într-un sistem `#![no_std]` curat și auditabil precum **klastOS**, un NPU nedocumentat rămâne complet inaccesibil!
2. **Grafuri rigide de operații:** Multe NPU-uri accelerează doar **convoluții 2D** fixe pentru imagini (*glisarea unui mic filtru de pixeli peste o fotografie*) și cad înapoi pe CPU imediat ce un Transformer folosește rotații RoPE, `KV-Cache` dinamic sau scheme noi de cuantizare.
3. **Taxa copierilor DMA:** La generarea LLM interactivă token cu token (**`batch size = 1`** — *deservirea unui singur prompt în timp real, nu a 64 de cereri grupate*), trezirea unui NPU extern pe magistrala internă, golirea cache-ului CPU, transferul **DMA** (*Direct Memory Access* — copierea blocurilor de date prin magistrală în memoria DRAM) și așteptarea întreruperii durează adesea *mai mult* decât calculul direct în memoria cache L1/L2 a procesorului!

### Abordarea B: Orange Pi RV2 și SpacemiT K1 (`rv64gcv` cu `RVV 1.0` pe `256 biți` în nucleul CPU)
Privește acum arhitectura aleasă de **Orange Pi RV2** (motorizată de SoC-ul octa-core **SpacemiT K1**): în loc să izoleze accelerația AI în spatele unui periferic închis, **ea integrează unități vectoriale deschise RISC-V Vector (`RVV 1.0`) de `256 biți` direct în setul standard de instrucțiuni al procesorului (`rv64gcv`)!**

De ce este această arhitectură o gură de aer proaspăt pentru `klastOS` și pentru oricine vrea să înțeleagă AI-ul până la nivel de registru?

- **Standard 100% Deschis și Ratificat (`RVV 1.0`):** Fiecare instrucțiune vectorială (`vsetvli`, `vle8.v`, `vwmul.vv`, `vwmacc.vv`, `vredsum.vs`) face parte din specificația oficială deschisă RISC-V Vector 1.0 — suportată nativ de LLVM, Rust (`core::arch::riscv64`), GCC și emulatorul QEMU (`qemu-system-riscv64 -cpu rv64,v=true,vlen=256`)!
- **Zero Drivere Închise, Zero Copieri DMA:** Ponderile Nano-Transformer-ului și `KV Cache`-ul trăiesc în memoria normală a procesorului. Trecerea de la Rust scalar la accelerație vectorială pe `32` de culoare este un simplu apel de funcție în interiorul aceluiași `Actor` — zero întreruperi externe, zero module binare opace, zero latență de transfer pe magistrală!
- **Cod Independent de Lățimea Vectorului (*Vector-Length Agnostic — VLA*):** Spre deosebire de generațiile SIMD mai vechi cu lățime fixă (unde trecerea de la `128 biți` SSE la `256 biți` AVX2 sau `512 biți` AVX-512 cerea rescrierea codului), **o singură buclă binară `RVV 1.0`** interoghează dinamic lățimea hardware prin `vsetvli` — procesând automat `16` elemente pe un nucleu RISC-V de `128 biți`, **`32` de elemente pe Orange Pi RV2 (`256 biți`)** și `64` sau `128` pe viitoarele cipuri de `512`/`1024 biți`, fără să schimbi o singură instrucțiune!

## 7.4 Comparație hardware în familia de plăci klastOS

Să punem față în față cele trei familii hardware din ecosistemul **klastOS** și modul în care fiecare execută produsul scalar `INT8` al unui Transformer — inclusiv funcția de **Grupare a Registrelor (`LMUL` — *Length Multiplier*)** din `RVV 1.0`, care înlănțuie `2`, `4` sau `8` registre vectoriale alăturate într-un singur registru virtual uriaș:

| Caracteristică | Raspberry Pi Zero / Zero W | Raspberry Pi Zero 2 W / Pi 3B+ | **Orange Pi RV2** |
| :--- | :--- | :--- | :--- |
| **SoC și Nuclee CPU** | Broadcom `BCM2835` (`1 × ARM1176` @ `1 GHz`) | Broadcom `BCM2837` (`4 × Cortex-A53` @ `1–1,4 GHz`) | **SpacemiT K1** (`8 × X60` RISC-V @ `1,6 GHz`) |
| **Set de Instrucțiuni (ISA)** | `32 biți` `ARMv6Z` | `64 biți` `AArch64` (`ARMv8-A`) | **`64 biți` RISC-V Deschis `rv64gcv`** (+ extensii AI) |
| **Unitate Vectorială în CPU** | SIMD media clasic pe `32 biți` (`4 × INT8`) | **ARM NEON** (`128 biți` SIMD fix) | **RISC-V Vector `RVV 1.0` Ratificat (`VLEN = 256 biți`)** |
| **Culoare `INT8` / Registru** | `4` culoare (`32 biți`) | `16` culoare (`128 biți`) | **`32` culoare (`256 biți`) — dublu față de NEON!** |
| **Grupare Registre (`LMUL`)** | Nu există | Desfășurare manuală pe `v0..v31` | **`LMUL = 1, 2, 4, 8` în hardware** (până la **`256 × INT8`/op!**) |
| **Emulare QEMU** | `qemu-system-arm -M raspi0` | `qemu-system-aarch64 -M raspi3b` | `qemu-system-riscv64 -cpu rv64,v=true,vlen=256` |

Observă rândul **Grupare Registre (`LMUL`)** din tabel — este unul dintre cele mai elegante atuuri ale standardului `RVV 1.0`! Pe Orange Pi RV2, un singur registru vectorial de `256 biți` (`LMUL = 1`, `m1`) procesează deja **`32 × INT8`** valori în paralel. Dacă îi cerem instrucțiunii `vsetvli` să cupleze `4` registre vectoriale adiacente (`LMUL = 4`, `m4` = `1.024 biți`), **o singură instrucțiune vectorială RISC-V încarcă sau înmulțește `128` de ponderi `INT8` dintr-un foc — acoperind două rânduri complete de câte `64` de dimensiuni ale Nano-Transformer-ului nostru!**

> [!NOTE]
> **🔍 Sub capotă — Anatomia unei bucle reale `RVV 1.0` pe `256 biți` pentru produsul scalar `INT8`**
> De ce nu putem aduna produsele `INT8 × INT8` direct într-un acumulator pe `8 biți` (`-128..127`)? Pentru că `-100 × -100 = +10.000`, ceea ce depășește instantaneu pragul `127` (*overflow*)!
>
> Pentru a păstra precizia matematică `100%` exactă, `RVV 1.0` oferă instrucțiuni **cu lărgire automată (*widening*)** (*care dublează lățimea registrului destinație de la `8 biți` $\rightarrow$ `16 biți` $\rightarrow$ `32 biți`*): `vwmul.vv` înmulțește `32` de perechi `INT8` producând `32` de rezultate exacte pe `16 biți` (`INT16`, `-32.768..32.767`), iar `vwredsum.vs` le însumează în siguranță într-un acumulator pe **`32 de biți` (`INT32`)** (capabil să țină `±2,1 miliarde`!). Observă și parametrii instrucțiunii `vsetvli`: `e8`/`e16`/`e32` selectează lățimea elementului (`8`, `16` sau `32` biți), `m1`/`m2` setează gruparea registrelor (`LMUL = 1` sau `2`), iar `ta, ma` (*tail/mask agnostic*) lasă hardware-ul să gestioneze liber culoarele rămase neocupate. Iată bucla vectorială RISC-V `1.0` reală de pe **Orange Pi RV2**:
>
> ```txt
> # Intrari: a0 = *const i8 (ponderi w), a1 = *const i8 (intrari x), a2 = len (ex. 64)
> # Initializam acumulatorul scalar pe 32 de biti cu zero in elementul v8[0]
> vsetvli  t0, zero, e32, m1, ta, ma
> vmv.v.i  v8, 0                      # v8[0] = 0 (suma totala pe 32 biti INT32)
>
> .Ldot_rvv_loop:
>   vsetvli   t0, a2, e8, m1, ta, ma  # Pe RV2 (256 biti): aloca t0 = 32 culoare INT8!
>   vle8.v    v0, (a0)                # Incarca 32 x INT8 ponderi w[0..31] in v0 (256b)
>   vle8.v    v1, (a1)                # Incarca 32 x INT8 intrari x[0..31] in v1 (256b)
>   vwmul.vv  v2, v0, v1              # 32 inmultiri paralele INT8*INT8 -> 32 x INT16
>   vsetvli   zero, t0, e16, m2, ta, ma
>   vwredsum.vs v8, v2, v8            # Insumeaza toate cele 32 produse INT16 in INT32 v8[0]!
>   add       a0, a0, t0              # Avanseaza pointerul ponderilor cu t0 (32 octeti)
>   add       a1, a1, t0              # Avanseaza pointerul intrarilor cu t0 (32 octeti)
>   sub       a2, a2, t0              # Elemente ramase -= t0 (trateaza automat si resturi < 32!)
>   bnez      a2, .Ldot_rvv_loop      # Pentru len = 64 pe RV2, bucla ruleaza DOAR DE 2 ORI!
> ```
> Admiră eleganța instrucțiunii `vsetvli t0, a2, e8, m1`:
> - Pentru `len = 64` pe arhitectura de `256 biți` a plăcii **Orange Pi RV2**, întreaga buclă se execută **de doar `2` ori** (`32 + 32`), finalizând `64` de operații înmulțire-adunare în câteva cicluri de ceas!
> - Iar dacă lungimea vectorului ar fi un număr nefizic precum `70`, la a treia trecere hardware-ul setează automat `t0 = 6` (`64 + 6 = 70`) — **fără nicio buclă scalară suplimentară pentru elementele rămase la coadă!**

## 7.5 De la siliciu înapoi la matematică

Ai urmărit un Transformer de la bucla exterioară de predicție a următorului token până la registrele vectoriale de `256 de biți` care îi înmulțesc numerele. Înainte ca Partea a II-a să transforme aceste idei în cod Rust `#![no_std]` funcțional, **Capitolul 8** adună toate uneltele matematice din Capitolele 2–7 — măsurile de similaritate, normalizarea, Softmax, entropia încrucișată și perplexitatea, rotațiile `RoPE` și aritmetica cuantizării — într-o singură trusă aplicată, fiecare lucrată cu numere reale și legată de funcția exactă din `crates/klast-ai` care o implementează.
