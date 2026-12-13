-- Electronics Project 11: Standalone Pocket Weather & Radar Console on Mini OLED
let dht_pin = 4
let btn_pin = 23

gpio_mode(btn_pin, "INPUT")
oled_init()

-- Cute 24x24 pixel-art Mochi mascot icon drawn with oled_rect()
func draw_mochi_icon(mx, my)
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

func render_oled_page(page, temp_c, hum_pct, radar_cm)
    oled_clear()
    oled_rect(0, 0, 128, 64, false)
    oled_rect(2, 13, 124, 1, true)
    draw_mochi_icon(98, 17)

    if page == 0 then
        oled_text(4, 3, "MOCHI POCKET 1/2")
        oled_text(4, 18, "Temp: " + str(temp_c) + "°C")
        oled_text(4, 30, "Hum : " + str(hum_pct) + "%")
        let bar_w = math_max(4, math_min(80, temp_c * 2))
        oled_rect(4, 46, 84, 11, false)
        oled_rect(6, 48, bar_w, 7, true)
        oled_text(100, 48, "OK!")
    else
        oled_text(4, 3, "RADAR & HUM  2/2")
        if radar_cm == null then
            oled_text(4, 18, "Sonar: standby")
        else
            oled_text(4, 18, "Sonar: " + str(radar_cm) + " cm")
        end
        oled_text(4, 30, "Humid: " + str(hum_pct) + "% RH")
        let h_bar = math_max(4, math_min(80, (hum_pct * 80) / 100))
        oled_rect(4, 46, 84, 11, false)
        oled_rect(6, 48, h_bar, 7, true)
        oled_text(98, 48, "BTN")
    end

    oled_show()
end

let page     = 0
let temp_c   = 22
let hum_pct  = 48
let prev_btn = 0

for cycle in 1..=8 do
    let sample = dht_read(dht_pin, "DHT11")
    if sample != null then
        temp_c  = sample[0]
        hum_pct = sample[1]
    end
    let radar_cm = ultrasonic_cm(24, 25)
    render_oled_page(page, temp_c, hum_pct, radar_cm)

    for poll in 1..=5 do
        let btn = gpio_read(btn_pin)
        if btn == 1 and prev_btn == 0 then
            page = 1 - page
            render_oled_page(page, temp_c, hum_pct, radar_cm)
        end
        prev_btn = btn
        sleep_ms(70)
    end
end
