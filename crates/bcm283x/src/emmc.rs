// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! BCM2835 / BCM2837 Arasan EMMC (SD Host Controller @ `PERIPHERAL_BASE + 0x0030_0000`)
//! implementing [`klastos_hal::BlockDevice`].
//!
//! Supports both Standard-Capacity SDSC (`<= 2 GiB`, byte-addressed, used by small QEMU
//! `-sd sd.img` images) and High/Extended-Capacity SDHC/SDXC (`> 2 GiB`, block-addressed,
//! used by physical microSD cards on Raspberry Pi Zero W / Zero 2 W / 3B+), including:
//! - Card initialization & identification (`CMD0`, `CMD8`, `ACMD41`, `CMD2`, `CMD3`, `CMD9`, `CMD7`, `CMD16`)
//! - Single-block (`CMD17`) and multi-block (`CMD18` + `Auto-CMD12`) reads
//! - Single-block (`CMD24`) and multi-block (`CMD25` + `Auto-CMD12`) writes

use klastos_hal::{BlockDevice, DEFAULT_BLOCK_SIZE, HalError};

use crate::mmio::{delay_cycles, mmio_read, mmio_write, peripheral_barrier};

const EMMC_OFFSET: usize = 0x0030_0000;
const EMMC_ARG2: usize = EMMC_OFFSET;
const EMMC_BLKSIZECNT: usize = EMMC_OFFSET + 0x04;
const EMMC_ARG1: usize = EMMC_OFFSET + 0x08;
const EMMC_CMDTM: usize = EMMC_OFFSET + 0x0C;
const EMMC_RESP0: usize = EMMC_OFFSET + 0x10;
const EMMC_RESP1: usize = EMMC_OFFSET + 0x14;
const EMMC_RESP2: usize = EMMC_OFFSET + 0x18;
const EMMC_RESP3: usize = EMMC_OFFSET + 0x1C;
const EMMC_DATA: usize = EMMC_OFFSET + 0x20;
const EMMC_STATUS: usize = EMMC_OFFSET + 0x24;
const EMMC_CONTROL0: usize = EMMC_OFFSET + 0x28;
const EMMC_CONTROL1: usize = EMMC_OFFSET + 0x2C;
const EMMC_INTERRUPT: usize = EMMC_OFFSET + 0x30;
const EMMC_IRPT_MASK: usize = EMMC_OFFSET + 0x34;
const EMMC_IRPT_EN: usize = EMMC_OFFSET + 0x38;

// EMMC_STATUS bits
const SR_CMD_INHIBIT: u32 = 1 << 0;
const SR_DAT_INHIBIT: u32 = 1 << 1;
const SR_WRITE_AVAILABLE: u32 = 1 << 10;
const SR_READ_AVAILABLE: u32 = 1 << 11;

// EMMC_CONTROL0 bits (SDHCI Power Control: 3.3V = 0b111 << 9, Bus Power ON = 1 << 8)
const C0_SD_BUS_POWER_3V3: u32 = (0x7 << 9) | (1 << 8);

// EMMC_CONTROL1 bits
const C1_CLK_INTLEN: u32 = 1 << 0;
const C1_CLK_STABLE: u32 = 1 << 1;
const C1_CLK_EN: u32 = 1 << 2;
const C1_TOUNIT_MAX: u32 = 0xE << 16;
const C1_SRST_HC: u32 = 1 << 24;
const C1_SRST_CMD: u32 = 1 << 25;
const C1_SRST_DATA: u32 = 1 << 26;

// EMMC_INTERRUPT bits
const INT_CMD_DONE: u32 = 1 << 0;
const INT_DATA_DONE: u32 = 1 << 1;
const INT_WRITE_RDY: u32 = 1 << 4;
const INT_READ_RDY: u32 = 1 << 5;
const INT_ERROR_MASK: u32 = 0xFFFF_8000;

// EMMC_CMDTM Transfer Mode & Command flags
const TM_BLKCNT_EN: u32 = 1 << 1;
const TM_AUTO_CMD12: u32 = 1 << 2;
const TM_DAT_DIR_READ: u32 = 1 << 4;
const TM_MULTI_BLOCK: u32 = 1 << 5;

