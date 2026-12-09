# Descoperă Programarea cu KlastScript și Mochi

**Partea a 2-a: Decizii, Bucle, Funcții și Liste**

---

### Bine ai revenit în Atelierul lui Mochi!

În [**Partea 1**](01_story_and_basics.md) ai descoperit cum au învățat oamenii mașinile să urmeze algoritmi, ai explorat **KlastOS**, ai învățat să navighezi prin **`KlastWM`** și prin arborele de fișiere, ai păstrat valori în **cutiuțe cu memorie** (`let`) și ai creat programe interactive cu `print`, `input` și ferestre de dialog!

Până acum însă, programele noastre au mers mereu drept înainte, de la prima linie până la ultima — ca un tren pe o singură șină, fără macazuri.

În **Partea a 2-a** vei debloca **cele patru superputeri** din spatele oricărui joc, robot sau aplicații adevărate:
1. **Deciziile (`if / then / else`)** — programul tău învață să aleagă între mai multe drumuri!
2. **Buclele (`while` și `for`)** — repetarea acțiunilor fără strop de plictiseală!
3. **Funcțiile (`func`)** — construirea propriilor tale comenzi reutilizabile, ca piesele Lego!
4. **Listele (`[...]`)** — organizarea unui rucsac întreg de obiecte, scoruri și ghicitori!

# Capitolul 5: Luarea deciziilor (`if / then / else`)

### Lecția 5.1: Ramificații și operatori de comparare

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

> [!IMPORTANT]
> **🛟 Plasă de siguranță — `=` față de `==` (Capcana nr. 1 de evitat!)**
> Un singur semn egal (`let scor = 10`) **pune** numărul `10` în cutiuța `scor`. Două semne egal (`if scor == 10 then`) **întreabă** dacă în cutiuță se află `10`, fără să îi schimbe conținutul! Ori de câte ori scrii o condiție după `if`, verifică să ai două semne egal (`==`).

```lua
-- Lecția 5.1: Consilierul Meteo
-- Salvează ca meteo.ks și rulează cu: run meteo.ks

let temp = input_num("Temperatura de afară (°C): ")

if temp < 0 then
    print("Brrr! Îngheț! Pune-ți geaca groasă, fularul și mănușile!")
elseif temp < 18 then
    print("E răcoare — un hanorac este alegerea perfectă!")
else
    print("Cald și senin! Vreme excelentă de explorat afară!")
end
```

---

### Lecția 5.2: Combinarea condițiilor (`and`, `or`, `not`)

Ce facem dacă un montagne russe din parcul de aventură are **două** reguli în același timp — trebuie să ai cel puțin `130` cm înălțime **ȘI** să ai bilet valid?

KlastScript îți oferă trei **operatori logici** foarte ușor de citit pentru a lega condițiile între ele:

* **`and` (*și*)** — **Ambele** condiții trebuie să fie `true`. Dacă măcar una este `false`, rezultatul întreg devine `false`.
  * *Exemplu:* `inaltime >= 130 and are_bilet == true`
* **`or` (*sau*)** — **Cel puțin una** dintre condiții trebuie să fie `true`. Rezultatul e `false` doar când *amândouă* sunt `false`.
  * *Exemplu:* `zi == "Sambata" or zi == "Duminica"`
* **`not` (*nu*)** — **Inversează** valoarea! `not true` devine `false`, iar `not false` devine `true`.
  * *Exemplu:* `if not usa_incuiata then`

> [!TIP]
> **💡 Știați că? — Cine a inventat logica booleană?**
> În 1847, matematicianul autodidact **George Boole** a descoperit că raționamentele noastre de tip „adevărat sau fals” (`ȘI`, `SAU`, `NU`) ascultă de reguli matematice exacte! Peste aproape un secol, inginerul Claude Shannon a demonstrat că întrerupătoarele electrice (`PORNIT = true`, `OPRIT = false`) pot executa logica lui Boole cu viteza luminii — dând naștere tuturor procesoarelor moderne și tipului de date **`Bool`**!

