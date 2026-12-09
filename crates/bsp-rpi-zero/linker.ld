/* SPDX-License-Identifier: GPL-3.0-only
 * Copyright (C) 2026 KlastOS Contributors
 *
 * Linker script for KlastOS on BCM2835 (Raspberry Pi Zero / Zero W / A+ / QEMU raspi0).
 *
 * Memory Map & Boot Compatibility:
 * - Physical Raspberry Pi GPU firmware (`bootcode.bin` + `start.elf`) loads 32-bit
 *   `kernel.img` at physical address 0x8000 and branches to 0x8000.
 * - QEMU `-M raspi0` / `-M raspi1ap` loads ELF images at their PHDR address (0x8000)
 *   and raw `kernel.img` binaries at 0x10000 (`ARM_LINUX_KERNEL_LOAD_ADDR`).
 * - `crates/arch-arm/src/boot.s` links cleanly at 0x8000 and includes a position-
 *   independent self-relocator so a single `kernel.img` boots seamlessly at BOTH
 *   0x8000 (hardware SD card / QEMU ELF) and 0x10000 (QEMU `-kernel kernel.img`).
 */

ENTRY(_start)

PHDRS
{
    text   PT_LOAD FLAGS(5); /* R_X */
    rodata PT_LOAD FLAGS(4); /* R__ */
    data   PT_LOAD FLAGS(6); /* RW_ */
}

SECTIONS
{
    /* Standard BCM2835 32-bit kernel entry address (32 KiB) */
    . = 0x00008000;
    __image_start = .;

    .text : ALIGN(4)
    {
        KEEP(*(.text.boot))
        KEEP(*(.text.vectors))
        *(.text .text.*)
    } :text

    .rodata : ALIGN(8)
    {
        *(.rodata .rodata.*)
    } :rodata

    .data : ALIGN(8)
    {
        *(.data .data.*)
    } :data

    . = ALIGN(8);
    __image_load_end = .;

    .bss (NOLOAD) : ALIGN(8)
    {
        __bss_start = .;
        *(.bss .bss.*)
        *(COMMON)
        . = ALIGN(8);
        __bss_end = .;
    } :data

    /* 128 KiB 16-byte-aligned Supervisor stack (AAPCS hard-float + TLS 1.3 headroom) */
    .stack (NOLOAD) : ALIGN(16)
    {
        __stack_bottom = .;
        . += 128K;
        . = ALIGN(16);
        __stack_top = .;
    } :data

    /* Dynamic kernel heap begins immediately above the boot stack */
    . = ALIGN(16);
    __heap_start = .;

    /DISCARD/ :
    {
        *(.comment)
        *(.note*)
        *(.ARM.exidx*)
        *(.ARM.extab*)
        *(.eh_frame*)
    }
}
