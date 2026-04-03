.section .text
.align 4
.global trap_entry
trap_entry:
    # Swap SP and sscratch.
    # If sscratch != 0 (from U-mode): SP = kernel_sp, sscratch = user_sp
    # If sscratch == 0 (from S-mode): SP = 0, sscratch = kernel_sp
    csrrw sp, sscratch, sp
    bnez sp, .Lsave_regs

    # From S-mode: swap back to get kernel SP
    csrrw sp, sscratch, sp

.Lsave_regs:
    addi sp, sp, -288

    sd x0,   0(sp)
    sd x1,   8(sp)
    # x2 (sp) saved separately below
    sd x3,  24(sp)
    sd x4,  32(sp)
    sd x5,  40(sp)
    sd x6,  48(sp)
    sd x7,  56(sp)
    sd x8,  64(sp)
    sd x9,  72(sp)
    sd x10, 80(sp)
    sd x11, 88(sp)
    sd x12, 96(sp)
    sd x13, 104(sp)
    sd x14, 112(sp)
    sd x15, 120(sp)
    sd x16, 128(sp)
    sd x17, 136(sp)
    sd x18, 144(sp)
    sd x19, 152(sp)
    sd x20, 160(sp)
    sd x21, 168(sp)
    sd x22, 176(sp)
    sd x23, 184(sp)
    sd x24, 192(sp)
    sd x25, 200(sp)
    sd x26, 208(sp)
    sd x27, 216(sp)
    sd x28, 224(sp)
    sd x29, 232(sp)
    sd x30, 240(sp)
    sd x31, 248(sp)

    # Save original SP: from sscratch if U-mode, or sp+288 if S-mode
    csrr t0, sstatus
    andi t1, t0, 0x100      # SPP bit
    bnez t1, .Lsp_from_s
    # From U-mode: user SP is in sscratch
    csrr t0, sscratch
    sd t0, 16(sp)
    j .Lsp_done
.Lsp_from_s:
    addi t0, sp, 288
    sd t0, 16(sp)
.Lsp_done:

    csrr t0, sstatus
    sd t0, 256(sp)
    csrr t0, sepc
    sd t0, 264(sp)
    csrr t0, scause
    sd t0, 272(sp)
    csrr t0, stval
    sd t0, 280(sp)

    # Check if ecall from U-mode (scause == 8)
    ld t0, 272(sp)
    li t1, 8
    beq t0, t1, .Lecall

    mv a0, sp
    call trap_handler
    j .Ltrap_ret

.Lecall:
    ld t0, 264(sp)
    addi t0, t0, 4
    sd t0, 264(sp)
    mv a0, sp
    call syscall_handler

.Ltrap_ret:
    ld t0, 256(sp)
    csrw sstatus, t0
    ld t0, 264(sp)
    csrw sepc, t0

    ld x1,   8(sp)
    ld x3,  24(sp)
    ld x4,  32(sp)
    ld x5,  40(sp)
    ld x6,  48(sp)
    ld x7,  56(sp)
    ld x8,  64(sp)
    ld x9,  72(sp)
    ld x10, 80(sp)
    ld x11, 88(sp)
    ld x12, 96(sp)
    ld x13, 104(sp)
    ld x14, 112(sp)
    ld x15, 120(sp)
    ld x16, 128(sp)
    ld x17, 136(sp)
    ld x18, 144(sp)
    ld x19, 152(sp)
    ld x20, 160(sp)
    ld x21, 168(sp)
    ld x22, 176(sp)
    ld x23, 184(sp)
    ld x24, 192(sp)
    ld x25, 200(sp)
    ld x26, 208(sp)
    ld x27, 216(sp)
    ld x28, 224(sp)
    ld x29, 232(sp)
    ld x30, 240(sp)
    ld x31, 248(sp)

    # Check SPP: if returning to U-mode, restore sscratch
    ld t0, 256(sp)        # sstatus (saved)
    andi t0, t0, 0x100    # SPP
    bnez t0, .Lret_to_s

    # Returning to U-mode: set sscratch = kernel_sp, sp = user_sp
    ld t0, 16(sp)         # saved user sp
    addi sp, sp, 288
    csrw sscratch, sp     # save kernel sp
    mv sp, t0             # restore user sp
    sret

.Lret_to_s:
    # Returning to S-mode: sp = kernel sp (just pop frame)
    addi sp, sp, 288
    sret
