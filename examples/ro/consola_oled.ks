-- Proiectul Electronic 11: Consolă Portabilă Meteo și Radar pe Mini-Ecran OLED
let pin_dht   = 4
let pin_buton = 23

gpio_mode(pin_buton, "INPUT")
oled_init()

-- Iconiță pixel-art Mochi (24x24 pixeli) desenată din dreptunghiuri oled_rect()
func deseneaza_mochi(mx, my)
    oled_rect(mx + 2, my, 4, 3, true)
    oled_rect(mx + 2, my + 3, 6, 3, true)
    oled_rect(mx + 18, my, 4, 3, true)
    oled_rect(mx + 16, my + 3, 6, 3, true)
    oled_rect(mx + 1, my + 6, 22, 18, false)
    oled_rect(mx + 6, my + 11, 3, 3, true)
    oled_rect(mx + 15, my + 11, 3, 3, true)
    oled_rect(mx + 11, my + 15, 2, 2, true)
    oled_rect(mx + 8, my + 19, 8, 2, true)
end

func afiseaza_pagina_oled(pagina, temp_c, umid_pct, radar_cm)
    oled_clear()
    oled_rect(0, 0, 128, 64, false)
    oled_rect(2, 13, 124, 1, true)
    deseneaza_mochi(98, 17)

    if pagina == 0 then
        oled_text(4, 3, "MOCHI OLED   1/2")
        oled_text(4, 18, "Temp: " + str(temp_c) + "°C")
        oled_text(4, 30, "Umid: " + str(umid_pct) + "%")
        let latime_bara = math_max(4, math_min(80, temp_c * 2))
        oled_rect(4, 46, 84, 11, false)
        oled_rect(6, 48, latime_bara, 7, true)
        oled_text(100, 48, "OK!")
    else
        oled_text(4, 3, "RADAR & UMID 2/2")
        if radar_cm == null then
            oled_text(4, 18, "Sonar: pregatit")
        else
            oled_text(4, 18, "Sonar: " + str(radar_cm) + " cm")
        end
        oled_text(4, 30, "Umid : " + str(umid_pct) + "% RH")
        let bara_u = math_max(4, math_min(80, (umid_pct * 80) / 100))
        oled_rect(4, 46, 84, 11, false)
        oled_rect(6, 48, bara_u, 7, true)
        oled_text(98, 48, "BTN")
    end

    oled_show()
end

let pagina       = 0
let temp_c       = 22
let umid_pct     = 48
let btn_anterior = 0

for ciclu in 1..=8 do
    let citire = dht_read(pin_dht, "DHT11")
    if citire != null then
        temp_c   = citire[0]
        umid_pct = citire[1]
    end
    let radar_cm = ultrasonic_cm(24, 25)
    afiseaza_pagina_oled(pagina, temp_c, umid_pct, radar_cm)

    for pas in 1..=5 do
        let btn = gpio_read(pin_buton)
        if btn == 1 and btn_anterior == 0 then
            pagina = 1 - pagina
            afiseaza_pagina_oled(pagina, temp_c, umid_pct, radar_cm)
        end
        btn_anterior = btn
        sleep_ms(70)
    end
end
