.section .text.entry
.global _start
_start:
    # a0 = hart id, a1 = dtb address
    # Only boot on hart 0
    bnez a0, .Lpark

    # Set up stack
    la sp, boot_stack_top

    # Clear BSS
    la t0, __bss_start
    la t1, __bss_end
.Lclear_bss:
    bgeu t0, t1, .Lbss_done
    sd zero, 0(t0)
    addi t0, t0, 8
    j .Lclear_bss
.Lbss_done:

    # a0 = hart id, a1 = dtb ptr (pass to kernel_main)
    # We pass dtb_addr as first arg
    mv a0, a1
    call kernel_main

.Lpark:
    wfi
    j .Lpark

.section .bss
.align 16
boot_stack_bottom:
    .space 4096 * 4
.global boot_stack_top
boot_stack_top:
