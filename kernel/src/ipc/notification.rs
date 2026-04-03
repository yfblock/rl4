/// Asynchronous Notifications (seL4-style).
///
/// A Notification is a lightweight, non-blocking signaling mechanism.
/// Signals are accumulated via bitwise OR into a notification word.

pub const MAX_NOTIFICATIONS: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationError {
    AlreadyWaiting,
}

pub struct Notification {
    /// Accumulated signal bits (badge values OR'd together).
    word: u64,
    /// Thread currently blocked waiting on this notification, if any.
    waiting: Option<usize>,
    allocated: bool,
}

impl Notification {
    pub const fn new() -> Self {
        Self {
            word: 0,
            waiting: None,
            allocated: false,
        }
    }

    pub fn is_allocated(&self) -> bool {
        self.allocated
    }

    pub fn set_allocated(&mut self, v: bool) {
        self.allocated = v;
    }

    /// Signal a notification by OR-ing `badge` into the notification word.
    ///
    /// If a thread is blocked waiting on this notification, it is woken
    /// immediately and receives the accumulated word (which is then cleared).
    pub fn signal(&mut self, badge: u64) {
        self.word |= badge;

        if let Some(thread_id) = self.waiting.take() {
            deliver(thread_id, self.word);
            self.word = 0;
            super::wake_thread(thread_id);
        }
    }

    /// Wait on a notification.
    ///
    /// If signals have already been accumulated (`word != 0`), the current word
    /// is returned immediately and cleared. Otherwise the calling thread is
    /// blocked until a signal arrives.
    pub fn wait(&mut self, thread_id: usize) -> Result<Option<u64>, NotificationError> {
        if self.word != 0 {
            let w = self.word;
            self.word = 0;
            Ok(Some(w))
        } else {
            if self.waiting.is_some() {
                return Err(NotificationError::AlreadyWaiting);
            }
            self.waiting = Some(thread_id);
            super::block_thread(thread_id);
            Ok(None)
        }
    }

    /// Poll without blocking. Returns `Some(word)` if signals are pending.
    pub fn poll(&mut self) -> Option<u64> {
        if self.word != 0 {
            let w = self.word;
            self.word = 0;
            Some(w)
        } else {
            None
        }
    }

    /// Cancel a pending wait, if any. Returns the thread id that was waiting.
    pub fn cancel_wait(&mut self) -> Option<usize> {
        self.waiting.take()
    }
}

fn deliver(thread_id: usize, word: u64) {
    super::store_notification_word(thread_id, word);
}
