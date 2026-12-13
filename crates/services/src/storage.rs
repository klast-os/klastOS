// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! `StorageActor`: isolated `#![no_std]` FAT32 persistent storage actor backed by
//! `embedded-sdmmc` over any [`klastos_hal::BlockDevice`] (e.g., BCM283x Arasan EMMC/SDHC).
//!
//! All filesystem state (`VolumeManager`, open directory/file handles, and VFAT long-filename
//! metadata) is 100% private to `StorageActor` and accessed exclusively via typed
//! [`StorageCmd`] and [`StorageEvent`] actor messages.

use alloc::collections::{BTreeMap, VecDeque};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::cell::RefCell;

use embedded_sdmmc::{
    Block, BlockCount, BlockDevice as SdmmcBlockDevice, BlockIdx, DirEntry, Error as SdmmcError,
    Mode, RawDirectory, RawFile, RawVolume, ShortFileName, TimeSource, Timestamp, VolumeIdx,
    VolumeManager,
};
use embedded_tls::blocking::TlsClock as _;
use klastos_hal::{BlockDevice as HalBlockDevice, DEFAULT_BLOCK_SIZE, HalError};
use klastos_kernel::{
    Actor, ActorId, Context, Message, StorageCmd, StorageEntry, StorageEvent,
};

use crate::net::KlastEpochClock;

/// Canonical directory name registered by [`StorageActor`].
pub const STORAGE_ACTOR_NAME: &str = "storage";

/// Root FAT32 marker file written once the user dismisses the First-Boot Welcome & Quick-Start Guide.
pub const FIRST_BOOT_MARKER_PATH: &str = "/.welcomed";

/// Dedicated 8.3 short-filename extension used to persist Unix-style leading-dot marker files
/// (such as `/.welcomed` -> `WELCOMED.KDF`) deterministically across cold FAT32 reboots.
const DOTFILE_SFN_EXT: &str = "KDF";

/// Maximum file payload read into a single [`StorageEvent::FileData`] message (512 KiB).
const MAX_READ_FILE_BYTES: usize = 512 * 1024;

/// Maximum binary firmware/NVRAM blob size supported by [`StorageCmd::ReadBlob`] (512 KiB).
pub const MAX_BLOB_SIZE_BYTES: usize = 512 * 1024;

/// Bytes read from the SD card per cooperative [`StorageActor`] turn during [`StorageCmd::ReadBlob`]
/// (`2048` bytes = 4 × 512-byte sectors), ensuring `StorageActor` yields back to the scheduler
/// between small SD bursts so UART and `CompositorActor` remain responsive.
pub const BLOB_CHUNK_BYTES: usize = 2048;

/// Bridges [`KlastEpochClock`] (SNTPv4 / `settime`) to `embedded-sdmmc`'s [`TimeSource`]
/// so created/modified FAT32 files carry accurate wall-clock timestamps.
#[derive(Debug, Default, Clone, Copy)]
pub struct FatWallClock;

impl TimeSource for FatWallClock {
    fn get_timestamp(&self) -> Timestamp {
        let epoch = KlastEpochClock::now().unwrap_or(1_796_680_800);
        let mut days = epoch / 86_400;
        let rem = epoch % 86_400;
        let hours = (rem / 3_600) as u8;
        let minutes = ((rem % 3_600) / 60) as u8;
        let seconds = (rem % 60) as u8;

        let is_leap = |y: u64| (y % 4 == 0 && y % 100 != 0) || (y % 400 == 0);
        let mut year = 1970u64;
        loop {
            let ydays = if is_leap(year) { 366 } else { 365 };
            if days < ydays {
                break;
            }
            days -= ydays;
            year += 1;
        }
        let mut mdays = [31u64, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        if is_leap(year) {
            mdays[1] = 29;
        }
        let mut month_zero = 0u8;
        for &md in &mdays {
            if days < md {
                break;
            }
            days -= md;
            month_zero += 1;
        }
        let day_zero = (days as u8).min(30);

        Timestamp {
            year_since_1970: year.saturating_sub(1970).min(127) as u8,
            zero_indexed_month: month_zero.min(11),
            zero_indexed_day: day_zero,
            hours: hours.min(23),
            minutes: minutes.min(59),
            seconds: seconds.min(59),
        }
    }
}

/// Safe `RefCell`-backed adapter bridging `klastos_hal::BlockDevice` (`&mut self`) to
/// `embedded_sdmmc::BlockDevice` (`&self`), with transparent support for both standard
/// MBR-partitioned SD cards and partitionless ("superfloppy") FAT32 images.
struct HalSdmmcAdapter<B: HalBlockDevice> {
    dev: RefCell<B>,
    synthesize_mbr: bool,
    raw_blocks: u32,
}

impl<B: HalBlockDevice> HalSdmmcAdapter<B> {
    fn new(mut dev: B) -> Result<(Self, u64), HalError> {
        let total_blocks = dev.block_count();
        if dev.block_size() != DEFAULT_BLOCK_SIZE || total_blocks == 0 {
            return Err(HalError::InvalidConfig);
        }

        // Probe LBA 0 to detect partitionless "superfloppy" FAT32 vs standard MBR
        let mut sector0 = [0u8; DEFAULT_BLOCK_SIZE];
        dev.read_blocks(0, &mut sector0)?;
        let has_boot_sig = sector0[510] == 0x55 && sector0[511] == 0xAA;
        let looks_like_bpb = (sector0[0] == 0xEB || sector0[0] == 0xE9)
            && (&sector0[82..87] == b"FAT32" || &sector0[54..57] == b"FAT");

        let raw_u32 = u32::try_from(total_blocks.min(u32::MAX as u64 - 1)).unwrap_or(u32::MAX - 1);

        Ok((
            Self {
                dev: RefCell::new(dev),
                synthesize_mbr: has_boot_sig && looks_like_bpb,
                raw_blocks: raw_u32,
            },
            total_blocks * (DEFAULT_BLOCK_SIZE as u64),
        ))
    }

