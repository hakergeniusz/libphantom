// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/inspector/units.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Byte-unit helpers for the inspector (`upstream/src/inspector/units.zig`).

/// Mirror `units.zig:1-3`: bytes / 1024, truncated to `usize`.
pub fn toKibiBytes(bytes: usize) -> usize {
    bytes / 1024
}
