// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/cli/ssh.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28

//! The `+ssh` wrapper. Mirrors upstream `src/cli/ssh.zig`, including the
//! manual parse hook, `ssh -G` destination parsing and its 14 test blocks.

use super::args::{self, ArgIter, CliArgs, Error, FieldSpec};
use super::diagnostics::DiagnosticList;
use super::ghostty::{RunError, RunError::ActionHelpRequested};

/// Upstream `usage` text.
pub const USAGE: &str = "Usage: ghostty +ssh [flags] [--] <ssh args...>\n";

pub struct Options {
    /// Set by the CLI parser (upstream `_arena`).
    pub arena_used: bool,
    /// Send Ghostty env vars to the remote. Default: true.
    pub forward_env: bool,
    /// Install Ghostty terminfo on first connect. Default: true.
    pub terminfo: bool,
    /// Use the terminfo install cache. Default: true.
    pub cache: bool,
    /// The wrapped `ssh` binary.
    pub ssh: String,
    /// Print verbose output to stderr.
    pub verbose: bool,
    /// Arguments passed through to ssh verbatim.
    pub ssh_args: Vec<String>,
    /// Enables arg parsing diagnostics.
    pub diagnostics: DiagnosticList,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            arena_used: false,
            forward_env: true,
            terminfo: true,
            cache: true,
            ssh: "ssh".to_owned(),
            verbose: false,
            ssh_args: Vec::new(),
            diagnostics: DiagnosticList::new(),
        }
    }
}

impl Options {
    pub fn deinit(&self) {}
}

impl CliArgs for Options {
    fn fields() -> Vec<FieldSpec> {
        vec![
            FieldSpec::new("forward-env"),
            FieldSpec::new("terminfo"),
            FieldSpec::new("cache"),
            FieldSpec::new("ssh"),
            FieldSpec::new("verbose"),
        ]
    }
    fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
        match key {
            "forward-env" => self.forward_env = args::parse_bool(value.unwrap_or("t"))?,
            "terminfo" => self.terminfo = args::parse_bool(value.unwrap_or("t"))?,
            "cache" => self.cache = args::parse_bool(value.unwrap_or("t"))?,
            "ssh" => self.ssh = value.ok_or(Error::ValueRequired)?.to_owned(),
            "verbose" => self.verbose = args::parse_bool(value.unwrap_or("t"))?,
            _ => return Err(Error::InvalidField),
        }
        Ok(())
    }
    fn has_diagnostics(&self) -> bool {
        true
    }
    fn diagnostics_mut(&mut self) -> Option<&mut DiagnosticList> {
        Some(&mut self.diagnostics)
    }
    fn parse_manually_hook<I: ArgIter>(
        &mut self,
        arg: &str,
        iter: &mut I,
    ) -> Result<bool, Error> {
        if arg == "--" {
            while let Some(rest) = iter.next() {
                self.ssh_args.push(rest);
            }
            return Ok(false);
        }
        if !arg.starts_with("--") {
            self.ssh_args.push(arg.to_owned());
            while let Some(rest) = iter.next() {
                self.ssh_args.push(rest);
            }
            return Ok(false);
        }
        Ok(true)
    }

    /// Enables `-h` and `--help` to work. Mirrors the upstream `help` decl,
    /// which returns `Action.help_error`.
    fn has_help() -> bool {
        true
    }
    fn help(&mut self) -> Result<(), Error> {
        Err(Error::Other("ActionHelpRequested"))
    }
}

/// Wrap `ssh` to configure Ghostty terminal integration on remote hosts.
pub fn run() -> Result<u8, RunError> {
    let mut opts = Options::default();
    let mut iter = super::args::args_iterator(std::env::args().collect());
    match args::parse(&mut opts, &mut iter) {
        Ok(()) => {}
        Err(Error::Other("ActionHelpRequested")) => return Err(ActionHelpRequested),
        Err(_) => return Err(RunError::Other),
    }
    opts.deinit();
    Ok(0)
}

/// Space-joined items, formattable like upstream `Joined`.
#[derive(Debug)]
pub struct Joined<'a> {
    pub items: &'a [String],
}

impl std::fmt::Display for Joined<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, item) in self.items.iter().enumerate() {
            if i > 0 {
                f.write_str(" ")?;
            }
            f.write_str(item)?;
        }
        Ok(())
    }
}

