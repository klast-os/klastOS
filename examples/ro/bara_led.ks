-- Proiectul Electronic 4: Scaner și Indicator de Nivel cu 4 LED-uri
let pini = [17, 27, 22, 24]

for p in pini do
    gpio_mode(p, "OUTPUT")
    gpio_write(p, 0)
end

func afiseaza_nivel(nivel)
    for i in 0..len(pini) do
        if i < nivel then
            gpio_write(pini[i], 1)
        else
            gpio_write(pini[i], 0)
        end
    end
end

-- Partea A: Scaner luminos
for idx in 0..len(pini) do
    gpio_write(pini[idx], 1)
    sleep_ms(90)
    gpio_write(pini[idx], 0)
end

-- Partea B: Meniu TUI pentru indicatorul de putere (0..4 LED-uri)
let alegere = dialog_choice(
    "Indicator cu Bară LED",
    "Câte LED-uri vrei să aprinzi pe breadboard?",
    ["0 LED-uri (Stins)", "1 LED (25%)", "2 LED-uri (50%)", "3 LED-uri (75%)", "4 LED-uri (100%)"]
)
afiseaza_nivel(alegere)
sleep_ms(900)
afiseaza_nivel(0)
