# Discovering Programming with KlastScript & Mochi

**Part 4: Electronics, Breadboards & Physical Computing**

---

# Chapter 12: Electronics & Physical Computing — Lighting Up the Real World!

Up until now, everything your code created lived inside the screen—printed sentences, TUI dialog boxes, coordinate treasure maps, and bouncing circles. Today, your programs are going to step **out of the monitor and into the physical world**!

Writing software that controls real lamps, buttons, motors, and weather sensors is called **embedded programming** (*physical computing*). Look around your home or street for ten seconds:
- The pedestrian **traffic light** at the crosswalk runs an embedded loop that counts seconds and switches red, yellow, and green LEDs.
- A **washing machine** reads a door-lock button and temperature sensor before spinning a motor.
- A **Mars rover** reads air sensors and turns tiny servo motors to aim its solar panels!

Unlike a laptop or tablet whose microchips are sealed inside an aluminum shell, your **Raspberry Pi** has a row of 40 golden metal pins along its top edge called the **GPIO Header** (*General-Purpose Input/Output*). Each safe GPIO pin is a tiny digital switch that your KlastScript code can turn **ON (`1` = `3.3 Volts`)** or **OFF (`0` = `0 Volts`)**, or listen to like a microphone for electricity!

> [!IMPORTANT]
> **🛟 Safety Net — How `GpioActor` Protects Your Raspberry Pi!**
> On many computers, typing the wrong pin number can accidentally scramble the SD card or freeze the serial console. In KlastOS, your script never touches raw hardware wires directly! Instead, every `gpio_*`, `servo_angle`, `tone`, `dht_read`, `ultrasonic_cm`, and `oled_*` command sends a polite message to **`GpioActor`**. `GpioActor` checks a strict **Safety Allowlist**: it allows safe experiment pins (`GPIO 2, 3, 4, 12, 13, 17, 18, 19, 22, 23, 24, 25, 27`, etc.) and automatically blocks system pins wired to your microSD card, Wi-Fi chip, and serial terminal!
>
> **Two Golden Hardware Rules before wiring anything:**
> 1. **Run `shutdown` (or press `Alt+Shift+Q`) and unplug power while building a new circuit**, double-check your wires against the diagram, and only then plug in USB power.
> 2. **Never connect a power pin (`3.3V` or `5V`) directly to `GND` (`0V`)** without a component in between—that creates a *short circuit*!

---

## Complete Shopping List & Hardware Kit Guide

You don't need an expensive laboratory or a hot soldering iron! Every single one of the **11 hands-on projects** in this chapter uses inexpensive, standard maker parts available in almost any local or online electronics shop across Europe (Romania, Bulgaria, Greece, and EU hobby stores). You can either grab an **"All-in-One Raspberry Pi Sensor Starter Bag"** or collect the items below one by one.

### 1. Core Board & Power (for Standalone / Portable Projects)
- **`1 ×` Raspberry Pi Zero W, Raspberry Pi Zero 2 W (`WH`), OR Raspberry Pi 3 (`Model B`, `B+`, or `A+`)** *(on Pi Zero / Zero 2 W, choose the **`WH`** version with a pre-soldered 40-pin GPIO header; every Raspberry Pi 3 already comes with the 40-pin header factory-soldered!)* + **`1 ×` microSD card** (`4 GB` minimum, `8–32 GB` Class 10 ideal).
- **`1 ×` Official `5V / 2.5A` Micro-USB Power Supply** *AND/OR* a standard **`5V` USB Power Bank** (`2,000+ mAh` for Pi Zero W; `5,000+ mAh` rated `2A+` recommended for Pi 3) + a short Micro-USB power cable so you can carry standalone inventions—like the **Room Intruder Alarm** (Project 9), **Ultrasonic Bat-Radar** (Project 8), and **Pocket OLED Console** (Project 11)—anywhere in the house or garden!

> [!WARNING]
> **🛟 Safety Net — Why a `5V` USB Power Bank Beats Bare LiPo Batteries!**
> Never connect raw silver **LiPo (`3.7V` Lithium-Polymer)** battery pouches directly to a breadboard or Raspberry Pi pins! Bare LiPo cells lack protective shells and can overheat dangerously if shorted, over-drained, or punctured. A standard **`5V` USB Power Bank** (the same pocket charger used for phones) has a rugged case and built-in protection microchips that regulate a steady `5.0V` and shut off automatically in milliseconds if you ever wire a short circuit by mistake! *(And whenever you finish running a portable project like the Room Alarm, remember to run **`shutdown`** or press **`Alt+Shift+Q`** before unplugging the power bank so your saved log files stay safe on the microSD card!)*

### 2. Prototyping & Wiring
- **`1 ×` Solderless Breadboard:** **`830` tie-points** recommended so multiple LEDs, push-buttons, and sensors fit comfortably side by side *(a compact `400` tie-point board also works)*.
- **`1 ×` Pack of Dupont Jumper Wires:** **`20 ×` Male-to-Female (`M-F`)** (for linking Raspberry Pi header pins to the breadboard or sensor modules) and **`20 ×` Male-to-Male (`M-M`)** (for linking holes on the breadboard), `10 cm` or `20 cm` length.

### 3. Basic Passive Components (LEDs, Buttons & Resistors)
- **`6 ×` `5mm` Diffused LEDs:** e.g., `2 ×` Red, `2 ×` Yellow, `2 ×` Green (`~2V`, `10–15 mA`; diffused/frosted lenses are gentler on the eyes than clear spotlight LEDs!).
- **`4 ×` Tactile Push-Buttons:** `6×6 mm`, 4-pin breadboard-friendly momentary switches.
- **`10 ×` `220 Ω` Resistors** (`1/4 W`, `5%` or `1%`, `Red-Red-Brown-Gold`) — current protectors for LEDs.
- **`5 ×` `10 kΩ` Resistors** (`1/4 W`, `Brown-Black-Orange-Gold`) — pull-down resistors keeping push-button inputs steady at `0V`.
- **`2 ×` `1 kΩ` Resistors** (`Brown-Black-Red-Gold`) + **`2 ×` `2 kΩ` Resistors** (`Red-Black-Red-Gold`, `1/4 W`) — for the `HC-SR04` `5V` $\rightarrow$ `3.3V` voltage divider (plus one spare pair!).

