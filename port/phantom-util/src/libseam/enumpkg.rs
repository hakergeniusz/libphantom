// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/lib/enum.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! `pub fn Enum(target, names) type` -> Rust enum + C-discriminant helpers.

pub trait GhosttyEnum {
    fn c_value(&self) -> i32;
    fn from_c_value(value: i32) -> Option<Self>
    where
        Self: Sized;
}

pub fn checkGhosttyHEnum<T: GhosttyEnum>(prefix: &str) -> Result<(), Error> {
    todo!()
}

pub fn checkGhosttyVtHMacroExists<T: GhosttyEnum>(prefix: &str) -> Result<(), Error> {
    todo!()
}

#[derive(Debug)]
pub enum Error {
    MissingSymbol,
    MismatchedValue,
}
