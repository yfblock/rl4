.macro SAVE_REGS
    sub sp, sp, #296
    stp x0,  x1,  [sp, #0]
    stp x2,  x3,  [sp, #16]
    stp x4,  x5,  [sp, #32]
    stp x6,  x7,  [sp, #48]
    stp x8,  x9,  [sp, #64]
    stp x10, x11, [sp, #80]
    stp x12, x13, [sp, #96]
    stp x14, x15, [sp, #112]
    stp x16, x17, [sp, #128]
    stp x18, x19, [sp, #144]
    stp x20, x21, [sp, #160]
    stp x22, x23, [sp, #176]
    stp x24, x25, [sp, #192]
    stp x26, x27, [sp, #208]
    stp x28, x29, [sp, #224]
    str x30,      [sp, #240]

    mrs x0, sp_el0
    str x0, [sp, #248]
    mrs x0, elr_el1
    str x0, [sp, #256]
    mrs x0, spsr_el1
    str x0, [sp, #264]
    mrs x0, esr_el1
    str x0, [sp, #272]
    mrs x0, far_el1
    str x0, [sp, #280]
.endm

.macro RESTORE_REGS
    ldr x0, [sp, #248]
    msr sp_el0, x0
    ldr x0, [sp, #256]
    msr elr_el1, x0
    ldr x0, [sp, #264]
    msr spsr_el1, x0

    ldp x0,  x1,  [sp, #0]
    ldp x2,  x3,  [sp, #16]
    ldp x4,  x5,  [sp, #32]
    ldp x6,  x7,  [sp, #48]
    ldp x8,  x9,  [sp, #64]
    ldp x10, x11, [sp, #80]
    ldp x12, x13, [sp, #96]
    ldp x14, x15, [sp, #112]
    ldp x16, x17, [sp, #128]
    ldp x18, x19, [sp, #144]
    ldp x20, x21, [sp, #160]
    ldp x22, x23, [sp, #176]
    ldp x24, x25, [sp, #192]
    ldp x26, x27, [sp, #208]
    ldp x28, x29, [sp, #224]
    ldr x30,      [sp, #240]

    add sp, sp, #296
.endm

// Vector table: each entry is 128 bytes, only branch instructions here
.section .text
.align 11
.global vectors
vectors:
    // Current EL with SP_EL0 (unused)
    .align 7
    b .Lunhandled
    .align 7
    b .Lunhandled
    .align 7
    b .Lunhandled
    .align 7
    b .Lunhandled

    // Current EL with SP_ELx (kernel traps)
    .align 7
    b .Lhandle_sync_currel
    .align 7
    b .Lhandle_irq_currel
    .align 7
    b .Lunhandled
    .align 7
    b .Lunhandled

    // Lower EL, AArch64 (user traps)
    .align 7
    b .Lhandle_sync_lower
    .align 7
    b .Lhandle_irq_lower
    .align 7
    b .Lunhandled
    .align 7
    b .Lunhandled

    // Lower EL, AArch32 (unsupported)
    .align 7
    b .Lunhandled
    .align 7
    b .Lunhandled
    .align 7
    b .Lunhandled
    .align 7
    b .Lunhandled

// --- Handlers outside vector table ---

.Lhandle_sync_currel:
    SAVE_REGS
    mov x0, sp
    bl trap_handler
    RESTORE_REGS
    eret

.Lhandle_irq_currel:
    SAVE_REGS
    mov x1, #0xFFFF
    str x1, [sp, #272]
    mov x0, sp
    bl trap_handler
    RESTORE_REGS
    eret

.Lhandle_sync_lower:
    SAVE_REGS
    mrs x1, esr_el1
    lsr x2, x1, #26
    cmp x2, #0x15
    b.ne .Llower_sync_trap
    // SVC from user
    mov x0, sp
    bl syscall_handler
    RESTORE_REGS
    eret

.Llower_sync_trap:
    mov x0, sp
    bl trap_handler
    RESTORE_REGS
    eret

.Lhandle_irq_lower:
    SAVE_REGS
    mov x1, #0xFFFF
    str x1, [sp, #272]
    mov x0, sp
    bl trap_handler
    RESTORE_REGS
    eret

.Lunhandled:
    wfe
    b .Lunhandled
