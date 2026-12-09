-- SPDX-License-Identifier: GPL-3.0-only
-- KlastScript Example: 2D Graphics Window in KlastWM
-- Run inside KlastOS with: run /examples/en/canvas.ks

canvas_open("Mochi Rainbow Bars")
canvas_clear(0x0D1117)

canvas_text(24, 18, "KlastScript 2D Canvas Studio", 0x38BDF8)
canvas_text(24, 38, "Pure actor DrawList messages -> CompositorActor!", 0x9FB1C6)

let palette = [0x38BDF8, 0x34D399, 0xFBBF24, 0xF87171, 0xA78BFA]
for i in 0..len(palette) do
    let x = 24 + i * 76
    let bar_h = 44 + i * 24
    let y = 210 - bar_h
    canvas_rect(x, y, 58, bar_h, palette[i])
    canvas_border(x, y, 58, bar_h, 0xF0F6FC)
    canvas_text(x + 14, 218, "#" + str(i + 1), 0xF0F6FC)
end

print("Drew a 2D canvas window in KlastWM!")
