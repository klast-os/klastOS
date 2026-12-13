# Capitolul 1: Filozofia sistemului și arhitectura generală

## 1.1 De ce un microkernel/unikernel de actori `#![no_std]` în Rust în loc de POSIX/UNIX?

Standardele POSIX și UNIX au fost concepute în epoca minicalculatoarelor partajate între mai mulți utilizatori, dotate cu unități hardware de gestiune a memoriei (MMU), discuri de *swap* și compilatoare C fără verificare statică a proprietății asupra memoriei. Transpunerea întregului model POSIX pe o plăcuță embedded cu un singur utilizator precum **Raspberry Pi Zero W** (un singur nucleu `1 GHz` ARM1176JZF-S cu `512 MiB` RAM) introduce trei costuri structurale majore:

1. **Autoritate ambientală și fragilitatea stării partajate:** Într-un nucleu monolitic în C, o eroare într-un parser FAT32, într-un descriptor USB sau într-o rutină grafică rulează în modul supervizor cu acces nerestricționat la întreaga memorie a nucleului.
2. **Complexitatea apelurilor de sistem blocante:** Suportul pentru apeluri sincrone blocante (`read()`, `select()`, `futex()`) impune stive de kernel separate pentru fiecare fir preemptiv, lacăte reentrante în rutinele de întrerupere și condiții subtile de cursă între drivere.
3. **Costul comutării de context MMU și al invalidării TLB pe ARMv6:** Izolarea driverelor mici (`UART`, `GPIO`, `FAT32`, `TCP/IP`, `WM`) în procese POSIX separate necesită comutarea spațiilor virtuale ARMv6 și copierea repetată a datelor (`copy_to_user` / `copy_from_user`) la fiecare operație de intrare/ieșire.

**KlastOS** adoptă o arhitectură radical mai curată — îmbinând **eficiența unui singur spațiu fizic de adrese (specifică unui unikernel)** cu **descompunerea modulară strictă a unui microkernel bazat pe mesaje**:

- **Izolare software garantată la compilare (`#![forbid(unsafe_code)]`):** În locul excepțiilor hardware de pagină la rulare, verificatorul de împrumuturi (*borrow checker*) din Rust interzice la compilare pointerii invalizi, depășirile de tampon (*buffer overflows*) și accesul mutabil partajat. Toate pachetele de servicii și aplicații (`klastos-hal`, `klastos-gfx`, `klastos-services`, `klastos-klastscript`) sunt compilate cu `#![forbid(unsafe_code)]`.
- **Transfer de proprietate Zero-Copy:** Trimiterea unui tampon `Vec<u8>` (`StorageEvent::FileData`) sau a unei liste de desenare 2D `DrawList` (`Message::SubmitDrawList`) de la un actor la altul mută doar trei cuvinte-mașină (`ptr`, `len`, `cap`) în cutia poștală circulară a destinatarului în timp $O(1)$ — compilatorul garantând static faptul că expeditorul nu mai poate accesa acel tampon!
- **Ture deterministe până la finalizare (*Run-to-Completion*):** Fiecare actor prelucrează câte un singur `Message` pe tură prin `Actor::handle(&mut self, msg: Message, ctx: &mut Context<'_>)` și returnează controlul planificatorului cooperativ. Nu există condiții de cursă preemptive, interblocări pe lacăte între actori și nici stive dedicate per fir de execuție.

---

## 1.2 Stratificarea pachetelor (*Crates*), nucleele partajate prin submodule și HAL

Spațiul de lucru KlastOS (`Cargo.toml`, Rust Edition `2024`, licență `GPL-3.0-only`) este organizat în **10 pachete strict stratificate plus 2 nuclee `#![no_std]` partajate prin submodule Git** (`vendor/klast` și `vendor/klastwm`), astfel încât nucleul portabil, motoarele grafice și serviciile utilizator să nu depindă niciodată de registrele unui cip anume:

```text
+-----------------------------------------------------------------------------+
|                   Pachete de Suport pentru Plăci (BSPs)                     |
|   crates/bsp-rpi-zero (kernel.img)    |    crates/bsp-rpi3 (kernel8.img)    |
+-------------------+-------------------+-------------------+-----------------+
                    |                                       |
        +-----------+-----------+               +-----------+-----------+
        |   crates/arch-arm     |               |  crates/arch-aarch64  |
        | (Boot & CPU ARMv6K/v7)|               | (Boot ARMv8 EL3->EL1) |
        +-----------+-----------+               +-----------+-----------+
                    \                                       /
                     +------------------+------------------+
                                        |
                    +-------------------+-------------------+
                    |           crates/services             |
                    |  shell, compositor, storage, net,     |
                    |  browser, editor, arcade, script, gpio|
                    |        #![forbid(unsafe_code)]        |
                    +--+----------+-----+------+---------+--+
                       |          |            |         |
   +-------------------+          |            |         +------------------+
   |                              |            |                            |
+--v------------------+  +--------v--------+ +-v---------------+ +----------v--------+
| Submodule Partajate |  |  crates/kernel  | |   crates/gfx    | |crates/klastscript |
| - klastwm-core      |  | Actor,Scheduler | | Rasterizare 2D, | | Lexer, Parser, VM |
| - klast-core        |  | FreeListAlloc   | | Braille, OLED   | | #![forbid(unsafe)]|
| #![forbid(unsafe)]  |  +--------+--------+ +--------+--------+ +----------+--------+
+---------------------+           \                   |                    /
                                   +------------------+-------------------+
                                                      |
                                         +------------v------------+
                                         |  crates/bcm283x -> hal  |
                                         | Drivere MMIO & Interf.  |
                                         | #![forbid(unsafe)] HAL  |
                                         +-------------------------+
```

### Nuclee multiplatformă partajate prin submodule Git (Organizația `klast-os`)

Atât managerul de ferestre (`KlastWM`), cât și browserul minimalist Web/Markdown (`klast`) au pornit ca proiecte independente înaintea dezvoltării KlastOS și sunt menținute în depozite dedicate sub **organizația GitHub `klast-os`**, integrate în KlastOS ca submodule Git în `vendor/` (cu `exclude = ["vendor/klast", "vendor/klastwm"]` în `Cargo.toml` din rădăcină, astfel încât țintele desktop să rămână decuplate de compilarea bare-metal):

- **`klastwm-core` (`vendor/klastwm/crates/klastwm-core` — `https://github.com/klast-os/klastwm`):** Nucleu `#![no_std]` + `alloc` (`#![forbid(unsafe_code)]`) partajat între `CompositorActor` din KlastOS și distribuția independentă `klastwm` pentru Linux/BSD (X11 și Wayland). Oferă motorul geometric `MasterStack` și `Monocle`, 9 etichete virtuale de spațiu (`1..=9`), redimensionarea dinamică a coloanei Master (`mfact`) și promovarea `zoom`, decodorul de scurtături ANSI pe `35 ms` (`AnsiChordDecoder`), `WelcomeGuideSpec` și paleta `MIDNIGHT_SLATE`.
- **`klast-core` (`vendor/klast/crates/klast-core` — `https://github.com/klast-os/klast`):** Motor `#![no_std]` + `alloc` (`#![forbid(unsafe_code)]`) partajat între `KlastBrowserActor` din KlastOS și cititorul multiplatformă `klast` (Linux, BSD, macOS, Windows). Include curățarea parametrilor de urmărire (`utm_*`, `fbclid`, `gclid`), rescrierea domeniilor greoaie (`wikipedia.org` $\rightarrow$ `m.wikipedia.org`, `reddit.com` $\rightarrow$ `old.reddit.com`), parserul unificat HTML/Markdown/Gemtext (`DomNode`), exportul Markdown (`dom_to_markdown`), motorul de așezare în pagină (`layout_document`) și paleta `MIDNIGHT_READER`.

### Cele șapte trăsături pure din `crates/hal`

`klastos-hal` definește șapte interfețe independente de hardware folosind `#![no_std]` și `#![forbid(unsafe_code)]`, raportând erorile uniform prin `HalError` (`NotInitialized`, `InvalidConfig`, `WouldBlock`, `BufferExhausted`, `Timeout`, `IoFault`, `Unsupported`):

