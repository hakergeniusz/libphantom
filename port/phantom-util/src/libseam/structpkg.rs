// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/lib/struct.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! `pub fn Struct(target, fields) type` and sized-field helpers.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SizedDirection {
    Forward,
    Backward,
}

pub fn sizedCheck<T>() -> usize {
    todo!()
}
pub fn sizedField<T>(value: &T) -> usize {
    todo!()
}
pub fn sizedSet<T>(dst: &mut [u8], value: &T) {
    todo!()
}
pub fn sizedWrite<T>(dst: &mut [u8], value: &T) {
    todo!()
}
pub fn sizedFieldFits<T>(value: &T, available: usize) -> bool {
    todo!()
}
pub fn sizedBaseEnd<T>() -> usize {
    todo!()
}
