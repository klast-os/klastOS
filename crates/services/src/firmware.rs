// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Boot-time binary firmware/NVRAM dependency sequencer (`FirmwareSequencer` &
//! [`WifiBootstrapActor`]) preparing KlastOS for Milestone 7 (`CYW43` Wi-Fi driver).
//!
//! Demonstrates non-blocking hardware actor dependency sequencing:
//! 1. Starts in [`ActorLifecycleState::Uninitialized`].
//! 2. On [`Message::Bootstrap`], transitions to [`ActorLifecycleState::WaitingForFirmware`]
//!    and requests `/firmware/brcmfmac4343x-sdio.bin` + `.txt` from [`crate::storage::StorageActor`]
//!    via [`StorageCmd::ReadBlob`].
//! 3. Assembles incoming `2 KiB` [`StorageEvent::BlobChunk`] messages without blocking the
//!    cooperative scheduler, computes IEEE 802.3 CRC-32 integrity digests, and transitions
//!    to [`ActorLifecycleState::Ready`] once all required blobs arrive (or
//!    [`ActorLifecycleState::Failed`] if `/firmware/` blobs have not been provisioned yet).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use klastos_kernel::{
    Actor, ActorId, ActorLifecycleState, Context, FirmwareBlobSummary, FirmwareStatusReport,
    Message, StorageCmd, StorageEvent,
};

use crate::storage::{MAX_BLOB_SIZE_BYTES, STORAGE_ACTOR_NAME};

/// Canonical directory name registered by [`WifiBootstrapActor`].
pub const WIFI_FIRMWARE_ACTOR_NAME: &str = "wifi-fw";

/// CYW43430 / BCM43438 SDIO Wi-Fi firmware path on FAT32 (Raspberry Pi Zero W).
pub const FW_BCM43430_BIN: &str = "/firmware/brcmfmac43430-sdio.bin";
/// CYW43430 / BCM43438 SDIO NVRAM text configuration path on FAT32 (Raspberry Pi Zero W).
pub const FW_BCM43430_TXT: &str = "/firmware/brcmfmac43430-sdio.txt";

/// CYW43436 / SYN43436 SDIO Wi-Fi firmware path on FAT32 (Raspberry Pi Zero 2 W).
pub const FW_BCM43436_BIN: &str = "/firmware/brcmfmac43436-sdio.bin";
/// CYW43436 / SYN43436 SDIO NVRAM text configuration path on FAT32 (Raspberry Pi Zero 2 W).
pub const FW_BCM43436_TXT: &str = "/firmware/brcmfmac43436-sdio.txt";

/// Hardware firmware manifest for a board's SDIO Wi-Fi controller.
#[derive(Debug, Clone, Copy)]
pub struct Cyw43FirmwareProfile {
    /// Human-readable chipset description.
    pub chip_name: &'static str,
    /// Ordered static FAT32 `/firmware/...` paths required before entering `Ready`.
    pub required_blobs: &'static [&'static str],
}

impl Cyw43FirmwareProfile {
    /// Raspberry Pi Zero W (`BCM2835` + `CYW43430` / `BCM43438` 802.11n SDIO).
    pub const RPI_ZERO_W: Self = Self {
        chip_name: "CYW43430 / BCM43438 (Pi Zero W)",
        required_blobs: &[FW_BCM43430_BIN, FW_BCM43430_TXT],
    };

    /// Raspberry Pi Zero 2 W (`BCM2837` + `CYW43436` / `SYN43436` 802.11n SDIO).
    pub const RPI_ZERO_2W: Self = Self {
        chip_name: "CYW43436 / SYN43436 (Pi Zero 2 W)",
        required_blobs: &[FW_BCM43436_BIN, FW_BCM43436_TXT],
    };
}

