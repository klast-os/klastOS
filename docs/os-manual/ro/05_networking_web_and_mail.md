# Capitolul 5: Rețelistică (`NetActor`), Web criptat (`klast`) și E-mail în consolă

## 5.1 Arhitectura internă `NetActor`: `smoltcp`, RNG Hardware și TLS 1.3

Întreaga stivă de comunicații din KlastOS este încapsulată în **`NetActor<D: NetDevice, R: RngSource, C: ClockSource>`** (`crates/services/src/net.rs`, `ActorId(3)`), oferind servicii complete IPv4 și **TLS 1.3** în Rust `#![no_std]` și `#![forbid(unsafe_code)]` către ceilalți actori prin mesaje tipizate (`NetQueryStatus`, `NetSyncNtp`, `NetSetEpoch`, `NetIcmpPing` și `HttpFetchRequest` / `HttpFetchResponse`).

```text
+-----------------------+     +-----------------------+     +------------------+
|  KlastBrowserActor    |     |      ShellActor       |     |   MailActor      |
| (Cititor GUI "klast") |     | (fetch / ping / ntp)  |     | (Milestone 7)    |
+-----------+-----------+     +-----------+-----------+     +--------+---------+
            \                             |                          /
             +----------------------------+-------------------------+
                                          | Message::HttpFetchRequest / Net*
                                          v
             +------------------------------------------------------+
             |                NetActor ("net", #3)                  |
             |  - embedded-tls 0.17: TLS 1.3 (AES-128-GCM-SHA256)   |
             |  - KlastEpochClock + KlastTlsTimeValidator           |
             |  - Bcm283xRng (HRNG 0x104000 + CSPRNG ChaCha20)      |
             |  - smoltcp 0.12: TCP (32 KiB), UDP, DNS, DHCP, ICMP  |
             +----------------------------+-------------------------+
                                          | klastos_hal::NetDevice (Cadre L2)
                     +--------------------+--------------------+
                     |                    |                    |
          +----------+---------+ +--------+---------+ +--------+---------+
          |   SlipNetDevice    | |  CYW43 SDIO WiFi | | USB CDC-ECM NIC  |
          | (RFC 1055 / UART1) | | (blob-uri brcm)  | | (Gadget DWC2 OTG)|
          +--------------------+ +------------------+ +------------------+
```

### Subsistemele criptografice și de protocol

1. **Stiva TCP/IPv4 (`smoltcp 0.12`):**
   - Configurată cu `medium-ethernet`, `proto-ipv4`, `proto-dhcpv4`, `proto-dns`, `socket-icmp`, `socket-udp` și `socket-tcp` (ferestre circulare de `32 KiB` RX și `32 KiB` TX pentru fiecare conexiune).
   - **DHCPv4 automat + Rezervă statică deterministă:** La pornire, `NetActor` lansează negocierea DHCPv4. Dacă nu sosește nicio ofertă în `1,5 secunde`, configurează automat adresa statică `10.0.2.15/24` (gateway `10.0.2.2`, DNS `10.0.2.3`), compatibilă direct cu puntea `tools/slip_gateway.py` și cu rețeaua QEMU.
   - **Sincronizare automată a ceasului prin SNTPv4:** La activarea legăturii (sau la comanda `net ntp`), `NetActor` interoghează un server NTP pe `UDP/123` (port local `12300`) și actualizează ceasul atomic `KlastEpochClock` (valoare implicită la boot `1_796_680_800`), utilizat atât la validarea certificatelor TLS X.509, cât și la marcajele temporale FAT32.
2. **Entropie criptografică (`Bcm283xRng` — `crates/bcm283x/src/rng.rs`):**
   - Inițializează generatorul hardware de numere aleatoare Broadcom la `PERIPHERAL_BASE + 0x0010_4000` (`RNG_HW_WARMUP_COUNT = 0x0004_0000`, aruncând primele cuvinte de încălzire) și combină entropia hardware prin XOR cu un generator criptografic **ChaCha20 cu 20 de runde**, însămânțat cu jitter din `SystemTimer` (`SplitMix64`). În QEMU (unde perifericul HRNG nu este emulat), `Bcm283xRng` comută transparent pe ChaCha20 fără a bloca pornirea.
3. **TLS 1.3 pur în Rust (`embedded-tls 0.17`):**
   - `NetActor` negociază conexiuni **TLS 1.3** (`Aes128GcmSha256`, schimb efemer de chei X25519 ECDHE, tampon de înregistrări `16.640 B` RX și `4.096 B` TX) fără OpenSSL sau cod C, aplicând un termen-limită cooperativ de `6,0 secunde` (`NET_OP_TIMEOUT_US`) astfel încât un server lent să nu înghețe niciodată interfața grafică.

