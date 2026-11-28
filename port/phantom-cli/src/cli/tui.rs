// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/cli/tui.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28

//! TUI support seam (`src/cli/tui.zig`, 6 LOC, 0 upstream tests).

use std::io::IsTerminal;

/// Mirrors `tui.can_pretty_print`: whether a vaxis TUI can be used here.
pub const CAN_PRETTY_PRINT: bool = cfg!(unix);

pub fn can_pretty_print() -> bool {
    CAN_PRETTY_PRINT && std::io::stdout().is_terminal()
}
