.section .text
.global switch_context
// switch_context(old_sp: *mut u64, new_sp: u64)
// x0 = &old_sp, x1 = new_sp
switch_context:
    // Save callee-saved registers
    sub sp, sp, #112
    stp x19, x20, [sp, #0]
    stp x21, x22, [sp, #16]
    stp x23, x24, [sp, #32]
    stp x25, x26, [sp, #48]
    stp x27, x28, [sp, #64]
    stp x29, x30, [sp, #80]
    // x29=fp, x30=lr

    // Save current sp
    mov x2, sp
    str x2, [x0]

    // Switch stack
    mov sp, x1

    // Restore callee-saved registers
    ldp x19, x20, [sp, #0]
    ldp x21, x22, [sp, #16]
    ldp x23, x24, [sp, #32]
    ldp x25, x26, [sp, #48]
    ldp x27, x28, [sp, #64]
    ldp x29, x30, [sp, #80]

    add sp, sp, #112
    ret

.global thread_entry_stub
thread_entry_stub:
    msr daifclr, #0xf
    br x19              // jump to entry stored in x19
