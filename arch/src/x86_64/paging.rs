const ENTRY_COUNT: usize = 512;

static mut ALLOC_FRAME: Option<fn() -> Option<u64>> = None;

fn alloc() -> u64 {
    unsafe { (ALLOC_FRAME.unwrap())().expect("out of memory for page table") }
}

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct PageTableEntry(u64);

impl PageTableEntry {
    const ADDR_MASK: u64 = 0x000F_FFFF_FFFF_F000;
    pub const fn empty() -> Self { Self(0) }
    pub fn is_present(&self) -> bool { self.0 & 1 != 0 }
    pub fn addr(&self) -> u64 { self.0 & Self::ADDR_MASK }
    pub fn set(&mut self, addr: u64, flags: PageTableFlags) {
        self.0 = (addr & Self::ADDR_MASK) | flags.to_arch();
    }
    pub fn clear(&mut self) { self.0 = 0; }
}

#[repr(C, align(4096))]
pub struct PageTable {
    pub entries: [PageTableEntry; ENTRY_COUNT],
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct PageTableFlags(u64);

impl PageTableFlags {
    pub const PRESENT:    Self = Self(1 << 0);
    pub const WRITABLE:   Self = Self(1 << 1);
    pub const USER:       Self = Self(1 << 2);
    pub const NO_EXECUTE: Self = Self(1u64 << 63);

    pub const fn empty() -> Self { Self(0) }
    pub const fn bits(&self) -> u64 { self.0 }
    pub const fn contains(&self, other: Self) -> bool { self.0 & other.0 == other.0 }
    fn to_arch(self) -> u64 { self.0 }
}

impl core::ops::BitOr for PageTableFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for PageTableFlags {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}

fn read_cr3() -> u64 {
    let cr3: u64;
    unsafe { core::arch::asm!("mov {}, cr3", out(reg) cr3) };
    cr3 & 0x000F_FFFF_FFFF_F000
}

fn flush_tlb(addr: u64) {
    unsafe { core::arch::asm!("invlpg [{}]", in(reg) addr, options(nostack, preserves_flags)); }
}

unsafe fn table_at(phys: u64) -> &'static mut PageTable {
    &mut *(phys as *mut PageTable)
}

fn ensure_table(entry: &mut PageTableEntry, user: bool) -> &'static mut PageTable {
    if entry.is_present() {
        if user { entry.0 |= PageTableFlags::USER.bits(); }
        unsafe { table_at(entry.addr()) }
    } else {
        let frame = alloc();
        let table = unsafe { table_at(frame) };
        for e in table.entries.iter_mut() { *e = PageTableEntry::empty(); }
        let mut f = PageTableFlags::PRESENT | PageTableFlags::WRITABLE;
        if user { f |= PageTableFlags::USER; }
        entry.set(frame, f);
        table
    }
}

pub fn init(alloc_fn: fn() -> Option<u64>) {
    unsafe { ALLOC_FRAME = Some(alloc_fn); }
}

pub fn map_page(virt: u64, phys: u64, flags: PageTableFlags) {
    let pml4_i = ((virt >> 39) & 0x1FF) as usize;
    let pdpt_i = ((virt >> 30) & 0x1FF) as usize;
    let pd_i   = ((virt >> 21) & 0x1FF) as usize;
    let pt_i   = ((virt >> 12) & 0x1FF) as usize;
    let user = flags.contains(PageTableFlags::USER);

    let pml4 = unsafe { table_at(read_cr3()) };
    let pdpt = ensure_table(&mut pml4.entries[pml4_i], user);
    let pd   = ensure_table(&mut pdpt.entries[pdpt_i], user);
    let pt   = ensure_table(&mut pd.entries[pd_i], user);
    pt.entries[pt_i].set(phys, flags | PageTableFlags::PRESENT);
    flush_tlb(virt);
}

pub fn unmap_page(virt: u64) {
    let pml4_i = ((virt >> 39) & 0x1FF) as usize;
    let pdpt_i = ((virt >> 30) & 0x1FF) as usize;
    let pd_i   = ((virt >> 21) & 0x1FF) as usize;
    let pt_i   = ((virt >> 12) & 0x1FF) as usize;

    let pml4 = unsafe { table_at(read_cr3()) };
    if !pml4.entries[pml4_i].is_present() { return; }
    let pdpt = unsafe { table_at(pml4.entries[pml4_i].addr()) };
    if !pdpt.entries[pdpt_i].is_present() { return; }
    let pd = unsafe { table_at(pdpt.entries[pdpt_i].addr()) };
    if !pd.entries[pd_i].is_present() { return; }
    let pt = unsafe { table_at(pd.entries[pd_i].addr()) };
    pt.entries[pt_i].clear();
    flush_tlb(virt);
}
