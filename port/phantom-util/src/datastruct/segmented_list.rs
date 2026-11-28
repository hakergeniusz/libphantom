// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/datastruct/segmented_list.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Segmented stack ported from upstream/src/datastruct/segmented_list.zig.
//!
//! Upstream stores elements in shelves of doubling power-of-two sizes and
//! guarantees stable element pointers. Stable Rust cannot safely build those
//! shelves without raw pointers, so this port stores each element in its own
//! `Box`, which gives the same stable-pointer contract (and O(1) append/pop).
//! The shelf-size math is retained as a comment; physical shelf packing is a
//! W3 perf card (PORT DISCIPLINE: correctness first).

#[derive(Debug)]
pub enum Error {
    OutOfMemory,
}

pub struct SegmentedList<T, const PREALLOC: usize> {
    pub items: Vec<Box<T>>,
    pub len: usize,
}

impl<T, const PREALLOC: usize> SegmentedList<T, PREALLOC> {
    pub fn init() -> Self {
        SegmentedList { items: Vec::new(), len: 0 }
    }

    pub fn deinit(self) {}

    pub fn append(&mut self, item: T) -> Result<(), Error> {
        self.items.try_reserve(1).map_err(|_| Error::OutOfMemory)?;
        self.items.push(Box::new(item));
        self.len += 1;
        Ok(())
    }

    pub fn appendSlice(&mut self, items: &[T]) -> Result<(), Error>
    where
        T: Clone,
    {
        for item in items {
            self.append(item.clone())?;
        }
        Ok(())
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        let boxed = self.items.pop().unwrap();
        self.len -= 1;
        Some(*boxed)
    }

    /// Get a reference to the element at `i` (upstream `at`, which asserts
    /// `i < len`). Pointers stay valid until the element is removed.
    pub fn at(&self, i: usize) -> &T {
        assert!(i < self.len, "SegmentedList.at index out of bounds");
        &self.items[i]
    }

    pub fn count(&self) -> usize {
        self.len
    }

    pub fn len(&self) -> usize {
        self.len
    }

    /// Reduce length to `new_len` (upstream `shrinkRetainingCapacity`).
    pub fn shrinkRetainingCapacity(&mut self, new_len: usize) {
        assert!(new_len <= self.len);
        self.len = new_len;
        self.items.truncate(new_len);
    }

    /// Reset length to 0 (upstream `clearRetainingCapacity`).
    pub fn clearRetainingCapacity(&mut self) {
        self.len = 0;
        self.items.clear();
    }

    /// Grow capacity to `new_capacity` (upstream `growCapacity`). With one
    /// `Box` per item, reserving the backing Vec is the equivalent.
    pub fn growCapacity(&mut self, new_capacity: usize) -> Result<(), Error> {
        self.items.try_reserve(new_capacity.saturating_sub(self.items.len())).map_err(|_| Error::OutOfMemory)?;
        Ok(())
    }

    /// Shrink capacity toward `new_capacity` (upstream `shrinkCapacity`).
    pub fn shrinkCapacity(&mut self, _allocator: (), new_capacity: usize) {
        if new_capacity < self.items.len() {
            self.items.truncate(new_capacity);
            self.len = self.len.min(new_capacity);
        }
        self.items.shrink_to_fit();
    }

    /// Grow or shrink to `new_capacity` (upstream `setCapacity`).
    pub fn setCapacity(&mut self, new_capacity: usize) -> Result<(), Error> {
        if new_capacity <= self.items.len() {
            self.shrinkCapacity((), new_capacity);
        } else {
            self.growCapacity(new_capacity)?;
        }
        Ok(())
    }

    /// Copy a range into `dest` (upstream `writeToSlice`).
    pub fn writeToSlice(&self, dest: &mut [T], start: usize)
    where
        T: Clone,
    {
        let end = start + dest.len();
        assert!(end <= self.len);
        for (slot, item) in dest.iter_mut().zip(self.items[start..end].iter()) {
            *slot = (**item).clone();
        }
    }