| Trăsătură HAL | Rol și metode principale | Driver BCM283x (`crates/bcm283x`) |
| :--- | :--- | :--- |
| **`UartDevice`** | I/O serial neblocant (`init`, `try_read_byte`, `try_write_byte`, `flush`, `UartWriter`). | `Pl011Uart<BASE>` (`UART0`) și `MiniUart<BASE>` (`UART1`) |
| **`ClockSource`** | Ceas monoton pe 64 de biți (`frequency_hz`, `now_ticks`, `now_micros`, `spin_delay_micros`). | `SystemTimer<BASE>` (`1 MHz`, citire sigură la depășire `CHI:CLO`) |
| **`FramebufferDevice`** | Afișare video cu dublu tampon (`init`, `info`, `buffer_mut`, `pixels_u32_mut`, `present`). | `Bcm283xFramebuffer<BASE>` (`1024×768×32bpp`, `virtual_height=1536`) |
| **`BlockDevice`** | Stocare pe sectoare LBA de 512 B (`init`, `block_size`, `block_count`, `read_blocks`, `write_blocks`, `sync`). | `Bcm283xEmmc<BASE>` (Arasan SDHCI/EMMC, SDSC și SDHC/SDXC) |
| **`RngSource`** | Sursă criptografică de entropie (`RngCore + CryptoRng`: `init`, `try_next_u32`, `fill_entropy`). | `Bcm283xRng<BASE>` (HRNG hardware + CSPRNG ChaCha20 cu 20 runde) |
| **`GpioDevice`** | Pini digitali, PWM servo/audio 50 Hz și I2C1 (`set_mode`, `write`, `read`, `Bcm283xI2c1`). | `Bcm283xGpio<BASE>` (`GPFSELn`/`GPSETn`/`GPCLRn`/`GPLEVn`) |
| **`NetDevice`** | Transmisie/recepție cadre Ethernet L2 (`init`, `mac_address`, `mtu`, `link_state`, `transmit`, `receive`). | `SlipNetDevice<MiniUart>` (SLIP RFC 1055 + portal virtual L2) |

Observați o alegere arhitecturală deliberată: **în `klastos-hal` nu există un controler global de întreruperi asincrone.** Întreruperile hardware rămân mascate la nivelul procesorului (`cpsid if` pe ARMv6; `msr daifset, #0xf` pe AArch64), în timp ce planificatorul cooperativ interoghează neblocant cozile FIFO hardware la intervale sub-milisecundă. Această decizie elimină complet erorile de reentranță ISR, menținând o rată constantă de `40 FPS` în compozitorul grafic și comunicație rapidă la `115.200 baud`.

---

## 1.3 Modelul de memorie și atribuirea *Heap* per actor

Chiar și fără activarea unui MMU pe ARMv6, KlastOS menține o contabilitate riguroasă a memoriei dinamice în `crates/kernel/src/allocator.rs`:

- **Alocatorul cu coalescență `FreeListAllocator` (`KERNEL_HEAP`):** La pornire, `kmain` inițializează o regiune *heap* dedicată de **`16 MiB`** (`KERNEL_HEAP_BYTES = 16 * 1024 * 1024`) imediat deasupra stivei de boot de `128 KiB` (`__heap_start`). `FreeListAllocator` gestionează blocuri aliniate la dimensiunea `FreeBlock` (`8 B` pe ARMv6 32-biți, `16 B` pe AArch64 64-biți), cu **zero octeți pierduți pe antete per alocare** (deoarece `GlobalAlloc::dealloc` din Rust furnizează `Layout`-ul exact la eliberare) și cu unificare bidirecțională imediată a blocurilor libere adiacente.
- **Atribuirea memoriei cu transfer de proprietate:** La fiecare apel `actor.handle(msg, &mut ctx)`, planificatorul măsoară variația netă a memoriei alocate și o atribuie acelui `ActorId`. Mai mult, atunci când Actorul A trimite un mesaj care deține tampoane pe *heap* (`DrawList`, `FileData`, `HttpFetchResponse`) către Actorul B, `Scheduler` apelează `Message::owned_heap_bytes()` pentru a **transfera contabilitatea acelor octeți de la expeditorul A la destinatarul B**. Astfel, comenzile `ps` și `top` reflectă amprenta reală de memorie a fiecărui actor, fără derivă în timp.

---

## 1.4 Topologia actorilor și concurența prin schimb de mesaje

