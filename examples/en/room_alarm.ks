-- Electronics Project 9: Secret Room Intruder Alarm + SD File Logging
let pir_pin    = 17
let led_pin    = 27
let buzzer_pin = 18
let log_path   = "/alarm_log.txt"

gpio_mode(pir_pin, "INPUT")
gpio_mode(led_pin, "OUTPUT")
gpio_write(led_pin, 0)

func sound_siren_and_flash()
    for cycle in 1..=3 do
        gpio_write(led_pin, 1)
        tone(buzzer_pin, 880, 110)
        gpio_write(led_pin, 0)
        tone(buzzer_pin, 660, 110)
    end
    no_tone(buzzer_pin)
    gpio_write(led_pin, 0)
end

let mode = dialog_choice(
    "Mochi Room Alarm",
    "Select alarm operating mode:",
    [
        "Guard Room with Live PIR Sensor (GPIO 17)",
        "Run Simulated Intruder Drill (Test Siren & /alarm_log.txt)"
    ]
)

let state = "ARMED"
let events_logged = 0
let max_ticks = 20
if mode == 1 then
    max_ticks = 6
end

for tick in 1..=max_ticks do
    let motion = gpio_read(pir_pin)
    if mode == 1 and (tick == 2 or tick == 5) then
        motion = 1
    end

    if state == "ARMED" then
        print("[Tick " + str(tick) + "] State: ARMED (watching GPIO 17...)")
        if motion == 1 then
            state = "TRIGGERED"
        end
    end

    if state == "TRIGGERED" then
        events_logged = events_logged + 1
        let entry = "[Alarm #" + str(events_logged) + "] Motion on GPIO 17 (tick " + str(tick) + ")\n"
        file_append(log_path, entry)
        sound_siren_and_flash()
        state = "COOLDOWN"
    elseif state == "COOLDOWN" then
        print("[Tick " + str(tick) + "] State: COOLDOWN (re-arming...)")
        state = "ARMED"
    end

    sleep_ms(120)
end

let saved_log = file_read(log_path)
if saved_log != null then
    print("--- Contents of " + log_path + " ---")
    print(saved_log)
end

dialog_msg(
    "Patrol Finished",
    "Events logged: " + str(events_logged) + " -> saved in " + log_path + "!"
)
