// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/cli/ssh-cache/Entry.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28

//! A single entry within our SSH entry cache. Stores which hosts we've sent
//! our terminfo to. Ported 1:1 from upstream `src/cli/ssh-cache/Entry.zig`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub hostname: String,
    pub timestamp: i64,
    pub terminfo_version: String,
}

impl Entry {
    /// Parse `hostname|timestamp|terminfo_version`. The version defaults to
    /// `xterm-ghostty` when omitted. Mirrors upstream `Entry.parse`.
    pub fn parse(line: &str) -> Option<Self> {
        let trimmed = line.trim_matches(|c: char| {
            c == ' ' || c == '\t' || c == '\r' || c == '\n'
        });
        if trimmed.is_empty() {
            return None;
        }

        let mut parts = trimmed.split('|');
        let hostname = parts.next()?;
        let timestamp_str = parts.next()?;
        let terminfo_version = parts.next().unwrap_or("xterm-ghostty");
        let timestamp = timestamp_str.parse::<i64>().ok()?;

        Some(Self {
            hostname: hostname.to_owned(),
            timestamp,
            terminfo_version: terminfo_version.to_owned(),
        })
    }

    /// Mirrors upstream `Entry.format`: `host|timestamp|version\n`.
    pub fn format(&self) -> String {
        format!(
            "{}|{}|{}\n",
            self.hostname, self.timestamp, self.terminfo_version
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "cache entry parsing valid formats"
    #[test]
    fn cache_entry_parsing_valid_formats() {
        let entry = Entry::parse("example.com|1640995200|xterm-ghostty").unwrap();
        assert_eq!(entry.hostname, "example.com");
        assert_eq!(entry.timestamp, 1640995200);
        assert_eq!(entry.terminfo_version, "xterm-ghostty");

        let no_version = Entry::parse("test.com|1640995200").unwrap();
        assert_eq!(no_version.terminfo_version, "xterm-ghostty");

        let complex = Entry::parse("user@server.example.com|1640995200|xterm-ghostty").unwrap();
        assert_eq!(complex.hostname, "user@server.example.com");
    }

    // upstream test: "cache entry parsing invalid formats"
    #[test]
    fn cache_entry_parsing_invalid_formats() {
        assert!(Entry::parse("").is_none());
        assert!(Entry::parse("v1").is_none());
        assert!(Entry::parse("example.com").is_none());
        assert!(Entry::parse("example.com|invalid").is_none());
        assert!(Entry::parse("example.com|1640995200|").is_some());
    }

    // upstream test: "cache entry parsing malformed data resilience"
    #[test]
    fn cache_entry_parsing_malformed_data_resilience() {
        assert!(Entry::parse("host|123|term|extra").is_some());
        assert!(Entry::parse("  host|123|term  ").is_some());
        assert!(Entry::parse("\n").is_none());
        assert!(Entry::parse("   \t  \n").is_none());
        assert!(Entry::parse(
            "host|999999999999999999999999999999999999999999999999|xterm-ghostty"
        )
        .is_none());
    }
}
