-- Proiectul Electronic 7: Cutiuța Muzicală și Mini-Pianul cu 4 Clape
let pin_buzzer = 18

let pini_clape  = [17, 27, 22, 23]
let nume_note   = ["Do4 (C4)", "Re4 (D4)", "Mi4 (E4)", "Sol4 (G4)"]
let frecv_clape = [262, 294, 330, 392]

for i in 0..len(pini_clape) do
    gpio_mode(pini_clape[i], "INPUT")
end

-- Oda Bucuriei (Beethoven) păstrată în Liste paralele: note (Hz) și durate (ms)
let note = [
    330, 330, 349, 392, 392, 349, 330, 294,
    262, 262, 294, 330, 330, 294, 294
]
let durate = [
    220, 220, 220, 220, 220, 220, 220, 220,
    220, 220, 220, 220, 330, 110, 400
]

func canta_melodia(lista_note, lista_durate)
    for i in 0..len(lista_note) do
        if lista_note[i] == 0 then
            no_tone(pin_buzzer)
            sleep_ms(lista_durate[i])
        else
            tone(pin_buzzer, lista_note[i], lista_durate[i])
        end
        sleep_ms(35)
    end
    no_tone(pin_buzzer)
end

let activ = true
while activ do
    let mod = dialog_choice(
        "Cutiuța Muzicală (GPIO 18)",
        "Alege modul muzical:",
        [
            "Cântă Melodia (Oda Bucuriei)",
            "Mini-Pian Live pe Breadboard (60 citiri)",
            "Ieșire din Cutiuța Muzicală"
        ]
    )

    if mod == 0 then
        canta_melodia(note, durate)
        dialog_msg("Bravo!", "Listele paralele au păstrat frecvența (Hz) și durata (ms)!")
    elseif mod == 1 then
        print("Apasă butoanele de pe GPIO 17 (Do), 27 (Re), 22 (Mi) sau 23 (Sol)!")
        for pas in 1..=60 do
            for k in 0..len(pini_clape) do
                if gpio_read(pini_clape[k]) == 1 then
                    print("  Clapa " + nume_note[k] + " (" + str(frecv_clape[k]) + " Hz)")
                    tone(pin_buzzer, frecv_clape[k], 140)
                end
            end
            sleep_ms(50)
        end
        no_tone(pin_buzzer)
    else
        no_tone(pin_buzzer)
        activ = false
    end
end
