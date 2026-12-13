# Discovering Programming with KlastScript & Mochi

**Part 1: Stories, Pioneers, Your Workspace & First Interactive Programs**

---

### Welcome, Explorer!

Hi there! My name is **Mochi**, and I live inside your Raspberry Pi.

Have you ever wondered how video games know when your character jumps, how robots follow lines on the floor, or how smartphones send messages across the planet? None of it is magic—every single machine is following instructions written by curious people just like you.

In this book, you won't just *use* a computer. You will talk directly to **KlastOS**, master its keyboard-driven workspace, organize your own files, and write real programs in **KlastScript**! You don't need any experience to start—just curiosity and a keyboard.

# Chapter 1: How Humans Taught Machines to Think

![From brass gears and punched cards to Mochi and your Raspberry Pi](../../assets/manual/ch1_history_pioneers.jpg)

*From brass gears and punched cards to Mochi and your Raspberry Pi*

### 1.1 What Is an Algorithm?

Here is a secret that surprises almost everyone at first: **computers are not clever on their own.**

A computer cannot guess what you mean, and it never improvises. Instead, it has two superpowers:
1. It follows instructions **superhumanly fast** (millions of steps every second!).
2. It never gets tired or bored.

To get a computer to help us, we give it an **algorithm** *(pronounced AL-go-ri-thm)*. That big word actually means something you already use every single day: **a clear, step-by-step list of instructions to solve a problem or finish a task.**

> [!TIP]
> **💡 Did You Know? — Where the Word "Algorithm" Comes From**
> Over 1,200 years ago, a brilliant mathematician named **Al-Khwarizmi** lived in Baghdad and wrote clear, step-by-step recipes for solving arithmetic problems by hand. Centuries later, when his books were translated into Latin, his name became *Algoritmi*—giving us the modern word **algorithm**!

Think about three everyday algorithms you already know:

* **A Pancake Recipe:**
  1. Crack 2 eggs into a bowl.
  2. Add milk and flour, then whisk until smooth.
  3. Heat the pan and pour one ladle of batter.
  4. Wait until bubbles appear, then flip!  
  *(What happens if you swap steps 1 and 3 and crack unwhisked eggs onto a cold counter? Disaster! Order matters in an algorithm.)*
* **Tying Your Shoelaces:** Your fingers do it almost without thinking. Yet imagine explaining it out loud over the phone to a friendly robot wearing sneakers for the very first time: *"Cross the left lace over the right lace, tuck it underneath, pull snug, fold a loop..."* Every tiny motion is a step!
* **Treasure-Map Directions:** *"Start at the old oak tree. Walk 12 steps north. Turn right at the round rock. Dig 30 centimeters down."* Clear steps lead straight to the treasure; vague steps leave everyone lost.

When we write an algorithm in a language a computer understands—like **KlastScript**—we call that algorithm a **program** (or **code**).

> [!IMPORTANT]
> **🛟 Safety Net — Mochi's Toast Test**
> If you tell a human *"Put butter on the toast,"* they automatically pick up a butter knife. If you told a literal robot *"Put butter on the toast,"* it might drop the entire wrapped brick of butter onto the bread! Don't worry if your computer ever does something unexpected—it isn't broken; it's just following your steps literally. Break big ideas into small, crystal-clear steps!

---

### 1.2 The Pioneers Who Imagined Modern Computers

Computers didn't appear overnight. They were dreamed up across two centuries by imaginative inventors, mathematicians, and tinkerers:

##### Ada Lovelace (1815–1852) — The World's First Programmer
In the 1830s—long before homes had electricity!—British inventor **Charles Babbage** designed an astonishing steam-powered machine made of thousands of brass gears called the **Analytical Engine**. Inspired by mechanical weaving looms that used **punched cards** (stiff paper cards with holes) to weave patterns into silk, Babbage's machine was meant to read instructions from cards too.

