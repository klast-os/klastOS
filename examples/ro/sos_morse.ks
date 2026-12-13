-- Proiectul Electronic 1: Semnal SOS în Codul Morse pe GPIO 17
let pin_led = 17
let unitate_ms = 120

gpio_mode(pin_led, "OUTPUT")
gpio_write(pin_led, 0)

func punct()
    print("  . (punct)")
    gpio_write(pin_led, 1)
    sleep_ms(unitate_ms)
    gpio_write(pin_led, 0)
    sleep_ms(unitate_ms)
end

func linie()
    print("  - (linie)")
    gpio_write(pin_led, 1)
    sleep_ms(unitate_ms * 3)
    gpio_write(pin_led, 0)
    sleep_ms(unitate_ms)
end

func transmite_sos()
    print("Transmitem litera S (...)")
    for i in 1..=3 do punct() end
    sleep_ms(unitate_ms * 2)

    print("Transmitem litera O (---)")
    for i in 1..=3 do linie() end
    sleep_ms(unitate_ms * 2)

    print("Transmitem litera S (...)")
    for i in 1..=3 do punct() end
end

for runda in 1..=2 do
    print("--- Runda " + str(runda) + "/2 ---")
    transmite_sos()
    sleep_ms(unitate_ms * 5)
end

gpio_write(pin_led, 0)