    fn sync(&self) -> Result<(), HalError> {
        self.dev.borrow_mut().sync()
    }
}

impl<B: HalBlockDevice> SdmmcBlockDevice for HalSdmmcAdapter<B> {
    type Error = HalError;

    fn read(
        &self,
        blocks: &mut [Block],
        start_block_idx: BlockIdx,
        _reason: &str,
    ) -> Result<(), Self::Error> {
        if blocks.is_empty() {
            return Ok(());
        }
        let mut idx = start_block_idx.0 as u64;
        let mut dest_offset = 0usize;

        if self.synthesize_mbr {
            if idx == 0 {
                // Synthesize a standard 512-byte MBR pointing Partition 1 (FAT32 LBA 0x0C) to virtual LBA 1
                let mut mbr = [0u8; 512];
                mbr[446 + 4] = 0x0C; // Partition type: FAT32 LBA
                mbr[446 + 8..446 + 12].copy_from_slice(&1u32.to_le_bytes());
                mbr[446 + 12..446 + 16].copy_from_slice(&self.raw_blocks.to_le_bytes());
                mbr[510] = 0x55;
                mbr[511] = 0xAA;
                blocks[0].contents = mbr;
                dest_offset = 1;
                idx = 1;
            }
            if dest_offset >= blocks.len() {
                return Ok(());
            }
            idx -= 1;
        }

        let rem_blocks = &mut blocks[dest_offset..];
        let mut scratch = vec![0u8; rem_blocks.len() * DEFAULT_BLOCK_SIZE];
        self.dev.borrow_mut().read_blocks(idx, &mut scratch)?;
        for (i, blk) in rem_blocks.iter_mut().enumerate() {
            let off = i * DEFAULT_BLOCK_SIZE;
            blk.contents
                .copy_from_slice(&scratch[off..off + DEFAULT_BLOCK_SIZE]);
        }
        Ok(())
    }

    fn write(&self, blocks: &[Block], start_block_idx: BlockIdx) -> Result<(), Self::Error> {
        if blocks.is_empty() {
            return Ok(());
        }
        let mut idx = start_block_idx.0 as u64;
        let mut src_offset = 0usize;

        if self.synthesize_mbr {
            if idx == 0 {
                src_offset = 1;
                idx = 1;
            }
            if src_offset >= blocks.len() {
                return Ok(());
            }
            idx -= 1;
        }

        let rem_blocks = &blocks[src_offset..];
        let mut scratch = vec![0u8; rem_blocks.len() * DEFAULT_BLOCK_SIZE];
        for (i, blk) in rem_blocks.iter().enumerate() {
            let off = i * DEFAULT_BLOCK_SIZE;
            scratch[off..off + DEFAULT_BLOCK_SIZE].copy_from_slice(&blk.contents);
        }
        self.dev.borrow_mut().write_blocks(idx, &scratch)
    }

    fn num_blocks(&self) -> Result<BlockCount, Self::Error> {
        let extra = if self.synthesize_mbr { 1 } else { 0 };
        Ok(BlockCount(self.raw_blocks.saturating_add(extra)))
    }
}

type FatMgr<B> = VolumeManager<HalSdmmcAdapter<B>, FatWallClock, 12, 8, 1>;

struct MountedVolume<B: HalBlockDevice> {
    mgr: FatMgr<B>,
    raw_vol: RawVolume,
    capacity_bytes: u64,
}

#[derive(Debug, Clone, Copy)]
struct QueuedBlobRequest {
    path: &'static str,
    reply_to: ActorId,
}

struct ActiveBlobStream {
    path: &'static str,
    reply_to: ActorId,
    parent_dir: RawDirectory,
    raw_file: RawFile,
    total_bytes: u32,
    offset: u32,
}

/// Isolated FAT32 persistent storage service actor.
pub struct StorageActor<B: HalBlockDevice> {
    mounted: Option<MountedVolume<B>>,
    init_error: Option<String>,
    /// Preserves display casing / long filenames for files created during the KlastOS session,
    /// keyed by `(canonical_parent_dir, uppercase_83_name)`.
    lfn_aliases: BTreeMap<(String, String), String>,
    /// FIFO queue of pending [`StorageCmd::ReadBlob`] firmware requests awaiting streaming.
    pending_blobs: VecDeque<QueuedBlobRequest>,
    /// Currently open chunked binary blob stream yielding across cooperative scheduler turns.
    active_blob: Option<ActiveBlobStream>,
    /// `true` while a self-scheduled [`Message::StoragePumpBlob`] continuation token is queued.
    pump_scheduled: bool,
}

impl<B: HalBlockDevice> StorageActor<B> {
    /// Mounts FAT32 Partition 0 on an already-initialized (or uninitialized) `block_device`.
    pub fn new(mut block_device: B, already_initialized: bool) -> Self {
        let init_res = if already_initialized {
            Ok(())
        } else {
            block_device.init()
        };

        let mut actor = Self {
            mounted: None,
            init_error: None,
            lfn_aliases: BTreeMap::new(),
            pending_blobs: VecDeque::new(),
            active_blob: None,
            pump_scheduled: false,
        };

        match init_res {
            Ok(()) => match HalSdmmcAdapter::new(block_device) {
                Ok((adapter, capacity_bytes)) => {
                    let mut mgr: FatMgr<B> =
                        VolumeManager::new_with_limits(adapter, FatWallClock, 1000);
                    match mgr.open_raw_volume(VolumeIdx(0)) {
                        Ok(raw_vol) => {
                            actor.mounted = Some(MountedVolume {
                                mgr,
                                raw_vol,
                                capacity_bytes,
                            });
                        }
                        Err(e) => {
                            actor.init_error =
                                Some(format!("FAT32 volume mount failed: {e:?}"));
                        }
                    }
                }
                Err(e) => {
                    actor.init_error = Some(format!("SD/EMMC block device probe failed: {e}"));
                }
            },
            Err(e) => {
                actor.init_error = Some(format!("SD/EMMC controller offline: {e}"));
            }
        }

        actor
    }

    /// Returns `true` if a FAT32 volume is currently mounted and ready.
    pub const fn is_mounted(&self) -> bool {
        self.mounted.is_some()
    }

