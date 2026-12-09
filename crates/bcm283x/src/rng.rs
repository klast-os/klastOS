// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! BCM2835 / BCM2837 Hardware Random Number Generator (`PERIPHERAL_BASE + 0x0010_4000`)
//! implementing [`klastos_hal::RngSource`], [`rand_core::RngCore`], and [`rand_core::CryptoRng`].
//!
//! Includes a 20-round ChaCha20 CSPRNG fallback seeded from [`SystemTimer`] jitter so KlastOS
//! retains cryptographic-grade entropy even in QEMU builds where `bcm2835-rng` is absent or idle.

use klastos_hal::{ClockSource, HalError, RngSource};
use rand_core::{CryptoRng, Error as RandError, RngCore};

use crate::mmio::{delay_cycles, mmio_read, mmio_write, peripheral_barrier};
use crate::timer::SystemTimer;

const RNG_OFFSET: usize = 0x0010_4000;
const RNG_CTRL_OFFSET: usize = RNG_OFFSET;
const RNG_STATUS_OFFSET: usize = RNG_OFFSET + 0x04;
const RNG_DATA_OFFSET: usize = RNG_OFFSET + 0x08;

const RNG_RBGEN_ENABLE: u32 = 0x0000_0001;
/// Hardware warmup discard count programmed into `RNG_STATUS` prior to enabling `RNG_CTRL`.
const RNG_HW_WARMUP_COUNT: u32 = 0x0004_0000;

/// Additional initial FIFO words explicitly read and discarded in software during `init()`.
const SW_WARMUP_DISCARD_WORDS: usize = 16;

/// Bounded MMIO poll iterations before falling back to the timer-jitter ChaCha20 CSPRNG.
const HW_POLL_BUDGET: u32 = 16_384;

#[inline]
fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[inline]
fn quarter_round(s: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize) {
    s[a] = s[a].wrapping_add(s[b]);
    s[d] ^= s[a];
    s[d] = s[d].rotate_left(16);

    s[c] = s[c].wrapping_add(s[d]);
    s[b] ^= s[c];
    s[b] = s[b].rotate_left(12);

    s[a] = s[a].wrapping_add(s[b]);
    s[d] ^= s[a];
    s[d] = s[d].rotate_left(8);

    s[c] = s[c].wrapping_add(s[d]);
    s[b] ^= s[c];
    s[b] = s[b].rotate_left(7);
}

fn chacha20_block(key: &[u32; 8], counter: u64, nonce: &[u32; 2]) -> [u32; 16] {
    // "expand 32-byte k"
    let initial: [u32; 16] = [
        0x6170_7865,
        0x3320_646E,
        0x7962_2D32,
        0x6B20_6574,
        key[0],
        key[1],
        key[2],
        key[3],
        key[4],
        key[5],
        key[6],
        key[7],
        (counter & 0xFFFF_FFFF) as u32,
        (counter >> 32) as u32,
        nonce[0],
        nonce[1],
    ];
    let mut working = initial;
    for _ in 0..10 {
        // Column rounds
        quarter_round(&mut working, 0, 4, 8, 12);
        quarter_round(&mut working, 1, 5, 9, 13);
        quarter_round(&mut working, 2, 6, 10, 14);
        quarter_round(&mut working, 3, 7, 11, 15);
        // Diagonal rounds
        quarter_round(&mut working, 0, 5, 10, 15);
        quarter_round(&mut working, 1, 6, 11, 12);
        quarter_round(&mut working, 2, 7, 8, 13);
        quarter_round(&mut working, 3, 4, 9, 14);
    }
    for i in 0..16 {
        working[i] = working[i].wrapping_add(initial[i]);
    }
    working
}

/// BCM2835 / BCM2837 Hardware RNG driver with automatic timer-jitter ChaCha20 fallback.
pub struct Bcm283xRng<const PERIPHERAL_BASE: usize> {
    initialized: bool,
    hw_available: bool,
    chacha_key: [u32; 8],
    chacha_nonce: [u32; 2],
    chacha_counter: u64,
    keystream_buf: [u32; 16],
    keystream_idx: usize,
}

impl<const PERIPHERAL_BASE: usize> Default for Bcm283xRng<PERIPHERAL_BASE> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const PERIPHERAL_BASE: usize> Bcm283xRng<PERIPHERAL_BASE> {
    /// Creates an uninitialized [`Bcm283xRng`] handle.
    pub const fn new() -> Self {
        Self {
            initialized: false,
            hw_available: false,
            chacha_key: [
                0x243F_6A88,
                0x85A3_08D3,
                0x1319_8A2E,
                0x0370_7344,
                0xA409_3822,
                0x299F_31D0,
                0x082E_FA98,
                0xEC4E_6C89,
            ],
            chacha_nonce: [0x4528_21E6, 0x38D0_1377],
            chacha_counter: 1,
            keystream_buf: [0; 16],
            keystream_idx: 16,
        }
    }

    #[inline]
    fn hw_words_available(&self) -> u32 {
        peripheral_barrier();
        // SAFETY: `RNG_STATUS` is a valid 32-bit BCM283x MMIO register; bits [31:24] hold FIFO depth.
        let status = unsafe { mmio_read(PERIPHERAL_BASE + RNG_STATUS_OFFSET) };
        peripheral_barrier();
        status >> 24
    }

    #[inline]
    fn hw_read_data(&self) -> u32 {
        peripheral_barrier();
        // SAFETY: `RNG_DATA` is a valid 32-bit BCM283x MMIO FIFO register.
        let word = unsafe { mmio_read(PERIPHERAL_BASE + RNG_DATA_OFFSET) };
        peripheral_barrier();
        word
    }

