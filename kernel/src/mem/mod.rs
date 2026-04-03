use crate::serial_println;

pub(crate) mod phys;
#[allow(dead_code)]
pub(crate) mod untyped;

pub type PhysAddr = u64;
pub type VirtAddr = u64;
pub const PAGE_SIZE: u64 = 4096;

pub use rl4_arch::paging::{map_page, unmap_page, PageTableFlags};
pub use phys::{alloc_frame, dealloc_frame, free_frame_count};
#[allow(unused_imports)]
pub use untyped::{UntypedMemory, UntypedPool};

pub fn init() {
    serial_println!("[mem] Initializing memory subsystem...");

    let regions = rl4_arch::boot_memory_regions();
    for r in regions {
        serial_println!("[mem]   region: {:#010x}..{:#010x} ({} KB)",
            r.base, r.base + r.size, r.size / 1024);
    }

    phys::init(regions);
    rl4_arch::paging::init(phys::alloc_frame);
    untyped::init_from_free_memory();

    let free = free_frame_count();
    serial_println!("[mem] Free frames: {} ({} KB)", free, free * 4);
    serial_println!("[ok] Memory subsystem initialized");
}
