# SPDX-License-Identifier: GPL-3.0-only
# Orange Pi RV2 (SpacemiT K1, RV64GCV) U-Boot Boot Script for klastOS (`klastos-rv2.bin`)
#
# Compile into `boot.scr` for the FAT32 boot partition of your microSD card:
#   mkimage -C none -A riscv -T script -d crates/bsp-orangepi-rv2/boot/boot.cmd boot.scr
#
# Copy both `klastos-rv2.bin` (built by `make build-orangepi-rv2`) and `boot.scr`
# (plus the `/models/*.klastai` directory) onto the FAT32 partition of your microSD card.
# Connect a 3.3V USB-TTL adapter to the 3-pin Debug UART header (115200 8N1) and power via 5V USB-C.

echo "[U-Boot] Loading klastOS RV64GCV bare-metal image (klastos-rv2.bin) to 0x80200000..."
fatload mmc 0:1 0x80200000 klastos-rv2.bin

# Pass U-Boot's live Flattened Device Tree (containing the initialized HDMI `simple-framebuffer`
# scanout node and SpacemiT K1 `timebase-frequency = 24000000`) to `_start(hart_id, dtb_ptr)`:
echo "[U-Boot] Jumping to klastOS S-mode entry at 0x80200000 (DTB=${fdtcontroladdr})..."
go 0x80200000 ${fdtcontroladdr}
