-- SPDX-License-Identifier: GPL-3.0-only
-- KlastScript Interactive Example: TUI Dialog Boxes (dialog_ask & dialog_msg)
-- Run inside KlastOS with: run /examples/en/greet.ks

let name = dialog_ask("Hello!", "What is your name?")
if len(name) == 0 then
    name = "Explorer"
end

let age = dialog_ask("About You", "How old are you, " + name + "?")
if len(age) == 0 then
    age = "10"
end

let message = "Welcome to KlastOS, " + name + "! At " + age + " years old, you are ready to program actors and GPIO pins on a Raspberry Pi with Mochi!"
dialog_msg("Welcome!", message)

print("Dialog finished for " + name + " (age " + age + ").")
