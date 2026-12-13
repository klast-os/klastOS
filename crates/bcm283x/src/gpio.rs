// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! BCM2835 / BCM2837 GPIO controller driver (`PERIPHERAL_BASE + 0x0020_0000`) implementing
//! [`klastos_hal::GpioDevice`], paired with shadow-latch tracking and [`MockGpioDevice`]
//! for deterministic QEMU inspection.
//!
//! Register map (relative to `PERIPHERAL_BASE + 0x0020_0000`):
//! - `GPFSEL0..GPFSEL5` (`+0x00..+0x14`): 3-bit function select per pin (10 pins per 32-bit word;
//!   `0b000` = Input, `0b001` = Output).
//! - `GPSET0..GPSET1`   (`+0x1C..+0x20`): Write `1 << (pin % 32)` to set output pin HIGH.
//! - `GPCLR0..GPCLR1`   (`+0x28..+0x2C`): Write `1 << (pin % 32)` to clear output pin LOW.
//! - `GPLEV0..GPLEV1`   (`+0x34..+0x38`): Read bit `pin % 32` to sample actual pin level.

use klastos_hal::{
    ClockSource, DhtModel, DhtReading, GpioDevice, HalError, PinLevel, PinMode, UltrasonicReading,
};

use crate::i2c::Bcm283xBsc1I2c;
use crate::mmio::{delay_cycles, mmio_read, mmio_write, peripheral_barrier};
use crate::timer::SystemTimer;

/// Total number of Broadcom GPIO lines on BCM2835 / BCM2837 (`GPIO 0..=53`).
pub const BCM283X_MAX_PINS: usize = 54;

const GPIO_OFFSET: usize = 0x0020_0000;
const GPFSEL0_OFFSET: usize = GPIO_OFFSET;
const GPSET0_OFFSET: usize = GPIO_OFFSET + 0x1C;
const GPCLR0_OFFSET: usize = GPIO_OFFSET + 0x28;
const GPLEV0_OFFSET: usize = GPIO_OFFSET + 0x34;

// BCM283x Clock Manager PWM clock & Hardware PWM0 registers (`50 Hz` RC servo generation)
const CM_PWMCTL_OFFSET: usize = 0x0010_10A0;
const CM_PWMDIV_OFFSET: usize = 0x0010_10A4;
const CM_PASSWD: u32 = 0x5A00_0000;

const PWM_OFFSET: usize = 0x0020_C000;
const PWM_CTL_OFFSET: usize = PWM_OFFSET;
const PWM_RNG1_OFFSET: usize = PWM_OFFSET + 0x10;
const PWM_DAT1_OFFSET: usize = PWM_OFFSET + 0x14;
const PWM_RNG2_OFFSET: usize = PWM_OFFSET + 0x20;
const PWM_DAT2_OFFSET: usize = PWM_OFFSET + 0x24;
const PWM_PERIOD_US_50HZ: u32 = 20_000;

/// Computes the standard 50 Hz RC servo pulse width in microseconds (`1000..=2000 µs`)
/// for `degrees` clamped to `0..=180` (`0° = 1000 µs`, `90° = 1500 µs`, `180° = 2000 µs`).
#[inline]
pub const fn servo_degrees_to_pulse_us(degrees: u8) -> u16 {
    let deg = if degrees > 180 { 180 } else { degrees } as u32;
    (1000 + ((deg * 1000 + 90) / 180)) as u16
}

/// Broadcom BCM2835 / BCM2837 hardware GPIO, PWM0/PWM1 servo & audio, DHT11/22, HC-SR04, and I2C1 OLED driver.
pub struct Bcm283xGpio<const PERIPHERAL_BASE: usize> {
    modes: [PinMode; BCM283X_MAX_PINS],
    latched_outputs: [PinLevel; BCM283X_MAX_PINS],
    pwm_clock_ready: bool,
    qemu_detected: Option<bool>,
    sim_dht_seq: u32,
    sim_ultra_seq: u32,
    i2c1: Bcm283xBsc1I2c<PERIPHERAL_BASE>,
}

