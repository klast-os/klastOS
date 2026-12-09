# Discovering Programming with KlastScript & Mochi

**Part 3: Visual Mathematics, Plane Geometry & Randomness Lab**

---

### When Numbers Turn into Pictures!

Have you ever sat in math class looking at formulas like $a^2 + b^2 = c^2$ or $P = 2 \times (L + l)$ on a blackboard and wished you could **see them come alive**?

Here is a wonderful secret: **every video game world, animated movie, star chart, board-game dice engine, and architectural blueprint is built out of mathematics!** When you know how to code, coordinates `(x, y)` and random numbers stop being dry exercises on homework paper—they become glowing stars, triangles, radar rings, bouncing animations, and probability experiments that *you* command.

In **Part 3**, Mochi opens the doors to KlastScript's built-in **`geo_*` Geometry & Randomness Lab**, followed by a handy **Quick Reference Cheat Sheet** you can keep beside your keyboard whenever you invent new programs!

# Chapter 9: The Coordinate Plane — Treasure Hunting with `(X, Y)`

![Mochi's Treasure-Map Coordinate Grid: start at the Origin `(0, 0)`, walk horizontally along `X`, then walk vertically along `Y`!](../../assets/manual/ch8_treasure_axes.jpg)

*Mochi's Treasure-Map Coordinate Grid: start at the Origin `(0, 0)`, walk horizontally along `X`, then walk vertically along `Y`!*

### Lesson 9.1: Descartes' Fly & Treasure-Map Coordinates

Almost 400 years ago, French mathematician **René Descartes** was resting in bed watching a small fly land on different tiles of his bedroom ceiling. He wondered: *How could I tell a friend the exact spot where that fly landed using only numbers?*

Suddenly, he had a brilliant idea! If you pick one starting point called the **Origin `(0, 0)`** and draw two perpendicular rulers through it, you can describe **any point on a flat surface with a pair of numbers `(x, y)`**:

1. **`x` (Horizontal / Left–Right):** How many steps to walk sideways from `0`.
   * **Positive `+x`** walks **Right** (East).
   * **Negative `-x`** walks **Left** (West).
2. **`y` (Vertical / Up–Down):** How many steps to climb up or down from `0`.
   * **Positive `+y`** climbs **Up** (North).
   * **Negative `-y`** goes **Down** (South).

In honor of René Descartes, mathematicians all over the world call this grid the **Cartesian Coordinate Plane**!

> [!TIP]
> **💡 Did You Know? — Mochi's Hallway-Then-Elevator Rule!**
> Always read `(x, y)` in alphabetical order: **walk down the hallway (`X`) first, then ride the elevator (`Y`) up or down!** Mixing up `(30, 10)` with `(10, 30)` lands you in two completely different rooms.

---

### Lesson 9.2: High-Resolution Braille Canvas, `geo_axes`, and `geo_point`

#### How KlastOS Draws Crisp Geometry in the Terminal

Wait—how can a text terminal draw smooth diagonal lines and round circles?!

KlastOS uses a clever engineering trick: every single character box on your screen (`8 × 16` pixels) can display a **Unicode Braille pattern** made of **`2 × 4` tiny dots** (`8` independent sub-pixels per character!). So when you create a **`108 × 64`** canvas, it fits neatly inside `54` columns by `16` rows of text while giving your drawings **6,912 sharp, square sub-pixels**!

*(Bonus: If you also call `canvas_open("My Drawing")`, KlastOS's `KlastWM` window manager opens a graphical pixel-mode geometry window right beside your terminal!)*

Here are the **4 core commands** to set up your treasure map:
1. **`canvas_create(width, height)`** — prepares a clean drawing sheet (e.g., `canvas_create(108, 64)`).
2. **`geo_axes(origin_x, origin_y, step)`** — places `(0, 0)` at `(origin_x, origin_y)` (for a `108 × 64` canvas, `(54, 32)` puts `(0, 0)` dead-center!), draws the `X` and `Y` axes with tick marks every `step` units, and activates school-math coordinates (`+X` right, `+Y` up!).
3. **`geo_point(x, y, label)`** — plots a bold point at `(x, y)` and writes its name (`"A"`, `"B"`, `"C"`).
4. **`canvas_show()`** — prints the framed canvas onto your screen!

> [!IMPORTANT]
> **🛟 Safety Net — "I Plotted My Points, Ran the Script, and Saw No Picture!"**
> Drawing commands like `geo_point` and `geo_line` sketch onto an invisible canvas backstage first. Always call **`canvas_show()`** at the end to unveil your finished drawing on screen! Also check that your `(x, y)` numbers fit inside your canvas (`-50..+50` horizontally and `-30..+30` vertically on a centered `108 × 64` sheet); points drawn off the edge are clipped safely without crashing.

```lua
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
```

---

# Chapter 10: Drawing & Measuring Plane Shapes

![Plane Geometry on Mochi's Workbench: triangles, rectangles, and concentric circles](../../assets/manual/ch9_shapes_compass.jpg)

*Plane Geometry on Mochi's Workbench: triangles, rectangles, and concentric circles*

### Lesson 10.1: Segments & Triangles (`geo_line`, `geo_triangle`, `geo_distance`, `geo_triangle_area`)

Once you can plot points, you can build every polygon in geometry!

##### Line Segments & Pythagoras' Distance
* **`geo_line(x1, y1, x2, y2)`** connects two points with a razor-sharp straight segment.
* **`geo_distance(x1, y1, x2, y2)`** measures the exact rounded length between two points using the **Pythagorean Theorem**:
  $$d = \sqrt{(x_2 - x_1)^2 + (y_2 - y_1)^2}$$

> [!TIP]
> **💡 Did You Know? — Drawing Slanted Lines Without Fractions!**
> In 1962, computer engineer **Jack Bresenham** invented a lightning-fast line-drawing algorithm that decides which pixel to light up next using *only* whole-number addition and subtraction—zero slow decimal division! KlastOS uses Bresenham's exact algorithm inside `geo_line` and `geo_triangle` today.

##### Exploring Famous Triangles with `geo_triangle`
Calling **`geo_triangle(ax, ay, bx, by, cx, cy)`** connects vertices `A`, `B`, and `C` into $\triangle ABC$:
* **Perimeter:** Add the three side lengths (`ab + bc + ca`)—imagine walking all the way around the outer fence of the triangle!
* **Area:** Call **`geo_triangle_area(ax, ay, bx, by, cx, cy)`** to count how many $1 \times 1$ unit squares fit inside $\triangle ABC$!

Try testing two famous triangles from school geometry:
1. **The `30-40-50` Right Triangle** (`A(0, 0)`, `B(40, 0)`, `C(0, 30)`): A $90^\circ$ corner sits at `A`. Notice how $30^2 + 40^2 = 900 + 1600 = 2500 = 50^2$, so `geo_distance(40, 0, 0, 30)` returns **`50`**, Perimeter $= 120$, and Area $= \frac{40 \times 30}{2} = \mathbf{600}$!
2. **A Symmetric Near-Equilateral Triangle** (`A(-20, -15)`, `B(20, -15)`, `C(0, 20)`): All three sides measure **`40`** units in `geo_distance`!

![`/examples/en/geometry.ks` rendering $\triangle ABC$ on both the `108×64` Braille TUI canvas (left) and the `KlastWM` vector window (right)](../../assets/screenshots/geo_braille_and_pixel_window.png)

*`/examples/en/geometry.ks` rendering $\triangle ABC$ on both the `108×64` Braille TUI canvas (left) and the `KlastWM` vector window (right)*

![Side lengths $|AB|, |BC|, |CA|$, Perimeter, and Area summarized automatically inside a `dialog_msg` card](../../assets/screenshots/geo_dialog_and_window.png)

*Side lengths $|AB|, |BC|, |CA|$, Perimeter, and Area summarized automatically inside a `dialog_msg` card*

```lua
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
```

---

### Lesson 10.2: Squares, Rectangles, Circles & Loop Patterns (`geo_rect`, `geo_circle`)

Let's add rectangles, squares, and circles to our artist's toolbox:

* **`geo_rect(x, y, width, height)`** — draws a rectangle starting at corner `(x, y)` that stretches `width` units across and `height` units tall.
  * When `width == height` (for example, `geo_rect(-16, -16, 32, 32)`), you get a crisp **Square** centered right around `(0, 0)`!
  * **`geo_rect_perim(width, height)`** computes $2 \times (\text{width} + \text{height})$.
  * **`geo_rect_area(width, height)`** computes $\text{width} \times \text{height}$.
* **`geo_circle(cx, cy, radius)`** — draws a smooth circle centered at `(cx, cy)` where every point on the rim sits `radius` units away from the center!

> [!IMPORTANT]
> **🛟 Safety Net — Centering a Square Around `(0, 0)`!**
> Notice that `geo_circle(0, 0, 25)` measures from its **center** `(0, 0)`, whereas `geo_rect(x, y, w, h)` starts from its **corner** `(x, y)`! To center a `50 × 50` square perfectly around `(0, 0)`, start its corner half-way left and half-way down at **`(-25, -25)`**: `geo_rect(-25, -25, 50, 50)`.

##### Geometry + `for` Loops = Mathematical Art!
Remember `for` loops from **Chapter 6**? Watch what happens when you draw **five concentric circles** (circles sharing the same center `(0, 0)` with growing radii `5, 10, 15, 20, 25`) inside a framing square!

```lua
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
```

---

# Chapter 11: Visual Math & Randomness Lab — 4 Fun Projects to Build

### Project 1: Interactive Geometry Calculator

#### What You Will Build
Let's build a real interactive **Geometry Homework Helper** (`geo_calc.ks`)!
1. Uses `dialog_choice` to let you choose **Right Triangle**, **Rectangle**, or **Circle**.
2. Asks for the dimensions with `input_num(...)` (using `math_min` / `math_max` to make sure giant numbers stay cleanly visible inside our `108 × 64` canvas!).
3. Draws your exact shape **to scale** on the Cartesian coordinate axes (`geo_axes`) AND pops up a `dialog_msg` card with its **Perimeter (or Circumference)** and **Area**!

*(Math Note for Circles: Since KlastScript works with fast whole numbers, we use $\pi \approx \frac{314}{100}$ — so Circumference $2\pi r \approx (628 \times r) / 100$ and Area $\pi r^2 \approx (314 \times r \times r) / 100$!)*

```lua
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
```

---

### Project 2: Shooting Stars & Night-Sky Constellations

#### What You Will Build
Notice what happens when you create a canvas **without** calling `geo_axes`: `(0, 0)` starts cleanly at the top-left corner of a dark starry sky (`x` from `0` to `107`, `y` from `0` to `63`)!

In `constellations.ks`, we combine:
* **`rand_int`** inside a `for` loop to scatter **18 twinkling background stars** across the sky.
* **Parallel Lists** `star_x` and `star_y` holding the 7 real stars of the **Big Dipper (*Ursa Major*)**, connected in order with `geo_line`!
* A blazing **shooting star** (`geo_circle` head + `geo_line` tail) streaking across the upper sky!

```lua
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
```

---

### Project 3: Bouncing Ball Animation

#### The Secret Behind Every Cartoon & Video Game!
How do video games make characters run and balls bounce when a screen can only show still pictures?

By drawing a sequence of slightly different **frames**, pausing for a fraction of a second with **`sleep_ms(120)`**, and drawing the next frame! Here is our physics recipe inside a **`while`** loop:
1. Keep track of the ball's center `(bx, by)` and its speed `(vx, vy)` — how many units it moves horizontally and vertically each frame.
2. On every frame:
   * Create a fresh `88 × 44` canvas, draw the outer arena wall `geo_rect(1, 1, 85, 41)`, draw the ball `geo_circle(bx, by, r)`, and call `canvas_show()`.
   * Move the ball: `bx = bx + vx` and `by = by + vy`.
   * **Wall Collision Check:** If the ball's edge reaches the left/right wall, flip its horizontal direction (`vx = -vx`)! If it reaches the top/bottom wall, flip its vertical direction (`vy = -vy`)!

```lua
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
```

---

### Project 4: Rolling the Dice (`dice.ks`) — 1 Die & 2 Dice Probability!

#### Part 1 (One Die) & Part 2 (The Mystery of Lucky `7`!)

Have you ever noticed in board games like *Catan* or *Monopoly* that players roll a total of **`7`** with two dice *way* more often than they roll **`2`** ("snake eyes") or **`12`**? Is `7` magic—or can our Raspberry Pi uncover a cool math secret using **`rand_int(1, 6)`**?

Let's build a two-part **Dice & Probability Lab** (`dice.ks`, also pre-installed on your SD card as `/examples/en/dice.ks`!):

1. **Part 1 — Rolling 1 Die (`1..6`) with ASCII Pips (`o`):**  
   We build a reusable `draw_die(face)` function that draws a real 5-line ASCII card showing the pips (`o`) for numbers `1` through `6`, just like a wooden board-game cube! Every face `1, 2, 3, 4, 5, 6` has the **exact same chance** ($1$ out of $6$).
2. **Part 2 — Rolling 2 Dice & Counting Sums (`2..12`):**  
   Next, `dialog_choice` lets you roll **2 dice** `20` times (or `60` times!) in a loop. On every throw, we add `die1 + die2`, tally the score inside a 13-locker list `counts` (`counts[sum] = counts[sum] + 1`), and draw a live `#` bar chart right in the terminal!

#### Why Does `7` Happen Six Times More Often Than `2` or `12`?

Imagine holding **one Red die** and **one Teal die**. Because each die has `6` faces, there are $6 \times 6 = \mathbf{36}$ equally likely pairs:
* **How many ways can you roll `2`?** Only **1 way**: `1 + 1`!
* **How many ways can you roll `12`?** Only **1 way**: `6 + 6`!
* **How many ways can you roll `7`?** Count them—there are **6 different ways**:  
  `1 + 6`, `2 + 5`, `3 + 4`, `4 + 3`, `5 + 2`, and `6 + 1`!

No matter what number lands on the first die, there is *always* an exact partner on the second die that adds up to `7`! That gives `7` **6 chances out of 36** (1 in 6 throws), making `7` **six times more likely** than `2` or `12`!

> [!TIP]
> **💡 Did You Know? — Hardware True Randomness Inside Your Raspberry Pi!**
> Where do KlastOS random numbers come from? The Raspberry Pi chip contains a real **Hardware Random Number Generator (`HRNG`)** that measures microscopic thermal noise inside silicon transistors—like flipping millions of tiny electronic coins every second!

> [!IMPORTANT]
> **🛟 Safety Net — Why Didn't `7` Win on My Very First 20-Roll Test?**
> True randomness is bumpy in small batches! If you flip a fair coin 4 times, you might easily get 3 heads and 1 tail. In `20` rolls, `6` or `8` (which each have `5` combinations!) will occasionally beat `7`. Run the **`60 Rolls`** option in `dice.ks`, and watch the bar chart climb into a mountain peak centered right around `6, 7, 8`!

```lua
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
```

---

# Appendix: KlastScript Quick Reference Cheat Sheet

> [!TIP]
> **💡 Did You Know? — Your 1-Page Pilot's Card!**
> Keep this cheat sheet next to your keyboard! Every `KlastWM` shortcut, file command, keyword, dialog window, list helper, and `geo_*` function in **KlastScript v0.1 "Mochi"** is summarized right here.

### 1. `KlastWM`, Files, Terminal & `KlastEdit` Shortcuts

| Action | Command or Key |
| :--- | :--- |
| Switch window focus / Monocle zoom | **`Alt+Tab`** *(focus)* &nbsp;•&nbsp; **`Alt+M`** *(full-screen Monocle)* |
| Open terminal / Close active window | **`Alt+Enter`** *(terminal)* &nbsp;•&nbsp; **`Alt+Q`** *(close window)* |
| List, view, or create folders/files | `ls` &nbsp;•&nbsp; `ls /examples/en` &nbsp;•&nbsp; `cat file.txt` &nbsp;•&nbsp; `mkdir /my_games` |
| Copy or delete a file | `cp a.ks backup.ks` &nbsp;•&nbsp; `rm backup.ks` |
| System badge with Mochi | `klastfetch` |
| Open code editor | `edit my_program.ks` |
| Type code in `KlastEdit` | Press **`i`** (`-- INSERT --`), type code, press **`Esc`** (`-- NORMAL --`) |
| Save & close `KlastEdit` | Type **`:wq`** + **`Enter`** *(or `:w` save, `:q!` quit unsaved, `Tab` top bar)* |
| Run a `.ks` script | `run my_program.ks` *(or `run --bg my_program.ks` in background)* |
| Live interactive playground | `repl` *(type `exit` to return to `klastos>`)* |
| Stop any running script | **`Ctrl+C`** |

---

### 2. Core Language Syntax & Operators

| Concept | KlastScript Syntax | Explanation |
| :--- | :--- | :--- |
| **Comment** | `-- note for humans` | Ignored by KlastScript |
| **Create variable** | `let age = 11` | Creates box `age` with `11` |
| **Update variable** | `age = age + 1` | Updates existing box |
| **Data types** | `42`, `"text"`, `true`/`false`, `[1, 2]`, `null` | `Int`, `String`, `Bool`, `List`, `Null` |
| **Math operators** | `+`, `-`, `*`, `/`, `%` | Add, subtract, multiply, integer divide, remainder (modulo) |
| **Comparisons** | `==`, `!=`, `<`, `>`, `<=`, `>=` | Equal, not equal, less, greater, less/equal, greater/equal |
| **Logic** | `and`, `or`, `not` | Both true (`and`), at least one true (`or`), invert (`not`) |
| **Decision (`if`)** | `if c1 then ... elseif c2 then ... else ... end` | Chooses branch where condition is `true` |
| **`while` loop** | `while cond do ... end` | Repeats while `cond` is `true` |
| **`for` range** | `for i in 1..=10 do ... end` | Counts `1` to `10` (`0..n` stops at `n - 1`) |
| **`for` each** | `for item in list do ... end` | Visits each element in `list` |
| **Loop controls** | `break` &nbsp;•&nbsp; `continue` | Exit loop early / Skip to next turn |
| **Function (`func`)** | `func add(a, b) return a + b end` | Reusable mini-machine |

---

### 3. Console, Lists, Math, Dialogs & Timing

| Function | Returns | What It Does |
| :--- | :---: | :--- |
| `print(x)` | `Null` | Prints text or value to terminal |
| `input(prompt)` | `String` | Waits for typed text + `Enter` |
| `input_num(prompt)` | `Int` | Waits for a valid integer (auto-retries!) |
| `dialog_msg(title, msg)` | `Null` | Framed TUI message box with `[ OK ]` |
| `dialog_ask(title, q)` | `String` | Framed TUI text-input box |
| `dialog_choice(t, q, list)` | `Int` | Arrow-key menu; returns `0..len-1` |
| `str(val)` / `int(val)` | `String`/`Int` | Converts value to text / integer |
| `len(x)` | `Int` | Length of a `List` or `String` |
| `push(list, item)` | `List` | Returns list with `item` added at end |
| `rand_int(min, max)` | `Int` | Random integer from `min` to `max` |
| `math_abs(n)` / `math_sqrt(n)` | `Int` | Absolute value $|n|$ / Integer $\lfloor\sqrt{n}\rfloor$ |
| `math_min(a, b)` / `math_max(a, b)` | `Int` | Smaller / Larger of two integers |
| `sleep_ms(ms)` | `Null` | Pauses script `ms` milliseconds (`1000` = 1s) |

---

### 4. Plane Geometry & Canvas Commands (`canvas_*` & `geo_*`)

| Function | What It Does |
| :--- | :--- |
| `canvas_create(w, h)` | Creates & clears a `w × h` sub-pixel TUI canvas (`16..240 × 16..160`) |
| `canvas_mode("braille")` | Uses `2×4` Unicode Braille dots (or `"ascii"` for `# * . - | +`) |
| `canvas_open(title)` | Opens a live companion pixel window in `KlastWM` |
| `canvas_show()` | Renders the framed geometry canvas to the screen |
| `geo_axes(ox, oy, step)` | Places Cartesian `(0,0)` at `(ox, oy)` (`+X` right, `+Y` up) with ticks |
| `geo_point(x, y, label)` | Plots point `(x, y)` and draws text `label` (`"A"`, `"B"`) |
| `geo_line(x1, y1, x2, y2)` | Draws straight line segment between two points |
| `geo_triangle(x1,y1, x2,y2, x3,y3)` | Draws triangle connecting three vertices |
| `geo_rect(x, y, w, h)` | Draws rectangle of size `w × h` from corner `(x, y)` |
| `geo_circle(cx, cy, r)` | Draws circle centered at `(cx, cy)` with radius `r` |
| `geo_distance(x1, y1, x2, y2)` | Returns rounded distance $\sqrt{(x_2-x_1)^2 + (y_2-y_1)^2}$ |
| `geo_triangle_area(x1,y1, x2,y2, x3,y3)` | Returns integer area of $\triangle ABC$ |
| `geo_rect_area(w, h)` / `geo_rect_perim(w, h)` | Returns rectangle area ($w \cdot h$) / perimeter ($2(w+h)$) |

*(Bonus Hardware Preview: Ready to wire real LEDs and buttons to your Raspberry Pi? KlastScript also includes `gpio_mode(pin, "OUTPUT")`, `gpio_write(pin, 1)`, and `gpio_read(pin)`—check out `run /examples/en/blink.ks`!)*
