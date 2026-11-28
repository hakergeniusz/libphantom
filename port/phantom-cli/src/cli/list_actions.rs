// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/cli/list_actions.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28

//! The `list-actions` command. Mirrors upstream `src/cli/list_actions.zig`.

use super::args::{self, CliArgs, Error, FieldSpec};
use super::ghostty::{RunError, RunError::ActionHelpRequested};
use super::help_strings;

#[derive(Default)]
pub struct Options {
    /// Print documentation about each action.
    pub docs: bool,
}

impl Options {
    pub fn deinit(&self) {}
}

impl CliArgs for Options {
    fn fields() -> Vec<FieldSpec> {
        vec![FieldSpec::new("docs")]
    }
    fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
        if key != "docs" {
            return Err(Error::InvalidField);
        }
        self.docs = args::parse_bool(value.unwrap_or("t"))?;
        Ok(())
    }
    fn has_help() -> bool {
        true
    }
    fn help(&mut self) -> Result<(), Error> {
        Err(Error::Other("ActionHelpRequested"))
    }
}

/// The `list-actions` command lists all available keybind actions.
pub fn run() -> Result<u8, RunError> {
    let mut opts = Options::default();
    let mut iter = args::args_iterator(std::env::args().collect());
    match args::parse(&mut opts, &mut iter) {
        Ok(()) => {}
        Err(Error::Other("ActionHelpRequested")) => return Err(ActionHelpRequested),
        Err(_) => return Err(RunError::Other),
    }
    opts.deinit();

    let output = list_actions_text(opts.docs);
    print!("{output}");
    use std::io::Write;
    std::io::stdout().flush().map_err(|_| RunError::Io)?;
    Ok(0)
}

/// Mirrors `helpgen_actions.generate(writer, .plaintext, docs, ...)`.
pub fn list_actions_text(docs: bool) -> String {
    let mut out = String::new();
    for name in help_strings::ACTION_NAMES {
        out.push_str(name);
        out.push('\n');
        if docs {
            if let Some(doc) = help_strings::keybind_help(name) {
                out.push_str("  ");
                out.push_str(doc);
                out.push('\n');
            }
        }
    }
    out
}
