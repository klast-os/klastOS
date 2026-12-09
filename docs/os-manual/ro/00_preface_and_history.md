# Prefață: De ce să construim un nou sistem de operare?

Fiecare generație de ingineri software moștenește un paradox fascinant. Calculatoarele de pe birourile și din buzunarele noastre sunt adevărate miracole ale ingineriei în siliciu — capabile să execute miliarde de operații pe secundă — și totuși sistemele de operare dominante (Linux, Windows, macOS) au crescut în monumente uriașe de treizeci până la cincizeci de milioane de linii de cod istoric C și C++. Pentru un student curios, un pasionat de electronică (*maker*) sau un inginer embedded care își pune întrebarea firească *„Ce se întâmplă, de fapt, între clipa în care conectez alimentarea și apariția primilor pixeli pe ecran?”*, sistemele moderne par mai puțin un atelier deschis și mai degrabă o cutie neagră sigilată.

**KlastOS** (`v0.1.0 „Mochi”`) s-a născut dintr-o convingere simplă: **un sistem de operare poate fi suficient de suplu încât o singură persoană să îl poată citi cap-coadă — de la secvența de boot în asamblare până la browserul web — într-un singur sfârșit de săptămână, suficient de sigur încât codul utilizatorului să nu poată corupe mașina, și suficient de primitor încât un copil de zece ani să scrie primul său program chiar din prima zi.**

Această dublă misiune modelează fiecare decizie arhitecturală a proiectului.

## Misiunea 1 — Un laborator educațional pentru pasionați, studenți și ingineri OS

Majoritatea sistemelor de operare didactice sau de hobby reimplementează fidel UNIX-ul anilor 1970: un nucleu monolitic în C, fire de execuție preemptive care modifică structuri globale partajate în spatele unor ierarhii complexe de lacăte (*mutexes*), apeluri `fork()` și `exec()` și o interfață POSIX. Deși valoroasă istoric, această cale ascunde o întreagă familie de arhitecturi mult mai limpezi.

KlastOS propune un laborator deschis, construit pe principii moderne:

- **100% Bare-Metal `#![no_std]` în Rust (Ediția 2024):** Scris de la zero, fără nicio dependență de Linux, `libc` sau POSIX. În întregul strat de abstractizare hardware (`klastos-hal`), în motorul grafic 2D (`klastos-gfx`), în serviciile de sistem (`klastos-services`) și în interpretul educațional (`klastos-klastscript`), directiva `#![forbid(unsafe_code)]` este impusă direct de compilator. Blocurile `unsafe` strict necesare interacțiunii cu siliciul sunt izolate în pachetele de arhitectură (`klastos-arch-arm`, `klastos-arch-aarch64`), în driverele MMIO (`klastos-bcm283x`) și în alocatorul de memorie cu coalescență (`FreeListAllocator`).
- **Micro-arhitectură pură bazată pe Actori:** Fiecare driver, sistem de fișiere, compozitor de ferestre, stivă TCP/IP + TLS 1.3, editor de cod, browser și interpret de scripturi este un automat cu stări finit și izolat, care implementează trăsătura `klastos_kernel::Actor`. Actorii **nu partajează memorie mutabilă**; ei comunică exclusiv prin trimiterea de valori tipizate `Message` către cutii poștale cu capacitate mărginită (`ActorId`).
- **Transparență și observabilitate în timp real:** Deoarece întreaga comunicare trece prin cutii poștale explicite în loc de pointeri globali ascunși, starea sistemului poate fi inspectată în orice clipă. Comenzile `ps` și `top` afișează în direct numărul de mesaje rutate, gradul de ocupare al fiecărei cutii poștale (`0/256`), starea ciclului de viață (`READY`, `FW_WT`, `NO_FW`) și atribuirea exactă în octeți a memoriei *heap* pentru fiecare actor — transferând contabilitatea memoriei chiar și atunci când o listă grafică `DrawList` sau un fișier citit trece de la un actor la altul.

