use super::tcb::{self, ThreadState, MAX_THREADS};

static mut CURRENT: usize = 0;
static mut TICKS: usize = 0;

const TIME_SLICE: usize = 10;

extern "C" {
    fn switch_context(old_rsp: *mut u64, new_rsp: u64);
}

pub fn current_id() -> usize {
    unsafe { CURRENT }
}

/// Called from the timer interrupt handler (IRQ 0 / vector 32).
pub fn timer_tick() {
    unsafe {
        TICKS += 1;
        if TICKS % TIME_SLICE == 0 {
            schedule();
        }
    }
}

/// Pick the next Ready thread in round-robin order and switch to it.
pub fn schedule() {
    unsafe {
        let old = CURRENT;
        let mut next = (old + 1) % MAX_THREADS;

        loop {
            if next == old {
                return;
            }
            let tcb = tcb::get(next);
            if tcb.used && tcb.state == ThreadState::Ready {
                break;
            }
            next = (next + 1) % MAX_THREADS;
        }

        let old_tcb = tcb::get(old);
        if old_tcb.state == ThreadState::Running {
            old_tcb.state = ThreadState::Ready;
        }

        let new_tcb = tcb::get(next);
        new_tcb.state = ThreadState::Running;
        CURRENT = next;

        let old_rsp_ptr: *mut u64 = &mut tcb::get(old).rsp;
        let new_rsp: u64 = tcb::get(next).rsp;
        switch_context(old_rsp_ptr, new_rsp);
    }
}
