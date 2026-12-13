# Capitolul 3: Interfața în linie de comandă (`ShellActor`) și utilitarele de sistem

## 3.1 Arhitectura `ShellActor` și editarea liniei de comandă

`ShellActor` (`crates/services/src/shell.rs`, înregistrat cu numele `"shell"` și `ActorId(6)`) este interpretul interactiv principal din KlastOS. Spre deosebire de un *shell* UNIX (`bash` sau `zsh`) care se blochează în `waitpid()` cât timp rulează un proces copil, `ShellActor` este un **automat cu stări 100% asincron și condus de evenimente**:

- La pornire, `ShellActor` trimite `Message::CreateWindow` către `CompositorActor` pentru a deschide fereastra primară `WindowId(1)` (`[#1] shell - KlastOS Terminal`), oglindind în același timp ieșirea text și pe portul fizic UART (`ctx.emit_console(...)`).
- Fiecare comandă tastată este tradusă în mesaje tipizate (`StorageRequest`, `QueryTelemetry`, `NetQueryStatus`, `GpioRequest`, `WmCommand` sau `ctx.spawn_actor(...)`). Cât timp așteaptă răspunsul — sau cât timp un `ScriptActor` rulează în prim-plan ori afișează o fereastră TUI — `ShellActor` cedează imediat procesorul la finalul metodei `handle()`, permițând compozitorului (`40 FPS`), stivei de rețea și actorilor din fundal să ruleze fără întrerupere.

### Scurtături de tastatură în terminal

| Tastă / Combinație | Cod Hex | Acțiune în `ShellActor` |
| :--- | :---: | :--- |
| **`Backspace` / `Del`** | `0x08` / `0x7F` | Șterge ultimul caracter din linia de comandă curentă. |
| **`Ctrl+U`** | `0x15` | Golește complet linia de comandă în curs de editare. |
| **`Ctrl+L`** | `0x0C` | Curăță ecranul terminalului și reafișează promptul `klastos> `. |
| **`Ctrl+C`** | `0x03` | Anulează linia curentă, închide `top` / `cat --page` sau trimite mesajul urgent `Message::ScriptInterrupt` pentru a opri un script `.ks` ori un dialog TUI. |
| **`Alt+Enter`** | `ESC`+`0x0D` | Interceptat global de `CompositorActor`: deschide un terminal nou `ShellActor` (`shell-2..N`). |
| **`Alt+Tab` / `Ctrl+N`** | `ESC`+`0x09` / `0x0E` | Interceptat global de `CompositorActor`: mută focusul pe fereastra următoare. |
| **`Alt+M` / `Ctrl+T`** | `ESC`+`m` / `0x14` | Interceptat global de `CompositorActor`: comută aranjamentul `Tiling` ↔ `Monocle`. |
| **`Alt+Q`** | `ESC`+`q` | Interceptat global de `CompositorActor`: închide fereastra activă (terminalul primar este protejat). |
| **`Alt+Shift+Q`** | `ESC`+`Q` | Interceptat global de `CompositorActor`: inițiază secvența ordonată de oprire sigură. |

---

## 3.2 Referința completă a comenzilor de sistem

### Comenzi pentru fișiere și directoare (IPC cu `StorageActor`)

Căile relative sunt rezolvate față de directorul curent din `ShellActor` (inițial `/`, afișat în subsolul ferestrei și interogabil prin `pwd`):

- **`pwd`** — Afișează calea directorului de lucru curent.
- **`cd [dir]`** — Schimbă directorul curent (`cd /` sau `cd ~` revine în rădăcină, validând existența directorului prin `StorageCmd::ListDir`).
- **`ls [cale]`** — Listează conținutul directorului (ordonat cu subdirectoarele primele), afișând atributele în stil UNIX (`drwxr-xr-x` / `-rw-r--r--`), dimensiunea în octeți, data modificării `AAAA-LL-ZZ OO:MM`, numele lung VFAT și capacitatea volumului FAT32.
- **`cat [--page|-p|--raw|-r] <fișier>`** — Citește și afișează conținutul unui fișier:
  - `--page` / `-p`: Activează paginatorul interactiv de 20 de rânduri (`Space` pagina următoare, `Enter` rândul următor, `q` ieșire).
  - Fișierele binare (care conțin octeți nuli sau secvențe non-UTF-8) sunt afișate automat sub formă de *hex dump* pe 512 octeți (hexazecimal + ASCII), cu excepția cazului în care se specifică `--raw`.
