-- SPDX-License-Identifier: GPL-3.0-only
-- Exemplu Interactiv KlastScript: Ferestre de Dialog TUI (dialog_ask și dialog_msg)
-- Rulează în KlastOS cu: run /examples/ro/bun_venit.ks

let nume = dialog_ask("Salut!", "Cum te cheamă?")
if len(nume) == 0 then
    nume = "Explorator"
end

let varsta = dialog_ask("Despre Tine", "Câți ani ai, " + nume + "?")
if len(varsta) == 0 then
    varsta = "10"
end

let mesaj = "Bine ai venit în KlastOS, " + nume + "! La " + varsta + " ani ești gata să programezi actori și pini GPIO pe Raspberry Pi împreună cu Mochi!"
dialog_msg("Bine ai venit!", mesaj)

print("Dialog încheiat pentru " + nume + " (" + varsta + " ani).")
