// SPDX-License-Identifier: MIT
// Copyright (c) 2024 Mitchell Hashimoto, Ghostty contributors (MIT)
// Upstream: src/config/path.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Config path values (mirrors `src/config/path.zig`).

use super::formatter::{EntryFormatter, FormatEntry};
use super::{ParseError, Result};

/// A path value. A leading `?` marks the path optional.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Path {
    Optional(String),
    Required(String),
}

impl Path {
    pub fn len(&self) -> usize {
        match self {
            Path::Optional(v) | Path::Required(v) => v.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Parse the input. A leading `?` means the path is optional; a quoted
    /// value has its surrounding quotes stripped.
    pub fn parse(input: Option<&str>) -> Result<Option<Path>> {
        let mut value = input.ok_or(ParseError::ValueRequired)?;
        if value.is_empty() {
            return Ok(None);
        }

        let optional = if let Some(rest) = value.strip_prefix('?') {
            value = rest;
            true
        } else {
            false
        };

        if value.len() >= 2 && value.starts_with('"') && value.ends_with('"') {
            value = &value[1..value.len() - 1];
        }

        if optional {
            Ok(Some(Path::Optional(value.to_string())))
        } else {
            Ok(Some(Path::Required(value.to_string())))
        }
    }

    pub fn parse_cli(&mut self, input: Option<&str>) -> Result<()> {
        let item = Path::parse(input)?.ok_or(ParseError::ValueRequired)?;
        if item.is_empty() {
            return Ok(());
        }
        *self = item;
        Ok(())
    }

    pub fn format_entry(&self, formatter: &mut EntryFormatter<'_>) {
        let value = match self {
            Path::Optional(path) => format!("?{}", path),
            Path::Required(path) => path.clone(),
        };
        formatter.writer.push_str(&format!("{} = {}\n", formatter.name, value));
    }

    /// Expand `~/` against `$HOME`, otherwise resolve against `base`.
    pub fn expand(&mut self, base: &str) {
        let path = match self {
            Path::Optional(p) | Path::Required(p) => p,
        };
        if path.is_empty() || path.starts_with('/') {
            return;
        }
        let expanded = if let Some(rest) = path.strip_prefix("~/") {
            match std::env::var("HOME") {
                Ok(home) => format!("{}/{}", home.trim_end_matches('/'), rest),
                Err(_) => return,
            }
        } else {
            format!("{}/{}", base.trim_end_matches('/'), path)
        };
        match self {
            Path::Optional(p) | Path::Required(p) => *p = expanded,
        }
    }
}

impl FormatEntry for Path {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        Path::format_entry(self, f);
    }
}

/// Repeatable path list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RepeatablePath {
    pub value: Vec<Path>,
}

impl RepeatablePath {
    pub fn parse_cli(&mut self, input: Option<&str>) -> Result<()> {
        let Some(item) = Path::parse(input)? else {
            self.value.clear();
            return Ok(());
        };
        if item.is_empty() {
            return Ok(());
        }
        self.value.push(item);
        Ok(())
    }

    pub fn format_entry(&self, formatter: &mut EntryFormatter<'_>) {
        if self.value.is_empty() {
            formatter.writer.push_str(&format!("{} = \n", formatter.name));
            return;
        }
        for item in &self.value {
            let mut f = EntryFormatter::new(formatter.name, formatter.writer);
            item.format_entry(&mut f);
        }
    }

    pub fn expand(&mut self, base: &str) {
        for path in &mut self.value {
            path.expand(base);
        }
    }
}

