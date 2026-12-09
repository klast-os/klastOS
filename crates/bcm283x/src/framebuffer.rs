// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! VideoCore IV linear 32-bit Framebuffer driver implementing [`klastos_hal::FramebufferDevice`]
//! with page-flipped double-buffering (`virtual_height = 2 * height` + `SetVirtualOffset`).

use core::ptr::copy_nonoverlapping;

use klastos_hal::{Color, FramebufferDevice, FramebufferInfo, HalError, PixelFormat};

use crate::mailbox::{MBOX_CH_PROP, MBOX_REQUEST, Mailbox, PropertyBuffer};
use crate::mmio::peripheral_barrier;

// VideoCore IV Property Tag IDs
const TAG_ALLOCATE_BUFFER: u32 = 0x0004_0001;
const TAG_GET_PITCH: u32 = 0x0004_0008;
const TAG_SET_PHYS_WH: u32 = 0x0004_8003;
const TAG_SET_VIRT_WH: u32 = 0x0004_8004;
const TAG_SET_DEPTH: u32 = 0x0004_8005;
const TAG_SET_PIXEL_ORDER: u32 = 0x0004_8006;
const TAG_SET_VIRT_OFFSET: u32 = 0x0004_8009;
const TAG_END: u32 = 0x0000_0000;

/// Default horizontal framebuffer resolution (pixels).
pub const DEFAULT_FB_WIDTH: u32 = 1024;

/// Default vertical framebuffer resolution (pixels).
pub const DEFAULT_FB_HEIGHT: u32 = 768;

/// Mask converting a VideoCore GPU bus address (`0x4000_0000` / `0xC000_0000` alias) to an
/// ARM physical address.
const VC_BUS_TO_PHYS_MASK: u32 = 0x3FFF_FFFF;

/// Linear 32-bit VideoCore IV scanout framebuffer with hardware page-flipping double-buffering.
pub struct Bcm283xFramebuffer<const PERIPHERAL_BASE: usize> {
    req_width: u32,
    req_height: u32,
    fb_base_addr: usize,
    total_size_bytes: usize,
    page_size_bytes: usize,
    back_page: u32,
    info: FramebufferInfo,
    initialized: bool,
}

impl<const PERIPHERAL_BASE: usize> Default for Bcm283xFramebuffer<PERIPHERAL_BASE> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const PERIPHERAL_BASE: usize> Bcm283xFramebuffer<PERIPHERAL_BASE> {
    /// Creates an uninitialized framebuffer configured for [`DEFAULT_FB_WIDTH`]x[`DEFAULT_FB_HEIGHT`].
    pub const fn new() -> Self {
        Self::with_resolution(DEFAULT_FB_WIDTH, DEFAULT_FB_HEIGHT)
    }

    /// Creates an uninitialized framebuffer configured for `width x height` at 32 bpp.
    pub const fn with_resolution(width: u32, height: u32) -> Self {
        Self {
            req_width: width,
            req_height: height,
            fb_base_addr: 0,
            total_size_bytes: 0,
            page_size_bytes: 0,
            back_page: 0,
            info: FramebufferInfo {
                width: 0,
                height: 0,
                virtual_height: 0,
                stride_bytes: 0,
                format: PixelFormat::Xrgb8888,
                double_buffered: false,
            },
            initialized: false,
        }
    }

    /// Returns `true` if VideoCore scanout has been successfully initialized.
    #[inline]
    pub const fn is_initialized(&self) -> bool {
        self.initialized
    }

    /// Copies the currently displayed front buffer into the active backbuffer so incremental
    /// partial redraws (such as updating a top status bar) preserve static background content.
    pub fn sync_front_to_back(&mut self) {
        if !self.initialized || !self.info.double_buffered {
            return;
        }
        let front_page = 1 - self.back_page;
        let front_ptr = (self.fb_base_addr + (front_page as usize) * self.page_size_bytes) as *const u64;
        let back_ptr = (self.fb_base_addr + (self.back_page as usize) * self.page_size_bytes) as *mut u64;
        let words64 = self.page_size_bytes / 8;

        peripheral_barrier();
        // SAFETY: Front and back pages are non-overlapping, 4096-byte/8-byte aligned regions
        // inside the VideoCore-allocated framebuffer of `total_size_bytes >= 2 * page_size_bytes`.
        unsafe {
            copy_nonoverlapping(front_ptr, back_ptr, words64);
        }
        peripheral_barrier();
    }

    #[inline]
    fn active_page_base(&self) -> usize {
        self.fb_base_addr + (self.back_page as usize) * self.page_size_bytes
    }

    fn set_virtual_offset(&self, x_offset: u32, y_offset: u32) -> Result<(), HalError> {
        let mut prop = PropertyBuffer::new();
        prop.write_word(0, 8 * 4); // 32 bytes total
        prop.write_word(1, MBOX_REQUEST);
        prop.write_word(2, TAG_SET_VIRT_OFFSET);
        prop.write_word(3, 8);
        prop.write_word(4, 0);
        prop.write_word(5, x_offset);
        prop.write_word(6, y_offset);
        prop.write_word(7, TAG_END);

        let mbox = Mailbox::<PERIPHERAL_BASE>::new();
        mbox.call(MBOX_CH_PROP, &mut prop)
    }
}

impl<const PERIPHERAL_BASE: usize> FramebufferDevice for Bcm283xFramebuffer<PERIPHERAL_BASE> {
    fn init(&mut self) -> Result<FramebufferInfo, HalError> {
        if self.req_width == 0 || self.req_height == 0 {
            return Err(HalError::InvalidConfig);
        }

        let mut prop = PropertyBuffer::new();
        let mut idx = 2usize;

        // Tag 1: Set Physical Display Width/Height
        prop.write_word(idx, TAG_SET_PHYS_WH);
        prop.write_word(idx + 1, 8);
        prop.write_word(idx + 2, 0);
        prop.write_word(idx + 3, self.req_width);
        prop.write_word(idx + 4, self.req_height);
        idx += 5;

        // Tag 2: Set Virtual Buffer Width/Height (2x height for tear-free page flipping)
        prop.write_word(idx, TAG_SET_VIRT_WH);
        prop.write_word(idx + 1, 8);
        prop.write_word(idx + 2, 0);
        prop.write_word(idx + 3, self.req_width);
        prop.write_word(idx + 4, self.req_height.saturating_mul(2));
        idx += 5;

        // Tag 3: Set initial Virtual Offset = (0, 0) (front page = page 0)
        prop.write_word(idx, TAG_SET_VIRT_OFFSET);
        prop.write_word(idx + 1, 8);
        prop.write_word(idx + 2, 0);
        prop.write_word(idx + 3, 0);
        prop.write_word(idx + 4, 0);
        idx += 5;

        // Tag 4: Set Depth = 32 bits per pixel
        prop.write_word(idx, TAG_SET_DEPTH);
        prop.write_word(idx + 1, 4);
        prop.write_word(idx + 2, 0);
        prop.write_word(idx + 3, 32);
        idx += 4;

        // Tag 5: Set Pixel Order = 0 (BGR memory bytes [B, G, R, X] = 0xAARRGGBB Xrgb8888)
        let pixo_val_idx = idx + 3;
        prop.write_word(idx, TAG_SET_PIXEL_ORDER);
        prop.write_word(idx + 1, 4);
        prop.write_word(idx + 2, 0);
        prop.write_word(idx + 3, 0);
        idx += 4;

        // Tag 6: Allocate Framebuffer (4096-byte page aligned)
        let alloc_addr_idx = idx + 3;
        let alloc_size_idx = idx + 4;
        prop.write_word(idx, TAG_ALLOCATE_BUFFER);
        prop.write_word(idx + 1, 8);
        prop.write_word(idx + 2, 0);
        prop.write_word(idx + 3, 4096);
        prop.write_word(idx + 4, 0);
        idx += 5;

        // Tag 7: Get Pitch (bytes per scanline)
        let pitch_val_idx = idx + 3;
        prop.write_word(idx, TAG_GET_PITCH);
        prop.write_word(idx + 1, 4);
        prop.write_word(idx + 2, 0);
        prop.write_word(idx + 3, 0);
        idx += 4;

        // End Tag
        prop.write_word(idx, TAG_END);
        idx += 1;

        // Pad total message byte length to 16-byte multiple
        while (idx & 3) != 0 {
            prop.write_word(idx, 0);
            idx += 1;
        }
        prop.write_word(0, (idx * 4) as u32);
        prop.write_word(1, MBOX_REQUEST);

        let mbox = Mailbox::<PERIPHERAL_BASE>::new();
        mbox.call(MBOX_CH_PROP, &mut prop)?;

        let actual_w = prop.read_word(5);
        let actual_h = prop.read_word(6);
        let actual_virt_h = prop.read_word(11);
        let depth = prop.read_word(20);
        let pixel_order = prop.read_word(pixo_val_idx);
        let raw_bus_addr = prop.read_word(alloc_addr_idx);
        let fb_size = prop.read_word(alloc_size_idx) as usize;
        let pitch = prop.read_word(pitch_val_idx);

        let fb_phys = (raw_bus_addr & VC_BUS_TO_PHYS_MASK) as usize;
        if fb_phys == 0 || fb_size == 0 || actual_w == 0 || actual_h == 0 || depth != 32 {
            return Err(HalError::IoFault);
        }

        let stride_bytes = if pitch >= actual_w * 4 {
            pitch
        } else {
            actual_w * 4
        };
        let page_size = (stride_bytes as usize).saturating_mul(actual_h as usize);
        if fb_size < page_size || (fb_phys & 3) != 0 || (stride_bytes & 3) != 0 {
            return Err(HalError::IoFault);
        }

        let double_buffered = actual_virt_h >= actual_h.saturating_mul(2)
            && fb_size >= page_size.saturating_mul(2)
            && (page_size & 7) == 0;

        // VideoCore IV SetPixelOrder: 0 = BGR ([B, G, R, X] -> Xrgb8888), 1 = RGB ([R, G, B, X] -> Xbgr8888)
        let format = if pixel_order == 0 {
            PixelFormat::Xrgb8888
        } else {
            PixelFormat::Xbgr8888
        };

        self.fb_base_addr = fb_phys;
        self.total_size_bytes = fb_size;
        self.page_size_bytes = page_size;
        // Front page starts at 0 (`y_offset = 0`); draw into page 1 when double-buffered.
        self.back_page = if double_buffered { 1 } else { 0 };
        self.info = FramebufferInfo {
            width: actual_w,
            height: actual_h,
            virtual_height: actual_virt_h,
            stride_bytes,
            format,
            double_buffered,
        };
        self.initialized = true;

        Ok(self.info)
    }

