#![allow(dead_code)]

pub mod gdt;
pub mod idt;
pub mod tss;
pub mod pic;
mod syscall_setup;
pub mod console;
pub mod paging;
pub mod timer;

core::arch::global_asm!(include_str!("boot.S"), options(att_syntax));
core::arch::global_asm!(include_str!("isr.S"), options(att_syntax));
core::arch::global_asm!(include_str!("context.S"), options(att_syntax));
core::arch::global_asm!(include_str!("syscall_entry.S"), options(att_syntax));

pub use idt::TrapFrame;

pub fn outb(port: u16, val: u8) {
    unsafe {
        core::arch::asm!("out dx, al", in("dx") port, in("al") val,
                         options(nomem, nostack, preserves_flags));
    }
}

pub fn inb(port: u16) -> u8 {
    let val: u8;
    unsafe {
        core::arch::asm!("in al, dx", out("al") val, in("dx") port,
                         options(nomem, nostack, preserves_flags));
    }
    val
}

pub fn init() {
    tss::init();
    gdt::init();
    idt::init();
    pic::init();
    
    // Clear TSD bit in CR4 to allow user-mode RDTSC
    unsafe {
        let mut cr4: u64;
        core::arch::asm!("mov {}, cr4", out(reg) cr4, options(nomem, nostack));
        cr4 &= !(1 << 2); // Clear TSD (bit 2)
        core::arch::asm!("mov cr4, {}", in(reg) cr4, options(nomem, nostack));
    }
}

pub fn console_init() {
    let com1: u16 = 0x3F8;
    outb(com1 + 1, 0x00);
    outb(com1 + 3, 0x80);
    outb(com1 + 0, 0x01);
    outb(com1 + 1, 0x00);
    outb(com1 + 3, 0x03);
    outb(com1 + 2, 0xC7);
    outb(com1 + 4, 0x0B);
}

pub fn console_putchar(ch: u8) {
    let com1: u16 = 0x3F8;
    // Convert \n to \r\n for proper terminal display
    if ch == b'\n' {
        while inb(com1 + 5) & 0x20 == 0 {}
        outb(com1, b'\r');
    }
    while inb(com1 + 5) & 0x20 == 0 {}
    outb(com1, ch);
}

pub fn enable_interrupts() {
    unsafe { core::arch::asm!("sti"); }
}

pub fn disable_interrupts() {
    unsafe { core::arch::asm!("cli"); }
}

pub fn get_ticks() -> u64 {
    let lo: u32;
    let hi: u32;
    unsafe { core::arch::asm!("rdtsc", out("eax") lo, out("edx") hi, options(nomem, nostack)); }
    ((hi as u64) << 32) | (lo as u64)
}

pub fn get_timer_freq() -> u64 {
    const PIT_HZ: u64 = 1_193_182;
    // Timeout: ~500ms worth of TSC ticks at assumed 3GHz
    const TIMEOUT_TICKS: u64 = 1_500_000_000;
    
    let old_gate = inb(0x61);
    outb(0x61, (old_gate & 0xFC) | 0x01);
    outb(0x43, 0xB0); // ch2, lo/hi, mode 0 (one-shot)
    outb(0x42, 0xFF);
    outb(0x42, 0xFF); // count = 65535
    
    let start = get_ticks();
    
    // Wait for PIT with TSC-based timeout
    loop {
        if inb(0x61) & 0x20 != 0 {
            break;
        }
        let now = get_ticks();
        if now.wrapping_sub(start) > TIMEOUT_TICKS {
            // PIT not working, use fallback frequency estimate
            outb(0x61, old_gate);
            return 3_000_000_000; // Assume 3 GHz as fallback
        }
    }
    
    let end = get_ticks();
    outb(0x61, old_gate);
    (end - start) * PIT_HZ / 65535
}

pub fn halt() {
    unsafe { core::arch::asm!("hlt"); }
}

pub fn init_syscall() {
    syscall_setup::init();
    extern "C" {
        static syscall_kernel_stack_top: u8;
        static mut kernel_stack_top_var: u64;
    }
    unsafe {
        kernel_stack_top_var = &syscall_kernel_stack_top as *const u8 as u64;
    }
}

pub fn timer_init(hz: u32) {
    timer::init(hz);
}

pub fn irq_eoi(irq: u32) {
    pic::send_eoi(irq as u8);
}

pub fn jump_to_usermode(entry: u64, stack: u64) -> ! {
    unsafe {
        core::arch::asm!(
            "push 0x1B",
            "push {stack}",
            "push 0x202",
            "push 0x23",
            "push {code}",
            "iretq",
            stack = in(reg) stack,
            code = in(reg) entry,
            options(noreturn)
        );
    }
}

static mut BOOT_REGIONS: [crate::MemRegion; crate::MAX_MEM_REGIONS] = [crate::MemRegion { base: 0, size: 0 }; crate::MAX_MEM_REGIONS];
static mut BOOT_REGION_COUNT: usize = 0;

pub fn parse_multiboot2_mmap(addr: usize) {
    unsafe {
        let total_size = *(addr as *const u32) as usize;
        let mut ptr = addr + 8;
        while ptr < addr + total_size {
            let tag_type = *(ptr as *const u32);
            let tag_size = *((ptr + 4) as *const u32) as usize;
            if tag_type == 0 { break; }
            if tag_type == 6 {
                let entry_size = *((ptr + 8) as *const u32) as usize;
                let mut ep = ptr + 16;
                while ep + entry_size <= ptr + tag_size && BOOT_REGION_COUNT < crate::MAX_MEM_REGIONS {
                    let base = *(ep as *const u64);
                    let length = *((ep + 8) as *const u64);
                    let typ = *((ep + 16) as *const u32);
                    if typ == 1 {
                        BOOT_REGIONS[BOOT_REGION_COUNT] = crate::MemRegion { base, size: length };
                        BOOT_REGION_COUNT += 1;
                    }
                    ep += entry_size;
                }
            }
            ptr += (tag_size + 7) & !7;
        }
    }
}

pub fn boot_memory_regions() -> &'static [crate::MemRegion] {
    unsafe { &BOOT_REGIONS[..BOOT_REGION_COUNT] }
}
