# Capitolul 12: Ciclul 4 — Rularea AI Bare-Metal pe Orange Pi RV2 (`RVV 1.0`)

## 12.1 Placa Orange Pi RV2 (`SpacemiT K1`) și Conectarea Hardware

Până în acest punct, fiecare token generat de **Mochi Storyteller** (`ai story`) și **KlastScript Helper** (`ai code`) a trecut prin funcția `dot_product_i8_scalar` — înmulțind câte o singură pondere `INT8` cu o singură activare `INT8` la fiecare pas al buclei. Pentru un Nano-Transformer de `394 KiB` (`385.024` operații `INT8` de înmulțire-adunare per token), codul scalar Rust este deja suficient de sprinten pentru dialog interactiv. Dar, așa cum am văzut în Capitolul 7, siliciul modern pentru AI refuză să înmulțească numerele pereche cu pereche: **95% din inferența unui Transformer constă în produse scalare independente care așteaptă registre vectoriale largi.**

Aici intră în scenă cea de-a treia arhitectură hardware bare-metal din `klastOS`: placa **Orange Pi RV2**, motorizată de cipul **SpacemiT K1** (`8 × nuclee RISC-V X60` pe 64 de biți, arhitectură `rv64gcv` cu unități vectoriale standardizate **RISC-V Vector `RVV 1.0` pe 256 de biți** integrate direct în fiecare nucleu CPU!).

![Ciclul 4 — Placa Orange Pi RV2 (SpacemiT K1), Boot S-Mode și RVV 1.0 pe 256 Biți](../../assets/ai-manual/vec_ai_ch10_orangepi_rv2_board_ro.svg)
*Figura 12.1 — Stânga: Arhitectura fizică a plăcii Orange Pi RV2 (`SpacemiT K1`), evidențiind conectorul dedicat Debug `UART0` cu 3 pini la `3,3V` (`GND`, `RX`, `TX` @ `115200 8N1`), alimentarea USB-C `5V / 3A`, ieșirea HDMI `simplefb`, slotul microSD și conectorul GPIO cu 26 de pini (`3,3V`). Dreapta: Lanțul de pornire `OpenSBI` (`M-mode`) $\rightarrow$ `U-Boot` $\rightarrow$ `klastos-rv2.bin` (`S-mode`) și accelerația reală de `6,41×` pe întregul model cu RVV 1.0.*

Înainte de a alimenta placa fizică (sau dacă testezi mai întâi pe laptop în QEMU cu `make run-riscv64`, prezentat în Secțiunea 12.4), urmărește cei patru conectori din stânga Figurii 12.1:

1. **Conectorul dedicat Debug `UART0` cu 3 pini la `3,3V` (`0xD401_7000`, `115200 8N1`):** Un port **`UART`** (*Universal Asynchronous Receiver-Transmitter*) este cea mai simplă legătură serială de text pe două fire din electronica embedded, transmițând `115.200` de biți pe secundă încadrați ca `8` biți de date, fără bit de paritate (`N`) și `1` bit de stop (`8N1`). Spre deosebire de plăcile Raspberry Pi (unde `UART0` împarte pinii `8` și `10` ai conectorului principal), Orange Pi RV2 expune `UART0` pe un conector separat cu 3 pini lângă marginea plăcii (`GND`, `RX`, `TX`). Conectează un **adaptor serial USB-TTL setat pe `3,3V`** (*logica `TTL` / `CMOS` la `3,3V` înseamnă că `0` binar este `0 V`, iar `1` binar este `3,3 V` direct pe fir*, folosind un modul `CP2102` sau `FT232RL` cu jumperul pe `3V3`), încrucișând liniile de date:
   - **`GND`** placă $\longrightarrow$ **`GND`** adaptor (conectează întotdeauna masa prima!)
   - **`TX`** placă $\longrightarrow$ **`RX`** adaptor
   - **`RX`** placă $\longrightarrow$ **`TX`** adaptor
   - **Lasă pinul `VCC` / `5V` / `3.3V` al adaptorului USB-TTL neconectat!** Placa se alimentează exclusiv prin portul USB-C.
