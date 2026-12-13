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

use klastos_gfx::{Oled128x64, SSD1306_DEFAULT_I2C_ADDR};
use klastos_hal::{GpioDevice, GpioPinSnapshot, PinLevel, PinMode};
use klastos_kernel::{Actor, ActorId, Context, GpioCmd, GpioEvent, Message};

/// Canonical directory name registered by [`GpioActor`].
pub const GPIO_ACTOR_NAME: &str = "gpio";

/// Sorted allowlist of user-accessible BCM GPIO numbers on the Raspberry Pi 40-pin header
/// (`UART0/1`, `SPI0`, HAT EEPROM, and internal SD/EMMC/SDIO lines are excluded).
pub const USER_SAFE_GPIO_PINS: &[u8] = &[
    2, 3, 4, 5, 6, 12, 13, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27,
];

/// Hardware PWM0-capable BCM GPIO pins allowed for 50 Hz RC servo control (`SG90` etc.).
pub const USER_SERVO_PWM_PINS: &[u8] = &[12, 18];

/// Hardware PWM0/PWM1-capable BCM GPIO pins allowed for square-wave piezo buzzer audio (`tone`).
pub const USER_TONE_PWM_PINS: &[u8] = &[12, 13, 18, 19];

const MAX_TRACKED_PINS: usize = 54;

const NOTE_NAMES_C1_TO_B8: [&str; 96] = [
    "C1", "C#1", "D1", "D#1", "E1", "F1", "F#1", "G1", "G#1", "A1", "A#1", "B1", "C2", "C#2",
    "D2", "D#2", "E2", "F2", "F#2", "G2", "G#2", "A2", "A#2", "B2", "C3", "C#3", "D3", "D#3",
    "E3", "F3", "F#3", "G3", "G#3", "A3", "A#3", "B3", "C4", "C#4", "D4", "D#4", "E4", "F4",
    "F#4", "G4", "G#4", "A4", "A#4", "B4", "C5", "C#5", "D5", "D#5", "E5", "F5", "F#5", "G5",
    "G#5", "A5", "A#5", "B5", "C6", "C#6", "D6", "D#6", "E6", "F6", "F#6", "G6", "G#6", "A6",
    "A#6", "B6", "C7", "C#7", "D7", "D#7", "E7", "F7", "F#7", "G7", "G#7", "A7", "A#7", "B7",
    "C8", "C#8", "D8", "D#8", "E8", "F8", "F#8", "G8", "G#8", "A8", "A#8", "B8",
];

const OCT8_TENTHS_HZ: [u32; 12] = [
    41_860, 44_349, 46_986, 49_780, 52_740, 55_877, 59_199, 62_719, 66_449, 70_400, 74_586, 79_021,
];

/// Returns the nearest 12-TET musical pitch label (`"C1".."B8"`, e.g. `440 -> "A4"`, `262 -> "C4"`)
/// using pure integer arithmetic (`no_std`, zero floating-point).
pub fn freq_to_note_name(freq_hz: u16) -> &'static str {
    if freq_hz == 0 {
        return "REST";
    }
    let target_tenths = (freq_hz as u32) * 10;
    let mut best_idx = 0usize;
    let mut best_diff = u32::MAX;
    for oct in 1u32..=8 {
        let shift = 8 - oct;
        for (semi, &oct8_val) in OCT8_TENTHS_HZ.iter().enumerate() {
            let note_tenths = oct8_val >> shift;
            let diff = target_tenths.abs_diff(note_tenths);
            if diff < best_diff {
                best_diff = diff;
                best_idx = ((oct - 1) as usize) * 12 + semi;
            }
        }
    }
    NOTE_NAMES_C1_TO_B8[best_idx]
}

/// Validates that `pin` is both user-safe and wired to BCM283x hardware PWM0/PWM1 (`BCM 12, 13, 18, 19`).
pub fn validate_tone_pwm_pin(pin: u8) -> Result<(), String> {
    validate_user_gpio_pin(pin)?;
    if USER_TONE_PWM_PINS.contains(&pin) {
        Ok(())
    } else {
        Err(format!(
            "GPIO {pin} does not support hardware PWM audio; wire your passive piezo buzzer to GPIO 18 (Pin 12), GPIO 12 (Pin 32), GPIO 13 (Pin 33), or GPIO 19 (Pin 35)"
        ))
    }
}

