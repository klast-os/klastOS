# Preface: Why Build Another Operating System?

Every generation of systems programmers inherits a paradox. The computers on our desks and in our pockets are miracles of silicon engineering—capable of billions of operations per second—yet the mainstream operating systems running on them (Linux, Windows, macOS) have grown into sprawling monuments of thirty to fifty million lines of historical C and C++ code. To a curious student, maker, or embedded engineer asking *"What actually happens between power-on and pixels appearing on my screen?"*, modern operating systems feel less like an open workshop and more like a sealed black box.

**KlastOS** (`v0.1.0 "Mochi"`) was born from a simple conviction: **an operating system can be small enough for one person to read from boot assembly to web browser in a weekend, safe enough that user code cannot corrupt the machine, and welcoming enough for a ten-year-old to program on day one.**

This dual ambition shapes every architectural line in the repository.

## Mission 1 — An Educational Laboratory for Makers & OS Enthusiasts

Most hobbyist and university operating systems faithfully re-implement 1970s UNIX: a monolithic C kernel, preemptive threads mutating shared kernel structures behind lock hierarchies, `fork()` and `exec()`, and a POSIX syscall layer. That path is historically important, yet it hides an entire universe of cleaner systems design.

KlastOS invites makers, students, and systems engineers into a different laboratory:

- **100% Bare-Metal `#![no_std]` Rust (Edition 2024):** Written from scratch with zero Linux, libc, or POSIX dependencies. Across the Hardware Abstraction Layer (`klastos-hal`), 2D rasterizer (`klastos-gfx`), system services (`klastos-services`), and scripting engine (`klastos-klastscript`), `#![forbid(unsafe_code)]` is enforced by the compiler. Hardware `unsafe` blocks are quarantined inside thin architecture crates (`klastos-arch-arm`, `klastos-arch-aarch64`), SoC MMIO register drivers (`klastos-bcm283x`), and the kernel's coalescing free-list heap allocator (`FreeListAllocator`).
- **Pure Actor-Based Micro-Architecture:** Every driver, filesystem, window compositor, network stack, editor, browser, and script runner is an isolated state machine implementing the `klastos_kernel::Actor` trait. Actors share **zero mutable memory**; they interact exclusively by sending typed `Message` values to bounded mailboxes (`ActorId`).
- **Radical Inspectability:** Because communication flows through explicit mailboxes rather than hidden shared pointers, the entire running system is transparent at runtime. Typing `ps` or launching `top` displays live message counters, mailbox depths, lifecycle states (`READY`, `FW_WT`, `NO_FW`), and exact per-actor heap attribution—tracking memory ownership even as `DrawList` frames and file buffers move from one actor to another.

## Mission 2 — A Safe, Playful Gateway into Programming for Children

The second half of KlastOS's mission looks back fondly to the golden era of 1980s and early-1990s home microcomputers: the **BBC Micro**, **Sinclair ZX Spectrum**, **Commodore 64**, and the Romanian **HC** family (**HC-85**, **HC-90**, **HC-91**, **HC-2000**). When a child flipped the power switch on those machines, there were no login walls, notification feeds, background telemetry daemons, or multi-gigabyte IDE downloads. Within two seconds, a blinking prompt invited the user to write code and command the screen.

KlastOS brings that calm, self-contained immediacy to a $15 **Raspberry Pi Zero W** or **Raspberry Pi Zero 2 W**:

- **Instant Boot into Creation:** Within ~1.5 seconds of applying power, our mascot **Mochi** greets the learner on the native VideoCore IV boot splash screen and opens `KlastWM` alongside the `klastos>` shell, the modal `KlastEdit` editor, the `klast` offline/online Markdown reader (pre-loaded with bilingual manuals under `/manual/` and `/os-manual/`), and the built-in **KlastScript** (`.ks`) educational language.
- **Architectural Safety Rails for Beginners:** The very same actor boundaries engineered for systems reliability double as child-proof safety rails:
  - **Cooperative Step Budgeting:** `ScriptActor` executes KlastScript bytecode in `256`-instruction cooperative slices (`DEFAULT_STEP_BUDGET`). If a beginner writes `while true do end`, the compositor, clock, and keyboard never freeze—pressing `Ctrl+C` dispatches an urgent `Message::ScriptInterrupt` to the front of the actor's inbox and halts the script cleanly.
  - **Hardware Pin Guardrails:** `GpioActor` enforces a compile-time `USER_SAFE_GPIO_PINS` allowlist of 19 header pins, rejecting accidental writes to the Raspberry Pi's active UART, SD/EMMC storage controller, or CYW43 Wi-Fi SDIO bus before they ever touch MMIO silicon.
  - **Visual Joy:** Built-in TUI dialog windows (`dialog_msg`, `dialog_ask`, `dialog_choice`) and a `2×4` Unicode Braille / pixel-forwarded plane geometry canvas (`geo_axes`, `geo_triangle`, `geo_circle`) turn abstract school math and algorithms into immediate visual creations.

