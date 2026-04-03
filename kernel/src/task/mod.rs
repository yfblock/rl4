pub mod tcb;
pub mod scheduler;

use crate::serial_println;

const TARGET_HZ: u32 = 100;

pub fn init() {
    serial_println!("[task] Initializing scheduler...");
    tcb::create_idle();
    rl4_arch::timer_init(TARGET_HZ);
    serial_println!("[ok] Task subsystem initialized (timer @ {}Hz)", TARGET_HZ);
}

pub fn spawn_kernel_thread(entry: fn(), name: &str) -> usize {
    let id = tcb::create(entry);
    serial_println!("[task] Spawned thread {} (\"{}\")", id, name);
    id
}

pub fn start() {
    serial_println!("[task] Enabling interrupts, starting scheduler");
    rl4_arch::enable_interrupts();
}