## Misiunea 2 — O poartă sigură și prietenoasă spre programare pentru copii

A doua motivație fundamentală a sistemului KlastOS privește cu recunoștință spre epoca de aur a microcalculatoarelor de acasă din anii 1980 și începutul anilor 1990: **BBC Micro**, **Sinclair ZX Spectrum**, **Commodore 64** și îndrăgita familie românească **HC** (**HC-85**, **HC-90**, **HC-91**, **HC-2000**, produse la ICE Felix București). Când un copil apăsa butonul de pornire al acelor mașini, nu îl întâmpinau conturi cloud, reclame, fluxuri algoritmice sau medii de dezvoltare de zeci de gigaocteți. În două secunde, un cursor clipitor îl invita să scrie cod și să stăpânească întregul ecran.

KlastOS readuce această simplitate calmă și autonomă pe o plăcuță accesibilă **Raspberry Pi Zero W** sau **Raspberry Pi Zero 2 W**:

- **Pornire instantanee direct în creație:** În aproximativ 1,5 secunde de la alimentare, mascota noastră oficială **Mochi** îl salută pe tânărul explorator pe ecranul nativ de boot VideoCore IV și deschide spațiul `KlastWM` cu terminalul `klastos>`, editorul modal `KlastEdit`, cititorul `klast` (cu manualele bilingve preinstalate în `/manual/` și `/os-manual/`) și limbajul educațional integrat **KlastScript** (`.ks`).
- **Plase de siguranță arhitecturale pentru începători:** Aceleași granițe stricte dintre actori, proiectate pentru robustețea nucleului, protejează natural și experimentele copiilor:
  - **Planificare cooperativă cu buget de pași:** `ScriptActor` execută bytecode-ul KlastScript în felii cooperative de câte `256` de instrucțiuni (`DEFAULT_STEP_BUDGET`). Chiar dacă un elev scrie `while true do end`, compozitorul grafic, ceasul și tastatura rămân perfect fluide — o simplă apăsare pe `Ctrl+C` plasează un mesaj urgent `Message::ScriptInterrupt` în capul cutiei poștale a actorului și oprește scriptul instantaneu.
  - **Protecția pinilor hardware GPIO:** `GpioActor` aplică o listă albă verificată la compilare (`USER_SAFE_GPIO_PINS`) de 19 pini siguri de pe conectorul cu 40 de pini, blocând orice reconfigurare accidentală a liniilor UART, a controlerului cardului microSD (Arasan EMMC) sau a magistralei SDIO pentru cipul Wi-Fi CYW43.
  - **Bucuria matematicii vizuale:** Ferestrele de dialog TUI (`dialog_msg`, `dialog_ask`, `dialog_choice`) și pânza de geometrie plană cu sub-pixeli Unicode Braille `2×4` și fereastră vectorială în `KlastWM` (`geo_axes`, `geo_triangle`, `geo_circle`) transformă algoritmii și geometria de la școală în construcții vizuale imediate.

---

# Capitolul 0: O scurtă istorie a sistemelor de operare bazate pe actori și schimb de mesaje

Pentru a înțelege *de ce* KlastOS înlocuiește firele de execuție cu memorie partajată și apelurile monolitice cu actori și mesaje tipizate, merită să urmărim firul intelectual de jumătate de secol pe care se sprijină arhitectura noastră.

## 1973 — Modelul Actorilor al lui Carl Hewitt

În 1973, **Carl Hewitt**, **Peter Bishop** și **Richard Steiger** (MIT) au publicat lucrarea fondatoare *„A Universal Modular ACTOR Formalism for Artificial Intelligence”*. Confruntați cu fragilitatea programelor concurente, ei au propus o unitate universală remarcabil de simplă: **Actorul**.

Un actor este o entitate computațională independentă care își păstrează starea complet privată. La primirea unui mesaj, un actor poate executa doar trei acțiuni finite:
1. Să trimită un număr finit de mesaje altor actori ale căror adrese le cunoaște.
2. Să creeze (*spawn*) un număr finit de actori noi.
3. Să își stabilească starea internă cu care va prelucra *următorul* mesaj sosit.

