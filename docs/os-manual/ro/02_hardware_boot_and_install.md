# Capitolul 2: Platforme hardware, secvența de boot și instalarea

## 2.1 Platforme hardware suportate și matricea de portabilitate

KlastOS separă codul de inițializare al procesorului (`crates/arch-*`), driverele perifericelor SoC (`crates/bcm283x`) și configurarea plăcii (`crates/bsp-*`), astfel încât același nucleu și aceleași servicii de actori se compilează neschimbate pe arhitecturi de 32 și 64 de biți:

| Platformă / Placă | SoC și Nucleu CPU | Tripletă Target Rust | Imagine Kernel și Adresă | Bază MMIO | Stare |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Raspberry Pi Zero / Zero W / Pi 1** | Broadcom **BCM2835**, ARM1176JZF-S (`1 GHz`, ARMv6K + VFPv2) | `targets/armv6k-none-eabihf.json` | `kernel.img` @ `0x0000_8000` | `0x2000_0000` | **Suport Tier 1** (Hardware și QEMU `-M raspi0`) |
| **Raspberry Pi Zero 2 W / Pi 3 (B, B+, A+)** | Broadcom **BCM2837 / 2837B0**, Quad Cortex-A53 (`64 biți` ARMv8-A + NEON) | `aarch64-unknown-none` | `kernel8.img` @ `0x0008_0000` | `0x3F00_0000` | **Suport Tier 1** (Hardware și QEMU `-M raspi3b`) |
| **Milk-V Duo S / QEMU `virt` (RISC-V)** | Sophgo **SG2000** (C906 `64 biți` RV64GC) / Generic Virt | `riscv64gc-unknown-none-elf` (`-C code-model=medany`) | `Image` @ `0x8020_0000` | DTB Placă | **Țintă de Portabilitate** (`.cargo/config.toml` și HAL pregătite) |

### Comparație Hardware: Raspberry Pi Zero / Zero 2 W vs. Raspberry Pi 3 (Model B, B+ și A+)

Deoarece pachetul `klastos-bsp-rpi3` (`kernel8.img`) accesează direct baza perifericelor `BCM2837` / `BCM2837B0` (`0x3F00_0000`) prin VideoCore IV Mailbox, PL011/MiniUART, Arasan EMMC și registrele GPIO, exact același fișier binar `kernel8.img` pornește fără nicio modificare pe **Raspberry Pi Zero 2 W** (`1,0 GHz`, `512 MB` RAM), **Raspberry Pi 3 Model B** (`1,2 GHz`, `1 GB` RAM), **Raspberry Pi 3 Model B+** (`1,4 GHz`, `1 GB` RAM) și **Raspberry Pi 3 Model A+** (`1,4 GHz`, `512 MB` RAM):

![Comparație la Scară Reală: Raspberry Pi Zero / Zero 2 W vs. Raspberry Pi 3 Model B / B+](../../assets/manual/vec_elec_boards_ro.svg)
*Figura 2.0 — Comparație fizică la scară exactă `1:1` între **Raspberry Pi Zero / Zero 2 W** (`65 × 30 mm`) și **Raspberry Pi 3 Model B / B+** (`85 × 56 mm`; Modelul A+ elimină secțiunea Ethernet/4×USB la `65 × 56 mm`), orientate vertical cu slotul `microSD` în partea de sus pentru alinierea directă a Pinului 1 (`3.3V`, pad pătrat stânga-sus) cu diagramele GPIO.*

#### Compatibilitate 100% pe Conectorul GPIO cu 40 de Pini și Atenționarea PoE pe Pi 3 B+

