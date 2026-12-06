// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors
//
// Low-level ARMv6K / ARMv7-A entry point and exception vector table for KlastOS.
//
// Boot flow:
//   1. Masks IRQ + FIQ and parks any non-zero core (MPIDR != 0).
//   2. Self-relocates if loaded at an address different from `__image_start` (0x8000):
//      - Physical Raspberry Pi GPU firmware (`start.elf`) loads `kernel.img` at 0x8000.
//      - QEMU `-M raspi0` / `-M raspi1ap` loads raw `kernel.img` binaries at 0x10000
//        (and ELF images at 0x8000). Self-relocation allows the exact same `kernel.img`
//        to boot identically on real SD cards and QEMU `-M raspi0` / `-M raspi1ap`.
//   3. Configures SVC mode stack (`__stack_top`, 16-byte aligned).
//   4. Installs `_exception_vectors` in CP15 VBAR (`c12, c0, 0`) with low-vectors enabled.
//   5. Enables VFPv2 coprocessors (CP10/CP11 + FPEXC.EN) required by `eabihf` targets.
//   6. Zeroes `.bss` (`[__bss_start, __bss_end)`).
//   7. Branches to Rust `kmain(r0, r1, r2)`.

.syntax unified
.arm
.fpu vfpv2

.section .text.boot, "ax", %progbits
.global _start
.type _start, %function

_start:
    cpsid   if                          @ Disable IRQ and FIQ during early boot

    @ Park secondary CPU cores on ARMv7-A SMP systems.
    @ Note: On ARM1176JZF-S (uniprocessor ARMv6), `c0, c0, 5` aliases to MIDR
    @ (0x410FB767, bit 31 = 0), whereas ARMv7 Multiprocessing Extensions always
    @ set MPIDR bit 31 = 1 (0x80000000).
    mrc     p15, 0, r3, c0, c0, 5
    tst     r3, #0x80000000
    beq     .Lprimary_core
    ands    r3, r3, #3
    bne     .Lpark

.Lprimary_core:

    @ Preserve firmware boot registers (r0=0, r1=machine_id, r2=atags_or_dtb_ptr)
    mov     r9, r0
    mov     r10, r1
    mov     r11, r2

    @ Ensure Supervisor (SVC 0x13) mode if not entered in HYP (0x1A) mode
    mrs     r3, cpsr
    and     r4, r3, #0x1f
    cmp     r4, #0x1a
    beq     .Lcheck_reloc
    bic     r3, r3, #0x1f
    orr     r3, r3, #0xd3               @ SVC mode (0x13) | IRQ mask (0x80) | FIQ mask (0x40)
    msr     cpsr_c, r3

.Lcheck_reloc:
    adr     r4, _start                  @ Actual physical address where _start was loaded
    ldr     r5, .Limage_start           @ Link-time address (__image_start = 0x8000)
    cmp     r4, r5
    beq     .Lrelocated

    ldr     r6, .Limage_load_end        @ Link-time end of initialized sections
    blo     .Lcopy_backward             @ Runtime < Link: copy descending to avoid overlap

.Lcopy_forward:                         @ Runtime > Link (e.g. QEMU 0x10000 -> 0x8000)
    @ Copy the first 512 bytes (_start + relocator + literal pool) to 0x8000,
    @ synchronize I/D caches, and jump down to 0x80xx before `r5` can reach
    @ the runtime load address (0x10000) when kernel.img exceeds 32 KiB.
    add     r8, r5, #512
    cmp     r8, r6
    movhi   r8, r6
1:
    cmp     r5, r8
    bhs     2f
    ldr     r7, [r4], #4
    str     r7, [r5], #4
    b       1b
2:
    mov     r3, #0
    mcr     p15, 0, r3, c7, c10, 0      @ Clean entire data cache (ARMv6)
    mcr     p15, 0, r3, c7, c10, 4      @ Data Synchronization Barrier (ARMv6)
    mcr     p15, 0, r3, c7, c5, 0       @ Invalidate entire instruction cache (ARMv6)
    mcr     p15, 0, r3, c7, c5, 4       @ Flush Prefetch Buffer / ISB (ARMv6)
    ldr     pc, .Lcopy_forward_cont_addr

.Lcopy_forward_cont:
    cmp     r5, r6
    bhs     .Lflush_caches
    ldr     r7, [r4], #4
    str     r7, [r5], #4
    b       .Lcopy_forward_cont

.Lcopy_backward:                        @ Runtime < Link
    sub     r8, r6, r5
    add     r4, r4, r8
