// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! RISC-V 64 / Orange Pi RV2 (`SpacemiT K1`) & QEMU `virt` Hardware Abstraction Layer drivers:
//! - [`RiscvConsoleUart`]: non-blocking `16550A` / `SpacemiT K1` MMIO UART with OpenSBI `DBCN`/legacy fallback.
//! - [`RiscvTimer`]: monotonic `rdtime` clock source (`24 MHz` on SpacemiT K1, `10 MHz` on QEMU `virt`).
//! - [`RiscvLinearFramebuffer`]: U-Boot `simple-framebuffer` (`simplefb`) HDMI scanout on Orange Pi RV2
//!   plus QEMU `fw_cfg` `etc/ramfb` (`1024×768` `XRGB8888`) graphical scanout for `make run-riscv64`.
//! - [`VirtioMmioBlk`]: `VirtIO-MMIO` (`v1` Legacy & `v2` Modern) block storage driver mounting FAT32 `sd.img`.
//! - [`RiscvJitterRng`]: hardware `rdcycle` / `rdtime` timing-jitter CSPRNG (`RngSource`).
//! - [`OrangePiRv2Gpio`] & [`NullSlipUart`]: 26-pin `3.3V` header GPIO model and idle SLIP transport.

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicU8, AtomicUsize, Ordering};

use klastos_arch_riscv64::{cpu, sbi};
use klastos_hal::{
    BlockDevice, ClockSource, CryptoRng, DEFAULT_BLOCK_SIZE, DhtModel, DhtReading,
    FramebufferDevice, FramebufferInfo, GpioDevice, HalError, PinLevel, PinMode, PixelFormat,
    RngCore, RngSource, UartDevice, UltrasonicReading, WouldBlock,
};

use crate::fdt::{FdtSimpleFbDesc, FdtUartDesc};

// ============================================================================
// 1. Hybrid 16550A / SpacemiT K1 MMIO + OpenSBI Console UART
// ============================================================================

static ACTIVE_UART_BASE: AtomicUsize = AtomicUsize::new(0);
static ACTIVE_UART_SHIFT: AtomicU8 = AtomicU8::new(0);

/// Non-blocking `16550A` / `SpacemiT K1` MMIO UART with automatic OpenSBI console fallback.
///
/// On **Orange Pi RV2**, OpenSBI and U-Boot initialize UART0 (`0xD401_7000`, `reg-shift = 2`)
/// at `115200 8N1` on the dedicated 3-pin `3.3V` Debug UART header (`GND`, `RX`, `TX`).
/// On **QEMU `riscv64 -machine virt`**, `ns16550a` lives at `0x1000_0000` (`reg-shift = 0`).
/// Direct MMIO `LSR` polling gives zero-`ecall` non-blocking RX/TX, while `sbi::console_putchar`
/// and `sbi::console_getchar` remain available whenever no MMIO UART node is present in the FDT.
pub struct RiscvConsoleUart {
    base: usize,
    reg_shift: u8,
}

impl RiscvConsoleUart {
    /// Creates a console UART bound to an optional FDT-discovered `16550A` MMIO aperture.
    pub fn from_fdt(desc: Option<FdtUartDesc>) -> Self {
        if let Some(d) = desc {
            ACTIVE_UART_BASE.store(d.base, Ordering::Release);
            ACTIVE_UART_SHIFT.store(d.reg_shift, Ordering::Release);
            Self {
                base: d.base,
                reg_shift: d.reg_shift,
            }
        } else {
            Self {
                base: 0,
                reg_shift: 0,
            }
        }
    }

    /// Reconstructs an emergency console handle for trap / panic reporting.
    pub fn emergency() -> Self {
        Self {
            base: ACTIVE_UART_BASE.load(Ordering::Acquire),
            reg_shift: ACTIVE_UART_SHIFT.load(Ordering::Acquire),
        }
    }

    #[inline]
    fn read_reg(&self, idx: usize) -> u8 {
        let addr = self.base + (idx << (self.reg_shift as usize));
        if self.reg_shift >= 2 {
            // SAFETY: 32-bit spaced MMIO register aperture discovered from validated FDT.
            unsafe { (core::ptr::read_volatile(addr as *const u32) & 0xFF) as u8 }
        } else {
            // SAFETY: Byte-spaced 16550A MMIO register aperture discovered from validated FDT.
            unsafe { core::ptr::read_volatile(addr as *const u8) }
        }
    }

    #[inline]
    fn write_reg(&self, idx: usize, val: u8) {
        let addr = self.base + (idx << (self.reg_shift as usize));
        if self.reg_shift >= 2 {
            // SAFETY: 32-bit spaced MMIO UART THR/FCR write.
            unsafe { core::ptr::write_volatile(addr as *mut u32, val as u32) }
        } else {
            // SAFETY: Byte-spaced 16550A MMIO UART THR/FCR write.
            unsafe { core::ptr::write_volatile(addr as *mut u8, val) }
        }
    }
}