Pe toate plăcile **Raspberry Pi Zero / Zero W**, **Raspberry Pi Zero 2 W** și **Raspberry Pi 3 (Model B, B+ și A+)**:
- **Conector GPIO cu 40 de Pini 100% Identic:** Aranjarea fizică și electrică a conectorului `2 × 20` (pas `2,54 mm`) este identică pe fiecare model. Toate șinele de alimentare (`3.3V` pe `Pinii 1, 17`; `5V` pe `Pinii 2, 4`; `GND` pe `Pinii 6, 9, 14, 20, 25, 30, 34, 39`) și toate canalele BCM permise de `GpioActor` (`17, 27, 22, 23, 24, 25, 18, 12, 4, 2, 3`, alături de `5, 6, 13, 16, 19, 20, 21, 26`) se găsesc exact în aceeași poziție fizică. Prin urmare, **toate cele 11 scheme electronice și toate programele `.ks` din manualul KlastScript funcționează fără modificarea niciunui fir sau rând de cod**.

> **Atenționare Hardware — Conectorul de 4 Pini PoE pe Raspberry Pi 3 Model B+:** Imediat lângă `Pinii 37–40` ai conectorului principal GPIO, modelul **Pi 3 Model B+** include un mic conector separat **`2 × 2` (4 pini) PoE** legat direct la transformatorul portului `RJ45` Ethernet pentru un modul oficial PoE HAT. **Nu conectați fire jumper sau senzori pe acești 4 pini PoE**; orientați întotdeauna cablajul pornind de la **Pinul 1 (`3.3V`, pad pătrat spre capătul `microSD`)** al conectorului principal cu 40 de pini.

| Specificație | Pi Zero / Zero W | Pi Zero 2 W | Pi 3 Model B / B+ *(și A+)* |
| :--- | :--- | :--- | :--- |
| **Dimensiuni** | `65 × 30 mm` | `65 × 30 mm` | `85 × 56 mm` (`3B` / `3B+`); `65 × 56 mm` (`3A+`) |
| **Porturi Video, USB & LAN** | `mini-HDMI` + `1 × micro-USB OTG` + `micro-USB PWR` | `mini-HDMI` + `1 × micro-USB OTG` + `micro-USB PWR` | `HDMI` normal + `4 × USB-A` + `RJ45` (`3B` `100M` / `3B+` `GbE-USB2`); `1 × USB-A`, fără `RJ45` (`3A+`) |
| **Conector 40 Pini din Fabrică** | Prelipit pe variantele **`WH`** (nepopulat pe modelele de bază) | Prelipit pe **`Zero 2 WH`** (nepopulat pe modelul de bază) | **Mereu lipit din fabrică** pe `3B`, `3B+`, `3A+` *(4 pini PoE separați pe `3B+` — nu conectați fire!)* |
| **Imagine Kernel și SoC** | **`kernel.img`** (`BCM2835` `32 biți` ARMv6K @ `0x8000`) | **`kernel8.img`** (`BCM2837` `64 biți` AArch64 @ `0x80000`) | **`kernel8.img`** (`BCM2837` `1,2 GHz` pe `3B`; `BCM2837B0` `1,4 GHz` pe `3B+`/`3A+` @ `0x80000`) |
| **USB Host vs. USB Gadget** | `DWC2` OTG direct: **USB Host** (tastatură OTG) & **USB Gadget** (`CDC-ECM`) | `DWC2` OTG direct: **USB Host** (tastatură OTG) & **USB Gadget** (`CDC-ECM`) | **Doar USB Host** pe `3B`/`3B+` prin hub-ul intern `LAN9514`/`LAN7515` (tastatură `USB-A` directă; `3A+` păstrează OTG) |
| **Cip și Firmware Wi-Fi** | `CYW43438` / `43430` (`2,4 GHz`, `brcmfmac43430-sdio`) | `CYW43436` (`2,4 GHz`, `brcmfmac43436-sdio`) | `CYW43438` (`brcmfmac43430-sdio`) pe `3B`; **`CYW43455`** (`2,4/5 GHz` 802.11ac, `brcmfmac43455-sdio`) pe `3B+` și `3A+` |
| **Alimentare Recomandată** | Sursă `5V / 1,2A+` sau Power Bank `≥2.000 mAh` | Sursă `5V / 2,0A` sau Power Bank `≥2.000 mAh` (`2A`) | **Alimentator stabilizat `5V / 2,5A`** (rezervă mare de curent pe `5V` pentru servo; Power Bank `≥5.000 mAh` `2A+` portabil) |

