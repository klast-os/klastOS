-- SPDX-License-Identifier: GPL-3.0-only
-- ============================================================================
-- Project 4: Rolling the Dice — 1 Die ASCII Pips & 2 Dice Probability Lab
-- Run inside KlastOS with: run /examples/en/dice.ks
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
