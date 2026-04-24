#![allow(dead_code)]

pub mod paging;

core::arch::global_asm!(include_str!("boot.S"));
core::arch::global_asm!(include_str!("trap.S"));
core::arch::global_asm!(include_str!("context.S"));

#[repr(C)]
pub struct TrapFrame {
    pub regs: [u64; 32],   // x0-x31 (x0 always 0 but kept for indexing)
    pub sstatus: u64,
    pub sepc: u64,
    pub scause: u64,
    pub stval: u64,
}

impl TrapFrame {
    pub fn syscall_num(&self) -> u64 { self.regs[17] }  // a7
    pub fn arg0(&self) -> u64 { self.regs[10] }         // a0
    pub fn arg1(&self) -> u64 { self.regs[11] }         // a1
    pub fn arg2(&self) -> u64 { self.regs[12] }         // a2
    pub fn arg3(&self) -> u64 { self.regs[13] }         // a3
    pub fn arg4(&self) -> u64 { self.regs[14] }         // a4
    pub fn arg5(&self) -> u64 { self.regs[15] }         // a5
    pub fn set_return(&mut self, val: u64) { self.regs[10] = val; }
    pub fn set_arg1(&mut self, val: u64) { self.regs[11] = val; }
    pub fn set_arg2(&mut self, val: u64) { self.regs[12] = val; }
    pub fn set_arg3(&mut self, val: u64) { self.regs[13] = val; }
    pub fn set_arg4(&mut self, val: u64) { self.regs[14] = val; }
    pub fn set_arg5(&mut self, val: u64) { self.regs[15] = val; }
    pub fn is_timer_irq(&self) -> bool {
        self.scause == 0x8000_0000_0000_0005 // supervisor timer interrupt
    }
    pub fn is_exception(&self) -> bool {
        self.scause & (1u64 << 63) == 0 && self.scause != 8 // not interrupt, not ecall
    }
    pub fn is_irq(&self) -> bool {
        self.scause & (1u64 << 63) != 0
    }
    pub fn irq_num(&self) -> u8 { (self.scause & 0xFF) as u8 }
    pub fn trap_num(&self) -> u64 { self.scause }
    pub fn fault_addr(&self) -> u64 { self.stval }
}

const UART_BASE: usize = 0x1000_0000;

pub fn console_init() {
    // QEMU virt 16550 UART is ready at boot
}

pub fn console_putchar(ch: u8) {
    unsafe {
        let thr = UART_BASE as *mut u8;
        while (thr.add(5).read_volatile() & 0x20) == 0 {}
        thr.write_volatile(ch);
    }
}

pub fn init() {
    extern "C" { fn trap_entry(); }
    unsafe {
        core::arch::asm!("csrw sscratch, zero");
        core::arch::asm!("csrw stvec, {}", in(reg) trap_entry as *const () as usize);
        
        // Enable user-mode access to cycle, time, and instret counters
        // scounteren: CY (bit 0) = 1, TM (bit 1) = 1, IR (bit 2) = 1
        core::arch::asm!("csrw scounteren, {}", in(reg) 0x7u64);
    }
}

pub fn enable_interrupts() {
    unsafe { core::arch::asm!("csrs sstatus, {}", in(reg) 1u64 << 1); }
}

pub fn disable_interrupts() {
    unsafe { core::arch::asm!("csrc sstatus, {}", in(reg) 1u64 << 1); }
}

pub fn get_ticks() -> u64 {
    let t: u64;
    unsafe { core::arch::asm!("rdtime {}", out(reg) t); }
    t
}

pub fn get_timer_freq() -> u64 {
    10_000_000 // QEMU virt timebase-frequency
}

pub fn halt() {
    unsafe { core::arch::asm!("wfi"); }
}

pub fn init_syscall() {
    // ecall handling is done via the trap vector, no special init needed
}

pub fn timer_init(hz: u32) {
    unsafe { core::arch::asm!("csrs sie, {}", in(reg) 1u64 << 5); } // STIE
    set_timer_sbi(hz);
}

fn set_timer_sbi(hz: u32) {
    let time: u64;
    unsafe { core::arch::asm!("rdtime {}", out(reg) time); }
    let interval = 10_000_000u64 / hz as u64; // QEMU virt timebase ~10MHz
    sbi_set_timer(time + interval);
}

fn sbi_set_timer(stime: u64) {
    unsafe {
        core::arch::asm!(
            "li a7, 0x54494D45", // SBI EID = TIME
            "li a6, 0",          // FID = set_timer
            "mv a0, {0}",
            "ecall",
            in(reg) stime,
            out("a0") _, out("a1") _,
            out("a6") _, out("a7") _,
        );
    }
}

pub fn irq_eoi(_irq: u32) {
    set_timer_sbi(100);
}

pub fn jump_to_usermode(entry: u64, stack: u64) -> ! {
    unsafe {
        core::arch::asm!("fence.i");
        let sstatus: u64;
        core::arch::asm!("csrr {}, sstatus", out(reg) sstatus);
        let new_sstatus = (sstatus & !(1u64 << 8)) | (1u64 << 5); // clear SPP, set SPIE
        core::arch::asm!("csrw sstatus, {}", in(reg) new_sstatus);
        core::arch::asm!("csrw sepc, {}", in(reg) entry);
        core::arch::asm!("csrw sscratch, sp");
        core::arch::asm!(
            "mv sp, {0}",
            "sret",
            in(reg) stack,
            options(noreturn)
        );
    }
}

static mut BOOT_REGIONS: [crate::MemRegion; crate::MAX_MEM_REGIONS] =
    [crate::MemRegion { base: 0, size: 0 }; crate::MAX_MEM_REGIONS];
static mut BOOT_REGION_COUNT: usize = 0;

pub fn parse_dtb(dtb_addr: usize) {
    // QEMU virt has RAM at 0x80000000, default 128MB
    unsafe {
        BOOT_REGIONS[0] = crate::MemRegion {
            base: 0x8000_0000,
            size: 128 * 1024 * 1024,
        };
        BOOT_REGION_COUNT = 1;
    }
    let _ = dtb_addr;
}

pub fn boot_memory_regions() -> &'static [crate::MemRegion] {
    unsafe { &BOOT_REGIONS[..BOOT_REGION_COUNT] }
}