---

# Chapter 0: A Short History of Message-Passing & Actor-Based Operating Systems

To understand *why* KlastOS replaces shared-memory threads and monolithic kernel calls with actors and typed messages, it helps to trace the fifty-year lineage of ideas on whose shoulders KlastOS stands.

## 1973 — Carl Hewitt's Actor Model

In 1973, **Carl Hewitt**, **Peter Bishop**, and **Richard Steiger** at MIT published *"A Universal Modular ACTOR Formalism for Artificial Intelligence."* Faced with the growing complexity of concurrent programs, Hewitt proposed a deceptively simple universal primitive: the **Actor**.

An actor is an independent computational entity encapsulating private state and behavior. In response to a message it receives, an actor may strictly perform three finite actions:
1. Send a finite number of messages to other actors whose addresses it knows.
2. Spawn a finite number of new actors.
3. Designate the internal state with which it will process the *next* incoming message.

Crucially, **no two actors ever read or mutate each other's memory concurrently.** Data races, lock-ordering deadlocks, and priority inversions across shared mutexes vanish by construction.

## 1978 — Tony Hoare's Communicating Sequential Processes (CSP)

Five years later, **C. A. R. (Tony) Hoare** published *"Communicating Sequential Processes"* (1978), providing an algebraic calculus for concurrent sequential tasks interacting solely via explicit input/output communication primitives rather than shared global variables. Hoare's aphorism—later popularized by Rob Pike in Go and embraced by Rust's channel ecosystem—became a cornerstone of modern systems engineering:

> *"Do not communicate by sharing memory; instead, share memory by communicating."*

CSP formalized the discipline of **typed communication protocols**, directly inspiring KlastOS's closed, exhaustively checked `klastos_kernel::Message` enum.

## The 1980s — The INMOS Transputer & Helios OS

During the 1980s, British semiconductor pioneer **INMOS** proved that message-passing concurrency was not merely an academic abstraction—it could run close to bare silicon. Designed alongside David May's CSP-derived **Occam** language, the **Transputer** embedded hardware message links and an ultra-lightweight microcoded scheduler directly onto a single VLSI chip, intentionally omitting complex virtual-memory MMUs to maximize deterministic throughput.

Operating systems built for Transputer networks—most notably **Helios OS** (architected by Tim King at Perihelion Software)—demonstrated that filesystems, window servers, and device drivers structured as message-passing servers could achieve remarkable responsiveness on modest embedded hardware without heavy page-table switching overhead.

## 1986 — Erlang & the BEAM Virtual Machine (Joe Armstrong)

At Ericsson's Computer Science Laboratory in 1986, **Joe Armstrong**, **Robert Virding**, and **Mike Williams** set out to achieve nine-nines (`99.9999999%`) availability for telephone switches. Their creation, **Erlang** (and its **BEAM** runtime), combined Hewitt's actor isolation with preemptive/reduction-counted lightweight scheduling:

- Every Erlang process owns an isolated heap, executes a bounded budget of **reductions** before yielding cooperatively to the scheduler, and communicates purely via asynchronous mailbox messages.
- Because a failing process cannot corrupt any sibling's memory, Erlang pioneered **"let it crash"** fault isolation: supervisors simply terminate or restart misbehaving actors while the rest of the switch keeps routing calls uninterrupted.

