// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Layer-2 Ethernet frame device abstraction designed to bridge cleanly to `smoltcp`.

use core::fmt;

use crate::error::HalError;

/// IEEE 802.3 48-bit Ethernet MAC address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MacAddress(pub [u8; 6]);

impl fmt::Display for MacAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let b = self.0;
        write!(
            f,
            "{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}",
            b[0], b[1], b[2], b[3], b[4], b[5]
        )
    }
}

/// Physical Ethernet carrier link state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkState {
    /// No carrier / PHY negotiation incomplete.
    Down,
    /// Carrier established and ready to exchange Ethernet frames.
    Up,
}

/// Non-blocking Layer-2 packet interface for NIC drivers (e.g., Allwinner H3 EMAC, USB-ECM, VirtIO-Net).
pub trait NetDevice {
    /// Initializes DMA rings, MAC filters, and PHY transceiver.
    fn init(&mut self) -> Result<(), HalError>;

    /// Hardware station MAC address assigned to this interface.
    fn mac_address(&self) -> MacAddress;

    /// Maximum transmission unit payload size in bytes (typically 1500, excluding 14-byte L2 header).
    fn mtu(&self) -> usize {
        1500
    }

    /// Queries the current physical link status.
    fn link_state(&self) -> LinkState;

    /// Returns `true` if at least one TX descriptor slot is immediately available.
    fn can_transmit(&self) -> bool;

    /// Enqueues a complete Ethernet frame for transmission without blocking.
    fn transmit(&mut self, frame: &[u8]) -> Result<(), HalError>;

    /// Polls the RX ring for the next received Ethernet frame, copying it into `buffer`
    /// and returning `Ok(Some(frame_len))` if a frame was available, or `Ok(None)` if empty.
    fn receive(&mut self, buffer: &mut [u8]) -> Result<Option<usize>, HalError>;
}
