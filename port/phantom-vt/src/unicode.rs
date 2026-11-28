// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/unicode/main.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/unicode/grapheme.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/unicode/props.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/unicode/props_table.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/unicode/lut.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Unicode tables/properties (D5): uucode-derived generated tables.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Properties(pub u16);

impl Properties {
    pub fn eql(a: Properties, b: Properties) -> bool {
        todo!()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphemeWidthEffect {
    None,
    Add(u8),
    Subtract(u8),
}

#[derive(Debug, Clone, Copy)]
pub struct GraphemeWidth {
    pub width: u8,
    pub effect: GraphemeWidthEffect,
}

pub fn codepointWidth(cp: u32) -> u8 {
    todo!()
}
pub fn graphemeWidth<T: Copy + Into<u32>>(cps: &[T]) -> GraphemeWidth {
    todo!()
}
pub fn graphemeBreak(a: u32, b: u32) -> bool {
    todo!()
}
pub fn graphemeWidthEffect(a: u32, b: u32) -> GraphemeWidthEffect {
    todo!()
}

pub const table: Properties = Properties(0);
