# Capitolul 4: Compozitorul `KlastWM` și aplicațiile grafice

## 4.1 Arhitectură grafică declarativă fără X11 sau Wayland

Mediile grafice tradiționale suprapun un *toolkit* de ferestre peste protocoalele Wayland sau X11, tampoane de memorie partajată (`shm_open`), drivere DRM/KMS și stive GPU complexe — depășind ușor zece milioane de linii de cod înainte de afișarea unui singur dreptunghi.

KlastOS oferă un spațiu grafic fluid la rezoluția `1024 × 768` (`32 bpp`) în doar câteva mii de linii de cod Rust `#![forbid(unsafe_code)]`, prin **`CompositorActor<F: FramebufferDevice>`** (`crates/services/src/compositor.rs`, `ActorId(5)`), pachetul **`klastos-gfx`** și nucleul partajat **`klastwm-core`** (`vendor/klastwm/crates/klastwm-core`, menținut în submodulul independent `https://github.com/klast-os/klastwm` și reutilizat de `klastwm` pe Linux/BSD X11 și Wayland):

1. **Liste declarative de desenare `DrawList` prin IPC:** Actorii de aplicație (`ShellActor`, `KlastEditActor`, `KlastBrowserActor`, `ArcadeActor`, `ScriptActor`, `DemoMonitorActor`) nu accesează niciodată direct memoria video și nu alocă bitmap-uri uriașe per fereastră. În schimb, fiecare actor construiește o listă compactă `DrawList` (`Vec<DrawCommand>`) în coordonate locale `(0, 0)` și trimite `Message::SubmitDrawList { window_id, draw_list }` către `CompositorActor`.
2. **Cele șapte primitive grafice `DrawCommand` (`crates/kernel/src/actor.rs`):**
   - `DrawCommand::Clear { color: u32 }` — Umple suprafața ferestrei cu o culoare `0x00RRGGBB`.
   - `DrawCommand::FillRect { rect: Rect, color: u32 }` — Desenează un dreptunghi plin, decupat automat la marginile ferestrei.
   - `DrawCommand::DrawBorder { rect: Rect, color: u32 }` — Trasează un chenar de 1 pixel.
   - `DrawCommand::DrawText { x: u32, y: u32, text: String, fg: u32, bg: Option<u32> }` — Afișează text UTF-8 folosind **fontul bitmap monospațiat `8 × 16` integrat** (care acoperă ASCII, simbolurile Unicode pentru chenare simple și duble `U+2500..U+256C`, toate cele 256 de tipare Unicode Braille `U+2800..=U+28FF`, diacriticele românești `ă, â, î, ș, ț` și simbolurile matematice).
   - `DrawCommand::DrawLogo96 { x: u32, y: u32, fg: u32 }` — Îmbină alfa masca `96 × 96` a mascotei Mochi (`klastos_logo_96.alpha`) peste fundalul curent.
   - `DrawCommand::DrawLine { x0, y0, x1, y1, color }` și `DrawCommand::DrawCircle { cx, cy, radius, color }` — Algoritmii întregi Bresenham și Midpoint utilizați de pânza geometrică KlastScript.
3. **Dublă tamponare cu comutare hardware de pagină (*Page Flipping*):** Ori de câte ori o fereastră trimite un nou `DrawList`, își schimbă focusul sau actualizează telemetria, `CompositorActor` marchează cadrul ca modificat, rasterizează ferestrele vizibile în pagina secundară a framebuffer-ului virtual `1024 × 1536` (`pixels_u32_mut()`) și apelează `FramebufferDevice::present()` (`TAG_SET_VIRT_OFFSET = 0x0004_8009`) la următoarea bătaie de `40 Hz` — eliminând complet pâlpâirea (*flicker*).

---

## 4.2 Aranjamentele Tiling (Master-Stack) și Monocle & Bara de stare

`KlastWM` este inspirat de managerele clasice de ferestre controlate din tastatură (`dwm`, `rio` și *Acme* din Plan 9): ferestrele se organizează automat pe ecran, fără suprapuneri haotice.