2. **Slotul de boot microSD (`MMC0`, FAT32):** Conține scriptul compilat `boot.scr` pentru U-Boot, imaginea kernelului bare-metal `klastos-rv2.bin` (generată cu `make build-orangepi-rv2`) și directorul `/models/` (`mochi_stories.klastai` și `klastscript_helper.klastai`).
3. **Portul HDMI (`U-Boot simple-framebuffer`):** Dacă un monitor HDMI este conectat la pornire, U-Boot inițializează controlerul video, rezervă un **framebuffer** liniar `XRGB8888` (*o matrice plată de pixeli Red-Green-Blue pe `32 de biți` în RAM, citită continuu spre ecran*) în memoria DRAM și îi înscrie adresa fizică, rezoluția și **pasul de linie (`stride`** — *numărul de octeți ai unui rând orizontal de pixeli*) în arborele **Flattened Device Tree** (`FDT` / `.dtb` — *o hartă binară compactă primită la pornire care îi spune nucleului la ce adrese se află UART, cronometrul și ieșirea video*, aici sub `compatible = "simple-framebuffer"`). `klastOS` detectează automat nodul `simplefb`, astfel încât **interfața grafică `KlastWM` rulează identic pe HDMI pe Orange Pi RV2, fără niciun modul GPU proprietar!**
4. **Alimentarea USB-C `5V / 3A` și Conectorul GPIO cu 26 de pini (`3,3V`):** Conectarea unei surse USB-C de `5V / 3A` pornește placa instantaneu, iar `GpioActor` pune pinii conectorului de expansiune la dispoziția programelor `KlastScript`.

> [!WARNING]
> **Exclusiv logică CMOS de 3,3V — Nu conecta niciodată 5V TTL sau RS-232!**
> Toți pinii procesorului SpacemiT K1 — atât pe conectorul Debug `UART0` cu 3 pini, cât și pe conectorul GPIO cu 26 de pini — funcționează strict la **niveluri logice de `3,3V`**. Aplicarea unei tensiuni de `5V` de la un cablu serial fără jumper `3V3` (sau `±12V` dintr-un port RS-232 DB-9) va distruge ireversibil cipul. Verifică poziția jumperului **`3V3`** pe adaptorul USB-TTL înainte de conectare (`screen /dev/tty.usbserial-* 115200` pe macOS sau `picocom -b 115200 /dev/ttyUSB0` pe Linux).

## 12.2 Cum pornește `klastOS` pe RISC-V 64: `OpenSBI`, `U-Boot` și `sstatus.VS`

Portarea sistemului de operare de pe ARM (`crates/arch-arm` și `crates/arch-aarch64`) pe RISC-V 64 de biți (`crates/arch-riscv64` și `crates/bsp-orangepi-rv2`) scoate la iveală una dintre cele mai elegante idei din arhitectura calculatoarelor moderne: **Supervisor Binary Interface (`OpenSBI`)**.

Pe procesoarele RISC-V, nivelurile de privilegiu sunt stratificate limpede:
- **Machine Mode (`M-Mode`):** Privilegiul hardware suprem, unde rezidă firmware-ul **OpenSBI** (`0x8000_0000 .. 0x8020_0000`). OpenSBI inițializează memoria DRAM, configurează protecția fizică a memoriei (`PMP`) și oferă un meniu minimal și standardizat de apeluri `ecall` (consolă debug `DBCN`, cronometru `TIME` și oprire curată `SRST`).
- **Supervisor Mode (`S-Mode`):** Nivelul dedicat nucleului sistemului de operare, unde **U-Boot** încarcă **`klastos-rv2.bin` la adresa fizică `0x8020_0000`** și sare la `_start(hart_id, dtb_ptr)` cu `a0 = hart_id` și `a1 = dtb_ptr` (pointerul fizic către arborele Flattened Device Tree al plăcii!).

