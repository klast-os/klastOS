-- SPDX-License-Identifier: GPL-3.0-only
-- ============================================================================
-- Proiectul 4: Datul cu zarul — 1 Zar ASCII și Probabilitățile cu 2 Zaruri
-- Rulează în KlastOS cu: run /examples/ro/zaruri.ks
-- ============================================================================

-- Funcție ajutătoare: desenează fața unui zar cu puncte 'o' pentru valorile 1..6
func deseneaza_zar(fata)
    print("  +-------+")
    if fata == 1 then
        print("  |       |")
        print("  |   o   |")
        print("  |       |")
    elseif fata == 2 then
        print("  | o     |")
        print("  |       |")
        print("  |     o |")
    elseif fata == 3 then
        print("  | o     |")
        print("  |   o   |")
        print("  |     o |")
    elseif fata == 4 then
        print("  | o   o |")
        print("  |       |")
        print("  | o   o |")
    elseif fata == 5 then
        print("  | o   o |")
        print("  |   o   |")
        print("  | o   o |")
    else
        print("  | o   o |")
        print("  | o   o |")
        print("  | o   o |")
    end
    print("  +-------+")
end

-- Funcție ajutătoare: construiește o bară orizontală din simboluri '#'
func construieste_bara(n)
    let bara = ""
    for k in 0..n do
        bara = bara + "#"
    end
    return bara
end

-- === PARTEA 1: Aruncăm un singur zar (1..6) ===
print("=== PARTEA 1: Aruncăm 1 zar ===")
let un_zar = rand_int(1, 6)
print("Mochi a aruncat un zar -> a ieșit " + str(un_zar) + "!")
deseneaza_zar(un_zar)
print("")

-- === PARTEA A 2-A: Două zaruri și explorarea probabilităților ===
let mod = dialog_choice(
    "Laboratorul cu Zaruri",
    "La Partea 1 a ieșit " + str(un_zar) + "! Alege experimentul cu 2 zaruri:",
    [
        "Aruncă 2 zaruri o dată (Desenează ambele fețe!)",
        "Aruncă 2 zaruri de 20 de ori (Grafic al sumelor)",
        "Aruncă 2 zaruri de 60 de ori (Muntele lui 7!)"
    ]
)

if mod == 0 then
    let z1 = rand_int(1, 6)
    let z2 = rand_int(1, 6)
    let total = z1 + z2
    print("=== PARTEA A 2-A: Aruncăm 2 zaruri ===")
    print("Zarul #1: " + str(z1))
    deseneaza_zar(z1)
    print("Zarul #2: " + str(z2))
    deseneaza_zar(z2)
    let mesaj = "Zarul 1 (" + str(z1) + ") + Zarul 2 (" + str(z2) + ") = Suma " + str(total) + "!"
    print(mesaj)
    dialog_msg("Rezultat cu 2 Zaruri", mesaj)
else
    let aruncari = 20
    if mod == 2 then
        aruncari = 60
    end

    -- Dulăpioarele 0..12: aparitii[suma] numără de câte ori a ieșit fiecare sumă (2..12)!
    let aparitii = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]

    for r in 1..=aruncari do
        let z1 = rand_int(1, 6)
        let z2 = rand_int(1, 6)
        let suma = z1 + z2
        aparitii[suma] = aparitii[suma] + 1
    end

    print("=== Graficul Sumelor cu 2 Zaruri (" + str(aruncari) + " aruncări) ===")
    let suma_campioana = 2
    for s in 2..=12 do
        let eticheta = str(s)
        if s < 10 then
            eticheta = " " + eticheta
        end
        print("  Suma " + eticheta + " : " + construieste_bara(aparitii[s]) + " (" + str(aparitii[s]) + ")")
        if aparitii[s] > aparitii[suma_campioana] then
            suma_campioana = s
        end
    end

    let raport = "În " + str(aruncari) + " aruncări cu 2 zaruri, Suma " + str(suma_campioana) + " a ieșit cel mai des (" + str(aparitii[suma_campioana]) + " ori), în timp ce Suma 2 a ieșit de " + str(aparitii[2]) + " ori, iar Suma 12 de " + str(aparitii[12]) + " ori!"
    dialog_msg("Rezultate Probabilități", raport)
end
