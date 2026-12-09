// Auto-generated Blurb 5x8 in (127 x 203.2 mm) Volume I Technical Reference Manuscript
// Edition: RO

#let body_font = sys.inputs.at("body_font", default: "Helvetica Neue")
#let book_title_str = "KlastOS: Arhitectura Sistemului și Manual de Utilizare"

#set document(
  title: "KlastOS: Arhitectura Sistemului și Manual de Utilizare",
  author: "KlastOS Project Contributors",
)

#set text(
  font: body_font,
  size: 10pt,
  fill: luma(14),
  lang: "ro",
  hyphenate: true,
)

#set par(
  leading: 0.53em,
  spacing: 0.92em,
  justify: true,
)

#set list(indent: 2.8mm, body-indent: 1.8mm, marker: ([#text(fill: luma(35))[•]], [#text(fill: luma(80))[–]]))
#set enum(indent: 2.8mm, body-indent: 1.8mm)

#let in_main_body = state("in_main_body", false)

#set page(
  width: 127mm,
  height: 203.2mm,
  margin: (
    inside: 18mm,
    outside: 12mm,
    top: 14mm,
    bottom: 14mm,
  ),
  header-ascent: 5mm,
  footer-descent: 5mm,
  header: context {
    if not in_main_body.get() {
      return
    }
    let pg = here().page()
    let chap_here = query(selector(heading.where(level: 1))).any(h => h.location().page() == pg)
    if chap_here {
      return
    }
    let prev_chaps = query(selector(heading.where(level: 1)).before(here()))
    let cur_chap = if prev_chaps.len() > 0 { prev_chaps.last().body } else { [] }

    set text(size: 7.5pt, fill: luma(95))
    if calc.even(pg) {
      align(left)[#emph(book_title_str)]
    } else {
      align(right)[#strong(cur_chap)]
    }
    v(-2.2mm)
    line(length: 100%, stroke: 0.35pt + luma(195))
  },
  footer: context {
    let pg = here().page()
    if pg <= 2 {
      return
    }
    set text(size: 8.3pt, fill: luma(65), weight: "medium")
    if calc.even(pg) {
      align(left)[#pg]
    } else {
      align(right)[#pg]
    }
  },
)

// Monospace styling (`8.5pt` DejaVu Sans Mono per spec)
#show raw: set text(font: "DejaVu Sans Mono", size: 8.5pt)
#show raw: set raw(theme: "klast_print.tmTheme")
#show raw.where(lang: "ks"): set raw(
  syntaxes: "klastscript.sublime-syntax",
  theme: "klast_print.tmTheme",
)

#show raw.where(block: false): box.with(
  fill: luma(242),
  stroke: 0.35pt + luma(205),
  inset: (x: 1.1mm, y: 0.15mm),
  outset: (y: 0.65mm),
  radius: 1.6pt,
)

#show raw.where(block: true): it => {
  if it.lang == "diagram" {
    return it
  }
  set par(justify: false, leading: 0.44em)
  block(
    width: 100%,
    fill: luma(247),
    stroke: (left: 2.1pt + luma(30), top: 0.45pt + luma(185), right: 0.45pt + luma(185), bottom: 0.45pt + luma(185)),
    radius: (right: 2.2pt, left: 0.6pt),
    inset: (x: 2.8mm, y: 2.4mm),
    breakable: true,
    [#set text(font: "DejaVu Sans Mono", size: 8.2pt, fill: luma(15)); #it],
  )
}

#let ascii_diagram(content_str) = {
  set par(justify: false, leading: 0.34em)
  block(
    width: 100%,
    fill: luma(248),
    stroke: 0.5pt + luma(165),
    radius: 2.2pt,
    inset: (x: 2mm, y: 2.2mm),
    above: 2.8mm,
    below: 3.2mm,
    breakable: false,
  )[
    #show raw: set text(font: "DejaVu Sans Mono", size: 4.85pt, fill: luma(15))
    #raw(content_str, block: true, lang: "diagram")
  ]
}

// Non-hyphenated headings & outline
#show heading: set text(hyphenate: false)
#show outline.entry: set text(hyphenate: false)

#show heading.where(level: 1): it => {
  set par(justify: false)
  v(1mm)
  block(width: 100%, breakable: false, below: 4mm)[
    #text(size: 14.5pt, weight: "bold", fill: luma(10))[#it.body]
    #v(1.6mm)
    #line(length: 100%, stroke: 1.15pt + luma(20))
  ]
}

#show heading.where(level: 2): it => {
  set par(justify: false)
  block(breakable: false, above: 5mm, below: 2.4mm)[
    #text(size: 11.4pt, weight: "bold", fill: luma(20))[#it.body]
  ]
}

#show heading.where(level: 3): it => {
  set par(justify: false)
  block(breakable: false, above: 3.8mm, below: 1.8mm)[
    #text(size: 10pt, weight: "bold", fill: luma(30))[#it.body]
  ]
}

#let os_figure(path, width: 98%, caption_body) = {
  block(width: 100%, breakable: false, above: 3.2mm, below: 3.8mm)[
    #align(center)[
      #box(stroke: 0.45pt + luma(175), radius: 2.2pt, clip: true, inset: 0.8mm, fill: white)[
        #image(path, width: width)
      ]
      #v(1.2mm)
      #set par(justify: false, leading: 0.43em)
      #text(size: 8.2pt, style: "italic", fill: luma(68))[#caption_body]
    ]
  ]
}

#let tech_note(title_str, body) = {
  block(
    width: 100%,
    fill: luma(245),
    stroke: (left: 2.3pt + luma(25), rest: 0.45pt + luma(175)),
    radius: 2.2pt,
    inset: (x: 3mm, y: 2.4mm),
    above: 3mm,
    below: 3.2mm,
    breakable: true,
  )[
    #text(size: 8.9pt, weight: "bold", fill: luma(12))[◆ #title_str]
    #v(0.9mm)
    #set text(size: 9pt, fill: luma(24))
    #body
  ]
}

#let tech_quote(title_str, body) = {
  block(
    width: 100%,
    fill: luma(248),
    stroke: (left: 2pt + luma(70)),
    inset: (x: 3.2mm, y: 2mm),
    above: 2.8mm,
    below: 3mm,
  )[
    #set text(size: 9.2pt, style: "italic", fill: luma(30))
    #body
  ]
}

#let os_table(columns: (), font_size: 8.1pt, header: (), ..cells) = {
  set text(size: font_size)
  set par(justify: false, leading: 0.39em)
  block(width: 100%, above: 2.6mm, below: 3.4mm, breakable: true)[
    #table(
      columns: columns,
      inset: (x: 1.8mm, y: 1.5mm),
      stroke: 0.4pt + luma(175),
      fill: (_, row) => if row == 0 { luma(230) } else if calc.odd(row) { white } else { luma(249) },
      table.header(..header.map(h => strong(h))),
      ..cells,
    )
  ]
}

#let notes_grid_page() = {
  pagebreak()
  set par(justify: false)
  block(width: 100%)[
    #text(size: 10pt, weight: "bold", fill: luma(35))[Note de Inginerie de Sistem și Caiet de Registre]
    #v(0.8mm)
    #text(size: 8pt, style: "italic", fill: luma(85))[Grilă tehnică rezervată pentru protocoale proprii de mesaje Actor, scheme de pini GPIO și adrese MMIO.]
    #v(2.5mm)
    #box(width: 100%, height: 152mm, stroke: 0.5pt + luma(160), radius: 2pt, inset: 3mm)[
      #grid(
        columns: (1fr,) * 16,
        rows: (1fr,) * 24,
        ..range(16 * 24).map(_ => align(center + horizon)[#circle(radius: 0.35pt, fill: luma(175))])
      )
    ]
  ]
}

// ============================================================================
// PAGE 1 (RECTO): VOLUME I TITLE PAGE
// ============================================================================
#block(width: 100%, height: 100%)[
  #set par(justify: false)
  #set text(hyphenate: false)
  #align(center)[
    #v(4mm)
    #text(size: 6.7pt, weight: "bold", tracking: 0.85pt, fill: luma(75))[VOLUMUL I  •  ARHITECTURA SISTEMULUI ȘI REFERINȚĂ TEHNICĂ]
    #v(3mm)
    #line(length: 44mm, stroke: 0.6pt + luma(150))
    #v(6mm)
    #text(size: 25pt, weight: "bold", tracking: 0.6pt, fill: luma(10))[KlastOS]
    #v(3mm)
    #text(size: 11pt, style: "italic", fill: luma(50))[Arhitectura Sistemului, Instalare și Manual de Utilizare]
    #v(9mm)
    #image("../assets/klastos_logo_300dpi.png", width: 54mm)
    #v(1fr)
    #box(
      fill: luma(18),
      radius: 2.5pt,
      inset: (x: 4.5mm, y: 1.9mm),
    )[
      #text(size: 8.2pt, weight: "bold", tracking: 0.5pt, fill: white)[KlastOS Technical Reference • v0.1.0 'Mochi']
    ]
    #v(2mm)
  ]
]

// ============================================================================
// PAGE 2 (VERSO): FORMAL COLOPHON & DUAL LICENSING (CC BY-SA 4.0 + GNU GPLv3)
// ============================================================================
#pagebreak()
#block(width: 100%, height: 100%)[
  #set par(justify: false, leading: 0.45em, spacing: 0.72em)
  #v(1fr)
  
#text(size: 11.5pt, weight: "bold")[KlastOS: Arhitectura Sistemului, Instalare și Manual de Utilizare] \
#text(size: 8.8pt, style: "italic", fill: luma(60))[Volumul I al Colecției de Documentație KlastOS • Versiunea v0.1.0 „Mochi”]

#v(2.5mm)
#text(size: 8.2pt)[
  *Prima ediție tipărită* — Volum pereche cu *Descoperă Programarea cu KlastScript și Mochi* \
  *Format tipar:* Blurb Trade Book 5 × 8 in (127 × 203.2 mm), Margini Oglindă Duplex \
  *Arhitecturi țintă:* ARMv6 (`BCM2835`), AArch64 (`BCM2837`) și RISC-V (`RV64GC`)
]

#v(3mm)
#line(length: 100%, stroke: 0.5pt + luma(150))
#v(2.5mm)

#text(size: 9pt, weight: "bold")[Licențiere Deschisă Dublă — Documentație și Software Liber]

#v(1.5mm)
#block(fill: luma(245), stroke: 0.5pt + luma(170), radius: 3pt, inset: 3mm, width: 100%)[
  #text(size: 8.2pt)[
    *1. Documentație, Text Tehnic și Diagrame — CC BY-SA 4.0* \
    © 2026 Contribuitorii Proiectului KlastOS. Întregul text tehnic, tabelele de arhitectură și diagramele din acest volum sunt licențiate sub *Creative Commons Atribuire–Distribuire în Condiții Identice 4.0 Internațional (`CC BY-SA 4.0`)*: \
    #link("https://creativecommons.org/licenses/by-sa/4.0/")[#raw("https://creativecommons.org/licenses/by-sa/4.0/")] \
    Licența `CC BY-SA 4.0` este compatibilă oficial cu `GNU GPLv3`.
  ]
]

#v(1.8mm)
#block(fill: luma(245), stroke: 0.5pt + luma(170), radius: 3pt, inset: 3mm, width: 100%)[
  #text(size: 8.2pt)[
    *2. Nucleu, Drivere, Shell, Servicii și Exemple de Cod — GNU GPLv3* \
    © 2026 Contribuitorii Proiectului KlastOS. Nucleul *KlastOS*, driverele BCM283x, `ShellActor`, `KlastWM`, `KlastEdit`, `KlastBrowser`, `KlastScript`, toate listările de cod Rust/KlastScript și resursele software ale mascotei oficiale *Mochi* sunt software liber sub *GNU General Public License v3.0 sau orice versiune ulterioară (`GNU GPLv3`)*: \
    #link("https://www.gnu.org/licenses/gpl-3.0.html")[#raw("https://www.gnu.org/licenses/gpl-3.0.html")]
  ]
]

#v(2.2mm)
#text(size: 8pt, fill: luma(35))[
  *Atribuire și Libertatea de Remixare:* Aveți libertatea deplină de a redistribui, tipări, traduce și extinde atât acest manual, cât și codul sursă KlastOS, păstrând atribuirea către *Proiectul KlastOS* și mascota oficială *Mochi* sub aceleași licențe libere (`CC BY-SA 4.0` și `GNU GPLv3+`).
]

]

// ============================================================================
// PAGE 3+: AUTOMATIC TABLE OF CONTENTS
// ============================================================================
#pagebreak()
#block(width: 100%)[
  #set par(justify: false)
  #text(size: 14.5pt, weight: "bold")[Cuprins]
  #v(1.5mm)
  #line(length: 100%, stroke: 1.1pt + luma(25))
  #v(3mm)
  #set text(size: 8.9pt)
  #outline(
    title: none,
    indent: 3.8mm,
    depth: 2,
  )
]

// ============================================================================
// MAIN VOLUME CHAPTERS (PREFACE, CHAPTER 0, CHAPTERS 1-6, APPENDIX)
// ============================================================================
#pagebreak()
#in_main_body.update(true)

#pagebreak(weak: true)
= Prefață: De ce să construim un nou sistem de operare?

