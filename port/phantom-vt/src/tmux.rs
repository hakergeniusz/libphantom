// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/tmux.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/tmux/control.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/tmux/layout.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/tmux/output.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/tmux/viewer.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! tmux passthrough seam (T-0118).

/// Mirrors upstream `src/terminal/tmux/output.zig`.
pub mod output;
/// Mirrors upstream `src/terminal/tmux/layout.zig`.
pub mod layout;
/// Mirrors upstream `src/terminal/tmux/control.zig`.
pub mod control;

pub struct ControlParser {
    pub buffer: Vec<u8>,
}

impl ControlParser {
    pub fn init() -> ControlParser {
        todo!()
    }
    pub fn next(&mut self, bytes: &[u8]) -> Option<ControlNotification> {
        todo!()
    }
}

#[derive(Debug, Clone)]
pub struct ControlNotification {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone)]
pub struct Layout {
    pub cells: Vec<String>,
}

pub struct Viewer {
    pub layout: Layout,
}

impl Viewer {
    pub fn init() -> Viewer {
        todo!()
    }
}

#[cfg(test)]
mod root_tests {
    // upstream anonymous test in src/terminal/tmux.zig (@ pinned sha)
    #[test]
    fn tmux_ref_all_decls() {
        let _ = super::ControlParser::init;
        let _ = super::Layout { cells: Vec::new() };
        let _ = super::output::Packet { bytes: Vec::new() };
    }
}
