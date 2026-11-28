// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/wasm.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Wasm compilation helpers. Deferred on Linux (wasm-only target).

/// True in shared-memory mode (wasm build option `wasm_shared`).
#[cfg(target_arch = "wasm32")]
pub const SHARED_MEM: bool = false;

pub mod log;
pub mod target;