Babbage's friend, the brilliant young mathematician **Ada Lovelace**, studied the blueprints and realized something even Babbage hadn't fully seen. In 1843, she wrote a complete step-by-step table of instructions for the machine—**the first computer program in human history**, nearly a century before the first electronic computer was ever built! Even more amazingly, Ada predicted that if numbers could stand for musical notes or letters, machines like this would one day compose music and create graphics, not just calculate math tables.

##### Alan Turing (1912–1954) — The Universal Machine
For a long time, machines could do only **one** job: a music box played melodies, an adding machine added numbers, and a typewriter typed letters.

In 1936, 24-year-old mathematician **Alan Turing** asked a bold question: *Could we build ONE machine that can imitate ANY other machine?* On paper, he imagined a simple device reading and writing symbols along a long paper tape according to a table of rules. He proved that this **Universal Machine** could solve *any* computable problem—all you had to do was swap the instructions on the tape! Every laptop, phone, and Raspberry Pi today is a real-life universal Turing machine: change the program, and the exact same chip turns from a chessboard into a paint studio or a web browser.

##### Grace Hopper (1906–1992) — Human-Readable Code & The First "Bug"
The earliest electronic computers of the 1940s filled entire rooms, hummed with vacuum tubes, and had to be programmed using exhausting strings of raw numbers and switches.

Computer scientist and Navy Rear Admiral **Grace Hopper** had a revolutionary idea: *Why force humans to speak in machine numbers when the computer itself could translate English words into machine codes?* Against skeptics who told her computers could "only do arithmetic," she built the **first compiler** in 1952—a program that translates readable words (`print`, `if`, `repeat`) into binary instructions for the processor. Every friendly programming language, including **KlastScript**, follows the trail Grace Hopper blazed!

> [!TIP]
> **💡 Did You Know? — The Real Moth Behind the First Computer "Bug"!**
> On **September 9, 1947**, when the giant **Harvard Mark II** computer started giving wrong math answers, Grace Hopper's engineering team peered inside its clicking switches and discovered a **real moth** trapped inside Relay #70! They taped the moth into their paper logbook with the note *"First actual case of bug being found"* (you can still see that exact page in the Smithsonian Museum!). Ever since, mistakes in code are called **bugs**, and fixing them is called **debugging**.

---

### 1.3 Early Home Computers: Booting Straight into Code!

Until the late 1970s, computers belonged only to universities, space agencies, and big factories. Then came a wonderful revolution: **home microcomputers** small enough to sit on a bedroom desk and plug right into the family television!

In the 1980s and early 1990s, millions of kids grew up with legendary machines:
* **ZX Spectrum** — a tiny black British computer famous for its soft rubber keys and bright diagonal rainbow stripe.
* **Commodore 64** — a chunky beige keyboard-computer with unforgettable synthesizer music.
* **The Romanian HC Family (`HC-85`, `HC-90`, `HC-91`, `HC-2000`)** — built in Bucharest (at ICE Felix) and compatible with the ZX Spectrum! Kids loaded games and their own drawings from ordinary **audio cassette tapes**, listening to high-pitched chirps and whistles while colorful stripes danced around the TV border!

What made all of those machines magical? **The instant you flipped the power switch, they booted straight into a programming language.** There were no pop-up ads, no maze of menus, and no mystery about how the screen worked—just a blinking cursor inviting *you* to type a command, draw a circle, or invent a game.

**KlastOS** was built in that exact spirit! When your Raspberry Pi boots KlastOS, there are no bulky layers hiding the machine from you. Within two seconds, **Mochi** hands you the keys to the screen, the keyboard, and even the real metal hardware pins on the board.

---

# Chapter 2: Meeting Mochi & KlastOS

### 2.1 What Happens When You Turn On Your Raspberry Pi?

![Mochi greeting you on the native KlastOS boot splash screen](../../assets/screenshots/boot_splash.png)

*Mochi greeting you on the native KlastOS boot splash screen*

The moment you plug power into your Raspberry Pi, a super-fast chain reaction takes place in less than two seconds:

1. **Waking Up the Brain:** Electricity reaches the ARM processor chip in the center of the green board. It immediately checks the microSD card and loads **KlastOS** (`kernel8.img` or `kernel.img`) straight into memory.
2. **Mochi Lights Up the Screen:** KlastOS talks to the graphics chip, switches on your monitor, and displays **Mochi's Midnight Boot Splash** while preparing your workspace.
3. **Assembling the Team of Actors:** Instead of running one giant tangled blob of code, KlastOS works like a friendly **team of specialists called Actors**.

Imagine a busy kitchen: if one chef tries to chop vegetables, bake bread, answer the phone, and wash plates all at the same time, one burnt pancake stops the whole restaurant! Instead, KlastOS hires dedicated **Actors**, each with its own **mailbox**:
* **`StorageActor`** — the librarian who reads and saves your `.ks` files on the SD card.
* **`CompositorActor` (`KlastWM`)** — the artist who neatly tiles windows side by side on your screen.
* **`ShellActor`** — your command desk (`klastos>`), listening to your keyboard.
* **`GpioActor`** — the safety guardian of the Raspberry Pi's metal pins.
* **`ArcadeActor`** — the game master behind the built-in retro arcade games (`games`).
* **`ScriptActor`** — the energetic runner launched whenever *you* run a **KlastScript** program!

> [!IMPORTANT]
> **🛟 Safety Net — You Can Never Freeze KlastOS!**
> Because KlastOS Actors talk politely through mailboxes and share turns cooperatively, even if you write a crazy loop that runs forever, **your Raspberry Pi will never lock up!** You can always press **`Ctrl+C`** to stop your running script cleanly and return straight to `klastos>`.

---

### 2.2 Exploring the Terminal & `KlastEdit`

![KlastOS tiling the Shell terminal, KlastEdit code editor, and documentation side by side](../../assets/screenshots/desktop_tiling.png)

*KlastOS tiling the Shell terminal, KlastEdit code editor, and documentation side by side*

The very first time your microSD card boots, **Mochi** greets you with a centered **Welcome & Quick-Start Guide** window showing your keyboard shortcuts, starter commands, and safe power-off instructions at a glance. Press **`Enter`**, **`Space`**, or **`Esc`** to close the card—KlastOS saves a tiny `/.welcomed` marker on the SD card so future boots jump straight to work, and you can summon the card back anytime by typing **`welcome`** (or **`guide`**)!

Once you are in the **Terminal** window, you will see a prompt that looks like this:

`klastos> `

That prompt is KlastOS saying: *"I'm listening! What would you like me to do?"* Try typing any of these handy starter commands and pressing **`Enter`**:

| Command | What it does |
| :--- | :--- |
| `welcome` *(or `guide`)* | Re-opens Mochi's **Welcome & Quick-Start Guide** cheat-sheet window anytime. |
| `help` | Lists all built-in KlastOS terminal commands. |
| `klastfetch` | Displays Mochi's badge alongside your Raspberry Pi's memory, uptime, and CPU info! |
| `ls` | Lists the files in your current folder (`ls /examples/en` shows the pre-installed English demo scripts!). |
| `edit hello.ks` | Opens `hello.ks` inside **`KlastEdit`**, your built-in code editor. |
| `run hello.ks` | Runs your KlastScript program! |
| `repl` | Opens an instant live KlastScript playground (`ks> `). Type `exit` to leave. |
| `games` | Lists the built-in arcade games (`snake`, `tetris`, `pong`, `batty`) and saved high scores! |
| `shutdown` | Safely saves all SD card data and tells you when it is safe to unplug your Raspberry Pi. |

