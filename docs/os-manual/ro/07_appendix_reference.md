# Anexă: Referința completă a comenzilor, scurtăturilor și adreselor hardware

## A.1 Tabelul comenzilor CLI din `ShellActor` (`v0.1.0 „Mochi”`)

| Comandă și Sintaxă | Actor Destinatar | Descriere |
| :--- | :--- | :--- |
| `help` *(sau `?`)* | `shell` | Afișează lista tuturor comenzilor grupate pe categorii. |
| `welcome` *(sau `guide`)* | `shell` + `compositor` | Afișează ghidul rapid în consolă și deschide fereastra grafică **Welcome Guide**. |
| `echo [text...]` | `shell` | Afișează textul în fereastra terminalului și pe UART. |
| `clear` *(sau `Ctrl+L`)* | `shell` | Curăță ecranul terminalului. |
| `pwd` / `cd [dir]` | `shell` + `storage` | Afișează sau schimbă directorul curent (implicit `/`). |
| `ls [cale]` | `storage` | Listează intrările FAT32 cu nume lungi VFAT, dimensiuni și dată. |
| `cat [--page\|--raw] <fișier>` | `storage` | Afișează fișiere UTF-8 (`--page` paginator 20 rânduri; *hex dump* automat binar). |
| `write <fișier> <text>` | `storage` | Creează sau suprascrie un fișier FAT32 (suportă `\n`, `\t`, `\"`, `\\`). |
| `append <fișier> <text>` | `storage` | Adaugă o linie la sfârșitul unui fișier FAT32. |
| `cp <sursă> <dest>` | `storage` | Copiază un fișier pe volumul FAT32. |
| `mv <sursă> <dest>` | `storage` | Mută sau redenumește un fișier pe volumul FAT32. |
| `rm [-f] <fișier>` | `storage` | Șterge un fișier de pe volumul FAT32. |
| `mkdir [-p] <dir>` | `storage` | Creează un subdirector nou pe volumul FAT32. |
| `edit <fișier>` | lansează `klastedit` | Deschide editorul modal `KlastEdit` cu bara superioară Plan 9 Acme. |
| `klast [url\|cale]` | lansează `klast` | Deschide `KlastBrowser` (`https://`, `http://` sau `.md`/`.html`; implicit `/bookmarks.md`). |
| `games` *(sau `arcade`)* | `shell` + `storage` | Listează jocurile retro integrate și clasamentul persistent `/highscores.txt`. |
| `snake` / `tetris` / `pong` / `batty` | lansează `arcade` | Deschide o fereastră de joc `ArcadeActor` (salvează recordurile în `/highscores.txt`). |
| `run [--bg] <fișier.ks> [&]` | lansează `script` | Rulează un program KlastScript `.ks` (`--bg` / `&` în fundal). |
| `repl` | lansează `script` | Sesiune interactivă KlastScript (`ks> ` / `..> `; `exit` pentru ieșire). |
| `kill <actor_id>` | `Scheduler` | Trimite `TerminateActor` urgent unui actor non-sistem (`7`, `#7`, `actor#7`). |
| `ps` *(sau `actors`)* | `telemetry` | Tabelul actorilor activi (ID, nume, STARE, mesaje, inbox, octeți heap). STAREA este derivată: `RUN` = shell-ul însuși, `READY` = `Ready` cu mesaje în așteptare, `WAIT` = `Ready` și inactiv, `FW_WT` / `NO_FW` / `INIT` = `WaitingForFirmware` / `Failed` / `Uninitialized`. |
| `top` | `telemetry`+`wm`+`net` | Panou interactiv la 2 Hz cu memoria, rețeaua, ferestrele și actorii (`q` ieșire). |
| `klastfetch` *(sau `neofetch`)* | `telemetry` | Insigna Mochi `96×96`, arhitectura CPU, compozitorul, actorii și memoria. |
| `mem` / `uptime` | `telemetry` | Statistici detaliate `FreeListAllocator` (`16 MiB`) / timp funcționare `1 MHz`. |
| `fw [status\|reload]` | `wifi-fw` | Afișează dimensiunile și CRC-32 pentru blob-urile CYW43 `/firmware/` sau le reîncarcă. |
| `gpio [status\|mode\|write\|read\|trace]` | `gpio` | Controlează sau urmărește cei 19 pini GPIO siguri de pe Raspberry Pi. |
| `net [status\|ntp]` | `net` | Afișează starea IPv4/MAC/DNS/UTC sau sincronizează ceasul prin SNTPv4 (`UDP/123`). |
| `settime [unix_epoch]` | `net` | Afișează sau setează manual ceasul UTC `KlastEpochClock`. |
| `ping [telemetry\|<gazdă>]` | `telemetry` / `net` | Măsoară latența IPC internă (`telemetry`) sau trimite ICMPv4 Echo (`<gazdă>`). |
| `fetch <http(s)://url>` | `net` | Efectuează o cerere HTTP/1.1 GET (peste TLS 1.3 pentru `https://`). |
| `wm [list\|layout\|focus\|zoom\|mfact\|tag\|close\|splash\|welcome\|term\|shutdown]` | `compositor` | Controlează ferestrele `KlastWM`, zoom/raport Master, etichetele `1..9`, terminalele secundare, ghidul sau oprirea. |
| `splash` / `spawn <demo\|snake\|...>` | `compositor` / `app` | Afișează ecranul de boot Mochi / lansează o fereastră `DemoMonitorActor` sau `ArcadeActor`. |
| `shutdown` *(sau `poweroff`, `halt`)* | `compositor` + `storage` | Oprește actorii (`PrepareShutdown`), sincronizează cardul FAT32 (`FlushAndSync`), afișează ecranul de deconectare și parchează CPU-ul. |