> [!TIP]
> **💡 Analogie — OpenSBI ca administratorul clădirii (`M-Mode`)**
> Pe plăcile embedded clasice, fiecare nucleu OS trebuia să cunoască registre nedocumentate doar ca să tipărească primul caracter pe consolă sau să oprească alimentarea plăcii.
>
> Privește **OpenSBI (`M-Mode`)** ca pe **administratorul clădirii** care păstrează cheile tabloului general din subsol. Când sistemul nostru (**`klastOS` în `S-Mode`**) se mută în atelierul de la adresa `0x8020_0000`, primește acces direct și neîngrădit la nucleele CPU, memoria RAM și registrele vectoriale pe 256 de biți — plus un buton de interfon (`ecall`) prin care îi poate cere administratorului *„trimite acest octet pe consola serială”* (`sbi::console_putchar`) sau *„oprește alimentarea în siguranță”* (`sbi::system_reset`) încă din prima microsecundă de pornire!

Deschide `crates/arch-riscv64/src/boot.s` și urmărește secvența exactă executată pe nucleul de pornire (**`hart`** — *Hardware Thread*, denumirea oficială RISC-V pentru un fir fizic independent de execuție CPU) la `0x8020_0000`. Reține trei termeni RISC-V prezenți în aceste 20 de linii: **registrele `CSR`** (*Control and Status Registers*, registre privilegiate de configurare precum `sstatus` pentru starea procesorului și `stvec` pentru adresa de tratare a excepțiilor), o **excepție sincronă (`trap`** — *saltul automat al procesorului în codul nucleului la o întrerupere, `ecall` sau instrucțiune ilegală*) și **secțiunea `.bss`** (*zona din RAM rezervată variabilelor globale statice inițializate cu zero*):

```asm
_start:
    /* 1. Maschează întreruperile S-mode la pornire */
    csrci   sstatus, 2
    csrw    sie, zero

    /* 2. Loterie atomică pentru nucleul de boot */
    la      t2, __boot_hart_claimed
    li      t1, 1
    amoswap.w.aq t0, t1, (t2)
    bnez    t0, .Lsecondary_park

    /* 3. Deblochează Floating-Point (FS) & Vector (VS)! */
    li      t0, 0x6600
    csrc    sstatus, t0
    li      t0, 0x2200
    csrs    sstatus, t0

    /* 4. Instalează stvec, stiva 128 KiB, șterge .bss */
    la      t0, _riscv64_trap_vector
    csrw    stvec, t0
    la      sp, __stack_top
    /* ... zero [__bss_start, __bss_end) ... */
    call    kmain
```

Privește cu atenție **Pasul 3 (`li t0, 0x2200; csrs sstatus, t0`)** — acești șase octeți reprezintă cel mai important detaliu hardware din programarea AI bare-metal pe RISC-V!

De ce? Pentru a economisi energie și timp la salvarea registrelor pentru programele care nu folosesc virgulă mobilă sau vectori, specificația RISC-V pornește cu ambele câmpuri din registrul `sstatus` — **Floating-Point (`sstatus.FS`, biții `14:13`)** și **Vector Extension (`sstatus.VS`, biții `10:9`)** — setate pe `00` (**`Off`**). Dacă execuți fie și un banal `vsetvli` cât timp `sstatus.VS == 00`, procesorul declanșează instantaneu o **excepție de instrucțiune ilegală (`scause = 2`)**! Scriind `01` (**`Initial`**) în ambele câmpuri (`FS = 0x2000`, `VS = 0x0200`), deblocăm toate cele `32` de registre float (`f0..f31`) și toate cele `32` de registre vectoriale (`v0..v31`) înainte de intrarea în codul Rust.