impl<const PERIPHERAL_BASE: usize> Default for Bcm283xGpio<PERIPHERAL_BASE> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const PERIPHERAL_BASE: usize> Bcm283xGpio<PERIPHERAL_BASE> {
    /// Creates a new [`Bcm283xGpio`] handle without altering boot-configured pins (such as UART0).
    pub const fn new() -> Self {
        Self {
            modes: [PinMode::Input; BCM283X_MAX_PINS],
            latched_outputs: [PinLevel::Low; BCM283X_MAX_PINS],
            pwm_clock_ready: false,
            qemu_detected: None,
            sim_dht_seq: 0,
            sim_ultra_seq: 0,
            i2c1: Bcm283xBsc1I2c::new(),
        }
    }

    fn set_alt_function(&mut self, pin: u8, fsel_bits: u32) {
        let idx = pin as usize;
        let reg_index = idx / 10;
        let bit_shift = (idx % 10) * 3;
        let gpfsel_addr = PERIPHERAL_BASE + GPFSEL0_OFFSET + reg_index * 4;
        peripheral_barrier();
        // SAFETY: `gpfsel_addr` is within `GPFSEL0..=GPFSEL5` for valid `pin < 54`.
        unsafe {
            let mut val = mmio_read(gpfsel_addr);
            val &= !(0b111 << bit_shift);
            val |= (fsel_bits & 0b111) << bit_shift;
            mmio_write(gpfsel_addr, val);
        }
        peripheral_barrier();
        self.modes[idx] = PinMode::Output;
    }

    fn ensure_pwm_1mhz_clock(&mut self) {
        if self.pwm_clock_ready {
            return;
        }
        let cm_ctl = PERIPHERAL_BASE + CM_PWMCTL_OFFSET;
        let cm_div = PERIPHERAL_BASE + CM_PWMDIV_OFFSET;
        let pwm_ctl = PERIPHERAL_BASE + PWM_CTL_OFFSET;

        peripheral_barrier();
        // SAFETY: BCM283x Clock Manager PWM (`0x1010A0`) and PWM0 (`0x20C000`) MMIO registers.
        unsafe {
            mmio_write(pwm_ctl, 0);
            // Stop PWM clock (SRC = 1 = 19.2 MHz oscillator, ENAB = 0)
            mmio_write(cm_ctl, CM_PASSWD | 0x01);
            for _ in 0..2048 {
                if (mmio_read(cm_ctl) & (1 << 7)) == 0 {
                    break;
                }
                delay_cycles(8);
            }
            // Divide 19.2 MHz crystal by 19.2 (`INT=19, FRAC=819/4096`) => 1.000 MHz (1 tick = 1 µs)
            mmio_write(cm_div, CM_PASSWD | (19 << 12) | 819);
            mmio_write(cm_ctl, CM_PASSWD | 0x11);
            delay_cycles(150);
        }
        peripheral_barrier();
        self.pwm_clock_ready = true;
    }

    /// Probes whether we are running inside QEMU versus physical Raspberry Pi silicon.
    ///
    /// Every physical Raspberry Pi Zero / Zero W / Zero 2 W / 3B+ PCB carries fixed `1.8 kΩ`
    /// pull-up resistors to `3.3V` on `BCM 2` (`SDA1`, Pin 3) and `BCM 3` (`SCL1`, Pin 5), so
    /// `(GPLEV0 & 0x0C) == 0x0C` at idle, whereas QEMU's `bcm2835_gpio` leaves `GPLEV0` bits `2..=3` at `0`.
    fn is_qemu_emulated(&mut self) -> bool {
        if let Some(cached) = self.qemu_detected {
            return cached;
        }
        let gplev0_addr = PERIPHERAL_BASE + GPLEV0_OFFSET;
        peripheral_barrier();
        // SAFETY: `GPLEV0` (`+0x200034`) is a read-only 32-bit MMIO register on all BCM283x SoCs.
        let emulated = unsafe { (mmio_read(gplev0_addr) & 0x0C) == 0 };
        peripheral_barrier();
        self.qemu_detected = Some(emulated);
        emulated
    }

    #[inline]
    fn raw_hw_level(&self, pin: u8) -> PinLevel {
        let idx = pin as usize;
        let bank_offset = (idx / 32) * 4;
        let shift = idx % 32;
        let gplev_addr = PERIPHERAL_BASE + GPLEV0_OFFSET + bank_offset;
        // SAFETY: `GPLEV0/1` are read-only 32-bit pin-level MMIO registers for `pin < 54`.
        let raw = unsafe { mmio_read(gplev_addr) };
        if ((raw >> shift) & 1) != 0 {
            PinLevel::High
        } else {
            PinLevel::Low
        }
    }

