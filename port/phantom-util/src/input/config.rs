// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/input/config.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Input configuration types (upstream/src/input/config.zig).

/// Determines the macOS option key behavior (upstream `OptionAsAlt`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum OptionAsAlt {
    #[default]
    False = 0,
    True = 1,
    Left = 2,
    Right = 3,
}
