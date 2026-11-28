// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/main_wasm.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Port of upstream/src/main_wasm.zig's shape. The wasm target is excluded from
//! v1 (PLAN.md section 2), so there are no compile-time `comptime` export
//! blocks or test blocks to translate here. No upstream test blocks (0/69).

/// Build-mode log level intent from upstream `std_options` (main_wasm.zig:14-26).
pub fn log_level_name(debug: bool, release_small: bool) -> &'static str {
    if debug {
        "debug"
    } else if release_small {
        "warn"
    } else {
        "info"
    }
}