const CMD_RSPNS_NONE: u32 = 0b00 << 16;
const CMD_RSPNS_136: u32 = 0b01 << 16;
const CMD_RSPNS_48: u32 = 0b10 << 16;
const CMD_RSPNS_48B: u32 = 0b11 << 16;
const CMD_CRCCHK_EN: u32 = 1 << 19;
const CMD_IXCHK_EN: u32 = 1 << 20;
const CMD_ISDATA: u32 = 1 << 21;

const fn sd_cmd(index: u32, flags: u32) -> u32 {
    ((index & 0x3F) << 24) | flags
}

// Standard SD specification commands
const CMD0_GO_IDLE: u32 = sd_cmd(0, CMD_RSPNS_NONE);
const CMD2_ALL_SEND_CID: u32 = sd_cmd(2, CMD_RSPNS_136 | CMD_CRCCHK_EN);
const CMD3_SEND_REL_ADDR: u32 = sd_cmd(3, CMD_RSPNS_48 | CMD_CRCCHK_EN | CMD_IXCHK_EN);
const CMD7_SELECT_CARD: u32 = sd_cmd(7, CMD_RSPNS_48B | CMD_CRCCHK_EN | CMD_IXCHK_EN);
const CMD8_SEND_IF_COND: u32 = sd_cmd(8, CMD_RSPNS_48 | CMD_CRCCHK_EN | CMD_IXCHK_EN);
const CMD9_SEND_CSD: u32 = sd_cmd(9, CMD_RSPNS_136 | CMD_CRCCHK_EN);
const CMD16_SET_BLOCKLEN: u32 = sd_cmd(16, CMD_RSPNS_48 | CMD_CRCCHK_EN | CMD_IXCHK_EN);
const CMD17_READ_SINGLE: u32 = sd_cmd(
    17,
    CMD_RSPNS_48 | CMD_CRCCHK_EN | CMD_IXCHK_EN | CMD_ISDATA | TM_DAT_DIR_READ,
);
const CMD18_READ_MULTI: u32 = sd_cmd(
    18,
    CMD_RSPNS_48
        | CMD_CRCCHK_EN
        | CMD_IXCHK_EN
        | CMD_ISDATA
        | TM_DAT_DIR_READ
        | TM_MULTI_BLOCK
        | TM_BLKCNT_EN
        | TM_AUTO_CMD12,
);
const CMD24_WRITE_SINGLE: u32 =
    sd_cmd(24, CMD_RSPNS_48 | CMD_CRCCHK_EN | CMD_IXCHK_EN | CMD_ISDATA);
const CMD25_WRITE_MULTI: u32 = sd_cmd(
    25,
    CMD_RSPNS_48
        | CMD_CRCCHK_EN
        | CMD_IXCHK_EN
        | CMD_ISDATA
        | TM_MULTI_BLOCK
        | TM_BLKCNT_EN
        | TM_AUTO_CMD12,
);
const CMD55_APP_CMD: u32 = sd_cmd(55, CMD_RSPNS_48 | CMD_CRCCHK_EN | CMD_IXCHK_EN);
// Note: R3 (ACMD41 OCR) omits CRC7 and command-index fields in wire format!
const ACMD41_SD_SEND_OP_COND: u32 = sd_cmd(41, CMD_RSPNS_48);

const POLL_LIMIT: u32 = 2_000_000;
const MAX_BLOCKS_PER_XFER: usize = 65_535;

/// BCM2835 / BCM2837 Arasan EMMC SD/SDHC/SDXC block storage driver.
pub struct Bcm283xEmmc<const PERIPHERAL_BASE: usize> {
    initialized: bool,
    is_sdhc: bool,
    rca: u32,
    total_blocks: u64,
}

impl<const PERIPHERAL_BASE: usize> Default for Bcm283xEmmc<PERIPHERAL_BASE> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const PERIPHERAL_BASE: usize> Bcm283xEmmc<PERIPHERAL_BASE> {
    /// Creates an uninitialized [`Bcm283xEmmc`] controller handle.
    pub const fn new() -> Self {
        Self {
            initialized: false,
            is_sdhc: false,
            rca: 0,
            total_blocks: 0,
        }
    }