> [!NOTE]
> **🔍 Sub capotă — Detecția sigură a lățimii `vlenb` (`probe_rvv_vlen_bits`)**
> Ce se întâmplă dacă cineva pornește `klastos-rv2.bin` pe un nucleu RISC-V mai vechi (sau în QEMU fără `v=true`) care nu posedă unitate vectorială RVV 1.0? Conform specificației RISC-V, biții `sstatus.VS` rămân blocați pe `00`, iar citirea registrului CSR **`vlenb` (`0xC22` — lungimea unui registru vectorial în octeți)** aruncă excepția `scause = 2`.
>
> În `crates/arch-riscv64/src/lib.rs`, funcția `cpu::probe_rvv_vlen_bits()` verifică mai întâi `(sstatus() & 0x0600) != 0`, apoi citește `csrr vlenb` sub protecția unui indicator atomic (`PROBE_TRAP_ACTIVE`) în `riscv64_trap_dispatch`. Dacă un nucleu fără vectori declanșează excepția, handlerul avansează pur și simplu `sepc` peste instrucțiune (`+2` pentru RVC comprimat, `+4` pentru 32 biți) și returnează `0` — permițând sistemului `klastOS` să comute automat pe `DotBackend::Scalar` fără panică! Pe Orange Pi RV2 (`SpacemiT K1`) și în `make run-riscv64`, `vlenb` returnează **`32` de octeți (`256` biți = `32 × culoare INT8`)**, iar `bsp-orangepi-rv2` activează automat `DotBackend::Rvv10`.

## 12.3 Anatomia buclei `dot_product_i8_rvv` linie cu linie

Deschide acum `crates/klast-ai/src/ops.rs` și analizează nucleul nostru vectorial **RVV 1.0** (`dot_product_i8_rvv`). Observă două tehnici clasice de programare vectorială în comentariile codului: **prelucrarea în fâșii** (*strip-mining* — tăierea unui vector de lungime arbitrară `N` în fâșii uniforme de câte `32` de culoare hardware, exact ca tunsul unui gazon în benzi paralele cu mașina de tuns iarba, îngustând automat ultima bandă de lângă gard) și **reducerea orizontală** (*horizontal reduction* — însumarea pe orizontală a tuturor celor `32` de culoare dintr-un registru vectorial într-un singur total scalar). Observă, de asemenea, disciplina strictă de siguranță: `#![deny(unsafe_code)]` protejează întreaga bibliotecă `klast-ai`, și *exclusiv* funcția `dot_product_i8_rvv` permite `#[allow(unsafe_code)]` pentru blocul de asamblare `.option arch, +v` de 18 linii:

```rust
unsafe {
    core::arch::asm!(
        ".option push",
        ".option arch, +v",
        // A. Zero pe 32 acumulatoare INT32 (v8..v11)
        "vsetvli    t1, zero, e32, m4, ta, ma",
        "vmv.v.i    v8, 0",
        // B. Zero pe registrul de reducere v12[0]
        "li         t1, 1",
        "vsetvli    zero, t1, e32, m1, ta, ma",
        "vmv.s.x    v12, zero",
        // C. Bucla strip-mining: 32 x INT8 -> INT32
        "1:",
        "vsetvli    t0, {len}, e16, m2, tu, ma",
        "vle8.v     v0, ({pa})",
        "vle8.v     v1, ({pb})",
        "vsext.vf2  v2, v0",
        "vsext.vf2  v4, v1",
        "vwmacc.vv  v8, v2, v4",
        "add        {pa}, {pa}, t0",
        "add        {pb}, {pb}, t0",
        "sub        {len}, {len}, t0",
        "bnez       {len}, 1b",
        // D. O singură însumare orizontală -> {acc}
        "vsetvli    t1, zero, e32, m4, ta, ma",
        "vredsum.vs v12, v8, v12",
        "vmv.x.s    {acc}, v12",
        ".option pop",
        pa = inout(reg) pa => _,
        pb = inout(reg) pb => _,
        len = inout(reg) len => _,
        acc = out(reg) acc,
        out("t0") _, out("t1") _,
        options(readonly, nostack),
    );
}
```

Fiecare instrucțiune din acest bloc rezolvă o problemă numerică sau de performanță reală. Să urmărim etapele **A**, **B**, **C** și **D** pe unitatea vectorială de `256 de biți` a plăcii Orange Pi RV2:

1. **Etapa A — Gruparea a patru registre de `256 biți` în `32 × acumulatoare INT32` (`e32, m4`):**
   Un singur registru vectorial de `256 biți` cuprinde **`32`** de valori `INT8` (`8 biți`), **`16`** valori `INT16` (`16 biți`) sau **`8`** valori `INT32` (`32 biți`). Configurând **`e32, m4`** (`SEW = 32 biți`, `LMUL = 4`), unim patru registre consecutive (`v8..v11` = `1024` biți în total!) în **`32` de acumulatoare paralele `INT32`** — câte o găleată dedicată pe 32 de biți pentru fiecare dintre cele `32` de culoare `INT8`! `vmv.v.i v8, 0` le aduce pe toate la zero dintr-o singură instrucțiune.
2. **Etapa C.1 — Strip-Mining independent de lungime și protecția cozii (`vsetvli t0, {len}, e16, m2, tu, ma`):**
   În loc să fixăm numărul `32` în cod și să scriem bucle separate pentru restul împărțirii, îi spunem procesorului prin `vsetvli`: *„Mai am `{len}` elemente; alocă-mi până la `VLMAX` culoare la `(SEW=16, LMUL=2)`.”* Pe SpacemiT K1 (`VLEN = 256`), `VLMAX(e16, m2)` este `(256 / 16) * 2 = 32`!
   - Pentru un rând Nano-Transformer cu `dim = 128`, `t0` procesează `32`, `32`, `32`, `32` (`4` pași în loc de `128` de iterații scalare!).
   - Dar dacă un model personalizat are `len = 70` (`32`, `32`, apoi o coadă parțială de `6` elemente)? Observă politica **`tu` (*tail-undisturbed* — coadă neatinsă)** din `vsetvli`! Când ultimul pas prelucrează doar `t0 = 6` culoare, `tu` garantează că sumele adunate anterior în culoarele `6..31` din `v8..v11` rămân intacte!
3. **Etapa C.2 — Încărcări `INT8` fără reconfigurare (`vle8.v` sub `e16, m2`):**
   Iată o bijuterie a standardului RVV 1.0 (§7.3): instrucțiunea `vle8.v` codifică lățimea efectivă de `8 biți` (`EEW = 8`) direct în opcode și își ajustează automat multiplicatorul de grup:
   $$\text{EMUL} = \frac{\text{EEW}}{\text{SEW}} \times \text{LMUL} = \frac{8}{16} \times 2 = 1 \text{ (m1)}$$
   Astfel, `vle8.v v0, ({pa})` și `vle8.v v1, ({pb})` încarcă `32` de ponderi `INT8` și `32` de activări `INT8` direct în `v0` și `v1` **fără niciun al doilea `vsetvli` în interiorul buclei fierbinți!**
4. **Etapa C.3 — Înmulțire-adunare cu lărgire fără depășire (`vsext.vf2` + `vwmacc.vv`):**
   De ce nu acumulăm produsele `INT8 × INT8` într-un registru `INT16`? Să verificăm cazul extrem: $(-128) \times (-128) = +16.384$. După doar **două** iterații, $16.384 + 16.384 = +32.768$ — valoare care **depășește `i16::MAX` (`32.767`)** și corupe complet scorurile rețelei!
   Extinzând semnul lui `v0` și `v1` la `INT16` (`vsext.vf2 v2, v0` și `vsext.vf2 v4, v1`) și executând **`vwmacc.vv v8, v2, v4`** (*Vector Widening Multiply-Accumulate*, `16 biți × 16 biți -> 32 biți`), toate cele `32` de produse se adună direct în `INT32` (`v8..v11`), garantând **identitate matematică la nivel de bit** față de `dot_product_i8_scalar` până la peste `4,1 milioane` de elemente!
5. **Etapa D — O singură reducere orizontală la final (`vredsum.vs` + `vmv.x.s`):**
   Însumarea orizontală între culoare ar frâna banda de asamblare dacă ar rula la fiecare pas. Păstrând cele `32` de sume independente pe tot parcursul buclei și executând **`vredsum.vs v12, v8, v12`** **o singură dată la ieșirea din buclă**, unitatea vectorială din SpacemiT K1 înlănțuie la viteză maximă instrucțiunile `vwmacc.vv`, iar `vmv.x.s` returnează rezultatul exact `i32` în Rust.

## 12.4 Benchmark Live (`ai bench`) și Pornirea pe Orange Pi RV2

