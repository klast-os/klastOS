# Descoperă Programarea cu KlastScript și Mochi

**Partea a 3-a: Matematică Vizuală, Geometrie Plană și Probabilități**

---

### Când numerele se transformă în desene!

Ți s-a întâmplat vreodată la ora de matematică să privești formule precum $a^2 + b^2 = c^2$ sau $P = 2 \times (L + l)$ scrise pe tablă și să îți dorești **să le vezi prinzând viață** în fața ochilor?

Iată un secret minunat: **fiecare joc video, film de animație, hartă a stelelor, joc cu zaruri sau plan de arhitect este construit din matematică!** Când știi să programezi, coordonatele `(x, y)` și numerele aleatoare nu mai sunt doar exerciții pe caiet — ele devin stele strălucitoare, triunghiuri, cercuri concentrice, animații în mișcare și experimente interactive pe care *tu* le controlezi.

În **Partea a 3-a**, Mochi îți deschide ușile **Laboratorului de Geometrie `geo_*` și Probabilități** din KlastScript, urmat la final de o **Fișă Rapidă de Referință (Cheat Sheet)** pe care o poți păstra lângă tastatură ori de câte ori inventezi programe noi!

# Capitolul 9: Planul de coordonate — Vânătoare de comori cu `(X, Y)`

![Harta cu coordonate a lui Mochi: pornești din Originea `(0, 0)`, mergi pe orizontală pe axa `X`, apoi pe verticală pe axa `Y`!](../../assets/manual/ch8_treasure_axes.jpg)

*Harta cu coordonate a lui Mochi: pornești din Originea `(0, 0)`, mergi pe orizontală pe axa `X`, apoi pe verticală pe axa `Y`!*

### Lecția 9.1: Musca lui Descartes și harta cu coordonate

Acum aproape 400 de ani, matematicianul francez **René Descartes** stătea întins în pat și urmărea cu privirea o muscă ce se așeza în diferite locuri pe tavanul camerei. El s-a întrebat: *Cum i-aș putea explica unui prieten locul exact în care s-a oprit musca, folosind doar numere?*

Deodată, i-a venit o idee genială! Dacă alegi un punct central de plecare numit **Originea `(0, 0)`** și trasezi prin el două rigle perpendiculare, poți indica **orice punct de pe o suprafață plană printr-o pereche de numere `(x, y)`**:

1. **`x` (Orizontal / Stânga–Dreapta — Abscisa):** Câți pași mergi în lateral față de `0`.
   * **`+x` pozitiv** merge spre **Dreapta** (Est).
   * **`-x` negativ** merge spre **Stânga** (Vest).
2. **`y` (Vertical / Sus–Jos — Ordonata):** Câți pași urci sau cobori față de `0`.
   * **`+y` pozitiv** urcă în **Sus** (Nord).
   * **`-y` negativ** coboară în **Jos** (Sud).

În cinstea lui René Descartes, acest sistem de axe `xOy` se numește în toată lumea **Planul Cartezian de Coordonate**!

> [!TIP]
> **💡 Știați că? — Regula Coridorului și a Liftului!**
> Citește mereu `(x, y)` în ordine alfabetică: **mai întâi mergi pe coridor (`X`), apoi urci sau cobori cu liftul (`Y`)!** Dacă încurci `(30, 10)` cu `(10, 30)`, ajungi în două camere complet diferite.

---

### Lecția 9.2: Pânza de înaltă rezoluție Braille, `geo_axes` și `geo_point`

#### Cum desenează KlastOS geometrie fină chiar în terminal

Stai puțin — cum poate o fereastră de terminal text să deseneze linii oblice netede și cercuri rotunde?!

KlastOS folosește un truc ingenios: fiecare căsuță de literă de pe ecran (`8 × 16` pixeli) poate afișa un **simbol Unicode Braille** alcătuit dintr-o grilă de **`2 × 4` puncte fine** (`8` sub-pixeli independenți în fiecare caracter!). Astfel, o pânză de **`108 × 64`** ocupă doar `54` de coloane pe `16` rânduri în terminal, dar îți oferă **6.912 sub-pixeli pătrați** de o claritate excelentă!

*(Bonus: Dacă adaugi și `canvas_open("Desenul Meu")`, managerul de ferestre `KlastWM` deschide în paralel și o fereastră grafică vectorială chiar lângă terminal!)*

Iată **cele 4 comenzi de bază** pentru harta ta de coordonate:
1. **`canvas_create(latime, inaltime)`** — pregătește o foaie curată de desen (de ex. `canvas_create(108, 64)`).
2. **`geo_axes(origine_x, origine_y, pas)`** — așază originea `(0, 0)` la `(54, 32)` (exact în mijlocul pânzei `108 × 64`!), trasează axele `X` și `Y` cu gradații din `pas` în `pas` și activează coordonatele ca la matematică (`+X` la dreapta, `+Y` în sus!).
3. **`geo_point(x, y, eticheta)`** — marchează punctul `(x, y)` și scrie lângă el litera (`"A"`, `"B"`, `"C"`).
4. **`canvas_show()`** — afișează pânza înrămată pe ecran!