impl UartDevice for RiscvConsoleUart {
    fn init(&mut self) -> Result<(), HalError> {
        // Note: OpenSBI and U-Boot have already configured pinmux, `115200 8N1` divisors,
        // and SpacemiT K1's `IER.UUE` (`0x40`, UART Unit Enable). Preserving their active
        // divisor & FIFO setup avoids any serial line glitch on the 3-pin USB-TTL header.
        Ok(())
    }

    fn try_read_byte(&mut self) -> Option<u8> {
        if self.base != 0 {
            // 16550A LSR (reg 5) bit 0 = Data Ready (DR)
            if (self.read_reg(5) & 0x01) != 0 {
                return Some(self.read_reg(0));
            }
            return None;
        }
        sbi::console_getchar()
    }

    fn try_write_byte(&mut self, byte: u8) -> Result<(), WouldBlock> {
        if self.base != 0 {
            // 16550A LSR (reg 5) bit 5 = Transmitter Holding Register Empty (THRE)
            if (self.read_reg(5) & 0x20) == 0 {
                return Err(WouldBlock);
            }
            self.write_reg(0, byte);
            return Ok(());
        }
        sbi::console_putchar(byte);
        Ok(())
    }

    fn flush(&mut self) {
        if self.base != 0 {
            // Wait boundedly for LSR bit 6 (`TEMT`, Transmitter Empty)
            for _ in 0..100_000 {
                if (self.read_reg(5) & 0x40) != 0 {
                    break;
                }
                core::hint::spin_loop();
            }
        }
    }
}

/// Idle transport stub satisfying `SlipNetDevice` when UART0 is dedicated to the debug console.
#[derive(Default)]
pub struct NullSlipUart;

impl UartDevice for NullSlipUart {
    fn init(&mut self) -> Result<(), HalError> {
        Ok(())
    }

    fn try_read_byte(&mut self) -> Option<u8> {
        None
    }

    fn try_write_byte(&mut self, _byte: u8) -> Result<(), WouldBlock> {
        Ok(())
    }

    fn flush(&mut self) {}
}

// ============================================================================
// 2. Monotonic `rdtime` Hardware Clock Source
// ============================================================================

/// Monotonic RISC-V `rdtime` clock source (`24 MHz` on Orange Pi RV2, `10 MHz` on QEMU `virt`).
#[derive(Debug, Clone, Copy)]
pub struct RiscvTimer {
    freq_hz: u64,
}

impl RiscvTimer {
    /// Constructs a [`RiscvTimer`] calibrated to `freq_hz` from the FDT `/cpus` `timebase-frequency`.
    pub const fn new(freq_hz: u64) -> Self {
        let hz = if freq_hz == 0 { 10_000_000 } else { freq_hz };
        Self { freq_hz: hz }
    }
}

impl ClockSource for RiscvTimer {
    #[inline]
    fn frequency_hz(&self) -> u64 {
        self.freq_hz
    }

    #[inline]
    fn now_ticks(&self) -> u64 {
        cpu::rdtime()
    }
}

// ============================================================================
// 3. Linear Framebuffer: U-Boot `simplefb` (Orange Pi RV2 HDMI) + QEMU `ramfb`
// ============================================================================

const RAMFB_WIDTH: u32 = 1024;
const RAMFB_HEIGHT: u32 = 768;
const DRM_FORMAT_XRGB8888: u32 = 0x3432_5258; // 'X','R','2','4' little-endian fourcc

const FW_CFG_SIGNATURE: u16 = 0x0000;
const FW_CFG_FILE_DIR: u16 = 0x0019;
const FW_CFG_DMA_CTL_ERROR: u32 = 0x01;
const FW_CFG_DMA_CTL_READ: u32 = 0x02;
const FW_CFG_DMA_CTL_SELECT: u32 = 0x08;
const FW_CFG_DMA_CTL_WRITE: u32 = 0x10;

#[repr(C)]
struct FwCfgDmaAccess {
    control: u32,
    length: u32,
    address: u64,
}

#[repr(C, packed)]
struct RamFbCfg {
    addr: u64,
    fourcc: u32,
    flags: u32,
    width: u32,
    height: u32,
    stride: u32,
}

#[repr(C)]
struct FwCfgFileEntry {
    size_be: u32,
    select_be: u16,
    reserved: u16,
    name: [u8; 56],
}

