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

pub const OBJTYPE_ENDPOINT: u64 = 2;
pub const OBJTYPE_NOTIFICATION: u64 = 3;
pub const OBJTYPE_CNODE: u64 = 4;
pub const OBJTYPE_FRAME: u64 = 6;

// ---- x86_64: syscall instruction ----

#[cfg(target_arch = "x86_64")]
mod raw {
    #[inline(always)]
    pub unsafe fn sc0(nr: u64) -> u64 {
        let r: u64;
        core::arch::asm!("syscall", inlateout("rax") nr => r,
            out("rcx") _, out("r11") _, options(nostack));
        r
    }
    #[inline(always)]
    pub unsafe fn sc1(nr: u64, a0: u64) -> u64 {
        let r: u64;
        core::arch::asm!("syscall", inlateout("rax") nr => r,
            in("rdi") a0, out("rcx") _, out("r11") _, options(nostack));
        r
    }
    #[inline(always)]
    pub unsafe fn sc1_ret3(nr: u64, a0: u64) -> (u64, u64, u64) {
        let r0: u64;
        let r1: u64;
        let r2: u64;
        core::arch::asm!("syscall", inlateout("rax") nr => r0,
            in("rdi") a0,
            lateout("rsi") r1, lateout("rdx") r2,
            out("rcx") _, out("r11") _, options(nostack));
        (r0, r1, r2)
    }
    #[inline(always)]
    pub unsafe fn sc2(nr: u64, a0: u64, a1: u64) -> u64 {
        let r: u64;
        core::arch::asm!("syscall", inlateout("rax") nr => r,
            in("rdi") a0, in("rsi") a1,
            out("rcx") _, out("r11") _, options(nostack));
        r
    }
    #[inline(always)]
    pub unsafe fn sc4(nr: u64, a0: u64, a1: u64, a2: u64, a3: u64) -> u64 {
        let r: u64;
        core::arch::asm!("syscall", inlateout("rax") nr => r,
            in("rdi") a0, in("rsi") a1, in("rdx") a2, in("r10") a3,
            out("rcx") _, out("r11") _, options(nostack));
        r
    }
    #[inline(always)]
    pub unsafe fn sc6(nr: u64, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u64 {
        let r: u64;
        core::arch::asm!("syscall", inlateout("rax") nr => r,
            in("rdi") a0, in("rsi") a1, in("rdx") a2,
            in("r10") a3, in("r8") a4, in("r9") a5,
            out("rcx") _, out("r11") _, options(nostack));
        r
    }
}

// ---- riscv64: ecall instruction ----

#[cfg(target_arch = "riscv64")]
mod raw {
    #[inline(always)]
    pub unsafe fn sc0(nr: u64) -> u64 {
        let r: u64;
        core::arch::asm!("ecall",
            in("a7") nr, lateout("a0") r, options(nostack));
        r
    }
    #[inline(always)]
    pub unsafe fn sc1(nr: u64, a0: u64) -> u64 {
        let r: u64;
        core::arch::asm!("ecall",
            in("a7") nr, inlateout("a0") a0 => r, options(nostack));
        r
    }
    #[inline(always)]
    pub unsafe fn sc1_ret3(nr: u64, a0: u64) -> (u64, u64, u64) {
        let r0: u64;
        let r1: u64;
        let r2: u64;
        core::arch::asm!("ecall",
            in("a7") nr,
            inlateout("a0") a0 => r0,
            lateout("a1") r1, lateout("a2") r2,
            options(nostack));
        (r0, r1, r2)
    }
    #[inline(always)]
    pub unsafe fn sc2(nr: u64, a0: u64, a1: u64) -> u64 {
        let r: u64;
        core::arch::asm!("ecall",
            in("a7") nr, inlateout("a0") a0 => r, in("a1") a1,
            options(nostack));
        r
    }
    #[inline(always)]
    pub unsafe fn sc4(nr: u64, a0: u64, a1: u64, a2: u64, a3: u64) -> u64 {
        let r: u64;
        core::arch::asm!("ecall",
            in("a7") nr, inlateout("a0") a0 => r,
            in("a1") a1, in("a2") a2, in("a3") a3,
            options(nostack));
        r
    }
    #[inline(always)]
    pub unsafe fn sc6(nr: u64, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u64 {
        let r: u64;
        core::arch::asm!("ecall",
            in("a7") nr, inlateout("a0") a0 => r,
            in("a1") a1, in("a2") a2, in("a3") a3,
            in("a4") a4, in("a5") a5,
            options(nostack));
        r
    }
}

// ---- aarch64: svc instruction ----

#[cfg(target_arch = "aarch64")]
mod raw {
    #[inline(always)]
    pub unsafe fn sc0(nr: u64) -> u64 {
        let r: u64;
        core::arch::asm!("svc #0",
            in("x8") nr, lateout("x0") r, options(nostack));
        r
    }
    #[inline(always)]
    pub unsafe fn sc1(nr: u64, a0: u64) -> u64 {
        let r: u64;
        core::arch::asm!("svc #0",
            in("x8") nr, inlateout("x0") a0 => r, options(nostack));
        r
    }
    #[inline(always)]
    pub unsafe fn sc1_ret3(nr: u64, a0: u64) -> (u64, u64, u64) {
        let r0: u64;
        let r1: u64;
        let r2: u64;
        core::arch::asm!("svc #0",
            in("x8") nr,
            inlateout("x0") a0 => r0,
            lateout("x1") r1, lateout("x2") r2,
            options(nostack));
        (r0, r1, r2)
    }
    #[inline(always)]
    pub unsafe fn sc2(nr: u64, a0: u64, a1: u64) -> u64 {
        let r: u64;
        core::arch::asm!("svc #0",
            in("x8") nr, inlateout("x0") a0 => r, in("x1") a1,
            options(nostack));
        r
    }
    #[inline(always)]
    pub unsafe fn sc4(nr: u64, a0: u64, a1: u64, a2: u64, a3: u64) -> u64 {
        let r: u64;
        core::arch::asm!("svc #0",
            in("x8") nr, inlateout("x0") a0 => r,
            in("x1") a1, in("x2") a2, in("x3") a3,
            options(nostack));
        r
    }
    #[inline(always)]
    pub unsafe fn sc6(nr: u64, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u64 {
        let r: u64;
        core::arch::asm!("svc #0",
            in("x8") nr, inlateout("x0") a0 => r,
            in("x1") a1, in("x2") a2, in("x3") a3,
            in("x4") a4, in("x5") a5,
            options(nostack));
        r
    }
}

pub fn debug_putchar(ch: u8) {
    unsafe { raw::sc1(SYS_DEBUG_PUTCHAR, ch as u64); }
}

pub fn yield_cpu() -> u64 {
    unsafe { raw::sc0(SYS_YIELD) }
}

pub fn cnode_copy(src: u64, dst: u64) -> u64 {
    unsafe { raw::sc2(SYS_CNODE_COPY, src, dst) }
}

pub fn cnode_mint(src: u64, dst: u64, rights: u64, badge: u64) -> u64 {
    unsafe { raw::sc4(SYS_CNODE_MINT, src, dst, rights, badge) }
}

pub fn cnode_delete(slot: u64) -> u64 {
    unsafe { raw::sc1(SYS_CNODE_DELETE, slot) }
}

pub fn untyped_retype(ut_slot: u64, obj_type: u64, size_bits: u64, dest_slot: u64) -> u64 {
    unsafe { raw::sc4(SYS_UNTYPED_RETYPE, ut_slot, obj_type, size_bits, dest_slot) }
}

pub fn send(cap: u64, label: u64, mr0: u64, mr1: u64, mr2: u64, mr3: u64) -> u64 {
    unsafe { raw::sc6(SYS_SEND, cap, label, mr0, mr1, mr2, mr3) }
}

pub fn recv(cap: u64) -> u64 {
    unsafe { raw::sc1(SYS_RECV, cap) }
}

pub fn tcb_configure(dest_slot: u64, entry: u64) -> u64 {
    unsafe { raw::sc2(SYS_TCB_CONFIGURE, dest_slot, entry) }
}

pub fn raw_syscall(nr: u64) -> u64 {
    unsafe { raw::sc0(nr) }
}

pub fn get_ticks() -> u64 {
    unsafe { raw::sc0(SYS_GET_TICKS) }
}

pub fn get_timer_freq() -> u64 {
    unsafe { raw::sc0(SYS_GET_TIMER_FREQ) }
}

/// Read CPU cycle counter directly (no syscall overhead)
#[inline(always)]
pub fn read_cycles() -> u64 {
    #[cfg(target_arch = "x86_64")]
    unsafe {
        let lo: u32;
        let hi: u32;
        core::arch::asm!("rdtsc", out("eax") lo, out("edx") hi, options(nostack, nomem));
        ((hi as u64) << 32) | (lo as u64)
    }
    
    #[cfg(target_arch = "riscv64")]
    unsafe {
        let cycles: u64;
        core::arch::asm!("rdcycle {}", out(reg) cycles, options(nostack, nomem));
        cycles
    }
    
    #[cfg(target_arch = "aarch64")]
    unsafe {
        let cycles: u64;
        core::arch::asm!("mrs {}, cntvct_el0", out(reg) cycles, options(nostack, nomem));
        cycles
    }
}

/// Returns (ret, total_ticks, iterations).
pub fn ipc_bench(iterations: u64) -> (u64, u64, u64) {
    unsafe { raw::sc1_ret3(SYS_IPC_BENCH, iterations) }
}

/// Returns (ret, total_ticks, iterations).
pub fn ntfn_bench(iterations: u64) -> (u64, u64, u64) {
    unsafe { raw::sc1_ret3(SYS_NTFN_BENCH, iterations) }
}
