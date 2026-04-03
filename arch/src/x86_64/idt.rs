#[repr(C)]
pub struct TrapFrame {
    pub r15: u64,
    pub r14: u64,
    pub r13: u64,
    pub r12: u64,
    pub r11: u64,
    pub r10: u64,
    pub r9: u64,
    pub r8: u64,
    pub rbp: u64,
    pub rdi: u64,
    pub rsi: u64,
    pub rdx: u64,
    pub rcx: u64,
    pub rbx: u64,
    pub rax: u64,
    pub int_no: u64,
    pub error_code: u64,
    pub rip: u64,
    pub cs: u64,
    pub rflags: u64,
    pub rsp: u64,
    pub ss: u64,
}

impl TrapFrame {
    pub fn syscall_num(&self) -> u64 { self.int_no }
    pub fn arg0(&self) -> u64 { self.rdi }
    pub fn arg1(&self) -> u64 { self.rsi }
    pub fn arg2(&self) -> u64 { self.rdx }
    pub fn arg3(&self) -> u64 { self.r10 }
    pub fn arg4(&self) -> u64 { self.r8 }
    pub fn arg5(&self) -> u64 { self.r9 }
    pub fn set_return(&mut self, val: u64) { self.rax = val; }
    pub fn set_arg1(&mut self, val: u64) { self.rsi = val; }
    pub fn set_arg2(&mut self, val: u64) { self.rdx = val; }
    pub fn set_arg3(&mut self, val: u64) { self.r10 = val; }
    pub fn set_arg4(&mut self, val: u64) { self.r8 = val; }
    pub fn set_arg5(&mut self, val: u64) { self.r9 = val; }
    pub fn is_timer_irq(&self) -> bool { self.int_no == 32 }
    pub fn is_exception(&self) -> bool { self.int_no < 32 }
    pub fn is_irq(&self) -> bool { self.int_no >= 32 && self.int_no < 48 }
    pub fn irq_num(&self) -> u8 { (self.int_no - 32) as u8 }
    pub fn trap_num(&self) -> u64 { self.int_no }
    pub fn fault_addr(&self) -> u64 {
        let cr2: u64;
        unsafe { core::arch::asm!("mov {}, cr2", out(reg) cr2) };
        cr2
    }
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
struct IdtEntry {
    offset_low: u16,
    selector: u16,
    ist: u8,
    type_attr: u8,
    offset_mid: u16,
    offset_high: u32,
    reserved: u32,
}

impl IdtEntry {
    const fn empty() -> Self {
        Self {
            offset_low: 0,
            selector: 0,
            ist: 0,
            type_attr: 0,
            offset_mid: 0,
            offset_high: 0,
            reserved: 0,
        }
    }

    fn set(&mut self, handler: u64, selector: u16, ist: u8, dpl: u8) {
        self.offset_low = handler as u16;
        self.offset_mid = (handler >> 16) as u16;
        self.offset_high = (handler >> 32) as u32;
        self.selector = selector;
        self.ist = ist & 0x7;
        self.type_attr = 0x80 | ((dpl & 3) << 5) | 0x0E; // present, interrupt gate
        self.reserved = 0;
    }
}

static mut IDT: [IdtEntry; 256] = [IdtEntry::empty(); 256];

extern "C" {
    static isr_stub_table: [u64; 48];
}

pub fn init() {
    unsafe {
        for i in 0..48 {
            let ist = if i == 8 { 1 } else { 0 }; // IST1 for double fault
            IDT[i].set(isr_stub_table[i], super::gdt::KERNEL_CS, ist, 0);
        }

        #[repr(C, packed)]
        struct IdtPtr {
            limit: u16,
            base: u64,
        }

        let idt_ptr = IdtPtr {
            limit: (core::mem::size_of::<[IdtEntry; 256]>() - 1) as u16,
            base: (&raw const IDT) as u64,
        };

        core::arch::asm!(
            "lidt [{}]",
            in(reg) &idt_ptr,
            options(nostack)
        );
    }
}