### 4. Sensors, Sound, Motion & Display Modules
- **`1 ×` `TowerPro SG90` `9g` Micro Servo Motor** (`180°`, 3-pin cable: Brown/GND, Red/5V, Orange/PWM).
- **`1 ×` `DHT11` or `DHT22 (AM2302)` Digital Temp & Humidity Sensor** (*3-pin PCB module* with built-in pull-up resistor, `3.3V` compatible).
- **`1 ×` Passive Piezo Buzzer** (`3.3V–5V`, 2-pin cylinder or 3-pin PCB module — **must be *passive*, not active**, so KlastScript's `tone()` can play musical notes!).
- **`1 ×` `HC-SR04` Ultrasonic Distance Sensor** (`5V` sonar module, `2–400 cm` range).
- **`1 ×` `HC-SR501` PIR Motion Sensor** (`5V` `VCC`, native `3.3V` safe `OUT` signal).
- **`1 ×` `LM393` LDR Photoresistor Light Sensor Module** (`3.3V` compatible, 3-pin or 4-pin with blue threshold screw).
- **`1 ×` `0.96"` `128×64` I2C OLED Display (`SSD1306`)** (`3.3V` compatible, 4-pin I2C address `0x3C`: `GND, VCC, SCL, SDA`).

### Printable Complete Kit Checklist (All 11 Projects)

Grab a pencil and tick each `[ ]` box as you gather your electronics lab! *(Approximate retail prices across EU / Romanian hobby shops; buying a bundled sensor kit is often even cheaper.)*

| `[ ]` | Component | Quantity | Used in Projects | Voltage | Approx. EU Price (€ / RON) |
| :---: | :--- | :---: | :--- | :---: | :--- |
| `[ ]` | **Raspberry Pi Zero W / Zero 2 WH or Pi 3 + microSD** | `1 + 1` | All (`1–11`) | `5V` USB | `~22–38 € / ~110–190 RON` |
| `[ ]` | **`5V / 2.5A` USB Supply or `5V` Power Bank (`2A+`)** | `1 ×` | All (`8, 9, 11` portable) | `5V` USB | `~9 € / ~45 RON` |
| `[ ]` | **Solderless Breadboard (`830` pt rec. / `400` pt min)** | `1 ×` | All (`1–11`) | Passive | `~3.5 € / ~18 RON` |
| `[ ]` | **Dupont Jumper Wires (`20 × M-F` + `20 × M-M`)** | `40 ×` | All (`1–11`) | Passive | `~3 € / ~15 RON` |
| `[ ]` | **`5mm` Diffused LEDs (`2` Red, `2` Yellow, `2` Green)** | `6 ×` | Proj. `1–4, 9, 10` | `~2V` (via `220 Ω`) | `~1 € / ~5 RON` |
| `[ ]` | **Tactile Push-Buttons (`6×6 mm`, 4-pin)** | `4 ×` | Proj. `3, 7, 11` | `3.3V` | `~1 € / ~5 RON` |
| `[ ]` | **Resistors: `10×220 Ω`, `5×10 kΩ`, `2×1 kΩ`, `2×2 kΩ`** | `19 ×` | Proj. `1–4, 7–11` | Passive (`1/4 W`) | `~1.5 € / ~8 RON` |
| `[ ]` | **`TowerPro SG90` `9g` Micro Servo (`180°`)** | `1 ×` | Proj. `5, 6, 8` | `5V` (`3.3V` PWM) | `~3 € / ~15 RON` |
| `[ ]` | **`DHT11` or `DHT22` Temp & Humidity Module (3-pin)** | `1 ×` | Proj. `6, 11` | `3.3V` | `~2.5 € / ~13 RON` |
| `[ ]` | **Passive Piezo Buzzer (*passive*, not active!)** | `1 ×` | Proj. `7, 9` | `3.3V` PWM | `~1 € / ~5 RON` |
| `[ ]` | **`HC-SR04` Ultrasonic Distance Sensor** | `1 ×` | Proj. `8, 11` *(opt.)* | `5V` *(divider!)* | `~2 € / ~10 RON` |
| `[ ]` | **`HC-SR501` PIR Infrared Motion Sensor** | `1 ×` | Proj. `9` | `5V` (`3.3V` `OUT`) | `~2 € / ~10 RON` |
| `[ ]` | **`LM393` LDR Photoresistor Light Sensor Module** | `1 ×` | Proj. `10` | `3.3V` | `~1.5 € / ~8 RON` |
| `[ ]` | **`0.96"` `128×64` I2C OLED Display (`SSD1306`)** | `1 ×` | Proj. `11` | `3.3V` (`I2C`) | `~4 € / ~20 RON` |
| **`[ ]`** | **Parts Kit Subtotal** *(excluding Pi & Power Supply)* | **Full Bag** | **All 11 Projects** | **`3.3V / 5V`** | **`~26 € / ~132 RON`** |

> [!TIP]
> **💡 Did You Know? — You Can Test All 11 Projects in QEMU Without Any Parts!**
> Don't have your components on the desk yet? You can run **every single script in this chapter** inside KlastOS on QEMU right now! When `GpioActor` detects QEMU emulation, it prints live pin changes (`[gpio] BCM17 <= HIGH (1)`), logs servo angles (`50 Hz PWM0 mock`) and musical `tone` notes (`~C4`, `~E4`), simulates a cozy `22 °C, 48%` room for `dht_read`, returns realistic `HC-SR04` echo distances for `ultrasonic_cm`, and even draws a live `64×16` ASCII preview box whenever `oled_show()` updates the mini OLED screen!

---

## Choosing Your Raspberry Pi: Pi Zero / Zero 2 W vs. Raspberry Pi 3 (B, B+ & A+)

Whether you have a tiny pocket-sized **Raspberry Pi Zero W / Zero 2 W** (`65 × 30 mm`) or a classic classroom **Raspberry Pi 3** (**Model B** or **Model B+** at `85 × 56 mm`, or the compact square **Model A+** at `65 × 56 mm`), KlastOS runs natively on all of them!

Look closely at the side-by-side scale comparison below:

![Side-by-Side Scale Comparison: Raspberry Pi Zero / Zero 2 W vs. Raspberry Pi 3 Model B / B+](../../assets/manual/vec_elec_boards_en.svg)
*True `1:1` relative scale (`65 × 30 mm` vs. `85 × 56 mm`, oriented vertically with the `microSD` slot at the top to match our wiring maps). Notice the bright **`★ Pin 1 (3.3V)`** square pad at the top-left of both 40-pin GPIO headers—and the separate **4-pin PoE header** on the Pi 3 B+ ("Do not use!").*

### 100% Identical 40-Pin GPIO Header = Zero Wiring or Code Changes!

Even though the Raspberry Pi 3 is wider to make room for full-size **`HDMI`**, **`4 × USB-A`** keyboard/mouse ports (`1 × USB-A` on Model A+), and **`RJ45 Ethernet`** (on B and B+), **its 40-pin GPIO header is 100% physically and electrically identical** to the Raspberry Pi Zero W and Zero 2 W:
- Every power and ground pin—**`3.3V`** (`Pins 1, 17`), **`5V`** (`Pins 2, 4`), and **`GND`** (`Pins 6, 9, 14, 20, 25, 30, 34, 39`)—sits in the **exact same spot**.
- Every safe BCM experiment pin used across this book—**`GPIO 17, 27, 22, 23, 24, 25, 18, 12, 4, 2, 3`**—sits on the **exact same physical pin number**.
- **Result:** **All 11 breadboard wiring diagrams and every single `.ks` program in this manual work on Raspberry Pi Zero W, Zero 2 W, and Raspberry Pi 3 (B / B+ / A+) without changing a single wire or a single line of code!**

### Side-by-Side Board Comparison Table

| Feature | Pi Zero / Zero W | Pi Zero 2 W | Pi 3 Model B / B+ *(and A+)* |
| :--- | :--- | :--- | :--- |
| **Board Size** | `65 × 30 mm` (pocket strip) | `65 × 30 mm` (pocket strip) | `85 × 56 mm` (`B` / `B+`); `65 × 56 mm` (`A+`) |
| **Video, USB & LAN Ports** | `mini-HDMI` + `1 × micro-USB OTG` (needs adapters) | `mini-HDMI` + `1 × micro-USB OTG` (needs adapters) | Full-size `HDMI` + `4 × USB-A` + `RJ45` LAN (`B`/`B+`); `1 × USB-A`, no LAN (`A+`) |
| **Factory-Soldered 40-Pin GPIO** | Pre-soldered on **`Zero WH`** (bare pads on non-`H`) | Pre-soldered on **`Zero 2 WH`** (bare pads on non-`H`) | **Always factory-soldered** on `B`, `B+`, `A+` *(note: `B+` adds a separate 4-pin PoE header—do not use!)* |
| **KlastOS Kernel Image** | **`kernel.img`** (`32-bit` ARMv6 `BCM2835`) | **`kernel8.img`** (`64-bit` Quad A53 `BCM2837`) | **`kernel8.img`** (`64-bit` Quad A53 `BCM2837` / `2837B0`) |
| **USB Host vs. USB Gadget** | **Both!** `USB Host` (keyboard via OTG) & `USB Gadget` (laptop USB LAN) | **Both!** `USB Host` (keyboard via OTG) & `USB Gadget` (laptop USB LAN) | **`USB Host` only** on `B`/`B+` (plug keyboard direct; internal USB hub blocks Gadget; `A+` supports OTG) |
| **Wi-Fi Chip & Firmware** | `CYW43438` (`2.4 GHz`, `brcmfmac43430-sdio`) | `CYW43436` (`2.4 GHz`, `brcmfmac43436-sdio`) | `CYW43438` (`2.4 GHz`) on `3B`; **`CYW43455`** (`2.4/5 GHz`, `brcmfmac43455-sdio`) on `3B+` & `3A+` |
| **Recommended Power** | `5V / 1.2A+` adapter or `2,000+ mAh` power bank | `5V / 2.0A` adapter or `2,000+ mAh` (`2A`) bank | **`5V / 2.5A` wall supply** (or `5,000+ mAh`, `2A+` USB power bank for portable runs) |

---

## 12.1 Meet the Breadboard (Building Circuits Without Soldering)

How do inventors test circuits without melting metal solder? They use a **solderless breadboard**!

Imagine a plastic city block with an **underground metro system** of hidden metal spring clips underneath the white holes:

![Inside a Solderless Breadboard — Hidden Metal Spring Clips](../../assets/manual/vec_elec_breadboard_en.svg)
*Look underneath the plastic skin: the long horizontal `+` and `-` rails run end-to-end like highways, while the middle columns `a–e` and `f–j` are short 5-hole streets separated by the central ravine.*

Here is the secret map of every breadboard:
1. **The Power Rails (`+` Red and `-` Blue strips along the top and bottom edges):** All holes along a `-` blue line are connected **horizontally from left to right**. When you connect one wire from a Raspberry Pi **`GND`** pin into the blue `-` rail, *every single hole* on that blue strip becomes a convenient `GND` (`0V`) outlet!
2. **The Terminal Columns (`a, b, c, d, e` and `f, g, h, i, j`):** In the main grid, holes are connected **vertically in short groups of 5**. For example, column `5` connects `5a–5b–5c–5d–5e` together with one hidden clip. To connect an LED leg to a resistor leg, just plug both legs into two holes of the **same numbered column** (like `9b` and `9c`)!
3. **The Central Ravine (The Canyon in the Middle):** No metal clip crosses the middle trench between `e` and `f`! Column `10a..10e` is completely separate from `10f..10j`. That trench is specially sized so push-buttons and microchips can straddle the middle without shorting their legs together.

---

## 12.2 Electricity Basics, LEDs & Reading Resistor Color Codes

Think of an electrical circuit like a **water loop** through a tiny waterwheel:
- **Voltage (`Volts`, `V`)** is the *water pressure* pushing electricity forward. Your Raspberry Pi's GPIO pins speak **`3.3 V`** when HIGH (`1`) and **`0 V`** when LOW (`0`).
- **Ground (`GND`, `0 V`)** is the *return basin* at the bottom of the hill. Electricity **only flows in a complete closed loop** from a `+` pin (`3.3V` or a HIGH `GPIO` pin), through your components, and back home to **`GND`**!
- **Current (`Milliamps`, `mA`)** is *how fast the water rushes* through the pipe.

### Why Every LED Needs Two Things: Polarity & a Resistor!

An **LED** (*Light-Emitting Diode*) is a tiny crystal lamp with a one-way valve:
- **Long Leg = Anode (`+`):** Electricity must enter here (from your GPIO pin / resistor).
- **Short Leg (next to the flat rim on the plastic dome) = Cathode (`-`):** Electricity exits here toward **`GND`**. *(If you plug an LED in backwards, don't panic—it won't break, it simply stays dark until you flip it around!)*

Why can't we wire an LED straight from `GPIO 17` to `GND`? Because an LED has almost zero resistance of its own—like opening a fire hydrant into a tiny glass straw! Too much current rushes through, burning out the LED or overheating the Pi's pin.

A **resistor** (measured in **Ohms**, symbol **`Ω`**) acts like a friendly **speed bump** in the pipe, slowing the current down to a gentle, safe trickle (`~6 mA` with a **`220 Ω`** or **`330 Ω`** resistor). Resistors work **either way around**—they have no `+` or `-` side!

![Reading a 4-Band Resistor (220 Ohm Example) and LED Leg Polarity](../../assets/manual/vec_elec_resistor_en.svg)
*Left: How to decode a 4-band `220 Ω` resistor (`Red = 2`, `Red = 2`, `Brown = ×10` -> `22 × 10 = 220 Ω`). Right: Always connect the LED's long Anode (`+`) leg toward the GPIO/resistor side and short Cathode (`-`) leg toward `GND`.*

### How to Read 4-Band Resistor Color Stripes Like a Detective

Hold the resistor so the shiny **Gold** (or Silver) tolerance band is on the **right**:
1. **Band 1** = First digit (`0..9`)
2. **Band 2** = Second digit (`0..9`)
3. **Band 3 (Multiplier)** = How many **zeros** to attach at the end (`Black = 0 zeros (×1)`, `Brown = 1 zero (×10)`, `Red = 2 zeros (×100)`, `Orange = 3 zeros (×1,000)`)!
4. **Band 4** = Accuracy tolerance (`Gold = ±5%`).

For example:
- **Red (`2`) – Red (`2`) – Brown (`1 zero`) – Gold** = **`220 Ω`** *(our classic LED protector!)*
- **Brown (`1`) – Black (`0`) – Orange (`3 zeros`) – Gold** = **`10,000 Ω` = `10 kΩ`** *(our button pull-down resistor!)*

### Challenge 1: Decode These 3 Mystery Resistors!

Grab a pencil and use the `0–9` color chart above to decode these three 4-band resistors *(check your answers at the very end of Chapter 12!)*:
1. **Resistor A:** `Orange` – `Orange` – `Brown` – `Gold` = **`? Ω`**
2. **Resistor B:** `Yellow` – `Violet` – `Red` – `Gold` = **`? Ω`**
3. **Resistor C:** `Brown` – `Black` – `Red` – `Gold` = **`? Ω`**

---

## 12.3 Your Raspberry Pi Safe 40-Pin GPIO Map

Notice that Raspberry Pi pins have **two numbers**—don't mix them up!
- **Physical Pin Number (`1..40`):** Counts across the two rows on the board (`1` is top-left, `2` is top-right, down to `39` and `40`). Use this when **counting holes with your finger** while plugging in a wire!
- **BCM `GPIO` Number (`GPIO 17`, `GPIO 18`, `GPIO 4`...):** The microchip channel name inside KlastOS. **Always pass the `GPIO` number to KlastScript** (for example, `gpio_mode(17, "OUTPUT")` talks to **GPIO 17**, which sits on physical **Pin 11**!).

![Raspberry Pi Zero / Zero 2 / Pi 3 Safe 40-Pin Header Map](../../assets/manual/vec_elec_pinout_en.svg)
*Keep this map open while wiring! Hold your Raspberry Pi (Zero, Zero 2 W, or Pi 3) vertically with the `microSD` slot at the top and the 40-pin GPIO header along the right edge: **Pin 1 (`3.3V`)** is top-left and **Pin 2 (`5V`)** is top-right.*

> [!WARNING]
> **🛟 Safety Net — Raspberry Pi 3 B+ Users: Don't Use the 4-Pin PoE Header!**
> If you are building on a **Raspberry Pi 3 Model B+**, look just below the bottom-left corner (`Pins 37–40`) of the main 40-pin GPIO block: you will spot an extra little **`2 × 2` (4-pin) header labeled `PoE`** (*Power-over-Ethernet*) next to the mounting hole and USB ports. **Never plug breadboard jumper wires onto those 4 isolated `PoE` pins!** Always count your pin numbers starting from **`Pin 1` (`3.3V`, top-left near the `microSD` slot)** on the long **`2 × 20` (40-pin) GPIO header**.

---

## 12.4 Eleven Hands-On Breadboard Projects!

### Project 1: Hello LED & Morse Code SOS (`morse_sos.ks`)

Before telephones or radio voices existed, ships rescued each other across dark oceans by flashing **Morse Code** lamps! The universal call for help is **`S-O-S`**:
- **`S`** = three short flashes (`· · ·`, called *dots*)
- **`O`** = three long flashes (`— — —`, called *dashes*)
- **`S`** = three short flashes (`· · ·`)

#### Parts & Step-by-Step Wiring
- **Parts:** 1 × Red LED, 1 × `220 Ω` resistor (`Red-Red-Brown-Gold`), 1 × `M-M` jumper wire, 2 × `M-F` jumper wires.
- **Step 1:** Connect Pi **Pin 9 (`GND`)** to the breadboard's bottom blue **`-` rail**.
- **Step 2:** Connect Pi **Pin 11 (`GPIO 17`)** to breadboard hole **`4c`**.
- **Step 3:** Bridge your **`220 Ω` resistor** from **`4d`** across to **`9d`**.
- **Step 4:** Plug the LED's **long leg (`+` Anode)** into **`9b`** (sharing column `9` with the resistor!) and its **short leg (`-` Cathode)** into **`11b`**.
- **Step 5:** Connect a short jumper wire from **`11d`** down into the blue **`-` (`GND`) rail**.

![Project 1 Wiring: Single LED and 220 Ohm Resistor on GPIO 17](../../assets/manual/vec_proj1_morse_led_en.svg)
*Electricity leaves `GPIO 17` (Pin 11), slows down through the `220 Ω` resistor, lights the LED from `+` to `-`, and returns home along the blue `GND` rail to Pin 9.*

#### KlastScript Code (`/examples/en/morse_sos.ks`)

Run it with `run /examples/en/morse_sos.ks` or type it into `edit morse_sos.ks`:

```lua
-- Electronics Project 1: Hello LED & Morse Code SOS on GPIO 17
let led_pin = 17
let unit_ms = 120

gpio_mode(led_pin, "OUTPUT")
gpio_write(led_pin, 0)

func dot()
    print("  . (dot)")
    gpio_write(led_pin, 1)
    sleep_ms(unit_ms)
    gpio_write(led_pin, 0)
    sleep_ms(unit_ms)
end

func dash()
    print("  - (dash)")
    gpio_write(led_pin, 1)
    sleep_ms(unit_ms * 3)
    gpio_write(led_pin, 0)
    sleep_ms(unit_ms)
end

func send_sos()
    print("Sending S (...)")
    for i in 1..=3 do dot() end
    sleep_ms(unit_ms * 2)

    print("Sending O (---)")
    for i in 1..=3 do dash() end
    sleep_ms(unit_ms * 2)

    print("Sending S (...)")
    for i in 1..=3 do dot() end
end

for round in 1..=2 do
    print("--- Beacon Round " + str(round) + "/2 ---")
    send_sos()
    sleep_ms(unit_ms * 5)
end

gpio_write(led_pin, 0)
```

---

### Project 2: Pedestrian Crosswalk Traffic Light (`traffic_light.ks`)

Now let's control **three independent outputs** at once to build a real European street traffic signal—complete with the `RED + YELLOW` get-ready phase and a blinking green warning before switching back to yellow!

#### Parts & Step-by-Step Wiring
- **Parts:** 1 × Red LED, 1 × Yellow LED, 1 × Green LED, 3 × `220 Ω` resistors, jumper wires.
- **Step 1:** Connect Pi **Pin 9 (`GND`)** to the breadboard's top blue **`-` rail**.
- **Step 2:** Wire **Pin 11 (`GPIO 17`)** to Red's `220 Ω` resistor, **Pin 13 (`GPIO 27`)** to Yellow's `220 Ω` resistor, and **Pin 15 (`GPIO 22`)** to Green's `220 Ω` resistor across the central ravine.
- **Step 3:** Connect each LED's **long leg (`+`)** to its resistor's top column, and each LED's **short leg (`-`)** to the shared blue **`GND` rail**.

![Project 2 Wiring: 3-LED Traffic Light on GPIO 17, 27, 22](../../assets/manual/vec_proj2_traffic_en.svg)
*Notice why each LED gets its very own `220 Ω` resistor: that way turning on two LEDs together (`RED + YELLOW`) keeps both lamps equally bright and safe!*

#### KlastScript Code (`/examples/en/traffic_light.ks`)

```lua
-- Electronics Project 2: Pedestrian Traffic Light (GPIO 17, 27, 22)
let red_pin = 17
let yellow_pin = 27
let green_pin = 22

gpio_mode(red_pin, "OUTPUT")
gpio_mode(yellow_pin, "OUTPUT")
gpio_mode(green_pin, "OUTPUT")

func set_lights(r, y, g)
    gpio_write(red_pin, r)
    gpio_write(yellow_pin, y)
    gpio_write(green_pin, g)
end

let cycle = 1
while cycle <= 2 do
    print("[Cycle " + str(cycle) + "] RED — Wait on sidewalk")
    set_lights(1, 0, 0)
    sleep_ms(900)

    print("[Cycle " + str(cycle) + "] RED + YELLOW — Get ready!")
    set_lights(1, 1, 0)
    sleep_ms(450)

    print("[Cycle " + str(cycle) + "] GREEN — Safe to walk!")
    set_lights(0, 0, 1)
    sleep_ms(900)

    for blink in 1..=3 do
        set_lights(0, 0, 0)
        sleep_ms(160)
        set_lights(0, 0, 1)
        sleep_ms(160)
    end

    print("[Cycle " + str(cycle) + "] YELLOW — Clearing crosswalk")
    set_lights(0, 1, 0)
    sleep_ms(500)
    cycle = cycle + 1
end

set_lights(0, 0, 0)
```

---

### Project 3: Magic Push-Button & Reflex Speed Tester (`button_game.ks`)

So far, our Raspberry Pi only *talked* (`"OUTPUT"`). Now let's teach it to **listen** (`"INPUT"`) using `gpio_mode(23, "INPUT")` and `gpio_read(23)`!

> [!TIP]
> **💡 Did You Know? — Why Do Push-Buttons Need a `10 kΩ` Pull-Down Resistor?**
> When a push-button is *not* pressed, its wire would otherwise dangle in mid-air like a tiny radio antenna—picking up static electricity from your hand and flickering randomly between `0` and `1` (*a "floating" pin*)! Connecting a gentle **`10 kΩ` pull-down resistor** (`Brown-Black-Orange-Gold`) between `GPIO 23` and `GND` gently anchors the pin to a calm, rock-steady **`0`** while unpressed. The instant you press the button, `3.3V` easily wins over the `10 kΩ` resistor and `gpio_read(23)` jumps cleanly to **`1`**!

#### Parts & Step-by-Step Wiring
- **Parts:** 1 × Red LED + `220 Ω` resistor (on `GPIO 17`), 1 × tactile push-button, 1 × `10 kΩ` resistor (`Brown-Black-Orange-Gold`), jumper wires.
- **Step 1:** Wire **Pin 1 (`3.3V`)** to the top red `+` rail and **Pin 14 (`GND`)** to the bottom blue `-` rail.
- **Step 2:** Snap the 4-leg push-button **across the central ravine**. Connect its left side to the **`3.3V` rail**.
- **Step 3:** Connect its right side to **both** **Pin 16 (`GPIO 23`)** *and* one leg of the **`10 kΩ` resistor** leading down to the **`GND` rail**.

![Project 3 Wiring: Push-Button with 10k Pull-Down on GPIO 23 and LED on GPIO 17](../../assets/manual/vec_proj3_button_en.svg)
*Unpressed: `GPIO 23` reads `0` through the `10 kΩ` pull-down resistor. Pressed: the switch bridges `3.3V` across to `GPIO 23`, reading `1`!*

#### KlastScript Code (`/examples/en/button_game.ks`)

```lua
-- Electronics Project 3: Push-Button Reflex Speed Tester
let led_pin = 17
let btn_pin = 23

gpio_mode(led_pin, "OUTPUT")
gpio_mode(btn_pin, "INPUT")
gpio_write(led_pin, 0)

print("Get ready... Wait for the LED on GPIO 17 to light up!")
sleep_ms(rand_int(800, 2000))

if gpio_read(btn_pin) == 1 then
    print("Oops! False start — you pressed before the LED turned ON!")
else
    print(">>> LED ON! PRESS THE BUTTON NOW! <<<")
    gpio_write(led_pin, 1)

    let elapsed_ms = 0
    let pressed = false
    while elapsed_ms < 2500 do
        if gpio_read(btn_pin) == 1 then
            pressed = true
            break
        end
        sleep_ms(10)
        elapsed_ms = elapsed_ms + 10
    end

    gpio_write(led_pin, 0)

    if pressed then
        dialog_msg("Reflex Score", "Your reaction time: " + str(elapsed_ms) + " ms!")
    else
        print("No press detected within 2500 ms (in QEMU, GPIO 23 stays 0).")
    end
end
```

---

### Project 4: 4-LED Bar Graph & Scanner Using Lists (`led_bar.ks`)

Remember **Lists** from Chapter 8? Instead of writing separate variables `pin1`, `pin2`, `pin3`, `pin4`, we can store **GPIO pin numbers inside a List** (`let pins = [17, 27, 22, 24]`) and sweep across all four LEDs with a tiny `for` loop—just like a battery-level meter or sci-fi scanner!

![Project 4 Wiring: 4-LED Bar Graph on GPIO 17, 27, 22, 24](../../assets/manual/vec_proj4_led_bar_en.svg)
*Four LEDs wired in a neat row: `pins[0] = 17`, `pins[1] = 27`, `pins[2] = 22`, and `pins[3] = 24`, each with its own `220 Ω` resistor to `GND`.*

#### KlastScript Code (`/examples/en/led_bar.ks`)

```lua
-- Electronics Project 4: 4-LED Scanner & Power Gauge
let pins = [17, 27, 22, 24]

for p in pins do
    gpio_mode(p, "OUTPUT")
    gpio_write(p, 0)
end

func show_level(level)
    for i in 0..len(pins) do
        if i < level then
            gpio_write(pins[i], 1)
        else
            gpio_write(pins[i], 0)
        end
    end
end

-- Part A: Back-and-forth Knight-Rider scanner
for idx in 0..len(pins) do
    gpio_write(pins[idx], 1)
    sleep_ms(90)
    gpio_write(pins[idx], 0)
end

-- Part B: Interactive TUI Gauge (0 to 4 LEDs)
let choice = dialog_choice(
    "LED Bar Gauge",
    "Choose how many LEDs to light up:",
    ["0 LEDs (OFF)", "1 LED (25%)", "2 LEDs (50%)", "3 LEDs (75%)", "4 LEDs (100%)"]
)
show_level(choice)
sleep_ms(900)
show_level(0)
```

---

### Project 5: Moving Things with Code — `SG90` Servo Barrier (`servo_gate.ks`)

Lights are awesome—but making your code **move a physical machine** feels like pure magic!

An ordinary toy motor just spins endlessly when given power. A **servo motor** (like the famous translucent-blue **`TowerPro SG90`**) has tiny gears, a position sensor, and a smart controller chip inside. When KlastOS sends it **50 pulses every second (`50 Hz`, one pulse every `20 ms`)** using `servo_angle(18, degrees)`:
- A **`1.0 ms`** pulse turns the arm to **`0°`** (closed horizontal barrier).
- A **`1.5 ms`** pulse turns the arm to **`90°`** (open vertical barrier!).
- A **`2.0 ms`** pulse turns the arm to **`180°`** (all the way across).

Because microsecond timing must be rock-steady, **`GpioActor`** programs the Raspberry Pi's dedicated hardware **`PWM0`** generator on **`GPIO 18`** (`Pin 12`) or **`GPIO 12`** (`Pin 32`) and safely clamps any angle to `0..180`!

> [!WARNING]
> **🛟 Safety Net — Check Your `SG90` Wire Colors & Single-Servo Rule!**
> Every `TowerPro SG90` has a 3-wire ribbon cable—match the three colors carefully:
> - **Brown (or Black)** $\rightarrow$ **`GND`** (**Pin 6**)
> - **Red** $\rightarrow$ **`5V` Power** (**Pin 2**)
> - **Orange (or Yellow)** $\rightarrow$ **PWM Signal `GPIO 18`** (**Pin 12**)
>
> **Important:** Only power **one small, unloaded `SG90` micro-servo** (lifting a paper pointer or cardboard gate) from the Pi's `5V` pin! Never hold or force the plastic servo horn by hand while powered, and if you ever build a multi-servo robot walker, power the servos from an external `5V` battery pack with `GND` shared to the Pi.

![Project 5 Wiring: TowerPro SG90 Micro-Servo on 5V, GND, and GPIO 18 PWM0](../../assets/manual/vec_proj5_servo_en.svg)
*Stick a tiny strip of red-and-white paper tape onto the white `SG90` plastic horn to build a working miniature parking-lot barrier!*

> [!TIP]
> **💡 Did You Know? — `5V` Servo Current Headroom on Pi 3 vs. Pi Zero!**
> Every time an `SG90` servo starts moving from rest, its tiny DC motor briefly gulps a burst of `5V` current (`~250–400 mA`). A **Raspberry Pi 3 (B / B+ / A+)** powered by its recommended **`5V / 2.5A` wall adapter** has plenty of extra current headroom on `Pin 2` (`5V`) to absorb those quick bursts smoothly. By contrast, if you power a **Pi Zero / Zero 2 W** from a weak laptop USB port capped at **`500 mA`**, a sudden servo sweep can briefly dip the `5V` line and cause the Pi Zero to reboot! If your board ever resets when the servo moves, switch from the laptop USB port to a dedicated **`5V` wall adapter** or a **`2A+` USB power bank**.

#### KlastScript Code (`/examples/en/servo_gate.ks`)

```lua
-- Electronics Project 5: SG90 Micro-Servo Barrier on GPIO 18
let servo_pin = 18

-- Smooth calibration sweep
for angle in [0, 45, 90, 135, 180, 90, 0] do
    print("Servo horn -> " + str(angle) + " deg")
    servo_angle(servo_pin, angle)
    sleep_ms(220)
end

let running = true
while running do
    let action = dialog_choice(
        "Mochi Parking Barrier (SG90)",
        "Choose a position for the servo barrier on GPIO 18:",
        [
            "Close Barrier (0 deg)",
            "Open Barrier! (90 deg)",
            "Full Dial (180 deg)",
            "Custom Angle (0..180)",
            "Park at 0 deg & Exit"
        ]
    )

    if action == 0 then
        servo_angle(servo_pin, 0)
    elseif action == 1 then
        servo_angle(servo_pin, 90)
    elseif action == 2 then
        servo_angle(servo_pin, 180)
    elseif action == 3 then
        let custom = input_num("Angle (0..180): ")
        servo_angle(servo_pin, custom)
    else
        servo_angle(servo_pin, 0)
        running = false
    end
end
```

---

### Project 6: Mini Weather Station & Analog Servo Thermometer (`weather_station.ks`)

Now let's combine a **digital air sensor**, our **Braille geometry canvas**, and our **`SG90` servo motor** into an automated **Classroom Weather Station with a Physical Analog Thermometer Needle**!

The **`DHT11`** (light-blue housing) and **`DHT22 / AM2302`** (white housing) 3-pin modules contain two microscopic sensors—a humidity-sensing polymer capacitor and a temperature thermistor—plus a tiny chip that sends **40 binary bits** (`[humidity, temperature, checksum]`) over a single `DATA` wire!

When you call `let reading = dht_read(4, "DHT11")` (or `"DHT22"`):
- If the sensor answers with a valid checksum, KlastScript returns a 2-item List: **`[temperature_celsius, humidity_percent]`** (for example, `[23, 48]`).
- If a wire comes loose or the checksum fails, `dht_read` never freezes your Raspberry Pi—it times out safely in microseconds and returns **`null`**! Always check `if reading == null then ...` like a real aerospace engineer!

> [!IMPORTANT]
> **🛟 Safety Net — Power Your `DHT11`/`DHT22` Module from `3.3V` (Pin 1), Not `5V`!**
> Because the `DATA` wire talks directly back into **`GPIO 4` (`Pin 7`)**, always power your `DHT11` or `DHT22` 3-pin module's **`VCC` (`+`)** pin from **`3.3V` (`Pin 1`)**! Both `DHT11` and `DHT22` run happily at `3.3V`, keeping the `DATA` signal at a safe `3.3V` logic level for your Raspberry Pi.

![Project 6 Wiring: DHT11/DHT22 Sensor on GPIO 4 plus Analog SG90 Dial on GPIO 18](../../assets/manual/vec_proj6_weather_en.svg)
*Draw a `15°C .. 35°C` paper semicircle behind your `SG90` horn: every `1°C` rise rotates the physical needle by `9°` (`15°C = 0°`, `25°C = 90°`, `35°C = 180°`)!*

#### KlastScript Code (`/examples/en/weather_station.ks`)

```lua
-- Electronics Project 6: Weather Station + Analog SG90 Thermometer
let dht_pin = 4
let servo_pin = 18

-- Maps 15 C .. 35 C onto 0 .. 180 degrees on the servo dial
func temp_to_servo_angle(temp_c)
    let clamped = math_max(15, math_min(35, temp_c))
    return (clamped - 15) * 9
end

canvas_create(120, 64)
let last_temp = 0
let last_hum = 0
let valid_count = 0

for step in 1..=4 do
    let reading = dht_read(dht_pin, "DHT11")

    if reading == null then
        print("[Sample " + str(step) + "] Sensor unplugged or noisy — check GPIO 4!")
    else
        let temp_c = reading[0]
        let hum_pct = reading[1]
        last_temp = temp_c
        last_hum = hum_pct
        valid_count = valid_count + 1

        let needle = temp_to_servo_angle(temp_c)
        servo_angle(servo_pin, needle)

        print("Temp: " + str(temp_c) + " C | Humidity: " + str(hum_pct) + "% -> Servo: " + str(needle) + " deg")
        let bh = math_max(4, math_min(52, temp_c * 2))
        geo_rect(12 + (step - 1) * 26, 58 - bh, 16, bh)
    end
    sleep_ms(300)
end

if valid_count > 0 then
    canvas_show()
    dialog_msg(
        "Mochi Weather Station",
        "Air Temp: " + str(last_temp) + " C | Humidity: " + str(last_hum) + "%\n"
        + "Analog servo needle set to " + str(temp_to_servo_angle(last_temp)) + " degrees!"
    )
end
```

---

### Project 7: Pocket Music Box & 4-Key Mini-Piano (`music_box.ks`)

What actually *is* a musical note? When you pluck a guitar string, hum a tune, or press a piano key, you make the air vibrate back and forth in invisible **sound waves**! How fast those waves vibrate is called **frequency**, measured in **Hertz (`Hz`)**—vibrations per second:
- **Middle C (`C4`):** vibrates **`262` times every second** (`262 Hz`).
- **`D4`:** `294 Hz` &nbsp;•&nbsp; **`E4`:** `330 Hz` &nbsp;•&nbsp; **`F4`:** `349 Hz` &nbsp;•&nbsp; **`G4`:** `392 Hz` &nbsp;•&nbsp; **Concert `A4`:** `440 Hz`.

Inside KlastOS, `GpioActor` uses the Raspberry Pi's hardware **PWM** timer on **`GPIO 18`** to flex a **passive piezo buzzer's** thin metal diaphragm back and forth at the exact frequency you ask for:
- `tone(18, 262, 250)` plays `262 Hz` (`C4`) on `GPIO 18` for `250 ms` (yielding cooperatively so KlastOS stays responsive!) and silences the pin automatically afterward.
- `no_tone(18)` stops any active sound right away.

> [!TIP]
> **💡 Did You Know? — Passive vs. Active Buzzers!**
> Two little black cylinders in electronics kits look like identical twins, so check carefully! An **active** buzzer usually has a white paper sticker on top and black epoxy glue underneath—it only makes *one* fixed microwave-oven beep when given power. A **passive** piezo buzzer (often showing a green circuit board underneath and no white sticker) has no fixed internal oscillator, which means **your KlastScript code** gets to play any musical note from `50 Hz` bass rumbles up to `8,000 Hz` bird whistles!

#### Parts & Step-by-Step Wiring
- **Parts:** 1 × **Passive** piezo buzzer, 4 × tactile push-buttons, 4 × `10 kΩ` resistors (`Brown-Black-Orange-Gold`), jumper wires.
- **Step 1 (Power Rails):** Connect Pi **Pin 1 (`3.3V`)** to the breadboard's top red **`+` rail**, and Pi **Pin 6 (`GND`)** to the bottom blue **`-` rail**.
- **Step 2 (Piezo Buzzer):** Plug the buzzer's **`+` leg** (marked `+` on the cap, or slightly longer) into a breadboard column wired to **Pin 12 (`GPIO 18`)**, and its **`-` leg** to the blue **`GND` rail**.
- **Step 3 (4 Piano Keys):** Straddle 4 push-buttons across the central ravine. Wire the left leg of each button to the top **`3.3V` rail**. Wire the right leg of each button to **`GPIO 17` (`C4`), `GPIO 27` (`D4`), `GPIO 22` (`E4`), and `GPIO 23` (`G4`)**, with a **`10 kΩ` pull-down resistor** from each right leg down to the **`GND` rail** so unpressed keys read a rock-steady `0`.

![Project 7 Wiring: Piezo Buzzer on GPIO 18 and 4-Key Mini-Piano](../../assets/manual/vec_proj7_music_box_en.svg)
*One passive buzzer on `GPIO 18` + four pull-down push-buttons on `GPIO 17, 27, 22, 23` give you both a programmable music box and a live 4-note breadboard keyboard!*

#### KlastScript Code (`/examples/en/music_box.ks`)

Notice how we store Beethoven's *Ode to Joy* in **two parallel Lists**—`notes` for each musical pitch (`Hz`) and `durations` for each note's rhythm (`ms`)! Run `run /examples/en/music_box.ks`:

```lua
-- Electronics Project 7: Pocket Music Box & 4-Key Mini-Piano
let buzzer_pin = 18

let key_pins  = [17, 27, 22, 23]
let key_names = ["C4", "D4", "E4", "G4"]
let key_freqs = [262, 294, 330, 392]

for i in 0..len(key_pins) do
    gpio_mode(key_pins[i], "INPUT")
end

-- Beethoven's Ode to Joy stored in parallel Lists: notes (Hz) & durations (ms)
let notes = [
    330, 330, 349, 392, 392, 349, 330, 294,
    262, 262, 294, 330, 330, 294, 294
]
let durations = [
    220, 220, 220, 220, 220, 220, 220, 220,
    220, 220, 220, 220, 330, 110, 400
]

func play_melody(note_list, dur_list)
    for i in 0..len(note_list) do
        if note_list[i] == 0 then
            no_tone(buzzer_pin)
            sleep_ms(dur_list[i])
        else
            tone(buzzer_pin, note_list[i], dur_list[i])
        end
        sleep_ms(35)
    end
    no_tone(buzzer_pin)
end

let playing = true
while playing do
    let mode = dialog_choice(
        "Pocket Music Box (GPIO 18)",
        "Choose a musical mode:",
        [
            "Play Preset Melody (Ode to Joy)",
            "Live 4-Key Breadboard Piano (60 scans)",
            "Exit Music Box"
        ]
    )

    if mode == 0 then
        play_melody(notes, durations)
        dialog_msg("Bravo!", "Parallel Lists stored every pitch (Hz) and duration (ms)!")
    elseif mode == 1 then
        print("Press buttons on GPIO 17 (C4), 27 (D4), 22 (E4), or 23 (G4)!")
        for tick in 1..=60 do
            for k in 0..len(key_pins) do
                if gpio_read(key_pins[k]) == 1 then
                    print("  Key " + key_names[k] + " (" + str(key_freqs[k]) + " Hz)")
                    tone(buzzer_pin, key_freqs[k], 140)
                end
            end
            sleep_ms(50)
        end
        no_tone(buzzer_pin)
    else
        no_tone(buzzer_pin)
        playing = false
    end
end
```

---

### Project 8: Ultrasonic Bat-Radar (`ultrasonic_radar.ks`)

How does a bat zip through a pitch-black cave without bumping into walls, or a submarine map the ocean floor in total darkness? Both use **echolocation** (*sonar*)! They send out a brief sound pulse and measure the tiny fraction of a second it takes for the echo to bounce off an obstacle and return.

> [!TIP]
> **💡 Did You Know? — Why Can't We Hear the `HC-SR04` Chirp?**
> Human ears hear frequencies from about `20 Hz` up to `20,000 Hz` (`20 kHz`). Both cave bats and the **`HC-SR04` sensor** chirp at **`40,000 Hz` (`40 kHz`)**—twice as high as human hearing! Look at the two silver mesh cylinders on the front of the module: **`T` (Transmitter)** fires an invisible 8-wave ultrasonic burst when KlastOS pulses `TRIG`, and **`R` (Receiver)** listens for the returning bounce on `ECHO`.

#### The Physics Distance Formula Behind `ultrasonic_cm(trig, echo)`
Sound travels through room air at roughly **`343 meters per second`** (`0.0343 cm` per microsecond). Because the sound wave has to travel **out to the object AND back again** (twice the one-way distance!), we divide by `2`:
$$\text{distance} = \frac{\text{speed of sound} \times \text{time}}{2} \approx \frac{\text{time in }\mu\text{s}}{58}$$
`GpioActor` measures that microsecond echo pulse inside the kernel (with a `< 30 ms` safety timeout so an open room never freezes your Pi!) and returns the distance in centimeters (`2..400 cm`), or `null` when nothing is in range!

> [!IMPORTANT]
> **🛟 Safety Net — Why `ECHO` Needs a `1 kΩ + 2 kΩ` Voltage Divider!**
> Look closely at the green card on the right of the wiring diagram before powering on! The `HC-SR04` module runs on **`5V`** power (`Pin 2`), so its `ECHO` pin outputs a **`5V`** pulse—which is too high for a Raspberry Pi's **`3.3V`** GPIO inputs and could damage the pin!
>
> **Never wire `HC-SR04` `ECHO` straight to a Raspberry Pi pin.** Instead, build a 2-resistor **voltage divider** across three breadboard rows:
> 1. Plug the `ECHO` wire into one leg of **`R1 = 1 kΩ`** (`Brown-Black-Red-Gold`).
> 2. Plug the other leg of `R1` into a shared middle breadboard row together with one leg of **`R2 = 2 kΩ`** (`Red-Black-Red-Gold`, *or two `1 kΩ` resistors placed end-to-end in series!*), and connect the bottom leg of `R2` to **`GND`**.
> 3. Wire that **shared middle row** (between `R1` and `R2`) to **`GPIO 25` (`Pin 22`)**! Because $5\text{ V} \times \frac{2\text{ k}\Omega}{1\text{ k}\Omega + 2\text{ k}\Omega} = 3.33\text{ V}$, your Raspberry Pi receives a gentle, 100% safe `3.3V` signal! *(Meanwhile, `TRIG` on `GPIO 24` is an **output** from the Pi, and `HC-SR04` happily accepts a `3.3V` trigger pulse directly.)*

![Project 8 Wiring: HC-SR04 Ultrasonic Sensor and 1k + 2k Voltage Divider](../../assets/manual/vec_proj8_ultrasonic_radar_en.svg)
*`TRIG` (`GPIO 24`) triggers the sonar chirp directly, while `ECHO` steps down from `5V` to `3.33V` through `R1 (1 kΩ) + R2 (2 kΩ)` into `GPIO 25`. Optional: mount the `HC-SR04` on top of your `SG90` servo (`GPIO 18`) so it sweeps across angles like a real radar turret!*

> [!TIP]
> **💡 Did You Know? — Picking a Power Bank for Portable Radar Runs (Pi 3 vs. Pi Zero W)!**
> Want to carry your Ultrasonic Bat-Radar around the room on battery power? Because a quad-core **Raspberry Pi 3 B / B+** (plus its onboard 4-port USB & Ethernet chip) draws noticeably more idle power (`~400–500 mA`) than a ultra-frugal **Pi Zero W** (`~120–150 mA`), a standard **`5,000+ mAh` (`2A+`) `5V` USB power bank** is ideal for running a portable Pi 3 radar turret smoothly with hours of battery life!

#### KlastScript Code (`/examples/en/ultrasonic_radar.ks`)

This script combines `ultrasonic_cm(24, 25)` and `servo_angle(18, deg)` with our Chapter 8–9 **`geo_*` TUI Canvas** (`geo_axes`, `geo_circle`, `geo_line`, `geo_point`) to draw a sweeping radar scope with `30 cm` and `60 cm` range rings! Run `run /examples/en/ultrasonic_radar.ks`:

```lua
-- Electronics Project 8: Ultrasonic Bat-Radar (HC-SR04 + Divider + SG90)
let trig_pin  = 24
let echo_pin  = 25
let servo_pin = 18

-- 5 sweep angles (30..150 deg) & Cartesian unit vectors (x100, +Y points up!)
let angles = [30, 60, 90, 120, 150]
let dir_x  = [-87, -50, 0, 50, 87]
let dir_y  = [50, 87, 100, 87, 50]

canvas_create(120, 68)
geo_axes(60, 62, 18)
-- Draw 30 cm and 60 cm semicircular radar range rings around origin (0, 0)
geo_circle(0, 0, 27)
geo_circle(0, 0, 54)

let closest_cm  = 999
let closest_deg = 90

for i in 0..len(angles) do
    let deg = angles[i]
    servo_angle(servo_pin, deg)
    sleep_ms(120)

    let dist = ultrasonic_cm(trig_pin, echo_pin)
    if dist == null then
        print("Angle " + str(deg) + " deg -> clear sky (> 400 cm)")
    else
        print("Angle " + str(deg) + " deg -> obstacle at " + str(dist) + " cm")
        if dist < closest_cm then
            closest_cm = dist
            closest_deg = deg
        end

        let r_px = math_min(54, math_max(8, (dist * 54) / 60))
        let x = (dir_x[i] * r_px) / 100
        let y = (dir_y[i] * r_px) / 100

        geo_line(0, 0, x, y)
        geo_point(x, y, str(dist) + "cm")
    end
end

servo_angle(servo_pin, 90)
canvas_show()

if closest_cm < 999 then
    dialog_msg(
        "Bat-Radar Scan Complete",
        "Closest object at " + str(closest_cm) + " cm (angle " + str(closest_deg) + " deg)!"
    )
else
    dialog_msg(
        "Bat-Radar Scan Complete",
        "No obstacles within 400 cm. Check TRIG (GPIO 24) and 1k+2k ECHO divider (GPIO 25)."
    )
end
```

---

### Project 9: Secret Room Intruder Alarm with File Logging (`room_alarm.ks`)

Want to know if someone sneaks into your room to borrow your LEGO bricks while you're at school? Let's build a real **Smart Room Security System** that flashes a red warning LED, sounds a two-tone police siren, and records a permanent detective log onto the microSD card!

> [!TIP]
> **💡 Did You Know? — How Does a `PIR` Sensor Spot Warm Humans in the Dark?**
> Every warm-blooded creature—people, cats, and dogs!—glows softly with invisible **infrared heat**. Unlike our ultrasonic bat-radar, a **PIR** (*Passive Infrared*) sensor like the **`HC-SR501`** emits zero waves of its own ("passive" means it only listens!). Its faceted white plastic golf-ball cap is a **Fresnel lens** (named after physicist Augustin-Jean Fresnel, who invented stepped lighthouse lenses) that focuses infrared warmth from different zones of your room onto two tiny heat-difference crystals. When someone walks across those zones, the infrared balance shifts and `OUT` jumps to `1`!

#### State Machines & Persistent SD Card Logging
1. **A 3-State Machine (`ARMED` $\rightarrow$ `TRIGGERED` $\rightarrow$ `COOLDOWN`):** Real embedded engineers organize security systems as a **state machine**—like a castle guard who is always in one clear state at a time:
   - **`"ARMED"`:** Quietly watching `GPIO 17`. As soon as motion equals `1`, transition to `"TRIGGERED"`!
   - **`"TRIGGERED"`:** Append an event line to `/alarm_log.txt`, flash the red LED (`GPIO 27`) + sound the `880 Hz / 660 Hz` two-tone siren (`GPIO 18`), then switch to `"COOLDOWN"`.
   - **`"COOLDOWN"`:** Pause briefly while the PIR sensor settles so a single footstep doesn't write 50 duplicate alerts, then re-arm cleanly back to `"ARMED"`!
2. **File Persistence (`file_append` & `file_read`):** Ordinary variables vanish from RAM when you unplug power. Calling `file_append("/alarm_log.txt", entry)` sends an IPC message to KlastOS's **`StorageActor`**, appending your log permanently onto the FAT32 microSD card—just like an airplane's black-box flight recorder! You can inspect it anytime in the terminal with `cat /alarm_log.txt`.

> [!IMPORTANT]
> **🛟 Safety Net — Good News About `HC-SR501` Voltage & Dome Labels!**
> Even though the `HC-SR501` PIR module takes **`5V`** power on its `VCC` pin (`Pin 4`), it has its own tiny onboard `3.3V` regulator chip! That means its middle **`OUT` pin natively outputs a safe `3.3V` logic signal**—you can wire `OUT` straight into **`GPIO 17` (`Pin 11`)** with no voltage divider required. *(Tip: `HC-SR501` pin order varies by manufacturer, so gently pop off the white plastic Fresnel dome first to read the `VCC`, `OUT`, and `GND` silkscreen labels printed right on the green PCB!)*

![Project 9 Wiring: HC-SR501 PIR Sensor, Red LED, Buzzer and SD Card Logger](../../assets/manual/vec_proj9_room_alarm_en.svg)
*Complete security station: `HC-SR501` motion input on `GPIO 17`, red LED + `220 Ω` resistor on `GPIO 27`, passive siren buzzer on `GPIO 18`, and persistent event logging to `/alarm_log.txt`.*

> [!TIP]
> **💡 Did You Know? — Battery Patrol Runtime on Pi 3 vs. Pi Zero W!**
> If you place your Room Intruder Alarm on a bookshelf away from wall outlets, remember the idle power difference between boards: a **Pi Zero W** sips so little electricity that even a small `2,000 mAh` charger runs it for many hours, whereas a **Raspberry Pi 3 B / B+** draws higher baseline current even while quietly watching `GPIO 17`. Pair a Pi 3 B/B+ with a **`5,000+ mAh` `5V` USB power bank** so your secret detective alarm stays on guard all afternoon!

#### KlastScript Code (`/examples/en/room_alarm.ks`)

Includes both a **Live PIR Guard Mode** and a **Simulated Intruder Drill** so you can test the two-tone siren, state transitions, and `/alarm_log.txt` immediately in QEMU too! Run `run /examples/en/room_alarm.ks`:

```lua
-- Electronics Project 9: Secret Room Intruder Alarm + SD File Logging
let pir_pin    = 17
let led_pin    = 27
let buzzer_pin = 18
let log_path   = "/alarm_log.txt"

gpio_mode(pir_pin, "INPUT")
gpio_mode(led_pin, "OUTPUT")
gpio_write(led_pin, 0)

func sound_siren_and_flash()
    for cycle in 1..=3 do
        gpio_write(led_pin, 1)
        tone(buzzer_pin, 880, 110)
        gpio_write(led_pin, 0)
        tone(buzzer_pin, 660, 110)
    end
    no_tone(buzzer_pin)
    gpio_write(led_pin, 0)
end

let mode = dialog_choice(
    "Mochi Room Alarm",
    "Select alarm operating mode:",
    [
        "Guard Room with Live PIR Sensor (GPIO 17)",
        "Run Simulated Intruder Drill (Test Siren & /alarm_log.txt)"
    ]
)

let state = "ARMED"
let events_logged = 0
let max_ticks = 20
if mode == 1 then
    max_ticks = 6
end

for tick in 1..=max_ticks do
    let motion = gpio_read(pir_pin)
    if mode == 1 and (tick == 2 or tick == 5) then
        motion = 1
    end

    if state == "ARMED" then
        print("[Tick " + str(tick) + "] State: ARMED (watching GPIO 17...)")
        if motion == 1 then
            state = "TRIGGERED"
        end
    end

    if state == "TRIGGERED" then
        events_logged = events_logged + 1
        let entry = "[Alarm #" + str(events_logged) + "] Motion on GPIO 17 (tick " + str(tick) + ")\n"
        file_append(log_path, entry)
        sound_siren_and_flash()
        state = "COOLDOWN"
    elseif state == "COOLDOWN" then
        print("[Tick " + str(tick) + "] State: COOLDOWN (re-arming...)")
        state = "ARMED"
    end

    sleep_ms(120)
end

let saved_log = file_read(log_path)
if saved_log != null then
    print("--- Contents of " + log_path + " ---")
    print(saved_log)
end

dialog_msg(
    "Patrol Finished",
    "Events logged: " + str(events_logged) + " -> saved in " + log_path + "!"
)
```

---

### Project 10: Automatic Smart Streetlight & Object Counter (`smart_lamp.ks`)

Have you ever wondered how city streetlights know the exact moment dusk falls—turning on earlier on cloudy winter afternoons and later on bright summer evenings—or how a factory conveyor belt counts every juice bottle zooming past? Both inventions use an **optical light sensor**!

#### From Smooth Analog Light to Crisp Digital `0` and `1`
At the tip of your sensor module sits a **photoresistor** (**`LDR`** — *Light-Dependent Resistor*) with a tiny zig-zag track inside:
- In **bright daylight**, photons knock electrons loose inside the zig-zag track, so its electrical resistance drops low (a few hundred Ohms).
- In **darkness** (or when a shadow blocks the light!), its resistance climbs sky-high (hundreds of thousands of Ohms!).

There is just one puzzle: brightness changes *smoothly* (*analog*), whereas a Raspberry Pi's GPIO pins only understand crisp digital **`0` (`0V`)** or **`1` (`3.3V`)**! That is why the module includes a tiny 8-leg **`LM393` comparator chip** and a **blue potentiometer** with a brass screw:
1. You turn the tiny screw to pick your exact brightness threshold.
2. The `LM393` chip continuously compares the LDR's analog voltage against your screw setting:
   - **Bright light** $\rightarrow$ outputs **`DO = 0`** (and lights a tiny green indicator LED on the module).
   - **Darkness / Beam broken** $\rightarrow$ flips **`DO = 1`** cleanly in microseconds so `gpio_read(22)` can read it!

> [!TIP]
> **💡 Did You Know? — Why Object Counters Watch for a "Rising Edge" (`0` $\rightarrow$ `1`)!**
> Suppose a marble rolls slowly in front of your light sensor for `300 ms`, while your `for` loop checks `gpio_read(22)` every `60 ms`. If your code added `+ 1` every time `blocked == 1`, that *one* slow marble would be counted **5 times**! Instead, real engineers remember `prev_blocked` from the previous scan and only add `+ 1` when `blocked == 1 and prev_blocked == 0`—the exact instant brightness transitions from clear (`0`) to blocked (`1`), called a **rising edge**!

> [!IMPORTANT]
> **🛟 Safety Net — Power Your `LM393` Module from `3.3V` (Pin 1)!**
> Always wire the `LM393` module's **`VCC`** pin to **`3.3V` (`Pin 1`)**, **not** `5V`! The `LM393` comparator runs great at `3.3V` and guarantees that its digital output **`DO`** never exceeds `3.3V` on **`GPIO 22` (`Pin 15`)**. *(If your module has 4 pins instead of 3, simply leave the extra `AO` analog pin unconnected and use `VCC`, `GND`, and `DO`.)*

![Project 10 Wiring: LM393 LDR Light Sensor on GPIO 22 and Smart LED on GPIO 17](../../assets/manual/vec_proj10_smart_lamp_en.svg)
*`LM393` LDR light sensor powered at `3.3V` with `DO` wired to `GPIO 22`, paired with a warm streetlight LED + `220 Ω` resistor on `GPIO 17`.*

#### KlastScript Code (`/examples/en/smart_lamp.ks`)

Choose **Mode 1** at startup for an energy-saving automatic streetlight, or shine a small flashlight at the LDR and choose **Mode 2** to count marbles or fingers breaking the beam! Run `run /examples/en/smart_lamp.ks`:

```lua
-- Electronics Project 10: Automatic Smart Streetlight & Object Counter
let ldr_pin = 22
let led_pin = 17

gpio_mode(ldr_pin, "INPUT")
gpio_mode(led_pin, "OUTPUT")
gpio_write(led_pin, 0)

let mode = dialog_choice(
    "Smart LDR Sensor (GPIO 22)",
    "Choose an operating mode for your LM393 light sensor:",
    [
        "Mode 1: Automatic Smart Streetlight (ON in dark)",
        "Mode 2: Beam-Break Object Counter (count passing items)"
    ]
)

if mode == 0 then
    print("Shade the LDR with your hand to simulate nightfall...")
    for step in 1..=25 do
        if gpio_read(ldr_pin) == 1 then
            gpio_write(led_pin, 1)
            print("[Scan " + str(step) + "] DARK (DO=1)   -> Streetlight ON")
        else
            gpio_write(led_pin, 0)
            print("[Scan " + str(step) + "] BRIGHT (DO=0) -> Streetlight OFF")
        end
        sleep_ms(200)
    end
    gpio_write(led_pin, 0)
    dialog_msg(
        "Streetlight Patrol Done",
        "Tip: Turn the blue screw on the LM393 module to tune dusk sensitivity!"
    )
else
    print("Wave a hand or roll a marble past the LDR light beam...")
    let count = 0
    let prev_blocked = gpio_read(ldr_pin)

    for step in 1..=60 do
        let blocked = gpio_read(ldr_pin)
        -- Rising-edge detection (0 -> 1) counts each object once!
        if blocked == 1 and prev_blocked == 0 then
            count = count + 1
            print("  >>> Beam broken! Object #" + str(count) + " counted!")
            gpio_write(led_pin, 1)
            sleep_ms(70)
            gpio_write(led_pin, 0)
        end
        prev_blocked = blocked
        sleep_ms(60)
    end

    gpio_write(led_pin, 0)
    dialog_msg(
        "Object Counter Result",
        "Total objects counted across the light beam: " + str(count)
    )
end
```

---

### Project 11: Standalone Pocket Weather & Radar Console on Mini OLED (`pocket_oled.ks`)

For the **grand finale** of Chapter 12, let's cut the cord to the big desktop monitor and build a **completely standalone, battery-powered pocket gadget**! By combining a crisp **`0.96"` `128×64` I2C OLED display (`SSD1306`)**, our **`DHT11`/`DHT22` air sensor**, and a **page-switch push-button**, your Raspberry Pi becomes a handheld weather & radar console complete with graphical bar gauges and a pixel-art **Mochi** mascot!

#### How the 2-Wire `I2C` Bus & `(x, y)` OLED Pixels Work
1. **The 2-Wire `I2C` Highway (`SDA` + `SCL`):** An `SSD1306` screen has **`128 × 64 = 8,192` individual pixels**—imagine trying to wire 8,192 pins! Instead, the display talks over **`I2C`** (*Inter-Integrated Circuit*) using just **two signal wires**:
   - **`SDA` (`GPIO 2`, Pin 3 — *Serial Data*):** Carries bytes of pixel data back and forth.
   - **`SCL` (`GPIO 3`, Pin 5 — *Serial Clock*):** Ticks `400,000` times per second (`400 kHz`) like a conductor's baton so both chips stay in perfect rhythm!
   - Every chip on an I2C bus has its own 7-bit postal address (`SSD1306` uses **`0x3C`**), allowing dozens of different sensors and screens to share the exact same two wires!
2. **Drawing on a `128×64` Pixel Grid:**
   - Pixel **`(0, 0)`** is the **top-left corner**: `x` grows right (`0..127`) and `y` grows downward (`0..63`).
   - Build your whole frame in memory first with `oled_clear()`, `oled_text(x, y, s)` (`8×8` font), and `oled_rect(x, y, w, h, filled)` (`false` = outline box, `true` = solid pixel block), then call **`oled_show()`** once to blast all `1,024` bytes to the screen in a single flicker-free burst!

> [!TIP]
> **💡 Did You Know? — Why `OLED` Screens Glow Like Tiny Stars Without a Backlight!**
> Regular TV and laptop LCD screens need a bright white backlight lamp shining behind the entire rectangle—even when showing a mostly dark screen. In an **OLED** (*Organic Light-Emitting Diode*) panel, every single microscopic pixel is its own self-glowing LED! Black pixels turn **completely OFF** and draw zero current, which gives OLEDs infinite contrast and lets your Raspberry Pi + OLED run for hours from a small `5V` USB pocket power bank!

> [!IMPORTANT]
> **🛟 Safety Net — Check `GND` vs. `VCC` Pin Order on Your `0.96"` OLED!**
> Different factories print the 4 pins on `0.96"` `SSD1306` I2C OLED modules in two different orders: some boards read **`GND – VCC – SCL – SDA`**, while others read **`VCC – GND – SCL – SDA`**! Always read the four tiny words printed right on the front of your OLED glass PCB before plugging in jumper wires, and power **`VCC`** from **`3.3V` (`Pin 1`)**.

![Project 11 Wiring: 0.96-inch I2C OLED on GPIO 2/3, DHT11 on GPIO 4, and Page Button on GPIO 23](../../assets/manual/vec_proj11_pocket_oled_en.svg)
*Complete standalone pocket console: `SSD1306` `128×64` I2C OLED on `GPIO 2` (`SDA`) & `GPIO 3` (`SCL`), `DHT11` weather sensor on `GPIO 4`, and page-toggle push-button + `10 kΩ` pull-down on `GPIO 23`.*

> [!TIP]
> **💡 Did You Know? — Powering Your Standalone Console (Pi 3 Headroom vs. Pi Zero Portability)!**
> Building this console on a **Raspberry Pi 3 B / B+** with a **`5V / 2.5A` wall supply** (or a **`5,000+ mAh`, `2A+` USB power bank**) gives you extra `5V` current headroom if you also attach the `HC-SR04` sonar and an `SG90` radar servo! On a **Pi Zero / Zero 2 W**, avoid weak `500 mA` laptop USB ports when driving extra `5V` modules—use a **`2A+` `5V` USB power bank** or dedicated wall adapter so sudden load peaks never reset your pocket console.

#### KlastScript Code (`/examples/en/pocket_oled.ks`)

Notice that this script starts drawing onto the `0.96"` OLED **immediately** without waiting for a keyboard dialog—so it works 100% standalone on a USB battery pack (and in QEMU, `oled_show()` prints a live `64×16` ASCII preview of your screen in the console!). Press the button on **`GPIO 23`** anytime to flip between **Page 1/2 (Weather & Temp Gauge)** and **Page 2/2 (Radar & Humidity Gauge)**! Run `run /examples/en/pocket_oled.ks`:

```lua
-- Electronics Project 11: Standalone Pocket Weather & Radar Console on Mini OLED
let dht_pin = 4
let btn_pin = 23

gpio_mode(btn_pin, "INPUT")
oled_init()

-- Cute 24x24 pixel-art Mochi mascot icon drawn with oled_rect()
func draw_mochi_icon(mx, my)
    oled_rect(mx + 2, my, 4, 3, true)
    oled_rect(mx + 2, my + 3, 6, 3, true)
    oled_rect(mx + 18, my, 4, 3, true)
    oled_rect(mx + 16, my + 3, 6, 3, true)
    oled_rect(mx + 1, my + 6, 22, 18, false)
    oled_rect(mx + 6, my + 11, 3, 3, true)
    oled_rect(mx + 15, my + 11, 3, 3, true)
    oled_rect(mx + 11, my + 15, 2, 2, true)
    oled_rect(mx + 8, my + 19, 8, 2, true)
end

func render_oled_page(page, temp_c, hum_pct, radar_cm)
    oled_clear()
    oled_rect(0, 0, 128, 64, false)
    oled_rect(2, 13, 124, 1, true)
    draw_mochi_icon(98, 17)

    if page == 0 then
        oled_text(4, 3, "MOCHI POCKET 1/2")
        oled_text(4, 18, "Temp: " + str(temp_c) + "°C")
        oled_text(4, 30, "Hum : " + str(hum_pct) + "%")
        let bar_w = math_max(4, math_min(80, temp_c * 2))
        oled_rect(4, 46, 84, 11, false)
        oled_rect(6, 48, bar_w, 7, true)
        oled_text(100, 48, "OK!")
    else
        oled_text(4, 3, "RADAR & HUM  2/2")
        if radar_cm == null then
            oled_text(4, 18, "Sonar: standby")
        else
            oled_text(4, 18, "Sonar: " + str(radar_cm) + " cm")
        end
        oled_text(4, 30, "Humid: " + str(hum_pct) + "% RH")
        let h_bar = math_max(4, math_min(80, (hum_pct * 80) / 100))
        oled_rect(4, 46, 84, 11, false)
        oled_rect(6, 48, h_bar, 7, true)
        oled_text(98, 48, "BTN")
    end

    oled_show()
end

let page     = 0
let temp_c   = 22
let hum_pct  = 48
let prev_btn = 0

for cycle in 1..=8 do
    let sample = dht_read(dht_pin, "DHT11")
    if sample != null then
        temp_c  = sample[0]
        hum_pct = sample[1]
    end
    let radar_cm = ultrasonic_cm(24, 25)
    render_oled_page(page, temp_c, hum_pct, radar_cm)

    for poll in 1..=5 do
        let btn = gpio_read(btn_pin)
        if btn == 1 and prev_btn == 0 then
            page = 1 - page
            render_oled_page(page, temp_c, hum_pct, radar_cm)
        end
        prev_btn = btn
        sleep_ms(70)
    end
end
```

---

### Answers to Section 12.2 Resistor Reading Challenge

How many did you crack?
1. **Resistor A (`Orange – Orange – Brown – Gold`):** `3` and `3`, times `10` (`1 zero`) = **`330 Ω`** *(another great LED protector!)*
2. **Resistor B (`Yellow – Violet – Red – Gold`):** `4` and `7`, times `100` (`2 zeros`) = **`4,700 Ω` (`4.7 kΩ`)** *(classic DHT sensor pull-up value!)*
3. **Resistor C (`Brown – Black – Red – Gold`):** `1` and `0`, times `100` (`2 zeros`) = **`1,000 Ω` (`1 kΩ`)**

---

# Appendix: KlastScript Quick Reference Cheat Sheet

> [!TIP]
> **💡 Did You Know? — Your 1-Page Pilot's Card!**
> Keep this cheat sheet next to your keyboard! Every `KlastWM` shortcut, file command, arcade game, keyword, dialog window, `geo_*` tool, and electronics `gpio_*` command in **KlastScript v0.1 "Mochi"** is summarized right here.

### 1. `KlastWM`, Files, Terminal, `KlastEdit` & Classic Arcade

| Action | Command or Key |
| :--- | :--- |
| Switch window focus / Monocle zoom | **`Alt+Tab`** *(focus)* &nbsp;•&nbsp; **`Alt+M`** *(full-screen Monocle)* |
| Open terminal / Close active window | **`Alt+Enter`** *(terminal)* &nbsp;•&nbsp; **`Alt+Q`** *(close window)* |
| List, view, or create folders/files | `ls` &nbsp;•&nbsp; `ls /examples/en` &nbsp;•&nbsp; `cat file.txt` &nbsp;•&nbsp; `mkdir /my_lab` |
| Copy or delete a file | `cp a.ks backup.ks` &nbsp;•&nbsp; `rm backup.ks` |
| System badge & Built-in Arcade | `klastfetch` &nbsp;•&nbsp; `games` &nbsp;•&nbsp; `snake` &nbsp;•&nbsp; `tetris` &nbsp;•&nbsp; `pong` &nbsp;•&nbsp; `batty` |
| Open code editor | `edit my_program.ks` (`i` insert, `Esc` normal, `:wq` save & quit) |
| Run `.ks` script or live REPL | `run my_program.ks` &nbsp;•&nbsp; `repl` &nbsp;•&nbsp; **`Ctrl+C`** *(stop script)* |

---

### 2. Core Language Syntax & Operators

| Concept | KlastScript Syntax | Explanation |
| :--- | :--- | :--- |
| **Comment** | `-- note for humans` | Ignored by KlastScript |
| **Create / update variable** | `let age = 11` &nbsp;•&nbsp; `age = age + 1` | Creates or updates a memory box |
| **Data types** | `42`, `"text"`, `true`/`false`, `[1, 2]`, `null` | `Int`, `String`, `Bool`, `List`, `Null` |
| **Math & comparisons** | `+ - * / %` &nbsp;•&nbsp; `== != < > <= >=` | Integer arithmetic & boolean tests |
| **Logic** | `and`, `or`, `not` | Combine or invert `true`/`false` |
| **Decision (`if`)** | `if c1 then ... elseif c2 then ... else ... end` | Runs first matching branch |
| **Loops (`while` / `for`)** | `while c do ... end` &nbsp;•&nbsp; `for i in 1..=10 do ... end` | Repeat while true or over range/list |
| **Function (`func`)** | `func add(a, b) return a + b end` | Reusable mini-machine |

---

### 3. Console, Lists, Math, TUI Dialogs & Timing

| Function | Returns | What It Does |
| :--- | :---: | :--- |
| `print(x)` | `Null` | Prints text or value to terminal |
| `input(p)` / `input_num(p)` | `String`/`Int` | Reads typed line / validated integer |
| `dialog_msg(title, msg)` | `Null` | Framed TUI message box with `[ OK ]` |
| `dialog_ask(title, q)` | `String` | Framed TUI text-input box |
| `dialog_choice(t, q, list)` | `Int` | Arrow-key menu; returns `0..len-1` |
| `str(val)` / `int(val)` | `String`/`Int` | Converts value to text / integer |
| `len(x)` / `push(list, v)` | `Int`/`List` | Length of list/string / Appends item |
| `rand_int(min, max)` | `Int` | Random integer from `min` to `max` |
| `math_abs(n)` / `math_sqrt(n)` | `Int` | Absolute value $|n|$ / Integer $\lfloor\sqrt{n}\rfloor$ |
| `math_min(a, b)` / `math_max(a, b)` | `Int` | Smaller / Larger of two integers |
| `file_write(p, s)` / `file_append(p, s)` | `Bool` | Creates or appends text to SD card file `p` |
| `file_read(p)` | `String`/`Null` | Reads SD card text file `p` (or `null` if missing) |
| `sleep_ms(ms)` | `Null` | Cooperative pause in milliseconds (`1000` = 1s) |

---

### 4. Plane Geometry & Canvas Commands (`canvas_*` & `geo_*`)

| Function | What It Does |
| :--- | :--- |
| `canvas_create(w, h)` / `canvas_show()` | Creates `w × h` Braille/ASCII canvas & renders it |
| `canvas_open(title)` | Opens a live companion pixel window in `KlastWM` |
| `geo_axes(ox, oy, step)` / `geo_point(x, y, lbl)` | Draws Cartesian `(X, Y)` axes / Labeled point |
| `geo_line(x1, y1, x2, y2)` / `geo_rect(x, y, w, h)` | Draws line segment / Rectangle of size `w × h` |
| `geo_triangle(x1,y1, x2,y2, x3,y3)` / `geo_circle(cx,cy,r)` | Draws triangle / Circle of radius `r` |
| `geo_distance(...)` / `geo_triangle_area(...)` | Computes segment distance / Triangle area |

---

### 5. Electronics, GPIO, Audio, Servo & Sensors (`GpioActor`)

| Function / CLI | Returns | What It Does |
| :--- | :---: | :--- |
| `gpio_mode(pin, "OUTPUT")` | `Null` | Configures safe BCM `pin` as `"OUTPUT"` or `"INPUT"` |
| `gpio_write(pin, 1)` | `Null` | Sets output `pin` HIGH (`1` = `3.3V`) or LOW (`0` = `0V`) |
| `gpio_read(pin)` | `Int` | Reads digital level `0` or `1` on `pin` |
| `servo_angle(18, deg)` | `Int` | Drives `50 Hz` servo PWM (`0..180°`) on `GPIO 18` or `GPIO 12` |
| `tone(18, hz, ms)` / `no_tone(18)` | `Null` | Plays `50..8000 Hz` piezo note on `GPIO 12, 13, 18, 19` / Silences |
| `dht_read(4, "DHT11")` | `List`/`Null` | Reads `[temp_c, humidity_pct]` from `"DHT11"`/`"DHT22"` (or `null`) |
| `ultrasonic_cm(trig, echo)` | `Int`/`Null` | Measures `HC-SR04` echo distance in `cm` (`2..400`, or `null`) |
| `oled_init()` / `oled_clear()` | `Bool`/`Null` | Initializes `128×64` I2C `SSD1306` OLED (`GPIO 2/3`) / Clears buffer |
| `oled_text(x, y, s)` / `oled_show()` | `Null` | Draws `8×8` text (`oled_rect`, `oled_line` too) & flushes to OLED |
| `gpio status` *(in shell)* | — | Displays live 40-pin `GpioActor` modes, levels & transitions |
