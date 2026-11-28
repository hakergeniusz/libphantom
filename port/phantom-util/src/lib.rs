// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
#![allow(dead_code, unused_variables, non_snake_case)]
//! Shared low-level seams: `src/datastruct/`, `src/extra/`, root util files
//! and `src/lib/` (area-map section 5: `src/lib/` is shared utility, NOT the
//! internal embedder library).
//!
//! `util::global` is APP-ONLY. Upstream hard-guards it at
//! `upstream/src/global.zig:22-23`:
//! `@compileError("global state cannot be used in libghostty-vt")`.
//! `phantom-vt` must never import it.

pub mod datastruct;
pub mod extra;
pub mod input;
pub mod libseam;
pub mod util;

/// Skeleton stand-in for Zig's `std.mem.Allocator` so upstream parameter order
/// can be preserved without unstable `std::alloc::Allocator` (D11 section 6).
/// W1 replaces this with the chosen allocator type inside its own crate seam.
#[derive(Debug, Clone, Copy)]
pub struct Allocator;