    fn wait_for_level(
        &self,
        timer: &SystemTimer<PERIPHERAL_BASE>,
        pin: u8,
        expected: PinLevel,
        timeout_us: u64,
    ) -> Option<u64> {
        let t0 = timer.now_ticks();
        loop {
            let elapsed = timer.now_ticks().wrapping_sub(t0);
            if self.raw_hw_level(pin) == expected {
                return Some(elapsed);
            }
            if elapsed > timeout_us {
                return None;
            }
        }
    }

    fn delay_us(timer: &SystemTimer<PERIPHERAL_BASE>, duration_us: u64) {
        let t0 = timer.now_ticks();
        while timer.now_ticks().wrapping_sub(t0) < duration_us {
            delay_cycles(4);
        }
    }

    fn simulated_dht_sample(&mut self, model: DhtModel) -> DhtReading {
        // Starts at realistic classroom values `[22 °C, 48 %]` and drifts gently by +/- 1..2 units.
        const TEMPS: [i16; 6] = [22, 22, 23, 24, 23, 21];
        const HUMS: [u8; 6] = [48, 49, 47, 46, 48, 50];
        let idx = (self.sim_dht_seq as usize) % TEMPS.len();
        self.sim_dht_seq = self.sim_dht_seq.wrapping_add(1);
        let offset_t = match model {
            DhtModel::Dht11 => 0,
            DhtModel::Dht22 => 0,
        };
        DhtReading {
            temperature_c: TEMPS[idx] + offset_t,
            humidity_pct: HUMS[idx],
            simulated: true,
        }
    }
}

impl<const PERIPHERAL_BASE: usize> GpioDevice for Bcm283xGpio<PERIPHERAL_BASE> {
    fn set_mode(&mut self, pin: u8, mode: PinMode) -> Result<(), HalError> {
        let idx = pin as usize;
        if idx >= BCM283X_MAX_PINS {
            return Err(HalError::InvalidConfig);
        }

        let reg_index = idx / 10;
        let bit_shift = (idx % 10) * 3;
        let gpfsel_addr = PERIPHERAL_BASE + GPFSEL0_OFFSET + reg_index * 4;
        let fsel_bits: u32 = match mode {
            PinMode::Input => 0b000,
            PinMode::Output => 0b001,
        };

        peripheral_barrier();
        // SAFETY: `gpfsel_addr` lies within `GPFSEL0..=GPFSEL5` for `pin < 54`.
        unsafe {
            let mut val = mmio_read(gpfsel_addr);
            val &= !(0b111 << bit_shift);
            val |= fsel_bits << bit_shift;
            mmio_write(gpfsel_addr, val);
        }
        peripheral_barrier();

        self.modes[idx] = mode;
        Ok(())
    }

    fn write(&mut self, pin: u8, level: PinLevel) -> Result<(), HalError> {
        let idx = pin as usize;
        if idx >= BCM283X_MAX_PINS {
            return Err(HalError::InvalidConfig);
        }

        let bank_offset = (idx / 32) * 4;
        let mask = 1u32 << (idx % 32);
        let target_addr = match level {
            PinLevel::High => PERIPHERAL_BASE + GPSET0_OFFSET + bank_offset,
            PinLevel::Low => PERIPHERAL_BASE + GPCLR0_OFFSET + bank_offset,
        };

        peripheral_barrier();
        // SAFETY: `GPSET0/1` and `GPCLR0/1` are write-only 32-bit atomic set/clear MMIO registers.
        unsafe {
            mmio_write(target_addr, mask);
        }
        peripheral_barrier();

        self.latched_outputs[idx] = level;
        Ok(())
    }

    fn read(&self, pin: u8) -> Result<PinLevel, HalError> {
        let idx = pin as usize;
        if idx >= BCM283X_MAX_PINS {
            return Err(HalError::InvalidConfig);
        }

        let bank_offset = (idx / 32) * 4;
        let shift = idx % 32;
        let gplev_addr = PERIPHERAL_BASE + GPLEV0_OFFSET + bank_offset;

        peripheral_barrier();
        // SAFETY: `GPLEV0/1` are read-only 32-bit pin-level MMIO registers for `pin < 54`.
        let raw = unsafe { mmio_read(gplev_addr) };
        peripheral_barrier();

        let hw_level = if ((raw >> shift) & 1) != 0 {
            PinLevel::High
        } else {
            PinLevel::Low
        };

        // In QEMU `-M raspi0` / `-M raspi3b`, unconnected output pads may read `0` in `GPLEVn`;
        // return the driven output latch when configured as `Output` if hardware reads low.
        if self.modes[idx] == PinMode::Output && hw_level == PinLevel::Low {
            Ok(self.latched_outputs[idx])
        } else {
            Ok(hw_level)
        }
    }

    fn set_servo_angle(&mut self, pin: u8, degrees: u8) -> Result<(u16, bool), HalError> {
        let alt_bits = match pin {
            12 => 0b100, // BCM 12 ALT0 = PWM0
            18 => 0b010, // BCM 18 ALT5 = PWM0
            _ => return Err(HalError::InvalidConfig),
        };
        let clamped = degrees.min(180);
        let pulse_us = servo_degrees_to_pulse_us(clamped);

        let simulated = self.is_qemu_emulated();
        self.ensure_pwm_1mhz_clock();
        self.set_alt_function(pin, alt_bits);

        let pwm_ctl = PERIPHERAL_BASE + PWM_CTL_OFFSET;
        let pwm_rng1 = PERIPHERAL_BASE + PWM_RNG1_OFFSET;
        let pwm_dat1 = PERIPHERAL_BASE + PWM_DAT1_OFFSET;

        peripheral_barrier();
        // SAFETY: BCM283x PWM0 (`+0x20C000..+0x20C014`) MMIO registers; preserve PWM1 upper byte.
        unsafe {
            mmio_write(pwm_rng1, PWM_PERIOD_US_50HZ);
            mmio_write(pwm_dat1, pulse_us as u32);
            let ctl = (mmio_read(pwm_ctl) & !0x00FF) | ((1 << 7) | (1 << 0));
            mmio_write(pwm_ctl, ctl);
        }
        peripheral_barrier();

        Ok((pulse_us, simulated))
    }

    fn start_tone(&mut self, pin: u8, freq_hz: u16) -> Result<(u16, bool), HalError> {
        let (alt_bits, is_pwm1) = match pin {
            12 => (0b100, false), // BCM 12 ALT0 = PWM0
            18 => (0b010, false), // BCM 18 ALT5 = PWM0
            13 => (0b100, true),  // BCM 13 ALT0 = PWM1
            19 => (0b010, true),  // BCM 19 ALT5 = PWM1
            _ => return Err(HalError::InvalidConfig),
        };
        let hz = freq_hz.clamp(50, 8_000);
        let period_us = (1_000_000u32 + (hz as u32 / 2)) / (hz as u32);
        let duty_us = (period_us / 2).max(1);

        let simulated = self.is_qemu_emulated();
        self.ensure_pwm_1mhz_clock();
        self.set_alt_function(pin, alt_bits);

        let pwm_ctl = PERIPHERAL_BASE + PWM_CTL_OFFSET;
        let (pwm_rng, pwm_dat, chan_mask, chan_enable) = if is_pwm1 {
            (
                PERIPHERAL_BASE + PWM_RNG2_OFFSET,
                PERIPHERAL_BASE + PWM_DAT2_OFFSET,
                0xFF00u32,
                (1u32 << 15) | (1u32 << 8), // MSEN2 | PWEN2
            )
        } else {
            (
                PERIPHERAL_BASE + PWM_RNG1_OFFSET,
                PERIPHERAL_BASE + PWM_DAT1_OFFSET,
                0x00FFu32,
                (1u32 << 7) | (1u32 << 0), // MSEN1 | PWEN1
            )
        };

        peripheral_barrier();
        // SAFETY: BCM283x PWM0/PWM1 (`+0x20C000..+0x20C024`) MMIO registers; preserve sibling channel.
        unsafe {
            mmio_write(pwm_rng, period_us);
            mmio_write(pwm_dat, duty_us);
            let ctl = (mmio_read(pwm_ctl) & !chan_mask) | chan_enable;
            mmio_write(pwm_ctl, ctl);
        }
        peripheral_barrier();

        Ok((hz, simulated))
    }