- **`write <fișier> <text...>`** — Creează sau suprascrie `<fișier>` pe cardul FAT32 (`StorageCmd::WriteFile { append: false }`), interpretând secvențele escape `\n`, `\r`, `\t`, `\\` și `\"`.
- **`append <fișier> <text...>`** — Adaugă `<text>` (urmat de linie nouă) la sfârșitul unui fișier existent sau nou (`StorageCmd::WriteFile { append: true }`).
- **`cp <sursă> <destinație>`** — Copiază fișierul `<sursă>` în `<destinație>` direct prin `StorageActor` (`StorageCmd::Copy`).
- **`mv <sursă> <destinație>`** — Mută sau redenumește un fișier pe volumul FAT32 (`StorageCmd::Move`).
- **`rm [-f] <fișier>`** — Șterge un fișier de pe volumul FAT32 (`StorageCmd::Delete`).
- **`mkdir [-p] <director>`** — Creează un subdirector nou pe cardul FAT32 (`StorageCmd::MakeDir`).

### Comenzi de telemetrie, memorie și inspecție a actorilor (IPC cu `TelemetryActor`)

- **`ps`** *(alias: **`actors`**)* — Interoghează `TelemetryActor` (`TelemetryQuery::Actors` $\rightarrow$ `KernelStatsSnapshot`) și afișează tabelul tuturor actorilor activi:
  ```text
  ID        NAME          STATE    MSGS       INBOX     HEAP (B)
  --------------------------------------------------------------
  actor#0   telemetry     READY    42         0/256     1024
  actor#1   storage       READY    18         0/256     12480
  actor#2   wifi-fw       READY    409        0/256     512
  actor#3   net           READY    380        0/256     94208
  actor#4   gpio          READY    2          0/256     640
  actor#5   compositor    READY    412        0/256     48640
  actor#6   shell         READY    95         0/256     16384
  ```
- **`top`** — Deschide un **monitor de sistem interactiv la 2 Hz** pe tot ecranul terminalului, interogând `TelemetryActor`, `CompositorActor` (`WmQueryState`) și `NetActor` (`NetQueryStatus`) la fiecare `500 ms` pentru a afișa timpul de funcționare, bătăile planificatorului, totalul mesajelor rutate, bara grafică a memoriei `KERNEL_HEAP`, starea rețelei și a ceasului UTC, ferestrele deschise și tabelul actorilor. Se închide cu **`q`** sau **`Ctrl+C`**.
- **`klastfetch`** *(alias: **`neofetch`**)* — Desenează **insigna oficială Mochi `96 × 96` cu amestecare alfa** (`DrawCommand::DrawLogo96`) în fereastra grafică (și portretul ASCII Mochi pe UART), alături de versiunea sistemului (`KlastOS v0.1.0 "Mochi"`), mascota și licența (`GNU GPLv3`), arhitectura CPU, compozitorul, numărul de actori și consumul de memorie.
- **`mem`** — Afișează statisticile detaliate ale `FreeListAllocator` (`total_bytes = 16 MiB`, `used_bytes`, `free_bytes`, `peak_used_bytes`, alocări active și segmente libere din listă).
- **`uptime`** — Afișează timpul monoton de funcționare citit din `SystemTimer` (`1 MHz`) și numărul total de mesaje IPC rutate de la pornire.
- **`kill <actor_id>`** — Trimite mesajul urgent `Message::TerminateActor` către `<actor_id>` (acceptă formele `7`, `#7` sau `actor#7`). Serviciile fundamentale (`telemetry`, `storage`, `wifi-fw`, `net`, `gpio`, `compositor`, `shell`) sunt protejate împotriva opririi accidentale, în timp ce scripturile lansate în fundal (`run --bg`) sau ferestrele de aplicații pot fi închise oricând.
- **`ping [telemetry|<gazdă|ip>]`** — Sondă de diagnostic cu dublu rol:
  - `ping` sau `ping telemetry`: Trimite un mesaj intern `Message::Ping` către `TelemetryActor` (`actor#0`) și măsoară latența IPC dus-întors în microsecunde (`Pong`).
  - `ping <ip|domeniu>`: Rezolvă numele prin DNS și trimite o cerere ICMPv4 Echo prin `NetActor` (`Message::NetIcmpPing`).

> **Notă pentru dezvoltatori — Introspecția actorilor și injecția de mesaje (`inspect` / `send`):** În `v0.1.0`, comenzile `ps`, `top`, `mem`, `wm status`, `net status`, `fw status`, `gpio status` și `ping telemetry` expun complet starea fiecărui actor fără a compromite siguranța tipurilor din enumerarea închisă `Message`. Atunci când extind `ShellActor` (Capitolul 6), dezvoltatorii pot adăuga cu ușurință subcomenzi de depanare precum `inspect <id>` (filtrând `KernelStatsSnapshot::actors`) sau `send <id> ping` (`Message::Ping`) în `crates/services/src/shell.rs`.

### Lansarea aplicațiilor, scripturilor, jocurilor, firmware-ului, GPIO și oprirea sistemului

- **`welcome`** *(alias: **`guide`**)* — Afișează ghidul rapid în consolă/UART și redeschide fereastra grafică centrată **Welcome & Quick-Start Guide** în `CompositorActor` (`WmAction::ShowWelcomeGuide`).
- **`edit <fișier>`** — Deschide editorul modal `KlastEditActor` (`"klastedit"`) într-o fereastră nouă `KlastWM`.
- **`klast [url|cale]`** *(alias: **`browser`**)* — Lansează `KlastBrowserActor` pentru o adresă `http://` / `https://` sau un document local FAT32 `.md` / `.txt` / `.html` (implicit `/bookmarks.md`, care conține legături directe către `/manual/` și `/os-manual/`).
- **`games`** *(alias: **`arcade`**)* și **`snake` | `tetris` | `pong` | `batty`** — Afișează catalogul jocurilor retro integrate și clasamentul persistent `/highscores.txt` de pe cardul FAT32, sau lansează într-o fereastră `ArcadeActor` (`"arcade"`) jocurile *Snake*, *Tetris* (`10×20`), *Pong* (1P/2P) sau *Batty* (*Breakout*).
- **`run [--bg|-b] <fișier.ks> [&]`** — Citește `<fișier.ks>` prin `StorageActor` și lansează un `ScriptActor` izolat (`--bg` sau `&` îl rulează în fundal și îi afișează `ActorId`-ul).
- **`repl`** — Pornește mediul interactiv multi-linie KlastScript (`ks> ` / `..> `; ieșire prin `exit`, `quit` sau `:q`).
- **`fw [status|reload]`** *(alias: **`firmware`**)* — Afișează starea încărcării firmware-ului Wi-Fi CYW43 și sumele de control CRC-32 din `WifiBootstrapActor` (`"wifi-fw"`) sau declanșează reîncărcarea neblocantă din `/firmware/`.
- **`gpio [status|mode|write|read|trace]`** — Inspectează și controlează cei 19 pini GPIO siguri (Capitolul 6).
- **`net [status|ntp]`**, **`settime [epoch]`**, **`fetch <url>`** — Starea rețelei, sincronizarea SNTPv4, setarea ceasului UTC și descărcări HTTP/1.1 + TLS 1.3 din consolă (Capitolul 5).
- **`wm [list|layout|focus|zoom|mfact|tag|close|splash|welcome|term|shutdown]`** și **`splash`** — Controlul ferestrelor `CompositorActor` (`klastwm-core`), al modului tiling/monocle, zoom/proporție Master, etichetelor de spațiu (`1..9`), terminalelor secundare (`wm term`), ghidului de bun-venit și ecranului Mochi (Capitolul 4).
- **`spawn <demo|snake|tetris|pong|batty>`** — Deschide `DemoMonitorActor` (`"demo-mon"`) sau un joc `ArcadeActor` într-o fereastră proprie.
- **`shutdown`** *(aliasuri: **`poweroff`**, **`halt`**)* — Execută secvența sigură de oprire: transmite `SystemCmd::PrepareShutdown` pentru a opri curat scripturile, jocurile, editoarele și tonurile PWM active, așteaptă finalizarea scrierilor prin `ShutdownSyncBarrier`, trimite `StorageCmd::FlushAndSync` către `StorageActor` (`BlockDevice::sync`), afișează ecranul Mochi *„SD card synced. It is now safe to unplug your Raspberry Pi.”* și parchează procesorul (`cpu::park_for_poweroff()`).

