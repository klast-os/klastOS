-- Electronics Project 10: Automatic Smart Streetlight & Object Counter
let ldr_pin = 22
let led_pin = 17

gpio_mode(ldr_pin, "INPUT")
gpio_mode(led_pin, "OUTPUT")
gpio_write(led_pin, 0)

let mode = dialog_choice(
    "Smart LDR Sensor (GPIO 22)",
    "Choose an operating mode for your LM393 light sensor:",
    [
        "Mode 1: Automatic Smart Streetlight (ON in dark)",
        "Mode 2: Beam-Break Object Counter (count passing items)"
    ]
)

if mode == 0 then
    print("Shade the LDR with your hand to simulate nightfall...")
    for step in 1..=25 do
        if gpio_read(ldr_pin) == 1 then
            gpio_write(led_pin, 1)
            print("[Scan " + str(step) + "] DARK (DO=1)   -> Streetlight ON")
        else
            gpio_write(led_pin, 0)
            print("[Scan " + str(step) + "] BRIGHT (DO=0) -> Streetlight OFF")
        end
        sleep_ms(200)
    end
    gpio_write(led_pin, 0)
    dialog_msg(
        "Streetlight Patrol Done",
        "Tip: Turn the blue screw on the LM393 module to tune dusk sensitivity!"
    )
else
    print("Wave a hand or roll a marble past the LDR light beam...")
    let count = 0
    let prev_blocked = gpio_read(ldr_pin)

    for step in 1..=60 do
        let blocked = gpio_read(ldr_pin)
        -- Rising-edge detection (0 -> 1) counts each object once!
        if blocked == 1 and prev_blocked == 0 then
            count = count + 1
            print("  >>> Beam broken! Object #" + str(count) + " counted!")
            gpio_write(led_pin, 1)
            sleep_ms(70)
            gpio_write(led_pin, 0)
        end
        prev_blocked = blocked
        sleep_ms(60)
    end

    gpio_write(led_pin, 0)
    dialog_msg(
        "Object Counter Result",
        "Total objects counted across the light beam: " + str(count)
    )
end
