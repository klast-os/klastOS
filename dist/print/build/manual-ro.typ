// Auto-generated Blurb 5x8 in (127 x 203.2 mm) Print-Ready Typst Book Manuscript
// Edition: RO

#let body_font = sys.inputs.at("body_font", default: "Helvetica Neue")
#let emoji_font = sys.inputs.at("emoji_font", default: "Apple Color Emoji")
#let use_native_emoji = sys.inputs.at("has_emoji", default: "1") == "1"
#let book_title_str = "Descoperă Programarea cu KlastScript și Mochi"

#set document(
  title: "Descoperă Programarea cu KlastScript și Mochi",
  author: "KlastOS Project Contributors",
)

#set text(
  font: if use_native_emoji { (body_font, emoji_font) } else { body_font },
  size: 10.5pt,
  fill: luma(14),
  lang: "ro",
  hyphenate: true,
)

#set par(
  leading: 0.56em,
  spacing: 1.0em,
  justify: true,
)

#set list(indent: 3mm, body-indent: 2mm, marker: ([#text(fill: luma(40))[•]], [#text(fill: luma(80))[◦]]))
#set enum(indent: 3mm, body-indent: 2mm)

// State tracking whether we have entered the main chapters (enables running headers/footers)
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
    // Suppress running header on pages where a new Level-1 Chapter opens
    let chap_here = query(selector(heading.where(level: 1))).any(h => h.location().page() == pg)
    if chap_here {
      return
    }
    let prev_chaps = query(selector(heading.where(level: 1)).before(here()))
    let cur_chap = if prev_chaps.len() > 0 { prev_chaps.last().body } else { [] }

    set text(size: 7.8pt, fill: luma(95))
    if calc.even(pg) {
      grid(
        columns: (1fr,),
        align(left)[#emph(book_title_str)],
      )
    } else {
      grid(
        columns: (1fr,),
        align(right)[#strong(cur_chap)],
      )
    }
    v(-2.2mm)
    line(length: 100%, stroke: 0.35pt + luma(195))
  },
  footer: context {
    let pg = here().page()
    if pg <= 2 {
      return
    }
    set text(size: 8.5pt, fill: luma(70), weight: "medium")
    if calc.even(pg) {
      align(left)[#pg]
    } else {
      align(right)[#pg]
    }
  },
)

// Custom KlastScript syntax highlighting for `.ks` raw blocks
#show raw: set text(font: "DejaVu Sans Mono", size: 8.8pt)

#show raw.where(lang: "ks"): set raw(
  syntaxes: "klastscript.sublime-syntax",
  theme: "klast_print.tmTheme",
)

#show raw.where(block: false): box.with(
  fill: luma(242),
  stroke: 0.35pt + luma(205),
  inset: (x: 1.2mm, y: 0.2mm),
  outset: (y: 0.7mm),
  radius: 1.8pt,
)

#show raw.where(block: true): it => {
  if it.lang == "diagram" {
    return it
  }
  set par(justify: false, leading: 0.46em)
  block(
    width: 100%,
    fill: luma(247),
    stroke: (left: 2.2pt + rgb("#2F7D80"), top: 0.45pt + luma(185), right: 0.45pt + luma(185), bottom: 0.45pt + luma(185)),
    radius: (right: 2.5pt, left: 0.8pt),
    inset: (x: 3mm, y: 2.6mm),
    breakable: true,
    [#set text(font: "DejaVu Sans Mono", size: 8.6pt, fill: luma(16)); #it],
  )
}

#let ascii_diagram(content_str) = {
  set par(justify: false, leading: 0.36em)
  block(
    width: 100%,
    fill: rgb("#FBF7EE"),
    stroke: 0.6pt + rgb("#D9B88C"),
    radius: 3pt,
    inset: (x: 2.2mm, y: 2.4mm),
    above: 3mm,
    below: 3.4mm,
    breakable: false,
  )[
    #show raw: set text(font: "DejaVu Sans Mono", size: 5.3pt, fill: rgb("#231C18"))
    #raw(content_str, block: true, lang: "diagram")
  ]
}

// Heading hierarchy (never hyphenate display titles or TOC entries)
#show heading: set text(hyphenate: false)
#show outline.entry: set text(hyphenate: false)

// Every Chapter (Level 1) explicitly starts at the very top of a fresh page!
#show heading.where(level: 1): it => {
  pagebreak(weak: true)
  set par(justify: false)
  block(width: 100%, breakable: false, above: 0mm, below: 4.5mm)[
    #text(size: 15.5pt, weight: "bold", fill: rgb("#231C18"))[#it.body]
    #v(1.8mm)
    #line(length: 100%, stroke: 1.4pt + rgb("#D8654F"))
  ]
}

#show heading.where(level: 2): it => {
  set par(justify: false)
  block(breakable: false, above: 5.5mm, below: 2.6mm)[
    #text(size: 12pt, weight: "bold", fill: luma(20))[#it.body]
  ]
}

#show heading.where(level: 3): it => {
  set par(justify: false)
  block(breakable: false, above: 4.2mm, below: 2mm)[
    #text(size: 10.6pt, weight: "bold", fill: luma(30))[#it.body]
  ]
}

// Helper macros for Part Banners, Figures, Tables, and Callout Boxes
#let part_banner(label_str) = {
  block(
    width: 100%,
    fill: rgb("#FDF3DF"),
    stroke: 0.8pt + rgb("#D99B38"),
    radius: 4pt,
    inset: (x: 3.5mm, y: 2.4mm),
    above: 0mm,
    below: 3.8mm,
    breakable: false,
  )[
    #align(center)[#text(size: 8.8pt, weight: "bold", tracking: 0.4pt, fill: rgb("#6B370A"))[#upper(label_str)]]
  ]
}

#let book_figure(path, width: 95%, caption_body) = {
  block(width: 100%, breakable: false, above: 3.5mm, below: 4mm)[
    #align(center)[
      #box(stroke: 0.5pt + rgb("#D2C4AE"), radius: 3pt, clip: true, inset: 1mm, fill: white)[
        #image(path, width: width)
      ]
      #v(1.4mm)
      #set par(justify: false, leading: 0.45em)
      #text(size: 8.5pt, style: "italic", fill: luma(65))[#caption_body]
    ]
  ]
}

// Distinct, Eye-Catching Callout Box 1: 💡 Did You Know? / 💡 Știați că? (Warm Amber & Honey Cream)
#let did_you_know_box(badge_str, topic_body, body) = {
  let icon_el = if use_native_emoji {
    text(font: (emoji_font, body_font), size: 9.2pt)[💡]
  } else {
    box(baseline: 15%, circle(radius: 3.2pt, fill: rgb("#E5A446"), stroke: 0.5pt + rgb("#8A450D")))
  }
  block(
    width: 100%,
    fill: rgb("#FDF6E7"),
    stroke: (
      left: 3.2pt + rgb("#D97724"),
      top: 0.65pt + rgb("#E6BE86"),
      right: 0.65pt + rgb("#E6BE86"),
      bottom: 0.65pt + rgb("#E6BE86"),
    ),
    radius: 4.5pt,
    inset: (x: 3.4mm, y: 2.8mm),
    above: 3.6mm,
    below: 3.8mm,
    breakable: false,
  )[
    #set par(justify: false)
    #box(
      fill: rgb("#FCE3B4"),
      stroke: 0.6pt + rgb("#D97724"),
      radius: 10pt,
      inset: (x: 2.5mm, y: 0.9mm),
    )[
      #icon_el #h(0.8mm) #text(size: 8.6pt, weight: "bold", fill: rgb("#783607"))[#badge_str]
    ]
    #if topic_body != [] {
      h(1.6mm)
      text(size: 9.1pt, weight: "bold", fill: rgb("#632E08"))[#topic_body]
    }
    #v(1.4mm)
    #set par(justify: true, leading: 0.5em)
    #set text(size: 9.4pt, fill: rgb("#2B2118"))
    #body
  ]
}

// Distinct, Eye-Catching Callout Box 2: 🛟 Safety Net / 🛟 Plasă de siguranță (Calm Teal & Soft Seafoam)
#let safety_net_box(badge_str, topic_body, body) = {
  let icon_el = if use_native_emoji {
    text(font: (emoji_font, body_font), size: 9.2pt)[🛟]
  } else {
    box(baseline: 15%, circle(radius: 3.2pt, fill: rgb("#D8654F"), stroke: 0.6pt + rgb("#1F7A7E")))
  }
  block(
    width: 100%,
    fill: rgb("#ECF7F7"),
    stroke: (
      left: 3.2pt + rgb("#1F7A7E"),
      top: 0.65pt + rgb("#8AC3C5"),
      right: 0.65pt + rgb("#8AC3C5"),
      bottom: 0.65pt + rgb("#8AC3C5"),
    ),
    radius: 4.5pt,
    inset: (x: 3.4mm, y: 2.8mm),
    above: 3.6mm,
    below: 3.8mm,
    breakable: false,
  )[
    #set par(justify: false)
    #box(
      fill: rgb("#CFECEC"),
      stroke: 0.6pt + rgb("#1F7A7E"),
      radius: 10pt,
      inset: (x: 2.5mm, y: 0.9mm),
    )[
      #icon_el #h(0.8mm) #text(size: 8.6pt, weight: "bold", fill: rgb("#0E4A4D"))[#badge_str]
    ]
    #if topic_body != [] {
      h(1.6mm)
      text(size: 9.1pt, weight: "bold", fill: rgb("#114B4E"))[#topic_body]
    }
    #v(1.4mm)
    #set par(justify: true, leading: 0.5em)
    #set text(size: 9.4pt, fill: rgb("#182829"))
    #body
  ]
}

#let challenge_heading(title_str) = {
  block(
    width: 100%,
    fill: rgb("#2F7D80"),
    radius: 3pt,
    inset: (x: 3.2mm, y: 2mm),
    above: 4.5mm,
    below: 2.5mm,
    breakable: false,
  )[
    #text(size: 9.8pt, weight: "bold", fill: rgb("#FFFDF8"))[★ #title_str]
  ]
}

#let hint_heading(title_str) = {
  block(breakable: false, above: 2.8mm, below: 1.5mm)[
    #text(size: 9.3pt, weight: "bold", style: "italic", fill: luma(55))[▸ #title_str]
  ]
}

#let book_table(columns: (), header: (), ..cells) = {
  set text(size: 8.4pt)
  show raw: set text(font: "DejaVu Sans Mono", size: 7.7pt)
  set par(justify: false, leading: 0.42em)
  block(width: 100%, above: 3mm, below: 3.8mm, breakable: true)[
    #table(
      columns: columns,
      inset: (x: 2.1mm, y: 1.7mm),
      stroke: 0.4pt + luma(175),
      fill: (_, row) => if row == 0 { luma(232) } else if calc.odd(row) { white } else { luma(249) },
      table.header(..header.map(h => strong(h))),
      ..cells,
    )
  ]
}

#let sketchpad_page() = {
  pagebreak()
  set par(justify: false)
  block(width: 100%)[
    #text(size: 10.5pt, weight: "bold", fill: luma(35))[Jurnalul Exploratorului și Rețea de Coordonate]
    #v(0.8mm)
    #text(size: 8.3pt, style: "italic", fill: luma(85))[Folosește această rețea punctată pentru a schița algoritmi, variabile și figuri în planul (X, Y)!]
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
// PAGE 1 (RECTO): TITLE PAGE
// ============================================================================
#block(width: 100%, height: 100%)[
  #set par(justify: false)
  #set text(hyphenate: false)
  #align(center)[
    #v(4mm)
    #text(size: 6.1pt, weight: "bold", tracking: 0.65pt, fill: rgb("#2F7D80"))[PENTRU TINERI EXPLORATORI (9–14 ANI) • EDIȚIA RASPBERRY PI]
    #v(3mm)
    #line(length: 44mm, stroke: 0.9pt + rgb("#E5A446"))
    #v(5mm)
    #text(size: 19pt, weight: "bold", fill: rgb("#231C18"))[Descoperă Programarea cu KlastScript și Mochi]
    #v(3.5mm)
    #text(size: 10.5pt, style: "italic", fill: rgb("#5C4A3E"))[Ghid practic de algoritmi, geometrie și programare creativă pe KlastOS]
    #v(8mm)
    #image("../assets/klastos_logo_300dpi.png", width: 54mm)
    #v(1fr)
    #box(
      stroke: 0.9pt + rgb("#D8654F"),
      radius: 12pt,
      inset: (x: 4.5mm, y: 1.8mm),
      fill: rgb("#FDF3DF"),
    )[
      #text(size: 8.5pt, weight: "bold", tracking: 0.5pt, fill: rgb("#7C311F"))[KlastOS Educational Edition]
    ]
    #v(2mm)
  ]
]

// ============================================================================
// PAGE 2 (VERSO): FORMAL COLOPHON & DUAL LICENSING (CC BY-SA 4.0 + GNU GPLv3)
// ============================================================================
#pagebreak()
#block(width: 100%, height: 100%)[
  #set par(justify: false, leading: 0.46em, spacing: 0.75em)
  #v(1fr)
  
#text(size: 11.5pt, weight: "bold")[Descoperă Programarea cu KlastScript și Mochi] \
#text(size: 9pt, style: "italic", fill: luma(60))[Ghid practic de algoritmi, geometrie și programare creativă pe KlastOS]

#v(2.5mm)
#text(size: 8.3pt)[
  *Prima ediție tipărită* — Seria Educațională KlastOS v0.1 „Mochi” \
  *Format tipar:* Blurb Trade Book 5 × 8 in (127 × 203.2 mm), Ediție Ilustrată 300 DPI \
  *Publicat de:* Contribuitorii Proiectului Open-Source KlastOS
]

#v(3mm)
#line(length: 100%, stroke: 0.5pt + luma(150))
#v(2.5mm)

#text(size: 9pt, weight: "bold")[Licențiere Deschisă Dublă — Creat pentru a fi Distribuit, Tipărit și Remixat]

#v(1.5mm)
#block(fill: luma(245), stroke: 0.5pt + luma(170), radius: 3pt, inset: 3mm, width: 100%)[
  #text(size: 8.3pt)[
    *1. Textul Cărții, Diagramele și Ilustrațiile — CC BY-SA 4.0* \
    © 2026 Contribuitorii Proiectului KlastOS. Cu excepția cazurilor menționate explicit, întregul text educațional, diagramele și ilustrațiile cu Mochi din acest volum sunt distribuite sub licența *Creative Commons Atribuire–Distribuire în Condiții Identice 4.0 Internațional (`CC BY-SA 4.0`)*: \
    #link("https://creativecommons.org/licenses/by-sa/4.0/")[#raw("https://creativecommons.org/licenses/by-sa/4.0/")] \
    Licența `CC BY-SA 4.0` a fost aleasă special pentru compatibilitatea sa oficială cu `GNU GPLv3`.
  ]
]