---

## 3.3 Arhitectura sistemului de fișiere (`StorageActor` și FAT32 VFAT)

Întreaga stocare persistentă din KlastOS este deținută exclusiv de **`StorageActor<B: BlockDevice>`** (`crates/services/src/storage.rs`, `ActorId(1)`), construit peste driverul `Bcm283xEmmc` (`crates/bcm283x/src/emmc.rs`) și biblioteca `embedded-sdmmc`:

1. **Stratul hardware pe blocuri (`Bcm283xEmmc`):** Controlează perifericul Arasan SDHCI la decalajul `+0x0030_0000`, parcurgând secvența completă de identificare a cardului (`CMD0 -> CMD8 -> ACMD41 -> CMD2 -> CMD3 -> CMD9 -> CMD7 -> CMD16`) cu suport automat atât pentru carduri SDSC (adresare pe octet), cât și pentru SDHC/SDXC (adresare pe bloc LBA de 512 octeți) și transferuri multi-sector (`CMD18` / `CMD25` cu Auto-`CMD12`).
2. **Adaptor transparent MBR și Superfloppy (`HalSdmmcAdapter`):** La montare, `HalSdmmcAdapter` inspectează sectorul LBA `0`. Cardurile standard cu tabelă de partiții MBR sunt montate direct; dacă LBA `0` conține direct un sector de boot FAT32 fără tabelă MBR (*superfloppy*), adaptorul sintetizează în RAM un MBR virtual la LBA `0`, asigurând compatibilitate cu orice utilitar de formatare.
3. **Interoperabilitate VFAT cu nume lungi de fișiere (LFN):** Peste intrările clasice `8.3` din `embedded-sdmmc`, `StorageActor::read_vfat_lfn` parcurge intrările precedente VFAT LFN de câte `32` de octeți (`attr == 0x0F`, validând suma de control `8.3` inclusiv peste granițele dintre sectoare) pentru a reda numele complete UTF-16LE (`01_story_and_basics.md`, `brcmfmac43430-sdio.bin`). La crearea de fișiere noi cu nume lungi, `derive_create_sfn` alocă nume scurte fără coliziuni (`BASE6~N.EXT`) și păstrează scrierea exactă în `lfn_aliases`.
4. **Marcaje temporale reale (`FatWallClock`):** Conectează ceasul `KlastEpochClock` (sincronizat prin `net ntp` sau `settime`) la `embedded-sdmmc::TimeSource`, astfel încât toate fișierele salvate în KlastOS poartă data și ora exactă atunci când cardul este citit pe macOS, Linux sau Windows.
5. **Citire binară fragmentată neblocantă (`StorageCmd::ReadBlob`):** Permite citirea blob-urilor de firmware de până la `512 KiB` (`MAX_BLOB_SIZE_BYTES`) în calupuri de doar `BLOB_CHUNK_BYTES = 2048` (`4` sectoare) pe tură, auto-planificând `Message::StoragePumpBlob` între citiri pentru a menține latența sistemului sub o milisecundă.
6. **Fișiere-marcaj cu punct inițial și sincronizarea la oprire (`/.welcomed` și `StorageCmd::FlushAndSync`):** Mapează determinist fișierele-marcaj din rădăcină precum `/.welcomed` pe intrări `8.3` fără coliziuni (`WELCOMED.KDF`) însoțite de aliasuri VFAT LFN, astfel încât starea primei porniri se păstrează între reporniri. La oprirea sistemului, `StorageCmd::FlushAndSync` închide transferurile active și apelează `BlockDevice::sync()` (`Bcm283xEmmc::sync`, așteptând eliberarea biților `SR_CMD_INHIBIT | SR_DAT_INHIBIT`) înainte de a confirma prin `StorageEvent::Flushed`.