/// Linear scanout framebuffer supporting **U-Boot `simple-framebuffer` (`simplefb`)** on physical
/// **Orange Pi RV2 HDMI** and **QEMU `fw_cfg` `etc/ramfb`** (`1024×768` `XRGB8888`) under `make run-riscv64`.
///
/// Maintains a cached `u32`-aligned software backbuffer in kernel heap RAM so `KlastWM` renders
/// tear-free at full L1/L2 cache bandwidth and commits completed frames on [`Self::present`].
pub struct RiscvLinearFramebuffer {
    simplefb_desc: Option<FdtSimpleFbDesc>,
    fw_cfg_base: Option<usize>,
    info: FramebufferInfo,
    scanout_ptr: *mut u8,
    scanout_bytes: usize,
    /// Keeps heap-allocated `ramfb` scanout memory alive across the OS lifetime.
    _owned_scanout: Option<Vec<u32>>,
    /// Tear-free software backbuffer (`u32`-aligned).
    backbuffer_u32: Vec<u32>,
    backend_name: &'static str,
}

impl RiscvLinearFramebuffer {
    /// Creates an uninitialized framebuffer candidate from FDT `simplefb` and `fw_cfg` descriptors.
    pub const fn new(simplefb_desc: Option<FdtSimpleFbDesc>, fw_cfg_base: Option<usize>) -> Self {
        Self {
            simplefb_desc,
            fw_cfg_base,
            info: FramebufferInfo {
                width: 0,
                height: 0,
                virtual_height: 0,
                stride_bytes: 0,
                format: PixelFormat::Xrgb8888,
                double_buffered: false,
            },
            scanout_ptr: core::ptr::null_mut(),
            scanout_bytes: 0,
            _owned_scanout: None,
            backbuffer_u32: Vec::new(),
            backend_name: "uninitialized",
        }
    }

    /// Human-readable scanout backend name (`"U-Boot simplefb HDMI"` or `"QEMU fw_cfg ramfb"`).
    pub const fn backend_name(&self) -> &'static str {
        self.backend_name
    }

    fn try_init_ramfb(&mut self, fw_base: usize) -> Result<FramebufferInfo, HalError> {
        // 1. Verify `fw_cfg` MMIO signature ("QEMU").
        let mut sig = [0u8; 4];
        fw_cfg_dma_transfer(
            fw_base,
            (FW_CFG_SIGNATURE as u32) << 16 | FW_CFG_DMA_CTL_SELECT | FW_CFG_DMA_CTL_READ,
            sig.as_mut_ptr(),
            4,
        )?;
        if &sig != b"QEMU" {
            return Err(HalError::Unsupported);
        }

        // 2. Read `FW_CFG_FILE_DIR` (`0x0019`) count and search for `"etc/ramfb"`.
        let mut count_be = 0u32;
        fw_cfg_dma_transfer(
            fw_base,
            (FW_CFG_FILE_DIR as u32) << 16 | FW_CFG_DMA_CTL_SELECT | FW_CFG_DMA_CTL_READ,
            (&raw mut count_be) as *mut u8,
            4,
        )?;
        let file_count = u32::from_be(count_be).min(128);
        let mut ramfb_select: Option<u16> = None;

        for _ in 0..file_count {
            let mut entry = FwCfgFileEntry {
                size_be: 0,
                select_be: 0,
                reserved: 0,
                name: [0u8; 56],
            };
            fw_cfg_dma_transfer(
                fw_base,
                FW_CFG_DMA_CTL_READ,
                (&raw mut entry) as *mut u8,
                core::mem::size_of::<FwCfgFileEntry>() as u32,
            )?;
            let nul_pos = entry
                .name
                .iter()
                .position(|&b| b == 0)
                .unwrap_or(entry.name.len());
            if &entry.name[..nul_pos] == b"etc/ramfb" {
                ramfb_select = Some(u16::from_be(entry.select_be));
                break;
            }
        }

        let Some(selector) = ramfb_select else {
            return Err(HalError::Unsupported);
        };

        // 3. Allocate 1024x768 XRGB8888 scanout buffer + shadow backbuffer in physical RAM.
        let pixels = (RAMFB_WIDTH as usize) * (RAMFB_HEIGHT as usize);
        let stride_bytes = RAMFB_WIDTH * 4;
        let mut scanout = vec![0u32; pixels];
        let backbuf = vec![0u32; pixels];
        let scanout_phys = scanout.as_mut_ptr() as u64;

        let cfg = RamFbCfg {
            addr: scanout_phys.to_be(),
            fourcc: DRM_FORMAT_XRGB8888.to_be(),
            flags: 0,
            width: RAMFB_WIDTH.to_be(),
            height: RAMFB_HEIGHT.to_be(),
            stride: stride_bytes.to_be(),
        };
        fw_cfg_dma_transfer(
            fw_base,
            (selector as u32) << 16 | FW_CFG_DMA_CTL_SELECT | FW_CFG_DMA_CTL_WRITE,
            (&raw const cfg) as *mut u8,
            core::mem::size_of::<RamFbCfg>() as u32,
        )?;

        self.scanout_ptr = scanout.as_mut_ptr() as *mut u8;
        self.scanout_bytes = pixels * 4;
        self._owned_scanout = Some(scanout);
        self.backbuffer_u32 = backbuf;
        self.backend_name = "QEMU fw_cfg ramfb";
        self.info = FramebufferInfo {
            width: RAMFB_WIDTH,
            height: RAMFB_HEIGHT,
            virtual_height: RAMFB_HEIGHT * 2,
            stride_bytes,
            format: PixelFormat::Xrgb8888,
            double_buffered: true,
        };
        Ok(self.info)
    }
}

