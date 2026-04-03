use rl4_arch::TrapFrame;
use crate::cap::{self, Cap, CapType, CapRights};
use crate::ipc::{self, Message};
use crate::task::scheduler;
use super::*;

fn frame_to_msg(frame: &TrapFrame) -> Message {
    Message {
        label: frame.arg1(),
        badge: 0,
        mr: [frame.arg2(), frame.arg3(), frame.arg4(), frame.arg5()],
    }
}

fn msg_to_frame(frame: &mut TrapFrame, msg: &Message) {
    frame.set_arg1(msg.badge);
    frame.set_arg2(msg.mr[0]);
    frame.set_arg3(msg.mr[1]);
    frame.set_arg4(msg.mr[2]);
    frame.set_arg5(msg.mr[3]);
}

fn lookup_cap(slot: u64) -> Option<Cap> {
    let root = unsafe { cap::root_cnode() };
    root.lookup(slot as usize).copied()
}

fn cap_err_to_code(e: cap::CapError) -> u64 {
    match e {
        cap::CapError::InvalidSlot       => ERR_INVALID_CAP,
        cap::CapError::SlotOccupied      => ERR_SLOT_OCCUPIED,
        cap::CapError::SlotEmpty         => ERR_SLOT_EMPTY,
        cap::CapError::InsufficientRights => ERR_INSUFFICIENT_RIGHTS,
    }
}

pub fn sys_send(frame: &mut TrapFrame) {
    let cap = match lookup_cap(frame.arg0()) {
        Some(c) if c.cap_type == CapType::Endpoint => c,
        _ => { frame.set_return(ERR_INVALID_CAP); return; }
    };
    if !cap.rights.contains(CapRights::WRITE) {
        frame.set_return(ERR_INSUFFICIENT_RIGHTS); return;
    }
    let mut msg = frame_to_msg(frame);
    msg.badge = cap.badge;
    let tid = scheduler::current_id();
    let ep = match unsafe { ipc::get_endpoint_mut(cap.obj_ref as usize) } {
        Some(ep) => ep,
        None => { frame.set_return(ERR_INVALID_CAP); return; }
    };
    match ep.send(tid, msg) {
        Ok(()) => frame.set_return(0),
        Err(_) => frame.set_return(ERR_QUEUE_FULL),
    }
}

pub fn sys_recv(frame: &mut TrapFrame) {
    let cap = match lookup_cap(frame.arg0()) {
        Some(c) if c.cap_type == CapType::Endpoint => c,
        _ => { frame.set_return(ERR_INVALID_CAP); return; }
    };
    if !cap.rights.contains(CapRights::READ) {
        frame.set_return(ERR_INSUFFICIENT_RIGHTS); return;
    }
    let tid = scheduler::current_id();
    let ep = match unsafe { ipc::get_endpoint_mut(cap.obj_ref as usize) } {
        Some(ep) => ep,
        None => { frame.set_return(ERR_INVALID_CAP); return; }
    };
    match ep.recv(tid) {
        Ok(Some(msg)) => { msg_to_frame(frame, &msg); frame.set_return(0); }
        Ok(None) => {
            scheduler::schedule();
            if let Some(msg) = ipc::take_message(tid) { msg_to_frame(frame, &msg); }
            frame.set_return(0);
        }
        Err(_) => frame.set_return(ERR_QUEUE_FULL),
    }
}

pub fn sys_call(frame: &mut TrapFrame) {
    let cap = match lookup_cap(frame.arg0()) {
        Some(c) if c.cap_type == CapType::Endpoint => c,
        _ => { frame.set_return(ERR_INVALID_CAP); return; }
    };
    if !cap.rights.contains(CapRights::READ.union(CapRights::WRITE)) {
        frame.set_return(ERR_INSUFFICIENT_RIGHTS); return;
    }
    let mut msg = frame_to_msg(frame);
    msg.badge = cap.badge;
    let tid = scheduler::current_id();
    let ep = match unsafe { ipc::get_endpoint_mut(cap.obj_ref as usize) } {
        Some(ep) => ep,
        None => { frame.set_return(ERR_INVALID_CAP); return; }
    };
    match ep.call(tid, msg) {
        Ok(Some(r)) => { msg_to_frame(frame, &r); frame.set_return(0); }
        Ok(None) => {
            scheduler::schedule();
            if let Some(r) = ipc::take_message(tid) { msg_to_frame(frame, &r); }
            frame.set_return(0);
        }
        Err(_) => frame.set_return(ERR_QUEUE_FULL),
    }
}

pub fn sys_reply_recv(frame: &mut TrapFrame) {
    let cap = match lookup_cap(frame.arg0()) {
        Some(c) if c.cap_type == CapType::Endpoint => c,
        _ => { frame.set_return(ERR_INVALID_CAP); return; }
    };
    let reply_to = frame.arg1() as usize;
    let reply_msg = Message {
        label: 0, badge: cap.badge,
        mr: [frame.arg2(), frame.arg3(), frame.arg4(), frame.arg5()],
    };
    let tid = scheduler::current_id();
    let ep = match unsafe { ipc::get_endpoint_mut(cap.obj_ref as usize) } {
        Some(ep) => ep,
        None => { frame.set_return(ERR_INVALID_CAP); return; }
    };
    match ep.reply_recv(tid, reply_msg, reply_to) {
        Ok(Some(msg)) => { msg_to_frame(frame, &msg); frame.set_return(0); }
        Ok(None) => {
            scheduler::schedule();
            if let Some(msg) = ipc::take_message(tid) { msg_to_frame(frame, &msg); }
            frame.set_return(0);
        }
        Err(_) => frame.set_return(ERR_QUEUE_FULL),
    }
}

