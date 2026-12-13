-- Electronics Project 1: Hello LED & Morse Code SOS on GPIO 17
let led_pin = 17
let unit_ms = 120

gpio_mode(led_pin, "OUTPUT")
gpio_write(led_pin, 0)

func dot()
    print("  . (dot)")
    gpio_write(led_pin, 1)
    sleep_ms(unit_ms)
    gpio_write(led_pin, 0)
    sleep_ms(unit_ms)
end

func dash()
    print("  - (dash)")
    gpio_write(led_pin, 1)
    sleep_ms(unit_ms * 3)
    gpio_write(led_pin, 0)
    sleep_ms(unit_ms)
end

func send_sos()
    print("Sending S (...)")
    for i in 1..=3 do dot() end
    sleep_ms(unit_ms * 2)

    print("Sending O (---)")
    for i in 1..=3 do dash() end
    sleep_ms(unit_ms * 2)

    print("Sending S (...)")
    for i in 1..=3 do dot() end
end

for round in 1..=2 do
    print("--- Beacon Round " + str(round) + "/2 ---")
    send_sos()
    sleep_ms(unit_ms * 5)
end

gpio_write(led_pin, 0)
