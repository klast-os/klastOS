// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors
//
// x86-64 interrupt/exception entry stubs for KlastOS.
//
// Layout produced by every stub before jumping to the common path:
//   [vector (u64)] [error_code (u64)] [CPU frame: rip, cs, rflags, (rsp, ss)]
// The common path pushes all 15 general-purpose registers, then calls the
// Rust dispatchers `exception_dispatch` / `irq_dispatch` with
//   rdi = vector, rsi = pointer to the saved register frame.

.section .text

// ---- CPU exception stubs (vectors 0..31) ----
// Vectors 8, 10, 11, 12, 13, 14, 17, 21, 29, 30 push a hardware error code.
.macro EXC n, has_err
.global exc_stub_\n
exc_stub_\n:
.if \has_err
    push \n
.else
    push 0
    push \n
.endif
    jmp exc_common
.endm

EXC 0, 0
EXC 1, 0
EXC 2, 0
EXC 3, 0
EXC 4, 0
EXC 5, 0
EXC 6, 0
EXC 7, 0
EXC 8, 1
EXC 9, 0
EXC 10, 1
EXC 11, 1
EXC 12, 1
EXC 13, 1
EXC 14, 1
EXC 15, 0
EXC 16, 0
EXC 17, 1
EXC 18, 0
EXC 19, 0
EXC 20, 0
EXC 21, 1
EXC 22, 0
EXC 23, 0
EXC 24, 0
EXC 25, 0
EXC 26, 0
EXC 27, 0
EXC 28, 0
EXC 29, 1
EXC 30, 1
EXC 31, 0

// ---- Hardware IRQ stubs (vectors 32..47) ----
.macro IRQ n
.global irq_stub_\n
irq_stub_\n:
    push 0
    push (\n + 32)
    jmp irq_common
.endm

IRQ 0
IRQ 1
IRQ 2
IRQ 3
IRQ 4
IRQ 5
IRQ 6
IRQ 7
IRQ 8
IRQ 9
IRQ 10
IRQ 11
IRQ 12
IRQ 13
IRQ 14
IRQ 15

// ---- Spurious/unused vector stub: EOI both PICs and return ----
.global spurious_stub
spurious_stub:
    push 0
    push 0
    mov al, 0x20
    out 0xA0, al
    out 0x20, al
    add rsp, 16
    iretq

// ---- Common paths ----
.macro SAVE_REGS
    push rax
    push rbx
    push rcx
    push rdx
    push rsi
    push rdi
    push rbp
    push r8
    push r9
    push r10
    push r11
    push r12
    push r13
    push r14
    push r15
.endm

.macro RESTORE_REGS
    pop r15
    pop r14
    pop r13
    pop r12
    pop r11
    pop r10
    pop r9
    pop r8
    pop rbp
    pop rdi
    pop rsi
    pop rdx
    pop rcx
    pop rbx
    pop rax
.endm

exc_common:
    SAVE_REGS
    mov rdi, [rsp + 15*8]      // vector
    mov rsi, rsp                // saved register frame
    call exception_dispatch
    jmp restore_and_iret

irq_common:
    SAVE_REGS
    mov rdi, [rsp + 15*8]      // vector (32..47)
    mov rsi, rsp
    call irq_dispatch

restore_and_iret:
    RESTORE_REGS
    add rsp, 16                 // drop vector + error code
    iretq

// ---- Stub address tables consumed by Rust at IDT setup ----
.section .rodata
.align 8
.global exc_stub_table
exc_stub_table:
    .quad exc_stub_0, exc_stub_1, exc_stub_2, exc_stub_3
    .quad exc_stub_4, exc_stub_5, exc_stub_6, exc_stub_7
    .quad exc_stub_8, exc_stub_9, exc_stub_10, exc_stub_11
    .quad exc_stub_12, exc_stub_13, exc_stub_14, exc_stub_15
    .quad exc_stub_16, exc_stub_17, exc_stub_18, exc_stub_19
    .quad exc_stub_20, exc_stub_21, exc_stub_22, exc_stub_23
    .quad exc_stub_24, exc_stub_25, exc_stub_26, exc_stub_27
    .quad exc_stub_28, exc_stub_29, exc_stub_30, exc_stub_31

.align 8
.global irq_stub_table
irq_stub_table:
    .quad irq_stub_0, irq_stub_1, irq_stub_2, irq_stub_3
    .quad irq_stub_4, irq_stub_5, irq_stub_6, irq_stub_7
    .quad irq_stub_8, irq_stub_9, irq_stub_10, irq_stub_11
    .quad irq_stub_12, irq_stub_13, irq_stub_14, irq_stub_15

.global spurious_stub_addr
spurious_stub_addr:
    .quad spurious_stub
