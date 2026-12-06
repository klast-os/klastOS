// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors
//
// Low-level ARMv8-A (AArch64) entry point and EL1 exception vector table for KlastOS
// targeting BCM2837 (Raspberry Pi Zero 2 W / Raspberry Pi 3B+ / QEMU `-M raspi3b`).
//
// Boot flow:
//   1. Masks DAIF interrupts and parks secondary cores (cores 1-3 -> WFE loop),
//      keeping core 0 active.
//   2. Preserves firmware boot registers x0..x3 (x0 = DTB physical address).
//   3. Drops cleanly from EL3 -> EL2 -> EL1 (or EL2 -> EL1) with AArch64 execution
//      state enabled in HCR_EL2 and EL1 timer/FP access unlocked.
//   4. Self-relocates if loaded away from `__image_start` (0x80000).
//   5. Configures 16-byte-aligned SP_EL1 (`__stack_top`), enables NEON/FP in CPACR_EL1,
//      and installs 2048-byte-aligned `_exception_vectors` in VBAR_EL1.
//   6. Zeroes `.bss` (`[__bss_start, __bss_end)`).
//   7. Branches to Rust `kmain(dtb_ptr, x1, x2, x3)`.

.section .text.boot, "ax", %progbits
.global _start
.type _start, %function

_start:
    msr     daifset, #0xf               // Mask Debug, SError, IRQ, and FIQ

    // Park secondary CPU cores (cores 1-3); only core 0 proceeds to boot KlastOS.
    mrs     x4, mpidr_el1
    and     x4, x4, #0xff
    cbnz    x4, .Lpark

    // Preserve boot registers passed by VideoCore firmware / QEMU
    mov     x19, x0
    mov     x20, x1
    mov     x21, x2
    mov     x22, x3

    // Check current Exception Level (CurrentEL bits [3:2])
    mrs     x4, CurrentEL
    lsr     x4, x4, #2
    and     x4, x4, #0x3
    cmp     x4, #3
    b.eq    .Lfrom_el3
    cmp     x4, #2
    b.eq    .Lfrom_el2
    b       .Lin_el1

.Lfrom_el3:
    // SCR_EL3: RW=1 (EL2 AArch64), HCE=1, SMD=1, RES1=[5:4], NS=1 -> 0x05b1
    mov     x4, #0x05b1
    msr     scr_el3, x4
    msr     cptr_el3, xzr
    // SPSR_EL3: Mask DAIF (0x3c0) | EL2h (0x9) = 0x03c9
    mov     x4, #0x03c9
    msr     spsr_el3, x4
    adr     x4, .Lfrom_el2
    msr     elr_el3, x4
    eret

.Lfrom_el2:
    // Allow EL1 access to physical counter and timer registers
    mrs     x4, cnthctl_el2
    orr     x4, x4, #0x3                // EL1PCEN | EL1PCTEN
    msr     cnthctl_el2, x4
    msr     cntvoff_el2, xzr

    // Do not trap FP/SIMD in EL2 (CPTR_EL2 RES1 = 0x33ff, TFP bit 10 = 0)
    mov     x4, #0x33ff
    msr     cptr_el2, x4
    msr     hstr_el2, xzr

    // HCR_EL2.RW = 1 (bit 31): EL1 executes in 64-bit AArch64 state
    mov     x4, #(1 << 31)
    msr     hcr_el2, x4

    // Initialize SCTLR_EL1 to architectural ARMv8.0-A reset state (MMU & caches off, LE)
    movz    x4, #0x0800
    movk    x4, #0x30d0, lsl #16
    msr     sctlr_el1, x4

    // SPSR_EL2: Mask DAIF (0x3c0) | EL1h using SP_EL1 (0x5) = 0x03c5
    mov     x4, #0x03c5
    msr     spsr_el2, x4
    adr     x4, .Lin_el1
    msr     elr_el2, x4
    eret

.Lin_el1:
    msr     daifset, #0xf
    msr     spsel, #1                   // Use dedicated SP_EL1 stack pointer

    // Relocate if firmware/loader placed image at an address other than __image_start (0x80000)
    adr     x4, _start
    ldr     x5, =__image_start
    cmp     x4, x5
    b.eq    .Lrelocated

    ldr     x6, =__image_load_end
    b.lo    .Lcopy_backward

.Lcopy_forward:
    // Copy the first 512 bytes of .text.boot to __image_start and branch there first
    // so large images whose destination overlaps the runtime load address never self-overwrite.
    add     x8, x5, #512
    cmp     x8, x6
    csel    x8, x6, x8, hi
