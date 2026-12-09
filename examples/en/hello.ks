-- SPDX-License-Identifier: GPL-3.0-only
-- KlastScript Example: Functions, Recursion, Loops, Lists, Strings & User Input
-- Run inside KlastOS with: run /examples/en/hello.ks

func greet(person)
    if len(person) == 0 then
        return "Hello, curious explorer! Welcome to KlastScript on KlastOS!"
    else
        return "Hello, " + person + "! Welcome to KlastScript on KlastOS!"
    end
end

func factorial(n)
    if n <= 1 then
        return 1
    end
    return n * factorial(n - 1)
end

print("=== KlastScript Educational Demo ===")
let name = input("What is your name? ")
print(greet(name))

print("Computing factorials with recursion (1..5):")
for i in 1..6 do
    print("  " + str(i) + "! = " + str(factorial(i)))
end

let topics = ["Actors", "GPIO", "2D Canvas", "Raspberry Pi"]
print("Topics to explore (" + str(len(topics)) + " total):")
for idx in 0..len(topics) do
    print("  [" + str(idx) + "] " + topics[idx])
end