    fn stop_tone(&mut self, pin: u8) -> Result<bool, HalError> {
        let chan_mask = match pin {
            12 | 18 => 0x00FFu32,
            13 | 19 => 0xFF00u32,
            _ => return Err(HalError::InvalidConfig),
        };
        let simulated = self.is_qemu_emulated();
        if self.pwm_clock_ready {
            let pwm_ctl = PERIPHERAL_BASE + PWM_CTL_OFFSET;
            peripheral_barrier();
            // SAFETY: Clearing active PWM channel bits in `PWM_CTL` (`+0x20C000`).
            unsafe {
                let ctl = mmio_read(pwm_ctl) & !chan_mask;
                mmio_write(pwm_ctl, ctl);
            }
            peripheral_barrier();
        }
        self.set_mode(pin, PinMode::Output)?;
        self.write(pin, PinLevel::Low)?;
        Ok(simulated)
    }

    fn read_dht(&mut self, pin: u8, model: DhtModel) -> Result<Option<DhtReading>, HalError> {
        if (pin as usize) >= BCM283X_MAX_PINS {
            return Err(HalError::InvalidConfig);
        }

        if self.is_qemu_emulated() {
            return Ok(Some(self.simulated_dht_sample(model)));
        }

        let timer = SystemTimer::<PERIPHERAL_BASE>::new();

        // 1. Verify idle single-wire pull-up (module 4.7k/10k resistor holds DATA HIGH).
        self.set_mode(pin, PinMode::Input)?;
        Self::delay_us(&timer, 6);
        if self.raw_hw_level(pin) == PinLevel::Low {
            return Ok(None);
        }

        // 2. Host start signal: LOW for 18 ms (DHT11) or 1.2 ms (DHT22), then HIGH 25 µs -> Input.
        let start_low_us = match model {
            DhtModel::Dht11 => 18_000,
            DhtModel::Dht22 => 1_200,
        };
        self.set_mode(pin, PinMode::Output)?;
        self.write(pin, PinLevel::Low)?;
        Self::delay_us(&timer, start_low_us);
        self.write(pin, PinLevel::High)?;
        Self::delay_us(&timer, 25);
        self.set_mode(pin, PinMode::Input)?;

        // 3. Sensor 80 µs LOW ack + 80 µs HIGH preamble (strict 100-110 µs timeouts so an
        //    unplugged pin aborts in ~0.1 ms instead of stalling the cooperative scheduler).
        if self.wait_for_level(&timer, pin, PinLevel::Low, 100).is_none() {
            return Ok(None);
        }
        if self.wait_for_level(&timer, pin, PinLevel::High, 110).is_none() {
            return Ok(None);
        }
        if self.wait_for_level(&timer, pin, PinLevel::Low, 110).is_none() {
            return Ok(None);
        }

        // 4. Clock in 40 data bits (each starts with ~50 µs LOW; HIGH ~27 µs = '0', ~70 µs = '1').
        let mut data = [0u8; 5];
        for bit_idx in 0..40usize {
            if self.wait_for_level(&timer, pin, PinLevel::High, 90).is_none() {
                return Ok(None);
            }
            let t_high = timer.now_ticks();
            if self.wait_for_level(&timer, pin, PinLevel::Low, 110).is_none() {
                return Ok(None);
            }
            let high_us = timer.now_ticks().wrapping_sub(t_high);
            data[bit_idx / 8] <<= 1;
            if high_us > 42 {
                data[bit_idx / 8] |= 1;
            }
        }

        // 5. Validate 8-bit parity checksum (`b0 + b1 + b2 + b3 == b4 mod 256`).
        let sum = (data[0] as u16 + data[1] as u16 + data[2] as u16 + data[3] as u16) as u8;
        if sum != data[4] {
            return Ok(None);
        }

        let (temperature_c, humidity_pct) = match model {
            DhtModel::Dht11 => {
                let hum = data[0].min(100);
                let mut temp = data[2] as i16;
                if (data[3] & 0x80) != 0 {
                    temp = -temp;
                }
                (temp, hum)
            }
            DhtModel::Dht22 => {
                let raw_hum = u16::from_be_bytes([data[0], data[1]]);
                let hum = ((raw_hum + 5) / 10).min(100) as u8;
                let raw_temp = u16::from_be_bytes([data[2] & 0x7F, data[3]]);
                let mut temp = ((raw_temp + 5) / 10) as i16;
                if (data[2] & 0x80) != 0 {
                    temp = -temp;
                }
                (temp, hum)
            }
        };

        Ok(Some(DhtReading {
            temperature_c,
            humidity_pct,
            simulated: false,
        }))
    }

