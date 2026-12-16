# Descoperă Programarea cu KlastScript și Mochi

**Partea a 4-a: Electronică, Breadboard-uri și Programare Fizică**

---

# Capitolul 12: Electronică și Programare Fizică — Dăm Viață Lumii Reale!

Până acum, tot ce au construit programele tale a trăit în interiorul ecranului: mesaje afișate, ferestre de dialog TUI, hărți cu coordonate și cercuri aflate în mișcare. Astăzi, codul tău face un salt uriaș: **iese din monitor direct în lumea fizică**!

Scrierea de programe care controlează lumini reale, butoane, motorașe și senzori meteo se numește **programare embedded** (*programare încorporată / fizică*). Privește zece secunde în jurul tău, acasă sau pe stradă:
- **Semaforul** de la trecerea de pietoni rulează o buclă embedded care numără secundele și comută LED-urile roșu, galben și verde.
- O **mașină de spălat** verifică senzorul ușii și temperatura apei înainte să rotească motorul cuvei.
- Un **rover de pe Marte** măsoară temperatura atmosferei și rotește mici servomotoare ca să-și orienteze panourile solare!

Spre deosebire de un laptop sau o tabletă ale căror cipuri sunt sigilate într-o carcasă închisă, plăcuța ta **Raspberry Pi** are pe marginea de sus două rânduri cu **40 de pini metalici aurii**, numiți **conectorul GPIO** (*General-Purpose Input/Output* — Intrare/Ieșire de Uz General). Fiecare pin GPIO sigur este un mic întrerupător digital pe care codul tău KlastScript îl poate **porni (`1` = `3,3 Volți`)**, **opri (`0` = `0 Volți`)**, sau **asculta** ca pe un senzor de electricitate!

> [!IMPORTANT]
> **🛟 Plasă de siguranță — Cum îți protejează `GpioActor` plăcuța Raspberry Pi!**
> Pe multe sisteme, dacă tastezi din greșeală numărul unui pin greșit, poți bloca cardul microSD sau consola serială. În KlastOS, programul tău nu atinge niciodată direct registrele cipului! În schimb, fiecare comandă `gpio_*`, `servo_angle`, `tone`, `dht_read`, `ultrasonic_cm` și `oled_*` trimite un mesaj către **`GpioActor`**. `GpioActor` verifică o **listă strictă de pini permiși** (`GPIO 2, 3, 4, 12, 13, 17, 18, 19, 22, 23, 24, 25, 27` etc.) și blochează automat pinii interni legați la cardul SD, modulul Wi-Fi sau terminal!
>
> **Două Reguli de Aur înainte să conectezi firele:**
> 1. **Rulează `shutdown` (sau apasă `Alt+Shift+Q`) și scoate alimentarea USB cât timp asamblezi un circuit nou**, verifică de două ori schema de conectare și abia apoi conectează cablul de alimentare.
> 2. **Nu uni niciodată direct un pin de alimentare (`3.3V` sau `5V`) cu `GND` (`0V`)** fără o piesă între ele — aceasta ar produce un *scurtcircuit*!

---

## Lista Completă de Cumpărături și Ghidul Trusei Hardware

Nu ai nevoie de un laborator scump și nici de pistol de lipit! Toate cele **11 proiecte practice** din acest capitol folosesc piese ieftine și foarte răspândite, ușor de găsit în orice magazin local sau online de electronică hobby și robotică din România, Bulgaria, Grecia și întreaga Uniune Europeană. Poți cumpăra fie un **„Kit Starter Senzori pentru Raspberry Pi”**, fie piesele individuale din ghidul de mai jos.

### 1. Plăcuța de Bază și Alimentarea (inclusiv pentru Proiecte Portabile)
- **`1 ×` Raspberry Pi Zero W, Raspberry Pi Zero 2 W (`WH`), SAU Raspberry Pi 3 (`Model B`, `B+` ori `A+`)** *(la Pi Zero / Zero 2 W, alege varianta **`WH`** cu conectorul de 40 de pini GPIO lipit din fabrică; toate modelele Raspberry Pi 3 au deja cei 40 de pini lipiți din fabrică!)* + **`1 ×` card microSD** (minim `4 GB`, ideal `8–32 GB` Clasa 10).
- **`1 ×` Alimentator Oficial `5V / 2,5A` Micro-USB** *ȘI/SAU* o **Baterie Externă USB (`5V` Power Bank, `2.000+ mAh` pentru Pi Zero W; recomandat `5.000+ mAh` de `2A+` pentru Pi 3)** + un cablu scurt Micro-USB, ca să poți folosi proiectele autonome — precum **Alarma de Cameră** (Proiectul 9), **Radarul Ultrasonic** (Proiectul 8) și **Consola Portabilă OLED** (Proiectul 11) — oriunde în casă sau în curte, departe de birou!

> [!WARNING]
> **🛟 Plasă de siguranță — De ce o Baterie Externă USB (`5V` Power Bank) Este Mult Mai Sigură decât Celulele LiPo!**
> Nu conecta niciodată acumulatori **LiPo (`3,7V` Litiu-Polimer)** neprotejați (acele pachețele argintii moi cu două fire) direct pe breadboard sau la pinii lui Raspberry Pi! Celulele LiPo brute nu au carcasă de protecție și se pot supraîncălzi periculos dacă sunt scurtcircuitate, descărcate excesiv sau înțepate. În schimb, o **baterie externă USB obișnuită (`5V` Power Bank)**, ca cea pentru telefon, are carcasă solidă și cipuri de protecție integrate care livrează `5,0V` stabil și opresc automat curentul într-o fracțiune de secundă în caz de scurtcircuit accidental! *(Iar când termini de testat un proiect portabil precum Alarma de Cameră, nu uita să rulezi **`shutdown`** sau să apeși **`Alt+Shift+Q`** înainte să deconectezi bateria externă, ca jurnalele salvate pe cardul microSD să rămână în deplină siguranță!)*

### 2. Prototipare și Conectică
- **`1 ×` Placă de Test fără Lipire (*Solderless Breadboard*):** recomandat modelul mare cu **`830` de puncte**, ca să încapă lejer mai multe butoane, LED-uri și senzori simultan *(funcționează foarte bine și varianta compactă cu `400` de puncte)*.
- **`1 ×` Set de Fire Jumper Dupont:** **`20 ×` Mamă-Tată (`M-F`)** (pentru legarea pinilor Raspberry Pi la breadboard sau direct la module) și **`20 ×` Tată-Tată (`M-M`)** (pentru legături între găurile breadboard-ului), lungime `10 cm` sau `20 cm`.

### 3. Componente Pasive de Bază (LED-uri, Butoane și Rezistențe)
- **`6 ×` LED-uri Difuze de `5 mm`:** de ex. `2 ×` Roșii, `2 ×` Galbene, `2 ×` Verzi (`~2V`, `10–15 mA`; capsula mată/difuză este mult mai plăcută pentru ochi decât cea transparentă!).
- **`4 ×` Butoane Tactile (*Push-Button*):** `6×6 mm`, cu 4 pini pentru breadboard.
- **`10 ×` Rezistențe de `220 Ω`** (`1/4 W`, `5%` sau `1%`, `Roșu-Roșu-Maro-Auriu`) — pentru protejarea LED-urilor.
- **`5 ×` Rezistențe de `10 kΩ`** (`1/4 W`, `Maro-Negru-Portocaliu-Auriu`) — rezistențe *pull-down* pentru butoane.
- **`2 ×` Rezistențe de `1 kΩ`** (`Maro-Negru-Roșu-Auriu`) + **`2 ×` Rezistențe de `2 kΩ`** (`Roșu-Negru-Roșu-Auriu`, `1/4 W`) — pentru divizorul de tensiune `5V` $\rightarrow$ `3,3V` al senzorului `HC-SR04` (inclusiv o pereche de rezervă!).

### 4. Module cu Senzori, Sunet, Mișcare și Afișaj
- **`1 ×` Micro-Servomotor `TowerPro SG90` (`9 g`)** (cursă `180°`, mufă cu 3 fire: Maro/GND, Roșu/5V, Portocaliu/PWM).
- **`1 ×` Senzor Digital de Temperatură și Umiditate `DHT11` sau `DHT22 (AM2302)`** (*modul PCB cu 3 pini* și rezistență pull-up integrată, compatibil `3,3V`).
- **`1 ×` Buzzer Piezo Pasiv** (`3,3V–5V`, cu 2 sau 3 pini — **atenție: model *pasiv*, nu activ**, pentru a putea cânta note muzicale cu `tone()`!).
- **`1 ×` Senzor Ultrasonic de Distanță `HC-SR04`** (`5V`, domeniu `2–400 cm`).
- **`1 ×` Senzor PIR de Mișcare `HC-SR501`** (alimentare `5V`, ieșire `OUT` sigură de `3,3V`).
- **`1 ×` Modul Senzor de Lumină cu Fotorezistență `LM393` LDR** (`3,3V`, 3 sau 4 pini, cu potențiometru albastru de reglaj).
- **`1 ×` Ecran OLED I2C de `0,96"` `128×64` (`SSD1306`)** (`3,3V`, 4 pini la adresa I2C `0x3C`: `GND, VCC, SCL, SDA`).

### Tabel de Verificare pentru Cumpărături (Toate cele 11 Proiecte)

Ia un creion și bifează câte o căsuță `[ ]` pe măsură ce îți pregătești trusa de laborator! *(Prețuri orientative din magazinele de electronică hobby din România / UE; pachetele de tip kit sunt adesea chiar mai avantajoase.)*

| `[ ]` | Componentă | Cant. | Folosit la Proiectele | Tensiune | Preț Est. UE (€ / RON) |
| :---: | :--- | :---: | :--- | :---: | :--- |
| `[ ]` | **Raspberry Pi Zero W / Zero 2 WH sau Pi 3 + microSD** | `1 + 1` | Toate (`1–11`) | `5V` USB | `~22–38 € / ~110–190 RON` |
| `[ ]` | **Alimentator `5V / 2,5A` sau Power Bank (`2A+`)** | `1 ×` | Toate (`8, 9, 11` portabil) | `5V` USB | `~9 € / ~45 RON` |
| `[ ]` | **Breadboard fără lipire (`830` pct. rec. / `400` min.)** | `1 ×` | Toate (`1–11`) | Pasiv | `~3,5 € / ~18 RON` |
| `[ ]` | **Fire Jumper Dupont (`20 × M-F` + `20 × M-M`)** | `40 ×` | Toate (`1–11`) | Pasiv | `~3 € / ~15 RON` |
| `[ ]` | **LED-uri Difuze `5 mm` (`2` Roșii, `2` Galbene, `2` Verzi)** | `6 ×` | Proiectele `1–4, 9, 10` | `~2V` (prin `220 Ω`) | `~1 € / ~5 RON` |
| `[ ]` | **Butoane Tactile `6×6 mm` (4 pini)** | `4 ×` | Proiectele `3, 7, 11` | `3,3V` | `~1 € / ~5 RON` |
| `[ ]` | **Rezistențe: `10×220 Ω`, `5×10 kΩ`, `2×1 kΩ`, `2×2 kΩ`** | `19 ×` | Proiectele `1–4, 7–11` | Pasiv (`1/4 W`) | `~1,5 € / ~8 RON` |
| `[ ]` | **Micro-Servomotor `TowerPro SG90` (`9 g`, `180°`)** | `1 ×` | Proiectele `5, 6, 8` | `5V` (`3,3V` PWM) | `~3 € / ~15 RON` |
| `[ ]` | **Modul Temp. & Umiditate `DHT11` sau `DHT22` (3 pini)** | `1 ×` | Proiectele `6, 11` | `3,3V` | `~2,5 € / ~13 RON` |
| `[ ]` | **Buzzer Piezo Pasiv (*pasiv*, nu activ!)** | `1 ×` | Proiectele `7, 9` | `3,3V` PWM | `~1 € / ~5 RON` |
| `[ ]` | **Senzor Ultrasonic de Distanță `HC-SR04`** | `1 ×` | Proiectele `8, 11` *(opț.)* | `5V` *(divizor!)* | `~2 € / ~10 RON` |
| `[ ]` | **Senzor PIR de Mișcare în Infraroșu `HC-SR501`** | `1 ×` | Proiectul `9` | `5V` (`OUT` `3,3V`) | `~2 € / ~10 RON` |
| `[ ]` | **Modul Senzor de Lumină `LM393` cu Fotorezistență LDR** | `1 ×` | Proiectul `10` | `3,3V` | `~1,5 € / ~8 RON` |
| `[ ]` | **Ecran OLED I2C `0,96"` `128×64` (`SSD1306`)** | `1 ×` | Proiectul `11` | `3,3V` (`I2C`) | `~4 € / ~20 RON` |
| **`[ ]`** | **Subtotal Trusă Piese** *(fără Raspberry Pi și alimentator)* | **Set Complet** | **Toate cele 11 Proiecte** | **`3,3V / 5V`** | **`~26 € / ~132 RON`** |

