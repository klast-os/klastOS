-- SPDX-License-Identifier: GPL-3.0-only
-- KlastScript Example: Blinking an LED on Raspberry Pi GPIO 17
-- Wiring: connect an LED + 330-ohm resistor between BCM GPIO 17 (pin 11) and GND (pin 9).
-- Run inside KlastOS with: run /examples/en/blink.ks

let led_pin = 17
let cycles = 3
let delay_ms = 120

print("=== KlastScript GPIO 17 LED Blinker ===")
gpio_mode(led_pin, "OUTPUT")

for step in 1..=cycles do
    print("Cycle " + str(step) + "/" + str(cycles) + ": LED ON")
    gpio_write(led_pin, 1)
    let level = gpio_read(led_pin)
    print("  pin 17 reads " + str(level))
    sleep_ms(delay_ms)

    print("Cycle " + str(step) + "/" + str(cycles) + ": LED OFF")
    gpio_write(led_pin, 0)
    sleep_ms(delay_ms)
end

print("Blinking finished! Pin 17 was left safely LOW (0).")
