// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/datastruct/untouched_pool.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Fixed-size item pool whose bookkeeping never touches item memory, ported
//! from upstream/src/datastruct/untouched_pool.zig (D2). The free list is a
//! separate `Vec` and each item is allocated individually with the requested
//! alignment; the pool never reads/writes an item until the caller does.

use std::alloc::{alloc, dealloc, Layout};
use std::mem::{align_of, size_of};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alignment {
    One,
    Two,
    Four,
    Eight,
    Sixteen,
}

impl Alignment {
    fn bytes(self) -> usize {
        match self {
            Alignment::One => 1,
            Alignment::Two => 2,
            Alignment::Four => 4,
            Alignment::Eight => 8,
            Alignment::Sixteen => 16,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    OutOfMemory,
}

/// Backing allocator for items (upstream's `allocator` field). Injectable so
/// tests can use a fixed buffer and observe whether item memory is touched.
pub trait ItemAlloc {
    fn alloc(&mut self, layout: Layout) -> Result<*mut u8, Error>;
    fn dealloc(&mut self, ptr: *mut u8, layout: Layout);
}

pub struct HeapAlloc;
impl ItemAlloc for HeapAlloc {
    fn alloc(&mut self, layout: Layout) -> Result<*mut u8, Error> {
        // SAFETY: layout has non-zero size for every pool item type used here.
        let ptr = unsafe { alloc(layout) };
        if ptr.is_null() {
            Err(Error::OutOfMemory)
        } else {
            Ok(ptr)
        }
    }
    fn dealloc(&mut self, ptr: *mut u8, layout: Layout) {
        // SAFETY: ptr came from this allocator with the same layout.
        unsafe { dealloc(ptr, layout) }
    }
}

/// Reset mode mirroring `std.heap.ArenaAllocator.ResetMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResetMode {
    FreeAll,
    RetainCapacity,
    RetainWithLimit(usize),
}

pub struct UntouchedPool<T> {
    /// Free items, most recently destroyed first.
    pub free: Vec<*mut T>,
    /// Items allocated from the item allocator, free or in use.
    pub live: usize,
    layout: Layout,
    /// Item allocator.
    pub allocator: Box<dyn ItemAlloc>,
}

impl<T> UntouchedPool<T> {
    /// Create a pool with `preheat` items already allocated.
    pub fn initCapacity(
        alignment: Alignment,
        preheat: usize,
        allocator: Box<dyn ItemAlloc>,
    ) -> Result<Self, Error> {
        let align = alignment.bytes().max(align_of::<T>());
        let layout = Layout::from_size_align(size_of::<T>(), align).map_err(|_| Error::OutOfMemory)?;
        let mut self_ = UntouchedPool {
            free: Vec::new(),
            live: 0,
            layout,
            allocator,
        };
        self_.free.try_reserve_exact(preheat).map_err(|_| Error::OutOfMemory)?;
        for _ in 0..preheat {
            let item = self_.alloc_item()?;
            self_.free.push(item);
        }
        Ok(self_)
    }

    fn alloc_item(&mut self) -> Result<*mut T, Error> {
        // Reserve the free-list slot before allocating so destroy() cannot
        // need to grow it (upstream invariant `free.capacity >= live`).
        // `try_reserve(1)` only checks `len + 1`, which never grows an empty
        // Vec; reserve up to `live + 1` instead.
        if self.free.capacity() < self.live + 1 {
            let needed = (self.live + 1).saturating_sub(self.free.len());
            self.free.try_reserve_exact(needed).map_err(|_| Error::OutOfMemory)?;
        }
        let ptr = self.allocator.alloc(self.layout)?;
        self.live += 1;
        Ok(ptr as *mut T)
    }

    /// Free all items and the free list. Every item must have been returned.
    pub fn deinit(mut self) {
        assert_eq!(self.live, self.free.len());
        for ptr in &self.free {
            self.allocator.dealloc(*ptr as *mut u8, self.layout);
        }
        self.free.clear();
        self.live = 0;
    }