```text
+--------------------------------------------------------------------------+
|  1:klast   []= TILING   *1:shell   2:KlastEdit   AArch64 | Heap | Uptime | <- Bară 26px
+----------------------------------------+---------------------------------+
| > [#1] shell - KlastOS Terminal  FOCUS | [#2] KlastEdit - /salut.ks      |
|----------------------------------------|---------------------------------|
| klastos> run /examples/ro/geometrie.ks | /salut.ks [ Save|Reload|Exec ]  |
|                                        |---------------------------------|
|        Panou Master 56%                |   1 | -- Exemplu KlastScript    |
|        (windows[0])                    |   2 | print("Salut, Mochi!")    |
|                                        +---------------------------------+
|                                        | [#3] klast - /bookmarks.md      |
|                                        |---------------------------------|
|                                        |        Stivă Verticală 44%      |
|                                        |        (windows[1..N])          |
+----------------------------------------+---------------------------------+
```

### Modurile de aranjare (`WmLayoutMode`)

- **`WmLayoutMode::Tiling` (Master-Stack — Implicit):**
  - Cu **o singură fereastră deschisă**, aceasta ocupă întregul spațiu util (`6 px` margine exterioară, `1012 × 730` pixeli pe `1024 × 768`).
  - Cu **$N \ge 2$ ferestre deschise**, `klastos_gfx::layout` împarte ecranul orizontal în raport **`56% : 44%`** (`split_h_ratio(56, 100, 6)`): `windows[0]` ocupă coloana stângă Master, iar `windows[1..N]` împart egal coloana dreaptă Stack, cu spațieri de `6 px`. La fiecare redimensionare, actorii proprietari primesc automat `Message::WindowResized { window_id, content_width, content_height, focused }`, reformatând pe loc coloanele de text.
- **`WmLayoutMode::Monocle` (Focus pe tot ecranul):**
  - Fereastra focalizată se extinde pe 100% din spațiul de lucru, în timp ce celelalte ferestre rămân active în fundal și pot fi aduse în față prin comutarea focusului (indicator `[M] MONOCLE (N)` în bara de sus).

### Telemetria din bara superioară (`26 px`)

- **Stânga:** Eticheta spațiului (`1:klast`), modul activ (`[]= TILING` sau `[M] MONOCLE (N)`) și filele ferestrelor (`*1:shell`, `2:KlastEdit`, `3:klast` — fereastra activă este marcată cu `*` și subliniată în cyan `#38BDF8`).
- **Dreapta:** Actualizată la `2 Hz` (`20` de bătăi), afișând `<ARHITECTURĂ> │ Heap <folosit>/<total> KiB │ Up OO:MM:SS`.

---

## 4.3 Rutarea tastaturii și scurtăturile globale `KlastWM`

Toți octeții proveniți de la tastatură (`Message::SerialRx(u8)` din UART0 sau din traducerea USB HID) ajung mai întâi în **`CompositorActor`**. Prin decodorul partajat `klastwm_core::AnsiChordDecoder` (fereastră de dezambiguizare `ESC` de `35 ms`), acesta interceptează scurtăturile globale de ferestre și redirecționează restul caracterelor exclusiv către **actorul care deține fereastra focalizată**:

| Scurtătură Activă (`v0.1.0`) | Codificare Serială / Escape | Echivalent CLI | Acțiune |
| :--- | :--- | :--- | :--- |
| **`Alt+Enter`** | `ESC` + `CR` (`0x1B 0x0D`) | `wm term` | Deschide o fereastră nouă de terminal `ShellActor` (`shell-2..N`). |
| **`Alt+Tab`**, **`Alt+j`** sau **`Ctrl+N`** | `ESC` + `Tab`/`j` / `0x0E` | `wm focus next` | Mută focusul înainte pe următoarea fereastră deschisă din eticheta activă. |
| **`Alt+k`** | `ESC` + `k` (`0x1B 0x6B`) | `wm focus prev` | Mută focusul înapoi pe fereastra anterioară. |
| **`Alt+z`** | `ESC` + `z` (`0x1B 0x7A`) | `wm zoom` | Promovează (schimbă) fereastra focalizată din stivă în panoul stâng Master. |
| **`Alt+h`** / **`Alt+l`** | `ESC` + `h` / `ESC` + `l` | `wm mfact -` / `+` | Micșorează sau mărește dinamic proporția coloanei Master. |
| **`Alt+1` .. `Alt+9`** | `ESC` + `1`..`9` | `wm tag <1..9>` | Comută între cele 9 etichete virtuale de spațiu (`1..=9` gestionate de `klastwm-core`). |
| **`Alt+M`** sau **`Ctrl+T`** | `ESC` + `m` / `0x14` | `wm layout toggle` | Comută între modul **Tiling Master-Stack** (`[]=`) și **Monocle** (`[M]`). |
| **`Alt+Q`** | `ESC` + `q` (`0x1B 0x71`) | `wm close <id>` | Închide fereastra focalizată (fereastra `WindowId(1)` a terminalului primar este protejată). |
| **`Alt+Shift+Q`** sau **`Ctrl+Alt+Del`** | `ESC` + `Q` / `ESC[3;7~` | `shutdown` / `poweroff` | Transmite `PrepareShutdown`, sincronizează cardul FAT32 (`FlushAndSync`) și afișează ecranul de oprire. |
| **`Enter` / `Space` / `Esc`** *(modal)* | `0x0D` / `0x20` / `0x1B` | `welcome` / `guide` | Închide fereastra **Welcome & Quick-Start Guide** (și scrie `/.welcomed` la prima pornire). |
| — | — | `wm focus <id>` / `splash` | Focalizează direct fereastra `<id>` / reafișează ecranul de boot Mochi `256 × 256`. |

> **Suport dublu pentru scurtături `Alt+...` și `Ctrl+...`:** `klastwm_core::AnsiChordDecoder` decodează atât combinațiile standard `Alt+...` (emise nativ de tastaturile USB HID și de secvențele cu prefix `ESC` într-o fereastră de `35 ms`), cât și codurile ASCII pe un singur octet (`Ctrl+T = 0x14`, `Ctrl+N = 0x0E`). Astfel, navigarea între ferestre funcționează impecabil chiar și atunci când emulatorul de terminal de pe mașina gazdă interceptează local `Alt+Tab` pe o conexiune serială UART cu 3 fire.

### Fereastra de bun-venit la prima pornire și ecranul de oprire sigură

- **Ghidul Welcome & Quick-Start (`/.welcomed`):** La prima pornire (când fișierul `/.welcomed` lipsește de pe volumul FAT32) sau ori de câte ori utilizatorul rulează `welcome` / `guide` (`WmAction::ShowWelcomeGuide`), `CompositorActor` afișează centrat o fereastră cu contrast ridicat de **`584 × 370 px`** — dimensionată astfel încât să încapă clar atât pe rezoluții `640 × 480` și `800 × 600`, cât și pe `1024 × 768` — cu scurtăturile `KlastWM`, comenzile esențiale și oprirea sigură. Apăsarea tastelor `Enter`, `Space` sau `Esc` închide ghidul, salvează marcajul `/.welcomed` și redă focusul terminalului.
- **Ecranul final de oprire sigură (`WmAction::InitiateShutdown`):** După ce `StorageActor` confirmă `StorageEvent::Flushed`, `CompositorActor` curăță ecranul în `#0D1117`, afișează mascota Mochi și mesajul *„SD card synced. It is now safe to unplug your Raspberry Pi.”*, înainte ca procesorul să intre în starea `wfi`/`wfe`.

---

## 4.4 Ghid de utilizare: Editorul modal `KlastEdit`

Lansat prin **`edit <cale_fișier>`**, **`KlastEditActor`** (`crates/services/src/editor.rs`, nume actor `"klastedit"`) îmbină **viteza editării modale în stil Vi** cu **bara de comenzi *Acme* din Plan 9 (Rob Pike)**, rulând în Rust `#![no_std]` cu numerotarea liniilor, indicator de modificări nesalvate (`*`) și salvare directă pe cardul FAT32 prin `StorageActor`.

### Cele patru moduri de lucru