### Unificarea BCM2835 și BCM2837 prin generice `const BASE: usize`

Toate driverele din `crates/bcm283x` sunt parametrizate la compilare prin adresa de bază MMIO (`Pl011Uart<const BASE: usize>`, `SystemTimer<const BASE: usize>`, `Bcm283xEmmc<const BASE: usize>`, `Bcm283xGpio<const BASE: usize>`, `Bcm283xRng<const BASE: usize>`, `Mailbox<const BASE: usize>`). Comutarea între `BCM2835_PERIPHERAL_BASE` (`0x2000_0000`) și `BCM2837_PERIPHERAL_BASE` (`0x3F00_0000`) nu introduce niciun cost la rulare și aplică bariere arhitecturale de memorie (`mmio::peripheral_barrier()` — CP15 `DMB` pe ARMv6 și `dmb sy` pe AArch64) la trecerea între periferice diferite, conform manualului Broadcom BCM2835/2837.

### Stratul de portabilitate RISC-V (`RV64GC`)

Fișierul `.cargo/config.toml` preconfigurează ținta `[target.riscv64gc-unknown-none-elf]` (`-C code-model=medany`), iar `ShellActor` (`klastfetch`) include deja identificarea arhitecturii RV64GC. Portarea pe plăci RISC-V precum **Milk-V Duo S** sau emulatorul QEMU `-M virt` nu necesită nicio modificare în `klastos-kernel`, `klastos-gfx`, `klastos-klastscript` sau `klastos-services` — ci doar adăugarea pachetului `crates/arch-riscv64` și conectarea trăsăturilor `ClockSource` la registrul `mtime`, `UartDevice` la UART 16550A și `BlockDevice` la controlerul SDHCI / VirtIO-Blk.

---

## 2.2 Secvența detaliată de pornire Bare-Metal (Boot Sequence)

Spre deosebire de PC-urile clasice care pornesc prin BIOS/UEFI direct pe procesorul central, plăcile Raspberry Pi cu cip Broadcom BCM283x pornesc **mai întâi procesorul grafic VideoCore IV**:

```text
 [ Alimentare 5V ]
      |
      v
 1. ROM intern VideoCore IV   ---> Citește partiția 1 FAT32 de pe cardul microSD
      |
      v
 2. bootcode.bin + start.elf  ---> Inițializează memoria SDRAM, citește config.txt,
      |                            încarcă kernel.img (0x8000) sau kernel8.img (0x80000)
      |                            și eliberează nucleul ARM 0 din starea de reset
      v
 3. arch-*/src/boot.s (_start)---> Maschează IRQ/FIQ, parchează nucleele 1..3 (wfe),
      |                            coboară EL3/EL2 -> EL1h (AArch64) sau SVC (ARMv6),
      |                            rulează auto-relocatorul PIC, activează VFPv2 / NEON,
      |                            setează vectorii VBAR, stiva de 128 KiB și curăță .bss
      v
 4. kmain (bsp-rpi-*/main.rs) ---> Inițializează FreeListAllocator de 16 MiB (KERNEL_HEAP),
      |                            pornește PL011 UART0 (115200 8N1) și SystemTimer (1 MHz),
      |                            alocă Framebuffer-ul dublu VideoCore IV 1024x768x32bpp
      v
 5. Ecranul de Boot Mochi     ---> Afișează sprite-ul Mochi 256x256 + bara de progres în 5 pași
      |                            în timp ce inițializează EMMC, FAT32, RNG, SLIP și GPIO
      v
 6. Lansare Actori & Bucla    ---> Creează Actorii #0..#6 și intră în poll_io_and_step()
      |
      v
 7. Ghid la Prima Pornire     ---> Verifică /.welcomed prin StorageActor; dacă lipsește,
                                   afișează fereastra Mochi Quick-Start (Enter/Space/Esc)
```