    /// Returns `true` if an SDHC/SDXC block-addressed card is attached (`false` for SDSC).
    pub const fn is_high_capacity(&self) -> bool {
        self.is_sdhc
    }

    #[inline]
    fn reg(&self, offset: usize) -> usize {
        PERIPHERAL_BASE + offset
    }

    #[inline]
    fn read_reg(&self, offset: usize) -> u32 {
        // SAFETY: `PERIPHERAL_BASE + offset` is a valid 32-bit aligned BCM283x EMMC register.
        unsafe { mmio_read(self.reg(offset)) }
    }

    #[inline]
    fn write_reg(&self, offset: usize, val: u32) {
        // SAFETY: `PERIPHERAL_BASE + offset` is a valid 32-bit aligned BCM283x EMMC register.
        unsafe { mmio_write(self.reg(offset), val) };
    }

    fn wait_mask_clear(&self, offset: usize, mask: u32) -> Result<(), HalError> {
        for _ in 0..POLL_LIMIT {
            if (self.read_reg(offset) & mask) == 0 {
                return Ok(());
            }
            core::hint::spin_loop();
        }
        Err(HalError::Timeout)
    }

    fn wait_mask_set(&self, offset: usize, mask: u32) -> Result<(), HalError> {
        for _ in 0..POLL_LIMIT {
            if (self.read_reg(offset) & mask) != 0 {
                return Ok(());
            }
            core::hint::spin_loop();
        }
        Err(HalError::Timeout)
    }

    fn set_sd_clock_divider(&self, div8: u8) -> Result<(), HalError> {
        // Disable SD clock output before changing divider
        let mut c1 = self.read_reg(EMMC_CONTROL1) & !C1_CLK_EN;
        self.write_reg(EMMC_CONTROL1, c1);
        delay_cycles(2000);

        c1 = C1_TOUNIT_MAX | ((div8 as u32) << 8) | C1_CLK_INTLEN;
        self.write_reg(EMMC_CONTROL1, c1);
        self.wait_mask_set(EMMC_CONTROL1, C1_CLK_STABLE)?;

        self.write_reg(EMMC_CONTROL1, c1 | C1_CLK_EN);
        delay_cycles(2000);
        Ok(())
    }

    fn reset_cmd_data_lines(&self) {
        let c1 = self.read_reg(EMMC_CONTROL1);
        self.write_reg(EMMC_CONTROL1, c1 | C1_SRST_CMD | C1_SRST_DATA);
        let _ = self.wait_mask_clear(EMMC_CONTROL1, C1_SRST_CMD | C1_SRST_DATA);
        self.write_reg(EMMC_INTERRUPT, 0xFFFF_FFFF);
    }

    fn issue_command(&self, cmd: u32, arg: u32) -> Result<[u32; 4], HalError> {
        let needs_dat = (cmd & CMD_ISDATA) != 0 || (cmd & (0b11 << 16)) == CMD_RSPNS_48B;
        let inhibit_mask = if needs_dat {
            SR_CMD_INHIBIT | SR_DAT_INHIBIT
        } else {
            SR_CMD_INHIBIT
        };
        self.wait_mask_clear(EMMC_STATUS, inhibit_mask)?;

        // Clear latched CMD_DONE and error flags (preserve pending buffer ready flags if any)
        self.write_reg(EMMC_INTERRUPT, 0xFFFF_FFFF);
        self.write_reg(EMMC_ARG1, arg);
        self.write_reg(EMMC_CMDTM, cmd);

        for _ in 0..POLL_LIMIT {
            let irpt = self.read_reg(EMMC_INTERRUPT);
            if (irpt & INT_ERROR_MASK) != 0 {
                self.reset_cmd_data_lines();
                return Err(HalError::IoFault);
            }
            if (irpt & INT_CMD_DONE) != 0 {
                self.write_reg(EMMC_INTERRUPT, INT_CMD_DONE);
                let resp = [
                    self.read_reg(EMMC_RESP0),
                    self.read_reg(EMMC_RESP1),
                    self.read_reg(EMMC_RESP2),
                    self.read_reg(EMMC_RESP3),
                ];
                return Ok(resp);
            }
            core::hint::spin_loop();
        }

        self.reset_cmd_data_lines();
        Err(HalError::Timeout)
    }

    /// Decodes total 512-byte sector count from SDHCI's 8-bit right-shifted 136-bit `R2` CSD response.
    fn parse_csd_blocks(resp: &[u32; 4]) -> u64 {
        let csd_structure = (resp[3] >> 22) & 0x3;
        if csd_structure == 1 {
            // CSD Version 2.0 (SDHC / SDXC): C_SIZE is raw CSD [69:48] -> SDHCI [61:40] -> RESP1[29:8]
            let c_size = ((resp[1] >> 8) & 0x003F_FFFF) as u64;
            (c_size + 1) * 1024
        } else {
            // CSD Version 1.0 (SDSC <= 2 GiB):
            //   READ_BL_LEN : raw [83:80] -> SDHCI [75:72] -> RESP2[11:8]
            //   C_SIZE      : raw [73:62] -> SDHCI [65:54] -> RESP2[1:0] : RESP1[31:22]
            //   C_SIZE_MULT : raw [49:47] -> SDHCI [41:39] -> RESP1[9:7]
            let read_bl_len = ((resp[2] >> 8) & 0xF) as u64;
            let c_size = ((((resp[2] & 0x3) << 10) | ((resp[1] >> 22) & 0x3FF)) as u64) + 1;
            let c_size_mult = ((resp[1] >> 7) & 0x7) as u64;
            let mult = 1u64 << (c_size_mult + 2);
            let block_len = 1u64 << read_bl_len;
            let total_bytes = c_size.saturating_mul(mult).saturating_mul(block_len);
            total_bytes / 512
        }
    }

    #[inline]
    fn card_address(&self, lba: u64) -> Result<u32, HalError> {
        if self.is_sdhc {
            u32::try_from(lba).map_err(|_| HalError::InvalidConfig)
        } else {
            u32::try_from(lba.saturating_mul(512)).map_err(|_| HalError::InvalidConfig)
        }
    }

    fn transfer_chunk(
        &mut self,
        start_lba: u64,
        blocks: usize,
        mut read_dst: Option<&mut [u8]>,
        write_src: Option<&[u8]>,
    ) -> Result<(), HalError> {
        let is_read = read_dst.is_some();
        let arg = self.card_address(start_lba)?;

        self.wait_mask_clear(EMMC_STATUS, SR_CMD_INHIBIT | SR_DAT_INHIBIT)?;

        let blksizecnt = ((blocks as u32) << 16) | (DEFAULT_BLOCK_SIZE as u32);
        self.write_reg(EMMC_ARG2, blocks as u32);
        self.write_reg(EMMC_BLKSIZECNT, blksizecnt);

        let cmd = match (is_read, blocks > 1) {
            (true, false) => CMD17_READ_SINGLE,
            (true, true) => CMD18_READ_MULTI,
            (false, false) => CMD24_WRITE_SINGLE,
            (false, true) => CMD25_WRITE_MULTI,
        };

        self.issue_command(cmd, arg)?;

        if let Some(dst) = read_dst.as_deref_mut() {
            for blk_idx in 0..blocks {
                // Wait for 512-byte RX buffer ready
                let mut ready = false;
                for _ in 0..POLL_LIMIT {
                    let irpt = self.read_reg(EMMC_INTERRUPT);
                    if (irpt & INT_ERROR_MASK) != 0 {
                        self.reset_cmd_data_lines();
                        return Err(HalError::IoFault);
                    }
                    if (irpt & INT_READ_RDY) != 0
                        || (self.read_reg(EMMC_STATUS) & SR_READ_AVAILABLE) != 0
                    {
                        self.write_reg(EMMC_INTERRUPT, INT_READ_RDY);
                        ready = true;
                        break;
                    }
                    core::hint::spin_loop();
                }
                if !ready {
                    self.reset_cmd_data_lines();
                    return Err(HalError::Timeout);
                }

                let base = blk_idx * DEFAULT_BLOCK_SIZE;
                for word_idx in 0..128usize {
                    let w = self.read_reg(EMMC_DATA).to_le_bytes();
                    let off = base + word_idx * 4;
                    dst[off..off + 4].copy_from_slice(&w);
                }
            }
        } else if let Some(src) = write_src {
            for blk_idx in 0..blocks {
                // Wait for 512-byte TX buffer space
                let mut ready = false;
                for _ in 0..POLL_LIMIT {
                    let irpt = self.read_reg(EMMC_INTERRUPT);
                    if (irpt & INT_ERROR_MASK) != 0 {
                        self.reset_cmd_data_lines();
                        return Err(HalError::IoFault);
                    }
                    if (irpt & INT_WRITE_RDY) != 0
                        || (self.read_reg(EMMC_STATUS) & SR_WRITE_AVAILABLE) != 0
                    {
                        self.write_reg(EMMC_INTERRUPT, INT_WRITE_RDY);
                        ready = true;
                        break;
                    }
                    core::hint::spin_loop();
                }
                if !ready {
                    self.reset_cmd_data_lines();
                    return Err(HalError::Timeout);
                }

                let base = blk_idx * DEFAULT_BLOCK_SIZE;
                for word_idx in 0..128usize {
                    let off = base + word_idx * 4;
                    let w = u32::from_le_bytes([
                        src[off],
                        src[off + 1],
                        src[off + 2],
                        src[off + 3],
                    ]);
                    self.write_reg(EMMC_DATA, w);
                }
            }
        }

        // Wait for Transfer Complete (INT_DATA_DONE)
        for _ in 0..POLL_LIMIT {
            let irpt = self.read_reg(EMMC_INTERRUPT);
            if (irpt & INT_ERROR_MASK) != 0 {
                self.reset_cmd_data_lines();
                return Err(HalError::IoFault);
            }
            if (irpt & INT_DATA_DONE) != 0 {
                self.write_reg(EMMC_INTERRUPT, 0xFFFF_FFFF);
                return Ok(());
            }
            core::hint::spin_loop();
        }

        self.reset_cmd_data_lines();
        Err(HalError::Timeout)
    }
}

