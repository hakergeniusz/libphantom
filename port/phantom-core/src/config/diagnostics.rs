// SPDX-License-Identifier: MIT
// Copyright (c) 2024 Mitchell Hashimoto, Ghostty contributors (MIT)
// Upstream: src/cli/diagnostics.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Config parse diagnostics and their rendering (mirrors `src/cli/diagnostics.zig`).

/// The possible locations for a diagnostic message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Location {
    None,
    Cli(usize),
    File { path: String, line: usize },
}

impl Default for Location {
    fn default() -> Self {
        Location::None
    }
}

/// A diagnostic message from parsing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub location: Location,
    pub key: String,
    pub message: String,
}

impl Default for Diagnostic {
    fn default() -> Self {
        Self {
            location: Location::None,
            key: String::new(),
            message: String::new(),
        }
    }
}

impl Diagnostic {
    /// Write the full user-friendly diagnostic message, mirroring
    /// `Diagnostic.format` in upstream `src/cli/diagnostics.zig`.
    pub fn format(&self) -> String {
        let mut out = String::new();
        match &self.location {
            Location::None => {}
            Location::Cli(index) => out.push_str(&format!("cli:{}:", index)),
            Location::File { path, line } => out.push_str(&format!("{}:{}:", path, line)),
        }
        if !self.key.is_empty() {
            out.push_str(&format!("{}: ", self.key));
        } else if self.location != Location::None {
            out.push(' ');
        }
        out.push_str(&self.message);
        out
    }
}

/// A list of diagnostics, with precomputed rendered messages for the C API.
#[derive(Debug, Clone, Default)]
pub struct DiagnosticList {
    pub list: Vec<Diagnostic>,
    pub precompute: Vec<String>,
}

impl DiagnosticList {
    pub fn append(&mut self, diag: Diagnostic) {
        self.precompute.push(diag.format());
        self.list.push(diag);
    }

    pub fn empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn items(&self) -> &[Diagnostic] {
        &self.list
    }

    pub fn contains_location(&self, location: &Location) -> bool {
        self.list.iter().any(|diag| &diag.location == location)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagnostic_format_file_location() {
        let diag = Diagnostic {
            location: Location::File {
                path: "/tmp/config".into(),
                line: 7,
            },
            key: "font-size".into(),
            message: "invalid value \"a\"".into(),
        };
        assert_eq!(diag.format(), "/tmp/config:7:font-size: invalid value \"a\"");
    }

    #[test]
    fn diagnostic_format_cli_location() {
        let diag = Diagnostic {
            location: Location::Cli(3),
            key: String::new(),
            message: "unknown field".into(),
        };
        assert_eq!(diag.format(), "cli:3: unknown field");
    }
}