    #[inline]
    fn info(&self) -> FramebufferInfo {
        self.info
    }

    #[inline]
    fn buffer_mut(&mut self) -> &mut [u8] {
        if !self.initialized || self.page_size_bytes == 0 {
            return &mut [];
        }
        let base = self.active_page_base() as *mut u8;
        // SAFETY: `[base, base + page_size_bytes)` is exclusively owned scanout memory allocated
        // by VideoCore IV and mapped in physical address space.
        unsafe { core::slice::from_raw_parts_mut(base, self.page_size_bytes) }
    }

    #[inline]
    fn pixels_u32_mut(&mut self) -> Option<&mut [u32]> {
        if !self.initialized || self.page_size_bytes == 0 {
            return None;
        }
        let base = self.active_page_base();
        if (base & 3) != 0 {
            return None;
        }
        // SAFETY: `base` is 4096-byte aligned and `page_size_bytes` is a multiple of 4 bytes
        // within VideoCore IV's exclusively owned 32-bpp scanout allocation.
        Some(unsafe { core::slice::from_raw_parts_mut(base as *mut u32, self.page_size_bytes / 4) })
    }

    fn clear(&mut self, color: Color) {
        if !self.initialized {
            return;
        }
        let raw32 = self.info.format.encode_u32(color);
        let pair64 = (raw32 as u64) | ((raw32 as u64) << 32);
        let base = self.active_page_base();
        let words64 = self.page_size_bytes / 8;
        let ptr64 = base as *mut u64;

        // Strictly naturally-aligned 64-bit stores (2 pixels/op), safe on AArch64 even with MMU off.
        // SAFETY: `base` is 4096-byte aligned (`page_size_bytes` is a multiple of 8 when even width).
        unsafe {
            for i in 0..words64 {
                ptr64.add(i).write_volatile(pair64);
            }
            if (self.page_size_bytes & 4) != 0 {
                let tail = (base + words64 * 8) as *mut u32;
                tail.write_volatile(raw32);
            }
        }
    }