> [!IMPORTANT]
> **🛟 Plasă de siguranță — „Am desenat punctele, am rulat scriptul și nu a apărut desenul!”**
> Comenzile precum `geo_point` și `geo_line` schițează mai întâi în culise, pe o pânză pregătită în memorie. Nu uita să apelezi **`canvas_show()`** la final ca să ridici cortina și să afișezi desenul pe ecran! De asemenea, verifică să folosești coordonate care încap pe pânză (`-50..+50` pe `X` și `-30..+30` pe `Y` pentru o pânză `108 × 64` centrată); punctele ieșite din cadru sunt decupate în siguranță, fără nicio eroare.

```lua
-- Lecția 9.2: Vânătoarea de Comori în Coordonate (X, Y)
-- Salvează ca comori_xy.ks și rulează cu: run comori_xy.ks

-- 1. Creăm o pânză 108x64 și plasăm originea (0, 0) în centru la (54, 32), cu gradații din 10 în 10
canvas_create(108, 64)
geo_axes(54, 32, 10)

-- 2. Marcăm cele trei puncte ale comorii, exact ca pe harta lui Mochi!
geo_point(-30, -10, "A")
geo_point(10, 0, "B")
geo_point(30, 15, "C")

-- 3. Unim traseul A -> B -> C și afișăm desenul!
geo_line(-30, -10, 10, 0)
geo_line(10, 0, 30, 15)
canvas_show()

let dist_ab = geo_distance(-30, -10, 10, 0)
let dist_bc = geo_distance(10, 0, 30, 15)
print("Traseul A -> B: " + str(dist_ab) + " pași | Traseul B -> C: " + str(dist_bc) + " pași!")
```

---

# Capitolul 10: Desenarea și măsurarea figurilor geometrice plane

![Geometrie plană pe bancul de lucru al lui Mochi: triunghiuri, dreptunghiuri și cercuri concentrice](../../assets/manual/ch9_shapes_compass.jpg)

*Geometrie plană pe bancul de lucru al lui Mochi: triunghiuri, dreptunghiuri și cercuri concentrice*

### Lecția 10.1: Segmente și triunghiuri (`geo_line`, `geo_triangle`, `geo_distance`, `geo_triangle_area`)

Odată ce știi să așezi puncte în plan, poți construi orice figură geometrică!

##### Segmente de dreaptă și distanța lui Pitagora
* **`geo_line(x1, y1, x2, y2)`** unește două puncte printr-un segment perfect drept.
* **`geo_distance(x1, y1, x2, y2)`** măsoară lungimea segmentului dintre două puncte cu ajutorul **Teoremei lui Pitagora**:
  $$d = \sqrt{(x_2 - x_1)^2 + (y_2 - y_1)^2}$$

> [!TIP]
> **💡 Știați că? — Cum desenăm linii oblice fără numere cu virgulă!**
> În 1962, inginerul **Jack Bresenham** a inventat un algoritm uimitor care decide ce pixel trebuie aprins de-a lungul unei drepte folosind *doar* adunări și scăderi cu numere întregi — fără nicio împărțire lentă cu zecimale! KlastOS folosește chiar algoritmul lui Bresenham în interiorul comenzilor `geo_line` și `geo_triangle`.

##### Explorarea triunghiurilor cu `geo_triangle`
Comanda **`geo_triangle(ax, ay, bx, by, cx, cy)`** unește vârfurile `A`, `B` și `C` pentru a forma $\triangle ABC$:
* **Perimetrul:** Suma lungimilor celor trei laturi (`ab + bc + ca`) — lungimea gardului care înconjoară triunghiul!
* **Aria:** Funcția **`geo_triangle_area(ax, ay, bx, by, cx, cy)`** calculează automat câte pătrățele cu latura `1` încap în interiorul $\triangle ABC$!

Hai să verificăm pe ecran două triunghiuri celebre de la ora de geometrie:
1. **Triunghiul dreptunghic `30-40-50`** (`A(0, 0)`, `B(40, 0)`, `C(0, 30)`): Unghiul drept ($90^\circ$) se află în `A`. Observă cum $30^2 + 40^2 = 900 + 1600 = 2500 = 50^2$, deci ipotenuza `geo_distance(40, 0, 0, 30)` este exact **`50`**, Perimetrul $= 120$, iar Aria $= \frac{40 \times 30}{2} = \mathbf{600}$!
2. **Triunghiul aproape echilateral pe grilă întreagă** (`A(-20, -15)`, `B(20, -15)`, `C(0, 20)`): Toate cele trei laturi măsoară **`40`** de unități prin `geo_distance`!

![`/examples/ro/geometrie.ks` desenând $\triangle ABC$ atât pe pânza Braille `108×64` (stânga), cât și în fereastra vectorială `KlastWM` (dreapta)](../../assets/screenshots/geo_braille_and_pixel_window.png)

