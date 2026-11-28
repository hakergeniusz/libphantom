// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/datastruct/segmented_list.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! `pub fn SegmentedList(comptime T, comptime prealloc_item_count) type`.

pub struct SegmentedList<T, const PREALLOC: usize> {
    pub segments: Vec<Vec<T>>,
    pub len: usize,
}

impl<T, const PREALLOC: usize> SegmentedList<T, PREALLOC> {
    pub fn init() -> Self {
        todo!()
    }
    pub fn deinit(self) {
        todo!()
    }
    pub fn append(&mut self, item: T) -> Result<(), Error> {
        todo!()
    }
    pub fn len(&self) -> usize {
        todo!()
    }
    pub fn at(&self, idx: usize) -> &T {
        todo!()
    }
}

#[derive(Debug)]
pub enum Error {
    OutOfMemory,
}
