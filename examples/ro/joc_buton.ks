-- Proiectul Electronic 3: Tester de Reflexe cu Buton
let pin_led = 17
let pin_buton = 23

gpio_mode(pin_led, "OUTPUT")
gpio_mode(pin_buton, "INPUT")
gpio_write(pin_led, 0)

print("Pregătește degetul... Așteaptă să se aprindă LED-ul pe GPIO 17!")
sleep_ms(rand_int(800, 2000))

if gpio_read(pin_buton) == 1 then
    print("Start furat! Ai apăsat înainte să se aprindă LED-ul!")
else
    print(">>> LED APRINS! APASĂ BUTONUL ACUM! <<<")
    gpio_write(pin_led, 1)

    let timp_ms = 0
    let apasat = false
    while timp_ms < 2500 do
        if gpio_read(pin_buton) == 1 then
            apasat = true
            break
        end
        sleep_ms(10)
        timp_ms = timp_ms + 10
    end

    gpio_write(pin_led, 0)

    if apasat then
        dialog_msg("Scorul Reflexelor", "Timpul tău de reacție: " + str(timp_ms) + " ms!")
    else
        print("Nicio apăsare în 2500 ms (în QEMU, GPIO 23 rămâne 0).")
    end
end
