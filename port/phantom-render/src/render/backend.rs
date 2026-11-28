// SPDX-License-Identifier: MIT
// Upstream: src/renderer/backend.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Backend selection (upstream/src/renderer/backend.zig).

/// The graphics backend used by a renderer. Metal is deferred on Linux.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    OpenGL,
    Metal,
}
