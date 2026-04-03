pub mod rights;
pub mod cnode;

pub use rights::CapRights;
pub use cnode::{Cap, CapError, CapType, CNode, CSlot, MAX_CNODE_SLOTS};

/// The root CNode for the initial task's CSpace.
static mut ROOT_CNODE: CNode = CNode::new(6); // 2^6 = 64 slots

/// Initialize the capability system.
///
/// Creates the root CNode and populates it with initial capabilities:
/// - Slot 0: null cap (sentinel)
/// - Slot 1: self-referencing CNode cap pointing to the root CNode itself
pub fn init() {
    let root = unsafe { &mut *core::ptr::addr_of_mut!(ROOT_CNODE) };
    *root = CNode::new(6);

    let null_cap = Cap::null();
    let _ = root.insert(0, null_cap);

    let cnode_cap = Cap {
        cap_type: CapType::CNode,
        obj_ref: core::ptr::addr_of!(ROOT_CNODE) as u64,
        rights: CapRights::ALL,
        badge: 0,
        size_bits: 6,
    };
    let _ = root.insert(1, cnode_cap);
}

/// Get a shared reference to the root CNode.
///
/// # Safety
/// Caller must ensure no mutable aliases exist.
pub unsafe fn root_cnode() -> &'static CNode {
    unsafe { &*core::ptr::addr_of!(ROOT_CNODE) }
}

/// Get a mutable reference to the root CNode.
///
/// # Safety
/// Caller must ensure exclusive access (e.g., interrupts disabled, single-core).
pub unsafe fn root_cnode_mut() -> &'static mut CNode {
    unsafe { &mut *core::ptr::addr_of_mut!(ROOT_CNODE) }
}