pub fn sys_yield(frame: &mut TrapFrame) {
    frame.set_return(0);
    scheduler::schedule();
}

pub fn sys_untyped_retype(frame: &mut TrapFrame) {
    let ut_cap = match lookup_cap(frame.arg0()) {
        Some(c) if c.cap_type == CapType::Untyped => c,
        _ => { frame.set_return(ERR_INVALID_CAP); return; }
    };
    if !ut_cap.rights.contains(CapRights::WRITE) {
        frame.set_return(ERR_INSUFFICIENT_RIGHTS); return;
    }
    let new_type = frame.arg1();
    let size_bits = frame.arg2() as u8;
    let dest_slot = frame.arg3() as usize;

    let new_cap = match new_type {
        t if t == CapType::Endpoint as u64 => {
            match ipc::alloc_endpoint() {
                Some(idx) => Cap { cap_type: CapType::Endpoint, obj_ref: idx as u64, rights: CapRights::ALL, badge: 0, size_bits: 0 },
                None => { frame.set_return(ERR_NO_MEMORY); return; }
            }
        }
        t if t == CapType::Notification as u64 => {
            match ipc::alloc_notification() {
                Some(idx) => Cap { cap_type: CapType::Notification, obj_ref: idx as u64, rights: CapRights::ALL, badge: 0, size_bits: 0 },
                None => { frame.set_return(ERR_NO_MEMORY); return; }
            }
        }
        t if t == CapType::Frame as u64 => {
            let ut = match crate::mem::untyped::pool_mut().get_mut(ut_cap.obj_ref as usize) {
                Some(u) => u, None => { frame.set_return(ERR_INVALID_CAP); return; }
            };
            match ut.retype(4096) {
                Some(phys) => Cap { cap_type: CapType::Frame, obj_ref: phys, rights: CapRights::ALL, badge: 0, size_bits: 12 },
                None => { frame.set_return(ERR_NO_MEMORY); return; }
            }
        }
        t if t == CapType::CNode as u64 => {
            let obj_size = core::mem::size_of::<crate::cap::CSlot>() * (1usize << size_bits);
            let ut = match crate::mem::untyped::pool_mut().get_mut(ut_cap.obj_ref as usize) {
                Some(u) => u, None => { frame.set_return(ERR_INVALID_CAP); return; }
            };
            match ut.retype(obj_size) {
                Some(phys) => Cap { cap_type: CapType::CNode, obj_ref: phys, rights: CapRights::ALL, badge: 0, size_bits },
                None => { frame.set_return(ERR_NO_MEMORY); return; }
            }
        }
        _ => { frame.set_return(ERR_INVALID_ARG); return; }
    };
    let root = unsafe { cap::root_cnode_mut() };
    match root.insert(dest_slot, new_cap) {
        Ok(()) => frame.set_return(0),
        Err(e) => frame.set_return(cap_err_to_code(e)),
    }
}

pub fn sys_tcb_configure(frame: &mut TrapFrame) {
    let dest_slot = frame.arg0() as usize;
    let entry = frame.arg1();
    let entry_fn: fn() = unsafe { core::mem::transmute(entry) };
    let tid = crate::task::tcb::create(entry_fn);
    let tcb_cap = Cap { cap_type: CapType::TCB, obj_ref: tid as u64, rights: CapRights::ALL, badge: 0, size_bits: 0 };
    let root = unsafe { cap::root_cnode_mut() };
    match root.insert(dest_slot, tcb_cap) {
        Ok(()) => frame.set_return(0),
        Err(e) => frame.set_return(cap_err_to_code(e)),
    }
}

pub fn sys_cnode_copy(frame: &mut TrapFrame) {
    let root = unsafe { cap::root_cnode_mut() };
    match root.copy_cap(frame.arg0() as usize, frame.arg1() as usize) {
        Ok(()) => frame.set_return(0),
        Err(e) => frame.set_return(cap_err_to_code(e)),
    }
}

pub fn sys_cnode_mint(frame: &mut TrapFrame) {
    let rights = CapRights::new(frame.arg2() as u8);
    let badge = frame.arg3();
    let root = unsafe { cap::root_cnode_mut() };
    match root.mint_cap(frame.arg0() as usize, frame.arg1() as usize, rights, badge) {
        Ok(()) => frame.set_return(0),
        Err(e) => frame.set_return(cap_err_to_code(e)),
    }
}

pub fn sys_cnode_delete(frame: &mut TrapFrame) {
    let root = unsafe { cap::root_cnode_mut() };
    match root.delete(frame.arg0() as usize) {
        Ok(()) => frame.set_return(0),
        Err(e) => frame.set_return(cap_err_to_code(e)),
    }
}

pub fn sys_debug_putchar(frame: &mut TrapFrame) {
    crate::serial::write_byte(frame.arg0() as u8);
    frame.set_return(0);
}

pub fn sys_get_ticks(frame: &mut TrapFrame) {
    frame.set_return(rl4_arch::get_ticks());
}

pub fn sys_get_timer_freq(frame: &mut TrapFrame) {
    frame.set_return(rl4_arch::get_timer_freq());
}

pub fn sys_ipc_bench(frame: &mut TrapFrame) {
    let iters = frame.arg0();
    let (total, done) = crate::bench::run_pingpong(iters);
    frame.set_return(0);
    frame.set_arg1(total);
    frame.set_arg2(done);
}

pub fn sys_ntfn_bench(frame: &mut TrapFrame) {
    let iters = frame.arg0();
    let (total, done) = crate::bench::run_notification(iters);
    frame.set_return(0);
    frame.set_arg1(total);
    frame.set_arg2(done);
}
