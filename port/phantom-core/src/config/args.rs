// SPDX-License-Identifier: MIT
// Copyright (c) 2024 Mitchell Hashimoto, Ghostty contributors (MIT)
// Upstream: src/cli/args.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Config file grammar helpers (port of the parts of `src/cli/args.zig`
//! used by `src/config`). A6 owns the grammar; A12 owns the CLI frontend.

use super::{ParseError, Result};

/// Whitespace trimmed around keys and values.
pub const whitespace: &str = " \t";

/// Parse a boolean value: `1/t/T/true` and `0/f/F/false`.
pub fn parse_bool(v: &str) -> Result<bool> {
    match v {
        "1" | "t" | "T" | "true" => Ok(true),
        "0" | "f" | "F" | "false" => Ok(false),
        _ => Err(ParseError::InvalidValue),
    }
}

/// Iterator over the lines of a config file, yielding `--key=value` entries
/// compatible with the config parser (mirrors `cli.args.LineIterator`).
pub struct LineIterator {
    entries: Vec<(String, usize)>,
    /// File path used for diagnostics (upstream `LineIterator.filepath`).
    filepath: String,
    index: usize,
}

impl LineIterator {
    pub fn new(contents: &str, filepath: &str) -> Self {
        let mut entries = Vec::new();
        for (i, raw) in contents.lines().enumerate() {
            let line = raw.trim_matches(|c: char| c.is_whitespace() || c == '\r');
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let entry = if let Some(idx) = line.find('=') {
                let key = line[..idx].trim();
                let mut value = line[idx + 1..].trim();
                if value.len() >= 2 && value.starts_with('"') && value.ends_with('"') {
                    value = &value[1..value.len() - 1];
                }
                format!("--{}={}", key, value)
            } else {
                format!("--{}", line)
            };
            entries.push((entry, i + 1));
        }
        Self { entries, filepath: filepath.to_string(), index: 0 }
    }

    pub fn next(&mut self) -> Option<String> {
        self.next_with_line().map(|(entry, _)| entry)
    }

    /// Return the next entry with its 1-indexed line number, mirroring the
    /// line counter that upstream `LineIterator` exposes via `location`.
    pub fn next_with_line(&mut self) -> Option<(String, usize)> {
        let result = self
            .entries
            .get(self.index)
            .map(|(entry, line)| (entry.clone(), *line));
        self.index += 1;
        result
    }

    /// Location of the last entry returned by `next`/`next_with_line`.
    pub fn location(&self) -> Option<(String, usize)> {
        self.entries
            .get(self.index.saturating_sub(1))
            .map(|(_, line)| (self.filepath.clone(), *line))
    }
}

/// Split a `key:value,key:value` struct value on commas outside quotes,
/// mirroring `cli.args.parseAutoStruct` + `CommaSplitter`.
pub fn parse_comma_fields(input: &str) -> Result<Vec<(String, String)>> {
    let mut fields = Vec::new();
    let mut pieces: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for ch in input.chars() {
        if escaped {
            current.push('\\');
            current.push(ch);
            escaped = false;
            continue;
        }
        match ch {
            '\\' => escaped = true,
            '"' | '\'' => {
                if quote == Some(ch) {
                    current.push(ch);
                    quote = None;
                } else if quote.is_none() {
                    current.push(ch);
                    quote = Some(ch);
                } else {
                    current.push(ch);
                }
            }
            ',' if quote.is_none() => {
                pieces.push(std::mem::take(&mut current));
            }
            _ => current.push(ch),
        }
    }
    if escaped {
        current.push('\\');
    }
    pieces.push(current);

    for piece in pieces {
        if piece.is_empty() {
            return Err(ParseError::InvalidValue);
        }
        let idx = piece.find(':').ok_or(ParseError::InvalidValue)?;
        let key = piece[..idx].trim();
        let raw_value = piece[idx + 1..].trim();
        let decoded: String;
        let value: &str = if raw_value.len() >= 2
            && raw_value.starts_with('"')
            && raw_value.ends_with('"')
        {
            let bytes = super::string::parse(&raw_value.as_bytes()[1..raw_value.len() - 1])
                .map_err(|_| ParseError::InvalidValue)?;
            decoded = String::from_utf8(bytes).map_err(|_| ParseError::InvalidValue)?;
            &decoded
        } else {
            raw_value
        };
        fields.push((key.to_string(), value.to_string()));
    }
    Ok(fields)
}

/// Diagnostics messages from `cli.args.formatValueRequired` /
/// `formatInvalidValue` / `formatValues`.
pub fn format_value_required(valid_values: &[&str]) -> String {
    let mut out = String::from("value required");
    if !valid_values.is_empty() {
        out.push_str(", valid values are: ");
        out.push_str(&valid_values.join(", "));
    }
    out
}

pub fn format_invalid_value(value: Option<&str>, valid_values: &[&str]) -> String {
    let mut out = match value {
        Some(v) => format!("invalid value \"{}\"", v),
        None => "invalid value \"null\"".to_string(),
    };
    if !valid_values.is_empty() {
        out.push_str(", valid values are: ");
        out.push_str(&valid_values.join(", "));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entries(contents: &str) -> Vec<String> {
        let mut iter = LineIterator::new(contents, "");
        std::iter::from_fn(|| iter.next()).collect()
    }

    // upstream test: "LineIterator" (cli/args.zig:1536)
    #[test]
    fn line_iterator() {
        let text = "A\nB=42\nC\n\n# A comment\nD\n\n  # An indented comment\n  E\n\n# A quoted string with whitespace\nF=  \"value \"";
        assert_eq!(
            entries(text),
            ["--A", "--B=42", "--C", "--D", "--E", "--F=value "]
        );
    }

    // upstream test: "LineIterator end in newline"
    #[test]
    fn line_iterator_end_in_newline() {
        assert_eq!(entries("A\n\n"), ["--A"]);
    }

    // upstream test: "LineIterator spaces around '='"
    #[test]
    fn line_iterator_spaces_around_equals() {
        assert_eq!(entries("A = B\n\n"), ["--A=B"]);
    }

    // upstream test: "LineIterator no value"
    #[test]
    fn line_iterator_no_value() {
        assert_eq!(entries("A = \n\n"), ["--A="]);
    }

    // upstream test: "LineIterator with CRLF line endings"
    #[test]
    fn line_iterator_with_crlf_line_endings() {
        assert_eq!(entries("A\r\nB = C\r\n"), ["--A", "--B=C"]);
    }

    // Local parity check: the iterator carries the filepath for diagnostics.
    #[test]
    fn line_iterator_location_has_filepath() {
        let mut iter = LineIterator::new("A\nB\n", "test");
        assert_eq!(iter.next().as_deref(), Some("--A"));
        assert_eq!(iter.location(), Some(("test".to_string(), 1)));
        assert_eq!(iter.next().as_deref(), Some("--B"));
        assert_eq!(iter.location(), Some(("test".to_string(), 2)));
    }
}
