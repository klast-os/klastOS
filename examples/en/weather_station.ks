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
