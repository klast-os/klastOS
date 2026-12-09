<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/art/mochi_hero_banner.jpg">
  <source media="(prefers-color-scheme: light)" srcset="../assets/art/mochi_hero_banner_light.jpg">
  <img src="../assets/art/mochi_hero_banner_light.jpg" alt="Discovering Programming with KlastScript & Mochi — Part 3" width="100%">
</picture>

# Discovering Programming with KlastScript & Mochi
## *Descoperă Programarea cu KlastScript și Mochi*

**Part 3: Visual Mathematics & Plane Geometry (`geo_*` Canvas)**  
**Partea a 3-a: Matematică Vizuală și Geometrie Plană (Pânza `geo_*`)**

*An Illustrated Bilingual Guide for Young Explorers (Ages 9–14) • Ghid ilustrat bilingv pentru tineri exploratori (9–14 ani)*

[**⬅️ Part 1: Stories & Basics**](01_story_and_basics.md) &nbsp;•&nbsp; [**⬅️ Part 2: Logic, Functions & Lists**](02_logic_functions_lists.md)

</div>

---

<table>
<tr>
<td width="50%" valign="top">

### 🇬🇧 When Numbers Turn into Pictures!

Have you ever sat in math class looking at formulas like $a^2 + b^2 = c^2$ or $P = 2 \times (L + l)$ on a blackboard and wished you could **see them come alive**?

Here is a wonderful secret: **every video game world, animated movie, star chart, and architectural blueprint is built out of plane geometry!** When you know how to code, coordinates `(x, y)` stop being dry numbers on homework paper—they become glowing stars, triangles, radar rings, and bouncing animations that *you* command.

In **Part 3**, Mochi opens the doors to KlastScript's built-in **`geo_*` Geometry Lab**, followed by a handy **1-Page Quick Reference Cheat Sheet** you can keep beside your keyboard whenever you invent new programs!

</td>
<td width="50%" valign="top">

### 🇷🇴 Când numerele se transformă în desene!

Ți s-a întâmplat vreodată la ora de matematică să privești formule precum $a^2 + b^2 = c^2$ sau $P = 2 \times (L + l)$ scrise pe tablă și să îți dorești **să le vezi prinzând viață** în fața ochilor?

Iată un secret minunat: **fiecare joc video, film de animație, hartă a stelelor sau plan de arhitect este construit din geometrie plană!** Când știi să programezi, coordonatele `(x, y)` nu mai sunt doar exerciții pe caiet — ele devin stele strălucitoare, triunghiuri, cercuri concentrice și animații în mișcare pe care *tu* le controlezi.

În **Partea a 3-a**, Mochi îți deschide ușile **Laboratorului de Geometrie `geo_*`** din KlastScript, urmat la final de o **Fișă Rapidă de Referință (Cheat Sheet)** pe care o poți păstra lângă tastatură ori de câte ori inventezi programe noi!

</td>
</tr>
</table>

### 📖 Contents / Cuprins

