# Descoperă Programarea cu KlastScript și Mochi

**Partea 1: Povești, Pionieri, Spațiul de Lucru și Primele Tale Programe**

---

### Bun venit, exploratorule!

Salutare! Eu sunt **Mochi** și locuiesc chiar în interiorul plăcuței tale Raspberry Pi.

Te-ai întrebat vreodată cum știe un joc video când sare personajul tău, cum urmăresc roboții o linie pe podea sau cum trimit telefoanele mesaje dintr-un colț al lumii în celălalt? Nu este magie la mijloc — fiecare mașinărie urmează instrucțiuni scrise de oameni curioși, exact ca tine.

În această carte nu vei fi doar un *utilizator* al calculatorului. Vei sta de vorbă direct cu **KlastOS**, vei învăța să navighezi rapid între ferestre și fișiere din tastatură și vei scrie propriile tale programe în **KlastScript**! Nu ai nevoie de nicio experiență anterioară — doar de curiozitate și o tastatură.

# Capitolul 1: Cum au învățat oamenii mașinile să gândească

![De la roți dințate din alamă și cartele perforate până la Mochi și Raspberry Pi-ul tău](../../assets/manual/ch1_history_pioneers.jpg)

*De la roți dințate din alamă și cartele perforate până la Mochi și Raspberry Pi-ul tău*

### 1.1 Ce este un algoritm?

Iată un secret care surprinde aproape pe toată lumea la început: **calculatoarele nu sunt deștepte de la sine.**

Un calculator nu poate ghici la ce te gândești și nu improvizează niciodată. În schimb, are două superputeri:
1. Urmează instrucțiunile **incredibil de repede** (milioane de pași în fiecare secundă!).
2. Nu obosește și nu se plictisește niciodată.

Ca să convingem un calculator să ne ajute, îi oferim un **algoritm**. Deși sună misterios, cuvântul înseamnă ceva ce folosești deja în fiecare zi: **o listă clară de pași, puși în ordine, pentru a rezolva o problemă sau a duce o sarcină la bun sfârșit.**

> [!TIP]
> **💡 Știați că? — De unde provine cuvântul „Algoritm”**
> Acum mai bine de 1.200 de ani, la Bagdad, a trăit un matematician strălucit pe nume **Al-Khwarizmi**, care a scris reguli limpezi, pas cu pas, pentru rezolvarea calculelor pe hârtie. Când cărțile sale au ajuns în Europa și au fost traduse în limba latină, numele lui a fost transcris *Algoritmi* — de unde provine cuvântul modern **algoritm**!

Gândește-te la trei algoritmi din viața de zi cu zi pe care îi știi deja:

* **O rețetă de clătite:**
  1. Sparge 2 ouă într-un bol.
  2. Adaugă lapte și făină, apoi amestecă bine.
  3. Încinge tigaia și toarnă un polonic de aluat.
  4. Așteaptă să apară bule mici, apoi întoarce clătita!  
  *(Ce s-ar întâmpla dacă ai inversa pașii și ai încerca să întorci clătita înainte să torni aluatul în tigaie? Un mic dezastru în bucătărie! Ordinea pașilor contează enorm.)*
* **Legatul șireturilor:** Degetele tale o fac aproape automat. Dar încearcă să îi explici la telefon unui roboțel simpatic, încălțat pentru prima oară în teniși: *„Încrucișează șiretul stâng peste cel drept, trece-l pe dedesubt, strânge ușor, formează o buclă...”* Fiecare mișcare este un pas!
* **Indicații pe o hartă a comorilor:** *„Pornește de la stejarul bătrân. Mergi 12 pași spre nord. Cotește la dreapta lângă piatra rotundă.”* Pașii clari duc direct la comoară; pașii neclari te rătăcesc.

Când scriem un algoritm într-o limbă pe care calculatorul o înțelege — cum este **KlastScript** — acel algoritm devine un **program** (sau **cod**).

> [!IMPORTANT]
> **🛟 Plasă de siguranță — Testul lui Mochi cu pâinea prăjită**
> Dacă îi spui unui om *„Pune unt pe pâinea prăjită”*, va lua automat un cuțit și va întinde untul. Dacă îi spui unui robot *„Pune unt pe pâinea prăjită”*, s-ar putea să așeze tot pachetul de unt, cu tot cu ambalaj, peste felie! Dacă un program face vreodată ceva neașteptat, nu te speria — nu ai stricat nimic, doar că mașina a urmat instrucțiunile cuvânt cu cuvânt. Secretul este să împarți ideile mari în pași mici și limpezi!

---

### 1.2 Pionierii care au imaginat calculatoarele moderne

Calculatoarele nu au apărut peste noapte. Ele au prins viață de-a lungul a două secole, datorită unor inventatori și matematicieni cu o imaginație extraordinară:

##### Ada Lovelace (1815–1852) — Prima programatoare din istorie
În anii 1830 — cu mult înainte ca locuințele să aibă lumină electrică! — inventatorul britanic **Charles Babbage** a proiectat o mașinărie uimitoare din mii de roți dințate de alamă, pusă în mișcare cu abur, numită **Mașina Analitică** (*Analytical Engine*). Inspirată de războaiele de țesut mecanice care foloseau **cartele perforate** (cartonașe cu găuri) pentru a țese modele pe mătase, mașina lui Babbage urma să își citească instrucțiunile tot de pe cartele.