---

## 5.2 Încărcarea firmware-ului Wi-Fi CYW43 și configurarea wireless

Plăcile Raspberry Pi Zero W (`CYW43430` / `BCM43438`) și Raspberry Pi Zero 2 W (`CYW43436`) folosesc un cip radio Cypress/Broadcom FullMAC conectat pe magistrala SDIO (`GPIO 34..39`), care necesită încărcarea a ~400 KiB de firmware proprietar și parametri NVRAM la fiecare pornire la rece.

### Secvențiatorul neblocant de firmware (`WifiBootstrapActor`, activ în `v0.1.0`)

Pentru a nu încărca binarele GPLv3 `kernel.img` și `kernel8.img` cu peste 800 KiB de blob-uri proprietare, KlastOS le citește dinamic din `/firmware/` de pe cardul microSD FAT32:

1. Rulați **`make fetch-firmware`** pe calculatorul gazdă înainte de scrierea cardului SD pentru a popula `/firmware/` cu `brcmfmac43430-sdio.{bin,txt}` și `brcmfmac43436-sdio.{bin,txt}`.
2. La boot, `WifiBootstrapActor` (`crates/services/src/firmware.rs`, `ActorId(2)`, `"wifi-fw"`) pornește în starea **`ActorLifecycleState::WaitingForFirmware`** (`FW_WT` în `top`) și trimite cereri `StorageCmd::ReadBlob` către `StorageActor`.
3. `StorageActor` livrează fișierele în fragmente cooperative de câte `2.048` octeți (`StorageEvent::BlobChunk`), calculând suma de control **CRC-32 IEEE 802.3** (`0xEDB8_8320`) înainte ca `WifiBootstrapActor` să treacă în starea **`ActorLifecycleState::Ready`**.
4. Starea firmware-ului poate fi verificată sau reîncărcată oricând din consolă:
   ```text
   klastos> fw status
   klastos> fw reload
   ```

### Asocierea Wi-Fi și fișierul `/wifi.conf` (Planul de date `WifiActor` — Milestone 7)

Peste imaginile de firmware validate de `WifiBootstrapActor`, driverul SDIO `CYW43` din Milestone 7 (`WifiActor`) citește parametrii rețelei WPA2-PSK din fișierul **`/wifi.conf`** aflat în rădăcina FAT32:

```ini
# /wifi.conf — Configurație stație Wi-Fi KlastOS
ssid = "AtelierulMochi_2G"
psk  = "parola-sigura-wpa2"
country = "RO"
dhcp = true
```

Fluxul de comenzi wireless asociat (`v0.1.0` peste SLIP/QEMU folosește direct `net status`, `net ntp` și `make run-net`):
- `fw status` — Confirmă prezența și suma CRC-32 a firmware-ului și NVRAM-ului CYW43.
- `wifi scan` *(Milestone 7)* — Scanează rețelele 2.4 GHz 802.11 b/g/n prin canalul ioctl CYW43.
- `wifi connect <ssid> [psk]` *(Milestone 7)* — Asociază stația WPA2-PSK și declanșează DHCPv4 + SNTPv4 în `NetActor`.

---

## 5.3 Ghid de utilizare: Browserul Web și Markdown `klast`

Lansat prin **`klast [url_sau_cale]`** (alias `browser`), **`KlastBrowserActor`** (`crates/services/src/browser.rs`) integrează motorul `#![no_std]` + `alloc` **`klast-core`** (`vendor/klast/crates/klast-core`, menținut în submodulul independent `https://github.com/klast-os/klast` și partajat cu browserul multiplatformă `klast` pentru Linux, BSD, macOS și Windows). Acesta parsează nativ documente **HTML, Markdown și Gemtext**, calculează așezarea în pagină prin `klast_core::layout_document` în paleta `MIDNIGHT_READER` și trimite liste `DrawList` către `CompositorActor`. Apelat fără argumente, `klast` deschide `/bookmarks.md`, oferind acces rapid la **Manualul de Sistem KlastOS** (`/os-manual/`), la **Manualul de Programare KlastScript** (`/manual/`) și la pagini web HTTPS.

### Filtrarea automată a parametrilor de urmărire și rescrierea domeniilor greoaie

