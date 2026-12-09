// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! `GpioActor`: isolated hardware GPIO service actor enforcing a strict 40-pin Raspberry Pi
//! header safety allowlist and providing QEMU-inspectable pin transition logging.
//!
//! User programs (such as **KlastScript** `.ks` scripts) never touch GPIO MMIO registers directly;
//! instead, they send typed [`Message::GpioRequest`] messages to `GpioActor`, which rejects
//! accidental reconfiguration of protected system buses:
//! - `BCM 0..=1`   : Reserved HAT ID EEPROM (`ID_SD` / `ID_SC`)
//! - `BCM 7..=11`  : System `SPI0` bus (`CE1`, `CE0`, `MISO`, `MOSI`, `SCLK`)
//! - `BCM 14..=15` : System Serial Console & SLIP Bridge (`UART0` / `UART1` `TXD`/`RXD`)
//! - `BCM 28..=53` : Internal SoC SD/EMMC (`48..=53`), `CYW43` Wi-Fi SDIO (`34..=39`), & LEDs

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use klastos_hal::{GpioDevice, GpioPinSnapshot, PinLevel, PinMode};
use klastos_kernel::{Actor, Context, GpioCmd, GpioEvent, Message};

/// Canonical directory name registered by [`GpioActor`].
pub const GPIO_ACTOR_NAME: &str = "gpio";

/// Sorted allowlist of user-accessible BCM GPIO numbers on the Raspberry Pi 40-pin header
/// (`UART0/1`, `SPI0`, HAT EEPROM, and internal SD/EMMC/SDIO lines are excluded).
pub const USER_SAFE_GPIO_PINS: &[u8] = &[
    2, 3, 4, 5, 6, 12, 13, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27,
];

const MAX_TRACKED_PINS: usize = 54;

/// Explains whether `pin` is permitted for user/KlastScript access, returning `Err(reason)`
/// when `pin` belongs to a protected system peripheral.
pub fn validate_user_gpio_pin(pin: u8) -> Result<(), String> {
    if USER_SAFE_GPIO_PINS.contains(&pin) {
        return Ok(());
    }
    let reason = match pin {
        0 | 1 => format!(
            "GPIO {pin} is reserved for HAT ID EEPROM (I2C0) and blocked by GpioActor safety allowlist"
        ),
        7..=11 => format!(
            "GPIO {pin} is reserved for system SPI0 bus (BCM 7..11) and blocked by GpioActor safety allowlist"
        ),
        14 | 15 => format!(
            "GPIO {pin} is reserved for system UART0/UART1 serial console & SLIP bridge and blocked by GpioActor"
        ),
        34..=39 => format!(
            "GPIO {pin} is wired internally to on-board CYW43 Wi-Fi SDIO and blocked by GpioActor"
        ),
        48..=53 => format!(
            "GPIO {pin} is wired internally to Arasan SD/EMMC storage and blocked by GpioActor"
        ),
        28..=53 => format!(
            "GPIO {pin} is an internal SoC system line (not on user 40-pin allowlist)"
        ),
        _ => format!("GPIO {pin} exceeds BCM283x pin range (0..=53)"),
    };
    Err(reason)
}

/// Isolated GPIO service actor owning [`GpioDevice`] and enforcing [`USER_SAFE_GPIO_PINS`].
pub struct GpioActor<D: GpioDevice> {
    device: D,
    trace_enabled: bool,
    modes: [PinMode; MAX_TRACKED_PINS],
    levels: [PinLevel; MAX_TRACKED_PINS],
    transitions: [u64; MAX_TRACKED_PINS],
}

impl<D: GpioDevice> GpioActor<D> {
    /// Creates a new [`GpioActor`] owning `device`, with QEMU/console transition tracing
    /// initialized to `trace_enabled`.
    pub const fn new(device: D, trace_enabled: bool) -> Self {
        Self {
            device,
            trace_enabled,
            modes: [PinMode::Input; MAX_TRACKED_PINS],
            levels: [PinLevel::Low; MAX_TRACKED_PINS],
            transitions: [0; MAX_TRACKED_PINS],
        }
    }

