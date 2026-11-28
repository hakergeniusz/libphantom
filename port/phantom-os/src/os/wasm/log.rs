// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/wasm/log.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Wasm logging bridge. Deferred on Linux (wasm-only import `env.log`).

/// A log function that discards everything, compiling out the log machinery.
pub fn noop(_level: u8, _scope: &str, _format: &str) {}

/// Freestanding implementation that forwards to the JS `log` import.
pub struct Freestanding;

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
extern "C" {
    fn log(ptr: *const u8, len: usize);
}

impl Freestanding {
    pub fn log(_level: u8, _scope: &str, _format: &str, message: &str) {
        #[cfg(target_arch = "wasm32")]
        unsafe {
            log(message.as_ptr(), message.len())
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = message;
    }
}
