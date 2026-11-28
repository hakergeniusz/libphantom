// SPDX-License-Identifier: MIT
// Copyright (c) 2024 Mitchell Hashimoto, Ghostty contributors (MIT)
// Upstream: src/config/io.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Readable IO values (mirrors `src/config/io.zig`).

use super::formatter::{EntryFormatter, FormatEntry};
use super::string;
use super::{ParseError, Result};

/// A readable IO source: either raw data or a path to be read later.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadableIO {
    Raw(String),
    Path(String),
}

impl ReadableIO {
    pub fn parse_cli(input: Option<&str>) -> Result<Self> {
        let input = input.ok_or(ParseError::ValueRequired)?;
        if input.is_empty() {
            return Err(ParseError::ValueRequired);
        }

        // Validate that the value is a parseable string literal. We store the
        // original value so formatting can recreate it.
        let buf = input.as_bytes();
        let _ = string::parse(buf).map_err(|_| ParseError::InvalidValue)?;

        if let Some(rest) = input.strip_prefix("raw:") {
            Ok(ReadableIO::Raw(rest.to_string()))
        } else if let Some(rest) = input.strip_prefix("path:") {
            Ok(ReadableIO::Path(rest.to_string()))
        } else {
            // Invalid tagged unions are interpreted as raw values.
            Ok(ReadableIO::Raw(input.to_string()))
        }
    }

    pub fn clone_parsed(&self) -> Self {
        match self {
            ReadableIO::Raw(v) | ReadableIO::Path(v) => {
                let parsed = string::parse(v.as_bytes()).unwrap_or_else(|_| v.as_bytes().to_vec());
                let value = String::from_utf8_lossy(&parsed).into_owned();
                match self {
                    ReadableIO::Raw(_) => ReadableIO::Raw(value),
                    ReadableIO::Path(_) => ReadableIO::Path(value),
                }
            }
        }
    }

    pub fn format_entry(&self, formatter: &mut EntryFormatter<'_>) {
        let (tag, value) = match self {
            ReadableIO::Raw(v) => ("raw", v),
            ReadableIO::Path(v) => ("path", v),
        };
        formatter
            .writer
            .push_str(&format!("{} = {}:{}\n", formatter.name, tag, value));
    }
}

impl FormatEntry for ReadableIO {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        ReadableIO::format_entry(self, f);
    }
}

/// A repeatable list of `ReadableIO` values.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RepeatableReadableIO {
    pub list: Vec<ReadableIO>,
}

impl RepeatableReadableIO {
    pub fn parse_cli(&mut self, input: Option<&str>) -> Result<()> {
        let value = input.ok_or(ParseError::ValueRequired)?;
        if value.is_empty() {
            self.list.clear();
            return Ok(());
        }
        self.list.push(ReadableIO::parse_cli(Some(value))?);
        Ok(())
    }

    pub fn format_entry(&self, formatter: &mut EntryFormatter<'_>) {
        if self.list.is_empty() {
            formatter.writer.push_str(&format!("{} = \n", formatter.name));
            return;
        }
        for value in &self.list {
            let mut entry_formatter = EntryFormatter::new(formatter.name, formatter.writer);
            value.format_entry(&mut entry_formatter);
        }
    }
}

impl FormatEntry for RepeatableReadableIO {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        RepeatableReadableIO::format_entry(self, f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "parseCLI" (ReadableIO)
    #[test]
    fn readable_io_parse_cli() {
        assert_eq!(ReadableIO::parse_cli(Some("foo")).unwrap(), ReadableIO::Raw("foo".into()));
        assert_eq!(ReadableIO::parse_cli(Some("raw:foo")).unwrap(), ReadableIO::Raw("foo".into()));
        assert_eq!(ReadableIO::parse_cli(Some("path:foo")).unwrap(), ReadableIO::Path("foo".into()));
    }

    // upstream test: "formatEntry" (ReadableIO)
    #[test]
    fn readable_io_format_entry() {
        let mut buf = String::new();
        let v = ReadableIO::parse_cli(Some("raw:foo")).unwrap();
        v.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = raw:foo\n");
    }

    // upstream test: "parseCLI" (RepeatableReadableIO)
    #[test]
    fn repeatable_readable_io_parse_cli() {
        let mut list = RepeatableReadableIO::default();
        list.parse_cli(Some("raw:A")).unwrap();
        list.parse_cli(Some("path:B")).unwrap();
        assert_eq!(list.list.len(), 2);
        list.parse_cli(Some("")).unwrap();
        assert_eq!(list.list.len(), 0);
    }

    // upstream test: anonymous `test { _ = ReadableIO; _ = RepeatableReadableIO; }`
    #[test]
    fn readable_io_api_surface() {
        let _ = ReadableIO::Raw(String::new());
        let _ = RepeatableReadableIO::default();
    }
}
