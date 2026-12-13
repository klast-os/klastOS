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