#v(1.8mm)
#block(fill: luma(245), stroke: 0.5pt + luma(170), radius: 3pt, inset: 3mm, width: 100%)[
  #text(size: 8.3pt)[
    *2. Codul Sursă, Programele KlastScript și KlastOS — GNU GPLv3* \
    © 2026 Contribuitorii Proiectului KlastOS. Toate programele exemplu *KlastScript* (`.ks`) tipărite în această carte, sistemul de operare *KlastOS* și resursele software ale mascotei oficiale *Mochi* sunt software liber, licențiat sub *GNU General Public License v3.0 sau orice versiune ulterioară (`GNU GPLv3`)*: \
    #link("https://www.gnu.org/licenses/gpl-3.0.html")[#raw("https://www.gnu.org/licenses/gpl-3.0.html")]
  ]
]

#v(2.2mm)
#text(size: 8.1pt, fill: luma(35))[
  *Libertățile tale ca cititor, profesor sau elev:* Ești încurajat cu căldură să copiezi, să tipărești fișe pentru clasă sau cercuri de informatică, să traduci, să adaptezi și să remixezi atât acest manual, cât și toate programele `.ks` din el, cu condiția menționării *Proiectului KlastOS și a mascotei Mochi* și a păstrării acelorași licențe libere (`CC BY-SA 4.0` pentru text/ilustrații și `GNU GPLv3+` pentru cod).

  #v(1.5mm)
  *Mărci comerciale:* Raspberry Pi este marcă înregistrată a Raspberry Pi Ltd. ZX Spectrum, Commodore 64 și HC-85/HC-90 sunt menționate exclusiv în scop istoric și educațional.
]

]

// ============================================================================
// PAGE 3+: AUTOMATIC TABLE OF CONTENTS
// ============================================================================
#pagebreak()
#block(width: 100%)[
  #set par(justify: false)
  #text(size: 15pt, weight: "bold")[Cuprins]
  #v(1.5mm)
  #line(length: 100%, stroke: 1.1pt + luma(25))
  #v(3mm)
  #set text(size: 9.3pt)
  #outline(
    title: none,
    indent: 4mm,
    depth: 2,
  )
]

// ============================================================================
// MAIN BOOK CHAPTERS (START ON FRESH PAGE WITH RUNNING HEADERS ENABLED)
// ============================================================================
#pagebreak()
#in_main_body.update(true)

#pagebreak(weak: true)
#part_banner("Partea 1: Povești, Pionieri, Spațiul de Lucru și Primele Tale Programe")

== Bun venit, exploratorule!

Salutare! Eu sunt #strong[Mochi] și locuiesc chiar în interiorul plăcuței tale Raspberry Pi.

Te-ai întrebat vreodată cum știe un joc video când sare personajul tău, cum urmăresc roboții o linie pe podea sau cum trimit telefoanele mesaje dintr-un colț al lumii în celălalt? Nu este magie la mijloc — fiecare mașinărie urmează instrucțiuni scrise de oameni curioși, exact ca tine.

În această carte nu vei fi doar un #emph[utilizator] al calculatorului. Vei sta de vorbă direct cu #strong[KlastOS], vei învăța să navighezi rapid între ferestre și fișiere din tastatură și vei scrie propriile tale programe în #strong[KlastScript]! Nu ai nevoie de nicio experiență anterioară — doar de curiozitate și o tastatură.

#pagebreak(weak: true)
= Capitolul 1: Cum au învățat oamenii mașinile să gândească

#book_figure("../assets/ch1_history_pioneers.png", width: 96%)[De la roți dințate din alamă și cartele perforate până la Mochi și Raspberry Pi-ul tău]

== 1.1 Ce este un algoritm?

Iată un secret care surprinde aproape pe toată lumea la început: #strong[calculatoarele nu sunt deștepte de la sine.]

Un calculator nu poate ghici la ce te gândești și nu improvizează niciodată. În schimb, are două superputeri:

+ Urmează instrucțiunile #strong[incredibil de repede] (milioane de pași în fiecare secundă!).
+ Nu obosește și nu se plictisește niciodată.

Ca să convingem un calculator să ne ajute, îi oferim un #strong[algoritm]. Deși sună misterios, cuvântul înseamnă ceva ce folosești deja în fiecare zi: #strong[o listă clară de pași, puși în ordine, pentru a rezolva o problemă sau a duce o sarcină la bun sfârșit.]

#did_you_know_box("Știați că?", [De unde provine cuvântul „Algoritm”])[Acum mai bine de 1.200 de ani, la Bagdad, a trăit un matematician strălucit pe nume #strong[Al-Khwarizmi], care a scris reguli limpezi, pas cu pas, pentru rezolvarea calculelor pe hârtie. Când cărțile sale au ajuns în Europa și au fost traduse în limba latină, numele lui a fost transcris #emph[Algoritmi] — de unde provine cuvântul modern #strong[algoritm]!]

Gândește-te la trei algoritmi din viața de zi cu zi pe care îi știi deja:

- #strong[O rețetă de clătite:]
  + Sparge 2 ouă într-un bol.
  + Adaugă lapte și făină, apoi amestecă bine.
  + Încinge tigaia și toarnă un polonic de aluat.
  + Așteaptă să apară bule mici, apoi întoarce clătita!   #emph[(Ce s-ar întâmpla dacă ai inversa pașii și ai încerca să întorci clătita înainte să torni aluatul în tigaie? Un mic dezastru în bucătărie! Ordinea pașilor contează enorm.)]
- #strong[Legatul șireturilor:] Degetele tale o fac aproape automat. Dar încearcă să îi explici la telefon unui roboțel simpatic, încălțat pentru prima oară în teniși: #emph[„Încrucișează șiretul stâng peste cel drept, trece-l pe dedesubt, strânge ușor, formează o buclă...”] Fiecare mișcare este un pas!
- #strong[Indicații pe o hartă a comorilor:] #emph[„Pornește de la stejarul bătrân. Mergi 12 pași spre nord. Cotește la dreapta lângă piatra rotundă.”] Pașii clari duc direct la comoară; pașii neclari te rătăcesc.

Când scriem un algoritm într-o limbă pe care calculatorul o înțelege — cum este #strong[KlastScript] — acel algoritm devine un #strong[program] (sau #strong[cod]).

#safety_net_box("Plasă de siguranță", [Testul lui Mochi cu pâinea prăjită])[Dacă îi spui unui om #emph[„Pune unt pe pâinea prăjită”], va lua automat un cuțit și va întinde untul. Dacă îi spui unui robot #emph[„Pune unt pe pâinea prăjită”], s-ar putea să așeze tot pachetul de unt, cu tot cu ambalaj, peste felie! Dacă un program face vreodată ceva neașteptat, nu te speria — nu ai stricat nimic, doar că mașina a urmat instrucțiunile cuvânt cu cuvânt. Secretul este să împarți ideile mari în pași mici și limpezi!]

== 1.2 Pionierii care au imaginat calculatoarele moderne

Calculatoarele nu au apărut peste noapte. Ele au prins viață de-a lungul a două secole, datorită unor inventatori și matematicieni cu o imaginație extraordinară:

=== Ada Lovelace (1815–1852) — Prima programatoare din istorie

În anii 1830 — cu mult înainte ca locuințele să aibă lumină electrică! — inventatorul britanic #strong[Charles Babbage] a proiectat o mașinărie uimitoare din mii de roți dințate de alamă, pusă în mișcare cu abur, numită #strong[Mașina Analitică] (#emph[Analytical Engine]). Inspirată de războaiele de țesut mecanice care foloseau #strong[cartele perforate] (cartonașe cu găuri) pentru a țese modele pe mătase, mașina lui Babbage urma să își citească instrucțiunile tot de pe cartele.

Prietena lui, strălucita tânără matematiciană #strong[Ada Lovelace], a studiat planurile și a observat ceva extraordinar. În 1843, ea a scris un tabel complet de instrucțiuni pas cu pas pentru această mașinărie — #strong[primul program de calculator din istoria omenirii], cu aproape o sută de ani înainte să fie construit primul calculator electronic! Mai mult, Ada a prezis că, dacă numerele pot reprezenta note muzicale sau litere, asemenea mașini vor putea într-o zi să compună muzică și să creeze imagini, nu doar să facă adunări.

=== Alan Turing (1912–1954) — Mașina Universală

Mult timp, mașinăriile știau să facă #strong[un singur] lucru: o cutiuță muzicală cânta o melodie, o mașină de calcul aduna numere, iar o mașină de scris bătea litere.

În 1936, tânărul matematician #strong[Alan Turing] (pe atunci în vârstă de doar 24 de ani) a pus o întrebare îndrăzneață: #emph[Am putea construi O SINGURĂ mașină care să poată imita ORICE altă mașină?] Pe hârtie, el și-a imaginat un dispozitiv simplu care citește și scrie simboluri pe o bandă lungă de hârtie, urmând un set de reguli. A demonstrat că această #strong[Mașină Universală] poate rezolva #emph[orice] problemă calculabilă — trebuie doar să schimbi instrucțiunile de pe bandă! Orice laptop, telefon sau Raspberry Pi din zilele noastre este o mașină universală Turing în miniatură: schimbi programul, iar același cip se transformă dintr-o tablă de șah într-un atelier de desen sau un browser.

=== Grace Hopper (1906–1992) — Primul compilator și primul „Bug”

Primele calculatoare electronice din anii 1940 ocupau camere întregi, zumzăiau din mii de tuburi și trebuiau programate prin șiruri obositoare de coduri numerice și comutatoare.

Informaticiana și contraamiralul #strong[Grace Hopper] a avut o idee revoluționară: #emph[De ce să obligăm oamenii să vorbească în coduri de numere, când însuși calculatorul ar putea traduce cuvinte obișnuite în instrucțiuni pentru mașină?] Deși mulți i-au spus că „un calculator știe doar aritmetică”, în 1952 ea a creat #strong[primul compilator] — un program-traducător care transformă cuvinte ușor de citit (#raw("print"), #raw("if"), #raw("repeat")) în cod înțeles de procesor. Orice limbaj prietenos de azi, inclusiv #strong[KlastScript], calcă pe urmele deschise de Grace Hopper!

#did_you_know_box("Știați că?", [Molia adevărată care a dat numele de „Bug”!])[Pe #strong[9 septembrie 1947], când uriașul calculator #strong[Harvard Mark II] a început să dea răspunsuri greșite, echipa lui Grace Hopper a verificat comutatoarele mecanice și a descoperit o #strong[molie adevărată] prinsă în Releul nr. 70! Inginerii au lipit-o cu grijă în jurnalul de bord cu notița: #emph[„Primul caz real în care a fost găsită o gâză (bug)”] — pagină păstrată și azi la Muzeul Smithsonian! De atunci, orice eroare dintr-un program se numește #strong[bug], iar repararea ei se numește #strong[debugging] (#emph[depanare]).]

== 1.3 Primele calculatoare de acasă: Pornirea direct în cod!

Până spre sfârșitul anilor 1970, calculatoarele existau doar în universități, agenții spațiale și fabrici mari. Apoi a început o revoluție minunată: #strong[microcalculatoarele de acasă], suficient de mici încât să încapă pe biroul din cameră și să se conecteze direct la televizorul familiei!

În anii 1980 și începutul anilor 1990, milioane de copii au descoperit programarea pe mașini legendare:

- #strong[ZX Spectrum] — un mic calculator negru, celebru pentru tastele sale moi din cauciuc și dunga diagonală în culorile curcubeului.
- #strong[Commodore 64] — o tastatură bej mai solidă, renumită pentru jocurile și muzica ei electronică.
- #strong[Familia românească HC (#raw("HC-85"), #raw("HC-90"), #raw("HC-91"), #raw("HC-2000"))] — construită la București (la ICE Felix), compatibilă cu ZX Spectrum! Copiii din România încărcau jocuri și propriile programe de pe #strong[casete audio] obișnuite, ascultând fluierăturile și cârâitul benzii magnetice în timp ce dungi colorate dansau pe marginea ecranului!

Ce le făcea atât de fermecătoare? #strong[În clipa în care apăsai butonul de pornire, intrau direct într-un limbaj de programare.] Nu existau reclame, zeci de meniuri ascunse sau aplicații care să îți distragă atenția — doar un cursor clipitor care te invita #emph[pe tine] să scrii o comandă, să desenezi un cerc sau să inventezi un joc.

#strong[KlastOS] a fost creat exact în acest spirit! Când Raspberry Pi-ul tău pornește KlastOS, nimic nu îți ascunde cum funcționează mașina. În doar două secunde, #strong[Mochi] îți dă cheile către ecran, tastatură și chiar către pinii electronici reali de pe plăcuță.

#pagebreak(weak: true)
= Capitolul 2: Faceți cunoștință cu Mochi și KlastOS

== 2.1 Ce se întâmplă când pornești Raspberry Pi-ul?

#book_figure("../assets/boot_splash.png", width: 78%)[Mochi întâmpinându-te pe ecranul nativ de pornire KlastOS]

În clipa în care conectezi alimentarea la Raspberry Pi, are loc o reacție în lanț ultra-rapidă, care durează mai puțin de două secunde:

+ #strong[Trezirea creierului electronic:] Curentul ajunge la procesorul ARM din mijlocul plăcuței verzi. Acesta verifică imediat cardul microSD și încarcă #strong[KlastOS] (#raw("kernel8.img") sau #raw("kernel.img")) direct în memorie.
+ #strong[Mochi aprinde ecranul:] KlastOS comunică cu cipul grafic, pornește monitorul și îl afișează pe #strong[Mochi pe ecranul de pornire], în timp ce pregătește spațiul de lucru.
+ #strong[Adunarea echipei de Actori:] În loc să fie un singur bloc uriaș și încâlcit de cod, KlastOS funcționează ca o #strong[echipă prietenoasă de specialiști numiți Actori] (#emph[Actors]).

Imaginează-ți o bucătărie aglomerată: dacă un singur bucătar încearcă să taie legume, să coacă pâine, să răspundă la telefon și să spele vase în același timp, o singură clătită arsă blochează tot restaurantul! În schimb, KlastOS are #strong[Actori] dedicați, fiecare cu propria lui #strong[cutie poștală]:

- #strong[#raw("StorageActor")] — bibliotecarul care citește și salvează fișierele tale #raw(".ks") pe cardul SD.
- #strong[#raw("CompositorActor") (#raw("KlastWM"))] — artistul care aranjează ordonat ferestrele una lângă alta pe ecran.
- #strong[#raw("ShellActor")] — pupitrul tău de comandă (#raw("klastos>")), atent la ce scrii la tastatură.
- #strong[#raw("GpioActor")] — paznicul grijuliu al pinilor metalici de pe Raspberry Pi.
- #strong[#raw("ScriptActor")] — alergătorul plin de energie lansat de fiecare dată când #emph[tu] pornești un program #strong[KlastScript]!

