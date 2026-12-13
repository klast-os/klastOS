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
