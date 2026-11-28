// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/cli.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/cli/args.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/cli/action.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/cli/ghostty.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/cli/diagnostics.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/helpgen.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/cli/show_config.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/cli/validate_config.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/cli/list_fonts.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/cli/list_keybinds.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/cli/list_actions.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! CLI + actions (+show-config, +validate-config, +list-fonts, ...).

#[derive(Debug, Clone)]
pub struct Location {
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub message: String,
    pub location: Option<Location>,
}

#[derive(Debug)]
pub struct DiagnosticList {
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    ShowConfig,
    ValidateConfig,
    ListFonts,
    ListKeybinds,
    ListActions,
    ListColors,
    ListThemes,
    Help,
    Version,
    NewWindow,
    NewTab,
    None,
}

pub mod args {
    use super::*;

    #[derive(Debug)]
    pub enum Error {
        InvalidArgument,
        MissingValue,
        UnknownOption,
    }

    #[derive(Debug, Clone)]
    pub struct Args {
        pub values: Vec<String>,
    }

    pub fn parse(argv: &[String]) -> Result<Args, Error> {
        todo!()
    }

    pub trait CompatibilityHandler<T> {
        fn renamed(&self, old: &str, new: &str) -> Option<T>;
    }

    pub fn compatibilityRenamed<T>(old: &str, new: &str) -> Option<T> {
        todo!()
    }

    pub fn parseBool(v: &str) -> Result<bool, Error> {
        todo!()
    }

    pub struct LineIterator {
        pub lines: Vec<String>,
        pub idx: usize,
    }

    impl LineIterator {
        pub fn init(text: &str) -> LineIterator {
            todo!()
        }
        pub fn next(&mut self) -> Option<String> {
            todo!()
        }
    }
}

pub mod action {
    use super::*;

    #[derive(Debug)]
    pub enum DetectError {
        UnknownAction,
    }

    pub fn detectArgs(argv: &[String]) -> Result<Option<Action>, DetectError> {
        todo!()
    }
}

pub mod ghostty {
    use super::*;

    pub fn main(argv: &[String]) -> Result<(), super::args::Error> {
        todo!()
    }
}

pub fn showConfig(config: &phantom_core::config::Config) -> String {
    todo!()
}
pub fn validateConfig(config: &phantom_core::config::Config) -> Vec<Diagnostic> {
    todo!()
}
pub fn listFonts() -> Vec<phantom_font::font::discovery::Descriptor> {
    todo!()
}
pub fn listKeybinds(config: &phantom_core::config::Config) -> String {
    todo!()
}
pub fn listActions() -> Vec<Action> {
    todo!()
}