Să punem motorul RVV 1.0 la treabă! Poți rula exact aceeași imagine `klastos-rv2.bin` în două moduri:

### 1. Verificare instantanee pe laptop în QEMU (`make run-riscv64`)
Pe orice sistem macOS sau Linux cu `qemu-system-riscv64` instalat, rulează:

```text
$ make run-riscv64
```

Comanda compilează `klastos-rv2.bin` (`riscv64gc-unknown-none-elf`), pornește OpenSBI + `klastOS` pe un procesor virtual RVV 1.0 pe `256 de biți` (`-cpu rv64,v=true,vlen=256 -icount shift=0`) cu interfață grafică `KlastWM` `1024×768` (`-device ramfb`) și cardul FAT32 `sd.img`, apoi deschide promptul `klastos>`. Tastează **`ai bench`**:

```text
klastos> ai bench
KlastAI Bare-Metal Nano-Transformer Benchmark (ai bench):
  Model            : /models/mochi_stories.klastai (L=4 H=4 D=128 FFN=64 V=192)
  Workload         : 16 forward passes x 385024 INT8 MACs/tok (6160384 total MACs)
  Hardware Target  : QEMU RISC-V 64 virt (rv64gcv / SpacemiT K1 profile)
  Vector Unit      : RISC-V RVV 1.0 active (VLEN=256-bit, 32x INT8 lanes/instruction)
  BACKEND                        CYCLES/TOK     MS/TOKEN    TOKENS/SEC   SPEEDUP
  ------------------------------------------------------------------------------
  Scalar Rust (i8->i32 loop)        3031177        3.031        329.9     1.00x
  RISC-V RVV 1.0 (256-bit SIMD)      472649        0.472       2115.8     6.41x
  ------------------------------------------------------------------------------
  Numerical Parity : PASS (Scalar & RVV 1.0 produced identical token IDs across 16 steps)
```

Privește cifrele din Tabelul 12.1 — măsurate live pe `16` parcurgeri complete `forward_token` prin toate cele 4 straturi (`6.160.384` operații MAC `INT8`, incluzând toate etapele `RMSNorm`, `RoPE`, `Softmax`, `KV-Cache` și `SwiGLU`):

| Backend de Execuție | Cicluri Retrase / Token | Latență / Token (ref. `@ 1 GHz`) | Viteză (`Tokeni / Secundă`) | Accelerație Totală Model | Paritate Exactă `INT32` |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **`Scalar Rust`** (`dot_product_i8_scalar`) | `3.031.177` | `3,031 ms` | `329,9 tok/s` | `1,00×` | Referință |
| **`256-Bit RISC-V RVV 1.0`** (`dot_product_i8_rvv`) | **`472.649`** | **`0,472 ms`** | **`2.115,8 tok/s`** | **`6,41×`** | **`PASS` (`16/16` identic)** |

> [!NOTE]
> **🔍 Sub capotă — De ce o unitate de `32` de culoare oferă o accelerație totală de `6,41×`? (Legea lui Amdahl)**
> O întrebare firească la primul contact cu SIMD este: *„Dacă `VLEN = 256` încarcă `32` de valori `INT8` deodată, de ce întregul Transformer nu devine de exact `32×` mai rapid?”*
>
> Răspunsul stă în **Legea lui Amdahl** (*principiul clasic din arhitectura calculatoarelor conform căruia accelerarea la infinit a `90%` dintr-un program lasă totuși neatinse celelalte `10%`, plafonând accelerația totală la `10×` — exact cum zborul cu un avion supersonic nu scurtează drumul de 30 de minute cu taxiul până la aeroport!*) și în două efecte fizice reale:
> 1. **Instrucțiunile auxiliare din bucla interioară:** Fiecare pas de 32 de elemente din `dot_product_i8_rvv` execută `vsetvli`, două încărcări `vle8.v`, două extensii de semn `vsext.vf2`, `vwmacc.vv` și avansarea pointerilor (`~10` instrucțiuni pentru `32` MAC-uri față de `~4–6` instrucțiuni pentru `1` MAC scalar $\approx 15\times$ reducere directă pe produsul scalar).
> 2. **Restul operațiilor din Transformer:** Odată ce înmulțirile de matrici se comprimă de `~15×`, procentul anterior mic (`5–10%`) petrecut în cuantizarea dinamică `quantize_slice_i8`, `rmsnorm`, rotațiile `rope` (`sin_f32`/`cos_f32`), combinarea float din `KV-Cache` și `silu` ajunge să reprezinte o cotă importantă din cele `472.649` cicluri rămase! Reducerea costului total al unui model complet de la `3,03 milioane` la `472k` cicluri — peste **`2.100 tokeni/secundă`** cu paritate `INT32` perfectă — este o demonstrație clasică a puterii arhitecturii vectoriale.

