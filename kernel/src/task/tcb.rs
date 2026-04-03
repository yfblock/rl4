use crate::mem;

pub const MAX_THREADS: usize = 32;
pub const STACK_PAGES: usize = 4;
pub const STACK_SIZE: usize = 4096 * STACK_PAGES;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThreadState {
    Inactive,
    Ready,
    Running,
    Blocked,
}

pub struct TCB {
    pub id: usize,
    pub state: ThreadState,
    pub rsp: u64,
    pub kernel_stack_base: u64,
    pub used: bool,
}

impl TCB {
    pub const fn empty() -> Self {
        TCB { id: 0, state: ThreadState::Inactive, rsp: 0, kernel_stack_base: 0, used: false }
    }
}

static mut THREADS: [TCB; MAX_THREADS] = {
    const EMPTY: TCB = TCB::empty();
    [EMPTY; MAX_THREADS]
};

fn alloc_kernel_stack() -> u64 {
    let mut base: u64 = 0;
    for i in 0..STACK_PAGES {
        let frame = mem::alloc_frame().expect("out of frames for thread stack");
        if i == 0 { base = frame; }
    }
    base
}

extern "C" {
    fn thread_entry_stub();
}

#[cfg(target_arch = "x86_64")]
fn init_stack(stack_top: u64, entry: u64) -> u64 {
    let mut sp = stack_top;
    unsafe {
        sp -= 8; *(sp as *mut u64) = entry;
        sp -= 8; *(sp as *mut u64) = thread_entry_stub as *const () as u64;
        for _ in 0..6 { sp -= 8; *(sp as *mut u64) = 0; }
    }
    sp
}

#[cfg(target_arch = "riscv64")]
fn init_stack(stack_top: u64, entry: u64) -> u64 {
    let sp = stack_top - 112;
    unsafe {
        let f = sp as *mut u64;
        *f.add(0) = thread_entry_stub as *const () as u64; // ra
        *f.add(1) = entry; // s0 = entry point
        for i in 2..14 { *f.add(i) = 0; } // s1-s11 + padding
    }
    sp
}

#[cfg(target_arch = "aarch64")]
fn init_stack(stack_top: u64, entry: u64) -> u64 {
    let sp = stack_top - 112;
    unsafe {
        let f = sp as *mut u64;
        *f.add(0) = entry;  // x19 = entry point
        for i in 1..10 { *f.add(i) = 0; } // x20-x28
        *f.add(10) = 0; // x29 (fp)
        *f.add(11) = thread_entry_stub as *const () as u64; // x30 (lr)
        for i in 12..14 { *f.add(i) = 0; } // padding
    }
    sp
}

pub fn create(entry: fn()) -> usize {
    unsafe {
        for i in 0..MAX_THREADS {
            if !THREADS[i].used {
                let base = alloc_kernel_stack();
                let stack_top = base + STACK_SIZE as u64;
                let rsp = init_stack(stack_top, entry as u64);
                THREADS[i] = TCB { id: i, state: ThreadState::Ready, rsp, kernel_stack_base: base, used: true };
                return i;
            }
        }
    }
    panic!("no free TCB slots");
}

pub fn create_idle() {
    unsafe {
        let base = alloc_kernel_stack();
        THREADS[0] = TCB { id: 0, state: ThreadState::Running, rsp: 0, kernel_stack_base: base, used: true };
    }
}

pub fn get(id: usize) -> &'static mut TCB {
    unsafe { &mut THREADS[id] }
}