### Detalii esențiale ale inițializării la nivel jos

1. **Tranziția nivelurilor de privilegiu (Exception Levels):**
   - **AArch64 (`crates/arch-aarch64/src/boot.s`):** Maschează întreruperile `DAIF` (`msr daifset, #0xf`), verifică `mpidr_el1 & 0xff` pentru a opri nucleele secundare Cortex-A53 (`1..3`) într-o buclă `wfe` cu consum redus, coboară controlat din `EL3` în `EL2` (`SCR_EL3 = 0x05b1`) și din `EL2` în **`EL1h`** (`HCR_EL2.RW = 1 << 31`, `CNTHCTL_EL2 |= 0x3`, `SPSR_EL2 = 0x03c5`, `eret`). Activează unitatea vectorială FP/NEON (`CPACR_EL1.FPEN = 3 << 20`), încarcă tabela `_exception_vectors` (aliniată la 2.048 octeți) în `VBAR_EL1`, aduce la zero secțiunea `.bss` cu instrucțiuni `stp xzr, xzr` pe 16 octeți și apelează `kmain`.
   - **ARMv6 (`crates/arch-arm/src/boot.s`):** Maschează IRQ/FIQ (`cpsid if`), asigură modul `SVC` (`0x13`), rulează un **auto-relocator independent de poziție** (astfel încât `kernel.img` pornește identic atât la `0x0000_8000` pe hardware real, cât și la `0x0001_0000` sub QEMU `-M raspi0`, golind D-cache și invalidând I-cache), activează coprocesorul matematic **VFPv2** (`CPACR` `0x00F0_0000`, `FPEXC.EN = 0x4000_0000`), setează stiva `__stack_top` (`128 KiB`), curăță `.bss` și sare în `kmain`.
2. **Framebuffer-ul VideoCore IV și ecranul de pornire Mochi (`crates/bcm283x/src/framebuffer.rs` & `crates/gfx/src/splash.rs`):**
   - `Bcm283xFramebuffer` transmite o structură `PropertyBuffer` aliniată la 16 octeți pe canalul `8` al Mailbox-ului VideoCore (`MBOX_CH_PROP`), solicitând rezoluția fizică `1024 × 768` cu înălțimea virtuală `1024 × 1536` (`2 × 768` pagini pentru comutare hardware fără rupere de cadru prin `TAG_SET_VIRT_OFFSET = 0x0004_8009`) la `32 bpp` (`Xrgb8888` / `Xbgr8888`) și mascând adresa de magistrală VideoCore prin `& 0x3FFF_FFFF`.
   - La compilare, scriptul `crates/gfx/build.rs` redimensionează `assets/klastos_logo.jpeg` cu filtrare Lanczos3 în `klastos_logo_256_midnight.rgb`, `klastos_logo_256.alpha` și `klastos_logo_96.alpha`. În timpul pornirii, `present_boot_splash_step` îl desenează pe Mochi centrat pe paleta *Midnight Microkernel* (`#0D1117` fundal, `#F0F6FC` contur, `#38BDF8` bară de progres) de-a lungul celor 5 etape de inițializare.
3. **Ordinea deterministă de lansare a actorilor (`ActorId(0)..ActorId(6)`):**
   - `ActorId(0)` `TelemetryActor` (`"telemetry"`) $\rightarrow$ `ActorId(1)` `StorageActor` (`"storage"`) $\rightarrow$ `ActorId(2)` `WifiBootstrapActor` (`"wifi-fw"`) $\rightarrow$ `ActorId(3)` `NetActor` (`"net"`) $\rightarrow$ `ActorId(4)` `GpioActor` (`"gpio"`) $\rightarrow$ `ActorId(5)` `CompositorActor` (`"compositor"`) $\rightarrow$ `ActorId(6)` `ShellActor` (`"shell"`).
