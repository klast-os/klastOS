# Discovering Programming with KlastScript & Mochi

**Part 2: Decisions, Loops, Functions & Lists**

---

### Welcome Back to Mochi's Workshop!

In [**Part 1**](01_story_and_basics.md), you learned how humans taught machines to follow algorithms, explored **KlastOS**, navigated **`KlastWM`** tiles and the SD card file tree, stored values inside **variable boxes** (`let`), and made programs talk and listen using `print`, `input`, and framed TUI dialogs!

So far, though, our scripts always ran straight down from the first line to the last—like a train on a single track with no switches.

In **Part 2**, you will unlock the **four superpowers** behind every real game, robot, and app:
1. **Decisions (`if / then / else`)** — letting your program choose different paths!
2. **Loops (`while` and `for`)** — repeating actions thousands of times without ever getting tired!
3. **Functions (`func`)** — building your own reusable Lego-block commands!
4. **Lists (`[...]`)** — packing whole backpacks of items, inventory gear, and quiz riddles!

# Chapter 5: Making Decisions (`if / then / else`)

### Lesson 5.1: Branching Paths & Comparison Operators

Every morning you make decisions automatically:
* **If** it is raining outside, **then** grab your raincoat.
* **Else if** it is chilly, **then** put on a hoodie.
* **Else**, wear a t-shirt!

In KlastScript, we teach the computer to make choices using the exact same English words: **`if`**, **`then`**, **`elseif`** *(or `else if`)*, **`else`**, and **`end`**.

How does `if` decide which branch to take? By testing a **condition**—a question whose answer is either `true` *(yes!)* or `false` *(nope!)*. To ask questions about numbers or text, we use **comparison operators**:

| Operator | Meaning | Example (`true`!) |
| :---: | :--- | :--- |
| `==` | Is equal to? | `score == 100` |
| `!=` | Is **not** equal to? | `password != "1234"` |
| `<` | Is smaller than? | `temperature < 0` |
| `>` | Is greater than? | `coins > 50` |
| `<=` | Is smaller than or equal to? | `age <= 14` |
| `>=` | Is greater than or equal to? | `level >= 5` |