### 2. Scrierea pe cardul microSD și pornirea pe placa fizică Orange Pi RV2 (`klastos-rv2.bin`)
Pentru a rula `klastOS` direct pe o placă fizică **Orange Pi RV2**:

1. **Construiește imaginea bare-metal RV64GCV și scriptul U-Boot:**
   ```text
   $ make build-orangepi-rv2
   $ mkimage -C none -A riscv -T script \
       -d crates/bsp-orangepi-rv2/boot/boot.cmd boot.scr
   ```
2. **Copiază fișierele pe partiția FAT32 de boot a cardului microSD:** Copiază `klastos-rv2.bin`, `boot.scr` și directorul `/models/` (`mochi_stories.klastai` și `klastscript_helper.klastai`) pe prima partiție FAT32 (`mmc 0:1`) a unui card microSD pregătit cu firmware-ul **`SPL`** (*Secondary Program Loader* — micul program inițial de pornire care trezește memoria DRAM) + OpenSBI + U-Boot al plăcii Orange Pi RV2.
3. **Conectează `UART0` la `3,3V` (`115200 8N1`) + HDMI și alimentează prin USB-C:** U-Boot execută `fatload mmc 0:1 0x80200000 klastos-rv2.bin` urmat de `go 0x80200000 ${fdtcontroladdr}`. Într-o fracțiune de secundă vei vedea pe terminalul serial `[boot] RISC-V Vector 1.0 (RVV 1.0) active: VLEN=256-bit (32x INT8 lanes/instruction)` și spațiul grafic `KlastWM` cu Mochi pe ecranul HDMI!

---

### Privire de ansamblu: Nicio urmă de magie

Oprește-te o clipă și privește mașinăria completă pe care acum o înțelegi cap-coadă:
- Ai pornit în **Capitolele 1–3** reîmprospătând matematica de liceu și construind o simplă sumă ponderată (`z = w1*x1 + w2*x2 + b`) și ai urmărit cum aproximativ 60 de linii de Rust învață problema `XOR` coborând pas cu pas panta erorii.
- În **Capitolele 4–8**, ai așezat cuvintele pe o hartă de coordonate `D`-dimensională, ai îndreptat reflectoarele `Query`/`Key`/`Value` înapoi peste propoziții, ai comprimat numerele `FP32` în grile `INT8` ai deschis registrele vectoriale RISC-V de `256 de biți` și ai lucrat cu matematica aplicată — `RMSNorm`, Softmax, perplexitatea și `RoPE` — care ține totul laolaltă.
- În **Capitolele 9–12**, ai construit de la zero un motor AI `#![no_std]` fără dependențe (`crates/klast-ai`), l-ai integrat cooperativ într-un sistem de operare bare-metal bazat pe actori (`AiActor`), ți-ai antrenat propriile modele `.klastai` de `394 KiB` pentru povești și cod (`tools/train_nano/`) și le-ai accelerat de `6,41×` cu asamblare **RVV 1.0** pe **Orange Pi RV2**!

Fie că un model AI păstrează **385 de mii** de parametri în `394 KiB` de memorie RAM bare-metal sau **70 de miliarde** de parametri într-un centru de date, **nu există nicio fantomă ascunsă în mașinărie** — doar coordonate, produse scalare, reflectoare de atenție și inginerie de sistem limpede, pe care acum o poți citi, măsura și construi cu propriile mâini.