> [!TIP]
> **💡 Știați că? — Poți rula toate cele 11 proiecte în emulatorul QEMU chiar fără piese!**
> Nu ai încă trusa pe birou? Poți rula **chiar acum fiecare program `.ks` din acest capitol** în KlastOS sub QEMU! Când `GpioActor` detectează emularea QEMU, el afișează în timp real aprinderea pinilor (`[gpio] BCM17 <= HIGH (1)`), unghiul servomotorului (`50 Hz PWM0 mock`) și notele muzicale cântate cu `tone` (`~C4`, `~E4`), simulează o cameră plăcută de `22 °C` și `48%` umiditate pentru `dht_read`, returnează distanțe realiste de ecou pentru `ultrasonic_cm` și desenează chiar o previzualizare ASCII `64×16` ori de câte ori `oled_show()` actualizează mini-ecranul OLED!

---

## Alegerea Plăcuței Raspberry Pi: Pi Zero / Zero 2 W vs. Raspberry Pi 3 (B, B+ și A+)

Fie că folosești o plăcuță minusculă de buzunar **Raspberry Pi Zero W / Zero 2 W** (`65 × 30 mm`), fie un **Raspberry Pi 3** clasic de laborator (**Model B** sau **Model B+** de `85 × 56 mm`, ori varianta pătrată compactă **Model A+** de `65 × 56 mm`), KlastOS rulează nativ pe toate!

Privește comparația la scară reală `1:1` de mai jos:

![Comparație la Scară Reală: Raspberry Pi Zero / Zero 2 W vs. Raspberry Pi 3 Model B / B+](../../assets/manual/vec_elec_boards_ro.svg)
*Comparație la scară exactă `1:1` (`65 × 30 mm` față de `85 × 56 mm`, orientate vertical cu slotul `microSD` sus, exact ca în hărțile noastre de conectare). Observă marcajul luminos **`★ Pin 1 (3.3V)`** din colțul stânga-sus al ambilor conectori cu 40 de pini GPIO, precum și micul conector separat de **4 pini PoE** de pe Pi 3 B+ („Nu conecta fire aici!”).*

### Conectorul GPIO cu 40 de Pini Este 100% Identic = Niciun Fir sau Rând de Cod Modificat!

Deși Raspberry Pi 3 este mai lat pentru a face loc mufei mari **`HDMI`**, celor **`4 × USB-A`** pentru tastatură (`1 × USB-A` pe Model A+) și portului de rețea **`RJ45 Ethernet`** (pe B și B+), **conectorul său cu 40 de pini GPIO este 100% identic fizic și electric** cu cel de pe Raspberry Pi Zero W și Zero 2 W:
- Fiecare pin de alimentare și masă — **`3.3V`** (`Pinii 1, 17`), **`5V`** (`Pinii 2, 4`) și **`GND`** (`Pinii 6, 9, 14, 20, 25, 30, 34, 39`) — se află **exact în aceeași poziție fizică**.
- Fiecare pin BCM sigur folosit în proiectele noastre — **`GPIO 17, 27, 22, 23, 24, 25, 18, 12, 4, 2, 3`** — stă **exact pe același număr fizic de pin**.
- **Concluzia practică:** **Toate cele 11 scheme de conectare pe breadboard și toate programele `.ks` din acest manual funcționează identic pe Raspberry Pi Zero W, Zero 2 W și Raspberry Pi 3 (B / B+ / A+) fără să schimbi niciun fir și nicio linie de cod!**

### Tabel Comparativ între Plăcuțe

| Caracteristică | Pi Zero / Zero W | Pi Zero 2 W | Pi 3 Model B / B+ *(și A+)* |
| :--- | :--- | :--- | :--- |
| **Dimensiuni Placă** | `65 × 30 mm` (format mini) | `65 × 30 mm` (format mini) | `85 × 56 mm` (`B` / `B+`); `65 × 56 mm` (`A+`) |
| **Porturi Video, USB & LAN** | `mini-HDMI` + `1 × micro-USB OTG` (necesită adaptoare) | `mini-HDMI` + `1 × micro-USB OTG` (necesită adaptoare) | `HDMI` normal + `4 × USB-A` + `RJ45` LAN (`B`/`B+`); `1 × USB-A`, fără LAN (`A+`) |
| **Pini GPIO Lipiți din Fabrică** | Prelipiți pe **`Zero WH`** (găuri libere pe varianta simplă) | Prelipiți pe **`Zero 2 WH`** (găuri libere pe varianta simplă) | **Mereu lipiți din fabrică** pe `B`, `B+`, `A+` *(atenție: `B+` are și 4 pini PoE separați — nu îi folosi!)* |
| **Imagine Kernel KlastOS** | **`kernel.img`** (`32 biți` ARMv6 `BCM2835`) | **`kernel8.img`** (`64 biți` Quad A53 `BCM2837`) | **`kernel8.img`** (`64 biți` Quad A53 `BCM2837` / `2837B0`) |
| **Mod USB Host vs. Gadget** | **Ambele!** `USB Host` (tastatură OTG) & `USB Gadget` (rețea USB cu laptopul) | **Ambele!** `USB Host` (tastatură OTG) & `USB Gadget` (rețea USB cu laptopul) | **Doar `USB Host`** pe `B`/`B+` (tastatura intră direct; hub-ul intern exclude Gadget; `A+` suportă OTG) |
| **Cip și Firmware Wi-Fi** | `CYW43438` (`2,4 GHz`, `brcmfmac43430-sdio`) | `CYW43436` (`2,4 GHz`, `brcmfmac43436-sdio`) | `CYW43438` (`2,4 GHz`) pe `3B`; **`CYW43455`** (`2,4/5 GHz`, `brcmfmac43455-sdio`) pe `3B+` și `3A+` |
| **Alimentare Recomandată** | Sursă `5V / 1,2A+` sau Power Bank `2.000+ mAh` | Sursă `5V / 2,0A` sau Power Bank `2.000+ mAh` (`2A`) | **Alimentator `5V / 2,5A`** (sau Power Bank USB `5.000+ mAh`, `2A+` în mod portabil) |

---

## 12.1 Faceți cunoștință cu Breadboard-ul (Circuite fără Lipire)

Cum testează inginerii un circuit în câteva minute fără să lipească fire cu cositor fierbinte? Folosesc o placă **breadboard**!

Imaginează-ți o plăcuță albă sub care se ascunde o **hartă subterană de metrou** formată din cleme metalice elastice:

![În Interiorul unui Breadboard — Clemele Metalice Ascunse](../../assets/manual/vec_elec_breadboard_ro.svg)
*Privire „cu raze X” sub plasticul alb: șinele orizontale lungi `+` și `-` străbat toată placa de la stânga la dreapta, iar coloanele din mijloc `a–e` și `f–j` sunt străduțe scurte de câte 5 găuri, despărțite de șanțul central.*

Iată cele trei secrete ale oricărui breadboard:
1. **Șinele de Alimentare (liniile lungi `+` Roșie și `-` Albastră de pe margini):** Toate găurile de lângă linia albastră `-` sunt unite **orizontal cap-coadă**. Când aduci un singur fir de la un pin **`GND`** al plăcuței Raspberry Pi în șina albastră `-`, *toate găurile de pe acea linie albastră* devin prize `GND` (`0V`) gata de folosit!
2. **Coloanele de 5 Găuri (`a, b, c, d, e` și `f, g, h, i, j`):** În zona centrală, găurile sunt unite **vertical în grupuri scurte de câte 5**. De exemplu, pe coloana `9`, găurile `9a–9b–9c–9d–9e` ating aceeași clemă metalică. Ca să unești piciorușul unui LED cu piciorușul unei rezistențe, le înfigi pur și simplu în două găuri de pe **aceeași coloană numerotată** (de pildă `9b` și `9d`)!
3. **Șanțul Central (Canionul din mijloc):** Nicio clemă metalică nu traversează șanțul dintre `e` și `f`! Coloana `10a..10e` este complet separată de `10f..10j`. Șanțul este proiectat special ca butoanele și cipurile să fie așezate călare peste mijloc fără să-și scurtcircuiteze piciorușele.

---

## 12.2 Bazele Electricității, Polaritatea LED-ului și Codul Culorilor la Rezistențe

Gândește-te la un circuit electric exact ca la un **circuit de apă** care învârte o mică morișcă:
- **Tensiunea electrică (`Volți`, `V`)** este *presiunea apei*. Pinii digitali GPIO ai lui Raspberry Pi trimit **`3,3 V`** când sunt pe `1` (`HIGH`) și **`0 V`** când sunt pe `0` (`LOW`).
- **Masa (`GND` / *Ground*, `0 V`)** este *bazinul de întoarcere*. Curentul electric **circulă numai printr-o buclă complet închisă**: pleacă dintr-un pin activ (`3.3V` sau un `GPIO` setat pe `1`), trece prin piesele tale și se întoarce acasă la **`GND`**!
- **Intensitatea curentului (`Miliamperi`, `mA`)** măsoară *cât de mult debit* curge prin conductă în fiecare secundă.

### De ce orice LED are nevoie de două lucruri: Polaritate și o Rezistență!

Un **LED** (*Light-Emitting Diode*) este o mică lampă din cristal cu supapă de sens unic:
- **Piciorușul Lung = Anodul (`+`):** Pe aici trebuie să intre curentul (dinspre pinul GPIO / rezistență).
- **Piciorușul Scurt (lângă marginea teșită, dreaptă, a bazei de plastic) = Catodul (`-`):** Pe aici iese curentul spre **`GND`**. *(Dacă înfigi din greșeală un LED invers, nu se arde — rămâne doar stins până îl întorci!)*

De ce nu legăm niciodată un LED direct între `GPIO 17` și `GND`? Fiindcă un LED aprins aproape că nu opune rezistență — ar fi ca și cum ai deschide un hidrant de pompieri printr-un pai subțire! Prea mult curent ar țâșni instantaneu și ar arde LED-ul sau pinul plăcuței.

O **rezistență** (măsurată în **Ohmi**, simbol **`Ω`**) funcționează ca un **limitator de viteză** prietenos pe șosea, păstrând curentul la o valoare blândă și sigură (`~6 mA` cu o rezistență de **`220 Ω`** sau **`330 Ω`**). Rezistențele **nu au polaritate** — funcționează identic indiferent în ce sens le montezi!

![Citirea unei Rezistențe cu 4 Inele și Polaritatea LED-ului](../../assets/manual/vec_elec_resistor_ro.svg)
*Stânga: Cum descifrăm o rezistență de `220 Ω` (`Roșu = 2`, `Roșu = 2`, `Maro = ×10` -> `22 × 10 = 220 Ω`). Dreapta: Piciorușul lung (`+` Anod) merge spre rezistență/GPIO, iar piciorușul scurt (`-` Catod) merge spre `GND`.*

