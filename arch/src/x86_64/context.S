# switch_context(old_rsp: *mut u64, new_rsp: u64)
# System V AMD64 ABI: old_rsp in %rdi, new_rsp in %rsi
#
# Saves callee-saved registers onto the current stack, stores %rsp into *old_rsp,
# loads new_rsp into %rsp, restores callee-saved registers, and returns into the
# new thread via `ret` (which pops the saved %rip from the new stack).

.section .text
.global switch_context
.type switch_context, @function
switch_context:
    pushq %rbp
    pushq %rbx
    pushq %r12
    pushq %r13
    pushq %r14
    pushq %r15

    movq %rsp, (%rdi)
    movq %rsi, %rsp

    popq %r15
    popq %r14
    popq %r13
    popq %r12
    popq %rbx
    popq %rbp
    retq

# Trampoline for newly created threads.
# switch_context ret's here; we enable interrupts, then ret into the actual entry fn.
.global thread_entry_stub
.type thread_entry_stub, @function
thread_entry_stub:
    sti
    retq
