// SPDX-License-Identifier: MIT
// Upstream: src/terminal/paste.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Paste request shapes; behavior is tested end-to-end in stream_terminal.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source { Clipboard, Text }

#[derive(Debug, Clone)]
pub struct Request {
    pub source: Source,
    pub text: Option<String>,
    pub allow_unsafe: bool,
}

// upstream test: anonymous refAllDecls test - behavior is covered by the
// stream_terminal end-to-end tests (T-0118/T-0102 seam), so no standalone
// assertion exists in Zig to port.
