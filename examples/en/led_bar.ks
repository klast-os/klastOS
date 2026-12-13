-- Electronics Project 4: 4-LED Scanner & Power Gauge
let pins = [17, 27, 22, 24]

for p in pins do
    gpio_mode(p, "OUTPUT")
    gpio_write(p, 0)
end

func show_level(level)
    for i in 0..len(pins) do
        if i < level then
            gpio_write(pins[i], 1)
        else
            gpio_write(pins[i], 0)
        end
    end
end

-- Part A: Back-and-forth Knight-Rider scanner
for idx in 0..len(pins) do
    gpio_write(pins[idx], 1)
    sleep_ms(90)
    gpio_write(pins[idx], 0)
end

-- Part B: Interactive TUI Gauge (0 to 4 LEDs)
let choice = dialog_choice(
    "LED Bar Gauge",
    "Choose how many LEDs to light up:",
    ["0 LEDs (OFF)", "1 LED (25%)", "2 LEDs (50%)", "3 LEDs (75%)", "4 LEDs (100%)"]
)
show_level(choice)
sleep_ms(900)
show_level(0)