    fn read_ultrasonic(
        &mut self,
        trig_pin: u8,
        echo_pin: u8,
    ) -> Result<Option<UltrasonicReading>, HalError> {
        if (trig_pin as usize) >= BCM283X_MAX_PINS
            || (echo_pin as usize) >= BCM283X_MAX_PINS
            || trig_pin == echo_pin
        {
            return Err(HalError::InvalidConfig);
        }

        if self.is_qemu_emulated() {
            const DISTS_CM: [u16; 8] = [42, 35, 24, 15, 9, 18, 31, 58];
            let idx = (self.sim_ultra_seq as usize) % DISTS_CM.len();
            self.sim_ultra_seq = self.sim_ultra_seq.wrapping_add(1);
            self.modes[trig_pin as usize] = PinMode::Output;
            self.latched_outputs[trig_pin as usize] = PinLevel::Low;
            self.modes[echo_pin as usize] = PinMode::Input;
            let distance_cm = DISTS_CM[idx];
            return Ok(Some(UltrasonicReading {
                distance_cm,
                echo_us: (distance_cm as u32) * 58,
                simulated: true,
            }));
        }

        let timer = SystemTimer::<PERIPHERAL_BASE>::new();

        // 1. Configure TRIG as Output (clean 4 µs LOW -> 12 µs HIGH -> LOW pulse) and ECHO as Input.
        self.set_mode(trig_pin, PinMode::Output)?;
        self.set_mode(echo_pin, PinMode::Input)?;
        self.write(trig_pin, PinLevel::Low)?;
        Self::delay_us(&timer, 4);
        self.write(trig_pin, PinLevel::High)?;
        Self::delay_us(&timer, 12);
        self.write(trig_pin, PinLevel::Low)?;

        // 2. Guard against stuck-HIGH ECHO line (max 0.5 ms settle).
        if self.raw_hw_level(echo_pin) == PinLevel::High
            && self
                .wait_for_level(&timer, echo_pin, PinLevel::Low, 500)
                .is_none()
        {
            return Ok(None);
        }

        // 3. Wait for ECHO rising edge (4.5 ms timeout) and measure HIGH width (25 ms max < 30 ms total).
        if self
            .wait_for_level(&timer, echo_pin, PinLevel::High, 4_500)
            .is_none()
        {
            return Ok(None);
        }
        let t_echo = timer.now_ticks();
        if self
            .wait_for_level(&timer, echo_pin, PinLevel::Low, 25_000)
            .is_none()
        {
            return Ok(None);
        }

        let echo_us = timer.now_ticks().wrapping_sub(t_echo) as u32;
        let distance_cm = (echo_us / 58) as u16;
        if (2..=400).contains(&distance_cm) {
            Ok(Some(UltrasonicReading {
                distance_cm,
                echo_us,
                simulated: false,
            }))
        } else {
            Ok(None)
        }
    }

    fn oled_init(&mut self, i2c_addr: u8) -> Result<bool, HalError> {
        if i2c_addr > 0x7F {
            return Err(HalError::InvalidConfig);
        }
        if self.is_qemu_emulated() {
            return Ok(true);
        }
        self.i2c1.ssd1306_init(i2c_addr)?;
        Ok(false)
    }

    fn oled_flush(&mut self, i2c_addr: u8, gddram: &[u8; 1024]) -> Result<bool, HalError> {
        if i2c_addr > 0x7F {
            return Err(HalError::InvalidConfig);
        }
        if self.is_qemu_emulated() {
            return Ok(true);
        }
        self.i2c1.ssd1306_flush(i2c_addr, gddram)?;
        Ok(false)
    }
}

/// Pure safe-Rust software GPIO simulator implementing [`GpioDevice`] for testing/emulation.
pub struct MockGpioDevice {
    modes: [PinMode; BCM283X_MAX_PINS],
    levels: [PinLevel; BCM283X_MAX_PINS],
    servo_angles: [Option<u8>; BCM283X_MAX_PINS],
    sim_seq: u32,
}

impl Default for MockGpioDevice {
    fn default() -> Self {
        Self::new()
    }
}

impl MockGpioDevice {
    /// Creates an all-input, logic-low [`MockGpioDevice`].
    pub const fn new() -> Self {
        Self {
            modes: [PinMode::Input; BCM283X_MAX_PINS],
            levels: [PinLevel::Low; BCM283X_MAX_PINS],
            servo_angles: [None; BCM283X_MAX_PINS],
            sim_seq: 0,
        }
    }
}

