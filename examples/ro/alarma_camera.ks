-- Proiectul Electronic 9: Alarmă Secretă de Cameră + Jurnal pe Cardul SD
let pin_pir     = 17
let pin_led     = 27
let pin_buzzer  = 18
let cale_jurnal = "/alarm_log.txt"

gpio_mode(pin_pir, "INPUT")
gpio_mode(pin_led, "OUTPUT")
gpio_write(pin_led, 0)

func porneste_sirena_si_ledul()
    for ciclu in 1..=3 do
        gpio_write(pin_led, 1)
        tone(pin_buzzer, 880, 110)
        gpio_write(pin_led, 0)
        tone(pin_buzzer, 660, 110)
    end
    no_tone(pin_buzzer)
    gpio_write(pin_led, 0)
end

let mod = dialog_choice(
    "Alarma de Cameră Mochi",
    "Alege modul de funcționare:",
    [
        "Pază Reală cu Senzorul PIR (GPIO 17)",
        "Exercițiu de Simulare Intrus (Test Sirenă & /alarm_log.txt)"
    ]
)

let stare = "ARMAT"
let alerte_salvate = 0
let pasi_max = 20
if mod == 1 then
    pasi_max = 6
end

for pas in 1..=pasi_max do
    let miscare = gpio_read(pin_pir)
    if mod == 1 and (pas == 2 or pas == 5) then
        miscare = 1
    end

    if stare == "ARMAT" then
        print("[Pasul " + str(pas) + "] Stare: ARMAT (monitorizăm GPIO 17...)")
        if miscare == 1 then
            stare = "DECLANSAT"
        end
    end

    if stare == "DECLANSAT" then
        alerte_salvate = alerte_salvate + 1
        let intrare = "[Alerta #" + str(alerte_salvate) + "] Miscare pe GPIO 17 (pasul " + str(pas) + ")\n"
        file_append(cale_jurnal, intrare)
        porneste_sirena_si_ledul()
        stare = "PAUZA"
    elseif stare == "PAUZA" then
        print("[Pasul " + str(pas) + "] Stare: PAUZA (rearmare...)")
        stare = "ARMAT"
    end

    sleep_ms(120)
end

let jurnal_citit = file_read(cale_jurnal)
if jurnal_citit != null then
    print("--- Conținutul fișierului " + cale_jurnal + " ---")
    print(jurnal_citit)
end

dialog_msg(
    "Patrulare Încheiată",
    "Alerte înregistrate: " + str(alerte_salvate) + " -> salvate în " + cale_jurnal + "!"
)