fn fw_cfg_dma_transfer(
    fw_base: usize,
    control: u32,
    buf_ptr: *mut u8,
    len: u32,
) -> Result<(), HalError> {
    let mut dma = FwCfgDmaAccess {
        control: control.to_be(),
        length: len.to_be(),
        address: (buf_ptr as usize as u64).to_be(),
    };
    cpu::fence_iorw();
    let dma_phys = (&raw mut dma) as usize as u64;
    // QEMU `fw_cfg` MMIO DMA register lives at `fw_base + 0x10` (two big-endian 32-bit halves).
    // SAFETY: `fw_base` was discovered from the validated `"qemu,fw-cfg-mmio"` FDT node.
    unsafe {
        let dma_hi_reg = (fw_base + 0x10) as *mut u32;
        let dma_lo_reg = (fw_base + 0x14) as *mut u32;
        core::ptr::write_volatile(dma_hi_reg, ((dma_phys >> 32) as u32).to_be());
        cpu::fence_iorw();
        core::ptr::write_volatile(dma_lo_reg, (dma_phys as u32).to_be());
    }

    for _ in 0..1_000_000 {
        cpu::fence_iorw();
        // SAFETY: Reading our stack-local `dma.control` updated by QEMU DMA engine.
        let ctl = u32::from_be(unsafe { core::ptr::read_volatile(&raw const dma.control) });
        if (ctl & FW_CFG_DMA_CTL_ERROR) != 0 {
            return Err(HalError::IoFault);
        }
        if ctl == 0 {
            return Ok(());
        }
        core::hint::spin_loop();
    }
    Err(HalError::Timeout)
}

impl FramebufferDevice for RiscvLinearFramebuffer {
    fn init(&mut self) -> Result<FramebufferInfo, HalError> {
        // Priority 1: Physical Orange Pi RV2 HDMI scanout initialized by U-Boot (`simple-framebuffer`).
        if let Some(desc) = self.simplefb_desc {
            let total_bytes = (desc.stride_bytes as usize).saturating_mul(desc.height as usize);
            if total_bytes > 0
                && total_bytes <= desc.size_bytes
                && total_bytes <= 16 * 1024 * 1024
            {
                let words = total_bytes.div_ceil(4);
                self.backbuffer_u32 = vec![0u32; words];
                self.scanout_ptr = desc.base as *mut u8;
                self.scanout_bytes = total_bytes;
                self.backend_name = "U-Boot simplefb HDMI";
                self.info = FramebufferInfo {
                    width: desc.width,
                    height: desc.height,
                    virtual_height: desc.height * 2,
                    stride_bytes: desc.stride_bytes,
                    format: desc.format,
                    double_buffered: true,
                };
                return Ok(self.info);
            }
        }

        // Priority 2: QEMU `riscv64 -machine virt -device ramfb` (`fw_cfg` @ `0x1010_0000`).
        if let Some(fw_base) = self.fw_cfg_base {
            return self.try_init_ramfb(fw_base);
        }

        Err(HalError::Unsupported)
    }

    #[inline]
    fn info(&self) -> FramebufferInfo {
        self.info
    }

    #[inline]
    fn buffer_mut(&mut self) -> &mut [u8] {
        let byte_len = self.scanout_bytes.min(self.backbuffer_u32.len() * 4);
        // SAFETY: Reinterpreting `Vec<u32>` as `&mut [u8]` over `byte_len <= len * 4` valid bytes.
        unsafe { core::slice::from_raw_parts_mut(self.backbuffer_u32.as_mut_ptr() as *mut u8, byte_len) }
    }

    #[inline]
    fn pixels_u32_mut(&mut self) -> Option<&mut [u32]> {
        let expected_stride = self.info.width.saturating_mul(4);
        if matches!(self.info.format, PixelFormat::Xrgb8888 | PixelFormat::Xbgr8888)
            && self.info.stride_bytes == expected_stride
        {
            let px_count = (self.info.width as usize) * (self.info.height as usize);
            if self.backbuffer_u32.len() >= px_count {
                return Some(&mut self.backbuffer_u32[..px_count]);
            }
        }
        None
    }