    /// Trim free items so retained bytes fit `mode`; always succeeds.
    pub fn reset(&mut self, mode: ResetMode) -> bool {
        assert_eq!(self.live, self.free.len());
        let retain_items = match mode {
            ResetMode::FreeAll => 0,
            ResetMode::RetainCapacity => return true,
            ResetMode::RetainWithLimit(limit) => limit / size_of::<T>(),
        };
        while self.free.len() > retain_items {
            let item = self.free.pop().unwrap();
            self.allocator.dealloc(item as *mut u8, self.layout);
            self.live -= 1;
        }
        true
    }

    /// Number of allocated-but-unused items.
    pub fn freeCount(&self) -> usize {
        self.free.len()
    }

    /// Get an item from the free list, or allocate a new one.
    pub fn create(&mut self) -> Result<*mut T, Error> {
        if let Some(item) = self.free.pop() {
            return Ok(item);
        }
        self.alloc_item()
    }

    /// Return an item to the free list, untouched and unzeroed.
    pub fn destroy(&mut self, item: *mut T) {
        assert!(self.free.len() < self.live);
        self.free.push(item);
    }

    /// Return an item straight to the item allocator instead of the free list.
    pub fn release(&mut self, item: *mut T) {
        assert!(self.free.len() < self.live);
        self.allocator.dealloc(item as *mut u8, self.layout);
        self.live -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: usize = 4096;
    type Item = [u8; PAGE];

    fn test_pool(preheat: usize) -> UntouchedPool<Item> {
        UntouchedPool::<Item>::initCapacity(Alignment::One, preheat, Box::new(HeapAlloc)).unwrap()
    }

    // upstream test: "UntouchedPool: create, destroy, reuse"
    #[test]
    fn untouched_pool_create_destroy_reuse() {
        let mut pool = test_pool(0);
        let a = pool.create().unwrap();
        let b = pool.create().unwrap();
        let c = pool.create().unwrap();
        assert_ne!(a, b);
        assert_ne!(a, c);
        assert_ne!(b, c);
        assert_eq!(0, pool.freeCount());

        // Freed items are recycled, most recent first.
        pool.destroy(a);
        pool.destroy(b);
        assert_eq!(2, pool.freeCount());
        assert_eq!(b, pool.create().unwrap());
        assert_eq!(a, pool.create().unwrap());
        assert_eq!(0, pool.freeCount());

        pool.destroy(a);
        pool.destroy(b);
        pool.destroy(c);
        pool.deinit();
    }

    // A fixed-buffer item allocator backed by page-aligned heap memory.
    struct FixedAlloc {
        base: *mut u8,
        cap: usize,
        end: std::rc::Rc<std::cell::Cell<usize>>,
    }
    impl ItemAlloc for FixedAlloc {
        fn alloc(&mut self, layout: Layout) -> Result<*mut u8, Error> {
            let start = self.base as usize;
            let current = self.end.get();
            let aligned = (start + current + layout.align() - 1) & !(layout.align() - 1);
            let offset = aligned - start;
            if offset + layout.size() > self.cap {
                return Err(Error::OutOfMemory);
            }
            self.end.set(offset + layout.size());
            Ok(aligned as *mut u8)
        }
        fn dealloc(&mut self, _ptr: *mut u8, _layout: Layout) {}
    }

    // upstream test: "UntouchedPool: create and destroy never touch items"
    #[test]
    fn untouched_pool_create_and_destroy_never_touch_items() {
        const PREHEAT: usize = 4;
        let backing_layout = Layout::from_size_align(PREHEAT * PAGE, PAGE).unwrap();
        // SAFETY: non-zero size, and we keep `backing` alive for the test.
        let backing = unsafe { alloc(backing_layout) };
        assert!(!backing.is_null());
        let end = std::rc::Rc::new(std::cell::Cell::new(0));
        let fba = FixedAlloc { base: backing, cap: PREHEAT * PAGE, end: end.clone() };

        let mut pool = UntouchedPool::<Item>::initCapacity(
            Alignment::One,
            PREHEAT,
            Box::new(fba),
        )
        .unwrap();
        // The fixed allocator advanced by exactly the preheated bytes.
        assert_eq!(PREHEAT * PAGE, end.get());

        // Lay the sentinel down after preheat: allocation itself may write;
        // the sentinel must differ from fresh-memory patterns.
        // SAFETY: backing is a writable region of PREHEAT*PAGE bytes.
        unsafe { std::ptr::write_bytes(backing, 0x5A, PREHEAT * PAGE) };

        let mut items: [*mut Item; PREHEAT] = [std::ptr::null_mut(); PREHEAT];
        for item in &mut items {
            *item = pool.create().unwrap();
            assert_eq!(PREHEAT * PAGE, end.get());
            // SAFETY: item points into the backing region.
            let bytes = unsafe { std::slice::from_raw_parts(*item as *const u8, PAGE) };
            assert!(bytes.iter().all(|&b| b == 0x5A));
        }

        for item in items {
            pool.destroy(item);
        }
        let all = unsafe { std::slice::from_raw_parts(backing, PREHEAT * PAGE) };
        assert!(all.iter().all(|&b| b == 0x5A));
        for item in &mut items {
            *item = pool.create().unwrap();
            let bytes = unsafe { std::slice::from_raw_parts(*item as *const u8, PAGE) };
            assert!(bytes.iter().all(|&b| b == 0x5A));
        }
        for item in items {
            pool.destroy(item);
        }
        pool.deinit();
        // SAFETY: allocated with the same layout above.
        unsafe { dealloc(backing, backing_layout) };
    }

    // upstream test: "UntouchedPool: destroy never allocates from the general allocator"
    #[test]
    fn untouched_pool_destroy_never_allocates_from_the_general_allocator() {
        let mut pool = test_pool(0);
        let mut items: Vec<*mut Item> = Vec::new();
        for _ in 0..64 {
            items.push(pool.create().unwrap());
        }
        // create() reserved a free-list slot for every live item, so
        // destroy() never needs to grow the free list.
        let capacity_before = pool.free.capacity();
        assert!(capacity_before >= items.len());
        for item in items {
            pool.destroy(item);
        }
        assert_eq!(capacity_before, pool.free.capacity());
        assert_eq!(64, pool.free.len());
        pool.deinit();
    }

    // upstream test: "UntouchedPool: reset retains at most the limit"
    #[test]
    fn untouched_pool_reset_retains_at_most_the_limit() {
        let mut pool = test_pool(4);
        assert!(pool.reset(ResetMode::RetainWithLimit(2 * PAGE)));
        assert_eq!(2, pool.free.len());
        assert_eq!(2, pool.live);

        assert!(pool.reset(ResetMode::RetainCapacity));
        assert_eq!(2, pool.free.len());

        let a = pool.create().unwrap();
        let b = pool.create().unwrap();
        assert_eq!(2, pool.live);
        let c = pool.create().unwrap();
        assert_eq!(3, pool.live);
        pool.destroy(a);
        pool.destroy(b);
        pool.destroy(c);

        assert!(pool.reset(ResetMode::FreeAll));
        assert_eq!(0, pool.free.len());
        assert_eq!(0, pool.live);
        pool.deinit();
    }

    // upstream test: "UntouchedPool: release frees immediately"
    #[test]
    fn untouched_pool_release_frees_immediately() {
        let mut pool = test_pool(1);
        let a = pool.create().unwrap();
        let b = pool.create().unwrap();
        assert_eq!(2, pool.live);
        pool.release(a);
        assert_eq!(1, pool.live);
        assert_eq!(0, pool.free.len());
        pool.destroy(b);
        assert_eq!(1, pool.free.len());
        pool.deinit();
    }

}
