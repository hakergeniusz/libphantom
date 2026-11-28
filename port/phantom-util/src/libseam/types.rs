// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/lib/types.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
#[repr(C)]
pub struct String {
    pub ptr: *const u8,
    pub len: usize,
}

impl String {
    pub fn init(zig: &str) -> String {
        todo!()
    }
}

#[repr(C)]
pub struct Buffer {
    pub ptr: *mut u8,
    pub len: usize,
    pub cap: usize,
}