/// Computes incremental IEEE 802.3 CRC-32 (`poly = 0xEDB8_8320`) without lookup tables.
fn crc32_update(mut state: u32, bytes: &[u8]) -> u32 {
    for &b in bytes {
        state ^= b as u32;
        for _ in 0..8 {
            let mask = (state & 1).wrapping_neg();
            state = (state >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    state
}

/// Assembled binary firmware/NVRAM artifact retained in RAM for SDIO backplane upload.
#[derive(Debug, Clone)]
pub struct LoadedFirmwareBlob {
    /// Summary metadata (path, size, chunk count, CRC-32).
    pub summary: FirmwareBlobSummary,
    /// Raw verified firmware or NVRAM payload bytes.
    pub bytes: Vec<u8>,
}

/// Reusable `#![no_std]` state machine sequencing multi-blob [`StorageCmd::ReadBlob`] transfers
/// for hardware driver actors (`Uninitialized` -> `WaitingForFirmware` -> `Ready` / `Failed`).
pub struct FirmwareSequencer {
    profile: Cyw43FirmwareProfile,
    lifecycle: ActorLifecycleState,
    blob_cursor: usize,
    start_micros: u64,
    load_elapsed_us: u64,
    staging_buf: Vec<u8>,
    staging_expected_total: u32,
    staging_chunks: u32,
    staging_crc: u32,
    loaded: Vec<LoadedFirmwareBlob>,
    error: Option<String>,
}

impl FirmwareSequencer {
    /// Creates a new [`FirmwareSequencer`] in [`ActorLifecycleState::Uninitialized`].
    pub const fn new(profile: Cyw43FirmwareProfile) -> Self {
        Self {
            profile,
            lifecycle: ActorLifecycleState::Uninitialized,
            blob_cursor: 0,
            start_micros: 0,
            load_elapsed_us: 0,
            staging_buf: Vec::new(),
            staging_expected_total: 0,
            staging_chunks: 0,
            staging_crc: 0xFFFF_FFFF,
            loaded: Vec::new(),
            error: None,
        }
    }

    /// Current [`ActorLifecycleState`] of this hardware firmware dependency sequencer.
    pub const fn lifecycle_state(&self) -> ActorLifecycleState {
        self.lifecycle
    }

    /// Slice of verified firmware and NVRAM blobs once [`ActorLifecycleState::Ready`].
    pub fn loaded_blobs(&self) -> &[LoadedFirmwareBlob] {
        &self.loaded
    }

    /// Looks up the raw bytes of a loaded blob by its `/firmware/...` path.
    pub fn blob_bytes(&self, path: &str) -> Option<&[u8]> {
        self.loaded
            .iter()
            .find(|b| b.summary.path == path)
            .map(|b| b.bytes.as_slice())
    }

    /// Transitions to [`ActorLifecycleState::WaitingForFirmware`] and requests the first blob
    /// from [`crate::storage::StorageActor`].
    pub fn begin_load(&mut self, ctx: &mut Context<'_>) {
        self.blob_cursor = 0;
        self.start_micros = ctx.now_micros();
        self.load_elapsed_us = 0;
        self.staging_buf.clear();
        self.staging_expected_total = 0;
        self.staging_chunks = 0;
        self.staging_crc = 0xFFFF_FFFF;
        self.loaded.clear();
        self.error = None;

        if self.profile.required_blobs.is_empty() {
            self.lifecycle = ActorLifecycleState::Ready;
            return;
        }

        self.lifecycle = ActorLifecycleState::WaitingForFirmware;
        self.request_current_blob(ctx);
    }

    fn request_current_blob(&mut self, ctx: &mut Context<'_>) {
        let Some(&path) = self.profile.required_blobs.get(self.blob_cursor) else {
            self.load_elapsed_us = ctx.now_micros().wrapping_sub(self.start_micros);
            self.lifecycle = ActorLifecycleState::Ready;
            return;
        };

        let Some(storage_id) = ctx.lookup_actor(STORAGE_ACTOR_NAME) else {
            self.lifecycle = ActorLifecycleState::Failed;
            self.error = Some(String::from("StorageActor ('storage') is not registered"));
            return;
        };

        self.staging_buf.clear();
        self.staging_expected_total = 0;
        self.staging_chunks = 0;
        self.staging_crc = 0xFFFF_FFFF;

        if let Err(e) = ctx.send(
            storage_id,
            Message::StorageRequest {
                reply_to: ctx.self_id(),
                cmd: StorageCmd::ReadBlob {
                    path,
                    reply_to: ctx.self_id(),
                },
            },
        ) {
            self.lifecycle = ActorLifecycleState::Failed;
            self.error = Some(format!("failed to send ReadBlob for '{path}': {e}"));
        }
    }

    /// Processes an incoming [`StorageEvent::BlobChunk`] or [`StorageEvent::BlobError`].
    ///
    /// Returns `true` when the sequencer reaches a terminal state (`Ready` or `Failed`).
    pub fn handle_storage_event(&mut self, event: StorageEvent, ctx: &mut Context<'_>) -> bool {
        if self.lifecycle != ActorLifecycleState::WaitingForFirmware {
            return false;
        }
        let Some(&expected_path) = self.profile.required_blobs.get(self.blob_cursor) else {
            return false;
        };

        match event {
            StorageEvent::BlobChunk {
                path,
                offset,
                total_bytes,
                data,
                is_last,
            } => {
                if path != expected_path {
                    return false;
                }
                if total_bytes as usize > MAX_BLOB_SIZE_BYTES {
                    self.staging_buf = Vec::new();
                    self.lifecycle = ActorLifecycleState::Failed;
                    self.error = Some(format!(
                        "blob '{path}' ({total_bytes} B) exceeds 512 KiB max"
                    ));
                    return true;
                }
                if offset != self.staging_buf.len() as u32 {
                    self.staging_buf = Vec::new();
                    self.lifecycle = ActorLifecycleState::Failed;
                    self.error = Some(format!(
                        "out-of-order chunk on '{path}': expected offset {}, got {offset}",
                        self.staging_buf.len()
                    ));
                    return true;
                }

                if offset == 0 && total_bytes > 0 {
                    self.staging_buf.reserve_exact(total_bytes as usize);
                    self.staging_expected_total = total_bytes;
                }

                self.staging_crc = crc32_update(self.staging_crc, &data);
                self.staging_buf.extend_from_slice(&data);
                self.staging_chunks += 1;

                if is_last {
                    let assembled = core::mem::take(&mut self.staging_buf);
                    let summary = FirmwareBlobSummary {
                        path,
                        size_bytes: assembled.len(),
                        chunks_received: self.staging_chunks,
                        crc32: !self.staging_crc,
                    };
                    self.loaded.push(LoadedFirmwareBlob {
                        summary,
                        bytes: assembled,
                    });
                    self.blob_cursor += 1;

                    if self.blob_cursor >= self.profile.required_blobs.len() {
                        self.load_elapsed_us = ctx.now_micros().wrapping_sub(self.start_micros);
                        self.lifecycle = ActorLifecycleState::Ready;
                        return true;
                    } else {
                        self.request_current_blob(ctx);
                    }
                }
                false
            }

            StorageEvent::BlobError { path, message } => {
                if path != expected_path {
                    return false;
                }
                self.staging_buf = Vec::new();
                self.load_elapsed_us = ctx.now_micros().wrapping_sub(self.start_micros);
                self.lifecycle = ActorLifecycleState::Failed;
                self.error = Some(format!(
                    "{message} (run 'make fetch-firmware' on host to populate /firmware/)"
                ));
                true
            }

            _ => false,
        }
    }

    /// Builds an owned [`FirmwareStatusReport`] snapshot for CLI inspection (`fw status`).
    pub fn status_report(&self) -> FirmwareStatusReport {
        let (active_path, inflight_progress) =
            if self.lifecycle == ActorLifecycleState::WaitingForFirmware {
                let p = self.profile.required_blobs.get(self.blob_cursor).copied();
                let prog = Some((self.staging_buf.len() as u32, self.staging_expected_total));
                (p, prog)
            } else {
                (None, None)
            };

        FirmwareStatusReport {
            chip_name: self.profile.chip_name,
            lifecycle: self.lifecycle,
            active_path,
            inflight_progress,
            load_elapsed_us: self.load_elapsed_us,
            loaded_blobs: self.loaded.iter().map(|b| b.summary.clone()).collect(),
            error: self.error.clone(),
        }
    }
}

/// Boot-time CYW43 firmware loader actor (`"wifi-fw"`) exercising [`StorageCmd::ReadBlob`]
/// and [`ActorLifecycleState`] sequencing ahead of Milestone 7's SDIO `WifiActor`.
pub struct WifiBootstrapActor {
    sequencer: FirmwareSequencer,
    reload_waiters: Vec<ActorId>,
}

impl WifiBootstrapActor {
    /// Constructs a new [`WifiBootstrapActor`] starting in [`ActorLifecycleState::Uninitialized`].
    pub const fn new(profile: Cyw43FirmwareProfile) -> Self {
        Self {
            sequencer: FirmwareSequencer::new(profile),
            reload_waiters: Vec::new(),
        }
    }
}

impl Actor for WifiBootstrapActor {
    fn name(&self) -> &'static str {
        WIFI_FIRMWARE_ACTOR_NAME
    }

    fn lifecycle_state(&self) -> ActorLifecycleState {
        self.sequencer.lifecycle_state()
    }

    fn handle(&mut self, msg: Message, ctx: &mut Context<'_>) {
        match msg {
            Message::Bootstrap => {
                self.sequencer.begin_load(ctx);
            }

            Message::StorageResponse(event) => {
                let finished = self.sequencer.handle_storage_event(event, ctx);
                if finished && !self.reload_waiters.is_empty() {
                    let report = self.sequencer.status_report();
                    for waiter in self.reload_waiters.drain(..) {
                        let _ = ctx.send(waiter, Message::FirmwareStatusResponse(report.clone()));
                    }
                }
            }

            Message::FirmwareQueryStatus { reply_to } => {
                let _ = ctx.send(
                    reply_to,
                    Message::FirmwareStatusResponse(self.sequencer.status_report()),
                );
            }

            Message::FirmwareReload { reply_to } => {
                if let Some(waiter) = reply_to {
                    self.reload_waiters.push(waiter);
                }
                self.sequencer.begin_load(ctx);
                if matches!(
                    self.sequencer.lifecycle_state(),
                    ActorLifecycleState::Ready | ActorLifecycleState::Failed
                ) && !self.reload_waiters.is_empty()
                {
                    let report = self.sequencer.status_report();
                    for waiter in self.reload_waiters.drain(..) {
                        let _ = ctx.send(waiter, Message::FirmwareStatusResponse(report.clone()));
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

            Message::Tick { .. }
            | Message::SerialRx(_)
            | Message::ConsoleWrite(_)
            | Message::Pong { .. }
            | Message::QueryTelemetry { .. }
            | Message::TelemetryResponse { .. }
            | Message::KernelStatsSnapshot { .. }
            | Message::CreateWindow { .. }
            | Message::SetWindowTitle { .. }
            | Message::WindowCreated { .. }
            | Message::WindowResized { .. }
            | Message::WindowClosed { .. }
            | Message::SubmitDrawList { .. }
            | Message::WmCommand { .. }
            | Message::WmResponse { .. }
            | Message::WmQueryState { .. }
            | Message::WmStateResponse { .. }
            | Message::NetQueryStatus { .. }
            | Message::NetStatusResponse(_)
            | Message::NetSetEpoch { .. }
            | Message::NetSyncNtp { .. }
            | Message::NetIcmpPing { .. }
            | Message::NetCommandResponse { .. }
            | Message::HttpFetchRequest { .. }
            | Message::HttpFetchResponse { .. }
            | Message::StorageRequest { .. }
            | _ => {}
        }
    }
}