Orice adresă web trece automat prin filtrul determinist `rewrite_url`:
1. **Eliminarea trackerelor din URL:** Șterge parametrii `utm_*`, `fbclid`, `gclid`, `dclid`, `msclkid`, `twclid`, `yclid`, `mc_cid`, `mc_eid`, `igshid`, `si`, `_hsenc`, `_hsmi`, `vero_id`, `spm`, `ref_src` și `ref_url`.
2. **Redirecționarea către interfețe suple:** Rescrie automat portalurile încărcate cu JavaScript către versiuni semantice rapide:
   - `wikipedia.org` / `<limba>.wikipedia.org` $\rightarrow$ **`<limba>.m.wikipedia.org`**
   - `reddit.com` / `www.reddit.com` / `new.reddit.com` $\rightarrow$ **`old.reddit.com`**
3. **Curățarea arborilor DOM de reclame și bannere cookie:** Parserul HTML într-o singură trecere elimină etichetele `<script>`, `<style>`, `<svg>` și orice subarbore al cărui `id` sau `class` conține tipare din `COOKIE_TRACKER_PATTERNS` (`cookie-banner`, `onetrust`, `cookiebot`, `gdpr-banner`, `newsletter-popup`, `ad-banner`).

### Navigare din tastatură și arhivare offline Markdown în `klast`

| Tastă / Comandă | Acțiune în `KlastBrowser` |
| :--- | :--- |
| **`j` / `k`** sau **Sus / Jos** | Derulează documentul în jos sau în sus cu câte 2 rânduri. |
| **`Space` / `d` / `PgDn`** | Derulează în jos cu o pagină întreagă. |
| **`u` / `PgUp`** | Derulează în sus cu o pagină întreagă. |
| **`gg` / `G`** (`Home` / `End`) | Salt la începutul (`0%`) sau la finalul (`100%`) documentului. |
| **`g`** $\rightarrow$ `<număr>` + `Enter` | Urmează legătura numerotată **`[1]`**, **`[2]`**, ... (atât URL-uri HTTPS, cât și capitole locale `.md`!). |
| **`o`** $\rightarrow$ `<url\|cale>` + `Enter` | Deschide direct o adresă `https://` nouă sau o cale `/cale/fișier.md`. |
| **`b`** sau **`Backspace`** | Înapoi în istoricul sesiunii (`[Back:N]`). |
| **`r`** | Reîncarcă pagina sau fișierul local curent. |
| **`s`** | **Salvare Offline în Markdown:** Convertește arborele `DomNode` în Markdown curat (`render_dom_to_markdown`) și îl salvează pe cardul SD în **`/bookmarks/<slug>.md`** prin `StorageActor`! |
| **`q`** sau **`Ctrl+C`** | Închide fereastra `KlastBrowser` și redă focusul terminalului. |

---

## 5.4 Arhitectura clientului de E-mail în consolă (`MailActor` — Specificația Milestone 7)

În acord cu filozofia KlastOS orientată spre text curat și lipsă de distrageri, corespondența prin e-mail este proiectată ca un actor izolat **`MailActor`** construit peste socket-urile TCP + TLS 1.3 din `NetActor` (`IMAPS` pe portul `993` pentru citire și `SMTPS` pe portul `465` pentru trimitere).

### Schema fișierului `/mail.conf`

Parametrii contului se păstrează în rădăcina cardului FAT32 în **`/mail.conf`** (editabil direct din KlastOS cu `edit /mail.conf`):

```ini
# /mail.conf — Configurație E-mail Text TLS 1.3 în KlastOS
real_name   = "Alex Explorator"
address     = "alex@exemplu.ro"
imap_host   = "imap.exemplu.ro"
imap_port   = 993
smtp_host   = "smtp.exemplu.ro"
smtp_port   = 465
username    = "alex@exemplu.ro"
password    = "token-aplicatie-dedicat"
inbox_limit = 20
```

### Fluxul comenzilor `mail` (Milestone 7)

- **`mail list`** — Deschide o sesiune TLS 1.3 IMAPS, descarcă ultimele `inbox_limit` antete `ENVELOPE` (`SELECT INBOX`, `FETCH`) și afișează un tabel compact expeditor/dată/subiect fără a transfera atașamente mari.
- **`mail read <id>`** — Preia secțiunea MIME `text/plain` a mesajului `<id>` (sau curăță `text/html` prin filtrul `render_body_as_plain_text` din `klast`) în paginatorul terminalului, cu posibilitate de arhivare locală în `/mail/<id>.md`.
- **`mail send <destinatar> <subiect>`** — Transmite un mesaj RFC 5322 `text/plain; charset=utf-8` (scris interactiv sau pregătit în `/mail/draft.txt` cu `KlastEdit`) prin `SMTPS` TLS 1.3 (`AUTH PLAIN`).
