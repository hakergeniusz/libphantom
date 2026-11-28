// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/cli/show_config.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28

//! The `show-config` command. Mirrors upstream `src/cli/show_config.zig`.

use super::args::{self, CliArgs, Error, FieldSpec};
use super::ghostty::{RunError, RunError::ActionHelpRequested};
use phantom_core::config as core_config;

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

/// Upstream `Config.load()` (`upstream/src/config/Config.zig:4060-4075`)
/// using `argsIterator`'s `+action` filtering
/// (`upstream/src/cli/args.zig:1357-1365`). The A6 `config::load()` seam reads
/// raw argv, so the CLI mirrors the upstream sequence with A6's public
/// building blocks instead of reparsing the action name as a config field.
pub(crate) fn load_action_config() -> Result<core_config::Config, RunError> {
    let alloc = phantom_util::Allocator;
    let mut config = core_config::default(alloc).map_err(|_| RunError::Other)?;
    config.load_default_files(alloc).map_err(|_| RunError::Other)?;
    let args: Vec<String> = std::env::args()
        .skip(1)
        .filter(|arg| !arg.starts_with('+'))
        .collect();
    config.load_iter(args);
    core_config::finalize(&mut config).map_err(|_| RunError::Other)?;
    Ok(config)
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

    // Upstream `show_config.zig:75-83`: Config.default/load, then
    // `FileFormatter.format` with `changed = !default and changes-only`.
    let config = if opts.default {
        core_config::default(phantom_util::Allocator).map_err(|_| RunError::Other)?
    } else {
        load_action_config()?
    };
    let changed = !opts.default && opts.changes_only;
    let text = format_config_from(&config, opts.docs, changed);
    print!("{text}");
    use std::io::Write;
    std::io::stdout().flush().map_err(|_| RunError::Io)?;
    // Upstream pages output unless `--no-pager`; the library CLI writes to
    // stdout directly (the Pager seam is a separate A12 card).
    let _ = opts.no_pager;
    Ok(0)
}

/// Delegate to the A6 `FileFormatter` translation
/// (`upstream/src/config/formatter_file.zig:26-69`).
fn format_config_from(config: &core_config::Config, docs: bool, changed: bool) -> String {
    core_config::formatter_file::format_config(config, docs, changed)
}

/// Legacy seam retained for callers that have no `Config` value. Formats the
/// default configuration with the same A6 formatter (`--default` behavior).
pub fn show_config_text(_default: bool, _changes_only: bool, docs: bool) -> String {
    let cfg = core_config::default(phantom_util::Allocator).unwrap_or_default();
    format_config_from(&cfg, docs, false)
}

/// Port of the skeleton seam `cli::showConfig`: format a supplied Config with
/// the A6 `FileFormatter` (no change filtering, matching upstream default).
pub fn show_config_from(config: &core_config::Config, docs: bool) -> String {
    format_config_from(config, docs, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Local parity check (no upstream test block in show_config.zig): the
    // action must delegate to A6's FileFormatter, not a stub.
    #[test]
    fn show_config_from_uses_a6_formatter() {
        let mut cfg = core_config::default(phantom_util::Allocator).unwrap();
        cfg.font_size = 42.0;
        let out = format_config_from(&cfg, false, true);
        assert!(out.contains("font-size = 42"), "unexpected output: {out}");
    }

    // Local parity check: --default uses Config.default only, so no file or
    // CLI-derived changes are present in the formatted result.
    #[test]
    fn default_config_formats_without_change_filter() {
        let cfg = core_config::default(phantom_util::Allocator).unwrap();
        let out = format_config_from(&cfg, false, false);
        assert!(out.contains("font-size = "), "unexpected output: {out}");
        let changed_out = format_config_from(&cfg, false, true);
        assert!(changed_out.is_empty(), "unexpected output: {changed_out}");
    }

    // Local parity check: docs mode prefixes each formatted key with a
    // comment line, mirroring upstream formatter_file.zig's `do_docs`.
    #[test]
    fn docs_mode_adds_comments() {
        let cfg = core_config::default(phantom_util::Allocator).unwrap();
        let out = format_config_from(&cfg, true, false);
        assert!(
            out.contains("# The font size in points. The default is 12.\nfont-size = 12\n\n"),
            "unexpected output: {out}"
        );
    }
}
