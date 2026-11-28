// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/lib/union.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! `pub fn TaggedUnion(target, Union, options) type` C-layout helper.

#[derive(Debug, Clone, Copy)]
pub struct TaggedUnionOptions {
    pub padding: usize,
}

pub struct TaggedUnion<T> {
    pub tag: u32,
    pub value: T,
}
