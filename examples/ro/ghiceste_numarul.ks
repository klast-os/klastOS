-- SPDX-License-Identifier: GPL-3.0-only
-- Joc Clasic KlastScript: Ghicește Numărul Secret (1..100)
-- Folosește rand_int(1, 100), while, if/elseif/else și input_num() fără blocare.
-- Rulează în KlastOS cu: run /examples/ro/ghiceste_numarul.ks

print("=== Ghicește Numărul Secret al lui Mochi (1..100) ===")

let secret = rand_int(1, 100)
let incercari = 0
let ghicit = false

while not ghicit do
    let numar = input_num("Încercarea ta (1..100): ")
    incercari = incercari + 1

    if numar < secret then
        print("  -> Prea mic! Încearcă un număr mai mare.")
    elseif numar > secret then
        print("  -> Prea mare! Încearcă un număr mai mic.")
    else
        ghicit = true
        let mesaj = "Bravo! Numărul secret era " + str(secret) + " — ghicit din " + str(incercari) + " încercări!"
        dialog_msg("Câștigător!", mesaj)
    end
end
