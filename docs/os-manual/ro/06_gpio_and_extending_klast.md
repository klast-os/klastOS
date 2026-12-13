# Capitolul 6: Controlul hardware (`GpioActor`) și extinderea KlastOS

## 6.1 Maparea sigură a pinilor GPIO și protecția prin listă albă

Interacțiunea directă cu lumea fizică — aprinderea LED-urilor, citirea butoanelor, comanda buzzerelor și a senzorilor — reprezintă jumătate din farmecul unei plăci Raspberry Pi. Pe *bare metal* însă, scrierea unei măști greșite în registrele `GPFSEL1` sau `GPFSEL4` poate întrerupe instantaneu consola serială UART (`GPIO 14/15`), poate corupe un transfer FAT32 pe cardul microSD (`GPIO 48..53`) sau poate bloca magistrala SDIO a cipului Wi-Fi CYW43 (`GPIO 34..39`).

KlastOS elimină acest risc acordând **proprietate exclusivă** asupra driverului `Bcm283xGpio<BASE>` (`PERIPHERAL_BASE + 0x0020_0000`) actorului **`GpioActor<G: GpioDevice>`** (`crates/services/src/gpio.rs`, `ActorId(4)`, `"gpio"`).

### Lista albă `USER_SAFE_GPIO_PINS` (19 pini)

Orice cerere `GpioCmd::SetMode`, `GpioCmd::Write` sau `GpioCmd::Read` este verificată față de `USER_SAFE_GPIO_PINS` înainte de a atinge registrele hardware `GPFSELn` (`+0x00..+0x14`), `GPSETn` (`+0x1C`), `GPCLRn` (`+0x28`) sau `GPLEVn` (`+0x34`):

| Pini BCM GPIO | Politică Conector 40 Pini | Justificare Tehnică |
| :--- | :---: | :--- |
| **`2, 3, 4, 5, 6, 12, 13, 16..=27`** *(19 pini)* | **PERMIȘI** | Linii digitale 3,3V expuse pe conectorul fizic cu 40 de pini, libere pentru proiecte. |
| **`0, 1`** | **BLOCAȚI** | Rezervați pentru identificarea plăcilor HAT EEPROM (`I2C0`). |
| **`7, 8, 9, 10, 11`** | **BLOCAȚI** | Rezervați magistralei `SPI0` (`CE1`, `CE0`, `MISO`, `MOSI`, `SCLK`). |
| **`14, 15`** | **BLOCAȚI** | Consola activă `UART0` (`PL011`) și transportul SLIP `UART1` (`MiniUart`). |
| **`34..=39`** | **BLOCAȚI** | Magistrala internă SDIO a modulului Wi-Fi `CYW43` (Pi Zero W / Zero 2 W). |
| **`48..=53`** | **BLOCAȚI** | Magistrala internă Arasan `EMMC` a cardului microSD (`StorageActor`). |

Suplimentar, `GpioActor` impune configurarea explicită a pinului ca `PinMode::Output` înainte de a accepta `GpioCmd::Write`, numără tranzițiile fiecărui pin și oferă jurnalizare în timp real sub QEMU (`gpio trace on`), astfel încât circuitele pot fi testate în `make run` înainte de conectarea pieselor fizice!

### Controlul GPIO din terminal și din KlastScript

Din **`ShellActor`**:
```text
klastos> gpio status
klastos> gpio mode 17 out
klastos> gpio write 17 1
klastos> gpio read 17
klastos> gpio trace on
```

Din **KlastScript** (`.ks` — ex. `run /examples/ro/led_intermitent.ks`):
```lua
-- Aprinde intermitent un LED conectat la BCM GPIO 17 (Pinul fizic 11) + rezistor 330 ohmi spre GND
let led = 17
gpio_mode(led, "OUTPUT")

for ciclu in 1..=5 do
    gpio_write(led, 1)
    sleep_ms(250)
    gpio_write(led, 0)
    sleep_ms(250)
end
```
La fiecare apel `gpio_write` sau `sleep_ms`, mașina virtuală `KlastScriptVm` trece în starea `WaitingForHost` sau `Sleeping` și cedează cooperativ procesorul planificatorului KlastOS — fără bucle blocante!

### Drivere integrate pentru electronică (PWM Servo, Sunet, Senzori și OLED `I2C1`)

Pe lângă citirile și scrierile digitale de bază, `GpioActor` implementează cinci protocoale hardware tipizate (`GpioCmd` în `crates/kernel/src/actor.rs`) utilizate în cele 11 proiecte practice din Volumul II — oferind automat valori simulate și jurnale de consolă atunci când rulează în QEMU:

- **`GpioCmd::SetServoAngle` (PWM Servo `50 Hz` pe `BCM 12, 18`):** Generează impulsuri hardware `PWM0` (`1000..=2000 µs` la perioada de `20 ms`) pentru poziționarea servomotoarelor `SG90` între `0°..=180°` (`servo_angle(pin, unghi)`).
- **`GpioCmd::StartTone` / `StopTone` (Sunet Piezo Cooperativ pe `BCM 12, 13, 18, 19`):** Produce unde dreptunghiulare `50..=8000 Hz` pe `PWM0`/`PWM1` (`tone(pin, hz, ms)` / `no_tone(pin)`), cedând procesorul între bătăile planificatorului și oprind automat sunetul la primirea `SystemCmd::PrepareShutdown`.
- **`GpioCmd::ReadDht` (Senzori `DHT11` / `DHT22` pe un singur fir):** Decodează cu protecție la *timeout* trenul de impulsuri la nivel de microsecundă (uzual pe `BCM 4`) și verifică suma de control pe 8 biți (`dht_read(pin, "DHT11")`).
- **`GpioCmd::ReadUltrasonic` (Sonar ultrasonic `HC-SR04`):** Emite un impuls `TRIG` de `10 µs` și măsoară durata ecoului pe `echo_pin` (`durata_us / 58`, domeniul `2..=400 cm` prin `ultrasonic_cm(trig, echo)`).
- **`GpioCmd::OledInit` / `OledClear` / `OledText` / `OledRect` / `OledLine` / `OledShow` (Ecran OLED `128×64` `SSD1306` pe `I2C1`):** Menține o pânză monocromă de `1.024` octeți în RAM și transmite cadrele prin controlerul hardware Broadcom `BSC1` (`I2C1` pe `BCM 2` SDA / `BCM 3` SCL, adresa `0x3C`).

---

## 6.2 Ghid pentru dezvoltatori: Scrierea și înregistrarea unui `Actor` propriu în Rust

Extinderea KlastOS cu un serviciu nou sau cu un actor de automatizare hardware nu necesită **nicio linie de cod `unsafe`** și urmează patru pași clari. Mai jos construim pas cu pas un actor **`HeartbeatActor`** (`"heartbeat"`) care comută starea pinului `GPIO 17` o dată pe secundă atunci când este activat din consolă.

### Pasul 1: Definirea mesajelor tipizate (`crates/kernel/src/actor.rs`)

Adăugați variantele de cerere și răspuns în enumerarea închisă `Message`, astfel încât compilatorul Rust să verifice static toate mesajele în întregul spațiu de lucru:

```rust
// În interiorul `pub enum Message` din `crates/kernel/src/actor.rs`:
HeartbeatToggle {
    reply_to: ActorId,
    enabled: bool,
},
HeartbeatAck {
    enabled: bool,
    toggles: u64,
},
```
*(Dacă mesajul conține tampoane alocate pe heap precum `String` sau `Vec<u8>`, adăugați capacitatea lor în `Message::owned_heap_bytes()` pentru contabilitatea exactă din `top`.)*

### Pasul 2: Implementarea trăsăturii `klastos_kernel::Actor` (`crates/services/src/heartbeat.rs`)

Deoarece `crates/services` impune `#![forbid(unsafe_code)]`, noul actor este garantat sigur în memorie la compilare:

```rust
// SPDX-License-Identifier: GPL-3.0-only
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
                // Bătaie planificator la 40 Hz -> 40 de bătăi = 1,0 secundă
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
            // Opțional: oprește curat ieșirile la comanda `shutdown` / `poweroff`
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

### Pasul 3: Lansarea actorului la boot (`crates/bsp-rpi-zero/src/main.rs` & `crates/bsp-rpi3/src/main.rs`)

Exportați `HeartbeatActor` în `crates/services/src/lib.rs` și înregistrați-l cu `Scheduler::spawn` (cu `subscribe_ticks = true` pentru a primi evenimentele `Message::Tick` la `40 Hz`):

```rust
let heartbeat_id = scheduler.spawn(Box::new(HeartbeatActor::new()), true);
let _ = scheduler.send_from_kernel(heartbeat_id, Message::Bootstrap);
```

### Pasul 4: Adăugarea comenzii în `ShellActor` și compilarea nucleului

În `crates/services/src/shell.rs`, adăugați ramura `"heartbeat"` în `execute_command` pentru a căuta `ctx.lookup_actor(HEARTBEAT_ACTOR_NAME)` și a trimite `Message::HeartbeatToggle`, apoi tratați `Message::HeartbeatAck` în `ShellActor::handle`. Recompilați și testați în QEMU:

```bash
# Verifică absența oricărei dependențe std și compilează ARMv6 (kernel.img) + AArch64 (kernel8.img)
make check-nostd
make build
make run-rpi-zero2
```

Actorul dumneavoastră apare imediat în `ps` și `top`, cu propriul `ActorId`, contor de mesaje, adâncime a cutiei poștale (`0/256`) și atribuire exactă a memoriei *heap*!
