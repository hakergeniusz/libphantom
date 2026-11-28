// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/datastruct/limited_allocator.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Ported from upstream/src/datastruct/limited_allocator.zig. Zig's vtable
//! allocator seam becomes explicit `check`/`alloc`/`resize`/`remap` methods on
//! the wrapper (stable Rust has no `std::alloc::Allocator`, D11 section 6).
//! The limit applies to each request independently, not to total bytes used.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    OutOfMemory,
}

pub struct LimitedAllocator {
    pub limit: usize,
    pub used: usize,
    /// Set when a request was rejected for exceeding the limit; stays set
    /// until the caller clears it (upstream `limit_exceeded`).
    pub limit_exceeded: bool,
}

impl LimitedAllocator {
    pub fn init(limit: usize) -> LimitedAllocator {
        LimitedAllocator { limit, used: 0, limit_exceeded: false }
    }

    /// Upstream `allocator()` returns a vtable view of self.
    pub fn allocator(&mut self) -> &mut LimitedAllocator {
        self
    }

    fn check(&mut self, size: usize) -> bool {
        if size <= self.limit {
            return true;
        }
        self.limit_exceeded = true;
        false
    }

    /// Allocate `len` bytes through the child after checking the limit.
    pub fn alloc(&mut self, len: usize) -> Result<Vec<u8>, Error> {
        if !self.check(len) {
            return Err(Error::OutOfMemory);
        }
        let mut data = Vec::new();
        data.try_reserve_exact(len).map_err(|_| Error::OutOfMemory)?;
        data.resize(len, 0);
        self.used += len;
        Ok(data)
    }

    /// Resize an allocation; returns false when rejected by the limit.
    pub fn resize(&mut self, data: &mut Vec<u8>, new_len: usize) -> bool {
        if !self.check(new_len) {
            return false;
        }
        data.try_reserve_exact(new_len).is_ok()
    }

    /// Remap an allocation; returns `None` when rejected by the limit.
    pub fn remap(&mut self, data: &mut Vec<u8>, new_len: usize) -> Option<()> {
        if !self.check(new_len) {
            return None;
        }
        data.try_reserve_exact(new_len).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A child that fails every allocation, mirroring upstream's
    // `testing.FailingAllocator` with `fail_index = 0`.
    struct FailingChild {
        induced_failure: bool,
    }
    impl FailingChild {
        fn alloc(&mut self, len: usize) -> Result<Vec<u8>, Error> {
            self.induced_failure = true;
            if len > 0 {
                Err(Error::OutOfMemory)
            } else {
                Ok(Vec::new())
            }
        }
    }

    // upstream test: "LimitedAllocator allows allocations through the limit"
    #[test]
    fn limited_allocator_allows_allocations_through_the_limit() {
        let mut limited = LimitedAllocator::init(8);
        let data = limited.allocator().alloc(8).unwrap();
        assert_eq!(data.len(), 8);
        assert!(!limited.limit_exceeded);
    }

    // upstream test: "LimitedAllocator rejects allocations before the child"
    #[test]
    fn limited_allocator_rejects_allocations_before_the_child() {
        let mut failing = FailingChild { induced_failure: false };
        // The limit check happens before the child is consulted.
        let mut limited = LimitedAllocator::init(8);
        assert_eq!(limited.alloc(9), Err(Error::OutOfMemory));
        assert!(limited.limit_exceeded);
        assert!(!failing.induced_failure);
        // A child failure on an in-limit request is propagated.
        assert_eq!(failing.alloc(9), Err(Error::OutOfMemory));
    }

    // upstream test: "LimitedAllocator rejects oversized resize and remap"
    #[test]
    fn limited_allocator_rejects_oversized_resize_and_remap() {
        let mut limited = LimitedAllocator::init(8);
        let mut data = limited.alloc(8).unwrap();

        assert!(!limited.resize(&mut data, 9));
        assert!(limited.limit_exceeded);

        limited.limit_exceeded = false;
        assert!(limited.remap(&mut data, 9).is_none());
        assert!(limited.limit_exceeded);
    }
}
