// SPDX-License-Identifier: MIT
// Upstream: src/renderer/row.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Row helpers (upstream/src/renderer/row.zig).

/// A dirty-tracking row range in the cell buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Row {
    pub start: u16,
    pub end: u16,
}
