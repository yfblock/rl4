use super::rights::CapRights;

pub const MAX_CNODE_SLOTS: usize = 64;

/// Kernel object types accessible through capabilities.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapType {
    Null,
    Untyped,
    Endpoint,
    Notification,
    CNode,
    TCB,
    Frame,
    PageTable,
    VSpace,
}

/// A capability: a protected reference to a kernel object with associated rights.
#[derive(Debug, Clone, Copy)]
pub struct Cap {
    pub cap_type: CapType,
    /// Physical address or pointer to the kernel object.
    pub obj_ref: u64,
    pub rights: CapRights,
    /// IPC badge value.
    pub badge: u64,
    /// For CNode: log2(number_of_slots). For Untyped: log2(size).
    pub size_bits: u8,
}

impl Cap {
    pub const fn null() -> Self {
        Self {
            cap_type: CapType::Null,
            obj_ref: 0,
            rights: CapRights::NONE,
            badge: 0,
            size_bits: 0,
        }
    }

    pub const fn new(cap_type: CapType, obj_ref: u64, rights: CapRights) -> Self {
        Self {
            cap_type,
            obj_ref,
            rights,
            badge: 0,
            size_bits: 0,
        }
    }

    pub const fn is_null(&self) -> bool {
        matches!(self.cap_type, CapType::Null)
    }
}

/// A slot in a CNode that may or may not contain a capability.
#[derive(Debug, Clone, Copy)]
pub struct CSlot {
    cap: Option<Cap>,
}

impl CSlot {
    pub const fn empty() -> Self {
        Self { cap: None }
    }

    pub const fn is_empty(&self) -> bool {
        self.cap.is_none()
    }

    pub fn get(&self) -> Option<&Cap> {
        self.cap.as_ref()
    }

    pub fn get_mut(&mut self) -> Option<&mut Cap> {
        self.cap.as_mut()
    }

    pub fn set(&mut self, cap: Cap) {
        self.cap = Some(cap);
    }

    pub fn clear(&mut self) {
        self.cap = None;
    }
}

/// Errors that can occur during capability operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapError {
    InvalidSlot,
    SlotOccupied,
    SlotEmpty,
    InsufficientRights,
}

/// A CNode: a table of capability slots, indexed by slot number.
///
/// In seL4, all kernel objects are accessed through capabilities stored
/// in CNodes. The root task's CSpace is a single CNode.
pub struct CNode {
    pub slots: [CSlot; MAX_CNODE_SLOTS],
    pub size_bits: u8,
}

impl CNode {
    pub const fn new(size_bits: u8) -> Self {
        Self {
            slots: [CSlot::empty(); MAX_CNODE_SLOTS],
            size_bits,
        }
    }

    fn valid_index(&self, index: usize) -> bool {
        index < MAX_CNODE_SLOTS
    }

    pub fn lookup(&self, index: usize) -> Option<&Cap> {
        if !self.valid_index(index) {
            return None;
        }
        self.slots[index].get()
    }

    pub fn lookup_mut(&mut self, index: usize) -> Option<&mut CSlot> {
        if !self.valid_index(index) {
            return None;
        }
        Some(&mut self.slots[index])
    }

    pub fn insert(&mut self, index: usize, cap: Cap) -> Result<(), CapError> {
        if !self.valid_index(index) {
            return Err(CapError::InvalidSlot);
        }
        if !self.slots[index].is_empty() {
            return Err(CapError::SlotOccupied);
        }
        self.slots[index].set(cap);
        Ok(())
    }

    pub fn delete(&mut self, index: usize) -> Result<(), CapError> {
        if !self.valid_index(index) {
            return Err(CapError::InvalidSlot);
        }
        if self.slots[index].is_empty() {
            return Err(CapError::SlotEmpty);
        }
        self.slots[index].clear();
        Ok(())
    }

    /// Copy a capability from one slot to another within this CNode.
    pub fn copy_cap(&mut self, src: usize, dst: usize) -> Result<(), CapError> {
        if !self.valid_index(src) || !self.valid_index(dst) {
            return Err(CapError::InvalidSlot);
        }
        let src_cap = match self.slots[src].get() {
            Some(c) => *c,
            None => return Err(CapError::SlotEmpty),
        };
        if !src_cap.rights.contains(CapRights::GRANT) {
            return Err(CapError::InsufficientRights);
        }
        if !self.slots[dst].is_empty() {
            return Err(CapError::SlotOccupied);
        }
        self.slots[dst].set(src_cap);
        Ok(())
    }

    /// Mint: copy a capability with reduced rights and a new badge.
    ///
    /// The resulting capability's rights are the intersection of the source
    /// capability's rights and `new_rights`, ensuring rights can only be
    /// reduced, never escalated.
    pub fn mint_cap(
        &mut self,
        src: usize,
        dst: usize,
        new_rights: CapRights,
        badge: u64,
    ) -> Result<(), CapError> {
        if !self.valid_index(src) || !self.valid_index(dst) {
            return Err(CapError::InvalidSlot);
        }
        let src_cap = match self.slots[src].get() {
            Some(c) => *c,
            None => return Err(CapError::SlotEmpty),
        };
        if !src_cap.rights.contains(CapRights::GRANT) {
            return Err(CapError::InsufficientRights);
        }
        if !self.slots[dst].is_empty() {
            return Err(CapError::SlotOccupied);
        }
        let mut minted = src_cap;
        minted.rights = src_cap.rights.intersection(new_rights);
        minted.badge = badge;
        self.slots[dst].set(minted);
        Ok(())
    }
}