    fn present(&mut self) -> Result<(), HalError> {
        if self.scanout_ptr.is_null() || self.scanout_bytes == 0 {
            return Err(HalError::Unsupported);
        }
        let src_ptr = self.backbuffer_u32.as_ptr() as *const u8;
        // SAFETY: `self.scanout_ptr` points to the validated `simplefb` or `ramfb` scanout buffer of
        // `self.scanout_bytes` bytes, disjoint from `self.backbuffer_u32`.
        unsafe {
            core::ptr::copy_nonoverlapping(src_ptr, self.scanout_ptr, self.scanout_bytes);
        }
        cpu::fence_iorw();
        Ok(())
    }
}

// ============================================================================
// 4. VirtIO-MMIO (`v1` Legacy & `v2` Modern) Block Driver (`sd.img` FAT32)
// ============================================================================

const VIRTIO_MMIO_MAGIC: u32 = 0x7472_6976; // "virt"
const VIRTIO_DEV_ID_BLK: u32 = 2;

const VIRTIO_STATUS_ACKNOWLEDGE: u32 = 1;
const VIRTIO_STATUS_DRIVER: u32 = 2;
const VIRTIO_STATUS_DRIVER_OK: u32 = 4;
const VIRTIO_STATUS_FEATURES_OK: u32 = 8;

const VIRTQ_DESC_F_NEXT: u16 = 1;
const VIRTQ_DESC_F_WRITE: u16 = 2;

const VIRTIO_BLK_T_IN: u32 = 0;
const VIRTIO_BLK_T_OUT: u32 = 1;

const QUEUE_SIZE: usize = 16;

#[repr(C, align(16))]
#[derive(Clone, Copy, Default)]
struct VirtqDesc {
    addr: u64,
    len: u32,
    flags: u16,
    next: u16,
}

#[repr(C, align(2))]
struct VirtqAvail {
    flags: u16,
    idx: u16,
    ring: [u16; QUEUE_SIZE],
    used_event: u16,
}

#[repr(C, align(4))]
#[derive(Clone, Copy, Default)]
struct VirtqUsedElem {
    id: u32,
    len: u32,
}

#[repr(C, align(4))]
struct VirtqUsed {
    flags: u16,
    idx: u16,
    ring: [VirtqUsedElem; QUEUE_SIZE],
    avail_event: u16,
}

/// Two-page (`8192 B`, `4096 B`-aligned) Virtqueue memory layout satisfying **both**
/// Legacy VirtIO-MMIO v1 (`QueueAlign = 4096`, `Used` at `+4096`) and Modern VirtIO-MMIO v2!
#[repr(C, align(4096))]
struct AlignedVirtqueue {
    descs: [VirtqDesc; QUEUE_SIZE], // 256 B @ offset 0
    avail: VirtqAvail,              //  38 B @ offset 256
    _pad0: [u8; 4096 - 256 - core::mem::size_of::<VirtqAvail>()],
    used: VirtqUsed,                // 134 B @ offset 4096
}

#[repr(C)]
struct VirtioBlkReqHeader {
    req_type: u32,
    reserved: u32,
    sector: u64,
}

/// `VirtIO-MMIO` block storage driver (`virtio-blk-device`, `DeviceID == 2`) supporting both
/// Legacy (`Version == 1`) and Modern (`Version == 2`) transports.
pub struct VirtioMmioBlk {
    candidates: Vec<usize>,
    base: usize,
    version: u32,
    capacity_blocks: u64,
    queue: Option<Box<AlignedVirtqueue>>,
    last_used_idx: u16,
}

impl VirtioMmioBlk {
    /// Creates an uninitialized block driver ready to probe the FDT `virtio,mmio` addresses.
    pub fn from_candidates(slots: &[usize]) -> Self {
        Self {
            candidates: slots.to_vec(),
            base: 0,
            version: 0,
            capacity_blocks: 0,
            queue: None,
            last_used_idx: 0,
        }
    }

    #[inline]
    fn read32(&self, offset: usize) -> u32 {
        // SAFETY: `self.base` is a validated `virtio,mmio` aperture from the board FDT.
        unsafe { core::ptr::read_volatile((self.base + offset) as *const u32) }
    }

    #[inline]
    fn write32(&self, offset: usize, val: u32) {
        // SAFETY: `self.base` is a validated `virtio,mmio` aperture from the board FDT.
        unsafe { core::ptr::write_volatile((self.base + offset) as *mut u32, val) }
    }

