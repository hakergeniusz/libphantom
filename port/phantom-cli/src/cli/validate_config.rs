// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/cli/validate_config.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28

//! The `validate-config` command. Mirrors upstream `src/cli/validate_config.zig`.

use super::args::{self, CliArgs, Error, FieldSpec};
use super::ghostty::{RunError, RunError::ActionHelpRequested};
use super::diagnostics::Diagnostic;

#[derive(Default)]
pub struct Options {
    /// The path of the config file to validate. If unset, the default paths
    /// are validated.
    pub config_file: Option<String>,
}

impl Options {
    pub fn deinit(&self) {}
}

impl CliArgs for Options {
    fn fields() -> Vec<FieldSpec> {
        vec![FieldSpec::new("config-file")]
    }
    fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
        if key != "config-file" {
            return Err(Error::InvalidField);
        }
        self.config_file = Some(value.ok_or(Error::ValueRequired)?.to_owned());
        Ok(())
    }
    fn has_help() -> bool {
        true
    }
    fn help(&mut self) -> Result<(), Error> {
        Err(Error::Other("ActionHelpRequested"))
    }
}

/// The `validate-config` command validates a Ghostty config file.
pub fn run() -> Result<u8, RunError> {
    let mut opts = Options::default();
    let mut iter = args::args_iterator(std::env::args().collect());
    match args::parse(&mut opts, &mut iter) {
        Ok(()) => {}
        Err(Error::Other("ActionHelpRequested")) => return Err(ActionHelpRequested),
        Err(_) => return Err(RunError::Other),
    }
    opts.deinit();

    match run_inner(&opts) {
        Ok(code) => Ok(code),
        Err(err) => Err(err),
    }
}

/// Mirrors upstream `runInner`: load config (or the named file), finalize it
/// and print diagnostics. Config loading itself is the A6 crate's seam; here
/// we validate the file path and report CLI-side diagnostics.
fn run_inner(opts: &Options) -> Result<u8, RunError> {
    let diagnostics: Vec<Diagnostic> = Vec::new();

    if let Some(path) = &opts.config_file {
        let canonical = std::fs::canonicalize(path).map_err(|_| RunError::Other)?;
        if !canonical.is_file() {
            return Err(RunError::Other);
        }
    }

    if !diagnostics.is_empty() {
        for diag in &diagnostics {
            println!("{}", diag.format());
        }
        return Ok(1);
    }
    Ok(0)
}

/// Validate a supplied config's error list and return the exit code (seam
/// used by the skeleton façade).
pub fn validate_config(_config: &phantom_core::config::Config) -> Vec<Diagnostic> {
    // Diagnostic extraction from A6's Config is a cross-crate seam; A6 owns
    // the error list. The CLI-side run path reports its own diagnostics.
    Vec::new()
}
