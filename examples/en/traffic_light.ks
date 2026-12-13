-- Electronics Project 2: Pedestrian Traffic Light (GPIO 17, 27, 22)
let red_pin = 17
let yellow_pin = 27
let green_pin = 22

gpio_mode(red_pin, "OUTPUT")
gpio_mode(yellow_pin, "OUTPUT")
gpio_mode(green_pin, "OUTPUT")

func set_lights(r, y, g)
    gpio_write(red_pin, r)
    gpio_write(yellow_pin, y)
    gpio_write(green_pin, g)
end

let cycle = 1
while cycle <= 2 do
    print("[Cycle " + str(cycle) + "] RED — Wait on sidewalk")
    set_lights(1, 0, 0)
    sleep_ms(900)

    print("[Cycle " + str(cycle) + "] RED + YELLOW — Get ready!")
    set_lights(1, 1, 0)
    sleep_ms(450)

    print("[Cycle " + str(cycle) + "] GREEN — Safe to walk!")
    set_lights(0, 0, 1)
    sleep_ms(900)

    for blink in 1..=3 do
        set_lights(0, 0, 0)
        sleep_ms(160)
        set_lights(0, 0, 1)
        sleep_ms(160)
    end

    print("[Cycle " + str(cycle) + "] YELLOW — Clearing crosswalk")
    set_lights(0, 1, 0)
    sleep_ms(500)
    cycle = cycle + 1
end

set_lights(0, 0, 0)
