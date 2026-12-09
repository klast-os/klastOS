-- SPDX-License-Identifier: GPL-3.0-only
-- Exemplu KlastScript: Funcții, Recursivitate, Bucle, Liste, Texte și Citire de la Tastatură
-- Rulează în KlastOS cu: run /examples/ro/salut.ks

func saluta(persoana)
    if len(persoana) == 0 then
        return "Salut, explorator curios! Bine ai venit în KlastScript pe KlastOS!"
    else
        return "Salut, " + persoana + "! Bine ai venit în KlastScript pe KlastOS!"
    end
end

func factorial(n)
    if n <= 1 then
        return 1
    end
    return n * factorial(n - 1)
end

print("=== Demonstrație Educațională KlastScript ===")
let nume = input("Cum te cheamă? ")
print(saluta(nume))

print("Calculăm factoriale prin recursivitate (1..5):")
for i in 1..6 do
    print("  " + str(i) + "! = " + str(factorial(i)))
end

let subiecte = ["Actori", "Pini GPIO", "Pânza 2D", "Raspberry Pi"]
print("Subiecte de explorat (" + str(len(subiecte)) + " în total):")
for idx in 0..len(subiecte) do
    print("  [" + str(idx) + "] " + subiecte[idx])
end
