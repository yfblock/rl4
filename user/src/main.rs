#![no_std]
#![no_main]

mod syscall;

use core::fmt::{self, Write};
use core::panic::PanicInfo;

struct Console;

impl Write for Console {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for b in s.bytes() {
            syscall::debug_putchar(b);
        }
        Ok(())
    }
}

fn _print(args: fmt::Arguments) {
    let _ = Console.write_fmt(args);
}

macro_rules! print {
    ($($arg:tt)*) => { $crate::_print(format_args!($($arg)*)) };
}

macro_rules! println {
    ()            => { print!("\n") };
    ($fmt:expr)   => { print!(concat!($fmt, "\n")) };
    ($fmt:expr, $($arg:tt)*) => { print!(concat!($fmt, "\n"), $($arg)*) };
}

const ERR_INVALID_CAP: u64 = 1;
const ERR_SLOT_OCCUPIED: u64 = 4;
const ERR_SLOT_EMPTY: u64 = 5;
const ERR_UNKNOWN: u64 = u64::MAX;

struct TestCtx {
    pass: u32,
    fail: u32,
}

impl TestCtx {
    fn check(&mut self, name: &str, actual: u64, expected: u64) {
        if actual == expected {
            println!("  [PASS] {}", name);
            self.pass += 1;
        } else {
            println!("  [FAIL] {} (got {}, expected {})", name, actual, expected);
            self.fail += 1;
        }
    }
}

#[link_section = ".text.start"]
#[no_mangle]
pub extern "C" fn _start() -> ! {
    println!();
    println!("========================================");
    println!("  rl4 User-Space Syscall Test Suite");
    println!("========================================");
    println!();

    let mut t = TestCtx { pass: 0, fail: 0 };

    // ---- SYS_DEBUG_PUTCHAR (100) ----
    println!("  [PASS] SYS_DEBUG_PUTCHAR (you see this!)");
    t.pass += 1;

    // ---- SYS_YIELD (5) ----
    let ret = syscall::yield_cpu();
    t.check("SYS_YIELD", ret, 0);

    // ---- SYS_CNODE_COPY (8) ----
    let ret = syscall::cnode_copy(1, 5);
    t.check("SYS_CNODE_COPY (slot 1 -> 5)", ret, 0);

    // ---- SYS_CNODE_MINT (9) ----
    let ret = syscall::cnode_mint(1, 6, 0xF, 0x42);
    t.check("SYS_CNODE_MINT (slot 1 -> 6, badge=0x42)", ret, 0);

    // ---- SYS_CNODE_DELETE (10) ----
    let ret = syscall::cnode_delete(5);
    t.check("SYS_CNODE_DELETE (slot 5)", ret, 0);

    // ---- SYS_CNODE_DELETE on empty slot ----
    let ret = syscall::cnode_delete(5);
    t.check("SYS_CNODE_DELETE empty slot -> ERR", ret, ERR_SLOT_EMPTY);

    // ---- SYS_UNTYPED_RETYPE (6) -> Endpoint ----
    let ret = syscall::untyped_retype(2, syscall::OBJTYPE_ENDPOINT, 0, 10);
    t.check("SYS_UNTYPED_RETYPE -> Endpoint (slot 10)", ret, 0);

    // ---- SYS_UNTYPED_RETYPE (6) -> Notification ----
    let ret = syscall::untyped_retype(2, syscall::OBJTYPE_NOTIFICATION, 0, 11);
    t.check("SYS_UNTYPED_RETYPE -> Notification (slot 11)", ret, 0);

    // ---- SYS_UNTYPED_RETYPE duplicate destination ----
    let ret = syscall::untyped_retype(2, syscall::OBJTYPE_ENDPOINT, 0, 10);
    t.check("SYS_UNTYPED_RETYPE dup slot -> ERR", ret, ERR_SLOT_OCCUPIED);

    // ---- SYS_UNTYPED_RETYPE invalid cap ----
    let ret = syscall::untyped_retype(50, syscall::OBJTYPE_ENDPOINT, 0, 12);
    t.check("SYS_UNTYPED_RETYPE bad cap -> ERR", ret, ERR_INVALID_CAP);

    // ---- SYS_SEND with wrong cap type ----
    let ret = syscall::send(1, 0, 0, 0, 0, 0);
    t.check("SYS_SEND wrong cap type -> ERR", ret, ERR_INVALID_CAP);

    // ---- SYS_RECV invalid cap ----
    let ret = syscall::recv(50);
    t.check("SYS_RECV bad cap -> ERR", ret, ERR_INVALID_CAP);

    // ---- Unknown syscall ----
    let ret = syscall::raw_syscall(999);
    t.check("Unknown syscall (999) -> ERR", ret, ERR_UNKNOWN);

    // ---- SYS_CNODE_DELETE cleanup (slot 6) ----
    let ret = syscall::cnode_delete(6);
    t.check("SYS_CNODE_DELETE cleanup (slot 6)", ret, 0);

    println!();
    println!("========================================");
    println!("  Results: {} passed, {} failed", t.pass, t.fail);
    println!("========================================");

    run_benchmarks();

    loop {
        syscall::yield_cpu();
    }
}

