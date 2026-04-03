pub mod handlers;

use rl4_arch::TrapFrame;
use crate::serial_println;

pub const SYS_SEND: u64 = 1;
pub const SYS_RECV: u64 = 2;
pub const SYS_CALL: u64 = 3;
pub const SYS_REPLY_RECV: u64 = 4;
pub const SYS_YIELD: u64 = 5;
pub const SYS_UNTYPED_RETYPE: u64 = 6;
pub const SYS_TCB_CONFIGURE: u64 = 7;
pub const SYS_CNODE_COPY: u64 = 8;
pub const SYS_CNODE_MINT: u64 = 9;
pub const SYS_CNODE_DELETE: u64 = 10;
pub const SYS_DEBUG_PUTCHAR: u64 = 100;
pub const SYS_GET_TICKS: u64 = 101;
pub const SYS_IPC_BENCH: u64 = 102;
pub const SYS_NTFN_BENCH: u64 = 103;
pub const SYS_GET_TIMER_FREQ: u64 = 104;

pub const ERR_INVALID_CAP: u64 = 1;
pub const ERR_INVALID_ARG: u64 = 2;
pub const ERR_INSUFFICIENT_RIGHTS: u64 = 3;
pub const ERR_SLOT_OCCUPIED: u64 = 4;
pub const ERR_SLOT_EMPTY: u64 = 5;
pub const ERR_QUEUE_FULL: u64 = 6;
pub const ERR_NO_MEMORY: u64 = 7;
pub const ERR_UNKNOWN_SYSCALL: u64 = u64::MAX;

pub fn init() {
    rl4_arch::init_syscall();
    serial_println!("[ok] Syscall interface initialized");
}

#[no_mangle]
pub extern "C" fn syscall_handler(frame: &mut TrapFrame) {
    let nr = frame.syscall_num();
    match nr {
        SYS_SEND          => handlers::sys_send(frame),
        SYS_RECV          => handlers::sys_recv(frame),
        SYS_CALL          => handlers::sys_call(frame),
        SYS_REPLY_RECV    => handlers::sys_reply_recv(frame),
        SYS_YIELD         => handlers::sys_yield(frame),
        SYS_UNTYPED_RETYPE => handlers::sys_untyped_retype(frame),
        SYS_TCB_CONFIGURE => handlers::sys_tcb_configure(frame),
        SYS_CNODE_COPY    => handlers::sys_cnode_copy(frame),
        SYS_CNODE_MINT    => handlers::sys_cnode_mint(frame),
        SYS_CNODE_DELETE  => handlers::sys_cnode_delete(frame),
        SYS_DEBUG_PUTCHAR => handlers::sys_debug_putchar(frame),
        SYS_GET_TICKS     => handlers::sys_get_ticks(frame),
        SYS_IPC_BENCH     => handlers::sys_ipc_bench(frame),
        SYS_NTFN_BENCH    => handlers::sys_ntfn_bench(frame),
        SYS_GET_TIMER_FREQ => handlers::sys_get_timer_freq(frame),
        _ => {
            serial_println!("[syscall] unknown syscall {}", nr);
            frame.set_return(ERR_UNKNOWN_SYSCALL);
        }
    }
}