KlastOS brings BEAM-style reduction budgeting directly down to bare-metal Rust: `ScriptActor` yields every `256` VM instructions, `StorageActor` yields every `2 KiB` firmware chunk, and `Scheduler::poll_io_and_step` caps turns per I/O pump (`MAX_TURNS_PER_PUMP = 64`) so serial and UI latency never starve.

## Late 1980s–1990s — Plan 9 from Bell Labs, QNX, and L4 Microkernels

Even the creators of UNIX recognized that monolithic UNIX had grown too tangled. At Bell Labs in the late 1980s, **Ken Thompson**, **Rob Pike**, **Dave Presotto**, and **Phil Winterbottom** built **Plan 9 from Bell Labs**, unifying window systems (`rio`), editors (**Acme**), and network services around a clean message protocol (`9P`). Rob Pike's *Acme* programmer's editor—with its minimalist text-driven command tag bar—directly inspired `KlastEdit`'s `[ Save | Reload | Exec | Close ]` top tag bar and `:exec` text-transformation verbs in KlastOS.

In parallel, industrial microkernels proved message passing in hard real-time and embedded domains:
- **QNX** (Gordon Bell and Dan Dodge) moved device drivers, filesystems, and networking out of the kernel into isolated message-passing processes, powering mission-critical spacecraft, medical devices, and automotive dashboards.
- **Jochen Liedtke's L4** microkernel family (1993 onward) shattered the myth that IPC had to be slow, proving that carefully engineered message-passing kernels could achieve orders-of-magnitude smaller Trusted Computing Bases (TCBs) with minimal overhead.

## 2000s–2020s — Singularity, Redox OS, and Tock OS

Traditional microkernels like QNX and L4 still relied on hardware MMU page tables to isolate server processes—incurring TLB flushes and context-switch penalties on tiny single-core microcontrollers or ARM11 boards.

In 2005, **Galen Hunt** and **James Larus** at Microsoft Research unveiled **Singularity**, an experimental operating system written in a type-safe language (Sing#) using **Software-Isolated Processes (SIPs)** inside a single physical address space. Singularity proved a landmark result: when a compiler guarantees memory safety and forbids arbitrary pointer forging, **language-enforced isolation + zero-copy channel ownership transfer** outperforms hardware MMU process switching while preserving strong fault boundaries!

Over the past decade, **Rust** brought zero-cost, garbage-collector-free compile-time memory safety to bare-metal systems programming:
- **Redox OS** (Jeremy Soller) demonstrated a full UNIX-like microkernel ecosystem written in Rust.
- **Tock OS** demonstrated capsule-based compile-time isolation (`#![forbid(unsafe_code)]`) for resource-constrained Cortex-M and RISC-V microcontrollers without an MMU.

## Where KlastOS Fits In

**KlastOS** synthesizes these fifty years of systems lineage into a cohesive, single-address-space `#![no_std]` Rust 2024 operating system purpose-built for pocket-sized single-board computers:

| Historical Influence | Realization Inside KlastOS (`v0.1.0 "Mochi"`) |
| :--- | :--- |
| **Hewitt's Actor Model (1973)** | `klastos_kernel::Actor` trait, private actor structs, asynchronous `ActorId` mailboxes (`DEFAULT_INBOX_CAPACITY = 256`). |
| **Hoare's CSP (1978)** | Closed, exhaustively matched `Message` protocol (`StorageCmd`, `WmAction`, `GpioCmd`, `DrawList`, `HttpFetchRequest`). |
| **Erlang / BEAM Reductions (1986)** | Cooperative 40 Hz `Scheduler`, `256`-step `KlastScriptVm` slices, `2048 B` `ReadBlob` chunks, urgent front-of-inbox interrupts. |
| **Plan 9 & Acme (1990s)** | `KlastWM` tiling/monocle compositor (`DrawList` IPC) and `KlastEdit`'s Acme-inspired `[ Save \| Reload \| Exec \| Close ]` tag bar. |
| **Singularity & Tock OS (2005–2020s)** | Single-address-space software isolation via `#![forbid(unsafe_code)]` + `Message::owned_heap_bytes()` zero-copy ownership accounting—zero MMU/TLB overhead on ARMv6 Raspberry Pi Zero! |

With this historical foundation in place, Chapter 1 dives straight into the concrete crate hierarchy, memory model, and live actor topology of KlastOS.