4. **Fereastra de bun-venit la prima pornire și oprirea sigură (`/.welcomed` și `cpu::park_for_poweroff()`):**
   - La pornire, `CompositorActor` trimite `StorageCmd::ReadFile { path: "/.welcomed" }` către `StorageActor`. Pe un card proaspăt pe care marcajul `/.welcomed` nu există încă, `CompositorActor` deschide automat fereastra centrată **Welcome & Quick-Start Guide** (`584 × 370 px`) cu Mochi, scurtăturile `KlastWM`, comenzile esențiale și instrucțiunile de oprire sigură. Apăsarea tastelor `Enter`, `Space` sau `Esc` închide ghidul și salvează `/.welcomed` prin `StorageActor` (ghidul poate fi redeschis oricând prin `welcome` sau `guide`).
   - Comanda `shutdown` (sau `poweroff`, `halt`, `Alt+Shift+Q`, ori `Ctrl+Alt+Del`) declanșează o oprire coordonată: `CompositorActor` difuzează `SystemCmd::PrepareShutdown` către scripturile, jocurile, editoarele și tonurile PWM active, așteaptă golirea operațiilor prin `ShutdownSyncBarrier`, trimite `StorageCmd::FlushAndSync` (`BlockDevice::sync`) către `StorageActor`, afișează ecranul final cu Mochi (*„SD card synced. It is now safe to unplug your Raspberry Pi.”*) și parchează procesorul ARM într-o buclă `wfi`/`wfe` cu consum minim (`cpu::park_for_poweroff()`).

---

## 2.3 Compilarea din surse și pregătirea cardului microSD

### Unelte necesare pe mașina gazdă (macOS și Linux)

- **Toolchain Rust** cu componenta `rust-src` (pentru `-Z build-std=core,alloc`), linkerul **LLVM `ld.lld`** și **`llvm-objcopy`**, **Python 3.9+** și **QEMU** (`qemu-system-arm` și `qemu-system-aarch64`):
  ```bash
  # macOS (Homebrew)
  brew install rust lld llvm qemu python3 typst
  ```

### Clonarea cu submodule și compilarea ambelor nuclee

Deoarece KlastOS integrează `klast-core` (`vendor/klast`) și `klastwm-core` (`vendor/klastwm`) ca submodule Git din organizația GitHub `klast-os`, clonați depozitul recursiv (sau inițializați submodulele într-o clonă existentă) înainte de compilare:

```bash
# Clonează KlastOS împreună cu submodulele vendor/klast și vendor/klastwm
git clone --recurse-submodules https://github.com/klast-os/klastOS.git
cd klastOS

# (Dacă ați clonat deja fără --recurse-submodules:)
git submodule update --init --recursive

# Construiește ARMv6 (kernel.img), AArch64 (kernel8.img) și imaginea MBR+FAT32 sd.img
make build

# Opțional: Descarcă și integrează firmware-ul Wi-Fi CYW43430 & CYW43436 în ./firmware/ și sd.img
make fetch-firmware
```

Comanda `make build` generează trei fișiere în rădăcina proiectului:
- `kernel.img` (~917 KiB) — binarul ARMv6K 32-biți hard-float pentru **Raspberry Pi Zero / Zero W**.
- `kernel8.img` (~848 KiB) — binarul AArch64 64-biți pentru **Raspberry Pi Zero 2 W / Pi 3 (Model B, B+ și A+)**.
- `sd.img` (64 MiB) — imaginea MBR + FAT32 pre-populată cu `/welcome.txt`, `/bookmarks.md`, `/examples/en/*.ks` (exemple în engleză), `/examples/ro/*.ks` (exemple în română), `/manual/*`, `/os-manual/*` și `/firmware/*` (fără `/.welcomed`, astfel încât ghidul grafic de bun-venit apare automat la prima pornire).

