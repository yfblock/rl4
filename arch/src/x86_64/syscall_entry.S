# SYSCALL entry point.
#
# CPU state on entry:
#   RCX = user RIP       (saved by CPU)
#   R11 = user RFLAGS    (saved by CPU)
#   RAX = syscall number
#   RDI, RSI, RDX, R10, R8, R9 = arguments
#   RSP = user RSP       (NOT changed by CPU)
#
# Builds a TrapFrame matching rl4_arch::idt::TrapFrame layout, then calls
# syscall_handler(frame: &mut TrapFrame) in Rust.

.section .text
.global syscall_entry
.type syscall_entry, @function
syscall_entry:
    # Save user RSP, load kernel stack
    movq %rsp, saved_user_rsp(%rip)
    movq kernel_stack_top_var(%rip), %rsp

    # Build iret-style tail: ss, rsp, rflags, cs, rip
    pushq $0x1B                     # ss  (user data 0x18 | RPL3)
    pushq saved_user_rsp(%rip)      # rsp
    pushq %r11                      # rflags (CPU saved user RFLAGS in R11)
    pushq $0x23                     # cs  (user code 0x20 | RPL3)
    pushq %rcx                      # rip (CPU saved user RIP in RCX)

    pushq $0                        # error_code placeholder
    pushq %rax                      # int_no = syscall number

    # Save general-purpose registers
    pushq %rax
    pushq %rbx
    pushq %rcx
    pushq %rdx
    pushq %rsi
    pushq %rdi
    pushq %rbp
    pushq %r8
    pushq %r9
    pushq %r10
    pushq %r11
    pushq %r12
    pushq %r13
    pushq %r14
    pushq %r15

    cld
    movq %rsp, %rdi
    call syscall_handler

    # Restore general-purpose registers
    popq %r15
    popq %r14
    popq %r13
    popq %r12
    popq %r11
    popq %r10
    popq %r9
    popq %r8
    popq %rbp
    popq %rdi
    popq %rsi
    popq %rdx
    popq %rcx
    popq %rbx
    popq %rax

    addq $16, %rsp                  # skip int_no and error_code

    # Restore user state for sysretq:
    #   RCX <- user RIP,  R11 <- user RFLAGS,  RSP <- user RSP
    popq %rcx
    addq $8, %rsp                   # skip cs
    popq %r11
    popq %rsp                       # restores user RSP (skips ss implicitly)

    sysretq

# 16 KiB kernel stack for syscall handling
.section .bss
.align 16
syscall_kernel_stack: .space 4096 * 4
.global syscall_kernel_stack_top
syscall_kernel_stack_top:

.align 8
.global kernel_stack_top_var
kernel_stack_top_var: .space 8

saved_user_rsp: .space 8
