-- Proiectul Electronic 6: Mini-Stație Meteo + Termometru Analogic SG90
let pin_dht = 4
let pin_servo = 18

-- Transformă 15 C .. 35 C într-un unghi fizic 0 .. 180 grade
func temp_la_unghi_servo(temp_c)
    let limitat = math_max(15, math_min(35, temp_c))
    return (limitat - 15) * 9
end

canvas_create(120, 64)
let ultima_temp = 0
let ultima_umid = 0
let citiri_valide = 0

for pas in 1..=4 do
    let masuratoare = dht_read(pin_dht, "DHT11")

    if masuratoare == null then
        print("[Citirea " + str(pas) + "] Senzor deconectat — verifică GPIO 4!")
    else
        let temp_c = masuratoare[0]
        let umid_pct = masuratoare[1]
        ultima_temp = temp_c
        ultima_umid = umid_pct
        citiri_valide = citiri_valide + 1

        let unghi_ac = temp_la_unghi_servo(temp_c)
        servo_angle(pin_servo, unghi_ac)

        print("Temp: " + str(temp_c) + " C | Umiditate: " + str(umid_pct) + "% -> Ac: " + str(unghi_ac) + " grade")
        let bh = math_max(4, math_min(52, temp_c * 2))
        geo_rect(12 + (pas - 1) * 26, 58 - bh, 16, bh)
    end
    sleep_ms(300)
end

if citiri_valide > 0 then
    canvas_show()
    dialog_msg(
        "Stația Meteo Mochi",
        "Temperatură: " + str(ultima_temp) + " C | Umiditate: " + str(ultima_umid) + "%\n"
        + "Acul analogic al servomotorului indică " + str(temp_la_unghi_servo(ultima_temp)) + " grade!"
    )
end