### Instalarea pas cu pas pe un card microSD fizic

1. Formatați un card microSD (2 GB–32 GB) cu tabelă de partiții **MBR și sistem de fișiere FAT32** (`MS-DOS (FAT32)` în Disk Utility pe macOS sau `mkfs.vfat -F 32` pe Linux).
2. Copiați în rădăcina cardului fișierele oficiale de boot ale GPU-ului Raspberry Pi:
   - `bootcode.bin`, `start.elf` și `fixup.dat` (din depozitul oficial `raspberrypi/firmware`, directorul `boot/`).
3. Copiați `kernel.img` (pentru Pi Zero / Zero W) **și/sau** `kernel8.img` (pentru Pi Zero 2 W / Pi 3 B, B+, A+) în rădăcina cardului, alături de directoarele `/examples/`, `/manual/`, `/os-manual/`, `/bookmarks.md` și `/firmware/` (`brcmfmac43430-sdio.{bin,txt}` pentru Pi Zero W și Pi 3 B; `brcmfmac43436-sdio.{bin,txt}` pentru Pi Zero 2 W; `brcmfmac43455-sdio.{bin,txt}` pentru Pi 3 B+ și Pi 3 A+).
4. Creați fișierul **`config.txt`** în rădăcina cardului microSD:
   ```ini
   # config.txt pentru KlastOS Bare-Metal pe Raspberry Pi
   enable_uart=1
   core_freq=250
   hdmi_force_hotplug=1
   hdmi_group=2
   hdmi_mode=16          # 1024x768 @ 60 Hz
   framebuffer_width=1024
   framebuffer_height=768
   framebuffer_depth=32
   # Selectat automat de start.elf, sau fixat explicit:
   # arm_64bit=1         # Încarcă kernel8.img pe Pi Zero 2 W / Pi 3 (B, B+, A+)
   ```
5. *(Fișiere opționale de configurare pentru serviciile Wi-Fi și E-mail din Milestone 7)*: Puteți adăuga în rădăcină `/wifi.conf` și `/mail.conf` (schemele complete sunt documentate în Capitolul 5 și în Anexă).

---

## 2.4 Conectivitate de rețea (SLIP și USB `CDC-ECM`) și rularea în QEMU

### Pornirea KlastOS în emulatorul QEMU

```bash
# Emulare AArch64 pe 64 de biți (Pi Zero 2 W / Pi 3B+) cu fereastră grafică + consolă serială
make run-rpi-zero2

# Emulare ARMv6 pe 32 de biți (Pi Zero / Zero W)
make run-rpi-zero

# Pornire cu punte Internet reală și TLS 1.3 prin tools/slip_gateway.py pe UART1
make run-net-rpi-zero2
```

### Puntea serială SLIP și modul USB Ethernet Gadget (`CDC-ECM`)

- **Transportul SLIP activ (`v0.1.0` integrat):** `NetActor` utilizează `SlipNetDevice` peste `MiniUart` (`UART1`) la `115.200 8N1` (`MAC 02:4b:4c:53:54:01`, IPv4 `10.0.2.15/24`, gateway `10.0.2.2`, DNS `10.0.2.3`). Împreună cu puntea gazdă `python3 tools/slip_gateway.py`, KlastOS efectuează rezoluții DNS reale, sincronizare de ceas SNTPv4, ping ICMP, cereri HTTP/1.1 și conexiuni criptate **TLS 1.3** (`klast https://en.wikipedia.org/wiki/Microkernel`). Chiar și fără cablu conectat, `SlipNetDevice` include un portal virtual intern care răspunde pentru domeniul `klastos.host` pe HTTP și TLS 1.3!
- **USB Ethernet Gadget (`CDC-ECM` peste controlerul Synopsys DWC2 OTG):** Deoarece `NetActor<D: NetDevice, R, C>` este complet generic peste trăsătura `klastos_hal::NetDevice`, conectarea portului USB OTG de date al unei plăci **Raspberry Pi Zero / Zero 2 W** (sau **Pi 3 Model A+**) la un laptop macOS sau Linux (printr-un driver `NetDevice` `CDC-ECM`) expune o placă de rețea Ethernet virtuală standard (`usb0` pe Linux, `enX` pe macOS). Activând partajarea conexiunii (*Internet Sharing* pe macOS sau `ipv4.method shared` în NetworkManager pe Linux), KlastOS obține automat adresă IPv4 și ora exactă prin DHCPv4 și SNTPv4. *(Notă: Pe **Raspberry Pi 3 Model B și B+**, magistrala internă DWC2 USB este rutată prin hub-ul `LAN9514` / `LAN7515` cu 4 porturi USB Host și punte Ethernet, astfel încât modul USB Gadget nu este disponibil pe porturile `USB-A` — folosiți conectarea directă a tastaturii pe `USB-A` împreună cu puntea `SLIP` pe `UART1`.)*