> [!IMPORTANT]
> **🛟 Safety Net — Always Run `shutdown` Before Unplugging Power!**
> Your Raspberry Pi does not have a laptop battery inside, so yanking out the power cord while `StorageActor` is still writing to the microSD card is like snatching a notebook away mid-sentence! Whenever you finish coding for the day, type **`shutdown`** (or press **`Alt+Shift+Q`**) and wait one second for Mochi's confirmation screen: ***"SD card synced. It is now safe to unplug your Raspberry Pi."*** Then you can unplug the USB cable or switch off your power bank with 100% peace of mind!

---

### 2.3 Creating & Running Your First `.ks` File

#### Step-by-Step in `KlastEdit`

Every KlastScript program lives in a text file ending in **`.ks`** (short for **K**last**S**cript). Let's create one right now in **4 easy steps**:

1. **Open the Editor:** At `klastos>`, type:
```text
   edit hello.ks
```
   and press **`Enter`**. The `KlastEdit` window opens!
2. **Switch to Insert Mode (`i`):** `KlastEdit` has two modes so your hands never have to leave the keyboard:
   * **Normal Mode** *(for moving around and saving)* — active when you first open a file.
   * **Insert Mode** *(for typing code)* — press the **`i`** key, and watch the bottom bar change to `-- INSERT --`.  
   Now type your line of code:
```lua
   print("Hello from Mochi!")
```
3. **Save & Close (`Esc`, then `:wq`):**
   * Press **`Esc`** to switch back to `-- NORMAL --` mode.
   * Type **`:wq`** (which stands for **w**rite to SD card + **q**uit) and press **`Enter`**.
4. **Run Your Program:** Back at `klastos>`, type:
```text
   run hello.ks
```
   and press **`Enter`**. Congratulations—you just wrote, saved, and executed a real program on bare-metal hardware!

> [!IMPORTANT]
> **🛟 Safety Net — Stuck in `KlastEdit`? `Esc` Is Your Magic Parachute!**
> If `KlastEdit` isn't typing letters when you press keys, you are simply in `-- NORMAL --` mode—press **`i`** to start typing! And if you ever want to stop typing or cancel a command, press **`Esc`** to land safely back in `-- NORMAL --` mode. Made a mess you don't want to keep? Press `Esc`, type **`:q!`** + `Enter`, and `KlastEdit` closes without changing your saved file.

> [!TIP]
> **💡 Did You Know? — Instant Experiments with `repl`**
> Want to test a single line of KlastScript without creating a file? Type `repl` at `klastos>`. You'll see a `ks> ` prompt where KlastScript runs every line the instant you press `Enter` (try typing `print(2 + 2)`!). Type `exit` whenever you want to return to `klastos>`.

---

# Chapter 3: Navigating `KlastWM` & Understanding Files and Folders

Before we build bigger programs, let's take a five-minute tour of your **desk** (`KlastWM`, the window manager that arranges your screen) and your **filing cabinet** (the files and folders stored on your microSD card). Once you know these two secrets, moving around KlastOS feels like flying a spaceship!

### 3.1 Part A — How `KlastWM` Works (Tiling vs. Overlapping Windows)

If you have used **Windows** or **macOS** on a family laptop, or tapped apps on a **phone or tablet**, you already know two ways screens organize apps:
* **Laptops (Windows / macOS) use *overlapping* windows:** New windows pile right on top of old ones, like loose sheets of paper tossed onto a messy desk. You have to grab a mouse, hunt for title bars, and drag windows out of the way just to read your notes underneath!
* **Phones & Tablets show *one app* at a time:** You tap touch icons and swipe back and forth because the screen is small.

**`KlastWM`** (*Klast Window Manager*) works in a third, super-smart way called a **Tiling Window Manager**!

Think of a neat **Bento lunchbox** or ceramic tiles arranged on a table:
1. When **one** window is open (your `Shell` terminal), `KlastWM` gives it the **entire desk**.
2. Open a **second** window (like `edit hello.ks`), and `KlastWM` automatically splits the screen **side by side**—keeping your main **Master** window on the left (`56%` width) and placing the new window in the **Stack** column on the right (`44%` width)!
3. Open a **third** window (like `klast /manual/en/01_story_and_basics.md`), and the right column neatly divides into upper and lower tiles so you can read this book, edit your code, and run it in the terminal **all at the same time, with zero hidden windows!**