### Cum citești codul celor 4 inele colorate ca un detectiv

Ține rezistența astfel încât inelul strălucitor **Auriu** (toleranța) să fie în **dreapta**:
1. **Inelul 1** = Prima cifră (`0..9`)
2. **Inelul 2** = A doua cifră (`0..9`)
3. **Inelul 3 (Multiplicatorul)** = Câte **zerouri** adăugăm la final (`Negru = niciun zero (×1)`, `Maro = 1 zero (×10)`, `Roșu = 2 zerouri (×100)`, `Portocaliu = 3 zerouri (×1.000)`)!
4. **Inelul 4** = Toleranța de fabricație (`Auriu = ±5%`).

Exemple rapide:
- **Roșu (`2`) – Roșu (`2`) – Maro (`1 zero`) – Auriu** = **`220 Ω`** *(scutul nostru clasic pentru LED-uri!)*
- **Maro (`1`) – Negru (`0`) – Portocaliu (`3 zerouri`) – Auriu** = **`10.000 Ω` = `10 kΩ`** *(rezistența pull-down pentru buton!)*

### Provocarea 1: Descifrează aceste 3 Rezistențe Misterioase!

Ia un creion și folosește tabelul culorilor `0–9` din figură ca să afli valoarea următoarelor trei rezistențe *(verifică răspunsurile la finalul Capitolului 12!)*:
1. **Rezistența A:** `Portocaliu` – `Portocaliu` – `Maro` – `Auriu` = **`? Ω`**
2. **Rezistența B:** `Galben` – `Violet` – `Roșu` – `Auriu` = **`? Ω`**
3. **Rezistența C:** `Maro` – `Negru` – `Roșu` – `Auriu` = **`? Ω`**

---

## 12.3 Harta Sigură a Conectorului cu 40 de Pini pe Raspberry Pi

Atenție la un detaliu esențial: fiecare pin de pe Raspberry Pi are **două numere diferite**!
- **Numărul Fizic al Pinului (`1..40`):** Numără poziția pe plăcuță (`1` este stânga-sus, `2` este dreapta-sus, până la `39` și `40` jos). Îl folosești **când numeri pinii cu privirea ca să conectezi firul**!
- **Numărul `GPIO` (`GPIO 17`, `GPIO 18`, `GPIO 4`...):** Este numele canalului din procesor. **În KlastScript scriem întotdeauna numărul `GPIO`** (de exemplu, `gpio_mode(17, "OUTPUT")` comandă **GPIO 17**, care se află fizic la **Pinul 11**!).

![Harta Sigură cu 40 de Pini: Raspberry Pi Zero / Zero 2 / Pi 3](../../assets/manual/vec_elec_pinout_ro.svg)
*Ține această hartă deschisă când construiești! Orientând plăcuța Raspberry Pi (Zero, Zero 2 W sau Pi 3) vertical, cu slotul `microSD` sus și conectorul GPIO pe marginea din dreapta: **Pinul 1 (`3.3V`)** este în colțul stânga-sus, iar **Pinul 2 (`5V`)** în dreapta-sus.*

> [!WARNING]
> **🛟 Plasă de siguranță — Pentru Raspberry Pi 3 B+: Nu Confunda Cei 4 Pini PoE cu Conectorul GPIO!**
> Dacă lucrezi pe un **Raspberry Pi 3 Model B+**, privește chiar sub capătul din stânga-jos (`Pinii 37–40`) al conectorului principal de 40 de pini: vei observa un mic grup suplimentar **`2 × 2` (4 pini) inscripționat `PoE`** (*Power-over-Ethernet*), lângă gaura de fixare și porturile USB. **Nu conecta niciodată fire jumper pe acei 4 pini `PoE` izolați!** Numără întotdeauna pinii începând de la **`Pinul 1` (`3.3V`, colțul stânga-sus dinspre `microSD`)** pe conectorul lung **`2 × 20` (40 de pini) GPIO**.

---

## 12.4 Unsprezece Proiecte Practice pe Breadboard!

### Proiectul 1: Primul LED și Farul Morse SOS (`sos_morse.ks`)

Înaintea telefoanelor și a comunicațiilor radio vocale, corăbiile își transmiteau mesaje peste mare cu lămpi în **Codul Morse**! Semnalul universal de ajutor este **`S-O-S`**:
- **`S`** = trei clipiri scurte (`· · ·`, numite *puncte*)
- **`O`** = trei clipiri lungi (`— — —`, numite *linii*)
- **`S`** = trei clipiri scurte (`· · ·`)

#### Piese și Pași de Conectare
- **Piese:** 1 × LED Roșu, 1 × rezistență `220 Ω` (`Roșu-Roșu-Maro-Auriu`), 1 × fir `M-M`, 2 × fire `M-F`.
- **Pasul 1:** Conectează **Pinul 9 (`GND`)** de pe Raspberry Pi la șina albastră **`-`** de jos a breadboard-ului.
- **Pasul 2:** Conectează **Pinul 11 (`GPIO 17`)** în gaura **`4c`**.
- **Pasul 3:** Montează rezistența de **`220 Ω`** ca o punte între **`4d`** și **`9d`**.
- **Pasul 4:** Înfige **piciorușul lung (`+` Anod)** al LED-ului în **`9b`** (pe aceeași coloană `9` cu rezistența!) și **piciorușul scurt (`-` Catod)** în **`11b`**.
- **Pasul 5:** Leagă un fir scurt din **`11d`** în șina albastră **`-` (`GND`)**.

![Conectare Proiectul 1: Un LED și Rezistență 220 Ohmi pe GPIO 17](../../assets/manual/vec_proj1_morse_led_ro.svg)
*Traseul curentului: pleacă din `GPIO 17` (Pinul 11), trece calm prin rezistența de `220 Ω`, aprinde LED-ul de la `+` la `-` și se întoarce prin șina albastră `GND` la Pinul 9.*

#### Codul KlastScript (`/examples/ro/sos_morse.ks`)

Rulează-l cu `run /examples/ro/sos_morse.ks` sau scrie-l în `edit sos_morse.ks`:

```lua
-- Proiectul Electronic 1: Semnal SOS în Codul Morse pe GPIO 17
let pin_led = 17
let unitate_ms = 120

gpio_mode(pin_led, "OUTPUT")
gpio_write(pin_led, 0)

func punct()
    print("  . (punct)")
    gpio_write(pin_led, 1)
    sleep_ms(unitate_ms)
    gpio_write(pin_led, 0)
    sleep_ms(unitate_ms)
end

func linie()
    print("  - (linie)")
    gpio_write(pin_led, 1)
    sleep_ms(unitate_ms * 3)
    gpio_write(pin_led, 0)
    sleep_ms(unitate_ms)
end

func transmite_sos()
    print("Transmitem litera S (...)")
    for i in 1..=3 do punct() end
    sleep_ms(unitate_ms * 2)

    print("Transmitem litera O (---)")
    for i in 1..=3 do linie() end
    sleep_ms(unitate_ms * 2)

    print("Transmitem litera S (...)")
    for i in 1..=3 do punct() end
end

for runda in 1..=2 do
    print("--- Runda " + str(runda) + "/2 ---")
    transmite_sos()
    sleep_ms(unitate_ms * 5)
end

gpio_write(pin_led, 0)
```

---

### Proiectul 2: Semaforul Inteligent de Trecere (`semafor.ks`)

Acum vom controla **trei ieșiri independente** simultan pentru a construi un semafor adevărat de intersecție — inclusiv faza de pregătire `ROȘU + GALBEN` și avertizarea cu verde intermitent!

#### Piese și Pași de Conectare
- **Piese:** 1 × LED Roșu, 1 × LED Galben, 1 × LED Verde, 3 × rezistențe `220 Ω`, fire jumper.
- **Pasul 1:** Leagă **Pinul 9 (`GND`)** la șina albastră **`-`** de sus a breadboard-ului.
- **Pasul 2:** Conectează **Pinul 11 (`GPIO 17`)** la rezistența LED-ului Roșu, **Pinul 13 (`GPIO 27`)** la rezistența LED-ului Galben și **Pinul 15 (`GPIO 22`)** la rezistența LED-ului Verde, trecând fiecare rezistență peste șanțul central.
- **Pasul 3:** Montează fiecare LED cu **piciorușul lung (`+`)** în coloana rezistenței sale și cu **piciorușul scurt (`-`)** legat la șina comună **`GND`**.

![Conectare Proiectul 2: Semafor cu 3 LED-uri pe GPIO 17, 27, 22](../../assets/manual/vec_proj2_traffic_ro.svg)
*Fiecare LED are propria rezistență de `220 Ω`: astfel, când aprindem două culori simultan (`ROȘU + GALBEN`), ambele luminează egal și în deplină siguranță!*

#### Codul KlastScript (`/examples/ro/semafor.ks`)

```lua
-- Proiectul Electronic 2: Semaforul de Trecere (GPIO 17, 27, 22)
let pin_rosu = 17
let pin_galben = 27
let pin_verde = 22

gpio_mode(pin_rosu, "OUTPUT")
gpio_mode(pin_galben, "OUTPUT")
gpio_mode(pin_verde, "OUTPUT")

func seteaza_semafor(r, g, v)
    gpio_write(pin_rosu, r)
    gpio_write(pin_galben, g)
    gpio_write(pin_verde, v)
end

let ciclu = 1
while ciclu <= 2 do
    print("[Ciclul " + str(ciclu) + "] ROȘU — Așteaptă pe trotuar!")
    seteaza_semafor(1, 0, 0)
    sleep_ms(900)

    print("[Ciclul " + str(ciclu) + "] ROȘU + GALBEN — Pregătește-te!")
    seteaza_semafor(1, 1, 0)
    sleep_ms(450)

    print("[Ciclul " + str(ciclu) + "] VERDE — Traversează în siguranță!")
    seteaza_semafor(0, 0, 1)
    sleep_ms(900)

    for clipire in 1..=3 do
        seteaza_semafor(0, 0, 0)
        sleep_ms(160)
        seteaza_semafor(0, 0, 1)
        sleep_ms(160)
    end

    print("[Ciclul " + str(ciclu) + "] GALBEN — Eliberează trecerea!")
    seteaza_semafor(0, 1, 0)
    sleep_ms(500)
    ciclu = ciclu + 1
end

seteaza_semafor(0, 0, 0)
```

---

### Proiectul 3: Butonul Magic și Jocul de Reflexe (`joc_buton.ks`)

Până acum plăcuța Raspberry Pi doar a *comandat* lumini (`"OUTPUT"`). Hai să o învățăm să **asculte** lumea exterioară (`"INPUT"`) folosind `gpio_mode(23, "INPUT")` și `gpio_read(23)`!

> [!TIP]
> **💡 Știați că? — De ce are nevoie un buton de o rezistență `10 kΩ` Pull-Down?**
> Când butonul *nu* este apăsat, firul lăsat liber în aer s-ar comporta ca o mică antenă radio: ar culege electricitate statică de pe mâna ta și ar pâlpâi la întâmplare între `0` și `1` (*pin „flotant”*)! Montând o rezistență de **`10 kΩ` (*pull-down*)** (`Maro-Negru-Portocaliu-Auriu`) între `GPIO 23` și `GND`, ancorăm blând pinul la un **`0`** stabil cât timp nu atingi butonul. În clipa în care apeși butonul, tensiunea de `3.3V` învinge fără efort rezistența de `10 kΩ`, iar `gpio_read(23)` trece instantaneu pe **`1`**!