    fn format_sfn_upper(sfn: &ShortFileName) -> String {
        let base = core::str::from_utf8(sfn.base_name()).unwrap_or("");
        let ext = core::str::from_utf8(sfn.extension()).unwrap_or("");
        if ext.is_empty() {
            String::from(base)
        } else {
            format!("{base}.{ext}")
        }
    }

    fn format_sfn_lower(sfn: &ShortFileName) -> String {
        if sfn.extension() == DOTFILE_SFN_EXT.as_bytes()
            && let Ok(base) = core::str::from_utf8(sfn.base_name())
            && !base.is_empty()
        {
            return format!(".{}", base.to_ascii_lowercase());
        }
        Self::format_sfn_upper(sfn).to_ascii_lowercase()
    }

    fn sfn_raw_11(sfn: &ShortFileName) -> [u8; 11] {
        let mut raw = [b' '; 11];
        let b = sfn.base_name();
        let e = sfn.extension();
        raw[..b.len().min(8)].copy_from_slice(&b[..b.len().min(8)]);
        raw[8..8 + e.len().min(3)].copy_from_slice(&e[..e.len().min(3)]);
        raw
    }

    fn vfat_checksum(sfn_11: &[u8; 11]) -> u8 {
        let mut sum = 0u8;
        for &b in sfn_11 {
            let rot = if (sum & 1) != 0 { 0x80u8 } else { 0u8 };
            sum = rot.wrapping_add(sum >> 1).wrapping_add(b);
        }
        sum
    }

    /// Reads preceding 32-byte VFAT Long File Name (`attr == 0x0F`) directory slots on disk
    /// when present (created by macOS, Linux, Windows, or `tools/mkfat32.py`).
    fn read_vfat_lfn(mgr: &mut FatMgr<B>, entry: &DirEntry) -> Option<String> {
        let expected_csum = Self::vfat_checksum(&Self::sfn_raw_11(&entry.name));
        let cur_blk = entry.entry_block.0;
        let cur_off = entry.entry_offset as usize;
        if cur_off >= DEFAULT_BLOCK_SIZE || (cur_off % 32) != 0 {
            return None;
        }

        // Read current directory sector (and previous sector if LFN spans block boundary)
        let mut two_blocks = [Block::new(), Block::new()];
        let base_offset_in_buf = if cur_blk > 0 && cur_off < 128 {
            if mgr
                .device()
                .read(&mut two_blocks, BlockIdx(cur_blk - 1), "lfn")
                .is_ok()
            {
                DEFAULT_BLOCK_SIZE + cur_off
            } else {
                mgr.device()
                    .read(&mut two_blocks[..1], BlockIdx(cur_blk), "lfn")
                    .ok()?;
                cur_off
            }
        } else {
            mgr.device()
                .read(&mut two_blocks[..1], BlockIdx(cur_blk), "lfn")
                .ok()?;
            cur_off
        };

        let mut raw_buf = [0u8; DEFAULT_BLOCK_SIZE * 2];
        raw_buf[..DEFAULT_BLOCK_SIZE].copy_from_slice(&two_blocks[0].contents);
        raw_buf[DEFAULT_BLOCK_SIZE..].copy_from_slice(&two_blocks[1].contents);

        let mut parts: Vec<(u8, String)> = Vec::new();
        let mut pos = base_offset_in_buf;
        let mut expected_seq = 1u8;

        while pos >= 32 {
            pos -= 32;
            let slot = &raw_buf[pos..pos + 32];
            if slot[11] != 0x0F || slot[13] != expected_csum || slot[0] == 0xE5 {
                break;
            }
            let seq = slot[0] & 0x1F;
            if seq != expected_seq {
                break;
            }

            let mut seg = String::with_capacity(13);
            let offsets: [usize; 13] = [1, 3, 5, 7, 9, 14, 16, 18, 20, 22, 24, 28, 30];
            for &bo in &offsets {
                let code = u16::from_le_bytes([slot[bo], slot[bo + 1]]);
                if code == 0x0000 || code == 0xFFFF {
                    break;
                }
                if let Some(ch) = char::from_u32(code as u32) {
                    seg.push(ch);
                }
            }
            parts.push((seq, seg));

            if (slot[0] & 0x40) != 0 {
                // Reached final (highest-numbered) LFN slot
                let mut full = String::new();
                for (_s, piece) in &parts {
                    full.push_str(piece);
                }
                if !full.is_empty() {
                    return Some(full);
                }
                break;
            }
            expected_seq += 1;
        }

        None
    }

