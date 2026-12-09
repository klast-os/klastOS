// Auto-generated Blurb 5x8 in (127 x 203.2 mm) Print-Ready Typst Book Manuscript
// Edition: EN

#let body_font = sys.inputs.at("body_font", default: "Helvetica Neue")
#let emoji_font = sys.inputs.at("emoji_font", default: "Apple Color Emoji")
#let use_native_emoji = sys.inputs.at("has_emoji", default: "1") == "1"
#let book_title_str = "Discovering Programming with KlastScript & Mochi"

#set document(
  title: "Discovering Programming with KlastScript & Mochi",
  author: "KlastOS Project Contributors",
)

#set text(
  font: if use_native_emoji { (body_font, emoji_font) } else { body_font },
  size: 10.5pt,
  fill: luma(14),
  lang: "en",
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
    #text(size: 10.5pt, weight: "bold", fill: luma(35))[Mochi's Explorer Notes & Coordinate Sketchpad]
    #v(0.8mm)
    #text(size: 8.3pt, style: "italic", fill: luma(85))[Use this dotted coordinate grid to sketch algorithms, variables, and (X, Y) plane shapes!]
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
    #text(size: 6.1pt, weight: "bold", tracking: 0.65pt, fill: rgb("#2F7D80"))[FOR YOUNG EXPLORERS AGED 9–14 • BARE-METAL RASPBERRY PI EDITION]
    #v(3mm)
    #line(length: 44mm, stroke: 0.9pt + rgb("#E5A446"))
    #v(5mm)
    #text(size: 19pt, weight: "bold", fill: rgb("#231C18"))[Discovering Programming with KlastScript & Mochi]
    #v(3.5mm)
    #text(size: 10.5pt, style: "italic", fill: rgb("#5C4A3E"))[A Hands-On Guide to Algorithms, Geometry, and Creative Coding on KlastOS]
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
  
#text(size: 11.5pt, weight: "bold")[Discovering Programming with KlastScript & Mochi] \
#text(size: 9pt, style: "italic", fill: luma(60))[A Hands-On Guide to Algorithms, Geometry, and Creative Coding on KlastOS]

#v(2.5mm)
#text(size: 8.3pt)[
  *First Print Edition* — KlastOS v0.1 "Mochi" Educational Series \
  *Print Format:* Blurb Trade Book 5 × 8 in (127 × 203.2 mm), 300 DPI Illustrated Edition \
  *Published by:* The KlastOS Open-Source Project Contributors
]

#v(3mm)
#line(length: 100%, stroke: 0.5pt + luma(150))
#v(2.5mm)

#text(size: 9pt, weight: "bold")[Dual Open Licensing — Built to Be Shared, Printed & Remixed]

#v(1.5mm)
#block(fill: luma(245), stroke: 0.5pt + luma(170), radius: 3pt, inset: 3mm, width: 100%)[
  #text(size: 8.3pt)[
    *1. Book Text, Diagrams & Original Illustrations — CC BY-SA 4.0* \
    © 2026 KlastOS Project Contributors. Except where otherwise noted, all instructional text, diagrams, and Mochi textbook illustrations in this volume are licensed under the *Creative Commons Attribution-ShareAlike 4.0 International License (`CC BY-SA 4.0`)*: \
    #link("https://creativecommons.org/licenses/by-sa/4.0/")[#raw("https://creativecommons.org/licenses/by-sa/4.0/")] \
    `CC BY-SA 4.0` is officially one-way compatible with `GNU GPLv3`, allowing seamless integration between educational documentation and free software projects.
  ]
]

#v(1.8mm)
#block(fill: luma(245), stroke: 0.5pt + luma(170), radius: 3pt, inset: 3mm, width: 100%)[
  #text(size: 8.3pt)[
    *2. Source Code, KlastScript Examples & KlastOS — GNU GPLv3* \
    © 2026 KlastOS Project Contributors. All *KlastScript* (`.ks`) example programs printed in this book, the *KlastOS* operating system microkernel, and the official *Mochi* mascot software assets are free software licensed under the *GNU General Public License v3.0 or later (`GNU GPLv3`)*: \
    #link("https://www.gnu.org/licenses/gpl-3.0.html")[#raw("https://www.gnu.org/licenses/gpl-3.0.html")]
  ]
]

#v(2.2mm)
#text(size: 8.1pt, fill: luma(35))[
  *Your Freedoms as a Reader, Teacher, or Student:* You are warmly encouraged to copy, print classroom handouts, translate, adapt, and remix both this textbook and every `.ks` program inside it—for school clubs, Makerspaces, or commercial editions—provided you credit the *KlastOS Project & Mochi Mascot* and share your adaptations under the same free licenses (`CC BY-SA 4.0` for text/art and `GNU GPLv3+` for code).

  #v(1.5mm)
  *Trademarks:* Raspberry Pi is a trademark of Raspberry Pi Ltd. ZX Spectrum and Commodore 64 are historical trademarks of their respective holders, referenced solely for educational computing history.
]

]

// ============================================================================
// PAGE 3+: AUTOMATIC TABLE OF CONTENTS
// ============================================================================
#pagebreak()
#block(width: 100%)[
  #set par(justify: false)
  #text(size: 15pt, weight: "bold")[Contents]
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
#part_banner("Part 1: Stories, Pioneers, Your Workspace & First Interactive Programs")

== Welcome, Explorer!

Hi there! My name is #strong[Mochi], and I live inside your Raspberry Pi.

Have you ever wondered how video games know when your character jumps, how robots follow lines on the floor, or how smartphones send messages across the planet? None of it is magic—every single machine is following instructions written by curious people just like you.

In this book, you won't just #emph[use] a computer. You will talk directly to #strong[KlastOS], master its keyboard-driven workspace, organize your own files, and write real programs in #strong[KlastScript]! You don't need any experience to start—just curiosity and a keyboard.

#pagebreak(weak: true)
= Chapter 1: How Humans Taught Machines to Think

#book_figure("../assets/ch1_history_pioneers.png", width: 96%)[From brass gears and punched cards to Mochi and your Raspberry Pi]

== 1.1 What Is an Algorithm?

Here is a secret that surprises almost everyone at first: #strong[computers are not clever on their own.]

A computer cannot guess what you mean, and it never improvises. Instead, it has two superpowers:

+ It follows instructions #strong[superhumanly fast] (millions of steps every second!).
+ It never gets tired or bored.

To get a computer to help us, we give it an #strong[algorithm] #emph[(pronounced AL-go-ri-thm)]. That big word actually means something you already use every single day: #strong[a clear, step-by-step list of instructions to solve a problem or finish a task.]

#did_you_know_box("Did You Know?", [Where the Word "Algorithm" Comes From])[Over 1,200 years ago, a brilliant mathematician named #strong[Al-Khwarizmi] lived in Baghdad and wrote clear, step-by-step recipes for solving arithmetic problems by hand. Centuries later, when his books were translated into Latin, his name became #emph[Algoritmi]—giving us the modern word #strong[algorithm]!]

Think about three everyday algorithms you already know:

- #strong[A Pancake Recipe:]
  + Crack 2 eggs into a bowl.
  + Add milk and flour, then whisk until smooth.
  + Heat the pan and pour one ladle of batter.
  + Wait until bubbles appear, then flip!   #emph[(What happens if you swap steps 1 and 3 and crack unwhisked eggs onto a cold counter? Disaster! Order matters in an algorithm.)]
- #strong[Tying Your Shoelaces:] Your fingers do it almost without thinking. Yet imagine explaining it out loud over the phone to a friendly robot wearing sneakers for the very first time: #emph["Cross the left lace over the right lace, tuck it underneath, pull snug, fold a loop..."] Every tiny motion is a step!
- #strong[Treasure-Map Directions:] #emph["Start at the old oak tree. Walk 12 steps north. Turn right at the round rock. Dig 30 centimeters down."] Clear steps lead straight to the treasure; vague steps leave everyone lost.

When we write an algorithm in a language a computer understands—like #strong[KlastScript]—we call that algorithm a #strong[program] (or #strong[code]).

#safety_net_box("Safety Net", [Mochi's Toast Test])[If you tell a human #emph["Put butter on the toast,"] they automatically pick up a butter knife. If you told a literal robot #emph["Put butter on the toast,"] it might drop the entire wrapped brick of butter onto the bread! Don't worry if your computer ever does something unexpected—it isn't broken; it's just following your steps literally. Break big ideas into small, crystal-clear steps!]

== 1.2 The Pioneers Who Imagined Modern Computers

Computers didn't appear overnight. They were dreamed up across two centuries by imaginative inventors, mathematicians, and tinkerers:

=== Ada Lovelace (1815–1852) — The World's First Programmer

In the 1830s—long before homes had electricity!—British inventor #strong[Charles Babbage] designed an astonishing steam-powered machine made of thousands of brass gears called the #strong[Analytical Engine]. Inspired by mechanical weaving looms that used #strong[punched cards] (stiff paper cards with holes) to weave patterns into silk, Babbage's machine was meant to read instructions from cards too.

Babbage's friend, the brilliant young mathematician #strong[Ada Lovelace], studied the blueprints and realized something even Babbage hadn't fully seen. In 1843, she wrote a complete step-by-step table of instructions for the machine—#strong[the first computer program in human history], nearly a century before the first electronic computer was ever built! Even more amazingly, Ada predicted that if numbers could stand for musical notes or letters, machines like this would one day compose music and create graphics, not just calculate math tables.

=== Alan Turing (1912–1954) — The Universal Machine

For a long time, machines could do only #strong[one] job: a music box played melodies, an adding machine added numbers, and a typewriter typed letters.

In 1936, 24-year-old mathematician #strong[Alan Turing] asked a bold question: #emph[Could we build ONE machine that can imitate ANY other machine?] On paper, he imagined a simple device reading and writing symbols along a long paper tape according to a table of rules. He proved that this #strong[Universal Machine] could solve #emph[any] computable problem—all you had to do was swap the instructions on the tape! Every laptop, phone, and Raspberry Pi today is a real-life universal Turing machine: change the program, and the exact same chip turns from a chessboard into a paint studio or a web browser.

=== Grace Hopper (1906–1992) — Human-Readable Code & The First "Bug"

The earliest electronic computers of the 1940s filled entire rooms, hummed with vacuum tubes, and had to be programmed using exhausting strings of raw numbers and switches.

Computer scientist and Navy Rear Admiral #strong[Grace Hopper] had a revolutionary idea: #emph[Why force humans to speak in machine numbers when the computer itself could translate English words into machine codes?] Against skeptics who told her computers could "only do arithmetic," she built the #strong[first compiler] in 1952—a program that translates readable words (#raw("print"), #raw("if"), #raw("repeat")) into binary instructions for the processor. Every friendly programming language, including #strong[KlastScript], follows the trail Grace Hopper blazed!

#did_you_know_box("Did You Know?", [The Real Moth Behind the First Computer "Bug"!])[On #strong[September 9, 1947], when the giant #strong[Harvard Mark II] computer started giving wrong math answers, Grace Hopper's engineering team peered inside its clicking switches and discovered a #strong[real moth] trapped inside Relay \#70! They taped the moth into their paper logbook with the note #emph["First actual case of bug being found"] (you can still see that exact page in the Smithsonian Museum!). Ever since, mistakes in code are called #strong[bugs], and fixing them is called #strong[debugging].]

== 1.3 Early Home Computers: Booting Straight into Code!

Until the late 1970s, computers belonged only to universities, space agencies, and big factories. Then came a wonderful revolution: #strong[home microcomputers] small enough to sit on a bedroom desk and plug right into the family television!

In the 1980s and early 1990s, millions of kids grew up with legendary machines:

- #strong[ZX Spectrum] — a tiny black British computer famous for its soft rubber keys and bright diagonal rainbow stripe.
- #strong[Commodore 64] — a chunky beige keyboard-computer with unforgettable synthesizer music.
- #strong[The Romanian HC Family (#raw("HC-85"), #raw("HC-90"), #raw("HC-91"), #raw("HC-2000"))] — built in Bucharest (at ICE Felix) and compatible with the ZX Spectrum! Kids loaded games and their own drawings from ordinary #strong[audio cassette tapes], listening to high-pitched chirps and whistles while colorful stripes danced around the TV border!

What made all of those machines magical? #strong[The instant you flipped the power switch, they booted straight into a programming language.] There were no pop-up ads, no maze of menus, and no mystery about how the screen worked—just a blinking cursor inviting #emph[you] to type a command, draw a circle, or invent a game.

#strong[KlastOS] was built in that exact spirit! When your Raspberry Pi boots KlastOS, there are no bulky layers hiding the machine from you. Within two seconds, #strong[Mochi] hands you the keys to the screen, the keyboard, and even the real metal hardware pins on the board.

#pagebreak(weak: true)
= Chapter 2: Meeting Mochi & KlastOS

== 2.1 What Happens When You Turn On Your Raspberry Pi?

#book_figure("../assets/boot_splash.png", width: 78%)[Mochi greeting you on the native KlastOS boot splash screen]

