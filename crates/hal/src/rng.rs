// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Hardware entropy source abstraction for CSPRNG seeding and TLS 1.3 (`embedded-tls`).

use rand_core::{CryptoRng, RngCore};

use crate::error::HalError;

/// Hardware True Random Number Generator (TRNG) / conditioned CSPRNG interface.
///
/// Every [`RngSource`] directly satisfies [`rand_core::RngCore`] + [`rand_core::CryptoRng`]
/// so it can be passed straight into `embedded-tls` TLS 1.3 handshakes, ephemeral TCP/UDP
/// port allocation, and DNS/DHCP transaction ID generation.
pub trait RngSource: RngCore + CryptoRng {
    /// Initializes and warms up the hardware entropy peripheral (or seeds the jitter fallback).
    fn init(&mut self) -> Result<(), HalError>;

    /// Returns `true` if physical TRNG hardware is active, or `false` if running on the
    /// timer-jitter CSPRNG fallback (e.g., on emulators lacking the HRNG peripheral).
    fn is_hardware_backed(&self) -> bool {
        true
    }

    /// Attempts to read 32 bits of conditioned entropy without blocking on an empty FIFO.
    fn try_next_u32(&mut self) -> Option<u32>;

    /// Fills `dest` completely with conditioned random bytes.
    fn fill_entropy(&mut self, dest: &mut [u8]) -> Result<(), HalError> {
        RngCore::fill_bytes(self, dest);
        Ok(())
    }
}
