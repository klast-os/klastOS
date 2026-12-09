-- SPDX-License-Identifier: GPL-3.0-only
-- ============================================================================
-- Proiectul Final al Părții a 2-a: Jocul Ghicitorilor lui Mochi
-- Rulează în KlastOS cu: run /examples/ro/ghicitori.ks
-- ============================================================================

-- 1. Funcție care verifică răspunsul jucătorului (cu literă mică sau mare)
func verifica_raspuns(raspuns_jucator, varianta_mica, varianta_mare)
    if raspuns_jucator == varianta_mica or raspuns_jucator == varianta_mare then
        return true
    else
        return false
    end
end

-- 2. Funcție care transformă scorul final într-un rang oficial
func calculeaza_rang(scor, total)
    if scor == total then
        return "Mare Maestru al Ghicitorilor!"
    elseif scor >= 3 then
        return "Detectiv Isteț al lui Mochi!"
    elseif scor >= 1 then
        return "Explorator Curios!"
    else
        return "Ucenic Aventurier — Mai încearcă!"
    end
end

-- 3. Liste paralele cu ghicitorile și răspunsurile lor pereche
let intrebari = [
    "Am limbi, dar nu vorbesc; merg toată ziua, dar nu pășesc. Cine sunt? (articulat, ex: ceasul)",
    "Ce are o mulțime de taste, dar nu deschide nicio ușă? (un cuvânt)",
    "Cu cât iei mai mult din ea, cu atât devine mai mare! Ce este? (un cuvânt)",
    "Am orașe, râuri și munți, dar niciun strop de apă și niciun copac! Ce sunt?",
    "La ce număr de index începe orice listă în KlastScript?"
]

let raspunsuri_mici = ["ceasul", "tastatura", "groapa", "harta", "0"]
let raspunsuri_mari = ["Ceasul", "Tastatura", "Groapa", "Harta", "zero"]

let total = len(intrebari)
let scor = 0

dialog_msg(
    "Jocul Ghicitorilor",
    "Mochi ți-a pregătit " + str(total) + " ghicitori! Scrie câte un cuvânt drept răspuns."
)

-- 4. Parcurgem ghicitorile de la indexul 0 până la total - 1
for i in 0..total do
    let nr = i + 1
    let titlu = "Ghicitoarea " + str(nr) + " / " + str(total)
    let incercare = dialog_ask(titlu, intrebari[i])

    if verifica_raspuns(incercare, raspunsuri_mici[i], raspunsuri_mari[i]) then
        scor = scor + 1
        print("[#" + str(nr) + "] Corect! -> Scor: " + str(scor))
        dialog_msg("Bravo!", "Exact! Răspunsul este '" + raspunsuri_mici[i] + "'!")
    else
        print("[#" + str(nr) + "] Răspuns: '" + incercare + "' | Corect era: " + raspunsuri_mici[i])
        dialog_msg("Aproape!", "Răspunsul căutat de Mochi era: " + raspunsuri_mici[i])
    end
end

-- 5. Afișăm rangul final într-o fereastră dialog_msg!
let rang = calculeaza_rang(scor, total)
let rezumat = "Scor: " + str(scor) + " / " + str(total) + " — " + rang
dialog_msg("Clasament Final", rezumat)
print("=== " + rezumat + " ===")