The moment you plug power into your Raspberry Pi, a super-fast chain reaction takes place in less than two seconds:

+ #strong[Waking Up the Brain:] Electricity reaches the ARM processor chip in the center of the green board. It immediately checks the microSD card and loads #strong[KlastOS] (#raw("kernel8.img") or #raw("kernel.img")) straight into memory.
+ #strong[Mochi Lights Up the Screen:] KlastOS talks to the graphics chip, switches on your monitor, and displays #strong[Mochi's Midnight Boot Splash] while preparing your workspace.
+ #strong[Assembling the Team of Actors:] Instead of running one giant tangled blob of code, KlastOS works like a friendly #strong[team of specialists called Actors].

Imagine a busy kitchen: if one chef tries to chop vegetables, bake bread, answer the phone, and wash plates all at the same time, one burnt pancake stops the whole restaurant! Instead, KlastOS hires dedicated #strong[Actors], each with its own #strong[mailbox]:

- #strong[#raw("StorageActor")] — the librarian who reads and saves your #raw(".ks") files on the SD card.
- #strong[#raw("CompositorActor") (#raw("KlastWM"))] — the artist who neatly tiles windows side by side on your screen.
- #strong[#raw("ShellActor")] — your command desk (#raw("klastos>")), listening to your keyboard.
- #strong[#raw("GpioActor")] — the safety guardian of the Raspberry Pi's metal pins.
- #strong[#raw("ScriptActor")] — the energetic runner launched whenever #emph[you] run a #strong[KlastScript] program!

#safety_net_box("Safety Net", [You Can Never Freeze KlastOS!])[Because KlastOS Actors talk politely through mailboxes and share turns cooperatively, even if you write a crazy loop that runs forever, #strong[your Raspberry Pi will never lock up!] You can always press #strong[#raw("Ctrl+C")] to stop your running script cleanly and return straight to #raw("klastos>").]

== 2.2 Exploring the Terminal & #raw("KlastEdit")

#book_figure("../assets/desktop_tiling.png", width: 96%)[KlastOS tiling the Shell terminal, KlastEdit code editor, and documentation side by side]

Once KlastOS finishes booting, you will see the #strong[Terminal] window with a prompt that looks like this:

#raw("klastos> ")

That prompt is KlastOS saying: #emph["I'm listening! What would you like me to do?"] Try typing any of these handy starter commands and pressing #strong[#raw("Enter")]:

#book_table(columns: (38%, 62%), header: ([Command], [What it does],),
    [#raw("help")],
    [Lists all built-in KlastOS terminal commands.],
    [#raw("klastfetch")],
    [Displays Mochi's badge alongside your Raspberry Pi's memory, uptime, and CPU info!],
    [#raw("ls")],
    [Lists the files in your current folder (#raw("ls /examples/en") shows the pre-installed English demo scripts!).],
    [#raw("edit hello.ks")],
    [Opens #raw("hello.ks") inside #strong[#raw("KlastEdit")], your built-in code editor.],
    [#raw("run hello.ks")],
    [Runs your KlastScript program!],
    [#raw("repl")],
    [Opens an instant live KlastScript playground (#raw("ks> ")). Type #raw("exit") to leave.]
)

== 2.3 Creating & Running Your First #raw(".ks") File

=== Step-by-Step in #raw("KlastEdit")

Every KlastScript program lives in a text file ending in #strong[#raw(".ks")] (short for #strong[K]last#strong[S]cript). Let's create one right now in #strong[4 easy steps]:

+ #strong[Open the Editor:] At #raw("klastos>"), type:
  ````txt
  edit hello.ks
  ```` and press #strong[#raw("Enter")]. The #raw("KlastEdit") window opens!
+ #strong[Switch to Insert Mode (#raw("i")):] #raw("KlastEdit") has two modes so your hands never have to leave the keyboard:
  - #strong[Normal Mode] #emph[(for moving around and saving)] — active when you first open a file.
  - #strong[Insert Mode] #emph[(for typing code)] — press the #strong[#raw("i")] key, and watch the bottom bar change to #raw("-- INSERT --").   Now type your line of code:
  ````ks
  print("Hello from Mochi!")
  ````
+ #strong[Save & Close (#raw("Esc"), then #raw(":wq")):]
  - Press #strong[#raw("Esc")] to switch back to #raw("-- NORMAL --") mode.
  - Type #strong[#raw(":wq")] (which stands for #strong[w]rite to SD card + #strong[q]uit) and press #strong[#raw("Enter")].
+ #strong[Run Your Program:] Back at #raw("klastos>"), type:
  ````txt
  run hello.ks
  ```` and press #strong[#raw("Enter")]. Congratulations—you just wrote, saved, and executed a real program on bare-metal hardware!

#safety_net_box("Safety Net", [Stuck in #raw("KlastEdit")? #raw("Esc") Is Your Magic Parachute!])[If #raw("KlastEdit") isn't typing letters when you press keys, you are simply in #raw("-- NORMAL --") mode—press #strong[#raw("i")] to start typing! And if you ever want to stop typing or cancel a command, press #strong[#raw("Esc")] to land safely back in #raw("-- NORMAL --") mode. Made a mess you don't want to keep? Press #raw("Esc"), type #strong[#raw(":q!")] + #raw("Enter"), and #raw("KlastEdit") closes without changing your saved file.]

#did_you_know_box("Did You Know?", [Instant Experiments with #raw("repl")])[Want to test a single line of KlastScript without creating a file? Type #raw("repl") at #raw("klastos>"). You'll see a #raw("ks> ") prompt where KlastScript runs every line the instant you press #raw("Enter") (try typing #raw("print(2 + 2)")!). Type #raw("exit") whenever you want to return to #raw("klastos>").]

#pagebreak(weak: true)
= Chapter 3: Navigating #raw("KlastWM") & Understanding Files and Folders

Before we build bigger programs, let's take a five-minute tour of your #strong[desk] (#raw("KlastWM"), the window manager that arranges your screen) and your #strong[filing cabinet] (the files and folders stored on your microSD card). Once you know these two secrets, moving around KlastOS feels like flying a spaceship!

== 3.1 Part A — How #raw("KlastWM") Works (Tiling vs. Overlapping Windows)

If you have used #strong[Windows] or #strong[macOS] on a family laptop, or tapped apps on a #strong[phone or tablet], you already know two ways screens organize apps:

- #strong[Laptops (Windows / macOS) use #emph[overlapping] windows:] New windows pile right on top of old ones, like loose sheets of paper tossed onto a messy desk. You have to grab a mouse, hunt for title bars, and drag windows out of the way just to read your notes underneath!
- #strong[Phones & Tablets show #emph[one app] at a time:] You tap touch icons and swipe back and forth because the screen is small.

#strong[#raw("KlastWM")] (#emph[Klast Window Manager]) works in a third, super-smart way called a #strong[Tiling Window Manager]!

Think of a neat #strong[Bento lunchbox] or ceramic tiles arranged on a table:

+ When #strong[one] window is open (your #raw("Shell") terminal), #raw("KlastWM") gives it the #strong[entire desk].
+ Open a #strong[second] window (like #raw("edit hello.ks")), and #raw("KlastWM") automatically splits the screen #strong[side by side]—keeping your main #strong[Master] window on the left (#raw("56%") width) and placing the new window in the #strong[Stack] column on the right (#raw("44%") width)!
+ Open a #strong[third] window (like #raw("klast /manual/en/01_story_and_basics.md")), and the right column neatly divides into upper and lower tiles so you can read this book, edit your code, and run it in the terminal #strong[all at the same time, with zero hidden windows!]

#ascii_diagram("+-------------------------------------------------------------------+
| [1:klast] []= TILING  1:shell  *2:KlastEdit  3:klast | Heap | Up  | <- Top Bar
+-------------------------------------+-----------------------------+
| [#1] shell - KlastOS Terminal       | *[#2] KlastEdit - hello.ks  |
|                                     | [ Save | Reload | Exec |.. ]|
| klastos> edit hello.ks              |   1 | print(\"Hi Mochi!\")    |
| klastos> run hello.ks               |   2 |                       |
| Hi Mochi!                           +-----------------------------+
| klastos> _                          | [#3] klast - Manual Reader  |
|                                     | Chapter 3: KlastWM & Files  |
|        MASTER TILE (56%)            |      STACK TILES (44%)      |
+-------------------------------------+-----------------------------+")

#did_you_know_box("Did You Know?", [Why Space Centers & Pro Engineers Use Tiling Screens])[Mission-control engineers, train dispatchers, and many software developers prefer tiling window managers because #strong[nothing important can ever hide behind another pop-up], and keeping both hands on the keyboard is up to three times faster than reaching back and forth for a mouse!]

== 3.2 Your #raw("KlastWM") Keyboard Cheat-Sheet & Status Bars

In #raw("KlastWM"), the window currently listening to your keyboard has a #strong[bright glowing border] and an asterisk #strong[#raw("*")] next to its tab in the #strong[Top Status Bar]. Here is your complete keyboard pilot's card:

#book_table(columns: (38%, 62%), header: ([Shortcut / Bar], [What It Does],),
    [#strong[#raw("Alt+Tab")]],
    [#strong[Switch Focus:] Jumps the glowing focus border from one open window tile to the next #emph[(Tip: #raw("Ctrl+N") also switches focus over serial connections!)].],
    [#strong[#raw("Alt+M")]],
    [#strong[Toggle Monocle Mode:] Zooms your active window to #strong[full screen] (#raw("[M] MONOCLE")), and presses #strong[#raw("Alt+M")] again to snap back to side-by-side tiles (#raw("[]= TILING")) #emph[(Tip: #raw("Ctrl+T") works over serial too!)].],
    [#strong[#raw("Alt+Enter")]],
    [#strong[Open / Focus Terminal:] Opens or jumps straight to a #raw("klastos>") terminal prompt so you can run a command anytime.],
    [#strong[#raw("Alt+Q")]],
    [#strong[Close Active Window:] Cleanly closes the focused app window #emph[(you can also press #raw("q") in #raw("klast") or #raw(":q") in #raw("KlastEdit"))].],
    [#strong[Top Status Bar]],
    [Shows your workspace (#raw("1:klast")), current layout (#raw("[]= TILING") or #raw("[M] MONOCLE")), numbered window tabs (#raw("*") = focused), plus live CPU, memory (#raw("Heap")), and uptime on the right!],
    [#strong[#raw("KlastEdit") Command Bar]],
    [Inside #raw("KlastEdit"), press #strong[#raw("Tab")] (in #raw("-- NORMAL --") mode) to highlight the top #strong[#raw("[ Save | Reload | Exec | Close ]")] bar, choose an action with #raw("Left") / #raw("Right") arrows, and press #strong[#raw("Enter")]!]
)

#safety_net_box("Safety Net", ["I Pressed #raw("Alt+M") and My Other Windows Vanished!"])[Take a deep breath—nothing was closed or deleted! Look at the top-left status bar: when it says #strong[#raw("[M] MONOCLE")], #raw("KlastWM") is holding a magnifying glass over #emph[one] full-screen window while your other windows wait safely behind it (you can still see all their tab names in the top bar!). Press #strong[#raw("Alt+M")] again anytime to see every tile side by side.]

== 3.3 Part B — Files, Folders & The File System Cabinet

Whenever you write an awesome KlastScript game and turn off your Raspberry Pi for dinner, how does your Pi still remember every single line tomorrow morning?

Thanks to three everyday heroes stored on your microSD card:

+ #strong[A File — A Digital Notebook Page:]   Every program, story, or note you save is a #strong[file]. A file's name usually has two parts separated by a dot (#raw(".")):
  - The #strong[name] you chose (#raw("hello"), #raw("dice"), #raw("welcome")), plus
  - The #strong[extension] after the dot, which tells KlastOS what #emph[kind] of page lay inside:
  - #strong[#raw(".ks")] — a runnable #strong[KlastScript] program (#raw("hello.ks"), #raw("dice.ks"))
  - #strong[#raw(".txt")] — a plain text note (#raw("welcome.txt"))
  - #strong[#raw(".md")] — a formatted #strong[Markdown] chapter or bookmark page (#raw("bookmarks.md"))
+ #strong[A Folder / Directory — A Labeled Cardboard Folder:]   If you kept 200 loose school worksheets in one big heap on the floor, finding Tuesday's math homework would take forever! A #strong[folder] (programmers also call it a #strong[directory]) is a labeled container that holds related files—and can even hold smaller sub-folders inside it!
+ #strong[The File System — The Filing Cabinet:]   The #strong[file system] is the master index on your microSD card (managed by #raw("StorageActor")) that keeps track of every folder and file.

#did_you_know_box("Did You Know?", [Your SD Card Speaks Universal FAT32!])[KlastOS stores your files using a universal format called #strong[FAT32]. That means if you shut down your Raspberry Pi and plug its microSD card into a Windows PC, Mac, or Linux laptop, all of your #raw(".ks") scripts appear right there as normal files you can email to a friend or back up!]

== 3.4 The Upside-Down File System Tree & Basic Commands

#book_figure("../assets/vec_filesystem_tree_en.svg", width: 98%)[Visual Diagram: The Upside-Down File System Tree on Your KlastOS microSD Card]

How do folders fit inside folders? Computer scientists picture the file system as an #strong[upside-down tree]:

- At the very #strong[top] sits the #strong[Root], written as a single forward slash: #strong[#raw("/")].
- Growing downward from #raw("/") are main #strong[branches] (folders like #raw("/examples/"), #raw("/bookmarks/"), and #raw("/manual/")).
- Hanging at the ends of branches are #strong[leaves] (individual files like #raw("hello.ks") or #raw("welcome.txt")).

Look at how your KlastOS microSD card tree is organized (notice that #raw("/examples/") holds two smaller folders: #raw("en/") for English programs and #raw("ro/") for Romanian ones):

#ascii_diagram("                        [ / ]  (Root of the SD Card)
                          |
     +--------------------+-----------+------------------+
     |                    |           |                  |
  welcome.txt       /examples/   /bookmarks/         /manual/
  bookmarks.md            |           |                  |
                     +----+----+   saved_page.md    +----+----+
                     |         |                    |         |
                    /en/      /ro/                 /en/      /ro/
                     |         |                    |         |
                 hello.ks  salut.ks           01_story...  01_story...
                 dice.ks   zaruri.ks")

When we write #strong[#raw("/examples/en/hello.ks")], we call that a #strong[path]—it is a step-by-step treasure map starting at the root #raw("/"), entering the #raw("examples") folder, stepping into its #raw("en") subfolder, and picking up #raw("hello.ks")!

Try these #strong[5 essential file commands] at your #raw("klastos>") prompt:

#book_table(columns: (26%, 30%, 44%), header: ([Command], [Example], [What It Does],),
    [#strong[#raw("ls")] #emph[(list)]],
    [#raw("ls") or #raw("ls /examples/en")],
    [Shows all files and folders inside a directory.],
    [#strong[#raw("mkdir")] #emph[(make directory)]],
    [#raw("mkdir /my_games")],
    [Builds a brand-new empty folder!],
    [#strong[#raw("cat")] #emph[(display)]],
    [#raw("cat /welcome.txt")],
    [Prints the text inside a file right onto the terminal.],
    [#strong[#raw("cp")] #emph[(copy)]],
    [#raw("cp hello.ks backup.ks")],
    [Makes an exact duplicate copy of a file.],
    [#strong[#raw("rm")] #emph[(remove)]],
    [#raw("rm backup.ks")],
    [Deletes a file you no longer need.]
)

#emph[(Bonus explorer commands: #raw("pwd") prints which folder you are currently standing in, #raw("cd /examples/en") walks into a folder, #raw("cd /") returns to the root, and #raw("mv old.ks new.ks") renames or moves a file!)]

#did_you_know_box("Did You Know?", [Why Is the Top Called the "Root"?])[Real trees grow upward from roots in the soil, yet on paper it is much easier to draw a family tree or folder diagram #strong[from top to bottom] as you write down the page! Early computer pioneers drew the starting point #raw("/") at the top of the blackboard and kept calling it the #strong[root] anyway.]

#safety_net_box("Safety Net", [Make a Backup Copy with #raw("cp") Before Using #raw("rm")!])[Terminal #raw("rm") does not have a "Trash / Recycle Bin"—when you run #raw("rm test.ks"), that file is erased right away! Whenever you are about to try a wild new experiment on your favorite game, run #strong[#raw("cp my_game.ks my_game_safe.ks")] first so you always have a spare copy. #emph[(And rest easy: KlastOS itself boots from protected kernel files, so experimenting with your #raw(".ks") scripts can never break your Raspberry Pi!)]]

#pagebreak(weak: true)
= Chapter 4: Talking to the Computer (#raw("print"), #raw("input"), and #raw("dialog_msg"))

== Lesson 4.1: Your First Program (#raw("print") and #raw("--") Comments)

Since the 1970s, programmers learning a brand-new language have started with a cheerful tradition: teaching the computer to say #strong["Hello, World!"].

Let's look closely at every piece of our first program:

- #strong[#raw("print(...)")] is a built-in command (programmers call it a #strong[function]) that displays whatever you hand it onto the screen.
- #strong[#raw("( )") Parentheses] act like a tray holding the message we give to #raw("print").
- #strong[#raw("\" \"") Quotation marks] wrap around exact text. Without quotes, KlastScript would think #raw("Hello") is the name of a secret command or variable! Everything inside #raw("\" \"") is printed character-for-character.
- #strong[#raw("--") Two dashes] start a #strong[comment]. Comments are friendly notes for #emph[humans] reading the code—KlastScript skips right over anything after #raw("--") to the end of that line.

You can write as many #raw("print") lines as you like; KlastScript runs them #strong[from top to bottom, one line at a time]—just like reading a storybook!

````ks
-- Lesson 4.1: Making Mochi talk!
-- Save as hello_mochi.ks and run with: run hello_mochi.ks

print("Hello, World!")
print("")
print("  =^.^=   < Meow! Welcome to KlastScript! >")
print(" ( o.o )  < Let's invent something awesome today! >")
print("  > ^ <")
````

== Lesson 4.2: Memory Boxes — Variables & Data Types

#book_figure("../assets/ch3_memory_boxes.png", width: 96%)[Mochi's Memory Boxes: each variable has a label on the outside and holds a value on the inside]

If a program only prints fixed sentences, it soon forgets everything. To build games, calculators, or smart gadgets, our program needs #strong[memory]!

In programming, we store information inside #strong[variables]. Imagine a row of wooden boxes on Mochi's workbench (like in the picture above):

- Every box gets a #strong[name label] stuck to the front (#raw("name"), #raw("age"), #raw("ready")).
- Inside each box, we place #strong[one value] (#raw("\"Alex\""), #raw("11"), #raw("true")).

=== Creating a Box with #raw("let")

In KlastScript, the word #strong[#raw("let")] creates a brand-new variable box and puts an initial value inside it:

- #raw("let name = \"Alex\"") → creates a box labeled #raw("name") and puts the text #raw("\"Alex\"") inside.
- Notice the #raw("=") sign! In KlastScript, #raw("=") does #strong[not] mean a math puzzle—it is an action arrow pointing left: #strong["Take the value on the right and put it into the box on the left!"]
- Later on, if Alex has a birthday, you don't say #raw("let") again (the box already exists!). You simply update what's inside: #raw("age = age + 1") #emph[(take the old #raw("11") out of #raw("age"), add #raw("1") to make #raw("12"), and put #raw("12") back in the #raw("age") box!)].

=== Three Everyday Data Types

Look closely at Mochi's three boxes—each one holds a different #strong[kind] (or #strong[data type]) of value:

+ #strong[#raw("String") (Text):] Letters, words, or sentences wrapped in quotes: #raw("\"Alex\""), #raw("\"Raspberry Pi\""), #raw("\"123\"").
+ #strong[#raw("Int") (Integer / Whole Number):] Numbers without quotes, ready for real math (#raw("+"), #raw("-"), #raw("*"), #raw("/")): #raw("11"), #raw("0"), #raw("-5"), #raw("2026").
+ #strong[#raw("Bool") (Boolean Switch):] Named after mathematician George Boole, a Boolean is like a glowing toggle switch that can only ever be #strong[#raw("true")] #emph[(yes / on)] or #strong[#raw("false")] #emph[(no / off)].

=== Gluing Text and Numbers Together (#raw("+") and #raw("str()"))

- Between two numbers, #raw("+") adds them: #raw("10 + 5") gives #raw("15").
- Between texts, #raw("+") glues them end-to-end: #raw("\"Super\" + \"Mochi\"") gives #raw("\"SuperMochi\"").
- You can use #strong[#raw("str(age)")] whenever you want to turn a number or boolean cleanly into text so you can print a whole sentence!

````ks
-- Lesson 4.2: Memory Boxes in Action

let name = "Alex"
let age = 11
let ready = true

print("Explorer: " + name)
print("Current age: " + str(age))
print("Ready for adventure? " + str(ready))

-- Happy birthday! Let's add 1 to the value inside 'age':
age = age + 1
print("Next year, " + name + " will be " + str(age) + "!")
````

#safety_net_box("Safety Net", [#raw("\"11\"") vs #raw("11"): Spot the Difference!])[#raw("\"11\" + \"1\"") glues two texts together into #raw("\"111\""), whereas #raw("11 + 1") adds two numbers to get #raw("12")! Keep numbers out of quotation marks whenever you want to do math with them—and wrap numbers in #raw("str(...)") whenever you glue them onto a sentence.]

== Lesson 4.3: Programs That Listen Back (#raw("input"), #raw("input_num"), #raw("dialog_ask") & #raw("dialog_msg"))

=== Part A: Asking Questions in the Console

A conversation where only the computer talks isn't much of a conversation! Let's teach our program to #strong[ask you a question, wait patiently while you type, and remember your answer].

KlastScript gives you two super-helpful console input functions:

+ #strong[#raw("input(prompt)") — For Text Answers (#raw("String")):]
  ````ks
  let hero = input("What is your name? ")
  ```` When KlastScript reaches this line, it prints #raw("What is your name? "), pauses #emph[only] your script (the rest of KlastOS stays lively and responsive!), and waits for you to press #strong[#raw("Enter")]. Whatever you typed is placed straight into the #raw("hero") variable box!

+ #strong[#raw("input_num(prompt)") — For Number Answers (#raw("Int")):]
  ````ks
  let age = input_num("How old are you? ")
  ```` #raw("input_num") automatically converts what you typed into a real #raw("Int") number so you can immediately multiply or add it!

#safety_net_box("Safety Net", [What If Someone Types #raw("\"pizza\"") Instead of a Number?])[Try it! When #raw("input_num") asks for a number and someone playfully types #raw("\"pizza\""), #strong[your program will not crash!] KlastScript catches the mistake automatically and politely re-prompts until the player enters a valid whole number.]

````ks
-- Console Conversation Demo
-- Save as time_travel.ks and run with: run time_travel.ks

let explorer = input("What is your name? ")
let age = input_num("How old are you? ")

let in_ten_years = age + 10
print("Awesome to meet you, " + explorer + "!")
print("In 10 years, you will be " + str(in_ten_years) + " years old!")
````

=== Part B: Pop-Up TUI Dialog Boxes!

Want your program to look like a real retro desktop utility or adventure game, complete with crisp framed windows right inside your terminal?

KlastScript has built-in #strong[TUI (Text User Interface) Dialog Boxes]:

- #strong[#raw("dialog_ask(title, question)")] — pops up a framed input box with a title bar, lets the user type an answer and press #strong[#raw("Enter")], and returns their #raw("String").
- #strong[#raw("dialog_msg(title, message)")] — pops up a framed message card that automatically wraps long sentences and shows an #strong[#raw("[ OK ]")] button (press #strong[#raw("Enter")] or #strong[#raw("Space")] to continue).

Look at how they render live inside KlastOS:

#book_figure("../assets/tui_dialog_ask.png", width: 78%)[#raw("dialog_ask") waiting for keyboard input inside a framed TUI box]

!#raw("dialog_msg") displaying a framed greeting card with an #raw("[ OK ]") button

#emph[#raw("dialog_msg") displaying a framed greeting card with an #raw("[ OK ]") button]

````ks
-- Try this right now! A similar script is pre-loaded at /examples/en/greet.ks

-- 1. Ask for the player's name in a framed window
let name = dialog_ask("Welcome!", "What is your name?")

-- 2. Ask for their favorite invention
let dream = dialog_ask("Inventor Card", "What would you love to build, " + name + "?")

-- 3. Show a celebratory pop-up card!
let card = "Hello, " + name + "! Mochi cannot wait to help you build: " + dream + "!"
dialog_msg("Official KlastOS Explorer", card)

print("Explorer badge printed for: " + name)
````

== Mochi's Workshop Challenges

=== Ready to Invent on Your Own?

Reading code is great, #strong[writing your own code] is where the real magic happens! Open #raw("KlastEdit") (#raw("edit challenge1.ks"), #raw("edit challenge2.ks"), #raw("edit challenge3.ks")) and try these three mini-missions. Try solving each one before peeking at its hint!

#challenge_heading("Challenge 1: Mochi's Space Passport")

#strong[Mission:] Create a script called #raw("passport.ks") that stores four variables using #raw("let"):

+ #raw("captain") (a #raw("String") with your name)
+ #raw("planet") (a #raw("String"), e.g., #raw("\"Mars\"") or #raw("\"Kepler-22b\""))
+ #raw("missions") (an #raw("Int") number of space missions completed)
+ #raw("hyperdrive_ready") (a #raw("Bool") set to #raw("true"))

Print a neat multi-line Space Passport in the terminal using #raw("print(...)") and #raw("str(...)")!

#hint_heading("Hint for Challenge 1")

````ks
-- Starter idea:
let captain = "Maya"
let planet = "Mars"
let missions = 7
let hyperdrive_ready = true

print("=== KLASTOS SPACE PASSPORT ===")
print("Captain:     " + captain)
print("Destination: " + planet)
print("Missions:    " + str(missions))
print("Hyperdrive:  " + str(hyperdrive_ready))
````

#challenge_heading("Challenge 2: Your Age in Earth Days & Dog Years")

#strong[Mission:] Write a script #raw("dog_years.ks") that:

+ Asks for your name with #raw("input(...)").
+ Asks for your age with #raw("input_num(...)").
+ Calculates two new variables:
  - #raw("days_on_earth") (#raw("age * 365"))
  - #raw("dog_years") (#raw("age * 7"))
+ Prints a friendly summary telling you approximately how many days you've orbited the Sun and how old you would be as a dog!

#hint_heading("Hint for Challenge 2")

````ks
let person = input("Your name: ")
let age = input_num("Your age: ")

let days_on_earth = age * 365
let dog_years = age * 7

print("Wow, " + person + "! You have lived around " + str(days_on_earth) + " days!")
print("In dog years, that is " + str(dog_years) + " years old! Woof!")
````

#challenge_heading("Challenge 3: The Silly Story Generator!")

#strong[Mission:] Use #strong[#raw("dialog_ask")] three times to ask a friend (without telling them the plot first!) for:

+ A funny animal (e.g., #raw("\"penguin\""))
+ A delicious snack (e.g., #raw("\"blueberry pancakes\""))
+ A crazy vehicle (e.g., #raw("\"flying skateboard\""))

Glue all three answers into one hilarious surprise story and pop it up on screen inside a framed #strong[#raw("dialog_msg")] window!

#hint_heading("Hint for Challenge 3")

````ks
let animal = dialog_ask("Question 1 / 3", "Name a funny animal:")
let snack = dialog_ask("Question 2 / 3", "Name a tasty snack:")
let vehicle = dialog_ask("Question 3 / 3", "Name a cool vehicle:")

let story = "Yesterday, Mochi saw a " + animal + " riding a " + vehicle + " while eating " + snack + "!"
dialog_msg("Silly Story!", story)
````

== Ready for Part 2?

Awesome job finishing #strong[Part 1]! You now know what algorithms are, met the pioneers who shaped computing, mastered #raw("KlastWM") tiles and the SD card file tree, and built interactive programs using variables, console input, and TUI dialog boxes.

In #strong[Part 2], Mochi will show you how to teach your programs to #strong[make decisions] (#raw("if / then / else")), #strong[repeat actions] (#raw("for") & #raw("while") loops), build #strong[reusable Lego-block functions] (#raw("func")), and organize #strong[lists] (#raw("[...]")) to create a complete Riddle Quiz game!

#pagebreak(weak: true)
#part_banner("Part 2: Decisions, Loops, Functions & Lists")

== Welcome Back to Mochi's Workshop!

In #strong[Part 1], you learned how humans taught machines to follow algorithms, explored #strong[KlastOS], navigated #strong[#raw("KlastWM")] tiles and the SD card file tree, stored values inside #strong[variable boxes] (#raw("let")), and made programs talk and listen using #raw("print"), #raw("input"), and framed TUI dialogs!

So far, though, our scripts always ran straight down from the first line to the last—like a train on a single track with no switches.

In #strong[Part 2], you will unlock the #strong[four superpowers] behind every real game, robot, and app:

+ #strong[Decisions (#raw("if / then / else"))] — letting your program choose different paths!
+ #strong[Loops (#raw("while") and #raw("for"))] — repeating actions thousands of times without ever getting tired!
+ #strong[Functions (#raw("func"))] — building your own reusable Lego-block commands!
+ #strong[Lists (#raw("[...]"))] — packing whole backpacks of items, inventory gear, and quiz riddles!

#pagebreak(weak: true)
= Chapter 5: Making Decisions (#raw("if / then / else"))

== Lesson 5.1: Branching Paths & Comparison Operators

Every morning you make decisions automatically:

- #strong[If] it is raining outside, #strong[then] grab your raincoat.
- #strong[Else if] it is chilly, #strong[then] put on a hoodie.
- #strong[Else], wear a t-shirt!

In KlastScript, we teach the computer to make choices using the exact same English words: #strong[#raw("if")], #strong[#raw("then")], #strong[#raw("elseif")] #emph[(or #raw("else if"))], #strong[#raw("else")], and #strong[#raw("end")].

How does #raw("if") decide which branch to take? By testing a #strong[condition]—a question whose answer is either #raw("true") #emph[(yes!)] or #raw("false") #emph[(nope!)]. To ask questions about numbers or text, we use #strong[comparison operators]:

#book_table(columns: (26%, 30%, 44%), header: ([Operator], [Meaning], [Example (#raw("true")!)],),
    [#raw("==")],
    [Is equal to?],
    [#raw("score == 100")],
    [#raw("!=")],
    [Is #strong[not] equal to?],
    [#raw("password != \"1234\"")],
    [#raw("<")],
    [Is smaller than?],
    [#raw("temperature < 0")],
    [#raw(">")],
    [Is greater than?],
    [#raw("coins > 50")],
    [#raw("<=")],
    [Is smaller than or equal to?],
    [#raw("age <= 14")],
    [#raw(">=")],
    [Is greater than or equal to?],
    [#raw("level >= 5")]
)

#safety_net_box("Safety Net", [#raw("=") vs #raw("==") (Mochi's \#1 Bug Catcher!)])[One single equals sign (#raw("let score = 10")) #strong[puts] #raw("10") into the #raw("score") box. Two equals signs (#raw("if score == 10 then")) #strong[asks] whether #raw("score") equals #raw("10") without changing the box! Whenever you write an #raw("if") condition, double-check that you used #raw("==").]

````ks
-- Lesson 5.1: Weather Advisor
-- Save as weather.ks and run with: run weather.ks

let temp = input_num("Outside temperature (°C): ")

if temp < 0 then
    print("Brrr! Freezing! Put on a winter coat, scarf, and gloves!")
elseif temp < 18 then
    print("Cool weather — a hoodie or jacket is perfect!")
else
    print("Warm and sunny! Time to explore outside!")
end
````

== Lesson 5.2: Combining Conditions (#raw("and"), #raw("or"), #raw("not"))

What if a rollercoaster ride has #strong[two] safety rules at the same time—you must be at least #raw("130") cm tall #strong[AND] hold a valid ticket?

KlastScript gives you three clean #strong[logical operators] to connect conditions together:

- #strong[#raw("and")] — #strong[Both] sides must be #raw("true"). If even one side is #raw("false"), the whole expression becomes #raw("false").
  - #emph[Example:] #raw("height >= 130 and has_ticket == true")
- #strong[#raw("or")] — #strong[At least one] side must be #raw("true"). It only becomes #raw("false") when #emph[both] sides are #raw("false").
  - #emph[Example:] #raw("day == \"Saturday\" or day == \"Sunday\"")
- #strong[#raw("not")] — #strong[Flips] a boolean upside down! #raw("not true") becomes #raw("false"), and #raw("not false") becomes #raw("true").
  - #emph[Example:] #raw("if not door_locked then")

#did_you_know_box("Did You Know?", [Who Invented Boolean Logic?])[In 1847, self-taught mathematician #strong[George Boole] discovered that human yes/no reasoning (#raw("AND"), #raw("OR"), #raw("NOT")) obeys neat algebra rules just like arithmetic! Nearly a century later, engineer Claude Shannon proved that electric switches (#raw("ON = true"), #raw("OFF = false")) could run Boole's logic at the speed of light—giving birth to every digital chip on Earth, and the word #strong[#raw("Bool")]!]

````ks
-- Lesson 5.2: Space Coaster Gatekeeper

let height = input_num("Your height in cm: ")
let secret_pass = input("Do you have a VIP pass? (yes/no): ")

let is_vip = secret_pass == "yes"

if height >= 130 and is_vip then
    print("VIP Express Lane unlocked! Enjoy the Space Coaster!")
elseif height >= 130 and not is_vip then
    print("Welcome aboard via the standard gate!")
else
    print("Safety first! Try Mochi's Bumper Rockets right next door!")
end
````

== Lesson 5.3: Mini-Adventure — "The Fork in the Forest" (#raw("dialog_choice"))

#book_figure("../assets/tui_dialog_choice.png", width: 78%)[#raw("dialog_choice") rendering an interactive menu inside KlastOS (navigate with Up/Down arrows or number keys, confirm with Enter)]

=== How #raw("dialog_choice") Works

Now let's combine #raw("if / elseif / else") with KlastScript's coolest TUI adventure tool:

#raw("dialog_choice(title, question, options_list)")

- You give it a window #strong[title], a #strong[question], and a #strong[list of menu choices] inside square brackets #raw("[...]").
- KlastOS draws an interactive menu box where the player moves the highlight bar with the #strong[#raw("Up") / #raw("Down")] arrow keys (or presses #raw("1"), #raw("2"), #raw("3")...) and hits #strong[#raw("Enter")].
- #strong[What does it give back?] An integer (#raw("Int")) telling you which option was picked, #strong[counting from #raw("0")]:
  - First option → #strong[#raw("0")]
  - Second option → #strong[#raw("1")]
  - Third option → #strong[#raw("2")]

Let's use #raw("dialog_choice") to build #strong["The Fork in the Forest"]—a two-stage interactive story where your decisions change the ending!

````ks
-- Lesson 5.3: The Fork in the Forest
-- Save as forest.ks and run with: run forest.ks

let hero = dialog_ask("Forest Adventure", "Explorer's name:")
if len(hero) == 0 then
    hero = "Alex"
end

let path = dialog_choice(
    "The Fork in the Forest",
    hero + ", three mossy paths lie ahead. Which one do you take?",
    [
        "Crystal Bridge",
        "Whispering Cave",
        "Mochi's Treehouse"
    ]
)

if path == 0 then
    -- Player picked option [1] (index 0): Crystal Bridge
    let action = dialog_choice(
        "Crystal Bridge",
        "A friendly river guardian asks for the magic password to cross!",
        [
            "Say 'Algorithm!'",
            "Try to jump across the river"
        ]
    )
    if action == 0 then
        dialog_msg("Victory!", "The bridge glows cyan! You cross safely and find the Golden Compass!")
    else
        dialog_msg("Splash!", "Your boots got soaked, " + hero + ", though a friendly otter hands you a warm towel!")
    end
elseif path == 1 then
    -- Player picked option [2] (index 1): Whispering Cave
    dialog_msg("Ancient Echo", "Inside the cave, glowing crystals spell out Ada Lovelace's secret punch-card code! +50 Wisdom!")
else
    -- Player picked option [3] (index 2): Mochi's Treehouse
    dialog_msg("Warm Pancakes!", "Mochi welcomes you into the treehouse with hot cocoa and freshly baked blueberry pancakes!")
end

print("Adventure completed by: " + hero)
````

#pagebreak(weak: true)
= Chapter 6: The Power of Repetition (#raw("while") and #raw("for") loops)

== Lesson 6.1: Why Computers Never Get Bored & Counting with #raw("for")

Imagine if someone asked you to calculate the #raw("17") times table up to #raw("17 × 50") on paper. Around line 12, your hand would get tired and your mind would wander!

Computers #strong[love] repetition. A block of code that repeats over and over is called a #strong[loop] (#emph[because execution circles back up to the top of the block!]). KlastScript has two kinds of loops, each designed for a different job:

+ #strong[#raw("for") loops] — when you know #strong[ahead of time] how many steps to count through.
+ #strong[#raw("while") loops] — when you want to keep going #strong[as long as] a condition stays #raw("true") (even if you don't know whether it will take 2 tries or 20 tries!).

=== Counting Ranges in a #raw("for") Loop (#raw("..") vs #raw("..="))

Look at how readable a #raw("for") loop is in KlastScript:

- #strong[#raw("for i in 1..=10 do ... end")] #emph[(with #raw("="))] counts #strong[inclusively] from #raw("1") all the way up to #strong[and including #raw("10")] (#raw("1, 2, 3, ..., 10")).
- #strong[#raw("for i in 0..5 do ... end")] #emph[(without #raw("="))] counts from #raw("0") up to #strong[#raw("4")], stopping right #strong[before] #raw("5") (#raw("0, 1, 2, 3, 4") — five steps total!). You'll see in #strong[Chapter 8] why #raw("0..len(list)") is a superpower for lists!

````ks
-- Lesson 6.1: Instant Multiplication Table Generator!
-- Save as times_table.ks and run with: run times_table.ks

let n = input_num("Pick any number for its times table: ")

print("=== Times Table for " + str(n) + " ===")
for step in 1..=10 do
    let product = n * step
    print("  " + str(n) + " x " + str(step) + " = " + str(product))
end
print("Done in a flash!")
````

== Lesson 6.2: Repeating with #raw("while") & Random Numbers (#raw("rand_int"))

How does a #strong[#raw("while")] loop work?

````ks
while battery < 100 do
    battery = battery + 25
end
````

Before every turn, KlastScript checks the condition between #raw("while") and #raw("do"):

+ If the condition is #strong[#raw("true")], it runs all the lines inside #raw("do ... end"), then jumps right back up to test the condition again!
+ As soon as the condition becomes #strong[#raw("false")], the loop finishes and KlastScript continues past #raw("end").

#safety_net_box("Safety Net", [What If My #raw("while") Loop Never Stops?])[Every programmer eventually forgets to update a loop variable and creates an #strong[infinite loop] (#raw("while battery < 100 do") without adding anything to #raw("battery")!). On KlastOS, that is 100% safe: because #raw("ScriptActor") pauses politely every 256 steps, #strong[press #raw("Ctrl+C") anytime] to stop your script right away! You can also exit any loop early from inside your code using the #strong[#raw("break")] keyword.]

=== Adding Surprise with #raw("rand_int(min, max)")

Games aren't very exciting if the secret treasure is in room #raw("42") every single time! Calling #strong[#raw("rand_int(1, 100)")] asks KlastScript to pick a fresh random whole number anywhere from #raw("1") to #raw("100") (inclusive).

== Lesson 6.3: Classic Game — "Guess the Secret Number"

=== How Our Game Works

Let's build one of the most famous beginner games in computing history (pre-loaded on your KlastOS SD card at #raw("/examples/en/guess_number.ks")!):

+ Mochi secretly picks #raw("let secret = rand_int(1, 100)").
+ We track #raw("let tries = 0") and #raw("let guessed = false").
+ #strong[#raw("while not guessed do")]:
  - Ask the player for a number with #raw("input_num(...)") and add #raw("1") to #raw("tries").
  - Use #raw("if / elseif / else") to tell them #strong["Too low!"], #strong["Too high!"], or set #raw("guessed = true") when they nail it!

````ks
-- Lesson 6.3: Guess the Secret Number
-- Try the pre-installed version anytime with: run /examples/en/guess_number.ks

print("=== Guess Mochi's Secret Number (1..100) ===")

let secret = rand_int(1, 100)
let tries = 0
let guessed = false

while not guessed do
    let guess = input_num("Your guess (1..100): ")
    tries = tries + 1

    if guess < secret then
        print("  -> Too low! Aim higher.")
    elseif guess > secret then
        print("  -> Too high! Aim lower.")
    else
        guessed = true
        let msg = "Bravo! Secret was " + str(secret) + " — solved in " + str(tries) + " tries!"
        dialog_msg("Winner!", msg)
    end
end
````

#did_you_know_box("Did You Know?", [Secret Pro Strategy: Binary Search!])[Can you guarantee winning this #raw("1..100") game in #strong[at most 7 tries] every single time? Always guess the #strong[exact middle] of the remaining range! Start with #raw("50") (cutting 100 possibilities down to 50!), then #raw("25") or #raw("75") (down to 25!), then #raw("12") or #raw("37")... Because $2^7 = 128 > 100$, halving the search space finds #emph[any] number in 7 steps or fewer. Computer scientists call this algorithm #strong[Binary Search]!]

#pagebreak(weak: true)
= Chapter 7: Building Your Own Lego Blocks — Functions & Parameters (#raw("func"))

#book_figure("../assets/ch6_function_machine.png", width: 96%)[Mochi's Function Mini-Machine: drop parameter #raw("20") into the #raw("in") hopper, gears spin inside #raw("func"), and result #raw("68") pops out of the #raw("return") chute!]

== Lesson 7.1: Reusable Mini-Machines (#raw("func"), Parameters, and #raw("return"))

Imagine building a huge Lego spaceship with four identical rocket boosters. Would you rather design every single booster from scratch in one giant pile, or snap together #strong[one] neat booster module and attach four copies of it?

In programming, #strong[functions] are your custom Lego modules—reusable mini-machines that you build once and use as many times as you want!

Look at Mochi's wooden #raw("func") machine in the illustration above—every function has three simple parts:

+ #strong[The Name (#raw("func celsius_to_fahrenheit"))] — the nameplate on the front of the machine telling everyone what job it performs.
+ #strong[Parameters (#raw("(c)"))] — the input funnel (#raw("in")) on top! Parameters are special variable boxes waiting to receive whatever ingredients you drop in when you use the function. #emph[(A function can take 0, 1, 2, or many parameters separated by commas!)]
+ #strong[The Result (#raw("return ..."))] — the output chute on the right! As soon as KlastScript hits #raw("return"), the machine hands that finished value straight back to the line of code that called it.

#safety_net_box("Safety Net", ["I Wrote #raw("func ... end"), Ran My File, and Nothing Happened!"])[Writing #raw("func greet() ... end") only #strong[builds the blueprint] of your mini-machine! To actually switch the machine on, remember to #strong[call] it by name with parentheses #strong[#raw("greet()")] on a line underneath.]

== Lesson 7.2: Temperature Converter, Dice Duel & Modular Programs

=== Three Step-by-Step Function Recipes

Let's build three awesome mini-machines and see how cleanly they snap together:

+ #strong[#raw("celsius_to_fahrenheit(c)")] — Converts Celsius degrees (#raw("°C")) into Fahrenheit (#raw("°F"), used in American weather reports!) using the formula $(c times 9) / 5 + 32$. Drop in #raw("20"), and out comes #raw("68")—just like Mochi's Lego blocks!
+ #strong[#raw("roll_dice(sides)")] — A universal tabletop dice roller! Pass #raw("6") for a classic board-game die, #raw("20") for an adventure quest die, or #raw("100") for a percentage roll.
+ #strong[Modularizing a Program] — Watch how a #raw("play_round(player_name)") function can call #raw("roll_pair()") twice, compare the totals, and keep our main program crystal-clear and tiny!

#did_you_know_box("Did You Know?", [The "DRY" Rule ("Don't Repeat Yourself")])[Professional programmers have a famous motto: #strong[DRY] (#emph[Don't Repeat Yourself]). Whenever you catch yourself copying and pasting the same 6 lines of code in three places, wrap those lines inside a #raw("func")! If you ever improve the formula later, you only fix it in #strong[one] spot instead of three.]

````ks
-- Lesson 7.2A: Mochi's Temperature Converter Machine
-- Save as temp_machine.ks and run with: run temp_machine.ks

func celsius_to_fahrenheit(c)
    let f = (c * 9) / 5 + 32
    return f
end

-- Now reuse our machine with three different inputs!
print("0°C  (Freezing water) = " + str(celsius_to_fahrenheit(0)) + "°F")
print("20°C (Mochi's room)   = " + str(celsius_to_fahrenheit(20)) + "°F")
print("100°C (Boiling water) = " + str(celsius_to_fahrenheit(100)) + "°F")
````

````ks
-- Lesson 7.2B: Modular Dice Duel against Mochi!
-- Save as dice_duel.ks and run with: run dice_duel.ks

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
        return player_name + " wins this round!"
    elseif mochi_total > player_total then
        return "Mochi wins this round! Meow!"
    else
        return "It's a tie!"
    end
end

-- Main Program: clean, short, and easy to read!
let hero = input("Player name: ")
for round_nr in 1..=3 do
    print("--- Round " + str(round_nr) + " ---")
    print("  -> " + play_round(hero))
end
````

#pagebreak(weak: true)
= Chapter 8: Backpacks Full of Data — Lists / Vectors (#raw("[...]"))

!A KlastScript List is a row of numbered lockers starting at index #raw("[0]"): #raw("items[0]") holds the compass, #raw("items[1]") holds the flashlight, and #raw("items[2]") holds the map!

#emph[A KlastScript List is a row of numbered lockers starting at index #raw("[0]"): #raw("items[0]") holds the compass, #raw("items[1]") holds the flashlight, and #raw("items[2]") holds the map!]

== Lesson 8.1: Numbered Lockers Starting at #raw("0")

Suppose you are packing an explorer's backpack for a mountain hike, or storing 20 quiz questions for a game. Creating separate variables #raw("item1"), #raw("item2"), #raw("item3"), ..., #raw("item20") would get messy fast—and you couldn't loop through them!

Instead, KlastScript lets you store an ordered row of values inside a #strong[List] (also called a #strong[Vector] or #strong[Array] in computer science) using square brackets #strong[#raw("[ ]")] and commas:

````ks
let items = ["compass", "flashlight", "map"]
````

Look at Mochi's three wooden lockers in the illustration above:

- Each locker has an #strong[index number] on the front: #strong[#raw("[0]")], #strong[#raw("[1]")], #strong[#raw("[2]")].
- #strong[Wait—why does counting start at #raw("0") instead of #raw("1")?!]   Think of the index as #strong["how many steps to walk from the very first locker"]:
  - #strong[#raw("items[0]")] → 0 steps from the start → #raw("\"compass\"")
  - #strong[#raw("items[1]")] → 1 step from the start → #raw("\"flashlight\"")
  - #strong[#raw("items[2]")] → 2 steps from the start → #raw("\"map\"")

Because we start at #raw("0"), a list with #strong[#raw("3")] items always has valid locker numbers #strong[#raw("0"), #raw("1"), and #raw("2")] (the last locker is always #raw("len(items) - 1")!).

#did_you_know_box("Did You Know?", [Almost Every Language on Earth Counts from #raw("0")!])[Inside your Raspberry Pi's RAM chips, a list sits in a row of neighboring memory cells. The computer finds any locker instantly using #raw("start_address + index")—so locker #raw("0") needs zero offset! That's why C, Python, Rust, JavaScript, and KlastScript all start lists at #raw("[0]").]

#safety_net_box("Safety Net", [Avoiding the "Off-by-One" Locker Trap!])[If #raw("items") has #raw("3") elements (#raw("[0]"), #raw("[1]"), #raw("[2]")), asking for #raw("items[3]") reaches one step past the end of the lockers! Whenever you loop by index, write #strong[#raw("for i in 0..len(items) do")] (using #raw("..") without #raw("=")): KlastScript automatically counts #raw("0, 1, 2") and stops safely right before #raw("3")!]

== Lesson 8.2: Measuring (#raw("len")), Adding (#raw("push")), and Looping Through Lists

=== Essential List Operations

Here is everything you can do with a KlastScript list:

- #strong[Count how many lockers exist:] #raw("len(items)") returns #raw("3").
- #strong[Swap what's inside one locker:] #raw("items[1] = \"solar flashlight\"") replaces #raw("\"flashlight\"") at index #raw("1").
- #strong[Pack a new item at the end:]   #raw("items = push(items, \"water bottle\")") #emph[(or glue two lists with #raw("+"): #raw("items = items + [\"honey biscuits\"]")!)].
- #strong[Loop through a list in two ways:]
  + #strong[Direct loop (#raw("for item in items do"))] — visits every value in order from first to last.
  + #strong[Index loop (#raw("for i in 0..len(items) do"))] — counts #raw("i = 0, 1, 2...") up to #raw("len(items) - 1"). Having the locker number #raw("i") is pure gold whenever you want to print numbered lines #strong[or look up matching items across two parallel lists]!

````ks
-- Lesson 8.2: Explorer's Backpack Manager
-- Save as backpack.ks and run with: run backpack.ks

let items = ["compass", "flashlight", "treasure map"]
print("First locker [0] holds: " + items[0])

-- Upgrade locker [1] and pack two new supplies at the end!
items[1] = "solar flashlight"
items = push(items, "water bottle")
items = push(items, "honey biscuits")

print("Total items packed: " + str(len(items)))

for i in 0..len(items) do
    print("  Locker [" + str(i) + "] -> " + items[i])
end
````

#pagebreak(weak: true)
= Part 2 Capstone Project: The Riddle Game (#raw("riddles.ks"))!

=== Designing Our Game Like Real Engineers!

It's time to combine #strong[every single skill from Part 2]—#raw("if / elseif / else"), #raw("or"), #raw("for") loops, custom #raw("func") blocks, lists #raw("[...]"), and #raw("dialog_ask") / #raw("dialog_msg") TUI windows—into a complete, polished game called #strong[#raw("riddles.ks")] (#emph[Mochi's Riddle Quiz])!

Before typing code, let's sketch our plan:

+ #strong[Parallel Lists (#raw("questions"), #raw("answers_low"), #raw("answers_cap")):]   Locker #raw("[0]") of #raw("questions") holds Riddle \#1, and locker #raw("[0]") of #raw("answers_low") holds the exact answer to Riddle \#1! As long as both lists stay in the same order, #raw("questions[i]") and #raw("answers_low[i]") always belong together.
+ #strong[Two Helper Functions (#raw("func")):]
  - #raw("check_answer(user_ans, low, cap)") — returns #raw("true") if the player typed the answer with either a lowercase or capital first letter (using #raw("or")!).
  - #raw("compute_rank(score, total)") — turns the final score into a fun title (#emph[Grand Riddle Master], #emph[Mochi's Clever Detective], #emph[Curious Explorer]).
+ #strong[The Quiz Loop (#raw("for i in 0..total do")):]   Pops up each riddle inside #raw("dialog_ask"), checks the answer, adds #raw("1") to #raw("score") when right, and celebrates at the end with a framed #strong[#raw("dialog_msg")] trophy card!

#emph[(Tip: This exact game is pre-loaded on KlastOS, so you can play it right away with #raw("run /examples/en/riddles.ks"), or copy it with #raw("cp /examples/en/riddles.ks riddles.ks") and invent your own riddles with #raw("edit riddles.ks")!)]

````ks
-- ============================================================================
-- Part 2 Capstone Project: Mochi's Riddle Quiz
-- Save as riddles.ks and run with: run riddles.ks  (or: run /examples/en/riddles.ks)
-- ============================================================================

-- 1. Function checking if the player's answer matches (lowercase or capitalized)
func check_answer(player_guess, lower_word, cap_word)
    if player_guess == lower_word or player_guess == cap_word then
        return true
    else
        return false
    end
end

-- 2. Function turning the final score into an official Explorer Rank
func compute_rank(score, total)
    if score == total then
        return "Grand Riddle Master!"
    elseif score >= 3 then
        return "Mochi's Clever Detective!"
    elseif score >= 1 then
        return "Curious Explorer!"
    else
        return "Brave Apprentice — Try again!"
    end
end

-- 3. Parallel lists storing the riddles and their matching secret answers
let questions = [
    "I have hands yet cannot clap; I run all day yet never walk. What am I? (one word)",
    "What has lots of keys, yet opens zero doors? (one word)",
    "The more you take away from it, the bigger it grows! What is it? (one word)",
    "I have cities, rivers, and mountains, yet zero water or trees! What am I? (one word)",
    "At what index number does every KlastScript list start?"
]

let answers_low = ["clock", "keyboard", "hole", "map", "0"]
let answers_cap = ["Clock", "Keyboard", "Hole", "Map", "zero"]

let total = len(questions)
let score = 0

dialog_msg(
    "Mochi's Riddle Quiz",
    "Mochi prepared " + str(total) + " riddles for you! Type a one-word answer for each riddle."
)

-- 4. Loop from index 0 up to total - 1
for i in 0..total do
    let nr = i + 1
    let header = "Riddle " + str(nr) + " / " + str(total)
    let guess = dialog_ask(header, questions[i])

    if check_answer(guess, answers_low[i], answers_cap[i]) then
        score = score + 1
        print("[#" + str(nr) + "] Correct! -> Score: " + str(score))
        dialog_msg("Bravo!", "Spot on! The answer is '" + answers_low[i] + "'!")
    else
        print("[#" + str(nr) + "] Answered: '" + guess + "' | Expected: " + answers_low[i])
        dialog_msg("Almost!", "Good try! Mochi's answer was: " + answers_low[i])
    end
end

-- 5. Present the final rank inside a framed dialog_msg trophy card!
let rank = compute_rank(score, total)
let summary = "Score: " + str(score) + " / " + str(total) + " — " + rank
dialog_msg("Final Rank", summary)
print("=== " + summary + " ===")
````

== Mochi's Part 2 Bonus Challenges

=== Level Up Your Projects!

Want to stretch your new superpowers? Pick one (or all three!) of Mochi's workshop upgrades below and build it in #raw("KlastEdit"):

#challenge_heading("Challenge 1: Rock, Paper, Scissors vs. Mochi!")

#strong[Mission:] Store #raw("let moves = [\"Rock\", \"Paper\", \"Scissors\"]"). Let the player pick their move with #raw("dialog_choice(...)") (which returns #raw("0"), #raw("1"), or #raw("2")), let Mochi pick randomly with #raw("let mochi = rand_int(0, 2)"), and write a function #raw("judge(p, m)") using #raw("if / elseif / else") and #raw("and / or") to crown the winner!

#hint_heading("Hint for Challenge 1")

````ks
func judge(p, m)
    if p == m then
        return "Draw!"
    elseif (p == 0 and m == 2) or (p == 1 and m == 0) or (p == 2 and m == 1) then
        return "You win!"
    else
        return "Mochi wins!"
    end
end

let moves = ["Rock", "Paper", "Scissors"]
let p = dialog_choice("Duel", "Choose your move:", moves)
let m = rand_int(0, 2)
dialog_msg("Result", "You: " + moves[p] + " | Mochi: " + moves[m] + " -> " + judge(p, m))
````

#challenge_heading("Challenge 2: Champion Score Finder (`find_max`)")

#strong[Mission:] Write a function #raw("find_max(scores)") that receives a non-empty list of numbers (like #raw("[42, 89, 17, 95, 63]")), starts with #raw("let best = scores[0]"), loops through every number in #raw("scores"), updates #raw("best") whenever it spots a bigger number, and #raw("return")s the highest score!

#hint_heading("Hint for Challenge 2")

````ks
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
print("Champion score: " + str(find_max(high_scores)))
````

#challenge_heading("Challenge 3: Upgrade Your Riddle Quiz with a Second-Chance Hint!")

#strong[Mission:] Add a parallel #raw("let hints = [...]") list to your riddle game! When a player misses a riddle on their first try, show #raw("hints[i]") inside a #raw("dialog_msg") box and give them #strong[one second chance] with #raw("dialog_ask") to earn the point!

#hint_heading("Hint for Challenge 3")

````ks
-- Inside your 'else' branch when the first guess didn't match:
dialog_msg("Hint", hints[i])
let second_try = dialog_ask(header + " (2nd Chance)", questions[i])
if check_answer(second_try, answers_low[i], answers_cap[i]) then
    score = score + 1
    dialog_msg("Saved!", "Awesome recovery on your second try!")
end
````

== Ready for Part 3?

Incredible work! You can now write structured programs with branching logic, #raw("while") and #raw("for") loops, modular #raw("func") blocks, and dynamic lists—the core toolkit of every programmer on Earth!

In #strong[Part 3], Mochi opens the #strong[Visual Mathematics, Plane Geometry & Randomness Lab] (#raw("geo_*") & #raw("rand_int")): plotting Cartesian #raw("(X, Y)") treasure maps, measuring triangles, rectangles, and concentric circles, building a night-sky constellation map, a bouncing-ball animation, and an interactive #strong[1-Die & 2-Dice Probability Explorer], plus a #strong[Quick Reference Cheat Sheet]!

#pagebreak(weak: true)
#part_banner("Part 3: Visual Mathematics, Plane Geometry & Randomness Lab")

== When Numbers Turn into Pictures!

Have you ever sat in math class looking at formulas like $a^2 + b^2 = c^2$ or $P = 2 times (L + l)$ on a blackboard and wished you could #strong[see them come alive]?

Here is a wonderful secret: #strong[every video game world, animated movie, star chart, board-game dice engine, and architectural blueprint is built out of mathematics!] When you know how to code, coordinates #raw("(x, y)") and random numbers stop being dry exercises on homework paper—they become glowing stars, triangles, radar rings, bouncing animations, and probability experiments that #emph[you] command.

In #strong[Part 3], Mochi opens the doors to KlastScript's built-in #strong[#raw("geo_*") Geometry & Randomness Lab], followed by a handy #strong[Quick Reference Cheat Sheet] you can keep beside your keyboard whenever you invent new programs!

#pagebreak(weak: true)
= Chapter 9: The Coordinate Plane — Treasure Hunting with #raw("(X, Y)")

#book_figure("../assets/ch8_treasure_axes.png", width: 96%)[Mochi's Treasure-Map Coordinate Grid: start at the Origin #raw("(0, 0)"), walk horizontally along #raw("X"), then walk vertically along #raw("Y")!]

== Lesson 9.1: Descartes' Fly & Treasure-Map Coordinates

Almost 400 years ago, French mathematician #strong[René Descartes] was resting in bed watching a small fly land on different tiles of his bedroom ceiling. He wondered: #emph[How could I tell a friend the exact spot where that fly landed using only numbers?]

Suddenly, he had a brilliant idea! If you pick one starting point called the #strong[Origin #raw("(0, 0)")] and draw two perpendicular rulers through it, you can describe #strong[any point on a flat surface with a pair of numbers #raw("(x, y)")]:

+ #strong[#raw("x") (Horizontal / Left–Right):] How many steps to walk sideways from #raw("0").
  - #strong[Positive #raw("+x")] walks #strong[Right] (East).
  - #strong[Negative #raw("-x")] walks #strong[Left] (West).
+ #strong[#raw("y") (Vertical / Up–Down):] How many steps to climb up or down from #raw("0").
  - #strong[Positive #raw("+y")] climbs #strong[Up] (North).
  - #strong[Negative #raw("-y")] goes #strong[Down] (South).

In honor of René Descartes, mathematicians all over the world call this grid the #strong[Cartesian Coordinate Plane]!

#did_you_know_box("Did You Know?", [Mochi's Hallway-Then-Elevator Rule!])[Always read #raw("(x, y)") in alphabetical order: #strong[walk down the hallway (#raw("X")) first, then ride the elevator (#raw("Y")) up or down!] Mixing up #raw("(30, 10)") with #raw("(10, 30)") lands you in two completely different rooms.]

== Lesson 9.2: High-Resolution Braille Canvas, #raw("geo_axes"), and #raw("geo_point")

#book_figure("../assets/vec_cartesian_plane_en.svg", width: 98%)[Vector Diagram: The Cartesian Plane (X, Y), Quadrants I–IV, and Treasure Trail A → B → C]

=== How KlastOS Draws Crisp Geometry in the Terminal

Wait—how can a text terminal draw smooth diagonal lines and round circles?!

KlastOS uses a clever engineering trick: every single character box on your screen (#raw("8 × 16") pixels) can display a #strong[Unicode Braille pattern] made of #strong[#raw("2 × 4") tiny dots] (#raw("8") independent sub-pixels per character!). So when you create a #strong[#raw("108 × 64")] canvas, it fits neatly inside #raw("54") columns by #raw("16") rows of text while giving your drawings #strong[6,912 sharp, square sub-pixels]!

#emph[(Bonus: If you also call #raw("canvas_open(\"My Drawing\")"), KlastOS's #raw("KlastWM") window manager opens a graphical pixel-mode geometry window right beside your terminal!)]

Here are the #strong[4 core commands] to set up your treasure map:

+ #strong[#raw("canvas_create(width, height)")] — prepares a clean drawing sheet (e.g., #raw("canvas_create(108, 64)")).
+ #strong[#raw("geo_axes(origin_x, origin_y, step)")] — places #raw("(0, 0)") at #raw("(origin_x, origin_y)") (for a #raw("108 × 64") canvas, #raw("(54, 32)") puts #raw("(0, 0)") dead-center!), draws the #raw("X") and #raw("Y") axes with tick marks every #raw("step") units, and activates school-math coordinates (#raw("+X") right, #raw("+Y") up!).
+ #strong[#raw("geo_point(x, y, label)")] — plots a bold point at #raw("(x, y)") and writes its name (#raw("\"A\""), #raw("\"B\""), #raw("\"C\"")).
+ #strong[#raw("canvas_show()")] — prints the framed canvas onto your screen!

#safety_net_box("Safety Net", ["I Plotted My Points, Ran the Script, and Saw No Picture!"])[Drawing commands like #raw("geo_point") and #raw("geo_line") sketch onto an invisible canvas backstage first. Always call #strong[#raw("canvas_show()")] at the end to unveil your finished drawing on screen! Also check that your #raw("(x, y)") numbers fit inside your canvas (#raw("-50..+50") horizontally and #raw("-30..+30") vertically on a centered #raw("108 × 64") sheet); points drawn off the edge are clipped safely without crashing.]

````ks
-- Lesson 9.2: Mochi's Coordinate Treasure Hunt
-- Save as treasure_xy.ks and run with: run treasure_xy.ks

-- 1. Create a 108x64 sub-pixel canvas and center (0, 0) at (54, 32) with ticks every 10 units
canvas_create(108, 64)
geo_axes(54, 32, 10)

-- 2. Plot three treasure stars matching Mochi's parchment map!
geo_point(-30, -10, "A")
geo_point(10, 0, "B")
geo_point(30, 15, "C")

-- 3. Draw the trail connecting A -> B -> C and show the canvas!
geo_line(-30, -10, 10, 0)
geo_line(10, 0, 30, 15)
canvas_show()

let dist_ab = geo_distance(-30, -10, 10, 0)
let dist_bc = geo_distance(10, 0, 30, 15)
print("Trail A -> B: " + str(dist_ab) + " steps | Trail B -> C: " + str(dist_bc) + " steps!")
````

#pagebreak(weak: true)
= Chapter 10: Drawing & Measuring Plane Shapes

#book_figure("../assets/ch9_shapes_compass.png", width: 96%)[Plane Geometry on Mochi's Workbench: triangles, rectangles, and concentric circles]

== Lesson 10.1: Segments & Triangles (#raw("geo_line"), #raw("geo_triangle"), #raw("geo_distance"), #raw("geo_triangle_area"))

Once you can plot points, you can build every polygon in geometry!

=== Line Segments & Pythagoras' Distance

- #strong[#raw("geo_line(x1, y1, x2, y2)")] connects two points with a razor-sharp straight segment.
- #strong[#raw("geo_distance(x1, y1, x2, y2)")] measures the exact rounded length between two points using the #strong[Pythagorean Theorem]: \$$d = sqrt((x_2 - x_1)^2 + (y_2 - y_1)^2)$\$

#did_you_know_box("Did You Know?", [Drawing Slanted Lines Without Fractions!])[In 1962, computer engineer #strong[Jack Bresenham] invented a lightning-fast line-drawing algorithm that decides which pixel to light up next using #emph[only] whole-number addition and subtraction—zero slow decimal division! KlastOS uses Bresenham's exact algorithm inside #raw("geo_line") and #raw("geo_triangle") today.]

=== Exploring Famous Triangles with #raw("geo_triangle")

Calling #strong[#raw("geo_triangle(ax, ay, bx, by, cx, cy)")] connects vertices #raw("A"), #raw("B"), and #raw("C") into $triangle A B C$:

- #strong[Perimeter:] Add the three side lengths (#raw("ab + bc + ca"))—imagine walking all the way around the outer fence of the triangle!
- #strong[Area:] Call #strong[#raw("geo_triangle_area(ax, ay, bx, by, cx, cy)")] to count how many $1 times 1$ unit squares fit inside $triangle A B C$!

Try testing two famous triangles from school geometry:

+ #strong[The #raw("30-40-50") Right Triangle] (#raw("A(0, 0)"), #raw("B(40, 0)"), #raw("C(0, 30)")): A $90 degree$ corner sits at #raw("A"). Notice how $30^2 + 40^2 = 900 + 1600 = 2500 = 50^2$, so #raw("geo_distance(40, 0, 0, 30)") returns #strong[#raw("50")], Perimeter $= 120$, and Area $= (40  times  30) / (2) = bold(600)$!
+ #strong[A Symmetric Near-Equilateral Triangle] (#raw("A(-20, -15)"), #raw("B(20, -15)"), #raw("C(0, 20)")): All three sides measure #strong[#raw("40")] units in #raw("geo_distance")!

#book_figure("../assets/geo_braille_and_pixel_window.png", width: 96%)[#raw("/examples/en/geometry.ks") rendering $triangle A B C$ on both the #raw("108×64") Braille TUI canvas (left) and the #raw("KlastWM") vector window (right)]

#book_figure("../assets/geo_dialog_and_window.png", width: 96%)[Side lengths $abs(A B), abs(B C), abs(C A)$, Perimeter, and Area summarized automatically inside a #raw("dialog_msg") card]

````ks
-- Lesson 10.1: Pythagoras' 30-40-50 Right Triangle Proof on Screen!
-- Save as pythagoras.ks and run with: run pythagoras.ks (or try: run /examples/en/geometry.ks)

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

print("Sides: |AB|=" + str(ab) + ", |CA|=" + str(ca) + ", Hypotenuse |BC|=" + str(bc))
print("Check Pythagoras: " + str(ab * ab) + " + " + str(ca * ca) + " = " + str(bc * bc) + "!")
print("Perimeter = " + str(perim) + " | Area = " + str(area) + " square units")
````

== Lesson 10.2: Squares, Rectangles, Circles & Loop Patterns (#raw("geo_rect"), #raw("geo_circle"))

#book_figure("../assets/vec_shapes_plate_en.svg", width: 98%)[Vector Diagram: 30–40–50 Right Triangle Proof (Left) and Concentric Circles in a 50×50 Square (Right)]

Let's add rectangles, squares, and circles to our artist's toolbox:

- #strong[#raw("geo_rect(x, y, width, height)")] — draws a rectangle starting at corner #raw("(x, y)") that stretches #raw("width") units across and #raw("height") units tall.
  - When #raw("width == height") (for example, #raw("geo_rect(-16, -16, 32, 32)")), you get a crisp #strong[Square] centered right around #raw("(0, 0)")!
  - #strong[#raw("geo_rect_perim(width, height)")] computes $2 times ("width" + "height")$.
  - #strong[#raw("geo_rect_area(width, height)")] computes $"width" times "height"$.
- #strong[#raw("geo_circle(cx, cy, radius)")] — draws a smooth circle centered at #raw("(cx, cy)") where every point on the rim sits #raw("radius") units away from the center!

#safety_net_box("Safety Net", [Centering a Square Around #raw("(0, 0)")!])[Notice that #raw("geo_circle(0, 0, 25)") measures from its #strong[center] #raw("(0, 0)"), whereas #raw("geo_rect(x, y, w, h)") starts from its #strong[corner] #raw("(x, y)")! To center a #raw("50 × 50") square perfectly around #raw("(0, 0)"), start its corner half-way left and half-way down at #strong[#raw("(-25, -25)")]: #raw("geo_rect(-25, -25, 50, 50)").]

=== Geometry + #raw("for") Loops = Mathematical Art!

Remember #raw("for") loops from #strong[Chapter 6]? Watch what happens when you draw #strong[five concentric circles] (circles sharing the same center #raw("(0, 0)") with growing radii #raw("5, 10, 15, 20, 25")) inside a framing square!

````ks
-- Lesson 10.2: Concentric Radar Rings & Framing Square!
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
````

#pagebreak(weak: true)
= Chapter 11: Visual Math & Randomness Lab — 4 Fun Projects to Build

== Project 1: Interactive Geometry Calculator

=== What You Will Build

Let's build a real interactive #strong[Geometry Homework Helper] (#raw("geo_calc.ks"))!

+ Uses #raw("dialog_choice") to let you choose #strong[Right Triangle], #strong[Rectangle], or #strong[Circle].
+ Asks for the dimensions with #raw("input_num(...)") (using #raw("math_min") / #raw("math_max") to make sure giant numbers stay cleanly visible inside our #raw("108 × 64") canvas!).
+ Draws your exact shape #strong[to scale] on the Cartesian coordinate axes (#raw("geo_axes")) AND pops up a #raw("dialog_msg") card with its #strong[Perimeter (or Circumference)] and #strong[Area]!

#emph[(Math Note for Circles: Since KlastScript works with fast whole numbers, we use $pi approx 314 / 100$ — so Circumference $2 pi r approx (628 times r) / 100$ and Area $pi r^2 approx (314 times r times r) / 100$!)]

````ks
-- ============================================================================
-- Project 1: Interactive Geometry Calculator
-- Save as geo_calc.ks and run with: run geo_calc.ks
-- ============================================================================

let choice = dialog_choice(
    "Geometry Lab",
    "Choose a plane shape to draw & measure:",
    [
        "Right Triangle",
        "Rectangle",
        "Circle"
    ]
)

canvas_open("Interactive Geometry Calculator")
canvas_create(108, 64)
geo_axes(54, 32, 10)

let report = ""

if choice == 0 then
    -- Right Triangle with legs 'b' (base) and 'h' (height)
    let b = input_num("Base length (5..45): ")
    let h = input_num("Height (5..28): ")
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
    let w = input_num("Width (6..80): ")
    let h = input_num("Height (6..50): ")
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
    let r = input_num("Radius (4..28): ")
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
dialog_msg("Geometry Results", report)
````

== Project 2: Shooting Stars & Night-Sky Constellations

#book_figure("../assets/vec_lab_projects_en.svg", width: 98%)[Vector Diagram: Big Dipper 7-Star Coordinate Plot & Bouncing Ball Wall-Reflection Vectors]

=== What You Will Build

Notice what happens when you create a canvas #strong[without] calling #raw("geo_axes"): #raw("(0, 0)") starts cleanly at the top-left corner of a dark starry sky (#raw("x") from #raw("0") to #raw("107"), #raw("y") from #raw("0") to #raw("63"))!

In #raw("constellations.ks"), we combine:

- #strong[#raw("rand_int")] inside a #raw("for") loop to scatter #strong[18 twinkling background stars] across the sky.
- #strong[Parallel Lists] #raw("star_x") and #raw("star_y") holding the 7 real stars of the #strong[Big Dipper (#emph[Ursa Major])], connected in order with #raw("geo_line")!
- A blazing #strong[shooting star] (#raw("geo_circle") head + #raw("geo_line") tail) streaking across the upper sky!

````ks
-- ============================================================================
-- Project 2: Night-Sky Constellation & Shooting Star
-- Save as constellations.ks and run with: run constellations.ks
-- ============================================================================

canvas_open("Night Sky - Big Dipper")
canvas_create(108, 64)

-- 1. Scatter 18 random twinkling background stars across the sky
for s in 1..=18 do
    let rx = rand_int(4, 103)
    let ry = rand_int(4, 59)
    geo_line(rx, ry, rx, ry)
end

-- 2. Coordinates of the 7 stars of the Big Dipper:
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
geo_line(62, 8, 92, 16)
geo_line(66, 10, 92, 16)
geo_circle(93, 16, 2)

canvas_show()
print("Look up! The 7 stars of the Big Dipper are shining on your Raspberry Pi!")
````

== Project 3: Bouncing Ball Animation

=== The Secret Behind Every Cartoon & Video Game!

How do video games make characters run and balls bounce when a screen can only show still pictures?

By drawing a sequence of slightly different #strong[frames], pausing for a fraction of a second with #strong[#raw("sleep_ms(120)")], and drawing the next frame! Here is our physics recipe inside a #strong[#raw("while")] loop:

+ Keep track of the ball's center #raw("(bx, by)") and its speed #raw("(vx, vy)") — how many units it moves horizontally and vertically each frame.
+ On every frame:
  - Create a fresh #raw("88 × 44") canvas, draw the outer arena wall #raw("geo_rect(1, 1, 85, 41)"), draw the ball #raw("geo_circle(bx, by, r)"), and call #raw("canvas_show()").
  - Move the ball: #raw("bx = bx + vx") and #raw("by = by + vy").
  - #strong[Wall Collision Check:] If the ball's edge reaches the left/right wall, flip its horizontal direction (#raw("vx = -vx"))! If it reaches the top/bottom wall, flip its vertical direction (#raw("vy = -vy"))!

````ks
-- ============================================================================
-- Project 3: Bouncing Ball Physics Animation!
-- Save as bounce.ks and run with: run bounce.ks  (Press Ctrl+C anytime to stop!)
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
````

== Project 4: Rolling the Dice (#raw("dice.ks")) — 1 Die & 2 Dice Probability!

#book_figure("../assets/vec_dice_probability_en.svg", width: 98%)[Probability Pyramid: Out of 36 Two-Dice Pairs, Sum 7 Has 6 Combinations vs. Only 1 for Sum 2 or 12!]

=== Part 1 (One Die) & Part 2 (The Mystery of Lucky #raw("7")!)

Have you ever noticed in board games like #emph[Catan] or #emph[Monopoly] that players roll a total of #strong[#raw("7")] with two dice #emph[way] more often than they roll #strong[#raw("2")] ("snake eyes") or #strong[#raw("12")]? Is #raw("7") magic—or can our Raspberry Pi uncover a cool math secret using #strong[#raw("rand_int(1, 6)")]?

Let's build a two-part #strong[Dice & Probability Lab] (#raw("dice.ks"), also pre-installed on your SD card as #raw("/examples/en/dice.ks")!):

+ #strong[Part 1 — Rolling 1 Die (#raw("1..6")) with ASCII Pips (#raw("o")):]   We build a reusable #raw("draw_die(face)") function that draws a real 5-line ASCII card showing the pips (#raw("o")) for numbers #raw("1") through #raw("6"), just like a wooden board-game cube! Every face #raw("1, 2, 3, 4, 5, 6") has the #strong[exact same chance] ($1$ out of $6$).
+ #strong[Part 2 — Rolling 2 Dice & Counting Sums (#raw("2..12")):]   Next, #raw("dialog_choice") lets you roll #strong[2 dice] #raw("20") times (or #raw("60") times!) in a loop. On every throw, we add #raw("die1 + die2"), tally the score inside a 13-locker list #raw("counts") (#raw("counts[sum] = counts[sum] + 1")), and draw a live #raw("#") bar chart right in the terminal!

=== Why Does #raw("7") Happen Six Times More Often Than #raw("2") or #raw("12")?

Imagine holding #strong[one Red die] and #strong[one Teal die]. Because each die has #raw("6") faces, there are $6  times  6 = bold(36)$ equally likely pairs:

- #strong[How many ways can you roll #raw("2")?] Only #strong[1 way]: #raw("1 + 1")!
- #strong[How many ways can you roll #raw("12")?] Only #strong[1 way]: #raw("6 + 6")!
- #strong[How many ways can you roll #raw("7")?] Count them—there are #strong[6 different ways]:   #raw("1 + 6"), #raw("2 + 5"), #raw("3 + 4"), #raw("4 + 3"), #raw("5 + 2"), and #raw("6 + 1")!

No matter what number lands on the first die, there is #emph[always] an exact partner on the second die that adds up to #raw("7")! That gives #raw("7") #strong[6 chances out of 36] (1 in 6 throws), making #raw("7") #strong[six times more likely] than #raw("2") or #raw("12")!

#did_you_know_box("Did You Know?", [Hardware True Randomness Inside Your Raspberry Pi!])[Where do KlastOS random numbers come from? The Raspberry Pi chip contains a real #strong[Hardware Random Number Generator (#raw("HRNG"))] that measures microscopic thermal noise inside silicon transistors—like flipping millions of tiny electronic coins every second!]

#safety_net_box("Safety Net", [Why Didn't #raw("7") Win on My Very First 20-Roll Test?])[True randomness is bumpy in small batches! If you flip a fair coin 4 times, you might easily get 3 heads and 1 tail. In #raw("20") rolls, #raw("6") or #raw("8") (which each have #raw("5") combinations!) will occasionally beat #raw("7"). Run the #strong[#raw("60 Rolls")] option in #raw("dice.ks"), and watch the bar chart climb into a mountain peak centered right around #raw("6, 7, 8")!]

````ks
-- ============================================================================
-- Project 4: Rolling the Dice — 1 Die ASCII Pips & 2 Dice Probability Lab
-- Save as dice.ks and run with: run dice.ks  (or try: run /examples/en/dice.ks)
-- ============================================================================

-- Helper function: draws a crisp ASCII die face with 'o' pips for 1..6
func draw_die(face)
    print("  +-------+")
    if face == 1 then
        print("  |       |")
        print("  |   o   |")
        print("  |       |")
    elseif face == 2 then
        print("  | o     |")
        print("  |       |")
        print("  |     o |")
    elseif face == 3 then
        print("  | o     |")
        print("  |   o   |")
        print("  |     o |")
    elseif face == 4 then
        print("  | o   o |")
        print("  |       |")
        print("  | o   o |")
    elseif face == 5 then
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

-- Helper function: builds a horizontal bar of '#' blocks for our chart
func make_bar(n)
    let bar = ""
    for k in 0..n do
        bar = bar + "#"
    end
    return bar
end

-- === PART 1: Roll a Single Die (1..6) ===
print("=== PART 1: Rolling 1 Die ===")
let single = rand_int(1, 6)
print("Mochi rolled a single die -> " + str(single) + "!")
draw_die(single)
print("")

-- === PART 2: Two Dice & Probability Explorer ===
let mode = dialog_choice(
    "Mochi's Dice Lab",
    "Part 1 rolled a " + str(single) + "! Now choose a 2-Dice experiment:",
    [
        "Roll 2 Dice Once (Draw Both Dice!)",
        "Roll 2 Dice 20 Times (Probability Bar Chart)",
        "Roll 2 Dice 60 Times (Big Mountain Chart!)"
    ]
)

if mode == 0 then
    let d1 = rand_int(1, 6)
    let d2 = rand_int(1, 6)
    let total = d1 + d2
    print("=== PART 2: Rolling 2 Dice ===")
    print("Die #1: " + str(d1))
    draw_die(d1)
    print("Die #2: " + str(d2))
    draw_die(d2)
    let msg = "Die 1 (" + str(d1) + ") + Die 2 (" + str(d2) + ") = Sum " + str(total) + "!"
    print(msg)
    dialog_msg("Two-Dice Roll", msg)
else
    let rolls = 20
    if mode == 2 then
        rolls = 60
    end

    -- Lockers 0..12 so counts[sum] stores how many times 'sum' (2..12) appeared!
    let counts = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]

    for r in 1..=rolls do
        let d1 = rand_int(1, 6)
        let d2 = rand_int(1, 6)
        let sum = d1 + d2
        counts[sum] = counts[sum] + 1
    end

    print("=== Two-Dice Sum Chart (" + str(rolls) + " rolls) ===")
    let best_sum = 2
    for s in 2..=12 do
        let label = str(s)
        if s < 10 then
            label = " " + label
        end
        print("  Sum " + label + " : " + make_bar(counts[s]) + " (" + str(counts[s]) + ")")
        if counts[s] > counts[best_sum] then
            best_sum = s
        end
    end

    let summary = "In " + str(rolls) + " throws of 2 dice, Sum " + str(best_sum) + " appeared most (" + str(counts[best_sum]) + " times), while Sum 2 appeared " + str(counts[2]) + " times and Sum 12 appeared " + str(counts[12]) + " times!"
    dialog_msg("Probability Results", summary)
end
````

#pagebreak(weak: true)
= Appendix: KlastScript Quick Reference Cheat Sheet

#did_you_know_box("Did You Know?", [Your 1-Page Pilot's Card!])[Keep this cheat sheet next to your keyboard! Every #raw("KlastWM") shortcut, file command, keyword, dialog window, list helper, and #raw("geo_*") function in #strong[KlastScript v0.1 "Mochi"] is summarized right here.]

== 1. #raw("KlastWM"), Files, Terminal & #raw("KlastEdit") Shortcuts

#book_table(columns: (38%, 62%), header: ([Action], [Command or Key],),
    [Switch window focus / Monocle zoom],
    [#strong[#raw("Alt+Tab")] #emph[(focus)]  •  #strong[#raw("Alt+M")] #emph[(full-screen Monocle)]],
    [Open terminal / Close active window],
    [#strong[#raw("Alt+Enter")] #emph[(terminal)]  •  #strong[#raw("Alt+Q")] #emph[(close window)]],
    [List, view, or create folders/files],
    [#raw("ls")  •  #raw("ls /examples/en")  •  #raw("cat file.txt")  •  #raw("mkdir /my_games")],
    [Copy or delete a file],
    [#raw("cp a.ks backup.ks")  •  #raw("rm backup.ks")],
    [System badge with Mochi],
    [#raw("klastfetch")],
    [Open code editor],
    [#raw("edit my_program.ks")],
    [Type code in #raw("KlastEdit")],
    [Press #strong[#raw("i")] (#raw("-- INSERT --")), type code, press #strong[#raw("Esc")] (#raw("-- NORMAL --"))],
    [Save & close #raw("KlastEdit")],
    [Type #strong[#raw(":wq")] + #strong[#raw("Enter")] #emph[(or #raw(":w") save, #raw(":q!") quit unsaved, #raw("Tab") top bar)]],
    [Run a #raw(".ks") script],
    [#raw("run my_program.ks") #emph[(or #raw("run --bg my_program.ks") in background)]],
    [Live interactive playground],
    [#raw("repl") #emph[(type #raw("exit") to return to #raw("klastos>"))]],
    [Stop any running script],
    [#strong[#raw("Ctrl+C")]]
)

== 2. Core Language Syntax & Operators

#book_table(columns: (26%, 30%, 44%), header: ([Concept], [KlastScript Syntax], [Explanation],),
    [#strong[Comment]],
    [#raw("-- note for humans")],
    [Ignored by KlastScript],
    [#strong[Create variable]],
    [#raw("let age = 11")],
    [Creates box #raw("age") with #raw("11")],
    [#strong[Update variable]],
    [#raw("age = age + 1")],
    [Updates existing box],
    [#strong[Data types]],
    [#raw("42"), #raw("\"text\""), #raw("true")/#raw("false"), #raw("[1, 2]"), #raw("null")],
    [#raw("Int"), #raw("String"), #raw("Bool"), #raw("List"), #raw("Null")],
    [#strong[Math operators]],
    [#raw("+"), #raw("-"), #raw("*"), #raw("/"), #raw("%")],
    [Add, subtract, multiply, integer divide, remainder (modulo)],
    [#strong[Comparisons]],
    [#raw("=="), #raw("!="), #raw("<"), #raw(">"), #raw("<="), #raw(">=")],
    [Equal, not equal, less, greater, less/equal, greater/equal],
    [#strong[Logic]],
    [#raw("and"), #raw("or"), #raw("not")],
    [Both true (#raw("and")), at least one true (#raw("or")), invert (#raw("not"))],
    [#strong[Decision (#raw("if"))]],
    [#raw("if c1 then ... elseif c2 then ... else ... end")],
    [Chooses branch where condition is #raw("true")],
    [#strong[#raw("while") loop]],
    [#raw("while cond do ... end")],
    [Repeats while #raw("cond") is #raw("true")],
    [#strong[#raw("for") range]],
    [#raw("for i in 1..=10 do ... end")],
    [Counts #raw("1") to #raw("10") (#raw("0..n") stops at #raw("n - 1"))],
    [#strong[#raw("for") each]],
    [#raw("for item in list do ... end")],
    [Visits each element in #raw("list")],
    [#strong[Loop controls]],
    [#raw("break")  •  #raw("continue")],
    [Exit loop early / Skip to next turn],
    [#strong[Function (#raw("func"))]],
    [#raw("func add(a, b) return a + b end")],
    [Reusable mini-machine]
)

== 3. Console, Lists, Math, Dialogs & Timing

#book_table(columns: (32%, 20%, 48%), header: ([Function], [Returns], [What It Does],),
    [#raw("print(x)")],
    [#raw("Null")],
    [Prints text or value to terminal],
    [#raw("input(prompt)")],
    [#raw("String")],
    [Waits for typed text + #raw("Enter")],
    [#raw("input_num(prompt)")],
    [#raw("Int")],
    [Waits for a valid integer (auto-retries!)],
    [#raw("dialog_msg(title, msg)")],
    [#raw("Null")],
    [Framed TUI message box with #raw("[ OK ]")],
    [#raw("dialog_ask(title, q)")],
    [#raw("String")],
    [Framed TUI text-input box],
    [#raw("dialog_choice(t, q, list)")],
    [#raw("Int")],
    [Arrow-key menu; returns #raw("0..len-1")],
    [#raw("str(val)") / #raw("int(val)")],
    [#raw("String")/#raw("Int")],
    [Converts value to text / integer],
    [#raw("len(x)")],
    [#raw("Int")],
    [Length of a #raw("List") or #raw("String")],
    [#raw("push(list, item)")],
    [#raw("List")],
    [Returns list with #raw("item") added at end],
    [#raw("rand_int(min, max)")],
    [#raw("Int")],
    [Random integer from #raw("min") to #raw("max")],
    [#raw("math_abs(n)") / #raw("math_sqrt(n)")],
    [#raw("Int")],
    [Absolute value $abs(n)$ / Integer $floor(sqrt(n))$],
    [#raw("math_min(a, b)") / #raw("math_max(a, b)")],
    [#raw("Int")],
    [Smaller / Larger of two integers],
    [#raw("sleep_ms(ms)")],
    [#raw("Null")],
    [Pauses script #raw("ms") milliseconds (#raw("1000") = 1s)]
)

== 4. Plane Geometry & Canvas Commands (#raw("canvas_*") & #raw("geo_*"))

#book_table(columns: (38%, 62%), header: ([Function], [What It Does],),
    [#raw("canvas_create(w, h)")],
    [Creates & clears a #raw("w × h") sub-pixel TUI canvas (#raw("16..240 × 16..160"))],
    [#raw("canvas_mode(\"braille\")")],
    [Uses #raw("2×4") Unicode Braille dots (or #raw("\"ascii\"") for #raw("# * . - | +"))],
    [#raw("canvas_open(title)")],
    [Opens a live companion pixel window in #raw("KlastWM")],
    [#raw("canvas_show()")],
    [Renders the framed geometry canvas to the screen],
    [#raw("geo_axes(ox, oy, step)")],
    [Places Cartesian #raw("(0,0)") at #raw("(ox, oy)") (#raw("+X") right, #raw("+Y") up) with ticks],
    [#raw("geo_point(x, y, label)")],
    [Plots point #raw("(x, y)") and draws text #raw("label") (#raw("\"A\""), #raw("\"B\""))],
    [#raw("geo_line(x1, y1, x2, y2)")],
    [Draws straight line segment between two points],
    [#raw("geo_triangle(x1,y1, x2,y2, x3,y3)")],
    [Draws triangle connecting three vertices],
    [#raw("geo_rect(x, y, w, h)")],
    [Draws rectangle of size #raw("w × h") from corner #raw("(x, y)")],
    [#raw("geo_circle(cx, cy, r)")],
    [Draws circle centered at #raw("(cx, cy)") with radius #raw("r")],
    [#raw("geo_distance(x1, y1, x2, y2)")],
    [Returns rounded distance $sqrt((x_2 - x_1)^2 + (y_2 - y_1)^2)$],
    [#raw("geo_triangle_area(x1,y1, x2,y2, x3,y3)")],
    [Returns integer area of $triangle A B C$],
    [#raw("geo_rect_area(w, h)") / #raw("geo_rect_perim(w, h)")],
    [Returns rectangle area ($w dot h$) / perimeter ($2 (w + h)$)]
)

#emph[(Bonus Hardware Preview: Ready to wire real LEDs and buttons to your Raspberry Pi? KlastScript also includes #raw("gpio_mode(pin, \"OUTPUT\")"), #raw("gpio_write(pin, 1)"), and #raw("gpio_read(pin)")—check out #raw("run /examples/en/blink.ks")!)]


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
