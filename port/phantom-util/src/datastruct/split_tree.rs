// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/datastruct/split_tree.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! `pub fn SplitTree(comptime V: type) type` (immutable split view tree).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    Horizontal,
    Vertical,
}

pub enum SplitTree<V> {
    Leaf { view: V },
    Branch { axis: Axis, children: Vec<SplitTree<V>> },
}

impl<V> SplitTree<V> {
    pub fn leaf(view: V) -> Self {
        todo!()
    }
    pub fn split(&self, axis: Axis, view: V) -> Result<Self, Error>
    where
        V: Clone,
    {
        todo!()
    }
    pub fn view(&self) -> &V {
        todo!()
    }
}

#[derive(Debug)]
pub enum Error {
    OutOfMemory,
}
