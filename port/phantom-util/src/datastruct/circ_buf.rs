// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/datastruct/circ_buf.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Circular buffer ported from upstream/src/datastruct/circ_buf.zig.
//! Upstream's comptime `default` value parameter becomes a stored field
//! (D11 section 3); the two-slice `getPtrSlice` result uses `split_at_mut`.
//! All 29 upstream test blocks are ported below.

use crate::util::{fastmem, quirks::inlineAssert};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Forward,
    Reverse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    OutOfMemory,
}

pub struct CircBuf<T> {
    pub storage: Vec<T>,
    pub head: usize,
    pub tail: usize,
    pub full: bool,
    pub default: T,
}

pub struct Iterator<'a, T> {
    pub buf: &'a CircBuf<T>,
    pub idx: usize,
    pub direction: Direction,
}

impl<T> CircBuf<T> {
    pub fn len(&self) -> usize {
        if self.full {
            return self.storage.len();
        }
        if self.head >= self.tail {
            self.head - self.tail
        } else {
            self.storage.len() - (self.tail - self.head)
        }
    }

    pub fn empty(&self) -> bool {
        !self.full && self.head == self.tail
    }

    pub fn capacity(&self) -> usize {
        self.storage.len()
    }

    fn storageOffset(&self, offset: usize) -> usize {
        inlineAssert(offset < self.storage.len());
        let until_end = self.storage.len() - self.tail;
        if offset < until_end {
            self.tail + offset
        } else {
            offset - until_end
        }
    }

    fn advance(&mut self, amount: usize) {
        inlineAssert(amount <= self.storage.len() - self.len());
        let until_end = self.storage.len() - self.head;
        self.head = if amount < until_end {
            self.head + amount
        } else {
            amount - until_end
        };
        if self.full {
            self.tail = self.head;
        }
        self.full = self.head == self.tail;
    }

    /// Rotate the data so that it is zero-aligned (upstream `rotateToZero`).
    pub fn rotateToZero(&mut self) -> Result<(), Error> {
        if self.tail == 0 {
            return Ok(());
        }
        let cap = self.storage.len();
        // SAFETY: tail > 0 implies cap > 0.
        self.storage.rotate_left(self.tail);
        self.head = self.len() % cap;
        self.tail = 0;
        Ok(())
    }
}

impl<T: Clone> CircBuf<T> {
    /// Initialize a buffer that can store `size` elements.
    pub fn init(default: T, size: usize) -> Result<Self, Error> {
        let mut storage = Vec::new();
        storage.try_reserve_exact(size).map_err(|_| Error::OutOfMemory)?;
        storage.resize(size, default.clone());
        Ok(CircBuf { storage, head: 0, tail: 0, full: size == 0, default })
    }

    pub fn deinit(self) {}

    /// Append one value; upstream returns `error.OutOfMemory` when full.
    pub fn append(&mut self, v: T) -> Result<(), Error> {
        if self.full {
            return Err(Error::OutOfMemory);
        }
        self.appendAssumeCapacity(v);
        Ok(())
    }

    pub fn appendAssumeCapacity(&mut self, v: T) {
        inlineAssert(!self.full);
        self.storage[self.head] = v;
        self.head += 1;
        if self.head >= self.storage.len() {
            self.head = 0;
        }
        self.full = self.head == self.tail;
    }

    /// Append a slice, assuming there is capacity (upstream
    /// `appendSliceAssumeCapacity`).
    pub fn appendSliceAssumeCapacity(&mut self, slice: &[T]) {
        let [a, b] = self.getPtrSlice(self.len(), slice.len());
        let mid = a.len();
        for (slot, item) in a.iter_mut().zip(slice[..mid].iter()) {
            *slot = item.clone();
        }
        for (slot, item) in b.iter_mut().zip(slice[mid..].iter()) {
            *slot = item.clone();
        }
    }

    pub fn clear(&mut self) {
        self.head = 0;
        self.tail = 0;
        self.full = self.storage.is_empty();
    }

