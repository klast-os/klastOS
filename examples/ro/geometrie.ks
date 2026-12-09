-- SPDX-License-Identifier: GPL-3.0-only
-- Laboratorul de Geometrie Plană KlastScript: Axele xOy și Triunghiul ABC
-- Desenează atât în terminal (sub-pixeli Braille 2x4), cât și într-o fereastră grafică KlastWM!
-- Rulează în KlastOS cu: run /examples/ro/geometrie.ks

let mod_intrare = dialog_choice(
    "Laborator de Geometrie",
    "Cum alegem coordonatele triunghiului ABC?",
    [
        "Folosește triunghiul demonstrativ A(-30,-16), B(30,-16), C(0,24)",
        "Introduc eu coordonatele (x, y)"
    ]
)

let ax = -30
let ay = -16
let bx = 30
let by = -16
let cx = 0
let cy = 24

if mod_intrare == 1 then
    print("Introdu coordonatele vârfurilor A, B, C (de ex. -30..30):")
    ax = input_num("  Ax = ")
    ay = input_num("  Ay = ")
    bx = input_num("  Bx = ")
    by = input_num("  By = ")
    cx = input_num("  Cx = ")
    cy = input_num("  Cy = ")
end

-- Deschidem și o fereastră vectorială KlastWM pentru previzualizare în pixeli!
canvas_open("Geometrie - Triunghiul ABC")

-- Creăm pânza TUI Braille (108x64 sub-pixeli = 54x16 căsuțe de caracter)
canvas_create(108, 64)
geo_axes(54, 34, 10)
geo_triangle(ax, ay, bx, by, cx, cy)
geo_point(ax, ay, "A")
geo_point(bx, by, "B")
geo_point(cx, cy, "C")
canvas_show()

-- Calculăm lungimile laturilor, perimetrul și aria (formula Shoelace)
let ab = geo_distance(ax, ay, bx, by)
let bc = geo_distance(bx, by, cx, cy)
let ca = geo_distance(cx, cy, ax, ay)
let perimetru = ab + bc + ca
let aria = geo_triangle_area(ax, ay, bx, by, cx, cy)

let raport = "Vârfuri: A(" + str(ax) + "," + str(ay) + "), B(" + str(bx) + "," + str(by) + "), C(" + str(cx) + "," + str(cy) + ")\n" +
    "Laturi : |AB| = " + str(ab) + ",  |BC| = " + str(bc) + ",  |CA| = " + str(ca) + "\n" +
    "Perimetru = " + str(perimetru) + " unități  |  Aria(ABC) = " + str(aria) + " u^2"

print(raport)
dialog_msg("Proprietățile Triunghiului ABC", raport)
