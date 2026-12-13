-- Proiectul Electronic 2: Semaforul de Trecere (GPIO 17, 27, 22)
let pin_rosu = 17
let pin_galben = 27
let pin_verde = 22

gpio_mode(pin_rosu, "OUTPUT")
gpio_mode(pin_galben, "OUTPUT")
gpio_mode(pin_verde, "OUTPUT")

func seteaza_semafor(r, g, v)
    gpio_write(pin_rosu, r)
    gpio_write(pin_galben, g)
    gpio_write(pin_verde, v)
end

let ciclu = 1
while ciclu <= 2 do
    print("[Ciclul " + str(ciclu) + "] ROȘU — Așteaptă pe trotuar!")
    seteaza_semafor(1, 0, 0)
    sleep_ms(900)

    print("[Ciclul " + str(ciclu) + "] ROȘU + GALBEN — Pregătește-te!")
    seteaza_semafor(1, 1, 0)
    sleep_ms(450)

    print("[Ciclul " + str(ciclu) + "] VERDE — Traversează în siguranță!")
    seteaza_semafor(0, 0, 1)
    sleep_ms(900)

    for clipire in 1..=3 do
        seteaza_semafor(0, 0, 0)
        sleep_ms(160)
        seteaza_semafor(0, 0, 1)
        sleep_ms(160)
    end

    print("[Ciclul " + str(ciclu) + "] GALBEN — Eliberează trecerea!")
    seteaza_semafor(0, 1, 0)
    sleep_ms(500)
    ciclu = ciclu + 1
end

seteaza_semafor(0, 0, 0)
