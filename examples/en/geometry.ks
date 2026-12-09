-- SPDX-License-Identifier: GPL-3.0-only
-- KlastScript Plane Geometry Lab: The xOy Coordinate Axes & Triangle ABC
-- Draws both in the terminal (2x4 Braille sub-pixels) and in a KlastWM graphics window!
-- Run inside KlastOS with: run /examples/en/geometry.ks

let input_mode = dialog_choice(
    "Geometry Lab",
    "How should we choose the coordinates of triangle ABC?",
    [
        "Use the demo triangle A(-30,-16), B(30,-16), C(0,24)",
        "Type the coordinates myself (x, y)"
    ]
)

let ax = -30
let ay = -16
let bx = 30
let by = -16
let cx = 0
let cy = 24

if input_mode == 1 then
    print("Enter the coordinates of vertices A, B, C (e.g. -30..30):")
    ax = input_num("  Ax = ")
    ay = input_num("  Ay = ")
    bx = input_num("  Bx = ")
    by = input_num("  By = ")
    cx = input_num("  Cx = ")
    cy = input_num("  Cy = ")
end

-- Also open a KlastWM vector window for a pixel-mode preview!
canvas_open("Geometry - Triangle ABC")

-- Create the Braille TUI canvas (108x64 sub-pixels = 54x16 character cells)
canvas_create(108, 64)
geo_axes(54, 34, 10)
geo_triangle(ax, ay, bx, by, cx, cy)
geo_point(ax, ay, "A")
geo_point(bx, by, "B")
geo_point(cx, cy, "C")
canvas_show()

-- Compute the side lengths, perimeter, and area (shoelace formula)
let ab = geo_distance(ax, ay, bx, by)
let bc = geo_distance(bx, by, cx, cy)
let ca = geo_distance(cx, cy, ax, ay)
let perimeter = ab + bc + ca
let area = geo_triangle_area(ax, ay, bx, by, cx, cy)

let report = "Vertices: A(" + str(ax) + "," + str(ay) + "), B(" + str(bx) + "," + str(by) + "), C(" + str(cx) + "," + str(cy) + ")\n" +
    "Sides : |AB| = " + str(ab) + ",  |BC| = " + str(bc) + ",  |CA| = " + str(ca) + "\n" +
    "Perimeter = " + str(perimeter) + " units  |  Area(ABC) = " + str(area) + " u^2"

print(report)
dialog_msg("Triangle ABC Properties", report)