> [!IMPORTANT]
> **🛟 Safety Net — `=` vs `==` (Mochi's #1 Bug Catcher!)**
> One single equals sign (`let score = 10`) **puts** `10` into the `score` box. Two equals signs (`if score == 10 then`) **asks** whether `score` equals `10` without changing the box! Whenever you write an `if` condition, double-check that you used `==`.

```lua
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
```

---

### Lesson 5.2: Combining Conditions (`and`, `or`, `not`)

What if a rollercoaster ride has **two** safety rules at the same time—you must be at least `130` cm tall **AND** hold a valid ticket?

KlastScript gives you three clean **logical operators** to connect conditions together:

* **`and`** — **Both** sides must be `true`. If even one side is `false`, the whole expression becomes `false`.
  * *Example:* `height >= 130 and has_ticket == true`
* **`or`** — **At least one** side must be `true`. It only becomes `false` when *both* sides are `false`.
  * *Example:* `day == "Saturday" or day == "Sunday"`
* **`not`** — **Flips** a boolean upside down! `not true` becomes `false`, and `not false` becomes `true`.
  * *Example:* `if not door_locked then`

> [!TIP]
> **💡 Did You Know? — Who Invented Boolean Logic?**
> In 1847, self-taught mathematician **George Boole** discovered that human yes/no reasoning (`AND`, `OR`, `NOT`) obeys neat algebra rules just like arithmetic! Nearly a century later, engineer Claude Shannon proved that electric switches (`ON = true`, `OFF = false`) could run Boole's logic at the speed of light—giving birth to every digital chip on Earth, and the word **`Bool`**!

```lua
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
```

---

### Lesson 5.3: Mini-Adventure — "The Fork in the Forest" (`dialog_choice`)

![`dialog_choice` rendering an interactive menu inside KlastOS (navigate with Up/Down arrows or number keys, confirm with Enter)](../../assets/screenshots/tui_dialog_choice.png)

*`dialog_choice` rendering an interactive menu inside KlastOS (navigate with Up/Down arrows or number keys, confirm with Enter)*

#### How `dialog_choice` Works

Now let's combine `if / elseif / else` with KlastScript's coolest TUI adventure tool:

`dialog_choice(title, question, options_list)`

* You give it a window **title**, a **question**, and a **list of menu choices** inside square brackets `[...]`.
* KlastOS draws an interactive menu box where the player moves the highlight bar with the **`Up` / `Down`** arrow keys (or presses `1`, `2`, `3`...) and hits **`Enter`**.
* **What does it give back?** An integer (`Int`) telling you which option was picked, **counting from `0`**:
  * First option → **`0`**
  * Second option → **`1`**
  * Third option → **`2`**

Let's use `dialog_choice` to build **"The Fork in the Forest"**—a two-stage interactive story where your decisions change the ending!

```lua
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
```

---

# Chapter 6: The Power of Repetition (`while` and `for` loops)

### Lesson 6.1: Why Computers Never Get Bored & Counting with `for`

Imagine if someone asked you to calculate the `17` times table up to `17 × 50` on paper. Around line 12, your hand would get tired and your mind would wander!

Computers **love** repetition. A block of code that repeats over and over is called a **loop** (*because execution circles back up to the top of the block!*). KlastScript has two kinds of loops, each designed for a different job:

1. **`for` loops** — when you know **ahead of time** how many steps to count through.
2. **`while` loops** — when you want to keep going **as long as** a condition stays `true` (even if you don't know whether it will take 2 tries or 20 tries!).

##### Counting Ranges in a `for` Loop (`..` vs `..=`)
Look at how readable a `for` loop is in KlastScript:
* **`for i in 1..=10 do ... end`** *(with `=`)* counts **inclusively** from `1` all the way up to **and including `10`** (`1, 2, 3, ..., 10`).
* **`for i in 0..5 do ... end`** *(without `=`)* counts from `0` up to **`4`**, stopping right **before** `5` (`0, 1, 2, 3, 4` — five steps total!). You'll see in **Chapter 8** why `0..len(list)` is a superpower for lists!

```lua
-- Lesson 6.1: Instant Multiplication Table Generator!
-- Save as times_table.ks and run with: run times_table.ks

let n = input_num("Pick any number for its times table: ")

print("=== Times Table for " + str(n) + " ===")
for step in 1..=10 do
    let product = n * step
    print("  " + str(n) + " x " + str(step) + " = " + str(product))
end
print("Done in a flash!")
```

---

### Lesson 6.2: Repeating with `while` & Random Numbers (`rand_int`)

How does a **`while`** loop work?

```lua
while battery < 100 do
    battery = battery + 25
end
```

Before every turn, KlastScript checks the condition between `while` and `do`:
1. If the condition is **`true`**, it runs all the lines inside `do ... end`, then jumps right back up to test the condition again!
2. As soon as the condition becomes **`false`**, the loop finishes and KlastScript continues past `end`.

> [!IMPORTANT]
> **🛟 Safety Net — What If My `while` Loop Never Stops?**
> Every programmer eventually forgets to update a loop variable and creates an **infinite loop** (`while battery < 100 do` without adding anything to `battery`!). On KlastOS, that is 100% safe: because `ScriptActor` pauses politely every 256 steps, **press `Ctrl+C` anytime** to stop your script right away! You can also exit any loop early from inside your code using the **`break`** keyword.

##### Adding Surprise with `rand_int(min, max)`
Games aren't very exciting if the secret treasure is in room `42` every single time! Calling **`rand_int(1, 100)`** asks KlastScript to pick a fresh random whole number anywhere from `1` to `100` (inclusive).

---

### Lesson 6.3: Classic Game — "Guess the Secret Number"

#### How Our Game Works
Let's build one of the most famous beginner games in computing history (pre-loaded on your KlastOS SD card at `/examples/en/guess_number.ks`!):
1. Mochi secretly picks `let secret = rand_int(1, 100)`.
2. We track `let tries = 0` and `let guessed = false`.
3. **`while not guessed do`**:
   * Ask the player for a number with `input_num(...)` and add `1` to `tries`.
   * Use `if / elseif / else` to tell them **"Too low!"**, **"Too high!"**, or set `guessed = true` when they nail it!

```lua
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
```

> [!TIP]
> **💡 Did You Know? — Secret Pro Strategy: Binary Search!**
> Can you guarantee winning this `1..100` game in **at most 7 tries** every single time? Always guess the **exact middle** of the remaining range! Start with `50` (cutting 100 possibilities down to 50!), then `25` or `75` (down to 25!), then `12` or `37`... Because $2^7 = 128 > 100$, halving the search space finds *any* number in 7 steps or fewer. Computer scientists call this algorithm **Binary Search**!

---

# Chapter 7: Building Your Own Lego Blocks — Functions & Parameters (`func`)

![Mochi's Function Mini-Machine: drop parameter `20` into the `in` hopper, gears spin inside `func`, and result `68` pops out of the `return` chute!](../../assets/manual/ch6_function_machine.jpg)

*Mochi's Function Mini-Machine: drop parameter `20` into the `in` hopper, gears spin inside `func`, and result `68` pops out of the `return` chute!*

### Lesson 7.1: Reusable Mini-Machines (`func`, Parameters, and `return`)

Imagine building a huge Lego spaceship with four identical rocket boosters. Would you rather design every single booster from scratch in one giant pile, or snap together **one** neat booster module and attach four copies of it?

In programming, **functions** are your custom Lego modules—reusable mini-machines that you build once and use as many times as you want!

Look at Mochi's wooden `func` machine in the illustration above—every function has three simple parts:

1. **The Name (`func celsius_to_fahrenheit`)** — the nameplate on the front of the machine telling everyone what job it performs.
2. **Parameters (`(c)`)** — the input funnel (`in`) on top! Parameters are special variable boxes waiting to receive whatever ingredients you drop in when you use the function. *(A function can take 0, 1, 2, or many parameters separated by commas!)*
3. **The Result (`return ...`)** — the output chute on the right! As soon as KlastScript hits `return`, the machine hands that finished value straight back to the line of code that called it.

> [!IMPORTANT]
> **🛟 Safety Net — "I Wrote `func ... end`, Ran My File, and Nothing Happened!"**
> Writing `func greet() ... end` only **builds the blueprint** of your mini-machine! To actually switch the machine on, remember to **call** it by name with parentheses **`greet()`** on a line underneath.

---

### Lesson 7.2: Temperature Converter, Dice Duel & Modular Programs

#### Three Step-by-Step Function Recipes

Let's build three awesome mini-machines and see how cleanly they snap together:

1. **`celsius_to_fahrenheit(c)`** — Converts Celsius degrees (`°C`) into Fahrenheit (`°F`, used in American weather reports!) using the formula $(c \times 9) / 5 + 32$. Drop in `20`, and out comes `68`—just like Mochi's Lego blocks!
2. **`roll_dice(sides)`** — A universal tabletop dice roller! Pass `6` for a classic board-game die, `20` for an adventure quest die, or `100` for a percentage roll.
3. **Modularizing a Program** — Watch how a `play_round(player_name)` function can call `roll_pair()` twice, compare the totals, and keep our main program crystal-clear and tiny!

> [!TIP]
> **💡 Did You Know? — The "DRY" Rule ("Don't Repeat Yourself")**
> Professional programmers have a famous motto: **DRY** (*Don't Repeat Yourself*). Whenever you catch yourself copying and pasting the same 6 lines of code in three places, wrap those lines inside a `func`! If you ever improve the formula later, you only fix it in **one** spot instead of three.

```lua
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
```

```lua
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
```

---

# Chapter 8: Backpacks Full of Data — Lists / Vectors (`[...]`)

![A KlastScript List is a row of numbered lockers starting at index `[0]`: `items[0]` holds the compass, `items[1]` holds the flashlight, and `items[2]` holds the map!](../../assets/manual/ch7_list_lockers.jpg)

*A KlastScript List is a row of numbered lockers starting at index `[0]`: `items[0]` holds the compass, `items[1]` holds the flashlight, and `items[2]` holds the map!*

### Lesson 8.1: Numbered Lockers Starting at `0`

Suppose you are packing an explorer's backpack for a mountain hike, or storing 20 quiz questions for a game. Creating separate variables `item1`, `item2`, `item3`, ..., `item20` would get messy fast—and you couldn't loop through them!

Instead, KlastScript lets you store an ordered row of values inside a **List** (also called a **Vector** or **Array** in computer science) using square brackets **`[ ]`** and commas:

```lua
let items = ["compass", "flashlight", "map"]
```

Look at Mochi's three wooden lockers in the illustration above:
* Each locker has an **index number** on the front: **`[0]`**, **`[1]`**, **`[2]`**.
* **Wait—why does counting start at `0` instead of `1`?!**  
  Think of the index as **"how many steps to walk from the very first locker"**:
  * **`items[0]`** → 0 steps from the start → `"compass"`
  * **`items[1]`** → 1 step from the start → `"flashlight"`
  * **`items[2]`** → 2 steps from the start → `"map"`

Because we start at `0`, a list with **`3`** items always has valid locker numbers **`0`, `1`, and `2`** (the last locker is always `len(items) - 1`!).

> [!TIP]
> **💡 Did You Know? — Almost Every Language on Earth Counts from `0`!**
> Inside your Raspberry Pi's RAM chips, a list sits in a row of neighboring memory cells. The computer finds any locker instantly using `start_address + index`—so locker `0` needs zero offset! That's why C, Python, Rust, JavaScript, and KlastScript all start lists at `[0]`.

> [!IMPORTANT]
> **🛟 Safety Net — Avoiding the "Off-by-One" Locker Trap!**
> If `items` has `3` elements (`[0]`, `[1]`, `[2]`), asking for `items[3]` reaches one step past the end of the lockers! Whenever you loop by index, write **`for i in 0..len(items) do`** (using `..` without `=`): KlastScript automatically counts `0, 1, 2` and stops safely right before `3`!

---

### Lesson 8.2: Measuring (`len`), Adding (`push`), and Looping Through Lists

#### Essential List Operations

Here is everything you can do with a KlastScript list:

* **Count how many lockers exist:** `len(items)` returns `3`.
* **Swap what's inside one locker:** `items[1] = "solar flashlight"` replaces `"flashlight"` at index `1`.
* **Pack a new item at the end:**  
  `items = push(items, "water bottle")` *(or glue two lists with `+`: `items = items + ["honey biscuits"]`!)*.
* **Loop through a list in two ways:**
  1. **Direct loop (`for item in items do`)** — visits every value in order from first to last.
  2. **Index loop (`for i in 0..len(items) do`)** — counts `i = 0, 1, 2...` up to `len(items) - 1`. Having the locker number `i` is pure gold whenever you want to print numbered lines **or look up matching items across two parallel lists**!

```lua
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
```

---

# Part 2 Capstone Project: The Riddle Game (`riddles.ks`)!

#### Designing Our Game Like Real Engineers!

It's time to combine **every single skill from Part 2**—`if / elseif / else`, `or`, `for` loops, custom `func` blocks, lists `[...]`, and `dialog_ask` / `dialog_msg` TUI windows—into a complete, polished game called **`riddles.ks`** (*Mochi's Riddle Quiz*)!

Before typing code, let's sketch our plan:
1. **Parallel Lists (`questions`, `answers_low`, `answers_cap`):**  
   Locker `[0]` of `questions` holds Riddle #1, and locker `[0]` of `answers_low` holds the exact answer to Riddle #1! As long as both lists stay in the same order, `questions[i]` and `answers_low[i]` always belong together.
2. **Two Helper Functions (`func`):**
   * `check_answer(user_ans, low, cap)` — returns `true` if the player typed the answer with either a lowercase or capital first letter (using `or`!).
   * `compute_rank(score, total)` — turns the final score into a fun title (*Grand Riddle Master*, *Mochi's Clever Detective*, *Curious Explorer*).
3. **The Quiz Loop (`for i in 0..total do`):**  
   Pops up each riddle inside `dialog_ask`, checks the answer, adds `1` to `score` when right, and celebrates at the end with a framed **`dialog_msg`** trophy card!

*(Tip: This exact game is pre-loaded on KlastOS, so you can play it right away with `run /examples/en/riddles.ks`, or copy it with `cp /examples/en/riddles.ks riddles.ks` and invent your own riddles with `edit riddles.ks`!)*

```lua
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
```

---

## Mochi's Part 2 Bonus Challenges

#### Level Up Your Projects!
Want to stretch your new superpowers? Pick one (or all three!) of Mochi's workshop upgrades below and build it in `KlastEdit`:

### Challenge 1: Rock, Paper, Scissors vs. Mochi!

**Mission:**
Store `let moves = ["Rock", "Paper", "Scissors"]`. Let the player pick their move with `dialog_choice(...)` (which returns `0`, `1`, or `2`), let Mochi pick randomly with `let mochi = rand_int(0, 2)`, and write a function `judge(p, m)` using `if / elseif / else` and `and / or` to crown the winner!

#### Hint for Challenge 1

```lua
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
```

---

### Challenge 2: Champion Score Finder (`find_max`)

**Mission:**
Write a function `find_max(scores)` that receives a non-empty list of numbers (like `[42, 89, 17, 95, 63]`), starts with `let best = scores[0]`, loops through every number in `scores`, updates `best` whenever it spots a bigger number, and `return`s the highest score!

#### Hint for Challenge 2

```lua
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
```

---

### Challenge 3: Upgrade Your Riddle Quiz with a Second-Chance Hint!

**Mission:**
Add a parallel `let hints = [...]` list to your riddle game! When a player misses a riddle on their first try, show `hints[i]` inside a `dialog_msg` box and give them **one second chance** with `dialog_ask` to earn the point!

#### Hint for Challenge 3

```lua
-- Inside your 'else' branch when the first guess didn't match:
dialog_msg("Hint", hints[i])
let second_try = dialog_ask(header + " (2nd Chance)", questions[i])
if check_answer(second_try, answers_low[i], answers_cap[i]) then
    score = score + 1
    dialog_msg("Saved!", "Awesome recovery on your second try!")
end
```

---

### Ready for Part 3?
Incredible work! You can now write structured programs with branching logic, `while` and `for` loops, modular `func` blocks, and dynamic lists—the core toolkit of every programmer on Earth!

In [**Part 3**](03_math_and_geometry.md), Mochi opens the **Visual Mathematics, Plane Geometry & Randomness Lab** (`geo_*` & `rand_int`): plotting Cartesian `(X, Y)` treasure maps, measuring triangles, rectangles, and concentric circles, building a night-sky constellation map, a bouncing-ball animation, and an interactive **1-Die & 2-Dice Probability Explorer**, plus a **Quick Reference Cheat Sheet**!
