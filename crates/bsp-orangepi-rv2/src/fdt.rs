// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Minimal, bounds-checked Flattened Device Tree (`FDT` / `.dtb`) scanner for RISC-V S-mode boot.
//!
//! OpenSBI and U-Boot pass the physical address of the board's Flattened Device Tree in `a1`
//! (`dtb_ptr`). This module validates the big-endian `0xD00D_FEED` header once and scans the
//! bounded byte slice using 100% checked Rust indexing to discover:
//! - `/cpus` `timebase-frequency` (`24_000_000 Hz` on Orange Pi RV2 SpacemiT K1; `10_000_000 Hz` on QEMU `virt`).
//! - `16550A` / `SpacemiT K1` MMIO debug UART base address and `reg-shift`.
//! - U-Boot `simple-framebuffer` (`simplefb`) linear HDMI scanout aperture on Orange Pi RV2.
//! - QEMU `qemu,fw-cfg-mmio` (`0x1010_0000`) for `ramfb` graphical `KlastWM` scanout in `make run-riscv64`.
//! - `virtio,mmio` slots (`0x1000_1000..0x1000_8000`) for `virtio-blk` FAT32 `sd.img` storage.

use klastos_hal::PixelFormat;

const FDT_MAGIC: u32 = 0xD00D_FEED;
const FDT_BEGIN_NODE: u32 = 1;
const FDT_END_NODE: u32 = 2;
const FDT_PROP: u32 = 3;
const FDT_NOP: u32 = 4;
const FDT_END: u32 = 9;

/// Maximum DTB size accepted during early physical boot (`2 MiB`).
const MAX_DTB_BYTES: usize = 2 * 1024 * 1024;

/// Maximum `virtio,mmio` transport slots recorded from the Device Tree.
pub const MAX_VIRTIO_MMIO_SLOTS: usize = 16;

/// Discovered `16550A` / `SpacemiT K1` MMIO UART controller metadata.
#[derive(Debug, Clone, Copy)]
pub struct FdtUartDesc {
    /// Physical MMIO base address (e.g. `0xD401_7000` on SpacemiT K1 UART0, `0x1000_0000` on QEMU `virt`).
    pub base: usize,
    /// Log2 register spacing (`2` = 32-bit spaced registers on SpacemiT K1; `0` = byte-spaced on QEMU `virt`).
    pub reg_shift: u8,
}

/// Discovered U-Boot `simple-framebuffer` (`simplefb`) linear HDMI scanout surface.
#[derive(Debug, Clone, Copy)]
pub struct FdtSimpleFbDesc {
    /// Physical base address of U-Boot's reserved scanout aperture in DRAM.
    pub base: usize,
    /// Size of the scanout aperture in bytes.
    pub size_bytes: usize,
    /// Horizontal resolution in pixels.
    pub width: u32,
    /// Vertical resolution in pixels.
    pub height: u32,
    /// Bytes per scanline (pitch).
    pub stride_bytes: u32,
    /// Decoded pixel format.
    pub format: PixelFormat,
}

/// Summary of platform peripherals discovered from the OpenSBI / U-Boot Flattened Device Tree.
#[derive(Debug, Clone)]
pub struct PlatformFdtInfo {
    /// Whether `dtb_ptr` pointed to a valid `0xD00D_FEED` FDT blob.
    pub valid: bool,
    /// Fixed-size ASCII summary of the root `model` or `compatible` string.
    pub model_buf: [u8; 64],
    /// Valid UTF-8 length inside `model_buf`.
    pub model_len: usize,
    /// `rdtime` tick frequency in Hz (`24_000_000` on SpacemiT K1; `10_000_000` default on QEMU `virt`).
    pub timebase_hz: u64,
    /// Optional MMIO debug UART descriptor.
    pub uart: Option<FdtUartDesc>,
    /// Optional U-Boot `simple-framebuffer` HDMI descriptor.
    pub simplefb: Option<FdtSimpleFbDesc>,
    /// Optional QEMU `fw_cfg` MMIO base address (`0x1010_0000`) for `ramfb` configuration.
    pub fw_cfg_base: Option<usize>,
    /// Discovered `virtio,mmio` base addresses.
    pub virtio_mmio: [usize; MAX_VIRTIO_MMIO_SLOTS],
    /// Number of valid entries in `virtio_mmio`.
    pub virtio_count: usize,
}

impl Default for PlatformFdtInfo {
    fn default() -> Self {
        Self {
            valid: false,
            model_buf: [0u8; 64],
            model_len: 0,
            timebase_hz: 10_000_000,
            uart: None,
            simplefb: None,
            fw_cfg_base: None,
            virtio_mmio: [0; MAX_VIRTIO_MMIO_SLOTS],
            virtio_count: 0,
        }
    }
}

