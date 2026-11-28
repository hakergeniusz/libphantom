// SPDX-License-Identifier: MIT
// Copyright (c) 2024 Mitchell Hashimoto, Ghostty contributors (MIT)
// Upstream: src/config/RepeatableStringMap.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Repeatable key/value string map (mirrors `src/config/RepeatableStringMap.zig`).

use super::formatter::{EntryFormatter, FormatEntry};
use super::{ParseError, Result};

/// An insertion-ordered key/value map. Empty values remove a key.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RepeatableStringMap {
    entries: Vec<(String, String)>,
}

impl RepeatableStringMap {
    pub fn parse_cli(&mut self, input: Option<&str>) -> Result<()> {
        let value = input.ok_or(ParseError::ValueRequired)?;
        if value.is_empty() {
            self.entries.clear();
            return Ok(());
        }

        let index = value.find('=').ok_or(ParseError::ValueRequired)?;
        let key = value[..index].trim_matches(is_ascii_whitespace);
        let val = value[index + 1..].trim_matches(is_ascii_whitespace);

        if let Some(i) = self.entries.iter().position(|(k, _)| k == key) {
            if val.is_empty() {
                self.entries.remove(i);
            } else {
                self.entries[i].1 = val.to_string();
            }
            return Ok(());
        }

        if val.is_empty() {
            return Ok(());
        }
        self.entries.push((key.to_string(), val.to_string()));
        Ok(())
    }

    pub fn count(&self) -> usize {
        self.entries.len()
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    pub fn format_entry(&self, formatter: &mut EntryFormatter<'_>) {
        if self.entries.is_empty() {
            formatter.writer.push_str(&format!("{} = \n", formatter.name));
            return;
        }
        for (key, value) in &self.entries {
            formatter
                .writer
                .push_str(&format!("{} = {}={}\n", formatter.name, key, value));
        }
    }
}

fn is_ascii_whitespace(c: char) -> bool {
    c.is_ascii_whitespace()
}

impl FormatEntry for RepeatableStringMap {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        RepeatableStringMap::format_entry(self, f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "RepeatableStringMap: parseCLI"
    #[test]
    fn repeatable_string_map_parse_cli() {
        let mut map = RepeatableStringMap::default();
        assert!(matches!(map.parse_cli(Some("A")), Err(ParseError::ValueRequired)));
        map.parse_cli(Some("A=B")).unwrap();
        map.parse_cli(Some("B=C")).unwrap();
        assert_eq!(map.count(), 2);
        map.parse_cli(Some("")).unwrap();
        assert_eq!(map.count(), 0);
        map.parse_cli(Some("A=B")).unwrap();
        assert_eq!(map.count(), 1);
        map.parse_cli(Some("A=C")).unwrap();
        assert_eq!(map.count(), 1);
        assert_eq!(map.get("A"), Some("C"));
    }

    // upstream test: "RepeatableStringMap: formatConfig empty"
    #[test]
    fn repeatable_string_map_format_config_empty() {
        let mut buf = String::new();
        let map = RepeatableStringMap::default();
        map.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = \n");
    }

    // upstream test: "RepeatableStringMap: formatConfig single item"
    #[test]
    fn repeatable_string_map_format_config_single_item() {
        let mut map = RepeatableStringMap::default();
        map.parse_cli(Some("A=B")).unwrap();
        let mut buf = String::new();
        map.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = A=B\n");

        let mut map = RepeatableStringMap::default();
        map.parse_cli(Some(" A = B ")).unwrap();
        let mut buf = String::new();
        map.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = A=B\n");
    }

    // upstream test: "RepeatableStringMap: formatConfig multiple items"
    #[test]
    fn repeatable_string_map_format_config_multiple_items() {
        let mut map = RepeatableStringMap::default();
        map.parse_cli(Some("A=B")).unwrap();
        map.parse_cli(Some("B = C")).unwrap();
        let mut buf = String::new();
        map.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = A=B\na = B=C\n");
    }

    // upstream test: "RepeatableStringMap: formatConfig long value"
    #[test]
    fn repeatable_string_map_format_config_long_value() {
        let value = "x".repeat(300);
        let input = format!("EXAMPLE={}", value);
        let mut map = RepeatableStringMap::default();
        map.parse_cli(Some(&input)).unwrap();
        let mut buf = String::new();
        map.format_entry(&mut EntryFormatter::new("env", &mut buf));
        assert_eq!(buf, format!("env = {}\n", input));
    }
}