```lua
-- Lecția 5.2: Portarul Montagne-Russe-ului Spațial

let inaltime = input_num("Înălțimea ta în cm: ")
let permis = input("Ai permis VIP? (da/nu): ")

let este_vip = permis == "da"

if inaltime >= 130 and este_vip then
    print("Culoarul VIP deschis! Distracție plăcută în Racheta Spațială!")
elseif inaltime >= 130 and not este_vip then
    print("Bine ai venit la îmbarcarea standard!")
else
    print("Siguranța pe primul loc! Încearcă Mini-Rachetele lui Mochi de alături!")
end
```

---

### Lecția 5.3: Mini-aventură — „Răscrucea din Pădure” (`dialog_choice`)

![Fereastră `dialog_choice` în KlastOS (alege cu săgețile Sus/Jos sau tastele numerice, confirmă cu Enter)](../../assets/screenshots/tui_dialog_choice.png)

*Fereastră `dialog_choice` în KlastOS (alege cu săgețile Sus/Jos sau tastele numerice, confirmă cu Enter)*

#### Cum funcționează `dialog_choice`

Hai să combinăm `if / elseif / else` cu cea mai grozavă funcție TUI pentru jocuri de aventură din KlastScript:

`dialog_choice(titlu, intrebare, lista_optiuni)`

* Îi oferi un **titlu** de fereastră, o **întrebare** și o **listă de variante** între paranteze pătrate `[...]`.
* KlastOS desenează un meniu interactiv în care jucătorul mută cursorul cu săgețile **`Sus` / `Jos`** (sau apasă tastele `1`, `2`, `3`...) și confirmă cu **`Enter`**.
* **Ce valoare returnează?** Un număr întreg (`Int`) care indică opțiunea aleasă, **numărând de la `0`**:
  * Prima opțiune → **`0`**
  * A doua opțiune → **`1`**
  * A treia opțiune → **`2`**

Hai să construim **„Răscrucea din Pădure”** — o mini-aventură interactivă în două acte, în care alegerile tale schimbă finalul poveștii!

```lua
-- Lecția 5.3: Răscrucea din Pădure
-- Salvează ca padure.ks și rulează cu: run padure.ks

let erou = dialog_ask("Pădurea Fermecată", "Numele exploratorului:")
if len(erou) == 0 then
    erou = "Alex"
end

let poteca = dialog_choice(
    "Răscrucea din Pădure",
    erou + ", trei poteci acoperite cu mușchi se deschid în față. Pe care o alegi?",
    [
        "Podul de Cristal",
        "Peștera Șoaptelor",
        "Căsuța din Copac a lui Mochi"
    ]
)

if poteca == 0 then
    -- Jucătorul a ales opțiunea [1] (indexul 0): Podul de Cristal
    let actiune = dialog_choice(
        "Podul de Cristal",
        "Un paznic prietenos al râului îți cere parola magică pentru a trece!",
        [
            "Spune 'Algoritm!'",
            "Încearcă să sari peste râu"
        ]
    )
    if actiune == 0 then
        dialog_msg("Victorie!", "Podul strălucește în albastru! Treci în siguranță și găsești Busola de Aur!")
    else
        dialog_msg("Pleosc!", "Ți-ai udat bocancii, " + erou + ", dar o vidră simpatică îți oferă un prosop călduros!")
    end
elseif poteca == 1 then
    -- Jucătorul a ales opțiunea [2] (indexul 1): Peștera Șoaptelor
    dialog_msg("Ecoul Străvechi", "În peșteră, cristalele luminoase dezvăluie codul secret al Adei Lovelace! +50 Înțelepciune!")
else
    -- Jucătorul a ales opțiunea [3] (indexul 2): Căsuța din Copac
    dialog_msg("Clătite Calde!", "Mochi te întâmpină în căsuța din copac cu cacao caldă și clătite cu afine!")
end

print("Aventură încheiată de: " + erou)
```

---

# Capitolul 6: Puterea repetiției (Buclele `while` și `for`)

### Lecția 6.1: De ce calculatoarele nu se plictisesc și numărătoarea cu `for`

Imaginează-ți că cineva te-ar ruga să calculezi pe hârtie tabla înmulțirii cu `17`, până la `17 × 50`. Pe la al doisprezecelea rând, mâna ți-ar obosi și gândul ți-ar zbura la joacă!

Calculatoarele **adoră** repetiția. Un grup de instrucțiuni care se repetă iar și iar se numește **buclă** (*loop*, fiindcă execuția se întoarce mereu sus, la începutul blocului!). KlastScript are două feluri de bucle, fiecare potrivită pentru altă situație:

1. **Bucla `for` (*pentru*)** — când știi **dinainte** prin câte numere sau elemente vrei să treci.
2. **Bucla `while` (*cât timp*)** — când vrei să repeți acțiunea **atâta timp cât** o condiție rămâne adevărată (`true`), chiar dacă nu știi dinainte dacă va dura 2 încercări sau 20!

##### Intervalele unei bucle `for` (`..` față de `..=`)
Privește cât de limpede se scrie o buclă `for` în KlastScript:
* **`for i in 1..=10 do ... end`** *(cu `=`)* numără **inclusiv** de la `1` până la **`10` inclusiv** (`1, 2, 3, ..., 10`).
* **`for i in 0..5 do ... end`** *(fără `=`)* numără de la `0` și se oprește **chiar înainte de `5`** (`0, 1, 2, 3, 4` — în total tot cinci pași!). Vei vedea în **Capitolul 8** de ce `0..len(lista)` este ideal pentru liste!

```lua
-- Lecția 6.1: Generatorul Tablei Înmulțirii!
-- Salvează ca tabla.ks și rulează cu: run tabla.ks

let n = input_num("Alege orice număr pentru tabla înmulțirii: ")

print("=== Tabla înmulțirii cu " + str(n) + " ===")
for pas in 1..=10 do
    let produs = n * pas
    print("  " + str(n) + " x " + str(pas) + " = " + str(produs))
end
print("Gata într-o clipită!")
```

---

### Lecția 6.2: Bucla `while` și numerele aleatoare (`rand_int`)

Cum funcționează o buclă **`while`** (*cât timp*)?

```lua
while baterie < 100 do
    baterie = baterie + 25
end
```

Înainte de fiecare tură, KlastScript verifică condiția scrisă între `while` și `do`:
1. Dacă acea condiție este **`true`** (*adevărată*), execută liniile dintre `do ... end`, apoi sare înapoi sus ca să verifice din nou condiția!
2. În clipa în care condiția devine **`false`** (*falsă*), bucla se încheie și programul continuă după `end`.

> [!IMPORTANT]
> **🛟 Plasă de siguranță — Ce fac dacă bucla `while` nu se mai oprește?**
> Oricărui programator i se întâmplă uneori să uite să modifice variabila din interiorul buclei și să creeze o **buclă infinită** (`while baterie < 100 do` fără să adune nimic la `baterie`!). În KlastOS ești 100% în siguranță: datorită planificatorului cooperativ, **apasă oricând `Ctrl+C`** ca să oprești instantaneu scriptul! De asemenea, poți ieși anticipat din orice buclă direct din cod folosind cuvântul **`break`**.

##### Un strop de surpriză cu `rand_int(min, max)`
Jocurile ar fi plictisitoare dacă numărul secret ar fi mereu `42`! Apelând **`rand_int(1, 100)`**, îi cerem lui KlastScript să aleagă la întâmplare un număr întreg între `1` și `100` (inclusiv capetele).

---

### Lecția 6.3: Jocul clasic — „Ghicește Numărul Secret”

#### Cum funcționează jocul nostru
Hai să construim unul dintre cele mai îndrăgite jocuri din istoria informaticii (deja preinstalat pe cardul KlastOS în `/examples/ro/ghiceste_numarul.ks`!):
1. Mochi alege în secret `let secret = rand_int(1, 100)`.
2. Numărăm încercările cu `let incercari = 0` și ținem minte starea `let ghicit = false`.
3. **`while not ghicit do`** (*cât timp nu a fost ghicit*):
   * Cerem un număr cu `input_num(...)` și creștem `incercari = incercari + 1`.
   * Folosim `if / elseif / else` ca să dăm indiciul **„Prea mic!”**, **„Prea mare!”**, sau să punem `ghicit = true` la victorie!