```text
+-------------------------------------------------------------------+
| [1:klast] []= TILING  1:shell  *2:KlastEdit  3:klast | Heap | Up  | <- Top Bar
+-------------------------------------+-----------------------------+
| [#1] shell - KlastOS Terminal       | *[#2] KlastEdit - hello.ks  |
|                                     | [ Save | Reload | Exec |.. ]|
| klastos> edit hello.ks              |   1 | print("Hi Mochi!")    |
| klastos> run hello.ks               |   2 |                       |
| Hi Mochi!                           +-----------------------------+
| klastos> _                          | [#3] klast - Manual Reader  |
|                                     | Chapter 3: KlastWM & Files  |
|        MASTER TILE (56%)            |      STACK TILES (44%)      |
+-------------------------------------+-----------------------------+
```

> [!TIP]
> **💡 Did You Know? — Why Space Centers & Pro Engineers Use Tiling Screens**
> Mission-control engineers, train dispatchers, and many software developers prefer tiling window managers because **nothing important can ever hide behind another pop-up**, and keeping both hands on the keyboard is up to three times faster than reaching back and forth for a mouse!

---

### 3.2 Your `KlastWM` Keyboard Cheat-Sheet & Status Bars

In `KlastWM`, the window currently listening to your keyboard has a **bright glowing border** and an asterisk **`*`** next to its tab in the **Top Status Bar**. Here is your complete keyboard pilot's card:

| Shortcut / Bar | What It Does |
| :--- | :--- |
| **`Alt+Tab`** *(or `Alt+j`/`k`)* | **Switch Focus:** Jumps the glowing focus border from one open window tile to the next *(Tip: `Ctrl+N` also switches focus over serial connections!)*. |
| **`Alt+z`** / **`Alt+1..9`** | **Zoom & Workspaces:** **`Alt+z`** swaps your active window into the big left Master tile, and **`Alt+1`..`Alt+9`** switches between 9 virtual desk spaces! |
| **`Alt+M`** | **Toggle Monocle Mode:** Zooms your active window to **full screen** (`[M] MONOCLE`), and presses **`Alt+M`** again to snap back to side-by-side tiles (`[]= TILING`) *(Tip: `Ctrl+T` works over serial too!)*. |
| **`Alt+Enter`** | **Open a New Terminal:** Opens a brand-new tiled `klastos>` terminal window right next to your active apps! |
| **`Alt+Q`** | **Close Active Window:** Cleanly closes the focused app window *(you can also press `q` in `klast` or `:q` in `KlastEdit`)*. |
| **`Alt+Shift+Q`** | **Safe Power-Off:** Saves all open SD card data and displays Mochi's safe-to-unplug screen (same as typing `shutdown`). |
| **Top Status Bar** | Shows your workspace (`1:klast`), current layout (`[]= TILING` or `[M] MONOCLE`), numbered window tabs (`*` = focused), plus live CPU, memory (`Heap`), and uptime on the right! |
| **`KlastEdit` Command Bar** | Inside `KlastEdit`, press **`Tab`** (in `-- NORMAL --` mode) to highlight the top **`[ Save | Reload | Exec | Close ]`** bar, choose an action with `Left` / `Right` arrows, and press **`Enter`**! |

> [!IMPORTANT]
> **🛟 Safety Net — "I Pressed `Alt+M` and My Other Windows Vanished!"**
> Take a deep breath—nothing was closed or deleted! Look at the top-left status bar: when it says **`[M] MONOCLE`**, `KlastWM` is holding a magnifying glass over *one* full-screen window while your other windows wait safely behind it (you can still see all their tab names in the top bar!). Press **`Alt+M`** again anytime to see every tile side by side.

---

### 3.3 Part B — Files, Folders & The File System Cabinet

