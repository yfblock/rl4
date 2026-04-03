use crate::serial_println;
use super::PAGE_SIZE;

const MAX_FRAMES: usize = 1 << 20; // 1M frames = 4GB
const BITMAP_SIZE: usize = MAX_FRAMES / 8;

static mut BITMAP: [u8; BITMAP_SIZE] = [0xFF; BITMAP_SIZE];
static mut FREE_FRAMES: usize = 0;

extern "C" {
    static __bss_end: u8;
}

fn kernel_end() -> u64 {
    unsafe { &__bss_end as *const u8 as u64 }
}

fn set_bit(frame: usize) {
    unsafe { BITMAP[frame / 8] |= 1 << (frame % 8); }
}

fn clear_bit(frame: usize) {
    unsafe { BITMAP[frame / 8] &= !(1 << (frame % 8)); }
}

fn test_bit(frame: usize) -> bool {
    unsafe { BITMAP[frame / 8] & (1 << (frame % 8)) != 0 }
}

pub fn init(regions: &[rl4_arch::MemRegion]) {
    let kern_end = (kernel_end() + PAGE_SIZE - 1) & !(PAGE_SIZE - 1);
    serial_println!("[mem] Kernel ends at {:#x}", kern_end);

    for region in regions {
        let start = if region.base < kern_end {
            kern_end
        } else {
            (region.base + PAGE_SIZE - 1) & !(PAGE_SIZE - 1)
        };
        let end = region.base + region.size;
        if start >= end { continue; }

        let start_frame = (start / PAGE_SIZE) as usize;
        let end_frame = (end / PAGE_SIZE) as usize;
        for frame in start_frame..end_frame.min(MAX_FRAMES) {
            clear_bit(frame);
            unsafe { FREE_FRAMES += 1; }
        }
    }
}

pub fn alloc_frame() -> Option<u64> {
    unsafe {
        for i in 0..BITMAP_SIZE {
            if BITMAP[i] != 0xFF {
                for bit in 0..8u8 {
                    if BITMAP[i] & (1 << bit) == 0 {
                        let frame = i * 8 + bit as usize;
                        set_bit(frame);
                        FREE_FRAMES -= 1;
                        return Some(frame as u64 * PAGE_SIZE);
                    }
                }
            }
        }
    }
    None
}

pub fn dealloc_frame(addr: u64) {
    let frame = (addr / PAGE_SIZE) as usize;
    if frame < MAX_FRAMES && test_bit(frame) {
        clear_bit(frame);
        unsafe { FREE_FRAMES += 1; }
    }
}

pub fn free_frame_count() -> usize {
    unsafe { FREE_FRAMES }
}

pub(super) fn for_each_free_region(mut f: impl FnMut(u64, u64)) {
    let mut start: Option<usize> = None;
    for frame in 0..MAX_FRAMES {
        if !test_bit(frame) {
            if start.is_none() { start = Some(frame); }
        } else if let Some(s) = start {
            f(s as u64 * PAGE_SIZE, (frame - s) as u64 * PAGE_SIZE);
            start = None;
        }
    }
    if let Some(s) = start {
        f(s as u64 * PAGE_SIZE, (MAX_FRAMES - s) as u64 * PAGE_SIZE);
    }
}
