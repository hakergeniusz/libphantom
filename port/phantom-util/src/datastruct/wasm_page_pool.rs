// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/datastruct/wasm_page_pool.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Wasm-only page pool; deferred on Linux but the shape is ported from
//! upstream/src/datastruct/wasm_page_pool.zig. Upstream's single test starts
//! with `error.SkipZigTest` on non-wasm targets, so it is `#[ignore]`d here
//! rather than silently passing.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    OutOfMemory,
}

/// The wasm linear-memory free list is module-global upstream
/// (`var free_list: std.SinglyLinkedList`). The Rust stand-in keeps it as a
/// process-global static; this crate is single-threaded in the wasm config.
static FREE_LIST: std::sync::Mutex<Vec<usize>> = std::sync::Mutex::new(Vec::new());

pub struct WasmPagePool {
    pub pages: Vec<Vec<u8>>,
}

impl WasmPagePool {
    /// Upstream `initCapacity`: preheating is intentionally a no-op.
    pub fn init() -> Self {
        WasmPagePool { pages: Vec::new() }
    }

    /// Upstream `create` grows linear memory by exactly one item. No stable
    /// Rust equivalent of `@wasmMemoryGrow` exists on Linux, so this is left
    /// as `todo!()` for a wasm-target card rather than faked.
    pub fn create(&mut self) -> Result<*mut u8, Error> {
        #[cfg(target_arch = "wasm32")]
        todo!("wire core::arch::wasm32::memory_grow(0, pages) to the module-global free list");
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = &*FREE_LIST.lock().unwrap();
            Err(Error::OutOfMemory)
        }
    }

    /// Upstream `destroy`: prepend the item to the shared intrusive free list.
    pub fn destroy(&mut self, ptr: *mut u8) {
        if let Ok(mut list) = FREE_LIST.lock() {
            list.push(ptr as usize);
        }
    }

    /// Upstream `freeCount` always returns 0 (items belong to the module).
    pub fn freeCount(&self) -> usize {
        0
    }

    /// Upstream `reset` always succeeds: wasm linear memory cannot shrink.
    pub fn reset(&self, _mode: ()) -> bool {
        true
    }

    pub fn deinit(self) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "WasmPagePool" - upstream returns error.SkipZigTest
    // immediately on non-wasm targets.
    #[test]
    #[ignore = "wasm-only: upstream returns error.SkipZigTest on non-wasm targets"]
    fn WasmPagePool() {
        let mut pool = WasmPagePool::init();
        let a = pool.create().unwrap();
        let b = pool.create().unwrap();
        assert_ne!(a, b);

        // Freed items are recycled, most recent first.
        pool.destroy(b);
        assert_eq!(b, pool.create().unwrap());

        // The free list is shared across pools of the same Item type.
        let mut pool2 = WasmPagePool::init();
        pool.destroy(a);
        assert_eq!(a, pool2.create().unwrap());

        pool.destroy(a);
        pool.destroy(b);
    }
}