Prietena lui, strălucita tânără matematiciană **Ada Lovelace**, a studiat planurile și a observat ceva extraordinar. În 1843, ea a scris un tabel complet de instrucțiuni pas cu pas pentru această mașinărie — **primul program de calculator din istoria omenirii**, cu aproape o sută de ani înainte să fie construit primul calculator electronic! Mai mult, Ada a prezis că, dacă numerele pot reprezenta note muzicale sau litere, asemenea mașini vor putea într-o zi să compună muzică și să creeze imagini, nu doar să facă adunări.

##### Alan Turing (1912–1954) — Mașina Universală
Mult timp, mașinăriile știau să facă **un singur** lucru: o cutiuță muzicală cânta o melodie, o mașină de calcul aduna numere, iar o mașină de scris bătea litere.

În 1936, tânărul matematician **Alan Turing** (pe atunci în vârstă de doar 24 de ani) a pus o întrebare îndrăzneață: *Am putea construi O SINGURĂ mașină care să poată imita ORICE altă mașină?* Pe hârtie, el și-a imaginat un dispozitiv simplu care citește și scrie simboluri pe o bandă lungă de hârtie, urmând un set de reguli. A demonstrat că această **Mașină Universală** poate rezolva *orice* problemă calculabilă — trebuie doar să schimbi instrucțiunile de pe bandă! Orice laptop, telefon sau Raspberry Pi din zilele noastre este o mașină universală Turing în miniatură: schimbi programul, iar același cip se transformă dintr-o tablă de șah într-un atelier de desen sau un browser.

##### Grace Hopper (1906–1992) — Primul compilator și primul „Bug”
Primele calculatoare electronice din anii 1940 ocupau camere întregi, zumzăiau din mii de tuburi și trebuiau programate prin șiruri obositoare de coduri numerice și comutatoare.

Informaticiana și contraamiralul **Grace Hopper** a avut o idee revoluționară: *De ce să obligăm oamenii să vorbească în coduri de numere, când însuși calculatorul ar putea traduce cuvinte obișnuite în instrucțiuni pentru mașină?* Deși mulți i-au spus că „un calculator știe doar aritmetică”, în 1952 ea a creat **primul compilator** — un program-traducător care transformă cuvinte ușor de citit (`print`, `if`, `repeat`) în cod înțeles de procesor. Orice limbaj prietenos de azi, inclusiv **KlastScript**, calcă pe urmele deschise de Grace Hopper!

> [!TIP]
> **💡 Știați că? — Molia adevărată care a dat numele de „Bug”!**
> Pe **9 septembrie 1947**, când uriașul calculator **Harvard Mark II** a început să dea răspunsuri greșite, echipa lui Grace Hopper a verificat comutatoarele mecanice și a descoperit o **molie adevărată** prinsă în Releul nr. 70! Inginerii au lipit-o cu grijă în jurnalul de bord cu notița: *„Primul caz real în care a fost găsită o gâză (bug)”* — pagină păstrată și azi la Muzeul Smithsonian! De atunci, orice eroare dintr-un program se numește **bug**, iar repararea ei se numește **debugging** (*depanare*).

---

### 1.3 Primele calculatoare de acasă: Pornirea direct în cod!

Până spre sfârșitul anilor 1970, calculatoarele existau doar în universități, agenții spațiale și fabrici mari. Apoi a început o revoluție minunată: **microcalculatoarele de acasă**, suficient de mici încât să încapă pe biroul din cameră și să se conecteze direct la televizorul familiei!

În anii 1980 și începutul anilor 1990, milioane de copii au descoperit programarea pe mașini legendare:
* **ZX Spectrum** — un mic calculator negru, celebru pentru tastele sale moi din cauciuc și dunga diagonală în culorile curcubeului.
* **Commodore 64** — o tastatură bej mai solidă, renumită pentru jocurile și muzica ei electronică.
* **Familia românească HC (`HC-85`, `HC-90`, `HC-91`, `HC-2000`)** — construită la București (la ICE Felix), compatibilă cu ZX Spectrum! Copiii din România încărcau jocuri și propriile programe de pe **casete audio** obișnuite, ascultând fluierăturile și cârâitul benzii magnetice în timp ce dungi colorate dansau pe marginea ecranului!

Ce le făcea atât de fermecătoare? **În clipa în care apăsai butonul de pornire, intrau direct într-un limbaj de programare.** Nu existau reclame, zeci de meniuri ascunse sau aplicații care să îți distragă atenția — doar un cursor clipitor care te invita *pe tine* să scrii o comandă, să desenezi un cerc sau să inventezi un joc.

**KlastOS** a fost creat exact în acest spirit! Când Raspberry Pi-ul tău pornește KlastOS, nimic nu îți ascunde cum funcționează mașina. În doar două secunde, **Mochi** îți dă cheile către ecran, tastatură și chiar către pinii electronici reali de pe plăcuță.

---

# Capitolul 2: Faceți cunoștință cu Mochi și KlastOS

### 2.1 Ce se întâmplă când pornești Raspberry Pi-ul?

![Mochi întâmpinându-te pe ecranul nativ de pornire KlastOS](../../assets/screenshots/boot_splash.png)

*Mochi întâmpinându-te pe ecranul nativ de pornire KlastOS*

În clipa în care conectezi alimentarea la Raspberry Pi, are loc o reacție în lanț ultra-rapidă, care durează mai puțin de două secunde:

1. **Trezirea creierului electronic:** Curentul ajunge la procesorul ARM din mijlocul plăcuței verzi. Acesta verifică imediat cardul microSD și încarcă **KlastOS** (`kernel8.img` sau `kernel.img`) direct în memorie.
2. **Mochi aprinde ecranul:** KlastOS comunică cu cipul grafic, pornește monitorul și îl afișează pe **Mochi pe ecranul de pornire**, în timp ce pregătește spațiul de lucru.
3. **Adunarea echipei de Actori:** În loc să fie un singur bloc uriaș și încâlcit de cod, KlastOS funcționează ca o **echipă prietenoasă de specialiști numiți Actori** (*Actors*).

Imaginează-ți o bucătărie aglomerată: dacă un singur bucătar încearcă să taie legume, să coacă pâine, să răspundă la telefon și să spele vase în același timp, o singură clătită arsă blochează tot restaurantul! În schimb, KlastOS are **Actori** dedicați, fiecare cu propria lui **cutie poștală**:
* **`StorageActor`** — bibliotecarul care citește și salvează fișierele tale `.ks` pe cardul SD.
* **`CompositorActor` (`KlastWM`)** — artistul care aranjează ordonat ferestrele una lângă alta pe ecran.
* **`ShellActor`** — pupitrul tău de comandă (`klastos>`), atent la ce scrii la tastatură.
* **`GpioActor`** — paznicul grijuliu al pinilor metalici de pe Raspberry Pi.
* **`ArcadeActor`** — maestrul jocurilor retro integrate (`games`).
* **`ScriptActor`** — alergătorul plin de energie lansat de fiecare dată când *tu* pornești un program **KlastScript**!

> [!IMPORTANT]
> **🛟 Plasă de siguranță — Nu poți bloca niciodată KlastOS!**
> Fiindcă Actorii din KlastOS comunică ordonat prin cutii poștale și își împart timpul politicos, chiar dacă scrii din greșeală o buclă care nu se mai termină, **Raspberry Pi-ul tău nu îngheață niciodată!** Poți apăsa oricând **`Ctrl+C`** ca să oprești instantaneu programul și să revii la `klastos>`.

---

### 2.2 Explorarea terminalului și editorul `KlastEdit`

![KlastOS aranjând terminalul, editorul KlastEdit și documentația unul lângă altul](../../assets/screenshots/desktop_tiling.png)

*KlastOS aranjând terminalul, editorul KlastEdit și documentația unul lângă altul*

La prima pornire de pe cardul microSD, **Mochi** te întâmpină în mijlocul ecranului cu fereastra **Welcome & Quick-Start Guide**, care îți arată dintr-o privire scurtăturile de tastatură, comenzile de bază și oprirea sigură. Apasă **`Enter`**, **`Space`** sau **`Esc`** ca să închizi cartonașul — KlastOS salvează un mic semn (`/.welcomed`) pe cardul SD ca să nu te întrerupă la pornirile viitoare, iar tu îl poți redeschide oricând scriind **`welcome`** (sau **`guide`**)!

Odată ajuns în fereastra **Terminalului**, vei vedea un indicator (*prompt*) care arată așa:

`klastos> `

Acest indicator este modul prin care KlastOS îți spune: *„Te ascult! Ce vrei să facem astăzi?”* Încearcă să tastezi oricare dintre comenzile de mai jos și apasă tasta **`Enter`**:

| Comandă | Ce face |
| :--- | :--- |
| `welcome` *(sau `guide`)* | Redeschide oricând fereastra cu ghidul rapid al lui Mochi (**Welcome & Quick-Start Guide**). |
| `help` | Afișează lista tuturor comenzilor disponibile în terminal. |
| `klastfetch` | Afișează insigna cu Mochi împreună cu memoria, timpul de funcționare și procesorul! |
| `ls` | Arată fișierele din dosarul curent (`ls /examples/ro` arată exemplele în limba română deja instalate!). |
| `edit salut.ks` | Deschide fișierul `salut.ks` în **`KlastEdit`**, editorul tău de cod integrat. |
| `run salut.ks` | Rulează (execută) programul tău KlastScript! |
| `repl` | Deschide modul interactiv rapid KlastScript (`ks> `). Scrie `exit` pentru a ieși. |
| `games` | Arată jocurile arcade integrate (`snake`, `tetris`, `pong`, `batty`) și tabelul recordurilor! |
| `shutdown` | Salvează în siguranță toate datele pe cardul SD și îți confirmă când poți deconecta alimentarea. |

> [!IMPORTANT]
> **🛟 Plasă de siguranță — Folosește mereu `shutdown` înainte să scoți alimentarea!**
> Plăcuța Raspberry Pi nu are o baterie internă ca un laptop, așa că scoaterea bruscă a cablului USB în timp ce `StorageActor` scrie pe cardul microSD este ca și cum ai smulge caietul de sub stilou în mijlocul unei propoziții! Când ai terminat lucrul, scrie **`shutdown`** (sau apasă **`Alt+Shift+Q`**) și așteaptă o secundă ecranul de confirmare al lui Mochi: ***„SD card synced. It is now safe to unplug your Raspberry Pi.”*** Abia apoi scoate cablul USB sau oprește bateria externă, iar fișierele tale vor rămâne mereu intacte!

---

### 2.3 Cum creezi și rulezi primul tău fișier `.ks`

#### Pas cu pas în `KlastEdit`

Fiecare program KlastScript locuiește într-un fișier text cu terminația **`.ks`** (prescurtare de la **K**last**S**cript). Hai să creăm unul chiar acum, în **4 pași simpli**:

1. **Deschide editorul:** La `klastos>`, scrie:
```text
   edit salut.ks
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
4. **Rulează programul:** Înapoi la `klastos>`, scrie:
```text
   run salut.ks
```
   și apasă **`Enter`**. Felicitări — tocmai ai scris, ai salvat și ai rulat un program adevărat direct pe hardware!

> [!IMPORTANT]
> **🛟 Plasă de siguranță — Te-ai încurcat în `KlastEdit`? Tasta `Esc` te salvează mereu!**
> Dacă apeși pe taste și nu apar litere pe ecran, înseamnă doar că ești în modul `-- NORMAL --` — apasă **`i`** ca să începi să scrii! Iar dacă vrei să ieși din modul de scriere sau să anulezi o comandă, apasă **`Esc`** ca să revii în siguranță în modul `-- NORMAL --`. Ai șters ceva din greșeală și nu vrei să salvezi? Apasă `Esc`, tastează **`:q!`** + `Enter`, iar `KlastEdit` se închide lăsând fișierul vechi neatins.

> [!TIP]
> **💡 Știați că? — Experimente instantanee cu `repl`**
> Vrei să încerci o singură linie de KlastScript fără să creezi un fișier? Scrie `repl` la `klastos>`. Vei primi un prompt `ks> ` unde KlastScript execută fiecare linie imediat ce apeși `Enter` (încearcă `print(2 + 2)`!). Scrie `exit` când vrei să te întorci la `klastos>`.

---

# Capitolul 3: Navigarea în `KlastWM` și Înțelegerea Fișierelor și Dosarelor

Înainte să construim jocuri și programe mai mari, hai să facem un scurt tur al **biroului tău de lucru** (`KlastWM`, managerul care aranjează ferestrele pe ecran) și al **dulapului tău cu dosare** (fișierele păstrate pe cardul microSD). Odată ce stăpânești aceste două secrete, te vei mișca prin KlastOS ca un adevărat pilot de navă spațială!

### 3.1 Partea A — Cum funcționează `KlastWM` (Ferestre-mozaic față de ferestre suprapuse)

Dacă ai folosit **Windows** sau **macOS** pe un laptop ori ai atins pictograme pe un **telefon sau o tabletă**, cunoști deja două moduri clasice de lucru:
* **Laptopurile (Windows / macOS) folosesc ferestre *suprapuse*:** Ferestrele noi se așază peste cele vechi, ca niște foi împrăștiate una peste alta pe un birou aglomerat. Trebuie să cauți mouse-ul și să tragi ferestrele la o parte doar ca să vezi notițele ascunse dedesubt!
* **Telefoanele și tabletele arată *o singură aplicație* pe ecran:** Atingi pictograme cu degetul și glisezi înainte și înapoi fiindcă ecranul este mic.

**`KlastWM`** (*Klast Window Manager*) folosește o a treia metodă, extrem de ordonată, numită **Tiling Window Manager** (*manager de ferestre tip mozaic*)!

Gândește-te la o **cutie japoneză Bento** cu compartimente perfecte sau la plăcile unui mozaic așezate una lângă alta pe masă:
1. Când ai deschisă **o singură** fereastră (Terminalul `Shell`), `KlastWM` îi oferă **tot ecranul**.
2. Când deschizi **a doua** fereastră (de exemplu `edit salut.ks`), `KlastWM` împarte automat ecranul **în două jumătăți alăturate** — păstrând fereastra principală **Master** în stânga (`56%` din lățime) și așezând fereastra nouă în coloana **Stack** din dreapta (`44%` din lățime)!
3. Când deschizi **a treia** fereastră (de exemplu manualul în `klast`), coloana din dreapta se împarte îngrijit sus și jos, astfel încât poți citi lecția, poți scrie codul în editor și îl poți rula în terminal **în același timp, fără ca vreo fereastră să se ascundă în spatele alteia!**

```text
+-------------------------------------------------------------------+
| [1:klast] []= TILING  1:shell  *2:KlastEdit  3:klast | Heap | Up  | <- Bara de sus
+-------------------------------------+-----------------------------+
| [#1] shell - Terminal KlastOS       | *[#2] KlastEdit - salut.ks  |
|                                     | [ Save | Reload | Exec |.. ]|
| klastos> edit salut.ks              |   1 | print("Salut Mochi!") |
| klastos> run salut.ks               |   2 |                       |
| Salut Mochi!                        +-----------------------------+
| klastos> _                          | [#3] klast - Cititor Manual |
|                                     | Capitolul 3: KlastWM        |
|      FEREASTRA MASTER (56%)         |     COLOANA STACK (44%)     |
+-------------------------------------+-----------------------------+
```

> [!TIP]
> **💡 Știați că? — De ce centrele spațiale și programatorii preferă ferestrele „Tiling”**
> Inginerii din centrele de control ale rachetelor, dispecerii feroviari și mulți programatori adoră ferestrele aranjate în mozaic deoarece **nicio informație importantă nu poate rămâne ascunsă sub altă fereastră**, iar comenzile din tastatură sunt de până la trei ori mai rapide decât căutatul unui buton minuscul `×` cu mouse-ul!

---

### 3.2 Ghidul rapid al tastelor în `KlastWM` și barele de stare

În `KlastWM`, fereastra activă (cea care ascultă tastatura în acel moment) are un **chenar luminos albastru-cian** și o steluță **`*`** în dreptul numelui ei din **Bara de Stare de Sus**. Iată fișa ta de pilotaj din tastatură:

| Scurtătură / Bară | Ce face |
| :--- | :--- |
| **`Alt+Tab`** *(sau `Alt+j`/`k`)* | **Schimbă fereastra activă:** Mută chenarul luminos de pe o fereastră pe următoarea *(Sfat: `Ctrl+N` face același lucru și prin conexiune serială!)*. |
| **`Alt+z`** / **`Alt+1..9`** | **Zoom și Spații de lucru:** **`Alt+z`** aduce fereastra activă în panoul mare din stânga, iar **`Alt+1`..`Alt+9`** schimbă între 9 birouri virtuale! |
| **`Alt+M`** | **Modul Monocle (Ecran complet):** Mărește fereastra activă pe **tot ecranul** (`[M] MONOCLE`); apasă din nou **`Alt+M`** ca să revii la mozaicul alăturat (`[]= TILING`) *(Sfat: funcționează și `Ctrl+T`!)*. |
| **`Alt+Enter`** | **Deschide un Terminal Nou:** Deschide o fereastră nou-nouță de terminal `klastos>` alături de aplicațiile active! |
| **`Alt+Q`** | **Închide fereastra activă:** Închide curat aplicația curentă *(poți apăsa și `q` în `klast` sau `:q` în `KlastEdit`)*. |
| **`Alt+Shift+Q`** | **Oprire Sigură:** Salvează datele pe cardul SD și afișează ecranul lui Mochi de deconectare sigură (echivalent cu `shutdown`). |
| **Bara de Stare de Sus** | Arată spațiul de lucru (`1:klast`), modul de afișare (`[]= TILING` sau `[M] MONOCLE`), lista ferestrelor deschise (`*` = activă), iar în dreapta procesorul, memoria (`Heap`) și ceasul! |
| **Bara de comenzi `KlastEdit`** | În `KlastEdit`, apasă **`Tab`** (în modul `-- NORMAL --`) pentru a urca în bara **`[ Save | Reload | Exec | Close ]`**, alege cu săgețile `Stânga` / `Dreapta` și confirmă cu **`Enter`**! |

> [!IMPORTANT]
> **🛟 Plasă de siguranță — „Am apăsat `Alt+M` și au dispărut celelalte ferestre!”**
> Stai liniștit — nu s-a închis și nu s-a șters nimic! Privește în colțul din stânga-sus al ecranului: când scrie **`[M] MONOCLE`**, `KlastWM` ține o lupă mare peste *o singură* fereastră, în timp ce celelalte așteaptă cuminți în spate (le vezi în continuare numele în bara de sus!). Apasă din nou **`Alt+M`** oricând vrei să vezi toate ferestrele una lângă alta.

---

### 3.3 Partea B — Fișiere, Dosare și Dulapul Sistemului de Fișiere

După ce scrii un joc grozav în KlastScript și oprești Raspberry Pi-ul seara, cum își amintește el fiecare linie de cod a doua zi dimineață?

Datorită celor trei elemente de bază păstrate pe cardul tău microSD:

1. **Fișierul (*File*) — O filă digitală de caiet:**  
   Orice program, poveste sau notiță salvată este un **fișier**. Numele unui fișier are de obicei două părți despărțite printr-un punct (`.`):
   * **Numele** ales de tine (`salut`, `zaruri`, `welcome`), plus
   * **Extensia** de după punct, care îi spune lui KlastOS *ce fel* de informație se află înăuntru:
     * **`.ks`** — un program **KlastScript** gata de rulat (`salut.ks`, `zaruri.ks`)
     * **`.txt`** — o notiță text simplă (`welcome.txt`)
     * **`.md`** — o pagină **Markdown** frumos formatată, ca acest manual (`bookmarks.md`)
2. **Dosarul / Directorul (*Folder / Directory*) — Un dosar cartonat cu etichetă:**  
   Dacă ai ține 200 de fișe școlare amestecate într-un singur teanc pe covor, ți-ar lua o oră să găsești tema la matematică! Un **dosar** (numit și **director**) este o mapă cu nume care adună la un loc fișiere înrudite — și poate conține chiar și alte dosare mai mici în interior!
3. **Sistemul de fișiere (*File System*) — Dulapul organizator:**  
   **Sistemul de fișiere** este catalogul ordonat de pe cardul microSD (administrat de `StorageActor`) care știe exact în ce sertar se află fiecare dosar și fiecare fișier.

> [!TIP]
> **💡 Știați că? — Cardul tău SD vorbește limba universală FAT32!**
> KlastOS salvează fișierele folosind formatul universal **FAT32**. Asta înseamnă că, dacă oprești Raspberry Pi-ul și introduci cardul microSD într-un laptop cu Windows, macOS sau Linux, toate programele tale `.ks` apar imediat acolo ca fișiere obișnuite pe care le poți copia sau trimite prietenilor!

---

### 3.4 Arborele Răsturnat al Fișierelor și Comenzile de Bază

Cum încap dosarele unele în altele? Informaticienii își imaginează sistemul de fișiere ca pe un **copac desenat cu susul în jos**:
* Chiar în **vârf** se află **Rădăcina** (*Root*), scrisă printr-o singură bară înclinată: **`/`**.
* Din `/` coboară **ramurile** principale (dosarele precum `/examples/`, `/bookmarks/` și `/manual/`).
* La capătul ramurilor stau **frunzele** (fișierele individuale precum `salut.ks` sau `welcome.txt`).

Privește cum arată arborele de pe cardul tău microSD KlastOS (observă că `/examples/` conține două dosare mai mici: `en/` pentru programele în engleză și `ro/` pentru cele în română):

```text
                        [ / ]  (Rădăcina cardului SD)
                          |
     +--------------------+-----------+------------------+
     |                    |           |                  |
  welcome.txt       /examples/   /bookmarks/         /manual/
  bookmarks.md            |           |                  |
                     +----+----+   pagina_salvata.md +----+----+
                     |         |                     |         |
                    /en/      /ro/                  /en/      /ro/
                     |         |                     |         |
                 hello.ks  salut.ks            01_story...  01_story...
                 dice.ks   zaruri.ks
```

Când scriem **`/examples/ro/zaruri.ks`**, îi spunem **cale** (*path*) — este adresa exactă pornind din rădăcina `/`, intrând în dosarul `examples`, apoi în subdosarul `ro`, și alegând fișierul `zaruri.ks`!

Încearcă aceste **5 comenzi esențiale pentru fișiere** la promptul `klastos>`:

| Comandă | Exemplu | Ce face |
| :--- | :--- | :--- |
| **`ls`** *(listare)* | `ls` sau `ls /examples/ro` | Afișează toate fișierele și dosarele dintr-un director. |
| **`mkdir`** *(dosar nou)* | `mkdir /jocuri` | Creează un dosar nou-nouț, gol! |
| **`cat`** *(afișare)* | `cat /welcome.txt` | Afișează pe ecran textul dintr-un fișier. |
| **`cp`** *(copiere)* | `cp salut.ks copie.ks` | Creează o copie identică a unui fișier. |
| **`rm`** *(ștergere)* | `rm copie.ks` | Șterge definitiv un fișier de care nu mai ai nevoie. |

*(Comenzi bonus de explorator: `pwd` îți arată în ce dosar te afli acum, `cd /examples/ro` intră într-un dosar, `cd /` te întoarce în rădăcină, iar `mv vechi.ks nou.ks` redenumește sau mută un fișier!)*

> [!TIP]
> **💡 Știați că? — De ce vârful copacului se numește „Rădăcină” (`/`)?**
> Copacii din natură au rădăcina în pământ și cresc în sus, dar pe o foaie de hârtie sau pe tablă este mult mai ușor să desenezi o schemă **de sus în jos**! Primii informaticieni au desenat punctul de pornire `/` sus pe tablă și i-au păstrat numele de **rădăcină** (*root*).

> [!IMPORTANT]
> **🛟 Plasă de siguranță — Fă o copie cu `cp` înainte să folosești `rm`!**
> Comanda `rm` din terminal nu are un „Coș de reciclare” — când scrii `rm test.ks`, fișierul dispare imediat! Înainte să faci modificări curajoase la jocul tău preferat, scrie **`cp jocul_meu.ks jocul_meu_rezerva.ks`** ca să ai mereu o copie la adăpost. *(Și stai fără grijă: sistemul KlastOS pornește din fișierele sale protejate de kernel, deci experimentele cu programele `.ks` nu pot strica niciodată Raspberry Pi-ul!)*

---

# Capitolul 4: De vorbă cu calculatorul (`print`, `input` și `dialog_msg`)

### Lecția 4.1: Primul tău program (`print` și comentariile `--`)

Încă din anii 1970, programatorii care învață un limbaj nou încep cu o tradiție simpatică: învață calculatorul să spună **„Salut, Lume!”** (*„Hello, World!”*).

Hai să privim cu atenție fiecare piesă din primul nostru program:
* **`print(...)`** este o comandă gata pregătită (programatorii o numesc **funcție**) care afișează pe ecran ceea ce îi dăm.
* **`( )` Parantezele rotunde** sunt ca o tăviță pe care așezăm mesajul oferit funcției `print`.
* **`" "` Ghilimelele** înconjoară textul exact. Fără ghilimele, KlastScript ar crede că `Salut` este numele unei comenzi sau al unei variabile! Tot ce stă între `" "` este afișat literă cu literă.
* **`--` Două liniuțe** încep un **comentariu**. Comentariile sunt notițe prietenoase pentru *oamenii* care citesc codul — KlastScript ignoră complet tot ce urmează după `--` până la capătul rândului.

Poți scrie oricâte linii `print` dorești; KlastScript le execută **de sus în jos, rând cu rând** — exact ca atunci când citești o poveste!

```lua
-- Lecția 4.1: Îl facem pe Mochi să vorbească!
-- Salvează ca salut_mochi.ks și rulează cu: run salut_mochi.ks

print("Salut, Lume!")
print("")
print("  =^.^=   < Miau! Bine ai venit în KlastScript! >")
print(" ( o.o )  < Hai să inventăm ceva grozav astăzi! >")
print("  > ^ <")
```

---

### Lecția 4.2: Cutiuțele cu memorie — Variabile și tipuri de date

![Cutiuțele cu memorie ale lui Mochi: fiecare variabilă are o etichetă pe exterior și păstrează o valoare în interior](../../assets/manual/ch3_memory_boxes.jpg)

*Cutiuțele cu memorie ale lui Mochi: fiecare variabilă are o etichetă pe exterior și păstrează o valoare în interior*

Dacă un program doar afișează propoziții fixe, nu poate ține minte nimic nou. Pentru a construi jocuri, calculatoare de buzunar sau invenții inteligente, programul nostru are nevoie de **memorie**!

În programare, păstrăm informațiile în **variabile**. Imaginează-ți un rând de cutiuțe din lemn pe bancul de lucru al lui Mochi (exact ca în ilustrația de mai sus):
* Fiecare cutiuță primește o **etichetă cu un nume** pe partea din față (în desenul lui Mochi scrie `name`, `age`, `ready`, iar în programele noastre le vom numi în română: `nume`, `varsta`, `gata`).
* În interiorul cutiuței așezăm **o valoare** (`"Alex"`, `11`, `true`).

##### Cum creăm o cutiuță cu `let`
În KlastScript, cuvântul **`let`** creează o cutiuță nou-nouță și așază prima valoare înăuntru:
* `let nume = "Alex"` → creează o cutiuță cu eticheta `nume` și pune în ea textul `"Alex"`.
* Observă semnul `=`! În KlastScript, `=` **nu** este o ecuație de la matematică, ci o săgeată spre stânga: **„Ia valoarea din dreapta și pune-o în cutiuța din stânga!”**
* Mai târziu, când este ziua lui Alex, nu mai scriem `let` (cutiuța există deja!). Doar schimbăm conținutul ei:
  `varsta = varsta + 1` *(scoate vechiul `11` din `varsta`, adună `1` ca să obții `12` și pune `12` înapoi în cutiuța `varsta`!)*.

##### Cele trei tipuri de date de bază
Privește cele trei cutiuțe ale lui Mochi — fiecare păstrează un alt **fel** (**tip de date**) de informație:
1. **`String` (Text / Șir de caractere):** Litere, cuvinte sau propoziții scrise între ghilimele: `"Alex"`, `"Raspberry Pi"`, `"123"`.
2. **`Int` (Număr întreg):** Numere scrise **fără** ghilimele, gata pentru calcule adevărate (`+`, `-`, `*`, `/`): `11`, `0`, `-5`, `2026`.
3. **`Bool` (Valoare de adevăr / Întrerupător):** Numit după matematicianul George Boole, acest tip este ca un comutator luminos care poate avea doar două stări: **`true`** *(adevărat / pornit)* sau **`false`** *(fals / oprit)*.

##### Lipirea textelor și a numerelor (`+` și `str()`)
* Între două numere, `+` face adunare: `10 + 5` dă `15`.
* Între texte, `+` le lipește cap la cap: `"Super" + "Mochi"` devine `"SuperMochi"`.
* Poți folosi **`str(varsta)`** ori de câte ori vrei să transformi un număr sau un `Bool` în text, ca să construiești o propoziție completă!

```lua
-- Lecția 4.2: Cutiuțele cu memorie în acțiune

let nume = "Alex"
let varsta = 11
let gata = true

print("Explorator: " + nume)
print("Vârsta actuală: " + str(varsta))
print("Pregătit de aventură? " + str(gata))

-- La mulți ani! Adunăm 1 la valoarea din cutiuța 'varsta':
varsta = varsta + 1
print("Anul viitor, " + nume + " va împlini " + str(varsta) + " ani!")
```

> [!IMPORTANT]
> **🛟 Plasă de siguranță — `"11"` față de `11`: Observă diferența!**
> `"11" + "1"` lipește două bucăți de text și rezultă `"111"`, pe când `11 + 1` adună două numere și dă `12`! Scrie numerele fără ghilimele ori de câte ori vrei să faci calcule cu ele — și folosește `str(...)` când vrei să le lipești într-o propoziție.

---

### Lecția 4.3: Programe care te ascultă (`input`, `input_num`, `dialog_ask` și `dialog_msg`)

#### Partea A: Întrebări în consolă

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
   `input_num` transformă automat răspunsul într-un număr întreg (`Int`), gata pentru înmulțiri și adunări!

> [!IMPORTANT]
> **🛟 Plasă de siguranță — Ce se întâmplă dacă cineva scrie `"clătite"` în loc de un număr?**
> Încearcă fără teamă! Când `input_num` așteaptă un număr și cineva scrie în glumă `"clătite"`, **programul tău nu dă eroare și nu se închide!** KlastScript observă automat că nu este un număr și îi cere jucătorului, politicos, să încerce din nou.

```lua
-- Conversație interactivă în consolă
-- Salvează ca calatorie_timp.ks și rulează cu: run calatorie_timp.ks

let explorator = input("Cum te cheamă? ")
let varsta = input_num("Câți ani ai? ")

let peste_zece_ani = varsta + 10
print("Mă bucur să te cunosc, " + explorator + "!")
print("Peste 10 ani vei avea " + str(peste_zece_ani) + " ani!")
```

#### Partea B: Căsuțe de dialog desenate pe ecran!

Vrei ca programul tău să arate ca o aplicație adevărată sau ca un joc de aventură clasic, cu ferestre încadrate elegant chiar în mijlocul terminalului?

KlastScript include funcții speciale pentru **căsuțe de dialog TUI** (*Text User Interface*):
* **`dialog_ask(titlu, intrebare)`** — desenează o fereastră cu chenar și câmp de scriere; utilizatorul tastează răspunsul, apasă **`Enter`**, iar funcția returnează textul (`String`).
* **`dialog_msg(titlu, mesaj)`** — afișează o fereastră de mesaj care împarte automat frazele lungi pe rânduri și are un buton **`[ OK ]`** (apasă **`Enter`** sau **`Space`** pentru a continua).

Privește cum arată în direct în KlastOS:

![Fereastră `dialog_ask` așteptând răspunsul de la tastatură](../../assets/screenshots/tui_dialog_ask.png)

*Fereastră `dialog_ask` așteptând răspunsul de la tastatură*

![Fereastră `dialog_msg` afișând mesajul de bun venit](../../assets/screenshots/tui_dialog_msg.png)

*Fereastră `dialog_msg` afișând mesajul de bun venit*

```lua
-- Încearcă acum! Un exemplu asemănător este deja pe card în /examples/ro/bun_venit.ks

-- 1. Întrebăm numele într-o fereastră cu chenar
let nume = dialog_ask("Salut!", "Cum te cheamă?")

-- 2. Întrebăm care este invenția preferată
let vis = dialog_ask("Legitimație de Inventator", "Ce ți-ar plăcea să construiești, " + nume + "?")

-- 3. Afișăm felicitarea pe ecran!
let felicitare = "Salut, " + nume + "! Mochi abia așteaptă să construiți împreună: " + vis + "!"
dialog_msg("Explorator Oficial KlastOS", felicitare)

print("Legitimație tipărită pentru: " + nume)
```

---

## Provocările din Atelierul lui Mochi

#### Ești gata să inventezi singur?
Să citești cod este grozav, dar **să scrii propriul tău cod** este momentul în care începe adevărata aventură! Deschide `KlastEdit` (`edit provocare1.ks`, `edit provocare2.ks`, `edit provocare3.ks`) și încearcă cele trei mini-misiuni de mai jos. Încearcă-le mai întâi singur, apoi privește indiciul dacă ai nevoie!

---

### Provocarea 1: Pașaportul Spațial al lui Mochi

**Misiune:**
Creează un fișier numit `pasaport.ks` care păstrează patru variabile folosind `let`:
1. `capitan` (un `String` cu numele tău)
2. `planeta` (un `String`, de exemplu `"Marte"` sau `"Kepler-22b"`)
3. `misiuni` (un număr întreg `Int` cu numărul de misiuni spațiale)
4. `propulsie_gata` (un `Bool` setat pe `true`)

Afișează un Pașaport Spațial ordonat pe mai multe rânduri folosind `print(...)` și `str(...)`!

#### Indiciu pentru Provocarea 1

```lua
-- Punct de pornire:
let capitan = "Maya"
let planeta = "Marte"
let misiuni = 7
let propulsie_gata = true

print("=== PAȘAPORT SPAȚIAL KLASTOS ===")
print("Căpitan:    " + capitan)
print("Destinație: " + planeta)
print("Misiuni:    " + str(misiuni))
print("Propulsie:  " + str(propulsie_gata))
```

---

### Provocarea 2: Vârsta ta în zile pe Pământ și ani-cățel

**Misiune:**
Scrie un program `ani_catel.ks` care:
1. Te întreabă cum te cheamă folosind `input(...)`.
2. Te întreabă câți ani ai folosind `input_num(...)`.
3. Calculează două variabile noi:
   * `zile_pe_pamant` (`varsta * 365`)
   * `ani_catel` (`varsta * 7`)
4. Afișează un mesaj simpatic cu numărul aproximativ de zile petrecute în jurul Soarelui și câți „ani-cățel” ai avea!

#### Indiciu pentru Provocarea 2

```lua
let persoana = input("Numele tău: ")
let varsta = input_num("Vârsta ta: ")

let zile_pe_pamant = varsta * 365
let ani_catel = varsta * 7

print("Uau, " + persoana + "! Ai călătorit în jurul Soarelui cam " + str(zile_pe_pamant) + " zile!")
print("În ani-cățel, asta înseamnă " + str(ani_catel) + " ani! Ham!")
```

---

### Provocarea 3: Generatorul de Povești Trăsnite!

**Misiune:**
Folosește **`dialog_ask`** de trei ori ca să rogi un prieten (fără să îi dezvălui povestea dinainte!) să aleagă:
1. Un animal haios (de ex. `"un pinguin"`)
2. O gustare delicioasă (de ex. `"clătite cu afine"`)
3. Un vehicul trăsnit (de ex. `"un skateboard zburător"`)

Combină cele trei răspunsuri într-o poveste-surpriză amuzantă și afișeaz-o pe ecran într-o fereastră încadrată cu **`dialog_msg`**!

#### Indiciu pentru Provocarea 3

```lua
let animal = dialog_ask("Întrebarea 1 / 3", "Spune un animal haios:")
let gustare = dialog_ask("Întrebarea 2 / 3", "Spune o gustare gustoasă:")
let vehicul = dialog_ask("Întrebarea 3 / 3", "Spune un vehicul trăsnit:")

let poveste = "Ieri, Mochi a văzut " + animal + " conducând " + vehicul + " în timp ce mânca " + gustare + "!"
dialog_msg("Povestea Trăsnită!", poveste)
```

---

### Pregătit pentru Partea a 2-a?
Bravo pentru parcurgerea **Părții 1**! Acum știi ce este un algoritm, i-ai cunoscut pe pionierii informaticii, stăpânești ferestrele din `KlastWM` și arborele de fișiere de pe cardul SD și ai construit programe interactive cu variabile, citire de la tastatură și ferestre de dialog.

În [**Partea a 2-a**](02_logic_functions_lists.md), Mochi îți va arăta cum să îți înveți programele să **ia decizii** (`if / then / else`), să **repete acțiuni** (bucle `for` și `while`), să construiești **funcții reutilizabile** (`func`) și să folosești **liste** (`[...]`) pentru a crea un Joc al Ghicitorilor complet!
