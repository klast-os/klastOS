# Chapter 6: Hardware Control (`GpioActor`) & Extending KlastOS

## 6.1 Safe GPIO Pin Mapping & Allowlist Architecture

Direct physical computing—blinking LEDs, reading push-buttons, driving buzzers, and triggering relays—is central to the Raspberry Pi experience. On bare metal, however, writing an unintended bitmask to `GPFSEL1` or `GPFSEL4` can instantly disconnect the active UART console (`GPIO 14/15`), corrupt an in-flight FAT32 SD card transfer (`GPIO 48..53`), or drop the CYW43 Wi-Fi SDIO bus (`GPIO 34..39`).

KlastOS solves this cleanly by giving **exclusive ownership** of `Bcm283xGpio<BASE>` (`PERIPHERAL_BASE + 0x0020_0000`) to **`GpioActor<G: GpioDevice>`** (`crates/services/src/gpio.rs`, `ActorId(4)`, `"gpio"`).

### The 19-Pin `USER_SAFE_GPIO_PINS` Allowlist

Every `GpioCmd::SetMode`, `GpioCmd::Write`, and `GpioCmd::Read` message is validated against `USER_SAFE_GPIO_PINS` before touching `GPFSELn` (`+0x00..+0x14`), `GPSETn` (`+0x1C`), `GPCLRn` (`+0x28`), or `GPLEVn` (`+0x34`):

| BCM GPIO Pin(s) | 40-Pin Header Policy | Reason |
| :--- | :---: | :--- |
| **`2, 3, 4, 5, 6, 12, 13, 16..=27`** *(19 pins)* | **ALLOWED** | User-accessible 3.3V digital I/O pins exposed on the 40-pin Raspberry Pi header. |
| **`0, 1`** | **BLOCKED** | Reserved for HAT ID EEPROM (`I2C0`). |
| **`7, 8, 9, 10, 11`** | **BLOCKED** | Reserved for `SPI0` bus (`CE1`, `CE0`, `MISO`, `MOSI`, `SCLK`). |
| **`14, 15`** | **BLOCKED** | Active `UART0` (`PL011` console) / `UART1` (`MiniUart` SLIP transport). |
| **`34..=39`** | **BLOCKED** | Internal `CYW43` Wi-Fi SDIO bus on Pi Zero W / Zero 2 W. |
| **`48..=53`** | **BLOCKED** | Internal Arasan `EMMC` microSD card bus (`StorageActor`). |

In addition, `GpioActor` requires a pin to be explicitly configured as `PinMode::Output` before accepting `GpioCmd::Write`, tracks per-pin transition counters, and supports live QEMU trace logging (`gpio trace on`) so hardware experiments can be debugged inside `make run` before wiring physical circuits!

### Controlling GPIO from the Shell & KlastScript

From **`ShellActor`**:
```text
klastos> gpio status
klastos> gpio mode 17 out
klastos> gpio write 17 1
klastos> gpio read 17
klastos> gpio trace on
```

From **KlastScript** (`.ks` — e.g., `run /examples/en/blink.ks`):
```lua
-- Blink an LED wired to BCM GPIO 17 (Physical Pin 11) + 330-ohm resistor to GND
let led = 17
gpio_mode(led, "OUTPUT")

for cycle in 1..=5 do
    gpio_write(led, 1)
    sleep_ms(250)
    gpio_write(led, 0)
    sleep_ms(250)
end
```
Whenever a `.ks` script calls `gpio_write` or `sleep_ms`, `KlastScriptVm` transitions to `ExecutionState::WaitingForHost` or `ExecutionState::Sleeping` and yields cooperatively to the KlastOS scheduler—zero busy-wait loops!

### Integrated Physical-Computing Drivers (Servo PWM, Audio, Sensors & `I2C1` OLED)

Beyond basic digital pin reads and writes, `GpioActor` implements five typed physical-computing protocols (`GpioCmd` in `crates/kernel/src/actor.rs`) used across Volume II's 11 electronics projects—automatically providing deterministic mock readings and console traces when running inside QEMU:

- **`GpioCmd::SetServoAngle` (`50 Hz` Servo PWM on `BCM 12, 18`):** Drives hardware `PWM0` (`1000..=2000 µs` pulse widths inside a `20 ms` frame) to position `SG90` micro-servos across `0°..=180°` (`servo_angle(pin, deg)`).
- **`GpioCmd::StartTone` / `StopTone` (Cooperative Piezo Audio on `BCM 12, 13, 18, 19`):** Generates `50..=8000 Hz` 50% duty-cycle square waves on `PWM0`/`PWM1` (`tone(pin, hz, ms)` / `no_tone(pin)`), yielding between scheduler ticks and automatically silencing active outputs on `SystemCmd::PrepareShutdown`.
- **`GpioCmd::ReadDht` (`DHT11` / `DHT22` Single-Wire Sensor):** Executes a timeout-guarded microsecond handshake (typically on `BCM 4`) with 40-bit checksum validation (`dht_read(pin, "DHT11")`).
- **`GpioCmd::ReadUltrasonic` (`HC-SR04` Sonar Distance Sensor):** Emits a `10 µs` trigger pulse on `trig_pin` and measures echo time-of-flight on `echo_pin` (`duration_us / 58`, `2..=400 cm` via `ultrasonic_cm(trig, echo)`).
- **`GpioCmd::OledInit` / `OledClear` / `OledText` / `OledRect` / `OledLine` / `OledShow` (`128×64` `SSD1306` over `I2C1`):** Maintains a `1,024`-byte off-screen monochrome canvas and flushes 8-page frames over Broadcom `BSC1` (`I2C1` on `BCM 2` SDA / `BCM 3` SCL at `0x3C`).