---

## 2.5 Ghid practic de început: Primele 10 minute în KlastOS

Imediat după ecranul de pornire Mochi de 1,2 secunde (în QEMU cu `make run-net-rpi-zero2` sau pe o placă Raspberry Pi reală), întregul sistem poate fi controlat coerent și rapid direct din tastatură, fără ferestre suprapuse haotic. Urmați acest traseu în cinci pași pentru a stăpâni **`KlastWM`**, cititorul **`klast`**, editorul **`KlastEdit`**, **jocurile Arcade** și oprirea în siguranță:

### Pasul 1 — Fereastra de bun-venit și explorarea sistemului

1. **Închiderea (sau redeschiderea) ghidului Mochi:** Pe un card microSD proaspăt (unde `/.welcomed` nu există încă), se deschide centrat fereastra **Welcome & Quick-Start Guide**. După parcurgerea scurtăturilor, apăsați **`Enter`**, **`Space`** sau **`Esc`** pentru a intra în terminalul `[#1] shell - KlastOS Terminal`. Puteți reafișa oricând acest ghid tastând `welcome` (sau `guide`).
2. **Primele comenzi de inspecție:** La promptul `klastos> `, rulați:
   ```text
   klastos> klastfetch
   klastos> ps
   klastos> ls
   ```
   `klastfetch` desenează emblema Mochi `96 × 96` alături de arhitectură, rezoluție, actori și memorie; `ps` afișează toți actorii activi (`telemetry`, `storage`, `wifi-fw`, `net`, `gpio`, `compositor`, `shell`) și memoria *heap* deținută de fiecare; `ls` listează rădăcina FAT32 (`/examples`, `/manual`, `/os-manual`, `/firmware`, `bookmarks.md`, `highscores.txt`, `welcome.txt`). Rulați `top` pentru monitorul live la 2 Hz (`q` pentru ieșire).

### Pasul 2 — Navigarea între ferestre, moduri și spații în `KlastWM`

`KlastWM` așază automat toate aplicațiile în mozaic (*tiling*), astfel încât nicio fereastră nu rămâne ascunsă:

- **Ferestre alăturate (`56% : 44%` Master-Stack):** Apăsați **`Alt+Enter`** (sau comanda `wm term`) pentru a deschide un al doilea terminal. Prima fereastră ocupă coloana stângă **Master** (`56%`), iar ferestrele noi se împart egal în coloana dreaptă **Stack** (`44%`).
- **Schimbarea focusului și promovarea ferestrelor:**
  - Apăsați **`Alt+Tab`**, **`Alt+j` / `Alt+k`** sau **`Ctrl+N`** (compatibil și pe cablu serial UART) pentru a muta chenarul luminos cyan între ferestre (fereastra activă poartă simbolul `*` în bara superioară de `26 px`).
  - Apăsați **`Alt+z`** (`wm zoom`) pentru a aduce fereastra focalizată în panoul principal Master, ori **`Alt+h` / `Alt+l`** (`wm mfact -/+`) pentru a îngusta sau lăți dinamic coloana Master.