1. [**Chapter 8:** The Coordinate Plane — Treasure Hunting with `(X, Y)` *(Capitolul 8: Planul de coordonate — Vânătoare de comori cu `(X, Y)`)*](#chapter-8)
   - [Lesson 8.1: Descartes' Fly & Treasure-Map Coordinates *(Lecția 8.1: Musca lui Descartes și harta cu coordonate)*](#lesson-8-1)
   - [Lesson 8.2: High-Resolution Braille Canvas, `geo_axes`, and `geo_point` *(Lecția 8.2: Pânza Braille, `geo_axes` și `geo_point`)*](#lesson-8-2)
2. [**Chapter 9:** Drawing & Measuring Plane Shapes *(Capitolul 9: Desenarea și măsurarea figurilor geometrice plane)*](#chapter-9)
   - [Lesson 9.1: Segments & Triangles (`geo_line`, `geo_triangle`, `geo_distance`, `geo_triangle_area`) *(Lecția 9.1: Segmente și triunghiuri)*](#lesson-9-1)
   - [Lesson 9.2: Squares, Rectangles, Circles & Loop Patterns (`geo_rect`, `geo_circle`) *(Lecția 9.2: Pătrate, dreptunghiuri, cercuri și modele cu bucle)*](#lesson-9-2)
3. [**Chapter 10:** Visual Math Lab — 3 Fun Projects to Build *(Capitolul 10: Laboratorul Vizual de Matematică — 3 Proiecte Practice)*](#chapter-10)
   - [Project 1: Interactive Geometry Calculator *(Proiectul 1: Calculatorul Interactiv de Geometrie)*](#project-1)
   - [Project 2: Shooting Stars & Night-Sky Constellations *(Proiectul 2: Stele Căzătoare și Constelații pe Cerul Nopții)*](#project-2)
   - [Project 3: Bouncing Ball Animation *(Proiectul 3: Animație cu Mingea Săltăreață)*](#project-3)
4. [**Appendix:** KlastScript Quick Reference Cheat Sheet (EN / RO) *(Anexă: Fișa Rapidă de Referință KlastScript)*](#appendix-cheatsheet)

---

<a id="chapter-8"></a>

# Chapter 8: The Coordinate Plane — Treasure Hunting with `(X, Y)`
## *Capitolul 8: Planul de coordonate — Vânătoare de comori cu `(X, Y)`*

<div align="center">
  <img src="../assets/manual/ch8_treasure_axes.jpg" alt="Mochi holding a magnifying glass over a treasure-map coordinate grid with X and Y axes, origin (0,0), and glowing points A, B, C" width="90%">
  <p><em>Mochi's Treasure-Map Coordinate Grid: start at the Origin <code>(0, 0)</code>, walk horizontally along <code>X</code>, then walk vertically along <code>Y</code>! • Harta cu coordonate a lui Mochi: pornești din Originea <code>(0, 0)</code>, mergi pe orizontală pe axa <code>X</code>, apoi pe verticală pe axa <code>Y</code>!</em></p>
</div>

<a id="lesson-8-1"></a>

### Lesson 8.1: Descartes' Fly & Treasure-Map Coordinates / *Lecția 8.1: Musca lui Descartes și harta cu coordonate*

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 English

Almost 400 years ago, French mathematician **René Descartes** was resting in bed watching a small fly land on different tiles of his bedroom ceiling. He wondered: *How could I tell a friend the exact spot where that fly landed using only numbers?*

Suddenly, he had a brilliant idea! If you pick one starting point called the **Origin `(0, 0)`** and draw two perpendicular rulers through it, you can describe **any point on a flat surface with a pair of numbers `(x, y)`**:

1. **`x` (Horizontal / Left–Right):** How many steps to walk sideways from `0`.
   * **Positive `+x`** walks **Right** (East).
   * **Negative `-x`** walks **Left** (West).
2. **`y` (Vertical / Up–Down):** How many steps to climb up or down from `0`.
   * **Positive `+y`** climbs **Up** (North).
   * **Negative `-y`** goes **Down** (South).

In honor of René Descartes, mathematicians all over the world call this grid the **Cartesian Coordinate Plane**!

> **🐾 Mochi's Elevator Rule:** Always read `(x, y)` in alphabetical order—**walk down the hallway (`X`) first, then ride the elevator (`Y`) up or down!**

</td>
<td width="50%" valign="top">

#### 🇷🇴 Română

Acum aproape 400 de ani, matematicianul francez **René Descartes** stătea întins în pat și urmărea cu privirea o muscă ce se așeza în diferite locuri pe tavanul camerei. El s-a întrebat: *Cum i-aș putea explica unui prieten locul exact în care s-a oprit musca, folosind doar numere?*

Deodată, i-a venit o idee genială! Dacă alegi un punct central de plecare numit **Originea `(0, 0)`** și trasezi prin el două rigle perpendiculare, poți indica **orice punct de pe o suprafață plană printr-o pereche de numere `(x, y)`**:

1. **`x` (Orizontal / Stânga–Dreapta — Abscisa):** Câți pași mergi în lateral față de `0`.
   * **`+x` pozitiv** merge spre **Dreapta** (Est).
   * **`-x` negativ** merge spre **Stânga** (Vest).
2. **`y` (Vertical / Sus–Jos — Ordonata):** Câți pași urci sau cobori față de `0`.
   * **`+y` pozitiv** urcă în **Sus** (Nord).
   * **`-y` negativ** coboară în **Jos** (Sud).

În cinstea lui René Descartes, acest sistem de axe `xOy` se numește în toată lumea **Planul Cartezian de Coordonate**!

> **🐾 Regula Liftului a lui Mochi:** Citește mereu `(x, y)` în ordine alfabetică — **mai întâi mergi pe coridor (`X`), apoi urci sau cobori cu liftul (`Y`)!**

</td>
</tr>
</table>

---

<a id="lesson-8-2"></a>

### Lesson 8.2: High-Resolution Braille Canvas, `geo_axes`, and `geo_point`
### *Lecția 8.2: Pânza de înaltă rezoluție Braille, `geo_axes` și `geo_point`*

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 How KlastOS Draws Crisp Geometry in the Terminal

Wait—how can a text terminal draw smooth diagonal lines and round circles?!

KlastOS uses a clever engineering trick: every single character box on your screen (`8 × 16` pixels) can display a **Unicode Braille pattern** made of **`2 × 4` tiny dots** (`8` independent sub-pixels per character!). So when you create a **`108 × 64`** canvas, it fits neatly inside `54` columns by `16` rows of text while giving your drawings **6,912 sharp, square sub-pixels**!

*(Bonus: If you also call `canvas_open("My Drawing")`, KlastOS's `KlastWM` window manager opens a graphical pixel-mode geometry window right beside your terminal!)*

Here are the **4 core commands** to set up your treasure map:
1. **`canvas_create(width, height)`** — prepares a clean drawing sheet (e.g., `canvas_create(108, 64)`).
2. **`geo_axes(origin_x, origin_y, step)`** — places `(0, 0)` at `(origin_x, origin_y)` (for a `108 × 64` canvas, `(54, 32)` puts `(0, 0)` dead-center!), draws the `X` and `Y` axes with tick marks every `step` units, and activates school-math coordinates (`+X` right, `+Y` up!).
3. **`geo_point(x, y, label)`** — plots a bold point at `(x, y)` and writes its name (`"A"`, `"B"`, `"C"`).
4. **`canvas_show()`** — prints the framed canvas onto your screen!

</td>
<td width="50%" valign="top">

#### 🇷🇴 Cum desenează KlastOS geometrie fină chiar în terminal

Stai puțin — cum poate o fereastră de terminal text să deseneze linii oblice netede și cercuri rotunde?!

KlastOS folosește un truc ingenios: fiecare căsuță de literă de pe ecran (`8 × 16` pixeli) poate afișa un **simbol Unicode Braille** alcătuit dintr-o grilă de **`2 × 4` puncte fine** (`8` sub-pixeli independenți în fiecare caracter!). Astfel, o pânză de **`108 × 64`** ocupă doar `54` de coloane pe `16` rânduri în terminal, dar îți oferă **6.912 sub-pixeli pătrați** de o claritate excelentă!

*(Bonus: Dacă adaugi și `canvas_open("Desenul Meu")`, managerul de ferestre `KlastWM` deschide în paralel și o fereastră grafică vectorială chiar lângă terminal!)*

Iată **cele 4 comenzi de bază** pentru harta ta de coordonate:
1. **`canvas_create(latime, inaltime)`** — pregătește o foaie curată de desen (de ex. `canvas_create(108, 64)`).
2. **`geo_axes(origine_x, origine_y, pas)`** — așază originea `(0, 0)` la `(54, 32)` (exact în mijlocul pânzei `108 × 64`!), trasează axele `X` și `Y` cu gradații din `pas` în `pas` și activează coordonatele ca la matematică (`+X` la dreapta, `+Y` în sus!).
3. **`geo_point(x, y, eticheta)`** — marchează punctul `(x, y)` și scrie lângă el litera (`"A"`, `"B"`, `"C"`).
4. **`canvas_show()`** — afișează pânza înrămată pe ecran!

</td>
</tr>
</table>

```lua
-- Lesson 8.2: Mochi's Coordinate Treasure Hunt / Vânătoarea de Comori (X, Y)
-- Save as comori_xy.ks and run with: run comori_xy.ks

-- 1. Create a 108x64 sub-pixel canvas and center (0, 0) at (54, 32) with ticks every 10 units
-- 1. Creăm o pânză 108x64 și plasăm originea (0, 0) în centru la (54, 32), cu gradații din 10 în 10
canvas_create(108, 64)
geo_axes(54, 32, 10)

-- 2. Plot three treasure stars matching Mochi's parchment map!
-- 2. Marcăm cele trei puncte ale comorii, exact ca pe harta lui Mochi!
geo_point(-30, -10, "A")
geo_point(10, 0, "B")
geo_point(30, 15, "C")

-- 3. Draw the trail connecting A -> B -> C and show the canvas!
-- 3. Unim traseul A -> B -> C și afișăm desenul!
geo_line(-30, -10, 10, 0)
geo_line(10, 0, 30, 15)
canvas_show()

let dist_ab = geo_distance(-30, -10, 10, 0)
let dist_bc = geo_distance(10, 0, 30, 15)
print("Trail A -> B: " + str(dist_ab) + " steps | Trail B -> C: " + str(dist_bc) + " steps!")
```

---

<a id="chapter-9"></a>

# Chapter 9: Drawing & Measuring Plane Shapes
## *Capitolul 9: Desenarea și măsurarea figurilor geometrice plane*

<div align="center">
  <img src="../assets/manual/ch9_shapes_compass.jpg" alt="Mochi behind a workbench with glowing geometric models of a 90-degree right triangle, a gridded rectangle, and concentric circles" width="90%">
  <p><em>Plane Geometry on Mochi's Workbench: triangles, rectangles, and concentric circles • Geometrie plană pe bancul de lucru al lui Mochi: triunghiuri, dreptunghiuri și cercuri concentrice</em></p>
</div>

<a id="lesson-9-1"></a>

### Lesson 9.1: Segments & Triangles (`geo_line`, `geo_triangle`, `geo_distance`, `geo_triangle_area`)
### *Lecția 9.1: Segmente și triunghiuri (`geo_line`, `geo_triangle`, `geo_distance`, `geo_triangle_area`)*

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 English

Once you can plot points, you can build every polygon in geometry!

##### 📏 Line Segments & Pythagoras' Distance
* **`geo_line(x1, y1, x2, y2)`** connects two points with a razor-sharp straight segment (using a famous algorithm invented by Jack Bresenham in 1962 that uses *only* whole-number addition and subtraction!).
* **`geo_distance(x1, y1, x2, y2)`** measures the exact rounded length between two points using the **Pythagorean Theorem**:
  $$d = \sqrt{(x_2 - x_1)^2 + (y_2 - y_1)^2}$$

##### 📐 Exploring Famous Triangles with `geo_triangle`
Calling **`geo_triangle(ax, ay, bx, by, cx, cy)`** connects vertices `A`, `B`, and `C` into $\triangle ABC$:
* **Perimeter (*Perimetrul*):** Add the three side lengths (`ab + bc + ca`)—imagine walking all the way around the outer fence of the triangle!
* **Area (*Aria*):** Call **`geo_triangle_area(ax, ay, bx, by, cx, cy)`** to count how many $1 \times 1$ unit squares fit inside $\triangle ABC$!

Try testing two famous triangles from school geometry:
1. **The `30-40-50` Right Triangle** (`A(0, 0)`, `B(40, 0)`, `C(0, 30)`): A $90^\circ$ corner sits at `A`. Notice how $30^2 + 40^2 = 900 + 1600 = 2500 = 50^2$, so `geo_distance(40, 0, 0, 30)` returns **`50`**, Perimeter $= 120$, and Area $= \frac{40 \times 30}{2} = \mathbf{600}$!
2. **A Symmetric Near-Equilateral Triangle** (`A(-20, -15)`, `B(20, -15)`, `C(0, 20)`): All three sides measure **`40`** units in `geo_distance`! *(Cool math secret: on a whole-number square grid, no triangle can have 100% irrational $\sqrt{3}$ coordinates, yet `(-20,-15), (20,-15), (0,20)` comes within 0.3% of a perfect equilateral triangle!)*

</td>
<td width="50%" valign="top">

#### 🇷🇴 Română

Odată ce știi să așezi puncte în plan, poți construi orice figură geometrică!

##### 📏 Segmente de dreaptă și distanța lui Pitagora
* **`geo_line(x1, y1, x2, y2)`** unește două puncte printr-un segment perfect drept (folosind celebrul algoritm inventat de Jack Bresenham în 1962, care desenează drepte rapide folosind *doar* adunări și scăderi cu numere întregi!).
* **`geo_distance(x1, y1, x2, y2)`** măsoară lungimea segmentului dintre două puncte cu ajutorul **Teoremei lui Pitagora**:
  $$d = \sqrt{(x_2 - x_1)^2 + (y_2 - y_1)^2}$$

##### 📐 Explorarea triunghiurilor cu `geo_triangle`
Comanda **`geo_triangle(ax, ay, bx, by, cx, cy)`** unește vârfurile `A`, `B` și `C` pentru a forma $\triangle ABC$:
* **Perimetrul:** Suma lungimilor celor trei laturi (`ab + bc + ca`) — lungimea gardului care înconjoară triunghiul!
* **Aria:** Funcția **`geo_triangle_area(ax, ay, bx, by, cx, cy)`** calculează automat câte pătrățele cu latura `1` încap în interiorul $\triangle ABC$!

Hai să verificăm pe ecran două triunghiuri celebre de la ora de geometrie:
1. **Triunghiul dreptunghic `30-40-50`** (`A(0, 0)`, `B(40, 0)`, `C(0, 30)`): Unghiul drept ($90^\circ$) se află în `A`. Observă cum $30^2 + 40^2 = 900 + 1600 = 2500 = 50^2$, deci ipotenuza `geo_distance(40, 0, 0, 30)` este exact **`50`**, Perimetrul $= 120$, iar Aria $= \frac{40 \times 30}{2} = \mathbf{600}$!
2. **Triunghiul aproape echilateral pe grilă întreagă** (`A(-20, -15)`, `B(20, -15)`, `C(0, 20)`): Toate cele trei laturi măsoară **`40`** de unități prin `geo_distance`! *(Curiozitate matematică: fiindcă $\sqrt{3}$ este număr irațional, pe o rețea de coordonate întregi un triunghi echilateral se aproximează cu o precizie de 99,7% prin aceste vârfuri!)*

</td>
</tr>
</table>

<table>
<tr>
<td width="50%" align="center" valign="top">

<img src="../assets/screenshots/geo_braille_and_pixel_window.png" alt="KlastOS rendering Triangle ABC simultaneously on the Braille TUI canvas and KlastWM graphical window" width="100%">

*`/examples/en/geometry.ks` rendering $\triangle ABC$ on both the `108×64` Braille TUI canvas (left) and the `KlastWM` vector window (right)*

</td>
<td width="50%" align="center" valign="top">

<img src="../assets/screenshots/geo_dialog_and_window.png" alt="KlastOS displaying computed side lengths, perimeter, and area of Triangle ABC in a TUI dialog card" width="100%">

*Side lengths $|AB|, |BC|, |CA|$, Perimeter, and Area summarized automatically inside a `dialog_msg` card*

</td>
</tr>
</table>

```lua
-- Lesson 9.1: Pythagoras' 30-40-50 Right Triangle Proof on Screen!
-- Save as pitagora.ks and run with: run pitagora.ks (or try: run /examples/en/geometry.ks | run /examples/ro/geometrie.ks)

canvas_open("Right Triangle 30-40-50")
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
-- Tiny 5x5 corner square at A(0,0) marking the 90-degree right angle!
geo_rect(0, 0, 5, 5)
canvas_show()

let ab = geo_distance(ax, ay, bx, by)
let ca = geo_distance(cx, cy, ax, ay)
let bc = geo_distance(bx, by, cx, cy)
let perim = ab + bc + ca
let area = geo_triangle_area(ax, ay, bx, by, cx, cy)

print("Sides / Laturi: |AB|=" + str(ab) + ", |CA|=" + str(ca) + ", Hypotenuse |BC|=" + str(bc))
print("Check Pythagoras: " + str(ab * ab) + " + " + str(ca * ca) + " = " + str(bc * bc) + "!")
print("Perimeter = " + str(perim) + " | Area = " + str(area) + " square units")
```

---

<a id="lesson-9-2"></a>

### Lesson 9.2: Squares, Rectangles, Circles & Loop Patterns (`geo_rect`, `geo_circle`)
### *Lecția 9.2: Pătrate, dreptunghiuri, cercuri și modele cu bucle (`geo_rect`, `geo_circle`)*

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 English

Let's add rectangles, squares, and circles to our artist's toolbox:

* **`geo_rect(x, y, width, height)`** — draws a rectangle starting at corner `(x, y)` that stretches `width` units across and `height` units tall.
  * When `width == height` (for example, `geo_rect(-16, -16, 32, 32)`), you get a crisp **Square** centered right around `(0, 0)`!
  * **`geo_rect_perim(width, height)`** computes $2 \times (\text{width} + \text{height})$.
  * **`geo_rect_area(width, height)`** computes $\text{width} \times \text{height}$.
* **`geo_circle(cx, cy, radius)`** — draws a smooth circle centered at `(cx, cy)` where every point on the rim sits `radius` units away from the center!

##### 🌀 Geometry + `for` Loops = Mathematical Art!
Remember `for` loops from [**Part 2**](02_logic_functions_lists.md)? Watch what happens when you draw **five concentric circles** (circles sharing the same center `(0, 0)` with growing radii `5, 10, 15, 20, 25`) inside a framing square!

</td>
<td width="50%" valign="top">

#### 🇷🇴 Română

Hai să adăugăm în trusa noastră dreptunghiurile, pătratele și cercurile:

* **`geo_rect(x, y, latime, inaltime)`** — desenează un dreptunghi pornind din colțul `(x, y)`, cu deschiderea `latime` pe orizontală și `inaltime` pe verticală.
  * Când `latime == inaltime` (de exemplu `geo_rect(-16, -16, 32, 32)`), obții un **Pătrat** perfect centrat în jurul originii `(0, 0)`!
  * **`geo_rect_perim(latime, inaltime)`** calculează $2 \times (\text{latime} + \text{inaltime})$.
  * **`geo_rect_area(latime, inaltime)`** calculează $\text{latime} \times \text{inaltime}$.
* **`geo_circle(cx, cy, raza)`** — desenează un cerc cu centrul în `(cx, cy)`, unde fiecare punct de pe contur se află la distanța `raza` față de centru!

##### 🌀 Geometrie + Bucle `for` = Artă Matematică!
Îți amintești bucla `for` din [**Partea a 2-a**](02_logic_functions_lists.md)? Privește cât de spectaculos arată **cinci cercuri concentrice** (cercuri cu același centru `(0, 0)` și raze crescătoare `5, 10, 15, 20, 25`) încadrate într-un pătrat!

</td>
</tr>
</table>

```lua
-- Lesson 9.2: Concentric Radar Rings & Framing Square! / Cercuri Concentrice în Pătrat!
-- Save as radar.ks and run with: run radar.ks

canvas_open("Concentric Geometry Art")
canvas_create(108, 64)
geo_axes(54, 32, 10)

-- Draw 5 concentric circles with radii 5, 10, 15, 20, 25 using a single 'for' loop!
for step in 1..=5 do
    let r = step * 5
    geo_circle(0, 0, r)
end

-- Enclose the largest circle (r = 25) inside a 50x50 square (-25..+25)!
geo_rect(-25, -25, 50, 50)
geo_point(0, 0, "O")
canvas_show()

print("Outer square perimeter: " + str(geo_rect_perim(50, 50)) + " | Area: " + str(geo_rect_area(50, 50)))
```

---

<a id="chapter-10"></a>

# Chapter 10: Visual Math Lab — 3 Fun Projects to Build
## *Capitolul 10: Laboratorul Vizual de Matematică — 3 Proiecte Practice*

<a id="project-1"></a>

### 📐 Project 1: Interactive Geometry Calculator / *Proiectul 1: Calculatorul Interactiv de Geometrie*

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 What You Will Build
Let's build a real interactive **Geometry Homework Helper** (`calculator_geo.ks`)!
1. Uses `dialog_choice` to let you choose **Right Triangle**, **Rectangle**, or **Circle**.
2. Asks for the dimensions with `input_num(...)` (using `math_min` / `math_max` to make sure giant numbers stay cleanly visible inside our `108 × 64` canvas!).
3. Draws your exact shape **to scale** on the Cartesian coordinate axes (`geo_axes`) AND pops up a `dialog_msg` card with its **Perimeter (or Circumference)** and **Area**!

*(Math Note for Circles: Since KlastScript works with fast whole numbers, we use $\pi \approx \frac{314}{100}$ — so Circumference $2\pi r \approx (628 \times r) / 100$ and Area $\pi r^2 \approx (314 \times r \times r) / 100$!)*

</td>
<td width="50%" valign="top">

#### 🇷🇴 Ce vei construi
Hai să construim un adevărat **Asistent Interactiv pentru Geometrie** (`calculator_geo.ks`)!
1. Folosește `dialog_choice` ca să alegi între **Triunghi Dreptunghic**, **Dreptunghi** sau **Cerc**.
2. Îți cere dimensiunile cu `input_num(...)` (folosind `math_min` / `math_max` astfel încât desenul la scară să încapă mereu impecabil pe pânza `108 × 64`!).
3. Desenează figura aleasă **la scară** pe axele carteziene (`geo_axes`) ȘI afișează într-o fereastră `dialog_msg` **Perimetrul (sau Lungimea cercului)** și **Aria**!

*(Truc matematic pentru Cerc: Fiindcă lucrăm cu numere întregi rapide, folosim $\pi \approx \frac{314}{100}$ — astfel Lungimea cercului $2\pi r \approx (628 \times r) / 100$, iar Aria $\pi r^2 \approx (314 \times r \times r) / 100$!)*

</td>
</tr>
</table>

```lua
-- ============================================================================
-- Project 1: Interactive Geometry Calculator / Calculatorul de Geometrie
-- Save as calculator_geo.ks and run with: run calculator_geo.ks
-- ============================================================================

let choice = dialog_choice(
    "Geometry Lab / Laborator Geo",
    "Choose a plane shape to draw & measure / Alege o figură:",
    [
        "Right Triangle / Triunghi Dreptunghic",
        "Rectangle / Dreptunghi",
        "Circle / Cerc"
    ]
)

canvas_open("Interactive Geometry Calculator")
canvas_create(108, 64)
geo_axes(54, 32, 10)

let report = ""

if choice == 0 then
    -- Right Triangle with legs 'b' (base) and 'h' (height)
    let b = input_num("Base length (5..45) / Cateta orizontală (5..45): ")
    let h = input_num("Height (5..28) / Cateta verticală (5..28): ")
    let draw_b = math_min(math_max(b, 4), 46)
    let draw_h = math_min(math_max(h, 4), 28)

    geo_triangle(0, 0, draw_b, 0, 0, draw_h)
    geo_point(0, 0, "A")
    geo_point(draw_b, 0, "B")
    geo_point(0, draw_h, "C")

    let hyp = geo_distance(0, draw_h, draw_b, 0)
    let perim = b + h + geo_distance(0, h, b, 0)
    let area = (b * h) / 2
    report = "Right Triangle: base=" + str(b) + ", height=" + str(h) + ", hyp≈" + str(hyp) + " | Perimeter=" + str(perim) + " | Area=" + str(area)
elseif choice == 1 then
    -- Rectangle centered around the origin (0, 0)
    let w = input_num("Width (6..80) / Lungime (6..80): ")
    let h = input_num("Height (6..50) / Lățime (6..50): ")
    let dw = math_min(math_max(w, 4), 88)
    let dh = math_min(math_max(h, 4), 52)

    geo_rect(-(dw / 2), -(dh / 2), dw, dh)
    geo_point(-(dw / 2), -(dh / 2), "A")
    geo_point(-(dw / 2) + dw, -(dh / 2) + dh, "C")

    let perim = geo_rect_perim(w, h)
    let area = geo_rect_area(w, h)
    report = "Rectangle (" + str(w) + " x " + str(h) + ") | Perimeter=" + str(perim) + " | Area=" + str(area)
else
    -- Circle centered at (0, 0) with radius 'r'
    let r = input_num("Radius (4..28) / Raza cercului (4..28): ")
    let dr = math_min(math_max(r, 3), 28)

    geo_circle(0, 0, dr)
    geo_point(0, 0, "O")
    geo_line(0, 0, dr, 0)

    let circum = (628 * r) / 100
    let area = (314 * r * r) / 100
    report = "Circle (r=" + str(r) + ") | Circumference≈" + str(circum) + " | Area≈" + str(area)
end

canvas_show()
print(report)
dialog_msg("Geometry Results / Rezultate", report)
```

---

<a id="project-2"></a>

### 🌠 Project 2: Shooting Stars & Night-Sky Constellations / *Proiectul 2: Stele Căzătoare și Constelații*

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 What You Will Build
Notice what happens when you create a canvas **without** calling `geo_axes`: `(0, 0)` starts cleanly at the top-left corner of a dark starry sky (`x` from `0` to `107`, `y` from `0` to `63`)!

In `constelatii.ks`, we combine:
* **`rand_int`** inside a `for` loop to scatter **18 twinkling background stars** across the sky.
* **Parallel Lists** `star_x` and `star_y` holding the 7 real stars of the **Big Dipper (*Ursa Major / Carul Mare*)**, connected in order with `geo_line`!
* A blazing **shooting star** (`geo_circle` head + `geo_line` tail) streaking across the upper sky!

</td>
<td width="50%" valign="top">

#### 🇷🇴 Ce vei construi
Observă ce se întâmplă când creezi o pânză **fără** să apelezi `geo_axes`: punctul `(0, 0)` pornește din colțul din stânga-sus al unui cer înstelat (`x` de la `0` la `107`, `y` de la `0` la `63`)!

În `constelatii.ks` îmbinăm:
* **`rand_int`** într-o buclă `for` pentru a presăra **18 stele sclipitoare** pe fundalul nopții.
* **Liste paralele** `star_x` și `star_y` cu cele 7 stele celebre din constelația **Carul Mare (*Ursa Mare*)**, unite în ordine cu `geo_line`!
* O **stea căzătoare** strălucitoare (`geo_circle` pentru nucleu + `geo_line` pentru coada luminoasă) pe bolta cerească!

</td>
</tr>
</table>

```lua
-- ============================================================================
-- Project 2: Night-Sky Constellation & Shooting Star / Constelația Carul Mare
-- Save as constelatii.ks and run with: run constelatii.ks
-- ============================================================================

canvas_open("Night Sky - Carul Mare / Big Dipper")
canvas_create(108, 64)

-- 1. Scatter 18 random twinkling background stars across the sky
-- 1. Presărăm 18 stele aleatoare pe cerul nopții
for s in 1..=18 do
    let rx = rand_int(4, 103)
    let ry = rand_int(4, 59)
    geo_line(rx, ry, rx, ry)
end

-- 2. Coordinates of the 7 stars of the Big Dipper / Cele 7 stele din Carul Mare:
--    Alkaid, Mizar, Alioth, Megrez, Phecda, Merak, Dubhe
let star_x = [14, 28, 40, 52, 55, 76, 79]
let star_y = [26, 22, 25, 29, 44, 46, 27]
let names  = ["1", "2", "3", "4", "5", "6", "7"]

-- Connect the constellation stars in order (0->1->2->3->4->5->6) plus closing the Dipper bowl (6->3)!
for i in 0..(len(star_x) - 1) do
    geo_line(star_x[i], star_y[i], star_x[i + 1], star_y[i + 1])
end
geo_line(star_x[6], star_y[6], star_x[3], star_y[3])

for i in 0..len(star_x) do
    geo_point(star_x[i], star_y[i], names[i])
end

-- 3. Add a Shooting Star streaking across the top-right sky!
-- 3. Adăugăm o stea căzătoare în colțul din dreapta-sus!
geo_line(62, 8, 92, 16)
geo_line(66, 10, 92, 16)
geo_circle(93, 16, 2)

canvas_show()
print("Look up! The 7 stars of the Big Dipper / Carul Mare are shining on your Raspberry Pi!")
```

---

<a id="project-3"></a>

### 🏀 Project 3: Bouncing Ball Animation / *Proiectul 3: Animație cu Mingea Săltăreață*

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 The Secret Behind Every Cartoon & Video Game!
How do video games make characters run and balls bounce when a screen can only show still pictures?

By drawing a sequence of slightly different **frames**, pausing for a fraction of a second with **`sleep_ms(120)`**, and drawing the next frame! Here is our physics recipe inside a **`while`** loop:
1. Keep track of the ball's center `(bx, by)` and its speed `(vx, vy)` — how many units it moves horizontally and vertically each frame.
2. On every frame:
   * Create a fresh `88 × 44` canvas, draw the outer arena wall `geo_rect(1, 1, 85, 41)`, draw the ball `geo_circle(bx, by, r)`, and call `canvas_show()`.
   * Move the ball: `bx = bx + vx` and `by = by + vy`.
   * **Wall Collision Check:** If the ball's edge reaches the left/right wall, flip its horizontal direction (`vx = -vx`)! If it reaches the top/bottom wall, flip its vertical direction (`vy = -vy`)!

</td>
<td width="50%" valign="top">

#### 🇷🇴 Secretul din spatele desenelor animate și al jocurilor video!
Cum reușesc jocurile video să pună personajele și mingile în mișcare, când un ecran știe de fapt să afișeze doar imagini statice?

Desenând rapid o succesiune de **cadre** (*frames*) ușor diferite, făcând o mică pauză de o fracțiune de secundă cu **`sleep_ms(120)`**, apoi desenând cadrul următor! Iată rețeta fizicii din bucla noastră **`while`**:
1. Păstrăm centrul mingii `(bx, by)` și viteza ei `(vx, vy)` — câte unități avansează pe orizontală și pe verticală la fiecare cadru.
2. La fiecare pas al buclei:
   * Curățăm pânza `88 × 44` cu `canvas_create`, desenăm pereții arenei `geo_rect(1, 1, 85, 41)`, desenăm mingea `geo_circle(bx, by, r)` și afișăm cadrul cu `canvas_show()`.
   * Deplasăm mingea: `bx = bx + vx` și `by = by + vy`.
   * **Ciocnirea cu peretele:** Dacă marginea mingii atinge peretele stâng sau drept, îi inversăm sensul orizontal (`vx = -vx`)! Dacă atinge tavanul sau podeaua, îi inversăm sensul vertical (`vy = -vy`)!

</td>
</tr>
</table>

```lua
-- ============================================================================
-- Project 3: Bouncing Ball Physics Animation! / Mingea Săltăreață!
-- Save as minge.ks and run with: run minge.ks  (Press Ctrl+C anytime to stop!)
-- ============================================================================

canvas_open("Bouncing Ball Physics")

let w = 88
let h = 44
let r = 5

-- Ball position (bx, by) and velocity (vx, vy)
let bx = 20
let by = 14
let vx = 5
let vy = 3

let frame = 0
let total_frames = 36

while frame < total_frames do
    frame = frame + 1

    -- 1. Clear frame, draw arena border, and draw ball
    canvas_create(w, h)
    geo_rect(1, 1, w - 3, h - 3)
    geo_circle(bx, by, r)
    geo_point(bx, by, "")
    canvas_show()

    -- 2. Pause 120 milliseconds so our eyes perceive smooth motion!
    sleep_ms(120)

    -- 3. Update position
    bx = bx + vx
    by = by + vy

    -- 4. Bounce off Left / Right walls!
    if bx - r <= 2 or bx + r >= w - 3 then
        vx = -vx
        bx = bx + vx
    end

    -- 5. Bounce off Top / Bottom walls!
    if by - r <= 2 or by + r >= h - 3 then
        vy = -vy
        by = by + vy
    end
end

print("Animation complete (" + str(total_frames) + " frames rendered)! Meow!")
```

---

<a id="appendix-cheatsheet"></a>

# 📋 Appendix: KlastScript Quick Reference Cheat Sheet (EN / RO)
## *Anexă: Fișa Rapidă de Referință KlastScript (EN / RO)*

> [!TIP]
> **🐾 Keep This Page Next to Your Keyboard! / Păstrează această pagină lângă tastatură!**  
> Every keyword, operator, dialog window, list helper, and `geo_*` command in **KlastScript v0.1 "Mochi"** is summarized below in English and Romanian.

### 1. Terminal & `KlastEdit` Shortcuts / *Comenzi în Terminal și `KlastEdit`*

| Action / Acțiune | Command or Key / Comandă sau Tastă |
| :--- | :--- |
| List files & examples / Vezi fișierele și exemplele | `ls` &nbsp;•&nbsp; `ls /examples/en` &nbsp;•&nbsp; `ls /examples/ro` |
| System badge with Mochi / Insigna sistemului cu Mochi | `klastfetch` |
| Open code editor / Deschide editorul de cod | `edit my_program.ks` |
| Type code in `KlastEdit` / Scrie cod în `KlastEdit` | Press **`i`** (`-- INSERT --`), type code, press **`Esc`** (`-- NORMAL --`) |
| Save & close `KlastEdit` / Salvează și închide | Type **`:wq`** + **`Enter`** *(or `:w` to save, `:q` to close, `Tab` for top bar)* |
| Run a `.ks` script / Rulează un program `.ks` | `run my_program.ks` *(or `run --bg my_program.ks` in background)* |
| Live interactive playground / Mod interactiv linie cu linie | `repl` *(type `exit` to return to `klastos>`)* |
| Stop a running script / Oprește orice script în execuție | **`Ctrl+C`** |

---

### 2. Core Language Syntax & Operators / *Sintaxa de bază și operatorii*

| Concept / Concept | KlastScript Syntax / Sintaxă | Explanation (EN / RO) |
| :--- | :--- | :--- |
| **Comment** | `-- note for humans` | Ignored by KlastScript / Notiță ignorată de calculator |
| **Create variable** | `let age = 11` | Creates box `age` with `11` / Creează variabila `age` |
| **Update variable** | `age = age + 1` | Updates existing box / Modifică valoarea din cutiuță |
| **Data types** | `42`, `"text"`, `true`/`false`, `[1, 2]`, `null` | `Int`, `String`, `Bool`, `List`, `Null` |
| **Math operators** | `+`, `-`, `*`, `/`, `%` | Add, subtract, multiply, integer divide, remainder (modulo) |
| **Comparisons** | `==`, `!=`, `<`, `>`, `<=`, `>=` | Equal, not equal, less, greater, less/equal, greater/equal |
| **Logic** | `and`, `or`, `not` | Both true (*și*), at least one true (*sau*), invert (*nu*) |
| **Decision (`if`)** | `if c1 then ... elseif c2 then ... else ... end` | Chooses branch where condition is `true` / Ramificație logică |
| **`while` loop** | `while cond do ... end` | Repeats while `cond` is `true` / Repetă cât timp condiția e adevărată |
| **`for` range** | `for i in 1..=10 do ... end` | Counts `1` to `10` (`0..n` stops at `n - 1`) / Numărătoare |
| **`for` each** | `for item in list do ... end` | Visits each element in `list` / Parcurge elementele listei |
| **Loop controls** | `break` &nbsp;•&nbsp; `continue` | Exit loop early / Skip to next turn (*ieșire / pasul următor*) |
| **Function (`func`)** | `func add(a, b) return a + b end` | Reusable mini-machine / Funcție reutilizabilă cu rezultat |

---

### 3. Console, Lists, Math, Dialogs & Timing / *Consolă, Liste, Matematică și Ferestre TUI*

| Function / Funcție | Returns | What It Does (EN) | Ce face (RO) |
| :--- | :---: | :--- | :--- |
| `print(x)` | `Null` | Prints text or value to terminal | Afișează un text sau o valoare în terminal |
| `input(prompt)` | `String` | Waits for typed text + `Enter` | Citește un răspuns text de la tastatură |
| `input_num(prompt)` | `Int` | Waits for a valid integer (auto-retries!) | Citește un număr întreg (reîntreabă la eroare!) |
| `dialog_msg(title, msg)` | `Null` | Framed TUI message box with `[ OK ]` | Fereastră TUI de mesaj cu buton `[ OK ]` |
| `dialog_ask(title, q)` | `String` | Framed TUI text-input box | Fereastră TUI cu câmp de răspuns text |
| `dialog_choice(t, q, list)` | `Int` | Arrow-key menu; returns `0..len-1` | Meniu cu săgeți; returnează indexul `0..len-1` |
| `str(val)` / `int(val)` | `String`/`Int` | Converts value to text / integer | Transformă în text / număr întreg |
| `len(x)` | `Int` | Length of a `List` or `String` | Numărul de elemente din listă sau litere din text |
| `push(list, item)` | `List` | Returns list with `item` added at end | Returnează lista cu `item` adăugat la final |
| `rand_int(min, max)` | `Int` | Random integer from `min` to `max` | Număr aleatoriu între `min` și `max` (inclusiv) |
| `math_abs(n)` / `math_sqrt(n)` | `Int` | Absolute value $|n|$ / Integer $\lfloor\sqrt{n}\rfloor$ | Modulul $|n|$ / Rădăcina pătrată întreagă |
| `math_min(a, b)` / `math_max(a, b)` | `Int` | Smaller / Larger of two integers | Minimul / Maximul dintre două numere |
| `sleep_ms(ms)` | `Null` | Pauses script `ms` milliseconds (`1000` = 1s) | Pauză cooperativă de `ms` milisecunde |

---

### 4. Plane Geometry & Canvas Commands (`canvas_*` & `geo_*`) / *Geometrie Plană și Pânză*

| Function / Funcție | What It Does (EN) | Ce face (RO) |
| :--- | :--- | :--- |
| `canvas_create(w, h)` | Creates & clears a `w × h` sub-pixel TUI canvas (`16..240 × 16..160`) | Creează și curăță pânza TUI de `w × h` sub-pixeli |
| `canvas_mode("braille")` | Uses `2×4` Unicode Braille dots (or `"ascii"` for `# * . - | +`) | Alege modul fin Braille `2×4` (sau `"ascii"`) |
| `canvas_open(title)` | Opens a live companion pixel window in `KlastWM` | Deschide o fereastră grafică paralelă în `KlastWM` |
| `canvas_show()` | Renders the framed geometry canvas to the screen | Afișează desenul geometric pe ecran |
| `geo_axes(ox, oy, step)` | Places Cartesian `(0,0)` at `(ox, oy)` (`+X` right, `+Y` up) with ticks | Trasează axele `xOy` cu originea în `(ox, oy)` și gradații |
| `geo_point(x, y, label)` | Plots point `(x, y)` and draws text `label` (`"A"`, `"B"`) | Marchează punctul `(x, y)` cu eticheta sa |
| `geo_line(x1, y1, x2, y2)` | Draws straight line segment between two points | Desenează segmentul dintre `(x1, y1)` și `(x2, y2)` |
| `geo_triangle(x1,y1, x2,y2, x3,y3)` | Draws triangle connecting three vertices | Desenează triunghiul determinat de cele trei vârfuri |
| `geo_rect(x, y, w, h)` | Draws rectangle of size `w × h` from corner `(x, y)` | Desenează dreptunghiul `w × h` pornind din `(x, y)` |
| `geo_circle(cx, cy, r)` | Draws circle centered at `(cx, cy)` with radius `r` | Desenează cercul cu centrul `(cx, cy)` și raza `r` |
| `geo_distance(x1, y1, x2, y2)` | Returns rounded distance $\sqrt{(x_2-x_1)^2 + (y_2-y_1)^2}$ | Calculează distanța dintre două puncte (Pitagora) |
| `geo_triangle_area(x1,y1, x2,y2, x3,y3)` | Returns integer area of $\triangle ABC$ | Calculează aria triunghiului $\triangle ABC$ |
| `geo_rect_area(w, h)` / `geo_rect_perim(w, h)` | Returns rectangle area ($w \cdot h$) / perimeter ($2(w+h)$) | Calculează aria / perimetrul dreptunghiului |

*(Bonus Hardware Preview: Ready to wire real LEDs and buttons to your Raspberry Pi? KlastScript also includes `gpio_mode(pin, "OUTPUT")`, `gpio_write(pin, 1)`, and `gpio_read(pin)`—check out `run /examples/en/blink.ks`!)*

---

<div align="center">

[**⬅️ Part 1: Stories, Pioneers & Basics (`01_story_and_basics.md`)**](01_story_and_basics.md) &nbsp;•&nbsp; [**⬅️ Part 2: Logic, Functions & Lists (`02_logic_functions_lists.md`)**](02_logic_functions_lists.md)

*Happy inventing with KlastScript & Mochi! • Spor la inventat cu KlastScript și Mochi!* 🐾

</div>
