// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/wasm/target.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Wasm target platform marker. Deferred on Linux (wasm-only build option).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Browser,
}

/// Our specific target platform (always None outside wasm builds).
pub const TARGET: Option<Target> = {
    #[cfg(target_arch = "wasm32")]
    {
        Some(Target::Browser)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
};
