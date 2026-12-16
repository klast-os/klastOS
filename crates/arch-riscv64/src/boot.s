/* SPDX-License-Identifier: GPL-3.0-only
 * Copyright (C) 2026 KlastOS Contributors
 *
 * Early RISC-V 64-bit (RV64GC + RVV 1.0) Supervisor-Mode (S-mode) startup assembly
 * for Orange Pi RV2 (SpacemiT K1, octa-core X60) and QEMU `riscv64 -machine virt`.
 *
 * Entry contract (OpenSBI / U-Boot `booti` / `go 0x80200000`):
 *   - Privilege mode : S-mode, MMU off (`satp = 0`)
 *   - `a0` (`x10`)   : Boot `hart_id`
 *   - `a1` (`x11`)   : Physical pointer to Flattened Device Tree (`dtb_ptr`)
 */

.section .text.boot, "ax"
.global _start
.type _start, @function

_start:
    /* 1. Mask supervisor interrupts immediately during early bring-up */
    csrci   sstatus, 2              /* Clear sstatus.SIE (bit 1) */
    csrw    sie, zero
    csrw    sip, zero

    /* 2. Atomic boot-hart lottery: OpenSBI normally enters on a single boot hart
     *    (keeping secondary harts parked in HSM), while raw U-Boot `go` may release
     *    multiple harts. Only the first hart to claim `__boot_hart_claimed` proceeds. */
    la      t2, __boot_hart_claimed
    li      t1, 1
    amoswap.w.aq t0, t1, (t2)
    bnez    t0, .Lsecondary_park

    /* 3. Enable Floating-Point (sstatus.FS, bits 14:13) and RISC-V Vector 1.0
     *    (sstatus.VS, bits 10:9) by setting both fields to `01` (Initial = 0x2200).
     *    Without `sstatus.VS != 0`, executing any RVV 1.0 instruction (`vsetvli`,
     *    `vle8.v`, `vwmacc.vv`, `vredsum.vs`) raises an Illegal Instruction trap! */
    li      t0, 0x6600
    csrc    sstatus, t0
    li      t0, 0x2200
    csrs    sstatus, t0

    /* 4. Install 4-byte-aligned Direct-mode Supervisor Trap Vector (`stvec`) */
    la      t0, _riscv64_trap_vector
    csrw    stvec, t0

    /* 5. Set up the 16-byte-aligned 128 KiB S-mode kernel stack */
    la      sp, __stack_top
    andi    sp, sp, -16

    /* 6. Zero `.bss` (`[__bss_start, __bss_end)`) while preserving `a0` and `a1` */
    la      t0, __bss_start
    la      t1, __bss_end
.Lbss_loop:
    bgeu    t0, t1, .Lbss_done
    sd      zero, 0(t0)
    addi    t0, t0, 8
    j       .Lbss_loop
.Lbss_done:

    fence   iorw, iorw

    /* 7. Jump into Rust: `kmain(hart_id: usize, dtb_ptr: usize) -> !` */
    call    kmain

.Lsecondary_park:
    wfi
    j       .Lsecondary_park


/* ============================================================================
 * Supervisor Trap Vector (`stvec`, Direct Mode — 4-byte aligned)
 *
 * Pushes a 288-byte (`36 * 8`) `ExceptionFrame` onto the S-mode stack:
 *   offset   0..248 : regs[0..32] (`x0`..`x31`, with `regs[2]` = pre-trap `sp`)
 *   offset 256      : sepc
 *   offset 264      : sstatus
 *   offset 272      : scause
 *   offset 280      : stval
 * ============================================================================ */
.section .text.vectors, "ax"
.balign 4
.global _riscv64_trap_vector
.type _riscv64_trap_vector, @function

_riscv64_trap_vector:
    addi    sp, sp, -288

    sd      zero,   0(sp)
    sd      x1,     8(sp)
    /* x2 (pre-trap sp) saved below after temporaries are free */
    sd      x3,    24(sp)
    sd      x4,    32(sp)
    sd      x5,    40(sp)
    sd      x6,    48(sp)
    sd      x7,    56(sp)
    sd      x8,    64(sp)
    sd      x9,    72(sp)
    sd      x10,   80(sp)
    sd      x11,   88(sp)
    sd      x12,   96(sp)
    sd      x13,  104(sp)
    sd      x14,  112(sp)
    sd      x15,  120(sp)
    sd      x16,  128(sp)
    sd      x17,  136(sp)
    sd      x18,  144(sp)
    sd      x19,  152(sp)
    sd      x20,  160(sp)
    sd      x21,  168(sp)
    sd      x22,  176(sp)
    sd      x23,  184(sp)
    sd      x24,  192(sp)
    sd      x25,  200(sp)
    sd      x26,  208(sp)
    sd      x27,  216(sp)
    sd      x28,  224(sp)
    sd      x29,  232(sp)
    sd      x30,  240(sp)
    sd      x31,  248(sp)

    addi    t0, sp, 288
    sd      t0,    16(sp)

    csrr    t0, sepc
    sd      t0,   256(sp)
    csrr    t1, sstatus
    sd      t1,   264(sp)
    csrr    t2, scause
    sd      t2,   272(sp)
    csrr    t3, stval
    sd      t3,   280(sp)

    mv      a0, sp
    call    riscv64_trap_dispatch

    /* Reload `sepc` and `sstatus` so trap handlers / capability probes can advance `sepc` */
    ld      t0,   256(sp)
    csrw    sepc, t0
    ld      t1,   264(sp)
    csrw    sstatus, t1

    ld      x1,     8(sp)
    ld      x3,    24(sp)
    ld      x4,    32(sp)
    ld      x5,    40(sp)
    ld      x6,    48(sp)
    ld      x7,    56(sp)
    ld      x8,    64(sp)
    ld      x9,    72(sp)
    ld      x10,   80(sp)
    ld      x11,   88(sp)
    ld      x12,   96(sp)
    ld      x13,  104(sp)
    ld      x14,  112(sp)
    ld      x15,  120(sp)
    ld      x16,  128(sp)
    ld      x17,  136(sp)
    ld      x18,  144(sp)
    ld      x19,  152(sp)
    ld      x20,  160(sp)
    ld      x21,  168(sp)
    ld      x22,  176(sp)
    ld      x23,  184(sp)
    ld      x24,  192(sp)
    ld      x25,  200(sp)
    ld      x26,  208(sp)
    ld      x27,  216(sp)
    ld      x28,  224(sp)
    ld      x29,  232(sp)
    ld      x30,  240(sp)
    ld      x31,  248(sp)

    addi    sp, sp, 288
    sret


/* Placed in `.data` (not `.bss`) so zeroing `.bss` never resets the boot lock */
.section .data
.balign 4
__boot_hart_claimed:
    .word 0
