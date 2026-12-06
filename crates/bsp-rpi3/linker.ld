/* SPDX-License-Identifier: GPL-3.0-only
 * Copyright (C) 2026 KlastOS Contributors
 *
 * Linker script for KlastOS on BCM2837 (Raspberry Pi Zero 2 W / Pi 3B+ / QEMU raspi3b).
 *
 * Memory Map & Boot Compatibility:
 * - Physical Raspberry Pi 64-bit GPU firmware (`start.elf` with `arm_64bit=1`) loads
 *   `kernel8.img` at physical address 0x80000 (512 KiB) and enters at EL2.
 * - QEMU `qemu-system-aarch64 -M raspi3b` loads both ELF and raw `kernel8.img` images
 *   at physical address 0x80000.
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
    /* Standard BCM2837 64-bit kernel8.img entry address (512 KiB) */
    . = 0x00080000;
    __image_start = .;

    .text : ALIGN(16)
    {
        KEEP(*(.text.boot))
        KEEP(*(.text.vectors))
        *(.text .text.*)
    } :text

    .rodata : ALIGN(16)
    {
        *(.rodata .rodata.*)
    } :rodata

    .data : ALIGN(16)
    {
        *(.data .data.*)
    } :data

    . = ALIGN(16);
    __image_load_end = .;

    .bss (NOLOAD) : ALIGN(16)
    {
        __bss_start = .;
        *(.bss .bss.*)
        *(COMMON)
        . = ALIGN(16);
        __bss_end = .;
    } :data

    /* 128 KiB 16-byte-aligned EL1h kernel stack */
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
        *(.eh_frame*)
    }
}