*`/examples/ro/geometrie.ks` desenând $\triangle ABC$ atât pe pânza Braille `108×64` (stânga), cât și în fereastra vectorială `KlastWM` (dreapta)*

![Laturile $|AB|, |BC|, |CA|$, Perimetrul și Aria rezumate automat într-o fereastră `dialog_msg`](../../assets/screenshots/geo_dialog_and_window.png)

*Laturile $|AB|, |BC|, |CA|$, Perimetrul și Aria rezumate automat într-o fereastră `dialog_msg`*

```lua
-- Lecția 10.1: Demonstrația pe ecran a Triunghiului Dreptunghic 30-40-50!
-- Salvează ca pitagora.ks și rulează cu: run pitagora.ks (sau: run /examples/ro/geometrie.ks)

canvas_open("Triunghiul Dreptunghic 30-40-50")
canvas_create(108, 64)
geo_axes(24, 48, 10)

let ax = 0
let ay = 0
let bx = 40
let by = 0
let cx = 0
let cy = 30

geo_triangle(ax, ay, bx, by, cx, cy)
geo_point(ax, ay, "A")
geo_point(bx, by, "B")
geo_point(cx, cy, "C")
-- Mic pătrat 5x5 în A(0,0) care marchează unghiul drept de 90 de grade!
geo_rect(0, 0, 5, 5)
canvas_show()

let ab = geo_distance(ax, ay, bx, by)
let ca = geo_distance(cx, cy, ax, ay)
let bc = geo_distance(bx, by, cx, cy)
let perimetru = ab + bc + ca
let aria = geo_triangle_area(ax, ay, bx, by, cx, cy)

print("Laturi: |AB|=" + str(ab) + ", |CA|=" + str(ca) + ", Ipotenuza |BC|=" + str(bc))
print("Verificare Pitagora: " + str(ab * ab) + " + " + str(ca * ca) + " = " + str(bc * bc) + "!")
print("Perimetru = " + str(perimetru) + " | Arie = " + str(aria) + " unități pătrate")
```

---

### Lecția 10.2: Pătrate, dreptunghiuri, cercuri și modele cu bucle (`geo_rect`, `geo_circle`)

Hai să adăugăm în trusa noastră dreptunghiurile, pătratele și cercurile:

* **`geo_rect(x, y, latime, inaltime)`** — desenează un dreptunghi pornind din colțul `(x, y)`, cu deschiderea `latime` pe orizontală și `inaltime` pe verticală.
  * Când `latime == inaltime` (de exemplu `geo_rect(-16, -16, 32, 32)`), obții un **Pătrat** perfect centrat în jurul originii `(0, 0)`!
  * **`geo_rect_perim(latime, inaltime)`** calculează $2 \times (\text{latime} + \text{inaltime})$.
  * **`geo_rect_area(latime, inaltime)`** calculează $\text{latime} \times \text{inaltime}$.
* **`geo_circle(cx, cy, raza)`** — desenează un cerc cu centrul în `(cx, cy)`, unde fiecare punct de pe contur se află la distanța `raza` față de centru!

> [!IMPORTANT]
> **🛟 Plasă de siguranță — Cum centrezi un pătrat în jurul originii `(0, 0)`!**
> Observă că `geo_circle(0, 0, 25)` pornește din **centrul** `(0, 0)`, pe când `geo_rect(x, y, w, h)` pornește din **colțul** `(x, y)`! Ca să centrezi un pătrat cu latura `50` exact în jurul lui `(0, 0)`, așază-i colțul la jumătatea laturii spre stânga și în jos, la **`(-25, -25)`**: `geo_rect(-25, -25, 50, 50)`.

##### Geometrie + Bucle `for` = Artă Matematică!
Îți amintești bucla `for` din **Capitolul 6**? Privește cât de spectaculos arată **cinci cercuri concentrice** (cercuri cu același centru `(0, 0)` și raze crescătoare `5, 10, 15, 20, 25`) încadrate într-un pătrat!

```lua
-- Lecția 10.2: Cercuri Concentrice în Pătrat!
-- Salvează ca radar.ks și rulează cu: run radar.ks

canvas_open("Artă Geometrică Concentrică")
canvas_create(108, 64)
geo_axes(54, 32, 10)

-- Desenăm 5 cercuri concentrice cu razele 5, 10, 15, 20, 25 printr-o singură buclă 'for'!
for pas in 1..=5 do
    let r = pas * 5
    geo_circle(0, 0, r)
end

-- Încadrăm cercul cel mai mare (r = 25) într-un pătrat de 50x50 (-25..+25)!
geo_rect(-25, -25, 50, 50)
geo_point(0, 0, "O")
canvas_show()

print("Perimetrul pătratului: " + str(geo_rect_perim(50, 50)) + " | Aria: " + str(geo_rect_area(50, 50)))
```

---

# Capitolul 11: Laboratorul Vizual de Matematică și Șansă — 4 Proiecte Practice

### Proiectul 1: Calculatorul Interactiv de Geometrie