fn ticks_to_ns(ticks: u64, freq: u64) -> u64 {
    if freq == 0 { return 0; }
    ticks.saturating_mul(1_000_000_000) / freq
}

fn throughput(iters: u64, total_ticks: u64, freq: u64) -> u64 {
    if total_ticks == 0 { return 0; }
    iters.saturating_mul(freq) / total_ticks
}

fn print_bench(label: &str, iters: u64, total: u64, freq: u64) {
    let avg_ticks = total / iters;
    let avg_ns = ticks_to_ns(avg_ticks, freq);
    let ops = throughput(iters, total, freq);

    println!("--- {} ---", label);
    println!("  iterations:  {}", iters);
    println!("  latency:     {} ticks  ({} ns)", avg_ticks, avg_ns);
    println!("  throughput:  {} ops/sec", ops);
}

fn run_benchmarks() {
    let freq = syscall::get_timer_freq();

    println!();
    println!("========================================");
    println!("  rl4 IPC Benchmark");
    println!("  timer freq: {} Hz", freq);
    println!("========================================");
    println!();

    // --- Null syscall latency ---
    const NULL_ITERS: u64 = 10000;
    let t0 = syscall::get_ticks();
    for _ in 0..NULL_ITERS {
        syscall::yield_cpu();
    }
    let t1 = syscall::get_ticks();
    let null_total = t1.wrapping_sub(t0);
    let null_avg = null_total / NULL_ITERS;
    print_bench("Null Syscall (SYS_YIELD)", NULL_ITERS, null_total, freq);
    println!();

    // --- IPC endpoint ping-pong ---
    const IPC_ITERS: u64 = 10000;
    let (ret, ipc_total, ipc_done) = syscall::ipc_bench(IPC_ITERS);
    if ret == 0 {
        let ipc_avg = ipc_total / ipc_done;
        print_bench("IPC Endpoint Ping-Pong", ipc_done, ipc_total, freq);
        if null_avg > 0 {
            let oh_ticks = ipc_avg.saturating_sub(null_avg * 2);
            let oh_ns = ticks_to_ns(oh_ticks, freq);
            println!("  ipc overhead vs 2x null: {} ticks ({} ns)", oh_ticks, oh_ns);
        }
    } else {
        println!("--- IPC Endpoint Ping-Pong: FAILED (err={}) ---", ret);
    }
    println!();

    // --- Notification signal+wait round-trip ---
    const NTFN_ITERS: u64 = 10000;
    let (ret2, ntfn_total, ntfn_done) = syscall::ntfn_bench(NTFN_ITERS);
    if ret2 == 0 {
        print_bench("Notification Signal+Wait", ntfn_done, ntfn_total, freq);
    } else {
        println!("--- Notification Signal+Wait: FAILED (err={}) ---", ret2);
    }
    println!();

    // --- Summary table ---
    if ret == 0 && ret2 == 0 {
        let ipc_avg = ipc_total / ipc_done;
        let ntfn_avg = ntfn_total / ntfn_done;
        println!("--- Summary ---");
        println!("  {:.<28} {:>6} ticks {:>8} ns {:>10} ops/s",
            "null syscall", null_avg, ticks_to_ns(null_avg, freq),
            throughput(NULL_ITERS, null_total, freq));
        println!("  {:.<28} {:>6} ticks {:>8} ns {:>10} ops/s",
            "IPC roundtrip", ipc_avg, ticks_to_ns(ipc_avg, freq),
            throughput(ipc_done, ipc_total, freq));
        println!("  {:.<28} {:>6} ticks {:>8} ns {:>10} ops/s",
            "notification roundtrip", ntfn_avg, ticks_to_ns(ntfn_avg, freq),
            throughput(ntfn_done, ntfn_total, freq));
    }
    println!();
    println!("========================================");
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("USER PANIC: {}", info);
    loop {
        syscall::yield_cpu();
    }
}
