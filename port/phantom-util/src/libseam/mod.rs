// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/lib/main.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Shared low-level utility layer from upstream `src/lib/` (area-map section 5).
//! This is NOT the internal embedder library (`src/main_c.zig`).

pub mod allocator;
pub mod c_abi;
pub mod compat;
pub mod enumpkg;
pub mod packed;
pub mod parse_int;
pub mod std_enums;
pub mod structpkg;
pub mod target;
pub mod tinyio;
pub mod types;
pub mod unionpkg;
pub mod windows_dll;