    fn format_timestamp(ts: Timestamp) -> String {
        let year = 1970u16 + (ts.year_since_1970 as u16);
        let month = ts.zero_indexed_month + 1;
        let day = ts.zero_indexed_day + 1;
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02}",
            year, month, day, ts.hours, ts.minutes
        )
    }

    fn split_path(raw: &str) -> (Vec<&str>, String) {
        let segments: Vec<&str> = raw
            .trim()
            .split('/')
            .filter(|s| !s.is_empty() && *s != ".")
            .collect();
        if segments.is_empty() {
            (segments, String::from("/"))
        } else {
            let mut canonical = String::new();
            for s in &segments {
                canonical.push('/');
                canonical.push_str(s);
            }
            (segments, canonical)
        }
    }

    fn collect_dir_entries(
        mgr: &mut FatMgr<B>,
        raw_dir: RawDirectory,
        canonical_dir: &str,
        aliases: &BTreeMap<(String, String), String>,
    ) -> Result<Vec<(DirEntry, StorageEntry)>, String> {
        let mut raw_entries: Vec<DirEntry> = Vec::new();
        mgr.iterate_dir(raw_dir, |de| {
            if !de.attributes.is_volume() {
                let b = de.name.base_name();
                if b != b"." && b != b".." {
                    raw_entries.push(de.clone());
                }
            }
        })
        .map_err(|e| format!("FAT32 directory read error: {e:?}"))?;

        let mut out = Vec::with_capacity(raw_entries.len());
        for de in raw_entries {
            let short_upper = Self::format_sfn_upper(&de.name);
            let display_name = Self::read_vfat_lfn(mgr, &de)
                .or_else(|| {
                    aliases
                        .get(&(String::from(canonical_dir), short_upper.clone()))
                        .cloned()
                })
                .unwrap_or_else(|| Self::format_sfn_lower(&de.name));

            let se = StorageEntry {
                name: display_name,
                short_name: short_upper,
                is_dir: de.attributes.is_directory(),
                read_only: de.attributes.is_read_only(),
                size_bytes: if de.attributes.is_directory() {
                    0
                } else {
                    de.size
                },
                modified: Self::format_timestamp(de.mtime),
            };
            out.push((de, se));
        }

        out.sort_by(|a, b| {
            b.1.is_dir
                .cmp(&a.1.is_dir)
                .then_with(|| a.1.name.cmp(&b.1.name))
        });
        Ok(out)
    }

    /// Resolves an existing entry's `ShortFileName` inside `raw_dir` by matching either its
    /// VFAT long name, session alias, or 8.3 short name (case-insensitively).
    fn find_existing_sfn(
        mgr: &mut FatMgr<B>,
        raw_dir: RawDirectory,
        canonical_dir: &str,
        target_name: &str,
        aliases: &BTreeMap<(String, String), String>,
    ) -> Result<Option<(ShortFileName, bool)>, String> {
        let entries = Self::collect_dir_entries(mgr, raw_dir, canonical_dir, aliases)?;
        for (de, se) in entries {
            if se.name.eq_ignore_ascii_case(target_name)
                || se.short_name.eq_ignore_ascii_case(target_name)
            {
                return Ok(Some((de.name, se.is_dir)));
            }
        }
        Ok(None)
    }

    /// Derives a valid FAT 8.3 [`ShortFileName`] for creating a new file or directory, generating
    /// a collision-free `BASE6~N.EXT` short name when `name` exceeds 8.3 limits.
    fn derive_create_sfn(
        existing_sfns: &[String],
        requested_name: &str,
    ) -> Result<ShortFileName, String> {
        if let Ok(sfn) = ShortFileName::create_from_str(requested_name) {
            return Ok(sfn);
        }

        // Persist leading-dot marker files (e.g. `.welcomed` -> `WELCOMED.KDF`) deterministically
        // across cold reboots on 8.3 FAT32 directory entries.
        let raw_trimmed = requested_name.trim();
        if let Some(dot_stem) = raw_trimmed.strip_prefix('.')
            && !dot_stem.is_empty()
            && dot_stem.len() <= 8
            && !dot_stem.contains('.')
            && dot_stem
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
        {
            let candidate = format!("{}.{DOTFILE_SFN_EXT}", dot_stem.to_ascii_uppercase());
            if !existing_sfns
                .iter()
                .any(|s| s.eq_ignore_ascii_case(&candidate))
                && let Ok(sfn) = ShortFileName::create_from_str(&candidate)
            {
                return Ok(sfn);
            }
        }

        let trimmed = raw_trimmed.trim_start_matches('.');
        if trimmed.is_empty() {
            return Err(String::from("filename cannot be empty"));
        }

        let (raw_base, raw_ext) = match trimmed.rsplit_once('.') {
            Some((b, e)) if !b.is_empty() => (b, e),
            _ => (trimmed, ""),
        };

        let sanitize = |s: &str, max_len: usize| -> String {
            let mut out = String::with_capacity(max_len);
            for ch in s.chars() {
                if out.len() >= max_len {
                    break;
                }
                let c = ch.to_ascii_uppercase();
                if c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '$' | '~' | '!') {
                    out.push(c);
                } else if c != ' ' && c != '.' {
                    out.push('_');
                }
            }
            out
        };

        let ext_clean = sanitize(raw_ext, 3);
        let prefix = sanitize(raw_base, 6);
        let prefix = if prefix.is_empty() {
            String::from("FILE")
        } else {
            prefix
        };

        for idx in 1..=99u32 {
            let max_pref = if idx < 10 { 6 } else { 5 };
            let p: String = prefix.chars().take(max_pref).collect();
            let candidate = if ext_clean.is_empty() {
                format!("{p}~{idx}")
            } else {
                format!("{p}~{idx}.{ext_clean}")
            };
            if !existing_sfns
                .iter()
                .any(|s| s.eq_ignore_ascii_case(&candidate))
                && let Ok(sfn) = ShortFileName::create_from_str(&candidate)
            {
                return Ok(sfn);
            }
        }

        Err(format!(
            "unable to allocate FAT 8.3 short name for '{requested_name}'"
        ))
    }

    /// Walks directory segments from root and returns `(open_raw_dir, canonical_dir_path)`.
    /// Caller MUST close `open_raw_dir` with `mgr.close_dir(raw_dir)`.
    fn open_dir_path(
        mgr: &mut FatMgr<B>,
        raw_vol: RawVolume,
        dir_segments: &[&str],
        aliases: &BTreeMap<(String, String), String>,
    ) -> Result<(RawDirectory, String), String> {
        let mut cur_dir = mgr
            .open_root_dir(raw_vol)
            .map_err(|e| format!("failed to open root directory: {e:?}"))?;
        let mut cur_path = String::from("/");

        for &seg in dir_segments {
            let lookup = Self::find_existing_sfn(mgr, cur_dir, &cur_path, seg, aliases);
            match lookup {
                Ok(Some((sfn, true))) => {
                    match mgr.open_dir(cur_dir, sfn) {
                        Ok(next_dir) => {
                            let _ = mgr.close_dir(cur_dir);
                            cur_dir = next_dir;
                            if cur_path != "/" {
                                cur_path.push('/');
                            }
                            cur_path.push_str(seg);
                        }
                        Err(e) => {
                            let _ = mgr.close_dir(cur_dir);
                            return Err(format!("failed to open directory '{seg}': {e:?}"));
                        }
                    }
                }
                Ok(Some((_, false))) => {
                    let _ = mgr.close_dir(cur_dir);
                    return Err(format!("'{seg}' is a file, not a directory"));
                }
                Ok(None) => {
                    let _ = mgr.close_dir(cur_dir);
                    return Err(format!("directory '{seg}' not found"));
                }
                Err(e) => {
                    let _ = mgr.close_dir(cur_dir);
                    return Err(e);
                }
            }
        }

        Ok((cur_dir, cur_path))
    }

    fn read_file_bytes(&mut self, path: &str) -> Result<(String, Vec<u8>), String> {
        let Some(m) = &mut self.mounted else {
            return Err(
                self.init_error
                    .clone()
                    .unwrap_or_else(|| String::from("SD/FAT32 volume not mounted")),
            );
        };

        let (segs, canonical) = Self::split_path(path);
        let Some((&leaf, parent_segs)) = segs.split_last() else {
            return Err(String::from("cannot read '/' as a file"));
        };

        let (parent_dir, parent_path) =
            Self::open_dir_path(&mut m.mgr, m.raw_vol, parent_segs, &self.lfn_aliases)?;

        let resolved =
            Self::find_existing_sfn(&mut m.mgr, parent_dir, &parent_path, leaf, &self.lfn_aliases);
        let sfn = match resolved {
            Ok(Some((sfn, false))) => sfn,
            Ok(Some((_, true))) => {
                let _ = m.mgr.close_dir(parent_dir);
                return Err(format!("'{canonical}' is a directory"));
            }
            Ok(None) => {
                let _ = m.mgr.close_dir(parent_dir);
                return Err(format!("file '{canonical}' not found"));
            }
            Err(e) => {
                let _ = m.mgr.close_dir(parent_dir);
                return Err(e);
            }
        };

        let raw_file = match m.mgr.open_file_in_dir(parent_dir, sfn, Mode::ReadOnly) {
            Ok(f) => f,
            Err(e) => {
                let _ = m.mgr.close_dir(parent_dir);
                return Err(format!("failed to open '{canonical}': {e:?}"));
            }
        };

        let file_len = (m.mgr.file_length(raw_file).unwrap_or(0) as usize).min(MAX_READ_FILE_BYTES);
        let mut buf = Vec::with_capacity(file_len);
        let mut chunk = [0u8; 1024];

        let mut read_err = None;
        while buf.len() < MAX_READ_FILE_BYTES {
            match m.mgr.read(raw_file, &mut chunk) {
                Ok(0) => break,
                Ok(n) => buf.extend_from_slice(&chunk[..n]),
                Err(e) => {
                    read_err = Some(format!("read error on '{canonical}': {e:?}"));
                    break;
                }
            }
        }

        let _ = m.mgr.close_file(raw_file);
        let _ = m.mgr.close_dir(parent_dir);

        if let Some(err) = read_err {
            Err(err)
        } else {
            Ok((canonical, buf))
        }
    }

    fn write_file_bytes(&mut self, path: &str, data: &[u8], append: bool) -> Result<String, String> {
        let Some(m) = &mut self.mounted else {
            return Err(
                self.init_error
                    .clone()
                    .unwrap_or_else(|| String::from("SD/FAT32 volume not mounted")),
            );
        };

        let (segs, canonical) = Self::split_path(path);
        let Some((&leaf, parent_segs)) = segs.split_last() else {
            return Err(String::from("invalid target file path"));
        };

        let (parent_dir, parent_path) =
            Self::open_dir_path(&mut m.mgr, m.raw_vol, parent_segs, &self.lfn_aliases)?;

        let sfn = match Self::find_existing_sfn(
            &mut m.mgr,
            parent_dir,
            &parent_path,
            leaf,
            &self.lfn_aliases,
        ) {
            Ok(Some((existing_sfn, false))) => existing_sfn,
            Ok(Some((_, true))) => {
                let _ = m.mgr.close_dir(parent_dir);
                return Err(format!("'{canonical}' is a directory"));
            }
            Ok(None) => {
                let entries =
                    Self::collect_dir_entries(&mut m.mgr, parent_dir, &parent_path, &self.lfn_aliases)
                        .unwrap_or_default();
                let used: Vec<String> = entries.into_iter().map(|(_, se)| se.short_name).collect();
                match Self::derive_create_sfn(&used, leaf) {
                    Ok(s) => s,
                    Err(e) => {
                        let _ = m.mgr.close_dir(parent_dir);
                        return Err(e);
                    }
                }
            }
            Err(e) => {
                let _ = m.mgr.close_dir(parent_dir);
                return Err(e);
            }
        };

        let mode = if append {
            Mode::ReadWriteCreateOrAppend
        } else {
            Mode::ReadWriteCreateOrTruncate
        };

        let raw_file = match m.mgr.open_file_in_dir(parent_dir, sfn.clone(), mode) {
            Ok(f) => f,
            Err(e) => {
                let _ = m.mgr.close_dir(parent_dir);
                return Err(format!("failed to open '{canonical}' for write: {e:?}"));
            }
        };

        let write_res = m.mgr.write(raw_file, data);
        let _ = m.mgr.flush_file(raw_file);
        let final_len = m.mgr.file_length(raw_file).unwrap_or(data.len() as u32);
        let _ = m.mgr.close_file(raw_file);
        let _ = m.mgr.close_dir(parent_dir);

        if let Err(SdmmcError::DeviceError(he)) = write_res {
            return Err(format!("SD write fault on '{canonical}': {he}"));
        } else if let Err(e) = write_res {
            return Err(format!("FAT32 write error on '{canonical}': {e:?}"));
        }

        self.lfn_aliases
            .insert((parent_path, Self::format_sfn_upper(&sfn)), String::from(leaf));

        let verb = if append { "appended" } else { "wrote" };
        Ok(format!(
            "{verb} {} bytes -> '{}' (total {} B)",
            data.len(),
            canonical,
            final_len
        ))
    }

    fn delete_file_path(&mut self, path: &str) -> Result<String, String> {
        let Some(m) = &mut self.mounted else {
            return Err(
                self.init_error
                    .clone()
                    .unwrap_or_else(|| String::from("SD/FAT32 volume not mounted")),
            );
        };

        let (segs, canonical) = Self::split_path(path);
        let Some((&leaf, parent_segs)) = segs.split_last() else {
            return Err(String::from("cannot remove root directory '/'"));
        };

        let (parent_dir, parent_path) =
            Self::open_dir_path(&mut m.mgr, m.raw_vol, parent_segs, &self.lfn_aliases)?;

        let sfn = match Self::find_existing_sfn(
            &mut m.mgr,
            parent_dir,
            &parent_path,
            leaf,
            &self.lfn_aliases,
        ) {
            Ok(Some((sfn, false))) => sfn,
            Ok(Some((_, true))) => {
                let _ = m.mgr.close_dir(parent_dir);
                return Err(format!("cannot remove directory '{canonical}' with rm"));
            }
            Ok(None) => {
                let _ = m.mgr.close_dir(parent_dir);
                return Err(format!("file '{canonical}' not found"));
            }
            Err(e) => {
                let _ = m.mgr.close_dir(parent_dir);
                return Err(e);
            }
        };

        let del_res = m.mgr.delete_file_in_dir(parent_dir, sfn.clone());
        let _ = m.mgr.close_dir(parent_dir);

        del_res.map_err(|e| format!("failed to remove '{canonical}': {e:?}"))?;
        self.lfn_aliases
            .remove(&(parent_path, Self::format_sfn_upper(&sfn)));
        Ok(format!("removed '{canonical}'"))
    }

    fn make_dir_path(&mut self, path: &str) -> Result<String, String> {
        let Some(m) = &mut self.mounted else {
            return Err(
                self.init_error
                    .clone()
                    .unwrap_or_else(|| String::from("SD/FAT32 volume not mounted")),
            );
        };

        let (segs, canonical) = Self::split_path(path);
        let Some((&leaf, parent_segs)) = segs.split_last() else {
            return Err(String::from("usage: mkdir <dir>"));
        };

        let (parent_dir, parent_path) =
            Self::open_dir_path(&mut m.mgr, m.raw_vol, parent_segs, &self.lfn_aliases)?;

        if let Ok(Some(_)) = Self::find_existing_sfn(
            &mut m.mgr,
            parent_dir,
            &parent_path,
            leaf,
            &self.lfn_aliases,
        ) {
            let _ = m.mgr.close_dir(parent_dir);
            return Err(format!("'{canonical}' already exists"));
        }

        let entries =
            Self::collect_dir_entries(&mut m.mgr, parent_dir, &parent_path, &self.lfn_aliases)
                .unwrap_or_default();
        let used: Vec<String> = entries.into_iter().map(|(_, se)| se.short_name).collect();
        let sfn = match Self::derive_create_sfn(&used, leaf) {
            Ok(s) => s,
            Err(e) => {
                let _ = m.mgr.close_dir(parent_dir);
                return Err(e);
            }
        };

        let mk_res = m.mgr.make_dir_in_dir(parent_dir, sfn.clone());
        let _ = m.mgr.close_dir(parent_dir);

        mk_res.map_err(|e| format!("mkdir '{canonical}' failed: {e:?}"))?;
        self.lfn_aliases
            .insert((parent_path, Self::format_sfn_upper(&sfn)), String::from(leaf));
        Ok(format!("created directory '{canonical}'"))
    }

    fn resolve_copy_move_dst(&mut self, src_canon: &str, dst: &str) -> String {
        let Some(leaf) = src_canon.rsplit('/').find(|s| !s.is_empty()) else {
            return String::from(dst);
        };
        let (dst_segs, dst_canon) = Self::split_path(dst);
        if dst.ends_with('/') || dst_segs.is_empty() {
            return if dst_canon == "/" {
                format!("/{leaf}")
            } else {
                format!("{dst_canon}/{leaf}")
            };
        }
        if let Some(m) = &mut self.mounted
            && let Ok((raw_dir, _)) =
                Self::open_dir_path(&mut m.mgr, m.raw_vol, &dst_segs, &self.lfn_aliases)
        {
            let _ = m.mgr.close_dir(raw_dir);
            return format!("{dst_canon}/{leaf}");
        }
        dst_canon
    }

    fn execute_cmd(&mut self, cmd: StorageCmd) -> StorageEvent {
        match cmd {
            StorageCmd::ListDir { path } => {
                let Some(m) = &mut self.mounted else {
                    return StorageEvent::Error {
                        message: self
                            .init_error
                            .clone()
                            .unwrap_or_else(|| String::from("SD/FAT32 volume not mounted")),
                    };
                };
                let (segs, canonical) = Self::split_path(&path);
                let (raw_dir, dir_path) =
                    match Self::open_dir_path(&mut m.mgr, m.raw_vol, &segs, &self.lfn_aliases) {
                        Ok(pair) => pair,
                        Err(message) => return StorageEvent::Error { message },
                    };

                let res = Self::collect_dir_entries(
                    &mut m.mgr,
                    raw_dir,
                    &dir_path,
                    &self.lfn_aliases,
                );
                let _ = m.mgr.close_dir(raw_dir);

                match res {
                    Ok(pairs) => StorageEvent::DirListing {
                        path: canonical,
                        entries: pairs.into_iter().map(|(_, se)| se).collect(),
                        capacity_bytes: m.capacity_bytes,
                    },
                    Err(message) => StorageEvent::Error { message },
                }
            }

            StorageCmd::ReadFile { path } => match self.read_file_bytes(&path) {
                Ok((canonical, data)) => StorageEvent::FileData {
                    path: canonical,
                    data,
                },
                Err(message) => StorageEvent::Error { message },
            },

            StorageCmd::WriteFile { path, data, append } => {
                match self.write_file_bytes(&path, &data, append) {
                    Ok(message) => StorageEvent::Ok { message },
                    Err(message) => StorageEvent::Error { message },
                }
            }

            StorageCmd::Delete { path } => match self.delete_file_path(&path) {
                Ok(message) => StorageEvent::Ok { message },
                Err(message) => StorageEvent::Error { message },
            },

            StorageCmd::Copy { src, dst } => {
                let (src_canon, payload) = match self.read_file_bytes(&src) {
                    Ok(p) => p,
                    Err(message) => return StorageEvent::Error { message },
                };
                let dst_canon = self.resolve_copy_move_dst(&src_canon, &dst);
                if src_canon.eq_ignore_ascii_case(&dst_canon) {
                    return StorageEvent::Error {
                        message: String::from("source and destination paths are identical"),
                    };
                }
                match self.write_file_bytes(&dst_canon, &payload, false) {
                    Ok(_) => StorageEvent::Ok {
                        message: format!(
                            "copied '{}' -> '{}' ({} bytes)",
                            src_canon,
                            dst_canon,
                            payload.len()
                        ),
                    },
                    Err(message) => StorageEvent::Error { message },
                }
            }

            StorageCmd::Move { src, dst } => {
                let (src_canon, payload) = match self.read_file_bytes(&src) {
                    Ok(p) => p,
                    Err(message) => return StorageEvent::Error { message },
                };
                let dst_canon = self.resolve_copy_move_dst(&src_canon, &dst);
                if src_canon.eq_ignore_ascii_case(&dst_canon) {
                    return StorageEvent::Ok {
                        message: format!("'{src_canon}' unchanged"),
                    };
                }
                if let Err(message) = self.write_file_bytes(&dst_canon, &payload, false) {
                    return StorageEvent::Error { message };
                }
                match self.delete_file_path(&src) {
                    Ok(_) => StorageEvent::Ok {
                        message: format!(
                            "moved '{}' -> '{}' ({} bytes)",
                            src_canon,
                            dst_canon,
                            payload.len()
                        ),
                    },
                    Err(message) => StorageEvent::Error { message },
                }
            }

            StorageCmd::MakeDir { path } => match self.make_dir_path(&path) {
                Ok(message) => StorageEvent::Ok { message },
                Err(message) => StorageEvent::Error { message },
            },

            StorageCmd::ReadBlob { path, .. } => StorageEvent::BlobError {
                path,
                message: String::from("internal: ReadBlob is handled by streaming state machine"),
            },

            StorageCmd::FlushAndSync => {
                self.pending_blobs.clear();
                self.abort_active_blob();
                let Some(m) = &mut self.mounted else {
                    return StorageEvent::Flushed {
                        message: String::from("SD/FAT32 volume unmounted (no dirty blocks)"),
                    };
                };
                match m.mgr.device().sync() {
                    Ok(()) => StorageEvent::Flushed {
                        message: String::from("FAT32 volume and SD/EMMC controller synced"),
                    },
                    Err(e) => StorageEvent::Error {
                        message: format!("SD/EMMC sync error: {e}"),
                    },
                }
            }
        }
    }

    fn schedule_blob_pump_if_needed(&mut self, ctx: &mut Context<'_>) {
        if (self.active_blob.is_some() || !self.pending_blobs.is_empty())
            && !self.pump_scheduled
            && ctx.send(ctx.self_id(), Message::StoragePumpBlob).is_ok()
        {
            self.pump_scheduled = true;
        }
    }

    fn open_blob_stream(
        &mut self,
        req: QueuedBlobRequest,
    ) -> Result<Option<ActiveBlobStream>, StorageEvent> {
        let Some(m) = &mut self.mounted else {
            return Err(StorageEvent::BlobError {
                path: req.path,
                message: self
                    .init_error
                    .clone()
                    .unwrap_or_else(|| String::from("SD/FAT32 volume not mounted")),
            });
        };

        let (segs, canonical) = Self::split_path(req.path);
        let Some((&leaf, parent_segs)) = segs.split_last() else {
            return Err(StorageEvent::BlobError {
                path: req.path,
                message: String::from("cannot read '/' as a binary blob"),
            });
        };

        let (parent_dir, parent_path) =
            match Self::open_dir_path(&mut m.mgr, m.raw_vol, parent_segs, &self.lfn_aliases) {
                Ok(p) => p,
                Err(message) => {
                    return Err(StorageEvent::BlobError {
                        path: req.path,
                        message,
                    });
                }
            };

        let sfn = match Self::find_existing_sfn(
            &mut m.mgr,
            parent_dir,
            &parent_path,
            leaf,
            &self.lfn_aliases,
        ) {
            Ok(Some((sfn, false))) => sfn,
            Ok(Some((_, true))) => {
                let _ = m.mgr.close_dir(parent_dir);
                return Err(StorageEvent::BlobError {
                    path: req.path,
                    message: format!("'{canonical}' is a directory, not a binary blob"),
                });
            }
            Ok(None) => {
                let _ = m.mgr.close_dir(parent_dir);
                return Err(StorageEvent::BlobError {
                    path: req.path,
                    message: format!("firmware blob '{canonical}' not found on FAT32 SD card"),
                });
            }
            Err(message) => {
                let _ = m.mgr.close_dir(parent_dir);
                return Err(StorageEvent::BlobError {
                    path: req.path,
                    message,
                });
            }
        };

        let raw_file = match m.mgr.open_file_in_dir(parent_dir, sfn, Mode::ReadOnly) {
            Ok(f) => f,
            Err(e) => {
                let _ = m.mgr.close_dir(parent_dir);
                return Err(StorageEvent::BlobError {
                    path: req.path,
                    message: format!("failed to open firmware blob '{canonical}': {e:?}"),
                });
            }
        };

        let total_bytes = m.mgr.file_length(raw_file).unwrap_or(0);
        if total_bytes as usize > MAX_BLOB_SIZE_BYTES {
            let _ = m.mgr.close_file(raw_file);
            let _ = m.mgr.close_dir(parent_dir);
            return Err(StorageEvent::BlobError {
                path: req.path,
                message: format!(
                    "blob '{canonical}' ({total_bytes} B) exceeds {} KiB limit",
                    MAX_BLOB_SIZE_BYTES / 1024
                ),
            });
        }

        if total_bytes == 0 {
            let _ = m.mgr.close_file(raw_file);
            let _ = m.mgr.close_dir(parent_dir);
            return Ok(None);
        }

        Ok(Some(ActiveBlobStream {
            path: req.path,
            reply_to: req.reply_to,
            parent_dir,
            raw_file,
            total_bytes,
            offset: 0,
        }))
    }

    fn abort_active_blob(&mut self) {
        if let Some(stream) = self.active_blob.take()
            && let Some(m) = &mut self.mounted
        {
            let _ = m.mgr.close_file(stream.raw_file);
            let _ = m.mgr.close_dir(stream.parent_dir);
        }
    }

    /// Reads at most [`BLOB_CHUNK_BYTES`] (`2 KiB` = 4 SD sectors) of the active firmware stream
    /// and yields back to the cooperative scheduler via [`Message::StoragePumpBlob`].
    fn pump_one_blob_chunk(&mut self, ctx: &mut Context<'_>) {
        // 1. Open the next queued blob transfer if idle.
        while self.active_blob.is_none() {
            let Some(req) = self.pending_blobs.pop_front() else {
                return;
            };
            if ctx.actor_name(req.reply_to).is_none() {
                continue;
            }
            if ctx.available_inbox_slots(req.reply_to) < 2 {
                // Target actor's inbox is busy; put back at front and yield.
                self.pending_blobs.push_front(req);
                return;
            }
            match self.open_blob_stream(req) {
                Ok(Some(stream)) => {
                    self.active_blob = Some(stream);
                    break;
                }
                Ok(None) => {
                    // 0-byte blob completes in a single empty final chunk.
                    let _ = ctx.send(
                        req.reply_to,
                        Message::StorageResponse(StorageEvent::BlobChunk {
                            path: req.path,
                            offset: 0,
                            total_bytes: 0,
                            data: Vec::new(),
                            is_last: true,
                        }),
                    );
                    self.schedule_blob_pump_if_needed(ctx);
                    return;
                }
                Err(err_event) => {
                    let _ = ctx.send(req.reply_to, Message::StorageResponse(err_event));
                    self.schedule_blob_pump_if_needed(ctx);
                    return;
                }
            }
        }

        let Some(stream_ref) = self.active_blob.as_ref() else {
            return;
        };
        let recipient = stream_ref.reply_to;
        let blob_path = stream_ref.path;

        // If the recipient actor exited mid-stream, release file handles cleanly.
        if ctx.actor_name(recipient).is_none() {
            self.abort_active_blob();
            self.schedule_blob_pump_if_needed(ctx);
            return;
        }

        // Cooperative backpressure: yield without reading SD blocks if recipient inbox is nearly full.
        if ctx.available_inbox_slots(recipient) < 2 {
            return;
        }

        let (raw_file, total_bytes, chunk_offset, want) = {
            let s = self.active_blob.as_ref().unwrap();
            let rem = s.total_bytes.saturating_sub(s.offset) as usize;
            (s.raw_file, s.total_bytes, s.offset, rem.min(BLOB_CHUNK_BYTES))
        };

        let mut data = vec![0u8; want];
        let mut filled = 0usize;
        let mut sd_err: Option<String> = None;

        if let Some(m) = &mut self.mounted {
            while filled < want {
                match m.mgr.read(raw_file, &mut data[filled..]) {
                    Ok(0) => break,
                    Ok(n) => filled += n,
                    Err(e) => {
                        sd_err = Some(format!("SD read error on '{blob_path}' @ {chunk_offset}: {e:?}"));
                        break;
                    }
                }
            }
        } else {
            sd_err = Some(String::from("SD/FAT32 volume unmounted during ReadBlob"));
        }

        if let Some(message) = sd_err {
            self.abort_active_blob();
            let _ = ctx.send(
                recipient,
                Message::StorageResponse(StorageEvent::BlobError {
                    path: blob_path,
                    message,
                }),
            );
            self.schedule_blob_pump_if_needed(ctx);
            return;
        }

        data.truncate(filled);
        let new_offset = chunk_offset.saturating_add(filled as u32);
        let is_last = new_offset >= total_bytes || filled == 0;

        if let Some(s) = self.active_blob.as_mut() {
            s.offset = new_offset;
        }
        if is_last {
            self.abort_active_blob();
        }

        let _ = ctx.send(
            recipient,
            Message::StorageResponse(StorageEvent::BlobChunk {
                path: blob_path,
                offset: chunk_offset,
                total_bytes,
                data,
                is_last,
            }),
        );

        // Yield back to the scheduler before reading the next SD chunk.
        self.schedule_blob_pump_if_needed(ctx);
    }
}