#### Ce vei construi
Hai să construim un adevărat **Asistent Interactiv pentru Geometrie** (`calculator_geo.ks`)!
1. Folosește `dialog_choice` ca să alegi între **Triunghi Dreptunghic**, **Dreptunghi** sau **Cerc**.
2. Îți cere dimensiunile cu `input_num(...)` (folosind `math_min` / `math_max` astfel încât desenul la scară să încapă mereu impecabil pe pânza `108 × 64`!).
3. Desenează figura aleasă **la scară** pe axele carteziene (`geo_axes`) ȘI afișează într-o fereastră `dialog_msg` **Perimetrul (sau Lungimea cercului)** și **Aria**!

*(Truc matematic pentru Cerc: Fiindcă lucrăm cu numere întregi rapide, folosim $\pi \approx \frac{314}{100}$ — astfel Lungimea cercului $2\pi r \approx (628 \times r) / 100$, iar Aria $\pi r^2 \approx (314 \times r \times r) / 100$!)*

```lua
-- ============================================================================
-- Proiectul 1: Calculatorul Interactiv de Geometrie
-- Salvează ca calculator_geo.ks și rulează cu: run calculator_geo.ks
-- ============================================================================

let alegere = dialog_choice(
    "Laborator Geo",
    "Alege o figură plană pentru desen și calcul:",
    [
        "Triunghi Dreptunghic",
        "Dreptunghi",
        "Cerc"
    ]
)

canvas_open("Calculator Interactiv de Geometrie")
canvas_create(108, 64)
geo_axes(54, 32, 10)

let raport = ""

if alegere == 0 then
    -- Triunghi dreptunghic cu catetele 'b' (baza) și 'h' (înălțimea)
    let b = input_num("Cateta orizontală (5..45): ")
    let h = input_num("Cateta verticală (5..28): ")
    let desen_b = math_min(math_max(b, 4), 46)
    let desen_h = math_min(math_max(h, 4), 28)

    geo_triangle(0, 0, desen_b, 0, 0, desen_h)
    geo_point(0, 0, "A")
    geo_point(desen_b, 0, "B")
    geo_point(0, desen_h, "C")

    let ipotenuza = geo_distance(0, desen_h, desen_b, 0)
    let perimetru = b + h + geo_distance(0, h, b, 0)
    let aria = (b * h) / 2
    raport = "Triunghi dreptunghic: catete " + str(b) + " și " + str(h) + ", ipotenuză≈" + str(ipotenuza) + " | Perimetru=" + str(perimetru) + " | Arie=" + str(aria)
elseif alegere == 1 then
    -- Dreptunghi centrat în jurul originii (0, 0)
    let lung = input_num("Lungime (6..80): ")
    let h = input_num("Lățime (6..50): ")
    let desen_lung = math_min(math_max(lung, 4), 88)
    let desen_lat = math_min(math_max(h, 4), 52)

    geo_rect(-(desen_lung / 2), -(desen_lat / 2), desen_lung, desen_lat)
    geo_point(-(desen_lung / 2), -(desen_lat / 2), "A")
    geo_point(-(desen_lung / 2) + desen_lung, -(desen_lat / 2) + desen_lat, "C")

    let perimetru = geo_rect_perim(lung, h)
    let aria = geo_rect_area(lung, h)
    raport = "Dreptunghi (" + str(lung) + " x " + str(h) + ") | Perimetru=" + str(perimetru) + " | Arie=" + str(aria)
else
    -- Cerc cu centrul în (0, 0) și raza 'r'
    let r = input_num("Raza cercului (4..28): ")
    let desen_r = math_min(math_max(r, 3), 28)

    geo_circle(0, 0, desen_r)
    geo_point(0, 0, "O")
    geo_line(0, 0, desen_r, 0)

    let lungime_cerc = (628 * r) / 100
    let aria = (314 * r * r) / 100
    raport = "Cerc (r=" + str(r) + ") | Lungime≈" + str(lungime_cerc) + " | Arie≈" + str(aria)
end

canvas_show()
print(raport)
dialog_msg("Rezultate Geometrie", raport)
```

---

### Proiectul 2: Stele Căzătoare și Constelații

#### Ce vei construi
Observă ce se întâmplă când creezi o pânză **fără** să apelezi `geo_axes`: punctul `(0, 0)` pornește din colțul din stânga-sus al unui cer înstelat (`x` de la `0` la `107`, `y` de la `0` la `63`)!

În `constelatii.ks` îmbinăm:
* **`rand_int`** într-o buclă `for` pentru a presăra **18 stele sclipitoare** pe fundalul nopții.
* **Liste paralele** `stele_x` și `stele_y` cu cele 7 stele celebre din constelația **Carul Mare (*Ursa Mare*)**, unite în ordine cu `geo_line`!
* O **stea căzătoare** strălucitoare (`geo_circle` pentru nucleu + `geo_line` pentru coada luminoasă) pe bolta cerească!

