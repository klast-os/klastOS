// Auto-generated Blurb 5x8 in (127 x 203.2 mm) Volume I Technical Reference Manuscript
// Edition: EN

#let body_font = sys.inputs.at("body_font", default: "Helvetica Neue")
#let book_title_str = "KlastOS: System Architecture & User Manual"

#set document(
  title: "KlastOS: System Architecture & User Manual",
  author: "KlastOS Project Contributors",
)

#set text(
  font: body_font,
  size: 10pt,
  fill: luma(14),
  lang: "en",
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
    #text(size: 10pt, weight: "bold", fill: luma(35))[System Engineering Notes & Register Worksheet]
    #v(0.8mm)
    #text(size: 8pt, style: "italic", fill: luma(85))[Reserved engineering grid for custom Actor message protocols, GPIO pinouts, and MMIO offsets.]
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
    #text(size: 6.7pt, weight: "bold", tracking: 0.85pt, fill: luma(75))[VOLUME I  •  SYSTEM ARCHITECTURE & TECHNICAL REFERENCE]
    #v(3mm)
    #line(length: 44mm, stroke: 0.6pt + luma(150))
    #v(6mm)
    #text(size: 25pt, weight: "bold", tracking: 0.6pt, fill: luma(10))[KlastOS]
    #v(3mm)
    #text(size: 11pt, style: "italic", fill: luma(50))[System Architecture, Installation & User Manual]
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
  
#text(size: 11.5pt, weight: "bold")[KlastOS: System Architecture, Installation & User Manual] \
#text(size: 8.8pt, style: "italic", fill: luma(60))[Volume I of the KlastOS Documentation Set • Release v0.1.0 "Mochi"]

#v(2.5mm)
#text(size: 8.2pt)[
  *First Print Edition* — Companion Volume to *Discovering Programming with KlastScript & Mochi* \
  *Trim Specification:* Blurb Trade Book 5 × 8 in (127 × 203.2 mm), Asymmetric Duplex Margins \
  *Target Architectures:* ARMv6 (`BCM2835`), AArch64 (`BCM2837`), and RISC-V (`RV64GC`)
]

#v(3mm)
#line(length: 100%, stroke: 0.5pt + luma(150))
#v(2.5mm)

#text(size: 9pt, weight: "bold")[Dual Open-Source & Open-Documentation Licensing]

#v(1.5mm)
#block(fill: luma(245), stroke: 0.5pt + luma(170), radius: 3pt, inset: 3mm, width: 100%)[
  #text(size: 8.2pt)[
    *1. Documentation, Prose & Architectural Diagrams — CC BY-SA 4.0* \
    © 2026 KlastOS Project Contributors. All technical prose, architectural tables, and system diagrams in this volume are licensed under the *Creative Commons Attribution-ShareAlike 4.0 International License (`CC BY-SA 4.0`)*: \
    #link("https://creativecommons.org/licenses/by-sa/4.0/")[#raw("https://creativecommons.org/licenses/by-sa/4.0/")] \
    `CC BY-SA 4.0` is officially certified compatible with `GNU GPLv3`, allowing documentation and software sources to evolve together freely.
  ]
]

#v(1.8mm)
#block(fill: luma(245), stroke: 0.5pt + luma(170), radius: 3pt, inset: 3mm, width: 100%)[
  #text(size: 8.2pt)[
    *2. Kernel, Drivers, Shell, Services & Code Examples — GNU GPLv3* \
    © 2026 KlastOS Project Contributors. The *KlastOS* operating system kernel, BCM283x drivers, `ShellActor`, `KlastWM`, `KlastEdit`, `KlastBrowser`, `KlastScript`, all printed Rust/KlastScript code listings, and the *Mochi* mascot software assets are free software licensed under the *GNU General Public License v3.0 or later (`GNU GPLv3`)*: \
    #link("https://www.gnu.org/licenses/gpl-3.0.html")[#raw("https://www.gnu.org/licenses/gpl-3.0.html")]
  ]
]

#v(2.2mm)
#text(size: 8pt, fill: luma(35))[
  *Attribution & Freedom to Remix:* You are free to redistribute, print, translate, and modify both this manual and the KlastOS source tree, provided you retain attribution to the *KlastOS Project* and official mascot *Mochi* and distribute derivative works under the respective `CC BY-SA 4.0` and `GNU GPLv3+` licenses.
]

]

// ============================================================================
// PAGE 3+: AUTOMATIC TABLE OF CONTENTS
// ============================================================================
#pagebreak()
#block(width: 100%)[
  #set par(justify: false)
  #text(size: 14.5pt, weight: "bold")[Contents]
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
= Preface: Why Build Another Operating System?

Every generation of systems programmers inherits a paradox. The computers on our desks and in our pockets are miracles of silicon engineering—capable of billions of operations per second—yet the mainstream operating systems running on them (Linux, Windows, macOS) have grown into sprawling monuments of thirty to fifty million lines of historical C and C++ code. To a curious student, maker, or embedded engineer asking #emph["What actually happens between power-on and pixels appearing on my screen?"], modern operating systems feel less like an open workshop and more like a sealed black box.

#strong[KlastOS] (#raw("v0.1.0 \"Mochi\"")) was born from a simple conviction: #strong[an operating system can be small enough for one person to read from boot assembly to web browser in a weekend, safe enough that user code cannot corrupt the machine, and welcoming enough for a ten-year-old to program on day one.]

This dual ambition shapes every architectural line in the repository.

== Mission 1 — An Educational Laboratory for Makers & OS Enthusiasts

Most hobbyist and university operating systems faithfully re-implement 1970s UNIX: a monolithic C kernel, preemptive threads mutating shared kernel structures behind lock hierarchies, #raw("fork()") and #raw("exec()"), and a POSIX syscall layer. That path is historically important, yet it hides an entire universe of cleaner systems design.

KlastOS invites makers, students, and systems engineers into a different laboratory:

- #strong[100% Bare-Metal #raw("#![no_std]") Rust (Edition 2024):] Written from scratch with zero Linux, libc, or POSIX dependencies. Across the Hardware Abstraction Layer (#raw("klastos-hal")), 2D rasterizer (#raw("klastos-gfx")), system services (#raw("klastos-services")), and scripting engine (#raw("klastos-klastscript")), #raw("#![forbid(unsafe_code)]") is enforced by the compiler. Hardware #raw("unsafe") blocks are quarantined inside thin architecture crates (#raw("klastos-arch-arm"), #raw("klastos-arch-aarch64")), SoC MMIO register drivers (#raw("klastos-bcm283x")), and the kernel's coalescing free-list heap allocator (#raw("FreeListAllocator")).
- #strong[Pure Actor-Based Micro-Architecture:] Every driver, filesystem, window compositor, network stack, editor, browser, and script runner is an isolated state machine implementing the #raw("klastos_kernel::Actor") trait. Actors share #strong[zero mutable memory]; they interact exclusively by sending typed #raw("Message") values to bounded mailboxes (#raw("ActorId")).
- #strong[Radical Inspectability:] Because communication flows through explicit mailboxes rather than hidden shared pointers, the entire running system is transparent at runtime. Typing #raw("ps") or launching #raw("top") displays live message counters, mailbox depths, lifecycle states (#raw("READY"), #raw("FW_WT"), #raw("NO_FW")), and exact per-actor heap attribution—tracking memory ownership even as #raw("DrawList") frames and file buffers move from one actor to another.

== Mission 2 — A Safe, Playful Gateway into Programming for Children

The second half of KlastOS's mission looks back fondly to the golden era of 1980s and early-1990s home microcomputers: the #strong[BBC Micro], #strong[Sinclair ZX Spectrum], #strong[Commodore 64], and the Romanian #strong[HC] family (#strong[HC-85], #strong[HC-90], #strong[HC-91], #strong[HC-2000]). When a child flipped the power switch on those machines, there were no login walls, notification feeds, background telemetry daemons, or multi-gigabyte IDE downloads. Within two seconds, a blinking prompt invited the user to write code and command the screen.

KlastOS brings that calm, self-contained immediacy to a \$15 #strong[Raspberry Pi Zero W] or #strong[Raspberry Pi Zero 2 W]:

- #strong[Instant Boot into Creation:] Within \~1.5 seconds of applying power, our mascot #strong[Mochi] greets the learner on the native VideoCore IV boot splash screen and opens #raw("KlastWM") alongside the #raw("klastos>") shell, the modal #raw("KlastEdit") editor, the #raw("klast") offline/online Markdown reader (pre-loaded with bilingual manuals under #raw("/manual/") and #raw("/os-manual/")), and the built-in #strong[KlastScript] (#raw(".ks")) educational language.
- #strong[Architectural Safety Rails for Beginners:] The very same actor boundaries engineered for systems reliability double as child-proof safety rails:
  - #strong[Cooperative Step Budgeting:] #raw("ScriptActor") executes KlastScript bytecode in #raw("256")-instruction cooperative slices (#raw("DEFAULT_STEP_BUDGET")). If a beginner writes #raw("while true do end"), the compositor, clock, and keyboard never freeze—pressing #raw("Ctrl+C") dispatches an urgent #raw("Message::ScriptInterrupt") to the front of the actor's inbox and halts the script cleanly.
  - #strong[Hardware Pin Guardrails:] #raw("GpioActor") enforces a compile-time #raw("USER_SAFE_GPIO_PINS") allowlist of 19 header pins, rejecting accidental writes to the Raspberry Pi's active UART, SD/EMMC storage controller, or CYW43 Wi-Fi SDIO bus before they ever touch MMIO silicon.
  - #strong[Visual Joy:] Built-in TUI dialog windows (#raw("dialog_msg"), #raw("dialog_ask"), #raw("dialog_choice")) and a #raw("2×4") Unicode Braille / pixel-forwarded plane geometry canvas (#raw("geo_axes"), #raw("geo_triangle"), #raw("geo_circle")) turn abstract school math and algorithms into immediate visual creations.

#pagebreak(weak: true)
= Chapter 0: A Short History of Message-Passing & Actor-Based Operating Systems

To understand #emph[why] KlastOS replaces shared-memory threads and monolithic kernel calls with actors and typed messages, it helps to trace the fifty-year lineage of ideas on whose shoulders KlastOS stands.

== 1973 — Carl Hewitt's Actor Model

In 1973, #strong[Carl Hewitt], #strong[Peter Bishop], and #strong[Richard Steiger] at MIT published #emph["A Universal Modular ACTOR Formalism for Artificial Intelligence."] Faced with the growing complexity of concurrent programs, Hewitt proposed a deceptively simple universal primitive: the #strong[Actor].

An actor is an independent computational entity encapsulating private state and behavior. In response to a message it receives, an actor may strictly perform three finite actions:

+ Send a finite number of messages to other actors whose addresses it knows.
+ Spawn a finite number of new actors.
+ Designate the internal state with which it will process the #emph[next] incoming message.

Crucially, #strong[no two actors ever read or mutate each other's memory concurrently.] Data races, lock-ordering deadlocks, and priority inversions across shared mutexes vanish by construction.

== 1978 — Tony Hoare's Communicating Sequential Processes (CSP)

Five years later, #strong[C. A. R. (Tony) Hoare] published #emph["Communicating Sequential Processes"] (1978), providing an algebraic calculus for concurrent sequential tasks interacting solely via explicit input/output communication primitives rather than shared global variables. Hoare's aphorism—later popularized by Rob Pike in Go and embraced by Rust's channel ecosystem—became a cornerstone of modern systems engineering:

#tech_quote("Architectural Quote")[#emph["Do not communicate by sharing memory; instead, share memory by communicating."]]

CSP formalized the discipline of #strong[typed communication protocols], directly inspiring KlastOS's closed, exhaustively checked #raw("klastos_kernel::Message") enum.

== The 1980s — The INMOS Transputer & Helios OS

During the 1980s, British semiconductor pioneer #strong[INMOS] proved that message-passing concurrency was not merely an academic abstraction—it could run close to bare silicon. Designed alongside David May's CSP-derived #strong[Occam] language, the #strong[Transputer] embedded hardware message links and an ultra-lightweight microcoded scheduler directly onto a single VLSI chip, intentionally omitting complex virtual-memory MMUs to maximize deterministic throughput.

Operating systems built for Transputer networks—most notably #strong[Helios OS] (architected by Tim King at Perihelion Software)—demonstrated that filesystems, window servers, and device drivers structured as message-passing servers could achieve remarkable responsiveness on modest embedded hardware without heavy page-table switching overhead.

== 1986 — Erlang & the BEAM Virtual Machine (Joe Armstrong)

At Ericsson's Computer Science Laboratory in 1986, #strong[Joe Armstrong], #strong[Robert Virding], and #strong[Mike Williams] set out to achieve nine-nines (#raw("99.9999999%")) availability for telephone switches. Their creation, #strong[Erlang] (and its #strong[BEAM] runtime), combined Hewitt's actor isolation with preemptive/reduction-counted lightweight scheduling:

- Every Erlang process owns an isolated heap, executes a bounded budget of #strong[reductions] before yielding cooperatively to the scheduler, and communicates purely via asynchronous mailbox messages.
- Because a failing process cannot corrupt any sibling's memory, Erlang pioneered #strong["let it crash"] fault isolation: supervisors simply terminate or restart misbehaving actors while the rest of the switch keeps routing calls uninterrupted.

KlastOS brings BEAM-style reduction budgeting directly down to bare-metal Rust: #raw("ScriptActor") yields every #raw("256") VM instructions, #raw("StorageActor") yields every #raw("2 KiB") firmware chunk, and #raw("Scheduler::poll_io_and_step") caps turns per I/O pump (#raw("MAX_TURNS_PER_PUMP = 64")) so serial and UI latency never starve.

== Late 1980s–1990s — Plan 9 from Bell Labs, QNX, and L4 Microkernels

