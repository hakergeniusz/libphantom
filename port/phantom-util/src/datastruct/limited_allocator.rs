// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/datastruct/limited_allocator.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
pub struct LimitedAllocator {
    pub limit: usize,
    pub used: usize,
}

impl LimitedAllocator {
    pub fn init(limit: usize) -> LimitedAllocator {
        todo!()
    }
    pub fn allocator(&mut self) -> &mut LimitedAllocator {
        todo!()
    }
}
