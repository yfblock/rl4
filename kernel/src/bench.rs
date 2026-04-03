use crate::ipc::{self, Message};
use crate::task::{tcb, scheduler};
use crate::task::tcb::ThreadState;

static mut BENCH_EP: usize = 0;
static mut BENCH_ITERS: u64 = 0;

fn pong_fn() {
    let ep_idx = unsafe { BENCH_EP };
    let iters = unsafe { BENCH_ITERS };

    for _ in 0..iters {
        let tid = scheduler::current_id();
        let ep = unsafe { ipc::get_endpoint_mut(ep_idx).unwrap() };
        match ep.recv(tid) {
            Ok(Some(_)) => {}
            Ok(None) => {
                scheduler::schedule();
                let _ = ipc::take_message(tid);
            }
            Err(_) => break,
        }

        let ep = unsafe { ipc::get_endpoint_mut(ep_idx).unwrap() };
        if ep.send(tid, Message::empty()).is_ok() {
            if tcb::get(tid).state == ThreadState::Blocked {
                scheduler::schedule();
            }
        }
    }

    loop {
        let tid = scheduler::current_id();
        tcb::get(tid).state = ThreadState::Inactive;
        tcb::get(tid).used = false;
        scheduler::schedule();
    }
}

/// Run N round-trip IPC ping-pong iterations between two kernel threads.
/// Returns (total_ticks, iterations).
pub fn run_pingpong(iterations: u64) -> (u64, u64) {
    let tid = scheduler::current_id();
    let t = tcb::get(tid);
    if !t.used {
        t.id = tid;
        t.used = true;
        t.state = ThreadState::Running;
    }

    let ep_idx = ipc::alloc_endpoint().expect("no endpoint for bench");
    unsafe {
        BENCH_EP = ep_idx;
        BENCH_ITERS = iterations;
    }

    let _ = tcb::create(pong_fn);

    let start = rl4_arch::get_ticks();

    for _ in 0..iterations {
        let ep = unsafe { ipc::get_endpoint_mut(ep_idx).unwrap() };
        ep.send(tid, Message::empty()).ok();
        if tcb::get(tid).state == ThreadState::Blocked {
            scheduler::schedule();
        }

        let ep = unsafe { ipc::get_endpoint_mut(ep_idx).unwrap() };
        match ep.recv(tid) {
            Ok(Some(_)) => {}
            Ok(None) => {
                scheduler::schedule();
                let _ = ipc::take_message(tid);
            }
            Err(_) => break,
        }
    }

    let end = rl4_arch::get_ticks();
    ipc::free_endpoint(ep_idx);
    (end.wrapping_sub(start), iterations)
}

/// Run N notification signal+wait round-trips between two kernel threads.
/// Returns (total_ticks, iterations).
pub fn run_notification(iterations: u64) -> (u64, u64) {
    let tid = scheduler::current_id();
    let t = tcb::get(tid);
    if !t.used {
        t.id = tid;
        t.used = true;
        t.state = ThreadState::Running;
    }

    let ntfn_a = ipc::alloc_notification().expect("no notification A");
    let ntfn_b = ipc::alloc_notification().expect("no notification B");

    static mut NTFN_A: usize = 0;
    static mut NTFN_B: usize = 0;
    static mut NTFN_ITERS: u64 = 0;

    unsafe {
        NTFN_A = ntfn_a;
        NTFN_B = ntfn_b;
        NTFN_ITERS = iterations;
    }

    fn ntfn_waiter() {
        let iters = unsafe { NTFN_ITERS };
        for _ in 0..iters {
            let tid = scheduler::current_id();
            let na = unsafe { ipc::get_notification_mut(NTFN_A).unwrap() };
            match na.wait(tid) {
                Ok(Some(_)) => {}
                Ok(None) => {
                    scheduler::schedule();
                    let _ = ipc::take_notification_word(tid);
                }
                Err(_) => break,
            }

            let nb = unsafe { ipc::get_notification_mut(NTFN_B).unwrap() };
            nb.signal(1);
        }

        loop {
            let tid = scheduler::current_id();
            tcb::get(tid).state = ThreadState::Inactive;
            tcb::get(tid).used = false;
            scheduler::schedule();
        }
    }

    let _ = tcb::create(ntfn_waiter);

    let start = rl4_arch::get_ticks();

    for _ in 0..iterations {
        let na = unsafe { ipc::get_notification_mut(ntfn_a).unwrap() };
        na.signal(1);
        // Yield so waiter can run and receive
        scheduler::schedule();

        let nb = unsafe { ipc::get_notification_mut(ntfn_b).unwrap() };
        match nb.wait(tid) {
            Ok(Some(_)) => {}
            Ok(None) => {
                scheduler::schedule();
                let _ = ipc::take_notification_word(tid);
            }
            Err(_) => break,
        }
    }

    let end = rl4_arch::get_ticks();
    ipc::free_notification(ntfn_a);
    ipc::free_notification(ntfn_b);
    (end.wrapping_sub(start), iterations)
}