#### Piese și Pași de Conectare
- **Piese:** 1 × LED Roșu + rezistență `220 Ω` (pe `GPIO 17`), 1 × buton tactil, 1 × rezistență `10 kΩ` (`Maro-Negru-Portocaliu-Auriu`), fire jumper.
- **Pasul 1:** Adu **Pinul 1 (`3.3V`)** în șina roșie `+` de sus și **Pinul 14 (`GND`)** în șina albastră `-` de jos.
- **Pasul 2:** Așază butonul tactil **călare peste șanțul central**. Leagă piciorușul din stânga la șina **`3.3V`**.
- **Pasul 3:** Pe coloana piciorușului din dreapta conectează **atât** firul spre **Pinul 16 (`GPIO 23`)**, **cât și** rezistența de **`10 kΩ`** coborâtă în șina **`GND`**.

![Conectare Proiectul 3: Buton cu Rezistență 10 kOhmi Pull-Down pe GPIO 23 și LED pe GPIO 17](../../assets/manual/vec_proj3_button_ro.svg)
*Neapăsat: `GPIO 23` citește `0` prin rezistența de `10 kΩ`. Apăsat: contactul trimite `3.3V` direct în `GPIO 23`, care citește `1`!*

#### Codul KlastScript (`/examples/ro/joc_buton.ks`)

```lua
-- Proiectul Electronic 3: Tester de Reflexe cu Buton
let pin_led = 17
let pin_buton = 23

gpio_mode(pin_led, "OUTPUT")
gpio_mode(pin_buton, "INPUT")
gpio_write(pin_led, 0)

print("Pregătește degetul... Așteaptă să se aprindă LED-ul pe GPIO 17!")
sleep_ms(rand_int(800, 2000))

if gpio_read(pin_buton) == 1 then
    print("Start furat! Ai apăsat înainte să se aprindă LED-ul!")
else
    print(">>> LED APRINS! APASĂ BUTONUL ACUM! <<<")
    gpio_write(pin_led, 1)

    let timp_ms = 0
    let apasat = false
    while timp_ms < 2500 do
        if gpio_read(pin_buton) == 1 then
            apasat = true
            break
        end
        sleep_ms(10)
        timp_ms = timp_ms + 10
    end

    gpio_write(pin_led, 0)

    if apasat then
        dialog_msg("Scorul Reflexelor", "Timpul tău de reacție: " + str(timp_ms) + " ms!")
    else
        print("Nicio apăsare în 2500 ms (în QEMU, GPIO 23 rămâne 0).")
    end
end
```

---

### Proiectul 4: Bară Luminoasă cu 4 LED-uri Folosind Liste (`bara_led.ks`)

Îți amintești **Listele** din Capitolul 8? În loc să declarăm patru variabile separate, putem păstra **numerele pinilor GPIO într-o Listă** (`let pini = [17, 27, 22, 24]`) și să aprindem toate cele patru LED-uri cu o singură buclă `for` — exact ca indicatorul de baterie sau un scaner luminos!

![Conectare Proiectul 4: Bară cu 4 LED-uri pe GPIO 17, 27, 22, 24](../../assets/manual/vec_proj4_led_bar_ro.svg)
*Patru LED-uri aliniate pe breadboard: `pini[0] = 17`, `pini[1] = 27`, `pini[2] = 22` și `pini[3] = 24`, fiecare cu propria rezistență de `220 Ω` spre `GND`.*

#### Codul KlastScript (`/examples/ro/bara_led.ks`)

```lua
-- Proiectul Electronic 4: Scaner și Indicator de Nivel cu 4 LED-uri
let pini = [17, 27, 22, 24]

for p in pini do
    gpio_mode(p, "OUTPUT")
    gpio_write(p, 0)
end

func afiseaza_nivel(nivel)
    for i in 0..len(pini) do
        if i < nivel then
            gpio_write(pini[i], 1)
        else
            gpio_write(pini[i], 0)
        end
    end
end

-- Partea A: Scaner luminos
for idx in 0..len(pini) do
    gpio_write(pini[idx], 1)
    sleep_ms(90)
    gpio_write(pini[idx], 0)
end

-- Partea B: Meniu TUI pentru indicatorul de putere (0..4 LED-uri)
let alegere = dialog_choice(
    "Indicator cu Bară LED",
    "Câte LED-uri vrei să aprinzi pe breadboard?",
    ["0 LED-uri (Stins)", "1 LED (25%)", "2 LED-uri (50%)", "3 LED-uri (75%)", "4 LED-uri (100%)"]
)
afiseaza_nivel(alegere)
sleep_ms(900)
afiseaza_nivel(0)
```

---

### Proiectul 5: Mișcare prin Cod — Barieră cu Micro-Servomotor `SG90` (`bariera_servo.ks`)

Luminile sunt grozave, dar clipa în care codul tău **pune în mișcare un braț mecanic real** este pură magie!

Un motoraș obișnuit de jucărie se învârte fără oprire când primește curent. În schimb, un **servomotor** (precum celebrul **`TowerPro SG90`** albastru-transparent de 9 grame) ascunde înăuntru rotițe dințate, un senzor de poziție și un cip electronic inteligent. Când KlastOS îi trimite **50 de impulsuri pe secundă (`50 Hz`, câte un impuls la fiecare `20 ms`)** prin comanda `servo_angle(18, grade)`:
- Un impuls de **`1,0 ms`** rotește brațul la **`0°`** (barieră coborâtă orizontal).
- Un impuls de **`1,5 ms`** ridică brațul exact la **`90°`** (barieră deschisă vertical!).
- Un impuls de **`2,0 ms`** duce brațul la **`180°`** (capătul opus).

Pentru că precizia la nivel de microsecundă este esențială, **`GpioActor`** folosește generatorul hardware dedicat **`PWM0`** al plăcuței Raspberry Pi pe **`GPIO 18`** (`Pinul 12`) sau **`GPIO 12`** (`Pinul 32`) și limitează automat orice număr la intervalul sigur `0..180`!

> [!WARNING]
> **🛟 Plasă de siguranță — Culorile Firelor la `SG90` și Regula Unui Singur Micro-Servo!**
> Cablul servomotorului `TowerPro SG90` are 3 fire lipite — respectă cu grijă culorile:
> - **Maro (sau Negru)** $\rightarrow$ **`GND`** (**Pinul 6**)
> - **Roșu** $\rightarrow$ **Alimentare `5V`** (**Pinul 2**)
> - **Portocaliu (sau Galben)** $\rightarrow$ **Semnal PWM `GPIO 18`** (**Pinul 12**)
>
> **Important:** Alimentează de la pinul `5V` al lui Raspberry Pi **un singur micro-servomotor `SG90` fără greutate mare pe braț** (perfect pentru o barieră din carton sau un ac indicator din hârtie)! Nu forța niciodată cu mâna brațul de plastic cât timp servomotorul este sub tensiune, iar dacă vei construi pe viitor un robot cu mai multe servomotoare, alimentează-le dintr-un suport extern de baterii `5V` cu `GND` comun la Raspberry Pi.

![Conectare Proiectul 5: Micro-Servomotor TowerPro SG90 la 5V, GND și GPIO 18 PWM0](../../assets/manual/vec_proj5_servo_ro.svg)
*Lipește o fâșie mică de carton alb-roșu pe brațul de plastic al lui `SG90` ca să obții o barieră automată de parcare în miniatură!*

> [!TIP]
> **💡 Știați că? — Rezerva de Curent pe `5V` pentru Servomotor (Pi 3 vs. Pi Zero)!**
> De fiecare dată când servomotorul `SG90` pornește brusc din repaus, motorașul său absoarbe pentru câteva fracțiuni de secundă un vârf de curent pe linia de `5V` (`~250–400 mA`). Un **Raspberry Pi 3 (B / B+ / A+)** alimentat din sursa recomandată de **`5V / 2,5A`** are o rezervă generoasă de curent pe `Pinul 2` (`5V`) și preia aceste porniri fără nicio emoție. În schimb, dacă alimentezi un **Pi Zero / Zero 2 W** dintr-un port USB mai slab de laptop limitat la **`500 mA`**, o mișcare bruscă a servomotorului poate scădea scurt tensiunea și reseta plăcuța! Dacă observi că Pi Zero repornește când se mișcă brațul, alimentează-l dintr-un **încărcător dedicat de priză `5V`** sau dintr-un **Power Bank USB de `2A+`**.

#### Codul KlastScript (`/examples/ro/bariera_servo.ks`)

```lua
-- Proiectul Electronic 5: Barieră cu Micro-Servomotor SG90 pe GPIO 18
let pin_servo = 18

-- Baleiere lină de test
for unghi in [0, 45, 90, 135, 180, 90, 0] do
    print("Braț servo -> " + str(unghi) + " grade")
    servo_angle(pin_servo, unghi)
    sleep_ms(220)
end

let activ = true
while activ do
    let actiune = dialog_choice(
        "Bariera lui Mochi (SG90)",
        "Alege poziția barierei conectate pe GPIO 18:",
        [
            "Închide Bariera (0 grade)",
            "Ridică Bariera! (90 grade)",
            "Cadran Maxim (180 grade)",
            "Unghi la Alegere (0..180)",
            "Parchează la 0 grade și Ieși"
        ]
    )

    if actiune == 0 then
        servo_angle(pin_servo, 0)
    elseif actiune == 1 then
        servo_angle(pin_servo, 90)
    elseif actiune == 2 then
        servo_angle(pin_servo, 180)
    elseif actiune == 3 then
        let dorit = input_num("Unghi (0..180): ")
        servo_angle(pin_servo, dorit)
    else
        servo_angle(pin_servo, 0)
        activ = false
    end
end
```

---

### Proiectul 6: Mini-Stație Meteo și Termometru Analogic cu Servo (`statie_meteo.ks`)

În continuare, combinăm **un senzor digital de aer**, **pânza grafică Braille** și **servomotorul `SG90`** într-o **Mini-Stație Meteo cu Ac Fizic de Termometru**!

Modulele cu 3 pini **`DHT11`** (carcasă albastră) și **`DHT22 / AM2302`** (carcasă albă) conțin înăuntru doi senzori microscopici — unul pentru umiditatea aerului și un termistor pentru temperatură — plus un cip care transmite **40 de biți** (`[umiditate, temperatură, sumă_de_control]`) printr-un singur fir `DATA`!

Când apelezi `let citire = dht_read(4, "DHT11")` (sau `"DHT22"`):
- Dacă senzorul răspunde corect, KlastScript îți returnează o Listă cu 2 numere: **`[temperatura_celsius, umiditatea_procente]`** (de pildă `[23, 48]`).
- Dacă un fir s-a mișcat pe breadboard sau suma de control nu corespunde, `dht_read` nu blochează niciodată sistemul — se oprește în siguranță și returnează **`null`**! Verifică mereu `if citire == null then ...`, exact ca inginerii care programează sateliți!

> [!IMPORTANT]
> **🛟 Plasă de siguranță — Alimentează modulul `DHT11`/`DHT22` la `3.3V` (Pinul 1), NU la `5V`!**
> Deoarece firul `DATA` trimite semnale direct înapoi în **`GPIO 4` (`Pinul 7`)**, conectează întotdeauna pinul **`VCC` (`+`)** al modulului `DHT11` / `DHT22` la **`3.3V` (`Pinul 1`)**! Ambele modele funcționează excelent la `3.3V`, păstrând linia `DATA` la tensiunea sigură de `3.3V` a plăcuței Raspberry Pi.

![Conectare Proiectul 6: Senzor DHT11/DHT22 pe GPIO 4 și Termometru cu Servo SG90 pe GPIO 18](../../assets/manual/vec_proj6_weather_ro.svg)
*Desenează pe un carton un semicerc gradat de la `15°C` la `35°C` în spatele brațului `SG90`: fiecare grad Celsius în plus rotește acul fizic cu `9°` (`15°C = 0°`, `25°C = 90°`, `35°C = 180°`)!*

#### Codul KlastScript (`/examples/ro/statie_meteo.ks`)