    fn transfer_sector(&mut self, lba: u64, data_ptr: *mut u8, is_write: bool) -> Result<(), HalError> {
        let base = self.base;
        let capacity_blocks = self.capacity_blocks;
        let Some(vq) = self.queue.as_mut() else {
            return Err(HalError::Unsupported);
        };
        if lba >= capacity_blocks {
            return Err(HalError::InvalidConfig);
        }

        let req_hdr = VirtioBlkReqHeader {
            req_type: if is_write {
                VIRTIO_BLK_T_OUT
            } else {
                VIRTIO_BLK_T_IN
            },
            reserved: 0,
            sector: lba,
        };
        let mut status_byte: u8 = 0xFF;

        vq.descs[0] = VirtqDesc {
            addr: (&raw const req_hdr) as usize as u64,
            len: core::mem::size_of::<VirtioBlkReqHeader>() as u32,
            flags: VIRTQ_DESC_F_NEXT,
            next: 1,
        };
        vq.descs[1] = VirtqDesc {
            addr: data_ptr as usize as u64,
            len: DEFAULT_BLOCK_SIZE as u32,
            flags: if is_write {
                VIRTQ_DESC_F_NEXT
            } else {
                VIRTQ_DESC_F_WRITE | VIRTQ_DESC_F_NEXT
            },
            next: 2,
        };
        vq.descs[2] = VirtqDesc {
            addr: (&raw mut status_byte) as usize as u64,
            len: 1,
            flags: VIRTQ_DESC_F_WRITE,
            next: 0,
        };

        let avail_slot = (vq.avail.idx as usize) % QUEUE_SIZE;
        vq.avail.ring[avail_slot] = 0;
        cpu::fence_iorw();
        vq.avail.idx = vq.avail.idx.wrapping_add(1);
        cpu::fence_iorw();

        // Notify queue 0 (`QueueNotify` @ `0x050`).
        // SAFETY: `base` is a validated `virtio,mmio` aperture from the board FDT.
        unsafe {
            core::ptr::write_volatile((base + 0x050) as *mut u32, 0);
        }

        for _ in 0..2_000_000 {
            cpu::fence_iorw();
            // SAFETY: Reading volatile `used.idx` updated by the VirtIO device DMA.
            let used_idx = unsafe { core::ptr::read_volatile(&raw const vq.used.idx) };
            if used_idx != self.last_used_idx {
                self.last_used_idx = used_idx;
                cpu::fence_iorw();
                // Acknowledge any raised interrupt status (`InterruptStatus` 0x060 -> `InterruptACK` 0x064).
                // SAFETY: `base` is a validated `virtio,mmio` aperture.
                unsafe {
                    let isr = core::ptr::read_volatile((base + 0x060) as *const u32);
                    if isr != 0 {
                        core::ptr::write_volatile((base + 0x064) as *mut u32, isr);
                    }
                }
                let final_status = unsafe { core::ptr::read_volatile(&raw const status_byte) };
                return if final_status == 0 {
                    Ok(())
                } else {
                    Err(HalError::IoFault)
                };
            }
            core::hint::spin_loop();
        }
        Err(HalError::Timeout)
    }
}