impl<B: HalBlockDevice> Actor for StorageActor<B> {
    fn name(&self) -> &'static str {
        STORAGE_ACTOR_NAME
    }

    fn handle(&mut self, msg: Message, ctx: &mut Context<'_>) {
        match msg {
            Message::StorageRequest { reply_to, cmd } => match cmd {
                StorageCmd::ReadBlob {
                    path,
                    reply_to: blob_recipient,
                } => {
                    self.pending_blobs.push_back(QueuedBlobRequest {
                        path,
                        reply_to: blob_recipient,
                    });
                    self.pump_one_blob_chunk(ctx);
                }
                other_cmd => {
                    let event = self.execute_cmd(other_cmd);
                    let _ = ctx.send(reply_to, Message::StorageResponse(event));
                }
            },

            Message::StoragePumpBlob => {
                self.pump_scheduled = false;
                self.pump_one_blob_chunk(ctx);
            }

            Message::Tick { .. } => {
                if (self.active_blob.is_some() || !self.pending_blobs.is_empty())
                    && !self.pump_scheduled
                {
                    self.pump_one_blob_chunk(ctx);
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

            Message::Bootstrap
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
            | Message::NetQueryStatus { .. }
            | Message::NetStatusResponse(_)
            | Message::NetSetEpoch { .. }
            | Message::NetSyncNtp { .. }
            | Message::NetIcmpPing { .. }
            | Message::NetCommandResponse { .. }
            | Message::HttpFetchRequest { .. }
            | Message::HttpFetchResponse { .. }
            | Message::StorageResponse(_)
            | Message::FirmwareQueryStatus { .. }
            | Message::FirmwareReload { .. }
            | Message::FirmwareStatusResponse(_)
            | _ => {}
        }
    }
}