impl GpioDevice for MockGpioDevice {
    fn set_mode(&mut self, pin: u8, mode: PinMode) -> Result<(), HalError> {
        let idx = pin as usize;
        if idx >= BCM283X_MAX_PINS {
            return Err(HalError::InvalidConfig);
        }
        self.modes[idx] = mode;
        Ok(())
    }

    fn write(&mut self, pin: u8, level: PinLevel) -> Result<(), HalError> {
        let idx = pin as usize;
        if idx >= BCM283X_MAX_PINS {
            return Err(HalError::InvalidConfig);
        }
        self.levels[idx] = level;
        Ok(())
    }

    fn read(&self, pin: u8) -> Result<PinLevel, HalError> {
        let idx = pin as usize;
        if idx >= BCM283X_MAX_PINS {
            return Err(HalError::InvalidConfig);
        }
        Ok(self.levels[idx])
    }

    fn set_servo_angle(&mut self, pin: u8, degrees: u8) -> Result<(u16, bool), HalError> {
        if pin != 12 && pin != 18 {
            return Err(HalError::InvalidConfig);
        }
        let clamped = degrees.min(180);
        self.modes[pin as usize] = PinMode::Output;
        self.servo_angles[pin as usize] = Some(clamped);
        Ok((servo_degrees_to_pulse_us(clamped), true))
    }

    fn read_dht(&mut self, pin: u8, _model: DhtModel) -> Result<Option<DhtReading>, HalError> {
        if (pin as usize) >= BCM283X_MAX_PINS {
            return Err(HalError::InvalidConfig);
        }
        const TEMPS: [i16; 4] = [22, 23, 23, 22];
        const HUMS: [u8; 4] = [48, 47, 49, 48];
        let idx = (self.sim_seq as usize) % TEMPS.len();
        self.sim_seq = self.sim_seq.wrapping_add(1);
        Ok(Some(DhtReading {
            temperature_c: TEMPS[idx],
            humidity_pct: HUMS[idx],
            simulated: true,
        }))
    }

    fn start_tone(&mut self, pin: u8, freq_hz: u16) -> Result<(u16, bool), HalError> {
        if !matches!(pin, 12 | 13 | 18 | 19) {
            return Err(HalError::InvalidConfig);
        }
        let hz = freq_hz.clamp(50, 8_000);
        self.modes[pin as usize] = PinMode::Output;
        self.levels[pin as usize] = PinLevel::High;
        Ok((hz, true))
    }

    fn stop_tone(&mut self, pin: u8) -> Result<bool, HalError> {
        if !matches!(pin, 12 | 13 | 18 | 19) {
            return Err(HalError::InvalidConfig);
        }
        self.modes[pin as usize] = PinMode::Output;
        self.levels[pin as usize] = PinLevel::Low;
        Ok(true)
    }

    fn read_ultrasonic(
        &mut self,
        trig_pin: u8,
        echo_pin: u8,
    ) -> Result<Option<UltrasonicReading>, HalError> {
        if (trig_pin as usize) >= BCM283X_MAX_PINS
            || (echo_pin as usize) >= BCM283X_MAX_PINS
            || trig_pin == echo_pin
        {
            return Err(HalError::InvalidConfig);
        }
        const DISTS_CM: [u16; 6] = [40, 28, 16, 10, 22, 34];
        let idx = (self.sim_seq as usize) % DISTS_CM.len();
        self.sim_seq = self.sim_seq.wrapping_add(1);
        self.modes[trig_pin as usize] = PinMode::Output;
        self.levels[trig_pin as usize] = PinLevel::Low;
        self.modes[echo_pin as usize] = PinMode::Input;
        let distance_cm = DISTS_CM[idx];
        Ok(Some(UltrasonicReading {
            distance_cm,
            echo_us: (distance_cm as u32) * 58,
            simulated: true,
        }))
    }

    fn oled_init(&mut self, i2c_addr: u8) -> Result<bool, HalError> {
        if i2c_addr > 0x7F {
            return Err(HalError::InvalidConfig);
        }
        Ok(true)
    }

    fn oled_flush(&mut self, i2c_addr: u8, _gddram: &[u8; 1024]) -> Result<bool, HalError> {
        if i2c_addr > 0x7F {
            return Err(HalError::InvalidConfig);
        }
        Ok(true)
    }
}
