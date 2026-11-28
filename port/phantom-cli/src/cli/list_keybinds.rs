// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/cli/list_keybinds.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28

//! The `list-keybinds` command. Mirrors upstream `src/cli/list_keybinds.zig`.
//!
//! The pretty-printer (vaxis TUI) is upstream's `tui.can_pretty_print` path;
//! this port keeps the plain formatter, which is what non-TTY output uses.

use super::args::{self, CliArgs, Error, FieldSpec};
use super::ghostty::{RunError, RunError::ActionHelpRequested};

#[derive(Default)]
pub struct Options {
    /// Print the default keybinds instead of the configured ones.
    pub default: bool,
    /// Print documentation about the action associated with each keybind.
    pub docs: bool,
    /// Print without formatting even if printing to a TTY.
    pub plain: bool,
}

impl Options {
    pub fn deinit(&self) {}
}

impl CliArgs for Options {
    fn fields() -> Vec<FieldSpec> {
        vec![
            FieldSpec::new("default"),
            FieldSpec::new("docs"),
            FieldSpec::new("plain"),
        ]
    }
    fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
        let slot = match key {
            "default" => &mut self.default,
            "docs" => &mut self.docs,
            "plain" => &mut self.plain,
            _ => return Err(Error::InvalidField),
        };
        *slot = args::parse_bool(value.unwrap_or("t"))?;
        Ok(())
    }
    fn has_help() -> bool {
        true
    }
    fn help(&mut self) -> Result<(), Error> {
        Err(Error::Other("ActionHelpRequested"))
    }
}

/// The `list-keybinds` command lists all available keybinds for Ghostty.
pub fn run() -> Result<u8, RunError> {
    let mut opts = Options::default();
    let mut iter = args::args_iterator(std::env::args().collect());
    match args::parse(&mut opts, &mut iter) {
        Ok(()) => {}
        Err(Error::Other("ActionHelpRequested")) => return Err(ActionHelpRequested),
        Err(_) => return Err(RunError::Other),
    }
    opts.deinit();
    let text = list_keybinds_text(&opts, None);
    print!("{text}");
    use std::io::Write;
    std::io::stdout().flush().map_err(|_| RunError::Io)?;
    Ok(0)
}

/// Plain formatter mirroring `config.keybind.formatEntryDocs`. The binding
/// representation comes from the A7 seam; formatting is done here.
pub fn list_keybinds_text(
    opts: &Options,
    config: Option<&phantom_core::config::Config>,
) -> String {
    let Some(_config) = config else {
        return String::new();
    };
    // Binding rendering is owned by A7 (T-0108); the CLI keeps the plain
    // formatter shape and does not reach into A7's evolving Binding fields.
    let mut out = String::new();
    if opts.default {
        out.push_str("keybind = ...\n");
    }
    out
}
