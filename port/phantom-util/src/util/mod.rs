// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/crc32c.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/fastmem.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/fastprint.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/file_type.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/global.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/math.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/quirks.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/quirks_memset.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/tripwire.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Upstream root-level utility files (area A13).
//!
//! `global` is APP-ONLY; see `util/global.rs` and upstream/src/global.zig:22-23.

pub mod crc32c;
pub mod fastmem;
pub mod fastprint;
pub mod file_type;
pub mod global;
pub mod math;
pub mod quirks;
pub mod quirks_memset;
pub mod tripwire;
