<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/art/mochi_hero_banner.jpg">
  <source media="(prefers-color-scheme: light)" srcset="../assets/art/mochi_hero_banner_light.jpg">
  <img src="../assets/art/mochi_hero_banner_light.jpg" alt="Discovering Programming with KlastScript & Mochi" width="100%">
</picture>

# Discovering Programming with KlastScript & Mochi
## *Descoperă Programarea cu KlastScript și Mochi*

**Part 1: Stories, Pioneers & Your First Interactive Programs**  
**Partea 1: Povești, Pionieri și Primele Tale Programe Interactive**

*An Illustrated Bilingual Guide for Young Explorers (Ages 9–14) • Ghid ilustrat bilingv pentru tineri exploratori (9–14 ani)*

**Part 1: Stories & Basics** &nbsp;•&nbsp; [**Part 2: Logic, Functions & Lists ➡️**](02_logic_functions_lists.md) &nbsp;•&nbsp; [**Part 3: Math & Geometry ➡️**](03_math_and_geometry.md)

</div>

---

<table>
<tr>
<td width="50%" valign="top">

### 🇬🇧 Welcome, Explorer!

Hi there! My name is **Mochi**, and I live inside your Raspberry Pi.

Have you ever wondered how video games know when your character jumps, how robots follow lines on the floor, or how smartphones send messages across the planet? None of it is magic—every single machine is following instructions written by curious people just like you.

In this book, you won't just *use* a computer. You will talk directly to **KlastOS** and write your very own programs in **KlastScript**! You don't need any experience to start—just curiosity and a keyboard.

</td>
<td width="50%" valign="top">

### 🇷🇴 Bun venit, exploratorule!

Salutare! Eu sunt **Mochi** și locuiesc chiar în interiorul plăcuței tale Raspberry Pi.

Te-ai întrebat vreodată cum știe un joc video când sare personajul tău, cum urmăresc roboții o linie pe podea sau cum trimit telefoanele mesaje dintr-un colț al lumii în celălalt? Nu este magie la mijloc — fiecare mașinărie urmează instrucțiuni scrise de oameni curioși, exact ca tine.

În această carte nu vei fi doar un *utilizator* al calculatorului. Vei sta de vorbă direct cu **KlastOS** și vei scrie propriile tale programe în **KlastScript**! Nu ai nevoie de nicio experiență anterioară — doar de curiozitate și o tastatură.

</td>
</tr>
</table>

### 📖 Contents / Cuprins

