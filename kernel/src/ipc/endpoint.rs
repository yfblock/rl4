/// Synchronous IPC Endpoints (seL4-style).
///
/// An Endpoint is a kernel object that mediates synchronous, rendezvous-based
/// IPC between threads. Senders block until a receiver is ready, and vice versa.

pub const MAX_ENDPOINTS: usize = 32;
pub const MSG_REGS: usize = 4;

const MAX_WAITERS: usize = 8;

#[derive(Debug, Clone, Copy)]
pub struct Message {
    pub label: u64,
    pub badge: u64,
    /// Message registers MR0–MR3, transferred in-register for speed.
    pub mr: [u64; MSG_REGS],
}

impl Message {
    pub const fn empty() -> Self {
        Self {
            label: 0,
            badge: 0,
            mr: [0; MSG_REGS],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndpointError {
    SendQueueFull,
    RecvQueueFull,
}

pub struct Endpoint {
    send_queue: [Option<(usize, Message)>; MAX_WAITERS],
    recv_queue: [Option<usize>; MAX_WAITERS],
    send_count: usize,
    recv_count: usize,
    allocated: bool,
}

impl Endpoint {
    pub const fn new() -> Self {
        Self {
            send_queue: [None; MAX_WAITERS],
            recv_queue: [None; MAX_WAITERS],
            send_count: 0,
            recv_count: 0,
            allocated: false,
        }
    }

    pub fn is_allocated(&self) -> bool {
        self.allocated
    }

    pub fn set_allocated(&mut self, v: bool) {
        self.allocated = v;
    }

    /// Send a message through this endpoint.
    ///
    /// If a receiver is already waiting, the message is delivered immediately and
    /// the receiver is woken. Otherwise the sender is enqueued and blocked.
    pub fn send(&mut self, sender_id: usize, msg: Message) -> Result<(), EndpointError> {
        if let Some(receiver_id) = self.dequeue_receiver() {
            deliver(receiver_id, msg);
            super::wake_thread(receiver_id);
            Ok(())
        } else {
            self.enqueue_sender(sender_id, msg)?;
            super::block_thread(sender_id);
            Ok(())
        }
    }

    /// Receive a message from this endpoint.
    ///
    /// If a sender is already waiting, its message is returned immediately and
    /// the sender is woken. Otherwise the receiver is enqueued and blocked;
    /// `None` is returned and the message will be delivered when a sender arrives.
    pub fn recv(&mut self, receiver_id: usize) -> Result<Option<Message>, EndpointError> {
        if let Some((sender_id, msg)) = self.dequeue_sender() {
            super::wake_thread(sender_id);
            Ok(Some(msg))
        } else {
            self.enqueue_receiver(receiver_id)?;
            super::block_thread(receiver_id);
            Ok(None)
        }
    }

    /// Combined send-then-receive (seL4 `Call`).
    ///
    /// Sends `msg` on this endpoint and then immediately waits for a reply on
    /// the same endpoint.
    pub fn call(&mut self, caller_id: usize, msg: Message) -> Result<Option<Message>, EndpointError> {
        self.send(caller_id, msg)?;
        self.recv(caller_id)
    }

    /// Reply to a previous caller, then wait for the next message (seL4 `ReplyRecv`).
    pub fn reply_recv(
        &mut self,
        replier_id: usize,
        reply_msg: Message,
        reply_to_id: usize,
    ) -> Result<Option<Message>, EndpointError> {
        deliver(reply_to_id, reply_msg);
        super::wake_thread(reply_to_id);
        self.recv(replier_id)
    }

    fn enqueue_sender(&mut self, id: usize, msg: Message) -> Result<(), EndpointError> {
        if self.send_count >= MAX_WAITERS {
            return Err(EndpointError::SendQueueFull);
        }
        for slot in self.send_queue.iter_mut() {
            if slot.is_none() {
                *slot = Some((id, msg));
                self.send_count += 1;
                return Ok(());
            }
        }
        Err(EndpointError::SendQueueFull)
    }

    fn dequeue_sender(&mut self) -> Option<(usize, Message)> {
        for slot in self.send_queue.iter_mut() {
            if slot.is_some() {
                let entry = slot.take();
                self.send_count -= 1;
                return entry;
            }
        }
        None
    }

    fn enqueue_receiver(&mut self, id: usize) -> Result<(), EndpointError> {
        if self.recv_count >= MAX_WAITERS {
            return Err(EndpointError::RecvQueueFull);
        }
        for slot in self.recv_queue.iter_mut() {
            if slot.is_none() {
                *slot = Some(id);
                self.recv_count += 1;
                return Ok(());
            }
        }
        Err(EndpointError::RecvQueueFull)
    }

    fn dequeue_receiver(&mut self) -> Option<usize> {
        for slot in self.recv_queue.iter_mut() {
            if slot.is_some() {
                let id = slot.take();
                self.recv_count -= 1;
                return id;
            }
        }
        None
    }
}

fn deliver(thread_id: usize, msg: Message) {
    super::store_message(thread_id, msg);
}