```lua
-- ============================================================================
-- Proiectul 2: Constelația Carul Mare și Stea Căzătoare
-- Salvează ca constelatii.ks și rulează cu: run constelatii.ks
-- ============================================================================

canvas_open("Cerul Nopții - Carul Mare")
canvas_create(108, 64)

-- 1. Presărăm 18 stele aleatoare pe cerul nopții
for s in 1..=18 do
    let rx = rand_int(4, 103)
    let ry = rand_int(4, 59)
    geo_line(rx, ry, rx, ry)
end

-- 2. Coordonatele celor 7 stele din Carul Mare:
--    Alkaid, Mizar, Alioth, Megrez, Phecda, Merak, Dubhe
let stele_x = [14, 28, 40, 52, 55, 76, 79]
let stele_y = [26, 22, 25, 29, 44, 46, 27]
let etichete  = ["1", "2", "3", "4", "5", "6", "7"]

-- Unim stelele constelației în ordine (0->1->2->3->4->5->6) și închidem cupa carului (6->3)!
for i in 0..(len(stele_x) - 1) do
    geo_line(stele_x[i], stele_y[i], stele_x[i + 1], stele_y[i + 1])
end
geo_line(stele_x[6], stele_y[6], stele_x[3], stele_y[3])

for i in 0..len(stele_x) do
    geo_point(stele_x[i], stele_y[i], etichete[i])
end

-- 3. Adăugăm o stea căzătoare în colțul din dreapta-sus!
geo_line(62, 8, 92, 16)
geo_line(66, 10, 92, 16)
geo_circle(93, 16, 2)

canvas_show()
print("Privește sus! Cele 7 stele din Carul Mare strălucesc pe Raspberry Pi-ul tău!")
```

---

### Proiectul 3: Animație cu Mingea Săltăreață

#### Secretul din spatele desenelor animate și al jocurilor video!
Cum reușesc jocurile video să pună personajele și mingile în mișcare, când un ecran știe de fapt să afișeze doar imagini statice?

Desenând rapid o succesiune de **cadre** (*frames*) ușor diferite, făcând o mică pauză de o fracțiune de secundă cu **`sleep_ms(120)`**, apoi desenând cadrul următor! Iată rețeta fizicii din bucla noastră **`while`**:
1. Păstrăm centrul mingii `(mx, my)` și viteza ei `(vx, vy)` — câte unități avansează pe orizontală și pe verticală la fiecare cadru.
2. La fiecare pas al buclei:
   * Curățăm pânza `88 × 44` cu `canvas_create`, desenăm pereții arenei `geo_rect(1, 1, 85, 41)`, desenăm mingea `geo_circle(mx, my, r)` și afișăm cadrul cu `canvas_show()`.
   * Deplasăm mingea: `mx = mx + vx` și `my = my + vy`.
   * **Ciocnirea cu peretele:** Dacă marginea mingii atinge peretele stâng sau drept, îi inversăm sensul orizontal (`vx = -vx`)! Dacă atinge tavanul sau podeaua, îi inversăm sensul vertical (`vy = -vy`)!

```lua
-- ============================================================================
-- Proiectul 3: Animație cu Mingea Săltăreață!
-- Salvează ca minge.ks și rulează cu: run minge.ks  (Apasă Ctrl+C oricând pentru oprire!)
-- ============================================================================

canvas_open("Fizica Mingii Săltărețe")

let latime = 88
let inaltime = 44
let r = 5

-- Poziția mingii (mx, my) și viteza (vx, vy)
let mx = 20
let my = 14
let vx = 5
let vy = 3

let cadru = 0
let total_cadre = 36

while cadru < total_cadre do
    cadru = cadru + 1

    -- 1. Curățăm cadrul, desenăm chenarul arenei și mingea
    canvas_create(latime, inaltime)
    geo_rect(1, 1, latime - 3, inaltime - 3)
    geo_circle(mx, my, r)
    geo_point(mx, my, "")
    canvas_show()

    -- 2. Pauză de 120 milisecunde pentru ca ochiul să perceapă mișcarea lină!
    sleep_ms(120)

    -- 3. Actualizăm poziția
    mx = mx + vx
    my = my + vy

    -- 4. Ricoșeu din pereții Stânga / Dreapta!
    if mx - r <= 2 or mx + r >= latime - 3 then
        vx = -vx
        mx = mx + vx
    end

    -- 5. Ricoșeu din Tavan / Podea!
    if my - r <= 2 or my + r >= inaltime - 3 then
        vy = -vy
        my = my + vy
    end
end

print("Animație încheiată (" + str(total_cadre) + " cadre desenate)! Miau!")
```

---

### Proiectul 4: Datul cu zarul (`zaruri.ks`) — 1 Zar și Probabilitățile cu 2 Zaruri!

#### Partea 1 (Un zar) și Partea a 2-a (Misterul numărului norocos `7`!)

Ai observat vreodată la jocurile de societate precum *Catan* sau *Monopoly* că, atunci când arunci două zaruri, suma **`7`** apare *mult* mai des decât suma **`2`** („doi de unu”) sau suma **`12`** („dublă de șase”)? Oare este `7` un număr fermecat — sau putem descoperi secretul matematic folosind **`rand_int(1, 6)`**?