Fiecare generație de ingineri software moștenește un paradox fascinant. Calculatoarele de pe birourile și din buzunarele noastre sunt adevărate miracole ale ingineriei în siliciu — capabile să execute miliarde de operații pe secundă — și totuși sistemele de operare dominante (Linux, Windows, macOS) au crescut în monumente uriașe de treizeci până la cincizeci de milioane de linii de cod istoric C și C++. Pentru un student curios, un pasionat de electronică (#emph[maker]) sau un inginer embedded care își pune întrebarea firească #emph[„Ce se întâmplă, de fapt, între clipa în care conectez alimentarea și apariția primilor pixeli pe ecran?”], sistemele moderne par mai puțin un atelier deschis și mai degrabă o cutie neagră sigilată.

#strong[KlastOS] (#raw("v0.1.0 „Mochi”")) s-a născut dintr-o convingere simplă: #strong[un sistem de operare poate fi suficient de suplu încât o singură persoană să îl poată citi cap-coadă — de la secvența de boot în asamblare până la browserul web — într-un singur sfârșit de săptămână, suficient de sigur încât codul utilizatorului să nu poată corupe mașina, și suficient de primitor încât un copil de zece ani să scrie primul său program chiar din prima zi.]

Această dublă misiune modelează fiecare decizie arhitecturală a proiectului.

== Misiunea 1 — Un laborator educațional pentru pasionați, studenți și ingineri OS

Majoritatea sistemelor de operare didactice sau de hobby reimplementează fidel UNIX-ul anilor 1970: un nucleu monolitic în C, fire de execuție preemptive care modifică structuri globale partajate în spatele unor ierarhii complexe de lacăte (#emph[mutexes]), apeluri #raw("fork()") și #raw("exec()") și o interfață POSIX. Deși valoroasă istoric, această cale ascunde o întreagă familie de arhitecturi mult mai limpezi.

KlastOS propune un laborator deschis, construit pe principii moderne:

- #strong[100% Bare-Metal #raw("#![no_std]") în Rust (Ediția 2024):] Scris de la zero, fără nicio dependență de Linux, #raw("libc") sau POSIX. În întregul strat de abstractizare hardware (#raw("klastos-hal")), în motorul grafic 2D (#raw("klastos-gfx")), în serviciile de sistem (#raw("klastos-services")) și în interpretul educațional (#raw("klastos-klastscript")), directiva #raw("#![forbid(unsafe_code)]") este impusă direct de compilator. Blocurile #raw("unsafe") strict necesare interacțiunii cu siliciul sunt izolate în pachetele de arhitectură (#raw("klastos-arch-arm"), #raw("klastos-arch-aarch64")), în driverele MMIO (#raw("klastos-bcm283x")) și în alocatorul de memorie cu coalescență (#raw("FreeListAllocator")).
- #strong[Micro-arhitectură pură bazată pe Actori:] Fiecare driver, sistem de fișiere, compozitor de ferestre, stivă TCP/IP + TLS 1.3, editor de cod, browser și interpret de scripturi este un automat cu stări finit și izolat, care implementează trăsătura #raw("klastos_kernel::Actor"). Actorii #strong[nu partajează memorie mutabilă]; ei comunică exclusiv prin trimiterea de valori tipizate #raw("Message") către cutii poștale cu capacitate mărginită (#raw("ActorId")).
- #strong[Transparență și observabilitate în timp real:] Deoarece întreaga comunicare trece prin cutii poștale explicite în loc de pointeri globali ascunși, starea sistemului poate fi inspectată în orice clipă. Comenzile #raw("ps") și #raw("top") afișează în direct numărul de mesaje rutate, gradul de ocupare al fiecărei cutii poștale (#raw("0/256")), starea ciclului de viață (#raw("READY"), #raw("FW_WT"), #raw("NO_FW")) și atribuirea exactă în octeți a memoriei #emph[heap] pentru fiecare actor — transferând contabilitatea memoriei chiar și atunci când o listă grafică #raw("DrawList") sau un fișier citit trece de la un actor la altul.

== Misiunea 2 — O poartă sigură și prietenoasă spre programare pentru copii

A doua motivație fundamentală a sistemului KlastOS privește cu recunoștință spre epoca de aur a microcalculatoarelor de acasă din anii 1980 și începutul anilor 1990: #strong[BBC Micro], #strong[Sinclair ZX Spectrum], #strong[Commodore 64] și îndrăgita familie românească #strong[HC] (#strong[HC-85], #strong[HC-90], #strong[HC-91], #strong[HC-2000], produse la ICE Felix București). Când un copil apăsa butonul de pornire al acelor mașini, nu îl întâmpinau conturi cloud, reclame, fluxuri algoritmice sau medii de dezvoltare de zeci de gigaocteți. În două secunde, un cursor clipitor îl invita să scrie cod și să stăpânească întregul ecran.

KlastOS readuce această simplitate calmă și autonomă pe o plăcuță accesibilă #strong[Raspberry Pi Zero W] sau #strong[Raspberry Pi Zero 2 W]:

- #strong[Pornire instantanee direct în creație:] În aproximativ 1,5 secunde de la alimentare, mascota noastră oficială #strong[Mochi] îl salută pe tânărul explorator pe ecranul nativ de boot VideoCore IV și deschide spațiul #raw("KlastWM") cu terminalul #raw("klastos>"), editorul modal #raw("KlastEdit"), cititorul #raw("klast") (cu manualele bilingve preinstalate în #raw("/manual/") și #raw("/os-manual/")) și limbajul educațional integrat #strong[KlastScript] (#raw(".ks")).
- #strong[Plase de siguranță arhitecturale pentru începători:] Aceleași granițe stricte dintre actori, proiectate pentru robustețea nucleului, protejează natural și experimentele copiilor:
  - #strong[Planificare cooperativă cu buget de pași:] #raw("ScriptActor") execută bytecode-ul KlastScript în felii cooperative de câte #raw("256") de instrucțiuni (#raw("DEFAULT_STEP_BUDGET")). Chiar dacă un elev scrie #raw("while true do end"), compozitorul grafic, ceasul și tastatura rămân perfect fluide — o simplă apăsare pe #raw("Ctrl+C") plasează un mesaj urgent #raw("Message::ScriptInterrupt") în capul cutiei poștale a actorului și oprește scriptul instantaneu.
  - #strong[Protecția pinilor hardware GPIO:] #raw("GpioActor") aplică o listă albă verificată la compilare (#raw("USER_SAFE_GPIO_PINS")) de 19 pini siguri de pe conectorul cu 40 de pini, blocând orice reconfigurare accidentală a liniilor UART, a controlerului cardului microSD (Arasan EMMC) sau a magistralei SDIO pentru cipul Wi-Fi CYW43.
  - #strong[Bucuria matematicii vizuale:] Ferestrele de dialog TUI (#raw("dialog_msg"), #raw("dialog_ask"), #raw("dialog_choice")) și pânza de geometrie plană cu sub-pixeli Unicode Braille #raw("2×4") și fereastră vectorială în #raw("KlastWM") (#raw("geo_axes"), #raw("geo_triangle"), #raw("geo_circle")) transformă algoritmii și geometria de la școală în construcții vizuale imediate.

#pagebreak(weak: true)
= Capitolul 0: O scurtă istorie a sistemelor de operare bazate pe actori și schimb de mesaje

Pentru a înțelege #emph[de ce] KlastOS înlocuiește firele de execuție cu memorie partajată și apelurile monolitice cu actori și mesaje tipizate, merită să urmărim firul intelectual de jumătate de secol pe care se sprijină arhitectura noastră.

== 1973 — Modelul Actorilor al lui Carl Hewitt

În 1973, #strong[Carl Hewitt], #strong[Peter Bishop] și #strong[Richard Steiger] (MIT) au publicat lucrarea fondatoare #emph[„A Universal Modular ACTOR Formalism for Artificial Intelligence”]. Confruntați cu fragilitatea programelor concurente, ei au propus o unitate universală remarcabil de simplă: #strong[Actorul].

Un actor este o entitate computațională independentă care își păstrează starea complet privată. La primirea unui mesaj, un actor poate executa doar trei acțiuni finite:

+ Să trimită un număr finit de mesaje altor actori ale căror adrese le cunoaște.
+ Să creeze (#emph[spawn]) un număr finit de actori noi.
+ Să își stabilească starea internă cu care va prelucra #emph[următorul] mesaj sosit.

Consecința decisivă: #strong[doi actori nu citesc și nu modifică niciodată simultan memoria celuilalt.] Condițiile de cursă (#emph[data races]), interblocările (#emph[deadlocks]) pe ierarhii de lacăte și inversiunile de prioritate dispar prin însăși construcția modelului.

== 1978 — Procesele Secvențiale Comunicante (CSP) ale lui Tony Hoare

Cinci ani mai târziu, #strong[C. A. R. (Tony) Hoare] a publicat #emph[„Communicating Sequential Processes”] (1978), oferind o algebră formală pentru procese secvențiale care interacționează exclusiv prin canale explicite de comunicare, nu prin variabile globale partajate. Principiul formulat pe baza CSP — devenit ulterior deviza limbajului Go și un pilon al ecosistemului Rust — sintetizează esența acestei paradigme:

#tech_quote("Reper Arhitectural")[#emph[„Nu comunicați partajând memorie; în schimb, partajați memoria comunicând.”]]

CSP a consacrat disciplina #strong[protocoalelor de comunicare strict tipizate], inspirând direct enumerarea închisă și verificată exhaustiv de compilator #raw("klastos_kernel::Message").

== Anii 1980 — Procesorul INMOS Transputer și sistemul Helios OS

În anii 1980, compania britanică #strong[INMOS] a demonstrat că schimbul de mesaje nu este doar o construcție teoretică, ci poate rula cu eficiență maximă direct pe siliciu. Proiectat împreună cu limbajul #strong[Occam] al lui David May (derivat din CSP), microprocesorul #strong[Transputer] integra canale hardware de mesaje și un planificator ultra-ușor microcodat pe același cip VLSI, renunțând intenționat la unități MMU greoaie în favoarea unui debit determinist.

Sistemele de operare dezvoltate pentru rețele de Transputere — în special #strong[Helios OS] (proiectat de Tim King la Perihelion Software) — au dovedit că sistemele de fișiere, serverele grafice și driverele structurate ca servere de mesaje pot funcționa impecabil pe hardware modest, fără costul comutării tabelelor de pagini.

== 1986 — Erlang și mașina virtuală BEAM (Joe Armstrong)

În 1986, la Laboratorul de Informatică Ericsson, #strong[Joe Armstrong], #strong[Robert Virding] și #strong[Mike Williams] căutau o arhitectură capabilă de o disponibilitate de „nouă cifre de nouă” (#raw("99,9999999%")) pentru centralele telefonice. Limbajul #strong[Erlang] și mașina virtuală #strong[BEAM] au îmbinat izolarea actorilor lui Hewitt cu planificarea bazată pe #strong[bugete de reducții]:

- Fiecare proces Erlang deține propriul #emph[heap] izolat, execută un buget finit de pași (#emph[reductions]) înainte de a ceda cooperativ procesorul și comunică exclusiv prin mesaje asincrone.
- Fiindcă un proces defect nu poate altera memoria vecinilor săi, Erlang a consacrat filozofia #emph[„let it crash”] (izolarea și repornirea curată a componentei afectate, fără căderea întregului sistem).

KlastOS coboară conceptul bugetelor de reducții din BEAM direct pe hardware bare-metal în Rust: #raw("ScriptActor") cedează execuția la fiecare #raw("256") de instrucțiuni VM, #raw("StorageActor") cedează la fiecare fragment de #raw("2 KiB") citit de pe cardul SD, iar #raw("Scheduler::poll_io_and_step") limitează turele consecutive (#raw("MAX_TURNS_PER_PUMP = 64")) astfel încât consola serială și interfața grafică să răspundă instantaneu.

== Sfârșitul anilor 1980–Anii 1990 — Plan 9 from Bell Labs, QNX și microkernel-urile L4

Chiar și creatorii UNIX-ului au recunoscut că nucleul monolitic devenise prea încărcat. La Bell Labs, #strong[Ken Thompson], #strong[Rob Pike], #strong[Dave Presotto] și #strong[Phil Winterbottom] au creat #strong[Plan 9 from Bell Labs], unificând ferestrele (#raw("rio")), editoarele (#strong[Acme]) și rețeaua în jurul unui protocol curat de mesaje (#raw("9P")). Editorul #emph[Acme] al lui Rob Pike — cu bara sa minimalistă de comenzi text — a inspirat direct bara de sus #raw("[ Save | Reload | Exec | Close ]") și verbele #raw(":exec") din editorul #raw("KlastEdit") al KlastOS.

În paralel, microkernel-urile industriale au validat schimbul de mesaje în sisteme critice în timp real:

- #strong[QNX] (Gordon Bell și Dan Dodge) a mutat driverele, sistemele de fișiere și stiva de rețea în afara nucleului, în procese izolate care comunică prin mesaje, propulsând echipamente spațiale, medicale și auto.
- Familia de microkernel-uri #strong[L4] a lui #strong[Jochen Liedtke] (începând din 1993) a demontat mitul conform căruia comunicarea inter-proces (IPC) ar fi lentă, demonstrând că o bază minimală de cod de încredere (#emph[Trusted Computing Base]) poate atinge performanțe excepționale.

== Anii 2000–2020 — Singularity, Redox OS și Tock OS

Microkernel-urile clasice precum QNX și L4 depindeau încă de tabelele de pagini ale unui MMU hardware pentru a izola procesele-server — plăcind prețul invalidărilor TLB pe procesoare mici, cu un singur nucleu.

În 2005, #strong[Galen Hunt] și #strong[James Larus] (Microsoft Research) au prezentat #strong[Singularity], un sistem de operare scris într-un limbaj cu siguranță a tipurilor (Sing\#), bazat pe #strong[Procese Izolate Software (SIPs)] într-un singur spațiu fizic de adrese. Singularity a demonstrat un rezultat de referință: atunci când compilatorul garantează siguranța memoriei și interzice fabricarea arbitrară de pointeri, #strong[izolarea impusă de limbaj + transferul de proprietate zero-copy pe canale] depășește ca viteză comutarea hardware MMU, păstrând granițe solide împotriva erorilor!

În ultimul deceniu, #strong[Rust] a adus siguranța memoriei verificată la compilare — fără #emph[garbage collector] — în programarea bare-metal:

- #strong[Redox OS] (Jeremy Soller) a demonstrat un întreg ecosistem microkernel în Rust.
- #strong[Tock OS] a demonstrat izolarea la compilare prin capsule (#raw("#![forbid(unsafe_code)]")) pe microcontrolere Cortex-M și RISC-V lipsite de MMU.

== Locul KlastOS în această genealogie

#strong[KlastOS] distilează acești cincizeci de ani de evoluție a sistemelor într-un nucleu cooperativ bazat pe actori, scris în Rust 2024 #raw("#![no_std]"), într-un singur spațiu de adrese și sub #raw("850 KiB") dimensiune binară:

#os_table(columns: (34%, 66%), font_size: 8.1pt, header: ([Reper Istoric], [Materializare în KlastOS (#raw("v0.1.0 „Mochi”"))],),
    [#strong[Modelul Actorilor — Hewitt (1973)]],
    [Trăsătura #raw("klastos_kernel::Actor"), stare privată per actor, cutii poștale asincrone #raw("ActorId") (#raw("DEFAULT_INBOX_CAPACITY = 256")).],
    [#strong[CSP — Tony Hoare (1978)]],
    [Protocol închis #raw("Message") verificat exhaustiv (#raw("StorageCmd"), #raw("WmAction"), #raw("GpioCmd"), #raw("DrawList"), #raw("HttpFetchRequest")).],
    [#strong[Reducții Erlang / BEAM (1986)]],
    [#raw("Scheduler") cooperativ la 40 Hz, felii de #raw("256") pași în #raw("KlastScriptVm"), fragmente de #raw("2048 B") la #raw("ReadBlob"), întreruperi urgente.],
    [#strong[Plan 9 și Acme (Anii 1990)]],
    [Compozitorul tiling/monocle #raw("KlastWM") (#raw("DrawList") IPC) și bara Acme #raw("[ Save | Reload | Exec | Close ]") din #raw("KlastEdit").],
    [#strong[Singularity și Tock OS (2005–2020)]],
    [Izolare software într-un singur spațiu de adrese prin #raw("#![forbid(unsafe_code)]") + transfer zero-copy #raw("Message::owned_heap_bytes()"), fără cost MMU/TLB pe ARMv6!]
)

Pornind de la această fundație, Capitolul 1 prezintă în detaliu ierarhia pachetelor (#emph[crates]), modelul de memorie și topologia actorilor din KlastOS.

#pagebreak(weak: true)
= Capitolul 1: Filozofia sistemului și arhitectura generală

== 1.1 De ce un microkernel/unikernel de actori #raw("#![no_std]") în Rust în loc de POSIX/UNIX?

Standardele POSIX și UNIX au fost concepute în epoca minicalculatoarelor partajate între mai mulți utilizatori, dotate cu unități hardware de gestiune a memoriei (MMU), discuri de #emph[swap] și compilatoare C fără verificare statică a proprietății asupra memoriei. Transpunerea întregului model POSIX pe o plăcuță embedded cu un singur utilizator precum #strong[Raspberry Pi Zero W] (un singur nucleu #raw("1 GHz") ARM1176JZF-S cu #raw("512 MiB") RAM) introduce trei costuri structurale majore:

+ #strong[Autoritate ambientală și fragilitatea stării partajate:] Într-un nucleu monolitic în C, o eroare într-un parser FAT32, într-un descriptor USB sau într-o rutină grafică rulează în modul supervizor cu acces nerestricționat la întreaga memorie a nucleului.
+ #strong[Complexitatea apelurilor de sistem blocante:] Suportul pentru apeluri sincrone blocante (#raw("read()"), #raw("select()"), #raw("futex()")) impune stive de kernel separate pentru fiecare fir preemptiv, lacăte reentrante în rutinele de întrerupere și condiții subtile de cursă între drivere.
+ #strong[Costul comutării de context MMU și al invalidării TLB pe ARMv6:] Izolarea driverelor mici (#raw("UART"), #raw("GPIO"), #raw("FAT32"), #raw("TCP/IP"), #raw("WM")) în procese POSIX separate necesită comutarea spațiilor virtuale ARMv6 și copierea repetată a datelor (#raw("copy_to_user") / #raw("copy_from_user")) la fiecare operație de intrare/ieșire.

#strong[KlastOS] adoptă o arhitectură radical mai curată — îmbinând #strong[eficiența unui singur spațiu fizic de adrese (specifică unui unikernel)] cu #strong[descompunerea modulară strictă a unui microkernel bazat pe mesaje]:

- #strong[Izolare software garantată la compilare (#raw("#![forbid(unsafe_code)]")):] În locul excepțiilor hardware de pagină la rulare, verificatorul de împrumuturi (#emph[borrow checker]) din Rust interzice la compilare pointerii invalizi, depășirile de tampon (#emph[buffer overflows]) și accesul mutabil partajat. Toate pachetele de servicii și aplicații (#raw("klastos-hal"), #raw("klastos-gfx"), #raw("klastos-services"), #raw("klastos-klastscript")) sunt compilate cu #raw("#![forbid(unsafe_code)]").
- #strong[Transfer de proprietate Zero-Copy:] Trimiterea unui tampon #raw("Vec<u8>") (#raw("StorageEvent::FileData")) sau a unei liste de desenare 2D #raw("DrawList") (#raw("Message::SubmitDrawList")) de la un actor la altul mută doar trei cuvinte-mașină (#raw("ptr"), #raw("len"), #raw("cap")) în cutia poștală circulară a destinatarului în timp $O(1)$ — compilatorul garantând static faptul că expeditorul nu mai poate accesa acel tampon!
- #strong[Ture deterministe până la finalizare (#emph[Run-to-Completion]):] Fiecare actor prelucrează câte un singur #raw("Message") pe tură prin #raw("Actor::handle(&mut self, msg: Message, ctx: &mut Context<'_>)") și returnează controlul planificatorului cooperativ. Nu există condiții de cursă preemptive, interblocări pe lacăte între actori și nici stive dedicate per fir de execuție.

== 1.2 Stratificarea pachetelor (#emph[Crates]) și abstractizarea hardware (HAL)

Spațiul de lucru KlastOS (#raw("Cargo.toml"), Rust Edition #raw("2024"), licență #raw("GPL-3.0-only")) este împărțit în #strong[10 pachete strict stratificate], astfel încât nucleul portabil și serviciile utilizator să nu depindă niciodată de registrele unui cip anume:

#ascii_diagram("+-----------------------------------------------------------------------------+
|                   Pachete de Suport pentru Plăci (BSPs)                     |
|   crates/bsp-rpi-zero (kernel.img)    |    crates/bsp-rpi3 (kernel8.img)    |
+-------------------+-------------------+-------------------+-----------------+
                    |                                       |
        +-----------+-----------+               +-----------+-----------+
        |   crates/arch-arm     |               |  crates/arch-aarch64  |
        | (Boot & CPU ARMv6K/v7)|               | (Boot ARMv8 EL3->EL1) |
        +-----------+-----------+               +-----------+-----------+
                    \\                                       /
                     +------------------+------------------+
                                        |
                    +-------------------+-------------------+
                    |           crates/services             |
                    |  shell, compositor, storage, net,     |
                    |  browser, editor, script, gpio, fw    |
                    |        #![forbid(unsafe_code)]        |
                    +-----+-------------+-------------+-----+
                          |             |             |
            +-------------+   +---------+---------+   +--------------+
            |                 |                   |                  |
  +---------+--------+ +------+-------+ +---------+--------+ +-------+--------+
  |  crates/kernel   | |  crates/gfx  | |crates/klastscript| |crates/bcm283x  |
  | Actor, Scheduler | | Rasterizare  | | Lexer, Parser, VM| | MMIO: UART,    |
  | FreeListAllocator| | Braille/Font | | #![forbid(unsafe)| | EMMC,FB,RNG,   |
  +---------+--------+ +------+-------+ +------------------+ | Timer,GPIO,Mbox|
            \\                 |                              +-------+--------+
             \\                |                                      /
              +---------------+-------------------+-----------------+
                                                  |
                                     +------------+------------+
                                     |       crates/hal        |
                                     | Trăsături Pure, 0 Unsafe|
                                     | #![forbid(unsafe_code)] |
                                     +-------------------------+")

=== Cele șapte trăsături pure din #raw("crates/hal")

#raw("klastos-hal") definește șapte interfețe independente de hardware folosind #raw("#![no_std]") și #raw("#![forbid(unsafe_code)]"), raportând erorile uniform prin #raw("HalError") (#raw("NotInitialized"), #raw("InvalidConfig"), #raw("WouldBlock"), #raw("BufferExhausted"), #raw("Timeout"), #raw("IoFault"), #raw("Unsupported")):

#os_table(columns: (30%, 24%, 46%), font_size: 8.1pt, header: ([Trăsătură HAL], [Rol și metode principale], [Driver BCM283x (#raw("crates/bcm283x"))],),
    [#strong[#raw("UartDevice")]],
    [I/O serial neblocant (#raw("init"), #raw("try_read_byte"), #raw("try_write_byte"), #raw("flush"), #raw("UartWriter")).],
    [#raw("Pl011Uart<BASE>") (#raw("UART0")) și #raw("MiniUart<BASE>") (#raw("UART1"))],
    [#strong[#raw("ClockSource")]],
    [Ceas monoton pe 64 de biți (#raw("frequency_hz"), #raw("now_ticks"), #raw("now_micros"), #raw("spin_delay_micros")).],
    [#raw("SystemTimer<BASE>") (#raw("1 MHz"), citire sigură la depășire #raw("CHI:CLO"))],
    [#strong[#raw("FramebufferDevice")]],
    [Afișare video cu dublu tampon (#raw("init"), #raw("info"), #raw("buffer_mut"), #raw("pixels_u32_mut"), #raw("present")).],
    [#raw("Bcm283xFramebuffer<BASE>") (#raw("1024×768×32bpp"), #raw("virtual_height=1536"))],
    [#strong[#raw("BlockDevice")]],
    [Stocare pe sectoare LBA de 512 B (#raw("init"), #raw("block_size"), #raw("block_count"), #raw("read_blocks"), #raw("write_blocks")).],
    [#raw("Bcm283xEmmc<BASE>") (Arasan SDHCI/EMMC, SDSC și SDHC/SDXC)],
    [#strong[#raw("RngSource")]],
    [Sursă criptografică de entropie (#raw("RngCore + CryptoRng"): #raw("init"), #raw("try_next_u32"), #raw("fill_entropy")).],
    [#raw("Bcm283xRng<BASE>") (HRNG hardware + CSPRNG ChaCha20 cu 20 runde)],
    [#strong[#raw("GpioDevice")]],
    [Direcție și nivel logic pini (#raw("set_mode"), #raw("write"), #raw("read") cu #raw("PinMode"), #raw("PinLevel")).],
    [#raw("Bcm283xGpio<BASE>") (#raw("GPFSELn")/#raw("GPSETn")/#raw("GPCLRn")/#raw("GPLEVn"))],
    [#strong[#raw("NetDevice")]],
    [Transmisie/recepție cadre Ethernet L2 (#raw("init"), #raw("mac_address"), #raw("mtu"), #raw("link_state"), #raw("transmit"), #raw("receive")).],
    [#raw("SlipNetDevice<MiniUart>") (SLIP RFC 1055 + portal virtual L2)]
)

Observați o alegere arhitecturală deliberată: #strong[în #raw("klastos-hal") nu există un controler global de întreruperi asincrone.] Întreruperile hardware rămân mascate la nivelul procesorului (#raw("cpsid if") pe ARMv6; #raw("msr daifset, #0xf") pe AArch64), în timp ce planificatorul cooperativ interoghează neblocant cozile FIFO hardware la intervale sub-milisecundă. Această decizie elimină complet erorile de reentranță ISR, menținând o rată constantă de #raw("40 FPS") în compozitorul grafic și comunicație rapidă la #raw("115.200 baud").

== 1.3 Modelul de memorie și atribuirea #emph[Heap] per actor

Chiar și fără activarea unui MMU pe ARMv6, KlastOS menține o contabilitate riguroasă a memoriei dinamice în #raw("crates/kernel/src/allocator.rs"):

- #strong[Alocatorul cu coalescență #raw("FreeListAllocator") (#raw("KERNEL_HEAP")):] La pornire, #raw("kmain") inițializează o regiune #emph[heap] dedicată de #strong[#raw("16 MiB")] (#raw("KERNEL_HEAP_BYTES = 16 * 1024 * 1024")) imediat deasupra stivei de boot de #raw("128 KiB") (#raw("__heap_start")). #raw("FreeListAllocator") gestionează blocuri aliniate la dimensiunea #raw("FreeBlock") (#raw("8 B") pe ARMv6 32-biți, #raw("16 B") pe AArch64 64-biți), cu #strong[zero octeți pierduți pe antete per alocare] (deoarece #raw("GlobalAlloc::dealloc") din Rust furnizează #raw("Layout")-ul exact la eliberare) și cu unificare bidirecțională imediată a blocurilor libere adiacente.
- #strong[Atribuirea memoriei cu transfer de proprietate:] La fiecare apel #raw("actor.handle(msg, &mut ctx)"), planificatorul măsoară variația netă a memoriei alocate și o atribuie acelui #raw("ActorId"). Mai mult, atunci când Actorul A trimite un mesaj care deține tampoane pe #emph[heap] (#raw("DrawList"), #raw("FileData"), #raw("HttpFetchResponse")) către Actorul B, #raw("Scheduler") apelează #raw("Message::owned_heap_bytes()") pentru a #strong[transfera contabilitatea acelor octeți de la expeditorul A la destinatarul B]. Astfel, comenzile #raw("ps") și #raw("top") reflectă amprenta reală de memorie a fiecărui actor, fără derivă în timp.

== 1.4 Topologia actorilor și concurența prin schimb de mesaje

#os_figure("../assets/vec_os_actor_topology_ro.svg", width: 99%)[Figura 1.1 — Topologia Actorilor KlastOS și Magistrala IPC Zero-Copy]

La pornire, #raw("kmain") lansează #strong[șapte actori fundamentali de sistem] (#raw("ActorId(0)") până la #raw("ActorId(6)")) și abonează cinci dintre ei la bătăile periodice de ceas de #raw("40 Hz") (#raw("25 ms"), #raw("Message::Tick")). Comenzile utilizatorului lansează dinamic actori de aplicație izolați (#raw("ActorId(7+)")):

#ascii_diagram("                    [ Consolă Fizică UART0 / Tastatură USB HID ]
                                         |
                                 Message::SerialRx(u8)
                                         v
             +-------------------------------------------------------+
             |          CompositorActor (\"compositor\", #5)           |
             |  KlastWM Tiling/Monocle + Dublu-Buffer VideoCore IV   |
             |  Scurtături Globale: Ctrl+T (Layout), Ctrl+N (Focus)  |
             +----+----------------------+----------------------+----+
                  | SerialRx (focus)     | SubmitDrawList       | SerialRx (focus)
                  v                      | / CreateWindow       v
     +------------------------+          |         +-----------------------------+
     | ShellActor (\"shell\",#6)|----------+         | Actori Grafici / Aplicații  |
     | CLI, Paginator, TUI    |                    | - KlastEditActor (\"edit\")   |
     +--+----+----+----+---+--+                    | - KlastBrowserActor(\"klast\")|
        |    |    |    |   |                       | - DemoMonitorActor          |
        |    |    |    |   +---- spawn ----------->| - ScriptActor (\"script\")    |
        |    |    |    |                           +------+---------------+------+
        |    |    |    |                                  |               |
        v    |    |    +------------------+               | GpioRequest   | HttpFetch
  +----------+--+ |                       |               v               v
  |TelemetryAct.| | StorageRequest        |        +-------------+ +-------------+
  |(\"telemetry\",| v                       |        | GpioActor   | | NetActor    |
  |    #0)      | +---------------------+ |        | (\"gpio\",#4) | | (\"net\", #3) |
  | KernelStats | | StorageActor        | |        | 19 Pini     | | smoltcp +   |
  +-------------+ | (\"storage\", #1)     |<+        | Permiși     | | HRNG/TLS1.3 |
                  | Arasan EMMC + FAT32 |          +-------------+ +-------------+
                  +----------+----------+
                             ^
                             | StorageCmd::ReadBlob (fragmente cooperative 2 KiB)
                  +----------+----------+
                  | WifiBootstrapActor  |
                  | (\"wifi-fw\", #2)     |
                  | Ciclu: FW_WAIT      |
                  | -> CRC32 -> READY   |
                  +---------------------+")

=== Invarianții planificatorului cooperativ (#raw("crates/kernel/src/scheduler.rs"))

+ #strong[Cutii poștale mărginite (#raw("DEFAULT_INBOX_CAPACITY = 256")):] Niciun actor producător nu poate epuiza memoria #emph[heap] de 16 MiB inundând un consumator mai lent; #raw("ctx.send(target, msg)") returnează #raw("Err(SendError::InboxFull(target))") când coada este plină.
+ #strong[Comasarea pe loc a mesajelor #raw("Tick"):] Dacă un actor are deja un #raw("Message::Tick") neprelucrat la coada cutiei sale poștale când expiră următoarea perioadă de #raw("25 ms"), planificatorul actualizează #raw("now_ticks") pe loc în loc să acumuleze bătăi vechi.
+ #strong[Prioritate pentru mesajele urgente de control (#raw("is_urgent_control()")):] #raw("Message::TerminateActor") (#raw("kill <id>")) și #raw("Message::ScriptInterrupt") (#raw("Ctrl+C")) sunt inserate direct în #strong[fruntea] cutiei poștale, garantând oprirea imediată a oricărui script.
+ #strong[Secvențierea asincronă la pornire (#raw("ActorLifecycleState")):] Actorii hardware care depind de fișiere binare externe — precum #raw("WifiBootstrapActor") (#raw("\"wifi-fw\"")) — pornesc în starea #raw("WaitingForFirmware") (#raw("FW_WT")), primesc blob-urile #raw("/firmware/brcmfmac4343*.{bin,txt}") de la #raw("StorageActor") în calupuri de #raw("2.048") octeți fără a bloca terminalul sau ecranul, verifică suma de control CRC-32 IEEE 802.3 și trec apoi în starea #raw("Ready") (#raw("READY")).

#pagebreak(weak: true)
= Capitolul 2: Platforme hardware, secvența de boot și instalarea

== 2.1 Platforme hardware suportate și matricea de portabilitate

KlastOS separă codul de inițializare al procesorului (#raw("crates/arch-*")), driverele perifericelor SoC (#raw("crates/bcm283x")) și configurarea plăcii (#raw("crates/bsp-*")), astfel încât același nucleu și aceleași servicii de actori se compilează neschimbate pe arhitecturi de 32 și 64 de biți:

#os_table(columns: (18%, 18%, 18%, 17%, 13%, 16%), font_size: 7.3pt, header: ([Platformă / Placă], [SoC și Nucleu CPU], [Tripletă Target Rust], [Imagine Kernel și Adresă], [Bază MMIO], [Stare],),
    [#strong[Raspberry Pi Zero / Zero W / Pi 1]],
    [Broadcom #strong[BCM2835], ARM1176JZF-S (#raw("1 GHz"), ARMv6K + VFPv2)],
    [#raw("targets/armv6k-none-eabihf.json")],
    [#raw("kernel.img") \@ #raw("0x0000_8000")],
    [#raw("0x2000_0000")],
    [#strong[Suport Tier 1] (Hardware și QEMU #raw("-M raspi0"))],
    [#strong[Raspberry Pi Zero 2 W / Pi 3 B+]],
    [Broadcom #strong[BCM2837], Quad Cortex-A53 (#raw("64 biți") ARMv8-A + NEON)],
    [#raw("aarch64-unknown-none")],
    [#raw("kernel8.img") \@ #raw("0x0008_0000")],
    [#raw("0x3F00_0000")],
    [#strong[Suport Tier 1] (Hardware și QEMU #raw("-M raspi3b"))],
    [#strong[Milk-V Duo S / QEMU #raw("virt") (RISC-V)]],
    [Sophgo #strong[SG2000] (C906 #raw("64 biți") RV64GC) / Generic Virt],
    [#raw("riscv64gc-unknown-none-elf") (#raw("-C code-model=medany"))],
    [#raw("Image") \@ #raw("0x8020_0000")],
    [DTB Placă],
    [#strong[Țintă de Portabilitate] (#raw(".cargo/config.toml") și HAL pregătite)]
)

=== Unificarea BCM2835 și BCM2837 prin generice #raw("const BASE: usize")

Toate driverele din #raw("crates/bcm283x") sunt parametrizate la compilare prin adresa de bază MMIO (#raw("Pl011Uart<const BASE: usize>"), #raw("SystemTimer<const BASE: usize>"), #raw("Bcm283xEmmc<const BASE: usize>"), #raw("Bcm283xGpio<const BASE: usize>"), #raw("Bcm283xRng<const BASE: usize>"), #raw("Mailbox<const BASE: usize>")). Comutarea între #raw("BCM2835_PERIPHERAL_BASE") (#raw("0x2000_0000")) și #raw("BCM2837_PERIPHERAL_BASE") (#raw("0x3F00_0000")) nu introduce niciun cost la rulare și aplică bariere arhitecturale de memorie (#raw("mmio::peripheral_barrier()") — CP15 #raw("DMB") pe ARMv6 și #raw("dmb sy") pe AArch64) la trecerea între periferice diferite, conform manualului Broadcom BCM2835/2837.

=== Stratul de portabilitate RISC-V (#raw("RV64GC"))

Fișierul #raw(".cargo/config.toml") preconfigurează ținta #raw("[target.riscv64gc-unknown-none-elf]") (#raw("-C code-model=medany")), iar #raw("ShellActor") (#raw("klastfetch")) include deja identificarea arhitecturii RV64GC. Portarea pe plăci RISC-V precum #strong[Milk-V Duo S] sau emulatorul QEMU #raw("-M virt") nu necesită nicio modificare în #raw("klastos-kernel"), #raw("klastos-gfx"), #raw("klastos-klastscript") sau #raw("klastos-services") — ci doar adăugarea pachetului #raw("crates/arch-riscv64") și conectarea trăsăturilor #raw("ClockSource") la registrul #raw("mtime"), #raw("UartDevice") la UART 16550A și #raw("BlockDevice") la controlerul SDHCI / VirtIO-Blk.

== 2.2 Secvența detaliată de pornire Bare-Metal (Boot Sequence)

#os_figure("../assets/vec_os_boot_memory_ro.svg", width: 99%)[Figura 2.1 — Harta Memoriei Fizice BCM2835/BCM2837 și Fluxul de Boot în 4 Etape]

Spre deosebire de PC-urile clasice care pornesc prin BIOS/UEFI direct pe procesorul central, plăcile Raspberry Pi cu cip Broadcom BCM283x pornesc #strong[mai întâi procesorul grafic VideoCore IV]:

#ascii_diagram(" [ Alimentare 5V ]
      |
      v
 1. ROM intern VideoCore IV   ---> Citește partiția 1 FAT32 de pe cardul microSD
      |
      v
 2. bootcode.bin + start.elf  ---> Inițializează memoria SDRAM, citește config.txt,
      |                            încarcă kernel.img (0x8000) sau kernel8.img (0x80000)
      |                            și eliberează nucleul ARM 0 din starea de reset
      v
 3. arch-*/src/boot.s (_start)---> Maschează IRQ/FIQ, parchează nucleele 1..3 (wfe),
      |                            coboară EL3/EL2 -> EL1h (AArch64) sau SVC (ARMv6),
      |                            rulează auto-relocatorul PIC, activează VFPv2 / NEON,
      |                            setează vectorii VBAR, stiva de 128 KiB și curăță .bss
      v
 4. kmain (bsp-rpi-*/main.rs) ---> Inițializează FreeListAllocator de 16 MiB (KERNEL_HEAP),
      |                            pornește PL011 UART0 (115200 8N1) și SystemTimer (1 MHz),
      |                            alocă Framebuffer-ul dublu VideoCore IV 1024x768x32bpp
      v
 5. Ecranul de Boot Mochi     ---> Afișează sprite-ul Mochi 256x256 + bara de progres în 5 pași
      |                            în timp ce inițializează EMMC, FAT32, RNG, SLIP și GPIO
      v
 6. Lansare Actori & Bucla    ---> Creează Actorii #0..#6 și intră în poll_io_and_step()")

=== Detalii esențiale ale inițializării la nivel jos

+ #strong[Tranziția nivelurilor de privilegiu (Exception Levels):]
  - #strong[AArch64 (#raw("crates/arch-aarch64/src/boot.s")):] Maschează întreruperile #raw("DAIF") (#raw("msr daifset, #0xf")), verifică #raw("mpidr_el1 & 0xff") pentru a opri nucleele secundare Cortex-A53 (#raw("1..3")) într-o buclă #raw("wfe") cu consum redus, coboară controlat din #raw("EL3") în #raw("EL2") (#raw("SCR_EL3 = 0x05b1")) și din #raw("EL2") în #strong[#raw("EL1h")] (#raw("HCR_EL2.RW = 1 << 31"), #raw("CNTHCTL_EL2 |= 0x3"), #raw("SPSR_EL2 = 0x03c5"), #raw("eret")). Activează unitatea vectorială FP/NEON (#raw("CPACR_EL1.FPEN = 3 << 20")), încarcă tabela #raw("_exception_vectors") (aliniată la 2.048 octeți) în #raw("VBAR_EL1"), aduce la zero secțiunea #raw(".bss") cu instrucțiuni #raw("stp xzr, xzr") pe 16 octeți și apelează #raw("kmain").
  - #strong[ARMv6 (#raw("crates/arch-arm/src/boot.s")):] Maschează IRQ/FIQ (#raw("cpsid if")), asigură modul #raw("SVC") (#raw("0x13")), rulează un #strong[auto-relocator independent de poziție] (astfel încât #raw("kernel.img") pornește identic atât la #raw("0x0000_8000") pe hardware real, cât și la #raw("0x0001_0000") sub QEMU #raw("-M raspi0"), golind D-cache și invalidând I-cache), activează coprocesorul matematic #strong[VFPv2] (#raw("CPACR") #raw("0x00F0_0000"), #raw("FPEXC.EN = 0x4000_0000")), setează stiva #raw("__stack_top") (#raw("128 KiB")), curăță #raw(".bss") și sare în #raw("kmain").
+ #strong[Framebuffer-ul VideoCore IV și ecranul de pornire Mochi (#raw("crates/bcm283x/src/framebuffer.rs") & #raw("crates/gfx/src/splash.rs")):]
  - #raw("Bcm283xFramebuffer") transmite o structură #raw("PropertyBuffer") aliniată la 16 octeți pe canalul #raw("8") al Mailbox-ului VideoCore (#raw("MBOX_CH_PROP")), solicitând rezoluția fizică #raw("1024 × 768") cu înălțimea virtuală #raw("1024 × 1536") (#raw("2 × 768") pagini pentru comutare hardware fără rupere de cadru prin #raw("TAG_SET_VIRT_OFFSET = 0x0004_8009")) la #raw("32 bpp") (#raw("Xrgb8888") / #raw("Xbgr8888")) și mascând adresa de magistrală VideoCore prin #raw("& 0x3FFF_FFFF").
  - La compilare, scriptul #raw("crates/gfx/build.rs") redimensionează #raw("assets/klastos_logo.jpeg") cu filtrare Lanczos3 în #raw("klastos_logo_256_midnight.rgb"), #raw("klastos_logo_256.alpha") și #raw("klastos_logo_96.alpha"). În timpul pornirii, #raw("present_boot_splash_step") îl desenează pe Mochi centrat pe paleta #emph[Midnight Microkernel] (#raw("#0D1117") fundal, #raw("#F0F6FC") contur, #raw("#38BDF8") bară de progres) de-a lungul celor 5 etape de inițializare.
+ #strong[Ordinea deterministă de lansare a actorilor (#raw("ActorId(0)..ActorId(6)")):]
  - #raw("ActorId(0)") #raw("TelemetryActor") (#raw("\"telemetry\"")) $ arrow.r $ #raw("ActorId(1)") #raw("StorageActor") (#raw("\"storage\"")) $ arrow.r $ #raw("ActorId(2)") #raw("WifiBootstrapActor") (#raw("\"wifi-fw\"")) $ arrow.r $ #raw("ActorId(3)") #raw("NetActor") (#raw("\"net\"")) $ arrow.r $ #raw("ActorId(4)") #raw("GpioActor") (#raw("\"gpio\"")) $ arrow.r $ #raw("ActorId(5)") #raw("CompositorActor") (#raw("\"compositor\"")) $ arrow.r $ #raw("ActorId(6)") #raw("ShellActor") (#raw("\"shell\"")).

== 2.3 Compilarea din surse și pregătirea cardului microSD

=== Unelte necesare pe mașina gazdă (macOS și Linux)

- #strong[Toolchain Rust] cu componenta #raw("rust-src") (pentru #raw("-Z build-std=core,alloc")), linkerul #strong[LLVM #raw("ld.lld")] și #strong[#raw("llvm-objcopy")], #strong[Python 3.9+] și #strong[QEMU] (#raw("qemu-system-arm") și #raw("qemu-system-aarch64")): ```bash \# macOS (Homebrew) brew install rust lld llvm qemu python3 typst ```

=== Compilarea ambelor nuclee și generarea imaginii FAT32 de 64 MiB

````bash
# Construiește ARMv6 (kernel.img), AArch64 (kernel8.img) și imaginea MBR+FAT32 sd.img
make build

# Opțional: Descarcă și integrează firmware-ul Wi-Fi CYW43430 & CYW43436 în ./firmware/ și sd.img
make fetch-firmware
````

Comanda #raw("make build") generează trei fișiere în rădăcina proiectului:

- #raw("kernel.img") (\~833 KiB) — binarul ARMv6K 32-biți hard-float pentru #strong[Raspberry Pi Zero / Zero W].
- #raw("kernel8.img") (\~775 KiB) — binarul AArch64 64-biți pentru #strong[Raspberry Pi Zero 2 W / Pi 3 B+].
- #raw("sd.img") (64 MiB) — imaginea MBR + FAT32 pre-populată cu #raw("/welcome.txt"), #raw("/bookmarks.md"), #raw("/examples/en/*.ks") (exemple în engleză), #raw("/examples/ro/*.ks") (exemple în română), #raw("/manual/*"), #raw("/os-manual/*") și #raw("/firmware/*").

=== Instalarea pas cu pas pe un card microSD fizic

+ Formatați un card microSD (2 GB–32 GB) cu tabelă de partiții #strong[MBR și sistem de fișiere FAT32] (#raw("MS-DOS (FAT32)") în Disk Utility pe macOS sau #raw("mkfs.vfat -F 32") pe Linux).
+ Copiați în rădăcina cardului fișierele oficiale de boot ale GPU-ului Raspberry Pi:
  - #raw("bootcode.bin"), #raw("start.elf") și #raw("fixup.dat") (din depozitul oficial #raw("raspberrypi/firmware"), directorul #raw("boot/")).
+ Copiați #raw("kernel.img") (pentru Pi Zero / Zero W) #strong[și/sau] #raw("kernel8.img") (pentru Pi Zero 2 W / Pi 3 B+) în rădăcina cardului, alături de directoarele #raw("/examples/"), #raw("/manual/"), #raw("/os-manual/"), #raw("/bookmarks.md") și #raw("/firmware/") (#raw("brcmfmac43430-sdio.{bin,txt}") și #raw("brcmfmac43436-sdio.{bin,txt}")).
+ Creați fișierul #strong[#raw("config.txt")] în rădăcina cardului microSD:
  ````ini
     # config.txt pentru KlastOS Bare-Metal pe Raspberry Pi
     enable_uart=1
     core_freq=250
     hdmi_force_hotplug=1
     hdmi_group=2
     hdmi_mode=16          # 1024x768 @ 60 Hz
     framebuffer_width=1024
     framebuffer_height=768
     framebuffer_depth=32
     # Selectat automat de start.elf, sau fixat explicit:
     # arm_64bit=1         # Încarcă kernel8.img pe Pi Zero 2 W / Pi 3B+
  ````
+ #emph[(Fișiere opționale de configurare pentru serviciile Wi-Fi și E-mail din Milestone 7)]: Puteți adăuga în rădăcină #raw("/wifi.conf") și #raw("/mail.conf") (schemele complete sunt documentate în Capitolul 5 și în Anexă).

== 2.4 Conectivitate de rețea (SLIP și USB #raw("CDC-ECM")) și rularea în QEMU

=== Pornirea KlastOS în emulatorul QEMU

````bash
# Emulare AArch64 pe 64 de biți (Pi Zero 2 W / Pi 3B+) cu fereastră grafică + consolă serială
make run-rpi-zero2

# Emulare ARMv6 pe 32 de biți (Pi Zero / Zero W)
make run-rpi-zero

# Pornire cu punte Internet reală și TLS 1.3 prin tools/slip_gateway.py pe UART1
make run-net-rpi-zero2
````

=== Puntea serială SLIP și modul USB Ethernet Gadget (#raw("CDC-ECM"))

- #strong[Transportul SLIP activ (#raw("v0.1.0") integrat):] #raw("NetActor") utilizează #raw("SlipNetDevice") peste #raw("MiniUart") (#raw("UART1")) la #raw("115.200 8N1") (#raw("MAC 02:4b:4c:53:54:01"), IPv4 #raw("10.0.2.15/24"), gateway #raw("10.0.2.2"), DNS #raw("10.0.2.3")). Împreună cu puntea gazdă #raw("python3 tools/slip_gateway.py"), KlastOS efectuează rezoluții DNS reale, sincronizare de ceas SNTPv4, ping ICMP, cereri HTTP/1.1 și conexiuni criptate #strong[TLS 1.3] (#raw("klast https://en.wikipedia.org/wiki/Microkernel")). Chiar și fără cablu conectat, #raw("SlipNetDevice") include un portal virtual intern care răspunde pentru domeniul #raw("klastos.host") pe HTTP și TLS 1.3!
- #strong[USB Ethernet Gadget (#raw("CDC-ECM") peste controlerul Synopsys DWC2 OTG):] Deoarece #raw("NetActor<D: NetDevice, R, C>") este complet generic peste trăsătura #raw("klastos_hal::NetDevice"), conectarea portului micro-USB de date al plăcii Raspberry Pi Zero la un laptop macOS sau Linux (printr-un driver #raw("NetDevice") #raw("CDC-ECM")) expune o placă de rețea Ethernet virtuală standard (#raw("usb0") pe Linux, #raw("enX") pe macOS). Activând partajarea conexiunii (#emph[Internet Sharing] pe macOS sau #raw("ipv4.method shared") în NetworkManager pe Linux), KlastOS obține automat adresă IPv4 și ora exactă prin DHCPv4 și SNTPv4.

#pagebreak(weak: true)
= Capitolul 3: Interfața în linie de comandă (#raw("ShellActor")) și utilitarele de sistem

== 3.1 Arhitectura #raw("ShellActor") și editarea liniei de comandă

#raw("ShellActor") (#raw("crates/services/src/shell.rs"), înregistrat cu numele #raw("\"shell\"") și #raw("ActorId(6)")) este interpretul interactiv principal din KlastOS. Spre deosebire de un #emph[shell] UNIX (#raw("bash") sau #raw("zsh")) care se blochează în #raw("waitpid()") cât timp rulează un proces copil, #raw("ShellActor") este un #strong[automat cu stări 100% asincron și condus de evenimente]:

- La pornire, #raw("ShellActor") trimite #raw("Message::CreateWindow") către #raw("CompositorActor") pentru a deschide fereastra primară #raw("WindowId(1)") (#raw("[#1] shell - KlastOS Terminal")), oglindind în același timp ieșirea text și pe portul fizic UART (#raw("ctx.emit_console(...)")).
- Fiecare comandă tastată este tradusă în mesaje tipizate (#raw("StorageRequest"), #raw("QueryTelemetry"), #raw("NetQueryStatus"), #raw("GpioRequest"), #raw("WmCommand") sau #raw("ctx.spawn_actor(...)")). Cât timp așteaptă răspunsul — sau cât timp un #raw("ScriptActor") rulează în prim-plan ori afișează o fereastră TUI — #raw("ShellActor") cedează imediat procesorul la finalul metodei #raw("handle()"), permițând compozitorului (#raw("40 FPS")), stivei de rețea și actorilor din fundal să ruleze fără întrerupere.

=== Scurtături de tastatură în terminal

#os_table(columns: (30%, 24%, 46%), font_size: 8.1pt, header: ([Tastă / Combinație], [Cod Hex], [Acțiune în #raw("ShellActor")],),
    [#strong[#raw("Backspace") / #raw("Del")]],
    [#raw("0x08") / #raw("0x7F")],
    [Șterge ultimul caracter din linia de comandă curentă.],
    [#strong[#raw("Ctrl+U")]],
    [#raw("0x15")],
    [Golește complet linia de comandă în curs de editare.],
    [#strong[#raw("Ctrl+L")]],
    [#raw("0x0C")],
    [Curăță ecranul terminalului și reafișează promptul #raw("klastos> ").],
    [#strong[#raw("Ctrl+C")]],
    [#raw("0x03")],
    [Anulează linia curentă, închide #raw("top") / #raw("cat --page") sau trimite mesajul urgent #raw("Message::ScriptInterrupt") pentru a opri un script #raw(".ks") ori un dialog TUI.],
    [#strong[#raw("Ctrl+T")]],
    [#raw("0x14")],
    [Interceptat global de #raw("CompositorActor"): comută aranjamentul #raw("Tiling") ↔ #raw("Monocle").],
    [#strong[#raw("Ctrl+N")]],
    [#raw("0x0E")],
    [Interceptat global de #raw("CompositorActor"): mută focusul pe fereastra următoare.]
)

== 3.2 Referința completă a comenzilor de sistem

=== Comenzi pentru fișiere și directoare (IPC cu #raw("StorageActor"))

Căile relative sunt rezolvate față de directorul curent din #raw("ShellActor") (inițial #raw("/"), afișat în subsolul ferestrei și interogabil prin #raw("pwd")):

- #strong[#raw("pwd")] — Afișează calea directorului de lucru curent.
- #strong[#raw("cd [dir]")] — Schimbă directorul curent (#raw("cd /") sau #raw("cd ~") revine în rădăcină, validând existența directorului prin #raw("StorageCmd::ListDir")).
- #strong[#raw("ls [cale]")] — Listează conținutul directorului (ordonat cu subdirectoarele primele), afișând atributele în stil UNIX (#raw("drwxr-xr-x") / #raw("-rw-r--r--")), dimensiunea în octeți, data modificării #raw("AAAA-LL-ZZ OO:MM"), numele lung VFAT și capacitatea volumului FAT32.
- #strong[#raw("cat [--page|-p|--raw|-r] <fișier>")] — Citește și afișează conținutul unui fișier:
  - #raw("--page") / #raw("-p"): Activează paginatorul interactiv de 20 de rânduri (#raw("Space") pagina următoare, #raw("Enter") rândul următor, #raw("q") ieșire).
  - Fișierele binare (care conțin octeți nuli sau secvențe non-UTF-8) sunt afișate automat sub formă de #emph[hex dump] pe 512 octeți (hexazecimal + ASCII), cu excepția cazului în care se specifică #raw("--raw").
- #strong[#raw("write <fișier> <text...>")] — Creează sau suprascrie #raw("<fișier>") pe cardul FAT32 (#raw("StorageCmd::WriteFile { append: false }")), interpretând secvențele escape #raw("\\n"), #raw("\\r"), #raw("\\t"), #raw("\\\\") și #raw("\\\"").
- #strong[#raw("append <fișier> <text...>")] — Adaugă #raw("<text>") (urmat de linie nouă) la sfârșitul unui fișier existent sau nou (#raw("StorageCmd::WriteFile { append: true }")).
- #strong[#raw("cp <sursă> <destinație>")] — Copiază fișierul #raw("<sursă>") în #raw("<destinație>") direct prin #raw("StorageActor") (#raw("StorageCmd::Copy")).
- #strong[#raw("mv <sursă> <destinație>")] — Mută sau redenumește un fișier pe volumul FAT32 (#raw("StorageCmd::Move")).
- #strong[#raw("rm [-f] <fișier>")] — Șterge un fișier de pe volumul FAT32 (#raw("StorageCmd::Delete")).
- #strong[#raw("mkdir [-p] <director>")] — Creează un subdirector nou pe cardul FAT32 (#raw("StorageCmd::MakeDir")).

=== Comenzi de telemetrie, memorie și inspecție a actorilor (IPC cu #raw("TelemetryActor"))

- #strong[#raw("ps")] #emph[(alias: #strong[#raw("actors")])] — Interoghează #raw("TelemetryActor") (#raw("TelemetryQuery::Actors") $ arrow.r $ #raw("KernelStatsSnapshot")) și afișează tabelul tuturor actorilor activi: ```text ID        NAME          STATE    MSGS       INBOX     HEAP (B) -------------------------------------------------------------- actor\#0   telemetry     READY    42         0/256     1024 actor\#1   storage       READY    18         0/256     12480 actor\#2   wifi-fw       READY    409        0/256     512 actor\#3   net           READY    380        0/256     94208 actor\#4   gpio          READY    2          0/256     640 actor\#5   compositor    READY    412        0/256     48640 actor\#6   shell         READY    95         0/256     16384 ```
- #strong[#raw("top")] — Deschide un #strong[monitor de sistem interactiv la 2 Hz] pe tot ecranul terminalului, interogând #raw("TelemetryActor"), #raw("CompositorActor") (#raw("WmQueryState")) și #raw("NetActor") (#raw("NetQueryStatus")) la fiecare #raw("500 ms") pentru a afișa timpul de funcționare, bătăile planificatorului, totalul mesajelor rutate, bara grafică a memoriei #raw("KERNEL_HEAP"), starea rețelei și a ceasului UTC, ferestrele deschise și tabelul actorilor. Se închide cu #strong[#raw("q")] sau #strong[#raw("Ctrl+C")].
- #strong[#raw("klastfetch")] #emph[(alias: #strong[#raw("neofetch")])] — Desenează #strong[insigna oficială Mochi #raw("96 × 96") cu amestecare alfa] (#raw("DrawCommand::DrawLogo96")) în fereastra grafică (și portretul ASCII Mochi pe UART), alături de versiunea sistemului (#raw("KlastOS v0.1.0 \"Mochi\"")), mascota și licența (#raw("GNU GPLv3")), arhitectura CPU, compozitorul, numărul de actori și consumul de memorie.
- #strong[#raw("mem")] — Afișează statisticile detaliate ale #raw("FreeListAllocator") (#raw("total_bytes = 16 MiB"), #raw("used_bytes"), #raw("free_bytes"), #raw("peak_used_bytes"), alocări active și segmente libere din listă).
- #strong[#raw("uptime")] — Afișează timpul monoton de funcționare citit din #raw("SystemTimer") (#raw("1 MHz")) și numărul total de mesaje IPC rutate de la pornire.
- #strong[#raw("kill <actor_id>")] — Trimite mesajul urgent #raw("Message::TerminateActor") către #raw("<actor_id>") (acceptă formele #raw("7"), #raw("#7") sau #raw("actor#7")). Serviciile fundamentale (#raw("telemetry"), #raw("storage"), #raw("wifi-fw"), #raw("net"), #raw("gpio"), #raw("compositor"), #raw("shell")) sunt protejate împotriva opririi accidentale, în timp ce scripturile lansate în fundal (#raw("run --bg")) sau ferestrele de aplicații pot fi închise oricând.
- #strong[#raw("ping [telemetry|<gazdă|ip>]")] — Sondă de diagnostic cu dublu rol:
  - #raw("ping") sau #raw("ping telemetry"): Trimite un mesaj intern #raw("Message::Ping") către #raw("TelemetryActor") (#raw("actor#0")) și măsoară latența IPC dus-întors în microsecunde (#raw("Pong")).
  - #raw("ping <ip|domeniu>"): Rezolvă numele prin DNS și trimite o cerere ICMPv4 Echo prin #raw("NetActor") (#raw("Message::NetIcmpPing")).

#tech_note("Notă pentru dezvoltatori — Introspecția actorilor și injecția de mesaje (`inspect` / `send`)")[În #raw("v0.1.0"), comenzile #raw("ps"), #raw("top"), #raw("mem"), #raw("wm status"), #raw("net status"), #raw("fw status"), #raw("gpio status") și #raw("ping telemetry") expun complet starea fiecărui actor fără a compromite siguranța tipurilor din enumerarea închisă #raw("Message"). Atunci când extind #raw("ShellActor") (Capitolul 6), dezvoltatorii pot adăuga cu ușurință subcomenzi de depanare precum #raw("inspect <id>") (filtrând #raw("KernelStatsSnapshot::actors")) sau #raw("send <id> ping") (#raw("Message::Ping")) în #raw("crates/services/src/shell.rs").]

=== Lansarea aplicațiilor, scripturilor, firmware-ului, GPIO și ferestrelor

- #strong[#raw("edit <fișier>")] — Deschide editorul modal #raw("KlastEditActor") într-o fereastră nouă #raw("KlastWM").
- #strong[#raw("klast [url|cale]")] #emph[(alias: #strong[#raw("browser")])] — Lansează #raw("KlastBrowserActor") pentru o adresă #raw("http://") / #raw("https://") sau un document local FAT32 #raw(".md") / #raw(".txt") / #raw(".html") (implicit #raw("/bookmarks.md"), care conține legături directe către #raw("/manual/") și #raw("/os-manual/")).
- #strong[#raw("run [--bg|-b] <fișier.ks> [&]")] — Citește #raw("<fișier.ks>") prin #raw("StorageActor") și lansează un #raw("ScriptActor") izolat (#raw("--bg") sau #raw("&") îl rulează în fundal și îi afișează #raw("ActorId")-ul).
- #strong[#raw("repl")] — Pornește mediul interactiv multi-linie KlastScript (#raw("ks> ") / #raw("..> "); ieșire prin #raw("exit"), #raw("quit") sau #raw(":q")).
- #strong[#raw("fw [status|reload]")] #emph[(alias: #strong[#raw("firmware")])] — Afișează starea încărcării firmware-ului Wi-Fi CYW43 și sumele de control CRC-32 din #raw("WifiBootstrapActor") (#raw("\"wifi-fw\"")) sau declanșează reîncărcarea neblocantă din #raw("/firmware/").
- #strong[#raw("gpio [status|mode|write|read|trace]")] — Inspectează și controlează cei 19 pini GPIO siguri (Capitolul 6).
- #strong[#raw("net [status|ntp]")], #strong[#raw("settime [epoch]")], #strong[#raw("fetch <url>")] — Starea rețelei, sincronizarea SNTPv4, setarea ceasului UTC și descărcări HTTP/1.1 + TLS 1.3 din consolă (Capitolul 5).
- #strong[#raw("wm [list|layout|focus|close|splash]")] și #strong[#raw("splash")] — Controlul ferestrelor #raw("CompositorActor"), al modului tiling/monocle și al ecranului de boot Mochi (Capitolul 4).
- #strong[#raw("spawn demo")] — Deschide #raw("DemoMonitorActor") (#raw("\"demo-mon\"")), un actor grafic demonstrativ.

== 3.3 Arhitectura sistemului de fișiere (#raw("StorageActor") și FAT32 VFAT)

Întreaga stocare persistentă din KlastOS este deținută exclusiv de #strong[#raw("StorageActor<B: BlockDevice>")] (#raw("crates/services/src/storage.rs"), #raw("ActorId(1)")), construit peste driverul #raw("Bcm283xEmmc") (#raw("crates/bcm283x/src/emmc.rs")) și biblioteca #raw("embedded-sdmmc"):

+ #strong[Stratul hardware pe blocuri (#raw("Bcm283xEmmc")):] Controlează perifericul Arasan SDHCI la decalajul #raw("+0x0030_0000"), parcurgând secvența completă de identificare a cardului (#raw("CMD0 -> CMD8 -> ACMD41 -> CMD2 -> CMD3 -> CMD9 -> CMD7 -> CMD16")) cu suport automat atât pentru carduri SDSC (adresare pe octet), cât și pentru SDHC/SDXC (adresare pe bloc LBA de 512 octeți) și transferuri multi-sector (#raw("CMD18") / #raw("CMD25") cu Auto-#raw("CMD12")).
+ #strong[Adaptor transparent MBR și Superfloppy (#raw("HalSdmmcAdapter")):] La montare, #raw("HalSdmmcAdapter") inspectează sectorul LBA #raw("0"). Cardurile standard cu tabelă de partiții MBR sunt montate direct; dacă LBA #raw("0") conține direct un sector de boot FAT32 fără tabelă MBR (#emph[superfloppy]), adaptorul sintetizează în RAM un MBR virtual la LBA #raw("0"), asigurând compatibilitate cu orice utilitar de formatare.
+ #strong[Interoperabilitate VFAT cu nume lungi de fișiere (LFN):] Peste intrările clasice #raw("8.3") din #raw("embedded-sdmmc"), #raw("StorageActor::read_vfat_lfn") parcurge intrările precedente VFAT LFN de câte #raw("32") de octeți (#raw("attr == 0x0F"), validând suma de control #raw("8.3") inclusiv peste granițele dintre sectoare) pentru a reda numele complete UTF-16LE (#raw("01_story_and_basics.md"), #raw("brcmfmac43430-sdio.bin")). La crearea de fișiere noi cu nume lungi, #raw("derive_create_sfn") alocă nume scurte fără coliziuni (#raw("BASE6~N.EXT")) și păstrează scrierea exactă în #raw("lfn_aliases").
+ #strong[Marcaje temporale reale (#raw("FatWallClock")):] Conectează ceasul #raw("KlastEpochClock") (sincronizat prin #raw("net ntp") sau #raw("settime")) la #raw("embedded-sdmmc::TimeSource"), astfel încât toate fișierele salvate în KlastOS poartă data și ora exactă atunci când cardul este citit pe macOS, Linux sau Windows.
+ #strong[Citire binară fragmentată neblocantă (#raw("StorageCmd::ReadBlob")):] Permite citirea blob-urilor de firmware de până la #raw("512 KiB") (#raw("MAX_BLOB_SIZE_BYTES")) în calupuri de doar #raw("BLOB_CHUNK_BYTES = 2048") (#raw("4") sectoare) pe tură, auto-planificând #raw("Message::StoragePumpBlob") între citiri pentru a menține latența sistemului sub o milisecundă.

#pagebreak(weak: true)
= Capitolul 4: Compozitorul #raw("KlastWM") și aplicațiile grafice

== 4.1 Arhitectură grafică declarativă fără X11 sau Wayland

Mediile grafice tradiționale suprapun un #emph[toolkit] de ferestre peste protocoalele Wayland sau X11, tampoane de memorie partajată (#raw("shm_open")), drivere DRM/KMS și stive GPU complexe — depășind ușor zece milioane de linii de cod înainte de afișarea unui singur dreptunghi.

KlastOS oferă un spațiu grafic fluid la rezoluția #raw("1024 × 768") (#raw("32 bpp")) în doar câteva mii de linii de cod Rust #raw("#![forbid(unsafe_code)]"), prin #strong[#raw("CompositorActor<F: FramebufferDevice>")] (#raw("crates/services/src/compositor.rs"), #raw("ActorId(5)")) și pachetul #strong[#raw("klastos-gfx")]:

+ #strong[Liste declarative de desenare #raw("DrawList") prin IPC:] Actorii de aplicație (#raw("ShellActor"), #raw("KlastEditActor"), #raw("KlastBrowserActor"), #raw("ScriptActor"), #raw("DemoMonitorActor")) nu accesează niciodată direct memoria video și nu alocă bitmap-uri uriașe per fereastră. În schimb, fiecare actor construiește o listă compactă #raw("DrawList") (#raw("Vec<DrawCommand>")) în coordonate locale #raw("(0, 0)") și trimite #raw("Message::SubmitDrawList { window_id, draw_list }") către #raw("CompositorActor").
+ #strong[Cele șapte primitive grafice #raw("DrawCommand") (#raw("crates/kernel/src/actor.rs")):]
  - #raw("DrawCommand::Clear { color: u32 }") — Umple suprafața ferestrei cu o culoare #raw("0x00RRGGBB").
  - #raw("DrawCommand::FillRect { rect: Rect, color: u32 }") — Desenează un dreptunghi plin, decupat automat la marginile ferestrei.
  - #raw("DrawCommand::DrawBorder { rect: Rect, color: u32 }") — Trasează un chenar de 1 pixel.
  - #raw("DrawCommand::DrawText { x: u32, y: u32, text: String, fg: u32, bg: Option<u32> }") — Afișează text UTF-8 folosind #strong[fontul bitmap monospațiat #raw("8 × 16") integrat] (care acoperă ASCII, simbolurile Unicode pentru chenare simple și duble #raw("U+2500..U+256C"), toate cele 256 de tipare Unicode Braille #raw("U+2800..=U+28FF"), diacriticele românești #raw("ă, â, î, ș, ț") și simbolurile matematice).
  - #raw("DrawCommand::DrawLogo96 { x: u32, y: u32, fg: u32 }") — Îmbină alfa masca #raw("96 × 96") a mascotei Mochi (#raw("klastos_logo_96.alpha")) peste fundalul curent.
  - #raw("DrawCommand::DrawLine { x0, y0, x1, y1, color }") și #raw("DrawCommand::DrawCircle { cx, cy, radius, color }") — Algoritmii întregi Bresenham și Midpoint utilizați de pânza geometrică KlastScript.
+ #strong[Dublă tamponare cu comutare hardware de pagină (#emph[Page Flipping]):] Ori de câte ori o fereastră trimite un nou #raw("DrawList"), își schimbă focusul sau actualizează telemetria, #raw("CompositorActor") marchează cadrul ca modificat, rasterizează ferestrele vizibile în pagina secundară a framebuffer-ului virtual #raw("1024 × 1536") (#raw("pixels_u32_mut()")) și apelează #raw("FramebufferDevice::present()") (#raw("TAG_SET_VIRT_OFFSET = 0x0004_8009")) la următoarea bătaie de #raw("40 Hz") — eliminând complet pâlpâirea (#emph[flicker]).

== 4.2 Aranjamentele Tiling (Master-Stack) și Monocle & Bara de stare

#os_figure("../assets/desktop_tiling.png", width: 92%)[Figura 4.1 — KlastWM în Modul Tiling Master-Stack (56% : 44%) cu ShellActor, KlastEdit și KlastBrowser]

#raw("KlastWM") este inspirat de managerele clasice de ferestre controlate din tastatură (#raw("dwm"), #raw("rio") și #emph[Acme] din Plan 9): ferestrele se organizează automat pe ecran, fără suprapuneri haotice.

#ascii_diagram("+--------------------------------------------------------------------------+
|  1:klast   []= TILING   *1:shell   2:KlastEdit   AArch64 | Heap | Uptime | <- Bară 26px
+----------------------------------------+---------------------------------+
| > [#1] shell - KlastOS Terminal  FOCUS | [#2] KlastEdit - /salut.ks      |
|----------------------------------------|---------------------------------|
| klastos> run /examples/ro/geometrie.ks | /salut.ks [ Save|Reload|Exec ]  |
|                                        |---------------------------------|
|        Panou Master 56%                |   1 | -- Exemplu KlastScript    |
|        (windows[0])                    |   2 | print(\"Salut, Mochi!\")    |
|                                        +---------------------------------+
|                                        | [#3] klast - /bookmarks.md      |
|                                        |---------------------------------|
|                                        |        Stivă Verticală 44%      |
|                                        |        (windows[1..N])          |
+----------------------------------------+---------------------------------+")

=== Modurile de aranjare (#raw("WmLayoutMode"))

- #strong[#raw("WmLayoutMode::Tiling") (Master-Stack — Implicit):]
  - Cu #strong[o singură fereastră deschisă], aceasta ocupă întregul spațiu util (#raw("6 px") margine exterioară, #raw("1012 × 730") pixeli pe #raw("1024 × 768")).
  - Cu #strong[$N  >=  2$ ferestre deschise], #raw("klastos_gfx::layout") împarte ecranul orizontal în raport #strong[#raw("56% : 44%")] (#raw("split_h_ratio(56, 100, 6)")): #raw("windows[0]") ocupă coloana stângă Master, iar #raw("windows[1..N]") împart egal coloana dreaptă Stack, cu spațieri de #raw("6 px"). La fiecare redimensionare, actorii proprietari primesc automat #raw("Message::WindowResized { window_id, content_width, content_height, focused }"), reformatând pe loc coloanele de text.
- #strong[#raw("WmLayoutMode::Monocle") (Focus pe tot ecranul):]
  - Fereastra focalizată se extinde pe 100% din spațiul de lucru, în timp ce celelalte ferestre rămân active în fundal și pot fi aduse în față prin comutarea focusului (indicator #raw("[M] MONOCLE (N)") în bara de sus).

=== Telemetria din bara superioară (#raw("26 px"))

- #strong[Stânga:] Eticheta spațiului (#raw("1:klast")), modul activ (#raw("[]= TILING") sau #raw("[M] MONOCLE (N)")) și filele ferestrelor (#raw("*1:shell"), #raw("2:KlastEdit"), #raw("3:klast") — fereastra activă este marcată cu #raw("*") și subliniată în cyan #raw("#38BDF8")).
- #strong[Dreapta:] Actualizată la #raw("2 Hz") (#raw("20") de bătăi), afișând #raw("<ARHITECTURĂ> │ Heap <folosit>/<total> KiB │ Up OO:MM:SS").

== 4.3 Rutarea tastaturii și scurtăturile globale #raw("KlastWM")

Toți octeții proveniți de la tastatură (#raw("Message::SerialRx(u8)") din UART0 sau din traducerea USB HID) ajung mai întâi în #strong[#raw("CompositorActor")]. Acesta interceptează scurtăturile globale de ferestre și redirecționează restul caracterelor exclusiv către #strong[actorul care deține fereastra focalizată]:

#os_table(columns: (26%, 22%, 22%, 30%), font_size: 7.3pt, header: ([Scurtătură Activă (#raw("v0.1.0"))], [Echivalent CLI], [Convenție Desktop / USB HID], [Acțiune],),
    [#strong[#raw("Ctrl+T")] (#raw("0x14"))],
    [#raw("wm layout toggle")],
    [#raw("Alt+M") #emph[(ESC+#raw("m"))]],
    [Comută între modul #strong[Tiling Master-Stack] (#raw("[]=")) și #strong[Monocle] (#raw("[M]")).],
    [#strong[#raw("Ctrl+N")] (#raw("0x0E"))],
    [#raw("wm focus next")],
    [#raw("Alt+Tab")],
    [Mută focusul tastaturii pe următoarea fereastră deschisă.],
    [—],
    [#raw("wm focus <id>")],
    [#raw("Alt+Enter")],
    [Focalizează direct fereastra cu #raw("WindowId")-ul #raw("<id>") (ex. #raw("wm focus 1")).],
    [#strong[#raw("q")] / #strong[#raw("Ctrl+Q")] #emph[(în app)]],
    [#raw("wm close <id>")],
    [#raw("Alt+Q")],
    [Închide fereastra #raw("<id>") (fereastra #raw("WindowId(1)") a terminalului primar este protejată).],
    [—],
    [#raw("wm splash") / #raw("splash")],
    [—],
    [Reafișează ecranul cu Mochi (#emph[Midnight Boot Splash]) până la următoarea tastă.]
)

#tech_note("De ce `Ctrl+T` și `Ctrl+N` sunt scurtăturile primare în `v0.1.0`")[Pe conexiunile seriale UART cu 3 fire (#raw("make run"), #raw("picocom"), #raw("minicom")), emulatoarele de terminal ale sistemului gazdă interceptează frecvent #raw("Alt+Tab") sau #raw("Alt+Enter") înainte ca octeții să ajungă pe cablul serial. Codurile de control ASCII pe un singur octet (#raw("Ctrl+T = 0x14"), #raw("Ctrl+N = 0x0E")) funcționează identic atât prin cablu serial și QEMU, cât și pe o tastatură fizică USB HID.]

== 4.4 Ghid de utilizare: Editorul modal #raw("KlastEdit")

Lansat prin #strong[#raw("edit <cale_fișier>")], #strong[#raw("KlastEditActor")] (#raw("crates/services/src/editor.rs"), nume actor #raw("\"edit\"")) îmbină #strong[viteza editării modale în stil Vi] cu #strong[bara de comenzi #emph[Acme] din Plan 9 (Rob Pike)], rulând în Rust #raw("#![no_std]") cu numerotarea liniilor, indicator de modificări nesalvate (#raw("*")) și salvare directă pe cardul FAT32 prin #raw("StorageActor").

=== Cele patru moduri de lucru

+ #strong[#raw("NORMAL") (Implicit la deschidere):] Navigare rapidă, ștergere/inserare de linii, comenzi cu două puncte (#raw(":")) sau salt în bara Acme (#raw("Tab")).
+ #strong[#raw("INSERT"):] Scriere directă de text (#raw("0x20..=0x7E"), #raw("Enter") desparte linia, #raw("Backspace") unește linii, #raw("Tab") inserează 4 spații). Tasta #strong[#raw("Esc")] (fereastră de dezambiguizare #raw("40 ms") #raw("ESC_DISAMBIG_US")) revine în modul #raw("NORMAL").
+ #strong[#raw("COMMAND") (#raw(":")):] Linia de comandă din subsol pentru #raw(":w"), #raw(":wq"), #raw(":q"), #raw(":q!"), #raw(":e!"), #raw(":<număr_linie>") și #raw(":exec <verb>").
+ #strong[#raw("ACME TAG") (#raw("Tab") din #raw("NORMAL")):] Selectează bara superioară #raw("[ Save | Reload | Exec | Close ]") din tastatură (#raw("Tab") / #raw("h") / #raw("l") / Stânga / Dreapta pentru alegere, #raw("Enter") sau #raw("Space") pentru activare, #raw("Esc") pentru revenire în text).

=== Tabelul complet al comenzilor și tastelor în #raw("KlastEdit")

#os_table(columns: (30%, 24%, 46%), font_size: 8.1pt, header: ([Mod], [Tastă / Comandă], [Efect],),
    [#strong[Orice mod]],
    [#strong[#raw("Ctrl+S")] / #strong[#raw("Ctrl+R")]],
    [#strong[Salvează] imediat pe FAT32 / #strong[Reîncarcă] fișierul de pe disc (#raw("StorageActor")).],
    [#strong[Orice mod]],
    [#strong[#raw("Ctrl+E")] / #strong[#raw("Ctrl+Q")]],
    [#strong[Execută] verbul Acme pe linia curentă (implicit #raw("wc")) / #strong[Închide] fereastra (avertizează dacă există modificări #raw("*")).],
    [#strong[Normal]],
    [#raw("h") #raw("j") #raw("k") #raw("l") / Săgeți],
    [Mută cursorul Stânga, Jos, Sus, Dreapta.],
    [#strong[Normal]],
    [#raw("0") / #raw("$") / #raw("Home") / #raw("End")],
    [Salt la începutul (#raw("col 0")) sau la sfârșitul liniei curente.],
    [#strong[Normal]],
    [#raw("gg") / #raw("G") / #raw("PgUp") / #raw("PgDn")],
    [Salt la prima linie, la ultima linie sau derulare cu o pagină.],
    [#strong[Normal]],
    [#raw("i") / #raw("I") / #raw("a") / #raw("A")],
    [Intră în modul #raw("INSERT") la cursor, la începutul liniei, după cursor sau la capătul liniei.],
    [#strong[Normal]],
    [#raw("o") / #raw("O")],
    [Deschide o linie nouă dedesubt (#raw("o")) sau deasupra (#raw("O")) și intră în #raw("INSERT").],
    [#strong[Normal]],
    [#raw("x") / #raw("Delete") / #raw("dd")],
    [Șterge caracterul de sub cursor (#raw("x")) sau șterge întreaga linie curentă (#raw("dd")).],
    [#strong[Normal]],
    [#raw("Tab")],
    [Focalizează #strong[bara superioară Plan 9 Acme] (#raw("[ Save | Reload | Exec | Close ]")).],
    [#strong[Command]],
    [#raw(":w [cale]") / #raw(":wq")],
    [Salvează pe cardul FAT32 (opțional la o #raw("cale") nouă); #raw(":wq") (sau #raw(":x")) salvează și închide.],
    [#strong[Command]],
    [#raw(":q") / #raw(":q!") / #raw(":e!")],
    [Închide editorul (#raw(":q!") renunță la modificările nesalvate); #raw(":e!") reîncarcă fișierul de pe disc.],
    [#strong[Command]],
    [#raw(":<număr>")],
    [Sare direct la linia #raw("<număr>") (ex. #raw(":42")).],
    [#strong[Command]],
    [#raw(":exec <verb>")],
    [Execută verbe integrate Acme: #strong[#raw("wc")] (statistici linii/cuvinte/octeți), #strong[#raw("sort")] (ordonare alfabetică a liniilor), #strong[#raw("trim")] (eliminare spații de la capătul rândurilor), #strong[#raw("upper")] / #strong[#raw("lower")] (majuscule/minuscule pe linia curentă) sau #strong[#raw("toggle")] (comută layout-ul #raw("KlastWM")).]
)

#tech_note("Trucul contextual `Exec` în stil Plan 9 Acme")[Dacă plasați cursorul pe o linie din document care conține un verb recunoscut (#raw("|sort"), #raw("|trim"), #raw("|upper"), #raw("|lower"), #raw("Save"), #raw("Reload") sau #raw("Close")) și apăsați #strong[#raw("Ctrl+E")] (sau activați butonul #raw("[ Exec ]") din bara de sus), #raw("KlastEdit") execută direct acea comandă!]

#pagebreak(weak: true)
= Capitolul 5: Rețelistică (#raw("NetActor")), Web criptat (#raw("klast")) și E-mail în consolă

== 5.1 Arhitectura internă #raw("NetActor"): #raw("smoltcp"), RNG Hardware și TLS 1.3

Întreaga stivă de comunicații din KlastOS este încapsulată în #strong[#raw("NetActor<D: NetDevice, R: RngSource, C: ClockSource>")] (#raw("crates/services/src/net.rs"), #raw("ActorId(3)")), oferind servicii complete IPv4 și #strong[TLS 1.3] în Rust #raw("#![no_std]") și #raw("#![forbid(unsafe_code)]") către ceilalți actori prin mesaje tipizate (#raw("NetQueryStatus"), #raw("NetSyncNtp"), #raw("NetSetEpoch"), #raw("NetIcmpPing") și #raw("HttpFetchRequest") / #raw("HttpFetchResponse")).

#ascii_diagram("+-----------------------+     +-----------------------+     +------------------+
|  KlastBrowserActor    |     |      ShellActor       |     |   MailActor      |
| (Cititor GUI \"klast\") |     | (fetch / ping / ntp)  |     | (Milestone 7)    |
+-----------+-----------+     +-----------+-----------+     +--------+---------+
            \\                             |                          /
             +----------------------------+-------------------------+
                                          | Message::HttpFetchRequest / Net*
                                          v
             +------------------------------------------------------+
             |                NetActor (\"net\", #3)                  |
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
          +--------------------+ +------------------+ +------------------+")

=== Subsistemele criptografice și de protocol

+ #strong[Stiva TCP/IPv4 (#raw("smoltcp 0.12")):]
  - Configurată cu #raw("medium-ethernet"), #raw("proto-ipv4"), #raw("proto-dhcpv4"), #raw("proto-dns"), #raw("socket-icmp"), #raw("socket-udp") și #raw("socket-tcp") (ferestre circulare de #raw("32 KiB") RX și #raw("32 KiB") TX pentru fiecare conexiune).
  - #strong[DHCPv4 automat + Rezervă statică deterministă:] La pornire, #raw("NetActor") lansează negocierea DHCPv4. Dacă nu sosește nicio ofertă în #raw("1,5 secunde"), configurează automat adresa statică #raw("10.0.2.15/24") (gateway #raw("10.0.2.2"), DNS #raw("10.0.2.3")), compatibilă direct cu puntea #raw("tools/slip_gateway.py") și cu rețeaua QEMU.
  - #strong[Sincronizare automată a ceasului prin SNTPv4:] La activarea legăturii (sau la comanda #raw("net ntp")), #raw("NetActor") interoghează un server NTP pe #raw("UDP/123") (port local #raw("12300")) și actualizează ceasul atomic #raw("KlastEpochClock") (valoare implicită la boot #raw("1_796_680_800")), utilizat atât la validarea certificatelor TLS X.509, cât și la marcajele temporale FAT32.
+ #strong[Entropie criptografică (#raw("Bcm283xRng") — #raw("crates/bcm283x/src/rng.rs")):]
  - Inițializează generatorul hardware de numere aleatoare Broadcom la #raw("PERIPHERAL_BASE + 0x0010_4000") (#raw("RNG_HW_WARMUP_COUNT = 0x0004_0000"), aruncând primele cuvinte de încălzire) și combină entropia hardware prin XOR cu un generator criptografic #strong[ChaCha20 cu 20 de runde], însămânțat cu jitter din #raw("SystemTimer") (#raw("SplitMix64")). În QEMU (unde perifericul HRNG nu este emulat), #raw("Bcm283xRng") comută transparent pe ChaCha20 fără a bloca pornirea.
+ #strong[TLS 1.3 pur în Rust (#raw("embedded-tls 0.17")):]
  - #raw("NetActor") negociază conexiuni #strong[TLS 1.3] (#raw("Aes128GcmSha256"), schimb efemer de chei X25519 ECDHE, tampon de înregistrări #raw("16.640 B") RX și #raw("4.096 B") TX) fără OpenSSL sau cod C, aplicând un termen-limită cooperativ de #raw("6,0 secunde") (#raw("NET_OP_TIMEOUT_US")) astfel încât un server lent să nu înghețe niciodată interfața grafică.

== 5.2 Încărcarea firmware-ului Wi-Fi CYW43 și configurarea wireless

Plăcile Raspberry Pi Zero W (#raw("CYW43430") / #raw("BCM43438")) și Raspberry Pi Zero 2 W (#raw("CYW43436")) folosesc un cip radio Cypress/Broadcom FullMAC conectat pe magistrala SDIO (#raw("GPIO 34..39")), care necesită încărcarea a \~400 KiB de firmware proprietar și parametri NVRAM la fiecare pornire la rece.

=== Secvențiatorul neblocant de firmware (#raw("WifiBootstrapActor"), activ în #raw("v0.1.0"))

Pentru a nu încărca binarele GPLv3 #raw("kernel.img") și #raw("kernel8.img") cu peste 800 KiB de blob-uri proprietare, KlastOS le citește dinamic din #raw("/firmware/") de pe cardul microSD FAT32:

+ Rulați #strong[#raw("make fetch-firmware")] pe calculatorul gazdă înainte de scrierea cardului SD pentru a popula #raw("/firmware/") cu #raw("brcmfmac43430-sdio.{bin,txt}") și #raw("brcmfmac43436-sdio.{bin,txt}").
+ La boot, #raw("WifiBootstrapActor") (#raw("crates/services/src/firmware.rs"), #raw("ActorId(2)"), #raw("\"wifi-fw\"")) pornește în starea #strong[#raw("ActorLifecycleState::WaitingForFirmware")] (#raw("FW_WT") în #raw("top")) și trimite cereri #raw("StorageCmd::ReadBlob") către #raw("StorageActor").
+ #raw("StorageActor") livrează fișierele în fragmente cooperative de câte #raw("2.048") octeți (#raw("StorageEvent::BlobChunk")), calculând suma de control #strong[CRC-32 IEEE 802.3] (#raw("0xEDB8_8320")) înainte ca #raw("WifiBootstrapActor") să treacă în starea #strong[#raw("ActorLifecycleState::Ready")].
+ Starea firmware-ului poate fi verificată sau reîncărcată oricând din consolă:
  ````txt
     klastos> fw status
     klastos> fw reload
  ````

=== Asocierea Wi-Fi și fișierul #raw("/wifi.conf") (Planul de date #raw("WifiActor") — Milestone 7)

Peste imaginile de firmware validate de #raw("WifiBootstrapActor"), driverul SDIO #raw("CYW43") din Milestone 7 (#raw("WifiActor")) citește parametrii rețelei WPA2-PSK din fișierul #strong[#raw("/wifi.conf")] aflat în rădăcina FAT32:

````ini
# /wifi.conf — Configurație stație Wi-Fi KlastOS
ssid = "AtelierulMochi_2G"
psk  = "parola-sigura-wpa2"
country = "RO"
dhcp = true
````

Fluxul de comenzi wireless asociat (#raw("v0.1.0") peste SLIP/QEMU folosește direct #raw("net status"), #raw("net ntp") și #raw("make run-net")):

- #raw("fw status") — Confirmă prezența și suma CRC-32 a firmware-ului și NVRAM-ului CYW43.
- #raw("wifi scan") #emph[(Milestone 7)] — Scanează rețelele 2.4 GHz 802.11 b/g/n prin canalul ioctl CYW43.
- #raw("wifi connect <ssid> [psk]") #emph[(Milestone 7)] — Asociază stația WPA2-PSK și declanșează DHCPv4 + SNTPv4 în #raw("NetActor").

== 5.3 Ghid de utilizare: Browserul Web și Markdown #raw("klast")

Lansat prin #strong[#raw("klast [url_sau_cale]")] (alias #raw("browser")), #strong[#raw("KlastBrowserActor")] (#raw("crates/services/src/browser.rs")) este portarea nativă #raw("#![no_std]") a motorului minimalist de lectură #raw("klast"). Apelat fără argumente, #raw("klast") deschide #raw("/bookmarks.md"), oferind acces rapid la #strong[Manualul de Sistem KlastOS] (#raw("/os-manual/")), la #strong[Manualul de Programare KlastScript] (#raw("/manual/")) și la pagini web HTTPS.

=== Filtrarea automată a parametrilor de urmărire și rescrierea domeniilor greoaie

Orice adresă web trece automat prin filtrul determinist #raw("rewrite_url"):

+ #strong[Eliminarea trackerelor din URL:] Șterge parametrii #raw("utm_*"), #raw("fbclid"), #raw("gclid"), #raw("dclid"), #raw("msclkid"), #raw("twclid"), #raw("yclid"), #raw("mc_cid"), #raw("mc_eid"), #raw("igshid"), #raw("si"), #raw("_hsenc"), #raw("_hsmi"), #raw("vero_id"), #raw("spm"), #raw("ref_src") și #raw("ref_url").
+ #strong[Redirecționarea către interfețe suple:] Rescrie automat portalurile încărcate cu JavaScript către versiuni semantice rapide:
  - #raw("wikipedia.org") / #raw("<limba>.wikipedia.org") $ arrow.r $ #strong[#raw("<limba>.m.wikipedia.org")]
  - #raw("reddit.com") / #raw("www.reddit.com") / #raw("new.reddit.com") $ arrow.r $ #strong[#raw("old.reddit.com")]
+ #strong[Curățarea arborilor DOM de reclame și bannere cookie:] Parserul HTML într-o singură trecere elimină etichetele #raw("<script>"), #raw("<style>"), #raw("<svg>") și orice subarbore al cărui #raw("id") sau #raw("class") conține tipare din #raw("COOKIE_TRACKER_PATTERNS") (#raw("cookie-banner"), #raw("onetrust"), #raw("cookiebot"), #raw("gdpr-banner"), #raw("newsletter-popup"), #raw("ad-banner")).

=== Navigare din tastatură și arhivare offline Markdown în #raw("klast")

#os_table(columns: (34%, 66%), font_size: 8.1pt, header: ([Tastă / Comandă], [Acțiune în #raw("KlastBrowser")],),
    [#strong[#raw("j") / #raw("k")] sau #strong[Sus / Jos]],
    [Derulează documentul în jos sau în sus cu câte 2 rânduri.],
    [#strong[#raw("Space") / #raw("d") / #raw("PgDn")]],
    [Derulează în jos cu o pagină întreagă.],
    [#strong[#raw("u") / #raw("PgUp")]],
    [Derulează în sus cu o pagină întreagă.],
    [#strong[#raw("gg") / #raw("G")] (#raw("Home") / #raw("End"))],
    [Salt la începutul (#raw("0%")) sau la finalul (#raw("100%")) documentului.],
    [#strong[#raw("g")] $ arrow.r $ #raw("<număr>") + #raw("Enter")],
    [Urmează legătura numerotată #strong[#raw("[1]")], #strong[#raw("[2]")], ... (atât URL-uri HTTPS, cât și capitole locale #raw(".md")!).],
    [#strong[#raw("o")] $ arrow.r $ #raw("<url|cale>") + #raw("Enter")],
    [Deschide direct o adresă #raw("https://") nouă sau o cale #raw("/cale/fișier.md").],
    [#strong[#raw("b")] sau #strong[#raw("Backspace")]],
    [Înapoi în istoricul sesiunii (#raw("[Back:N]")).],
    [#strong[#raw("r")]],
    [Reîncarcă pagina sau fișierul local curent.],
    [#strong[#raw("s")]],
    [#strong[Salvare Offline în Markdown:] Convertește arborele #raw("DomNode") în Markdown curat (#raw("render_dom_to_markdown")) și îl salvează pe cardul SD în #strong[#raw("/bookmarks/<slug>.md")] prin #raw("StorageActor")!],
    [#strong[#raw("q")] sau #strong[#raw("Ctrl+C")]],
    [Închide fereastra #raw("KlastBrowser") și redă focusul terminalului.]
)

== 5.4 Arhitectura clientului de E-mail în consolă (#raw("MailActor") — Specificația Milestone 7)

În acord cu filozofia KlastOS orientată spre text curat și lipsă de distrageri, corespondența prin e-mail este proiectată ca un actor izolat #strong[#raw("MailActor")] construit peste socket-urile TCP + TLS 1.3 din #raw("NetActor") (#raw("IMAPS") pe portul #raw("993") pentru citire și #raw("SMTPS") pe portul #raw("465") pentru trimitere).

=== Schema fișierului #raw("/mail.conf")

Parametrii contului se păstrează în rădăcina cardului FAT32 în #strong[#raw("/mail.conf")] (editabil direct din KlastOS cu #raw("edit /mail.conf")):

````ini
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
````

=== Fluxul comenzilor #raw("mail") (Milestone 7)

- #strong[#raw("mail list")] — Deschide o sesiune TLS 1.3 IMAPS, descarcă ultimele #raw("inbox_limit") antete #raw("ENVELOPE") (#raw("SELECT INBOX"), #raw("FETCH")) și afișează un tabel compact expeditor/dată/subiect fără a transfera atașamente mari.
- #strong[#raw("mail read <id>")] — Preia secțiunea MIME #raw("text/plain") a mesajului #raw("<id>") (sau curăță #raw("text/html") prin filtrul #raw("render_body_as_plain_text") din #raw("klast")) în paginatorul terminalului, cu posibilitate de arhivare locală în #raw("/mail/<id>.md").
- #strong[#raw("mail send <destinatar> <subiect>")] — Transmite un mesaj RFC 5322 #raw("text/plain; charset=utf-8") (scris interactiv sau pregătit în #raw("/mail/draft.txt") cu #raw("KlastEdit")) prin #raw("SMTPS") TLS 1.3 (#raw("AUTH PLAIN")).

#pagebreak(weak: true)
= Capitolul 6: Controlul hardware (#raw("GpioActor")) și extinderea KlastOS

== 6.1 Maparea sigură a pinilor GPIO și protecția prin listă albă

Interacțiunea directă cu lumea fizică — aprinderea LED-urilor, citirea butoanelor, comanda buzzerelor și a senzorilor — reprezintă jumătate din farmecul unei plăci Raspberry Pi. Pe #emph[bare metal] însă, scrierea unei măști greșite în registrele #raw("GPFSEL1") sau #raw("GPFSEL4") poate întrerupe instantaneu consola serială UART (#raw("GPIO 14/15")), poate corupe un transfer FAT32 pe cardul microSD (#raw("GPIO 48..53")) sau poate bloca magistrala SDIO a cipului Wi-Fi CYW43 (#raw("GPIO 34..39")).

KlastOS elimină acest risc acordând #strong[proprietate exclusivă] asupra driverului #raw("Bcm283xGpio<BASE>") (#raw("PERIPHERAL_BASE + 0x0020_0000")) actorului #strong[#raw("GpioActor<G: GpioDevice>")] (#raw("crates/services/src/gpio.rs"), #raw("ActorId(4)"), #raw("\"gpio\"")).

=== Lista albă #raw("USER_SAFE_GPIO_PINS") (19 pini)

Orice cerere #raw("GpioCmd::SetMode"), #raw("GpioCmd::Write") sau #raw("GpioCmd::Read") este verificată față de #raw("USER_SAFE_GPIO_PINS") înainte de a atinge registrele hardware #raw("GPFSELn") (#raw("+0x00..+0x14")), #raw("GPSETn") (#raw("+0x1C")), #raw("GPCLRn") (#raw("+0x28")) sau #raw("GPLEVn") (#raw("+0x34")):

#os_table(columns: (30%, 24%, 46%), font_size: 8.1pt, header: ([Pini BCM GPIO], [Politică Conector 40 Pini], [Justificare Tehnică],),
    [#strong[#raw("2, 3, 4, 5, 6, 12, 13, 16..=27")] #emph[(19 pini)]],
    [#strong[PERMIȘI]],
    [Linii digitale 3,3V expuse pe conectorul fizic cu 40 de pini, libere pentru proiecte.],
    [#strong[#raw("0, 1")]],
    [#strong[BLOCAȚI]],
    [Rezervați pentru identificarea plăcilor HAT EEPROM (#raw("I2C0")).],
    [#strong[#raw("7, 8, 9, 10, 11")]],
    [#strong[BLOCAȚI]],
    [Rezervați magistralei #raw("SPI0") (#raw("CE1"), #raw("CE0"), #raw("MISO"), #raw("MOSI"), #raw("SCLK")).],
    [#strong[#raw("14, 15")]],
    [#strong[BLOCAȚI]],
    [Consola activă #raw("UART0") (#raw("PL011")) și transportul SLIP #raw("UART1") (#raw("MiniUart")).],
    [#strong[#raw("34..=39")]],
    [#strong[BLOCAȚI]],
    [Magistrala internă SDIO a modulului Wi-Fi #raw("CYW43") (Pi Zero W / Zero 2 W).],
    [#strong[#raw("48..=53")]],
    [#strong[BLOCAȚI]],
    [Magistrala internă Arasan #raw("EMMC") a cardului microSD (#raw("StorageActor")).]
)

Suplimentar, #raw("GpioActor") impune configurarea explicită a pinului ca #raw("PinMode::Output") înainte de a accepta #raw("GpioCmd::Write"), numără tranzițiile fiecărui pin și oferă jurnalizare în timp real sub QEMU (#raw("gpio trace on")), astfel încât circuitele pot fi testate în #raw("make run") înainte de conectarea pieselor fizice!

=== Controlul GPIO din terminal și din KlastScript

Din #strong[#raw("ShellActor")]:

````txt
klastos> gpio status
klastos> gpio mode 17 out
klastos> gpio write 17 1
klastos> gpio read 17
klastos> gpio trace on
````

Din #strong[KlastScript] (#raw(".ks") — ex. #raw("run /examples/ro/led_intermitent.ks")):

````ks
-- Aprinde intermitent un LED conectat la BCM GPIO 17 (Pinul fizic 11) + rezistor 330 ohmi spre GND
let led = 17
gpio_mode(led, "OUTPUT")

for ciclu in 1..=5 do
    gpio_write(led, 1)
    sleep_ms(250)
    gpio_write(led, 0)
    sleep_ms(250)
end
````

La fiecare apel #raw("gpio_write") sau #raw("sleep_ms"), mașina virtuală #raw("KlastScriptVm") trece în starea #raw("WaitingForHost") sau #raw("Sleeping") și cedează cooperativ procesorul planificatorului KlastOS — fără bucle blocante!

== 6.2 Ghid pentru dezvoltatori: Scrierea și înregistrarea unui #raw("Actor") propriu în Rust

Extinderea KlastOS cu un serviciu nou sau cu un actor de automatizare hardware nu necesită #strong[nicio linie de cod #raw("unsafe")] și urmează patru pași clari. Mai jos construim pas cu pas un actor #strong[#raw("HeartbeatActor")] (#raw("\"heartbeat\"")) care comută starea pinului #raw("GPIO 17") o dată pe secundă atunci când este activat din consolă.

=== Pasul 1: Definirea mesajelor tipizate (#raw("crates/kernel/src/actor.rs"))

Adăugați variantele de cerere și răspuns în enumerarea închisă #raw("Message"), astfel încât compilatorul Rust să verifice static toate mesajele în întregul spațiu de lucru:

````rust
// În interiorul `pub enum Message` din `crates/kernel/src/actor.rs`:
HeartbeatToggle {
    reply_to: ActorId,
    enabled: bool,
},
HeartbeatAck {
    enabled: bool,
    toggles: u64,
},
````

#emph[(Dacă mesajul conține tampoane alocate pe heap precum #raw("String") sau #raw("Vec<u8>"), adăugați capacitatea lor în #raw("Message::owned_heap_bytes()") pentru contabilitatea exactă din #raw("top").)]

=== Pasul 2: Implementarea trăsăturii #raw("klastos_kernel::Actor") (#raw("crates/services/src/heartbeat.rs"))

Deoarece #raw("crates/services") impune #raw("#![forbid(unsafe_code)]"), noul actor este garantat sigur în memorie la compilare:

````rust
// SPDX-License-Identifier: GPL-3.0-only
use klastos_hal::{PinLevel, PinMode};
use klastos_kernel::{Actor, Context, GpioCmd, Message};
use crate::gpio::GPIO_ACTOR_NAME;

pub const HEARTBEAT_ACTOR_NAME: &str = "heartbeat";

pub struct HeartbeatActor {
    enabled: bool,
    high: bool,
    tick_div: u32,
    toggles: u64,
}

impl HeartbeatActor {
    pub const fn new() -> Self {
        Self { enabled: false, high: false, tick_div: 0, toggles: 0 }
    }
}

impl Actor for HeartbeatActor {
    fn name(&self) -> &'static str {
        HEARTBEAT_ACTOR_NAME
    }

    fn handle(&mut self, msg: Message, ctx: &mut Context<'_>) {
        match msg {
            Message::Bootstrap => {
                if let Some(gpio_id) = ctx.lookup_actor(GPIO_ACTOR_NAME) {
                    let _ = ctx.send(
                        gpio_id,
                        Message::GpioRequest {
                            reply_to: ctx.self_id(),
                            cmd: GpioCmd::SetMode { pin: 17, mode: PinMode::Output },
                        },
                    );
                }
            }
            Message::HeartbeatToggle { reply_to, enabled } => {
                self.enabled = enabled;
                self.tick_div = 0;
                let _ = ctx.send(
                    reply_to,
                    Message::HeartbeatAck { enabled: self.enabled, toggles: self.toggles },
                );
            }
            Message::Tick { .. } if self.enabled => {
                self.tick_div += 1;
                // Bătaie planificator la 40 Hz -> 40 de bătăi = 1,0 secundă
                if self.tick_div >= 40 {
                    self.tick_div = 0;
                    self.high = !self.high;
                    self.toggles += 1;
                    if let Some(gpio_id) = ctx.lookup_actor(GPIO_ACTOR_NAME) {
                        let level = if self.high { PinLevel::High } else { PinLevel::Low };
                        let _ = ctx.send(
                            gpio_id,
                            Message::GpioRequest {
                                reply_to: ctx.self_id(),
                                cmd: GpioCmd::Write { pin: 17, level },
                            },
                        );
                    }
                }
            }
            _ => {}
        }
    }
}
````

=== Pasul 3: Lansarea actorului la boot (#raw("crates/bsp-rpi-zero/src/main.rs") & #raw("crates/bsp-rpi3/src/main.rs"))

Exportați #raw("HeartbeatActor") în #raw("crates/services/src/lib.rs") și înregistrați-l cu #raw("Scheduler::spawn") (cu #raw("subscribe_ticks = true") pentru a primi evenimentele #raw("Message::Tick") la #raw("40 Hz")):

````rust
let heartbeat_id = scheduler.spawn(Box::new(HeartbeatActor::new()), true);
let _ = scheduler.send_from_kernel(heartbeat_id, Message::Bootstrap);
````

=== Pasul 4: Adăugarea comenzii în #raw("ShellActor") și compilarea nucleului

În #raw("crates/services/src/shell.rs"), adăugați ramura #raw("\"heartbeat\"") în #raw("execute_command") pentru a căuta #raw("ctx.lookup_actor(HEARTBEAT_ACTOR_NAME)") și a trimite #raw("Message::HeartbeatToggle"), apoi tratați #raw("Message::HeartbeatAck") în #raw("ShellActor::handle"). Recompilați și testați în QEMU:

````bash
# Verifică absența oricărei dependențe std și compilează ARMv6 (kernel.img) + AArch64 (kernel8.img)
make check-nostd
make build
make run-rpi-zero2
````

Actorul dumneavoastră apare imediat în #raw("ps") și #raw("top"), cu propriul #raw("ActorId"), contor de mesaje, adâncime a cutiei poștale (#raw("0/256")) și atribuire exactă a memoriei #emph[heap]!

#pagebreak(weak: true)
= Anexă: Referința completă a comenzilor, scurtăturilor și adreselor hardware

== A.1 Tabelul comenzilor CLI din #raw("ShellActor") (#raw("v0.1.0 „Mochi”"))

#os_table(columns: (30%, 24%, 46%), font_size: 8.1pt, header: ([Comandă și Sintaxă], [Actor Destinatar], [Descriere],),
    [#raw("help") #emph[(sau #raw("?"))]],
    [#raw("shell")],
    [Afișează lista tuturor comenzilor grupate pe categorii.],
    [#raw("echo [text...]")],
    [#raw("shell")],
    [Afișează textul în fereastra terminalului și pe UART.],
    [#raw("clear") #emph[(sau #raw("Ctrl+L"))]],
    [#raw("shell")],
    [Curăță ecranul terminalului.],
    [#raw("pwd") / #raw("cd [dir]")],
    [#raw("shell") + #raw("storage")],
    [Afișează sau schimbă directorul curent (implicit #raw("/")).],
    [#raw("ls [cale]")],
    [#raw("storage")],
    [Listează intrările FAT32 cu nume lungi VFAT, dimensiuni și dată.],
    [#raw("cat [--page|--raw] <fișier>")],
    [#raw("storage")],
    [Afișează fișiere UTF-8 (#raw("--page") paginator 20 rânduri; #emph[hex dump] automat binar).],
    [#raw("write <fișier> <text>")],
    [#raw("storage")],
    [Creează sau suprascrie un fișier FAT32 (suportă #raw("\\n"), #raw("\\t"), #raw("\\\""), #raw("\\\\")).],
    [#raw("append <fișier> <text>")],
    [#raw("storage")],
    [Adaugă o linie la sfârșitul unui fișier FAT32.],
    [#raw("cp <sursă> <dest>")],
    [#raw("storage")],
    [Copiază un fișier pe volumul FAT32.],
    [#raw("mv <sursă> <dest>")],
    [#raw("storage")],
    [Mută sau redenumește un fișier pe volumul FAT32.],
    [#raw("rm [-f] <fișier>")],
    [#raw("storage")],
    [Șterge un fișier de pe volumul FAT32.],
    [#raw("mkdir [-p] <dir>")],
    [#raw("storage")],
    [Creează un subdirector nou pe volumul FAT32.],
    [#raw("edit <fișier>")],
    [lansează #raw("edit")],
    [Deschide editorul modal #raw("KlastEdit") cu bara superioară Plan 9 Acme.],
    [#raw("klast [url|cale]")],
    [lansează #raw("klast")],
    [Deschide #raw("KlastBrowser") (#raw("https://"), #raw("http://") sau #raw(".md")/#raw(".html"); implicit #raw("/bookmarks.md")).],
    [#raw("run [--bg] <fișier.ks> [&]")],
    [lansează #raw("script")],
    [Rulează un program KlastScript #raw(".ks") (#raw("--bg") / #raw("&") în fundal).],
    [#raw("repl")],
    [lansează #raw("script")],
    [Sesiune interactivă KlastScript (#raw("ks> ") / #raw("..> "); #raw("exit") pentru ieșire).],
    [#raw("kill <actor_id>")],
    [#raw("Scheduler")],
    [Trimite #raw("TerminateActor") urgent unui actor non-sistem (#raw("7"), #raw("#7"), #raw("actor#7")).],
    [#raw("ps") #emph[(sau #raw("actors"))]],
    [#raw("telemetry")],
    [Tabelul actorilor activi (ID, nume, stare, mesaje, inbox, octeți heap).],
    [#raw("top")],
    [#raw("telemetry")+#raw("wm")+#raw("net")],
    [Panou interactiv la 2 Hz cu memoria, rețeaua, ferestrele și actorii (#raw("q") ieșire).],
    [#raw("klastfetch") #emph[(sau #raw("neofetch"))]],
    [#raw("telemetry")],
    [Insigna Mochi #raw("96×96"), arhitectura CPU, compozitorul, actorii și memoria.],
    [#raw("mem") / #raw("uptime")],
    [#raw("telemetry")],
    [Statistici detaliate #raw("FreeListAllocator") (#raw("16 MiB")) / timp funcționare #raw("1 MHz").],
    [#raw("fw [status|reload]")],
    [#raw("wifi-fw")],
    [Afișează dimensiunile și CRC-32 pentru blob-urile CYW43 #raw("/firmware/") sau le reîncarcă.],
    [#raw("gpio [status|mode|write|read|trace]")],
    [#raw("gpio")],
    [Controlează sau urmărește cei 19 pini GPIO siguri de pe Raspberry Pi.],
    [#raw("net [status|ntp]")],
    [#raw("net")],
    [Afișează starea IPv4/MAC/DNS/UTC sau sincronizează ceasul prin SNTPv4 (#raw("UDP/123")).],
    [#raw("settime [unix_epoch]")],
    [#raw("net")],
    [Afișează sau setează manual ceasul UTC #raw("KlastEpochClock").],
    [#raw("ping [telemetry|<gazdă>]")],
    [#raw("telemetry") / #raw("net")],
    [Măsoară latența IPC internă (#raw("telemetry")) sau trimite ICMPv4 Echo (#raw("<gazdă>")).],
    [#raw("fetch <http(s)://url>")],
    [#raw("net")],
    [Efectuează o cerere HTTP/1.1 GET (peste TLS 1.3 pentru #raw("https://")).],
    [#raw("wm [list|layout|focus|close|splash]")],
    [#raw("compositor")],
    [Controlează ferestrele #raw("KlastWM"), modul tiling/monocle, focusul sau ecranul Mochi.],
    [#raw("splash") / #raw("spawn demo")],
    [#raw("compositor") / #raw("demo")],
    [Afișează ecranul de boot Mochi / lansează fereastra #raw("DemoMonitorActor").]
)

== A.2 Scurtături de tastatură (#raw("KlastWM"), #raw("KlastEdit") și #raw("KlastBrowser"))

#os_table(columns: (30%, 24%, 46%), font_size: 8.1pt, header: ([Context], [Tastă / Combinație], [Funcție],),
    [#strong[Global (#raw("KlastWM"))]],
    [#raw("Ctrl+T") (#raw("0x14"))],
    [Comută între #strong[Tiling Master-Stack] (#raw("56:44")) și #strong[Monocle] (#raw("[M]")).],
    [#strong[Global (#raw("KlastWM"))]],
    [#raw("Ctrl+N") (#raw("0x0E"))],
    [Mută circular focusul tastaturii între ferestrele deschise.],
    [#strong[Shell / Script]],
    [#raw("Ctrl+C") (#raw("0x03"))],
    [Întrerupe scriptul #raw(".ks") / dialogul TUI din prim-plan sau închide #raw("top").],
    [#strong[Shell]],
    [#raw("Ctrl+U") / #raw("Ctrl+L")],
    [Șterge linia curentă (#raw("Ctrl+U")) / curăță ecranul terminalului (#raw("Ctrl+L")).],
    [#strong[#raw("KlastEdit") (Oricând)]],
    [#raw("Ctrl+S") / #raw("Ctrl+R")],
    [Salvează pe cardul FAT32 / Reîncarcă fișierul de pe cardul FAT32.],
    [#strong[#raw("KlastEdit") (Oricând)]],
    [#raw("Ctrl+E") / #raw("Ctrl+Q")],
    [Execută verbul Acme (#raw("wc"), #raw("sort"), #raw("trim"), #raw("upper"), #raw("lower"), #raw("toggle")) / Închide.],
    [#strong[#raw("KlastEdit") (Normal)]],
    [#raw("i") #raw("a") #raw("o") #raw("O") / #raw("Esc")],
    [Intră în modul #raw("INSERT") / Revine în modul #raw("NORMAL").],
    [#strong[#raw("KlastEdit") (Normal)]],
    [#raw("h j k l") #raw("0 $") #raw("gg G") #raw("x") #raw("dd")],
    [Deplasare cursor, capete linie, început/sfârșit fișier, ștergere caracter/linie.],
    [#strong[#raw("KlastEdit") (Normal)]],
    [#raw("Tab") / #raw(":w") #raw(":wq") #raw(":q!") #raw(":e!")],
    [Focalizează bara Acme #raw("[ Save | Reload | Exec | Close ]") / Comenzi fișier.],
    [#strong[#raw("KlastBrowser")]],
    [#raw("j")/#raw("k"), #raw("Space")/#raw("u"), #raw("gg")/#raw("G")],
    [Derulare 2 rânduri, pagină jos/sus, salt la început/sfârșit.],
    [#strong[#raw("KlastBrowser")]],
    [#raw("g <nr> Enter") / #raw("o <țintă>")],
    [Urmează legătura #raw("[nr]") / Deschide un URL sau fișier #raw(".md") local.],
    [#strong[#raw("KlastBrowser")]],
    [#raw("b") / #raw("r") / #raw("s") / #raw("q")],
    [Înapoi în istoric / Reîncărcare / Salvare Markdown în #raw("/bookmarks/<slug>.md") / Ieșire.]
)

== A.3 Schemele fișierelor de configurare (Rădăcina #raw("FAT32"))

=== #raw("config.txt") pentru Raspberry Pi

````ini
enable_uart=1
core_freq=250
hdmi_force_hotplug=1
hdmi_group=2
hdmi_mode=16
framebuffer_width=1024
framebuffer_height=768
framebuffer_depth=32
````

=== Structura directorului #raw("/firmware/") (Încărcat de #raw("WifiBootstrapActor"))

- #raw("/firmware/brcmfmac43430-sdio.bin") și #raw("/firmware/brcmfmac43430-sdio.txt") — Raspberry Pi Zero W (#raw("CYW43430")).
- #raw("/firmware/brcmfmac43436-sdio.bin") și #raw("/firmware/brcmfmac43436-sdio.txt") — Raspberry Pi Zero 2 W (#raw("CYW43436")).

=== #raw("/wifi.conf") și #raw("/mail.conf") (Serviciile Wi-Fi și E-mail — Milestone 7)

````ini
# /wifi.conf
ssid = "NumeRetea"
psk  = "ParolaWPA2"
country = "RO"
dhcp = true

# /mail.conf
real_name = "Nume Utilizator"
address   = "utilizator@exemplu.ro"
imap_host = "imap.exemplu.ro"
imap_port = 993
smtp_host = "smtp.exemplu.ro"
smtp_port = 465
username  = "utilizator@exemplu.ro"
password  = "token-aplicatie"
````

== A.4 Harta memoriei fizice și a registrelor MMIO BCM283x

#os_table(columns: (26%, 22%, 22%, 30%), font_size: 7.3pt, header: ([Regiune / Periferic], [ARMv6 (#raw("BCM2835") Pi Zero W)], [AArch64 (#raw("BCM2837") Pi Zero 2 W / 3B+)], [Detalii și Registre Principale],),
    [#strong[Intrare Kernel (#raw("__image_start"))]],
    [#raw("0x0000_8000") (#raw("32 KiB"))],
    [#raw("0x0008_0000") (#raw("512 KiB"))],
    [Secțiunea #raw(".text.boot") (#raw("kernel.img") vs #raw("kernel8.img"))],
    [#strong[Stivă de Boot (#raw(".stack"))]],
    [#raw("128 KiB") (aliniată #raw("16 B"))],
    [#raw("128 KiB") (aliniată #raw("16 B"))],
    [Se termină la #raw("__stack_top") sub #raw("__heap_start")],
    [#strong[#raw("KERNEL_HEAP") (#raw("FreeListAllocator"))]],
    [#raw("__heap_start") + #raw("16 MiB")],
    [#raw("__heap_start") + #raw("16 MiB")],
    [Listă liberă cu coalescență și atribuire per actor],
    [#strong[Mască Bus-la-Fizic VideoCore IV]],
    [#raw("& 0x3FFF_FFFF")],
    [#raw("& 0x3FFF_FFFF")],
    [Convertește adresa bus a framebuffer-ului la adresă ARM],
    [#strong[#raw("PERIPHERAL_BASE")]],
    [#strong[#raw("0x2000_0000")]],
    [#strong[#raw("0x3F00_0000")]],
    [Constantă generică #raw("BASE") în #raw("klastos-bcm283x")],
    [#strong[System Timer (#raw("1 MHz"))]],
    [#raw("0x2000_3000")],
    [#raw("0x3F00_3000")],
    [#raw("CLO=+0x04"), #raw("CHI=+0x08") (#raw("ClockSource"))],
    [#strong[VideoCore Mailbox]],
    [#raw("0x2000_B880")],
    [#raw("0x3F00_B880")],
    [#raw("READ=+0x00"), #raw("STATUS=+0x18"), #raw("WRITE=+0x20"), Canalul #raw("8")],
    [#strong[RNG Hardware (#raw("HRNG"))]],
    [#raw("0x2010_4000")],
    [#raw("0x3F10_4000")],
    [#raw("CTRL=+0x00"), #raw("STATUS=+0x04"), #raw("DATA=+0x08") + ChaCha20],
    [#strong[Controler GPIO (#raw("54") linii)]],
    [#raw("0x2020_0000")],
    [#raw("0x3F20_0000")],
    [#raw("GPFSEL0..5=+0x00..14"), #raw("GPSET0=+0x1C"), #raw("GPCLR0=+0x28"), #raw("GPLEV0=+0x34")],
    [#strong[PL011 #raw("UART0") (Consolă)]],
    [#raw("0x2020_1000")],
    [#raw("0x3F20_1000")],
    [#raw("115200 8N1") (#raw("IBRD=26"), #raw("FBRD=3") \@ #raw("48 MHz")), GPIO 14/15 #raw("ALT0")],
    [#strong[Auxiliary / #raw("MiniUart") (#raw("UART1"))]],
    [#raw("0x2021_5000")],
    [#raw("0x3F21_5000")],
    [#raw("AUX_ENABLES=+0x04"), #raw("MU_IO=+0x40"); transport RFC 1055 #raw("SlipNetDevice")],
    [#strong[Arasan #raw("EMMC") / SDHCI]],
    [#raw("0x2030_0000")],
    [#raw("0x3F30_0000")],
    [#raw("BLKSIZECNT=+0x04"), #raw("CMDTM=+0x0C"), #raw("DATA=+0x20") (#raw("StorageActor") FAT32)]
)


// ============================================================================
// BLURB 5x8 SIGNATURE PADDING (ENSURE TOTAL PAGE COUNT IS DIVISIBLE BY 6)
// ============================================================================
#metadata("end-of-content") <end-of-content>
#context {
  let cur_pg = locate(<end-of-content>).page()
  let rem = calc.rem(cur_pg, 6)
  if rem != 0 {
    let needed = 6 - rem
    for _ in range(needed) {
      notes_grid_page()
    }
  }
}
