-- SPDX-License-Identifier: GPL-3.0-only
-- Exemplu KlastScript: LED intermitent pe pinul GPIO 17 al plăcuței Raspberry Pi
-- Conectare: un LED + o rezistență de 330 ohmi între BCM GPIO 17 (pinul 11) și GND (pinul 9).
-- Rulează în KlastOS cu: run /examples/ro/led_intermitent.ks

let pin_led = 17
let cicluri = 3
let pauza_ms = 120

print("=== LED Intermitent pe GPIO 17 cu KlastScript ===")
gpio_mode(pin_led, "OUTPUT")

for pas in 1..=cicluri do
    print("Ciclul " + str(pas) + "/" + str(cicluri) + ": LED APRINS")
    gpio_write(pin_led, 1)
    let nivel = gpio_read(pin_led)
    print("  pinul 17 citește " + str(nivel))
    sleep_ms(pauza_ms)

    print("Ciclul " + str(pas) + "/" + str(cicluri) + ": LED STINS")
    gpio_write(pin_led, 0)
    sleep_ms(pauza_ms)
end

print("Gata! Pinul 17 a rămas în siguranță pe nivel LOW (0).")