---

## A.2 Scurtături de tastatură (`KlastWM`, `KlastEdit`, `KlastBrowser` și `ArcadeActor`)

| Context | Tastă / Combinație | Funcție |
| :--- | :--- | :--- |
| **Global (`KlastWM`)** | `Alt+Enter` (`ESC`+`CR`) | Deschide o fereastră nouă de terminal secundar `ShellActor` (`shell-2..N`). |
| **Global (`KlastWM`)** | `Alt+Tab`, `Alt+j` sau `Ctrl+N` | Mută circular focusul tastaturii înainte între ferestrele deschise. |
| **Global (`KlastWM`)** | `Alt+k` / `Alt+z` | Fereastra anterioară (`Alt+k`) / Promovează fereastra activă în panoul Master (`Alt+z`). |
| **Global (`KlastWM`)** | `Alt+h` / `Alt+l` / `Alt+1..9` | Ajustare lățime Master (`mfact`) / Comutare între etichetele de spațiu (`1..=9`). |
| **Global (`KlastWM`)** | `Alt+M` sau `Ctrl+T` (`0x14`) | Comută între **Tiling Master-Stack** (`56:44`) și **Monocle** (`[M]`). |
| **Global (`KlastWM`)** | `Alt+Q` (`ESC`+`q`) | Închide fereastra activă non-primară (`WindowId(1)` este protejată). |
| **Global (`KlastWM`)** | `Alt+Shift+Q` sau `Ctrl+Alt+Del` | Inițiază oprirea sigură (`PrepareShutdown` $\rightarrow$ `FlushAndSync` $\rightarrow$ deconectare sigură). |
| **Fereastra Welcome** | `Enter` / `Space` / `Esc` | Închide ghidul centrat **Welcome & Quick-Start** (scrie `/.welcomed` la prima pornire). |
| **Shell / Script** | `Ctrl+C` (`0x03`) | Întrerupe scriptul `.ks` / dialogul TUI din prim-plan sau închide `top`. |
| **Shell** | `Ctrl+U` / `Ctrl+L` | Șterge linia curentă (`Ctrl+U`) / curăță ecranul terminalului (`Ctrl+L`). |
| **`KlastEdit` (Oricând)** | `Ctrl+S` / `Ctrl+R` | Salvează pe cardul FAT32 / Reîncarcă fișierul de pe cardul FAT32. |
| **`KlastEdit` (Oricând)** | `Ctrl+E` / `Ctrl+Q` | Execută verbul Acme (`wc`, `sort`, `trim`, `upper`, `lower`) / Închide. |
| **`KlastEdit` (Normal)** | `i` `a` `o` `O` / `Esc` | Intră în modul `INSERT` / Revine în modul `NORMAL`. |
| **`KlastEdit` (Normal)** | `h j k l` `0 $` `gg G` `x` `dd` | Deplasare cursor, capete linie, început/sfârșit fișier, ștergere caracter/linie. |
| **`KlastEdit` (Normal)** | `Tab` / `:w` `:wq` `:q!` `:e!` | Focalizează bara Acme `[ Save \| Reload \| Exec \| Close ]` / Comenzi fișier. |
| **`KlastBrowser`** | `j`/`k`, `Space`/`u`, `gg`/`G` | Derulare 2 rânduri, pagină jos/sus, salt la început/sfârșit. |
| **`KlastBrowser`** | `g <nr> Enter` / `o <țintă>` | Urmează legătura `[nr]` / Deschide un URL sau fișier `.md` local. |
| **`KlastBrowser`** | `b` / `r` / `s` / `q` | Înapoi în istoric / Reîncărcare / Salvare Markdown în `/bookmarks/<slug>.md` / Ieșire. |
| **`ArcadeActor`** | `Săgeți`/`WASD`, `Space`, `Enter` | Mișcare (`snake`, `tetris`, `pong`, `batty`), rotație/serviciu (`Space`), cădere rapidă (`Enter`). |
| **`ArcadeActor`** | `P` / `R` / `Q` sau `Esc` | Pauză sau reluare (`P`) / Reîncepere meci (`R`) / Închidere fereastră joc (`Q` sau `Esc`). |