impl PlatformFdtInfo {
    /// Returns the discovered board `model` string (or `"RISC-V 64 S-Mode Board"` if absent).
    pub fn model_str(&self) -> &str {
        if self.model_len == 0 {
            return "RISC-V 64 S-Mode Board";
        }
        core::str::from_utf8(&self.model_buf[..self.model_len]).unwrap_or("RISC-V 64 S-Mode Board")
    }

    /// Returns `true` if the FDT `model` or `compatible` identifies an Orange Pi RV2 / SpacemiT K1 board.
    pub fn is_spacemit_k1(&self) -> bool {
        let m = self.model_str();
        contains_ignore_ascii_case(m.as_bytes(), b"orangepi")
            || contains_ignore_ascii_case(m.as_bytes(), b"spacemit")
            || contains_ignore_ascii_case(m.as_bytes(), b"rv2")
            || contains_ignore_ascii_case(m.as_bytes(), b"k1")
    }

    /// Validates `dtb_ptr` and extracts platform peripheral descriptors without heap allocation.
    pub fn parse(dtb_ptr: usize) -> Self {
        let mut info = Self::default();
        if dtb_ptr == 0 || (dtb_ptr & 0x3) != 0 {
            return info;
        }

        // SAFETY: OpenSBI / U-Boot passes `dtb_ptr` in `a1` pointing to identity-mapped physical RAM
        // (`satp == 0`). We validate the 4-byte magic and bounded `totalsize` before slicing.
        let (magic, total_size) = unsafe {
            let hdr_ptr = dtb_ptr as *const u32;
            (
                u32::from_be(core::ptr::read_unaligned(hdr_ptr)),
                u32::from_be(core::ptr::read_unaligned(hdr_ptr.add(1))) as usize,
            )
        };
        if magic != FDT_MAGIC || !(40..=MAX_DTB_BYTES).contains(&total_size) {
            return info;
        }

        // SAFETY: Validated `0xD00D_FEED` FDT header with `40 <= total_size <= 2 MiB` in physical RAM.
        let blob = unsafe { core::slice::from_raw_parts(dtb_ptr as *const u8, total_size) };
        let Some(off_dt_struct) = read_be32(blob, 8).map(|v| v as usize) else {
            return info;
        };
        let Some(off_dt_strings) = read_be32(blob, 12).map(|v| v as usize) else {
            return info;
        };
        let size_dt_struct = read_be32(blob, 36)
            .map(|v| v as usize)
            .unwrap_or_else(|| total_size.saturating_sub(off_dt_struct));

        if off_dt_struct >= blob.len() || off_dt_strings >= blob.len() {
            return info;
        }
        let struct_end = off_dt_struct.saturating_add(size_dt_struct).min(blob.len());
        info.valid = true;

        // Track nested `#address-cells` and `#size-cells` up to depth 12.
        const MAX_DEPTH: usize = 12;
        let mut addr_cells_stack = [2u32; MAX_DEPTH];
        let mut size_cells_stack = [2u32; MAX_DEPTH];
        let mut depth = 0usize;

        // Current node scratch fields (flushed on `FDT_END_NODE` or child `FDT_BEGIN_NODE`).
        let mut cur = NodeProps::default();
        let mut cur_parent_addr_cells = 2u32;
        let mut cur_parent_size_cells = 2u32;
        let mut in_cpus = false;
        let mut cpus_depth = 0usize;

        let mut cursor = off_dt_struct;
        while cursor + 4 <= struct_end {
            let Some(token) = read_be32(blob, cursor) else {
                break;
            };
            cursor += 4;

            match token {
                FDT_BEGIN_NODE => {
                    // Flush any accumulated properties on the parent node before descending.
                    cur.commit(&mut info, cur_parent_addr_cells, cur_parent_size_cells, depth == 1);

                    let name_start = cursor;
                    while cursor < struct_end && blob[cursor] != 0 {
                        cursor += 1;
                    }
                    let node_name = &blob[name_start..cursor];
                    cursor = align4(cursor + 1);

                    let parent_ac = if depth == 0 {
                        2
                    } else {
                        addr_cells_stack[(depth - 1).min(MAX_DEPTH - 1)]
                    };
                    let parent_sc = if depth == 0 {
                        2
                    } else {
                        size_cells_stack[(depth - 1).min(MAX_DEPTH - 1)]
                    };

                    depth += 1;
                    if depth < MAX_DEPTH {
                        // Default child `#address-cells = 2, #size-cells = 1` per Devicetree spec
                        // (overridden if the node explicitly defines `#address-cells` / `#size-cells`).
                        addr_cells_stack[depth - 1] = parent_ac;
                        size_cells_stack[depth - 1] = parent_sc;
                    }

                    if depth == 2 && node_name == b"cpus" {
                        in_cpus = true;
                        cpus_depth = depth;
                    }

                    cur = NodeProps::default();
                    cur_parent_addr_cells = parent_ac;
                    cur_parent_size_cells = parent_sc;
                }

                FDT_END_NODE => {
                    cur.commit(&mut info, cur_parent_addr_cells, cur_parent_size_cells, depth == 1);
                    cur = NodeProps::default();
                    if in_cpus && depth == cpus_depth {
                        in_cpus = false;
                    }
                    depth = depth.saturating_sub(1);
                }

                FDT_PROP => {
                    if cursor + 8 > struct_end {
                        break;
                    }
                    let prop_len = read_be32(blob, cursor).unwrap_or(0) as usize;
                    let name_off = read_be32(blob, cursor + 4).unwrap_or(0) as usize;
                    cursor += 8;
                    if cursor + prop_len > struct_end {
                        break;
                    }
                    let val = &blob[cursor..cursor + prop_len];
                    cursor = align4(cursor + prop_len);

                    let prop_name = read_cstr(blob, off_dt_strings.saturating_add(name_off));

                    if prop_name == b"#address-cells"
                        && let Some(v) = read_be32(val, 0)
                        && depth > 0
                        && depth <= MAX_DEPTH
                    {
                        addr_cells_stack[depth - 1] = v.clamp(1, 2);
                    } else if prop_name == b"#size-cells"
                        && let Some(v) = read_be32(val, 0)
                        && depth > 0
                        && depth <= MAX_DEPTH
                    {
                        size_cells_stack[depth - 1] = v.clamp(0, 2);
                    } else if in_cpus && prop_name == b"timebase-frequency" {
                        if val.len() >= 8 {
                            if let Some(hz) = read_be64(val, 0)
                                && hz > 0
                            {
                                info.timebase_hz = hz;
                            }
                        } else if let Some(hz) = read_be32(val, 0)
                            && hz > 0
                        {
                            info.timebase_hz = hz as u64;
                        }
                    } else {
                        cur.observe_prop(prop_name, val);
                    }
                }

                FDT_NOP => {}
                FDT_END => break,
                _ => break,
            }
        }

        info
    }
}

#[derive(Default)]
struct NodeProps<'a> {
    compatible: &'a [u8],
    model: &'a [u8],
    status: &'a [u8],
    reg: &'a [u8],
    reg_shift: Option<u8>,
    width: Option<u32>,
    height: Option<u32>,
    stride: Option<u32>,
    format: &'a [u8],
    flushed: bool,
}

impl<'a> NodeProps<'a> {
    fn observe_prop(&mut self, name: &[u8], val: &'a [u8]) {
        match name {
            b"compatible" => self.compatible = val,
            b"model" => self.model = val,
            b"status" => self.status = val,
            b"reg" => self.reg = val,
            b"reg-shift" => {
                if let Some(v) = read_be32(val, 0) {
                    self.reg_shift = Some((v & 0x7) as u8);
                }
            }
            b"width" => self.width = read_be32(val, 0),
            b"height" => self.height = read_be32(val, 0),
            b"stride" => self.stride = read_be32(val, 0),
            b"format" => self.format = val,
            _ => {}
        }
    }

    fn is_enabled(&self) -> bool {
        if self.status.is_empty() {
            return true;
        }
        let s = trim_nul(self.status);
        s == b"okay" || s == b"ok"
    }

    fn commit(
        &mut self,
        info: &mut PlatformFdtInfo,
        addr_cells: u32,
        size_cells: u32,
        is_root: bool,
    ) {
        if self.flushed {
            return;
        }
        self.flushed = true;

        if is_root && info.model_len == 0 {
            let src = if !self.model.is_empty() {
                trim_nul(self.model)
            } else {
                first_cstr(self.compatible)
            };
            if !src.is_empty() {
                let copy_len = src.len().min(info.model_buf.len());
                info.model_buf[..copy_len].copy_from_slice(&src[..copy_len]);
                info.model_len = copy_len;
            }
        }

        if !self.is_enabled() || self.compatible.is_empty() {
            return;
        }

        let Some((base, size)) = parse_reg_pair(self.reg, addr_cells, size_cells) else {
            return;
        };

        // 1. U-Boot `simple-framebuffer` (`simplefb` HDMI scanout)
        if compat_matches(self.compatible, b"simple-framebuffer")
            && let (Some(w), Some(h)) = (self.width, self.height)
            && w > 0
            && h > 0
        {
            let fmt_raw = trim_nul(self.format);
            let format = match fmt_raw {
                b"a8b8g8r8" | b"x8b8g8r8" => PixelFormat::Xbgr8888,
                b"r5g6b5" => PixelFormat::Rgb565,
                b"r8g8b8" => PixelFormat::Bgr888,
                _ => PixelFormat::Xrgb8888,
            };
            let stride = self
                .stride
                .unwrap_or(w.saturating_mul(format.bytes_per_pixel() as u32));
            let min_bytes = (stride as usize).saturating_mul(h as usize);
            if base != 0 && (size == 0 || size >= min_bytes) {
                info.simplefb = Some(FdtSimpleFbDesc {
                    base,
                    size_bytes: size.max(min_bytes),
                    width: w,
                    height: h,
                    stride_bytes: stride,
                    format,
                });
            }
        }

        // 2. QEMU `fw_cfg` MMIO (`ramfb` scanout configuration)
        if compat_matches(self.compatible, b"qemu,fw-cfg-mmio") && base != 0 {
            info.fw_cfg_base = Some(base);
        }

        // 3. `virtio,mmio` transports (`virtio-blk`)
        if compat_matches(self.compatible, b"virtio,mmio")
            && base != 0
            && info.virtio_count < MAX_VIRTIO_MMIO_SLOTS
        {
            info.virtio_mmio[info.virtio_count] = base;
            info.virtio_count += 1;
        }

        // 4. `16550A` / `SpacemiT K1` MMIO Debug UART (record the first enabled UART node)
        if info.uart.is_none()
            && base != 0
            && (compat_matches(self.compatible, b"ns16550")
                || compat_matches(self.compatible, b"snps,dw-apb-uart")
                || compat_matches(self.compatible, b"spacemit,k1-uart")
                || compat_matches(self.compatible, b"mrvl,pxa-uart"))
        {
            let default_shift = if compat_matches(self.compatible, b"spacemit")
                || compat_matches(self.compatible, b"pxa-uart")
                || compat_matches(self.compatible, b"dw-apb-uart")
            {
                2
            } else {
                0
            };
            info.uart = Some(FdtUartDesc {
                base,
                reg_shift: self.reg_shift.unwrap_or(default_shift),
            });
        }
    }
}