```lua
-- Proiectul Electronic 6: Mini-Stație Meteo + Termometru Analogic SG90
let pin_dht = 4
let pin_servo = 18

-- Transformă 15 C .. 35 C într-un unghi fizic 0 .. 180 grade
func temp_la_unghi_servo(temp_c)
    let limitat = math_max(15, math_min(35, temp_c))
    return (limitat - 15) * 9
end

canvas_create(120, 64)
let ultima_temp = 0
let ultima_umid = 0
let citiri_valide = 0

for pas in 1..=4 do
    let masuratoare = dht_read(pin_dht, "DHT11")

    if masuratoare == null then
        print("[Citirea " + str(pas) + "] Senzor deconectat — verifică GPIO 4!")
    else
        let temp_c = masuratoare[0]
        let umid_pct = masuratoare[1]
        ultima_temp = temp_c
        ultima_umid = umid_pct
        citiri_valide = citiri_valide + 1

        let unghi_ac = temp_la_unghi_servo(temp_c)
        servo_angle(pin_servo, unghi_ac)

        print("Temp: " + str(temp_c) + " C | Umiditate: " + str(umid_pct) + "% -> Ac: " + str(unghi_ac) + " grade")
        let bh = math_max(4, math_min(52, temp_c * 2))
        geo_rect(12 + (pas - 1) * 26, 58 - bh, 16, bh)
    end
    sleep_ms(300)
end

if citiri_valide > 0 then
    canvas_show()
    dialog_msg(
        "Stația Meteo Mochi",
        "Temperatură: " + str(ultima_temp) + " C | Umiditate: " + str(ultima_umid) + "%\n"
        + "Acul analogic al servomotorului indică " + str(temp_la_unghi_servo(ultima_temp)) + " grade!"
    )
end
```

---

### Proiectul 7: Cutiuța Muzicală și Mini-Pianul cu 4 Clape (`cutiuta_muzicala.ks`)

Ce este, de fapt, o notă muzicală? Când ciupești o coardă de chitară, fredonezi o melodie sau apeși clapa unui pian, aerul din jur începe să vibreze înainte și înapoi în **unde sonore** invizibile! Viteza cu care vibrează aerul se numește **frecvență** și se măsoară în **Hertzi (`Hz`)** — adică vibrații pe secundă:
- **Nota Do central (`C4`):** vibrează de **`262` de ori în fiecare secundă** (`262 Hz`).
- **Re (`D4`):** `294 Hz` &nbsp;•&nbsp; **Mi (`E4`):** `330 Hz` &nbsp;•&nbsp; **Fa (`F4`):** `349 Hz` &nbsp;•&nbsp; **Sol (`G4`):** `392 Hz` &nbsp;•&nbsp; **La de diapazon (`A4`):** `440 Hz`.

În KlastOS, `GpioActor` folosește cronometrul hardware **PWM** de pe **`GPIO 18`** ca să miște membrana metalică subțire a unui **buzzer piezo pasiv** exact la frecvența muzicală dorită:
- `tone(18, 262, 250)` cântă nota `262 Hz` (`Do4`) pe `GPIO 18` timp de `250 ms` (cedând cooperativ procesorul astfel încât întregul sistem rămâne fluid!) și oprește automat sunetul la final.
- `no_tone(18)` oprește instantaneu orice sunet activ.

> [!TIP]
> **💡 Știați că? — Buzzer Pasiv vs. Buzzer Activ!**
> În trusele de electronică există doi cilindri negri aproape identici, așa că merită să știi secretul lor! Un buzzer **activ** are de obicei un abțibild alb deasupra și baza turnată în rășină neagră — el știe să scoată *un singur țârâit fix*, ca un cuptor cu microunde. Un buzzer **pasiv** (la care se vede plăcuța verde cu circuit dedesubt, fără abțibild alb) nu are oscilator intern fix, ceea ce înseamnă că **programul tău KlastScript** poate cânta la el orice notă muzicală, de la sunete grave de `50 Hz` până la fluierături cristaline de `8.000 Hz`!

#### Piese și Pași de Conectare
- **Piese:** 1 × buzzer piezo **pasiv**, 4 × butoane tactile, 4 × rezistențe `10 kΩ` (`Maro-Negru-Portocaliu-Auriu`), fire jumper.
- **Pasul 1 (Șinele de Alimentare):** Leagă **Pinul 1 (`3.3V`)** la șina roșie **`+`** de sus și **Pinul 6 (`GND`)** la șina albastră **`-`** de jos.
- **Pasul 2 (Buzzerul Piezo):** Înfige piciorușul **`+`** al buzzerului (marcat cu `+` pe carcasă sau puțin mai lung) într-o coloană conectată la **Pinul 12 (`GPIO 18`)**, iar piciorușul **`-`** la șina albastră **`GND`**.
- **Pasul 3 (Cele 4 Clape ale Mini-Pianului):** Așază 4 butoane călare peste șanțul central. Leagă piciorușul din stânga al fiecărui buton la șina **`3.3V`**. Leagă piciorușul din dreapta al fiecărui buton către **`GPIO 17` (`Do4`), `GPIO 27` (`Re4`), `GPIO 22` (`Mi4`) și `GPIO 23` (`Sol4`)**, plus câte o **rezistență pull-down de `10 kΩ`** spre șina **`GND`**, ca pinii neapăsați să stea stabil pe `0`.

![Conectare Proiectul 7: Buzzer Piezo pe GPIO 18 și Mini-Pian cu 4 Clape](../../assets/manual/vec_proj7_music_box_ro.svg)
*Un buzzer pasiv pe `GPIO 18` și patru butoane cu rezistențe pull-down pe `GPIO 17, 27, 22, 23` transformă breadboard-ul într-o cutiuță muzicală și un mini-pian interactiv!*

#### Codul KlastScript (`/examples/ro/cutiuta_muzicala.ks`)

Observă cum păstrăm *Oda Bucuriei* de Beethoven în **două Liste paralele**: `note` pentru înălțimea fiecărui sunet (`Hz`) și `durate` pentru ritmul fiecărei note (`ms`)! Rulează `run /examples/ro/cutiuta_muzicala.ks`:

```lua
-- Proiectul Electronic 7: Cutiuța Muzicală și Mini-Pianul cu 4 Clape
let pin_buzzer = 18

let pini_clape  = [17, 27, 22, 23]
let nume_note   = ["Do4 (C4)", "Re4 (D4)", "Mi4 (E4)", "Sol4 (G4)"]
let frecv_clape = [262, 294, 330, 392]

for i in 0..len(pini_clape) do
    gpio_mode(pini_clape[i], "INPUT")
end

-- Oda Bucuriei (Beethoven) păstrată în Liste paralele: note (Hz) și durate (ms)
let note = [
    330, 330, 349, 392, 392, 349, 330, 294,
    262, 262, 294, 330, 330, 294, 294
]
let durate = [
    220, 220, 220, 220, 220, 220, 220, 220,
    220, 220, 220, 220, 330, 110, 400
]

func canta_melodia(lista_note, lista_durate)
    for i in 0..len(lista_note) do
        if lista_note[i] == 0 then
            no_tone(pin_buzzer)
            sleep_ms(lista_durate[i])
        else
            tone(pin_buzzer, lista_note[i], lista_durate[i])
        end
        sleep_ms(35)
    end
    no_tone(pin_buzzer)
end

let activ = true
while activ do
    let mod = dialog_choice(
        "Cutiuța Muzicală (GPIO 18)",
        "Alege modul muzical:",
        [
            "Cântă Melodia (Oda Bucuriei)",
            "Mini-Pian Live pe Breadboard (60 citiri)",
            "Ieșire din Cutiuța Muzicală"
        ]
    )

    if mod == 0 then
        canta_melodia(note, durate)
        dialog_msg("Bravo!", "Listele paralele au păstrat frecvența (Hz) și durata (ms)!")
    elseif mod == 1 then
        print("Apasă butoanele de pe GPIO 17 (Do), 27 (Re), 22 (Mi) sau 23 (Sol)!")
        for pas in 1..=60 do
            for k in 0..len(pini_clape) do
                if gpio_read(pini_clape[k]) == 1 then
                    print("  Clapa " + nume_note[k] + " (" + str(frecv_clape[k]) + " Hz)")
                    tone(pin_buzzer, frecv_clape[k], 140)
                end
            end
            sleep_ms(50)
        end
        no_tone(pin_buzzer)
    else
        no_tone(pin_buzzer)
        activ = false
    end
end
```

---

### Proiectul 8: Radarul Ultrasonic „de Liliac” (`radar_ultrasonic.ks`)

Cum zboară un liliac printr-o peșteră cufundată în beznă fără să atingă niciun perete, sau cum cartografiază un submarin fundul oceanului? Ambele folosesc **ecolocația** (*sonarul*)! Ele emit un scurt impuls sonor și cronometrează în câte fracțiuni de secundă se întoarce ecoul reflectat de obstacole.

> [!TIP]
> **💡 Știați că? — De ce nu auzim impulsurile senzorului `HC-SR04`?**
> Urechea umană percepe sunete între aproximativ `20 Hz` și `20.000 Hz` (`20 kHz`). Atât liliecii, cât și senzorul **`HC-SR04`** emit ultrasunete la **`40.000 Hz` (`40 kHz`)** — dublul limitei auzului uman! Privește cei doi cilindri argintii din față, care seamănă cu ochii unui roboțel: **`T` (Transmițătorul)** lansează un tren invizibil de 8 unde ultrasonice când KlastOS activează pinul `TRIG`, iar **`R` (Receptorul)** ascultă ecoul întors pe pinul `ECHO`.

#### Formula din Fizică din Spatele Funcției `ultrasonic_cm(trig, echo)`
Sunetul călătorește prin aerul din cameră cu aproximativ **`343 metri pe secundă`** (`0,0343 cm` în fiecare microsecundă). Fiindcă unda sonoră parcurge drumul **dus ȘI întors** (de două ori distanța până la obiect!), împărțim produsul la `2`:
$$\text{distanța} = \frac{\text{viteza sunetului} \times \text{timpul}}{2} \approx \frac{\text{timpul în }\mu\text{s}}{58}$$
`GpioActor` cronometrează acest impuls la nivel de microsecundă în nucleu (cu o limită strictă de siguranță `< 30 ms`, ca lipsa unui ecou să nu blocheze niciodată sistemul!) și îți returnează distanța în centimetri (`2..400 cm`), sau `null` dacă în față este câmp deschis!

> [!IMPORTANT]
> **🛟 Plasă de siguranță — De ce Pinul `ECHO` Are Nevoie de un Divizor de Tensiune `1 kΩ + 2 kΩ`!**
> Privește cu atenție chenarul verde din dreapta schemei înainte să pornești alimentarea! Modulul `HC-SR04` se alimentează la **`5V`** (`Pinul 2`), așa că pinul său `ECHO` trimite înapoi un semnal de **`5V`** — prea puternic pentru intrările GPIO de **`3,3V`** ale plăcuței Raspberry Pi!
>
> **Nu conecta niciodată `ECHO` de la `HC-SR04` direct la un pin Raspberry Pi.** În schimb, construiește pe trei rânduri ale breadboard-ului un **divizor de tensiune** din două rezistențe:
> 1. Conectează firul `ECHO` la un capăt al rezistenței **`R1 = 1 kΩ`** (`Maro-Negru-Roșu-Auriu`).
> 2. Înfige celălalt capăt al lui `R1` într-o coloană comună de mijloc împreună cu un capăt al rezistenței **`R2 = 2 kΩ`** (`Roșu-Negru-Roșu-Auriu`, *sau două rezistențe de `1 kΩ` înseriate una după alta!*), iar capătul de jos al lui `R2` leagă-l la **`GND`**.
> 3. Din **coloana comună de mijloc** (dintre `R1` și `R2`), du firul către **`GPIO 25` (`Pinul 22`)**! Deoarece $5\text{ V} \times \frac{2\text{ k}\Omega}{1\text{ k}\Omega + 2\text{ k}\Omega} = 3,33\text{ V}$, plăcuța Raspberry Pi primește un semnal blând și 100% sigur de `3,3V`! *(În schimb, `TRIG` pe `GPIO 24` este o **ieșire** dinspre Pi, iar `HC-SR04` recunoaște direct impulsul de declanșare de `3,3V`.)*

![Conectare Proiectul 8: Senzor Ultrasonic HC-SR04 și Divizor 1k + 2k](../../assets/manual/vec_proj8_ultrasonic_radar_ro.svg)
*`TRIG` (`GPIO 24`) declanșează direct impulsul sonar, iar `ECHO` este coborât de la `5V` la `3,33V` prin `R1 (1 kΩ) + R2 (2 kΩ)` înainte să intre în `GPIO 25`. Opțional: poți fixa senzorul pe brațul servomotorului `SG90` (`GPIO 18`) ca să baleieze camera ca o adevărată turelă radar!*

> [!TIP]
> **💡 Știați că? — Alegerea Bateriei Externe pentru Radarul Portabil (Pi 3 vs. Pi Zero W)!**
> Vrei să plimbi Radarul Ultrasonic prin cameră fără cablu la priză? Deoarece un **Raspberry Pi 3 B / B+** cu procesor quad-core (și cip intern pentru cele 4 porturi USB + Ethernet) consumă în repaus mai mult curent (`~400–500 mA`) decât un **Pi Zero W** ultra-economic (`~120–150 mA`), o baterie externă standard **Power Bank USB `5V` de `5.000+ mAh` (`2A+`)** este alegerea ideală pentru a alimenta turela radar pe Pi 3 ore în șir!

#### Codul KlastScript (`/examples/ro/radar_ultrasonic.ks`)

Acest program îmbină `ultrasonic_cm(24, 25)` și `servo_angle(18, grd)` cu biblioteca noastră de geometrie **`geo_*`** (`geo_axes`, `geo_circle`, `geo_line`, `geo_point`), desenând un ecran radar cu inele de distanță la `30 cm` și `60 cm`! Rulează `run /examples/ro/radar_ultrasonic.ks`:

```lua
-- Proiectul Electronic 8: Radar Ultrasonic de Liliac (HC-SR04 + Divizor + SG90)
let pin_trig  = 24
let pin_echo  = 25
let pin_servo = 18

-- 5 unghiuri de baleiere (30..150 grade) și vectori cartezieni (x100, +Y în sus!)
let unghiuri = [30, 60, 90, 120, 150]
let dir_x    = [-87, -50, 0, 50, 87]
let dir_y    = [50, 87, 100, 87, 50]

canvas_create(120, 68)
geo_axes(60, 62, 18)
-- Inele radar semicirculare la 30 cm și 60 cm în jurul senzorului (0, 0)
geo_circle(0, 0, 27)
geo_circle(0, 0, 54)

let min_cm    = 999
let unghi_min = 90

for i in 0..len(unghiuri) do
    let grd = unghiuri[i]
    servo_angle(pin_servo, grd)
    sleep_ms(120)

    let dist = ultrasonic_cm(pin_trig, pin_echo)
    if dist == null then
        print("Unghi " + str(grd) + " grd -> drum liber (> 400 cm)")
    else
        print("Unghi " + str(grd) + " grd -> obstacol la " + str(dist) + " cm")
        if dist < min_cm then
            min_cm = dist
            unghi_min = grd
        end

        let r_px = math_min(54, math_max(8, (dist * 54) / 60))
        let x = (dir_x[i] * r_px) / 100
        let y = (dir_y[i] * r_px) / 100

        geo_line(0, 0, x, y)
        geo_point(x, y, str(dist) + "cm")
    end
end

servo_angle(pin_servo, 90)
canvas_show()

if min_cm < 999 then
    dialog_msg(
        "Scanare Radar Completă",
        "Cel mai apropiat obiect la " + str(min_cm) + " cm (unghiul " + str(unghi_min) + " grade)!"
    )
else
    dialog_msg(
        "Scanare Radar Completă",
        "Niciun obstacol sub 400 cm. Verifică TRIG (GPIO 24) și divizorul 1k+2k pe ECHO (GPIO 25)."
    )
end
```

---

### Proiectul 9: Alarmă Secretă de Cameră cu Jurnal pe Cardul SD (`alarma_camera.ks`)

Vrei să afli dacă cineva intră pe furiș în camera ta ca să-ți împrumute piesele LEGO cât ești la școală? Hai să construim un **Sistem Inteligent de Securitate** care aprinde un LED roșu de avertizare, pornește o sirenă în două tonuri și scrie automat un jurnal permanent de detectiv direct pe cardul microSD!

> [!TIP]
> **💡 Știați că? — Cum „vede” un senzor `PIR` căldura corpului în întuneric?**
> Orice ființă cu sânge cald — oameni, pisici și căței! — emite o strălucire termică invizibilă numită **radiație infraroșie**. Spre deosebire de radarul ultrasonic, un senzor **PIR** (*Passive Infrared*) precum **`HC-SR501`** nu emite nicio undă în cameră („pasiv” înseamnă că doar ascultă!). Cupola sa albă cu fațete este o **lentilă Fresnel** (inventată de fizicianul Augustin-Jean Fresnel pentru farurile maritime) care concentrează căldura din mai multe zone ale camerei pe două cristale piroelectrice. Când cineva pășește dintr-o zonă în alta, echilibrul termic se modifică și pinul `OUT` trece instantaneu pe `1`!

#### Automate cu Stări și Persistență pe Cardul SD
1. **Un Automat cu 3 Stări (`ARMAT` $\rightarrow$ `DECLANȘAT` $\rightarrow$ `PAUZĂ`):** Inginerii proiectează sistemele de securitate ca pe un **automat de stări** (*state machine*) — exact ca un paznic dintr-un joc video care se află în orice moment într-o singură stare clară:
   - **`"ARMAT"`:** Supraveghează în liniște `GPIO 17`. În clipa în care detectează mișcare (`1`), trece în starea `"DECLANSAT"`!
   - **`"DECLANSAT"`:** Adaugă alerta în `/alarm_log.txt`, clipește LED-ul roșu (`GPIO 27`) și cântă sirena `880 Hz / 660 Hz` (`GPIO 18`), apoi trece în `"PAUZA"`.
   - **`"PAUZA"`:** Așteaptă scurt ca senzorul PIR să se stabilizeze (ca un singur pas să nu scrie 50 de alerte identice!), apoi revine ordonat în `"ARMAT"`.
2. **Persistența în Fișiere (`file_append` și `file_read`):** Variabilele obișnuite trăiesc în memoria RAM și dispar când oprești alimentarea. În schimb, `file_append("/alarm_log.txt", intrare)` trimite un mesaj către **`StorageActor`**, salvând jurnalul permanent pe cardul FAT32 — exact ca „cutia neagră” a unui avion! Îl poți citi oricând din terminal cu `cat /alarm_log.txt`.

> [!IMPORTANT]
> **🛟 Plasă de siguranță — Veste Excelentă despre Tensiunea lui `HC-SR501` și Inscripțiile sub Dom!**
> Deși modulul PIR `HC-SR501` se alimentează la **`5V`** pe pinul `VCC` (`Pinul 4`), el are pe plăcuță propriul stabilizator de `3,3V`! Asta înseamnă că pinul său din mijloc, **`OUT`, scoate nativ un semnal logic sigur de `3,3V`** — îl poți conecta direct la **`GPIO 17` (`Pinul 11`)** fără niciun divizor de tensiune! *(Sfat practic: ordinea pinilor `VCC / GND` poate diferi între producători, așa că ridică ușor cupola albă din plastic înainte de conectare ca să citești inscripțiile `VCC`, `OUT` și `GND` tipărite chiar pe cablajul verde!)*

![Conectare Proiectul 9: Senzor PIR HC-SR501, LED Roșu, Buzzer și Jurnal SD](../../assets/manual/vec_proj9_room_alarm_ro.svg)
*Stație completă de securitate: senzorul de mișcare `HC-SR501` pe `GPIO 17`, LED roșu + rezistență `220 Ω` pe `GPIO 27`, sirenă piezo pe `GPIO 18` și jurnal salvat permanent în `/alarm_log.txt`.*

> [!TIP]
> **💡 Știați că? — Autonomia pe Baterie a Alarmei de Cameră (Pi 3 vs. Pi Zero W)!**
> Dacă așezi Alarma de Cameră pe un raft, departe de prize, ține cont de diferența de consum în așteptare: un **Pi Zero W** consumă atât de puțin încât chiar și un mic acumulator de `2.000 mAh` îl ține pornit multe ore, pe când un **Raspberry Pi 3 B / B+** are un consum de bază mai ridicat chiar și când stă de pază pe `GPIO 17`. Folosește o baterie externă **Power Bank USB `5V` de `5.000+ mAh`** ca alarma ta secretă pe Pi 3 B/B+ să supravegheze camera fără grijă toată după-amiaza!

#### Codul KlastScript (`/examples/ro/alarma_camera.ks`)

Include atât modul de **Pază Reală cu Senzorul PIR**, cât și un **Exercițiu de Simulare Intrus**, ca să poți testa sirena în două tonuri, stările automatului și scrierea în `/alarm_log.txt` imediat și în QEMU! Rulează `run /examples/ro/alarma_camera.ks`:

```lua
-- Proiectul Electronic 9: Alarmă Secretă de Cameră + Jurnal pe Cardul SD
let pin_pir     = 17
let pin_led     = 27
let pin_buzzer  = 18
let cale_jurnal = "/alarm_log.txt"

gpio_mode(pin_pir, "INPUT")
gpio_mode(pin_led, "OUTPUT")
gpio_write(pin_led, 0)

func porneste_sirena_si_ledul()
    for ciclu in 1..=3 do
        gpio_write(pin_led, 1)
        tone(pin_buzzer, 880, 110)
        gpio_write(pin_led, 0)
        tone(pin_buzzer, 660, 110)
    end
    no_tone(pin_buzzer)
    gpio_write(pin_led, 0)
end

let mod = dialog_choice(
    "Alarma de Cameră Mochi",
    "Alege modul de funcționare:",
    [
        "Pază Reală cu Senzorul PIR (GPIO 17)",
        "Exercițiu de Simulare Intrus (Test Sirenă & /alarm_log.txt)"
    ]
)

let stare = "ARMAT"
let alerte_salvate = 0
let pasi_max = 20
if mod == 1 then
    pasi_max = 6
end

for pas in 1..=pasi_max do
    let miscare = gpio_read(pin_pir)
    if mod == 1 and (pas == 2 or pas == 5) then
        miscare = 1
    end

    if stare == "ARMAT" then
        print("[Pasul " + str(pas) + "] Stare: ARMAT (monitorizăm GPIO 17...)")
        if miscare == 1 then
            stare = "DECLANSAT"
        end
    end

    if stare == "DECLANSAT" then
        alerte_salvate = alerte_salvate + 1
        let intrare = "[Alerta #" + str(alerte_salvate) + "] Miscare pe GPIO 17 (pasul " + str(pas) + ")\n"
        file_append(cale_jurnal, intrare)
        porneste_sirena_si_ledul()
        stare = "PAUZA"
    elseif stare == "PAUZA" then
        print("[Pasul " + str(pas) + "] Stare: PAUZA (rearmare...)")
        stare = "ARMAT"
    end

    sleep_ms(120)
end

let jurnal_citit = file_read(cale_jurnal)
if jurnal_citit != null then
    print("--- Conținutul fișierului " + cale_jurnal + " ---")
    print(jurnal_citit)
end

dialog_msg(
    "Patrulare Încheiată",
    "Alerte înregistrate: " + str(alerte_salvate) + " -> salvate în " + cale_jurnal + "!"
)
```