---

## 6.2 Developer Guide: Writing & Registering a Custom `Actor` in Rust

Extending KlastOS with a brand-new system service or hardware automation actor requires **zero `unsafe` code** and follows four deterministic steps. Below is a complete, minimal walkthrough creating a cooperative **`HeartbeatActor`** (`"heartbeat"`) that toggles `GPIO 17` every second when enabled from the shell.

### Step 1: Define Typed Protocol Messages (`crates/kernel/src/actor.rs`)

Add your request/response variants to the closed `Message` enum so the Rust compiler verifies all message payloads across the entire workspace:

```rust
// Inside `pub enum Message` in `crates/kernel/src/actor.rs`:
HeartbeatToggle {
    reply_to: ActorId,
    enabled: bool,
},
HeartbeatAck {
    enabled: bool,
    toggles: u64,
},
```
*(If your variant owns heap buffers like `String` or `Vec<u8>`, add its capacity to `Message::owned_heap_bytes()` so `top` transfers memory attribution accurately.)*

### Step 2: Implement `klastos_kernel::Actor` (`crates/services/src/heartbeat.rs`)

Because `crates/services` enforces `#![forbid(unsafe_code)]`, your actor is guaranteed memory-safe at compile time:

```rust
// SPDX-License-Identifier: GPL-3.0-only
use alloc::format;
use klastos_hal::{PinLevel, PinMode};
use klastos_kernel::{Actor, Context, GpioCmd, Message};
use crate::gpio::GPIO_ACTOR_NAME;

pub const HEARTBEAT_ACTOR_NAME: &str = "heartbeat";

pub struct HeartbeatActor {
    enabled: bool,
    high: bool,
    tick_div: u32,
    toggles: u64,
}

impl HeartbeatActor {
    pub const fn new() -> Self {
        Self { enabled: false, high: false, tick_div: 0, toggles: 0 }
    }
}

impl Actor for HeartbeatActor {
    fn name(&self) -> &'static str {
        HEARTBEAT_ACTOR_NAME
    }

    fn handle(&mut self, msg: Message, ctx: &mut Context<'_>) {
        match msg {
            Message::Bootstrap => {
                if let Some(gpio_id) = ctx.lookup_actor(GPIO_ACTOR_NAME) {
                    let _ = ctx.send(
                        gpio_id,
                        Message::GpioRequest {
                            reply_to: ctx.self_id(),
                            cmd: GpioCmd::SetMode { pin: 17, mode: PinMode::Output },
                        },
                    );
                }
            }
            Message::HeartbeatToggle { reply_to, enabled } => {
                self.enabled = enabled;
                self.tick_div = 0;
                let _ = ctx.send(
                    reply_to,
                    Message::HeartbeatAck { enabled: self.enabled, toggles: self.toggles },
                );
            }
            Message::Tick { .. } if self.enabled => {
                self.tick_div += 1;
                // 40 Hz scheduler tick -> 40 ticks = 1.0 second
                if self.tick_div >= 40 {
                    self.tick_div = 0;
                    self.high = !self.high;
                    self.toggles += 1;
                    if let Some(gpio_id) = ctx.lookup_actor(GPIO_ACTOR_NAME) {
                        let level = if self.high { PinLevel::High } else { PinLevel::Low };
                        let _ = ctx.send(
                            gpio_id,
                            Message::GpioRequest {
                                reply_to: ctx.self_id(),
                                cmd: GpioCmd::Write { pin: 17, level },
                            },
                        );
                    }
                }
            }
            // Optional: drive outputs low cleanly during orderly `shutdown` / `poweroff`
            Message::SystemControl(
                klastos_kernel::SystemCmd::PrepareShutdown,
            ) => {
                self.enabled = false;
            }
            _ => {}
        }
    }
}
```

### Step 3: Spawn the Actor at Boot (`crates/bsp-rpi-zero/src/main.rs` & `crates/bsp-rpi3/src/main.rs`)

Export `HeartbeatActor` from `crates/services/src/lib.rs` and register it with `Scheduler::spawn` (passing `subscribe_ticks = true` so it receives `40 Hz` `Message::Tick` events):

```rust
let heartbeat_id = scheduler.spawn(Box::new(HeartbeatActor::new()), true);
let _ = scheduler.send_from_kernel(heartbeat_id, Message::Bootstrap);
```

### Step 4: Wire a CLI Subcommand & Build Both Kernels

In `crates/services/src/shell.rs`, match `"heartbeat"` in `execute_command` to look up `ctx.lookup_actor(HEARTBEAT_ACTOR_NAME)` and send `Message::HeartbeatToggle`, then format `Message::HeartbeatAck` in `ShellActor::handle`. Finally, compile and test in QEMU:

```bash
# Verify zero std dependencies and compile ARMv6 (kernel.img) + AArch64 (kernel8.img)
make check-nostd
make build
make run-rpi-zero2
```

Your custom actor immediately appears in `ps` and `top` with its own `ActorId`, message counter, `0/256` mailbox depth, and exact heap byte attribution!