Whenever you write an awesome KlastScript game and turn off your Raspberry Pi for dinner, how does your Pi still remember every single line tomorrow morning?

Thanks to three everyday heroes stored on your microSD card:

1. **A File — A Digital Notebook Page:**  
   Every program, story, or note you save is a **file**. A file's name usually has two parts separated by a dot (`.`):
   * The **name** you chose (`hello`, `dice`, `welcome`), plus
   * The **extension** after the dot, which tells KlastOS what *kind* of page lay inside:
     * **`.ks`** — a runnable **KlastScript** program (`hello.ks`, `dice.ks`)
     * **`.txt`** — a plain text note (`welcome.txt`)
     * **`.md`** — a formatted **Markdown** chapter or bookmark page (`bookmarks.md`)
2. **A Folder / Directory — A Labeled Cardboard Folder:**  
   If you kept 200 loose school worksheets in one big heap on the floor, finding Tuesday's math homework would take forever! A **folder** (programmers also call it a **directory**) is a labeled container that holds related files—and can even hold smaller sub-folders inside it!
3. **The File System — The Filing Cabinet:**  
   The **file system** is the master index on your microSD card (managed by `StorageActor`) that keeps track of every folder and file.

> [!TIP]
> **💡 Did You Know? — Your SD Card Speaks Universal FAT32!**
> KlastOS stores your files using a universal format called **FAT32**. That means if you shut down your Raspberry Pi and plug its microSD card into a Windows PC, Mac, or Linux laptop, all of your `.ks` scripts appear right there as normal files you can email to a friend or back up!

---

### 3.4 The Upside-Down File System Tree & Basic Commands

How do folders fit inside folders? Computer scientists picture the file system as an **upside-down tree**:
* At the very **top** sits the **Root**, written as a single forward slash: **`/`**.
* Growing downward from `/` are main **branches** (folders like `/examples/`, `/bookmarks/`, and `/manual/`).
* Hanging at the ends of branches are **leaves** (individual files like `hello.ks` or `welcome.txt`).

Look at how your KlastOS microSD card tree is organized (notice that `/examples/` holds two smaller folders: `en/` for English programs and `ro/` for Romanian ones):

```text
                        [ / ]  (Root of the SD Card)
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
                 dice.ks   zaruri.ks
```

When we write **`/examples/en/hello.ks`**, we call that a **path**—it is a step-by-step treasure map starting at the root `/`, entering the `examples` folder, stepping into its `en` subfolder, and picking up `hello.ks`!

Try these **5 essential file commands** at your `klastos>` prompt:

| Command | Example | What It Does |
| :--- | :--- | :--- |
| **`ls`** *(list)* | `ls` or `ls /examples/en` | Shows all files and folders inside a directory. |
| **`mkdir`** *(make directory)* | `mkdir /my_games` | Builds a brand-new empty folder! |
| **`cat`** *(display)* | `cat /welcome.txt` | Prints the text inside a file right onto the terminal. |
| **`cp`** *(copy)* | `cp hello.ks backup.ks` | Makes an exact duplicate copy of a file. |
| **`rm`** *(remove)* | `rm backup.ks` | Deletes a file you no longer need. |

*(Bonus explorer commands: `pwd` prints which folder you are currently standing in, `cd /examples/en` walks into a folder, `cd /` returns to the root, and `mv old.ks new.ks` renames or moves a file!)*

> [!TIP]
> **💡 Did You Know? — Why Is the Top Called the "Root"?**
> Real trees grow upward from roots in the soil, yet on paper it is much easier to draw a family tree or folder diagram **from top to bottom** as you write down the page! Early computer pioneers drew the starting point `/` at the top of the blackboard and kept calling it the **root** anyway.

> [!IMPORTANT]
> **🛟 Safety Net — Make a Backup Copy with `cp` Before Using `rm`!**
> Terminal `rm` does not have a "Trash / Recycle Bin"—when you run `rm test.ks`, that file is erased right away! Whenever you are about to try a wild new experiment on your favorite game, run **`cp my_game.ks my_game_safe.ks`** first so you always have a spare copy. *(And rest easy: KlastOS itself boots from protected kernel files, so experimenting with your `.ks` scripts can never break your Raspberry Pi!)*

---

# Chapter 4: Talking to the Computer (`print`, `input`, and `dialog_msg`)

### Lesson 4.1: Your First Program (`print` and `--` Comments)

Since the 1970s, programmers learning a brand-new language have started with a cheerful tradition: teaching the computer to say **"Hello, World!"**.

Let's look closely at every piece of our first program:
* **`print(...)`** is a built-in command (programmers call it a **function**) that displays whatever you hand it onto the screen.
* **`( )` Parentheses** act like a tray holding the message we give to `print`.
* **`" "` Quotation marks** wrap around exact text. Without quotes, KlastScript would think `Hello` is the name of a secret command or variable! Everything inside `" "` is printed character-for-character.
* **`--` Two dashes** start a **comment**. Comments are friendly notes for *humans* reading the code—KlastScript skips right over anything after `--` to the end of that line.

You can write as many `print` lines as you like; KlastScript runs them **from top to bottom, one line at a time**—just like reading a storybook!

```lua
-- Lesson 4.1: Making Mochi talk!
-- Save as hello_mochi.ks and run with: run hello_mochi.ks

print("Hello, World!")
print("")
print("  =^.^=   < Meow! Welcome to KlastScript! >")
print(" ( o.o )  < Let's invent something awesome today! >")
print("  > ^ <")
```

---

### Lesson 4.2: Memory Boxes — Variables & Data Types

