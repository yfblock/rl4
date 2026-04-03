.section .text.entry
.global _start
_start:
    // x0 = DTB address (passed by QEMU -kernel)
    // Disable all cores except core 0
    mrs x1, mpidr_el1
    and x1, x1, #0xFF
    cbnz x1, .Lpark

    // Check current EL
    mrs x2, CurrentEL
    lsr x2, x2, #2
    cmp x2, #2
    b.ne .Lel1_entry

    // We're in EL2, drop to EL1
    // Set EL1 to be AArch64
    mov x3, #(1 << 31)         // RW=1 (AArch64 for EL1)
    msr hcr_el2, x3

    // Set SPSR_EL2 for return to EL1h
    mov x3, #0x3C5             // D|A|I|F + EL1h
    msr spsr_el2, x3

    adr x3, .Lel1_entry
    msr elr_el2, x3
    eret

.Lel1_entry:
    // Enable FP/NEON at EL1 and EL0
    mov x1, #(3 << 20)
    msr cpacr_el1, x1
    isb

    // Set up stack
    adrp x1, boot_stack_top
    add x1, x1, :lo12:boot_stack_top
    mov sp, x1

    // Clear BSS
    adrp x1, __bss_start
    add x1, x1, :lo12:__bss_start
    adrp x2, __bss_end
    add x2, x2, :lo12:__bss_end
.Lclear_bss:
    cmp x1, x2
    b.ge .Lbss_done
    str xzr, [x1], #8
    b .Lclear_bss
.Lbss_done:

    // x0 still has DTB address, pass to kernel_main
    bl kernel_main

.Lpark:
    wfe
    b .Lpark

.section .bss
.align 16
boot_stack_bottom:
    .space 4096 * 4
.global boot_stack_top
boot_stack_top:
