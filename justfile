# SPDX-License-Identifier: GPL-3.0-only
# Justfile wrapper delegating to KlastOS Makefile targets

default: build

# Build both rpi-zero (kernel.img), rpi-zero2 (kernel8.img), and FAT32 sd.img
build:
    make build

# Generate or reset fresh 64 MiB MBR+FAT32 sd.img (/welcome.txt, /bookmarks.md, /firmware/)
sd-img:
    make sd-img

# Download (or copy via KLASTOS_FIRMWARE_SRC) CYW43430/CYW43436 Wi-Fi blobs into /firmware/ on sd.img
fetch-firmware:
    make fetch-firmware

# Build ARMv6 Raspberry Pi Zero / Zero W image (kernel.img)
build-rpi-zero:
    make build-rpi-zero

# Alias for build-rpi-zero
rpi-zero:
    make rpi-zero

# Build 64-bit AArch64 Raspberry Pi Zero 2 W / Pi 3B+ image (kernel8.img)
build-rpi-zero2:
    make build-rpi-zero2

# Alias for build-rpi-zero2
rpi-zero2:
    make rpi-zero2

# Boot default board (rpi-zero2 on QEMU -M raspi3b with framebuffer window + UART stdio)
run:
    make run

# Boot ARMv6 kernel.img in QEMU (-M raspi0) with framebuffer window + UART stdio
run-rpi-zero:
    make run-rpi-zero

# Boot 64-bit AArch64 kernel8.img in QEMU (-M raspi3b) with framebuffer window + UART stdio
run-rpi-zero2:
    make run-rpi-zero2

# Boot default board attached to macOS host SLIP-over-UART1 TCP/TLS 1.3 gateway
run-net:
    make run-net

# Boot ARMv6 kernel.img attached to macOS host SLIP-over-UART1 TCP/TLS 1.3 gateway
run-net-rpi-zero:
    make run-net-rpi-zero

# Boot 64-bit AArch64 kernel8.img attached to macOS host SLIP-over-UART1 TCP/TLS 1.3 gateway
run-net-rpi-zero2:
    make run-net-rpi-zero2

# Boot ARMv6 ELF directly in QEMU (-M raspi0)
run-elf-rpi-zero:
    make run-elf-rpi-zero

# Boot 64-bit AArch64 ELF directly in QEMU (-M raspi3b)
run-elf-rpi-zero2:
    make run-elf-rpi-zero2

# Verify dependency graphs contain no std crates on both ARMv6 and AArch64
check-nostd:
    make check-nostd

# Disassemble ARMv6 kernel ELF to kernel-rpi-zero.disasm
disasm-rpi-zero:
    make disasm-rpi-zero

# Disassemble AArch64 kernel ELF to kernel-rpi-zero2.disasm
disasm-rpi-zero2:
    make disasm-rpi-zero2

# Clean build artifacts
clean:
    make clean