- **Modul Monocle (ecran complet) și cele 9 etichete de spațiu (`1..9`):**
  - Apăsați **`Alt+M`** (sau **`Ctrl+T`**) când doriți ca editorul, manualul sau jocul curent să ocupe tot ecranul (`[M] MONOCLE`); apăsați din nou **`Alt+M`** pentru a reveni la vizualizarea alăturată (`[]= TILING`).
  - Apăsați **`Alt+1` .. `Alt+9`** (`wm tag <1..9>`) pentru a comuta între cele nouă spații virtuale de lucru și **`Alt+Q`** pentru a închide fereastra secundară activă (terminalul primar `WindowId(1)` este protejat împotriva închiderii accidentale).

### Pasul 3 — Citirea manualelor offline și navigarea Web cu `klast`

Browserul `klast` reunește documentația locală de pe cardul SD și paginile web criptate TLS 1.3 într-o interfață curată, fără distrageri:

1. **Deschiderea `klast` lângă terminal:** Rulați `klast` (deschide `/bookmarks.md` într-un panou alăturat) sau indicați direct un document:
   ```text
   klastos> klast /os-manual/index.md
   ```
2. **Derulare și salt prin linkuri numerotate:** Derulați cu **`j` / `k`** (sau săgețile `Sus` / `Jos`), avansați câte o pagină cu **`Space`** / **`u`** și urmați orice legătură **`[1]`**, **`[2]`**, ... apăsând **`g`**, tastând numărul și apăsând **`Enter`**. Tasta **`b`** (sau `Backspace`) revine la pagina anterioară.
3. **Pagini HTTPS și salvare offline în Markdown:** Cu puntea de rețea activă (`make run-net-rpi-zero2`), apăsați **`o`**, introduceți o adresă precum `https://en.wikipedia.org/wiki/Actor_model` și apăsați **`Enter`**. Motorul `klast-core` elimină automat parametrii de urmărire și reclamele, afișând doar textul esențial. Apăsați **`s`** pentru a salva articolul curat în `/bookmarks/<slug>.md`, sau **`q`** pentru a închide `klast`.

### Pasul 4 — Editare în `KlastEdit`, programe KlastScript și jocuri Arcade

1. **Scrierea și rularea codului în paralel:** Rulați `edit salut.ks` pentru a deschide `KlastEdit` în dreapta terminalului. Apăsați **`i`** pentru modul `INSERT`, scrieți `print("Salut din KlastOS!")`, reveniți în `NORMAL` cu **`Esc`** și salvați cu **`Ctrl+S`** sau `:w` (ori apăsați **`Tab`** pentru a naviga în bara Plan 9 Acme `[ Save | Reload | Exec | Close ]`). Comutați în terminal cu **`Alt+Tab`** și rulați `run salut.ks` — sau explorați geometria interactivă cu `run /examples/ro/geometrie.ks` (`Ctrl+C` oprește instantaneu orice script).
2. **Suita de jocuri clasice Arcade:** Tastați `games` pentru a vedea clasamentul salvat în `/highscores.txt`, apoi lansați **`snake`**, **`tetris`**, **`pong`** sau **`batty`**. Fiecare joc rulează cooperativ la 40 Hz în propria fereastră `KlastWM` fără a încetini restul sistemului (`P` pauză, `Q` sau `Esc` ieșire).

### Pasul 5 — Oprirea ordonată înainte de deconectarea alimentării

Pentru a proteja sistemul de fișiere FAT32 și scorurile salvate, încheiați întotdeauna sesiunea cu comanda **`shutdown`** (sau **`poweroff`**, ori scurtătura **`Alt+Shift+Q`**): KlastOS oprește actorii activi, sincronizează cardul SD prin `StorageActor` și afișează ecranul Mochi *„SD card synced. It is now safe to unplug your Raspberry Pi.”* înainte de oprirea procesorului.
