// SPDX-License-Identifier: MIT
// Copyright (c) 2024 Mitchell Hashimoto, Ghostty contributors (MIT)
// Upstream: src/config/Config.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! `RepeatableCommand` from `src/config/Config.zig`.
//!
//! The action enum is a local mirror of the subset of
//! `src/input/Binding.zig` `Action` used by command palette entries; the full
//! action parser belongs to A7 (T-0108).

use super::formatter::{format_entry, EntryFormatter, FormatEntry};
use super::{args, ParseError, Result};

#[derive(Debug, Clone, PartialEq)]
pub enum CommandAction {
    Ignore,
    NewTab,
    Text(String),
    IncreaseFontSize(f64),
    SetFontSize(f64),
    Other(String),
}

impl CommandAction {
    fn parse(input: &str) -> Self {
        if let Some(rest) = input.strip_prefix("text:") {
            CommandAction::Text(rest.to_string())
        } else if let Some(rest) = input.strip_prefix("increase_font_size:") {
            CommandAction::IncreaseFontSize(rest.parse().unwrap_or(0.0))
        } else if let Some(rest) = input.strip_prefix("set_font_size:") {
            CommandAction::SetFontSize(rest.parse().unwrap_or(0.0))
        } else {
            match input {
                "ignore" => CommandAction::Ignore,
                "new_tab" => CommandAction::NewTab,
                other => CommandAction::Other(other.to_string()),
            }
        }
    }

