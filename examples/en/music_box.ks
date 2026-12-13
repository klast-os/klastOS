-- Electronics Project 7: Pocket Music Box & 4-Key Mini-Piano
let buzzer_pin = 18

let key_pins  = [17, 27, 22, 23]
let key_names = ["C4", "D4", "E4", "G4"]
let key_freqs = [262, 294, 330, 392]

for i in 0..len(key_pins) do
    gpio_mode(key_pins[i], "INPUT")
end

-- Beethoven's Ode to Joy stored in parallel Lists: notes (Hz) & durations (ms)
let notes = [
    330, 330, 349, 392, 392, 349, 330, 294,
    262, 262, 294, 330, 330, 294, 294
]
let durations = [
    220, 220, 220, 220, 220, 220, 220, 220,
    220, 220, 220, 220, 330, 110, 400
]

func play_melody(note_list, dur_list)
    for i in 0..len(note_list) do
        if note_list[i] == 0 then
            no_tone(buzzer_pin)
            sleep_ms(dur_list[i])
        else
            tone(buzzer_pin, note_list[i], dur_list[i])
        end
        sleep_ms(35)
    end
    no_tone(buzzer_pin)
end

let playing = true
while playing do
    let mode = dialog_choice(
        "Pocket Music Box (GPIO 18)",
        "Choose a musical mode:",
        [
            "Play Preset Melody (Ode to Joy)",
            "Live 4-Key Breadboard Piano (60 scans)",
            "Exit Music Box"
        ]
    )

    if mode == 0 then
        play_melody(notes, durations)
        dialog_msg("Bravo!", "Parallel Lists stored every pitch (Hz) and duration (ms)!")
    elseif mode == 1 then
        print("Press buttons on GPIO 17 (C4), 27 (D4), 22 (E4), or 23 (G4)!")
        for tick in 1..=60 do
            for k in 0..len(key_pins) do
                if gpio_read(key_pins[k]) == 1 then
                    print("  Key " + key_names[k] + " (" + str(key_freqs[k]) + " Hz)")
                    tone(buzzer_pin, key_freqs[k], 140)
                end
            end
            sleep_ms(50)
        end
        no_tone(buzzer_pin)
    else
        no_tone(buzzer_pin)
        playing = false
    end
end
