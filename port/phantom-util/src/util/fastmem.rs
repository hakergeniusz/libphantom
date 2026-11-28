// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/fastmem.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Fast memory primitives (upstream has no `pub` declarations at this pin).

pub fn rotateIn<T: Clone>(items: &mut [T], item: T) -> T {
    todo!()
}

pub fn memset(dst: &mut [u8], value: u8) {
    todo!()
}
