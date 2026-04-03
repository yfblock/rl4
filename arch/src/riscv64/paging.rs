const ENTRY_COUNT: usize = 512;

static mut ALLOC_FRAME: Option<fn() -> Option<u64>> = None;

fn alloc() -> u64 {
    unsafe { (ALLOC_FRAME.unwrap())().expect("out of memory for page table") }
}

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct PageTableEntry(u64);

impl PageTableEntry {
    const PPN_MASK: u64 = 0x003F_FFFF_FFFF_FC00;
    pub const fn empty() -> Self { Self(0) }
    pub fn is_valid(&self) -> bool { self.0 & 1 != 0 }
    pub fn addr(&self) -> u64 { ((self.0 & Self::PPN_MASK) >> 10) << 12 }
    pub fn set(&mut self, phys: u64, flags: PageTableFlags) {
        self.0 = ((phys >> 12) << 10) | flags.to_sv39();
    }
    pub fn clear(&mut self) { self.0 = 0; }
    pub fn is_leaf(&self) -> bool {
        self.0 & 0xE != 0 // R|W|X set means leaf
    }
}

#[repr(C, align(4096))]
pub struct PageTable {
    entries: [PageTableEntry; ENTRY_COUNT],
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct PageTableFlags(u64);

impl PageTableFlags {
    pub const PRESENT:    Self = Self(1 << 0);
    pub const WRITABLE:   Self = Self(1 << 1);
    pub const USER:       Self = Self(1 << 2);
    pub const NO_EXECUTE: Self = Self(0); // Sv39 doesn't have NX per se

    pub const fn empty() -> Self { Self(0) }
    pub const fn bits(&self) -> u64 { self.0 }
    pub const fn contains(&self, other: Self) -> bool { self.0 & other.0 == other.0 }

    fn to_sv39(self) -> u64 {
        let mut sv = 1u64; // V (valid)
        sv |= 1 << 1; // R
        if self.0 & Self::WRITABLE.0 != 0 { sv |= 1 << 2; } // W
        sv |= 1 << 3; // X (execute)
        if self.0 & Self::USER.0 != 0 { sv |= 1 << 4; } // U
        sv |= 1 << 6; // A (accessed)
        sv |= 1 << 7; // D (dirty)
        sv
    }
}

impl core::ops::BitOr for PageTableFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for PageTableFlags {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}

fn flush_tlb() {
    unsafe { core::arch::asm!("sfence.vma"); }
}

unsafe fn table_at(phys: u64) -> &'static mut PageTable {
    &mut *(phys as *mut PageTable)
}

fn ensure_table(entry: &mut PageTableEntry, _user: bool) -> &'static mut PageTable {
    if entry.is_valid() && !entry.is_leaf() {
        unsafe { table_at(entry.addr()) }
    } else {
        let frame = alloc();
        let table = unsafe { table_at(frame) };
        for e in table.entries.iter_mut() { *e = PageTableEntry::empty(); }
        entry.0 = ((frame >> 12) << 10) | 1; // V only, no U/A/D on non-leaf per spec
        table
    }
}

static mut ROOT_PT: u64 = 0;

pub fn init(alloc_fn: fn() -> Option<u64>) {
    unsafe {
        ALLOC_FRAME = Some(alloc_fn);

        let root_frame = alloc();
        let root = table_at(root_frame);
        for e in root.entries.iter_mut() { *e = PageTableEntry::empty(); }

        // Identity map 0x80000000..0xC0000000 using 2MB megapages
        let vpn2 = 2; // 0x80000000 >> 30
        let l1_frame = alloc();
        let l1 = table_at(l1_frame);
        for e in l1.entries.iter_mut() { *e = PageTableEntry::empty(); }
        root.entries[vpn2].0 = ((l1_frame >> 12) << 10) | 1; // V only (non-leaf)

        for i in 0..512usize {
            let phys = 0x8000_0000u64 + (i as u64) * 0x20_0000;
            l1.entries[i].0 = ((phys >> 12) << 10) | 0xEF; // V|R|W|X|A|D
        }

        // Identity map UART region (0x10000000) with a 2MB megapage
        let uart_vpn2 = 0; // 0x10000000 >> 30
        let uart_l1 = alloc();
        let uart_l1_table = table_at(uart_l1);
        for e in uart_l1_table.entries.iter_mut() { *e = PageTableEntry::empty(); }
        root.entries[uart_vpn2].0 = ((uart_l1 >> 12) << 10) | 1;

        let uart_vpn1 = (0x1000_0000 >> 21) & 0x1FF; // = 128
        let uart_phys = 0x1000_0000u64;
        uart_l1_table.entries[uart_vpn1].0 = ((uart_phys >> 12) << 10) | 0xEF;

        ROOT_PT = root_frame;

        let satp_val = (8u64 << 60) | (root_frame >> 12);
        core::arch::asm!("csrw satp, {}", in(reg) satp_val);
        core::arch::asm!("sfence.vma");
    }
}

pub fn map_page(virt: u64, phys: u64, flags: PageTableFlags) {
    let vpn2 = ((virt >> 30) & 0x1FF) as usize;
    let vpn1 = ((virt >> 21) & 0x1FF) as usize;
    let vpn0 = ((virt >> 12) & 0x1FF) as usize;
    let user = flags.contains(PageTableFlags::USER);

    let root = unsafe { table_at(ROOT_PT) };
    let l1 = ensure_table(&mut root.entries[vpn2], user);
    let l0 = ensure_table(&mut l1.entries[vpn1], user);
    l0.entries[vpn0].set(phys, flags | PageTableFlags::PRESENT);
    flush_tlb();
}

pub fn unmap_page(virt: u64) {
    let vpn2 = ((virt >> 30) & 0x1FF) as usize;
    let vpn1 = ((virt >> 21) & 0x1FF) as usize;
    let vpn0 = ((virt >> 12) & 0x1FF) as usize;

    let root = unsafe { table_at(ROOT_PT) };
    if !root.entries[vpn2].is_valid() { return; }
    let l1 = unsafe { table_at(root.entries[vpn2].addr()) };
    if !l1.entries[vpn1].is_valid() { return; }
    let l0 = unsafe { table_at(l1.entries[vpn1].addr()) };
    l0.entries[vpn0].clear();
    flush_tlb();
}