![Mochi's Memory Boxes: each variable has a label on the outside and holds a value on the inside](../../assets/manual/ch3_memory_boxes.jpg)

*Mochi's Memory Boxes: each variable has a label on the outside and holds a value on the inside*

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

```lua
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
```

> [!IMPORTANT]
> **🛟 Safety Net — `"11"` vs `11`: Spot the Difference!**
> `"11" + "1"` glues two texts together into `"111"`, whereas `11 + 1` adds two numbers to get `12`! Keep numbers out of quotation marks whenever you want to do math with them—and wrap numbers in `str(...)` whenever you glue them onto a sentence.

---

### Lesson 4.3: Programs That Listen Back (`input`, `input_num`, `dialog_ask` & `dialog_msg`)

#### Part A: Asking Questions in the Console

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
   `input_num` automatically converts what you typed into a real `Int` number so you can immediately multiply or add it!

> [!IMPORTANT]
> **🛟 Safety Net — What If Someone Types `"pizza"` Instead of a Number?**
> Try it! When `input_num` asks for a number and someone playfully types `"pizza"`, **your program will not crash!** KlastScript catches the mistake automatically and politely re-prompts until the player enters a valid whole number.

```lua
-- Console Conversation Demo
-- Save as time_travel.ks and run with: run time_travel.ks

let explorer = input("What is your name? ")
let age = input_num("How old are you? ")

let in_ten_years = age + 10
print("Awesome to meet you, " + explorer + "!")
print("In 10 years, you will be " + str(in_ten_years) + " years old!")
```

#### Part B: Pop-Up TUI Dialog Boxes!

Want your program to look like a real retro desktop utility or adventure game, complete with crisp framed windows right inside your terminal?

KlastScript has built-in **TUI (Text User Interface) Dialog Boxes**:
* **`dialog_ask(title, question)`** — pops up a framed input box with a title bar, lets the user type an answer and press **`Enter`**, and returns their `String`.
* **`dialog_msg(title, message)`** — pops up a framed message card that automatically wraps long sentences and shows an **`[ OK ]`** button (press **`Enter`** or **`Space`** to continue).

Look at how they render live inside KlastOS:

![`dialog_ask` waiting for keyboard input inside a framed TUI box](../../assets/screenshots/tui_dialog_ask.png)

*`dialog_ask` waiting for keyboard input inside a framed TUI box*

![`dialog_msg` displaying a framed greeting card with an `[ OK ]` button](../../assets/screenshots/tui_dialog_msg.png)

*`dialog_msg` displaying a framed greeting card with an `[ OK ]` button*

```lua
-- Try this right now! A similar script is pre-loaded at /examples/en/greet.ks

-- 1. Ask for the player's name in a framed window
let name = dialog_ask("Welcome!", "What is your name?")

-- 2. Ask for their favorite invention
let dream = dialog_ask("Inventor Card", "What would you love to build, " + name + "?")

-- 3. Show a celebratory pop-up card!
let card = "Hello, " + name + "! Mochi cannot wait to help you build: " + dream + "!"
dialog_msg("Official KlastOS Explorer", card)

print("Explorer badge printed for: " + name)
```

---

## Mochi's Workshop Challenges

#### Ready to Invent on Your Own?
Reading code is great, **writing your own code** is where the real magic happens! Open `KlastEdit` (`edit challenge1.ks`, `edit challenge2.ks`, `edit challenge3.ks`) and try these three mini-missions. Try solving each one before peeking at its hint!

---

### Challenge 1: Mochi's Space Passport

**Mission:**
Create a script called `passport.ks` that stores four variables using `let`:
1. `captain` (a `String` with your name)
2. `planet` (a `String`, e.g., `"Mars"` or `"Kepler-22b"`)
3. `missions` (an `Int` number of space missions completed)
4. `hyperdrive_ready` (a `Bool` set to `true`)

Print a neat multi-line Space Passport in the terminal using `print(...)` and `str(...)`!

#### Hint for Challenge 1

```lua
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
```

---

### Challenge 2: Your Age in Earth Days & Dog Years

**Mission:**
Write a script `dog_years.ks` that:
1. Asks for your name with `input(...)`.
2. Asks for your age with `input_num(...)`.
3. Calculates two new variables:
   * `days_on_earth` (`age * 365`)
   * `dog_years` (`age * 7`)
4. Prints a friendly summary telling you approximately how many days you've orbited the Sun and how old you would be as a dog!

#### Hint for Challenge 2

```lua
let person = input("Your name: ")
let age = input_num("Your age: ")

let days_on_earth = age * 365
let dog_years = age * 7

print("Wow, " + person + "! You have lived around " + str(days_on_earth) + " days!")
print("In dog years, that is " + str(dog_years) + " years old! Woof!")
```

---

### Challenge 3: The Silly Story Generator!

**Mission:**
Use **`dialog_ask`** three times to ask a friend (without telling them the plot first!) for:
1. A funny animal (e.g., `"penguin"`)
2. A delicious snack (e.g., `"blueberry pancakes"`)
3. A crazy vehicle (e.g., `"flying skateboard"`)

Glue all three answers into one hilarious surprise story and pop it up on screen inside a framed **`dialog_msg`** window!

#### Hint for Challenge 3

```lua
let animal = dialog_ask("Question 1 / 3", "Name a funny animal:")
let snack = dialog_ask("Question 2 / 3", "Name a tasty snack:")
let vehicle = dialog_ask("Question 3 / 3", "Name a cool vehicle:")

let story = "Yesterday, Mochi saw a " + animal + " riding a " + vehicle + " while eating " + snack + "!"
dialog_msg("Silly Story!", story)
```

---

### Ready for Part 2?
Awesome job finishing **Part 1**! You now know what algorithms are, met the pioneers who shaped computing, mastered `KlastWM` tiles and the SD card file tree, and built interactive programs using variables, console input, and TUI dialog boxes.

In [**Part 2**](02_logic_functions_lists.md), Mochi will show you how to teach your programs to **make decisions** (`if / then / else`), **repeat actions** (`for` & `while` loops), build **reusable Lego-block functions** (`func`), and organize **lists** (`[...]`) to create a complete Riddle Quiz game!
