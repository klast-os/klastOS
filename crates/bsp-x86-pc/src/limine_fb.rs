// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! Limine linear framebuffer wired to [`FramebufferDevice`] for `CompositorActor`.
//!
//! Limine hands us an already-mapped HHDM virtual pointer (`fb.addr()`); we expose it
//! as a plain `&mut [u32]` scanout buffer. Single-buffered: `present()` is a no-op
//! (writes are immediately visible).

use klastos_hal::error::HalError;
use klastos_hal::{FramebufferDevice, FramebufferInfo, PixelFormat};

/// Limine VESA/VBE linear RGB framebuffer.
pub struct LimineFb {
    addr: usize,
    len: usize,
    info: FramebufferInfo,
    online: bool,
}

impl LimineFb {
    /// Creates an offline handle; [`LimineFb::init`] fills in the Limine response.
    pub const fn new() -> Self {
        Self {
            addr: 0,
            len: 0,
            info: FramebufferInfo {
                width: 0,
                height: 0,
                virtual_height: 0,
                stride_bytes: 0,
                format: PixelFormat::Xrgb8888,
                double_buffered: false,
            },
            online: false,
        }
    }

    /// Initializes from the Limine framebuffer request response and HHDM offset.
    pub fn init_from_limine(&mut self, fb: &limine::framebuffer::Framebuffer, hhdm_offset: u64) {
        let width = fb.width() as u32;
        let height = fb.height() as u32;
        let pitch = fb.pitch() as u32;
        let bpp = fb.bpp();
        // In the Limine protocol `fb.addr()` is already an HHDM-mapped virtual pointer;
        // add `hhdm_offset` only if a bootloader handed back a raw low physical address.
        let raw = fb.addr() as u64;
        let addr = if hhdm_offset != 0 && raw < hhdm_offset {
            raw.wrapping_add(hhdm_offset) as usize
        } else {
            raw as usize
        };
        let len = (pitch as usize) * (height as usize);

        let format = match (bpp, fb.red_mask_shift(), fb.green_mask_shift(), fb.blue_mask_shift()) {
            (32, 16, 8, 0) => PixelFormat::Xrgb8888,
            (32, 0, 8, 16) => PixelFormat::Xbgr8888,
            (24, 16, 8, 0) => PixelFormat::Rgb888,
            (24, 0, 8, 16) => PixelFormat::Bgr888,
            (16, 11, 5, 0) => PixelFormat::Rgb565,
            _ => PixelFormat::Xrgb8888,
        };

        self.addr = addr;
        self.len = len;
        self.info = FramebufferInfo {
            width,
            height,
            virtual_height: height,
            stride_bytes: pitch,
            format,
            double_buffered: false,
        };
        self.online = width > 0 && height > 0 && addr != 0;
    }
}

impl Default for LimineFb {
    fn default() -> Self {
        Self::new()
    }
}

impl FramebufferDevice for LimineFb {
    fn init(&mut self) -> Result<FramebufferInfo, HalError> {
        if self.online {
            Ok(self.info)
        } else {
            Err(HalError::NotInitialized)
        }
    }

    fn info(&self) -> FramebufferInfo {
        self.info
    }

    fn buffer_mut(&mut self) -> &mut [u8] {
        // SAFETY: `addr..addr+len` is the Limine framebuffer mapped in the HHDM;
        // the compositor is the sole writer and the scheduler is single-core.
        unsafe { core::slice::from_raw_parts_mut(self.addr as *mut u8, self.len) }
    }

    fn pixels_u32_mut(&mut self) -> Option<&mut [u32]> {
        if self.info.format.bytes_per_pixel() == 4 && self.info.stride_bytes.is_multiple_of(4) {
            let px_len = (self.info.stride_bytes as usize / 4) * (self.info.height as usize);
            // SAFETY: 32-bpp framebuffer, 4-byte aligned pitch; sole writer as above.
            Some(unsafe { core::slice::from_raw_parts_mut(self.addr as *mut u32, px_len) })
        } else {
            None
        }
    }

    fn present(&mut self) -> Result<(), HalError> {
        // Single-buffered linear FB: writes are already visible.
        Ok(())
    }
}