impl FormatEntry for RepeatablePath {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        RepeatablePath::format_entry(self, f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "parse"
    #[test]
    fn path_parse() {
        let item = Path::parse(Some("config.1")).unwrap().unwrap();
        assert_eq!(item, Path::Required("config.1".into()));
        let item = Path::parse(Some("?config.2")).unwrap().unwrap();
        assert_eq!(item, Path::Optional("config.2".into()));
        let item = Path::parse(Some("\"?config.3\"")).unwrap().unwrap();
        assert_eq!(item, Path::Required("?config.3".into()));
        let item = Path::parse(Some("?\"config.4\"")).unwrap().unwrap();
        assert_eq!(item, Path::Optional("config.4".into()));
        let item = Path::parse(Some("?")).unwrap().unwrap();
        assert_eq!(item, Path::Optional("".into()));
        let item = Path::parse(Some("\"\"")).unwrap().unwrap();
        assert_eq!(item, Path::Required("".into()));
        let item = Path::parse(Some("?\"\"")).unwrap().unwrap();
        assert_eq!(item, Path::Optional("".into()));
    }

    // upstream test: "parseCLI"
    #[test]
    fn path_parse_cli() {
        let mut item = Path::Required(String::new());
        item.parse_cli(Some("config.1")).unwrap();
        assert_eq!(item, Path::Required("config.1".into()));
        item.parse_cli(Some("?config.2")).unwrap();
        assert_eq!(item, Path::Optional("config.2".into()));
        item.parse_cli(Some("\"?config.3\"")).unwrap();
        assert_eq!(item, Path::Required("?config.3".into()));
        item.parse_cli(Some("?")).unwrap();
        assert_eq!(item, Path::Required("?config.3".into()));
        item.parse_cli(Some("\"\"")).unwrap();
        assert_eq!(item, Path::Required("?config.3".into()));
        item.parse_cli(Some("?\"\"")).unwrap();
        assert_eq!(item, Path::Required("?config.3".into()));
    }

    // upstream test: "formatConfig single item"
    #[test]
    fn path_format_config_single_item() {
        let mut item = Path::Required(String::new());
        item.parse_cli(Some("A")).unwrap();
        let mut buf = String::new();
        item.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = A\n");
    }

    // upstream test: "formatConfig multiple items"
    #[test]
    fn path_format_config_multiple_items() {
        let mut item = Path::Required(String::new());
        item.parse_cli(Some("A")).unwrap();
        item.parse_cli(Some("?B")).unwrap();
        let mut buf = String::new();
        item.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = ?B\n");
    }

    // upstream test: "parseCLI" (RepeatablePath)
    #[test]
    fn repeatable_path_parse_cli() {
        let mut list = RepeatablePath::default();
        list.parse_cli(Some("config.1")).unwrap();
        list.parse_cli(Some("?config.2")).unwrap();
        list.parse_cli(Some("\"?config.3\"")).unwrap();
        assert_eq!(list.value.len(), 3);
        list.parse_cli(Some("?")).unwrap();
        list.parse_cli(Some("\"\"")).unwrap();
        assert_eq!(list.value.len(), 3);
        assert_eq!(list.value[0], Path::Required("config.1".into()));
        assert_eq!(list.value[1], Path::Optional("config.2".into()));
        assert_eq!(list.value[2], Path::Required("?config.3".into()));
        list.parse_cli(Some("")).unwrap();
        assert_eq!(list.value.len(), 0);
    }

    // upstream test: "formatConfig empty"
    #[test]
    fn repeatable_path_format_config_empty() {
        let list = RepeatablePath::default();
        let mut buf = String::new();
        list.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = \n");
    }

    // upstream test: "formatConfig single item"
    #[test]
    fn repeatable_path_format_config_single_item() {
        let mut list = RepeatablePath::default();
        list.parse_cli(Some("A")).unwrap();
        let mut buf = String::new();
        list.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = A\n");
    }

    // upstream test: "formatConfig multiple items"
    #[test]
    fn repeatable_path_format_config_multiple_items() {
        let mut list = RepeatablePath::default();
        list.parse_cli(Some("A")).unwrap();
        list.parse_cli(Some("?B")).unwrap();
        let mut buf = String::new();
        list.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = A\na = ?B\n");
    }
}
