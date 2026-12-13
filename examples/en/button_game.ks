-- Electronics Project 3: Push-Button Reflex Speed Tester
let led_pin = 17
let btn_pin = 23

gpio_mode(led_pin, "OUTPUT")
gpio_mode(btn_pin, "INPUT")
gpio_write(led_pin, 0)

print("Get ready... Wait for the LED on GPIO 17 to light up!")
sleep_ms(rand_int(800, 2000))

if gpio_read(btn_pin) == 1 then
    print("Oops! False start — you pressed before the LED turned ON!")
else
    print(">>> LED ON! PRESS THE BUTTON NOW! <<<")
    gpio_write(led_pin, 1)

    let elapsed_ms = 0
    let pressed = false
    while elapsed_ms < 2500 do
        if gpio_read(btn_pin) == 1 then
            pressed = true
            break
        end
        sleep_ms(10)
        elapsed_ms = elapsed_ms + 10
    end

    gpio_write(led_pin, 0)

    if pressed then
        dialog_msg("Reflex Score", "Your reaction time: " + str(elapsed_ms) + " ms!")
    else
        print("No press detected within 2500 ms (in QEMU, GPIO 23 stays 0).")
    end
end