impl<const PERIPHERAL_BASE: usize> BlockDevice for Bcm283xEmmc<PERIPHERAL_BASE> {
    fn init(&mut self) -> Result<(), HalError> {
        peripheral_barrier();

        // 1. Software reset of Arasan EMMC / SDHCI host controller
        self.write_reg(EMMC_CONTROL0, 0);
        self.write_reg(EMMC_CONTROL1, C1_SRST_HC);
        self.wait_mask_clear(EMMC_CONTROL1, C1_SRST_HC)?;
        delay_cycles(4000);

        // 2. Enable 3.3V SD Bus Power and ~400 kHz card-identification clock
        self.write_reg(EMMC_CONTROL0, C0_SD_BUS_POWER_3V3);
        self.set_sd_clock_divider(0x80)?;

        // 3. Enable all interrupt status bits for polling (keep CPU IRQ signal masked)
        self.write_reg(EMMC_IRPT_EN, 0);
        self.write_reg(EMMC_IRPT_MASK, 0xFFFF_FFFF);
        self.write_reg(EMMC_INTERRUPT, 0xFFFF_FFFF);

        // 4. CMD0: Reset SD card to Idle state
        self.issue_command(CMD0_GO_IDLE, 0)?;
        delay_cycles(4000);

        // 5. CMD8: Negotiate SD v2.0+ voltage range (2.7-3.6V, check pattern 0xAA)
        let mut sd_v2 = false;
        if let Ok(r8) = self.issue_command(CMD8_SEND_IF_COND, 0x0000_01AA)
            && (r8[0] & 0xFFF) == 0x1AA
        {
            sd_v2 = true;
        }

        // 6. ACMD41: Poll card power-up & negotiate High Capacity Support (HCS bit 30)
        let acmd41_arg = if sd_v2 { 0x40FF_8000 } else { 0x00FF_8000 };
        let mut ocr = 0u32;
        let mut powered_up = false;
        for _ in 0..1000 {
            self.issue_command(CMD55_APP_CMD, 0)?;
            let r41 = self.issue_command(ACMD41_SD_SEND_OP_COND, acmd41_arg)?;
            if (r41[0] & 0x8000_0000) != 0 {
                ocr = r41[0];
                powered_up = true;
                break;
            }
            delay_cycles(10_000);
        }
        if !powered_up {
            return Err(HalError::Timeout);
        }
        self.is_sdhc = (ocr & 0x4000_0000) != 0;

        // 7. Boost SD clock to 25 MHz data-transfer rate
        self.set_sd_clock_divider(0x02)?;

        // 8. CMD2 (ALL_SEND_CID) -> CMD3 (SEND_RELATIVE_ADDR)
        let _cid = self.issue_command(CMD2_ALL_SEND_CID, 0)?;
        let r3 = self.issue_command(CMD3_SEND_REL_ADDR, 0)?;
        self.rca = r3[0] & 0xFFFF_0000;

        // 9. CMD9 (SEND_CSD in Stand-by state before CMD7 selects card!) -> decode capacity
        let csd = self.issue_command(CMD9_SEND_CSD, self.rca)?;
        self.total_blocks = Self::parse_csd_blocks(&csd);

        // 10. CMD7 (SELECT_CARD -> Transfer state) & CMD16 (SET_BLOCKLEN = 512)
        self.issue_command(CMD7_SELECT_CARD, self.rca)?;
        self.issue_command(CMD16_SET_BLOCKLEN, DEFAULT_BLOCK_SIZE as u32)?;

        peripheral_barrier();
        self.initialized = true;
        Ok(())
    }

