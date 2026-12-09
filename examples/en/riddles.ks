-- SPDX-License-Identifier: GPL-3.0-only
-- ============================================================================
-- Part 2 Capstone Project: Mochi's Riddle Quiz
-- Run inside KlastOS with: run /examples/en/riddles.ks
-- ============================================================================

-- 1. Function checking if the player's answer matches (lowercase or capitalized)
func check_answer(player_guess, lower_word, cap_word)
    if player_guess == lower_word or player_guess == cap_word then
        return true
    else
        return false
    end
end

-- 2. Function turning the final score into an official Explorer Rank
func compute_rank(score, total)
    if score == total then
        return "Grand Riddle Master!"
    elseif score >= 3 then
        return "Mochi's Clever Detective!"
    elseif score >= 1 then
        return "Curious Explorer!"
    else
        return "Brave Apprentice — Try again!"
    end
end

-- 3. Parallel lists storing the riddles and their matching secret answers
let questions = [
    "I have hands yet cannot clap; I run all day yet never walk. What am I? (one word)",
    "What has lots of keys, yet opens zero doors? (one word)",
    "The more you take away from it, the bigger it grows! What is it? (one word)",
    "I have cities, rivers, and mountains, yet zero water or trees! What am I? (one word)",
    "At what index number does every KlastScript list start?"
]

let answers_low = ["clock", "keyboard", "hole", "map", "0"]
let answers_cap = ["Clock", "Keyboard", "Hole", "Map", "zero"]

let total = len(questions)
let score = 0

dialog_msg(
    "Mochi's Riddle Quiz",
    "Mochi prepared " + str(total) + " riddles for you! Type a one-word answer for each riddle."
)

-- 4. Loop from index 0 up to total - 1
for i in 0..total do
    let nr = i + 1
    let header = "Riddle " + str(nr) + " / " + str(total)
    let guess = dialog_ask(header, questions[i])

    if check_answer(guess, answers_low[i], answers_cap[i]) then
        score = score + 1
        print("[#" + str(nr) + "] Correct! -> Score: " + str(score))
        dialog_msg("Bravo!", "Spot on! The answer is '" + answers_low[i] + "'!")
    else
        print("[#" + str(nr) + "] Answered: '" + guess + "' | Expected: " + answers_low[i])
        dialog_msg("Almost!", "Good try! Mochi's answer was: " + answers_low[i])
    end
end

-- 5. Present the final rank inside a framed dialog_msg trophy card!
let rank = compute_rank(score, total)
let summary = "Score: " + str(score) + " / " + str(total) + " — " + rank
dialog_msg("Final Rank", summary)
print("=== " + summary + " ===")