Hai să construim propriul nostru **Laborator al Zarurilor și Probabilităților** (`zaruri.ks`, deja preinstalat pe cardul SD în `/examples/ro/zaruri.ks`!):

1. **Partea 1 — Aruncarea unui singur zar (`1..6`) cu puncte ASCII (`o`):**  
   Construim funcția reutilizabilă `deseneaza_zar(fata)` care desenează pe ecran o față de zar pe 5 rânduri, cu punctele (`o`) așezate exact ca pe un cub adevărat! La un singur zar, fiecare față `1, 2, 3, 4, 5, 6` are **exact aceeași șansă** ($1$ din $6$).
2. **Partea a 2-a — Aruncarea a 2 zaruri și numărarea sumelor (`2..12`):**  
   Cu `dialog_choice`, alegi să arunci **2 zaruri** de `20` de ori (sau de `60` de ori!) într-o buclă `for`. La fiecare aruncare calculăm `zar1 + zar2`, numărăm aparițiile fiecărei sume în lista `aparitii` (`aparitii[suma] = aparitii[suma] + 1`) și desenăm o diagramă cu bare `#` chiar în terminal!

#### De ce iese suma `7` de șase ori mai des decât `2` sau `12`?

Imaginează-ți că ai în mână **un zar Roșu** și **un zar Turcoaz**. Fiindcă fiecare zar are `6` fețe, există $6 \times 6 = \mathbf{36}$ de perechi la fel de probabile:
* **În câte moduri poți obține suma `2`?** Într-un **singur mod**: `1 + 1`!
* **În câte moduri poți obține suma `12`?** Tot într-un **singur mod**: `6 + 6`!
* **În câte moduri poți obține suma `7`?** Numără-le — există **6 moduri diferite**:  
  `1 + 6`, `2 + 5`, `3 + 4`, `4 + 3`, `5 + 2` și `6 + 1`!

Indiferent ce număr cade pe primul zar, pe al doilea zar există *întotdeauna* o față-pereche care completează suma până la `7`! Astfel, `7` are **6 șanse din 36** (adică 1 din 6 aruncări) — fiind **de șase ori mai probabil** decât `2` sau `12`!

> [!TIP]
> **💡 Știați că? — Generator hardware de hazard în Raspberry Pi!**
> De unde scoate KlastOS numere cu adevărat imprevizibile? Cipul Raspberry Pi conține un **Generator Hardware de Numere Aleatoare (`HRNG`)** care măsoară vibrațiile termice microscopice ale electronilor din siliciu — ca și cum ar arunca milioane de monede microscopice în fiecare secundă!

> [!IMPORTANT]
> **🛟 Plasă de siguranță — De ce nu a ieșit `7` pe locul întâi chiar la fiecare test de 20 de aruncări?**
> Hazardul adevărat are mici fluctuații pe serii scurte! Dacă arunci o monedă de 4 ori, poți prinde ușor de 3 ori „cap” și o dată „pajură”. În `20` de aruncări, sumele vecine `6` sau `8` (care au câte `5` combinații fiecare!) pot uneori să întreacă suma `7`. Încearcă însă varianta cu **`60 de aruncări`** din `zaruri.ks` și vei vedea cum graficul cu bare capătă forma unui munte cu vârful chiar în jurul numerelor `6, 7, 8`!

