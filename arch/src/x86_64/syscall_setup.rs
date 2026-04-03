const IA32_EFER: u32 = 0xC000_0080;
const IA32_STAR: u32 = 0xC000_0081;
const IA32_LSTAR: u32 = 0xC000_0082;
const IA32_FMASK: u32 = 0xC000_0084;

const EFER_SCE: u64 = 1 << 0;
const RFLAGS_IF: u64 = 1 << 9;

unsafe fn rdmsr(msr: u32) -> u64 {
    let (low, high): (u32, u32);
    core::arch::asm!(
        "rdmsr",
        in("ecx") msr,
        out("eax") low,
        out("edx") high,
        options(nomem, nostack, preserves_flags)
    );
    (high as u64) << 32 | low as u64
}

unsafe fn wrmsr(msr: u32, val: u64) {
    core::arch::asm!(
        "wrmsr",
        in("ecx") msr,
        in("eax") val as u32,
        in("edx") (val >> 32) as u32,
        options(nomem, nostack, preserves_flags)
    );
}

extern "C" {
    fn syscall_entry();
}

/// Configure MSRs for the syscall/sysret instruction pair.
pub fn init() {
    unsafe {
        let efer = rdmsr(IA32_EFER);
        wrmsr(IA32_EFER, efer | EFER_SCE);

        // STAR[47:32] = 0x08  ->  SYSCALL: CS=0x08, SS=0x10
        // STAR[63:48] = 0x10  ->  SYSRET:  CS=(0x10+16)|3=0x23, SS=(0x10+8)|3=0x1B
        let star = (0x10u64 << 48) | (0x08u64 << 32);
        wrmsr(IA32_STAR, star);

        wrmsr(IA32_LSTAR, syscall_entry as *const () as u64);

        wrmsr(IA32_FMASK, RFLAGS_IF);
    }
}
