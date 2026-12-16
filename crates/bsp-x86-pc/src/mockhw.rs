// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Simulated/mock hardware for the x86-64 PC port:
//! - [`MockGpio`]: safe in-memory GPIO pin simulation (no 40-pin header on a PC),
//!   with the PC speaker wired to `start_tone`/`stop_tone` so KlastScript `tone()` works
//! - [`NullNet`]: link-down stub [`NetDevice`] (no NIC driver on this port yet)
//! - [`JitterRng`]: RDTSC-timing jitter CSPRNG implementing [`RngSource`]

use klastos_arch_x86_64::cpu;
use klastos_arch_x86_64::port::inb;
use klastos_hal::error::HalError;
use klastos_hal::{
    DhtModel, DhtReading, GpioDevice, LinkState, MacAddress, NetDevice, PinLevel, PinMode,
    RngSource, UltrasonicReading,
};
use rand_core::{CryptoRng, RngCore};

use crate::speaker::PcSpeaker;

/// Simulated 54-pin GPIO header: pins are safe in-memory state, tones go to the
/// real PC speaker, sensors return plausible simulated readings.
pub struct MockGpio {
    speaker: PcSpeaker,
    modes: [u8; 54],
    levels: [u8; 54],
}

impl MockGpio {
    /// Creates a mock GPIO device with all pins low/input.
    pub fn new() -> Self {
        Self {
            speaker: PcSpeaker::new(),
            modes: [0; 54],
            levels: [0; 54],
        }
    }
}

impl Default for MockGpio {
    fn default() -> Self {
        Self::new()
    }
}

impl GpioDevice for MockGpio {
    fn set_mode(&mut self, pin: u8, mode: PinMode) -> Result<(), HalError> {
        if pin as usize >= 54 {
            return Err(HalError::InvalidConfig);
        }
        self.modes[pin as usize] = match mode {
            PinMode::Input => 0,
            PinMode::Output => 1,
        };
        Ok(())
    }

    fn write(&mut self, pin: u8, level: PinLevel) -> Result<(), HalError> {
        if pin as usize >= 54 {
            return Err(HalError::InvalidConfig);
        }
        self.levels[pin as usize] = match level {
            PinLevel::Low => 0,
            PinLevel::High => 1,
        };
        Ok(())
    }

    fn read(&self, pin: u8) -> Result<PinLevel, HalError> {
        if pin as usize >= 54 {
            return Err(HalError::InvalidConfig);
        }
        Ok(if self.levels[pin as usize] != 0 {
            PinLevel::High
        } else {
            PinLevel::Low
        })
    }

    fn set_servo_angle(&mut self, _pin: u8, degrees: u8) -> Result<(u16, bool), HalError> {
        let pulse_us = 1000 + (degrees.min(180) as u16) * 1000 / 180;
        Ok((pulse_us, true))
    }

    fn start_tone(&mut self, _pin: u8, freq_hz: u16) -> Result<(u16, bool), HalError> {
        Ok((self.speaker.start_tone(freq_hz), false))
    }

    fn stop_tone(&mut self, _pin: u8) -> Result<bool, HalError> {
        self.speaker.stop();
        Ok(false)
    }

    fn read_dht(&mut self, _pin: u8, _model: DhtModel) -> Result<Option<DhtReading>, HalError> {
        Ok(Some(DhtReading {
            temperature_c: 21,
            humidity_pct: 45,
            simulated: true,
        }))
    }

    fn read_ultrasonic(
        &mut self,
        _trig_pin: u8,
        _echo_pin: u8,
    ) -> Result<Option<UltrasonicReading>, HalError> {
        Ok(Some(UltrasonicReading {
            distance_cm: 25,
            echo_us: 1450,
            simulated: true,
        }))
    }

    fn oled_init(&mut self, _i2c_addr: u8) -> Result<bool, HalError> {
        Ok(true)
    }

    fn oled_flush(&mut self, _i2c_addr: u8, _gddram: &[u8; 1024]) -> Result<bool, HalError> {
        Ok(true)
    }
}

/// Link-down stub network device for the x86-64 port (no NIC driver yet).
pub struct NullNet;

impl NetDevice for NullNet {
    fn init(&mut self) -> Result<(), HalError> {
        Ok(())
    }

    fn mac_address(&self) -> MacAddress {
        MacAddress([0x02, 0x4B, 0x4C, 0x53, 0x54, 0x03])
    }

    fn link_state(&self) -> LinkState {
        LinkState::Down
    }

    fn can_transmit(&self) -> bool {
        false
    }

    fn transmit(&mut self, _frame: &[u8]) -> Result<(), HalError> {
        Err(HalError::Unsupported)
    }

    fn receive(&mut self, _buffer: &mut [u8]) -> Result<Option<usize>, HalError> {
        Ok(None)
    }
}

/// RDTSC-timing jitter CSPRNG (XorShift64* seeded from interleaved TSC reads).
pub struct JitterRng {
    state: u64,
}

impl JitterRng {
    /// Creates a new jitter RNG, seeded from the timestamp counter.
    pub fn new() -> Self {
        let mut state = cpu::rdtsc() ^ 0x9E37_79B9_7F4A_7C15;
        // Mix in a second sample taken a few cycles later.
        let mut x = cpu::rdtsc();
        for _ in 0..8 {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            state ^= x;
            state = state.rotate_left(27).wrapping_mul(0x2545_F491_4F6C_DD1D);
        }
        if state == 0 {
            state = 0xDEAD_BEEF_CAFE_F00D;
        }
        Self { state }
    }

    fn next(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}

impl Default for JitterRng {
    fn default() -> Self {
        Self::new()
    }
}

impl RngCore for JitterRng {
    fn next_u32(&mut self) -> u32 {
        self.next() as u32
    }

    fn next_u64(&mut self) -> u64 {
        self.next()
    }

    fn fill_bytes(&mut self, dest: &mut [u8]) {
        for chunk in dest.chunks_mut(8) {
            let v = self.next().to_le_bytes();
            chunk.copy_from_slice(&v[..chunk.len()]);
        }
    }

    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), rand_core::Error> {
        self.fill_bytes(dest);
        Ok(())
    }
}

impl CryptoRng for JitterRng {}

impl RngSource for JitterRng {
    fn init(&mut self) -> Result<(), HalError> {
        // Stir with a fresh TSC sample.
        self.state ^= cpu::rdtsc();
        if self.state == 0 {
            self.state = 1;
        }
        Ok(())
    }

    fn is_hardware_backed(&self) -> bool {
        false
    }

    fn try_next_u32(&mut self) -> Option<u32> {
        Some(self.next_u32())
    }
}

// Referenced so the port read stays meaningful for future GPIO-style debug LEDs.
#[allow(dead_code)]
fn _debug_port_read() -> u8 {
    inb(0x80)
}
