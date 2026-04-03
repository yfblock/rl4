#![no_std]

#[derive(Clone, Copy)]
pub struct MemRegion {
    pub base: u64,
    pub size: u64,
}

pub const MAX_MEM_REGIONS: usize = 32;

#[cfg(target_arch = "x86_64")]
mod x86_64;
#[cfg(target_arch = "x86_64")]
pub use x86_64::*;

#[cfg(target_arch = "riscv64")]
mod riscv64;
#[cfg(target_arch = "riscv64")]
pub use riscv64::*;

#[cfg(target_arch = "aarch64")]
mod aarch64;
#[cfg(target_arch = "aarch64")]
pub use aarch64::*;
