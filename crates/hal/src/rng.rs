// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Hardware entropy source abstraction for CSPRNG seeding and TLS 1.3 (`embedded-tls`).

use crate::error::HalError;

/// Hardware True Random Number Generator (TRNG) interface.
///
/// Used by KlastOS networking and cryptographic actors (such as `embedded-tls` TLS 1.3
/// handshakes and ephemeral port randomization) to obtain physical entropy without OS legacy.
pub trait RngSource {
    /// Initializes and warms up the hardware entropy block.
    fn init(&mut self) -> Result<(), HalError>;

    /// Attempts to read 32 bits of conditioned entropy without blocking.
    fn try_next_u32(&mut self) -> Option<u32>;

    /// Fills `dest` completely with conditioned hardware random bytes.
    fn fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), HalError> {
        let (chunks, remainder) = dest.as_chunks_mut::<4>();
        for chunk in chunks {
            let word = loop {
                if let Some(val) = self.try_next_u32() {
                    break val;
                }
                core::hint::spin_loop();
            };
            *chunk = word.to_le_bytes();
        }
        if !remainder.is_empty() {
            let word = loop {
                if let Some(val) = self.try_next_u32() {
                    break val;
                }
                core::hint::spin_loop();
            };
            let bytes = word.to_le_bytes();
            remainder.copy_from_slice(&bytes[..remainder.len()]);
        }
        Ok(())
    }
}