```lua
-- Lecția 6.3: Ghicește Numărul Secret (1..100)
-- Încearcă oricând și versiunea preinstalată: run /examples/ro/ghiceste_numarul.ks

print("=== Ghicește Numărul Secret al lui Mochi (1..100) ===")

let secret = rand_int(1, 100)
let incercari = 0
let ghicit = false

while not ghicit do
    let numar = input_num("Încercarea ta (1..100): ")
    incercari = incercari + 1

    if numar < secret then
        print("  -> Prea mic! Încearcă un număr mai mare.")
    elseif numar > secret then
        print("  -> Prea mare! Încearcă un număr mai mic.")
    else
        ghicit = true
        let mesaj = "Bravo! Numărul secret era " + str(secret) + " — ghicit din " + str(incercari) + " încercări!"
        dialog_msg("Câștigător!", mesaj)
    end
end
```

> [!TIP]
> **💡 Știați că? — Strategia secretă: Căutarea binară!**
> Știai că poți câștiga garantat jocul `1..100` din **cel mult 7 încercări**, indiferent ce număr a ales Mochi? Secretul este să alegi mereu **mijlocul** intervalului rămas! Începe cu `50` (înjurmătățești 100 de variante la 50!), apoi `25` sau `75` (rămân 25!)... Fiindcă $2^7 = 128 > 100$, înjumătățind mereu căutarea găsești *orice* număr în maximum 7 pași. În informatică, acest algoritm celebru se numește **Căutare Binară** (*Binary Search*)!

---

# Capitolul 7: Construiește propriile piese Lego — Funcții și parametri (`func`)

![Mini-mașinăria de funcții a lui Mochi: introduci parametrul `20` prin pâlnia `in`, rotițele din `func` lucrează, iar rezultatul `68` iese pe toboganul `return`!](../../assets/manual/ch6_function_machine.jpg)

*Mini-mașinăria de funcții a lui Mochi: introduci parametrul `20` prin pâlnia `in`, rotițele din `func` lucrează, iar rezultatul `68` iese pe toboganul `return`!*

### Lecția 7.1: Mini-mașinării reutilizabile (`func`, parametri și `return`)

Imaginează-ți că asamblezi o navă spațială mare din Lego, cu patru motoare identice. Ai prefera să improvizezi de la zero fiecare motor într-o grămadă uriașă de piese, sau să proiectezi **un singur** modul clar de motor și să îl folosești ori de câte ori ai nevoie?

În programare, **funcțiile** sunt propriile tale module Lego — mini-mașinării reutilizabile pe care le construiești o singură dată și le apelezi de oricâte ori dorești!

Privește mașinăria `func` din lemn a lui Mochi din ilustrația de mai sus — orice funcție are trei părți ușor de recunoscut:

1. **Numele (`func celsius_in_fahrenheit`)** — plăcuța de pe partea din față a mașinăriei, care spune clar ce treabă face.
2. **Parametrii (`(c)`)** — pâlnia de intrare (`in`) din stânga! Parametrii sunt cutiuțe-variabile speciale care primesc ingredientele pe care le torni în mașinărie de fiecare dată când o pornești. *(O funcție poate avea 0, 1, 2 sau mai mulți parametri despărțiți prin virgulă!)*
3. **Rezultatul (`return ...`)** — toboganul de ieșire din dreapta! În clipa în care KlastScript întâlnește `return`, mașinăria trimite rezultatul final exact în locul din program de unde a fost chemată.

> [!IMPORTANT]
> **🛟 Plasă de siguranță — „Am scris `func ... end`, am rulat fișierul și nu s-a afișat nimic!”**
> Când scrii `func salut() ... end`, doar **construiești planul** mașinăriei pe bancul de lucru! Ca mașinăria să pornească efectiv, nu uita să o **apelezi** pe nume cu paranteze **`salut()`** pe o linie ulterioară din program.

---

### Lecția 7.2: Convertor de temperatură, duel cu zaruri și programe modulare

#### Trei rețete de funcții, pas cu pas

Hai să construim trei mini-mașinării utile și să vedem cât de frumos se îmbină între ele:

1. **`celsius_in_fahrenheit(c)`** — Transformă gradele Celsius (`°C`) în grade Fahrenheit (`°F`) folosind formula $(c \times 9) / 5 + 32$. Introduci `20`, iar pe toboganul `return` iese `68` — exact ca în desenul lui Mochi!
2. **`arunca_zar(fete)`** — Un aruncător universal de zaruri! Îi dai `6` pentru un zar obișnuit cu 6 fețe, `20` pentru un zar de aventură sau `100` pentru un scor procentual.
3. **Modularizarea unui program** — Observă cum funcția `joaca_runda(nume_jucator)` apelează la rândul ei `arunca_pereche()`, păstrând programul principal scurt, ordonat și foarte ușor de înțeles!

