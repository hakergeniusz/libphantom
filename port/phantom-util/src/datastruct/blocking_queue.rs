// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/datastruct/blocking_queue.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Fixed-size SPSC blocking queue ported from upstream/src/datastruct/blocking_queue.zig.
//!
//! Upstream `std.Io.Mutex` / `std.Io.Condition` become `std::sync::Mutex` /
//! `Condvar` (D11 section 5). The queue state lives inside one mutex because
//! Rust's borrow checker requires it; field names and control flow otherwise
//! mirror the Zig source.

use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::Duration;

pub type Size = u32;

/// Upstream `Timeout` tagged union.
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

struct Inner<T, const CAP: usize> {
    /// The values are `None` until written (upstream `undefined`).
    data: [Option<T>; CAP],
    write: Size,
    read: Size,
    len: Size,
    not_full_waiters: usize,
}

pub struct BlockingQueue<T, const CAP: usize> {
    /// The big mutex that must be held to read/write.
    mutex: Mutex<Inner<T, CAP>>,
    /// Signalled when the queue is no longer full (for writers).
    cond_not_full: Condvar,
}

impl<T, const CAP: usize> BlockingQueue<T, CAP> {
    const BOUNDS: Size = CAP as Size;

    /// Allocate the blocking queue (upstream `create(alloc)`).
    pub fn create() -> Result<Self, Error> {
        Ok(BlockingQueue {
            mutex: Mutex::new(Inner {
                data: std::array::from_fn(|_| None),
                write: 0,
                read: 0,
                len: 0,
                not_full_waiters: 0,
            }),
            cond_not_full: Condvar::new(),
        })
    }

    /// Free all resources (upstream `destroy(self, alloc)`). Rust drops it.
    pub fn destroy(self) {}

    /// Push a value, returning the queue size after the push. Zero means
    /// the push failed (upstream contract).
    pub fn push(&self, value: T, timeout: Timeout) -> Size {
        let mut inner = self.mutex.lock().unwrap();
        if Self::full_locked(&inner) {
            match timeout {
                Timeout::Instant => return 0,
                Timeout::Forever => {
                    inner.not_full_waiters += 1;
                    while Self::full_locked(&inner) {
                        inner = self.cond_not_full.wait(inner).unwrap();
                    }
                    inner.not_full_waiters -= 1;
                }
                Timeout::Ns(ns) => {
                    inner.not_full_waiters += 1;
                    let (guard, _) = self
                        .cond_not_full
                        .wait_timeout(inner, Duration::from_nanos(ns))
                        .unwrap();
                    inner = guard;
                    inner.not_full_waiters -= 1;
                }
            }
            // Still full (e.g. interrupted): the write failed.
            if Self::full_locked(&inner) {
                return 0;
            }
        }

        let w = inner.write as usize;
        inner.data[w] = Some(value);
        inner.write += 1;
        if inner.write >= Self::BOUNDS {
            inner.write -= Self::BOUNDS;
        }
        inner.len += 1;
        inner.len
    }

    /// Pop a value without blocking (upstream `pop`).
    pub fn pop(&self) -> Option<T> {
        let mut inner = self.mutex.lock().unwrap();
        if inner.len == 0 {
            return None;
        }
        let n = inner.read;
        inner.read += 1;
        if inner.read >= Self::BOUNDS {
            inner.read -= Self::BOUNDS;
        }
        inner.len -= 1;
        if inner.not_full_waiters > 0 {
            self.cond_not_full.notify_one();
        }
        inner.data[n as usize].take()
    }

    /// Hold the big mutex while draining all values (upstream `drain`).
    /// Call `deinit` on the iterator to release the lock and notify waiters.
    pub fn drain(&self) -> DrainIterator<'_, T, CAP> {
        let guard = self.mutex.lock().unwrap();
        DrainIterator { queue: self, guard: Some(guard) }
    }

    /// Number of unread items (upstream `len`).
    pub fn len(&self) -> Size {
        self.mutex.lock().unwrap().len
    }

    /// True if the queue is full (upstream `full`).
    pub fn full(&self) -> bool {
        Self::full_locked(&self.mutex.lock().unwrap())
    }

    /// Notify a waiter on a full queue (upstream `notify`).
    pub fn notify(&self) {
        let inner = self.mutex.lock().unwrap();
        if inner.not_full_waiters > 0 {
            self.cond_not_full.notify_one();
        }
    }

    fn full_locked(inner: &Inner<T, CAP>) -> bool {
        inner.len == Self::BOUNDS
    }
}

/// Upstream `DrainIterator`: holds the queue lock until `deinit`.
pub struct DrainIterator<'a, T, const CAP: usize> {
    queue: &'a BlockingQueue<T, CAP>,
    guard: Option<MutexGuard<'a, Inner<T, CAP>>>,
}

impl<T, const CAP: usize> DrainIterator<'_, T, CAP> {
    pub fn next(&mut self) -> Option<T> {
        let inner = self.guard.as_mut().unwrap();
        if inner.len == 0 {
            return None;
        }
        let n = inner.read;
        inner.read += 1;
        if inner.read >= BlockingQueue::<T, CAP>::BOUNDS {
            inner.read -= BlockingQueue::<T, CAP>::BOUNDS;
        }
        inner.len -= 1;
        inner.data[n as usize].take()
    }

    pub fn deinit(mut self) {
        let inner = self.guard.take().unwrap();
        if inner.not_full_waiters > 0 {
            self.queue.cond_not_full.notify_one();
        }
        drop(inner);
    }
}

impl<T, const CAP: usize> Drop for DrainIterator<'_, T, CAP> {
    fn drop(&mut self) {
        if let Some(inner) = self.guard.take() {
            if inner.not_full_waiters > 0 {
                self.queue.cond_not_full.notify_one();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "basic push and pop"
    #[test]
    fn basic_push_and_pop() {
        let q = BlockingQueue::<u64, 4>::create().unwrap();

        // Should have no values
        assert!(q.pop().is_none());

        // Push until we're full
        assert_eq!(1, q.push(1, Timeout::Instant));
        assert_eq!(2, q.push(2, Timeout::Instant));
        assert_eq!(3, q.push(3, Timeout::Instant));
        assert_eq!(4, q.push(4, Timeout::Instant));
        assert_eq!(0, q.push(5, Timeout::Instant));

        // Pop!
        assert_eq!(q.pop(), Some(1));
        assert_eq!(q.pop(), Some(2));
        assert_eq!(q.pop(), Some(3));
        assert_eq!(q.pop(), Some(4));
        assert!(q.pop().is_none());

        // Drain does nothing
        let mut it = q.drain();
        assert!(it.next().is_none());
        it.deinit();

        // Verify we can still push
        assert_eq!(1, q.push(1, Timeout::Instant));
    }

    // upstream test: "timed push"
    #[test]
    fn timed_push() {
        let q = BlockingQueue::<u64, 1>::create().unwrap();

        assert_eq!(1, q.push(1, Timeout::Instant));
        assert_eq!(0, q.push(2, Timeout::Instant));

        // Timed push should fail
        assert_eq!(0, q.push(2, Timeout::Ns(1000)));
    }
}
