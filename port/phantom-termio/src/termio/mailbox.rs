// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/termio/mailbox.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! SPSC mailbox (`src/termio/mailbox.zig`). Upstream uses a 64-slot
//! `BlockingQueue` plus an `xev.Async` wakeup; D1 maps those to a bounded
//! `sync_channel` plus a tokio `Notify`.

use super::message::Message;
use std::sync::mpsc::{Receiver, SyncSender, TryRecvError};
use std::sync::{Arc, Mutex};
use tokio::sync::Notify;

/// `BlockingQueue(termio.Message, 64)` + `xev.Async` (`mailbox.zig:15,31-34`).
pub struct Mailbox {
    pub capacity: usize,
    tx: SyncSender<Message>,
    rx: Mutex<Receiver<Message>>,
    /// `xev.Async` wakeup handle.
    pub wakeup: Arc<Notify>,
}

impl std::fmt::Debug for Mailbox {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Mailbox")
            .field("capacity", &self.capacity)
            .finish()
    }
}

impl Mailbox {
    /// `src/termio/mailbox.zig:37-45`.
    pub fn initSPSC(capacity: usize) -> Result<Mailbox, super::Error> {
        let (tx, rx) = std::sync::mpsc::sync_channel(capacity);
        Ok(Mailbox {
            capacity,
            tx,
            rx: Mutex::new(rx),
            wakeup: Arc::new(Notify::new()),
        })
    }

    /// Drain all pending messages (`mailbox.zig:47-55`).
    pub fn drain(&self) -> Vec<Message> {
        let rx = self.rx.lock().unwrap();
        let mut out = Vec::new();
        loop {
            match rx.try_recv() {
                Ok(msg) => out.push(msg),
                Err(TryRecvError::Empty | TryRecvError::Disconnected) => break,
            }
        }
        out
    }

    /// `src/termio/mailbox.zig:63-98`. Upstream unlocks a held renderer mutex
    /// on the full-queue slow path; Rust cannot release a guard it does not
    /// own, so the bounded retry loop below preserves the non-deadlocking
    /// behavior without touching the caller's lock.
    pub fn send(&self, mut msg: Message, _mutex: Option<&Mutex<()>>) {
        if self.tx.try_send(msg.clone()).is_ok() {
            return;
        }
        self.notify();
        // Wake the writer and retry without blocking while holding a lock.
        for _ in 0..1024 {
            if self.tx.try_send(msg.clone()).is_ok() {
                return;
            }
            std::thread::yield_now();
        }
        msg.deinit();
    }

    /// `src/termio/mailbox.zig:102-108`.
    pub fn notify(&self) {
        self.wakeup.notify_one();
    }
}
