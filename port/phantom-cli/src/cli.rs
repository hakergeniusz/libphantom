// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/cli.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! CLI + actions (`src/cli.zig`, `src/cli/`, `src/helpgen.zig`).

pub mod action;
pub mod args;
pub mod diagnostics;
pub mod ghostty;
pub mod help_strings;
pub mod helpgen;

pub mod CommaSplitter;
pub mod Pager;

pub mod boo;
pub mod crash_report;
pub mod edit_config;
pub mod explain_config;
pub mod help;
pub mod list_actions;
pub mod list_colors;
pub mod list_fonts;
pub mod list_keybinds;
pub mod list_themes;
pub mod new_tab;
pub mod new_window;
pub mod show_config;
pub mod show_face;
pub mod ssh;
pub mod ssh_cache;
pub mod toggle_quick_terminal;
pub mod tui;
pub mod validate_config;
pub mod version;

pub use action::{DetectError, SpecialCase};
pub use diagnostics::{Diagnostic, DiagnosticList, Location};
pub use ghostty::Action;

/// Mirrors upstream `cli.zig` re-exports of `compatibilityRenamed` and
/// `CompatibilityHandler`.
pub use args::compatibility_renamed;

/// The CLI entry point: detect a `+` action and run it (upstream
/// `ghostty::main` + action dispatch seam).
pub fn main(argv: &[String]) -> Result<u8, ghostty::RunError> {
    let detected = action::detect_args::<Action>(argv).map_err(|_| ghostty::RunError::Other)?;
    match detected {
        Some(action) => action.run(),
        None => help::run(),
    }
}

/// Skeleton façade helpers (kept as public seams for other crates).
pub fn showConfig(config: &phantom_core::config::Config) -> String {
    show_config::show_config_from(config, false)
}
pub fn validateConfig(config: &phantom_core::config::Config) -> Vec<Diagnostic> {
    validate_config::validate_config(config)
}
pub fn listFonts() -> Vec<phantom_font::font::discovery::Descriptor> {
    list_fonts::list_fonts()
}
pub fn listKeybinds(config: &phantom_core::config::Config) -> String {
    list_keybinds::list_keybinds_text(&list_keybinds::Options::default(), Some(config))
}
pub fn listActions() -> Vec<&'static str> {
    help_strings::ACTION_NAMES.to_vec()
}

#[cfg(test)]
mod tests {
    // upstream test: `test { std.testing.refAllDecls(@This()); }`
    // Rust has no reflection equivalent; naming the public items keeps the
    // same "all declarations compile" intent (D11 section 8).
    #[test]
    fn ref_all_decls() {
        let _: Option<super::Action> = None;
        let _: Option<super::Diagnostic> = None;
        let _: Option<super::DiagnosticList> = None;
        let _: Option<super::Location> = None;
        let _: Option<super::DetectError> = None;
        let _ = super::args::parse_bool as fn(&str) -> Result<bool, super::args::Error>;
        let _ = super::action::detect_args::<super::Action>
            as fn(&[String]) -> Result<Option<super::Action>, super::DetectError>;
        let _ = super::helpgen::generate as fn(&str, &[(&str, &str)], &str) -> String;
    }
}