---

## A.3 Schemele fișierelor de configurare (Rădăcina `FAT32`)

### `config.txt` pentru Raspberry Pi
```ini
enable_uart=1
core_freq=250
hdmi_force_hotplug=1
hdmi_group=2
hdmi_mode=16
framebuffer_width=1024
framebuffer_height=768
framebuffer_depth=32
```

### Structura directorului `/firmware/` (Încărcat de `WifiBootstrapActor`)
- `/firmware/brcmfmac43430-sdio.bin` și `/firmware/brcmfmac43430-sdio.txt` — Raspberry Pi Zero W (`CYW43430`).
- `/firmware/brcmfmac43436-sdio.bin` și `/firmware/brcmfmac43436-sdio.txt` — Raspberry Pi Zero 2 W (`CYW43436`).

### Fișiere-marcaj de sistem și date persistente (Rădăcina `FAT32`)
- `/.welcomed` *(stocat pe FAT32 ca `WELCOMED.KDF` + intrare VFAT LFN)* — Creat automat la închiderea ghidului de la prima pornire (`rm /.welcomed` reactivează afișarea la boot).
- `/highscores.txt` — Tabelul persistent al recordurilor salvat de `ArcadeActor` (`snake`, `tetris`, `pong`, `batty`).
- `/alarm_log.txt` — Jurnalul detecțiilor PIR creat de proiectul de alarmă din Volumul II (`room_alarm.ks` / `alarma_camera.ks`).

### `/wifi.conf` și `/mail.conf` (Serviciile Wi-Fi și E-mail — Milestone 7)
```ini
# /wifi.conf
ssid = "NumeRetea"
psk  = "ParolaWPA2"
country = "RO"
dhcp = true

# /mail.conf
real_name = "Nume Utilizator"
address   = "utilizator@exemplu.ro"
imap_host = "imap.exemplu.ro"
imap_port = 993
smtp_host = "smtp.exemplu.ro"
smtp_port = 465
username  = "utilizator@exemplu.ro"
password  = "token-aplicatie"
```

---

## A.4 Harta memoriei fizice și a registrelor MMIO BCM283x

| Regiune / Periferic | ARMv6 (`BCM2835` Pi Zero W) | AArch64 (`BCM2837` Pi Zero 2 W / 3B+) | Detalii și Registre Principale |
| :--- | :---: | :---: | :--- |
| **Intrare Kernel (`__image_start`)** | `0x0000_8000` (`32 KiB`) | `0x0008_0000` (`512 KiB`) | Secțiunea `.text.boot` (`kernel.img` vs `kernel8.img`) |
| **Stivă de Boot (`.stack`)** | `128 KiB` (aliniată `16 B`) | `128 KiB` (aliniată `16 B`) | Se termină la `__stack_top` sub `__heap_start` |
| **`KERNEL_HEAP` (`FreeListAllocator`)** | `__heap_start` + `16 MiB` | `__heap_start` + `16 MiB` | Listă liberă cu coalescență și atribuire per actor |
| **Mască Bus-la-Fizic VideoCore IV** | `& 0x3FFF_FFFF` | `& 0x3FFF_FFFF` | Convertește adresa bus a framebuffer-ului la adresă ARM |
| **`PERIPHERAL_BASE`** | **`0x2000_0000`** | **`0x3F00_0000`** | Constantă generică `BASE` în `klastos-bcm283x` |
| **System Timer (`1 MHz`)** | `0x2000_3000` | `0x3F00_3000` | `CLO=+0x04`, `CHI=+0x08` (`ClockSource`) |
| **VideoCore Mailbox** | `0x2000_B880` | `0x3F00_B880` | `READ=+0x00`, `STATUS=+0x18`, `WRITE=+0x20`, Canalul `8` |
| **RNG Hardware (`HRNG`)** | `0x2010_4000` | `0x3F10_4000` | `CTRL=+0x00`, `STATUS=+0x04`, `DATA=+0x08` + ChaCha20 |
| **Controler GPIO (`54` linii)** | `0x2020_0000` | `0x3F20_0000` | `GPFSEL0..5=+0x00..14`, `GPSET0=+0x1C`, `GPCLR0=+0x28`, `GPLEV0=+0x34` |
| **PL011 `UART0` (Consolă)** | `0x2020_1000` | `0x3F20_1000` | `115200 8N1` (`IBRD=26`, `FBRD=3` @ `48 MHz`), GPIO 14/15 `ALT0` |
| **Auxiliary / `MiniUart` (`UART1`)** | `0x2021_5000` | `0x3F21_5000` | `AUX_ENABLES=+0x04`, `MU_IO=+0x40`; transport RFC 1055 `SlipNetDevice` |
| **Arasan `EMMC` / SDHCI** | `0x2030_0000` | `0x3F30_0000` | `BLKSIZECNT=+0x04`, `CMDTM=+0x0C`, `DATA=+0x20` (`StorageActor` FAT32) |