/// Validates that `pin` is both user-safe and wired to the BCM283x hardware PWM0 channel (`BCM 12` or `BCM 18`).
pub fn validate_servo_pwm_pin(pin: u8) -> Result<(), String> {
    validate_user_gpio_pin(pin)?;
    if USER_SERVO_PWM_PINS.contains(&pin) {
        Ok(())
    } else {
        Err(format!(
            "GPIO {pin} does not support hardware 50 Hz servo PWM0; wire your servo signal wire to GPIO 18 (Pin 12) or GPIO 12 (Pin 32)"
        ))
    }
}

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

#[derive(Debug, Clone, Copy)]
struct ActiveTone {
    pin: u8,
    freq_hz: u16,
    duration_ms: u32,
    simulated: bool,
    deadline_us: u64,
    reply_to: ActorId,
}

#[inline]
const fn pwm_channel_index(pin: u8) -> usize {
    if matches!(pin, 13 | 19) { 1 } else { 0 }
}

/// Isolated GPIO service actor owning [`GpioDevice`], cooperative PWM tone timers, and an [`Oled128x64`] buffer.
pub struct GpioActor<D: GpioDevice> {
    device: D,
    trace_enabled: bool,
    modes: [PinMode; MAX_TRACKED_PINS],
    levels: [PinLevel; MAX_TRACKED_PINS],
    transitions: [u64; MAX_TRACKED_PINS],
    active_tones: [Option<ActiveTone>; 2],
    oled: Oled128x64,
    oled_initialized: bool,
    oled_connected: bool,
    oled_simulated: bool,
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
            active_tones: [None; 2],
            oled: Oled128x64::new(),
            oled_initialized: false,
            oled_connected: false,
            oled_simulated: false,
        }
    }

    fn preempt_pwm_channel(
        &mut self,
        chan: usize,
        incoming_pin: u8,
        incoming_reply_to: Option<ActorId>,
        ctx: &mut Context<'_>,
    ) {
        if let Some(prev) = self.active_tones[chan].take() {
            if prev.pin != incoming_pin {
                let _ = self.device.stop_tone(prev.pin);
                self.levels[prev.pin as usize] = PinLevel::Low;
            }
            if incoming_reply_to != Some(prev.reply_to) {
                let _ = ctx.send(
                    prev.reply_to,
                    Message::GpioResponse(GpioEvent::ToneOk {
                        pin: prev.pin,
                        freq_hz: prev.freq_hz,
                        duration_ms: prev.duration_ms,
                        simulated: prev.simulated,
                        message: format!("[gpio] tone BCM{} stopped early", prev.pin),
                    }),
                );
            }
        }
    }

    fn expire_due_tones(&mut self, ctx: &mut Context<'_>) {
        let now_us = ctx.now_micros();
        for slot in &mut self.active_tones {
            if let Some(active) = *slot
                && now_us >= active.deadline_us
            {
                *slot = None;
                let _ = self.device.stop_tone(active.pin);
                let idx = active.pin as usize;
                self.modes[idx] = PinMode::Output;
                self.levels[idx] = PinLevel::Low;
                self.transitions[idx] = self.transitions[idx].saturating_add(1);
                let note = freq_to_note_name(active.freq_hz);
                let msg = format!(
                    "[gpio] tone BCM{} complete ({} Hz ~{note}, {} ms -> silent)",
                    active.pin, active.freq_hz, active.duration_ms
                );
                if self.trace_enabled {
                    ctx.emit_console(format!("{msg}\n"));
                }
                let _ = ctx.send(
                    active.reply_to,
                    Message::GpioResponse(GpioEvent::ToneOk {
                        pin: active.pin,
                        freq_hz: active.freq_hz,
                        duration_ms: active.duration_ms,
                        simulated: active.simulated,
                        message: msg,
                    }),
                );
            }
        }
    }

    fn handle_cmd(
        &mut self,
        reply_to: ActorId,
        cmd: GpioCmd,
        ctx: &mut Context<'_>,
    ) -> Option<GpioEvent> {
        let ev = match cmd {
            GpioCmd::SetMode { pin, mode } => {
                if let Err(reason) = validate_user_gpio_pin(pin) {
                    return Some(GpioEvent::Error {
                        pin,
                        message: reason,
                    });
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
                    return Some(GpioEvent::Error {
                        pin,
                        message: reason,
                    });
                }
                let idx = pin as usize;
                if self.modes[idx] != PinMode::Output {
                    return Some(GpioEvent::Error {
                        pin,
                        message: format!(
                            "GPIO {pin} is currently configured as INPUT; call gpio_mode({pin}, \"OUTPUT\") before gpio_write"
                        ),
                    });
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
                    return Some(GpioEvent::Error {
                        pin,
                        message: reason,
                    });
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

            GpioCmd::SetServoAngle { pin, degrees } => {
                if let Err(reason) = validate_servo_pwm_pin(pin) {
                    return Some(GpioEvent::Error {
                        pin,
                        message: reason,
                    });
                }
                self.preempt_pwm_channel(0, pin, None, ctx);
                let clamped = degrees.min(180);
                match self.device.set_servo_angle(pin, clamped) {
                    Ok((pulse_us, simulated)) => {
                        let idx = pin as usize;
                        self.modes[idx] = PinMode::Output;
                        self.transitions[idx] = self.transitions[idx].saturating_add(1);
                        let tag = if simulated { " (QEMU PWM0 mock)" } else { " (50 Hz PWM0)" };
                        let msg = format!(
                            "[gpio] servo BCM{pin} -> {clamped} deg ({pulse_us} us{tag})"
                        );
                        if self.trace_enabled {
                            ctx.emit_console(format!("{msg}\n"));
                        }
                        GpioEvent::ServoOk {
                            pin,
                            degrees: clamped,
                            pulse_us,
                            simulated,
                            message: msg,
                        }
                    }
                    Err(err) => GpioEvent::Error {
                        pin,
                        message: format!("GPIO {pin} servo_angle({clamped}) failed: {err}"),
                    },
                }
            }

            GpioCmd::StartTone {
                pin,
                freq_hz,
                duration_ms,
            } => {
                if let Err(reason) = validate_tone_pwm_pin(pin) {
                    return Some(GpioEvent::Error {
                        pin,
                        message: reason,
                    });
                }
                let chan = pwm_channel_index(pin);
                if freq_hz == 0 || duration_ms == 0 {
                    self.preempt_pwm_channel(chan, pin, Some(reply_to), ctx);
                    return Some(match self.device.stop_tone(pin) {
                        Ok(simulated) => {
                            let idx = pin as usize;
                            self.modes[idx] = PinMode::Output;
                            self.levels[idx] = PinLevel::Low;
                            self.transitions[idx] = self.transitions[idx].saturating_add(1);
                            let msg = format!("[gpio] tone BCM{pin} -> silent (0 ms)");
                            if self.trace_enabled {
                                ctx.emit_console(format!("{msg}\n"));
                            }
                            GpioEvent::ToneOk {
                                pin,
                                freq_hz: 0,
                                duration_ms: 0,
                                simulated,
                                message: msg,
                            }
                        }
                        Err(err) => GpioEvent::Error {
                            pin,
                            message: format!("GPIO {pin} stop_tone() failed: {err}"),
                        },
                    });
                }

                self.preempt_pwm_channel(chan, pin, None, ctx);
                match self.device.start_tone(pin, freq_hz) {
                    Ok((applied_hz, simulated)) => {
                        let idx = pin as usize;
                        self.modes[idx] = PinMode::Output;
                        self.levels[idx] = PinLevel::High;
                        self.transitions[idx] = self.transitions[idx].saturating_add(1);
                        let note = freq_to_note_name(applied_hz);
                        let pwm_name = if chan == 1 { "PWM1" } else { "PWM0" };
                        let tag = if simulated {
                            format!(" (QEMU {pwm_name} mock)")
                        } else {
                            format!(" ({pwm_name})")
                        };
                        let msg = format!(
                            "[gpio] tone BCM{pin} -> {applied_hz} Hz (~{note}) for {duration_ms} ms{tag}"
                        );
                        if self.trace_enabled {
                            ctx.emit_console(format!("{msg}\n"));
                        }
                        let deadline_us = ctx
                            .now_micros()
                            .saturating_add((duration_ms as u64).saturating_mul(1_000));
                        self.active_tones[chan] = Some(ActiveTone {
                            pin,
                            freq_hz: applied_hz,
                            duration_ms,
                            simulated,
                            deadline_us,
                            reply_to,
                        });
                        return None;
                    }
                    Err(err) => GpioEvent::Error {
                        pin,
                        message: format!("GPIO {pin} tone({freq_hz} Hz) failed: {err}"),
                    },
                }
            }

            GpioCmd::StopTone { pin } => {
                if let Err(reason) = validate_tone_pwm_pin(pin) {
                    return Some(GpioEvent::Error {
                        pin,
                        message: reason,
                    });
                }
                let chan = pwm_channel_index(pin);
                self.preempt_pwm_channel(chan, pin, Some(reply_to), ctx);
                match self.device.stop_tone(pin) {
                    Ok(simulated) => {
                        let idx = pin as usize;
                        self.modes[idx] = PinMode::Output;
                        self.levels[idx] = PinLevel::Low;
                        self.transitions[idx] = self.transitions[idx].saturating_add(1);
                        let tag = if simulated { " (QEMU mock)" } else { "" };
                        let msg = format!("[gpio] no_tone BCM{pin} -> silent{tag}");
                        if self.trace_enabled {
                            ctx.emit_console(format!("{msg}\n"));
                        }
                        GpioEvent::ToneOk {
                            pin,
                            freq_hz: 0,
                            duration_ms: 0,
                            simulated,
                            message: msg,
                        }
                    }
                    Err(err) => GpioEvent::Error {
                        pin,
                        message: format!("GPIO {pin} no_tone() failed: {err}"),
                    },
                }
            }

            GpioCmd::ReadDht { pin, model } => {
                if let Err(reason) = validate_user_gpio_pin(pin) {
                    return Some(GpioEvent::Error {
                        pin,
                        message: reason,
                    });
                }
                match self.device.read_dht(pin, model) {
                    Ok(Some(reading)) => {
                        let idx = pin as usize;
                        self.modes[idx] = PinMode::Input;
                        self.transitions[idx] = self.transitions[idx].saturating_add(1);
                        let tag = if reading.simulated { " (QEMU mock)" } else { "" };
                        let msg = format!(
                            "[gpio] {model} BCM{pin} => {} C, {}% RH{tag}",
                            reading.temperature_c, reading.humidity_pct
                        );
                        if self.trace_enabled {
                            ctx.emit_console(format!("{msg}\n"));
                        }
                        GpioEvent::DhtSample {
                            pin,
                            model,
                            reading: Some(reading),
                            message: msg,
                        }
                    }
                    Ok(None) => {
                        let msg = format!(
                            "[gpio] {model} BCM{pin} => null (sensor unplugged or checksum mismatch)"
                        );
                        if self.trace_enabled {
                            ctx.emit_console(format!("{msg}\n"));
                        }
                        GpioEvent::DhtSample {
                            pin,
                            model,
                            reading: None,
                            message: msg,
                        }
                    }
                    Err(err) => GpioEvent::Error {
                        pin,
                        message: format!("GPIO {pin} dht_read({model}) failed: {err}"),
                    },
                }
            }

            GpioCmd::ReadUltrasonic { trig_pin, echo_pin } => {
                if let Err(reason) = validate_user_gpio_pin(trig_pin) {
                    return Some(GpioEvent::Error {
                        pin: trig_pin,
                        message: reason,
                    });
                }
                if let Err(reason) = validate_user_gpio_pin(echo_pin) {
                    return Some(GpioEvent::Error {
                        pin: echo_pin,
                        message: reason,
                    });
                }
                if trig_pin == echo_pin {
                    return Some(GpioEvent::Error {
                        pin: trig_pin,
                        message: format!(
                            "HC-SR04 requires separate TRIG and ECHO pins (both were set to GPIO {trig_pin})"
                        ),
                    });
                }
                match self.device.read_ultrasonic(trig_pin, echo_pin) {
                    Ok(Some(reading)) => {
                        self.modes[trig_pin as usize] = PinMode::Output;
                        self.levels[trig_pin as usize] = PinLevel::Low;
                        self.transitions[trig_pin as usize] =
                            self.transitions[trig_pin as usize].saturating_add(1);
                        self.modes[echo_pin as usize] = PinMode::Input;
                        self.transitions[echo_pin as usize] =
                            self.transitions[echo_pin as usize].saturating_add(1);
                        let tag = if reading.simulated {
                            " (QEMU mock)"
                        } else {
                            ""
                        };
                        let msg = format!(
                            "[gpio] HC-SR04 TRIG=BCM{trig_pin} ECHO=BCM{echo_pin} => {} cm ({} us{tag})",
                            reading.distance_cm, reading.echo_us
                        );
                        if self.trace_enabled {
                            ctx.emit_console(format!("{msg}\n"));
                        }
                        GpioEvent::UltrasonicSample {
                            trig_pin,
                            echo_pin,
                            reading: Some(reading),
                            message: msg,
                        }
                    }
                    Ok(None) => {
                        let msg = format!(
                            "[gpio] HC-SR04 TRIG=BCM{trig_pin} ECHO=BCM{echo_pin} => null (timeout or out of 2..400 cm range)"
                        );
                        if self.trace_enabled {
                            ctx.emit_console(format!("{msg}\n"));
                        }
                        GpioEvent::UltrasonicSample {
                            trig_pin,
                            echo_pin,
                            reading: None,
                            message: msg,
                        }
                    }
                    Err(err) => GpioEvent::Error {
                        pin: trig_pin,
                        message: format!(
                            "HC-SR04 ultrasonic_cm({trig_pin}, {echo_pin}) failed: {err}"
                        ),
                    },
                }
            }

            GpioCmd::OledInit => {
                self.oled.clear();
                match self.device.oled_init(SSD1306_DEFAULT_I2C_ADDR) {
                    Ok(simulated) => {
                        self.oled_initialized = true;
                        self.oled_connected = true;
                        self.oled_simulated = simulated;
                        if !simulated {
                            let _ = self
                                .device
                                .oled_flush(SSD1306_DEFAULT_I2C_ADDR, self.oled.as_gddram());
                        }
                        let tag = if simulated {
                            " (QEMU mock)"
                        } else {
                            " (400 kHz BSC1)"
                        };
                        let msg = format!(
                            "[gpio] SSD1306 128x64 OLED initialized on I2C1 0x3C (BCM2 SDA / BCM3 SCL){tag}"
                        );
                        if self.trace_enabled {
                            ctx.emit_console(format!("{msg}\n"));
                        }
                        GpioEvent::OledOk {
                            connected: true,
                            simulated,
                            message: msg,
                        }
                    }
                    Err(err) => {
                        self.oled_initialized = true;
                        self.oled_connected = false;
                        self.oled_simulated = false;
                        let msg = format!(
                            "[gpio] SSD1306 OLED not detected on I2C1 0x3C ({err}); continuing safely in offline mode"
                        );
                        if self.trace_enabled {
                            ctx.emit_console(format!("{msg}\n"));
                        }
                        GpioEvent::OledOk {
                            connected: false,
                            simulated: false,
                            message: msg,
                        }
                    }
                }
            }

            GpioCmd::OledClear => {
                self.oled.clear();
                GpioEvent::OledOk {
                    connected: self.oled_connected,
                    simulated: self.oled_simulated,
                    message: String::from("[gpio] SSD1306 OLED buffer cleared"),
                }
            }

            GpioCmd::OledText { x, y, text } => {
                self.oled.draw_text(x, y, &text);
                GpioEvent::OledOk {
                    connected: self.oled_connected,
                    simulated: self.oled_simulated,
                    message: format!("[gpio] SSD1306 OLED text ({x},{y}): {text}"),
                }
            }

            GpioCmd::OledRect {
                x,
                y,
                w,
                h,
                filled,
            } => {
                self.oled.draw_rect(x, y, w, h, filled);
                GpioEvent::OledOk {
                    connected: self.oled_connected,
                    simulated: self.oled_simulated,
                    message: format!(
                        "[gpio] SSD1306 OLED rect ({x},{y},{w}x{h}, filled={filled})"
                    ),
                }
            }

            GpioCmd::OledLine { x1, y1, x2, y2 } => {
                self.oled.draw_line(x1, y1, x2, y2);
                GpioEvent::OledOk {
                    connected: self.oled_connected,
                    simulated: self.oled_simulated,
                    message: format!("[gpio] SSD1306 OLED line ({x1},{y1})->({x2},{y2})"),
                }
            }

            GpioCmd::OledShow => {
                if !self.oled_initialized {
                    match self.device.oled_init(SSD1306_DEFAULT_I2C_ADDR) {
                        Ok(sim) => {
                            self.oled_initialized = true;
                            self.oled_connected = true;
                            self.oled_simulated = sim;
                        }
                        Err(_) => {
                            self.oled_initialized = true;
                            self.oled_connected = false;
                            self.oled_simulated = false;
                        }
                    }
                }
                if self.oled_connected {
                    match self
                        .device
                        .oled_flush(SSD1306_DEFAULT_I2C_ADDR, self.oled.as_gddram())
                    {
                        Ok(sim) => {
                            self.oled_simulated = sim;
                            let lit = self.oled.lit_pixels();
                            let tag = if sim {
                                ", QEMU ASCII preview"
                            } else {
                                ", I2C1 0x3C"
                            };
                            let msg = format!(
                                "[gpio] SSD1306 OLED show (1024 B, {lit} lit px{tag})"
                            );
                            if self.trace_enabled {
                                if sim {
                                    let preview = self.oled.render_ascii_preview();
                                    ctx.emit_console(format!("{msg}\n{preview}"));
                                } else {
                                    ctx.emit_console(format!("{msg}\n"));
                                }
                            }
                            GpioEvent::OledOk {
                                connected: true,
                                simulated: sim,
                                message: msg,
                            }
                        }
                        Err(err) => {
                            self.oled_connected = false;
                            let msg = format!(
                                "[gpio] SSD1306 OLED I2C1 flush warning ({err}); display disconnected"
                            );
                            if self.trace_enabled {
                                ctx.emit_console(format!("{msg}\n"));
                            }
                            GpioEvent::OledOk {
                                connected: false,
                                simulated: false,
                                message: msg,
                            }
                        }
                    }
                } else {
                    GpioEvent::OledOk {
                        connected: false,
                        simulated: false,
                        message: String::from(
                            "[gpio] SSD1306 OLED offline (skipped I2C1 hardware flush)",
                        ),
                    }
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
        };
        Some(ev)
    }
}

impl<D: GpioDevice> Actor for GpioActor<D> {
    fn name(&self) -> &'static str {
        GPIO_ACTOR_NAME
    }

    fn handle(&mut self, msg: Message, ctx: &mut Context<'_>) {
        match msg {
            Message::GpioRequest { reply_to, cmd } => {
                if let Some(event) = self.handle_cmd(reply_to, cmd, ctx) {
                    let _ = ctx.send(reply_to, Message::GpioResponse(event));
                }
            }
            Message::Tick { .. } => {
                self.expire_due_tones(ctx);
            }
            Message::SystemControl(klastos_kernel::SystemCmd::PrepareShutdown) => {
                for slot in &mut self.active_tones {
                    if let Some(active) = slot.take() {
                        let _ = self.device.stop_tone(active.pin);
                        self.levels[active.pin as usize] = PinLevel::Low;
                    }
                }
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