impl BlockDevice for VirtioMmioBlk {
    fn init(&mut self) -> Result<(), HalError> {
        let mut found = None;
        for &cand in &self.candidates {
            if cand == 0 {
                continue;
            }
            // SAFETY: Probing FDT-enumerated `virtio,mmio` magic/version/device-id registers.
            let (magic, ver, dev_id) = unsafe {
                (
                    core::ptr::read_volatile(cand as *const u32),
                    core::ptr::read_volatile((cand + 0x004) as *const u32),
                    core::ptr::read_volatile((cand + 0x008) as *const u32),
                )
            };
            if magic == VIRTIO_MMIO_MAGIC && (ver == 1 || ver == 2) && dev_id == VIRTIO_DEV_ID_BLK {
                found = Some((cand, ver));
                break;
            }
        }

        let Some((base, ver)) = found else {
            return Err(HalError::Unsupported);
        };
        self.base = base;
        self.version = ver;

        // 1. Reset device (`Status = 0`), then set `ACKNOWLEDGE | DRIVER`.
        self.write32(0x070, 0);
        cpu::fence_iorw();
        let mut status = VIRTIO_STATUS_ACKNOWLEDGE | VIRTIO_STATUS_DRIVER;
        self.write32(0x070, status);

        // 2. Feature negotiation (accept basic 512-byte sector mode; set `VIRTIO_F_VERSION_1` on v2).
        self.write32(0x014, 0);
        let _dev_feat_lo = self.read32(0x010);
        self.write32(0x024, 0);
        self.write32(0x020, 0);

        if ver == 2 {
            self.write32(0x014, 1);
            let dev_feat_hi = self.read32(0x010);
            self.write32(0x024, 1);
            self.write32(0x020, dev_feat_hi & 0x1); // VIRTIO_F_VERSION_1 (bit 32)
            status |= VIRTIO_STATUS_FEATURES_OK;
            self.write32(0x070, status);
            cpu::fence_iorw();
            if (self.read32(0x070) & VIRTIO_STATUS_FEATURES_OK) == 0 {
                return Err(HalError::IoFault);
            }
        } else {
            // Legacy v1 requires `GuestPageSize` (`0x028`) = 4096.
            self.write32(0x028, 4096);
        }

        // 3. Configure Virtqueue 0.
        self.write32(0x030, 0);
        let qmax = self.read32(0x034);
        if qmax < (QUEUE_SIZE as u32) {
            return Err(HalError::IoFault);
        }

        let vq = Box::new(AlignedVirtqueue {
            descs: [VirtqDesc::default(); QUEUE_SIZE],
            avail: VirtqAvail {
                flags: 0,
                idx: 0,
                ring: [0u16; QUEUE_SIZE],
                used_event: 0,
            },
            _pad0: [0u8; 4096 - 256 - core::mem::size_of::<VirtqAvail>()],
            used: VirtqUsed {
                flags: 0,
                idx: 0,
                ring: [VirtqUsedElem::default(); QUEUE_SIZE],
                avail_event: 0,
            },
        });

        self.write32(0x038, QUEUE_SIZE as u32);
        if ver == 1 {
            let pfn = ((&*vq as *const AlignedVirtqueue as usize) / 4096) as u32;
            self.write32(0x03C, 4096); // QueueAlign
            self.write32(0x040, pfn);  // QueuePFN
        } else {
            let desc_pa = (&raw const vq.descs) as usize as u64;
            let avail_pa = (&raw const vq.avail) as usize as u64;
            let used_pa = (&raw const vq.used) as usize as u64;
            self.write32(0x080, desc_pa as u32);
            self.write32(0x084, (desc_pa >> 32) as u32);
            self.write32(0x090, avail_pa as u32);
            self.write32(0x094, (avail_pa >> 32) as u32);
            self.write32(0x0A0, used_pa as u32);
            self.write32(0x0A4, (used_pa >> 32) as u32);
            self.write32(0x044, 1); // QueueReady
        }

        // 4. Read 64-bit sector capacity from config space (`0x100`..`0x108`) and set `DRIVER_OK`.
        let cap_lo = self.read32(0x100) as u64;
        let cap_hi = self.read32(0x104) as u64;
        self.capacity_blocks = (cap_hi << 32) | cap_lo;
        self.last_used_idx = 0;
        self.queue = Some(vq);

        status |= VIRTIO_STATUS_DRIVER_OK;
        self.write32(0x070, status);
        cpu::fence_iorw();
        Ok(())
    }

    fn block_count(&self) -> u64 {
        self.capacity_blocks
    }

    fn read_blocks(&mut self, start_lba: u64, buf: &mut [u8]) -> Result<(), HalError> {
        if buf.is_empty() || !buf.len().is_multiple_of(DEFAULT_BLOCK_SIZE) {
            return Err(HalError::InvalidConfig);
        }
        for (i, chunk) in buf.chunks_exact_mut(DEFAULT_BLOCK_SIZE).enumerate() {
            self.transfer_sector(start_lba + (i as u64), chunk.as_mut_ptr(), false)?;
        }
        Ok(())
    }

    fn write_blocks(&mut self, start_lba: u64, buf: &[u8]) -> Result<(), HalError> {
        if buf.is_empty() || !buf.len().is_multiple_of(DEFAULT_BLOCK_SIZE) {
            return Err(HalError::InvalidConfig);
        }
        for (i, chunk) in buf.chunks_exact(DEFAULT_BLOCK_SIZE).enumerate() {
            self.transfer_sector(start_lba + (i as u64), chunk.as_ptr() as *mut u8, true)?;
        }
        Ok(())
    }

    fn sync(&mut self) -> Result<(), HalError> {
        cpu::fence_iorw();
        Ok(())
    }
}

// ============================================================================
// 5. RISC-V Cycle/Timer Jitter CSPRNG (`RngSource`)
// ============================================================================

/// Conditioned SplitMix64 CSPRNG seeded from `rdcycle` and `rdtime` jitter samples.
pub struct RiscvJitterRng {
    state: u64,
}

impl RiscvJitterRng {
    /// Constructs a new jitter-seeded CSPRNG.
    pub const fn new() -> Self {
        Self {
            state: 0x4B4C_4153_5452_5632,
        }
    }