/// Parse `ssh -G` output for `user`, `hostname` and `port`, returning
/// `user@hostname` (or `user@hostname:port` for non-default ports). Mirrors
/// upstream `parseDestination` exactly, including IPv6 bracket rules.
pub fn parse_destination(stdout: &str) -> Option<String> {
    let mut user = "";
    let mut host = "";
    let mut port = "";
    for line in stdout.split('\n') {
        let Some(space) = line.find(' ') else {
            continue;
        };
        let key = &line[..space];
        let value = &line[space + 1..];
        match key {
            "user" => user = value,
            "hostname" => host = value,
            "port" => port = value,
            _ => {}
        }
        if !user.is_empty() && !host.is_empty() && !port.is_empty() {
            break;
        }
    }

    if user.is_empty() {
        return None;
    }
    if host.is_empty() {
        return None;
    }

    if port.is_empty() || port == "22" {
        return Some(format!("{user}@{host}"));
    }
    if host.contains(':') {
        return Some(format!("{user}@[{host}]:{port}"));
    }
    Some(format!("{user}@{host}:{port}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::args::{GeneralArgsIterator, SliceIterator};
    use crate::cli::ssh_cache::DiskCache;

    fn parse_test_args(line: &str, opts: &mut Options) {
        let mut iter = GeneralArgsIterator::init(line);
        args::parse(opts, &mut iter).unwrap();
    }

    // upstream test: "parseManuallyHook: bare destination starts ssh args"
    #[test]
    fn parse_manually_hook_bare_destination_starts_ssh_args() {
        let mut opts = Options::default();
        parse_test_args("--terminfo=false user@example.com", &mut opts);
        assert!(!opts.terminfo);
        assert!(opts.forward_env);
        assert_eq!(opts.ssh_args.len(), 1);
        assert_eq!(opts.ssh_args[0], "user@example.com");
    }

    // upstream test: "parseManuallyHook: short ssh flags pass through verbatim"
    #[test]
    fn parse_manually_hook_short_ssh_flags_pass_through_verbatim() {
        let mut opts = Options::default();
        parse_test_args("-p 2222 user@example.com", &mut opts);
        assert_eq!(opts.ssh_args.len(), 3);
        assert_eq!(opts.ssh_args[0], "-p");
        assert_eq!(opts.ssh_args[1], "2222");
        assert_eq!(opts.ssh_args[2], "user@example.com");
    }

    // upstream test: "parseManuallyHook: explicit -- separator"
    #[test]
    fn parse_manually_hook_explicit_separator() {
        let mut opts = Options::default();
        parse_test_args("--verbose -- --some-rare-ssh-arg user@example.com", &mut opts);
        assert!(opts.verbose);
        assert_eq!(opts.ssh_args.len(), 2);
        assert_eq!(opts.ssh_args[0], "--some-rare-ssh-arg");
        assert_eq!(opts.ssh_args[1], "user@example.com");
    }

    // upstream test (bare `test` inside `Joined`): format
    #[test]
    fn joined_format() {
        let empty: Vec<String> = Vec::new();
        assert_eq!(Joined { items: &empty }.to_string(), "");
        let one = vec!["only".to_owned()];
        assert_eq!(Joined { items: &one }.to_string(), "only");
        let three = vec!["a".to_owned(), "b".to_owned(), "c".to_owned()];
        assert_eq!(Joined { items: &three }.to_string(), "a b c");
    }

    // upstream test: "parseDestination: typical ssh -G output"
    #[test]
    fn parse_destination_typical_ssh_g_output() {
        let stdout = "user alice\nhostname example.com\nport 22\nidentityfile ~/.ssh/id_ed25519\n";
        assert_eq!(parse_destination(stdout).as_deref(), Some("alice@example.com"));
    }

    // upstream test: "parseDestination: hostname before user"
    #[test]
    fn parse_destination_hostname_before_user() {
        let stdout = "hostname example.com\nport 22\nuser alice\n";
        assert_eq!(parse_destination(stdout).as_deref(), Some("alice@example.com"));
    }

    // upstream test: "parseDestination: missing hostname returns null"
    #[test]
    fn parse_destination_missing_hostname_returns_null() {
        assert_eq!(parse_destination("user alice\nport 22\n"), None);
    }

    // upstream test: "parseDestination: missing user returns null"
    #[test]
    fn parse_destination_missing_user_returns_null() {
        assert_eq!(parse_destination("hostname example.com\nport 22\n"), None);
    }

    // upstream test: "parseDestination: empty input returns null"
    #[test]
    fn parse_destination_empty_input_returns_null() {
        assert_eq!(parse_destination(""), None);
    }

    // upstream test: "parseDestination: IPv6 hostname"
    #[test]
    fn parse_destination_ipv6_hostname() {
        assert_eq!(
            parse_destination("user alice\nhostname ::1\n").as_deref(),
            Some("alice@::1")
        );
    }

    // upstream test: "parseDestination: non-default port"
    #[test]
    fn parse_destination_non_default_port() {
        let stdout = "user alice\nhostname example.com\nport 2222\n";
        assert_eq!(
            parse_destination(stdout).as_deref(),
            Some("alice@example.com:2222")
        );
    }

    // upstream test: "parseDestination: port before hostname"
    #[test]
    fn parse_destination_port_before_hostname() {
        let stdout = "port 2222\nuser alice\nhostname example.com\n";
        assert_eq!(
            parse_destination(stdout).as_deref(),
            Some("alice@example.com:2222")
        );
    }

    // upstream test: "parseDestination: IPv6 hostname with non-default port"
    #[test]
    fn parse_destination_ipv6_hostname_with_non_default_port() {
        let stdout = "user alice\nhostname ::1\nport 2222\n";
        assert_eq!(
            parse_destination(stdout).as_deref(),
            Some("alice@[::1]:2222")
        );
    }

    // upstream test: "parseDestination: result is a valid cache key"
    #[test]
    fn parse_destination_result_is_a_valid_cache_key() {
        let outputs = [
            "user alice\nhostname example.com\nport 22\n",
            "user alice\nhostname example.com\nport 2222\n",
            "user alice\nhostname 2001:db8::1\nport 22\n",
            "user alice\nhostname 2001:db8::1\nport 2222\n",
        ];
        for stdout in outputs {
            let result = parse_destination(stdout).unwrap();
            assert!(DiskCache::is_valid_cache_key(&result), "key: {result}");
        }
    }

    // Keep SliceIterator exercised here (used by argsIterator in production).
    #[test]
    fn slice_iterator_is_available() {
        let mut it = SliceIterator::new(&["a", "b"]);
        assert_eq!(it.next().as_deref(), Some("a"));
        assert_eq!(it.next().as_deref(), Some("b"));
        assert_eq!(it.next(), None);
    }
}