    fn action_key(&self) -> &'static str {
        match self {
            CommandAction::Ignore => "ignore",
            CommandAction::NewTab => "new_tab",
            CommandAction::Text(_) => "text",
            CommandAction::IncreaseFontSize(_) => "increase_font_size",
            CommandAction::SetFontSize(_) => "set_font_size",
            CommandAction::Other(_) => "other",
        }
    }

    fn action_string(&self) -> String {
        match self {
            CommandAction::Text(v) => format!("text:{}", v),
            CommandAction::IncreaseFontSize(v) => format!("increase_font_size:{}", v),
            CommandAction::SetFontSize(v) => format!("set_font_size:{}", v),
            CommandAction::Ignore => "ignore".to_string(),
            CommandAction::NewTab => "new_tab".to_string(),
            CommandAction::Other(v) => v.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CommandEntry {
    pub title: String,
    pub description: String,
    pub action: CommandAction,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CommandC {
    pub title: String,
    pub description: String,
    pub action_key: String,
    pub action: String,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RepeatableCommand {
    pub value: Vec<CommandEntry>,
    pub value_c: Vec<CommandC>,
}

impl Default for CommandEntry {
    fn default() -> Self {
        Self {
            title: String::new(),
            description: String::new(),
            action: CommandAction::Ignore,
        }
    }
}

impl CommandEntry {
    fn cval(&self) -> CommandC {
        CommandC {
            title: self.title.clone(),
            description: self.description.clone(),
            action_key: self.action.action_key().to_string(),
            action: self.action.action_string(),
        }
    }
}

impl RepeatableCommand {
    /// Reset to the built-in default entries.
    pub fn init(&mut self, defaults: &[CommandEntry]) {
        self.value = defaults.to_vec();
        self.value_c = defaults.iter().map(|v| v.cval()).collect();
    }

    pub fn parse_cli(&mut self, input: Option<&str>, defaults: &[CommandEntry]) -> Result<()> {
        let input = input.unwrap_or("");
        if input.is_empty() {
            self.init(defaults);
            return Ok(());
        }
        if input == "clear" {
            self.value.clear();
            self.value_c.clear();
            return Ok(());
        }
        let fields = args::parse_comma_fields(input).map_err(|_| ParseError::InvalidValue)?;
        let mut entry = CommandEntry::default();
        for (key, value) in fields {
            match key.as_str() {
                "title" => entry.title = value,
                "description" => entry.description = value,
                "action" => entry.action = CommandAction::parse(&value),
                _ => return Err(ParseError::InvalidValue),
            }
        }
        let cval = entry.cval();
        self.value.push(entry);
        self.value_c.push(cval);
        Ok(())
    }

    pub fn cval(&self) -> &[CommandC] {
        &self.value_c
    }

    pub fn format_entry(&self, formatter: &mut EntryFormatter<'_>) {
        if self.value.is_empty() {
            format_entry(formatter.name, &(), formatter.writer);
            return;
        }
        for item in &self.value {
            let mut line = format!("title:\"{}\"", escape_zig_string(&item.title));
            if !item.description.is_empty() {
                line.push_str(&format!(",description:\"{}\"", escape_zig_string(&item.description)));
            }
            line.push_str(&format!(",action:\"{}\"", item.action.action_string()));
            format_entry(formatter.name, &line, formatter.writer);
        }
    }
}

fn escape_zig_string(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

impl FormatEntry for RepeatableCommand {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        RepeatableCommand::format_entry(self, f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "RepeatableCommand parseCLI"
    #[test]
    fn repeatable_command_parse_cli() {
        let mut list = RepeatableCommand::default();
        list.parse_cli(Some("title:Foo,action:ignore"), &[]).unwrap();
        list.parse_cli(Some("title:Bar,description:bobr,action:text:ale bydle"), &[]).unwrap();
        list.parse_cli(Some("title:Quux,description:boo,action:increase_font_size:2.5"), &[]).unwrap();
        list.parse_cli(Some("title:Baz,description:Raspberry Pie,action:set_font_size:3.14"), &[]).unwrap();
        assert_eq!(list.value.len(), 4);
        assert_eq!(list.value[0].action, CommandAction::Ignore);
        assert_eq!(list.value[0].title, "Foo");
        assert_eq!(list.value[1].action, CommandAction::Text("ale bydle".into()));
        assert_eq!(list.value[1].title, "Bar");
        assert_eq!(list.value[1].description, "bobr");
        assert_eq!(list.value[2].action, CommandAction::IncreaseFontSize(2.5));
        assert_eq!(list.value[3].action, CommandAction::SetFontSize(3.14));

        list.parse_cli(Some("clear"), &[]).unwrap();
        assert_eq!(list.value.len(), 0);
        let defaults = vec![CommandEntry::default()];
        list.parse_cli(Some(""), &defaults).unwrap();
        assert_eq!(list.value.len(), defaults.len());
    }

    // upstream test: "RepeatableCommand clone rebuilds the C mirror"
    #[test]
    fn repeatable_command_clone_rebuilds_c_mirror() {
        let mut list = RepeatableCommand::default();
        list.parse_cli(Some("title:Foo,description:bar,action:new_tab"), &[]).unwrap();
        let copy = list.clone();
        assert_eq!(list.value_c.len(), copy.value_c.len());
        assert_eq!(list.value_c[0].title, copy.value_c[0].title);
    }

    // upstream test: "RepeatableCommand formatConfig empty"
    #[test]
    fn repeatable_command_format_config_empty() {
        let mut buf = String::new();
        let list = RepeatableCommand::default();
        list.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = \n");
    }

    // upstream test: "RepeatableCommand formatConfig single item"
    #[test]
    fn repeatable_command_format_config_single_item() {
        let mut list = RepeatableCommand::default();
        list.parse_cli(Some("title:Bobr, action:text:Bober"), &[]).unwrap();
        let mut buf = String::new();
        list.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = title:\"Bobr\",action:\"text:Bober\"\n");
    }

    // upstream test: "RepeatableCommand formatConfig multiple items"
    #[test]
    fn repeatable_command_format_config_multiple_items() {
        let mut list = RepeatableCommand::default();
        list.parse_cli(Some("title:Bobr, action:text:kurwa"), &[]).unwrap();
        list.parse_cli(Some("title:Ja,   description: pierdole,  action:text:jakie bydle"), &[]).unwrap();
        let mut buf = String::new();
        list.format_entry(&mut EntryFormatter::new("a", &mut buf));
        assert_eq!(buf, "a = title:\"Bobr\",action:\"text:kurwa\"\na = title:\"Ja\",description:\"pierdole\",action:\"text:jakie bydle\"\n");
    }

    // upstream test: "RepeatableCommand parseCLI commas"
    #[test]
    fn repeatable_command_parse_cli_commas() {
        let mut list = RepeatableCommand::default();
        list.parse_cli(Some("title:\"Bo,br\",action:\"text:kur,wa\""), &[]).unwrap();
        assert_eq!(list.value.len(), 1);
        assert_eq!(list.value[0].title, "Bo,br");
        assert_eq!(list.value[0].description, "");
        assert_eq!(list.value[0].action, CommandAction::Text("kur,wa".into()));

        let mut list = RepeatableCommand::default();
        list.parse_cli(Some("title:\"Bo,br\",description:\"abc,def\",action:text:kurwa"), &[]).unwrap();
        assert_eq!(list.value.len(), 1);
        assert_eq!(list.value[0].title, "Bo,br");
        assert_eq!(list.value[0].description, "abc,def");
        assert_eq!(list.value[0].action, CommandAction::Text("kurwa".into()));
    }

    // upstream test: "RepeatableCommand cval"
    #[test]
    fn repeatable_command_cval() {
        let mut list = RepeatableCommand::default();
        list.parse_cli(Some("title:Foo,action:ignore"), &[]).unwrap();
        list.parse_cli(Some("title:Bar,description:bobr,action:text:ale bydle"), &[]).unwrap();
        let cv = list.cval();
        assert_eq!(cv.len(), 2);
        assert_eq!(cv[0].title, "Foo");
        assert_eq!(cv[0].action_key, "ignore");
        assert_eq!(cv[0].action, "ignore");
        assert_eq!(cv[1].title, "Bar");
        assert_eq!(cv[1].description, "bobr");
        assert_eq!(cv[1].action_key, "text");
        assert_eq!(cv[1].action, "text:ale bydle");
    }

    // upstream test: "RepeatableCommand cval cleared"
    #[test]
    fn repeatable_command_cval_cleared() {
        let mut list = RepeatableCommand::default();
        list.parse_cli(Some("title:Foo,action:ignore"), &[]).unwrap();
        assert_eq!(list.cval().len(), 1);
        list.parse_cli(Some("clear"), &[]).unwrap();
        assert_eq!(list.cval().len(), 0);
    }
}