    #[inline]
    fn block_count(&self) -> u64 {
        self.total_blocks
    }

    fn read_blocks(&mut self, start_lba: u64, buf: &mut [u8]) -> Result<(), HalError> {
        if !self.initialized {
            return Err(HalError::NotInitialized);
        }
        if buf.is_empty() || (buf.len() % DEFAULT_BLOCK_SIZE) != 0 {
            return Err(HalError::InvalidConfig);
        }
        let total_blks = buf.len() / DEFAULT_BLOCK_SIZE;
        if self.total_blocks > 0 && start_lba.saturating_add(total_blks as u64) > self.total_blocks {
            return Err(HalError::InvalidConfig);
        }

        peripheral_barrier();
        let mut done = 0usize;
        while done < total_blks {
            let chunk = (total_blks - done).min(MAX_BLOCKS_PER_XFER);
            let byte_start = done * DEFAULT_BLOCK_SIZE;
            let byte_end = (done + chunk) * DEFAULT_BLOCK_SIZE;
            self.transfer_chunk(
                start_lba + done as u64,
                chunk,
                Some(&mut buf[byte_start..byte_end]),
                None,
            )?;
            done += chunk;
        }
        peripheral_barrier();
        Ok(())
    }

    fn write_blocks(&mut self, start_lba: u64, buf: &[u8]) -> Result<(), HalError> {
        if !self.initialized {
            return Err(HalError::NotInitialized);
        }
        if buf.is_empty() || (buf.len() % DEFAULT_BLOCK_SIZE) != 0 {
            return Err(HalError::InvalidConfig);
        }
        let total_blks = buf.len() / DEFAULT_BLOCK_SIZE;
        if self.total_blocks > 0 && start_lba.saturating_add(total_blks as u64) > self.total_blocks {
            return Err(HalError::InvalidConfig);
        }

        peripheral_barrier();
        let mut done = 0usize;
        while done < total_blks {
            let chunk = (total_blks - done).min(MAX_BLOCKS_PER_XFER);
            let byte_start = done * DEFAULT_BLOCK_SIZE;
            let byte_end = (done + chunk) * DEFAULT_BLOCK_SIZE;
            self.transfer_chunk(
                start_lba + done as u64,
                chunk,
                None,
                Some(&buf[byte_start..byte_end]),
            )?;
            done += chunk;
        }
        peripheral_barrier();
        Ok(())
    }

    fn sync(&mut self) -> Result<(), HalError> {
        if !self.initialized {
            return Ok(());
        }
        peripheral_barrier();
        self.wait_mask_clear(EMMC_STATUS, SR_CMD_INHIBIT | SR_DAT_INHIBIT)?;
        peripheral_barrier();
        Ok(())
    }
}
