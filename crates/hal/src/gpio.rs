// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Hardware-independent General-Purpose Input/Output ([`GpioDevice`]) traits and types.

use core::fmt;

use crate::error::HalError;

/// Electrical direction configured for a digital GPIO pin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinMode {
    /// High-impedance digital input.
    Input,
    /// Push-pull digital output.
    Output,
}

impl fmt::Display for PinMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Input => f.write_str("INPUT"),
            Self::Output => f.write_str("OUTPUT"),
        }
    }
}

/// Digital logic level read from or driven onto a GPIO pin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinLevel {
    /// Logic `0` (`0V` / GND).
    Low,
    /// Logic `1` (`3.3V` VDD on Raspberry Pi).
    High,
}

impl PinLevel {
    /// Converts an integer (`0` -> [`Self::Low`], non-zero -> [`Self::High`]) into a [`PinLevel`].
    pub const fn from_int(val: i64) -> Self {
        if val == 0 { Self::Low } else { Self::High }
    }

    /// Returns `0` for [`Self::Low`] and `1` for [`Self::High`].
    pub const fn as_int(self) -> i64 {
        match self {
            Self::Low => 0,
            Self::High => 1,
        }
    }
}

impl fmt::Display for PinLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Low => f.write_str("LOW (0)"),
            Self::High => f.write_str("HIGH (1)"),
        }
    }
}

/// Diagnostic snapshot of a single user-accessible GPIO pin's mode, level, and toggle count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GpioPinSnapshot {
    /// Broadcom (BCM) GPIO number (`0..=53`).
    pub pin: u8,
    /// Current pin direction ([`PinMode::Input`] or [`PinMode::Output`]).
    pub mode: PinMode,
    /// Current sampled or driven logic level.
    pub level: PinLevel,
    /// Total mode/write state changes applied to this pin since boot.
    pub transitions: u64,
}

/// Supported single-wire digital temperature and relative-humidity sensor models.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DhtModel {
    /// AOSONG `DHT11` (`0..50 °C`, `20..90 % RH`, 8-bit integer payload).
    Dht11,
    /// AOSONG `DHT22` / `AM2302` (`-40..80 °C`, `0..100 % RH`, 16-bit tenth-unit payload).
    Dht22,
}

impl fmt::Display for DhtModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Dht11 => f.write_str("DHT11"),
            Self::Dht22 => f.write_str("DHT22"),
        }
    }
}

/// Validated integer temperature and relative-humidity sample decoded from a [`DhtModel`] sensor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DhtReading {
    /// Ambient air temperature in whole degrees Celsius (`°C`).
    pub temperature_c: i16,
    /// Relative humidity percentage (`0..=100 %`).
    pub humidity_pct: u8,
    /// `true` when produced by QEMU/mock sensor simulation rather than a physical wire handshake.
    pub simulated: bool,
}

/// Validated distance measurement from an `HC-SR04` ultrasonic echo pulse (`duration_us / 58`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UltrasonicReading {
    /// Measured obstacle distance in whole centimeters (`2..=400 cm`).
    pub distance_cm: u16,
    /// Raw round-trip ultrasonic `ECHO` HIGH pulse width in microseconds.
    pub echo_us: u32,
    /// `true` when produced by QEMU/mock sensor simulation rather than a physical `HC-SR04`.
    pub simulated: bool,
}

/// Hardware-independent digital GPIO, PWM servo/audio, `DHT11`/`DHT22`, `HC-SR04`, and `SSD1306` I2C OLED abstraction.
pub trait GpioDevice {
    /// Configures `pin` as digital [`PinMode::Input`] or [`PinMode::Output`].
    fn set_mode(&mut self, pin: u8, mode: PinMode) -> Result<(), HalError>;

    /// Drives `pin` to [`PinLevel::Low`] or [`PinLevel::High`].
    fn write(&mut self, pin: u8, level: PinLevel) -> Result<(), HalError>;

    /// Samples the current [`PinLevel`] on `pin`.
    fn read(&self, pin: u8) -> Result<PinLevel, HalError>;

    /// Drives a 50 Hz (`20_000 µs` period) RC servo PWM signal on hardware-capable `pin`
    /// (`BCM 18` or `BCM 12`) for `degrees` (`0..=180`), returning `(pulse_width_us, simulated)`.
    ///
    /// Mapping: `0° -> 1000 µs (1.0 ms)`, `90° -> 1500 µs (1.5 ms)`, `180° -> 2000 µs (2.0 ms)`.
    fn set_servo_angle(&mut self, pin: u8, degrees: u8) -> Result<(u16, bool), HalError>;

    /// Starts a 50% duty-cycle square-wave audio tone (`freq_hz` clamped to `50..=8000 Hz`)
    /// on hardware PWM0 (`BCM 12`, `BCM 18`) or PWM1 (`BCM 13`, `BCM 19`), returning `(applied_hz, simulated)`.
    fn start_tone(&mut self, pin: u8, freq_hz: u16) -> Result<(u16, bool), HalError>;

    /// Silences an active PWM audio tone on `pin` and drives the pin safely `LOW`, returning `simulated`.
    fn stop_tone(&mut self, pin: u8) -> Result<bool, HalError>;

    /// Performs a timeout-guarded single-wire `DHT11` / `DHT22` readout on `pin`, returning
    /// `Ok(Some(reading))` on a valid 40-bit checksummed frame or `Ok(None)` if the sensor
    /// is unplugged or its 8-bit parity checksum fails.
    fn read_dht(&mut self, pin: u8, model: DhtModel) -> Result<Option<DhtReading>, HalError>;

    /// Emits a `10 µs` trigger pulse on `trig_pin` and measures the `HC-SR04` echo pulse on
    /// `echo_pin` (strict `< 30 ms` timeout cap), converting duration to centimeters (`duration_us / 58`).
    fn read_ultrasonic(
        &mut self,
        trig_pin: u8,
        echo_pin: u8,
    ) -> Result<Option<UltrasonicReading>, HalError>;

    /// Initializes a `128×64` **SSD1306** OLED module at 7-bit `i2c_addr` (`0x3C`) over hardware
    /// `I2C1` (`BCM 2` SDA / `BCM 3` SCL), returning `Ok(simulated)` or `Err(HalError::IoFault)` if disconnected.
    fn oled_init(&mut self, i2c_addr: u8) -> Result<bool, HalError>;

    /// Streams a `1024`-byte `128×64` SSD1306 page buffer over `I2C1` to `i2c_addr`, returning `Ok(simulated)`.
    fn oled_flush(&mut self, i2c_addr: u8, gddram: &[u8; 1024]) -> Result<bool, HalError>;
}
