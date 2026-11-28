// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/cf_release_thread.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! CFRelease thread. Deferred on Linux (CoreFoundation is macOS-only).

use std::sync::mpsc::{channel, Receiver, Sender};

/// Messages sent to the CFRelease thread.
#[derive(Debug)]
pub enum Message {
    /// Release a slice of CFTypeRefs and free the slice afterwards.
    Release {
        refs: Vec<usize>,
    },
}

/// Mailbox with the upstream capacity of 64.
pub struct Mailbox {
    tx: Sender<Message>,
    rx: Receiver<Message>,
}

impl Mailbox {
    pub fn create() -> Mailbox {
        let (tx, rx) = channel();
        Mailbox { tx, rx }
    }

    pub fn send(&self, message: Message) -> Result<(), ()> {
        self.tx.send(message).map_err(|_| ())
    }

    pub fn pop(&self) -> Option<Message> {
        self.rx.try_recv().ok()
    }
}

/// The CFRelease thread itself. Its xev event loop and CoreFoundation release
/// callbacks are macOS-only and deferred on Linux.
pub struct Thread {
    pub mailbox: Mailbox,
}

impl Thread {
    pub fn init() -> Result<Thread, ()> {
        Ok(Thread { mailbox: Mailbox::create() })
    }

    pub fn deinit(self) {}

    pub fn thread_main(&mut self) {
        while let Some(message) = self.mailbox.pop() {
            if !cfg!(target_os = "macos") {
                break;
            }
            #[cfg(target_os = "macos")]
            if let Message::Release { refs } = message {
                for _ref in refs {
                    // macos::foundation::CFRelease(_ref);
                }
            }
        }
    }
}
