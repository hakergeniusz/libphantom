// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/lib/packed.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! `pub fn Packed(...)`, `PackedTaggedUnion(...)` (D11: explicit named structs).

#[derive(Debug, Clone, Copy)]
pub struct FieldOptions {
    pub encoding: Encoding,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    Default,
    Bool,
    Int,
}

pub struct PackedOptions<T> {
    pub fields: Vec<FieldOptions>,
    pub marker: std::marker::PhantomData<T>,
}

pub fn sizedBaseEnd<T>() -> usize {
    todo!()
}
