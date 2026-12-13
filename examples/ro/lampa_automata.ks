-- Proiectul Electronic 10: Lampă Stradală Automată și Contor de Obiecte
let pin_ldr = 22
let pin_led = 17

gpio_mode(pin_ldr, "INPUT")
gpio_mode(pin_led, "OUTPUT")
gpio_write(pin_led, 0)

let mod = dialog_choice(
    "Senzor de Lumină LM393 (GPIO 22)",
    "Alege modul de funcționare pentru senzorul LDR:",
    [
        "Modul 1: Lampă Stradală Automată (se aprinde la întuneric)",
        "Modul 2: Contor Optic de Obiecte (numără trecerile prin fascicul)"
    ]
)

if mod == 0 then
    print("Acoperă fotorezistența LDR cu palma ca să simulezi noaptea...")
    for pas in 1..=25 do
        if gpio_read(pin_ldr) == 1 then
            gpio_write(pin_led, 1)
            print("[Pasul " + str(pas) + "] ÎNTUNERIC (DO=1) -> Lampă APRINSĂ")
        else
            gpio_write(pin_led, 0)
            print("[Pasul " + str(pas) + "] LUMINĂ (DO=0)    -> Lampă STINSĂ")
        end
        sleep_ms(200)
    end
    gpio_write(pin_led, 0)
    dialog_msg(
        "Test Lampă Încheiat",
        "Sfat: Rotește ușor șurubul albastru de pe LM393 ca să reglezi pragul de seară!"
    )
else
    print("Trece palma sau o bilă prin fața senzorului LDR...")
    let numarate = 0
    let blocat_anterior = gpio_read(pin_ldr)

    for pas in 1..=60 do
        let blocat = gpio_read(pin_ldr)
        -- Detecția frontului crescător (0 -> 1) numără fiecare obiect o singură dată!
        if blocat == 1 and blocat_anterior == 0 then
            numarate = numarate + 1
            print("  >>> Fascicul întrerupt! Obiectul #" + str(numarate) + " numărat!")
            gpio_write(pin_led, 1)
            sleep_ms(70)
            gpio_write(pin_led, 0)
        end
        blocat_anterior = blocat
        sleep_ms(60)
    end

    gpio_write(pin_led, 0)
    dialog_msg(
        "Rezultat Contor Optic",
        "Număr total de obiecte detectate prin fascicul: " + str(numarate)
    )
end