```lua
-- ============================================================================
-- Proiectul 4: Datul cu zarul — 1 Zar ASCII și Probabilitățile cu 2 Zaruri
-- Salvează ca zaruri.ks și rulează cu: run zaruri.ks  (sau: run /examples/ro/zaruri.ks)
-- ============================================================================

-- Funcție ajutătoare: desenează fața unui zar cu puncte 'o' pentru valorile 1..6
func deseneaza_zar(fata)
    print("  +-------+")
    if fata == 1 then
        print("  |       |")
        print("  |   o   |")
        print("  |       |")
    elseif fata == 2 then
        print("  | o     |")
        print("  |       |")
        print("  |     o |")
    elseif fata == 3 then
        print("  | o     |")
        print("  |   o   |")
        print("  |     o |")
    elseif fata == 4 then
        print("  | o   o |")
        print("  |       |")
        print("  | o   o |")
    elseif fata == 5 then
        print("  | o   o |")
        print("  |   o   |")
        print("  | o   o |")
    else
        print("  | o   o |")
        print("  | o   o |")
        print("  | o   o |")
    end
    print("  +-------+")
end

-- Funcție ajutătoare: construiește o bară orizontală din simboluri '#'
func construieste_bara(n)
    let bara = ""
    for k in 0..n do
        bara = bara + "#"
    end
    return bara
end

-- === PARTEA 1: Aruncăm un singur zar (1..6) ===
print("=== PARTEA 1: Aruncăm 1 zar ===")
let un_zar = rand_int(1, 6)
print("Mochi a aruncat un zar -> a ieșit " + str(un_zar) + "!")
deseneaza_zar(un_zar)
print("")

-- === PARTEA A 2-A: Două zaruri și explorarea probabilităților ===
let mod = dialog_choice(
    "Laboratorul cu Zaruri",
    "La Partea 1 a ieșit " + str(un_zar) + "! Alege experimentul cu 2 zaruri:",
    [
        "Aruncă 2 zaruri o dată (Desenează ambele fețe!)",
        "Aruncă 2 zaruri de 20 de ori (Grafic al sumelor)",
        "Aruncă 2 zaruri de 60 de ori (Muntele lui 7!)"
    ]
)

if mod == 0 then
    let z1 = rand_int(1, 6)
    let z2 = rand_int(1, 6)
    let total = z1 + z2
    print("=== PARTEA A 2-A: Aruncăm 2 zaruri ===")
    print("Zarul #1: " + str(z1))
    deseneaza_zar(z1)
    print("Zarul #2: " + str(z2))
    deseneaza_zar(z2)
    let mesaj = "Zarul 1 (" + str(z1) + ") + Zarul 2 (" + str(z2) + ") = Suma " + str(total) + "!"
    print(mesaj)
    dialog_msg("Rezultat cu 2 Zaruri", mesaj)
else
    let aruncari = 20
    if mod == 2 then
        aruncari = 60
    end

    -- Dulăpioarele 0..12: aparitii[suma] numără de câte ori a ieșit fiecare sumă (2..12)!
    let aparitii = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]

    for r in 1..=aruncari do
        let z1 = rand_int(1, 6)
        let z2 = rand_int(1, 6)
        let suma = z1 + z2
        aparitii[suma] = aparitii[suma] + 1
    end

    print("=== Graficul Sumelor cu 2 Zaruri (" + str(aruncari) + " aruncări) ===")
    let suma_campioana = 2
    for s in 2..=12 do
        let eticheta = str(s)
        if s < 10 then
            eticheta = " " + eticheta
        end
        print("  Suma " + eticheta + " : " + construieste_bara(aparitii[s]) + " (" + str(aparitii[s]) + ")")
        if aparitii[s] > aparitii[suma_campioana] then
            suma_campioana = s
        end
    end

    let raport = "În " + str(aruncari) + " aruncări cu 2 zaruri, Suma " + str(suma_campioana) + " a ieșit cel mai des (" + str(aparitii[suma_campioana]) + " ori), în timp ce Suma 2 a ieșit de " + str(aparitii[2]) + " ori, iar Suma 12 de " + str(aparitii[12]) + " ori!"
    dialog_msg("Rezultate Probabilități", raport)
end
```

---

# Anexă: Fișa Rapidă de Referință KlastScript

> [!TIP]
> **💡 Știați că? — Fișa ta de pilotaj lângă tastatură!**
> Păstrează această pagină la îndemână! Toate scurtăturile din `KlastWM`, comenzile pentru fișiere, cuvintele-cheie, ferestrele de dialog, funcțiile pentru liste și comenzile `geo_*` din **KlastScript v0.1 „Mochi”** sunt rezumate mai jos.

### 1. Scurtături `KlastWM`, Fișiere, Terminal și `KlastEdit`

| Acțiune | Comandă sau Tastă |
| :--- | :--- |
| Schimbă fereastra / Modul Monocle | **`Alt+Tab`** *(fereastra următoare)* &nbsp;•&nbsp; **`Alt+M`** *(ecran complet)* |
| Deschide terminal / Închide fereastra | **`Alt+Enter`** *(terminal)* &nbsp;•&nbsp; **`Alt+Q`** *(închidere fereastră)* |
| Vezi sau creează fișiere și dosare | `ls` &nbsp;•&nbsp; `ls /examples/ro` &nbsp;•&nbsp; `cat fisier.txt` &nbsp;•&nbsp; `mkdir /jocuri` |
| Copiază sau șterge un fișier | `cp a.ks rezerva.ks` &nbsp;•&nbsp; `rm rezerva.ks` |
| Insigna sistemului cu Mochi | `klastfetch` |
| Deschide editorul de cod | `edit programul_meu.ks` |
| Scrie cod în `KlastEdit` | Apasă **`i`** (`-- INSERT --`), scrie codul, apoi **`Esc`** (`-- NORMAL --`) |
| Salvează și închide | Tastează **`:wq`** + **`Enter`** *(sau `:w` salvare, `:q!` ieșire fără salvare, `Tab` bara de sus)* |
| Rulează un program `.ks` | `run programul_meu.ks` *(sau `run --bg programul_meu.ks` în fundal)* |
| Mod interactiv linie cu linie | `repl` *(scrie `exit` pentru a reveni la `klastos>`)* |
| Oprește orice script în execuție | **`Ctrl+C`** |

---

### 2. Sintaxa de bază și operatorii

