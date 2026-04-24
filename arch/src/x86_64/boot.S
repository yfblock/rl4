/* Multiboot2 header */
.section .multiboot_header, "aw"
.align 8
multiboot2_header:
    /* Magic number */
    .long 0xE85250D6                /* MULTIBOOT2_HEADER_MAGIC */
    /* Architecture: i386 (0) */
    .long 0                         /* MULTIBOOT_ARCHITECTURE_I386 */
    /* Header length */
    .long multiboot2_header_end - multiboot2_header
    /* Checksum */
    .long -(0xE85250D6 + 0 + (multiboot2_header_end - multiboot2_header))

    /* Information request tag (optional) */
    .align 8
    .word 1                         /* type: information request */
    .word 0                         /* flags: not optional */
    .long 24                        /* size */
    .long 4                         /* request: basic memory info */
    .long 6                         /* request: memory map */
    .long 8                         /* request: framebuffer info */

    /* Address tag (optional - tells bootloader where to load) */
    /* Not needed for ELF, bootloader reads ELF headers */

    /* Entry address tag (optional) */
    /* Not needed for ELF, bootloader reads ELF entry point */

    /* Console flags tag (optional) */
    .align 8
    .word 4                         /* type: console flags */
    .word 0                         /* flags */
    .long 12                        /* size */
    .long 0x2                       /* EGA text support required */

    /* Framebuffer tag (optional - request text mode) */
    .align 8
    .word 5                         /* type: framebuffer */
    .word 0                         /* flags */
    .long 20                        /* size */
    .long 0                         /* width: 0 = no preference */
    .long 0                         /* height: 0 = no preference */
    .long 0                         /* depth: 0 = no preference */

    /* End tag */
    .align 8
    .word 0                         /* type: end */
    .word 0                         /* flags */
    .long 8                         /* size */
multiboot2_header_end:

/* 32-bit boot code: set up page tables and enter long mode */
.section .boot, "ax"
.code32
.global _start
_start:
    cli
    cmp $0x36D76289, %eax
    jne .Lerror

    mov %ebx, %esi

    /* Zero 3 pages of page tables */
    mov $boot_pml4, %edi
    xor %eax, %eax
    mov $(4096 * 3 / 4), %ecx
    rep stosl

    /* PML4[0] -> PDPT */
    mov $(boot_pdpt + 0x03), %eax
    mov %eax, (boot_pml4)

    /* PDPT[0] -> PD */
    mov $(boot_pd + 0x03), %eax
    mov %eax, (boot_pdpt)

    /* PD: identity map first 1 GiB with 2 MiB huge pages */
    mov $boot_pd, %edi
    mov $0x83, %ebx
    mov $512, %ecx
1:
    mov %ebx, (%edi)
    add $0x200000, %ebx
    add $8, %edi
    dec %ecx
    jnz 1b

    /* Restore multiboot info pointer into EBX */
    mov %esi, %ebx

    /* Enable PAE */
    mov %cr4, %eax
    or $(1 << 5), %eax
    mov %eax, %cr4

    /* Load PML4 into CR3 */
    mov $boot_pml4, %eax
    mov %eax, %cr3

    /* Enable Long Mode via IA32_EFER MSR */
    mov $0xC0000080, %ecx
    rdmsr
    or $(1 << 8), %eax
    wrmsr

    /* Enable Paging + Write Protect */
    mov %cr0, %eax
    or $((1 << 31) | (1 << 16)), %eax
    mov %eax, %cr0

    /* Load 64-bit GDT and far-jump into long mode */
    lgdt (boot_gdt_ptr)
    ljmp $0x08, $boot64

.Lerror:
    hlt
    jmp .Lerror

/* 64-bit entry point */
.code64
boot64:
    mov $0x10, %ax
    mov %ax, %ds
    mov %ax, %es
    mov %ax, %fs
    mov %ax, %gs
    mov %ax, %ss

    mov $boot_stack_top, %rsp

    /* First argument: multiboot2 info physical address */
    xor %rdi, %rdi
    mov %ebx, %edi

    call kernel_main

    cli
2:  hlt
    jmp 2b

/* Boot GDT (minimal, just enough for long mode entry) */
.section .boot.data, "aw"
.align 16
boot_gdt:
    .quad 0x0000000000000000    /* null  */
    .quad 0x00209A0000000000    /* code64: P=1 DPL=0 S=1 Type=Execute/Read L=1 */
    .quad 0x0000920000000000    /* data:   P=1 DPL=0 S=1 Type=Read/Write      */
boot_gdt_ptr:
    .word boot_gdt_ptr - boot_gdt - 1
    .long boot_gdt

/* Page tables (page-aligned, in BSS so zeroed by loader) */
.section .bss
.align 4096
boot_pml4: .space 4096
boot_pdpt: .space 4096
boot_pd:   .space 4096

/* Kernel boot stack (16 KiB) */
.align 16
boot_stack_bottom: .space 4096 * 4
.global boot_stack_top
boot_stack_top:
