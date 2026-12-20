/* SPDX-License-Identifier: GPL-3.0-only
 * Copyright (C) 2026 KlastOS Contributors
 *
 * Linker script for KlastOS on x86-64 legacy BIOS PCs booted via the Limine protocol.
 *
 * Limine loads each PT_LOAD segment at its physical address (p_paddr, computed here via
 * AT() as vaddr - KERNEL_VIRT, starting at 1 MiB) and maps the higher-half virtual
 * addresses (0xFFFFFFFF80000000+) onto them, then jumps to the 64-bit `_start` entry.
 *
 * The `.limine_reqs` output section holds the Limine boot-protocol request statics;
 * the bootloader locates them by scanning the kernel ELF's section headers for a
 * section named exactly `.limine_reqs`, so it is kept as its own output section.
 */

OUTPUT_FORMAT(elf64-x86-64)
ENTRY(_start)

KERNEL_VIRT = 0xFFFFFFFF80000000;
KERNEL_PHYS = 0x00100000;

PHDRS
{
    text   PT_LOAD FLAGS(5); /* R_X */
    rodata PT_LOAD FLAGS(4); /* R__ */
    data   PT_LOAD FLAGS(6); /* RW_ */
}

SECTIONS
{
    . = KERNEL_VIRT + KERNEL_PHYS;
    __image_start = .;

    .text : AT(ADDR(.text) - KERNEL_VIRT)
    {
        *(.text .text.*)
    } :text

    . = ALIGN(0x1000);
    .rodata : AT(ADDR(.rodata) - KERNEL_VIRT)
    {
        *(.rodata .rodata.*)
    } :rodata

    /* Limine locates boot-protocol requests inside writable loadable segments bounded by
     * RequestsStartMarker (.limine_reqs_start) and RequestsEndMarker (.limine_reqs_end),
     * and writes response pointers into their UnsafeCell fields before entering `_start`. */
    . = ALIGN(0x1000);
    .data : AT(ADDR(.data) - KERNEL_VIRT)
    {
        . = ALIGN(8);
        KEEP(*(.limine_reqs_start))
        KEEP(*(.limine_reqs))
        KEEP(*(.limine_reqs_end))
        *(.data .data.*)
    } :data

    . = ALIGN(0x1000);
    .bss (NOLOAD) : AT(ADDR(.bss) - KERNEL_VIRT)
    {
        __bss_start = .;
        *(.bss .bss.*)
        *(COMMON)
        . = ALIGN(16);
        __bss_end = .;
    } :data

    /* 256 KiB 16-byte-aligned long-mode kernel stack */
    . = ALIGN(0x1000);
    .stack (NOLOAD) : AT(ADDR(.stack) - KERNEL_VIRT)
    {
        __stack_bottom = .;
        . += 256K;
        . = ALIGN(16);
        __stack_top = .;
    } :data

    /DISCARD/ :
    {
        *(.eh_frame*)
        *(.note*)
        *(.comment)
    }
}