Consecința decisivă: **doi actori nu citesc și nu modifică niciodată simultan memoria celuilalt.** Condițiile de cursă (*data races*), interblocările (*deadlocks*) pe ierarhii de lacăte și inversiunile de prioritate dispar prin însăși construcția modelului.

## 1978 — Procesele Secvențiale Comunicante (CSP) ale lui Tony Hoare

Cinci ani mai târziu, **C. A. R. (Tony) Hoare** a publicat *„Communicating Sequential Processes”* (1978), oferind o algebră formală pentru procese secvențiale care interacționează exclusiv prin canale explicite de comunicare, nu prin variabile globale partajate. Principiul formulat pe baza CSP — devenit ulterior deviza limbajului Go și un pilon al ecosistemului Rust — sintetizează esența acestei paradigme:

> *„Nu comunicați partajând memorie; în schimb, partajați memoria comunicând.”*

CSP a consacrat disciplina **protocoalelor de comunicare strict tipizate**, inspirând direct enumerarea închisă și verificată exhaustiv de compilator `klastos_kernel::Message`.

## Anii 1980 — Procesorul INMOS Transputer și sistemul Helios OS

În anii 1980, compania britanică **INMOS** a demonstrat că schimbul de mesaje nu este doar o construcție teoretică, ci poate rula cu eficiență maximă direct pe siliciu. Proiectat împreună cu limbajul **Occam** al lui David May (derivat din CSP), microprocesorul **Transputer** integra canale hardware de mesaje și un planificator ultra-ușor microcodat pe același cip VLSI, renunțând intenționat la unități MMU greoaie în favoarea unui debit determinist.

Sistemele de operare dezvoltate pentru rețele de Transputere — în special **Helios OS** (proiectat de Tim King la Perihelion Software) — au dovedit că sistemele de fișiere, serverele grafice și driverele structurate ca servere de mesaje pot funcționa impecabil pe hardware modest, fără costul comutării tabelelor de pagini.

## 1986 — Erlang și mașina virtuală BEAM (Joe Armstrong)

În 1986, la Laboratorul de Informatică Ericsson, **Joe Armstrong**, **Robert Virding** și **Mike Williams** căutau o arhitectură capabilă de o disponibilitate de „nouă cifre de nouă” (`99,9999999%`) pentru centralele telefonice. Limbajul **Erlang** și mașina virtuală **BEAM** au îmbinat izolarea actorilor lui Hewitt cu planificarea bazată pe **bugete de reducții**:

- Fiecare proces Erlang deține propriul *heap* izolat, execută un buget finit de pași (*reductions*) înainte de a ceda cooperativ procesorul și comunică exclusiv prin mesaje asincrone.
- Fiindcă un proces defect nu poate altera memoria vecinilor săi, Erlang a consacrat filozofia *„let it crash”* (izolarea și repornirea curată a componentei afectate, fără căderea întregului sistem).

KlastOS coboară conceptul bugetelor de reducții din BEAM direct pe hardware bare-metal în Rust: `ScriptActor` cedează execuția la fiecare `256` de instrucțiuni VM, `StorageActor` cedează la fiecare fragment de `2 KiB` citit de pe cardul SD, iar `Scheduler::poll_io_and_step` limitează turele consecutive (`MAX_TURNS_PER_PUMP = 64`) astfel încât consola serială și interfața grafică să răspundă instantaneu.

## Sfârșitul anilor 1980–Anii 1990 — Plan 9 from Bell Labs, QNX și microkernel-urile L4

Chiar și creatorii UNIX-ului au recunoscut că nucleul monolitic devenise prea încărcat. La Bell Labs, **Ken Thompson**, **Rob Pike**, **Dave Presotto** și **Phil Winterbottom** au creat **Plan 9 from Bell Labs**, unificând ferestrele (`rio`), editoarele (**Acme**) și rețeaua în jurul unui protocol curat de mesaje (`9P`). Editorul *Acme* al lui Rob Pike — cu bara sa minimalistă de comenzi text — a inspirat direct bara de sus `[ Save | Reload | Exec | Close ]` și verbele `:exec` din editorul `KlastEdit` al KlastOS.

