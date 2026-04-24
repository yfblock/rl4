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

struct BenchResult {
    label: &'static str,
    iters: u64,
    total_cycles: u64,
    total_ticks: u64,
}

fn print_bench_result(r: &BenchResult, freq: u64) {
    let avg_cycles = r.total_cycles / r.iters;
    let avg_ticks = r.total_ticks / r.iters;
    let avg_ns = ticks_to_ns(avg_ticks, freq);
    let ops = throughput(r.iters, r.total_ticks, freq);

    println!("--- {} ---", r.label);
    println!("  iterations:  {}", r.iters);
    println!("  latency:     {} cycles", avg_cycles);
    println!("  latency:     {} ticks  ({} ns)", avg_ticks, avg_ns);
    println!("  throughput:  {} ops/sec", ops);
}

fn run_benchmarks() {
    println!("[bench] Starting benchmarks...");
    println!("[bench] Getting timer frequency...");
    let freq = syscall::get_timer_freq();
    println!("[bench] Timer freq: {} Hz", freq);

    println!();
    println!("========================================");
    println!("  rl4 IPC Benchmark");
    println!("  timer freq: {} Hz", freq);
    println!("========================================");
    println!();

    // --- Null syscall latency (measure both cycles and ticks) ---
    println!("[bench] Starting null syscall test...");
    const NULL_ITERS: u64 = 10000;
    println!("[bench] Reading initial cycles...");
    let c0 = syscall::read_cycles();
    println!("[bench] c0 = {}", c0);
    println!("[bench] Reading initial ticks...");
    let t0 = syscall::get_ticks();
    println!("[bench] t0 = {}", t0);
    println!("[bench] Running {} iterations...", NULL_ITERS);
    for _ in 0..NULL_ITERS {
        syscall::yield_cpu();
    }
    println!("[bench] Done iterations");
    let t1 = syscall::get_ticks();
    let c1 = syscall::read_cycles();
    println!("[bench] c1 = {}, t1 = {}", c1, t1);
    
    let null_result = BenchResult {
        label: "Null Syscall (SYS_YIELD)",
        iters: NULL_ITERS,
        total_cycles: c1.wrapping_sub(c0),
        total_ticks: t1.wrapping_sub(t0),
    };
    print_bench_result(&null_result, freq);
    println!();

    // --- IPC endpoint ping-pong (uses kernel-side timing) ---
    const IPC_ITERS: u64 = 10000;
    let c0_ipc = syscall::read_cycles();
    let (ret, ipc_ticks, ipc_done) = syscall::ipc_bench(IPC_ITERS);
    let c1_ipc = syscall::read_cycles();
    
    let ipc_result = if ret == 0 {
        Some(BenchResult {
            label: "IPC Endpoint Ping-Pong",
            iters: ipc_done,
            total_cycles: c1_ipc.wrapping_sub(c0_ipc),
            total_ticks: ipc_ticks,
        })
    } else {
        None
    };
    
    if let Some(ref r) = ipc_result {
        print_bench_result(r, freq);
        let null_avg_cycles = null_result.total_cycles / null_result.iters;
        let ipc_avg_cycles = r.total_cycles / r.iters;
        let oh_cycles = ipc_avg_cycles.saturating_sub(null_avg_cycles * 2);
        let null_avg_ticks = null_result.total_ticks / null_result.iters;
        let ipc_avg_ticks = r.total_ticks / r.iters;
        let oh_ticks = ipc_avg_ticks.saturating_sub(null_avg_ticks * 2);
        let oh_ns = ticks_to_ns(oh_ticks, freq);
        println!("  ipc overhead vs 2x null: {} cycles, {} ticks ({} ns)", oh_cycles, oh_ticks, oh_ns);
    } else {
        println!("--- IPC Endpoint Ping-Pong: FAILED (err={}) ---", ret);
    }
    println!();

    // --- Notification signal+wait round-trip ---
    const NTFN_ITERS: u64 = 10000;
    let c0_ntfn = syscall::read_cycles();
    let (ret2, ntfn_ticks, ntfn_done) = syscall::ntfn_bench(NTFN_ITERS);
    let c1_ntfn = syscall::read_cycles();
    
    let ntfn_result = if ret2 == 0 {
        Some(BenchResult {
            label: "Notification Signal+Wait",
            iters: ntfn_done,
            total_cycles: c1_ntfn.wrapping_sub(c0_ntfn),
            total_ticks: ntfn_ticks,
        })
    } else {
        None
    };
    
    if let Some(ref r) = ntfn_result {
        print_bench_result(r, freq);
    } else {
        println!("--- Notification Signal+Wait: FAILED (err={}) ---", ret2);
    }
    println!();

    // --- Summary table (with both cycles and time) ---
    if let (Some(ref ipc_r), Some(ref ntfn_r)) = (&ipc_result, &ntfn_result) {
        let null_avg_cycles = null_result.total_cycles / null_result.iters;
        let null_avg_ticks = null_result.total_ticks / null_result.iters;
        let ipc_avg_cycles = ipc_r.total_cycles / ipc_r.iters;
        let ipc_avg_ticks = ipc_r.total_ticks / ipc_r.iters;
        let ntfn_avg_cycles = ntfn_r.total_cycles / ntfn_r.iters;
        let ntfn_avg_ticks = ntfn_r.total_ticks / ntfn_r.iters;
        
        println!("--- Summary ---");
        println!("  {:.<28} {:>8} cycles {:>6} ticks {:>8} ns {:>10} ops/s",
            "null syscall", null_avg_cycles, null_avg_ticks, 
            ticks_to_ns(null_avg_ticks, freq),
            throughput(null_result.iters, null_result.total_ticks, freq));
        println!("  {:.<28} {:>8} cycles {:>6} ticks {:>8} ns {:>10} ops/s",
            "IPC roundtrip", ipc_avg_cycles, ipc_avg_ticks,
            ticks_to_ns(ipc_avg_ticks, freq),
            throughput(ipc_r.iters, ipc_r.total_ticks, freq));
        println!("  {:.<28} {:>8} cycles {:>6} ticks {:>8} ns {:>10} ops/s",
            "notification roundtrip", ntfn_avg_cycles, ntfn_avg_ticks,
            ticks_to_ns(ntfn_avg_ticks, freq),
            throughput(ntfn_r.iters, ntfn_r.total_ticks, freq));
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
