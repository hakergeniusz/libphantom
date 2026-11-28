// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/cli/explain_config.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28

//! The `explain-config` command. Mirrors upstream `src/cli/explain_config.zig`.

use super::args::{CliArgs, Error, FieldSpec};
use super::ghostty::RunError;
use super::help_strings;

#[derive(Default)]
pub struct Options {
    /// The config option to explain.
    pub option: Option<String>,
    /// The keybind action to explain.
    pub keybind: Option<String>,
}

impl CliArgs for Options {
    fn fields() -> Vec<FieldSpec> {
        vec![FieldSpec::new("option"), FieldSpec::new("keybind")]
    }
    fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
        match key {
            "option" => self.option = Some(value.ok_or(Error::ValueRequired)?.to_owned()),
            "keybind" => self.keybind = Some(value.ok_or(Error::ValueRequired)?.to_owned()),
            _ => return Err(Error::InvalidField),
        }
        Ok(())
    }
}

/// The `explain-config` command prints the documentation for a single Ghostty
/// configuration option or keybind action.
pub fn run() -> Result<u8, RunError> {
    let mut option_name: Option<String> = None;
    let mut keybind_name: Option<String> = None;
    let mut positional: Option<String> = None;
    let mut no_pager = false;

    for arg in std::env::args().skip(1) {
        if let Some(value) = arg.strip_prefix("--option=") {
            option_name = Some(value.to_owned());
        } else if let Some(value) = arg.strip_prefix("--keybind=") {
            keybind_name = Some(value.to_owned());
        } else if arg == "--no-pager" {
            no_pager = true;
        } else if arg == "--help" || arg == "-h" {
            return Err(RunError::ActionHelpRequested);
        } else if !arg.starts_with('-') {
            positional = Some(arg);
        }
    }

    let name = keybind_name
        .as_deref()
        .or(option_name.as_deref())
        .or(positional.as_deref())
        .unwrap_or_else(|| {
            eprint!(
                "Usage: ghostty +explain-config <option>\n\
                 \x20      ghostty +explain-config --option=<option>\n\
                 \x20      ghostty +explain-config --keybind=<action>\n"
            );
            ""
        });
    if name.is_empty() {
        return Ok(1);
    }

    let text = if keybind_name.is_some() {
        explain_keybind(name)
    } else if option_name.is_some() {
        explain_option(name)
    } else {
        explain_option(name).or_else(|| explain_keybind(name))
    };

    let _ = no_pager; // Pager wiring is in Pager::init; parity diff is W3.
    if let Some(t) = text {
        print!("{t}\n");
    } else {
        print!("Unknown: '{name}'.\n");
        use std::io::Write;
        let _ = std::io::stdout().flush();
        return Ok(1);
    }
    use std::io::Write;
    std::io::stdout().flush().map_err(|_| RunError::Io)?;
    Ok(0)
}

fn explain_option(name: &str) -> Option<&'static str> {
    help_strings::config_help(name)
}

fn explain_keybind(name: &str) -> Option<&'static str> {
    help_strings::keybind_help(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "explain"
    #[test]
    fn explain() {
        // Config options
        assert!(explain_option("font-size").is_some());
        assert!(explain_option("copy_to_clipboard").is_none());
        assert!(explain_option("unknown-option").is_none());

        // Keybind actions
        assert!(explain_keybind("copy_to_clipboard").is_some());
        assert!(explain_keybind("font-size").is_none());
        assert!(explain_keybind("unknown_keybind").is_none());
    }
}