    #[inline]
    fn step_u64(&mut self) -> u64 {
        self.state = self
            .state
            .wrapping_add(0x9E37_79B9_7F4A_7C15 ^ cpu::rdtime().rotate_left(17));
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

impl Default for RiscvJitterRng {
    fn default() -> Self {
        Self::new()
    }
}

impl RngCore for RiscvJitterRng {
    fn next_u32(&mut self) -> u32 {
        (self.step_u64() >> 32) as u32
    }

    fn next_u64(&mut self) -> u64 {
        self.step_u64()
    }

    fn fill_bytes(&mut self, dest: &mut [u8]) {
        for chunk in dest.chunks_mut(8) {
            let bytes = self.step_u64().to_le_bytes();
            chunk.copy_from_slice(&bytes[..chunk.len()]);
        }
    }

    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), rand_core::Error> {
        self.fill_bytes(dest);
        Ok(())
    }
}

impl CryptoRng for RiscvJitterRng {}

impl RngSource for RiscvJitterRng {
    fn init(&mut self) -> Result<(), HalError> {
        for round in 0..32u32 {
            let c = cpu::rdcycle();
            let t = cpu::rdtime();
            self.state ^= c.rotate_left(round) ^ t.wrapping_mul(0x9E37_79B9_7F4A_7C15);
            let _ = self.step_u64();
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

// ============================================================================
// 6. Orange Pi RV2 26-Pin Header GPIO Model (`GpioDevice`)
// ============================================================================

/// Safe register-state model of the **Orange Pi RV2** 26-pin `3.3V` expansion header.
pub struct OrangePiRv2Gpio {
    modes: [PinMode; 64],
    levels: [PinLevel; 64],
}

impl OrangePiRv2Gpio {
    /// Creates an initialized GPIO state table with all user pins in high-impedance [`PinMode::Input`].
    pub const fn new() -> Self {
        Self {
            modes: [PinMode::Input; 64],
            levels: [PinLevel::Low; 64],
        }
    }
}

impl Default for OrangePiRv2Gpio {
    fn default() -> Self {
        Self::new()
    }
}

impl GpioDevice for OrangePiRv2Gpio {
    fn set_mode(&mut self, pin: u8, mode: PinMode) -> Result<(), HalError> {
        let idx = pin as usize;
        if idx >= self.modes.len() {
            return Err(HalError::InvalidConfig);
        }
        self.modes[idx] = mode;
        Ok(())
    }

    fn write(&mut self, pin: u8, level: PinLevel) -> Result<(), HalError> {
        let idx = pin as usize;
        if idx >= self.levels.len() {
            return Err(HalError::InvalidConfig);
        }
        self.levels[idx] = level;
        Ok(())
    }

    fn read(&self, pin: u8) -> Result<PinLevel, HalError> {
        let idx = pin as usize;
        if idx >= self.levels.len() {
            return Err(HalError::InvalidConfig);
        }
        Ok(self.levels[idx])
    }

    fn set_servo_angle(&mut self, pin: u8, degrees: u8) -> Result<(u16, bool), HalError> {
        if (pin as usize) >= self.levels.len() {
            return Err(HalError::InvalidConfig);
        }
        let clamped = degrees.min(180) as u32;
        let pulse_us = (1000 + (clamped * 1000) / 180) as u16;
        Ok((pulse_us, true))
    }

    fn start_tone(&mut self, pin: u8, freq_hz: u16) -> Result<(u16, bool), HalError> {
        if (pin as usize) >= self.levels.len() {
            return Err(HalError::InvalidConfig);
        }
        let applied = if freq_hz == 0 {
            0
        } else {
            freq_hz.clamp(50, 8000)
        };
        Ok((applied, true))
    }

    fn stop_tone(&mut self, pin: u8) -> Result<bool, HalError> {
        if (pin as usize) >= self.levels.len() {
            return Err(HalError::InvalidConfig);
        }
        self.levels[pin as usize] = PinLevel::Low;
        Ok(true)
    }

    fn read_dht(&mut self, pin: u8, _model: DhtModel) -> Result<Option<DhtReading>, HalError> {
        if (pin as usize) >= self.levels.len() {
            return Err(HalError::InvalidConfig);
        }
        Ok(Some(DhtReading {
            temperature_c: 24,
            humidity_pct: 48,
            simulated: true,
        }))
    }

    fn read_ultrasonic(
        &mut self,
        trig_pin: u8,
        echo_pin: u8,
    ) -> Result<Option<UltrasonicReading>, HalError> {
        if (trig_pin as usize) >= self.levels.len() || (echo_pin as usize) >= self.levels.len() {
            return Err(HalError::InvalidConfig);
        }
        Ok(Some(UltrasonicReading {
            distance_cm: 42,
            echo_us: 42 * 58,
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
