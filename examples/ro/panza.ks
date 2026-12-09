-- SPDX-License-Identifier: GPL-3.0-only
-- Exemplu KlastScript: Fereastră Grafică 2D în KlastWM
-- Rulează în KlastOS cu: run /examples/ro/panza.ks

canvas_open("Barele Curcubeu ale lui Mochi")
canvas_clear(0x0D1117)

canvas_text(24, 18, "Atelierul de Desen 2D KlastScript", 0x38BDF8)
canvas_text(24, 38, "Mesaje DrawList trimise către CompositorActor!", 0x9FB1C6)

let paleta = [0x38BDF8, 0x34D399, 0xFBBF24, 0xF87171, 0xA78BFA]
for i in 0..len(paleta) do
    let x = 24 + i * 76
    let inaltime_bara = 44 + i * 24
    let y = 210 - inaltime_bara
    canvas_rect(x, y, 58, inaltime_bara, paleta[i])
    canvas_border(x, y, 58, inaltime_bara, 0xF0F6FC)
    canvas_text(x + 14, 218, "#" + str(i + 1), 0xF0F6FC)
end

print("Am desenat o fereastră grafică 2D în KlastWM!")
