use crate::serial_println;
use super::PhysAddr;
use super::phys;

const PAGE_SIZE: u64 = super::PAGE_SIZE;
const MAX_UNTYPED: usize = 128;

#[derive(Clone, Copy)]
pub struct UntypedMemory {
    base: PhysAddr,
    size: u64,
    watermark: u64,
}

impl UntypedMemory {
    pub const fn empty() -> Self {
        Self { base: 0, size: 0, watermark: 0 }
    }

    pub fn new(base: PhysAddr, size: u64) -> Self {
        Self { base, size, watermark: 0 }
    }

    pub fn retype(&mut self, obj_size: usize) -> Option<PhysAddr> {
        let obj_size = obj_size as u64;
        let aligned = (self.watermark + obj_size - 1) & !(obj_size - 1);
        if aligned + obj_size > self.size {
            return None;
        }
        let addr = self.base + aligned;
        self.watermark = aligned + obj_size;
        Some(addr)
    }

    pub fn remaining(&self) -> u64 { self.size - self.watermark }
    pub fn base(&self) -> PhysAddr { self.base }
    pub fn size(&self) -> u64 { self.size }
}

pub struct UntypedPool {
    objects: [UntypedMemory; MAX_UNTYPED],
    count: usize,
}

impl UntypedPool {
    pub const fn new() -> Self {
        Self {
            objects: [UntypedMemory::empty(); MAX_UNTYPED],
            count: 0,
        }
    }

    pub fn add(&mut self, ut: UntypedMemory) -> bool {
        if self.count >= MAX_UNTYPED {
            return false;
        }
        self.objects[self.count] = ut;
        self.count += 1;
        true
    }

    pub fn get(&self, index: usize) -> Option<&UntypedMemory> {
        if index < self.count { Some(&self.objects[index]) } else { None }
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut UntypedMemory> {
        if index < self.count { Some(&mut self.objects[index]) } else { None }
    }

    pub fn count(&self) -> usize { self.count }

    pub fn total_size(&self) -> u64 {
        self.objects[..self.count].iter().map(|u| u.size).sum()
    }
}

static mut UNTYPED_POOL: UntypedPool = UntypedPool::new();

pub fn pool() -> &'static UntypedPool {
    unsafe { &*core::ptr::addr_of!(UNTYPED_POOL) }
}

pub fn pool_mut() -> &'static mut UntypedPool {
    unsafe { &mut *core::ptr::addr_of_mut!(UNTYPED_POOL) }
}

fn largest_power_of_2_le(n: u64) -> u64 {
    if n == 0 { return 0; }
    1u64 << (63 - n.leading_zeros())
}

fn split_region_into_untyped(pool: &mut UntypedPool, mut base: u64, mut size: u64) {
    while size >= PAGE_SIZE && pool.count < MAX_UNTYPED {
        let by_size = largest_power_of_2_le(size);
        let by_align = if base == 0 { by_size } else { base & base.wrapping_neg() };
        let chunk = by_size.min(by_align);
        if chunk < PAGE_SIZE { break; }
        pool.add(UntypedMemory::new(base, chunk));
        base += chunk;
        size -= chunk;
    }
}

pub fn init_from_free_memory() {
    let pool = unsafe { &mut *core::ptr::addr_of_mut!(UNTYPED_POOL) };
    phys::for_each_free_region(|base, size| {
        split_region_into_untyped(pool, base, size);
    });
    serial_println!("[mem] Created {} untyped objects from free memory", pool.count);
}
