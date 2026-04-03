#![no_std]
#![no_main]

mod serial;
#[allow(dead_code)]
mod mem;
#[allow(dead_code)]
mod cap;
#[allow(dead_code)]
mod task;
#[allow(dead_code)]
mod ipc;
mod syscall;
mod bench;
mod user;

extern crate rl4_arch;

use core::panic::PanicInfo;
use rl4_arch::TrapFrame;

#[no_mangle]
pub extern "C" fn kernel_main(boot_arg: usize) -> ! {
    serial::init();

    serial_println!("===========================");
    serial_println!("  rl4 microkernel");
    serial_println!("===========================");

    #[cfg(target_arch = "x86_64")]
    {
        serial_println!("  arch: x86_64");
        serial_println!("Multiboot2 info at: {:#x}", boot_arg);
        rl4_arch::parse_multiboot2_mmap(boot_arg);
    }
    #[cfg(target_arch = "riscv64")]
    {
        serial_println!("  arch: riscv64");
        serial_println!("DTB at: {:#x}", boot_arg);
        rl4_arch::parse_dtb(boot_arg);
    }
    #[cfg(target_arch = "aarch64")]
    {
        serial_println!("  arch: aarch64");
        serial_println!("DTB at: {:#x}", boot_arg);
        rl4_arch::parse_dtb(boot_arg);
    }

    rl4_arch::init();
    serial_println!("[ok] Architecture initialized");

    mem::init();

    cap::init();
    serial_println!("[ok] Capability system initialized");

    syscall::init();

    serial_println!("Starting init process...");
    user::start_init_process();
}

#[no_mangle]
pub extern "C" fn trap_handler(frame: &mut TrapFrame) {
    if frame.is_timer_irq() {
        rl4_arch::irq_eoi(0);
        task::scheduler::timer_tick();
        return;
    }

    if frame.is_exception() {
        serial_println!("EXCEPTION: cause={:#x}", frame.trap_num());
        serial_println!("  fault addr = {:#x}", frame.fault_addr());
        #[cfg(target_arch = "x86_64")]
        {
            serial_println!("  RIP = {:#018x}", frame.rip);
            serial_println!("  RSP = {:#018x}", frame.rsp);
        }
        #[cfg(target_arch = "riscv64")]
        serial_println!("  sepc = {:#018x}", frame.sepc);
        loop {
            rl4_arch::disable_interrupts();
            rl4_arch::halt();
        }
    }

    if frame.is_irq() {
        rl4_arch::irq_eoi(frame.irq_num() as u32);
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    serial_println!("KERNEL PANIC: {}", info);
    loop {
        rl4_arch::disable_interrupts();
        rl4_arch::halt();
    }
}
