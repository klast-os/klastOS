/* SPDX-License-Identifier: GPL-3.0-only
 * Copyright (C) 2026 KlastOS Contributors
 *
 * Linker script for KlastOS on Orange Pi RV2 (SpacemiT K1 RV64GCV) & QEMU `riscv64 -machine virt`.
 *
 * Memory Map & OpenSBI / U-Boot Compatibility:
 * - Physical DRAM begins at `0x8000_0000` (with OpenSBI M-mode firmware occupying
 *   `0x8000_0000 .. 0x8020_0000`).
 * - Both QEMU `riscv64 -machine virt -bios default -kernel klastos-rv2.bin` and Orange Pi RV2
 *   U-Boot (`fatload mmc 0:1 0x80200000 klastos-rv2.bin; go 0x80200000` / `booti`) load the
 *   S-mode kernel image at physical address `0x8020_0000` and enter `_start(hart_id, dtb_ptr)`.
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
    /* Standard RISC-V S-mode kernel payload entry address above OpenSBI (0x8020_0000) */
    . = 0x80200000;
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
        *(.sdata .sdata.*)
    } :data

    . = ALIGN(16);
    __image_load_end = .;

    .bss (NOLOAD) : ALIGN(16)
    {
        __bss_start = .;
        *(.sbss .sbss.*)
        *(.bss .bss.*)
        *(COMMON)
        . = ALIGN(16);
        __bss_end = .;
    } :data

    /* 128 KiB 16-byte-aligned S-mode kernel stack */
    .stack (NOLOAD) : ALIGN(16)
    {
        __stack_bottom = .;
        . += 128K;
        . = ALIGN(16);
        __stack_top = .;
    } :data

    /* Dynamic kernel heap begins immediately above the S-mode boot stack */
    . = ALIGN(16);
    __heap_start = .;

    /DISCARD/ :
    {
        *(.comment)
        *(.note*)
        *(.eh_frame*)
    }
}