1. [**Chapter 1:** How Humans Taught Machines to Think *(Capitolul 1: Cum au învățat oamenii mașinile să gândească)*](#chapter-1)
   - [1.1 What Is an Algorithm? *(Ce este un algoritm?)*](#ch1-algorithms)
   - [1.2 The Pioneers Who Imagined Modern Computers *(Pionierii care au imaginat calculatoarele moderne)*](#ch1-pioneers)
   - [1.3 Early Home Computers: Booting Straight into Code! *(Primele calculatoare de acasă: Pornirea direct în cod!)*](#ch1-home-computers)
2. [**Chapter 2:** Meeting Mochi & KlastOS *(Capitolul 2: Faceți cunoștință cu Mochi și KlastOS)*](#chapter-2)
   - [2.1 What Happens When You Turn On Your Raspberry Pi? *(Ce se întâmplă când pornești Raspberry Pi-ul?)*](#ch2-boot)
   - [2.2 Exploring the Terminal & `KlastEdit` *(Explorarea terminalului și editorul `KlastEdit`)*](#ch2-terminal-and-edit)
   - [2.3 Creating & Running Your First `.ks` File *(Cum creezi și rulezi primul tău fișier `.ks`)*](#ch2-first-ks)
3. [**Chapter 3:** Talking to the Computer (`print`, `input`, and `dialog_msg`) *(Capitolul 3: De vorbă cu calculatorul)*](#chapter-3)
   - [Lesson 3.1: Your First Program — `print` and `--` Comments *(Lecția 3.1: Primul tău program — `print` și comentariile `--`)*](#lesson-3-1)
   - [Lesson 3.2: Memory Boxes — Variables & Data Types *(Lecția 3.2: Cutiuțele cu memorie — Variabile și tipuri de date)*](#lesson-3-2)
   - [Lesson 3.3: Programs That Listen Back — `input` & TUI Dialogs *(Lecția 3.3: Programe interactive — `input` și ferestre de dialog)*](#lesson-3-3)
   - [🏆 Mochi's Workshop Challenges *(Provocările din Atelierul lui Mochi)*](#ch3-challenges)

---

<a id="chapter-1"></a>

# Chapter 1: How Humans Taught Machines to Think
## *Capitolul 1: Cum au învățat oamenii mașinile să gândească*

<div align="center">
  <img src="../assets/manual/ch1_history_pioneers.jpg" alt="From brass Analytical Engine gears, Grace Hopper's moth notebook, and 1980s home computers to Mochi and Raspberry Pi" width="100%">
  <p><em>From brass gears and punched cards to Mochi and your Raspberry Pi • De la roți dințate din alamă și cartele perforate până la Mochi și Raspberry Pi-ul tău</em></p>
</div>

<a id="ch1-algorithms"></a>

### 1.1 What Is an Algorithm? / *Ce este un algoritm?*

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 English

Here is a secret that surprises almost everyone at first: **computers are not clever on their own.**

A computer cannot guess what you mean, and it never improvises. Instead, it has two superpowers:
1. It follows instructions **superhumanly fast** (millions of steps every second!).
2. It never gets tired or bored.

To get a computer to help us, we give it an **algorithm** *(pronounced AL-go-ri-thm)*. That big word actually means something you already use every single day: **a clear, step-by-step list of instructions to solve a problem or finish a task.**

*(Fun fact: the word comes from **Al-Khwarizmi**, a brilliant mathematician who lived in Baghdad over 1,200 years ago and wrote step-by-step rules for doing arithmetic!)*

Think about three everyday algorithms you already know:

* **🥞 A Pancake Recipe:**
  1. Crack 2 eggs into a bowl.
  2. Add milk and flour, then whisk until smooth.
  3. Heat the pan and pour one ladle of batter.
  4. Wait until bubbles appear, then flip!  
  *(What happens if you swap steps 1 and 3 and crack unwhisked eggs onto a cold counter? Disaster! Order matters in an algorithm.)*
* **👟 Tying Your Shoelaces:** Your fingers do it almost without thinking. Yet imagine explaining it out loud over the phone to a friendly robot wearing sneakers for the very first time: *"Cross the left lace over the right lace, tuck it underneath, pull snug, fold a loop..."* Every tiny motion is a step!
* **🗺️ Treasure-Map Directions:** *"Start at the old oak tree. Walk 12 steps north. Turn right at the round rock. Dig 30 centimeters down."* Clear steps lead straight to the treasure; vague steps leave everyone lost.

When we write an algorithm in a language a computer understands—like **KlastScript**—we call that algorithm a **program** (or **code**).

</td>
<td width="50%" valign="top">

#### 🇷🇴 Română

Iată un secret care surprinde aproape pe toată lumea la început: **calculatoarele nu sunt deștepte de la sine.**

Un calculator nu poate ghici la ce te gândești și nu improvizează niciodată. În schimb, are două superputeri:
1. Urmează instrucțiunile **incredibil de repede** (milioane de pași în fiecare secundă!).
2. Nu obosește și nu se plictisește niciodată.

Ca să convingem un calculator să ne ajute, îi oferim un **algoritm**. Deși sună misterios, cuvântul înseamnă ceva ce folosești deja în fiecare zi: **o listă clară de pași, puși în ordine, pentru a rezolva o problemă sau a duce o sarcină la bun sfârșit.**

*(Știai că? Cuvântul vine de la numele lui **Al-Khwarizmi**, un matematician strălucit care a trăit la Bagdad acum mai bine de 1.200 de ani și a scris reguli pas cu pas pentru calcule!)*

Gândește-te la trei algoritmi din viața de zi cu zi pe care îi știi deja:

* **🥞 O rețetă de clătite:**
  1. Sparge 2 ouă într-un bol.
  2. Adaugă lapte și făină, apoi amestecă bine.
  3. Încinge tigaia și toarnă un polonic de aluat.
  4. Așteaptă să apară bule mici, apoi întoarce clătita!  
  *(Ce s-ar întâmpla dacă ai inversa pașii și ai încerca să întorci clătita înainte să torni aluatul în tigaie? Un mic dezastru în bucătărie! Ordinea pașilor contează enorm.)*
* **👟 Legatul șireturilor:** Degetele tale o fac aproape automat. Dar încearcă să îi explici la telefon unui roboțel simpatic, încălțat pentru prima oară în teniși: *„Încrucișează șiretul stâng peste cel drept, trece-l pe dedesubt, strânge ușor, formează o buclă...”* Fiecare mișcare este un pas!
* **🗺️ Indicații pe o hartă a comorilor:** *„Pornește de la stejarul bătrân. Mergi 12 pași spre nord. Cotește la dreapta lângă piatra rotundă.”* Pașii clari duc direct la comoară; pașii neclari te rătăcesc.

Când scriem un algoritm într-o limbă pe care calculatorul o înțelege — cum este **KlastScript** — acel algoritm devine un **program** (sau **cod**).

</td>
</tr>
</table>

> [!TIP]
> **🐾 Mochi's Toast Test / Testul lui Mochi cu pâinea prăjită:**  
> **EN:** If you tell a human *"Put butter on the toast,"* they automatically pick up a butter knife. If you told a literal robot *"Put butter on the toast,"* it might drop the entire wrapped brick of butter onto the bread! Good programmers learn to break big ideas into crystal-clear little steps.  
> **RO:** Dacă îi spui unui om *„Pune unt pe pâinea prăjită”*, va lua automat un cuțit și va întinde untul. Dacă îi spui unui robot *„Pune unt pe pâinea prăjită”*, s-ar putea să așeze tot pachetul de unt, cu tot cu ambalaj, peste felie! Un bun programator învață să împartă ideile mari în pași mici și limpezi.

---

<a id="ch1-pioneers"></a>

### 1.2 The Pioneers Who Imagined Modern Computers / *Pionierii care au imaginat calculatoarele moderne*

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 English

Computers didn't appear overnight. They were dreamed up across two centuries by imaginative inventors, mathematicians, and tinkerers:

##### ⚙️ Ada Lovelace (1815–1852) — The World's First Programmer
In the 1830s—long before homes had electricity!—British inventor **Charles Babbage** designed an astonishing steam-powered machine made of thousands of brass gears called the **Analytical Engine**. Inspired by mechanical weaving looms that used **punched cards** (stiff paper cards with holes) to weave patterns into silk, Babbage's machine was meant to read instructions from cards too.

Babbage's friend, the brilliant young mathematician **Ada Lovelace**, studied the blueprints and realized something even Babbage hadn't fully seen. In 1843, she wrote a complete step-by-step table of instructions for the machine—**the first computer program in human history**, nearly a century before the first electronic computer was ever built! Even more amazingly, Ada predicted that if numbers could stand for musical notes or letters, machines like this would one day compose music and create graphics, not just calculate math tables.

##### 🎞️ Alan Turing (1912–1954) — The Universal Machine
For a long time, machines could do only **one** job: a music box played melodies, an adding machine added numbers, and a typewriter typed letters.

In 1936, 24-year-old mathematician **Alan Turing** asked a bold question: *Could we build ONE machine that can imitate ANY other machine?* On paper, he imagined a simple device reading and writing symbols along a long paper tape according to a table of rules. He proved that this **Universal Machine** could solve *any* computable problem—all you had to do was swap the instructions on the tape! Every laptop, phone, and Raspberry Pi today is a real-life universal Turing machine: change the program, and the exact same chip turns from a chessboard into a paint studio or a web browser.

##### 🦋 Grace Hopper (1906–1992) — Human-Readable Code & The First "Bug"
The earliest electronic computers of the 1940s filled entire rooms, hummed with vacuum tubes, and had to be programmed using exhausting strings of raw numbers and switches.

Computer scientist and Navy Rear Admiral **Grace Hopper** had a revolutionary idea: *Why force humans to speak in machine numbers when the computer itself could translate English words into machine codes?* Against skeptics who told her computers could "only do arithmetic," she built the **first compiler** in 1952—a program that translates readable words (`print`, `if`, `repeat`) into binary instructions for the processor. Every friendly programming language, including **KlastScript**, follows the trail Grace Hopper blazed!

She is also famous for a hilarious true story from **September 9, 1947**. When the giant **Harvard Mark II** computer started giving wrong answers, engineers peered inside its clicking electromagnetic switches and discovered a **real moth** trapped inside Relay #70! They carefully taped the moth into their notebook and wrote: *"First actual case of bug being found."* To this day, a mistake in a program is called a **bug**, and hunting down mistakes is called **debugging**!

</td>
<td width="50%" valign="top">

#### 🇷🇴 Română

Calculatoarele nu au apărut peste noapte. Ele au prins viață de-a lungul a două secole, datorită unor inventatori și matematicieni cu o imaginație extraordinară:

##### ⚙️ Ada Lovelace (1815–1852) — Prima programatoare din istorie
În anii 1830 — cu mult înainte ca locuințele să aibă lumină electrică! — inventatorul britanic **Charles Babbage** a proiectat o mașinărie uimitoare din mii de roți dințate de alamă, pusă în mișcare cu abur, numită **Mașina Analitică** (*Analytical Engine*). Inspirată de războaiele de țesut mecanice care foloseau **cartele perforate** (cartonașe cu găuri) pentru a țese modele pe mătase, mașina lui Babbage urma să își citească instrucțiunile tot de pe cartele.

Prietena lui, strălucita tânără matematiciană **Ada Lovelace**, a studiat planurile și a observat ceva extraordinar. În 1843, ea a scris un tabel complet de instrucțiuni pas cu pas pentru această mașinărie — **primul program de calculator din istoria omenirii**, cu aproape o sută de ani înainte să fie construit primul calculator electronic! Mai mult, Ada a prezis că, dacă numerele pot reprezenta note muzicale sau litere, asemenea mașini vor putea într-o zi să compună muzică și să creeze imagini, nu doar să facă adunări.

##### 🎞️ Alan Turing (1912–1954) — Mașina Universală
Mult timp, mașinăriile știau să facă **un singur** lucru: o cutiuță muzicală cânta o melodie, o mașină de calcul aduna numere, iar o mașină de scris bătea litere.

În 1936, tânărul matematician **Alan Turing** (pe atunci în vârstă de doar 24 de ani) a pus o întrebare îndrăzneață: *Am putea construi O SINGURĂ mașină care să poată imita ORICE altă mașină?* Pe hârtie, el și-a imaginat un dispozitiv simplu care citește și scrie simboluri pe o bandă lungă de hârtie, urmând un set de reguli. A demonstrat că această **Mașină Universală** poate rezolva *orice* problemă calculabilă — trebuie doar să schimbi instrucțiunile de pe bandă! Orice laptop, telefon sau Raspberry Pi din zilele noastre este o mașină universală Turing în miniatură: schimbi programul, iar același cip se transformă dintr-o tablă de șah într-un atelier de desen sau un browser.

##### 🦋 Grace Hopper (1906–1992) — Primul compilator și primul „Bug”
Primele calculatoare electronice din anii 1940 ocupau camere întregi, zumzăiau din mii de tuburi și trebuiau programate prin șiruri obositoare de coduri numerice și comutatoare.

Informaticiana și contraamiralul **Grace Hopper** a avut o idee revoluționară: *De ce să obligăm oamenii să vorbească în coduri de numere, când însuși calculatorul ar putea traduce cuvinte obișnuite în instrucțiuni pentru mașină?* Deși mulți i-au spus că „un calculator știe doar aritmetică”, în 1952 ea a creat **primul compilator** — un program-traducător care transformă cuvinte ușor de citit (`print`, `if`, `repeat`) în cod înțeles de procesor. Orice limbaj prietenos de azi, inclusiv **KlastScript**, calcă pe urmele deschise de Grace Hopper!

Tot de echipa ei se leagă și o întâmplare adevărată savuroasă, petrecută pe **9 septembrie 1947**. Când uriașul calculator **Harvard Mark II** a început să dea rezultate greșite, inginerii au verificat releele electromagnetice și au găsit o **molie adevărată** prinsă în Releul nr. 70! Au lipit-o cu bandă adezivă în jurnalul tehnic și au notat: *„Primul caz real în care a fost găsită o gâză (bug)”*. Până în ziua de azi, o greșeală într-un program se numește **bug**, iar repararea ei se numește **debugging** (*depanare*)!

</td>
</tr>
</table>

---

<a id="ch1-home-computers"></a>

### 1.3 Early Home Computers: Booting Straight into Code! / *Primele calculatoare de acasă: Pornirea direct în cod!*

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 English

Until the late 1970s, computers belonged only to universities, space agencies, and big factories. Then came a wonderful revolution: **home microcomputers** small enough to sit on a bedroom desk and plug right into the family television!

In the 1980s and early 1990s, millions of kids grew up with legendary machines:
* **ZX Spectrum** — a tiny black British computer famous for its soft rubber keys and bright diagonal rainbow stripe.
* **Commodore 64** — a chunky beige keyboard-computer with unforgettable synthesizer music.
* **The Romanian HC Family (`HC-85`, `HC-90`, `HC-91`, `HC-2000`)** — built in Bucharest (at ICE Felix) and compatible with the ZX Spectrum! Kids loaded games and their own drawings from ordinary **audio cassette tapes**, listening to high-pitched chirps and whistles while red and cyan stripes danced around the TV border!

What made all of those machines magical? **The instant you flipped the power switch, they booted straight into a programming language.** There were no pop-up ads, no maze of menus, and no mystery about how the screen worked—just a blinking cursor inviting *you* to type a command, draw a circle, or invent a game.

**KlastOS** was built in that exact spirit! When your Raspberry Pi boots KlastOS, there are no bulky layers hiding the machine from you. Within a couple of seconds, **Mochi** hands you the keys to the screen, the keyboard, and even the real metal hardware pins on the board.

</td>
<td width="50%" valign="top">

#### 🇷🇴 Română

Până spre sfârșitul anilor 1970, calculatoarele existau doar în universități, agenții spațiale și fabrici mari. Apoi a început o revoluție minunată: **microcalculatoarele de acasă**, suficient de mici încât să încapă pe biroul din cameră și să se conecteze direct la televizorul familiei!

În anii 1980 și începutul anilor 1990, milioane de copii au descoperit programarea pe mașini legendare:
* **ZX Spectrum** — un mic calculator negru, celebru pentru tastele sale moi din cauciuc și dunga diagonală în culorile curcubeului.
* **Commodore 64** — o tastatură bej mai solidă, renumită pentru jocurile și muzica ei electronică.
* **Familia românească HC (`HC-85`, `HC-90`, `HC-91`, `HC-2000`)** — construită la București (la ICE Felix), compatibilă cu ZX Spectrum! Copiii din România încărcau jocuri și propriile programe de pe **casete audio** obișnuite, ascultând fluierăturile și cârâitul benzii magnetice în timp ce dungi colorate dansau pe marginea ecranului!

Ce le făcea atât de fermecătoare? **În clipa în care apăsai butonul de pornire, intrau direct într-un limbaj de programare.** Nu existau reclame, zeci de meniuri ascunse sau aplicații care să îți distragă atenția — doar un cursor clipitor care te invita *pe tine* să scrii o comandă, să desenezi un cerc sau să inventezi un joc.

**KlastOS** a fost creat exact în acest spirit! Când Raspberry Pi-ul tău pornește KlastOS, nimic nu îți ascunde cum funcționează mașina. În doar două secunde, **Mochi** îți dă cheile către ecran, tastatură și chiar către pinii electronici reali de pe plăcuță.

</td>
</tr>
</table>

---

<a id="chapter-2"></a>

# Chapter 2: Meeting Mochi & KlastOS
## *Capitolul 2: Faceți cunoștință cu Mochi și KlastOS*

<a id="ch2-boot"></a>

### 2.1 What Happens When You Turn On Your Raspberry Pi? / *Ce se întâmplă când pornești Raspberry Pi-ul?*

<div align="center">
  <img src="../assets/screenshots/boot_splash.png" alt="KlastOS Native Boot Splash featuring Mochi" width="76%">
  <p><em>Mochi greeting you on the native KlastOS boot splash screen • Mochi întâmpinându-te pe ecranul nativ de pornire KlastOS</em></p>
</div>

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 English

The moment you plug power into your Raspberry Pi, a super-fast chain reaction takes place in less than two seconds:

1. **Waking Up the Brain:** Electricity reaches the ARM processor chip in the center of the green board. It immediately checks the microSD card and loads **KlastOS** (`kernel8.img` or `kernel.img`) straight into memory.
2. **Mochi Lights Up the Screen:** KlastOS talks to the graphics chip, switches on your monitor, and displays **Mochi's Midnight Boot Splash** while preparing your workspace.
3. **Assembling the Team of Actors:** Instead of running one giant tangled blob of code, KlastOS works like a friendly **team of specialists called Actors**.

Imagine a busy kitchen: if one chef tries to chop vegetables, bake bread, answer the phone, and wash plates all at the same time, one burnt pancake stops the whole restaurant! Instead, KlastOS hires dedicated **Actors**, each with its own **mailbox**:
* **`StorageActor`** — the librarian who reads and saves your `.ks` files on the SD card.
* **`CompositorActor` (`KlastWM`)** — the artist who neatly tiles windows side by side on your screen.
* **`ShellActor`** — your command desk (`klastos>`), listening to your keyboard.
* **`GpioActor`** — the safety guardian of the Raspberry Pi's metal pins.
* **`ScriptActor`** — the energetic runner launched whenever *you* run a **KlastScript** program!

Because these Actors only talk by sending polite messages to each other's mailboxes, even if you write a crazy infinite loop in your script, KlastOS never freezes—you can always press `Ctrl+C` to stop it cleanly!

</td>
<td width="50%" valign="top">

#### 🇷🇴 Română

În clipa în care conectezi alimentarea la Raspberry Pi, are loc o reacție în lanț ultra-rapidă, care durează mai puțin de două secunde:

1. **Trezirea creierului electronic:** Curentul ajunge la procesorul ARM din mijlocul plăcuței verzi. Acesta verifică imediat cardul microSD și încarcă **KlastOS** (`kernel8.img` sau `kernel.img`) direct în memorie.
2. **Mochi aprinde ecranul:** KlastOS comunică cu cipul grafic, pornește monitorul și îl afișează pe **Mochi pe ecranul de pornire**, în timp ce pregătește spațiul de lucru.
3. **Adunarea echipei de Actori:** În loc să fie un singur bloc uriaș și încâlcit de cod, KlastOS funcționează ca o **echipă prietenoasă de specialiști numiți Actori** (*Actors*).

Imaginează-ți o bucătărie aglomerată: dacă un singur bucătar încearcă să taie legume, să coacă pâine, să răspundă la telefon și să spele vase în același timp, o singură clătită arsă blochează tot restaurantul! În schimb, KlastOS are **Actori** dedicați, fiecare cu propria lui **cutie poștală**:
* **`StorageActor`** — bibliotecarul care citește și salvează fișierele tale `.ks` pe cardul SD.
* **`CompositorActor` (`KlastWM`)** — artistul care aranjează ordonat ferestrele una lângă alta pe ecran.
* **`ShellActor`** — pupitrul tău de comandă (`klastos>`), atent la ce scrii la tastatură.
* **`GpioActor`** — paznicul grijuliu al pinilor metalici de pe Raspberry Pi.
* **`ScriptActor`** — alergătorul plin de energie lansat de fiecare dată când *tu* pornești un program **KlastScript**!

Fiindcă acești Actori comunică doar trimițându-și mesaje politicoase în cutiile poștale, chiar dacă scrii din greșeală un program care se repetă la nesfârșit, KlastOS nu îngheață niciodată — poți oricând să apeși `Ctrl+C` ca să îl oprești!

</td>
</tr>
</table>

---

<a id="ch2-terminal-and-edit"></a>

### 2.2 Exploring the Terminal & `KlastEdit` / *Explorarea terminalului și editorul `KlastEdit`*

<div align="center">
  <img src="../assets/screenshots/desktop_tiling.png" alt="KlastWM tiling ShellActor, KlastEdit, and KlastBrowser windows" width="84%">
  <p><em>KlastOS tiling the Shell terminal, KlastEdit code editor, and documentation side by side • KlastOS aranjând terminalul, editorul KlastEdit și documentația unul lângă altul</em></p>
</div>

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 English

Once KlastOS finishes booting, you will see the **Terminal** window with a prompt that looks like this:

`klastos> `

That prompt is KlastOS saying: *"I'm listening! What would you like me to do?"* Try typing any of these handy starter commands and pressing **`Enter`**:

| Command | What it does |
| :--- | :--- |
| `help` | Lists all built-in KlastOS terminal commands. |
| `klastfetch` | Displays Mochi's badge alongside your Raspberry Pi's memory, uptime, and CPU info! |
| `ls` | Lists the files in your current folder (`ls /examples/en` shows the pre-installed English demo scripts!). |
| `edit hello.ks` | Opens `hello.ks` inside **`KlastEdit`**, your built-in code editor. |
| `run hello.ks` | Runs your KlastScript program! |
| `repl` | Opens an instant live KlastScript playground (`ks> `). Type `exit` to leave. |

</td>
<td width="50%" valign="top">

#### 🇷🇴 Română

După ce KlastOS termină pornirea, vei vedea fereastra **Terminalului** cu un indicator (*prompt*) care arată așa:

`klastos> `

Acest indicator este modul prin care KlastOS îți spune: *„Te ascult! Ce vrei să facem astăzi?”* Încearcă să tastezi oricare dintre comenzile de mai jos și apasă tasta **`Enter`**:

| Comandă | Ce face |
| :--- | :--- |
| `help` | Afișează lista tuturor comenzilor disponibile în terminal. |
| `klastfetch` | Afișează insigna cu Mochi împreună cu memoria, timpul de funcționare și procesorul! |
| `ls` | Arată fișierele din dosarul curent (`ls /examples/ro` arată exemplele în limba română deja instalate!). |
| `edit hello.ks` | Deschide fișierul `hello.ks` în **`KlastEdit`**, editorul tău de cod integrat. |
| `run hello.ks` | Rulează (execută) programul tău KlastScript! |
| `repl` | Deschide modul interactiv rapid KlastScript (`ks> `). Scrie `exit` pentru a ieși. |

</td>
</tr>
</table>

---

<a id="ch2-first-ks"></a>

### 2.3 Creating & Running Your First `.ks` File / *Cum creezi și rulezi primul tău fișier `.ks`*

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 Step-by-Step in `KlastEdit`

Every KlastScript program lives in a text file ending in **`.ks`** (short for **K**last**S**cript). Let's create one right now in **4 easy steps**:

1. **Open the Editor:** At `klastos>`, type:
   ```text
   edit hello.ks
   ```
   and press **`Enter`**. The `KlastEdit` window opens!
2. **Switch to Insert Mode (`i`):** `KlastEdit` has two modes so your hands never have to leave the keyboard:
   * **Normal Mode** *(for moving around and saving)* — active when you first open a file.
   * **Insert Mode** *(for typing code)* — press the **`i`** key, and look at the bottom bar change to `-- INSERT --`.  
   Now type your line of code:
   ```lua
   print("Hello from Mochi!")
   ```
3. **Save & Close (`Esc`, then `:wq`):**
   * Press **`Esc`** to switch back to `-- NORMAL --` mode.
   * Type **`:wq`** (which stands for **w**rite to SD card + **q**uit) and press **`Enter`**.  
   *(Tip: You can also press **`Tab`** to jump up to the top `[ Save | Reload | Exec | Close ]` bar!)*
4. **Run Your Program:** Back at `klastos>`, type:
   ```text
   run hello.ks
   ```
   and press **`Enter`**. Congratulations—you just wrote, saved, and executed a real program on bare-metal hardware!

</td>
<td width="50%" valign="top">

#### 🇷🇴 Pas cu pas în `KlastEdit`

Fiecare program KlastScript locuiește într-un fișier text cu terminația **`.ks`** (prescurtare de la **K**last**S**cript). Hai să creăm unul chiar acum, în **4 pași simpli**:

1. **Deschide editorul:** La `klastos>`, scrie:
   ```text
   edit hello.ks
   ```
   și apasă **`Enter`**. Se va deschide fereastra `KlastEdit`!
2. **Treci în modul de scriere (`i`):** `KlastEdit` are două moduri, gândite astfel încât mâinile tale să nu fie nevoite să părăsească tastatura:
   * **Modul Normal (`NORMAL`)** *(pentru deplasare și salvare)* — activ imediat ce deschizi fișierul.
   * **Modul Inserare (`INSERT`)** *(pentru scris cod)* — apasă tasta **`i`** și vei vedea jos mesajul `-- INSERT --`.  
   Acum tastează linia ta de cod:
   ```lua
   print("Salutare de la Mochi!")
   ```
3. **Salvează și închide (`Esc`, apoi `:wq`):**
   * Apasă **`Esc`** pentru a reveni în modul `-- NORMAL --`.
   * Tastează **`:wq`** (de la **w**rite = salvează pe cardul SD + **q**uit = închide) și apasă **`Enter`**.  
   *(Sfat: Poți apăsa și tasta **`Tab`** ca să urci în bara de sus `[ Save | Reload | Exec | Close ]`!)*
4. **Rulează programul:** Înapoi la `klastos>`, scrie:
   ```text
   run hello.ks
   ```
   și apasă **`Enter`**. Felicitări — tocmai ai scris, ai salvat și ai rulat un program adevărat direct pe hardware!

</td>
</tr>
</table>

> [!NOTE]
> **⚡ Quick Testing with `repl` / Testare rapidă cu `repl`:**  
> **EN:** Want to test a single line of KlastScript without creating a file? Type `repl` at `klastos>`. You'll see a `ks> ` prompt where KlastScript runs every line the instant you press `Enter` (try typing `print(2 + 2)`!). Type `exit` whenever you want to return to `klastos>`.  
> **RO:** Vrei să încerci o singură linie de KlastScript fără să creezi un fișier? Scrie `repl` la `klastos>`. Vei primi un prompt `ks> ` unde KlastScript execută fiecare linie imediat ce apeși `Enter` (încearcă `print(2 + 2)`!). Scrie `exit` când vrei să te întorci la `klastos>`.

---

<a id="chapter-3"></a>

# Chapter 3: Talking to the Computer (`print`, `input`, and `dialog_msg`)
## *Capitolul 3: De vorbă cu calculatorul (`print`, `input` și `dialog_msg`)*

<a id="lesson-3-1"></a>

### Lesson 3.1: Your First Program (`print` and `--` Comments) / *Lecția 3.1: Primul tău program (`print` și comentariile `--`)*

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 English

Since the 1970s, programmers learning a brand-new language have started with a cheerful tradition: teaching the computer to say **"Hello, World!"**.

Let's look closely at every piece of our first program:
* **`print(...)`** is a built-in command (programmers call it a **function**) that displays whatever you hand it onto the screen.
* **`( )` Parentheses** act like a tray holding the message we give to `print`.
* **`" "` Quotation marks** wrap around exact text. Without quotes, KlastScript would think `Hello` is the name of a secret command or variable! Everything inside `" "` is printed character-for-character.
* **`--` Two dashes** start a **comment**. Comments are friendly notes for *humans* reading the code—KlastScript skips right over anything after `--` to the end of that line.

You can write as many `print` lines as you like; KlastScript runs them **from top to bottom, one line at a time**—just like reading a storybook!

</td>
<td width="50%" valign="top">

#### 🇷🇴 Română

Încă din anii 1970, programatorii care învață un limbaj nou încep cu o tradiție simpatică: învață calculatorul să spună **„Salut, Lume!”** (*„Hello, World!”*).

Hai să privim cu atenție fiecare piesă din primul nostru program:
* **`print(...)`** este o comandă gata pregătită (programatorii o numesc **funcție**) care afișează pe ecran ceea ce îi dăm.
* **`( )` Parantezele rotunde** sunt ca o tăviță pe care așezăm mesajul oferit funcției `print`.
* **`" "` Ghilimelele** înconjoară textul exact. Fără ghilimele, KlastScript ar crede că `Salut` este numele unei comenzi sau al unei variabile! Tot ce stă între `" "` este afișat literă cu literă.
* **`--` Două liniuțe** încep un **comentariu**. Comentariile sunt notițe prietenoase pentru *oamenii* care citesc codul — KlastScript ignoră complet tot ce urmează după `--` până la capătul rândului.

Poți scrie oricâte linii `print` dorești; KlastScript le execută **de sus în jos, rând cu rând** — exact ca atunci când citești o poveste!

</td>
</tr>
</table>

```lua
-- Lesson 3.1: Making Mochi talk! / Lecția 3.1: Îl facem pe Mochi să vorbească!
-- Save as hello_mochi.ks and run with: run hello_mochi.ks

print("Hello, World! / Salut, Lume!")
print("")
print("  =^.^=   < Meow! Welcome to KlastScript! >")
print(" ( o.o )  < Miau! Bine ai venit în KlastScript! >")
print("  > ^ <")
```

---

<a id="lesson-3-2"></a>

### Lesson 3.2: Memory Boxes — Variables & Data Types / *Lecția 3.2: Cutiuțele cu memorie — Variabile și tipuri de date*

<div align="center">
  <img src="../assets/manual/ch3_memory_boxes.jpg" alt="Mochi behind a workbench with three labeled variable boxes: name holding Alex, age holding 11, and ready holding true" width="90%">
  <p><em>Mochi's Memory Boxes: each variable has a label on the outside and holds a value on the inside • Cutiuțele cu memorie ale lui Mochi: fiecare variabilă are o etichetă pe exterior și păstrează o valoare în interior</em></p>
</div>

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 English

If a program only prints fixed sentences, it soon forgets everything. To build games, calculators, or smart gadgets, our program needs **memory**!

In programming, we store information inside **variables**. Imagine a row of wooden boxes on Mochi's workbench (like in the picture above):
* Every box gets a **name label** stuck to the front (`name`, `age`, `ready`).
* Inside each box, we place **one value** (`"Alex"`, `11`, `true`).

##### Creating a Box with `let`
In KlastScript, the word **`let`** creates a brand-new variable box and puts an initial value inside it:
* `let name = "Alex"` → creates a box labeled `name` and puts the text `"Alex"` inside.
* Notice the `=` sign! In KlastScript, `=` does **not** mean a math puzzle—it is an action arrow pointing left: **"Take the value on the right and put it into the box on the left!"**
* Later on, if Alex has a birthday, you don't say `let` again (the box already exists!). You simply update what's inside:
  `age = age + 1` *(take the old `11` out of `age`, add `1` to make `12`, and put `12` back in the `age` box!)*.

##### Three Everyday Data Types
Look closely at Mochi's three boxes—each one holds a different **kind** (or **data type**) of value:
1. **`String` (Text):** Letters, words, or sentences wrapped in quotes: `"Alex"`, `"Raspberry Pi"`, `"123"`.
2. **`Int` (Integer / Whole Number):** Numbers without quotes, ready for real math (`+`, `-`, `*`, `/`): `11`, `0`, `-5`, `2026`.
3. **`Bool` (Boolean Switch):** Named after mathematician George Boole, a Boolean is like a glowing toggle switch that can only ever be **`true`** *(yes / on)* or **`false`** *(no / off)*.

##### Gluing Text and Numbers Together (`+` and `str()`)
* Between two numbers, `+` adds them: `10 + 5` gives `15`.
* Between texts, `+` glues them end-to-end: `"Super" + "Mochi"` gives `"SuperMochi"`.
* You can use **`str(age)`** whenever you want to turn a number or boolean cleanly into text so you can print a whole sentence!

</td>
<td width="50%" valign="top">

#### 🇷🇴 Română

Dacă un program doar afișează propoziții fixe, nu poate ține minte nimic nou. Pentru a construi jocuri, calculatoare de buzunar sau invenții inteligente, programul nostru are nevoie de **memorie**!

În programare, păstrăm informațiile în **variabile**. Imaginează-ți un rând de cutiuțe din lemn pe bancul de lucru al lui Mochi (exact ca în ilustrația de mai sus):
* Fiecare cutiuță primește o **etichetă cu un nume** pe partea din față (`name`, `age`, `ready`).
* În interiorul cutiuței așezăm **o valoare** (`"Alex"`, `11`, `true`).

##### Cum creăm o cutiuță cu `let`
În KlastScript, cuvântul **`let`** creează o cutiuță nou-nouță și așază prima valoare înăuntru:
* `let name = "Alex"` → creează o cutiuță cu eticheta `name` și pune în ea textul `"Alex"`.
* Observă semnul `=`! În KlastScript, `=` **nu** este o ecuație de la matematică, ci o săgeată spre stânga: **„Ia valoarea din dreapta și pune-o în cutiuța din stânga!”**
* Mai târziu, când este ziua lui Alex, nu mai scriem `let` (cutiuța există deja!). Doar schimbăm conținutul ei:
  `age = age + 1` *(scoate vechiul `11` din `age`, adună `1` ca să obții `12` și pune `12` înapoi în cutiuța `age`!)*.

##### Cele trei tipuri de date de bază
Privește cele trei cutiuțe ale lui Mochi — fiecare păstrează un alt **fel** (**tip de date**) de informație:
1. **`String` (Text / Șir de caractere):** Litere, cuvinte sau propoziții scrise între ghilimele: `"Alex"`, `"Raspberry Pi"`, `"123"`.
2. **`Int` (Număr întreg):** Numere scrise **fără** ghilimele, gata pentru calcule adevărate (`+`, `-`, `*`, `/`): `11`, `0`, `-5`, `2026`.
3. **`Bool` (Valoare de adevăr / Întrerupător):** Numit după matematicianul George Boole, acest tip este ca un comutator luminos care poate avea doar două stări: **`true`** *(adevărat / pornit)* sau **`false`** *(fals / oprit)*.

##### Lipirea textelor și a numerelor (`+` și `str()`)
* Între două numere, `+` face adunare: `10 + 5` dă `15`.
* Între texte, `+` le lipește cap la cap: `"Super" + "Mochi"` devine `"SuperMochi"`.
* Poți folosi **`str(age)`** ori de câte ori vrei să transformi un număr sau un `Bool` în text, ca să construiești o propoziție completă!

</td>
</tr>
</table>

```lua
-- Lesson 3.2: Memory Boxes in Action / Cutiuțele cu memorie în acțiune

let name = "Alex"
let age = 11
let ready = true

print("Explorer / Explorator: " + name)
print("Current age / Vârsta actuală: " + str(age))
print("Ready for adventure? / Pregătit de aventură? " + str(ready))

-- Happy birthday! Let's add 1 to the value inside 'age':
-- La mulți ani! Adunăm 1 la valoarea din cutiuța 'age':
age = age + 1
print("Next year, " + name + " will be " + str(age) + "!")
```

> [!IMPORTANT]
> **🔍 `"11"` vs `11` — Spot the Difference! / Observă diferența!**  
> **EN:** `"11" + "1"` glues two texts together into `"111"`, whereas `11 + 1` adds two numbers to get `12`! Keep numbers out of quotation marks whenever you want to do math with them.  
> **RO:** `"11" + "1"` lipește două bucăți de text și rezultă `"111"`, pe când `11 + 1` adună două numere și dă `12`! Scrie numerele fără ghilimele ori de câte ori vrei să faci calcule cu ele.

---

<a id="lesson-3-3"></a>

### Lesson 3.3: Programs That Listen Back (`input`, `input_num`, `dialog_ask` & `dialog_msg`)
### *Lecția 3.3: Programe care te ascultă (`input`, `input_num`, `dialog_ask` și `dialog_msg`)*

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 Part A: Asking Questions in the Console

A conversation where only the computer talks isn't much of a conversation! Let's teach our program to **ask you a question, wait patiently while you type, and remember your answer**.

KlastScript gives you two super-helpful console input functions:

1. **`input(prompt)` — For Text Answers (`String`):**
   ```lua
   let hero = input("What is your name? ")
   ```
   When KlastScript reaches this line, it prints `What is your name? `, pauses *only* your script (the rest of KlastOS stays lively and responsive!), and waits for you to press **`Enter`**. Whatever you typed is placed straight into the `hero` variable box!

2. **`input_num(prompt)` — For Number Answers (`Int`):**
   ```lua
   let age = input_num("How old are you? ")
   ```
   `input_num` automatically converts what you typed into a real `Int` number so you can immediately multiply or add it! Even better: what if someone playfully types `"pizza"` instead of a number? Your program **won't crash**—KlastOS politely lets them try again until they type a valid whole number!

</td>
<td width="50%" valign="top">

#### 🇷🇴 Partea A: Întrebări în consolă

O discuție în care vorbește doar calculatorul nu prea seamănă a conversație adevărată! Hai să învățăm programul nostru **să îți pună o întrebare, să aștepte răbdător răspunsul tău și să îl păstreze în memorie**.

KlastScript îți pune la dispoziție două funcții grozave pentru citirea de la tastatură:

1. **`input(prompt)` — Pentru răspunsuri text (`String`):**
   ```lua
   let erou = input("Cum te cheamă? ")
   ```
   Când KlastScript ajunge la această linie, afișează `Cum te cheamă? `, pune pe pauză *doar* scriptul tău (restul sistemului KlastOS rămâne activ și rapid!) și așteaptă să apeși **`Enter`**. Tot ce ai scris intră direct în cutiuța variabilei `erou`!

2. **`input_num(prompt)` — Pentru răspunsuri numerice (`Int`):**
   ```lua
   let varsta = input_num("Câți ani ai? ")
   ```
   `input_num` transformă automat răspunsul într-un număr întreg (`Int`), gata pentru înmulțiri și adunări! Și mai grozav: ce se întâmplă dacă cineva scrie în glumă `"clătite"` în loc de un număr? Programul tău **nu se blochează** — KlastOS îi cere politicos să încerce din nou până introduce un număr întreg valid!

</td>
</tr>
</table>

```lua
-- Console Conversation Demo / Conversație interactivă în consolă
-- Save as time_travel.ks and run with: run time_travel.ks

let explorer = input("What is your name? / Cum te cheamă? ")
let age = input_num("How old are you? / Câți ani ai? ")

let in_ten_years = age + 10
print("Awesome to meet you, " + explorer + "!")
print("In 10 years, you will be " + str(in_ten_years) + " years old!")
```

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 Part B: Pop-Up TUI Dialog Boxes!

Want your program to look like a real retro desktop utility or adventure game, complete with crisp framed windows right inside your terminal?

KlastScript has built-in **TUI (Text User Interface) Dialog Boxes**:
* **`dialog_ask(title, question)`** — pops up a framed input box with a title bar, lets the user type an answer and press **`Enter`**, and returns their `String`.
* **`dialog_msg(title, message)`** — pops up a framed message card that automatically wraps long sentences and shows an **`[ OK ]`** button (press **`Enter`** or **`Space`** to continue).

Look at how they render live inside KlastOS:

</td>
<td width="50%" valign="top">

#### 🇷🇴 Partea B: Căsuțe de dialog desenate pe ecran!

Vrei ca programul tău să arate ca o aplicație adevărată sau ca un joc de aventură clasic, cu ferestre încadrate elegant chiar în mijlocul terminalului?

KlastScript include funcții speciale pentru **căsuțe de dialog TUI** (*Text User Interface*):
* **`dialog_ask(titlu, intrebare)`** — desenează o fereastră cu chenar și câmp de scriere; utilizatorul tastează răspunsul, apasă **`Enter`**, iar funcția returnează textul (`String`).
* **`dialog_msg(titlu, mesaj)`** — afișează o fereastră de mesaj care împarte automat frazele lungi pe rânduri și are un buton **`[ OK ]`** (apasă **`Enter`** sau **`Space`** pentru a continua).

Privește cum arată în direct în KlastOS:

</td>
</tr>
</table>

<table>
<tr>
<td width="50%" align="center" valign="top">

<img src="../assets/screenshots/tui_dialog_ask.png" alt="dialog_ask TUI input box running inside KlastOS" width="100%">

*`dialog_ask("Salut!", "Cum te cheama?")` waiting for keyboard input • Fereastră `dialog_ask` așteptând răspunsul de la tastatură*

</td>
<td width="50%" align="center" valign="top">

<img src="../assets/screenshots/tui_dialog_msg.png" alt="dialog_msg TUI message box running inside KlastOS" width="100%">

*`dialog_msg("Bine ai venit!", ...)` displaying a framed greeting card • Fereastră `dialog_msg` afișând mesajul de bun venit*

</td>
</tr>
</table>

```lua
-- Try this right now! A similar script is pre-loaded at /examples/en/greet.ks
-- Încearcă acum! Un exemplu asemănător este deja pe card în /examples/ro/bun_venit.ks

-- 1. Ask for the player's name in a framed window / Întrebăm numele într-o fereastră:
let name = dialog_ask("Welcome! / Salut!", "What is your name? / Cum te cheamă?")

-- 2. Ask for their favorite invention / Întrebăm care este invenția preferată:
let dream = dialog_ask("Inventor Card", "What would you love to build, " + name + "?")

-- 3. Show a celebratory pop-up card! / Afișăm felicitarea pe ecran!
let card = "Hello, " + name + "! Mochi cannot wait to help you build: " + dream + "!"
dialog_msg("Official KlastOS Explorer", card)

print("Explorer badge printed for: " + name)
```

---

<a id="ch3-challenges"></a>

## 🏆 Mochi's Workshop Challenges / *Provocările din Atelierul lui Mochi*

<table>
<tr>
<td width="50%" valign="top">

#### 🇬🇧 Ready to Invent on Your Own?
Reading code is great, **writing your own code** is where the real magic happens! Open `KlastEdit` (`edit challenge1.ks`, `edit challenge2.ks`, `edit challenge3.ks`) and try these three mini-missions. Try solving each one before clicking its hint!

</td>
<td width="50%" valign="top">

#### 🇷🇴 Ești gata să inventezi singur?
Să citești cod este grozav, dar **să scrii propriul tău cod** este momentul în care începe adevărata aventură! Deschide `KlastEdit` (`edit provocare1.ks`, `edit provocare2.ks`, `edit provocare3.ks`) și încearcă cele trei mini-misiuni de mai jos. Încearcă-le mai întâi singur, apoi deschide indiciul dacă ai nevoie!

</td>
</tr>
</table>

---

### 🚀 Challenge 1: Mochi's Space Passport / *Provocarea 1: Pașaportul Spațial al lui Mochi*

<table>
<tr>
<td width="50%" valign="top">

**🇬🇧 Mission:**  
Create a script called `passport.ks` that stores four variables using `let`:
1. `captain` (a `String` with your name)
2. `planet` (a `String`, e.g., `"Mars"` or `"Kepler-22b"`)
3. `missions` (an `Int` number of space missions completed)
4. `hyperdrive_ready` (a `Bool` set to `true`)

Print a neat multi-line Space Passport in the terminal using `print(...)` and `str(...)`!

</td>
<td width="50%" valign="top">

**🇷🇴 Misiune:**  
Creează un fișier numit `pasaport.ks` care păstrează patru variabile folosind `let`:
1. `captain` (un `String` cu numele tău)
2. `planet` (un `String`, de exemplu `"Marte"` sau `"Kepler-22b"`)
3. `missions` (un număr întreg `Int` cu numărul de misiuni spațiale)
4. `hyperdrive_ready` (un `Bool` setat pe `true`)

Afișează un Pașaport Spațial ordonat pe mai multe rânduri folosind `print(...)` și `str(...)`!

</td>
</tr>
</table>

<details>
<summary>💡 <strong>Hint for Challenge 1 / Indiciu pentru Provocarea 1</strong></summary>

```lua
-- Starter idea / Punct de pornire:
let captain = "Maya"
let planet = "Mars"
let missions = 7
let hyperdrive_ready = true

print("=== KLASTOS SPACE PASSPORT ===")
print("Captain:    " + captain)
print("Destination:" + " " + planet)
print("Missions:   " + str(missions))
print("Hyperdrive: " + str(hyperdrive_ready))
```

</details>

---

### 🐶 Challenge 2: Your Age in Earth Days & Dog Years / *Provocarea 2: Vârsta ta în zile pe Pământ și ani-cățel*

<table>
<tr>
<td width="50%" valign="top">

**🇬🇧 Mission:**  
Write a script `dog_years.ks` that:
1. Asks for your name with `input(...)`.
2. Asks for your age with `input_num(...)`.
3. Calculates two new variables:
   * `days_on_earth` (`age * 365`)
   * `dog_years` (`age * 7`)
4. Prints a friendly summary telling you approximately how many days you've orbited the Sun and how old you would be as a dog!

</td>
<td width="50%" valign="top">

**🇷🇴 Misiune:**  
Scrie un program `ani_catel.ks` care:
1. Te întreabă cum te cheamă folosind `input(...)`.
2. Te întreabă câți ani ai folosind `input_num(...)`.
3. Calculează două variabile noi:
   * `days_on_earth` (`age * 365`)
   * `dog_years` (`age * 7`)
4. Afișează un mesaj simpatic cu numărul aproximativ de zile petrecute în jurul Soarelui și câți „ani-cățel” ai avea!

</td>
</tr>
</table>

<details>
<summary>💡 <strong>Hint for Challenge 2 / Indiciu pentru Provocarea 2</strong></summary>

```lua
let person = input("Name / Nume: ")
let age = input_num("Age / Vârsta: ")

let days_on_earth = age * 365
let dog_years = age * 7

print("Wow, " + person + "! You have lived around " + str(days_on_earth) + " days!")
print("In dog years, that is " + str(dog_years) + " years old! Woof / Ham!")
```

</details>

---

### 🎭 Challenge 3: The Silly Story Generator! / *Provocarea 3: Generatorul de Povești Trăsnite!*

<table>
<tr>
<td width="50%" valign="top">

**🇬🇧 Mission:**  
Use **`dialog_ask`** three times to ask a friend (without telling them the plot first!) for:
1. A funny animal (e.g., `"penguin"`)
2. A delicious snack (e.g., `"blueberry pancakes"`)
3. A crazy vehicle (e.g., `"flying skateboard"`)

Glue all three answers into one hilarious surprise story and pop it up on screen inside a framed **`dialog_msg`** window!

</td>
<td width="50%" valign="top">

**🇷🇴 Misiune:**  
Folosește **`dialog_ask`** de trei ori ca să rogi un prieten (fără să îi dezvălui povestea dinainte!) să aleagă:
1. Un animal haios (de ex. `"un pinguin"`)
2. O gustare delicioasă (de ex. `"clătite cu afine"`)
3. Un vehicul trăsnit (de ex. `"un skateboard zburător"`)

Combină cele trei răspunsuri într-o poveste-surpriză amuzantă și afișeaz-o pe ecran într-o fereastră încadrată cu **`dialog_msg`**!

</td>
</tr>
</table>

<details>
<summary>💡 <strong>Hint for Challenge 3 / Indiciu pentru Provocarea 3</strong></summary>

```lua
let animal = dialog_ask("Question 1 / 3", "Name a funny animal / Spune un animal haios:")
let snack = dialog_ask("Question 2 / 3", "Name a tasty snack / Spune o gustare gustoasă:")
let vehicle = dialog_ask("Question 3 / 3", "Name a cool vehicle / Spune un vehicul trăsnit:")

let story = "Yesterday, Mochi saw a " + animal + " riding a " + vehicle + " while eating " + snack + "!"
dialog_msg("Silly Story / Povestea Trăsnită", story)
```

</details>

---

<table>
<tr>
<td width="50%" valign="top">

### 🌟 Ready for Part 2?
Awesome job finishing **Part 1**! You now know what algorithms are, met the pioneers who shaped computing, explored KlastOS, and built interactive programs using variables, console input, and TUI dialog boxes.

In [**Part 2**](02_logic_functions_lists.md), Mochi will show you how to teach your programs to **make decisions** (`if / then / else`), **repeat actions** (`for` & `while` loops), build **reusable Lego-block functions** (`func`), and organize **lists** (`[...]`) to create a complete Riddle Quiz game!

</td>
<td width="50%" valign="top">

### 🌟 Pregătit pentru Partea a 2-a?
Bravo pentru parcurgerea **Părții 1**! Acum știi ce este un algoritm, i-ai cunoscut pe pionierii informaticii, ai explorat KlastOS și ai construit programe interactive cu variabile, citire de la tastatură și ferestre de dialog.

În [**Partea a 2-a**](02_logic_functions_lists.md), Mochi îți va arăta cum să îți înveți programele să **ia decizii** (`if / then / else`), să **repete acțiuni** (bucle `for` și `while`), să construiești **funcții reutilizabile** (`func`) și să folosești **liste** (`[...]`) pentru a crea un Joc al Ghicitorilor complet!

</td>
</tr>
</table>

<div align="center">

[**➡️ Continue to Part 2: Decisions, Loops, Functions & Lists (`02_logic_functions_lists.md`)**](02_logic_functions_lists.md)

</div>