La pornire, `kmain` lansează **șapte actori fundamentali de sistem** (`ActorId(0)` până la `ActorId(6)`) și abonează cinci dintre ei la bătăile periodice de ceas de `40 Hz` (`25 ms`, `Message::Tick`). Comenzile utilizatorului lansează dinamic actori de aplicație izolați (`ActorId(7+)`):

```text
                    [ Consolă Fizică UART0 / Tastatură USB HID ]
                                         |
                                 Message::SerialRx(u8)
                                         v
             +-------------------------------------------------------+
             |          CompositorActor ("compositor", #5)           |
             |  KlastWM Tiling/Monocle + Dublu-Buffer VideoCore IV   |
             |  Alt+Enter/Tab/M/Q, Ctrl+T/N, Bun-Venit & Oprire Sig. |
             +----+----------------------+----------------------+----+
                  | SerialRx (focus)     | SubmitDrawList       | SerialRx (focus)
                  v                      | / CreateWindow       v
     +------------------------+          |         +-----------------------------+
     | ShellActor ("shell",#6)|----------+         | Actori Grafici / Aplicații  |
     | CLI, Paginator, TUI    |                    | - KlastEditActor ("edit")   |
     +--+----+----+----+---+--+                    | - KlastBrowserActor("klast")|
        |    |    |    |   |                       | - ArcadeActor ("arcade")    |
        |    |    |    |   +---- spawn ----------->| - ScriptActor ("script")    |
        |    |    |    |                           +------+---------------+------+
        |    |    |    |                                  |               |
        v    |    |    +------------------+               | GpioRequest   | HttpFetch
  +----------+--+ |                       |               v               v
  |TelemetryAct.| | StorageRequest        |        +-------------+ +-------------+
  |("telemetry",| v                       |        | GpioActor   | | NetActor    |
  |    #0)      | +---------------------+ |        | ("gpio",#4) | | ("net", #3) |
  | KernelStats | | StorageActor        | |        | 19 Pini     | | smoltcp +   |
  +-------------+ | ("storage", #1)     |<+        | Permiși     | | HRNG/TLS1.3 |
                  | Arasan EMMC + FAT32 |          +-------------+ +-------------+
                  +----------+----------+
                             ^
                             | StorageCmd::ReadBlob (fragmente cooperative 2 KiB)
                  +----------+----------+
                  | WifiBootstrapActor  |
                  | ("wifi-fw", #2)     |
                  | Ciclu: FW_WAIT      |
                  | -> CRC32 -> READY   |
                  +---------------------+
```

### Invarianții planificatorului cooperativ (`crates/kernel/src/scheduler.rs`)

1. **Cutii poștale mărginite (`DEFAULT_INBOX_CAPACITY = 256`):** Niciun actor producător nu poate epuiza memoria *heap* de 16 MiB inundând un consumator mai lent; `ctx.send(target, msg)` returnează `Err(SendError::InboxFull(target))` când coada este plină.
2. **Comasarea pe loc a mesajelor `Tick`:** Dacă un actor are deja un `Message::Tick` neprelucrat la coada cutiei sale poștale când expiră următoarea perioadă de `25 ms`, planificatorul actualizează `now_ticks` pe loc în loc să acumuleze bătăi vechi.
3. **Prioritate pentru mesajele urgente de control (`is_urgent_control()`):** `Message::TerminateActor` (`kill <id>`), `Message::ScriptInterrupt` (`Ctrl+C`) și `Message::SystemControl(SystemCmd::PrepareShutdown)` (`shutdown`) sunt inserate direct în **fruntea** cutiei poștale, garantând oprirea imediată a oricărui script sau joc. Dacă inbox-ul este deja plin, mesajul urgent elimină cel mai vechi mesaj din coadă (`pop_back` + `push_front`), deci semnalele de control nu sunt niciodată pierdute — cu prețul pierderii unui mesaj de date vechi.
4. **Secvențierea asincronă la pornire (`ActorLifecycleState`):** Actorii hardware care depind de fișiere binare externe — precum `WifiBootstrapActor` (`"wifi-fw"`) — pornesc în starea `WaitingForFirmware` (`FW_WT`), primesc blob-urile `/firmware/brcmfmac4343*.{bin,txt}` de la `StorageActor` în calupuri de `2.048` octeți fără a bloca terminalul sau ecranul, verifică suma de control CRC-32 IEEE 802.3 și trec apoi în starea `Ready` (`READY`).
