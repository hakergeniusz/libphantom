// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/input/function_keys.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! T-0121: moved verbatim to `phantom_util::input::function_keys`. This module
//! re-exports the single source of truth so `phantom_core::input::function_keys`
//! paths and the 1:1 tests keep their original home in the app crate.

pub use phantom_util::input::function_keys::*;
