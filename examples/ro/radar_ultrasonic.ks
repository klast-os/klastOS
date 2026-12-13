-- Proiectul Electronic 8: Radar Ultrasonic de Liliac (HC-SR04 + Divizor + SG90)
let pin_trig  = 24
let pin_echo  = 25
let pin_servo = 18

-- 5 unghiuri de baleiere (30..150 grade) și vectori cartezieni (x100, +Y în sus!)
let unghiuri = [30, 60, 90, 120, 150]
let dir_x    = [-87, -50, 0, 50, 87]
let dir_y    = [50, 87, 100, 87, 50]

canvas_create(120, 68)
geo_axes(60, 62, 18)
-- Inele radar semicirculare la 30 cm și 60 cm în jurul senzorului (0, 0)
geo_circle(0, 0, 27)
geo_circle(0, 0, 54)

let min_cm    = 999
let unghi_min = 90

for i in 0..len(unghiuri) do
    let grd = unghiuri[i]
    servo_angle(pin_servo, grd)
    sleep_ms(120)

    let dist = ultrasonic_cm(pin_trig, pin_echo)
    if dist == null then
        print("Unghi " + str(grd) + " grd -> drum liber (> 400 cm)")
    else
        print("Unghi " + str(grd) + " grd -> obstacol la " + str(dist) + " cm")
        if dist < min_cm then
            min_cm = dist
            unghi_min = grd
        end

        let r_px = math_min(54, math_max(8, (dist * 54) / 60))
        let x = (dir_x[i] * r_px) / 100
        let y = (dir_y[i] * r_px) / 100

        geo_line(0, 0, x, y)
        geo_point(x, y, str(dist) + "cm")
    end
end

servo_angle(pin_servo, 90)
canvas_show()

if min_cm < 999 then
    dialog_msg(
        "Scanare Radar Completă",
        "Cel mai apropiat obiect la " + str(min_cm) + " cm (unghiul " + str(unghi_min) + " grade)!"
    )
else
    dialog_msg(
        "Scanare Radar Completă",
        "Niciun obstacol sub 400 cm. Verifică TRIG (GPIO 24) și divizorul 1k+2k pe ECHO (GPIO 25)."
    )
end