---

### Proiectul 10: Lampă Stradală Automată și Contor de Obiecte (`lampa_automata.ks`)

Te-ai întrebat vreodată cum știu stâlpii de iluminat de pe stradă clipa exactă când se lasă seara — aprinzându-se mai devreme într-o zi înnorată de iarnă și mai târziu într-o seară senină de vară — sau cum numără o bandă rulantă din fabrică fiecare sticlă care trece? Ambele invenții folosesc un **senzor optic de lumină**!

#### De la Lumina Analogică Lină la Semnalul Digital Clar `0` sau `1`
În vârful modulului se află o **fotorezistență** (**`LDR`** — *Light-Dependent Resistor*), ușor de recunoscut după traseul său șerpuit în zig-zag:
- La **lumină puternică**, fotonii eliberează electroni în materialul semiconductor, astfel încât rezistența electrică scade mult (câteva sute de Ohmi).
- La **întuneric** (sau când o umbră întrerupe lumina!), rezistența urcă spectaculos la sute de mii de Ohmi!

Apare însă o întrebare ingenioasă: lumina din cameră se schimbă *treptat* (*analogic*), în timp ce pinii GPIO ai lui Raspberry Pi înțeleg doar valori digitale clare **`0` (`0V`)** sau **`1` (`3,3V`)**! De aceea modulul include un mic cip cu 8 piciorușe numit **comparatorul `LM393`** și un **potențiometru pătrat albastru** cu șurub reglabil:
1. Rotești ușor șurubul ca să alegi pragul dorit de luminozitate.
2. Cipul `LM393` compară permanent tensiunea fotorezistenței cu pragul ales de tine:
   - **Lumină puternică** $\rightarrow$ trimite **`DO = 0`** (și aprinde un mic LED verde martor pe plăcuță).
   - **Întuneric / Fascicul întrerupt** $\rightarrow$ comută instantaneu pe **`DO = 1`**, gata de citit cu `gpio_read(22)`!

> [!TIP]
> **💡 Știați că? — De ce Contoarele Optice Caută „Frontul Crescător” (`0` $\rightarrow$ `1`)!**
> Imaginează-ți că o bilă se rostogolește încet prin fața senzorului timp de `300 ms`, în timp ce bucla programului citește `gpio_read(22)` la fiecare `60 ms`. Dacă am aduna `+ 1` ori de câte ori `blocat == 1`, aceeași bilă ar fi numărată **de 5 ori**! Adevărații ingineri memorează starea anterioară `blocat_anterior` și adună `+ 1` **numai** când `blocat == 1 and blocat_anterior == 0` — adică în clipa exactă a trecerii de la lumină (`0`) la umbră (`1`), numită **front crescător** (*rising edge*)!

> [!IMPORTANT]
> **🛟 Plasă de siguranță — Alimentează Modulul `LM393` la `3.3V` (Pinul 1)!**
> Conectează întotdeauna pinul **`VCC`** al modulului `LM393` la **`3.3V` (`Pinul 1`)**, **nu** la `5V`! Comparatorul `LM393` funcționează impecabil la `3,3V` și garantează că ieșirea digitală **`DO`** nu va depăși niciodată `3,3V` pe **`GPIO 22` (`Pinul 15`)**. *(Dacă modulul tău are 4 pini în loc de 3, lasă pinul analogic suplimentar `AO` neconectat și folosește doar `VCC`, `GND` și `DO`.)*

![Conectare Proiectul 10: Senzor de Lumină LM393 pe GPIO 22 și LED pe GPIO 17](../../assets/manual/vec_proj10_smart_lamp_ro.svg)
*Modulul cu fotorezistență `LM393` alimentat la `3,3V` (`DO` pe `GPIO 22`), împreună cu LED-ul lămpii stradale + rezistență `220 Ω` pe `GPIO 17`.*

#### Codul KlastScript (`/examples/ro/lampa_automata.ks`)

Alege la pornire **Modul 1** pentru o lampă stradală inteligentă care economisește energie ziua, sau îndreaptă o mică lanternă spre senzor și alege **Modul 2** ca să numeri bilele ori trecerile palmei prin fascicul! Rulează `run /examples/ro/lampa_automata.ks`:

```lua
-- Proiectul Electronic 10: Lampă Stradală Automată și Contor de Obiecte
let pin_ldr = 22
let pin_led = 17

gpio_mode(pin_ldr, "INPUT")
gpio_mode(pin_led, "OUTPUT")
gpio_write(pin_led, 0)

let mod = dialog_choice(
    "Senzor de Lumină LM393 (GPIO 22)",
    "Alege modul de funcționare pentru senzorul LDR:",
    [
        "Modul 1: Lampă Stradală Automată (se aprinde la întuneric)",
        "Modul 2: Contor Optic de Obiecte (numără trecerile prin fascicul)"
    ]
)

if mod == 0 then
    print("Acoperă fotorezistența LDR cu palma ca să simulezi noaptea...")
    for pas in 1..=25 do
        if gpio_read(pin_ldr) == 1 then
            gpio_write(pin_led, 1)
            print("[Pasul " + str(pas) + "] ÎNTUNERIC (DO=1) -> Lampă APRINSĂ")
        else
            gpio_write(pin_led, 0)
            print("[Pasul " + str(pas) + "] LUMINĂ (DO=0)    -> Lampă STINSĂ")
        end
        sleep_ms(200)
    end
    gpio_write(pin_led, 0)
    dialog_msg(
        "Test Lampă Încheiat",
        "Sfat: Rotește ușor șurubul albastru de pe LM393 ca să reglezi pragul de seară!"
    )
else
    print("Trece palma sau o bilă prin fața senzorului LDR...")
    let numarate = 0
    let blocat_anterior = gpio_read(pin_ldr)

    for pas in 1..=60 do
        let blocat = gpio_read(pin_ldr)
        -- Detecția frontului crescător (0 -> 1) numără fiecare obiect o singură dată!
        if blocat == 1 and blocat_anterior == 0 then
            numarate = numarate + 1
            print("  >>> Fascicul întrerupt! Obiectul #" + str(numarate) + " numărat!")
            gpio_write(pin_led, 1)
            sleep_ms(70)
            gpio_write(pin_led, 0)
        end
        blocat_anterior = blocat
        sleep_ms(60)
    end

    gpio_write(pin_led, 0)
    dialog_msg(
        "Rezultat Contor Optic",
        "Număr total de obiecte detectate prin fascicul: " + str(numarate)
    )
end
```

---

### Proiectul 11: Consolă Portabilă Meteo și Radar pe Mini-Ecran OLED (`consola_oled.ks`)

Pentru **marele final** al Capitolului 12, hai să ne desprindem complet de monitorul mare de pe birou și să construim un **gadget portabil 100% autonom, alimentat de la o baterie externă**! Combinând un mini-ecran luminos **`OLED I2C` de `0,96"` (`128×64` pixeli, cip `SSD1306`)**, senzorul meteo **`DHT11`/`DHT22`** și un **buton pentru schimbarea paginilor**, plăcuța ta Raspberry Pi devine o adevărată consolă de buzunar cu indicatoare grafice și o iconiță pixel-art cu **Mochi**!

#### Cum Funcționează Magistrala `I2C` pe 2 Fire și Coordonatele `(x, y)` pe OLED
1. **Autostrada `I2C` pe Doar 2 Fire (`SDA` + `SCL`):** Un ecran `SSD1306` conține **`128 × 64 = 8.192` de pixeli individuali** — îți imaginezi cum ar fi să conectăm 8.192 de fire?! În schimb, cipurile comunică elegant prin protocolul serial **`I2C`** (*Inter-Integrated Circuit*) folosind doar **două fire de semnal**:
   - **`SDA` (`GPIO 2`, Pinul 3 — *Serial Data*):** Transportă octeții cu pixeli și comenzi.
   - **`SCL` (`GPIO 3`, Pinul 5 — *Serial Clock*):** Bate tactul de `400.000` de ori pe secundă (`400 kHz`), ca bagheta unui dirijor, astfel încât procesorul și ecranul să rămână perfect sincronizate!
   - Fiecare cip de pe magistrala I2C are propria adresă poștală pe 7 biți (`SSD1306` răspunde la adresa **`0x3C`**), așa că zeci de senzori și ecrane diferite pot împărți exact aceleași două fire!
2. **Desenarea pe Grila de `128×64` Pixeli:**
   - Colțul din **stânga-sus** este originea **`(0, 0)`**: coordonata `x` crește spre dreapta (`0..127`), iar `y` coboară în jos (`0..63`).
   - Mai întâi compunem imaginea în memorie cu `oled_clear()`, `oled_text(x, y, text)` (font `8×8` cu suport complet pentru `°` și diacriticele românești!) și `oled_rect(x, y, w, h, plin)` (`false` = contur, `true` = dreptunghi plin), apoi apelăm **`oled_show()`** ca să trimitem toți cei `1.024` de octeți dintr-un singur foc, fără pâlpâire!

> [!TIP]
> **💡 Știați că? — De ce Strălucesc Ecranele `OLED` ca Stelele, fără Lampă de Fundal!**
> Ecranele obișnuite LCD de la laptop sau televizor au în spate o lampă albă aprinsă permanent pe toată suprafața, chiar și atunci când afișează o imagine întunecată. Într-un panou **OLED** (*Organic Light-Emitting Diode*), fiecare pixel microscopic este propriul său micro-LED! Pixelii negri sunt **complet stinși** și consumă zero curent — oferind un contrast spectaculos și permițând consolei tale Raspberry Pi + OLED să funcționeze ore întregi de la o mică baterie externă USB (*power bank*)!

> [!IMPORTANT]
> **🛟 Plasă de siguranță — Verifică Ordinea Pinilor `GND` și `VCC` pe Ecranul `0,96"`!**
> Producătorii de module OLED I2C `SSD1306` de `0,96"` tipăresc cei 4 pini în două variante: unele plăcuțe au ordinea **`GND – VCC – SCL – SDA`**, iar altele au **`VCC – GND – SCL – SDA`**! Citește întotdeauna cele patru cuvinte inscripționate pe fața plăcuței OLED înainte să înfigi firele, și alimentează **`VCC`** de la **`3.3V` (`Pinul 1`)**.

![Conectare Proiectul 11: Ecran OLED I2C 0,96 inchi pe GPIO 2/3, DHT11 pe GPIO 4 și Buton pe GPIO 23](../../assets/manual/vec_proj11_pocket_oled_ro.svg)
*Consola portabilă completă: ecranul OLED I2C `SSD1306` `128×64` pe `GPIO 2` (`SDA`) și `GPIO 3` (`SCL`), senzorul meteo `DHT11` pe `GPIO 4` și butonul pentru schimbarea paginii + rezistență `10 kΩ` pull-down pe `GPIO 23`.*

> [!TIP]
> **💡 Știați că? — Alimentarea Consolei Autonome (Rezerva de Curent pe Pi 3 vs. Portabilitatea pe Pi Zero)!**
> Dacă asamblezi această consolă pe un **Raspberry Pi 3 B / B+** alimentat la **`5V / 2,5A`** (sau dintr-un **Power Bank USB de `5.000+ mAh` și `2A+`**), beneficiezi de o rezervă excelentă de curent pe șina de `5V` inclusiv atunci când atașezi sonarul `HC-SR04` și servomotorul `SG90`! Iar pe **Pi Zero / Zero 2 W**, evită porturile USB slabe de laptop (`500 mA`) atunci când conectezi module suplimentare pe `5V` — folosește o sursă dedicată de perete sau un **Power Bank USB de `2A+`** ca vârfurile bruște de consum să nu reseteze niciodată consola portabilă.

#### Codul KlastScript (`/examples/ro/consola_oled.ks`)