#safety_net_box("Plasă de siguranță", [Nu poți bloca niciodată KlastOS!])[Fiindcă Actorii din KlastOS comunică ordonat prin cutii poștale și își împart timpul politicos, chiar dacă scrii din greșeală o buclă care nu se mai termină, #strong[Raspberry Pi-ul tău nu îngheață niciodată!] Poți apăsa oricând #strong[#raw("Ctrl+C")] ca să oprești instantaneu programul și să revii la #raw("klastos>").]

== 2.2 Explorarea terminalului și editorul #raw("KlastEdit")

#book_figure("../assets/desktop_tiling.png", width: 96%)[KlastOS aranjând terminalul, editorul KlastEdit și documentația unul lângă altul]

După ce KlastOS termină pornirea, vei vedea fereastra #strong[Terminalului] cu un indicator (#emph[prompt]) care arată așa:

#raw("klastos> ")

Acest indicator este modul prin care KlastOS îți spune: #emph[„Te ascult! Ce vrei să facem astăzi?”] Încearcă să tastezi oricare dintre comenzile de mai jos și apasă tasta #strong[#raw("Enter")]:

#book_table(columns: (38%, 62%), header: ([Comandă], [Ce face],),
    [#raw("help")],
    [Afișează lista tuturor comenzilor disponibile în terminal.],
    [#raw("klastfetch")],
    [Afișează insigna cu Mochi împreună cu memoria, timpul de funcționare și procesorul!],
    [#raw("ls")],
    [Arată fișierele din dosarul curent (#raw("ls /examples/ro") arată exemplele în limba română deja instalate!).],
    [#raw("edit salut.ks")],
    [Deschide fișierul #raw("salut.ks") în #strong[#raw("KlastEdit")], editorul tău de cod integrat.],
    [#raw("run salut.ks")],
    [Rulează (execută) programul tău KlastScript!],
    [#raw("repl")],
    [Deschide modul interactiv rapid KlastScript (#raw("ks> ")). Scrie #raw("exit") pentru a ieși.]
)

== 2.3 Cum creezi și rulezi primul tău fișier #raw(".ks")

=== Pas cu pas în #raw("KlastEdit")

Fiecare program KlastScript locuiește într-un fișier text cu terminația #strong[#raw(".ks")] (prescurtare de la #strong[K]last#strong[S]cript). Hai să creăm unul chiar acum, în #strong[4 pași simpli]:

+ #strong[Deschide editorul:] La #raw("klastos>"), scrie:
  ````txt
  edit salut.ks
  ```` și apasă #strong[#raw("Enter")]. Se va deschide fereastra #raw("KlastEdit")!
+ #strong[Treci în modul de scriere (#raw("i")):] #raw("KlastEdit") are două moduri, gândite astfel încât mâinile tale să nu fie nevoite să părăsească tastatura:
  - #strong[Modul Normal (#raw("NORMAL"))] #emph[(pentru deplasare și salvare)] — activ imediat ce deschizi fișierul.
  - #strong[Modul Inserare (#raw("INSERT"))] #emph[(pentru scris cod)] — apasă tasta #strong[#raw("i")] și vei vedea jos mesajul #raw("-- INSERT --").   Acum tastează linia ta de cod:
  ````ks
  print("Salutare de la Mochi!")
  ````
+ #strong[Salvează și închide (#raw("Esc"), apoi #raw(":wq")):]
  - Apasă #strong[#raw("Esc")] pentru a reveni în modul #raw("-- NORMAL --").
  - Tastează #strong[#raw(":wq")] (de la #strong[w]rite = salvează pe cardul SD + #strong[q]uit = închide) și apasă #strong[#raw("Enter")].
+ #strong[Rulează programul:] Înapoi la #raw("klastos>"), scrie:
  ````txt
  run salut.ks
  ```` și apasă #strong[#raw("Enter")]. Felicitări — tocmai ai scris, ai salvat și ai rulat un program adevărat direct pe hardware!

#safety_net_box("Plasă de siguranță", [Te-ai încurcat în #raw("KlastEdit")? Tasta #raw("Esc") te salvează mereu!])[Dacă apeși pe taste și nu apar litere pe ecran, înseamnă doar că ești în modul #raw("-- NORMAL --") — apasă #strong[#raw("i")] ca să începi să scrii! Iar dacă vrei să ieși din modul de scriere sau să anulezi o comandă, apasă #strong[#raw("Esc")] ca să revii în siguranță în modul #raw("-- NORMAL --"). Ai șters ceva din greșeală și nu vrei să salvezi? Apasă #raw("Esc"), tastează #strong[#raw(":q!")] + #raw("Enter"), iar #raw("KlastEdit") se închide lăsând fișierul vechi neatins.]

#did_you_know_box("Știați că?", [Experimente instantanee cu #raw("repl")])[Vrei să încerci o singură linie de KlastScript fără să creezi un fișier? Scrie #raw("repl") la #raw("klastos>"). Vei primi un prompt #raw("ks> ") unde KlastScript execută fiecare linie imediat ce apeși #raw("Enter") (încearcă #raw("print(2 + 2)")!). Scrie #raw("exit") când vrei să te întorci la #raw("klastos>").]

#pagebreak(weak: true)
= Capitolul 3: Navigarea în #raw("KlastWM") și Înțelegerea Fișierelor și Dosarelor

Înainte să construim jocuri și programe mai mari, hai să facem un scurt tur al #strong[biroului tău de lucru] (#raw("KlastWM"), managerul care aranjează ferestrele pe ecran) și al #strong[dulapului tău cu dosare] (fișierele păstrate pe cardul microSD). Odată ce stăpânești aceste două secrete, te vei mișca prin KlastOS ca un adevărat pilot de navă spațială!

== 3.1 Partea A — Cum funcționează #raw("KlastWM") (Ferestre-mozaic față de ferestre suprapuse)

Dacă ai folosit #strong[Windows] sau #strong[macOS] pe un laptop ori ai atins pictograme pe un #strong[telefon sau o tabletă], cunoști deja două moduri clasice de lucru:

- #strong[Laptopurile (Windows / macOS) folosesc ferestre #emph[suprapuse]:] Ferestrele noi se așază peste cele vechi, ca niște foi împrăștiate una peste alta pe un birou aglomerat. Trebuie să cauți mouse-ul și să tragi ferestrele la o parte doar ca să vezi notițele ascunse dedesubt!
- #strong[Telefoanele și tabletele arată #emph[o singură aplicație] pe ecran:] Atingi pictograme cu degetul și glisezi înainte și înapoi fiindcă ecranul este mic.

#strong[#raw("KlastWM")] (#emph[Klast Window Manager]) folosește o a treia metodă, extrem de ordonată, numită #strong[Tiling Window Manager] (#emph[manager de ferestre tip mozaic])!

Gândește-te la o #strong[cutie japoneză Bento] cu compartimente perfecte sau la plăcile unui mozaic așezate una lângă alta pe masă:

+ Când ai deschisă #strong[o singură] fereastră (Terminalul #raw("Shell")), #raw("KlastWM") îi oferă #strong[tot ecranul].
+ Când deschizi #strong[a doua] fereastră (de exemplu #raw("edit salut.ks")), #raw("KlastWM") împarte automat ecranul #strong[în două jumătăți alăturate] — păstrând fereastra principală #strong[Master] în stânga (#raw("56%") din lățime) și așezând fereastra nouă în coloana #strong[Stack] din dreapta (#raw("44%") din lățime)!
+ Când deschizi #strong[a treia] fereastră (de exemplu manualul în #raw("klast")), coloana din dreapta se împarte îngrijit sus și jos, astfel încât poți citi lecția, poți scrie codul în editor și îl poți rula în terminal #strong[în același timp, fără ca vreo fereastră să se ascundă în spatele alteia!]

#ascii_diagram("+-------------------------------------------------------------------+
| [1:klast] []= TILING  1:shell  *2:KlastEdit  3:klast | Heap | Up  | <- Bara de sus
+-------------------------------------+-----------------------------+
| [#1] shell - Terminal KlastOS       | *[#2] KlastEdit - salut.ks  |
|                                     | [ Save | Reload | Exec |.. ]|
| klastos> edit salut.ks              |   1 | print(\"Salut Mochi!\") |
| klastos> run salut.ks               |   2 |                       |
| Salut Mochi!                        +-----------------------------+
| klastos> _                          | [#3] klast - Cititor Manual |
|                                     | Capitolul 3: KlastWM        |
|      FEREASTRA MASTER (56%)         |     COLOANA STACK (44%)     |
+-------------------------------------+-----------------------------+")

#did_you_know_box("Știați că?", [De ce centrele spațiale și programatorii preferă ferestrele „Tiling”])[Inginerii din centrele de control ale rachetelor, dispecerii feroviari și mulți programatori adoră ferestrele aranjate în mozaic deoarece #strong[nicio informație importantă nu poate rămâne ascunsă sub altă fereastră], iar comenzile din tastatură sunt de până la trei ori mai rapide decât căutatul unui buton minuscul #raw("×") cu mouse-ul!]

== 3.2 Ghidul rapid al tastelor în #raw("KlastWM") și barele de stare

În #raw("KlastWM"), fereastra activă (cea care ascultă tastatura în acel moment) are un #strong[chenar luminos albastru-cian] și o steluță #strong[#raw("*")] în dreptul numelui ei din #strong[Bara de Stare de Sus]. Iată fișa ta de pilotaj din tastatură:

#book_table(columns: (38%, 62%), header: ([Scurtătură / Bară], [Ce face],),
    [#strong[#raw("Alt+Tab")]],
    [#strong[Schimbă fereastra activă:] Mută chenarul luminos de pe o fereastră pe următoarea #emph[(Sfat: #raw("Ctrl+N") face același lucru și prin conexiune serială!)].],
    [#strong[#raw("Alt+M")]],
    [#strong[Modul Monocle (Ecran complet):] Mărește fereastra activă pe #strong[tot ecranul] (#raw("[M] MONOCLE")); apasă din nou #strong[#raw("Alt+M")] ca să revii la mozaicul alăturat (#raw("[]= TILING")) #emph[(Sfat: funcționează și #raw("Ctrl+T")!)].],
    [#strong[#raw("Alt+Enter")]],
    [#strong[Deschide / Activează Terminalul:] Te duce imediat la o fereastră de terminal #raw("klastos>") gata de comenzi.],
    [#strong[#raw("Alt+Q")]],
    [#strong[Închide fereastra activă:] Închide curat aplicația curentă #emph[(poți apăsa și #raw("q") în #raw("klast") sau #raw(":q") în #raw("KlastEdit"))].],
    [#strong[Bara de Stare de Sus]],
    [Arată spațiul de lucru (#raw("1:klast")), modul de afișare (#raw("[]= TILING") sau #raw("[M] MONOCLE")), lista ferestrelor deschise (#raw("*") = activă), iar în dreapta procesorul, memoria (#raw("Heap")) și ceasul!],
    [#strong[Bara de comenzi #raw("KlastEdit")]],
    [În #raw("KlastEdit"), apasă #strong[#raw("Tab")] (în modul #raw("-- NORMAL --")) pentru a urca în bara #strong[#raw("[ Save | Reload | Exec | Close ]")], alege cu săgețile #raw("Stânga") / #raw("Dreapta") și confirmă cu #strong[#raw("Enter")]!]
)

#safety_net_box("Plasă de siguranță", [„Am apăsat #raw("Alt+M") și au dispărut celelalte ferestre!”])[Stai liniștit — nu s-a închis și nu s-a șters nimic! Privește în colțul din stânga-sus al ecranului: când scrie #strong[#raw("[M] MONOCLE")], #raw("KlastWM") ține o lupă mare peste #emph[o singură] fereastră, în timp ce celelalte așteaptă cuminți în spate (le vezi în continuare numele în bara de sus!). Apasă din nou #strong[#raw("Alt+M")] oricând vrei să vezi toate ferestrele una lângă alta.]

== 3.3 Partea B — Fișiere, Dosare și Dulapul Sistemului de Fișiere

După ce scrii un joc grozav în KlastScript și oprești Raspberry Pi-ul seara, cum își amintește el fiecare linie de cod a doua zi dimineață?

Datorită celor trei elemente de bază păstrate pe cardul tău microSD:

+ #strong[Fișierul (#emph[File]) — O filă digitală de caiet:]   Orice program, poveste sau notiță salvată este un #strong[fișier]. Numele unui fișier are de obicei două părți despărțite printr-un punct (#raw(".")):
  - #strong[Numele] ales de tine (#raw("salut"), #raw("zaruri"), #raw("welcome")), plus
  - #strong[Extensia] de după punct, care îi spune lui KlastOS #emph[ce fel] de informație se află înăuntru:
  - #strong[#raw(".ks")] — un program #strong[KlastScript] gata de rulat (#raw("salut.ks"), #raw("zaruri.ks"))
  - #strong[#raw(".txt")] — o notiță text simplă (#raw("welcome.txt"))
  - #strong[#raw(".md")] — o pagină #strong[Markdown] frumos formatată, ca acest manual (#raw("bookmarks.md"))
+ #strong[Dosarul / Directorul (#emph[Folder / Directory]) — Un dosar cartonat cu etichetă:]   Dacă ai ține 200 de fișe școlare amestecate într-un singur teanc pe covor, ți-ar lua o oră să găsești tema la matematică! Un #strong[dosar] (numit și #strong[director]) este o mapă cu nume care adună la un loc fișiere înrudite — și poate conține chiar și alte dosare mai mici în interior!
+ #strong[Sistemul de fișiere (#emph[File System]) — Dulapul organizator:]   #strong[Sistemul de fișiere] este catalogul ordonat de pe cardul microSD (administrat de #raw("StorageActor")) care știe exact în ce sertar se află fiecare dosar și fiecare fișier.

#did_you_know_box("Știați că?", [Cardul tău SD vorbește limba universală FAT32!])[KlastOS salvează fișierele folosind formatul universal #strong[FAT32]. Asta înseamnă că, dacă oprești Raspberry Pi-ul și introduci cardul microSD într-un laptop cu Windows, macOS sau Linux, toate programele tale #raw(".ks") apar imediat acolo ca fișiere obișnuite pe care le poți copia sau trimite prietenilor!]

== 3.4 Arborele Răsturnat al Fișierelor și Comenzile de Bază

#book_figure("../assets/vec_filesystem_tree_ro.svg", width: 98%)[Diagramă Vizuală: Arborele Sistemului de Fișiere de pe Cardul microSD KlastOS]

Cum încap dosarele unele în altele? Informaticienii își imaginează sistemul de fișiere ca pe un #strong[copac desenat cu susul în jos]:

- Chiar în #strong[vârf] se află #strong[Rădăcina] (#emph[Root]), scrisă printr-o singură bară înclinată: #strong[#raw("/")].
- Din #raw("/") coboară #strong[ramurile] principale (dosarele precum #raw("/examples/"), #raw("/bookmarks/") și #raw("/manual/")).
- La capătul ramurilor stau #strong[frunzele] (fișierele individuale precum #raw("salut.ks") sau #raw("welcome.txt")).

Privește cum arată arborele de pe cardul tău microSD KlastOS (observă că #raw("/examples/") conține două dosare mai mici: #raw("en/") pentru programele în engleză și #raw("ro/") pentru cele în română):

#ascii_diagram("                        [ / ]  (Rădăcina cardului SD)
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
                 dice.ks   zaruri.ks")

Când scriem #strong[#raw("/examples/ro/zaruri.ks")], îi spunem #strong[cale] (#emph[path]) — este adresa exactă pornind din rădăcina #raw("/"), intrând în dosarul #raw("examples"), apoi în subdosarul #raw("ro"), și alegând fișierul #raw("zaruri.ks")!

Încearcă aceste #strong[5 comenzi esențiale pentru fișiere] la promptul #raw("klastos>"):

#book_table(columns: (26%, 30%, 44%), header: ([Comandă], [Exemplu], [Ce face],),
    [#strong[#raw("ls")] #emph[(listare)]],
    [#raw("ls") sau #raw("ls /examples/ro")],
    [Afișează toate fișierele și dosarele dintr-un director.],
    [#strong[#raw("mkdir")] #emph[(dosar nou)]],
    [#raw("mkdir /jocuri")],
    [Creează un dosar nou-nouț, gol!],
    [#strong[#raw("cat")] #emph[(afișare)]],
    [#raw("cat /welcome.txt")],
    [Afișează pe ecran textul dintr-un fișier.],
    [#strong[#raw("cp")] #emph[(copiere)]],
    [#raw("cp salut.ks copie.ks")],
    [Creează o copie identică a unui fișier.],
    [#strong[#raw("rm")] #emph[(ștergere)]],
    [#raw("rm copie.ks")],
    [Șterge definitiv un fișier de care nu mai ai nevoie.]
)

#emph[(Comenzi bonus de explorator: #raw("pwd") îți arată în ce dosar te afli acum, #raw("cd /examples/ro") intră într-un dosar, #raw("cd /") te întoarce în rădăcină, iar #raw("mv vechi.ks nou.ks") redenumește sau mută un fișier!)]

#did_you_know_box("Știați că?", [De ce vârful copacului se numește „Rădăcină” (#raw("/"))?])[Copacii din natură au rădăcina în pământ și cresc în sus, dar pe o foaie de hârtie sau pe tablă este mult mai ușor să desenezi o schemă #strong[de sus în jos]! Primii informaticieni au desenat punctul de pornire #raw("/") sus pe tablă și i-au păstrat numele de #strong[rădăcină] (#emph[root]).]

#safety_net_box("Plasă de siguranță", [Fă o copie cu #raw("cp") înainte să folosești #raw("rm")!])[Comanda #raw("rm") din terminal nu are un „Coș de reciclare” — când scrii #raw("rm test.ks"), fișierul dispare imediat! Înainte să faci modificări curajoase la jocul tău preferat, scrie #strong[#raw("cp jocul_meu.ks jocul_meu_rezerva.ks")] ca să ai mereu o copie la adăpost. #emph[(Și stai fără grijă: sistemul KlastOS pornește din fișierele sale protejate de kernel, deci experimentele cu programele #raw(".ks") nu pot strica niciodată Raspberry Pi-ul!)]]

#pagebreak(weak: true)
= Capitolul 4: De vorbă cu calculatorul (#raw("print"), #raw("input") și #raw("dialog_msg"))

== Lecția 4.1: Primul tău program (#raw("print") și comentariile #raw("--"))

Încă din anii 1970, programatorii care învață un limbaj nou încep cu o tradiție simpatică: învață calculatorul să spună #strong[„Salut, Lume!”] (#emph[„Hello, World!”]).

Hai să privim cu atenție fiecare piesă din primul nostru program:

- #strong[#raw("print(...)")] este o comandă gata pregătită (programatorii o numesc #strong[funcție]) care afișează pe ecran ceea ce îi dăm.
- #strong[#raw("( )") Parantezele rotunde] sunt ca o tăviță pe care așezăm mesajul oferit funcției #raw("print").
- #strong[#raw("\" \"") Ghilimelele] înconjoară textul exact. Fără ghilimele, KlastScript ar crede că #raw("Salut") este numele unei comenzi sau al unei variabile! Tot ce stă între #raw("\" \"") este afișat literă cu literă.
- #strong[#raw("--") Două liniuțe] încep un #strong[comentariu]. Comentariile sunt notițe prietenoase pentru #emph[oamenii] care citesc codul — KlastScript ignoră complet tot ce urmează după #raw("--") până la capătul rândului.

Poți scrie oricâte linii #raw("print") dorești; KlastScript le execută #strong[de sus în jos, rând cu rând] — exact ca atunci când citești o poveste!

````ks
-- Lecția 4.1: Îl facem pe Mochi să vorbească!
-- Salvează ca salut_mochi.ks și rulează cu: run salut_mochi.ks

print("Salut, Lume!")
print("")
print("  =^.^=   < Miau! Bine ai venit în KlastScript! >")
print(" ( o.o )  < Hai să inventăm ceva grozav astăzi! >")
print("  > ^ <")
````

== Lecția 4.2: Cutiuțele cu memorie — Variabile și tipuri de date

#book_figure("../assets/ch3_memory_boxes.png", width: 96%)[Cutiuțele cu memorie ale lui Mochi: fiecare variabilă are o etichetă pe exterior și păstrează o valoare în interior]

Dacă un program doar afișează propoziții fixe, nu poate ține minte nimic nou. Pentru a construi jocuri, calculatoare de buzunar sau invenții inteligente, programul nostru are nevoie de #strong[memorie]!

În programare, păstrăm informațiile în #strong[variabile]. Imaginează-ți un rând de cutiuțe din lemn pe bancul de lucru al lui Mochi (exact ca în ilustrația de mai sus):

- Fiecare cutiuță primește o #strong[etichetă cu un nume] pe partea din față (în desenul lui Mochi scrie #raw("name"), #raw("age"), #raw("ready"), iar în programele noastre le vom numi în română: #raw("nume"), #raw("varsta"), #raw("gata")).
- În interiorul cutiuței așezăm #strong[o valoare] (#raw("\"Alex\""), #raw("11"), #raw("true")).

=== Cum creăm o cutiuță cu #raw("let")

În KlastScript, cuvântul #strong[#raw("let")] creează o cutiuță nou-nouță și așază prima valoare înăuntru:

- #raw("let nume = \"Alex\"") → creează o cutiuță cu eticheta #raw("nume") și pune în ea textul #raw("\"Alex\"").
- Observă semnul #raw("=")! În KlastScript, #raw("=") #strong[nu] este o ecuație de la matematică, ci o săgeată spre stânga: #strong[„Ia valoarea din dreapta și pune-o în cutiuța din stânga!”]
- Mai târziu, când este ziua lui Alex, nu mai scriem #raw("let") (cutiuța există deja!). Doar schimbăm conținutul ei: #raw("varsta = varsta + 1") #emph[(scoate vechiul #raw("11") din #raw("varsta"), adună #raw("1") ca să obții #raw("12") și pune #raw("12") înapoi în cutiuța #raw("varsta")!)].

=== Cele trei tipuri de date de bază

Privește cele trei cutiuțe ale lui Mochi — fiecare păstrează un alt #strong[fel] (#strong[tip de date]) de informație:

+ #strong[#raw("String") (Text / Șir de caractere):] Litere, cuvinte sau propoziții scrise între ghilimele: #raw("\"Alex\""), #raw("\"Raspberry Pi\""), #raw("\"123\"").
+ #strong[#raw("Int") (Număr întreg):] Numere scrise #strong[fără] ghilimele, gata pentru calcule adevărate (#raw("+"), #raw("-"), #raw("*"), #raw("/")): #raw("11"), #raw("0"), #raw("-5"), #raw("2026").
+ #strong[#raw("Bool") (Valoare de adevăr / Întrerupător):] Numit după matematicianul George Boole, acest tip este ca un comutator luminos care poate avea doar două stări: #strong[#raw("true")] #emph[(adevărat / pornit)] sau #strong[#raw("false")] #emph[(fals / oprit)].

=== Lipirea textelor și a numerelor (#raw("+") și #raw("str()"))

- Între două numere, #raw("+") face adunare: #raw("10 + 5") dă #raw("15").
- Între texte, #raw("+") le lipește cap la cap: #raw("\"Super\" + \"Mochi\"") devine #raw("\"SuperMochi\"").
- Poți folosi #strong[#raw("str(varsta)")] ori de câte ori vrei să transformi un număr sau un #raw("Bool") în text, ca să construiești o propoziție completă!

````ks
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
````

#safety_net_box("Plasă de siguranță", [#raw("\"11\"") față de #raw("11"): Observă diferența!])[#raw("\"11\" + \"1\"") lipește două bucăți de text și rezultă #raw("\"111\""), pe când #raw("11 + 1") adună două numere și dă #raw("12")! Scrie numerele fără ghilimele ori de câte ori vrei să faci calcule cu ele — și folosește #raw("str(...)") când vrei să le lipești într-o propoziție.]

== Lecția 4.3: Programe care te ascultă (#raw("input"), #raw("input_num"), #raw("dialog_ask") și #raw("dialog_msg"))

=== Partea A: Întrebări în consolă

O discuție în care vorbește doar calculatorul nu prea seamănă a conversație adevărată! Hai să învățăm programul nostru #strong[să îți pună o întrebare, să aștepte răbdător răspunsul tău și să îl păstreze în memorie].

KlastScript îți pune la dispoziție două funcții grozave pentru citirea de la tastatură:

+ #strong[#raw("input(prompt)") — Pentru răspunsuri text (#raw("String")):]
  ````ks
  let erou = input("Cum te cheamă? ")
  ```` Când KlastScript ajunge la această linie, afișează #raw("Cum te cheamă? "), pune pe pauză #emph[doar] scriptul tău (restul sistemului KlastOS rămâne activ și rapid!) și așteaptă să apeși #strong[#raw("Enter")]. Tot ce ai scris intră direct în cutiuța variabilei #raw("erou")!

+ #strong[#raw("input_num(prompt)") — Pentru răspunsuri numerice (#raw("Int")):]
  ````ks
  let varsta = input_num("Câți ani ai? ")
  ```` #raw("input_num") transformă automat răspunsul într-un număr întreg (#raw("Int")), gata pentru înmulțiri și adunări!

#safety_net_box("Plasă de siguranță", [Ce se întâmplă dacă cineva scrie #raw("\"clătite\"") în loc de un număr?])[Încearcă fără teamă! Când #raw("input_num") așteaptă un număr și cineva scrie în glumă #raw("\"clătite\""), #strong[programul tău nu dă eroare și nu se închide!] KlastScript observă automat că nu este un număr și îi cere jucătorului, politicos, să încerce din nou.]

````ks
-- Conversație interactivă în consolă
-- Salvează ca calatorie_timp.ks și rulează cu: run calatorie_timp.ks

let explorator = input("Cum te cheamă? ")
let varsta = input_num("Câți ani ai? ")

let peste_zece_ani = varsta + 10
print("Mă bucur să te cunosc, " + explorator + "!")
print("Peste 10 ani vei avea " + str(peste_zece_ani) + " ani!")
````

=== Partea B: Căsuțe de dialog desenate pe ecran!

Vrei ca programul tău să arate ca o aplicație adevărată sau ca un joc de aventură clasic, cu ferestre încadrate elegant chiar în mijlocul terminalului?

KlastScript include funcții speciale pentru #strong[căsuțe de dialog TUI] (#emph[Text User Interface]):

- #strong[#raw("dialog_ask(titlu, intrebare)")] — desenează o fereastră cu chenar și câmp de scriere; utilizatorul tastează răspunsul, apasă #strong[#raw("Enter")], iar funcția returnează textul (#raw("String")).
- #strong[#raw("dialog_msg(titlu, mesaj)")] — afișează o fereastră de mesaj care împarte automat frazele lungi pe rânduri și are un buton #strong[#raw("[ OK ]")] (apasă #strong[#raw("Enter")] sau #strong[#raw("Space")] pentru a continua).

Privește cum arată în direct în KlastOS:

#book_figure("../assets/tui_dialog_ask.png", width: 78%)[Fereastră #raw("dialog_ask") așteptând răspunsul de la tastatură]

#book_figure("../assets/tui_dialog_msg.png", width: 78%)[Fereastră #raw("dialog_msg") afișând mesajul de bun venit]

````ks
-- Încearcă acum! Un exemplu asemănător este deja pe card în /examples/ro/bun_venit.ks

-- 1. Întrebăm numele într-o fereastră cu chenar
let nume = dialog_ask("Salut!", "Cum te cheamă?")

-- 2. Întrebăm care este invenția preferată
let vis = dialog_ask("Legitimație de Inventator", "Ce ți-ar plăcea să construiești, " + nume + "?")

-- 3. Afișăm felicitarea pe ecran!
let felicitare = "Salut, " + nume + "! Mochi abia așteaptă să construiți împreună: " + vis + "!"
dialog_msg("Explorator Oficial KlastOS", felicitare)

print("Legitimație tipărită pentru: " + nume)
````

== Provocările din Atelierul lui Mochi

=== Ești gata să inventezi singur?

Să citești cod este grozav, dar #strong[să scrii propriul tău cod] este momentul în care începe adevărata aventură! Deschide #raw("KlastEdit") (#raw("edit provocare1.ks"), #raw("edit provocare2.ks"), #raw("edit provocare3.ks")) și încearcă cele trei mini-misiuni de mai jos. Încearcă-le mai întâi singur, apoi privește indiciul dacă ai nevoie!

#challenge_heading("Provocarea 1: Pașaportul Spațial al lui Mochi")

#strong[Misiune:] Creează un fișier numit #raw("pasaport.ks") care păstrează patru variabile folosind #raw("let"):

+ #raw("capitan") (un #raw("String") cu numele tău)
+ #raw("planeta") (un #raw("String"), de exemplu #raw("\"Marte\"") sau #raw("\"Kepler-22b\""))
+ #raw("misiuni") (un număr întreg #raw("Int") cu numărul de misiuni spațiale)
+ #raw("propulsie_gata") (un #raw("Bool") setat pe #raw("true"))

Afișează un Pașaport Spațial ordonat pe mai multe rânduri folosind #raw("print(...)") și #raw("str(...)")!

#hint_heading("Indiciu pentru Provocarea 1")

````ks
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
````

#challenge_heading("Provocarea 2: Vârsta ta în zile pe Pământ și ani-cățel")

#strong[Misiune:] Scrie un program #raw("ani_catel.ks") care:

+ Te întreabă cum te cheamă folosind #raw("input(...)").
+ Te întreabă câți ani ai folosind #raw("input_num(...)").
+ Calculează două variabile noi:
  - #raw("zile_pe_pamant") (#raw("varsta * 365"))
  - #raw("ani_catel") (#raw("varsta * 7"))
+ Afișează un mesaj simpatic cu numărul aproximativ de zile petrecute în jurul Soarelui și câți „ani-cățel” ai avea!

#hint_heading("Indiciu pentru Provocarea 2")

````ks
let persoana = input("Numele tău: ")
let varsta = input_num("Vârsta ta: ")

let zile_pe_pamant = varsta * 365
let ani_catel = varsta * 7

print("Uau, " + persoana + "! Ai călătorit în jurul Soarelui cam " + str(zile_pe_pamant) + " zile!")
print("În ani-cățel, asta înseamnă " + str(ani_catel) + " ani! Ham!")
````

#challenge_heading("Provocarea 3: Generatorul de Povești Trăsnite!")

#strong[Misiune:] Folosește #strong[#raw("dialog_ask")] de trei ori ca să rogi un prieten (fără să îi dezvălui povestea dinainte!) să aleagă:

+ Un animal haios (de ex. #raw("\"un pinguin\""))
+ O gustare delicioasă (de ex. #raw("\"clătite cu afine\""))
+ Un vehicul trăsnit (de ex. #raw("\"un skateboard zburător\""))

Combină cele trei răspunsuri într-o poveste-surpriză amuzantă și afișeaz-o pe ecran într-o fereastră încadrată cu #strong[#raw("dialog_msg")]!

#hint_heading("Indiciu pentru Provocarea 3")

````ks
let animal = dialog_ask("Întrebarea 1 / 3", "Spune un animal haios:")
let gustare = dialog_ask("Întrebarea 2 / 3", "Spune o gustare gustoasă:")
let vehicul = dialog_ask("Întrebarea 3 / 3", "Spune un vehicul trăsnit:")

let poveste = "Ieri, Mochi a văzut " + animal + " conducând " + vehicul + " în timp ce mânca " + gustare + "!"
dialog_msg("Povestea Trăsnită!", poveste)
````

== Pregătit pentru Partea a 2-a?

Bravo pentru parcurgerea #strong[Părții 1]! Acum știi ce este un algoritm, i-ai cunoscut pe pionierii informaticii, stăpânești ferestrele din #raw("KlastWM") și arborele de fișiere de pe cardul SD și ai construit programe interactive cu variabile, citire de la tastatură și ferestre de dialog.

În #strong[Partea a 2-a], Mochi îți va arăta cum să îți înveți programele să #strong[ia decizii] (#raw("if / then / else")), să #strong[repete acțiuni] (bucle #raw("for") și #raw("while")), să construiești #strong[funcții reutilizabile] (#raw("func")) și să folosești #strong[liste] (#raw("[...]")) pentru a crea un Joc al Ghicitorilor complet!

#pagebreak(weak: true)
#part_banner("Partea a 2-a: Decizii, Bucle, Funcții și Liste")

== Bine ai revenit în Atelierul lui Mochi!

În #strong[Partea 1] ai descoperit cum au învățat oamenii mașinile să urmeze algoritmi, ai explorat #strong[KlastOS], ai învățat să navighezi prin #strong[#raw("KlastWM")] și prin arborele de fișiere, ai păstrat valori în #strong[cutiuțe cu memorie] (#raw("let")) și ai creat programe interactive cu #raw("print"), #raw("input") și ferestre de dialog!

Până acum însă, programele noastre au mers mereu drept înainte, de la prima linie până la ultima — ca un tren pe o singură șină, fără macazuri.

În #strong[Partea a 2-a] vei debloca #strong[cele patru superputeri] din spatele oricărui joc, robot sau aplicații adevărate:

+ #strong[Deciziile (#raw("if / then / else"))] — programul tău învață să aleagă între mai multe drumuri!
+ #strong[Buclele (#raw("while") și #raw("for"))] — repetarea acțiunilor fără strop de plictiseală!
+ #strong[Funcțiile (#raw("func"))] — construirea propriilor tale comenzi reutilizabile, ca piesele Lego!
+ #strong[Listele (#raw("[...]"))] — organizarea unui rucsac întreg de obiecte, scoruri și ghicitori!

#pagebreak(weak: true)
= Capitolul 5: Luarea deciziilor (#raw("if / then / else"))

== Lecția 5.1: Ramificații și operatori de comparare

În fiecare dimineață iei decizii aproape fără să îți dai seama:

- #strong[Dacă] (#emph[if]) plouă afară, #strong[atunci] (#emph[then]) ia-ți pelerina.
- #strong[Altfel, dacă] (#emph[elseif]) e răcoare, #strong[atunci] ia un hanorac.
- #strong[Altfel] (#emph[else]), ieși în tricou!

În KlastScript, învățăm calculatorul să ia decizii folosind exact aceste cuvinte: #strong[#raw("if")], #strong[#raw("then")], #strong[#raw("elseif")] #emph[(sau #raw("else if"))], #strong[#raw("else")] și #strong[#raw("end")] (#emph[sfârșit]).

Cum știe #raw("if") pe ce ramură să meargă? Verificând o #strong[condiție] — o întrebare al cărei răspuns este fie #raw("true") #emph[(adevărat!)], fie #raw("false") #emph[(fals!)]. Ca să comparăm numere sau texte, folosim #strong[operatorii de comparare]:

#book_table(columns: (26%, 30%, 44%), header: ([Operator], [Înțeles], [Exemplu (#raw("true")!)],),
    [#raw("==")],
    [Este egal cu?],
    [#raw("scor == 100")],
    [#raw("!=")],
    [Este #strong[diferit] de?],
    [#raw("parola != \"1234\"")],
    [#raw("<")],
    [Este mai mic decât?],
    [#raw("temperatura < 0")],
    [#raw(">")],
    [Este mai mare decât?],
    [#raw("monede > 50")],
    [#raw("<=")],
    [Este mai mic sau egal cu?],
    [#raw("varsta <= 14")],
    [#raw(">=")],
    [Este mai mare sau egal cu?],
    [#raw("nivel >= 5")]
)

#safety_net_box("Plasă de siguranță", [#raw("=") față de #raw("==") (Capcana nr. 1 de evitat!)])[Un singur semn egal (#raw("let scor = 10")) #strong[pune] numărul #raw("10") în cutiuța #raw("scor"). Două semne egal (#raw("if scor == 10 then")) #strong[întreabă] dacă în cutiuță se află #raw("10"), fără să îi schimbe conținutul! Ori de câte ori scrii o condiție după #raw("if"), verifică să ai două semne egal (#raw("==")).]

````ks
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
````

== Lecția 5.2: Combinarea condițiilor (#raw("and"), #raw("or"), #raw("not"))

Ce facem dacă un montagne russe din parcul de aventură are #strong[două] reguli în același timp — trebuie să ai cel puțin #raw("130") cm înălțime #strong[ȘI] să ai bilet valid?

KlastScript îți oferă trei #strong[operatori logici] foarte ușor de citit pentru a lega condițiile între ele:

- #strong[#raw("and") (#emph[și])] — #strong[Ambele] condiții trebuie să fie #raw("true"). Dacă măcar una este #raw("false"), rezultatul întreg devine #raw("false").
  - #emph[Exemplu:] #raw("inaltime >= 130 and are_bilet == true")
- #strong[#raw("or") (#emph[sau])] — #strong[Cel puțin una] dintre condiții trebuie să fie #raw("true"). Rezultatul e #raw("false") doar când #emph[amândouă] sunt #raw("false").
  - #emph[Exemplu:] #raw("zi == \"Sambata\" or zi == \"Duminica\"")
- #strong[#raw("not") (#emph[nu])] — #strong[Inversează] valoarea! #raw("not true") devine #raw("false"), iar #raw("not false") devine #raw("true").
  - #emph[Exemplu:] #raw("if not usa_incuiata then")

#did_you_know_box("Știați că?", [Cine a inventat logica booleană?])[În 1847, matematicianul autodidact #strong[George Boole] a descoperit că raționamentele noastre de tip „adevărat sau fals” (#raw("ȘI"), #raw("SAU"), #raw("NU")) ascultă de reguli matematice exacte! Peste aproape un secol, inginerul Claude Shannon a demonstrat că întrerupătoarele electrice (#raw("PORNIT = true"), #raw("OPRIT = false")) pot executa logica lui Boole cu viteza luminii — dând naștere tuturor procesoarelor moderne și tipului de date #strong[#raw("Bool")]!]

````ks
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
````

== Lecția 5.3: Mini-aventură — „Răscrucea din Pădure” (#raw("dialog_choice"))

#book_figure("../assets/tui_dialog_choice.png", width: 78%)[Fereastră #raw("dialog_choice") în KlastOS (alege cu săgețile Sus/Jos sau tastele numerice, confirmă cu Enter)]

=== Cum funcționează #raw("dialog_choice")

Hai să combinăm #raw("if / elseif / else") cu cea mai grozavă funcție TUI pentru jocuri de aventură din KlastScript:

#raw("dialog_choice(titlu, intrebare, lista_optiuni)")

- Îi oferi un #strong[titlu] de fereastră, o #strong[întrebare] și o #strong[listă de variante] între paranteze pătrate #raw("[...]").
- KlastOS desenează un meniu interactiv în care jucătorul mută cursorul cu săgețile #strong[#raw("Sus") / #raw("Jos")] (sau apasă tastele #raw("1"), #raw("2"), #raw("3")...) și confirmă cu #strong[#raw("Enter")].
- #strong[Ce valoare returnează?] Un număr întreg (#raw("Int")) care indică opțiunea aleasă, #strong[numărând de la #raw("0")]:
  - Prima opțiune → #strong[#raw("0")]
  - A doua opțiune → #strong[#raw("1")]
  - A treia opțiune → #strong[#raw("2")]

Hai să construim #strong[„Răscrucea din Pădure”] — o mini-aventură interactivă în două acte, în care alegerile tale schimbă finalul poveștii!

````ks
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
````

#pagebreak(weak: true)
= Capitolul 6: Puterea repetiției (Buclele #raw("while") și #raw("for"))

== Lecția 6.1: De ce calculatoarele nu se plictisesc și numărătoarea cu #raw("for")

Imaginează-ți că cineva te-ar ruga să calculezi pe hârtie tabla înmulțirii cu #raw("17"), până la #raw("17 × 50"). Pe la al doisprezecelea rând, mâna ți-ar obosi și gândul ți-ar zbura la joacă!

Calculatoarele #strong[adoră] repetiția. Un grup de instrucțiuni care se repetă iar și iar se numește #strong[buclă] (#emph[loop], fiindcă execuția se întoarce mereu sus, la începutul blocului!). KlastScript are două feluri de bucle, fiecare potrivită pentru altă situație:

+ #strong[Bucla #raw("for") (#emph[pentru])] — când știi #strong[dinainte] prin câte numere sau elemente vrei să treci.
+ #strong[Bucla #raw("while") (#emph[cât timp])] — când vrei să repeți acțiunea #strong[atâta timp cât] o condiție rămâne adevărată (#raw("true")), chiar dacă nu știi dinainte dacă va dura 2 încercări sau 20!

=== Intervalele unei bucle #raw("for") (#raw("..") față de #raw("..="))

Privește cât de limpede se scrie o buclă #raw("for") în KlastScript:

- #strong[#raw("for i in 1..=10 do ... end")] #emph[(cu #raw("="))] numără #strong[inclusiv] de la #raw("1") până la #strong[#raw("10") inclusiv] (#raw("1, 2, 3, ..., 10")).
- #strong[#raw("for i in 0..5 do ... end")] #emph[(fără #raw("="))] numără de la #raw("0") și se oprește #strong[chiar înainte de #raw("5")] (#raw("0, 1, 2, 3, 4") — în total tot cinci pași!). Vei vedea în #strong[Capitolul 8] de ce #raw("0..len(lista)") este ideal pentru liste!

````ks
-- Lecția 6.1: Generatorul Tablei Înmulțirii!
-- Salvează ca tabla.ks și rulează cu: run tabla.ks

let n = input_num("Alege orice număr pentru tabla înmulțirii: ")

print("=== Tabla înmulțirii cu " + str(n) + " ===")
for pas in 1..=10 do
    let produs = n * pas
    print("  " + str(n) + " x " + str(pas) + " = " + str(produs))
end
print("Gata într-o clipită!")
````

== Lecția 6.2: Bucla #raw("while") și numerele aleatoare (#raw("rand_int"))

Cum funcționează o buclă #strong[#raw("while")] (#emph[cât timp])?

````ks
while baterie < 100 do
    baterie = baterie + 25
end
````

Înainte de fiecare tură, KlastScript verifică condiția scrisă între #raw("while") și #raw("do"):

+ Dacă acea condiție este #strong[#raw("true")] (#emph[adevărată]), execută liniile dintre #raw("do ... end"), apoi sare înapoi sus ca să verifice din nou condiția!
+ În clipa în care condiția devine #strong[#raw("false")] (#emph[falsă]), bucla se încheie și programul continuă după #raw("end").

#safety_net_box("Plasă de siguranță", [Ce fac dacă bucla #raw("while") nu se mai oprește?])[Oricărui programator i se întâmplă uneori să uite să modifice variabila din interiorul buclei și să creeze o #strong[buclă infinită] (#raw("while baterie < 100 do") fără să adune nimic la #raw("baterie")!). În KlastOS ești 100% în siguranță: datorită planificatorului cooperativ, #strong[apasă oricând #raw("Ctrl+C")] ca să oprești instantaneu scriptul! De asemenea, poți ieși anticipat din orice buclă direct din cod folosind cuvântul #strong[#raw("break")].]

=== Un strop de surpriză cu #raw("rand_int(min, max)")

Jocurile ar fi plictisitoare dacă numărul secret ar fi mereu #raw("42")! Apelând #strong[#raw("rand_int(1, 100)")], îi cerem lui KlastScript să aleagă la întâmplare un număr întreg între #raw("1") și #raw("100") (inclusiv capetele).

== Lecția 6.3: Jocul clasic — „Ghicește Numărul Secret”

=== Cum funcționează jocul nostru

Hai să construim unul dintre cele mai îndrăgite jocuri din istoria informaticii (deja preinstalat pe cardul KlastOS în #raw("/examples/ro/ghiceste_numarul.ks")!):

+ Mochi alege în secret #raw("let secret = rand_int(1, 100)").
+ Numărăm încercările cu #raw("let incercari = 0") și ținem minte starea #raw("let ghicit = false").
+ #strong[#raw("while not ghicit do")] (#emph[cât timp nu a fost ghicit]):
  - Cerem un număr cu #raw("input_num(...)") și creștem #raw("incercari = incercari + 1").
  - Folosim #raw("if / elseif / else") ca să dăm indiciul #strong[„Prea mic!”], #strong[„Prea mare!”], sau să punem #raw("ghicit = true") la victorie!

````ks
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
````

#did_you_know_box("Știați că?", [Strategia secretă: Căutarea binară!])[Știai că poți câștiga garantat jocul #raw("1..100") din #strong[cel mult 7 încercări], indiferent ce număr a ales Mochi? Secretul este să alegi mereu #strong[mijlocul] intervalului rămas! Începe cu #raw("50") (înjurmătățești 100 de variante la 50!), apoi #raw("25") sau #raw("75") (rămân 25!)... Fiindcă $2^7 = 128 > 100$, înjumătățind mereu căutarea găsești #emph[orice] număr în maximum 7 pași. În informatică, acest algoritm celebru se numește #strong[Căutare Binară] (#emph[Binary Search])!]

#pagebreak(weak: true)
= Capitolul 7: Construiește propriile piese Lego — Funcții și parametri (#raw("func"))

#book_figure("../assets/ch6_function_machine.png", width: 96%)[Mini-mașinăria de funcții a lui Mochi: introduci parametrul #raw("20") prin pâlnia #raw("in"), rotițele din #raw("func") lucrează, iar rezultatul #raw("68") iese pe toboganul #raw("return")!]

== Lecția 7.1: Mini-mașinării reutilizabile (#raw("func"), parametri și #raw("return"))

Imaginează-ți că asamblezi o navă spațială mare din Lego, cu patru motoare identice. Ai prefera să improvizezi de la zero fiecare motor într-o grămadă uriașă de piese, sau să proiectezi #strong[un singur] modul clar de motor și să îl folosești ori de câte ori ai nevoie?

În programare, #strong[funcțiile] sunt propriile tale module Lego — mini-mașinării reutilizabile pe care le construiești o singură dată și le apelezi de oricâte ori dorești!

Privește mașinăria #raw("func") din lemn a lui Mochi din ilustrația de mai sus — orice funcție are trei părți ușor de recunoscut:

+ #strong[Numele (#raw("func celsius_in_fahrenheit"))] — plăcuța de pe partea din față a mașinăriei, care spune clar ce treabă face.
+ #strong[Parametrii (#raw("(c)"))] — pâlnia de intrare (#raw("in")) din stânga! Parametrii sunt cutiuțe-variabile speciale care primesc ingredientele pe care le torni în mașinărie de fiecare dată când o pornești. #emph[(O funcție poate avea 0, 1, 2 sau mai mulți parametri despărțiți prin virgulă!)]
+ #strong[Rezultatul (#raw("return ..."))] — toboganul de ieșire din dreapta! În clipa în care KlastScript întâlnește #raw("return"), mașinăria trimite rezultatul final exact în locul din program de unde a fost chemată.

#safety_net_box("Plasă de siguranță", [„Am scris #raw("func ... end"), am rulat fișierul și nu s-a afișat nimic!”])[Când scrii #raw("func salut() ... end"), doar #strong[construiești planul] mașinăriei pe bancul de lucru! Ca mașinăria să pornească efectiv, nu uita să o #strong[apelezi] pe nume cu paranteze #strong[#raw("salut()")] pe o linie ulterioară din program.]

== Lecția 7.2: Convertor de temperatură, duel cu zaruri și programe modulare

=== Trei rețete de funcții, pas cu pas

Hai să construim trei mini-mașinării utile și să vedem cât de frumos se îmbină între ele:

+ #strong[#raw("celsius_in_fahrenheit(c)")] — Transformă gradele Celsius (#raw("°C")) în grade Fahrenheit (#raw("°F")) folosind formula $(c times 9) / 5 + 32$. Introduci #raw("20"), iar pe toboganul #raw("return") iese #raw("68") — exact ca în desenul lui Mochi!
+ #strong[#raw("arunca_zar(fete)")] — Un aruncător universal de zaruri! Îi dai #raw("6") pentru un zar obișnuit cu 6 fețe, #raw("20") pentru un zar de aventură sau #raw("100") pentru un scor procentual.
+ #strong[Modularizarea unui program] — Observă cum funcția #raw("joaca_runda(nume_jucator)") apelează la rândul ei #raw("arunca_pereche()"), păstrând programul principal scurt, ordonat și foarte ușor de înțeles!

#did_you_know_box("Știați că?", [])[#strong[ Știați că? — Regula de aur „DRY” (#emph[Nu te repeta!])] Programatorii profesioniști au o deviză celebră: #strong[DRY] (#emph[Don't Repeat Yourself] — „Nu te repeta”). De câte ori observi că ai copia aceleași 6 linii de cod în trei locuri diferite, transformă-le într-o funcție #raw("func")! Dacă vei dori mai târziu să îmbunătățești formula, o modifici într-un #strong[singur] loc, nu în trei.]

````ks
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
````

````ks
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
````

#pagebreak(weak: true)
= Capitolul 8: Rucsacuri pline cu date — Liste / Vectori (#raw("[...]"))

!O listă KlastScript este un șir de dulăpioare numerotate începând de la #raw("[0]"): #raw("obiecte[0]") păstrează busola, #raw("obiecte[1]") lanterna, iar #raw("obiecte[2]") harta!

#emph[O listă KlastScript este un șir de dulăpioare numerotate începând de la #raw("[0]"): #raw("obiecte[0]") păstrează busola, #raw("obiecte[1]") lanterna, iar #raw("obiecte[2]") harta!]

== Lecția 8.1: Dulăpioare numerotate începând de la #raw("0")

Să presupunem că îți pregătești rucsacul de explorator pentru o drumeție pe munte sau că vrei să păstrezi 20 de întrebări pentru un joc. Să creezi variabile separate #raw("obiect1"), #raw("obiect2"), #raw("obiect3"), ..., #raw("obiect20") ar deveni rapid foarte încâlcit — și nici nu le-ai putea parcurge cu o buclă!

În schimb, KlastScript îți permite să păstrezi un șir ordonat de valori într-o #strong[Listă] (numită adesea și #strong[Vector] în informatică), folosind paranteze pătrate #strong[#raw("[ ]")] și virgule:

````ks
let obiecte = ["busola", "lanterna", "harta"]
````

Privește cele trei dulăpioare din lemn ale lui Mochi din ilustrația de mai sus:

- Fiecare dulăpior are un #strong[număr de ordine (index)] pe etichetă: #strong[#raw("[0]")], #strong[#raw("[1]")], #strong[#raw("[2]")].
- #strong[Stai puțin — de ce începe numărătoarea de la #raw("0") și nu de la #raw("1")?!]   Gândește-te la index ca la #strong[„câți pași faci plecând de la primul dulăpior”]:
  - #strong[#raw("obiecte[0]")] → 0 pași față de început → #raw("\"busola\"")
  - #strong[#raw("obiecte[1]")] → 1 pas față de început → #raw("\"lanterna\"")
  - #strong[#raw("obiecte[2]")] → 2 pași față de început → #raw("\"harta\"")

Fiindcă pornim de la #raw("0"), o listă cu #strong[#raw("3")] elemente are întotdeauna dulăpioarele #strong[#raw("0"), #raw("1") și #raw("2")] (ultimul dulăpior este mereu la poziția #raw("len(obiecte) - 1")!).

#did_you_know_box("Știați că?", [Aproape toate limbajele de programare numără de la #raw("0")!])[În memoria RAM a plăcuței Raspberry Pi, elementele unei liste sunt așezate unul lângă altul. Calculatorul găsește instantaneu orice căsuță calculând #raw("adresa_de_start + index") — așadar primul element are deplasarea #raw("0")! De aceea C, Python, Rust, JavaScript și KlastScript încep listele la #raw("[0]").]

#safety_net_box("Plasă de siguranță", [Cum eviți eroarea „un pas peste capăt”!])[Dacă lista #raw("obiecte") are #raw("3") elemente (#raw("[0]"), #raw("[1]"), #raw("[2]")), încercarea de a citi #raw("obiecte[3]") caută un dulăpior care nu există! Când parcurgi o listă după index, scrie mereu #strong[#raw("for i in 0..len(obiecte) do")] (cu două puncte #raw(".."), fără #raw("=")): KlastScript va număra #raw("0, 1, 2") și se va opri exact înainte de #raw("3")!]

== Lecția 8.2: Măsurarea (#raw("len")), adăugarea (#raw("push")) și parcurgerea listelor

=== Operațiile esențiale cu liste

Iată tot ce poți face cu o listă în KlastScript:

- #strong[Află câte elemente are:] #raw("len(obiecte)") returnează #raw("3").
- #strong[Înlocuiește conținutul unui dulăpior:] #raw("obiecte[1] = \"lanterna solara\"") schimbă valoarea de la poziția #raw("1").
- #strong[Adaugă un obiect nou la coadă:]   #raw("obiecte = push(obiecte, \"sticla cu apa\")") #emph[(sau lipește două liste cu #raw("+"): #raw("obiecte = obiecte + [\"biscuiti\"]")!)].
- #strong[Parcurge lista în două moduri cu #raw("for"):]
  + #strong[Parcurgere directă (#raw("for obiect in obiecte do"))] — vizitează pe rând fiecare element, de la primul la ultimul.
  + #strong[Parcurgere după index (#raw("for i in 0..len(obiecte) do"))] — numără #raw("i = 0, 1, 2...") până la #raw("len(obiecte) - 1"). Faptul că știi numărul dulăpiorului #raw("i") este extraordinar de util atunci când vrei să afișezi o listă numerotată #strong[sau să legi între ele două liste paralele]!

````ks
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
````

#pagebreak(weak: true)
= Proiectul Final al Părții a 2-a: Jocul Ghicitorilor (#raw("ghicitori.ks"))!

=== Cum ne proiectăm jocul ca niște ingineri adevărați!

A sosit momentul să unim #strong[toate superputerile din Partea a 2-a] — decizii #raw("if / elseif / else"), operatorul #raw("or"), bucla #raw("for"), funcții proprii #raw("func"), liste #raw("[...]") și ferestre #raw("dialog_ask") / #raw("dialog_msg") — într-un joc complet și captivant numit #strong[#raw("ghicitori.ks")]!

Înainte să scriem codul, hai să schițăm arhitectura jocului:

+ #strong[Liste paralele (#raw("intrebari"), #raw("raspunsuri_mici"), #raw("raspunsuri_mari")):]   Dulăpiorul #raw("[0]") din #raw("intrebari") păstrează Ghicitoarea nr. 1, iar dulăpiorul #raw("[0]") din #raw("raspunsuri_mici") păstrează răspunsul corect la Ghicitoarea nr. 1! Cât timp listele au aceeași ordine, #raw("intrebari[i]") și #raw("raspunsuri_mici[i]") formează mereu o pereche perfectă.
+ #strong[Două funcții ajutătoare (#raw("func")):]
  - #raw("verifica_raspuns(user_ans, low, cap)") — returnează #raw("true") dacă jucătorul a scris răspunsul fie cu literă mică, fie cu majusculă (folosind #raw("or")!).
  - #raw("calculeaza_rang(scor, total)") — transformă scorul final într-un titlu onorific (#emph[Mare Maestru al Ghicitorilor], #emph[Detectiv Isteț al lui Mochi], #emph[Explorator Curios]).
+ #strong[Bucla concursului (#raw("for i in 0..total do")):]   Afișează fiecare ghicitoare cu #raw("dialog_ask"), verifică răspunsul, adună #raw("1") la #raw("scor") pentru fiecare reușită și afișează la final diploma într-o fereastră #strong[#raw("dialog_msg")]!

#emph[(Sfat: Acest joc este deja preinstalat în #raw("/examples/ro/ghicitori.ks") — îl poți juca oricând cu #raw("run /examples/ro/ghicitori.ks") sau îți poți inventa propriile ghicitori cu #raw("edit ghicitori.ks")!)]

````ks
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
````

== Provocările Bonus ale lui Mochi

=== Du proiectele tale la nivelul următor!

Vrei să îți pui la încercare noile superputeri? Alege una (sau pe toate trei!) dintre provocările de mai jos și construiește-o în #raw("KlastEdit"):

#challenge_heading("Provocarea 1: Piatră, Hârtie, Foarfecă împotriva lui Mochi!")

#strong[Misiune:] Creează lista #raw("let mutari = [\"Piatră\", \"Hârtie\", \"Foarfecă\"]"). Lasă jucătorul să aleagă cu #raw("dialog_choice(...)") (care returnează #raw("0"), #raw("1") sau #raw("2")), lasă-l pe Mochi să aleagă aleatoriu cu #raw("let mochi = rand_int(0, 2)") și scrie o funcție #raw("arbitru(j, m)") cu #raw("if / elseif / else") și #raw("and / or") care anunță câștigătorul!

#hint_heading("Indiciu pentru Provocarea 1")

````ks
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
````

#challenge_heading("Provocarea 2: Căutătorul Scorului Maxim (`gaseste_maxim`)")

#strong[Misiune:] Scrie o funcție #raw("gaseste_maxim(scoruri)") care primește o listă de numere (de exemplu #raw("[42, 89, 17, 95, 63]")), pornește cu #raw("let cel_mai_bun = scoruri[0]"), parcurge toată lista cu #raw("for"), actualizează #raw("cel_mai_bun") ori de câte ori găsește un număr mai mare și returnează cu #raw("return") scorul campion!

#hint_heading("Indiciu pentru Provocarea 2")

````ks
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
````

#challenge_heading("Provocarea 3: Adaugă un Indiciu și A Doua Șansă în `ghicitori.ks`!")

#strong[Misiune:] Adaugă în #raw("ghicitori.ks") o listă paralelă #raw("let indicii = [...]") cu câte un indiciu pentru fiecare ghicitoare! Dacă jucătorul greșește din prima încercare, afișează indiciul #raw("indicii[i]") cu #raw("dialog_msg") și oferă-i #strong[a doua șansă] cu #raw("dialog_ask") ca să câștige punctul!

#hint_heading("Indiciu pentru Provocarea 3")

````ks
-- În ramura 'else', atunci când prima încercare nu s-a potrivit:
dialog_msg("Indiciu", indicii[i])
let a_doua_sansa = dialog_ask(titlu + " (A doua șansă)", intrebari[i])
if verifica_raspuns(a_doua_sansa, raspunsuri_mici[i], raspunsuri_mari[i]) then
    scor = scor + 1
    dialog_msg("Salvat!", "Excelentă recuperare din a doua încercare!")
end
````

== Pregătit pentru Partea a 3-a?

Felicitări din toată inima! Acum știi să construiești programe adevărate cu ramificații logice, bucle #raw("while") și #raw("for"), funcții modulare #raw("func") și liste dinamice — trusa de bază a oricărui programator din lume!

În #strong[Partea a 3-a], Mochi îți deschide #strong[Laboratorul de Matematică Vizuală, Geometrie Plană și Probabilități] (#raw("geo_*") și #raw("rand_int")): vei desena hărți cu axe carteziene #raw("(X, Y)"), triunghiuri, dreptunghiuri și cercuri concentrice, constelații, animații cu mingea săltăreață și proiectul interactiv #strong[„Datul cu zarul” (1 zar și 2 zaruri)], plus #strong[Fișa Rapidă de Referință KlastScript]!

#pagebreak(weak: true)
#part_banner("Partea a 3-a: Matematică Vizuală, Geometrie Plană și Probabilități")

== Când numerele se transformă în desene!

Ți s-a întâmplat vreodată la ora de matematică să privești formule precum $a^2 + b^2 = c^2$ sau $P = 2 times (L + l)$ scrise pe tablă și să îți dorești #strong[să le vezi prinzând viață] în fața ochilor?

Iată un secret minunat: #strong[fiecare joc video, film de animație, hartă a stelelor, joc cu zaruri sau plan de arhitect este construit din matematică!] Când știi să programezi, coordonatele #raw("(x, y)") și numerele aleatoare nu mai sunt doar exerciții pe caiet — ele devin stele strălucitoare, triunghiuri, cercuri concentrice, animații în mișcare și experimente interactive pe care #emph[tu] le controlezi.

În #strong[Partea a 3-a], Mochi îți deschide ușile #strong[Laboratorului de Geometrie #raw("geo_*") și Probabilități] din KlastScript, urmat la final de o #strong[Fișă Rapidă de Referință (Cheat Sheet)] pe care o poți păstra lângă tastatură ori de câte ori inventezi programe noi!

#pagebreak(weak: true)
= Capitolul 9: Planul de coordonate — Vânătoare de comori cu #raw("(X, Y)")

#book_figure("../assets/ch8_treasure_axes.png", width: 96%)[Harta cu coordonate a lui Mochi: pornești din Originea #raw("(0, 0)"), mergi pe orizontală pe axa #raw("X"), apoi pe verticală pe axa #raw("Y")!]

== Lecția 9.1: Musca lui Descartes și harta cu coordonate

Acum aproape 400 de ani, matematicianul francez #strong[René Descartes] stătea întins în pat și urmărea cu privirea o muscă ce se așeza în diferite locuri pe tavanul camerei. El s-a întrebat: #emph[Cum i-aș putea explica unui prieten locul exact în care s-a oprit musca, folosind doar numere?]

Deodată, i-a venit o idee genială! Dacă alegi un punct central de plecare numit #strong[Originea #raw("(0, 0)")] și trasezi prin el două rigle perpendiculare, poți indica #strong[orice punct de pe o suprafață plană printr-o pereche de numere #raw("(x, y)")]:

+ #strong[#raw("x") (Orizontal / Stânga–Dreapta — Abscisa):] Câți pași mergi în lateral față de #raw("0").
  - #strong[#raw("+x") pozitiv] merge spre #strong[Dreapta] (Est).
  - #strong[#raw("-x") negativ] merge spre #strong[Stânga] (Vest).
+ #strong[#raw("y") (Vertical / Sus–Jos — Ordonata):] Câți pași urci sau cobori față de #raw("0").
  - #strong[#raw("+y") pozitiv] urcă în #strong[Sus] (Nord).
  - #strong[#raw("-y") negativ] coboară în #strong[Jos] (Sud).

În cinstea lui René Descartes, acest sistem de axe #raw("xOy") se numește în toată lumea #strong[Planul Cartezian de Coordonate]!

#did_you_know_box("Știați că?", [Regula Coridorului și a Liftului!])[Citește mereu #raw("(x, y)") în ordine alfabetică: #strong[mai întâi mergi pe coridor (#raw("X")), apoi urci sau cobori cu liftul (#raw("Y"))!] Dacă încurci #raw("(30, 10)") cu #raw("(10, 30)"), ajungi în două camere complet diferite.]

== Lecția 9.2: Pânza de înaltă rezoluție Braille, #raw("geo_axes") și #raw("geo_point")

#book_figure("../assets/vec_cartesian_plane_ro.svg", width: 98%)[Diagramă Vectorială: Planul Cartezian (X, Y), Cadranele I–IV și Traseul A → B → C]

=== Cum desenează KlastOS geometrie fină chiar în terminal

Stai puțin — cum poate o fereastră de terminal text să deseneze linii oblice netede și cercuri rotunde?!

KlastOS folosește un truc ingenios: fiecare căsuță de literă de pe ecran (#raw("8 × 16") pixeli) poate afișa un #strong[simbol Unicode Braille] alcătuit dintr-o grilă de #strong[#raw("2 × 4") puncte fine] (#raw("8") sub-pixeli independenți în fiecare caracter!). Astfel, o pânză de #strong[#raw("108 × 64")] ocupă doar #raw("54") de coloane pe #raw("16") rânduri în terminal, dar îți oferă #strong[6.912 sub-pixeli pătrați] de o claritate excelentă!

#emph[(Bonus: Dacă adaugi și #raw("canvas_open(\"Desenul Meu\")"), managerul de ferestre #raw("KlastWM") deschide în paralel și o fereastră grafică vectorială chiar lângă terminal!)]

Iată #strong[cele 4 comenzi de bază] pentru harta ta de coordonate:

+ #strong[#raw("canvas_create(latime, inaltime)")] — pregătește o foaie curată de desen (de ex. #raw("canvas_create(108, 64)")).
+ #strong[#raw("geo_axes(origine_x, origine_y, pas)")] — așază originea #raw("(0, 0)") la #raw("(54, 32)") (exact în mijlocul pânzei #raw("108 × 64")!), trasează axele #raw("X") și #raw("Y") cu gradații din #raw("pas") în #raw("pas") și activează coordonatele ca la matematică (#raw("+X") la dreapta, #raw("+Y") în sus!).
+ #strong[#raw("geo_point(x, y, eticheta)")] — marchează punctul #raw("(x, y)") și scrie lângă el litera (#raw("\"A\""), #raw("\"B\""), #raw("\"C\"")).
+ #strong[#raw("canvas_show()")] — afișează pânza înrămată pe ecran!

#safety_net_box("Plasă de siguranță", [„Am desenat punctele, am rulat scriptul și nu a apărut desenul!”])[Comenzile precum #raw("geo_point") și #raw("geo_line") schițează mai întâi în culise, pe o pânză pregătită în memorie. Nu uita să apelezi #strong[#raw("canvas_show()")] la final ca să ridici cortina și să afișezi desenul pe ecran! De asemenea, verifică să folosești coordonate care încap pe pânză (#raw("-50..+50") pe #raw("X") și #raw("-30..+30") pe #raw("Y") pentru o pânză #raw("108 × 64") centrată); punctele ieșite din cadru sunt decupate în siguranță, fără nicio eroare.]

````ks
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
````

#pagebreak(weak: true)
= Capitolul 10: Desenarea și măsurarea figurilor geometrice plane

#book_figure("../assets/ch9_shapes_compass.png", width: 96%)[Geometrie plană pe bancul de lucru al lui Mochi: triunghiuri, dreptunghiuri și cercuri concentrice]

== Lecția 10.1: Segmente și triunghiuri (#raw("geo_line"), #raw("geo_triangle"), #raw("geo_distance"), #raw("geo_triangle_area"))

Odată ce știi să așezi puncte în plan, poți construi orice figură geometrică!

=== Segmente de dreaptă și distanța lui Pitagora

- #strong[#raw("geo_line(x1, y1, x2, y2)")] unește două puncte printr-un segment perfect drept.
- #strong[#raw("geo_distance(x1, y1, x2, y2)")] măsoară lungimea segmentului dintre două puncte cu ajutorul #strong[Teoremei lui Pitagora]: \$$d = sqrt((x_2 - x_1)^2 + (y_2 - y_1)^2)$\$

#did_you_know_box("Știați că?", [Cum desenăm linii oblice fără numere cu virgulă!])[În 1962, inginerul #strong[Jack Bresenham] a inventat un algoritm uimitor care decide ce pixel trebuie aprins de-a lungul unei drepte folosind #emph[doar] adunări și scăderi cu numere întregi — fără nicio împărțire lentă cu zecimale! KlastOS folosește chiar algoritmul lui Bresenham în interiorul comenzilor #raw("geo_line") și #raw("geo_triangle").]

=== Explorarea triunghiurilor cu #raw("geo_triangle")

Comanda #strong[#raw("geo_triangle(ax, ay, bx, by, cx, cy)")] unește vârfurile #raw("A"), #raw("B") și #raw("C") pentru a forma $triangle A B C$:

- #strong[Perimetrul:] Suma lungimilor celor trei laturi (#raw("ab + bc + ca")) — lungimea gardului care înconjoară triunghiul!
- #strong[Aria:] Funcția #strong[#raw("geo_triangle_area(ax, ay, bx, by, cx, cy)")] calculează automat câte pătrățele cu latura #raw("1") încap în interiorul $triangle A B C$!

Hai să verificăm pe ecran două triunghiuri celebre de la ora de geometrie:

+ #strong[Triunghiul dreptunghic #raw("30-40-50")] (#raw("A(0, 0)"), #raw("B(40, 0)"), #raw("C(0, 30)")): Unghiul drept ($90 degree$) se află în #raw("A"). Observă cum $30^2 + 40^2 = 900 + 1600 = 2500 = 50^2$, deci ipotenuza #raw("geo_distance(40, 0, 0, 30)") este exact #strong[#raw("50")], Perimetrul $= 120$, iar Aria $= (40  times  30) / (2) = bold(600)$!
+ #strong[Triunghiul aproape echilateral pe grilă întreagă] (#raw("A(-20, -15)"), #raw("B(20, -15)"), #raw("C(0, 20)")): Toate cele trei laturi măsoară #strong[#raw("40")] de unități prin #raw("geo_distance")!

#book_figure("../assets/geo_braille_and_pixel_window.png", width: 96%)[#raw("/examples/ro/geometrie.ks") desenând $triangle A B C$ atât pe pânza Braille #raw("108×64") (stânga), cât și în fereastra vectorială #raw("KlastWM") (dreapta)]

#book_figure("../assets/geo_dialog_and_window.png", width: 96%)[Laturile $abs(A B), abs(B C), abs(C A)$, Perimetrul și Aria rezumate automat într-o fereastră #raw("dialog_msg")]

````ks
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
````

== Lecția 10.2: Pătrate, dreptunghiuri, cercuri și modele cu bucle (#raw("geo_rect"), #raw("geo_circle"))

#book_figure("../assets/vec_shapes_plate_ro.svg", width: 98%)[Diagramă Vectorială: Triunghiul Dreptunghic 30–40–50 (Stânga) și Cercuri Concentrice în Pătrat 50×50 (Dreapta)]

Hai să adăugăm în trusa noastră dreptunghiurile, pătratele și cercurile:

- #strong[#raw("geo_rect(x, y, latime, inaltime)")] — desenează un dreptunghi pornind din colțul #raw("(x, y)"), cu deschiderea #raw("latime") pe orizontală și #raw("inaltime") pe verticală.
  - Când #raw("latime == inaltime") (de exemplu #raw("geo_rect(-16, -16, 32, 32)")), obții un #strong[Pătrat] perfect centrat în jurul originii #raw("(0, 0)")!
  - #strong[#raw("geo_rect_perim(latime, inaltime)")] calculează $2 times ("lățime" + "înălțime")$.
  - #strong[#raw("geo_rect_area(latime, inaltime)")] calculează $"lățime" times "înălțime"$.
- #strong[#raw("geo_circle(cx, cy, raza)")] — desenează un cerc cu centrul în #raw("(cx, cy)"), unde fiecare punct de pe contur se află la distanța #raw("raza") față de centru!

#safety_net_box("Plasă de siguranță", [Cum centrezi un pătrat în jurul originii #raw("(0, 0)")!])[Observă că #raw("geo_circle(0, 0, 25)") pornește din #strong[centrul] #raw("(0, 0)"), pe când #raw("geo_rect(x, y, w, h)") pornește din #strong[colțul] #raw("(x, y)")! Ca să centrezi un pătrat cu latura #raw("50") exact în jurul lui #raw("(0, 0)"), așază-i colțul la jumătatea laturii spre stânga și în jos, la #strong[#raw("(-25, -25)")]: #raw("geo_rect(-25, -25, 50, 50)").]

=== Geometrie + Bucle #raw("for") = Artă Matematică!

Îți amintești bucla #raw("for") din #strong[Capitolul 6]? Privește cât de spectaculos arată #strong[cinci cercuri concentrice] (cercuri cu același centru #raw("(0, 0)") și raze crescătoare #raw("5, 10, 15, 20, 25")) încadrate într-un pătrat!

````ks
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
````

#pagebreak(weak: true)
= Capitolul 11: Laboratorul Vizual de Matematică și Șansă — 4 Proiecte Practice

== Proiectul 1: Calculatorul Interactiv de Geometrie

=== Ce vei construi

Hai să construim un adevărat #strong[Asistent Interactiv pentru Geometrie] (#raw("calculator_geo.ks"))!

+ Folosește #raw("dialog_choice") ca să alegi între #strong[Triunghi Dreptunghic], #strong[Dreptunghi] sau #strong[Cerc].
+ Îți cere dimensiunile cu #raw("input_num(...)") (folosind #raw("math_min") / #raw("math_max") astfel încât desenul la scară să încapă mereu impecabil pe pânza #raw("108 × 64")!).
+ Desenează figura aleasă #strong[la scară] pe axele carteziene (#raw("geo_axes")) ȘI afișează într-o fereastră #raw("dialog_msg") #strong[Perimetrul (sau Lungimea cercului)] și #strong[Aria]!

#emph[(Truc matematic pentru Cerc: Fiindcă lucrăm cu numere întregi rapide, folosim $pi approx 314 / 100$ — astfel Lungimea cercului $2 pi r approx (628 times r) / 100$, iar Aria $pi r^2 approx (314 times r times r) / 100$!)]

````ks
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
````

== Proiectul 2: Stele Căzătoare și Constelații

#book_figure("../assets/vec_lab_projects_ro.svg", width: 98%)[Diagramă Vectorială: Cele 7 Stele din Carul Mare și Vectorii Ricoșeului Mingii din Perete]

=== Ce vei construi

Observă ce se întâmplă când creezi o pânză #strong[fără] să apelezi #raw("geo_axes"): punctul #raw("(0, 0)") pornește din colțul din stânga-sus al unui cer înstelat (#raw("x") de la #raw("0") la #raw("107"), #raw("y") de la #raw("0") la #raw("63"))!

În #raw("constelatii.ks") îmbinăm:

- #strong[#raw("rand_int")] într-o buclă #raw("for") pentru a presăra #strong[18 stele sclipitoare] pe fundalul nopții.
- #strong[Liste paralele] #raw("stele_x") și #raw("stele_y") cu cele 7 stele celebre din constelația #strong[Carul Mare (#emph[Ursa Mare])], unite în ordine cu #raw("geo_line")!
- O #strong[stea căzătoare] strălucitoare (#raw("geo_circle") pentru nucleu + #raw("geo_line") pentru coada luminoasă) pe bolta cerească!

````ks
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
````

== Proiectul 3: Animație cu Mingea Săltăreață

=== Secretul din spatele desenelor animate și al jocurilor video!

Cum reușesc jocurile video să pună personajele și mingile în mișcare, când un ecran știe de fapt să afișeze doar imagini statice?

Desenând rapid o succesiune de #strong[cadre] (#emph[frames]) ușor diferite, făcând o mică pauză de o fracțiune de secundă cu #strong[#raw("sleep_ms(120)")], apoi desenând cadrul următor! Iată rețeta fizicii din bucla noastră #strong[#raw("while")]:

+ Păstrăm centrul mingii #raw("(mx, my)") și viteza ei #raw("(vx, vy)") — câte unități avansează pe orizontală și pe verticală la fiecare cadru.
+ La fiecare pas al buclei:
  - Curățăm pânza #raw("88 × 44") cu #raw("canvas_create"), desenăm pereții arenei #raw("geo_rect(1, 1, 85, 41)"), desenăm mingea #raw("geo_circle(mx, my, r)") și afișăm cadrul cu #raw("canvas_show()").
  - Deplasăm mingea: #raw("mx = mx + vx") și #raw("my = my + vy").
  - #strong[Ciocnirea cu peretele:] Dacă marginea mingii atinge peretele stâng sau drept, îi inversăm sensul orizontal (#raw("vx = -vx"))! Dacă atinge tavanul sau podeaua, îi inversăm sensul vertical (#raw("vy = -vy"))!

````ks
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
````

== Proiectul 4: Datul cu zarul (#raw("zaruri.ks")) — 1 Zar și Probabilitățile cu 2 Zaruri!

#book_figure("../assets/vec_dice_probability_ro.svg", width: 98%)[Piramida Probabilităților: Din 36 de Perechi de Zaruri, Suma 7 Are 6 Combinații, față de 1 pentru 2 sau 12!]

=== Partea 1 (Un zar) și Partea a 2-a (Misterul numărului norocos #raw("7")!)

Ai observat vreodată la jocurile de societate precum #emph[Catan] sau #emph[Monopoly] că, atunci când arunci două zaruri, suma #strong[#raw("7")] apare #emph[mult] mai des decât suma #strong[#raw("2")] („doi de unu”) sau suma #strong[#raw("12")] („dublă de șase”)? Oare este #raw("7") un număr fermecat — sau putem descoperi secretul matematic folosind #strong[#raw("rand_int(1, 6)")]?

Hai să construim propriul nostru #strong[Laborator al Zarurilor și Probabilităților] (#raw("zaruri.ks"), deja preinstalat pe cardul SD în #raw("/examples/ro/zaruri.ks")!):

+ #strong[Partea 1 — Aruncarea unui singur zar (#raw("1..6")) cu puncte ASCII (#raw("o")):]   Construim funcția reutilizabilă #raw("deseneaza_zar(fata)") care desenează pe ecran o față de zar pe 5 rânduri, cu punctele (#raw("o")) așezate exact ca pe un cub adevărat! La un singur zar, fiecare față #raw("1, 2, 3, 4, 5, 6") are #strong[exact aceeași șansă] ($1$ din $6$).
+ #strong[Partea a 2-a — Aruncarea a 2 zaruri și numărarea sumelor (#raw("2..12")):]   Cu #raw("dialog_choice"), alegi să arunci #strong[2 zaruri] de #raw("20") de ori (sau de #raw("60") de ori!) într-o buclă #raw("for"). La fiecare aruncare calculăm #raw("zar1 + zar2"), numărăm aparițiile fiecărei sume în lista #raw("aparitii") (#raw("aparitii[suma] = aparitii[suma] + 1")) și desenăm o diagramă cu bare #raw("#") chiar în terminal!

=== De ce iese suma #raw("7") de șase ori mai des decât #raw("2") sau #raw("12")?

Imaginează-ți că ai în mână #strong[un zar Roșu] și #strong[un zar Turcoaz]. Fiindcă fiecare zar are #raw("6") fețe, există $6  times  6 = bold(36)$ de perechi la fel de probabile:

- #strong[În câte moduri poți obține suma #raw("2")?] Într-un #strong[singur mod]: #raw("1 + 1")!
- #strong[În câte moduri poți obține suma #raw("12")?] Tot într-un #strong[singur mod]: #raw("6 + 6")!
- #strong[În câte moduri poți obține suma #raw("7")?] Numără-le — există #strong[6 moduri diferite]:   #raw("1 + 6"), #raw("2 + 5"), #raw("3 + 4"), #raw("4 + 3"), #raw("5 + 2") și #raw("6 + 1")!

Indiferent ce număr cade pe primul zar, pe al doilea zar există #emph[întotdeauna] o față-pereche care completează suma până la #raw("7")! Astfel, #raw("7") are #strong[6 șanse din 36] (adică 1 din 6 aruncări) — fiind #strong[de șase ori mai probabil] decât #raw("2") sau #raw("12")!

#did_you_know_box("Știați că?", [Generator hardware de hazard în Raspberry Pi!])[De unde scoate KlastOS numere cu adevărat imprevizibile? Cipul Raspberry Pi conține un #strong[Generator Hardware de Numere Aleatoare (#raw("HRNG"))] care măsoară vibrațiile termice microscopice ale electronilor din siliciu — ca și cum ar arunca milioane de monede microscopice în fiecare secundă!]

#safety_net_box("Plasă de siguranță", [De ce nu a ieșit #raw("7") pe locul întâi chiar la fiecare test de 20 de aruncări?])[Hazardul adevărat are mici fluctuații pe serii scurte! Dacă arunci o monedă de 4 ori, poți prinde ușor de 3 ori „cap” și o dată „pajură”. În #raw("20") de aruncări, sumele vecine #raw("6") sau #raw("8") (care au câte #raw("5") combinații fiecare!) pot uneori să întreacă suma #raw("7"). Încearcă însă varianta cu #strong[#raw("60 de aruncări")] din #raw("zaruri.ks") și vei vedea cum graficul cu bare capătă forma unui munte cu vârful chiar în jurul numerelor #raw("6, 7, 8")!]

````ks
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
````

#pagebreak(weak: true)
= Anexă: Fișa Rapidă de Referință KlastScript

#did_you_know_box("Știați că?", [Fișa ta de pilotaj lângă tastatură!])[Păstrează această pagină la îndemână! Toate scurtăturile din #raw("KlastWM"), comenzile pentru fișiere, cuvintele-cheie, ferestrele de dialog, funcțiile pentru liste și comenzile #raw("geo_*") din #strong[KlastScript v0.1 „Mochi”] sunt rezumate mai jos.]

== 1. Scurtături #raw("KlastWM"), Fișiere, Terminal și #raw("KlastEdit")

#book_table(columns: (38%, 62%), header: ([Acțiune], [Comandă sau Tastă],),
    [Schimbă fereastra / Modul Monocle],
    [#strong[#raw("Alt+Tab")] #emph[(fereastra următoare)]  •  #strong[#raw("Alt+M")] #emph[(ecran complet)]],
    [Deschide terminal / Închide fereastra],
    [#strong[#raw("Alt+Enter")] #emph[(terminal)]  •  #strong[#raw("Alt+Q")] #emph[(închidere fereastră)]],
    [Vezi sau creează fișiere și dosare],
    [#raw("ls")  •  #raw("ls /examples/ro")  •  #raw("cat fisier.txt")  •  #raw("mkdir /jocuri")],
    [Copiază sau șterge un fișier],
    [#raw("cp a.ks rezerva.ks")  •  #raw("rm rezerva.ks")],
    [Insigna sistemului cu Mochi],
    [#raw("klastfetch")],
    [Deschide editorul de cod],
    [#raw("edit programul_meu.ks")],
    [Scrie cod în #raw("KlastEdit")],
    [Apasă #strong[#raw("i")] (#raw("-- INSERT --")), scrie codul, apoi #strong[#raw("Esc")] (#raw("-- NORMAL --"))],
    [Salvează și închide],
    [Tastează #strong[#raw(":wq")] + #strong[#raw("Enter")] #emph[(sau #raw(":w") salvare, #raw(":q!") ieșire fără salvare, #raw("Tab") bara de sus)]],
    [Rulează un program #raw(".ks")],
    [#raw("run programul_meu.ks") #emph[(sau #raw("run --bg programul_meu.ks") în fundal)]],
    [Mod interactiv linie cu linie],
    [#raw("repl") #emph[(scrie #raw("exit") pentru a reveni la #raw("klastos>"))]],
    [Oprește orice script în execuție],
    [#strong[#raw("Ctrl+C")]]
)

== 2. Sintaxa de bază și operatorii

#book_table(columns: (26%, 30%, 44%), header: ([Concept], [Sintaxă], [Explicație],),
    [#strong[Comentariu]],
    [#raw("-- notiță pentru oameni")],
    [Notiță ignorată de calculator],
    [#strong[Creare variabilă]],
    [#raw("let age = 11")],
    [Creează variabila #raw("age")],
    [#strong[Modificare variabilă]],
    [#raw("age = age + 1")],
    [Modifică valoarea din cutiuță],
    [#strong[Tipuri de date]],
    [#raw("42"), #raw("\"text\""), #raw("true")/#raw("false"), #raw("[1, 2]"), #raw("null")],
    [#raw("Int"), #raw("String"), #raw("Bool"), #raw("List"), #raw("Null")],
    [#strong[Operatori matematici]],
    [#raw("+"), #raw("-"), #raw("*"), #raw("/"), #raw("%")],
    [Adunare, scădere, înmulțire, împărțire întreagă, rest (#raw("%"))],
    [#strong[Comparare]],
    [#raw("=="), #raw("!="), #raw("<"), #raw(">"), #raw("<="), #raw(">=")],
    [Egal, diferit, mai mic, mai mare, mai mic/egal, mai mare/egal],
    [#strong[Operatori logici]],
    [#raw("and"), #raw("or"), #raw("not")],
    [Ambele adevărate (#emph[și]), cel puțin una (#emph[sau]), negare (#emph[nu])],
    [#strong[Decizie (#raw("if"))]],
    [#raw("if c1 then ... elseif c2 then ... else ... end")],
    [Ramificație logică],
    [#strong[Bucla #raw("while")]],
    [#raw("while cond do ... end")],
    [Repetă cât timp condiția e adevărată],
    [#strong[Bucla #raw("for") (interval)]],
    [#raw("for i in 1..=10 do ... end")],
    [Numără de la #raw("1") la #raw("10") (#raw("0..n") se oprește la #raw("n - 1"))],
    [#strong[Bucla #raw("for") (listă)]],
    [#raw("for item in list do ... end")],
    [Parcurge elementele listei],
    [#strong[Controlul buclei]],
    [#raw("break")  •  #raw("continue")],
    [Ieșire anticipată din buclă / Salt la pasul următor],
    [#strong[Funcție (#raw("func"))]],
    [#raw("func add(a, b) return a + b end")],
    [Funcție reutilizabilă cu rezultat]
)

== 3. Consolă, Liste, Matematică și Ferestre TUI

#book_table(columns: (32%, 20%, 48%), header: ([Funcție], [Returnează], [Ce face],),
    [#raw("print(x)")],
    [#raw("Null")],
    [Afișează un text sau o valoare în terminal],
    [#raw("input(prompt)")],
    [#raw("String")],
    [Citește un răspuns text de la tastatură],
    [#raw("input_num(prompt)")],
    [#raw("Int")],
    [Citește un număr întreg (reîntreabă la eroare!)],
    [#raw("dialog_msg(title, msg)")],
    [#raw("Null")],
    [Fereastră TUI de mesaj cu buton #raw("[ OK ]")],
    [#raw("dialog_ask(title, q)")],
    [#raw("String")],
    [Fereastră TUI cu câmp de răspuns text],
    [#raw("dialog_choice(t, q, list)")],
    [#raw("Int")],
    [Meniu cu săgeți; returnează indexul #raw("0..len-1")],
    [#raw("str(val)") / #raw("int(val)")],
    [#raw("String")/#raw("Int")],
    [Transformă în text / număr întreg],
    [#raw("len(x)")],
    [#raw("Int")],
    [Numărul de elemente din listă sau litere din text],
    [#raw("push(list, item)")],
    [#raw("List")],
    [Returnează lista cu #raw("item") adăugat la final],
    [#raw("rand_int(min, max)")],
    [#raw("Int")],
    [Număr aleatoriu între #raw("min") și #raw("max") (inclusiv)],
    [#raw("math_abs(n)") / #raw("math_sqrt(n)")],
    [#raw("Int")],
    [Modulul $abs(n)$ / Rădăcina pătrată întreagă $floor(sqrt(n))$],
    [#raw("math_min(a, b)") / #raw("math_max(a, b)")],
    [#raw("Int")],
    [Minimul / Maximul dintre două numere],
    [#raw("sleep_ms(ms)")],
    [#raw("Null")],
    [Pauză cooperativă de #raw("ms") milisecunde (#raw("1000") = 1s)]
)

== 4. Geometrie Plană și Pânză (#raw("canvas_*") & #raw("geo_*"))

#book_table(columns: (38%, 62%), header: ([Funcție], [Ce face],),
    [#raw("canvas_create(w, h)")],
    [Creează și curăță pânza TUI de #raw("w × h") sub-pixeli (#raw("16..240 × 16..160"))],
    [#raw("canvas_mode(\"braille\")")],
    [Alege modul fin Braille #raw("2×4") (sau #raw("\"ascii\"") cu #raw("# * . - | +"))],
    [#raw("canvas_open(title)")],
    [Deschide o fereastră grafică paralelă în #raw("KlastWM")],
    [#raw("canvas_show()")],
    [Afișează desenul geometric pe ecran],
    [#raw("geo_axes(ox, oy, step)")],
    [Trasează axele #raw("xOy") cu originea în #raw("(ox, oy)") și gradații],
    [#raw("geo_point(x, y, label)")],
    [Marchează punctul #raw("(x, y)") cu eticheta sa (#raw("\"A\""), #raw("\"B\""))],
    [#raw("geo_line(x1, y1, x2, y2)")],
    [Desenează segmentul dintre #raw("(x1, y1)") și #raw("(x2, y2)")],
    [#raw("geo_triangle(x1,y1, x2,y2, x3,y3)")],
    [Desenează triunghiul determinat de cele trei vârfuri],
    [#raw("geo_rect(x, y, w, h)")],
    [Desenează dreptunghiul #raw("w × h") pornind din #raw("(x, y)")],
    [#raw("geo_circle(cx, cy, r)")],
    [Desenează cercul cu centrul #raw("(cx, cy)") și raza #raw("r")],
    [#raw("geo_distance(x1, y1, x2, y2)")],
    [Calculează distanța dintre două puncte (Pitagora)],
    [#raw("geo_triangle_area(x1,y1, x2,y2, x3,y3)")],
    [Calculează aria triunghiului $triangle A B C$],
    [#raw("geo_rect_area(w, h)") / #raw("geo_rect_perim(w, h)")],
    [Calculează aria ($w dot h$) / perimetrul ($2 (w + h)$) dreptunghiului]
)

#emph[(Avanpremieră Hardware: Ești gata să conectezi LED-uri și butoane reale la Raspberry Pi? KlastScript include și #raw("gpio_mode(pin, \"OUTPUT\")"), #raw("gpio_write(pin, 1)") și #raw("gpio_read(pin)") — încearcă #raw("run /examples/ro/led_intermitent.ks")!)]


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
      sketchpad_page()
    }
  }
}