    fn handle_cmd(&mut self, cmd: GpioCmd, ctx: &mut Context<'_>) -> GpioEvent {
        match cmd {
            GpioCmd::SetMode { pin, mode } => {
                if let Err(reason) = validate_user_gpio_pin(pin) {
                    return GpioEvent::Error {
                        pin,
                        message: reason,
                    };
                }
                match self.device.set_mode(pin, mode) {
                    Ok(()) => {
                        let idx = pin as usize;
                        self.modes[idx] = mode;
                        self.transitions[idx] = self.transitions[idx].saturating_add(1);
                        let msg = format!("[gpio] BCM{pin} mode -> {mode}");
                        if self.trace_enabled {
                            ctx.emit_console(format!("{msg}\n"));
                        }
                        GpioEvent::Ok {
                            pin,
                            level: Some(self.levels[idx]),
                            message: msg,
                        }
                    }
                    Err(err) => GpioEvent::Error {
                        pin,
                        message: format!("GPIO {pin} set_mode({mode}) failed: {err}"),
                    },
                }
            }

            GpioCmd::Write { pin, level } => {
                if let Err(reason) = validate_user_gpio_pin(pin) {
                    return GpioEvent::Error {
                        pin,
                        message: reason,
                    };
                }
                let idx = pin as usize;
                if self.modes[idx] != PinMode::Output {
                    return GpioEvent::Error {
                        pin,
                        message: format!(
                            "GPIO {pin} is currently configured as INPUT; call gpio_mode({pin}, \"OUTPUT\") before gpio_write"
                        ),
                    };
                }
                match self.device.write(pin, level) {
                    Ok(()) => {
                        self.levels[idx] = level;
                        self.transitions[idx] = self.transitions[idx].saturating_add(1);
                        let msg = format!("[gpio] BCM{pin} <= {level}");
                        if self.trace_enabled {
                            ctx.emit_console(format!("{msg}\n"));
                        }
                        GpioEvent::Ok {
                            pin,
                            level: Some(level),
                            message: msg,
                        }
                    }
                    Err(err) => GpioEvent::Error {
                        pin,
                        message: format!("GPIO {pin} write({level}) failed: {err}"),
                    },
                }
            }

            GpioCmd::Read { pin } => {
                if let Err(reason) = validate_user_gpio_pin(pin) {
                    return GpioEvent::Error {
                        pin,
                        message: reason,
                    };
                }
                match self.device.read(pin) {
                    Ok(level) => {
                        let idx = pin as usize;
                        self.levels[idx] = level;
                        GpioEvent::Ok {
                            pin,
                            level: Some(level),
                            message: format!("[gpio] BCM{pin} => {level}"),
                        }
                    }
                    Err(err) => GpioEvent::Error {
                        pin,
                        message: format!("GPIO {pin} read() failed: {err}"),
                    },
                }
            }

            GpioCmd::SetTrace { enabled } => {
                self.trace_enabled = enabled;
                let state = if enabled { "enabled" } else { "disabled" };
                GpioEvent::Ok {
                    pin: 0,
                    level: None,
                    message: format!("gpio: live console pin tracing {state}"),
                }
            }

            GpioCmd::QueryStatus => {
                let mut pins = Vec::with_capacity(USER_SAFE_GPIO_PINS.len());
                for &pin in USER_SAFE_GPIO_PINS {
                    let idx = pin as usize;
                    let level = self.device.read(pin).unwrap_or(self.levels[idx]);
                    self.levels[idx] = level;
                    pins.push(GpioPinSnapshot {
                        pin,
                        mode: self.modes[idx],
                        level,
                        transitions: self.transitions[idx],
                    });
                }
                GpioEvent::StatusReport {
                    trace_enabled: self.trace_enabled,
                    pins,
                    allowed_pins: USER_SAFE_GPIO_PINS,
                }
            }
        }
    }
}

impl<D: GpioDevice> Actor for GpioActor<D> {
    fn name(&self) -> &'static str {
        GPIO_ACTOR_NAME
    }

    fn handle(&mut self, msg: Message, ctx: &mut Context<'_>) {
        match msg {
            Message::GpioRequest { reply_to, cmd } => {
                let event = self.handle_cmd(cmd, ctx);
                let _ = ctx.send(reply_to, Message::GpioResponse(event));
            }
            Message::Ping {
                reply_to,
                seq,
                sent_ticks,
            } => {
                let _ = ctx.send(
                    reply_to,
                    Message::Pong {
                        from: ctx.self_id(),
                        seq,
                        sent_ticks,
                    },
                );
            }
            _ => {}
        }
    }
}
