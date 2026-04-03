const ENTRY_COUNT: usize = 512;

static mut ALLOC_FRAME: Option<fn() -> Option<u64>> = None;

fn alloc() -> u64 {
    unsafe { (ALLOC_FRAME.unwrap())().expect("out of memory for page table") }
}

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct PageTableEntry(u64);

impl PageTableEntry {
    const ADDR_MASK: u64 = 0x0000_FFFF_FFFF_F000;
    pub const fn empty() -> Self { Self(0) }
    pub fn is_valid(&self) -> bool { self.0 & 1 != 0 }
    pub fn addr(&self) -> u64 { self.0 & Self::ADDR_MASK }
    pub fn set_table(&mut self, addr: u64) {
        self.0 = (addr & Self::ADDR_MASK) | 0x3;
    }
    pub fn set_page(&mut self, addr: u64, flags: PageTableFlags) {
        self.0 = (addr & Self::ADDR_MASK) | flags.to_aarch64();
    }
    pub fn clear(&mut self) { self.0 = 0; }
    pub fn is_table(&self) -> bool { self.0 & 0x3 == 0x3 }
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
    pub const NO_EXECUTE: Self = Self(1 << 3);

    pub const fn empty() -> Self { Self(0) }
    pub const fn bits(&self) -> u64 { self.0 }
    pub const fn contains(&self, other: Self) -> bool { self.0 & other.0 == other.0 }

    fn to_aarch64(self) -> u64 {
        let mut v = 0x3u64; // valid + L3 page descriptor
        v |= 1 << 10; // AF
        if self.0 & Self::USER.0 != 0 {
            if self.0 & Self::WRITABLE.0 != 0 {
                v |= 1 << 6; // AP[1]=1 EL0 RW access
            } else {
                v |= 3 << 6; // AP[2:1]=11 RO everywhere
            }
        } else if self.0 & Self::WRITABLE.0 == 0 {
            v |= 1 << 7; // AP[2]=1 RO
        }
        if self.0 & Self::NO_EXECUTE.0 != 0 {
            v |= 3u64 << 53;
        }
        v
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
    unsafe {
        core::arch::asm!("dsb ishst");
        core::arch::asm!("tlbi vmalle1is");
        core::arch::asm!("dsb ish");
        core::arch::asm!("isb");
    }
}

unsafe fn table_at(phys: u64) -> &'static mut PageTable {
    &mut *(phys as *mut PageTable)
}

fn ensure_table(entry: &mut PageTableEntry) -> &'static mut PageTable {
    if entry.is_valid() && entry.is_table() {
        unsafe { table_at(entry.addr()) }
    } else {
        let frame = alloc();
        let table = unsafe { table_at(frame) };
        for e in table.entries.iter_mut() { *e = PageTableEntry::empty(); }
        entry.set_table(frame);
        table
    }
}

static mut ROOT_PT: u64 = 0;

pub fn init(alloc_fn: fn() -> Option<u64>) {
    unsafe {
        ALLOC_FRAME = Some(alloc_fn);

        // L0 (PGD)
        let root_frame = alloc();
        let root = table_at(root_frame);
        for e in root.entries.iter_mut() { *e = PageTableEntry::empty(); }

        // L1 (PUD) for root[0] — covers first 512 GiB of VA
        let l1_frame = alloc();
        let l1 = table_at(l1_frame);
        for e in l1.entries.iter_mut() { *e = PageTableEntry::empty(); }
        root.entries[0].set_table(l1_frame);

        // L2 (PMD) for device MMIO: L1[0] → first 1 GiB (0x00000000-0x40000000)
        let l2_dev = alloc();
        let l2d = table_at(l2_dev);
        for e in l2d.entries.iter_mut() { *e = PageTableEntry::empty(); }
        l1.entries[0].set_table(l2_dev);
        for i in 0..512usize {
            let phys = (i as u64) * 0x20_0000;
            // 2MB block: valid(bit0)=1, table(bit1)=0, AF, AttrIndx=1 (device)
            l2d.entries[i].0 = (phys & 0x0000_FFFF_FFE0_0000) | 0x1 | (1 << 10) | (1 << 2);
        }

        // L2 (PMD) for RAM: L1[1] → second 1 GiB (0x40000000-0x80000000)
        let l2_ram = alloc();
        let l2r = table_at(l2_ram);
        for e in l2r.entries.iter_mut() { *e = PageTableEntry::empty(); }
        l1.entries[1].set_table(l2_ram);
        for i in 0..512usize {
            let phys = 0x4000_0000u64 + (i as u64) * 0x20_0000;
            // 2MB block: valid, AF, AttrIndx=0 (normal memory)
            l2r.entries[i].0 = (phys & 0x0000_FFFF_FFE0_0000) | 0x1 | (1 << 10);
        }

        ROOT_PT = root_frame;

        let mair: u64 = 0xFF | (0x04 << 8);
        core::arch::asm!("msr mair_el1, {}", in(reg) mair);

        let tcr: u64 = 16
            | (0b00 << 14)
            | (0b01 << 8)
            | (0b01 << 10)
            | (0b00 << 12);
        core::arch::asm!("msr tcr_el1, {}", in(reg) tcr);

        core::arch::asm!("msr ttbr0_el1, {}", in(reg) root_frame);
        core::arch::asm!("isb");

        let mut sctlr: u64;
        core::arch::asm!("mrs {}, sctlr_el1", out(reg) sctlr);
        sctlr |= 1 | (1 << 2) | (1 << 12);
        core::arch::asm!("msr sctlr_el1, {}", in(reg) sctlr);
        core::arch::asm!("isb");
    }
}

pub fn map_page(virt: u64, phys: u64, flags: PageTableFlags) {
    let l0_i = ((virt >> 39) & 0x1FF) as usize;
    let l1_i = ((virt >> 30) & 0x1FF) as usize;
    let l2_i = ((virt >> 21) & 0x1FF) as usize;
    let l3_i = ((virt >> 12) & 0x1FF) as usize;

    let root = unsafe { table_at(ROOT_PT) };
    let l1 = ensure_table(&mut root.entries[l0_i]);
    let l2 = ensure_table(&mut l1.entries[l1_i]);
    let l3 = ensure_table(&mut l2.entries[l2_i]);
    l3.entries[l3_i].set_page(phys, flags | PageTableFlags::PRESENT);
    flush_tlb();
}

pub fn unmap_page(virt: u64) {
    let l0_i = ((virt >> 39) & 0x1FF) as usize;
    let l1_i = ((virt >> 30) & 0x1FF) as usize;
    let l2_i = ((virt >> 21) & 0x1FF) as usize;
    let l3_i = ((virt >> 12) & 0x1FF) as usize;

    let root = unsafe { table_at(ROOT_PT) };
    if !root.entries[l0_i].is_valid() { return; }
    let l1 = unsafe { table_at(root.entries[l0_i].addr()) };
    if !l1.entries[l1_i].is_valid() { return; }
    let l2 = unsafe { table_at(l1.entries[l1_i].addr()) };
    if !l2.entries[l2_i].is_valid() { return; }
    let l3 = unsafe { table_at(l2.entries[l2_i].addr()) };
    l3.entries[l3_i].clear();
    flush_tlb();
}