1. **`NORMAL` (Implicit la deschidere):** Navigare rapidă, ștergere/inserare de linii, comenzi cu două puncte (`:`) sau salt în bara Acme (`Tab`).
2. **`INSERT`:** Scriere directă de text (`0x20..=0x7E`, `Enter` desparte linia, `Backspace` unește linii, `Tab` inserează 4 spații). Tasta **`Esc`** (fereastră de dezambiguizare `40 ms` `ESC_DISAMBIG_US`) revine în modul `NORMAL`.
3. **`COMMAND` (`:`):** Linia de comandă din subsol pentru `:w`, `:wq`, `:q`, `:q!`, `:e!`, `:<număr_linie>` și `:exec <verb>`.
4. **`ACME TAG` (`Tab` din `NORMAL`):** Selectează bara superioară `[ Save | Reload | Exec | Close ]` din tastatură (`Tab` / `h` / `l` / Stânga / Dreapta pentru alegere, `Enter` sau `Space` pentru activare, `Esc` pentru revenire în text).

### Tabelul complet al comenzilor și tastelor în `KlastEdit`

| Mod | Tastă / Comandă | Efect |
| :--- | :--- | :--- |
| **Orice mod** | **`Ctrl+S`** / **`Ctrl+R`** | **Salvează** imediat pe FAT32 / **Reîncarcă** fișierul de pe disc (`StorageActor`). |
| **Orice mod** | **`Ctrl+E`** / **`Ctrl+Q`** | **Execută** verbul Acme pe linia curentă (implicit `wc`) / **Închide** fereastra (avertizează dacă există modificări `*`). |
| **Normal** | `h` `j` `k` `l` / Săgeți | Mută cursorul Stânga, Jos, Sus, Dreapta. |
| **Normal** | `0` / `$` / `Home` / `End` | Salt la începutul (`col 0`) sau la sfârșitul liniei curente. |
| **Normal** | `gg` / `G` / `PgUp` / `PgDn` | Salt la prima linie, la ultima linie sau derulare cu o pagină. |
| **Normal** | `i` / `I` / `a` / `A` | Intră în modul `INSERT` la cursor, la începutul liniei, după cursor sau la capătul liniei. |
| **Normal** | `o` / `O` | Deschide o linie nouă dedesubt (`o`) sau deasupra (`O`) și intră în `INSERT`. |
| **Normal** | `x` / `Delete` / `dd` | Taie caracterul de sub cursor (`x`) sau întreaga linie curentă (`dd`) în `SnarfBuffer`. |
| **Normal** | `yy` / `p` | Copiază (snarf) linia curentă (`yy`) sau lipește conținutul din `SnarfBuffer` (`p`). |
| **Normal** | `u` / `U` (`Ctrl+Y`) | **Undo** tranzacțional (`u`) sau **Redo** (`U` / `Ctrl+Y`); revenirea la `saved_rev` șterge `*`. |
| **Normal** | `Tab` | Focalizează **bara superioară Plan 9 Acme** (`[ Save \| Reload \| Exec \| Close ]`). |
| **Command** | `:w [cale]` / `:wq` | Salvează pe cardul FAT32 (opțional la o `cale` nouă); `:wq` (sau `:x`) salvează și închide. |
| **Command** | `:q` / `:q!` / `:e!` | Închide editorul (`:q!` renunță la modificările nesalvate); `:e!` reîncarcă fișierul de pe disc. |
| **Command** | `:u` / `:redo` / `:snarf` / `:paste` | Undo, redo, copiere linie curentă sau lipire din `SnarfBuffer`. |
| **Command** | `:<număr>` | Sare direct la linia `<număr>` (ex. `:42`). |
| **Command** | `:exec <verb>` | Execută verbe integrate Acme: **`wc`** (statistici linii/cuvinte/octeți), **`sort`** (ordonare alfabetică a liniilor), **`trim`** (eliminare spații de la capătul rândurilor), **`upper`** / **`lower`** (majuscule/minuscule pe linia curentă), **`undo`** / **`redo`** sau **`toggle`** (comută layout-ul `KlastWM`). |