    fn seed_jitter_pool(&mut self, extra_entropy: u64) {
        let timer = SystemTimer::<PERIPHERAL_BASE>::new();
        let mut acc = extra_entropy
            ^ timer.now_ticks().rotate_left(17)
            ^ ((&raw const *self as usize) as u64);

        // Harvest timing jitter across variable spin delays mixed with SplitMix64.
        for round in 0..32u32 {
            let t0 = timer.now_ticks();
            delay_cycles(19 + ((acc as u32) & 0x3F) + round * 7);
            let t1 = timer.now_ticks();
            acc ^= t1.wrapping_sub(t0).rotate_left((round & 31) + 1) ^ t1;
            let _ = splitmix64(&mut acc);
        }

        for pair in 0..4usize {
            let w = splitmix64(&mut acc);
            self.chacha_key[pair * 2] ^= (w & 0xFFFF_FFFF) as u32;
            self.chacha_key[pair * 2 + 1] ^= (w >> 32) as u32;
        }
        let nw = splitmix64(&mut acc);
        self.chacha_nonce[0] ^= (nw & 0xFFFF_FFFF) as u32;
        self.chacha_nonce[1] ^= (nw >> 32) as u32;
        self.keystream_idx = 16;
    }

    fn fallback_next_u32(&mut self) -> u32 {
        if !self.initialized {
            self.seed_jitter_pool(0xA5A5_5A5A_F00D_CAFE);
            self.initialized = true;
        }
        if self.keystream_idx >= 16 {
            // Stir live monotonic timer low bits into the nonce before generating each 64-byte block.
            let live_ticks = SystemTimer::<PERIPHERAL_BASE>::new().now_ticks();
            self.chacha_nonce[0] = self.chacha_nonce[0].wrapping_add(live_ticks as u32);
            self.chacha_nonce[1] ^= (live_ticks >> 32) as u32;
            self.keystream_buf =
                chacha20_block(&self.chacha_key, self.chacha_counter, &self.chacha_nonce);
            self.chacha_counter = self.chacha_counter.wrapping_add(1);
            self.keystream_idx = 0;
        }
        let out = self.keystream_buf[self.keystream_idx];
        self.keystream_idx += 1;
        out
    }

    fn poll_hw_u32_bounded(&self, max_spins: u32) -> Option<u32> {
        for _ in 0..max_spins {
            if self.hw_words_available() > 0 {
                return Some(self.hw_read_data());
            }
            core::hint::spin_loop();
        }
        None
    }
}

impl<const PERIPHERAL_BASE: usize> RngSource for Bcm283xRng<PERIPHERAL_BASE> {
    fn init(&mut self) -> Result<(), HalError> {
        let ctrl_reg = PERIPHERAL_BASE + RNG_CTRL_OFFSET;
        let status_reg = PERIPHERAL_BASE + RNG_STATUS_OFFSET;

        peripheral_barrier();
        // SAFETY: Configuring BCM2835/BCM2837 HRNG `RNG_CTRL` (+0x00) and `RNG_STATUS` (+0x04) registers.
        unsafe {
            mmio_write(ctrl_reg, 0);
            mmio_write(status_reg, RNG_HW_WARMUP_COUNT);
            mmio_write(ctrl_reg, RNG_RBGEN_ENABLE);
        }
        peripheral_barrier();

        // Discard initial warmup words while folding their entropy into the fallback ChaCha20 key.
        let mut warmup_mix = 0u64;
        let mut discarded = 0usize;
        let mut non_trivial = false;

        for _ in 0..SW_WARMUP_DISCARD_WORDS {
            if let Some(word) = self.poll_hw_u32_bounded(HW_POLL_BUDGET) {
                discarded += 1;
                if word != 0 && word != u32::MAX {
                    non_trivial = true;
                }
                warmup_mix = warmup_mix.rotate_left(13) ^ (word as u64);
            } else {
                break;
            }
        }

        self.hw_available = discarded == SW_WARMUP_DISCARD_WORDS && non_trivial;
        self.seed_jitter_pool(warmup_mix);
        self.initialized = true;
        Ok(())
    }

    #[inline]
    fn is_hardware_backed(&self) -> bool {
        self.hw_available
    }

    fn try_next_u32(&mut self) -> Option<u32> {
        if self.hw_available && self.hw_words_available() > 0 {
            return Some(self.hw_read_data());
        }
        if !self.hw_available {
            return Some(self.fallback_next_u32());
        }
        None
    }
}

impl<const PERIPHERAL_BASE: usize> RngCore for Bcm283xRng<PERIPHERAL_BASE> {
    fn next_u32(&mut self) -> u32 {
        if self.hw_available
            && let Some(hw_word) = self.poll_hw_u32_bounded(HW_POLL_BUDGET)
        {
            // Whitened XOR with ChaCha20 stream guards against any hardware bias.
            return hw_word ^ self.fallback_next_u32();
        }
        self.fallback_next_u32()
    }

    fn next_u64(&mut self) -> u64 {
        let lo = self.next_u32() as u64;
        let hi = self.next_u32() as u64;
        (hi << 32) | lo
    }

    fn fill_bytes(&mut self, dest: &mut [u8]) {
        let mut offset = 0usize;
        while offset + 4 <= dest.len() {
            let bytes = self.next_u32().to_le_bytes();
            dest[offset..offset + 4].copy_from_slice(&bytes);
            offset += 4;
        }
        if offset < dest.len() {
            let bytes = self.next_u32().to_le_bytes();
            let rem = dest.len() - offset;
            dest[offset..].copy_from_slice(&bytes[..rem]);
        }
    }

    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), RandError> {
        self.fill_bytes(dest);
        Ok(())
    }
}

impl<const PERIPHERAL_BASE: usize> CryptoRng for Bcm283xRng<PERIPHERAL_BASE> {}
