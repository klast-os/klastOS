-- SPDX-License-Identifier: GPL-3.0-only
-- KlastScript Classic Game: Guess the Secret Number (1..100)
-- Shows off rand_int(1, 100), while, if/elseif/else, and non-blocking input_num().
-- Run inside KlastOS with: run /examples/en/guess_number.ks

print("=== Guess Mochi's Secret Number (1..100) ===")

let secret = rand_int(1, 100)
let tries = 0
let guessed = false

while not guessed do
    let guess = input_num("Your guess (1..100): ")
    tries = tries + 1

    if guess < secret then
        print("  -> Too low! Aim higher.")
    elseif guess > secret then
        print("  -> Too high! Aim lower.")
    else
        guessed = true
        let msg = "Bravo! Secret was " + str(secret) + " — solved in " + str(tries) + " tries!"
        dialog_msg("Winner!", msg)
    end
end
