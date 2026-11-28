// SPDX-License-Identifier: MIT
// Upstream: src/renderer/Overlay.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Debug overlay state (upstream/src/renderer/Overlay.zig).

/// An overlay that is composited above the terminal text.
#[derive(Debug, Clone, Copy)]
pub struct Overlay {
    pub visible: bool,
}
