pub mod endpoint;
pub mod notification;

pub use endpoint::{Endpoint, EndpointError, Message, MSG_REGS, MAX_ENDPOINTS};
pub use notification::{Notification, NotificationError, MAX_NOTIFICATIONS};

use core::ptr::addr_of_mut;
use crate::task::tcb::{self, ThreadState};

const MAX_THREADS: usize = tcb::MAX_THREADS;

static mut PENDING_MSGS: [Option<Message>; MAX_THREADS] = [None; MAX_THREADS];
static mut PENDING_NTFN: [Option<u64>; MAX_THREADS] = [None; MAX_THREADS];

pub(crate) fn block_thread(id: usize) {
    tcb::get(id).state = ThreadState::Blocked;
}

pub(crate) fn wake_thread(id: usize) {
    let t = tcb::get(id);
    if t.state == ThreadState::Blocked {
        t.state = ThreadState::Ready;
    }
}

pub fn store_message(thread_id: usize, msg: Message) {
    if thread_id < MAX_THREADS {
        unsafe { (&mut *addr_of_mut!(PENDING_MSGS))[thread_id] = Some(msg); }
    }
}

pub fn take_message(thread_id: usize) -> Option<Message> {
    if thread_id < MAX_THREADS {
        unsafe { (&mut *addr_of_mut!(PENDING_MSGS))[thread_id].take() }
    } else {
        None
    }
}

pub fn store_notification_word(thread_id: usize, word: u64) {
    if thread_id < MAX_THREADS {
        unsafe { (&mut *addr_of_mut!(PENDING_NTFN))[thread_id] = Some(word); }
    }
}

pub fn take_notification_word(thread_id: usize) -> Option<u64> {
    if thread_id < MAX_THREADS {
        unsafe { (&mut *addr_of_mut!(PENDING_NTFN))[thread_id].take() }
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// Global object pools
// ---------------------------------------------------------------------------

static mut ENDPOINTS: [Endpoint; MAX_ENDPOINTS] = {
    const INIT: Endpoint = Endpoint::new();
    [INIT; MAX_ENDPOINTS]
};

static mut NOTIFICATIONS: [Notification; MAX_NOTIFICATIONS] = {
    const INIT: Notification = Notification::new();
    [INIT; MAX_NOTIFICATIONS]
};

pub fn alloc_endpoint() -> Option<usize> {
    let eps = unsafe { &mut *addr_of_mut!(ENDPOINTS) };
    for (i, ep) in eps.iter_mut().enumerate() {
        if !ep.is_allocated() {
            ep.set_allocated(true);
            return Some(i);
        }
    }
    None
}

pub fn free_endpoint(index: usize) {
    if index < MAX_ENDPOINTS {
        unsafe { (&mut *addr_of_mut!(ENDPOINTS))[index] = Endpoint::new(); }
    }
}

pub unsafe fn get_endpoint_mut(index: usize) -> Option<&'static mut Endpoint> {
    if index >= MAX_ENDPOINTS { return None; }
    let eps = &mut *addr_of_mut!(ENDPOINTS);
    if eps[index].is_allocated() { Some(&mut eps[index]) } else { None }
}

pub fn alloc_notification() -> Option<usize> {
    let ntfns = unsafe { &mut *addr_of_mut!(NOTIFICATIONS) };
    for (i, ntfn) in ntfns.iter_mut().enumerate() {
        if !ntfn.is_allocated() {
            ntfn.set_allocated(true);
            return Some(i);
        }
    }
    None
}

pub fn free_notification(index: usize) {
    if index < MAX_NOTIFICATIONS {
        unsafe { (&mut *addr_of_mut!(NOTIFICATIONS))[index] = Notification::new(); }
    }
}

pub unsafe fn get_notification_mut(index: usize) -> Option<&'static mut Notification> {
    if index >= MAX_NOTIFICATIONS { return None; }
    let ntfns = &mut *addr_of_mut!(NOTIFICATIONS);
    if ntfns[index].is_allocated() { Some(&mut ntfns[index]) } else { None }
}
