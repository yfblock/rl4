use crate::serial_println;
use crate::mem::{self, PAGE_SIZE, map_page, PageTableFlags};
use crate::cap::{self, Cap, CapType, CapRights};

static USER_PROGRAM: &[u8] = include_bytes!(env!("USER_BIN"));

#[cfg(target_arch = "aarch64")]
const USER_CODE_VADDR: u64 = 0xC000_0000;
#[cfg(target_arch = "aarch64")]
const USER_STACK_VADDR: u64 = 0xC040_0000;
#[cfg(not(target_arch = "aarch64"))]
const USER_CODE_VADDR: u64 = 0x4000_0000;
#[cfg(not(target_arch = "aarch64"))]
const USER_STACK_VADDR: u64 = 0x4040_0000;

pub fn start_init_process() -> ! {
    serial_println!("[user] Setting up init process...");
    serial_println!("[user] User binary size: {} bytes ({} pages)",
        USER_PROGRAM.len(), (USER_PROGRAM.len() + 4095) / 4096);

    let num_code_pages = (USER_PROGRAM.len() + 4095) / 4096;
    for i in 0..num_code_pages {
        let frame = mem::alloc_frame().expect("no frame for user code");
        let offset = i * 4096;
        let copy_len = core::cmp::min(4096, USER_PROGRAM.len() - offset);
        unsafe {
            core::ptr::copy_nonoverlapping(
                USER_PROGRAM.as_ptr().add(offset),
                frame as *mut u8,
                copy_len,
            );
            if copy_len < 4096 {
                core::ptr::write_bytes((frame as *mut u8).add(copy_len), 0, 4096 - copy_len);
            }
        }
        let vaddr = USER_CODE_VADDR + (i as u64) * PAGE_SIZE;
        map_page(vaddr, frame,
            PageTableFlags::PRESENT | PageTableFlags::WRITABLE | PageTableFlags::USER);
    }
    serial_println!("[user] Code mapped at {:#x}..{:#x}",
        USER_CODE_VADDR, USER_CODE_VADDR + (num_code_pages as u64) * PAGE_SIZE);

    // Allocate 16KB stack (4 pages) for user process
    const USER_STACK_PAGES: u64 = 4;
    for i in 0..USER_STACK_PAGES {
        let stack_frame = mem::alloc_frame().expect("no frame for user stack");
        map_page(USER_STACK_VADDR - (i + 1) * PAGE_SIZE, stack_frame,
            PageTableFlags::PRESENT | PageTableFlags::WRITABLE | PageTableFlags::USER);
    }
    serial_println!("[user] Stack mapped at {:#x}..{:#x} ({} KB)", 
        USER_STACK_VADDR - USER_STACK_PAGES * PAGE_SIZE,
        USER_STACK_VADDR,
        USER_STACK_PAGES * 4);

    setup_initial_caps();

    serial_println!("[user] Jumping to user mode  entry={:#x}  stack={:#x}",
        USER_CODE_VADDR, USER_STACK_VADDR);
    rl4_arch::jump_to_usermode(USER_CODE_VADDR, USER_STACK_VADDR);
}

fn setup_initial_caps() {
    let root = unsafe { cap::root_cnode_mut() };
    let _ = root.insert(2, Cap { cap_type: CapType::Untyped, obj_ref: 0, rights: CapRights::ALL, badge: 0, size_bits: 12 });
    let _ = root.insert(3, Cap { cap_type: CapType::Untyped, obj_ref: 1, rights: CapRights::ALL, badge: 0, size_bits: 16 });
    serial_println!("[user] Root CNode: slot 0=Null, 1=CNode, 2=Untyped(0), 3=Untyped(1)");
}
