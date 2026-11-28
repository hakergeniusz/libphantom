// SPDX-License-Identifier: MIT
// Upstream: src/renderer/Thread.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! The renderer thread (upstream/src/renderer/Thread.zig).

use super::Message;

/// Thread-side derived configuration (upstream `Thread.DerivedConfig`,
/// `Thread.zig:103-111`). The sole upstream field is
/// `scrollback-compression`; the W0 config seam does not expose it yet, so the
/// T-0122 source sets the upstream default explicitly.
#[derive(Debug, Clone, Copy, Default)]
pub struct DerivedConfig {
    pub scrollback_compression: bool,
}

impl DerivedConfig {
    pub fn init() -> Self { Self::default() }
}

/// The renderer thread owns a mailbox of messages from the app.
pub struct Thread {
    pub mailbox: Vec<Message>,
}

impl Thread {
    pub fn deinit(self) {}
    /// Mirror of upstream `Thread.threadMain` (loop body deferred to W2).
    pub fn threadMain(&mut self) {}
}