> [!TIP]
> **💡 Știați că? — Regula de aur „DRY” (*Nu te repeta!*)**
> Programatorii profesioniști au o deviză celebră: **DRY** (*Don't Repeat Yourself* — „Nu te repeta”). De câte ori observi că ai copia aceleași 6 linii de cod în trei locuri diferite, transformă-le într-o funcție `func`! Dacă vei dori mai târziu să îmbunătățești formula, o modifici într-un **singur** loc, nu în trei.

```lua
-- Lecția 7.2A: Mașinăria de Convertit Temperatura
-- Salvează ca temp_machine.ks și rulează cu: run temp_machine.ks

func celsius_in_fahrenheit(c)
    let f = (c * 9) / 5 + 32
    return f
end

-- Acum refolosim mașinăria cu trei valori diferite!
print("0°C  (Înghețul apei)   = " + str(celsius_in_fahrenheit(0)) + "°F")
print("20°C (Camera lui Mochi)= " + str(celsius_in_fahrenheit(20)) + "°F")
print("100°C (Fierberea apei) = " + str(celsius_in_fahrenheit(100)) + "°F")
```

```lua
-- Lecția 7.2B: Duelul Modular al Zarurilor cu Mochi!
-- Salvează ca duel_zaruri.ks și rulează cu: run duel_zaruri.ks

-- Piesa Lego 1: Aruncă un zar cu 'fete' fețe
func arunca_zar(fete)
    return rand_int(1, fete)
end

-- Piesa Lego 2: Aruncă două zaruri cu 6 fețe și returnează suma lor
func arunca_pereche()
    let z1 = arunca_zar(6)
    let z2 = arunca_zar(6)
    return z1 + z2
end

-- Piesa Lego 3: Joacă o rundă amicală împotriva lui Mochi
func joaca_runda(nume_jucator)
    let total_jucator = arunca_pereche()
    let total_mochi = arunca_pereche()

    print(nume_jucator + " a dat: " + str(total_jucator) + " | Mochi a dat: " + str(total_mochi))

    if total_jucator > total_mochi then
        return nume_jucator + " câștigă runda!"
    elseif total_mochi > total_jucator then
        return "Mochi câștigă runda! Miau!"
    else
        return "Egalitate!"
    end
end

-- Programul principal: scurt, curat și ușor de citit!
let erou = input("Numele jucătorului: ")
for nr_runda in 1..=3 do
    print("--- Runda " + str(nr_runda) + " ---")
    print("  -> " + joaca_runda(erou))
end
```

---

# Capitolul 8: Rucsacuri pline cu date — Liste / Vectori (`[...]`)

![O listă KlastScript este un șir de dulăpioare numerotate începând de la `[0]`: `obiecte[0]` păstrează busola, `obiecte[1]` lanterna, iar `obiecte[2]` harta!](../../assets/manual/ch7_list_lockers.jpg)

*O listă KlastScript este un șir de dulăpioare numerotate începând de la `[0]`: `obiecte[0]` păstrează busola, `obiecte[1]` lanterna, iar `obiecte[2]` harta!*

### Lecția 8.1: Dulăpioare numerotate începând de la `0`

Să presupunem că îți pregătești rucsacul de explorator pentru o drumeție pe munte sau că vrei să păstrezi 20 de întrebări pentru un joc. Să creezi variabile separate `obiect1`, `obiect2`, `obiect3`, ..., `obiect20` ar deveni rapid foarte încâlcit — și nici nu le-ai putea parcurge cu o buclă!

În schimb, KlastScript îți permite să păstrezi un șir ordonat de valori într-o **Listă** (numită adesea și **Vector** în informatică), folosind paranteze pătrate **`[ ]`** și virgule:

```lua
let obiecte = ["busola", "lanterna", "harta"]
```

Privește cele trei dulăpioare din lemn ale lui Mochi din ilustrația de mai sus:
* Fiecare dulăpior are un **număr de ordine (index)** pe etichetă: **`[0]`**, **`[1]`**, **`[2]`**.
* **Stai puțin — de ce începe numărătoarea de la `0` și nu de la `1`?!**  
  Gândește-te la index ca la **„câți pași faci plecând de la primul dulăpior”**:
  * **`obiecte[0]`** → 0 pași față de început → `"busola"`
  * **`obiecte[1]`** → 1 pas față de început → `"lanterna"`
  * **`obiecte[2]`** → 2 pași față de început → `"harta"`

Fiindcă pornim de la `0`, o listă cu **`3`** elemente are întotdeauna dulăpioarele **`0`, `1` și `2`** (ultimul dulăpior este mereu la poziția `len(obiecte) - 1`!).

> [!TIP]
> **💡 Știați că? — Aproape toate limbajele de programare numără de la `0`!**
> În memoria RAM a plăcuței Raspberry Pi, elementele unei liste sunt așezate unul lângă altul. Calculatorul găsește instantaneu orice căsuță calculând `adresa_de_start + index` — așadar primul element are deplasarea `0`! De aceea C, Python, Rust, JavaScript și KlastScript încep listele la `[0]`.

> [!IMPORTANT]
> **🛟 Plasă de siguranță — Cum eviți eroarea „un pas peste capăt”!**
> Dacă lista `obiecte` are `3` elemente (`[0]`, `[1]`, `[2]`), încercarea de a citi `obiecte[3]` caută un dulăpior care nu există! Când parcurgi o listă după index, scrie mereu **`for i in 0..len(obiecte) do`** (cu două puncte `..`, fără `=`): KlastScript va număra `0, 1, 2` și se va opri exact înainte de `3`!

---

### Lecția 8.2: Măsurarea (`len`), adăugarea (`push`) și parcurgerea listelor

#### Operațiile esențiale cu liste

Iată tot ce poți face cu o listă în KlastScript:

* **Află câte elemente are:** `len(obiecte)` returnează `3`.
* **Înlocuiește conținutul unui dulăpior:** `obiecte[1] = "lanterna solara"` schimbă valoarea de la poziția `1`.
* **Adaugă un obiect nou la coadă:**  
  `obiecte = push(obiecte, "sticla cu apa")` *(sau lipește două liste cu `+`: `obiecte = obiecte + ["biscuiti"]`!)*.
* **Parcurge lista în două moduri cu `for`:**
  1. **Parcurgere directă (`for obiect in obiecte do`)** — vizitează pe rând fiecare element, de la primul la ultimul.
  2. **Parcurgere după index (`for i in 0..len(obiecte) do`)** — numără `i = 0, 1, 2...` până la `len(obiecte) - 1`. Faptul că știi numărul dulăpiorului `i` este extraordinar de util atunci când vrei să afișezi o listă numerotată **sau să legi între ele două liste paralele**!

```lua
-- Lecția 8.2: Rucsacul Exploratorului
-- Salvează ca rucsac.ks și rulează cu: run rucsac.ks

let obiecte = ["busola", "lanterna", "harta"]
print("Primul dulăpior [0] păstrează: " + obiecte[0])

-- Modernizăm dulăpiorul [1] și adăugăm două provizii noi la final!
obiecte[1] = "lanterna solara"
obiecte = push(obiecte, "sticla cu apa")
obiecte = push(obiecte, "biscuiti cu miere")

print("Total obiecte în rucsac: " + str(len(obiecte)))

for i in 0..len(obiecte) do
    print("  Dulăpior [" + str(i) + "] -> " + obiecte[i])
end
```

---

# Proiectul Final al Părții a 2-a: Jocul Ghicitorilor (`ghicitori.ks`)!

#### Cum ne proiectăm jocul ca niște ingineri adevărați!

A sosit momentul să unim **toate superputerile din Partea a 2-a** — decizii `if / elseif / else`, operatorul `or`, bucla `for`, funcții proprii `func`, liste `[...]` și ferestre `dialog_ask` / `dialog_msg` — într-un joc complet și captivant numit **`ghicitori.ks`**!

Înainte să scriem codul, hai să schițăm arhitectura jocului:
1. **Liste paralele (`intrebari`, `raspunsuri_mici`, `raspunsuri_mari`):**  
   Dulăpiorul `[0]` din `intrebari` păstrează Ghicitoarea nr. 1, iar dulăpiorul `[0]` din `raspunsuri_mici` păstrează răspunsul corect la Ghicitoarea nr. 1! Cât timp listele au aceeași ordine, `intrebari[i]` și `raspunsuri_mici[i]` formează mereu o pereche perfectă.
2. **Două funcții ajutătoare (`func`):**
   * `verifica_raspuns(user_ans, low, cap)` — returnează `true` dacă jucătorul a scris răspunsul fie cu literă mică, fie cu majusculă (folosind `or`!).
   * `calculeaza_rang(scor, total)` — transformă scorul final într-un titlu onorific (*Mare Maestru al Ghicitorilor*, *Detectiv Isteț al lui Mochi*, *Explorator Curios*).
3. **Bucla concursului (`for i in 0..total do`):**  
   Afișează fiecare ghicitoare cu `dialog_ask`, verifică răspunsul, adună `1` la `scor` pentru fiecare reușită și afișează la final diploma într-o fereastră **`dialog_msg`**!

*(Sfat: Acest joc este deja preinstalat în `/examples/ro/ghicitori.ks` — îl poți juca oricând cu `run /examples/ro/ghicitori.ks` sau îți poți inventa propriile ghicitori cu `edit ghicitori.ks`!)*

```lua
-- ============================================================================
-- Proiect Final: Jocul Ghicitorilor (ghicitori.ks)
-- Rulează cu: run ghicitori.ks  (sau: run /examples/ro/ghicitori.ks)
-- ============================================================================

-- 1. Funcție care verifică răspunsul jucătorului (cu literă mică sau mare)
func verifica_raspuns(raspuns_jucator, varianta_mica, varianta_mare)
    if raspuns_jucator == varianta_mica or raspuns_jucator == varianta_mare then
        return true
    else
        return false
    end
end

-- 2. Funcție care transformă scorul final într-un rang oficial
func calculeaza_rang(scor, total)
    if scor == total then
        return "Mare Maestru al Ghicitorilor!"
    elseif scor >= 3 then
        return "Detectiv Isteț al lui Mochi!"
    elseif scor >= 1 then
        return "Explorator Curios!"
    else
        return "Ucenic Aventurier — Mai încearcă!"
    end
end

-- 3. Liste paralele cu ghicitorile și răspunsurile lor pereche
let intrebari = [
    "Am limbi, dar nu vorbesc; merg toată ziua, dar nu pășesc. Cine sunt? (articulat, ex: ceasul)",
    "Ce are o mulțime de taste, dar nu deschide nicio ușă? (un cuvânt)",
    "Cu cât iei mai mult din ea, cu atât devine mai mare! Ce este? (un cuvânt)",
    "Am orașe, râuri și munți, dar niciun strop de apă și niciun copac! Ce sunt?",
    "La ce număr de index începe orice listă în KlastScript?"
]

let raspunsuri_mici = ["ceasul", "tastatura", "groapa", "harta", "0"]
let raspunsuri_mari = ["Ceasul", "Tastatura", "Groapa", "Harta", "zero"]

let total = len(intrebari)
let scor = 0

dialog_msg(
    "Jocul Ghicitorilor",
    "Mochi ți-a pregătit " + str(total) + " ghicitori! Scrie câte un cuvânt drept răspuns."
)

-- 4. Parcurgem ghicitorile de la indexul 0 până la total - 1
for i in 0..total do
    let nr = i + 1
    let titlu = "Ghicitoarea " + str(nr) + " / " + str(total)
    let incercare = dialog_ask(titlu, intrebari[i])

    if verifica_raspuns(incercare, raspunsuri_mici[i], raspunsuri_mari[i]) then
        scor = scor + 1
        print("[#" + str(nr) + "] Corect! -> Scor: " + str(scor))
        dialog_msg("Bravo!", "Exact! Răspunsul este '" + raspunsuri_mici[i] + "'!")
    else
        print("[#" + str(nr) + "] Răspuns: '" + incercare + "' | Corect era: " + raspunsuri_mici[i])
        dialog_msg("Aproape!", "Răspunsul căutat de Mochi era: " + raspunsuri_mici[i])
    end
end

-- 5. Afișăm rangul final într-o fereastră dialog_msg!
let rang = calculeaza_rang(scor, total)
let rezumat = "Scor: " + str(scor) + " / " + str(total) + " — " + rang
dialog_msg("Clasament Final", rezumat)
print("=== " + rezumat + " ===")
```

---

## Provocările Bonus ale lui Mochi

#### Du proiectele tale la nivelul următor!
Vrei să îți pui la încercare noile superputeri? Alege una (sau pe toate trei!) dintre provocările de mai jos și construiește-o în `KlastEdit`:

### Provocarea 1: Piatră, Hârtie, Foarfecă împotriva lui Mochi!

**Misiune:**
Creează lista `let mutari = ["Piatră", "Hârtie", "Foarfecă"]`. Lasă jucătorul să aleagă cu `dialog_choice(...)` (care returnează `0`, `1` sau `2`), lasă-l pe Mochi să aleagă aleatoriu cu `let mochi = rand_int(0, 2)` și scrie o funcție `arbitru(j, m)` cu `if / elseif / else` și `and / or` care anunță câștigătorul!

#### Indiciu pentru Provocarea 1

```lua
func arbitru(p, m)
    if p == m then
        return "Egalitate!"
    elseif (p == 0 and m == 2) or (p == 1 and m == 0) or (p == 2 and m == 1) then
        return "Ai câștigat!"
    else
        return "Mochi a câștigat!"
    end
end

let mutari = ["Piatră", "Hârtie", "Foarfecă"]
let p = dialog_choice("Duel", "Alege mutarea ta:", mutari)
let m = rand_int(0, 2)
dialog_msg("Rezultat", "Tu: " + mutari[p] + " | Mochi: " + mutari[m] + " -> " + arbitru(p, m))
```

---

### Provocarea 2: Căutătorul Scorului Maxim (`gaseste_maxim`)

**Misiune:**
Scrie o funcție `gaseste_maxim(scoruri)` care primește o listă de numere (de exemplu `[42, 89, 17, 95, 63]`), pornește cu `let cel_mai_bun = scoruri[0]`, parcurge toată lista cu `for`, actualizează `cel_mai_bun` ori de câte ori găsește un număr mai mare și returnează cu `return` scorul campion!

#### Indiciu pentru Provocarea 2

```lua
func gaseste_maxim(scoruri)
    let cel_mai_bun = scoruri[0]
    for s in scoruri do
        if s > cel_mai_bun then
            cel_mai_bun = s
        end
    end
    return cel_mai_bun
end

let scoruri_mari = [42, 89, 17, 95, 63]
print("Scorul campion: " + str(gaseste_maxim(scoruri_mari)))
```

---

### Provocarea 3: Adaugă un Indiciu și A Doua Șansă în `ghicitori.ks`!

**Misiune:**
Adaugă în `ghicitori.ks` o listă paralelă `let indicii = [...]` cu câte un indiciu pentru fiecare ghicitoare! Dacă jucătorul greșește din prima încercare, afișează indiciul `indicii[i]` cu `dialog_msg` și oferă-i **a doua șansă** cu `dialog_ask` ca să câștige punctul!

#### Indiciu pentru Provocarea 3

```lua
-- În ramura 'else', atunci când prima încercare nu s-a potrivit:
dialog_msg("Indiciu", indicii[i])
let a_doua_sansa = dialog_ask(titlu + " (A doua șansă)", intrebari[i])
if verifica_raspuns(a_doua_sansa, raspunsuri_mici[i], raspunsuri_mari[i]) then
    scor = scor + 1
    dialog_msg("Salvat!", "Excelentă recuperare din a doua încercare!")
end
```

---

### Pregătit pentru Partea a 3-a?
Felicitări din toată inima! Acum știi să construiești programe adevărate cu ramificații logice, bucle `while` și `for`, funcții modulare `func` și liste dinamice — trusa de bază a oricărui programator din lume!

În [**Partea a 3-a**](03_math_and_geometry.md), Mochi îți deschide **Laboratorul de Matematică Vizuală, Geometrie Plană și Probabilități** (`geo_*` și `rand_int`): vei desena hărți cu axe carteziene `(X, Y)`, triunghiuri, dreptunghiuri și cercuri concentrice, constelații, animații cu mingea săltăreață și proiectul interactiv **„Datul cu zarul” (1 zar și 2 zaruri)**, plus **Fișa Rapidă de Referință KlastScript**!