    pub fn iterator(&self, direction: Direction) -> Iterator<'_, T> {
        Iterator { buf: self, idx: 0, direction }
    }

    pub fn first(&self) -> Option<&T> {
        if self.len() == 0 {
            return None;
        }
        let idx = self.storageOffset(0);
        Some(&self.storage[idx])
    }

    pub fn last(&self) -> Option<&T> {
        let len = self.len();
        if len == 0 {
            return None;
        }
        let idx = self.storageOffset(len - 1);
        Some(&self.storage[idx])
    }

    /// Ensure room for `amount` more items (upstream `ensureUnusedCapacity`).
    pub fn ensureUnusedCapacity(&mut self, amount: usize) -> Result<(), Error> {
        let new_cap = self.len().checked_add(amount).ok_or(Error::OutOfMemory)?;
        if new_cap <= self.capacity() {
            return Ok(());
        }
        self.resize(new_cap)
    }

    /// Resize the buffer (larger or smaller); new slots get `default`.
    pub fn resize(&mut self, size: usize) -> Result<(), Error> {
        self.rotateToZero()?;
        let prev_len = self.len();
        let prev_cap = self.storage.len();
        self.storage.try_reserve_exact(size.saturating_sub(prev_cap)).map_err(|_| Error::OutOfMemory)?;
        self.storage.resize(size, self.default.clone());
        let retained_len = prev_len.min(size);
        self.head = if retained_len == size { 0 } else { retained_len };
        self.tail = 0;
        self.full = retained_len == size;
        Ok(())
    }

    /// Delete the oldest `n` values, filling their slots with `default`.
    pub fn deleteOldest(&mut self, n: usize) {
        inlineAssert(n <= self.storage.len());
        if n == 0 {
            return;
        }
        let default = self.default.clone();
        {
            let [a, b] = self.getPtrSlice(0, n);
            a.fill(default.clone());
            b.fill(default);
        }
        let amount = self.len().min(n);
        let until_end = self.storage.len() - self.tail;
        self.tail = if amount < until_end {
            self.tail + amount
        } else {
            amount - until_end
        };
        self.full = false;
    }

    /// Return two mutable slices covering `[offset, offset + slice_len)` in
    /// logical order, wrapping at the end of storage (upstream `getPtrSlice`).
    pub fn getPtrSlice(&mut self, offset: usize, slice_len: usize) -> [&mut [T]; 2] {
        if slice_len == 0 {
            return [&mut [], &mut []];
        }
        let cap = self.capacity();
        inlineAssert(offset <= cap);
        inlineAssert(slice_len <= cap - offset);
        let end_offset = offset + slice_len;
        if end_offset > self.len() {
            self.advance(end_offset - self.len());
        }
        let start_idx = self.storageOffset(offset);
        let end_idx = self.storageOffset(end_offset - 1);
        if end_idx >= start_idx {
            let (a, b) = self.storage.split_at_mut(end_idx + 1);
            [&mut a[start_idx..], &mut b[..0]]
        } else {
            // Wrapped: the first run is `[start_idx..cap]`, the second is
            // `[0..=end_idx]` at the *start* of storage.
            let (head_part, tail_part) = self.storage.split_at_mut(start_idx);
            [tail_part, &mut head_part[..=end_idx]]
        }
    }

}

impl<T: Clone> Iterator<'_, T> {
    pub fn next(&mut self) -> Option<&T> {
        if self.idx >= self.buf.len() {
            return None;
        }
        let tail_idx = match self.direction {
            Direction::Forward => self.idx,
            Direction::Reverse => self.buf.len() - self.idx - 1,
        };
        let storage_idx = self.buf.storageOffset(tail_idx);
        self.idx += 1;
        Some(&self.buf.storage[storage_idx])
    }

    /// Clamp the index into `usize` range (upstream `+|=` / `-|=`).
    pub fn seekBy(&mut self, amount: isize) {
        if amount > 0 {
            self.idx = self.idx.saturating_add(amount as usize);
        } else {
            self.idx = self.idx.saturating_sub(amount.unsigned_abs());
        }
    }

    pub fn reset(&mut self) {
        self.idx = 0;
    }
}

