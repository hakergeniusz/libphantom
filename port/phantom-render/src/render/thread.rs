// SPDX-License-Identifier: MIT
// Upstream: src/renderer/Thread.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! The renderer thread (upstream/src/renderer/Thread.zig).

use super::Message;

/// Thread-side derived configuration (upstream `Thread.DerivedConfig`).
#[derive(Debug, Clone, Copy, Default)]
pub struct DerivedConfig {}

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
