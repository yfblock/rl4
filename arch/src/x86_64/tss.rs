#[repr(C, packed)]
pub struct TaskStateSegment {
    reserved0: u32,
    pub rsp: [u64; 3],
    reserved1: u64,
    pub ist: [u64; 7],
    reserved2: u64,
    reserved3: u16,
    pub iopb_offset: u16,
}

impl TaskStateSegment {
    pub const fn new() -> Self {
        Self {
            reserved0: 0,
            rsp: [0; 3],
            reserved1: 0,
            ist: [0; 7],
            reserved2: 0,
            reserved3: 0,
            iopb_offset: core::mem::size_of::<Self>() as u16,
        }
    }
}

pub static mut TSS: TaskStateSegment = TaskStateSegment::new();

static mut DOUBLE_FAULT_STACK: [u8; 4096 * 2] = [0; 4096 * 2];

pub fn init() {
    unsafe {
        extern "C" {
            static boot_stack_top: u8;
        }
        TSS.rsp[0] = &boot_stack_top as *const u8 as u64;
        let stack_base = (&raw const DOUBLE_FAULT_STACK) as u64;
        let stack_size = core::mem::size_of::<[u8; 4096 * 2]>() as u64;
        TSS.ist[0] = stack_base + stack_size;
    }
}