1:
    cmp     r6, r5
    bls     .Lflush_caches
    ldr     r7, [r4, #-4]!
    str     r7, [r6, #-4]!
    b       1b

.Lflush_caches:
    mov     r3, #0
    mcr     p15, 0, r3, c7, c10, 0      @ Clean entire data cache (ARMv6)
    mcr     p15, 0, r3, c7, c10, 4      @ Data Synchronization Barrier (ARMv6)
    mcr     p15, 0, r3, c7, c5, 0       @ Invalidate entire instruction cache (ARMv6)
    mcr     p15, 0, r3, c7, c5, 4       @ Flush Prefetch Buffer / ISB (ARMv6)
    ldr     pc, .Lrelocated_entry       @ Jump to linked virtual/physical address

.Lrelocated:
    @ Establish 16-byte-aligned kernel SVC stack
    ldr     sp, .Lstack_top

    @ Clear SCTLR.V (bit 13) so low vectors + CP15 VBAR are used, then set VBAR
    mrc     p15, 0, r3, c1, c0, 0
    bic     r3, r3, #(1 << 13)
    mcr     p15, 0, r3, c1, c0, 0
    ldr     r3, .Lvectors_addr
    mcr     p15, 0, r3, c12, c0, 0      @ Write VBAR (ARMv6K Security Ext / ARMv7-A)

    @ Enable VFPv2 coprocessors CP10 and CP11 for hard-float (`eabihf`) codegen
    mrc     p15, 0, r3, c1, c0, 2       @ Read CPACR
    orr     r3, r3, #0x00f00000         @ Full access (0b11) for CP10 & CP11
    mcr     p15, 0, r3, c1, c0, 2       @ Write CPACR
    mov     r3, #0
    mcr     p15, 0, r3, c7, c5, 4       @ Flush Prefetch Buffer (ISB)
    mov     r3, #0x40000000             @ FPEXC.EN bit
    vmsr    fpexc, r3

    @ Zero the .bss section ([__bss_start, __bss_end) is 8-byte aligned in linker.ld)
    ldr     r4, .Lbss_start
    ldr     r5, .Lbss_end
    mov     r6, #0
.Lbss_loop:
    cmp     r4, r5
    bhs     .Lenter_rust
    str     r6, [r4], #4
    b       .Lbss_loop

.Lenter_rust:
    mov     r0, r9
    mov     r1, r10
    mov     r2, r11
    bl      kmain

.Lpark:
    cpsid   if
1:
    wfe
    b       1b

.align 2
.Limage_start:      .word __image_start
.Limage_load_end:   .word __image_load_end
.Lcopy_forward_cont_addr: .word .Lcopy_forward_cont
.Lrelocated_entry:  .word .Lrelocated
.Lstack_top:        .word __stack_top
.Lbss_start:        .word __bss_start
.Lbss_end:          .word __bss_end
.Lvectors_addr:     .word _exception_vectors

@ ============================================================================
@ ARM Exception Vector Table (32-byte aligned for CP15 VBAR)
@ ============================================================================
.section .text.vectors, "ax", %progbits
.balign 32
.global _exception_vectors
_exception_vectors:
    ldr     pc, .Lvec_reset
    ldr     pc, .Lvec_undef
    ldr     pc, .Lvec_svc
    ldr     pc, .Lvec_pabt
    ldr     pc, .Lvec_dabt
    ldr     pc, .Lvec_unused
    ldr     pc, .Lvec_irq
    ldr     pc, .Lvec_fiq

.Lvec_reset:    .word _start
.Lvec_undef:    .word _exc_undef
.Lvec_svc:      .word _exc_svc
.Lvec_pabt:     .word _exc_pabt
.Lvec_dabt:     .word _exc_dabt
.Lvec_unused:   .word _exc_unused
.Lvec_irq:      .word _exc_irq
.Lvec_fiq:      .word _exc_fiq

@ Common exception marshaling stub -> calls `arm_exception_dispatch(&ExceptionFrame)`
.macro EXCEPTION_STUB label, kind_id, lr_adjust
\label:
    cpsid   if
    sub     lr, lr, #\lr_adjust
    @ Switch back to SVC stack while capturing faulting LR and SPSR
    ldr     sp, =__stack_top
    sub     sp, sp, #8                  @ Align stack & reserve space
    push    {lr}                        @ Faulting PC / adjusted LR
    mrs     lr, spsr
    push    {lr}                        @ Saved Program Status Register (SPSR)
    mov     lr, #\kind_id
    push    {lr}                        @ Exception kind discriminant
    mrc     p15, 0, lr, c5, c0, 0       @ DFSR (Data Fault Status Register)
    push    {lr}
    mrc     p15, 0, lr, c6, c0, 0       @ DFAR (Data Fault Address Register)
    push    {lr}
    push    {r0-r12}                    @ General-purpose registers r0..r12
    mov     r0, sp                      @ First argument = &ExceptionFrame
    bl      arm_exception_dispatch
1:
    wfe
    b       1b
.endm

EXCEPTION_STUB _exc_undef,  1, 4
EXCEPTION_STUB _exc_svc,    2, 0
EXCEPTION_STUB _exc_pabt,   3, 4
EXCEPTION_STUB _exc_dabt,   4, 8
EXCEPTION_STUB _exc_unused, 5, 0
EXCEPTION_STUB _exc_irq,    6, 4
EXCEPTION_STUB _exc_fiq,    7, 4
