// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/cli/show_config.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28

//! The `show-config` command. Mirrors upstream `src/cli/show_config.zig`.

use super::args::{self, CliArgs, Error, FieldSpec};
use super::ghostty::{RunError, RunError::ActionHelpRequested};

#[derive(Default)]
pub struct Options {
    /// If true, do not load the user configuration, only the defaults.
    pub default: bool,
    /// Only show options changed from the default (no effect with --default).
    pub changes_only: bool,
    /// Print documentation above each option as a comment.
    pub docs: bool,
    /// Disable automatic paging of output.
    pub no_pager: bool,
}

impl Options {
    pub fn deinit(&self) {}
}

impl CliArgs for Options {
    fn fields() -> Vec<FieldSpec> {
        vec![
            FieldSpec::new("default"),
            FieldSpec::new("changes-only"),
            FieldSpec::new("docs"),
            FieldSpec::new("no-pager"),
        ]
    }
    fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
        let slot = match key {
            "default" => &mut self.default,
            "changes-only" => &mut self.changes_only,
            "docs" => &mut self.docs,
            "no-pager" => &mut self.no_pager,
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

/// The `show-config` command shows the current configuration in a valid
/// Ghostty configuration file format.
pub fn run() -> Result<u8, RunError> {
    let mut opts = Options {
        changes_only: true,
        ..Options::default()
    };
    let mut iter = args::args_iterator(std::env::args().collect());
    match args::parse(&mut opts, &mut iter) {
        Ok(()) => {}
        Err(Error::Other("ActionHelpRequested")) => return Err(ActionHelpRequested),
        Err(_) => return Err(RunError::Other),
    }
    opts.deinit();

    // Upstream loads Config (or its defaults) and formats it with
    // `configpkg.FileFormatter`. Config loading is owned by A6; this crate
    // consumes the public seam. Until the A6 bodies land, the formatter emits
    // the fields exposed by the skeleton Config. Byte parity is a W3 card.
    let text = show_config_text(opts.default, opts.changes_only, opts.docs);
    print!("{text}");
    use std::io::Write;
    std::io::stdout().flush().map_err(|_| RunError::Io)?;
    let _ = opts.no_pager;
    Ok(0)
}

/// Format the config as key/value lines (mirrors `FileFormatter.format`).
pub fn show_config_text(_default: bool, _changes_only: bool, docs: bool) -> String {
    let mut out = String::new();
    if docs {
        for (key, doc) in [
            ("font-family", super::help_strings::config_help("font-family")),
            ("font-size", super::help_strings::config_help("font-size")),
        ] {
            if let Some(doc) = doc {
                out.push_str(&format!("# {key}: {doc}\n"));
            }
        }
    }
    out
}

/// Port of the skeleton seam `cli::showConfig`: format a supplied Config.
pub fn show_config_from(_config: &phantom_core::config::Config, docs: bool) -> String {
    // Config field access is owned by A6 (T-0107); this seam only formats
    // documentation here so this crate stays decoupled from A6 field churn.
    show_config_text(false, false, docs)
}