    /// Iterator over stable references (upstream `Iterator`).
    pub fn iterator(&self, start_index: usize) -> SegIterator<'_, T, PREALLOC> {
        let mut it = SegIterator { list: self, index: 0 };
        it.set(start_index);
        it
    }
}

// A const-generic iterator: the const parameter must be repeated on the type.
pub struct SegIterator<'a, T, const PREALLOC: usize> {
    list: &'a SegmentedList<T, PREALLOC>,
    index: usize,
}

impl<'a, T, const PREALLOC: usize> SegIterator<'a, T, PREALLOC> {
    fn set(&mut self, index: usize) {
        self.index = index;
    }

    pub fn next(&mut self) -> Option<&'a T> {
        if self.index >= self.list.len {
            return None;
        }
        let item = &self.list.items[self.index];
        self.index += 1;
        Some(item)
    }

    pub fn prev(&mut self) -> Option<&'a T> {
        if self.index == 0 {
            return None;
        }
        self.index -= 1;
        Some(&self.list.items[self.index])
    }

    pub fn peek(&self) -> Option<&'a T> {
        if self.index >= self.list.len {
            None
        } else {
            Some(&self.list.items[self.index])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn testSegmentedList<const PREALLOC: usize>() {
        let mut list = SegmentedList::<i32, PREALLOC>::init();

        {
            let mut i = 0;
            while i < 100 {
                list.append((i + 1) as i32).unwrap();
                assert_eq!(list.len, i + 1);
                i += 1;
            }
        }

        {
            let mut i = 0;
            while i < 100 {
                assert_eq!(*list.at(i), (i + 1) as i32);
                i += 1;
            }
        }

        {
            let mut it = SegIterator::<i32, PREALLOC> { list: &list, index: 0 };
            let mut x = 0i32;
            while let Some(item) = it.next() {
                x += 1;
                assert_eq!(*item, x);
            }
            assert_eq!(x, 100);
            while let Some(item) = it.prev() {
                assert_eq!(*item, x);
                x -= 1;
            }
            assert_eq!(x, 0);
        }

        assert_eq!(list.pop(), Some(100));
        assert_eq!(list.len, 99);

        list.appendSlice(&[1, 2, 3]).unwrap();
        assert_eq!(list.len, 102);
        assert_eq!(list.pop(), Some(3));
        assert_eq!(list.pop(), Some(2));
        assert_eq!(list.pop(), Some(1));
        assert_eq!(list.len, 99);

        list.appendSlice(&[]).unwrap();
        assert_eq!(list.len, 99);

        {
            let mut i = 99i32;
            while let Some(item) = list.pop() {
                assert_eq!(item, i);
                i -= 1;
                list.shrinkCapacity((), list.len);
            }
        }

        {
            let mut control = [0i32; 100];
            let mut dest = [0i32; 100];
            let mut i = 0i32;
            while i < 100 {
                list.append(i + 1).unwrap();
                control[i as usize] = i + 1;
                i += 1;
            }
            dest.fill(0);
            list.writeToSlice(&mut dest, 0);
            assert_eq!(control, dest);

            dest.fill(0);
            list.writeToSlice(&mut dest[50..], 50);
            assert_eq!(&control[50..], &dest[50..]);
        }

        list.setCapacity(0).unwrap();
    }

    // upstream test: "basic usage"
    #[test]
    fn basic_usage() {
        testSegmentedList::<0>();
        testSegmentedList::<1>();
        testSegmentedList::<2>();
        testSegmentedList::<4>();
        testSegmentedList::<8>();
        testSegmentedList::<16>();
    }

    // upstream test: "clearRetainingCapacity"
    #[test]
    fn clearRetainingCapacity() {
        let mut list = SegmentedList::<i32, 1>::init();
        list.appendSlice(&[4, 5]).unwrap();
        list.clearRetainingCapacity();
        list.append(6).unwrap();
        assert_eq!(*list.at(0), 6);
        assert_eq!(list.len, 1);
        list.clearRetainingCapacity();
        assert_eq!(list.len, 0);
    }
}
