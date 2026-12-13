-- Proiectul Electronic 5: Barieră cu Micro-Servomotor SG90 pe GPIO 18
let pin_servo = 18

-- Baleiere lină de test
for unghi in [0, 45, 90, 135, 180, 90, 0] do
    print("Braț servo -> " + str(unghi) + " grade")
    servo_angle(pin_servo, unghi)
    sleep_ms(220)
end

let activ = true
while activ do
    let actiune = dialog_choice(
        "Bariera lui Mochi (SG90)",
        "Alege poziția barierei conectate pe GPIO 18:",
        [
            "Închide Bariera (0 grade)",
            "Ridică Bariera! (90 grade)",
            "Cadran Maxim (180 grade)",
            "Unghi la Alegere (0..180)",
            "Parchează la 0 grade și Ieși"
        ]
    )

    if actiune == 0 then
        servo_angle(pin_servo, 0)
    elseif actiune == 1 then
        servo_angle(pin_servo, 90)
    elseif actiune == 2 then
        servo_angle(pin_servo, 180)
    elseif actiune == 3 then
        let dorit = input_num("Unghi (0..180): ")
        servo_angle(pin_servo, dorit)
    else
        servo_angle(pin_servo, 0)
        activ = false
    end
end
