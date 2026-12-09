<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/art/mochi_hero_banner.jpg">
  <source media="(prefers-color-scheme: light)" srcset="../assets/art/mochi_hero_banner_light.jpg">
  <img src="../assets/art/mochi_hero_banner_light.jpg" alt="Discovering Programming with KlastScript & Mochi — Part 2" width="100%">
</picture>

# Discovering Programming with KlastScript & Mochi
## *Descoperă Programarea cu KlastScript și Mochi*

**Part 2: Decisions, Loops, Functions & Lists**  
**Partea a 2-a: Decizii, Bucle, Funcții și Liste**

*An Illustrated Bilingual Guide for Young Explorers (Ages 9–14) • Ghid ilustrat bilingv pentru tineri exploratori (9–14 ani)*

[**⬅️ Part 1: Stories & Basics**](01_story_and_basics.md) &nbsp;•&nbsp; **Part 2: Logic, Functions & Lists** &nbsp;•&nbsp; [**Part 3: Math & Geometry ➡️**](03_math_and_geometry.md)

</div>

---

<table>
<tr>
<td width="50%" valign="top">

### 🇬🇧 Welcome Back to Mochi's Workshop!

In [**Part 1**](01_story_and_basics.md), you learned how humans taught machines to follow algorithms, explored **KlastOS**, stored values inside **variable boxes** (`let`), and made programs talk and listen using `print`, `input`, and framed TUI dialogs!

So far, though, our scripts always ran straight down from the first line to the last—like a train on a single track with no switches.

In **Part 2**, you will unlock the **four superpowers** behind every real game, robot, and app:
1. **Decisions (`if / then / else`)** — letting your program choose different paths!
2. **Loops (`while` and `for`)** — repeating actions thousands of times without ever getting tired!
3. **Functions (`func`)** — building your own reusable Lego-block commands!
4. **Lists (`[...]`)** — packing whole backpacks of items, inventory gear, and quiz riddles!

</td>
<td width="50%" valign="top">

### 🇷🇴 Bine ai revenit în Atelierul lui Mochi!

În [**Partea 1**](01_story_and_basics.md) ai descoperit cum au învățat oamenii mașinile să urmeze algoritmi, ai explorat **KlastOS**, ai păstrat valori în **cutiuțe cu memorie** (`let`) și ai creat programe interactive cu `print`, `input` și ferestre de dialog!

Până acum însă, programele noastre au mers mereu drept înainte, de la prima linie până la ultima — ca un tren pe o singură șină, fără macazuri.

În **Partea a 2-a** vei debloca **cele patru superputeri** din spatele oricărui joc, robot sau aplicații adevărate:
1. **Deciziile (`if / then / else`)** — programul tău învață să aleagă între mai multe drumuri!
2. **Buclele (`while` și `for`)** — repetarea acțiunilor fără strop de plictiseală!
3. **Funcțiile (`func`)** — construirea propriilor tale comenzi reutilizabile, ca piesele Lego!
4. **Listele (`[...]`)** — organizarea unui rucsac întreg de obiecte, scoruri și ghicitori!

</td>
</tr>
</table>

### 📖 Contents / Cuprins