#[inline]
const fn align4(x: usize) -> usize {
    (x + 3) & !3
}

#[inline]
fn read_be32(slice: &[u8], offset: usize) -> Option<u32> {
    let bytes: [u8; 4] = slice.get(offset..offset + 4)?.try_into().ok()?;
    Some(u32::from_be_bytes(bytes))
}

#[inline]
fn read_be64(slice: &[u8], offset: usize) -> Option<u64> {
    let bytes: [u8; 8] = slice.get(offset..offset + 8)?.try_into().ok()?;
    Some(u64::from_be_bytes(bytes))
}

fn read_cstr(blob: &[u8], start: usize) -> &[u8] {
    if start >= blob.len() {
        return &[];
    }
    let tail = &blob[start..];
    let len = tail.iter().position(|&b| b == 0).unwrap_or(tail.len());
    &tail[..len]
}

fn trim_nul(bytes: &[u8]) -> &[u8] {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    &bytes[..end]
}

fn first_cstr(stringlist: &[u8]) -> &[u8] {
    trim_nul(stringlist)
}

fn compat_matches(stringlist: &[u8], needle: &[u8]) -> bool {
    for entry in stringlist.split(|&b| b == 0) {
        if !entry.is_empty() && contains_ignore_ascii_case(entry, needle) {
            return true;
        }
    }
    false
}

fn contains_ignore_ascii_case(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() || haystack.len() < needle.len() {
        return false;
    }
    haystack
        .windows(needle.len())
        .any(|w| w.eq_ignore_ascii_case(needle))
}

fn parse_reg_pair(reg: &[u8], addr_cells: u32, size_cells: u32) -> Option<(usize, usize)> {
    let ac_bytes = (addr_cells as usize) * 4;
    let sc_bytes = (size_cells as usize) * 4;
    if reg.len() < ac_bytes + sc_bytes {
        return None;
    }
    let addr = match addr_cells {
        1 => read_be32(reg, 0)? as u64,
        2 => read_be64(reg, 0)?,
        _ => return None,
    };
    let size = match size_cells {
        0 => 0u64,
        1 => read_be32(reg, ac_bytes)? as u64,
        2 => read_be64(reg, ac_bytes)?,
        _ => 0u64,
    };
    Some((addr as usize, size as usize))
}
