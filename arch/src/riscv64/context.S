.section .text
.global switch_context
# switch_context(old_sp: *mut u64, new_sp: u64)
# a0 = &old_sp, a1 = new_sp
switch_context:
    # Save callee-saved registers on current stack
    addi sp, sp, -112
    sd ra,  0(sp)
    sd s0,  8(sp)
    sd s1, 16(sp)
    sd s2, 24(sp)
    sd s3, 32(sp)
    sd s4, 40(sp)
    sd s5, 48(sp)
    sd s6, 56(sp)
    sd s7, 64(sp)
    sd s8, 72(sp)
    sd s9, 80(sp)
    sd s10, 88(sp)
    sd s11, 96(sp)

    # Save current sp
    sd sp, 0(a0)

    # Switch to new sp
    mv sp, a1

    # Restore callee-saved registers
    ld ra,  0(sp)
    ld s0,  8(sp)
    ld s1, 16(sp)
    ld s2, 24(sp)
    ld s3, 32(sp)
    ld s4, 40(sp)
    ld s5, 48(sp)
    ld s6, 56(sp)
    ld s7, 64(sp)
    ld s8, 72(sp)
    ld s9, 80(sp)
    ld s10, 88(sp)
    ld s11, 96(sp)

    addi sp, sp, 112
    ret

.global thread_entry_stub
thread_entry_stub:
    csrsi sstatus, 2   # set SIE
    jr s0              # jump to entry stored in s0
