#![allow(dead_code)]

pub mod paging;

core::arch::global_asm!(include_str!("boot.S"));
core::arch::global_asm!(include_str!("vectors.S"));
core::arch::global_asm!(include_str!("context.S"));

#[repr(C)]
pub struct TrapFrame {
    pub regs: [u64; 31],   // x0-x30
    pub sp_el0: u64,
    pub elr_el1: u64,
    pub spsr_el1: u64,
    pub esr_el1: u64,
    pub far_el1: u64,
}

impl TrapFrame {
    pub fn syscall_num(&self) -> u64 { self.regs[8] }   // x8
    pub fn arg0(&self) -> u64 { self.regs[0] }          // x0
    pub fn arg1(&self) -> u64 { self.regs[1] }          // x1
    pub fn arg2(&self) -> u64 { self.regs[2] }          // x2
    pub fn arg3(&self) -> u64 { self.regs[3] }          // x3
    pub fn arg4(&self) -> u64 { self.regs[4] }          // x4
    pub fn arg5(&self) -> u64 { self.regs[5] }          // x5
    pub fn set_return(&mut self, val: u64) { self.regs[0] = val; }
    pub fn set_arg1(&mut self, val: u64) { self.regs[1] = val; }
    pub fn set_arg2(&mut self, val: u64) { self.regs[2] = val; }
    pub fn set_arg3(&mut self, val: u64) { self.regs[3] = val; }
    pub fn set_arg4(&mut self, val: u64) { self.regs[4] = val; }
    pub fn set_arg5(&mut self, val: u64) { self.regs[5] = val; }
    pub fn is_timer_irq(&self) -> bool {
        // IRQ from lower EL: check if it's timer (ESR not used for IRQ, check GIC or timer status)
        // For simplicity, check spsr says from lower EL and we treat all IRQs as timer
        // The vectors.S sets esr_el1=0xFFFF for IRQs to distinguish
        self.esr_el1 == 0xFFFF
    }
    pub fn is_exception(&self) -> bool {
        self.esr_el1 != 0xFFFF && (self.esr_el1 >> 26) != 0x15 // not IRQ, not SVC
    }
    pub fn is_irq(&self) -> bool { self.esr_el1 == 0xFFFF }
    pub fn irq_num(&self) -> u8 { 0 }
    pub fn trap_num(&self) -> u64 { self.esr_el1 }
    pub fn fault_addr(&self) -> u64 { self.far_el1 }
}

const UART_BASE: usize = 0x0900_0000; // PL011

pub fn console_init() {
    // PL011 on QEMU virt is pre-initialized
}

pub fn console_putchar(ch: u8) {
    unsafe {
        let dr = UART_BASE as *mut u32;
        let fr = (UART_BASE + 0x18) as *const u32;
        // Wait until TX FIFO not full (bit 5 of FR)
        while fr.read_volatile() & (1 << 5) != 0 {}
        dr.write_volatile(ch as u32);
    }
}

pub fn init() {
    // Set VBAR_EL1 to our vector table
    extern "C" { fn vectors(); }
    unsafe {
        core::arch::asm!("msr vbar_el1, {}", in(reg) vectors as u64);
        
        // Enable user-mode access to virtual counter (CNTVCT_EL0)
        // CNTKCTL_EL1: EL0VCTEN (bit 1) = 1, EL0PCTEN (bit 0) = 1
        core::arch::asm!("msr cntkctl_el1, {}", in(reg) 0x3u64);
        
        core::arch::asm!("isb");
    }
}

pub fn enable_interrupts() {
    unsafe { core::arch::asm!("msr daifclr, #0xf"); }
}

pub fn disable_interrupts() {
    unsafe { core::arch::asm!("msr daifset, #0xf"); }
}

pub fn get_ticks() -> u64 {
    let cnt: u64;
    unsafe { core::arch::asm!("mrs {}, cntvct_el0", out(reg) cnt); }
    cnt
}

pub fn get_timer_freq() -> u64 {
    let freq: u64;
    unsafe { core::arch::asm!("mrs {}, cntfrq_el0", out(reg) freq); }
    freq
}

pub fn halt() {
    unsafe { core::arch::asm!("wfe"); }
}

pub fn init_syscall() {
    // SVC handling is via exception vectors, no special init
}

pub fn timer_init(hz: u32) {
    unsafe {
        let freq: u64;
        core::arch::asm!("mrs {}, cntfrq_el0", out(reg) freq);
        let tval = freq / hz as u64;
        core::arch::asm!("msr cntp_tval_el0, {}", in(reg) tval);
        core::arch::asm!("msr cntp_ctl_el0, {}", in(reg) 1u64); // ENABLE
        core::arch::asm!("msr daifclr, #2"); // unmask IRQ
    }
}

pub fn irq_eoi(_irq: u32) {
    // Re-arm timer
    unsafe {
        let freq: u64;
        core::arch::asm!("mrs {}, cntfrq_el0", out(reg) freq);
        let tval = freq / 100;
        core::arch::asm!("msr cntp_tval_el0, {}", in(reg) tval);
    }
}

pub fn jump_to_usermode(entry: u64, stack: u64) -> ! {
    unsafe {
        // SPSR_EL1: return to EL0t (all bits 0 for EL0)
        core::arch::asm!("msr spsr_el1, xzr");
        core::arch::asm!("msr elr_el1, {}", in(reg) entry);
        core::arch::asm!("msr sp_el0, {}", in(reg) stack);
        core::arch::asm!("eret", options(noreturn));
    }
}

static mut BOOT_REGIONS: [crate::MemRegion; crate::MAX_MEM_REGIONS] =
    [crate::MemRegion { base: 0, size: 0 }; crate::MAX_MEM_REGIONS];
static mut BOOT_REGION_COUNT: usize = 0;

pub fn parse_dtb(dtb_addr: usize) {
    // QEMU virt default: RAM at 0x40000000, 128MB
    unsafe {
        BOOT_REGIONS[0] = crate::MemRegion {
            base: 0x4000_0000,
            size: 128 * 1024 * 1024,
        };
        BOOT_REGION_COUNT = 1;
    }
    let _ = dtb_addr;
}

pub fn boot_memory_regions() -> &'static [crate::MemRegion] {
    unsafe { &BOOT_REGIONS[..BOOT_REGION_COUNT] }
}
