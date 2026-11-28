// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/synthetic/cli.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! The available actions for the synthetic generator CLI (upstream `cli.zig`).

pub mod ascii;
pub mod erase;
pub mod hyperlink;
pub mod kitty;
pub mod osc;
pub mod styled;
pub mod utf8;

/// Available synthetic generators (order mirrors upstream).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Ascii,
    Erase,
    Hyperlink,
    Kitty,
    Osc,
    Styled,
    Utf8,
}

impl Action {
    /// Mirrors `Action.Struct(comptime action)`: the upstream struct with
    /// `Options`, `create`, `destroy`, `run` decls for this action.
    pub fn module(self) -> ActionModule {
        match self {
            Action::Ascii => ActionModule::Ascii,
            Action::Erase => ActionModule::Erase,
            Action::Hyperlink => ActionModule::Hyperlink,
            Action::Kitty => ActionModule::Kitty,
            Action::Osc => ActionModule::Osc,
            Action::Styled => ActionModule::Styled,
            Action::Utf8 => ActionModule::Utf8,
        }
    }
}

/// Type-level counterpart of upstream's comptime `Struct(action)` return.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionModule {
    Ascii,
    Erase,
    Hyperlink,
    Kitty,
    Osc,
    Styled,
    Utf8,
}

// `main`/`mainAction` are the upstream CLI entry points. Argument detection and
// stdout wiring live in `phantom-cli` (T-0113); no cross-crate edit is made here.

#[cfg(test)]
mod tests {
    use super::*;

    // Upstream anonymous `test { ... ref all actions ... }`.
    #[test]
    fn cli_ref_all_actions() {
        for action in [
            Action::Ascii,
            Action::Erase,
            Action::Hyperlink,
            Action::Kitty,
            Action::Osc,
            Action::Styled,
            Action::Utf8,
        ] {
            let _ = action.module();
        }
    }
}
