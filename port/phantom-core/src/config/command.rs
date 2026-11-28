// SPDX-License-Identifier: MIT
// Copyright (c) 2024 Mitchell Hashimoto, Ghostty contributors (MIT)
// Upstream: src/config/command.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Commands (mirrors `src/config/command.zig`).

use super::formatter::{format_entry, EntryFormatter, FormatEntry};
use super::{ParseError, Result};

/// A command to execute (argv0 and args).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Already structured, ready to be passed directly to `exec`.
    Direct(Vec<String>),
    /// A single string expected to be shell-expanded downstream.
    Shell(String),
}

impl Default for Command {
    fn default() -> Self {
        Command::Shell(String::new())
    }
}

impl Command {
    pub fn parse_cli(input: Option<&str>) -> Result<Self> {
        let input = input.ok_or(ParseError::ValueRequired)?;
        let trimmed = input.trim_matches(' ');
        if trimmed.is_empty() {
            return Err(ParseError::ValueRequired);
        }

        let (tag, str_value) = if let Some(idx) = trimmed.find(':') {
            let prefix = &trimmed[..idx];
            if prefix == "direct" {
                (0, &trimmed[idx + 1..])
            } else if prefix == "shell" {
                (1, &trimmed[idx + 1..])
            } else {
                (1, trimmed)
            }
        } else {
            (1, trimmed)
        };

        if str_value.is_empty() {
            return Err(ParseError::ValueRequired);
        }

        if tag == 1 {
            Ok(Command::Shell(str_value.trim_matches(' ').to_string()))
        } else {
            let args: Vec<String> = str_value
                .split(' ')
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
                .collect();
            Ok(Command::Direct(args))
        }
    }

    /// A single human-readable string; not guaranteed to be a valid command.
    pub fn string(&self) -> String {
        match self {
            Command::Shell(v) => v.clone(),
            Command::Direct(v) => v.join(" "),
        }
    }

    /// Best-effort argument iterator over the command.
    pub fn arg_iterator(&self) -> Vec<String> {
        match self {
            Command::Direct(v) => v.clone(),
            Command::Shell(v) => shell_split(v),
        }
    }

    pub fn format_entry(&self, formatter: &mut EntryFormatter<'_>) {
        match self {
            Command::Shell(v) => format_entry(formatter.name, v, formatter.writer),
            Command::Direct(v) => {
                let joined = format!("direct:{}", v.join(" "));
                format_entry(formatter.name, &joined, formatter.writer);
            }
        }
    }
}

impl FormatEntry for Command {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        Command::format_entry(self, f);
    }
}

/// A minimal shell-style splitter matching Zig's ArgIteratorGeneral for the
/// common cases exercised by the upstream tests.
fn shell_split(input: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for ch in input.chars() {
        if escaped {
            current.push(ch);
            escaped = false;
            continue;
        }
        match ch {
            '\\' if quote != Some('\'') => escaped = true,
            '\'' | '"' => {
                if quote == Some(ch) {
                    quote = None;
                } else if quote.is_none() {
                    quote = Some(ch);
                } else {
                    current.push(ch);
                }
            }
            c if c.is_whitespace() && quote.is_none() => {
                if !current.is_empty() {
                    result.push(std::mem::take(&mut current));
                }
            }
            c => current.push(c),
        }
    }
    if !current.is_empty() {
        result.push(current);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "Command: parseCLI errors"
    #[test]
    fn command_parse_cli_errors() {
        assert!(matches!(Command::parse_cli(None), Err(ParseError::ValueRequired)));
        assert!(matches!(Command::parse_cli(Some("")), Err(ParseError::ValueRequired)));
        assert!(matches!(Command::parse_cli(Some(" ")), Err(ParseError::ValueRequired)));
        assert!(matches!(Command::parse_cli(Some("direct:")), Err(ParseError::ValueRequired)));
        assert!(matches!(Command::parse_cli(Some("shell:")), Err(ParseError::ValueRequired)));
    }

    // upstream test: "Command: parseCLI shell expanded"
    #[test]
    fn command_parse_cli_shell_expanded() {
        let v = Command::parse_cli(Some("echo hello")).unwrap();
        assert_eq!(v, Command::Shell("echo hello".into()));
        let v = Command::parse_cli(Some(" echo hello ")).unwrap();
        assert_eq!(v, Command::Shell("echo hello".into()));
    }

    // upstream test: "Command: parseCLI direct"
    #[test]
    fn command_parse_cli_direct() {
        let v = Command::parse_cli(Some("direct:echo hello")).unwrap();
        assert_eq!(v, Command::Direct(vec!["echo".into(), "hello".into()]));
        let v = Command::parse_cli(Some(" direct:  echo hello")).unwrap();
        assert_eq!(v, Command::Direct(vec!["echo".into(), "hello".into()]));
        let v = Command::parse_cli(Some("direct:echo   hello")).unwrap();
        assert_eq!(v, Command::Direct(vec!["echo".into(), "hello".into()]));
    }

    // upstream test: "Command: argIterator shell"
    #[test]
    fn command_arg_iterator_shell() {
        let v = Command::Shell("echo hello world".into());
        assert_eq!(v.arg_iterator(), vec!["echo", "hello", "world"]);
    }

    // upstream test: "Command: argIterator direct"
    #[test]
    fn command_arg_iterator_direct() {
        let v = Command::Direct(vec!["echo".into(), "hello world".into()]);
        assert_eq!(v.arg_iterator(), vec!["echo", "hello world"]);
    }

    // upstream test: "Command: string shell"
    #[test]
    fn command_string_shell() {
        let v = Command::Shell("echo hello world".into());
        assert_eq!(v.string(), "echo hello world");
    }

    // upstream test: "Command: string direct"
    #[test]
    fn command_string_direct() {
        let v = Command::Direct(vec!["echo".into(), "hello world".into()]);
        assert_eq!(v.string(), "echo hello world");
    }

    // upstream test: "Command: formatConfig shell"
    #[test]
    fn command_format_config_shell() {
        let mut buf = String::new();
        let v = Command::parse_cli(Some("echo hello")).unwrap();
        v.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = echo hello\n");
    }

    // upstream test: "Command: formatConfig direct"
    #[test]
    fn command_format_config_direct() {
        let mut buf = String::new();
        let v = Command::parse_cli(Some("direct: echo hello")).unwrap();
        v.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = direct:echo hello\n");
    }

    // upstream test: anonymous `test { _ = Command; }`
    #[test]
    fn command_api_surface() {
        let _ = Command::Shell(String::new());
        let _ = Command::Direct(Vec::new());
    }
}