Even the creators of UNIX recognized that monolithic UNIX had grown too tangled. At Bell Labs in the late 1980s, #strong[Ken Thompson], #strong[Rob Pike], #strong[Dave Presotto], and #strong[Phil Winterbottom] built #strong[Plan 9 from Bell Labs], unifying window systems (#raw("rio")), editors (#strong[Acme]), and network services around a clean message protocol (#raw("9P")). Rob Pike's #emph[Acme] programmer's editor—with its minimalist text-driven command tag bar—directly inspired #raw("KlastEdit")'s #raw("[ Save | Reload | Exec | Close ]") top tag bar and #raw(":exec") text-transformation verbs in KlastOS.

In parallel, industrial microkernels proved message passing in hard real-time and embedded domains:

- #strong[QNX] (Gordon Bell and Dan Dodge) moved device drivers, filesystems, and networking out of the kernel into isolated message-passing processes, powering mission-critical spacecraft, medical devices, and automotive dashboards.
- #strong[Jochen Liedtke's L4] microkernel family (1993 onward) shattered the myth that IPC had to be slow, proving that carefully engineered message-passing kernels could achieve orders-of-magnitude smaller Trusted Computing Bases (TCBs) with minimal overhead.

== 2000s–2020s — Singularity, Redox OS, and Tock OS

Traditional microkernels like QNX and L4 still relied on hardware MMU page tables to isolate server processes—incurring TLB flushes and context-switch penalties on tiny single-core microcontrollers or ARM11 boards.

In 2005, #strong[Galen Hunt] and #strong[James Larus] at Microsoft Research unveiled #strong[Singularity], an experimental operating system written in a type-safe language (Sing\#) using #strong[Software-Isolated Processes (SIPs)] inside a single physical address space. Singularity proved a landmark result: when a compiler guarantees memory safety and forbids arbitrary pointer forging, #strong[language-enforced isolation + zero-copy channel ownership transfer] outperforms hardware MMU process switching while preserving strong fault boundaries!

Over the past decade, #strong[Rust] brought zero-cost, garbage-collector-free compile-time memory safety to bare-metal systems programming:

- #strong[Redox OS] (Jeremy Soller) demonstrated a full UNIX-like microkernel ecosystem written in Rust.
- #strong[Tock OS] demonstrated capsule-based compile-time isolation (#raw("#![forbid(unsafe_code)]")) for resource-constrained Cortex-M and RISC-V microcontrollers without an MMU.

== Where KlastOS Fits In

#strong[KlastOS] synthesizes these fifty years of systems lineage into a cohesive, single-address-space #raw("#![no_std]") Rust 2024 operating system purpose-built for pocket-sized single-board computers:

#os_table(columns: (34%, 66%), font_size: 8.1pt, header: ([Historical Influence], [Realization Inside KlastOS (#raw("v0.1.0 \"Mochi\""))],),
    [#strong[Hewitt's Actor Model (1973)]],
    [#raw("klastos_kernel::Actor") trait, private actor structs, asynchronous #raw("ActorId") mailboxes (#raw("DEFAULT_INBOX_CAPACITY = 256")).],
    [#strong[Hoare's CSP (1978)]],
    [Closed, exhaustively matched #raw("Message") protocol (#raw("StorageCmd"), #raw("WmAction"), #raw("GpioCmd"), #raw("DrawList"), #raw("HttpFetchRequest")).],
    [#strong[Erlang / BEAM Reductions (1986)]],
    [Cooperative 40 Hz #raw("Scheduler"), #raw("256")-step #raw("KlastScriptVm") slices, #raw("2048 B") #raw("ReadBlob") chunks, urgent front-of-inbox interrupts.],
    [#strong[Plan 9 & Acme (1990s)]],
    [#raw("KlastWM") tiling/monocle compositor (#raw("DrawList") IPC) and #raw("KlastEdit")'s Acme-inspired #raw("[ Save | Reload | Exec | Close ]") tag bar.],
    [#strong[Singularity & Tock OS (2005–2020s)]],
    [Single-address-space software isolation via #raw("#![forbid(unsafe_code)]") + #raw("Message::owned_heap_bytes()") zero-copy ownership accounting—zero MMU/TLB overhead on ARMv6 Raspberry Pi Zero!]
)

With this historical foundation in place, Chapter 1 dives straight into the concrete crate hierarchy, memory model, and live actor topology of KlastOS.

#pagebreak(weak: true)
= Chapter 1: Philosophy & Architecture Overview

== 1.1 Why a #raw("#![no_std]") Rust Actor Microkernel Instead of POSIX/UNIX?

POSIX and UNIX were designed in an era of multi-user time-sharing minicomputers equipped with hardware Memory Management Units (MMUs), swap disks, and C compilers without static ownership verification. Importing the full POSIX model onto a single-user embedded board such as the #strong[Raspberry Pi Zero W] (a single-core #raw("1 GHz") ARM1176JZF-S with #raw("512 MiB") RAM) introduces three structural costs:

+ #strong[Ambient Authority & Shared-State Fragility:] In a monolithic C kernel, a bug in a filesystem parser, USB descriptor handler, or display routine executes in ring-0 supervisor mode with unrestricted pointers to all kernel memory.
+ #strong[Blocking Syscall Complexity:] Supporting synchronous blocking syscalls (#raw("read()"), #raw("select()"), #raw("futex()")) forces preemptive kernel stacks per thread, re-entrant interrupt locking, and subtle race conditions across drivers.
+ #strong[MMU Context-Switch & TLB Overhead on ARMv6:] Isolating small drivers (#raw("UART"), #raw("GPIO"), #raw("FAT32"), #raw("TCP/IP"), #raw("WM")) into separate POSIX user-space processes requires flushing or tagging ARMv6 virtual address spaces and copying payloads across #raw("copy_to_user") / #raw("copy_from_user") syscall boundaries on every I/O event.

#strong[KlastOS] takes a fundamentally different path—combining the #strong[single-address-space efficiency of a unikernel] with the #strong[strict modular decomposition of a message-passing microkernel]:

- #strong[Compile-Time Software Isolation (#raw("#![forbid(unsafe_code)]")):] Instead of relying on hardware page faults to catch wild pointers at runtime, Rust's borrow checker forbids wild pointers, dangling references, buffer overruns, and aliased mutable state at compile time. All application and service crates (#raw("klastos-hal"), #raw("klastos-gfx"), #raw("klastos-services"), #raw("klastos-klastscript")) compile with #raw("#![forbid(unsafe_code)]").
- #strong[Zero-Copy Ownership Transfer:] Sending a #raw("Vec<u8>") file buffer (#raw("StorageEvent::FileData")) or a 2D #raw("DrawList") (#raw("Message::SubmitDrawList")) from one actor to another moves three machine words (#raw("ptr"), #raw("len"), #raw("cap")) through the recipient's ring-buffer mailbox in $O(1)$ time—with Rust statically guaranteeing the sender can never touch that buffer again!
- #strong[Deterministic Run-to-Completion Turns:] Every actor processes one #raw("Message") at a time via #raw("Actor::handle(&mut self, msg: Message, ctx: &mut Context<'_>)") and returns cleanly to the cooperative scheduler. There are no preemptive data races, no mutex deadlocks between actors, and no per-thread kernel stacks consuming RAM.

== 1.2 Workspace Crate Layering & Hardware Abstraction

The KlastOS workspace (#raw("Cargo.toml"), Rust Edition #raw("2024"), #raw("GPL-3.0-only")) is organized into #strong[10 strictly layered crates] so portable kernel logic and user services never depend on board-specific registers:

#ascii_diagram("+-----------------------------------------------------------------------------+
|                        Board Support Packages (BSPs)                        |
|   crates/bsp-rpi-zero (kernel.img)    |    crates/bsp-rpi3 (kernel8.img)    |
+-------------------+-------------------+-------------------+-----------------+
                    |                                       |
        +-----------+-----------+               +-----------+-----------+
        |   crates/arch-arm     |               |  crates/arch-aarch64  |
        | (ARMv6K/v7 boot & CPU)|               | (ARMv8 EL3->EL1 boot) |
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
  | Actor, Scheduler | | 2D Rasterizer| | Lexer, Parser, VM| | SoC MMIO: UART,|
  | FreeListAllocator| | Braille/Font | | #![forbid(unsafe)| | EMMC,FB,RNG,   |
  +---------+--------+ +------+-------+ +------------------+ | Timer,GPIO,Mbox|
            \\                 |                              +-------+--------+
             \\                |                                      /
              +---------------+-------------------+-----------------+
                                                  |
                                     +------------+------------+
                                     |       crates/hal        |
                                     | Pure Traits, Zero Unsafe|
                                     | #![forbid(unsafe_code)] |
                                     +-------------------------+")

=== The Seven Pure HAL Traits (#raw("crates/hal"))

#raw("klastos-hal") defines seven hardware-independent traits using #raw("#![no_std]") and #raw("#![forbid(unsafe_code)]"), returning structured #raw("HalError") variants (#raw("NotInitialized"), #raw("InvalidConfig"), #raw("WouldBlock"), #raw("BufferExhausted"), #raw("Timeout"), #raw("IoFault"), #raw("Unsupported")):

#os_table(columns: (30%, 24%, 46%), font_size: 8.1pt, header: ([HAL Trait], [Responsibility & Core Methods], [BCM283x Driver (#raw("crates/bcm283x"))],),
    [#strong[#raw("UartDevice")]],
    [Non-blocking serial byte I/O (#raw("init"), #raw("try_read_byte"), #raw("try_write_byte"), #raw("flush"), #raw("UartWriter")).],
    [#raw("Pl011Uart<BASE>") (#raw("UART0")) & #raw("MiniUart<BASE>") (#raw("UART1"))],
    [#strong[#raw("ClockSource")]],
    [Monotonic 64-bit counter (#raw("frequency_hz"), #raw("now_ticks"), #raw("now_micros"), #raw("spin_delay_micros")).],
    [#raw("SystemTimer<BASE>") (#raw("1 MHz") rollover-safe 64-bit #raw("CHI:CLO"))],
    [#strong[#raw("FramebufferDevice")]],
    [Linear/page-flipped scanout (#raw("init"), #raw("info"), #raw("buffer_mut"), #raw("pixels_u32_mut"), #raw("present")).],
    [#raw("Bcm283xFramebuffer<BASE>") (#raw("1024×768×32bpp"), #raw("virtual_height=1536"))],
    [#strong[#raw("BlockDevice")]],
    [512-byte LBA sector storage (#raw("init"), #raw("block_size"), #raw("block_count"), #raw("read_blocks"), #raw("write_blocks")).],
    [#raw("Bcm283xEmmc<BASE>") (Arasan SDHCI/EMMC, SDSC & SDHC/SDXC)],
    [#strong[#raw("RngSource")]],
    [Hardware entropy (#raw("RngCore + CryptoRng"): #raw("init"), #raw("try_next_u32"), #raw("fill_entropy")).],
    [#raw("Bcm283xRng<BASE>") (HRNG + 20-round ChaCha20 CSPRNG)],
    [#strong[#raw("GpioDevice")]],
    [Digital pin direction & level (#raw("set_mode"), #raw("write"), #raw("read") with #raw("PinMode"), #raw("PinLevel")).],
    [#raw("Bcm283xGpio<BASE>") (#raw("GPFSELn")/#raw("GPSETn")/#raw("GPCLRn")/#raw("GPLEVn"))],
    [#strong[#raw("NetDevice")]],
    [L2 Ethernet frame TX/RX (#raw("init"), #raw("mac_address"), #raw("mtu"), #raw("link_state"), #raw("transmit"), #raw("receive")).],
    [#raw("SlipNetDevice<MiniUart>") (RFC 1055 SLIP + virtual L2 gateway)]
)

Notice an intentional architectural omission: #strong[there is no global #raw("InterruptController") callback soup in #raw("klastos-hal").] Hardware IRQs remain masked at the CPU level (#raw("cpsid if") on ARMv6; #raw("msr daifset, #0xf") on AArch64), while the cooperative scheduler polls non-blocking hardware FIFOs at sub-millisecond cadence. Eliminating asynchronous ISR preemption removes an entire class of bare-metal concurrency bugs while achieving crisp 40 FPS compositing and responsive 115,200-baud UART/SLIP throughput.

== 1.3 Kernel Memory Model & Per-Actor Heap Attribution

Even without an MMU on ARMv6 (or with the MMU disabled in flat physical mode on AArch64 during Milestone 1–6), KlastOS maintains strict dynamic memory accounting inside #raw("crates/kernel/src/allocator.rs"):

- #strong[Coalescing #raw("FreeListAllocator") (#raw("KERNEL_HEAP")):] At boot, #raw("kmain") initializes a dedicated #strong[#raw("16 MiB")] heap region (#raw("KERNEL_HEAP_BYTES = 16 * 1024 * 1024")) immediately above the #raw("128 KiB") boot stack (#raw("__heap_start")). #raw("FreeListAllocator") manages memory in #raw("FreeBlock")-aligned granules (#raw("8 B") on 32-bit ARMv6, #raw("16 B") on 64-bit AArch64) with #strong[zero per-allocation header overhead] (Rust's #raw("GlobalAlloc::dealloc") supplies the exact #raw("Layout") on free) and immediate bidirectional coalescing of adjacent free blocks to prevent fragmentation.
- #strong[Exact Ownership-Aware Heap Attribution:] Whenever the scheduler executes #raw("actor.handle(msg, &mut ctx)"), it measures the live heap delta before and after the turn and attributes net allocations to that #raw("ActorId"). Furthermore, when Actor A sends a heap-owning message (such as a #raw("DrawList"), #raw("FileData"), or #raw("HttpFetchResponse")) to Actor B, #raw("Scheduler") invokes #raw("Message::owned_heap_bytes()") to #strong[transfer byte attribution from sender A to recipient B]. Running #raw("ps") or #raw("top") therefore reveals each actor's true resident memory footprint with zero drift over millions of messages.

== 1.4 Actor Topology & Message-Passing Concurrency

#os_figure("../assets/vec_os_actor_topology_en.svg", width: 99%)[Figure 1.1 — KlastOS Single-Address-Space Actor Topology & Zero-Copy IPC Bus]

At boot, #raw("kmain") spawns #strong[seven core system actors] (#raw("ActorId(0)") through #raw("ActorId(6)")) and registers five periodic #raw("40 Hz") (#raw("25 ms")) #raw("Message::Tick") subscribers. User commands dynamically spawn isolated application actors (#raw("ActorId(7+)")):

#ascii_diagram("                       [ Physical UART0 / USB HID Keyboard ]
                                         |
                                 Message::SerialRx(u8)
                                         v
             +-------------------------------------------------------+
             |          CompositorActor (\"compositor\", #5)           |
             |  KlastWM Tiling/Monocle + VideoCore IV Double Buffer  |
             |  Global Chords: Ctrl+T (Layout), Ctrl+N (Cycle Focus) |
             +----+----------------------+----------------------+----+
                  | Focused SerialRx     | SubmitDrawList       | Focused SerialRx
                  v                      | / CreateWindow       v
     +------------------------+          |         +-----------------------------+
     | ShellActor (\"shell\",#6)|----------+         | Dynamic GUI / App Actors    |
     | CLI, Pager, TUI Host   |                    | - KlastEditActor (\"edit\")   |
     +--+----+----+----+---+--+                    | - KlastBrowserActor(\"klast\")|
        |    |    |    |   |                       | - DemoMonitorActor          |
        |    |    |    |   +---- spawns ---------->| - ScriptActor (\"script\")    |
        |    |    |    |                           +------+---------------+------+
        |    |    |    |                                  |               |
        v    |    |    +------------------+               | GpioRequest   | HttpFetch
  +----------+--+ |                       |               v               v
  |TelemetryAct.| | StorageRequest        |        +-------------+ +-------------+
  |(\"telemetry\",| v                       |        | GpioActor   | | NetActor    |
  |    #0)      | +---------------------+ |        | (\"gpio\",#4) | | (\"net\", #3) |
  | KernelStats | | StorageActor        | |        | 19-Pin Safe | | smoltcp +   |
  +-------------+ | (\"storage\", #1)     |<+        | Allowlist   | | HRNG/TLS1.3 |
                  | Arasan EMMC + FAT32 |          +-------------+ +-------------+
                  +----------+----------+
                             ^
                             | StorageCmd::ReadBlob (2 KiB cooperative chunks)
                  +----------+----------+
                  | WifiBootstrapActor  |
                  | (\"wifi-fw\", #2)     |
                  | Lifecycle: FW_WAIT  |
                  | -> CRC32 -> READY   |
                  +---------------------+")

=== Cooperative Scheduler Invariants (#raw("crates/kernel/src/scheduler.rs"))

+ #strong[Bounded Mailboxes (#raw("DEFAULT_INBOX_CAPACITY = 256")):] No runaway producer can exhaust the 16 MiB kernel heap by flooding a slow consumer; #raw("ctx.send(target, msg)") returns #raw("Err(SendError::InboxFull(target))") when full.
+ #strong[In-Place #raw("Tick") Coalescing:] If an actor has not yet consumed a queued #raw("Message::Tick") at the tail of its mailbox when the next 25 ms timer elapses, the scheduler updates #raw("now_ticks") in place rather than queuing stale ticks.
+ #strong[Urgent Control Preemption (#raw("is_urgent_control()")):] #raw("Message::TerminateActor") (#raw("kill <id>")) and #raw("Message::ScriptInterrupt") (#raw("Ctrl+C")) bypass normal FIFO queuing and push directly to the #strong[front] of the target actor's inbox, guaranteeing immediate responsiveness even under heavy load.
+ #strong[Boot-Time Dependency Sequencing (#raw("ActorLifecycleState")):] Hardware actors requiring external binary assets—such as #raw("WifiBootstrapActor") (#raw("\"wifi-fw\""))—boot in #raw("ActorLifecycleState::WaitingForFirmware") (#raw("FW_WT")), stream #raw("/firmware/brcmfmac4343*.{bin,txt}") asynchronously from #raw("StorageActor") in #raw("2,048")-byte bursts without blocking UART or #raw("CompositorActor"), verify IEEE 802.3 CRC-32 checksums, and transition cleanly to #raw("ActorLifecycleState::Ready") (#raw("READY")).

#pagebreak(weak: true)
= Chapter 2: Hardware Targets, Boot Process & Installation

== 2.1 Supported Hardware Platforms & Portability Matrix

KlastOS separates CPU instruction-set bring-up (#raw("crates/arch-*")), System-on-Chip peripheral drivers (#raw("crates/bcm283x")), and board memory/pin wiring (#raw("crates/bsp-*")) so the exact same kernel and actor services compile unmodified across 32-bit and 64-bit architectures:

#os_table(columns: (18%, 18%, 18%, 17%, 13%, 16%), font_size: 7.3pt, header: ([Platform / Board], [SoC & CPU Core], [Rust Target Triple], [Kernel Image & Load Addr], [MMIO Base], [Status],),
    [#strong[Raspberry Pi Zero / Zero W / Pi 1]],
    [Broadcom #strong[BCM2835], ARM1176JZF-S (#raw("1 GHz"), ARMv6K + VFPv2)],
    [#raw("targets/armv6k-none-eabihf.json")],
    [#raw("kernel.img") \@ #raw("0x0000_8000")],
    [#raw("0x2000_0000")],
    [#strong[Tier 1 Supported] (Hardware & QEMU #raw("-M raspi0"))],
    [#strong[Raspberry Pi Zero 2 W / Pi 3 B+]],
    [Broadcom #strong[BCM2837], Quad Cortex-A53 (#raw("64-bit") ARMv8-A + NEON)],
    [#raw("aarch64-unknown-none")],
    [#raw("kernel8.img") \@ #raw("0x0008_0000")],
    [#raw("0x3F00_0000")],
    [#strong[Tier 1 Supported] (Hardware & QEMU #raw("-M raspi3b"))],
    [#strong[Milk-V Duo S / QEMU #raw("virt") (RISC-V)]],
    [Sophgo #strong[SG2000] (C906 #raw("64-bit") RV64GC) / Generic Virt],
    [#raw("riscv64gc-unknown-none-elf") (#raw("-C code-model=medany"))],
    [#raw("Image") \@ #raw("0x8020_0000")],
    [Board DTB],
    [#strong[Portability Target] (#raw(".cargo/config.toml") & HAL ready)]
)

=== How #raw("const BASE: usize") Unifies BCM2835 and BCM2837

Every peripheral driver in #raw("crates/bcm283x") is parameterized over a compile-time Rust const generic base address (#raw("Pl011Uart<const BASE: usize>"), #raw("SystemTimer<const BASE: usize>"), #raw("Bcm283xEmmc<const BASE: usize>"), #raw("Bcm283xGpio<const BASE: usize>"), #raw("Bcm283xRng<const BASE: usize>"), #raw("Mailbox<const BASE: usize>")). Switching between #raw("BCM2835_PERIPHERAL_BASE") (#raw("0x2000_0000")) and #raw("BCM2837_PERIPHERAL_BASE") (#raw("0x3F00_0000")) incurs zero runtime pointer indirection while enforcing architectural memory barriers (#raw("mmio::peripheral_barrier()") — CP15 #raw("DMB") on ARMv6 and #raw("dmb sy") on AArch64) whenever crossing between distinct SoC peripherals.

=== RISC-V (#raw("RV64GC")) Portability Layer

KlastOS's #raw(".cargo/config.toml") pre-configures #raw("[target.riscv64gc-unknown-none-elf]") (#raw("-C code-model=medany")), and #raw("ShellActor") (#raw("klastfetch")) includes RV64GC architecture telemetry. Porting KlastOS to #strong[Milk-V Duo S] or QEMU #raw("-M virt") requires zero changes to #raw("klastos-kernel"), #raw("klastos-gfx"), #raw("klastos-klastscript"), or #raw("klastos-services")—only implementing #raw("crates/arch-riscv64") (#raw("_start"), #raw("mstatus")/#raw("sstatus"), #raw("stvec"), #raw(".bss") clear) and binding #raw("ClockSource") to the RISC-V #raw("mtime") CSR, #raw("UartDevice") to DesignWare 16550A UART, and #raw("BlockDevice") to Cvitek SDHCI / VirtIO-Blk.

== 2.2 Stage-by-Stage Bare-Metal Boot Sequence

#os_figure("../assets/vec_os_boot_memory_en.svg", width: 99%)[Figure 2.1 — BCM2835/BCM2837 Physical Memory Map & Four-Stage Bare-Metal Boot Pipeline]

Unlike desktop PCs that boot via UEFI/BIOS on the main CPU, Broadcom BCM283x Raspberry Pi boards boot #strong[GPU-first]:

#ascii_diagram(" [ Power On ]
      |
      v
 1. VideoCore IV On-Chip ROM  ---> Reads FAT32 partition 1 on microSD
      |
      v
 2. bootcode.bin + start.elf  ---> Initializes SDRAM, reads config.txt,
      |                            loads kernel.img (0x8000) or kernel8.img (0x80000),
      |                            releases ARM core 0 from reset
      v
 3. arch-*/src/boot.s (_start)---> Masks IRQs/FIQs, parks cores 1..3 (wfe),
      |                            drops EL3/EL2 -> EL1h (AArch64) or SVC (ARMv6),
      |                            runs PIC self-relocator, enables VFPv2 / NEON,
      |                            sets VBAR exception table, sets 128 KiB SP, zeroes .bss
      v
 4. kmain (bsp-rpi-*/main.rs) ---> Initializes 16 MiB FreeListAllocator (KERNEL_HEAP),
      |                            brings up PL011 UART0 (115200 8N1) & 1 MHz SystemTimer,
      |                            allocates 1024x768x32bpp double-buffered VC4 Framebuffer
      v
 5. Mochi Native Boot Splash  ---> Renders 256x256 Midnight Mochi sprite + 5-step progress bar
      |                            while initializing EMMC, FAT32, RNG, SLIP, and GPIO
      v
 6. Actor Spawn & Event Loop  ---> Spawns Actors #0..#6, enters cooperative poll_io_and_step()")

=== Key Low-Level Bring-Up Details

+ #strong[Exception Level & Mode Transitions:]
  - #strong[AArch64 (#raw("crates/arch-aarch64/src/boot.s")):] Masks #raw("DAIF") (#raw("msr daifset, #0xf")), checks #raw("mpidr_el1 & 0xff") to park secondary Cortex-A53 cores (#raw("1..3")) in a low-power #raw("wfe") loop, drops cleanly from #raw("EL3") (if entered at EL3) to #raw("EL2") (#raw("SCR_EL3 = 0x05b1")) and from #raw("EL2") to #strong[#raw("EL1h")] (#raw("HCR_EL2.RW = 1 << 31"), #raw("CNTHCTL_EL2 |= 0x3") granting EL1 physical timer access, #raw("SPSR_EL2 = 0x03c5"), #raw("eret")). Enables hardware FP/NEON (#raw("CPACR_EL1.FPEN = 3 << 20")) so compiler vectorization never traps, installs a 2,048-byte aligned #raw("_exception_vectors") table in #raw("VBAR_EL1"), zeroes #raw(".bss") via 16-byte #raw("stp xzr, xzr"), and branches to #raw("kmain").
  - #strong[ARMv6 (#raw("crates/arch-arm/src/boot.s")):] Masks IRQ/FIQ (#raw("cpsid if")), transitions into #raw("SVC") mode (#raw("0x13")), runs a #strong[position-independent self-relocator] (so #raw("kernel.img") boots identically whether loaded at #raw("0x0000_8000") by real Raspberry Pi firmware or at #raw("0x0001_0000") by QEMU's #raw("-M raspi0") loader, flushing D-cache and invalidating I-cache), enables #strong[VFPv2] hardware floating-point (#raw("CPACR") CP10/CP11 #raw("0x00F0_0000"), #raw("FPEXC.EN = 0x4000_0000")), configures #raw("128 KiB") stack #raw("__stack_top"), zeroes #raw(".bss"), and branches to #raw("kmain").
+ #strong[VideoCore IV Framebuffer & Mochi Boot Splash (#raw("crates/bcm283x/src/framebuffer.rs") & #raw("crates/gfx/src/splash.rs")):]
  - #raw("Bcm283xFramebuffer") exchanges a 16-byte-aligned #raw("PropertyBuffer") over VideoCore Mailbox Channel #raw("8") (#raw("MBOX_CH_PROP")), requesting #raw("1024 × 768") physical pixels with #raw("1024 × 1536") virtual height (#raw("2 × 768") pages for tear-free double-buffered page flipping via #raw("TAG_SET_VIRT_OFFSET = 0x0004_8009")) at #raw("32 bpp") (#raw("Xrgb8888") / #raw("Xbgr8888")) and translating the returned VideoCore bus address via #raw("& 0x3FFF_FFFF").
  - At compile time, #raw("crates/gfx/build.rs") resamples #raw("assets/klastos_logo.jpeg") using Lanczos3 filtering into #raw("klastos_logo_256_midnight.rgb") (boot splash), #raw("klastos_logo_256.alpha"), and #raw("klastos_logo_96.alpha") (#raw("klastfetch") badge). During boot, #raw("present_boot_splash_step") renders Mochi centered over the Midnight Microkernel palette (#raw("#0D1117") background, #raw("#F0F6FC") foreground, #raw("#38BDF8") progress bar) across 5 hardware-init milestones.
+ #strong[Deterministic Actor Spawn Order (#raw("ActorId(0)..ActorId(6)")):]
  - #raw("ActorId(0)") #raw("TelemetryActor") (#raw("\"telemetry\"")) -\> #raw("ActorId(1)") #raw("StorageActor") (#raw("\"storage\"")) -\> #raw("ActorId(2)") #raw("WifiBootstrapActor") (#raw("\"wifi-fw\"")) -\> #raw("ActorId(3)") #raw("NetActor") (#raw("\"net\"")) -\> #raw("ActorId(4)") #raw("GpioActor") (#raw("\"gpio\"")) -\> #raw("ActorId(5)") #raw("CompositorActor") (#raw("\"compositor\"")) -\> #raw("ActorId(6)") #raw("ShellActor") (#raw("\"shell\"")).

== 2.3 Building from Source & Preparing a Bootable microSD Card

=== Prerequisites (macOS & Linux)

- #strong[Rust Toolchain] with #raw("rust-src") (for #raw("-Z build-std=core,alloc")), #strong[LLVM #raw("ld.lld")] and #strong[#raw("llvm-objcopy")], #strong[Python 3.9+], and #strong[QEMU] (#raw("qemu-system-arm") and #raw("qemu-system-aarch64")) for local emulation: ```bash \# macOS (Homebrew) brew install rust lld llvm qemu python3 typst ```

=== Compiling Both Kernel Images & the 64 MiB FAT32 Image

````bash
# Build ARMv6 (kernel.img), AArch64 (kernel8.img), and 64 MiB MBR+FAT32 sd.img
make build

# Optional: Stage redistributable Cypress/Broadcom CYW43430 & CYW43436 Wi-Fi blobs into ./firmware/ and sd.img
make fetch-firmware
````

#raw("make build") produces three artifacts in the repository root:

- #raw("kernel.img") (\~833 KiB) — 32-bit ARMv6K hard-float binary for #strong[Raspberry Pi Zero / Zero W].
- #raw("kernel8.img") (\~775 KiB) — 64-bit AArch64 binary for #strong[Raspberry Pi Zero 2 W / Pi 3 B+].
- #raw("sd.img") (64 MiB) — standard MBR + FAT32 image pre-populated with #raw("/welcome.txt"), #raw("/bookmarks.md"), #raw("/examples/en/*.ks") (English examples), #raw("/examples/ro/*.ks") (Romanian examples), #raw("/manual/*"), #raw("/os-manual/*"), and #raw("/firmware/*").

=== Flashing & Configuring a Physical Raspberry Pi microSD Card

+ Format a microSD card (2 GB–32 GB) as #strong[MBR + FAT32] (#raw("MS-DOS (FAT32)") in macOS Disk Utility or #raw("mkfs.vfat -F 32") on Linux).
+ Copy the official Raspberry Pi VideoCore GPU firmware files onto the FAT32 root:
  - #raw("bootcode.bin"), #raw("start.elf"), and #raw("fixup.dat") (from the official #raw("raspberrypi/firmware") #raw("boot/") repository).
+ Copy #raw("kernel.img") (Pi Zero / Zero W) #strong[and/or] #raw("kernel8.img") (Pi Zero 2 W / Pi 3 B+) onto the root of the SD card, along with #raw("/examples/"), #raw("/manual/"), #raw("/os-manual/"), #raw("/bookmarks.md"), and #raw("/firmware/") (#raw("brcmfmac43430-sdio.{bin,txt}") for Pi Zero W; #raw("brcmfmac43436-sdio.{bin,txt}") for Pi Zero 2 W).
+ Create #strong[#raw("config.txt")] in the root of the SD card:
  ````ini
     # KlastOS Bare-Metal Raspberry Pi config.txt
     enable_uart=1
     core_freq=250
     hdmi_force_hotplug=1
     hdmi_group=2
     hdmi_mode=16          # 1024x768 @ 60 Hz
     framebuffer_width=1024
     framebuffer_height=768
     framebuffer_depth=32
     # Automatically selected by start.elf, or pin explicitly:
     # arm_64bit=1         # Uses kernel8.img on Pi Zero 2 W / Pi 3B+
  ````
+ #emph[(Optional Configuration Files for Milestone 7 Wireless & Mail Services)]: You may pre-create #raw("/wifi.conf") and #raw("/mail.conf") on the FAT32 root (schemas documented in Chapter 5 and the Appendix).

== 2.4 Host Networking (SLIP Gateway & USB #raw("CDC-ECM")) and Running in QEMU

=== Running KlastOS in QEMU

````bash
# Boot 64-bit AArch64 (Pi Zero 2 W / Pi 3B+) with graphical window + serial terminal
make run-rpi-zero2

# Boot 32-bit ARMv6 (Pi Zero / Zero W)
make run-rpi-zero

# Boot with live host Internet & TLS 1.3 bridge via tools/slip_gateway.py over UART1
make run-net-rpi-zero2
````

=== Serial SLIP & USB Ethernet Gadget (#raw("CDC-ECM")) Connectivity

- #strong[Live SLIP Transport (#raw("v0.1.0") Built-in):] #raw("NetActor") binds #raw("SlipNetDevice") over #raw("MiniUart") (#raw("UART1")) at 115,200 8N1 (#raw("MAC 02:4b:4c:53:54:01"), IPv4 #raw("10.0.2.15/24"), gateway #raw("10.0.2.2"), DNS #raw("10.0.2.3")). When paired with #raw("python3 tools/slip_gateway.py") over a host USB-UART cable or QEMU named pipe, KlastOS performs live DNS lookups, SNTPv4 clock synchronization, ICMP ping, HTTP/1.1, and full #strong[TLS 1.3] HTTPS fetches (#raw("klast https://en.wikipedia.org/wiki/Microkernel")). Even with zero host cable attached, #raw("SlipNetDevice") includes an embedded virtual responder answering #raw("klastos.host") over HTTP and TLS 1.3 for offline verification!
- #strong[USB Ethernet Gadget (#raw("CDC-ECM") over Synopsys DWC2 OTG — Hardware Deployment):] Because #raw("NetActor<D: NetDevice, R, C>") is generic over #raw("klastos_hal::NetDevice"), plugging the Raspberry Pi Zero's #raw("USB") data micro-USB port into a macOS or Linux laptop (with a DWC2 #raw("CDC-ECM") #raw("NetDevice") implementation) exposes a standard plug-and-play virtual Ethernet NIC (#raw("usb0") on Linux, #raw("enX") USB LAN on macOS). Simply enable Internet Sharing on macOS (#emph[System Settings -\> General -\> Sharing -\> Internet Sharing]) or #raw("nmcli connection modify usb0 ipv4.method shared") on Linux, and KlastOS automatically acquires an IPv4 lease and NTP timestamp via #raw("smoltcp") DHCPv4.

#pagebreak(weak: true)
= Chapter 3: The Command-Line Shell & Core System Utilities

== 3.1 #raw("ShellActor") Architecture & Line Editing

#raw("ShellActor") (#raw("crates/services/src/shell.rs"), registered under #raw("\"shell\"") as #raw("ActorId(6)")) is the primary interactive command interpreter in KlastOS. Unlike a UNIX shell (#raw("bash") or #raw("zsh")) that blocks inside #raw("waitpid()") while a child binary owns the TTY, #raw("ShellActor") is a #strong[100% event-driven state machine]:

- At startup, #raw("ShellActor") sends #raw("Message::CreateWindow") to #raw("CompositorActor") to claim #raw("WindowId(1)") (#raw("[#1] shell - KlastOS Terminal")), while simultaneously mirroring formatted output to the hardware UART console (#raw("ctx.emit_console(...)")).
- Every CLI command translates into one or more typed asynchronous #raw("Message") requests (#raw("StorageRequest"), #raw("QueryTelemetry"), #raw("NetQueryStatus"), #raw("GpioRequest"), #raw("WmCommand"), or #raw("ctx.spawn_actor(...)")). While awaiting a reply—or while a foreground #raw("ScriptActor") is running or displaying a TUI dialog—#raw("ShellActor") yields immediately at the end of #raw("handle()"), allowing #raw("CompositorActor") (#raw("40 FPS")), #raw("NetActor"), and background actors to continue uninterrupted.

=== Terminal Line-Editing & Control Chords

#os_table(columns: (30%, 24%, 46%), font_size: 8.1pt, header: ([Key / Chord], [Hex Code], [Action in #raw("ShellActor")],),
    [#strong[#raw("Backspace") / #raw("Del")]],
    [#raw("0x08") / #raw("0x7F")],
    [Deletes the character before the cursor on the active input line.],
    [#strong[#raw("Ctrl+U")]],
    [#raw("0x15")],
    [Clears the entire current command line buffer.],
    [#strong[#raw("Ctrl+L")]],
    [#raw("0x0C")],
    [Clears the terminal viewport and redraws #raw("klastos> ").],
    [#strong[#raw("Ctrl+C")]],
    [#raw("0x03")],
    [Cancels current input line, exits #raw("top") / #raw("cat --page"), or sends urgent #raw("Message::ScriptInterrupt") to stop a foreground #raw(".ks") script or TUI dialog.],
    [#strong[#raw("Ctrl+T")]],
    [#raw("0x14")],
    [Intercepted globally by #raw("CompositorActor"): toggles #raw("Tiling") ↔ #raw("Monocle") layout.],
    [#strong[#raw("Ctrl+N")]],
    [#raw("0x0E")],
    [Intercepted globally by #raw("CompositorActor"): cycles focus to the next window.]
)

== 3.2 Complete Command-Line Reference

=== File & Directory Commands (#raw("StorageActor") IPC)

All relative paths resolve against #raw("ShellActor")'s working directory (initially #raw("/"), displayed in the window footer and queried via #raw("pwd")):

- #strong[#raw("pwd")] — Prints the current working directory.
- #strong[#raw("cd [dir]")] — Changes working directory (#raw("cd /") or #raw("cd ~") returns to root; verifies directory existence via #raw("StorageCmd::ListDir")).
- #strong[#raw("ls [path]")] — Lists directory contents sorted directories-first, displaying UNIX-style attributes (#raw("drwxr-xr-x") / #raw("-rw-r--r--")), byte size, #raw("YYYY-MM-DD HH:MM") modification timestamp, VFAT long filename, and total volume capacity.
- #strong[#raw("cat [--page|-p|--raw|-r] <file>")] — Reads and displays #raw("<file>"):
  - #raw("--page") / #raw("-p"): Activates the built-in 20-line interactive pager (#raw("Space") next page, #raw("Enter") next line, #raw("q") quit).
  - Binary files (containing non-UTF-8 or null bytes) automatically render as a formatted 512-byte hexadecimal + ASCII dump unless #raw("--raw") is passed.
- #strong[#raw("write <file> <text...>")] — Creates or overwrites #raw("<file>") on the FAT32 SD card (#raw("StorageCmd::WriteFile { append: false }")). Supports escape sequences #raw("\\n"), #raw("\\r"), #raw("\\t"), #raw("\\\\"), and #raw("\\\"").
- #strong[#raw("append <file> <text...>")] — Appends #raw("<text>") (followed by a newline) to an existing or newly created #raw("<file>") (#raw("StorageCmd::WriteFile { append: true }")).
- #strong[#raw("cp <src> <dst>")] — Copies #raw("<src>") to #raw("<dst>") directly inside #raw("StorageActor") (#raw("StorageCmd::Copy")).
- #strong[#raw("mv <src> <dst>")] — Moves or renames #raw("<src>") to #raw("<dst>") (#raw("StorageCmd::Move")).
- #strong[#raw("rm [-f] <file>")] — Removes a file from the FAT32 volume (#raw("StorageCmd::Delete")).
- #strong[#raw("mkdir [-p] <dir>")] — Creates a new FAT32 subdirectory (#raw("StorageCmd::MakeDir")).

=== Actor, Memory & System Telemetry Commands (#raw("TelemetryActor") IPC)

- #strong[#raw("ps")] #emph[(alias: #strong[#raw("actors")])] — Queries #raw("TelemetryActor") (#raw("TelemetryQuery::Actors") -\> #raw("KernelStatsSnapshot")) and prints a formatted process table of every live actor: ```text ID        NAME          STATE    MSGS       INBOX     HEAP (B) -------------------------------------------------------------- actor\#0   telemetry     READY    42         0/256     1024 actor\#1   storage       READY    18         0/256     12480 actor\#2   wifi-fw       READY    409        0/256     512 actor\#3   net           READY    380        0/256     94208 actor\#4   gpio          READY    2          0/256     640 actor\#5   compositor    READY    412        0/256     48640 actor\#6   shell         READY    95         0/256     16384 ```
- #strong[#raw("top")] — Launches a full-screen #strong[2 Hz live system monitor] inside the shell window, polling #raw("TelemetryActor"), #raw("CompositorActor") (#raw("WmQueryState")), and #raw("NetActor") (#raw("NetQueryStatus")) every #raw("500 ms") to display uptime, scheduler ticks, total routed messages, #raw("KERNEL_HEAP") utilization bar, network link/IP/clock state, open windows, and the live per-actor table. Press #strong[#raw("q")] or #strong[#raw("Ctrl+C")] to exit.
- #strong[#raw("klastfetch")] #emph[(alias: #strong[#raw("neofetch")])] — Renders the official #strong[#raw("96 × 96") alpha-blended Mochi badge] (#raw("DrawCommand::DrawLogo96")) inside the graphical terminal (plus an ASCII Mochi portrait on UART) alongside OS version (#raw("KlastOS v0.1.0 \"Mochi\"")), official mascot & license (#raw("GNU GPLv3")), CPU architecture, window manager state, uptime, actor count, and heap usage.
- #strong[#raw("mem")] — Displays detailed #raw("FreeListAllocator") statistics (#raw("total_bytes = 16 MiB"), #raw("used_bytes"), #raw("free_bytes"), #raw("peak_used_bytes"), active allocation count, and free-list block count).
- #strong[#raw("uptime")] — Prints high-resolution monotonic uptime from #raw("SystemTimer") (#raw("1 MHz") ticks and #raw("HH:MM:SS.mmm")) plus total scheduler ticks and routed IPC message count.
- #strong[#raw("kill <actor_id>")] — Sends an urgent #raw("Message::TerminateActor") to #raw("<actor_id>") (accepts #raw("7"), #raw("#7"), or #raw("actor#7")). Built-in safety logic refuses to terminate core system services (#raw("telemetry"), #raw("storage"), #raw("wifi-fw"), #raw("net"), #raw("gpio"), #raw("compositor"), #raw("shell")), protecting system stability while allowing instant cleanup of background scripts (#raw("run --bg")) or GUI apps.
- #strong[#raw("ping [telemetry|<host|ip>]")] — Dual-purpose diagnostic probe:
  - #raw("ping") or #raw("ping telemetry"): Sends a kernel-level #raw("Message::Ping") to #raw("TelemetryActor") (#raw("actor#0")) and measures exact round-trip actor IPC latency in microseconds (#raw("Pong")).
  - #raw("ping <ip|hostname>"): Resolves #raw("<hostname>") via DNS (if needed) and dispatches an ICMPv4 Echo Request via #raw("NetActor") (#raw("Message::NetIcmpPing")).

#tech_note("Developer Note — Actor Introspection & Direct Message Injection (`inspect` / `send`)")[In #raw("v0.1.0"), #raw("ps"), #raw("top"), #raw("mem"), #raw("wm status"), #raw("net status"), #raw("fw status"), #raw("gpio status"), and #raw("ping telemetry") expose complete per-actor state and IPC RTT without breaking Rust's type-safe closed #raw("Message") enum. When extending #raw("ShellActor") during driver development (see Chapter 6), developers frequently add custom debug verbs (such as #raw("inspect <id>") filtering #raw("KernelStatsSnapshot::actors") or #raw("send <id> ping") dispatching #raw("Message::Ping { reply_to: ctx.self_id(), .. }")) in #raw("crates/services/src/shell.rs").]

=== Application, Scripting, Firmware, GPIO & Window Commands

- #strong[#raw("edit <file>")] — Spawns #raw("KlastEditActor") in a new tiled #raw("KlastWM") window bound to #raw("<file>").
- #strong[#raw("klast [url|path]")] #emph[(alias: #strong[#raw("browser")])] — Spawns #raw("KlastBrowserActor") opening an #raw("http://") / #raw("https://") URL or local FAT32 #raw(".md") / #raw(".txt") / #raw(".html") document (defaults to #raw("/bookmarks.md"), which links directly to #raw("/manual/") and #raw("/os-manual/")).
- #strong[#raw("run [--bg|-b] <file.ks> [&]")] — Loads #raw("<file.ks>") from #raw("StorageActor") and spawns an isolated #raw("ScriptActor") executing KlastScript bytecode (#raw("--bg") or trailing #raw("&") runs asynchronously in the background and prints its #raw("ActorId")).
- #strong[#raw("repl")] — Launches an interactive multi-line KlastScript session (#raw("ks> ") / #raw("..> "); type #raw("exit"), #raw("quit"), or #raw(":q") to leave).
- #strong[#raw("fw [status|reload]")] #emph[(alias: #strong[#raw("firmware")])] — Queries #raw("WifiBootstrapActor") (#raw("\"wifi-fw\"")) for CYW43 firmware/NVRAM blob streaming progress, byte counts, and IEEE 802.3 CRC-32 checksums, or triggers a fresh non-blocking reload from #raw("/firmware/").
- #strong[#raw("gpio [status|mode|write|read|trace]")] — Inspects or controls the 19 user-safe Raspberry Pi GPIO header pins (covered in detail in Chapter 6).
- #strong[#raw("net [status|ntp]")], #strong[#raw("settime [epoch]")], #strong[#raw("fetch <url>")] — Network interface inspection, SNTPv4 clock synchronization, manual UTC epoch configuration, and HTTP/1.1 + TLS 1.3 command-line fetching (Chapter 5).
- #strong[#raw("wm [list|layout|focus|close|splash]")] & #strong[#raw("splash")] — Command-line control of #raw("CompositorActor") windows, layouts, and the Mochi boot splash screen (Chapter 4).
- #strong[#raw("spawn demo")] — Launches #raw("DemoMonitorActor") (#raw("\"demo-mon\"")), an educational example GUI actor rendering live telemetry bars in a tiled window.

== 3.3 File System Architecture (#raw("StorageActor") & VFAT FAT32)

All persistent storage in KlastOS is owned exclusively by #strong[#raw("StorageActor<B: BlockDevice>")] (#raw("crates/services/src/storage.rs"), #raw("ActorId(1)")), layered atop #raw("Bcm283xEmmc") (#raw("crates/bcm283x/src/emmc.rs")) and #raw("embedded-sdmmc"):

+ #strong[Hardware Block Layer (#raw("Bcm283xEmmc")):] Drives the BCM283x Arasan SDHCI controller at offset #raw("+0x0030_0000"), negotiating card voltage and capacity (#raw("CMD0 -> CMD8 -> ACMD41 -> CMD2 -> CMD3 -> CMD9 -> CMD7 -> CMD16")) with automatic support for both standard SDSC (byte-addressed) and high-capacity SDHC/SDXC (512-byte LBA block-addressed) cards, using multi-block transfers (#raw("CMD18") / #raw("CMD25") with Auto-#raw("CMD12")).
+ #strong[Transparent MBR & Superfloppy Adapter (#raw("HalSdmmcAdapter")):] At mount time, #raw("HalSdmmcAdapter") inspects LBA #raw("0"). Standard MBR-partitioned SD cards mount directly; if LBA #raw("0") instead contains a partitionless FAT32 BIOS Parameter Block ("superfloppy" image), #raw("HalSdmmcAdapter") synthesizes a virtual 512-byte MBR at LBA #raw("0") in RAM so both card formats mount seamlessly without external host formatting quirks.
+ #strong[VFAT Long File Name (LFN) Interoperability:] While #raw("embedded-sdmmc") natively indexes classic MS-DOS #raw("8.3") directory entries, #raw("StorageActor::read_vfat_lfn") inspects preceding #raw("32")-byte VFAT LFN directory slots (#raw("attr == 0x0F"), verifying the 8.3 checksum across sector boundaries) to display full mixed-case UTF-16LE filenames (#raw("01_story_and_basics.md"), #raw("brcmfmac43430-sdio.bin")). When creating new files with names longer than #raw("8.3"), #raw("derive_create_sfn") allocates collision-free #raw("BASE6~N.EXT") entries while caching exact display casing in #raw("lfn_aliases").
+ #strong[Wall-Clock FAT32 Timestamps (#raw("FatWallClock")):] Bridges #raw("KlastEpochClock") (synchronized via #raw("net ntp") SNTPv4 or #raw("settime")) directly into #raw("embedded-sdmmc::TimeSource") so newly saved #raw(".ks") scripts and exported #raw(".md") bookmarks carry accurate calendar timestamps when inspected on macOS, Linux, or Windows.
+ #strong[Cooperative Chunked Binary Streaming (#raw("StorageCmd::ReadBlob")):] Supports up to #raw("512 KiB") (#raw("MAX_BLOB_SIZE_BYTES")) raw driver firmware blobs by reading only #raw("BLOB_CHUNK_BYTES = 2048") (#raw("4") sectors) per scheduler turn and self-scheduling #raw("Message::StoragePumpBlob"), keeping audio/UART/GUI frame times below a millisecond throughout heavy SD I/O.

#pagebreak(weak: true)
= Chapter 4: #raw("KlastWM") Compositor & Graphical Applications

== 4.1 Zero-X11/Wayland Declarative Graphics Architecture

Traditional graphical desktops layer an application toolkit atop Wayland or X11 sockets, shared-memory pixel buffers (#raw("shm_open")), kernel DRM/KMS drivers, and GPU shader pipelines—easily exceeding ten million lines of code before drawing a single rectangle.

KlastOS achieves a crisp, tear-free #raw("1024 × 768") (#raw("32 bpp")) graphical workspace in a few thousand lines of #raw("#![forbid(unsafe_code)]") Rust through #strong[#raw("CompositorActor<F: FramebufferDevice>")] (#raw("crates/services/src/compositor.rs"), #raw("ActorId(5)")) and #strong[#raw("klastos-gfx")]:

+ #strong[Retained Declarative #raw("DrawList") IPC:] Application actors (#raw("ShellActor"), #raw("KlastEditActor"), #raw("KlastBrowserActor"), #raw("ScriptActor"), #raw("DemoMonitorActor")) never touch framebuffer memory or allocate megabyte per-window bitmaps. Instead, each window owner builds a lightweight #raw("DrawList") (#raw("Vec<DrawCommand>")) using window-local #raw("(0, 0)") coordinates and sends #raw("Message::SubmitDrawList { window_id, draw_list }") to #raw("CompositorActor").
+ #strong[Seven Vector & Glyph #raw("DrawCommand") Primitives (#raw("crates/kernel/src/actor.rs")):]
  - #raw("DrawCommand::Clear { color: u32 }") — Fills the window's content viewport with #raw("0x00RRGGBB").
  - #raw("DrawCommand::FillRect { rect: Rect, color: u32 }") — Draws a clipped solid rectangle.
  - #raw("DrawCommand::DrawBorder { rect: Rect, color: u32 }") — Draws a 1-pixel or framed outline.
  - #raw("DrawCommand::DrawText { x: u32, y: u32, text: String, fg: u32, bg: Option<u32> }") — Renders UTF-8 text using KlastOS's built-in #strong[#raw("8 × 16") monospace bitmap font] (covering printable ASCII, single & double Unicode box-drawing #raw("U+2500..U+256C"), all 256 ISO 11548-1 Unicode Braille patterns #raw("U+2800..=U+28FF"), Romanian diacritics #raw("ă, â, î, ș, ț"), and math symbols).
  - #raw("DrawCommand::DrawLogo96 { x: u32, y: u32, fg: u32 }") — Alpha-blends the #raw("96 × 96") Mochi mascot mask (#raw("klastos_logo_96.alpha")) against the underlying surface color.
  - #raw("DrawCommand::DrawLine { x0, y0, x1, y1, color }") & #raw("DrawCommand::DrawCircle { cx, cy, radius, color }") — Integer Bresenham line and Midpoint circle rasterizers used by KlastScript's geometry engine.
+ #strong[Hardware Page-Flipped Double Buffering:] Whenever any window submits a new #raw("DrawList"), changes focus, or updates status telemetry, #raw("CompositorActor") marks the frame dirty, rasterizes visible windows onto the hidden back page of VideoCore IV's #raw("1024 × 1536") virtual framebuffer (#raw("pixels_u32_mut()")), and calls #raw("FramebufferDevice::present()") (#raw("TAG_SET_VIRT_OFFSET = 0x0004_8009")) on the next #raw("40 Hz") tick—eliminating all tearing or flicker.

== 4.2 Tiling (Master-Stack) vs. Monocle Layouts & Status Bar Telemetry

#os_figure("../assets/desktop_tiling.png", width: 92%)[Figure 4.1 — KlastWM Master-Stack Tiling (56% : 44%) Running ShellActor, KlastEdit, and KlastBrowser]

#raw("KlastWM") is inspired by classic keyboard-driven tiling window managers (#raw("dwm"), #raw("rio"), and Plan 9's #emph[Acme]): windows arrange themselves automatically without overlapping title-bar drag clutter.

#ascii_diagram("+--------------------------------------------------------------------------+
|  1:klast   []= TILING   *1:shell   2:KlastEdit   AArch64 | Heap | Uptime | <- 26px Bar
+----------------------------------------+---------------------------------+
| > [#1] shell - KlastOS Terminal  FOCUS | [#2] KlastEdit - /hello.ks      |
|----------------------------------------|---------------------------------|
| klastos> run /examples/en/geometry.ks  | /hello.ks [ Save|Reload|Exec ]  |
|                                        |---------------------------------|
|        56% Master Pane                 |   1 | -- KlastScript Demo       |
|        (windows[0])                    |   2 | print(\"Hello, Mochi!\")    |
|                                        +---------------------------------+
|                                        | [#3] klast - /bookmarks.md      |
|                                        |---------------------------------|
|                                        |        44% Vertical Stack       |
|                                        |        (windows[1..N])          |
+----------------------------------------+---------------------------------+")

=== Layout Modes (#raw("WmLayoutMode"))

- #strong[#raw("WmLayoutMode::Tiling") (Master-Stack — Default):]
  - With #strong[1 window open], that window occupies 100% of the workspace (#raw("6 px") outer margin, #raw("1012 × 730") pixels on #raw("1024 × 768")).
  - With #strong[$N  >=  2$ windows open], #raw("klastos_gfx::layout") splits the workspace horizontally at a #strong[#raw("56% : 44%")] ratio (#raw("split_h_ratio(56, 100, 6)")): #raw("windows[0]") occupies the left Master column, while #raw("windows[1..N]") divide the right Stack column evenly with #raw("6 px") inner gaps. Every resize automatically notifies affected owners via #raw("Message::WindowResized { window_id, content_width, content_height, focused }") so editors and browsers reflow text columns dynamically.
- #strong[#raw("WmLayoutMode::Monocle") (Fullscreen Focus):]
  - The currently focused window expands to 100% of the workspace while background windows remain alive and selectable via window-focus cycling (#raw("[M] MONOCLE (N)") badge in the top bar).

=== Top Status Bar Telemetry (#raw("26 px"))

- #strong[Left Cluster:] Workspace tag (#raw("1:klast")), active layout pill (#raw("[]= TILING") or #raw("[M] MONOCLE (N)")), and per-window tabs (#raw("*1:shell"), #raw("2:KlastEdit"), #raw("3:klast") — active window marked with #raw("*") and a #raw("#38BDF8") cyan underline).
- #strong[Right Cluster:] Refreshed at #raw("2 Hz") (#raw("20") ticks) and on every second rollover, displaying #raw("<ARCH> │ Heap <used>/<total> KiB │ Up HH:MM:SS").

== 4.3 Input Routing & Global Window Manager Shortcuts

All keyboard bytes (#raw("Message::SerialRx(u8)") from UART0 or USB HID keyboard translation) enter #strong[#raw("CompositorActor")] first. #raw("CompositorActor") checks for global window-management chords before forwarding remaining bytes exclusively to the #strong[currently focused window's owner actor]:

#os_table(columns: (26%, 22%, 22%, 30%), font_size: 7.3pt, header: ([Active Binding (#raw("v0.1.0"))], [CLI Equivalent], [Desktop / USB HID Alias Convention], [Action],),
    [#strong[#raw("Ctrl+T")] (#raw("0x14"))],
    [#raw("wm layout toggle")],
    [#raw("Alt+M") #emph[(ESC+#raw("m"))]],
    [Toggles between #strong[Master-Stack Tiling] (#raw("[]=")) and #strong[Monocle] (#raw("[M]")) layouts.],
    [#strong[#raw("Ctrl+N")] (#raw("0x0E"))],
    [#raw("wm focus next")],
    [#raw("Alt+Tab")],
    [Cycles keyboard focus to the next open window and raises it in Monocle mode.],
    [—],
    [#raw("wm focus <id>")],
    [#raw("Alt+Enter") #emph[(promote/focus)]],
    [Focuses a specific #raw("WindowId") (e.g., #raw("wm focus 1") returns to primary shell).],
    [#strong[#raw("q")] / #strong[#raw("Ctrl+Q")] #emph[(in app)]],
    [#raw("wm close <id>")],
    [#raw("Alt+Q")],
    [Closes window #raw("<id>") (#raw("WindowId(1)") primary shell is protected against accidental closure).],
    [—],
    [#raw("wm splash") / #raw("splash")],
    [—],
    [Re-displays the centered #raw("256 × 256") Mochi Midnight Boot Splash overlay until next keypress.]
)

#tech_note("Why `Ctrl+T` and `Ctrl+N` Are Primary in `v0.1.0`")[Over raw 3-wire serial UART links (such as #raw("make run") in macOS Terminal, #raw("picocom"), or #raw("minicom")), host terminal emulators frequently intercept #raw("Alt+Tab") or #raw("Alt+Enter") at the host OS level before bytes ever reach the serial wire. Single-byte ASCII control chords (#raw("Ctrl+T = 0x14"), #raw("Ctrl+N = 0x0E")) work reliably across every serial cable, SSH session, QEMU console, and direct USB HID keyboard alike.]

== 4.4 User Guide: #raw("KlastEdit") Modal Text & Code Editor

Launched via #strong[#raw("edit <filepath>")], #strong[#raw("KlastEditActor")] (#raw("crates/services/src/editor.rs"), actor name #raw("\"edit\"")) combines #strong[Vi-style modal keyboard speed] with #strong[Rob Pike's Plan 9 #emph[Acme] command tag bar], running in pure #raw("#![no_std]") Rust with line numbers, dirty-buffer protection, and direct FAT32 persistence via #raw("StorageActor").

=== The Four Editor Modes

+ #strong[#raw("NORMAL") Mode (Default on Open):] Navigation, line operations, entering commands (#raw(":")), or jumping to the Acme tag bar (#raw("Tab")).
+ #strong[#raw("INSERT") Mode:] Direct text entry (#raw("0x20..=0x7E"), #raw("Enter") splits lines, #raw("Backspace") joins lines, #raw("Tab") inserts 4 spaces). Press #strong[#raw("Esc")] (#raw("40 ms") disambiguation window #raw("ESC_DISAMBIG_US")) to return to #raw("NORMAL") mode.
+ #strong[#raw("COMMAND") Mode (#raw(":")):] Bottom prompt for #raw(":w"), #raw(":wq"), #raw(":q"), #raw(":q!"), #raw(":e!"), #raw(":<line_num>"), and #raw(":exec <verb>").
+ #strong[#raw("ACME TAG") Mode (#raw("Tab") from #raw("NORMAL")):] Highlights the top #raw("[ Save | Reload | Exec | Close ]") bar so buttons can be triggered purely from the keyboard (#raw("Tab") / #raw("h") / #raw("l") / Left / Right to select, #raw("Enter") or #raw("Space") to execute, #raw("Esc") to return to buffer).

=== Complete #raw("KlastEdit") Keybinding & Command Table

#os_table(columns: (30%, 24%, 46%), font_size: 8.1pt, header: ([Mode], [Key / Command], [Effect],),
    [#strong[Any Mode]],
    [#strong[#raw("Ctrl+S")] / #strong[#raw("Ctrl+R")]],
    [#strong[Save] buffer to FAT32 immediately / #strong[Reload] buffer from disk (#raw("StorageActor")).],
    [#strong[Any Mode]],
    [#strong[#raw("Ctrl+E")] / #strong[#raw("Ctrl+Q")]],
    [#strong[Exec] Acme verb on current line (default #raw("wc")) / #strong[Close] editor (warns once if unsaved #raw("*")).],
    [#strong[Normal]],
    [#raw("h") #raw("j") #raw("k") #raw("l") / Arrows],
    [Move cursor Left, Down, Up, Right.],
    [#strong[Normal]],
    [#raw("0") / #raw("$") / #raw("Home") / #raw("End")],
    [Jump to start (#raw("col 0")) or end of current line.],
    [#strong[Normal]],
    [#raw("gg") / #raw("G") / #raw("PgUp") / #raw("PgDn")],
    [Jump to first line, last line, or scroll viewport by one page.],
    [#strong[Normal]],
    [#raw("i") / #raw("I") / #raw("a") / #raw("A")],
    [Enter #raw("INSERT") mode at cursor, line start, after cursor, or line end.],
    [#strong[Normal]],
    [#raw("o") / #raw("O")],
    [Open a new blank line below (#raw("o")) or above (#raw("O")) and enter #raw("INSERT") mode.],
    [#strong[Normal]],
    [#raw("x") / #raw("Delete") / #raw("dd")],
    [Delete character under cursor (#raw("x")) or delete entire current line (#raw("dd")).],
    [#strong[Normal]],
    [#raw("Tab")],
    [Focus the top #strong[Plan 9 Acme Tag Bar] (#raw("[ Save | Reload | Exec | Close ]")).],
    [#strong[Command]],
    [#raw(":w [path]") / #raw(":wq")],
    [Write buffer to FAT32 (optionally to a new #raw("path")); #raw(":wq") (or #raw(":x")) writes and closes.],
    [#strong[Command]],
    [#raw(":q") / #raw(":q!") / #raw(":e!")],
    [Close window (#raw(":q!") discards unsaved edits); #raw(":e!") reloads file from FAT32 disk.],
    [#strong[Command]],
    [#raw(":<number>")],
    [Jump directly to 1-based line #raw("<number>") (e.g., #raw(":42")).],
    [#strong[Command]],
    [#raw(":exec <verb>")],
    [Runs built-in Acme buffer/WM verbs: #strong[#raw("wc")] (line/word/byte stats), #strong[#raw("sort")] (lexicographical line sort), #strong[#raw("trim")] (strip trailing whitespace), #strong[#raw("upper")] / #strong[#raw("lower")] (transform current line case), or #strong[#raw("toggle")] (toggle #raw("KlastWM") tiling/monocle layout).]
)

#tech_note("Acme Contextual `Exec` Trick")[If the cursor sits on a line inside your document containing a recognized Acme verb (#raw("|sort"), #raw("|trim"), #raw("|upper"), #raw("|lower"), #raw("Save"), #raw("Reload"), or #raw("Close")) and you press #strong[#raw("Ctrl+E")] (or trigger #raw("[ Exec ]") in the top tag bar), #raw("KlastEdit") executes that verb directly—bringing Plan 9's "text as interface" workflow to bare-metal Raspberry Pi!]

#pagebreak(weak: true)
= Chapter 5: Networking, Encrypted Web (#raw("klast")) & Console E-mail

== 5.1 #raw("NetActor") Internals: #raw("smoltcp"), Hardware RNG & TLS 1.3

Networking in KlastOS is encapsulated inside #strong[#raw("NetActor<D: NetDevice, R: RngSource, C: ClockSource>")] (#raw("crates/services/src/net.rs"), #raw("ActorId(3)")), providing a complete #raw("#![no_std]"), #raw("#![forbid(unsafe_code)]") IPv4 and #strong[TLS 1.3] transport service to user-space actors via typed messages (#raw("NetQueryStatus"), #raw("NetSyncNtp"), #raw("NetSetEpoch"), #raw("NetIcmpPing"), and #raw("HttpFetchRequest") / #raw("HttpFetchResponse")).

#ascii_diagram("+-----------------------+     +-----------------------+     +------------------+
|  KlastBrowserActor    |     |      ShellActor       |     |   MailActor      |
|  (\"klast\" GUI Reader) |     | (fetch / ping / ntp)  |     | (Milestone 7)    |
+-----------+-----------+     +-----------+-----------+     +--------+---------+
            \\                             |                          /
             +----------------------------+-------------------------+
                                          | Message::HttpFetchRequest / Net*
                                          v
             +------------------------------------------------------+
             |                NetActor (\"net\", #3)                  |
             |  - embedded-tls 0.17: TLS 1.3 (AES-128-GCM-SHA256)   |
             |  - KlastEpochClock + KlastTlsTimeValidator           |
             |  - Bcm283xRng (HRNG 0x104000 + ChaCha20 CSPRNG)      |
             |  - smoltcp 0.12: TCP (32 KiB), UDP, DNS, DHCP, ICMP  |
             +----------------------------+-------------------------+
                                          | klastos_hal::NetDevice (L2 Frames)
                     +--------------------+--------------------+
                     |                    |                    |
          +----------+---------+ +--------+---------+ +--------+---------+
          |   SlipNetDevice    | |  CYW43 SDIO WiFi | | USB CDC-ECM NIC  |
          | (RFC 1055 / UART1) | | (brcmfmac blobs) | | (DWC2 OTG Gadget)|
          +--------------------+ +------------------+ +------------------+")

=== Key Cryptographic & Protocol Subsystems

+ #strong[TCP/IPv4 Stack (#raw("smoltcp 0.12")):]
  - Configured with #raw("medium-ethernet"), #raw("proto-ipv4"), #raw("proto-dhcpv4"), #raw("proto-dns"), #raw("socket-icmp"), #raw("socket-udp"), and #raw("socket-tcp") (#raw("32 KiB") RX and #raw("32 KiB") TX ring buffers per active stream).
  - #strong[Zero-Config DHCPv4 + Deterministic Fallback:] At boot, #raw("NetActor") initiates DHCPv4 discovery. If no DHCP offer arrives within #raw("1.5 seconds"), it configures static IPv4 #raw("10.0.2.15/24") (gateway #raw("10.0.2.2"), DNS #raw("10.0.2.3")), matching #raw("tools/slip_gateway.py") and QEMU user-mode networking conventions.
  - #strong[Automatic SNTPv4 Wall-Clock Sync:] Upon link readiness (or when #raw("net ntp") is run), #raw("NetActor") queries an NTP server over #raw("UDP/123") (local port #raw("12300")) and updates the atomic #raw("KlastEpochClock") (#raw("DEFAULT_BOOT_EPOCH_SECS = 1_796_680_800") fallback), enabling both X.509 certificate validity checks and accurate FAT32 file modification timestamps.
+ #strong[Cryptographic Entropy (#raw("Bcm283xRng") — #raw("crates/bcm283x/src/rng.rs")):]
  - Drives the Broadcom Hardware Random Number Generator at #raw("PERIPHERAL_BASE + 0x0010_4000") (#raw("RNG_HW_WARMUP_COUNT = 0x0004_0000"), discarding initial warm-up words) and whitens output by XORing hardware entropy into a #strong[20-round ChaCha20 CSPRNG] seeded with #raw("SystemTimer") jitter (#raw("SplitMix64")). Even inside QEMU (where the BCM283x HRNG peripheral is unemulated), #raw("Bcm283xRng") falls back smoothly without hanging boot.
+ #strong[Pure-Rust TLS 1.3 (#raw("embedded-tls 0.17")):]
  - #raw("NetActor") negotiates #strong[TLS 1.3] (#raw("Aes128GcmSha256"), ephemeral X25519 ECDHE key exchange, #raw("16,640 B") RX record buffer, #raw("4,096 B") TX record buffer) directly in-kernel-space without OpenSSL or C bindings, enforcing a non-blocking #raw("6.0 second") (#raw("NET_OP_TIMEOUT_US")) cooperative deadline so slow remote servers never stall the GUI.

== 5.2 CYW43 Wi-Fi Firmware Bootstrap & Wireless Configuration

Raspberry Pi Zero W (#raw("CYW43430") / #raw("BCM43438")) and Raspberry Pi Zero 2 W (#raw("CYW43436")) use an on-board Cypress/Broadcom FullMAC Wi-Fi transceiver over SDIO (#raw("GPIO 34..39")) that requires uploading \~400 KiB of proprietary firmware and board NVRAM text parameters at every cold boot.

=== Non-Blocking Boot Firmware Pipeline (#raw("WifiBootstrapActor"), #raw("v0.1.0") Live)

Rather than embedding 800+ KiB of proprietary blobs inside the GPLv3 #raw("kernel.img") / #raw("kernel8.img") binaries, KlastOS loads them dynamically from #raw("/firmware/") on the FAT32 SD card:

+ Run #strong[#raw("make fetch-firmware")] on your host computer before flashing the SD card; this stages #raw("brcmfmac43430-sdio.{bin,txt}") and #raw("brcmfmac43436-sdio.{bin,txt}") into #raw("/firmware/").
+ At boot, #raw("WifiBootstrapActor") (#raw("crates/services/src/firmware.rs"), #raw("ActorId(2)"), #raw("\"wifi-fw\"")) starts in #strong[#raw("ActorLifecycleState::WaitingForFirmware")] (#raw("FW_WT") in #raw("top")) and sends #raw("StorageCmd::ReadBlob") to #raw("StorageActor").
+ #raw("StorageActor") streams both files in #raw("2,048")-byte (#raw("4")-sector) cooperative chunks (#raw("StorageEvent::BlobChunk")), computing an IEEE 802.3 #strong[CRC-32] (#raw("0xEDB8_8320")) digest before #raw("WifiBootstrapActor") transitions to #strong[#raw("ActorLifecycleState::Ready")].
+ Inspect or hot-reload firmware blobs anytime from the shell:
  ````txt
     klastos> fw status
     klastos> fw reload
  ````

=== Wireless Association & #raw("/wifi.conf") (Milestone 7 #raw("WifiActor") Data Plane)

Building directly atop #raw("WifiBootstrapActor")'s verified firmware images, the Milestone 7 #raw("CYW43") SDIO #raw("NetDevice") driver (#raw("WifiActor")) reads persistent WPA2-PSK credentials from #strong[#raw("/wifi.conf")] on the FAT32 root:

````ini
# /wifi.conf — KlastOS Wireless Station Configuration
ssid = "MochiWorkshop_2G"
psk  = "correct-horse-battery-staple"
country = "RO"
dhcp = true
````

Interactive CLI workflow once SDIO association is active (#raw("v0.1.0") systems over UART/QEMU use #raw("net status"), #raw("net ntp"), and #raw("make run-net") immediately):

- #raw("fw status") — Verify CYW43 firmware & NVRAM CRC-32 readiness.
- #raw("wifi scan") #emph[(Milestone 7)] — Perform active 2.4 GHz 802.11 b/g/n SSID scan via CYW43 ioctl mailbox.
- #raw("wifi connect <ssid> [psk]") #emph[(Milestone 7)] — Associate WPA2-PSK and trigger #raw("NetActor") DHCPv4 + SNTPv4 sync.

== 5.3 User Guide: #raw("klast") Distraction-Free Web & Markdown Browser

Launched via #strong[#raw("klast [url_or_path]")] (alias #raw("browser")), #strong[#raw("KlastBrowserActor")] (#raw("crates/services/src/browser.rs")) is a native #raw("#![no_std]") graphical port of the minimalist #raw("klast") reader engine. Running #raw("klast") with no arguments opens #raw("/bookmarks.md"), providing instant links to both the #strong[KlastOS System Manual] (#raw("/os-manual/")) and the #strong[KlastScript Programming Textbook] (#raw("/manual/")), as well as HTTPS web endpoints.

=== Privacy Rewriter & Bloat Stripper

Every remote link passes automatically through #raw("klast")'s deterministic sanitizer (#raw("rewrite_url")):

+ #strong[Tracker Parameter Stripping:] Removes #raw("utm_*"), #raw("fbclid"), #raw("gclid"), #raw("dclid"), #raw("msclkid"), #raw("twclid"), #raw("yclid"), #raw("mc_cid"), #raw("mc_eid"), #raw("igshid"), #raw("si"), #raw("_hsenc"), #raw("_hsmi"), #raw("vero_id"), #raw("spm"), #raw("ref_src"), and #raw("ref_url").
+ #strong[Lightweight Frontend Rewriting:] Automatically rewrites heavy JavaScript portals to clean semantic frontends:
  - #raw("wikipedia.org") / #raw("<lang>.wikipedia.org") $ arrow.r $ #strong[#raw("<lang>.m.wikipedia.org")]
  - #raw("reddit.com") / #raw("www.reddit.com") / #raw("new.reddit.com") $ arrow.r $ #strong[#raw("old.reddit.com")]
+ #strong[DOM Ad & Cookie-Banner Pruning:] The streaming single-pass HTML parser discards #raw("<script>"), #raw("<style>"), #raw("<svg>"), and any subtree whose #raw("id") or #raw("class") matches #raw("COOKIE_TRACKER_PATTERNS") (#raw("cookie-banner"), #raw("onetrust"), #raw("cookiebot"), #raw("gdpr-banner"), #raw("newsletter-popup"), #raw("ad-banner")).

=== #raw("klast") Keyboard Navigation & Offline Archival

#os_table(columns: (34%, 66%), font_size: 8.1pt, header: ([Key / Command], [Action in #raw("KlastBrowser")],),
    [#strong[#raw("j") / #raw("k")] or #strong[Up / Down]],
    [Scroll document down or up by 2 lines.],
    [#strong[#raw("Space") / #raw("d") / #raw("PgDn")]],
    [Scroll down one full viewport page.],
    [#strong[#raw("u") / #raw("PgUp")]],
    [Scroll up one full viewport page.],
    [#strong[#raw("gg") / #raw("G")] (#raw("Home") / #raw("End"))],
    [Jump to top (#raw("0%")) or bottom (#raw("100%")) of document.],
    [#strong[#raw("g")] $ arrow.r $ #raw("<number>") + #raw("Enter")],
    [Follow numbered hyperlink badge #strong[#raw("[1]")], #strong[#raw("[2]")], ... (works across HTTPS links and local FAT32 #raw(".md") chapters!).],
    [#strong[#raw("o")] $ arrow.r $ #raw("<url|path>") + #raw("Enter")],
    [Open any new #raw("https://") URL or #raw("/path/to/file.md") directly.],
    [#strong[#raw("b")] or #strong[#raw("Backspace")]],
    [Navigate backward in session history (#raw("[Back:N]")).],
    [#strong[#raw("r")]],
    [Reload the current URL or FAT32 file.],
    [#strong[#raw("s")]],
    [#strong[Save Offline Markdown:] Serializes the parsed #raw("DomNode") AST into clean, tracker-free Markdown (#raw("render_dom_to_markdown")) and saves it persistently under #strong[#raw("/bookmarks/<slug>.md")] via #raw("StorageActor")!],
    [#strong[#raw("q")] or #strong[#raw("Ctrl+C")]],
    [Close the #raw("KlastBrowser") window and return focus to #raw("ShellActor").]
)

== 5.4 Console E-mail Architecture (#raw("MailActor") — Milestone 7 Specification)

In keeping with KlastOS's distraction-free, text-first philosophy, e-mail is designed not as a bloated HTML webmail tab, but as an isolated #strong[#raw("MailActor")] communicating over #raw("NetActor")'s pure-Rust TLS 1.3 TCP sockets (#raw("IMAPS") on port #raw("993") for inbox retrieval and #raw("SMTPS") on port #raw("465") for outbound submission).

=== #raw("/mail.conf") Configuration Schema

Store credentials on the FAT32 SD card root in #strong[#raw("/mail.conf")] (editable inside KlastOS via #raw("edit /mail.conf")):

````ini
# /mail.conf — KlastOS Plain-Text TLS 1.3 Mail Configuration
real_name  = "Alex Explorer"
address    = "alex@example.org"
imap_host  = "imap.example.org"
imap_port  = 993
smtp_host  = "smtp.example.org"
smtp_port  = 465
username   = "alex@example.org"
password   = "app-specific-token-here"
inbox_limit = 20
````

=== Planned #raw("mail") CLI Workflow

- #strong[#raw("mail list")] — Connects over TLS 1.3 IMAPS, fetches the latest #raw("inbox_limit") #raw("ENVELOPE") headers (#raw("SELECT INBOX"), #raw("FETCH")), and prints a compact sender/date/subject table without downloading megabyte attachments.
- #strong[#raw("mail read <id>")] — Fetches the #raw("text/plain") MIME part of message #raw("<id>") (or converts #raw("text/html") via #raw("klast")'s #raw("render_body_as_plain_text") stripper) into the built-in 20-line terminal pager, with optional archival to #raw("/mail/<id>.md").
- #strong[#raw("mail send <to> <subject>")] — Opens a clean composition buffer (or reads #raw("/mail/draft.txt") written in #raw("KlastEdit")) and transmits an RFC 5322 #raw("text/plain; charset=utf-8") message over TLS 1.3 #raw("SMTPS") (#raw("AUTH PLAIN")).

#pagebreak(weak: true)
= Chapter 6: Hardware Control (#raw("GpioActor")) & Extending KlastOS

== 6.1 Safe GPIO Pin Mapping & Allowlist Architecture

Direct physical computing—blinking LEDs, reading push-buttons, driving buzzers, and triggering relays—is central to the Raspberry Pi experience. On bare metal, however, writing an unintended bitmask to #raw("GPFSEL1") or #raw("GPFSEL4") can instantly disconnect the active UART console (#raw("GPIO 14/15")), corrupt an in-flight FAT32 SD card transfer (#raw("GPIO 48..53")), or drop the CYW43 Wi-Fi SDIO bus (#raw("GPIO 34..39")).

KlastOS solves this cleanly by giving #strong[exclusive ownership] of #raw("Bcm283xGpio<BASE>") (#raw("PERIPHERAL_BASE + 0x0020_0000")) to #strong[#raw("GpioActor<G: GpioDevice>")] (#raw("crates/services/src/gpio.rs"), #raw("ActorId(4)"), #raw("\"gpio\"")).

=== The 19-Pin #raw("USER_SAFE_GPIO_PINS") Allowlist

Every #raw("GpioCmd::SetMode"), #raw("GpioCmd::Write"), and #raw("GpioCmd::Read") message is validated against #raw("USER_SAFE_GPIO_PINS") before touching #raw("GPFSELn") (#raw("+0x00..+0x14")), #raw("GPSETn") (#raw("+0x1C")), #raw("GPCLRn") (#raw("+0x28")), or #raw("GPLEVn") (#raw("+0x34")):

#os_table(columns: (30%, 24%, 46%), font_size: 8.1pt, header: ([BCM GPIO Pin(s)], [40-Pin Header Policy], [Reason],),
    [#strong[#raw("2, 3, 4, 5, 6, 12, 13, 16..=27")] #emph[(19 pins)]],
    [#strong[ALLOWED]],
    [User-accessible 3.3V digital I/O pins exposed on the 40-pin Raspberry Pi header.],
    [#strong[#raw("0, 1")]],
    [#strong[BLOCKED]],
    [Reserved for HAT ID EEPROM (#raw("I2C0")).],
    [#strong[#raw("7, 8, 9, 10, 11")]],
    [#strong[BLOCKED]],
    [Reserved for #raw("SPI0") bus (#raw("CE1"), #raw("CE0"), #raw("MISO"), #raw("MOSI"), #raw("SCLK")).],
    [#strong[#raw("14, 15")]],
    [#strong[BLOCKED]],
    [Active #raw("UART0") (#raw("PL011") console) / #raw("UART1") (#raw("MiniUart") SLIP transport).],
    [#strong[#raw("34..=39")]],
    [#strong[BLOCKED]],
    [Internal #raw("CYW43") Wi-Fi SDIO bus on Pi Zero W / Zero 2 W.],
    [#strong[#raw("48..=53")]],
    [#strong[BLOCKED]],
    [Internal Arasan #raw("EMMC") microSD card bus (#raw("StorageActor")).]
)

In addition, #raw("GpioActor") requires a pin to be explicitly configured as #raw("PinMode::Output") before accepting #raw("GpioCmd::Write"), tracks per-pin transition counters, and supports live QEMU trace logging (#raw("gpio trace on")) so hardware experiments can be debugged inside #raw("make run") before wiring physical circuits!

=== Controlling GPIO from the Shell & KlastScript

From #strong[#raw("ShellActor")]:

````txt
klastos> gpio status
klastos> gpio mode 17 out
klastos> gpio write 17 1
klastos> gpio read 17
klastos> gpio trace on
````

From #strong[KlastScript] (#raw(".ks") — e.g., #raw("run /examples/en/blink.ks")):

````ks
-- Blink an LED wired to BCM GPIO 17 (Physical Pin 11) + 330-ohm resistor to GND
let led = 17
gpio_mode(led, "OUTPUT")

for cycle in 1..=5 do
    gpio_write(led, 1)
    sleep_ms(250)
    gpio_write(led, 0)
    sleep_ms(250)
end
````

Whenever a #raw(".ks") script calls #raw("gpio_write") or #raw("sleep_ms"), #raw("KlastScriptVm") transitions to #raw("ExecutionState::WaitingForHost") or #raw("ExecutionState::Sleeping") and yields cooperatively to the KlastOS scheduler—zero busy-wait loops!

== 6.2 Developer Guide: Writing & Registering a Custom #raw("Actor") in Rust

Extending KlastOS with a brand-new system service or hardware automation actor requires #strong[zero #raw("unsafe") code] and follows four deterministic steps. Below is a complete, minimal walkthrough creating a cooperative #strong[#raw("HeartbeatActor")] (#raw("\"heartbeat\"")) that toggles #raw("GPIO 17") every second when enabled from the shell.

=== Step 1: Define Typed Protocol Messages (#raw("crates/kernel/src/actor.rs"))

Add your request/response variants to the closed #raw("Message") enum so the Rust compiler verifies all message payloads across the entire workspace:

````rust
// Inside `pub enum Message` in `crates/kernel/src/actor.rs`:
HeartbeatToggle {
    reply_to: ActorId,
    enabled: bool,
},
HeartbeatAck {
    enabled: bool,
    toggles: u64,
},
````

#emph[(If your variant owns heap buffers like #raw("String") or #raw("Vec<u8>"), add its capacity to #raw("Message::owned_heap_bytes()") so #raw("top") transfers memory attribution accurately.)]

=== Step 2: Implement #raw("klastos_kernel::Actor") (#raw("crates/services/src/heartbeat.rs"))

Because #raw("crates/services") enforces #raw("#![forbid(unsafe_code)]"), your actor is guaranteed memory-safe at compile time:

````rust
// SPDX-License-Identifier: GPL-3.0-only
use alloc::format;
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
                // 40 Hz scheduler tick -> 40 ticks = 1.0 second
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

=== Step 3: Spawn the Actor at Boot (#raw("crates/bsp-rpi-zero/src/main.rs") & #raw("crates/bsp-rpi3/src/main.rs"))

Export #raw("HeartbeatActor") from #raw("crates/services/src/lib.rs") and register it with #raw("Scheduler::spawn") (passing #raw("subscribe_ticks = true") so it receives #raw("40 Hz") #raw("Message::Tick") events):

````rust
let heartbeat_id = scheduler.spawn(Box::new(HeartbeatActor::new()), true);
let _ = scheduler.send_from_kernel(heartbeat_id, Message::Bootstrap);
````

=== Step 4: Wire a CLI Subcommand & Build Both Kernels

In #raw("crates/services/src/shell.rs"), match #raw("\"heartbeat\"") in #raw("execute_command") to look up #raw("ctx.lookup_actor(HEARTBEAT_ACTOR_NAME)") and send #raw("Message::HeartbeatToggle"), then format #raw("Message::HeartbeatAck") in #raw("ShellActor::handle"). Finally, compile and test in QEMU:

````bash
# Verify zero std dependencies and compile ARMv6 (kernel.img) + AArch64 (kernel8.img)
make check-nostd
make build
make run-rpi-zero2
````

Your custom actor immediately appears in #raw("ps") and #raw("top") with its own #raw("ActorId"), message counter, #raw("0/256") mailbox depth, and exact heap byte attribution!

#pagebreak(weak: true)
= Appendix: Complete Command, Shortcut & Configuration Reference

== A.1 #raw("ShellActor") CLI Command Reference (#raw("v0.1.0 \"Mochi\""))

#os_table(columns: (30%, 24%, 46%), font_size: 8.1pt, header: ([Command & Syntax], [Target Actor], [Summary],),
    [#raw("help") #emph[(or #raw("?"))]],
    [#raw("shell")],
    [Prints categorized command summary.],
    [#raw("echo [text...]")],
    [#raw("shell")],
    [Prints arguments to terminal and UART.],
    [#raw("clear") #emph[(or #raw("Ctrl+L"))]],
    [#raw("shell")],
    [Clears terminal scrollback viewport.],
    [#raw("pwd") / #raw("cd [dir]")],
    [#raw("shell") + #raw("storage")],
    [Displays or changes current working directory (#raw("/") default).],
    [#raw("ls [path]")],
    [#raw("storage")],
    [Lists VFAT LFN directory entries, sizes, timestamps, and volume capacity.],
    [#raw("cat [--page|--raw] <file>")],
    [#raw("storage")],
    [Prints UTF-8 file (#raw("--page") 20-line pager; auto-hexdumps binary files).],
    [#raw("write <file> <text>")],
    [#raw("storage")],
    [Creates/overwrites FAT32 file (supports #raw("\\n"), #raw("\\t"), #raw("\\\""), #raw("\\\\")).],
    [#raw("append <file> <text>")],
    [#raw("storage")],
    [Appends text line to FAT32 file.],
    [#raw("cp <src> <dst>")],
    [#raw("storage")],
    [Copies file on FAT32 volume.],
    [#raw("mv <src> <dst>")],
    [#raw("storage")],
    [Moves or renames file on FAT32 volume.],
    [#raw("rm [-f] <file>")],
    [#raw("storage")],
    [Deletes file from FAT32 volume.],
    [#raw("mkdir [-p] <dir>")],
    [#raw("storage")],
    [Creates FAT32 subdirectory.],
    [#raw("edit <file>")],
    [spawns #raw("edit")],
    [Opens modal #raw("KlastEdit") window with Plan 9 Acme tag bar.],
    [#raw("klast [url|path]")],
    [spawns #raw("klast")],
    [Opens #raw("KlastBrowser") (#raw("https://"), #raw("http://"), or local #raw(".md")/#raw(".html"); default #raw("/bookmarks.md")).],
    [#raw("run [--bg] <file.ks> [&]")],
    [spawns #raw("script")],
    [Executes KlastScript #raw(".ks") program (#raw("--bg") / #raw("&") runs in background).],
    [#raw("repl")],
    [spawns #raw("script")],
    [Interactive KlastScript REPL (#raw("ks> ") / #raw("..> "); #raw("exit") to leave).],
    [#raw("kill <actor_id>")],
    [#raw("Scheduler")],
    [Sends urgent #raw("TerminateActor") to non-core actor (#raw("7"), #raw("#7"), #raw("actor#7")).],
    [#raw("ps") #emph[(or #raw("actors"))]],
    [#raw("telemetry")],
    [Displays actor table (ID, name, lifecycle state, messages, inbox, heap bytes).],
    [#raw("top")],
    [#raw("telemetry")+#raw("wm")+#raw("net")],
    [Live 2 Hz full-screen system, memory, window & actor dashboard (#raw("q") quits).],
    [#raw("klastfetch") #emph[(or #raw("neofetch"))]],
    [#raw("telemetry")],
    [Displays #raw("96×96") Mochi badge, architecture, WM, actor count, and heap usage.],
    [#raw("mem") / #raw("uptime")],
    [#raw("telemetry")],
    [Prints #raw("FreeListAllocator") heap stats (#raw("16 MiB")) or #raw("1 MHz") monotonic uptime.],
    [#raw("fw [status|reload]")],
    [#raw("wifi-fw")],
    [Shows CYW43 #raw("/firmware/") blob sizes & CRC-32 status, or reloads asynchronously.],
    [#raw("gpio [status|mode|write|read|trace]")],
    [#raw("gpio")],
    [Controls or traces the 19 user-safe Raspberry Pi GPIO pins.],
    [#raw("net [status|ntp]")],
    [#raw("net")],
    [Displays IPv4/MAC/DNS/TLS clock status or triggers SNTPv4 (#raw("UDP/123")) sync.],
    [#raw("settime [unix_epoch]")],
    [#raw("net")],
    [Displays or manually sets #raw("KlastEpochClock") UTC timestamp.],
    [#raw("ping [telemetry|<host>]")],
    [#raw("telemetry") / #raw("net")],
    [Measures kernel actor IPC RTT (#raw("telemetry")) or sends ICMPv4 Echo (#raw("<host>")).],
    [#raw("fetch <http(s)://url>")],
    [#raw("net")],
    [Performs HTTP/1.1 GET (over TLS 1.3 for #raw("https://")) and prints response summary.],
    [#raw("wm [list|layout|focus|close|splash]")],
    [#raw("compositor")],
    [Controls #raw("KlastWM") tiling/monocle layout, focus, window closure, or splash.],
    [#raw("splash") / #raw("spawn demo")],
    [#raw("compositor") / #raw("demo")],
    [Displays Mochi boot splash overlay / spawns #raw("DemoMonitorActor") window.]
)

== A.2 Keyboard Shortcuts (#raw("KlastWM"), #raw("KlastEdit") & #raw("KlastBrowser"))

#os_table(columns: (30%, 24%, 46%), font_size: 8.1pt, header: ([Scope], [Key / Chord], [Function],),
    [#strong[Global (#raw("KlastWM"))]],
    [#raw("Ctrl+T") (#raw("0x14"))],
    [Toggle layout between #strong[Master-Stack Tiling] (#raw("56:44")) and #strong[Monocle] (#raw("[M]")).],
    [#strong[Global (#raw("KlastWM"))]],
    [#raw("Ctrl+N") (#raw("0x0E"))],
    [Cycle keyboard focus across open windows (#raw("*1:shell") $ arrow.r $ #raw("*2:edit") $ arrow.r $ ...).],
    [#strong[Shell / Script]],
    [#raw("Ctrl+C") (#raw("0x03"))],
    [Interrupt foreground #raw(".ks") script / TUI dialog (#raw("ScriptInterrupt")) or exit #raw("top").],
    [#strong[Shell]],
    [#raw("Ctrl+U") / #raw("Ctrl+L")],
    [Clear current input line (#raw("Ctrl+U")) / clear terminal viewport (#raw("Ctrl+L")).],
    [#strong[#raw("KlastEdit") (Any)]],
    [#raw("Ctrl+S") / #raw("Ctrl+R")],
    [Save buffer to FAT32 / Reload buffer from FAT32.],
    [#strong[#raw("KlastEdit") (Any)]],
    [#raw("Ctrl+E") / #raw("Ctrl+Q")],
    [Execute Acme verb (#raw("wc"), #raw("sort"), #raw("trim"), #raw("upper"), #raw("lower"), #raw("toggle")) / Close window.],
    [#strong[#raw("KlastEdit") (Normal)]],
    [#raw("i") #raw("a") #raw("o") #raw("O") / #raw("Esc")],
    [Enter #raw("INSERT") mode / Return to #raw("NORMAL") mode.],
    [#strong[#raw("KlastEdit") (Normal)]],
    [#raw("h j k l") #raw("0 $") #raw("gg G") #raw("x") #raw("dd")],
    [Cursor navigation, line start/end, file top/bottom, delete char, delete line.],
    [#strong[#raw("KlastEdit") (Normal)]],
    [#raw("Tab") / #raw(":w") #raw(":wq") #raw(":q!") #raw(":e!")],
    [Focus top Acme #raw("[ Save | Reload | Exec | Close ]") bar / Colon file commands.],
    [#strong[#raw("KlastBrowser")]],
    [#raw("j")/#raw("k"), #raw("Space")/#raw("u"), #raw("gg")/#raw("G")],
    [Scroll 2 lines, page down/up, jump to top/bottom.],
    [#strong[#raw("KlastBrowser")]],
    [#raw("g <num> Enter") / #raw("o <target>")],
    [Follow #raw("[num]") hyperlink badge / Open new URL or local FAT32 #raw(".md") path.],
    [#strong[#raw("KlastBrowser")]],
    [#raw("b") / #raw("r") / #raw("s") / #raw("q")],
    [Back in history / Reload / Save clean Markdown to #raw("/bookmarks/<slug>.md") / Quit.]
)

== A.3 Configuration File Schemas (#raw("FAT32") Root)

=== Raspberry Pi #raw("config.txt")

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

=== #raw("/firmware/") Directory Layout (Loaded by #raw("WifiBootstrapActor"))

- #raw("/firmware/brcmfmac43430-sdio.bin") & #raw("/firmware/brcmfmac43430-sdio.txt") — Raspberry Pi Zero W (#raw("CYW43430")).
- #raw("/firmware/brcmfmac43436-sdio.bin") & #raw("/firmware/brcmfmac43436-sdio.txt") — Raspberry Pi Zero 2 W (#raw("CYW43436")).

=== #raw("/wifi.conf") & #raw("/mail.conf") (Milestone 7 Wireless & Mail Services)

````ini
# /wifi.conf
ssid = "NetworkName"
psk  = "Passphrase"
country = "RO"
dhcp = true

# /mail.conf
real_name = "User Name"
address   = "user@example.org"
imap_host = "imap.example.org"
imap_port = 993
smtp_host = "smtp.example.org"
smtp_port = 465
username  = "user@example.org"
password  = "app-token"
````

== A.4 Physical Memory & BCM283x Peripheral Address Map

#os_table(columns: (26%, 22%, 22%, 30%), font_size: 7.3pt, header: ([Region / Peripheral], [ARMv6 (#raw("BCM2835") Pi Zero W)], [AArch64 (#raw("BCM2837") Pi Zero 2 W / 3B+)], [Notes & Key Registers],),
    [#strong[Kernel Entry (#raw("__image_start"))]],
    [#raw("0x0000_8000") (#raw("32 KiB"))],
    [#raw("0x0008_0000") (#raw("512 KiB"))],
    [#raw("kernel.img") vs #raw("kernel8.img") #raw(".text.boot")],
    [#strong[Boot Stack (#raw(".stack"))]],
    [#raw("128 KiB") (#raw("16 B") aligned)],
    [#raw("128 KiB") (#raw("16 B") aligned)],
    [Ends at #raw("__stack_top") below #raw("__heap_start")],
    [#strong[#raw("KERNEL_HEAP") (#raw("FreeListAllocator"))]],
    [#raw("__heap_start") + #raw("16 MiB")],
    [#raw("__heap_start") + #raw("16 MiB")],
    [Coalescing free-list, per-actor byte attribution],
    [#strong[VC4 Bus-to-Physical Mask]],
    [#raw("& 0x3FFF_FFFF")],
    [#raw("& 0x3FFF_FFFF")],
    [Translates Mailbox framebuffer bus ptr to ARM phys],
    [#strong[#raw("PERIPHERAL_BASE")]],
    [#strong[#raw("0x2000_0000")]],
    [#strong[#raw("0x3F00_0000")]],
    [Const generic #raw("BASE") across #raw("klastos-bcm283x")],
    [#strong[System Timer (#raw("1 MHz"))]],
    [#raw("0x2000_3000")],
    [#raw("0x3F00_3000")],
    [#raw("CLO=+0x04"), #raw("CHI=+0x08") (#raw("ClockSource"))],
    [#strong[VideoCore Mailbox]],
    [#raw("0x2000_B880")],
    [#raw("0x3F00_B880")],
    [#raw("READ=+0x00"), #raw("STATUS=+0x18"), #raw("WRITE=+0x20"), Ch #raw("8")],
    [#strong[Hardware RNG (#raw("HRNG"))]],
    [#raw("0x2010_4000")],
    [#raw("0x3F10_4000")],
    [#raw("CTRL=+0x00"), #raw("STATUS=+0x04"), #raw("DATA=+0x08") + ChaCha20],
    [#strong[GPIO Controller (#raw("54") lines)]],
    [#raw("0x2020_0000")],
    [#raw("0x3F20_0000")],
    [#raw("GPFSEL0..5=+0x00..14"), #raw("GPSET0=+0x1C"), #raw("GPCLR0=+0x28"), #raw("GPLEV0=+0x34")],
    [#strong[PL011 #raw("UART0") (Console)]],
    [#raw("0x2020_1000")],
    [#raw("0x3F20_1000")],
    [#raw("115200 8N1") (#raw("IBRD=26"), #raw("FBRD=3") \@ #raw("48 MHz")), GPIO 14/15 #raw("ALT0")],
    [#strong[Auxiliary / #raw("MiniUart") (#raw("UART1"))]],
    [#raw("0x2021_5000")],
    [#raw("0x3F21_5000")],
    [#raw("AUX_ENABLES=+0x04"), #raw("MU_IO=+0x40"); drives RFC 1055 #raw("SlipNetDevice")],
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