În paralel, microkernel-urile industriale au validat schimbul de mesaje în sisteme critice în timp real:
- **QNX** (Gordon Bell și Dan Dodge) a mutat driverele, sistemele de fișiere și stiva de rețea în afara nucleului, în procese izolate care comunică prin mesaje, propulsând echipamente spațiale, medicale și auto.
- Familia de microkernel-uri **L4** a lui **Jochen Liedtke** (începând din 1993) a demontat mitul conform căruia comunicarea inter-proces (IPC) ar fi lentă, demonstrând că o bază minimală de cod de încredere (*Trusted Computing Base*) poate atinge performanțe excepționale.

## Anii 2000–2020 — Singularity, Redox OS și Tock OS

Microkernel-urile clasice precum QNX și L4 depindeau încă de tabelele de pagini ale unui MMU hardware pentru a izola procesele-server — plăcind prețul invalidărilor TLB pe procesoare mici, cu un singur nucleu.

În 2005, **Galen Hunt** și **James Larus** (Microsoft Research) au prezentat **Singularity**, un sistem de operare scris într-un limbaj cu siguranță a tipurilor (Sing#), bazat pe **Procese Izolate Software (SIPs)** într-un singur spațiu fizic de adrese. Singularity a demonstrat un rezultat de referință: atunci când compilatorul garantează siguranța memoriei și interzice fabricarea arbitrară de pointeri, **izolarea impusă de limbaj + transferul de proprietate zero-copy pe canale** depășește ca viteză comutarea hardware MMU, păstrând granițe solide împotriva erorilor!

În ultimul deceniu, **Rust** a adus siguranța memoriei verificată la compilare — fără *garbage collector* — în programarea bare-metal:
- **Redox OS** (Jeremy Soller) a demonstrat un întreg ecosistem microkernel în Rust.
- **Tock OS** a demonstrat izolarea la compilare prin capsule (`#![forbid(unsafe_code)]`) pe microcontrolere Cortex-M și RISC-V lipsite de MMU.

## Locul KlastOS în această genealogie

**KlastOS** distilează acești cincizeci de ani de evoluție a sistemelor într-un nucleu cooperativ bazat pe actori, scris în Rust 2024 `#![no_std]`, într-un singur spațiu de adrese și sub `850 KiB` dimensiune binară:

| Reper Istoric | Materializare în KlastOS (`v0.1.0 „Mochi”`) |
| :--- | :--- |
| **Modelul Actorilor — Hewitt (1973)** | Trăsătura `klastos_kernel::Actor`, stare privată per actor, cutii poștale asincrone `ActorId` (`DEFAULT_INBOX_CAPACITY = 256`). |
| **CSP — Tony Hoare (1978)** | Protocol închis `Message` verificat exhaustiv (`StorageCmd`, `WmAction`, `GpioCmd`, `DrawList`, `HttpFetchRequest`). |
| **Reducții Erlang / BEAM (1986)** | `Scheduler` cooperativ la 40 Hz, felii de `256` pași în `KlastScriptVm`, fragmente de `2048 B` la `ReadBlob`, întreruperi urgente. |
| **Plan 9 și Acme (Anii 1990)** | Compozitorul tiling/monocle `KlastWM` (`DrawList` IPC) și bara Acme `[ Save \| Reload \| Exec \| Close ]` din `KlastEdit`. |
| **Singularity și Tock OS (2005–2020)** | Izolare software într-un singur spațiu de adrese prin `#![forbid(unsafe_code)]` + transfer zero-copy `Message::owned_heap_bytes()`, fără cost MMU/TLB pe ARMv6! |

Pornind de la această fundație, Capitolul 1 prezintă în detaliu ierarhia pachetelor (*crates*), modelul de memorie și topologia actorilor din KlastOS.