    fn fill_rect(&mut self, x: u32, y: u32, width: u32, height: u32, color: Color) {
        if !self.initialized
            || x >= self.info.width
            || y >= self.info.height
            || width == 0
            || height == 0
        {
            return;
        }
        let x_start = x as usize;
        let y_start = y as usize;
        let x_end = x.saturating_add(width).min(self.info.width) as usize;
        let y_end = y.saturating_add(height).min(self.info.height) as usize;
        let span = x_end - x_start;

        let raw32 = self.info.format.encode_u32(color);
        let pair64 = (raw32 as u64) | ((raw32 as u64) << 32);
        let stride = self.info.stride_bytes as usize;
        let page_base = self.active_page_base();

        // Naturally-aligned 32-bit edge + 64-bit bulk scanline fill.
        // SAFETY: Clipped coordinates stay strictly within `[page_base, page_base + page_size_bytes)`
        // and all accesses are naturally 4-byte / 8-byte aligned.
        unsafe {
            for row in y_start..y_end {
                let mut addr = page_base + row * stride + x_start * 4;
                let mut rem = span;

                if (addr & 4) != 0 && rem > 0 {
                    (addr as *mut u32).write_volatile(raw32);
                    addr += 4;
                    rem -= 1;
                }

                let pairs = rem / 2;
                let ptr64 = addr as *mut u64;
                for i in 0..pairs {
                    ptr64.add(i).write_volatile(pair64);
                }

                if (rem & 1) != 0 {
                    ((addr + pairs * 8) as *mut u32).write_volatile(raw32);
                }
            }
        }
    }

    fn blit_bitmap(&mut self, x: u32, y: u32, width: u32, height: u32, pixels: &[Color]) {
        if !self.initialized
            || x >= self.info.width
            || y >= self.info.height
            || width == 0
            || height == 0
        {
            return;
        }
        let src_w = width as usize;
        let src_h = height as usize;
        if pixels.len() < src_w.saturating_mul(src_h) {
            return;
        }

        let draw_w = (self.info.width - x).min(width) as usize;
        let draw_h = (self.info.height - y).min(height) as usize;
        let x_start = x as usize;
        let y_start = y as usize;
        let stride = self.info.stride_bytes as usize;
        let fmt = self.info.format;
        let page_base = self.active_page_base();

        // SAFETY: Coordinates are clipped to framebuffer bounds; each write is 4-byte aligned.
        unsafe {
            for row in 0..draw_h {
                let src_row = &pixels[row * src_w..row * src_w + draw_w];
                let dst_row_ptr = (page_base + (y_start + row) * stride + x_start * 4) as *mut u32;
                for (col, &px) in src_row.iter().enumerate() {
                    if px.a() == 0 {
                        continue;
                    }
                    dst_row_ptr.add(col).write_volatile(fmt.encode_u32(px));
                }
            }
        }
    }

    fn present(&mut self) -> Result<(), HalError> {
        if !self.initialized {
            return Err(HalError::NotInitialized);
        }

        peripheral_barrier();

        if self.info.double_buffered {
            let y_offset = self.back_page * self.info.height;
            self.set_virtual_offset(0, y_offset)?;
            self.back_page = 1 - self.back_page;
        } else {
            // Single-buffered fallback: notify VideoCore / QEMU scanout of dirty frame.
            let _ = self.set_virtual_offset(0, 0);
        }

        Ok(())
    }
}