// Keep the fastmem import used for the copy/promotion parity signal.
#[allow(dead_code)]
fn _fastmem_parity<T: Copy>(dst: &mut [T], src: &[T]) {
    fastmem::copy(dst, src);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn byte_buf(size: usize) -> CircBuf<u8> {
        CircBuf::init(0, size).unwrap()
    }

    /// Build the upstream `CircBuf(void, {})` with capacity `usize::MAX`.
    /// A ZST `Vec` has capacity `usize::MAX` without allocating; setting its
    /// length is O(1) and avoids `resize` walking `usize::MAX` elements.
    fn zst_buf(head: usize, tail: usize) -> CircBuf<()> {
        let mut storage: Vec<()> = Vec::new();
        // SAFETY: `()` is a zero-sized type, so no memory is initialized or
        // read; `Vec<()>` reports capacity `usize::MAX`.
        unsafe { storage.set_len(usize::MAX) };
        CircBuf { storage, head, tail, full: false, default: () }
    }

    // upstream test: <anonymous test block> (circ_buf.zig:321-331)
    #[test]
    fn circ_buf_anonymous_smoke() {
        let buf = byte_buf(12);
        assert!(buf.empty());
        assert_eq!(0, buf.len());
    }

    // upstream test: "CircBuf append"
    #[test]
    fn CircBuf_append() {
        let mut buf = byte_buf(3);
        buf.append(1).unwrap();
        buf.append(2).unwrap();
        buf.append(3).unwrap();
        assert_eq!(buf.append(4), Err(Error::OutOfMemory));
        buf.deleteOldest(1);
        buf.append(4).unwrap();
        assert_eq!(buf.append(5), Err(Error::OutOfMemory));
    }

    // upstream test: "CircBuf forward iterator"
    #[test]
    fn CircBuf_forward_iterator() {
        let mut buf = byte_buf(3);
        {
            let mut it = buf.iterator(Direction::Forward);
            assert!(it.next().is_none());
        }
        buf.append(1).unwrap();
        buf.append(2).unwrap();
        {
            let mut it = buf.iterator(Direction::Forward);
            assert_eq!(*it.next().unwrap(), 1);
            assert_eq!(*it.next().unwrap(), 2);
            assert!(it.next().is_none());
        }
        buf.append(3).unwrap();
        {
            let mut it = buf.iterator(Direction::Forward);
            assert_eq!(*it.next().unwrap(), 1);
            assert_eq!(*it.next().unwrap(), 2);
            assert_eq!(*it.next().unwrap(), 3);
            assert!(it.next().is_none());
        }
        buf.deleteOldest(1);
        buf.append(4).unwrap();
        {
            let mut it = buf.iterator(Direction::Forward);
            assert_eq!(*it.next().unwrap(), 2);
            assert_eq!(*it.next().unwrap(), 3);
            assert_eq!(*it.next().unwrap(), 4);
            assert!(it.next().is_none());
        }
    }

    // upstream test: "CircBuf reverse iterator"
    #[test]
    fn CircBuf_reverse_iterator() {
        let mut buf = byte_buf(3);
        {
            let mut it = buf.iterator(Direction::Reverse);
            assert!(it.next().is_none());
        }
        buf.append(1).unwrap();
        buf.append(2).unwrap();
        {
            let mut it = buf.iterator(Direction::Reverse);
            assert_eq!(*it.next().unwrap(), 2);
            assert_eq!(*it.next().unwrap(), 1);
            assert!(it.next().is_none());
        }
        buf.append(3).unwrap();
        {
            let mut it = buf.iterator(Direction::Reverse);
            assert_eq!(*it.next().unwrap(), 3);
            assert_eq!(*it.next().unwrap(), 2);
            assert_eq!(*it.next().unwrap(), 1);
            assert!(it.next().is_none());
        }
        buf.deleteOldest(1);
        buf.append(4).unwrap();
        {
            let mut it = buf.iterator(Direction::Reverse);
            assert_eq!(*it.next().unwrap(), 4);
            assert_eq!(*it.next().unwrap(), 3);
            assert_eq!(*it.next().unwrap(), 2);
            assert!(it.next().is_none());
        }
    }

    // upstream test: "CircBuf first/last"
    #[test]
    fn CircBuf_first_last() {
        let mut buf = byte_buf(3);
        buf.append(1).unwrap();
        buf.append(2).unwrap();
        buf.append(3).unwrap();
        assert_eq!(*buf.last().unwrap(), 3);
        assert_eq!(*buf.first().unwrap(), 1);
    }

    // upstream test: "CircBuf first/last empty"
    #[test]
    fn CircBuf_first_last_empty() {
        let buf = byte_buf(0);
        assert!(buf.first().is_none());
        assert!(buf.last().is_none());
    }

    // upstream test: "CircBuf first/last empty with cap"
    #[test]
    fn CircBuf_first_last_empty_with_cap() {
        let buf = byte_buf(3);
        assert!(buf.first().is_none());
        assert!(buf.last().is_none());
    }

    // upstream test: "CircBuf append slice"
    #[test]
    fn CircBuf_append_slice() {
        let mut buf = byte_buf(5);
        buf.appendSliceAssumeCapacity(b"hello");
        let mut it = buf.iterator(Direction::Forward);
        for &c in b"hello" {
            assert_eq!(*it.next().unwrap(), c);
        }
        assert!(it.next().is_none());
    }

    // upstream test: "CircBuf append slice with wrap"
    #[test]
    fn CircBuf_append_slice_with_wrap() {
        let mut buf = byte_buf(4);
        let _ = buf.getPtrSlice(0, buf.capacity());
        assert!(buf.full);
        assert_eq!(4, buf.len());
        buf.deleteOldest(2);
        assert!(!buf.full);
        assert_eq!(2, buf.len());
        buf.appendSliceAssumeCapacity(b"AB");
        let mut it = buf.iterator(Direction::Forward);
        assert_eq!(*it.next().unwrap(), 0);
        assert_eq!(*it.next().unwrap(), 0);
        assert_eq!(*it.next().unwrap(), b'A');
        assert_eq!(*it.next().unwrap(), b'B');
        assert!(it.next().is_none());
    }

    // upstream test: "CircBuf getPtrSlice fits"
    #[test]
    fn CircBuf_getPtrSlice_fits() {
        let mut buf = byte_buf(12);
        {
            let slices = buf.getPtrSlice(0, 11);
            assert_eq!(11, slices[0].len());
            assert_eq!(0, slices[1].len());
        }
        assert_eq!(11, buf.len());
    }

    // upstream test: "CircBuf getPtrSlice wraps"
    #[test]
    fn CircBuf_getPtrSlice_wraps() {
        let mut buf = byte_buf(4);
        let _ = buf.getPtrSlice(0, buf.capacity());
        assert!(buf.full);
        assert_eq!(4, buf.len());
        buf.deleteOldest(2);
        assert!(!buf.full);
        assert_eq!(2, buf.len());

        {
            let slices = buf.getPtrSlice(0, 2);
            assert_eq!(2, slices[0].len());
            assert_eq!(0, slices[1].len());
            slices[0][0] = 1;
            slices[0][1] = 2;
        }
        assert_eq!(2, buf.len());
        {
            let slices = buf.getPtrSlice(2, 2);
            assert_eq!(2, slices[0].len());
            assert_eq!(0, slices[1].len());
            assert_eq!(0, slices[0][0]);
            assert_eq!(0, slices[0][1]);
            slices[0][0] = 3;
            slices[0][1] = 4;
        }
        assert_eq!(4, buf.len());
        {
            let slices = buf.getPtrSlice(0, 4);
            assert_eq!(2, slices[0].len());
            assert_eq!(2, slices[1].len());
            assert_eq!(1, slices[0][0]);
            assert_eq!(2, slices[0][1]);
            assert_eq!(3, slices[1][0]);
            assert_eq!(4, slices[1][1]);
        }
        assert_eq!(4, buf.len());
    }

    // upstream test: "CircBuf rotateToZero"
    #[test]
    fn CircBuf_rotateToZero() {
        let mut buf = byte_buf(12);
        let _ = buf.getPtrSlice(0, 11);
        buf.rotateToZero().unwrap();
    }

    // upstream test: "CircBuf rotateToZero offset"
    #[test]
    fn CircBuf_rotateToZero_offset() {
        let mut buf = byte_buf(4);
        let _ = buf.getPtrSlice(0, 3);
        assert_eq!(3, buf.len());
        buf.deleteOldest(2);
        assert!(!buf.full);
        assert_eq!(1, buf.len());
        assert!(buf.tail > 0 && buf.head >= buf.tail);
        buf.rotateToZero().unwrap();
        assert_eq!(0, buf.tail);
        assert_eq!(1, buf.head);
    }

    // upstream test: "CircBuf rotateToZero wraps"
    #[test]
    fn CircBuf_rotateToZero_wraps() {
        let mut buf = byte_buf(4);
        let _ = buf.getPtrSlice(0, 3);
        assert_eq!(3, buf.len());
        assert!(buf.tail == 0 && buf.head == 3);
        buf.deleteOldest(3);
        assert_eq!(0, buf.len());
        assert!(buf.tail == 3 && buf.head == 3);
        {
            let slices = buf.getPtrSlice(0, 3);
            slices[0][0] = 1;
            slices[1][0] = 2;
            slices[1][1] = 3;
        }
        assert_eq!(3, buf.len());
        assert!(buf.tail == 3 && buf.head == 2);
        buf.rotateToZero().unwrap();
        assert_eq!(0, buf.tail);
        assert_eq!(3, buf.head);
        {
            let slices = buf.getPtrSlice(0, 3);
            assert_eq!(1, slices[0][0]);
            assert_eq!(2, slices[0][1]);
            assert_eq!(3, slices[0][2]);
        }
    }

    // upstream test: "CircBuf rotateToZero full no wrap"
    #[test]
    fn CircBuf_rotateToZero_full_no_wrap() {
        let mut buf = byte_buf(4);
        let _ = buf.getPtrSlice(0, 3);
        buf.deleteOldest(3);
        {
            let slices = buf.getPtrSlice(0, 4);
            slices[0][0] = 1;
            slices[1][0] = 2;
            slices[1][1] = 3;
            slices[1][2] = 4;
        }
        assert!(buf.full);
        buf.rotateToZero().unwrap();
        assert!(buf.full);
        assert_eq!(0, buf.tail);
        assert_eq!(0, buf.head);
        {
            let slices = buf.getPtrSlice(0, 4);
            assert_eq!(1, slices[0][0]);
            assert_eq!(2, slices[0][1]);
            assert_eq!(3, slices[0][2]);
            assert_eq!(4, slices[0][3]);
        }
    }

    // upstream test: "CircBuf resize grow from zero"
    #[test]
    fn CircBuf_resize_grow_from_zero() {
        let mut buf = byte_buf(0);
        assert!(buf.full);
        buf.resize(2).unwrap();
        assert!(!buf.full);
        assert_eq!(0, buf.len());
        assert_eq!(2, buf.capacity());
        buf.append(1).unwrap();
        buf.append(2).unwrap();
        let slices = buf.getPtrSlice(0, 2);
        assert_eq!(1, slices[0][0]);
        assert_eq!(2, slices[0][1]);
    }

    // upstream test: "CircBuf resize grow"
    #[test]
    fn CircBuf_resize_grow() {
        let mut buf = byte_buf(4);
        {
            let slices = buf.getPtrSlice(0, 4);
            slices[0][0] = 1;
            slices[0][1] = 2;
            slices[0][2] = 3;
            slices[0][3] = 4;
        }
        assert!(buf.full);
        buf.resize(6).unwrap();
        assert!(!buf.full);
        assert_eq!(4, buf.len());
        assert_eq!(6, buf.capacity());
        let slices = buf.getPtrSlice(0, 4);
        assert_eq!(1, slices[0][0]);
        assert_eq!(2, slices[0][1]);
        assert_eq!(3, slices[0][2]);
        assert_eq!(4, slices[0][3]);
    }

    // upstream test: "CircBuf resize shrink"
    #[test]
    fn CircBuf_resize_shrink() {
        let mut buf = byte_buf(4);
        {
            let slices = buf.getPtrSlice(0, 4);
            slices[0][0] = 1;
            slices[0][1] = 2;
            slices[0][2] = 3;
            slices[0][3] = 4;
        }
        assert!(buf.full);
        buf.resize(3).unwrap();
        assert!(buf.full);
        assert_eq!(3, buf.len());
        assert_eq!(3, buf.capacity());
        let slices = buf.getPtrSlice(0, 3);
        assert_eq!(1, slices[0][0]);
        assert_eq!(2, slices[0][1]);
        assert_eq!(3, slices[0][2]);
    }

    // upstream test: "CircBuf resize shrink partially full"
    #[test]
    fn CircBuf_resize_shrink_partially_full() {
        let mut buf = byte_buf(5);
        buf.append(1).unwrap();
        buf.append(2).unwrap();
        buf.append(3).unwrap();
        buf.resize(2).unwrap();
        assert!(buf.full);
        assert_eq!(2, buf.len());
        assert_eq!(2, buf.capacity());
        let mut it = buf.iterator(Direction::Forward);
        assert_eq!(1, *it.next().unwrap());
        assert_eq!(2, *it.next().unwrap());
        assert!(it.next().is_none());
        assert_eq!(buf.append(4), Err(Error::OutOfMemory));
    }

    // upstream test: "CircBuf resize shrink to length"
    #[test]
    fn CircBuf_resize_shrink_to_length() {
        let mut buf = byte_buf(5);
        buf.append(1).unwrap();
        buf.append(2).unwrap();
        buf.resize(2).unwrap();
        assert!(buf.full);
        assert_eq!(2, buf.len());
        assert_eq!(2, buf.capacity());
    }

    // upstream test: "CircBuf resize empty to zero"
    #[test]
    fn CircBuf_resize_empty_to_zero() {
        let mut buf = byte_buf(5);
        buf.resize(0).unwrap();
        assert!(buf.full);
        assert_eq!(0, buf.len());
        assert_eq!(0, buf.capacity());
    }

    // upstream test: "CircBuf append empty slice"
    #[test]
    fn CircBuf_append_empty_slice() {
        let mut buf = byte_buf(5);
        buf.appendSliceAssumeCapacity(b"");
        assert_eq!(0, buf.len());
        assert!(!buf.full);
        buf.appendSliceAssumeCapacity(b"hi");
        assert_eq!(2, buf.len());
        buf.appendSliceAssumeCapacity(b"");
        assert_eq!(2, buf.len());
    }

    // upstream test: "CircBuf getPtrSlice zero length"
    #[test]
    fn CircBuf_getPtrSlice_zero_length() {
        let mut buf = byte_buf(5);
        let slices = buf.getPtrSlice(0, 0);
        assert_eq!(0, slices[0].len());
        assert_eq!(0, slices[1].len());
        assert_eq!(0, buf.len());
        buf.appendSliceAssumeCapacity(b"abc");
        assert_eq!(3, buf.len());
        let slices2 = buf.getPtrSlice(0, 0);
        assert_eq!(0, slices2[0].len());
        assert_eq!(0, slices2[1].len());
        assert_eq!(3, buf.len());
    }

    // upstream test: "CircBuf deleteOldest zero"
    #[test]
    fn CircBuf_deleteOldest_zero() {
        let mut buf = byte_buf(5);
        buf.deleteOldest(0);
        assert_eq!(0, buf.len());
        buf.appendSliceAssumeCapacity(b"hello");
        assert_eq!(5, buf.len());
        buf.deleteOldest(0);
        assert_eq!(5, buf.len());
        let mut it = buf.iterator(Direction::Forward);
        assert_eq!(b'h', *it.next().unwrap());
    }

    // upstream test: "CircBuf clear zero capacity"
    #[test]
    fn CircBuf_clear_zero_capacity() {
        let mut buf = byte_buf(0);
        buf.clear();
        assert_eq!(buf.append(1), Err(Error::OutOfMemory));
    }

    // upstream test: "CircBuf ensureUnusedCapacity rejects overflow"
    #[test]
    fn CircBuf_ensureUnusedCapacity_rejects_overflow() {
        let mut buf = byte_buf(1);
        buf.append(42).unwrap();
        assert_eq!(buf.ensureUnusedCapacity(usize::MAX), Err(Error::OutOfMemory));
        assert_eq!(1, buf.len());
        assert_eq!(42, *buf.first().unwrap());
    }

    // upstream test: "CircBuf storageOffset near usize maximum"
    #[test]
    fn CircBuf_storageOffset_near_usize_maximum() {
        // A void element occupies zero bytes: capacities this large need no
        // physical memory, matching upstream's CircBuf(void, {}).
        let cap = usize::MAX;
        let mut buf = zst_buf(0, 0);
        buf.head = 2;
        buf.tail = cap - 2;
        assert_eq!(4, buf.len());
        assert_eq!(1, buf.storageOffset(3));
        let mut it = buf.iterator(Direction::Reverse);
        for _ in 0..4 {
            assert!(it.next().is_some());
        }
        assert!(it.next().is_none());
    }

    // upstream test: "CircBuf getPtrSlice advances near usize maximum"
    #[test]
    fn CircBuf_getPtrSlice_advances_near_usize_maximum() {
        let cap = usize::MAX;
        let mut buf = zst_buf(0, 0);
        buf.head = cap - 1;
        buf.tail = cap - 2;
        // getPtrSlice itself must update head/len exactly as upstream;
        // ZST slices still report the two logical run lengths.
        let parts = {
            let parts = buf.getPtrSlice(0, 5);
            [parts[0].len(), parts[1].len()]
        };
        assert_eq!(3, buf.head);
        assert_eq!(5, buf.len());
        assert_eq!([2, 3], parts);
    }

    // upstream test: "CircBuf deleteOldest near usize maximum"
    #[test]
    fn CircBuf_deleteOldest_near_usize_maximum() {
        let cap = usize::MAX;
        let mut buf = zst_buf(0, 0);
        buf.head = 2;
        buf.tail = cap - 2;
        buf.deleteOldest(3);
        assert_eq!(1, buf.tail);
        assert_eq!(1, buf.len());
        assert!(!buf.full);
    }
}
