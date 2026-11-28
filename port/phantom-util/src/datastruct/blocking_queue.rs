// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/datastruct/blocking_queue.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! `pub fn BlockingQueue(comptime T, comptime capacity) type`.
//! `std.Io.Mutex`/`Condition` become `std::sync::Mutex`/`Condvar` (D11 section 5).

pub type Size = u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Timeout {
    Instant,
    Forever,
    Ns(u64),
}

#[derive(Debug)]
pub enum Error {
    OutOfMemory,
}

pub struct BlockingQueue<T, const CAP: usize> {
    pub data: [Option<T>; CAP],
    pub write: Size,
    pub read: Size,
    pub len: Size,
}

impl<T, const CAP: usize> BlockingQueue<T, CAP> {
    pub fn create() -> Result<Self, Error> {
        todo!()
    }
    pub fn destroy(self) {
        todo!()
    }
    pub fn push(&mut self, value: T, timeout: Timeout) -> Size {
        todo!()
    }
    pub fn pop(&mut self) -> Option<T> {
        todo!()
    }
    pub fn len(&self) -> Size {
        todo!()
    }
    pub fn full(&self) -> bool {
        todo!()
    }
    pub fn notify(&self) {
        todo!()
    }
}
