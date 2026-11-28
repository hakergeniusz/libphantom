// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/datastruct/wasm_page_pool.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Wasm-only page pool; deferred on Linux but the seam is declared here.

pub struct WasmPagePool {
    pub pages: Vec<Vec<u8>>,
}

impl WasmPagePool {
    pub fn init() -> Self {
        todo!()
    }
}