1. [**Chapter 4:** Making Decisions (`if / then / else`) *(Capitolul 4: Luarea deciziilor)*](#chapter-4)
   - [Lesson 4.1: Branching Paths & Comparison Operators *(Lecția 4.1: Ramificații și operatori de comparare)*](#lesson-4-1)
   - [Lesson 4.2: Combining Conditions (`and`, `or`, `not`) *(Lecția 4.2: Combinarea condițiilor — `and`, `or`, `not`)*](#lesson-4-2)
   - [Lesson 4.3: Mini-Adventure — "The Fork in the Forest" (`dialog_choice`) *(Lecția 4.3: Mini-aventură — „Răscrucea din Pădure”)*](#lesson-4-3)
2. [**Chapter 5:** The Power of Repetition (`while` and `for` loops) *(Capitolul 5: Puterea repetiției — Buclele `while` și `for`)*](#chapter-5)
   - [Lesson 5.1: Why Computers Never Get Bored & Counting with `for` *(Lecția 5.1: De ce calculatoarele nu se plictisesc și bucla `for`)*](#lesson-5-1)
   - [Lesson 5.2: Repeating with `while` & Random Numbers (`rand_int`) *(Lecția 5.2: Bucla `while` și numerele aleatoare `rand_int`)*](#lesson-5-2)
   - [Lesson 5.3: Classic Game — "Guess the Secret Number" *(Lecția 5.3: Jocul clasic — „Ghicește Numărul Secret”)*](#lesson-5-3)
3. [**Chapter 6:** Building Your Own Lego Blocks — Functions & Parameters (`func`) *(Capitolul 6: Propriile tale piese Lego — Funcții și parametri)*](#chapter-6)
   - [Lesson 6.1: Reusable Mini-Machines (`func`, Parameters, and `return`) *(Lecția 6.1: Mini-mașinării reutilizabile)*](#lesson-6-1)
   - [Lesson 6.2: Temperature Converter, Dice Roller & Modular Programs *(Lecția 6.2: Convertor de temperatură, zaruri și programe modulare)*](#lesson-6-2)
4. [**Chapter 7:** Backpacks Full of Data — Lists / Vectors *(Capitolul 7: Rucsacuri pline cu date — Liste / Vectori)*](#chapter-7) (`[...]`)
   - [Lesson 7.1: Numbered Lockers Starting at `0` *(Lecția 7.1: Dulăpioare numerotate începând de la `0`)*](#lesson-7-1)
   - [Lesson 7.2: Measuring (`len`), Adding (`push`), and Looping Through Lists *(Lecția 7.2: Măsurarea, adăugarea și parcurgerea listelor)*](#lesson-7-2)
   - [🏆 **Part 2 Capstone Project:** The Riddle Game (`ghicitori.ks`)! *(Proiectul Final: Jocul Ghicitorilor!)*](#capstone-ghicitori)
   - [🌟 Mochi's Part 2 Bonus Challenges *(Provocările Bonus ale lui Mochi)*](#part2-challenges)

---

<a id="chapter-4"></a>

# Chapter 4: Making Decisions (`if / then / else`)
## *Capitolul 4: Luarea deciziilor (`if / then / else`)*

<a id="lesson-4-1"></a>

### Lesson 4.1: Branching Paths & Comparison Operators / *Lecția 4.1: Ramificații și operatori de comparare*

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 English

Every morning you make decisions automatically:
* **If** it is raining outside, **then** grab your raincoat.
* **Else if** it is chilly, **then** put on a hoodie.
* **Else**, wear a t-shirt!

In KlastScript, we teach the computer to make choices using the exact same English words: **`if`**, **`then`**, **`elseif`** *(or `else if`)*, **`else`**, and **`end`**.

How does `if` decide which branch to take? By testing a **condition**—a question whose answer is either `true` *(yes!)* or `false` *(nope!)*. To ask questions about numbers or text, we use **comparison operators**:

| Operator | Meaning | Example (`true`!) |
| :---: | :--- | :--- |
| `==` | Is equal to? | `score == 100` |
| `!=` | Is **not** equal to? | `password != "1234"` |
| `<` | Is smaller than? | `temperature < 0` |
| `>` | Is greater than? | `coins > 50` |
| `<=` | Is smaller than or equal to? | `age <= 14` |
| `>=` | Is greater than or equal to? | `level >= 5` |

</td>
<td width="50%" valign="top">

#### 🇷🇴 Română

În fiecare dimineață iei decizii aproape fără să îți dai seama:
* **Dacă** (*if*) plouă afară, **atunci** (*then*) ia-ți pelerina.
* **Altfel, dacă** (*elseif*) e răcoare, **atunci** ia un hanorac.
* **Altfel** (*else*), ieși în tricou!

În KlastScript, învățăm calculatorul să ia decizii folosind exact aceste cuvinte: **`if`**, **`then`**, **`elseif`** *(sau `else if`)*, **`else`** și **`end`** (*sfârșit*).

Cum știe `if` pe ce ramură să meargă? Verificând o **condiție** — o întrebare al cărei răspuns este fie `true` *(adevărat!)*, fie `false` *(fals!)*. Ca să comparăm numere sau texte, folosim **operatorii de comparare**:

| Operator | Înțeles | Exemplu (`true`!) |
| :---: | :--- | :--- |
| `==` | Este egal cu? | `scor == 100` |
| `!=` | Este **diferit** de? | `parola != "1234"` |
| `<` | Este mai mic decât? | `temperatura < 0` |
| `>` | Este mai mare decât? | `monede > 50` |
| `<=` | Este mai mic sau egal cu? | `varsta <= 14` |
| `>=` | Este mai mare sau egal cu? | `nivel >= 5` |

</td>
</tr>
</table>

> [!WARNING]
> **🐾 `=` vs `==` — Mochi's #1 Bug Alert! / Alerta nr. 1 de Bug a lui Mochi!**  
> **EN:** One single equals sign (`let score = 10`) **puts** `10` into the `score` box. Two equals signs (`if score == 10 then`) **asks** whether `score` equals `10` without changing the box!  
> **RO:** Un singur semn egal (`let scor = 10`) **pune** numărul `10` în cutiuța `scor`. Două semne egal (`if scor == 10 then`) **întreabă** dacă în cutiuță se află `10`, fără să îi schimbe conținutul!

```lua
-- Lesson 4.1: Weather Advisor / Consilierul Meteo
-- Save as weather.ks and run with: run weather.ks

let temp = input_num("Outside temperature (°C) / Temperatura de afară (°C): ")

if temp < 0 then
    print("Brrr! Freezing! Put on a winter coat, scarf, and gloves!")
    print("Brrr! Îngheț! Pune-ți geaca groasă, fularul și mănușile!")
elseif temp < 18 then
    print("Cool weather — a hoodie or jacket is perfect!")
    print("E răcoare — un hanorac este alegerea perfectă!")
else
    print("Warm and sunny! Time to explore outside!")
    print("Cald și senin! Vreme excelentă de plimbare!")
end
```

---

<a id="lesson-4-2"></a>

### Lesson 4.2: Combining Conditions (`and`, `or`, `not`) / *Lecția 4.2: Combinarea condițiilor (`and`, `or`, `not`)*

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 English

What if a rollercoaster ride has **two** safety rules at the same time—you must be at least `130` cm tall **AND** hold a valid ticket?

KlastScript gives you three clean **logical operators** to connect conditions together:

* **`and`** — **Both** sides must be `true`. If even one side is `false`, the whole expression becomes `false`.
  * *Example:* `height >= 130 and has_ticket == true`
* **`or`** — **At least one** side must be `true`. It only becomes `false` when *both* sides are `false`.
  * *Example:* `day == "Saturday" or day == "Sunday"`
* **`not`** — **Flips** a boolean upside down! `not true` becomes `false`, and `not false` becomes `true`.
  * *Example:* `if not door_locked then`

</td>
<td width="50%" valign="top">

#### 🇷🇴 Română

Ce facem dacă un montagne russe din parcul de aventură are **două** reguli în același timp — trebuie să ai cel puțin `130` cm înălțime **ȘI** să ai bilet valid?

KlastScript îți oferă trei **operatori logici** foarte ușor de citit pentru a lega condițiile între ele:

* **`and` (*și*)** — **Ambele** condiții trebuie să fie `true`. Dacă măcar una este `false`, rezultatul întreg devine `false`.
  * *Exemplu:* `inaltime >= 130 and are_bilet == true`
* **`or` (*sau*)** — **Cel puțin una** dintre condiții trebuie să fie `true`. Rezultatul e `false` doar când *amândouă* sunt `false`.
  * *Exemplu:* `zi == "Sambata" or zi == "Duminica"`
* **`not` (*nu*)** — **Inversează** valoarea! `not true` devine `false`, iar `not false` devine `true`.
  * *Exemplu:* `if not usa_incuiata then`

</td>
</tr>
</table>

```lua
-- Lesson 4.2: Space Coaster Gatekeeper / Portarul Montagne-Russe-ului Spațial

let height = input_num("Your height in cm / Înălțimea ta în cm: ")
let secret_pass = input("Do you have a VIP pass? (yes/no) / Ai permis VIP? (da/nu): ")

let is_vip = secret_pass == "yes" or secret_pass == "da"

if height >= 130 and is_vip then
    print("VIP Express Lane unlocked! Enjoy the Space Coaster!")
elseif height >= 130 and not is_vip then
    print("Welcome aboard via the standard gate!")
else
    print("Safety first! Try Mochi's Bumper Rockets right next door!")
end
```

---

<a id="lesson-4-3"></a>

### Lesson 4.3: Mini-Adventure — "The Fork in the Forest" (`dialog_choice`)
### *Lecția 4.3: Mini-aventură — „Răscrucea din Pădure” (`dialog_choice`)*

<div align="center">
  <img src="../assets/screenshots/tui_dialog_choice.png" alt="dialog_choice interactive arrow-key menu running inside KlastOS" width="82%">
  <p><em><code>dialog_choice</code> rendering an interactive menu inside KlastOS (navigate with Up/Down arrows or number keys, confirm with Enter) • Fereastră <code>dialog_choice</code> în KlastOS (alege cu săgețile Sus/Jos sau tastele numerice, confirmă cu Enter)</em></p>
</div>

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 How `dialog_choice` Works

Now let's combine `if / elseif / else` with KlastScript's coolest TUI adventure tool:

`dialog_choice(title, question, options_list)`

* You give it a window **title**, a **question**, and a **list of menu choices** inside square brackets `[...]`.
* KlastOS draws an interactive menu box where the player moves the highlight bar with the **`Up` / `Down`** arrow keys (or presses `1`, `2`, `3`...) and hits **`Enter`**.
* **What does it give back?** An integer (`Int`) telling you which option was picked, **counting from `0`**:
  * First option → **`0`**
  * Second option → **`1`**
  * Third option → **`2`**

Let's use `dialog_choice` to build **"The Fork in the Forest"**—a two-stage interactive story where your decisions change the ending!

</td>
<td width="50%" valign="top">

#### 🇷🇴 Cum funcționează `dialog_choice`

Hai să combinăm `if / elseif / else` cu cea mai grozavă funcție TUI pentru jocuri de aventură din KlastScript:

`dialog_choice(titlu, intrebare, lista_optiuni)`

* Îi oferi un **titlu** de fereastră, o **întrebare** și o **listă de variante** între paranteze pătrate `[...]`.
* KlastOS desenează un meniu interactiv în care jucătorul mută cursorul cu săgețile **`Sus` / `Jos`** (sau apasă tastele `1`, `2`, `3`...) și confirmă cu **`Enter`**.
* **Ce valoare returnează?** Un număr întreg (`Int`) care indică opțiunea aleasă, **numărând de la `0`**:
  * Prima opțiune → **`0`**
  * A doua opțiune → **`1`**
  * A treia opțiune → **`2`**

Hai să construim **„Răscrucea din Pădure”** — o mini-aventură interactivă în două acte, în care alegerile tale schimbă finalul poveștii!

</td>
</tr>
</table>

```lua
-- Lesson 4.3: The Fork in the Forest / Răscrucea din Pădure
-- Save as padure.ks and run with: run padure.ks

let hero = dialog_ask("Forest Adventure / Pădurea Fermecată", "Explorer's name / Numele exploratorului:")
if len(hero) == 0 then
    hero = "Alex"
end

let path = dialog_choice(
    "The Fork in the Forest / Răscrucea",
    hero + ", three mossy paths lie ahead. Which one do you take? / Ce potecă alegi?",
    [
        "Crystal Bridge / Podul de Cristal",
        "Whispering Cave / Peștera Șoaptelor",
        "Mochi's Treehouse / Căsuța din Copac a lui Mochi"
    ]
)

if path == 0 then
    -- Player picked option [1] (index 0): Crystal Bridge
    let action = dialog_choice(
        "Crystal Bridge / Podul de Cristal",
        "A friendly river guardian asks a riddle to cross! / Paznicul râului îți cere parola!",
        [
            "Say 'Algorithm!' / Spune 'Algoritm!'",
            "Try to jump across / Încearcă să sari peste râu"
        ]
    )
    if action == 0 then
        dialog_msg("Victory! / Victorie!", "The bridge glows cyan! You cross safely and find the Golden Compass! / Podul strălucește și găsești Busola de Aur!")
    else
        dialog_msg("Splash! / Pleosc!", "Your boots got soaked, " + hero + ", though a friendly otter hands you a warm towel!")
    end
elseif path == 1 then
    -- Player picked option [2] (index 1): Whispering Cave
    dialog_msg("Ancient Echo / Ecoul Străvechi", "Inside the cave, glowing crystals spell out Ada Lovelace's secret punch-card code! +50 Wisdom!")
else
    -- Player picked option [3] (index 2): Mochi's Treehouse
    dialog_msg("Warm Pancakes! / Clătite Calde!", "Mochi welcomes you into the treehouse with hot cocoa and freshly baked blueberry pancakes!")
end

print("Adventure completed by / Aventură încheiată de: " + hero)
```

---

<a id="chapter-5"></a>

# Chapter 5: The Power of Repetition (`while` and `for` loops)
## *Capitolul 5: Puterea repetiției (Buclele `while` și `for`)*

<a id="lesson-5-1"></a>

### Lesson 5.1: Why Computers Never Get Bored & Counting with `for`
### *Lecția 5.1: De ce calculatoarele nu se plictisesc și numărătoarea cu `for`*

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 English

Imagine if someone asked you to calculate the `17` times table up to `17 × 50` on paper. Around line 12, your hand would get tired and your mind would wander!

Computers **love** repetition. A block of code that repeats over and over is called a **loop** (*because execution circles back up to the top of the block!*). KlastScript has two kinds of loops, each designed for a different job:

1. **`for` loops** — when you know **ahead of time** how many steps to count through.
2. **`while` loops** — when you want to keep going **as long as** a condition stays `true` (even if you don't know whether it will take 2 tries or 20 tries!).

##### Counting Ranges in a `for` Loop (`..` vs `..=`)
Look at how readable a `for` loop is in KlastScript:
* **`for i in 1..=10 do ... end`** *(with `=`)* counts **inclusively** from `1` all the way up to **and including `10`** (`1, 2, 3, ..., 10`).
* **`for i in 0..5 do ... end`** *(without `=`)* counts from `0` up to **`4`**, stopping right **before** `5` (`0, 1, 2, 3, 4` — five steps total!). You'll see in Chapter 7 why `0..len(list)` is a superpower for lists!

</td>
<td width="50%" valign="top">

#### 🇷🇴 Română

Imaginează-ți că cineva te-ar ruga să calculezi pe hârtie tabla înmulțirii cu `17`, până la `17 × 50`. Pe la al doisprezecelea rând, mâna ți-ar obosi și gândul ți-ar zbura la joacă!

Calculatoarele **adoră** repetiția. Un grup de instrucțiuni care se repetă iar și iar se numește **buclă** (*loop*, fiindcă execuția se întoarce mereu sus, la începutul blocului!). KlastScript are două feluri de bucle, fiecare potrivită pentru altă situație:

1. **Bucla `for` (*pentru*)** — când știi **dinainte** prin câte numere sau elemente vrei să treci.
2. **Bucla `while` (*cât timp*)** — când vrei să repeți acțiunea **atâta timp cât** o condiție rămâne adevărată (`true`), chiar dacă nu știi dinainte dacă va dura 2 încercări sau 20!

##### Intervalele unei bucle `for` (`..` față de `..=`)
Privește cât de limpede se scrie o buclă `for` în KlastScript:
* **`for i in 1..=10 do ... end`** *(cu `=`)* numără **inclusiv** de la `1` până la **`10` inclusiv** (`1, 2, 3, ..., 10`).
* **`for i in 0..5 do ... end`** *(fără `=`)* numără de la `0` și se oprește **chiar înainte de `5`** (`0, 1, 2, 3, 4` — în total tot cinci pași!). Vei vedea în Capitolul 7 de ce `0..len(lista)` este ideal pentru liste!

</td>
</tr>
</table>

```lua
-- Lesson 5.1: Instant Multiplication Table Generator! / Generatorul Tablei Înmulțirii!
-- Save as tabla.ks and run with: run tabla.ks

let n = input_num("Pick any number for its times table / Alege un număr: ")

print("=== Times Table for " + str(n) + " / Tabla înmulțirii cu " + str(n) + " ===")
for step in 1..=10 do
    let product = n * step
    print("  " + str(n) + " x " + str(step) + " = " + str(product))
end
print("Done in a flash! / Gata într-o clipită!")
```

---

<a id="lesson-5-2"></a>

### Lesson 5.2: Repeating with `while` & Random Numbers (`rand_int`)
### *Lecția 5.2: Bucla `while` și numerele aleatoare (`rand_int`)*

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 English

How does a **`while`** loop work?

```lua
while battery < 100 do
    battery = battery + 25
end
```

Before every turn, KlastScript checks the condition between `while` and `do`:
1. If the condition is **`true`**, it runs all the lines inside `do ... end`, then jumps right back up to test the condition again!
2. As soon as the condition becomes **`false`**, the loop finishes and KlastScript continues past `end`.

*(Safety Note: Because KlastOS uses a cooperative 256-step scheduler, even if you accidentally write `while true do end`, your Raspberry Pi won't lock up—just press **`Ctrl+C`** anytime to stop your script! You can also jump out of any loop early using the **`break`** keyword.)*

##### Adding Surprise with `rand_int(min, max)`
Games aren't very exciting if the secret treasure is in room `42` every single time! Calling **`rand_int(1, 100)`** asks KlastScript to pick a fresh random whole number anywhere from `1` to `100` (inclusive).

</td>
<td width="50%" valign="top">

#### 🇷🇴 Română

Cum funcționează o buclă **`while`** (*cât timp*)?

```lua
while baterie < 100 do
    baterie = baterie + 25
end
```

Înainte de fiecare tură, KlastScript verifică condiția scrisă între `while` și `do`:
1. Dacă acea condiție este **`true`** (*adevărată*), execută liniile dintre `do ... end`, apoi sare înapoi sus ca să verifice din nou condiția!
2. În clipa în care condiția devine **`false`** (*falsă*), bucla se încheie și programul continuă după `end`.

*(Plasă de siguranță: Datorită planificatorului cooperativ din KlastOS, chiar dacă scrii din greșeală o buclă infinită `while true do end`, Raspberry Pi-ul tău nu se blochează niciodată — apasă **`Ctrl+C`** oricând pentru a opri scriptul! De asemenea, poți ieși anticipat din orice buclă folosind cuvântul **`break`**.)*

##### Un strop de surpriză cu `rand_int(min, max)`
Jocurile ar fi plictisitoare dacă numărul secret ar fi mereu `42`! Apelând **`rand_int(1, 100)`**, îi cerem lui KlastScript să aleagă la întâmplare un număr întreg între `1` și `100` (inclusiv capetele).

</td>
</tr>
</table>

---

<a id="lesson-5-3"></a>

### Lesson 5.3: Classic Game — "Guess the Secret Number" / *Lecția 5.3: Jocul clasic — „Ghicește Numărul Secret”*

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 How Our Game Works
Let's build one of the most famous beginner games in computing history (pre-loaded on your KlastOS SD card at `/examples/en/guess_number.ks`!):
1. Mochi secretly picks `let secret = rand_int(1, 100)`.
2. We track `let tries = 0` and `let guessed = false`.
3. **`while not guessed do`**:
   * Ask the player for a number with `input_num(...)` and add `1` to `tries`.
   * Use `if / elseif / else` to tell them **"Too low!"**, **"Too high!"**, or set `guessed = true` when they nail it!

</td>
<td width="50%" valign="top">

#### 🇷🇴 Cum funcționează jocul nostru
Hai să construim unul dintre cele mai îndrăgite jocuri din istoria informaticii (deja preinstalat pe cardul KlastOS în `/examples/ro/ghiceste_numarul.ks`!):
1. Mochi alege în secret `let secret = rand_int(1, 100)`.
2. Numărăm încercările cu `let tries = 0` și ținem minte starea `let guessed = false`.
3. **`while not guessed do`** (*cât timp nu a fost ghicit*):
   * Cerem un număr cu `input_num(...)` și creștem `tries = tries + 1`.
   * Folosim `if / elseif / else` ca să dăm indiciul **„Prea mic!”**, **„Prea mare!”**, sau să punem `guessed = true` la victorie!

</td>
</tr>
</table>

```lua
-- Lesson 5.3: Guess the Secret Number / Ghicește Numărul Secret (1..100)
-- Pre-installed / Preinstalat: run /examples/en/guess_number.ks  |  run /examples/ro/ghiceste_numarul.ks

print("=== Guess Mochi's Secret Number (1..100) / Ghicește Numărul Secret ===")

let secret = rand_int(1, 100)
let tries = 0
let guessed = false

while not guessed do
    let guess = input_num("Your guess (1..100) / Încercarea ta: ")
    tries = tries + 1

    if guess < secret then
        print("  -> Too low! Aim higher. / Prea mic! Încearcă un număr mai mare.")
    elseif guess > secret then
        print("  -> Too high! Aim lower. / Prea mare! Încearcă un număr mai mic.")
    else
        guessed = true
        let msg = "Bravo! Secret was " + str(secret) + " — solved in " + str(tries) + " tries!"
        dialog_msg("Winner! / Câștigător!", msg)
    end
end
```

> [!TIP]
> **🧠 Secret Pro Strategy — Binary Search! / Strategia secretă — Căutarea binară!**  
> **EN:** Can you guarantee winning this `1..100` game in **at most 7 tries** every single time? Always guess the **exact middle** of the remaining range! Start with `50` (cutting 100 possibilities down to 50!), then `25` or `75` (down to 25!), then `12` or `37`... Because $2^7 = 128 > 100$, halving the search space finds *any* number in 7 steps or fewer. Computer scientists call this algorithm **Binary Search**!  
> **RO:** Știai că poți câștiga garantat jocul `1..100` din **cel mult 7 încercări**, indiferent ce număr a ales Mochi? Secretul este să alegi mereu **mijlocul** intervalului rămas! Începe cu `50` (înjurmătățești 100 de variante la 50!), apoi `25` sau `75` (rămân 25!)... Fiindcă $2^7 = 128 > 100$, înjumătățind mereu căutarea găsești *orice* număr în maximum 7 pași. În informatică, acest algoritm celebru se numește **Căutare Binară** (*Binary Search*)!

---

<a id="chapter-6"></a>

# Chapter 6: Building Your Own Lego Blocks — Functions & Parameters (`func`)
## *Capitolul 6: Construiește propriile piese Lego — Funcții și parametri (`func`)*

<div align="center">
  <img src="../assets/manual/ch6_function_machine.jpg" alt="Mochi's Function Mini-Machine taking input parameter 20 and dispensing return value 68" width="90%">
  <p><em>Mochi's Function Mini-Machine: drop parameter <code>20</code> into the <code>in</code> hopper, gears spin inside <code>func</code>, and result <code>68</code> pops out of the <code>return</code> chute! • Mini-mașinăria de funcții a lui Mochi: introduci parametrul <code>20</code> prin pâlnia <code>in</code>, rotițele din <code>func</code> lucrează, iar rezultatul <code>68</code> iese pe toboganul <code>return</code>!</em></p>
</div>

<a id="lesson-6-1"></a>

### Lesson 6.1: Reusable Mini-Machines (`func`, Parameters, and `return`)
### *Lecția 6.1: Mini-mașinării reutilizabile (`func`, parametri și `return`)*

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 English

Imagine building a huge Lego spaceship with four identical rocket boosters. Would you rather design every single booster from scratch in one giant pile, or snap together **one** neat booster module and attach four copies of it?

In programming, **functions** are your custom Lego modules—reusable mini-machines that you build once and use as many times as you want!

Look at Mochi's wooden `func` machine in the illustration above—every function has three simple parts:

1. **The Name (`func celsius_to_fahrenheit`)** — the nameplate on the front of the machine telling everyone what job it performs.
2. **Parameters (`(c)`)** — the input funnel (`in`) on top! Parameters are special variable boxes waiting to receive whatever ingredients you drop in when you use the function. *(A function can take 0, 1, 2, or many parameters separated by commas!)*
3. **The Result (`return ...`)** — the output chute on the right! As soon as KlastScript hits `return`, the machine hands that finished value straight back to the line of code that called it.

Defining a `func ... end` only **builds** the blueprint of the machine; the machine actually runs each time you **call** it by name with parentheses, like `celsius_to_fahrenheit(20)`!

</td>
<td width="50%" valign="top">

#### 🇷🇴 Română

Imaginează-ți că asamblezi o navă spațială mare din Lego, cu patru motoare identice. Ai prefera să improvizezi de la zero fiecare motor într-o grămadă uriașă de piese, sau să proiectezi **un singur** modul clar de motor și să îl folosești ori de câte ori ai nevoie?

În programare, **funcțiile** sunt propriile tale module Lego — mini-mașinării reutilizabile pe care le construiești o singură dată și le apelezi de oricâte ori dorești!

Privește mașinăria `func` din lemn a lui Mochi din ilustrația de mai sus — orice funcție are trei părți ușor de recunoscut:

1. **Numele (`func celsius_to_fahrenheit`)** — plăcuța de pe partea din față a mașinăriei, care spune clar ce treabă face.
2. **Parametrii (`(c)`)** — pâlnia de intrare (`in`) din stânga! Parametrii sunt cutiuțe-variabile speciale care primesc ingredientele pe care le torni în mașinărie de fiecare dată când o pornești. *(O funcție poate avea 0, 1, 2 sau mai mulți parametri despărțiți prin virgulă!)*
3. **Rezultatul (`return ...`)** — toboganul de ieșire din dreapta! În clipa în care KlastScript întâlnește `return`, mașinăria trimite rezultatul final exact în locul din program de unde a fost chemată.

Când scriem `func ... end`, doar **construim** mașinăria pe bancul de lucru; ea pornește efectiv de fiecare dată când o **apelăm** pe nume cu paranteze, de exemplu `celsius_to_fahrenheit(20)`!

</td>
</tr>
</table>

---

<a id="lesson-6-2"></a>

### Lesson 6.2: Temperature Converter, Dice Roller & Modular Programs
### *Lecția 6.2: Convertor de temperatură, zaruri și programe modulare*

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 Three Step-by-Step Function Recipes

Let's build three awesome mini-machines and see how cleanly they snap together:

1. **`celsius_to_fahrenheit(c)`** — Converts Celsius degrees (`°C`) into Fahrenheit (`°F`, used in American weather reports!) using the formula $(c \times 9) / 5 + 32$. Drop in `20`, and out comes `68`—just like Mochi's Lego blocks!
2. **`roll_dice(sides)`** — A universal tabletop dice roller! Pass `6` for a classic board-game die, `20` for an adventure quest die, or `100` for a percentage roll.
3. **Modularizing a Program** — Watch how a `play_dice_round(player_name)` function can call `roll_dice(6)` twice, compare the totals, and keep our main program crystal-clear and tiny!

</td>
<td width="50%" valign="top">

#### 🇷🇴 Trei rețete de funcții, pas cu pas

Hai să construim trei mini-mașinării utile și să vedem cât de frumos se îmbină între ele:

1. **`celsius_to_fahrenheit(c)`** — Transformă gradele Celsius (`°C`) în grade Fahrenheit (`°F`) folosind formula $(c \times 9) / 5 + 32$. Introduci `20`, iar pe toboganul `return` iese `68` — exact ca în desenul lui Mochi!
2. **`roll_dice(sides)`** — Un aruncător universal de zaruri! Îi dai `6` pentru un zar obișnuit cu 6 fețe, `20` pentru un zar de jocuri de aventură sau `100` pentru un scor procentual.
3. **Modularizarea unui program** — Observă cum funcția `play_dice_round(player_name)` poate apela la rândul ei `roll_dice(6)`, păstrând programul principal scurt, ordonat și foarte ușor de înțeles!

</td>
</tr>
</table>

```lua
-- Lesson 6.2A: Mochi's Temperature Converter Machine
-- Save as temp_machine.ks and run with: run temp_machine.ks

func celsius_to_fahrenheit(c)
    let f = (c * 9) / 5 + 32
    return f
end

-- Now reuse our machine with three different inputs!
-- Acum refolosim mașinăria cu trei valori diferite!
print("0°C  (Freezing water / Îngheț)   = " + str(celsius_to_fahrenheit(0)) + "°F")
print("20°C (Mochi's room / Camera)     = " + str(celsius_to_fahrenheit(20)) + "°F")
print("100°C (Boiling water / Fierbere) = " + str(celsius_to_fahrenheit(100)) + "°F")
```

```lua
-- Lesson 6.2B: Modular Dice Duel against Mochi! / Duelul Zarurilor cu Mochi!
-- Save as zaruri.ks and run with: run zaruri.ks

-- Lego Block 1: Roll any die with 'sides' faces
func roll_dice(sides)
    return rand_int(1, sides)
end

-- Lego Block 2: Roll two 6-sided dice and return their sum
func roll_pair()
    let d1 = roll_dice(6)
    let d2 = roll_dice(6)
    return d1 + d2
end

-- Lego Block 3: Play one friendly round against Mochi
func play_round(player_name)
    let player_total = roll_pair()
    let mochi_total = roll_pair()

    print(player_name + " rolled: " + str(player_total) + " | Mochi rolled: " + str(mochi_total))

    if player_total > mochi_total then
        return player_name + " wins this round! / câștigă runda!"
    elseif mochi_total > player_total then
        return "Mochi wins this round! Meow! / Mochi câștigă runda!"
    else
        return "It's a tie! / Egalitate!"
    end
end

-- Main Program: clean, short, and easy to read!
let hero = input("Player name / Numele jucătorului: ")
for round_nr in 1..=3 do
    print("--- Round / Runda " + str(round_nr) + " ---")
    print("  -> " + play_round(hero))
end
```

---

<a id="chapter-7"></a>

# Chapter 7: Backpacks Full of Data — Lists / Vectors (`[...]`)
## *Capitolul 7: Rucsacuri pline cu date — Liste / Vectori (`[...]`)*

<div align="center">
  <img src="../assets/manual/ch7_list_lockers.jpg" alt="Mochi standing behind three open explorer lockers labeled [0] compass, [1] flashlight, and [2] treasure map" width="90%">
  <p><em>A KlastScript List is a row of numbered lockers starting at index <code>[0]</code>: <code>items[0]</code> holds the compass, <code>items[1]</code> holds the flashlight, and <code>items[2]</code> holds the map! • O listă KlastScript este un șir de dulăpioare numerotate începând de la <code>[0]</code>: <code>items[0]</code> păstrează busola, <code>items[1]</code> lanterna, iar <code>items[2]</code> harta!</em></p>
</div>

<a id="lesson-7-1"></a>

### Lesson 7.1: Numbered Lockers Starting at `0` / *Lecția 7.1: Dulăpioare numerotate începând de la `0`*

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 English

Suppose you are packing an explorer's backpack for a mountain hike, or storing 20 quiz questions for a game. Creating separate variables `item1`, `item2`, `item3`, ..., `item20` would get messy fast—and you couldn't loop through them!

Instead, KlastScript lets you store an ordered row of values inside a **List** (also called a **Vector** or **Array** in computer science) using square brackets **`[ ]`** and commas:

```lua
let items = ["busola", "lanterna", "harta"]
```

Look at Mochi's three wooden lockers in the illustration above:
* Each locker has an **index number** on the front: **`[0]`**, **`[1]`**, **`[2]`**.
* **Wait—why does counting start at `0` instead of `1`?!**  
  Think of the index as **"how many steps to walk from the very first locker"**:
  * **`items[0]`** → 0 steps from the start → `"busola"` *(compass)*
  * **`items[1]`** → 1 step from the start → `"lanterna"` *(flashlight)*
  * **`items[2]`** → 2 steps from the start → `"harta"` *(treasure map)*

Because we start at `0`, a list with **`3`** items always has valid locker numbers **`0`, `1`, and `2`** (the last locker is always `len(items) - 1`!).

</td>
<td width="50%" valign="top">

#### 🇷🇴 Română

Să presupunem că îți pregătești rucsacul de explorator pentru o drumeție pe munte sau că vrei să păstrezi 20 de întrebări pentru un joc. Să creezi variabile separate `obiect1`, `obiect2`, `obiect3`, ..., `obiect20` ar deveni rapid foarte încâlcit — și nici nu le-ai putea parcurge cu o buclă!

În schimb, KlastScript îți permite să păstrezi un șir ordonat de valori într-o **Listă** (numită adesea și **Vector** în informatică), folosind paranteze pătrate **`[ ]`** și virgule:

```lua
let items = ["busola", "lanterna", "harta"]
```

Privește cele trei dulăpioare din lemn ale lui Mochi din ilustrația de mai sus:
* Fiecare dulăpior are un **număr de ordine (index)** pe etichetă: **`[0]`**, **`[1]`**, **`[2]`**.
* **Stai puțin — de ce începe numărătoarea de la `0` și nu de la `1`?!**  
  Gândește-te la index ca la **„câți pași faci plecând de la primul dulăpior”**:
  * **`items[0]`** → 0 pași față de început → `"busola"`
  * **`items[1]`** → 1 pas față de început → `"lanterna"`
  * **`items[2]`** → 2 pași față de început → `"harta"`

Fiindcă pornim de la `0`, o listă cu **`3`** elemente are întotdeauna dulăpioarele **`0`, `1` și `2`** (ultimul dulăpior este mereu la poziția `len(items) - 1`!).

</td>
</tr>
</table>

---

<a id="lesson-7-2"></a>

### Lesson 7.2: Measuring (`len`), Adding (`push`), and Looping Through Lists
### *Lecția 7.2: Măsurarea (`len`), adăugarea (`push`) și parcurgerea listelor*

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 Essential List Operations

Here is everything you can do with a KlastScript list:

* **Count how many lockers exist:** `len(items)` returns `3`.
* **Swap what's inside one locker:** `items[1] = "lanterna solara"` replaces `"lanterna"` at index `1`.
* **Pack a new item at the end:**  
  `items = push(items, "sticla cu apa")` *(or glue two lists with `+`: `items = items + ["biscuiti"]`!)*.
* **Loop through a list in two ways:**
  1. **Direct loop (`for item in items do`)** — visits every value in order from first to last.
  2. **Index loop (`for i in 0..len(items) do`)** — counts `i = 0, 1, 2...` up to `len(items) - 1`. Having the locker number `i` is pure gold whenever you want to print numbered lines **or look up matching items across two parallel lists**!

</td>
<td width="50%" valign="top">

#### 🇷🇴 Operațiile esențiale cu liste

Iată tot ce poți face cu o listă în KlastScript:

* **Află câte elemente are:** `len(items)` returnează `3`.
* **Înlocuiește conținutul unui dulăpior:** `items[1] = "lanterna solara"` schimbă valoarea de la poziția `1`.
* **Adaugă un obiect nou la coadă:**  
  `items = push(items, "sticla cu apa")` *(sau lipește două liste cu `+`: `items = items + ["biscuiti"]`!)*.
* **Parcurge lista în două moduri cu `for`:**
  1. **Parcurgere directă (`for item in items do`)** — vizitează pe rând fiecare element, de la primul la ultimul.
  2. **Parcurgere după index (`for i in 0..len(items) do`)** — numără `i = 0, 1, 2...` până la `len(items) - 1`. Faptul că știi numărul dulăpiorului `i` este extraordinar de util atunci când vrei să afișezi o listă numerotată **sau să legi între ele două liste paralele**!

</td>
</tr>
</table>

```lua
-- Lesson 7.2: Explorer's Backpack Manager / Rucsacul Exploratorului
-- Save as rucsac.ks and run with: run rucsac.ks

let items = ["busola", "lanterna", "harta"]
print("First locker [0] holds: " + items[0])

-- Upgrade locker [1] and pack two new supplies at the end!
-- Modernizăm dulăpiorul [1] și adăugăm două provizii noi la final!
items[1] = "lanterna solara"
items = push(items, "sticla cu apa")
items = push(items, "biscuiti cu miere")

print("Total items packed / Total obiecte în rucsac: " + str(len(items)))

for i in 0..len(items) do
    print("  Locker [" + str(i) + "] -> " + items[i])
end
```

---

<a id="capstone-ghicitori"></a>

# 🏆 Part 2 Capstone Project: The Riddle Game (`ghicitori.ks`)!
## *Proiectul Final al Părții a 2-a: Jocul Ghicitorilor (`ghicitori.ks`)!*

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 Designing Our Game Like Real Engineers!

It's time to combine **every single skill from Part 2**—`if / elseif / else`, `or`, `for` loops, custom `func` blocks, lists `[...]`, and `dialog_ask` / `dialog_msg` TUI windows—into a complete, polished game called **`ghicitori.ks`** (*The Riddle Quiz*)!

Before typing code, let's sketch our plan:
1. **Parallel Lists (`questions`, `answers`, `answers_cap`):**  
   Locker `[0]` of `questions` holds Riddle #1, and locker `[0]` of `answers` holds the exact answer to Riddle #1! As long as both lists stay in the same order, `questions[i]` and `answers[i]` always belong together.
2. **Two Helper Functions (`func`):**
   * `verifica_raspuns(user_ans, low, cap)` — returns `true` if the player typed the answer with either a lowercase or capital first letter (using `or`!).
   * `calculeaza_rang(scor, total)` — turns the final score into a fun title (*Grand Riddle Master*, *Mochi's Clever Detective*, *Curious Explorer*).
3. **The Quiz Loop (`for i in 0..total do`):**  
   Pops up each riddle inside `dialog_ask`, checks the answer, adds `1` to `scor` when right, and celebrates at the end with a framed **`dialog_msg`** trophy card!

*(Tip: We also pre-loaded an English edition of this game on KlastOS so you can play it right away with `run /examples/en/riddles.ks` or customize your own riddles with `edit riddles.ks`!)*

</td>
<td width="50%" valign="top">

#### 🇷🇴 Cum ne proiectăm jocul ca niște ingineri adevărați!

A sosit momentul să unim **toate superputerile din Partea a 2-a** — decizii `if / elseif / else`, operatorul `or`, bucla `for`, funcții proprii `func`, liste `[...]` și ferestre `dialog_ask` / `dialog_msg` — într-un joc complet și captivant numit **`ghicitori.ks`**!

Înainte să scriem codul, hai să schițăm arhitectura jocului:
1. **Liste paralele (`questions`, `answers`, `answers_cap`):**  
   Dulăpiorul `[0]` din `questions` păstrează Ghicitoarea nr. 1, iar dulăpiorul `[0]` din `answers` păstrează răspunsul corect la Ghicitoarea nr. 1! Cât timp listele au aceeași ordine, `questions[i]` și `answers[i]` formează mereu o pereche perfectă.
2. **Două funcții ajutătoare (`func`):**
   * `verifica_raspuns(user_ans, low, cap)` — returnează `true` dacă jucătorul a scris răspunsul fie cu literă mică, fie cu majusculă (folosind `or`!).
   * `calculeaza_rang(scor, total)` — transformă scorul final într-un titlu onorific (*Mare Maestru al Ghicitorilor*, *Detectiv Isteț al lui Mochi*, *Explorator Curios*).
3. **Bucla concursului (`for i in 0..total do`):**  
   Afișează fiecare ghicitoare cu `dialog_ask`, verifică răspunsul, adună `1` la `scor` pentru fiecare reușită și afișează la final diploma într-o fereastră **`dialog_msg`**!

*(Sfat: Acest joc este deja preinstalat în `/examples/ro/ghicitori.ks` — îl poți juca oricând cu `run /examples/ro/ghicitori.ks` sau îți poți inventa propriile ghicitori cu `edit ghicitori.ks`!)*

</td>
</tr>
</table>

```lua
-- ============================================================================
-- Capstone Project / Proiect Final: Jocul Ghicitorilor (ghicitori.ks)
-- Run with / Rulează cu: run ghicitori.ks  (or: run /examples/en/riddles.ks | sau: run /examples/ro/ghicitori.ks)
-- ============================================================================

-- 1. Function checking if the player's answer matches (lowercase or capitalized)
-- 1. Funcție care verifică răspunsul jucătorului (cu literă mică sau mare)
func verifica_raspuns(raspuns_jucator, varianta_mica, varianta_mare)
    if raspuns_jucator == varianta_mica or raspuns_jucator == varianta_mare then
        return true
    else
        return false
    end
end

-- 2. Function turning the final score into an official Explorer Rank
-- 2. Funcție care transformă scorul final într-un rang oficial
func calculeaza_rang(scor, total)
    if scor == total then
        return "Mare Maestru al Ghicitorilor / Grand Riddle Master!"
    elseif scor >= 3 then
        return "Detectiv Istet al lui Mochi / Mochi's Clever Detective!"
    elseif scor >= 1 then
        return "Explorator Curios / Curious Explorer!"
    else
        return "Ucenic Aventurier - Mai incearca! / Brave Apprentice!"
    end
end

-- 3. Parallel lists storing the riddles and their matching secret answers
-- 3. Liste paralele cu ghicitorile și răspunsurile lor pereche
let questions = [
    "I have hands yet cannot clap; I run all day yet never walk. What am I? / Am limbi, dar nu vorbesc; merg mereu, dar nu pășesc. (EN: clock / RO: ceasul)",
    "What has lots of keys, yet opens no doors? / Ce are multe taste, dar nu deschide nicio ușă? (EN: keyboard / RO: tastatura)",
    "The more you take away from it, the bigger it grows! / Cu cât iei mai mult din ea, cu atât devine mai mare! (EN: hole / RO: groapa)",
    "I have cities, rivers, and mountains, yet zero water or trees! / Am orașe, râuri și munți, dar niciun strop de apă! (EN: map / RO: harta)",
    "At what index number does every KlastScript list start? / La ce număr începe orice listă în KlastScript?"
]

let answers_ro = ["ceasul", "tastatura", "groapa", "harta", "0"]
let answers_en = ["clock", "keyboard", "hole", "map", "zero"]

let total = len(questions)
let scor = 0

dialog_msg(
    "Riddle Quiz / Jocul Ghicitorilor",
    "Mochi prepared " + str(total) + " riddles for you! Answer in English or Romanian! / Răspunde în română sau engleză!"
)

-- 4. Loop from index 0 up to total - 1
-- 4. Parcurgem ghicitorile de la indexul 0 până la total - 1
for i in 0..total do
    let nr = i + 1
    let header = "Riddle / Ghicitoarea " + str(nr) + " / " + str(total)
    let guess = dialog_ask(header, questions[i])

    if verifica_raspuns(guess, answers_ro[i], answers_en[i]) then
        scor = scor + 1
        print("[#" + str(nr) + "] Correct / Corect! -> Score: " + str(scor))
        dialog_msg("Bravo!", "Spot on! / Exact! (" + answers_ro[i] + " / " + answers_en[i] + ")")
    else
        print("[#" + str(nr) + "] Answered: '" + guess + "' | Expected: " + answers_ro[i] + " / " + answers_en[i])
        dialog_msg("Almost! / Aproape!", "Mochi's answer was: " + answers_ro[i] + " (" + answers_en[i] + ")")
    end
end

-- 5. Present the final rank inside a framed dialog_msg trophy card!
-- 5. Afișăm rangul final într-o fereastră dialog_msg!
let rang = calculeaza_rang(scor, total)
let summary = "Score / Scor: " + str(scor) + " / " + str(total) + " — " + rang
dialog_msg("Final Rank / Clasament Final", summary)
print("=== " + summary + " ===")
```

---

<a id="part2-challenges"></a>

## 🌟 Mochi's Part 2 Bonus Challenges / *Provocările Bonus ale lui Mochi*

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 Level Up Your Projects!
Want to stretch your new superpowers? Pick one (or all three!) of Mochi's workshop upgrades below and build it in `KlastEdit`:

</td>
<td width="50%" valign="top">

#### 🇷🇴 Du proiectele tale la nivelul următor!
Vrei să îți pui la încercare noile superputeri? Alege una (sau pe toate trei!) dintre provocările de mai jos și construiește-o în `KlastEdit`:

</td>
</tr>
</table>

### ✂️ Bonus Challenge 1: Rock, Paper, Scissors vs. Mochi! / *Piatră, Hârtie, Foarfecă împotriva lui Mochi!*

<table>
<tr>
<td width="50%" valign="top">

**🇬🇧 Mission:**  
Store `let moves = ["Rock", "Paper", "Scissors"]`. Let the player pick their move with `dialog_choice(...)` (which returns `0`, `1`, or `2`), let Mochi pick randomly with `let mochi = rand_int(0, 2)`, and write a function `judge(p, m)` using `if / elseif / else` and `and / or` to crown the winner!

</td>
<td width="50%" valign="top">

**🇷🇴 Misiune:**  
Creează lista `let mutari = ["Piatră", "Hârtie", "Foarfecă"]`. Lasă jucătorul să aleagă cu `dialog_choice(...)` (care returnează `0`, `1` sau `2`), lasă-l pe Mochi să aleagă aleatoriu cu `let mochi = rand_int(0, 2)` și scrie o funcție `arbitru(j, m)` cu `if / elseif / else` și `and / or` care anunță câștigătorul!

</td>
</tr>
</table>

<details>
<summary>💡 <strong>Hint for Bonus Challenge 1 / Indiciu pentru Provocarea 1</strong></summary>

```lua
func judge(p, m)
    if p == m then
        return "Draw! / Egalitate!"
    elseif (p == 0 and m == 2) or (p == 1 and m == 0) or (p == 2 and m == 1) then
        return "You win! / Ai câștigat!"
    else
        return "Mochi wins! / Mochi a câștigat!"
    end
end

let moves = ["Rock / Piatră", "Paper / Hârtie", "Scissors / Foarfecă"]
let p = dialog_choice("Duel", "Choose your move / Alege:", moves)
let m = rand_int(0, 2)
dialog_msg("Result / Rezultat", "You: " + moves[p] + " | Mochi: " + moves[m] + " -> " + judge(p, m))
```

</details>

---

### 🏅 Bonus Challenge 2: Champion Score Finder (`find_max`) / *Căutătorul Scorului Maxim (`find_max`)*

<table>
<tr>
<td width="50%" valign="top">

**🇬🇧 Mission:**  
Write a function `find_max(scores)` that receives a non-empty list of numbers (like `[42, 89, 17, 95, 63]`), starts with `let best = scores[0]`, loops through every number in `scores`, updates `best` whenever it spots a bigger number, and `return`s the highest score!

</td>
<td width="50%" valign="top">

**🇷🇴 Misiune:**  
Scrie o funcție `find_max(scores)` care primește o listă de numere (de exemplu `[42, 89, 17, 95, 63]`), pornește cu `let best = scores[0]`, parcurge toată lista cu `for`, actualizează `best` ori de câte ori găsește un număr mai mare și returnează cu `return` scorul campion!

</td>
</tr>
</table>

<details>
<summary>💡 <strong>Hint for Bonus Challenge 2 / Indiciu pentru Provocarea 2</strong></summary>

```lua
func find_max(scores)
    let best = scores[0]
    for s in scores do
        if s > best then
            best = s
        end
    end
    return best
end

let high_scores = [42, 89, 17, 95, 63]
print("Champion score / Scorul campion: " + str(find_max(high_scores)))
```

</details>

---

### 🧩 Bonus Challenge 3: Upgrade `ghicitori.ks` with a Second-Chance Hint! / *Adaugă un Indiciu și A Doua Șansă în `ghicitori.ks`!*

<table>
<tr>
<td width="50%" valign="top">

**🇬🇧 Mission:**  
Add a parallel `let hints = [...]` list to `ghicitori.ks`! When a player misses a riddle on their first try, show `hints[i]` inside a `dialog_msg` box and give them **one second chance** with `dialog_ask` to earn the point!

</td>
<td width="50%" valign="top">

**🇷🇴 Misiune:**  
Adaugă în `ghicitori.ks` o listă paralelă `let hints = [...]` cu câte un indiciu pentru fiecare ghicitoare! Dacă jucătorul greșește din prima încercare, afișează indiciul `hints[i]` cu `dialog_msg` și oferă-i **a doua șansă** cu `dialog_ask` ca să câștige punctul!

</td>
</tr>
</table>

<details>
<summary>💡 <strong>Hint for Bonus Challenge 3 / Indiciu pentru Provocarea 3</strong></summary>

```lua
-- Inside your 'else' branch when the first guess didn't match:
dialog_msg("Hint / Indiciu", hints[i])
let second_try = dialog_ask(header + " (2nd Chance)", questions[i])
if verifica_raspuns(second_try, answers_ro[i], answers_en[i]) then
    scor = scor + 1
    dialog_msg("Saved! / Salvat!", "Awesome recovery on your second try!")
end
```

</details>

---

<table>
<tr>
<td width="50%" valign="top">

### 📐 Ready for Part 3?
Incredible work! You can now write structured programs with branching logic, `while` and `for` loops, modular `func` blocks, and dynamic lists—the core toolkit of every programmer on Earth!

In [**Part 3**](03_math_and_geometry.md), Mochi opens the **Visual Mathematics & Plane Geometry Lab** (`geo_*`): plotting Cartesian `(X, Y)` treasure maps, measuring triangles, rectangles, and concentric circles, building a night-sky constellation map and bouncing-ball animation, plus a 1-page **KlastScript Quick Reference Cheat Sheet**!

</td>
<td width="50%" valign="top">

### 📐 Pregătit pentru Partea a 3-a?
Felicitări din toată inima! Acum știi să construiești programe adevărate cu ramificații logice, bucle `while` și `for`, funcții modulare `func` și liste dinamice — trusa de bază a oricărui programator din lume!

În [**Partea a 3-a**](03_math_and_geometry.md), Mochi îți deschide **Laboratorul de Matematică Vizuală și Geometrie Plană** (`geo_*`): vei desena hărți cu axe carteziene `(X, Y)`, triunghiuri, dreptunghiuri și cercuri concentrice, constelații și animații cu mingea săltăreață, plus **Fișa Rapidă de Referință KlastScript**!

</td>
</tr>
</table>

<div align="center">

[**⬅️ Part 1: Stories & Basics (`01_story_and_basics.md`)**](01_story_and_basics.md) &nbsp;•&nbsp; [**➡️ Continue to Part 3: Visual Math & Plane Geometry (`03_math_and_geometry.md`)**](03_math_and_geometry.md)

</div>