Observă că acest program începe să deseneze pe ecranul OLED **imediat**, fără să aștepte vreun meniu de la tastatură — așa că funcționează 100% autonom pe o baterie USB (iar în QEMU, `oled_show()` desenează în consolă o previzualizare ASCII `64×16` a ecranului!). Apasă oricând butonul de pe **`GPIO 23`** ca să comuți între **Pagina 1/2 (Meteo și Termometru Grafic)** și **Pagina 2/2 (Radar și Umiditate)**! Rulează `run /examples/ro/consola_oled.ks`:

```lua
-- Proiectul Electronic 11: Consolă Portabilă Meteo și Radar pe Mini-Ecran OLED
let pin_dht   = 4
let pin_buton = 23

gpio_mode(pin_buton, "INPUT")
oled_init()

-- Iconiță pixel-art Mochi (24x24 pixeli) desenată din dreptunghiuri oled_rect()
func deseneaza_mochi(mx, my)
    oled_rect(mx + 2, my, 4, 3, true)
    oled_rect(mx + 2, my + 3, 6, 3, true)
    oled_rect(mx + 18, my, 4, 3, true)
    oled_rect(mx + 16, my + 3, 6, 3, true)
    oled_rect(mx + 1, my + 6, 22, 18, false)
    oled_rect(mx + 6, my + 11, 3, 3, true)
    oled_rect(mx + 15, my + 11, 3, 3, true)
    oled_rect(mx + 11, my + 15, 2, 2, true)
    oled_rect(mx + 8, my + 19, 8, 2, true)
end

func afiseaza_pagina_oled(pagina, temp_c, umid_pct, radar_cm)
    oled_clear()
    oled_rect(0, 0, 128, 64, false)
    oled_rect(2, 13, 124, 1, true)
    deseneaza_mochi(98, 17)

    if pagina == 0 then
        oled_text(4, 3, "MOCHI OLED   1/2")
        oled_text(4, 18, "Temp: " + str(temp_c) + "°C")
        oled_text(4, 30, "Umid: " + str(umid_pct) + "%")
        let latime_bara = math_max(4, math_min(80, temp_c * 2))
        oled_rect(4, 46, 84, 11, false)
        oled_rect(6, 48, latime_bara, 7, true)
        oled_text(100, 48, "OK!")
    else
        oled_text(4, 3, "RADAR & UMID 2/2")
        if radar_cm == null then
            oled_text(4, 18, "Sonar: pregatit")
        else
            oled_text(4, 18, "Sonar: " + str(radar_cm) + " cm")
        end
        oled_text(4, 30, "Umid : " + str(umid_pct) + "% RH")
        let bara_u = math_max(4, math_min(80, (umid_pct * 80) / 100))
        oled_rect(4, 46, 84, 11, false)
        oled_rect(6, 48, bara_u, 7, true)
        oled_text(98, 48, "BTN")
    end

    oled_show()
end

let pagina       = 0
let temp_c       = 22
let umid_pct     = 48
let btn_anterior = 0

for ciclu in 1..=8 do
    let citire = dht_read(pin_dht, "DHT11")
    if citire != null then
        temp_c   = citire[0]
        umid_pct = citire[1]
    end
    let radar_cm = ultrasonic_cm(24, 25)
    afiseaza_pagina_oled(pagina, temp_c, umid_pct, radar_cm)

    for pas in 1..=5 do
        let btn = gpio_read(pin_buton)
        if btn == 1 and btn_anterior == 0 then
            pagina = 1 - pagina
            afiseaza_pagina_oled(pagina, temp_c, umid_pct, radar_cm)
        end
        btn_anterior = btn
        sleep_ms(70)
    end
end
```

---

### Răspunsurile la Provocarea Rezistențelor din Secțiunea 12.2

Verifică-ți rezultatele de detectiv electronic:
1. **Rezistența A (`Portocaliu – Portocaliu – Maro – Auriu`):** `3` și `3`, înmulțit cu `10` (`1 zero`) = **`330 Ω`** *(excelentă și ea pentru protejarea LED-urilor!)*
2. **Rezistența B (`Galben – Violet – Roșu – Auriu`):** `4` și `7`, înmulțit cu `100` (`2 zerouri`) = **`4.700 Ω` (`4,7 kΩ`)** *(valoarea clasică pull-up de pe modulele DHT!)*
3. **Rezistența C (`Maro – Negru – Roșu – Auriu`):** `1` și `0`, înmulțit cu `100` (`2 zerouri`) = **`1.000 Ω` (`1 kΩ`)**

---

# Anexă: Fișa Rapidă de Referință KlastScript

> [!TIP]
> **💡 Știați că? — Fișa ta de pilotaj lângă tastatură!**
> Păstrează această pagină la îndemână! Toate scurtăturile din `KlastWM`, comenzile pentru fișiere, jocurile arcade, cuvintele-cheie, ferestrele TUI, funcțiile `geo_*` și comenzile electronice `gpio_*` din **KlastScript v0.1 „Mochi”** sunt rezumate mai jos.

### 1. Scurtături `KlastWM`, Fișiere, Terminal, `KlastEdit` și Jocuri Arcade

| Acțiune | Comandă sau Tastă |
| :--- | :--- |
| Schimbă fereastra / Modul Monocle | **`Alt+Tab`** *(fereastra următoare)* &nbsp;•&nbsp; **`Alt+M`** *(ecran complet)* |
| Deschide terminal / Închide fereastra | **`Alt+Enter`** *(terminal)* &nbsp;•&nbsp; **`Alt+Q`** *(închidere fereastră)* |
| Vezi sau creează fișiere și dosare | `ls` &nbsp;•&nbsp; `ls /examples/ro` &nbsp;•&nbsp; `cat fisier.txt` &nbsp;•&nbsp; `mkdir /atelier` |
| Copiază sau șterge un fișier | `cp a.ks rezerva.ks` &nbsp;•&nbsp; `rm rezerva.ks` |
| Insigna Mochi & Sala Arcade | `klastfetch` &nbsp;•&nbsp; `games` &nbsp;•&nbsp; `snake` &nbsp;•&nbsp; `tetris` &nbsp;•&nbsp; `pong` &nbsp;•&nbsp; `batty` |
| Editorul de cod `KlastEdit` | `edit program.ks` (`i` scriere, `Esc` normal, `:wq` salvare și ieșire) |
| Rulează `.ks` sau consola REPL | `run program.ks` &nbsp;•&nbsp; `repl` &nbsp;•&nbsp; **`Ctrl+C`** *(oprire script)* |

---

### 2. Sintaxa de bază și operatorii

| Concept | Sintaxă | Explicație |
| :--- | :--- | :--- |
| **Comentariu** | `-- notiță pentru oameni` | Notiță ignorată de calculator |
| **Creare / modificare variabilă** | `let age = 11` &nbsp;•&nbsp; `age = age + 1` | Creează sau actualizează o cutiuță |
| **Tipuri de date** | `42`, `"text"`, `true`/`false`, `[1, 2]`, `null` | `Int`, `String`, `Bool`, `List`, `Null` |
| **Matematică & comparare** | `+ - * / %` &nbsp;•&nbsp; `== != < > <= >=` | Aritmetică întreagă și teste logice |
| **Operatori logici** | `and`, `or`, `not` | Combină sau inversează `true`/`false` |
| **Decizie (`if`)** | `if c1 then ... elseif c2 then ... else ... end` | Execută prima ramură adevărată |
| **Bucle (`while` / `for`)** | `while c do ... end` &nbsp;•&nbsp; `for i in 1..=10 do ... end` | Repetă cât timp e adevărat sau pe interval/listă |
| **Funcție (`func`)** | `func add(a, b) return a + b end` | Mini-mașinărie reutilizabilă |

---

### 3. Consolă, Liste, Matematică, Ferestre TUI și Timp

| Funcție | Returnează | Ce face |
| :--- | :---: | :--- |
| `print(x)` | `Null` | Afișează un text sau o valoare în terminal |
| `input(p)` / `input_num(p)` | `String`/`Int` | Citește un text / număr întreg validat |
| `dialog_msg(title, msg)` | `Null` | Fereastră TUI de mesaj cu buton `[ OK ]` |
| `dialog_ask(title, q)` | `String` | Fereastră TUI cu câmp de răspuns text |
| `dialog_choice(t, q, list)` | `Int` | Meniu cu săgeți; returnează indexul `0..len-1` |
| `str(val)` / `int(val)` | `String`/`Int` | Transformă în text / număr întreg |
| `len(x)` / `push(list, v)` | `Int`/`List` | Lungimea listei/textului / Adaugă la final |
| `rand_int(min, max)` | `Int` | Număr aleatoriu între `min` și `max` |
| `math_abs(n)` / `math_sqrt(n)` | `Int` | Modulul $|n|$ / Rădăcina pătrată întreagă $\lfloor\sqrt{n}\rfloor$ |
| `math_min(a, b)` / `math_max(a, b)` | `Int` | Minimul / Maximul dintre două numere |
| `file_write(c, t)` / `file_append(c, t)` | `Bool` | Scrie sau adaugă text în fișierul `c` pe cardul SD |
| `file_read(c)` | `String`/`Null` | Citește textul din fișierul `c` de pe SD (sau `null`) |
| `sleep_ms(ms)` | `Null` | Pauză cooperativă în milisecunde (`1000` = 1s) |

---

### 4. Geometrie Plană și Pânză (`canvas_*` & `geo_*`)

| Funcție | Ce face |
| :--- | :--- |
| `canvas_create(w, h)` / `canvas_show()` | Creează pânza Braille/ASCII `w × h` și o afișează |
| `canvas_open(title)` | Deschide o fereastră grafică paralelă în `KlastWM` |
| `geo_axes(ox, oy, step)` / `geo_point(x, y, lbl)` | Trasează axele `xOy` / Punct cu etichetă |
| `geo_line(x1, y1, x2, y2)` / `geo_rect(x, y, w, h)` | Trasează segment / Dreptunghi `w × h` |
| `geo_triangle(x1,y1, x2,y2, x3,y3)` / `geo_circle(cx,cy,r)` | Trasează triunghi / Cerc de rază `r` |
| `geo_distance(...)` / `geo_triangle_area(...)` | Calculează distanța / Aria triunghiului |

---

### 5. Electronică, GPIO, Sunet, Servomotor și Senzori (`GpioActor`)

| Funcție / Comandă | Returnează | Ce face |
| :--- | :---: | :--- |
| `gpio_mode(pin, "OUTPUT")` | `Null` | Configurează pinul BCM sigur ca `"OUTPUT"` sau `"INPUT"` |
| `gpio_write(pin, 1)` | `Null` | Setează pinul pe `1` (`3,3V` aprins) sau `0` (`0V` stins) |
| `gpio_read(pin)` | `Int` | Citește starea digitală `0` sau `1` a pinului |
| `servo_angle(18, grade)` | `Int` | Trimite PWM `50 Hz` (`0..180°`) pe `GPIO 18` sau `GPIO 12` |
| `tone(18, hz, ms)` / `no_tone(18)` | `Null` | Cântă nota `50..8000 Hz` pe `GPIO 12, 13, 18, 19` / Oprește sunetul |
| `dht_read(4, "DHT11")` | `List`/`Null` | Citește `[temp_c, umiditate_pct]` de la `"DHT11"`/`"DHT22"` (sau `null`) |
| `ultrasonic_cm(trig, echo)` | `Int`/`Null` | Măsoară distanța `HC-SR04` în `cm` (`2..400`, sau `null`) |
| `oled_init()` / `oled_clear()` | `Bool`/`Null` | Inițializează ecranul I2C `SSD1306` `128×64` (`GPIO 2/3`) / Șterge |
| `oled_text(x, y, t)` / `oled_show()` | `Null` | Desenează text `8×8` (+ `oled_rect`, `oled_line`) și trimite pe OLED |
| `gpio status` *(în consolă)* | — | Tabel cu starea tuturor pinilor siguri din `GpioActor` |
