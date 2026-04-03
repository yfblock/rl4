use super::tss;

const GDT_ENTRIES: usize = 7;

static mut GDT: [u64; GDT_ENTRIES] = [0; GDT_ENTRIES];

pub const KERNEL_CS: u16 = 0x08;
pub const KERNEL_DS: u16 = 0x10;
pub const USER_DS: u16 = 0x18 | 3;
pub const USER_CS: u16 = 0x20 | 3;
pub const TSS_SEL: u16 = 0x28;

pub fn init() {
    unsafe {
        GDT[0] = 0;                    // null
        GDT[1] = 0x00209A0000000000;   // kernel code 64-bit
        GDT[2] = 0x0000920000000000;   // kernel data
        GDT[3] = 0x0000F20000000000;   // user data (DPL=3)
        GDT[4] = 0x0020FA0000000000;   // user code 64-bit (DPL=3)

        let tss_addr = &raw const tss::TSS as u64;
        let tss_limit = (core::mem::size_of::<tss::TaskStateSegment>() - 1) as u64;

        GDT[5] = (tss_limit & 0xFFFF)
            | ((tss_addr & 0xFFFF) << 16)
            | (((tss_addr >> 16) & 0xFF) << 32)
            | (0x89u64 << 40)
            | (((tss_limit >> 16) & 0xF) << 48)
            | (((tss_addr >> 24) & 0xFF) << 56);
        GDT[6] = (tss_addr >> 32) & 0xFFFFFFFF;

        #[repr(C, packed)]
        struct GdtPtr {
            limit: u16,
            base: u64,
        }

        let gdt_ptr = GdtPtr {
            limit: (core::mem::size_of::<[u64; GDT_ENTRIES]>() - 1) as u16,
            base: (&raw const GDT) as u64,
        };

        core::arch::asm!(
            "lgdt [{}]",
            in(reg) &gdt_ptr,
            options(nostack)
        );

        core::arch::asm!(
            "push 0x08",
            "lea rax, [rip + 2f]",
            "push rax",
            "retfq",
            "2:",
            "mov ax, 0x10",
            "mov ds, ax",
            "mov es, ax",
            "mov fs, ax",
            "mov gs, ax",
            "mov ss, ax",
            out("rax") _,
            options(nostack)
        );

        core::arch::asm!(
            "ltr {0:x}",
            in(reg) TSS_SEL,
            options(nostack)
        );
    }
}