> **Trucul contextual `Exec` în stil Plan 9 Acme:** Dacă plasați cursorul pe o linie din document care conține un verb recunoscut (`|sort`, `|trim`, `|upper`, `|lower`, `Save`, `Reload` sau `Close`) și apăsați **`Ctrl+E`** (sau activați butonul `[ Exec ]` din bara de sus), `KlastEdit` execută direct acea comandă!

### Nucleul pur de editare `#![no_std]`: `klastedit` (MVP, Faza 1)

`KlastEditActor` deleagă stocarea tamponului, urmărirea reviziilor/modificărilor, detectarea schimbărilor externe prin amprenta de disc, undo/redo tranzacțional și operațiile `SnarfBuffer` către modulul dedicat **`klastedit`** (`crates/services/src/klastedit/`): `#![no_std]` + `alloc`, **fără apeluri către framebuffer și fără geometrie de ferestre** — plasarea în mozaic rămâne în `klastwm-core` din interiorul `CompositorActor` (`REQ-KLAST-01`, Opțiunea A). Structură: `gap.rs` (gap buffer UTF-8 + amprentă FNV-1a), `undo.rs` (delta tranzacționale), `field.rs` (`TextField`: text + `dot` + revizie monotonă + undo), `buffer.rs` (`Buffer`), `tag.rs` (`TagBar`), `snarf.rs` (`SnarfBuffer`) și `mod.rs` (`EditView` / `EditorManager` / `FocusZone` / `EditCommand`).

- **Modelul `Buffer` (`REQ-BUF-01`):** un gap buffer (`GapText`) care ajustează fiecare deplasament la o limită de caracter UTF-8 și nu panic-ează niciodată la intrări nevalide (U+FFFD prin lossy la încărcare), urmărit prin `path: Option<String>` (`None` = tampon anonim `New`), flag-urile `is_directory` / `is_errors_buf`, perechea monotonă de revizii `rev` / `saved_rev` — `is_dirty()` este `rev != saved_rev && !is_directory && !is_errors_buf` — și o amprentă ușoară FNV-1a `disk_stamp` (dimensiune + hash de conținut) pentru detectarea modificărilor externe la `Get`/`Put`.
- **Undo / Redo tranzacționale (`REQ-BUF-03`):** intrări compacte delta `(pos, text șters, text inserat)`, coalescente astfel încât tastarea consecutivă a câte unui caracter este un singur pas de undo (sigilat la salvări `Put`, rânduri noi și ieșirea prin `Esc` din `INSERT`); `undo()` / `redo()` restaurează intervale valide de cursor/selecție și identificatorul de revizie (undo până la `saved_rev` șterge indicatorul de modificări nesalvate, fără coliziuni la editări ulterioare).
- **Bara de tag Acme editabilă (`REQ-UI-02` / `REQ-UI-03`):** în modelul Acme multi-vedere, fiecare [`EditView`] păstrează două câmpuri editabile — `tag` și `body` — fiecare cu propria selecție `dot: (start, end)`, plus un `active_zone: FocusZone` (`Tag` | `Body`). Formatul tag-ului: `<cale_sau_dir><□/■> [comenzi sistem] | [zonă utilizator]` — ex. fișier: `/foo/bar.txt□ Del Snarf Get | Put Undo Redo Look` (pătratul umplut `■` când e modificat), director: `/dir/□ Del Snarf Get | `, `+Errors`: `/dir/+Errors□ Del Snarf | `. Zona utilizatorului de după `|` (împreună cu selecția `dot` și istoricul ei de undo) este păstrată la reîmprospătările `Get`/`Put`, iar `TagBar::working_dir()` derivă directorul de lucru al shell-ului (`REQ-SH-01`) din calea de dinaintea primului spațiu sau pătrat indicator din tag.
- **`SnarfBuffer` partajat & comenzi (`REQ-CMD-02`):** `EditorManager` alocă ID-uri stabile vederilor și deține un clipboard partajat între toate vederile `EditView` gestionate, astfel încât `Cut` / `Snarf` / `Paste` funcționează fără întrerupere între ferestre și între zonele `Tag` și `Body` (ignorând selecțiile vide la `Cut`/`Snarf`); `Undo` / `Redo` rulează pe zona care are focusul.

Teste unitare `#[cfg(test)]` pe gazdă (`cargo test -p klastos-services --lib`, integrate în `make test-services`) acoperă siguranța limitelor UTF-8, comutarea indicatorului dirty + undo până la `saved_rev`, despărțirea tag-ului stânga/dreapta cu păstrarea zonei utilizatorului, extracția `working_dir()`, dus-întors prin snarf între ferestre/zone, gruparea undo și detectarea modificărilor externe prin amprenta de disc.

---

## 4.5 Suita integrată de jocuri clasice Arcade (`ArcadeActor`)

Pentru a demonstra fluiditatea modelului cooperativ cu actori și a oferi o pauză recreativă direct în `KlastWM`, KlastOS include patru jocuri grafice clasice scrise 100% în Rust `#![no_std]`, încapsulate în **`ArcadeActor<R: RngSource>`** (`crates/services/src/arcade/`).

### Buclă cooperativă neblocantă la 40 Hz și scoruri persistente pe FAT32

- **Execuție izolată în fereastră proprie:** Fiecare joc deschide un `WindowId` dedicat în `CompositorActor`, primește evenimente `Message::SerialRx` doar când fereastra sa este focalizată și își actualizează fizica la bătăile `Message::Tick` (`40 Hz`), trimițând liste `DrawList` compacte. Terminalele alăturate, scripturile și stiva de rețea rămân complet responsive în timpul jocului.
- **Clasament persistent în `/highscores.txt`:** Comanda **`games`** (sau **`arcade`**) din `ShellActor` afișează catalogul celor patru jocuri și recordurile salvate în `/highscores.txt`. Ori de câte ori un jucător depășește recordul existent (sau închide fereastra / oprește sistemul), `ArcadeActor` salvează tabela actualizată `HighScoreTable` prin `StorageActor` (`StorageCmd::WriteFile`).

### Catalogul jocurilor integrate și comenzile din tastatură

| Comandă CLI | Joc și mecanică | Taste specifice și comune |
| :--- | :--- | :--- |
| **`snake`** | **Snake clasic în stil Nokia:** Șarpe pe grilă cu viteză progresivă, hrană generată prin `RngSource`, comutare între pereți solizi sau cu trecere pe partea opusă și paletă verde LCD retro. | `WASD` / `Săgeți` direcție; **`Tab`** comută pereții (wrap/solid); **`C`** comută paleta LCD Verde / Midnight. |
| **`tetris`** | **Blocuri căzătoare 10 × 20:** Generator standard 7-bag (`I, O, T, S, Z, J, L`), rotație cu *wall-kick*, piesă-umbră (*ghost*), previzualizarea piesei următoare și scor progresiv pe linii (Single..Tetris). | `Stânga`/`Dreapta` (`A`/`D`) mutare; `Sus`/`W`/`Space` rotație; `Jos`/`S` coborâre; **`Enter`** cădere instantanee. |
| **`pong`** | **Tenis cu palete (1P și 2P):** Mod **1 Jucător contra AI inteligent** (3 niveluri de dificultate) sau **2 Jucători local** la aceeași tastatură, reflexie unghiulară pe paletă, meci până la 11 puncte. | **`Space`** serviciu; **`M`** comută 1P / 2P; **`Tab`** schimbă dificultatea AI; `W`/`S` paleta stângă, `Sus`/`Jos` paleta dreaptă. |
| **`batty`** *(sau `breakout`)* | **Arkanoid / Spărgătorul de cărămizi:** Zid multicolor cu cărămizi blindate (lovituri multiple), fizică de ricoșeu pe paletă, 3 vieți și 4 niveluri progresive. | `Stânga`/`Dreapta` (`A`/`D`) mișcă paleta; **`Space`** lansează mingea. |
| *(Toate cele 4)* | **Taste universale `ArcadeActor`:** Funcționează identic pe UART și tastaturi USB HID și răspund curat la `SystemCmd::PrepareShutdown`. | **`P`** Pauză / Reluare • **`R`** Reîncepere • **`Q`** sau **`Esc`** Închidere fereastră (`Alt+M` comută pe tot ecranul). |