| Concept | Sintaxă | Explicație |
| :--- | :--- | :--- |
| **Comentariu** | `-- notiță pentru oameni` | Notiță ignorată de calculator |
| **Creare variabilă** | `let age = 11` | Creează variabila `age` |
| **Modificare variabilă** | `age = age + 1` | Modifică valoarea din cutiuță |
| **Tipuri de date** | `42`, `"text"`, `true`/`false`, `[1, 2]`, `null` | `Int`, `String`, `Bool`, `List`, `Null` |
| **Operatori matematici** | `+`, `-`, `*`, `/`, `%` | Adunare, scădere, înmulțire, împărțire întreagă, rest (`%`) |
| **Comparare** | `==`, `!=`, `<`, `>`, `<=`, `>=` | Egal, diferit, mai mic, mai mare, mai mic/egal, mai mare/egal |
| **Operatori logici** | `and`, `or`, `not` | Ambele adevărate (*și*), cel puțin una (*sau*), negare (*nu*) |
| **Decizie (`if`)** | `if c1 then ... elseif c2 then ... else ... end` | Ramificație logică |
| **Bucla `while`** | `while cond do ... end` | Repetă cât timp condiția e adevărată |
| **Bucla `for` (interval)** | `for i in 1..=10 do ... end` | Numără de la `1` la `10` (`0..n` se oprește la `n - 1`) |
| **Bucla `for` (listă)** | `for item in list do ... end` | Parcurge elementele listei |
| **Controlul buclei** | `break` &nbsp;•&nbsp; `continue` | Ieșire anticipată din buclă / Salt la pasul următor |
| **Funcție (`func`)** | `func add(a, b) return a + b end` | Funcție reutilizabilă cu rezultat |

---

### 3. Consolă, Liste, Matematică și Ferestre TUI

| Funcție | Returnează | Ce face |
| :--- | :---: | :--- |
| `print(x)` | `Null` | Afișează un text sau o valoare în terminal |
| `input(prompt)` | `String` | Citește un răspuns text de la tastatură |
| `input_num(prompt)` | `Int` | Citește un număr întreg (reîntreabă la eroare!) |
| `dialog_msg(title, msg)` | `Null` | Fereastră TUI de mesaj cu buton `[ OK ]` |
| `dialog_ask(title, q)` | `String` | Fereastră TUI cu câmp de răspuns text |
| `dialog_choice(t, q, list)` | `Int` | Meniu cu săgeți; returnează indexul `0..len-1` |
| `str(val)` / `int(val)` | `String`/`Int` | Transformă în text / număr întreg |
| `len(x)` | `Int` | Numărul de elemente din listă sau litere din text |
| `push(list, item)` | `List` | Returnează lista cu `item` adăugat la final |
| `rand_int(min, max)` | `Int` | Număr aleatoriu între `min` și `max` (inclusiv) |
| `math_abs(n)` / `math_sqrt(n)` | `Int` | Modulul $|n|$ / Rădăcina pătrată întreagă $\lfloor\sqrt{n}\rfloor$ |
| `math_min(a, b)` / `math_max(a, b)` | `Int` | Minimul / Maximul dintre două numere |
| `sleep_ms(ms)` | `Null` | Pauză cooperativă de `ms` milisecunde (`1000` = 1s) |

---

### 4. Geometrie Plană și Pânză (`canvas_*` & `geo_*`)

| Funcție | Ce face |
| :--- | :--- |
| `canvas_create(w, h)` | Creează și curăță pânza TUI de `w × h` sub-pixeli (`16..240 × 16..160`) |
| `canvas_mode("braille")` | Alege modul fin Braille `2×4` (sau `"ascii"` cu `# * . - | +`) |
| `canvas_open(title)` | Deschide o fereastră grafică paralelă în `KlastWM` |
| `canvas_show()` | Afișează desenul geometric pe ecran |
| `geo_axes(ox, oy, step)` | Trasează axele `xOy` cu originea în `(ox, oy)` și gradații |
| `geo_point(x, y, label)` | Marchează punctul `(x, y)` cu eticheta sa (`"A"`, `"B"`) |
| `geo_line(x1, y1, x2, y2)` | Desenează segmentul dintre `(x1, y1)` și `(x2, y2)` |
| `geo_triangle(x1,y1, x2,y2, x3,y3)` | Desenează triunghiul determinat de cele trei vârfuri |
| `geo_rect(x, y, w, h)` | Desenează dreptunghiul `w × h` pornind din `(x, y)` |
| `geo_circle(cx, cy, r)` | Desenează cercul cu centrul `(cx, cy)` și raza `r` |
| `geo_distance(x1, y1, x2, y2)` | Calculează distanța dintre două puncte (Pitagora) |
| `geo_triangle_area(x1,y1, x2,y2, x3,y3)` | Calculează aria triunghiului $\triangle ABC$ |
| `geo_rect_area(w, h)` / `geo_rect_perim(w, h)` | Calculează aria ($w \cdot h$) / perimetrul ($2(w+h)$) dreptunghiului |

*(Avanpremieră Hardware: Ești gata să conectezi LED-uri și butoane reale la Raspberry Pi? KlastScript include și `gpio_mode(pin, "OUTPUT")`, `gpio_write(pin, 1)` și `gpio_read(pin)` — încearcă `run /examples/ro/led_intermitent.ks`!)*