1:
    cmp     x5, x8
    b.hs    2f
    ldr     x7, [x4], #8
    str     x7, [x5], #8
    b       1b
2:
    dsb     sy
    ic      iallu
    dsb     sy
    isb
    ldr     x8, =.Lcopy_forward_cont
    br      x8

.Lcopy_forward_cont:
    cmp     x5, x6
    b.hs    .Lflush_icache
    ldr     x7, [x4], #8
    str     x7, [x5], #8
    b       .Lcopy_forward_cont

.Lcopy_backward:
    sub     x8, x6, x5
    add     x4, x4, x8
1:
    cmp     x6, x5
    b.ls    .Lflush_icache
    ldr     x7, [x4, #-8]!
    str     x7, [x6, #-8]!
    b       1b

.Lflush_icache:
    dsb     sy
    ic      iallu
    dsb     sy
    isb
    ldr     x4, =.Lrelocated
    br      x4

.Lrelocated:
    // Establish 16-byte-aligned EL1 stack
    ldr     x4, =__stack_top
    mov     sp, x4

    // Enable FP/NEON in EL1 (CPACR_EL1.FPEN = 0b11 at bits [21:20])
    mov     x4, #(3 << 20)
    msr     cpacr_el1, x4
    isb

    // Install EL1 exception vector table (2048-byte aligned)
    ldr     x4, =_exception_vectors
    msr     vbar_el1, x4
    isb

    // Zero .bss ([__bss_start, __bss_end) is 16-byte aligned in linker.ld)
    ldr     x4, =__bss_start
    ldr     x5, =__bss_end
.Lbss_loop:
    cmp     x4, x5
    b.hs    .Lenter_rust
    stp     xzr, xzr, [x4], #16
    b       .Lbss_loop

.Lenter_rust:
    mov     x0, x19
    mov     x1, x20
    mov     x2, x21
    mov     x3, x22
    bl      kmain

.Lpark:
    msr     daifset, #0xf
1:
    wfe
    b       1b

// ============================================================================
// ARMv8-A EL1 Exception Vector Table (2048-byte aligned, 16 slots x 128 bytes)
// ============================================================================
.section .text.vectors, "ax", %progbits
.balign 2048
.global _exception_vectors

.macro VECTOR_SLOT kind_id
.balign 128
    msr     daifset, #0xf
    sub     sp, sp, #288                // 36 * 8 = 288 bytes (16-byte aligned)
    stp     x0, x1, [sp, #0]
    mov     x0, #\kind_id
    b       _aarch64_exc_common
.endm

_exception_vectors:
    // Current EL with SP0
    VECTOR_SLOT 0
    VECTOR_SLOT 1
    VECTOR_SLOT 2
    VECTOR_SLOT 3
    // Current EL with SPx (EL1h)
    VECTOR_SLOT 4
    VECTOR_SLOT 5
    VECTOR_SLOT 6
    VECTOR_SLOT 7
    // Lower EL using AArch64
    VECTOR_SLOT 8
    VECTOR_SLOT 9
    VECTOR_SLOT 10
    VECTOR_SLOT 11
    // Lower EL using AArch32
    VECTOR_SLOT 12
    VECTOR_SLOT 13
    VECTOR_SLOT 14
    VECTOR_SLOT 15

_aarch64_exc_common:
    stp     x2, x3,   [sp, #16]
    stp     x4, x5,   [sp, #32]
    stp     x6, x7,   [sp, #48]
    stp     x8, x9,   [sp, #64]
    stp     x10, x11, [sp, #80]
    stp     x12, x13, [sp, #96]
    stp     x14, x15, [sp, #112]
    stp     x16, x17, [sp, #128]
    stp     x18, x19, [sp, #144]
    stp     x20, x21, [sp, #160]
    stp     x22, x23, [sp, #176]
    stp     x24, x25, [sp, #192]
    stp     x26, x27, [sp, #208]
    stp     x28, x29, [sp, #224]
    str     x30,      [sp, #240]
    str     x0,       [sp, #248]        // kind_raw
    mrs     x1, esr_el1
    mrs     x2, elr_el1
    stp     x1, x2,   [sp, #256]
    mrs     x1, spsr_el1
    mrs     x2, far_el1
    stp     x1, x2,   [sp, #272]

    mov     x0, sp                      // First argument = &ExceptionFrame
    bl      aarch64_exception_dispatch
1:
    wfe
    b       1b
