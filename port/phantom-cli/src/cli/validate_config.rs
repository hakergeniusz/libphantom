// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/cli/validate_config.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28

//! The `validate-config` command. Mirrors upstream `src/cli/validate_config.zig`.

use super::args::{self, CliArgs, Error, FieldSpec};
use super::ghostty::{RunError, RunError::ActionHelpRequested};
use super::diagnostics::{Diagnostic, Location};
use super::show_config::load_action_config;
use phantom_core::config as core_config;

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

    run_inner(&opts)
}

/// Mirrors upstream `runInner` (`validate_config.zig:51-83`): start from
/// `Config.default`, load the named file (or the default config), finalize,
/// print every diagnostic and return 1 when any exist, else return 0.
fn run_inner(opts: &Options) -> Result<u8, RunError> {
    let alloc = phantom_util::Allocator;
    let mut cfg = core_config::default(alloc).map_err(|_| RunError::Other)?;

    if let Some(path) = &opts.config_file {
        // Upstream: `std.Io.Dir.cwd().realPathFile` followed by
        // `cfg.loadFile(alloc, abs_path)` and `cfg.loadRecursiveFiles(alloc)`.
        let canonical = std::fs::canonicalize(path).map_err(|_| RunError::Other)?;
        let abs_path = canonical.to_string_lossy().into_owned();
        core_config::loadFile(&mut cfg, alloc, &abs_path).map_err(|_| RunError::Other)?;
        // Upstream also calls `cfg.loadRecursiveFiles(alloc)` here. The A6
        // Rust seam has no equivalent, so `config-file = ...` directives in
        // the validated file are not followed (documented blocker).
    } else {
        cfg = load_action_config()?;
    }

    core_config::finalize(&mut cfg).map_err(|_| RunError::Other)?;

    let diagnostics: Vec<core_config::Diagnostic> = cfg.diagnostics.items().to_vec();
    if !diagnostics.is_empty() {
        for diag in &diagnostics {
            println!("{}", diag.format());
        }
        return Ok(1);
    }

    Ok(0)
}

/// Convert an A6 diagnostic into the CLI's mirror type for the façade seam.
fn convert_diagnostic(diag: &core_config::Diagnostic) -> Diagnostic {
    let location = match &diag.location {
        core_config::Location::None => Location::None,
        core_config::Location::Cli(index) => Location::Cli(*index),
        core_config::Location::File { path, line } => Location::File {
            path: path.clone(),
            line: *line,
        },
    };
    Diagnostic {
        location,
        key: diag.key.clone(),
        message: diag.message.clone(),
    }
}

/// Seam used by the skeleton façade: return the A6 config's diagnostics.
pub fn validate_config(config: &core_config::Config) -> Vec<Diagnostic> {
    config.diagnostics.items().iter().map(convert_diagnostic).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Local parity check (no upstream test block in validate_config.zig):
    // diagnostics recorded by A6 are surfaced by the façade seam.
    #[test]
    fn validate_config_copies_a6_diagnostics() {
        let mut cfg = core_config::default(phantom_util::Allocator).unwrap();
        cfg.diagnostics.append(core_config::Diagnostic {
            location: core_config::Location::File {
                path: "/tmp/config".to_string(),
                line: 3,
            },
            key: "font-size".to_string(),
            message: "invalid value".to_string(),
        });
        let diags = validate_config(&cfg);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].format(), "/tmp/config:3:font-size: invalid value");
    }

    // Local parity check: clean configs yield no diagnostics.
    #[test]
    fn validate_config_clean_is_empty() {
        let cfg = core_config::default(phantom_util::Allocator).unwrap();
        assert!(validate_config(&cfg).is_empty());
    }

    // Local parity check: `--config-file` is required to carry a value.
    #[test]
    fn config_file_requires_value() {
        let mut opts = Options::default();
        assert!(opts.parse_field("config-file", None).is_err());
        assert!(opts.parse_field("config-file", Some("/tmp/cfg")).is_ok());
        assert_eq!(opts.config_file.as_deref(), Some("/tmp/cfg"));
    }
}
