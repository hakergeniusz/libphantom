// SPDX-License-Identifier: MIT
// Copyright (c) 2024 Mitchell Hashimoto, Ghostty contributors (MIT)
// Upstream: src/config/Config.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/config/CApi.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! T-0195: faithful translation of Config.zig's Keybinds (parseCLI, tables,
//! clone/equal/formatEntry and the Linux default table). Additive module;
//! Config's public keybinds seam is not changed.

use crate::input::binding::{
    Action, AdjustSelection, CopyToClipboard, Error, Flags, SplitDirection,
    SplitFocusDirection, SplitResizeDirection, Trigger, TriggerKey, WriteScreen,
    WriteScreenAction, WriteScreenFormat,
};
use crate::input::binding_set::{Set, Value};
use crate::input::key::Key;
use crate::input::key_mods::Mods;

#[derive(Debug, Clone, PartialEq)]
enum ChainTarget {
    Root,
    Table(String),
}

/// Upstream `Config.Keybinds`. Tables are an insertion-ordered Vec, matching
/// `std.StringArrayHashMapUnmanaged`; Rust owns the strings (D11).
#[derive(Debug, Clone)]
pub struct Keybinds {
    pub set: Set,
    pub tables: Vec<(String, Set)>,
    chain_target: ChainTarget,
}

impl Default for Keybinds {
    fn default() -> Self {
        Self { set: Set::default(), tables: Vec::new(), chain_target: ChainTarget::Root }
    }
}

fn mods(shift: bool, ctrl: bool, alt: bool, super_key: bool) -> Mods {
    Mods::new(shift, ctrl, alt, super_key, false, false, 0)
}

fn uni(c: char, m: Mods) -> Trigger {
    Trigger { mods: m, key: TriggerKey::Unicode(c as u32) }
}

fn phys(key: Key, m: Mods) -> Trigger {
    Trigger { mods: m, key: TriggerKey::Physical(key) }
}

fn write_screen(action: WriteScreenAction) -> Action {
    Action::WriteScreenFile(WriteScreen { action, emit: WriteScreenFormat::Plain })
}

impl Keybinds {
    /// Upstream `Config.Keybinds.parseCLI`. Table syntax is detected only
    /// before the first '=', so slashes in action arguments stay in the root.
    pub fn parse_cli(&mut self, input: Option<&str>) -> Result<(), Error> {
        let value = input.ok_or(Error::ValueRequired)?;
        if value.is_empty() {
            self.init_default();
            return Ok(());
        }
        if value == "clear" {
            self.set = Set::default();
            self.tables.clear();
            self.chain_target = ChainTarget::Root;
            return Ok(());
        }
        let eq = value.find('=').unwrap_or(value.len());
        if let Some(slash) = value[..eq].find('/') {
            let table_name = &value[..slash];
            // An empty name makes '/' a real key; '+'/'>' are part of a
            // trigger, not a table name.
            if !table_name.is_empty()
                && !table_name.contains('+')
                && !table_name.contains('>')
            {
                let binding = &value[slash + 1..];
                let idx = match self.tables.iter().position(|(name, _)| name == table_name) {
                    Some(i) => i,
                    None => {
                        self.tables.push((table_name.to_string(), Set::default()));
                        self.tables.len() - 1
                    }
                };
                if binding.is_empty() {
                    self.tables[idx].1 = Set::default();
                    self.chain_target = ChainTarget::Root;
                    return Ok(());
                }
                if binding.starts_with("chain=") {
                    return Err(Error::InvalidFormat);
                }
                self.tables[idx].1.parse_and_put(binding)?;
                self.chain_target = ChainTarget::Table(table_name.to_string());
                return Ok(());
            }
        }
        if value.starts_with("chain=") {
            match &self.chain_target {
                ChainTarget::Root => self.set.parse_and_put(value)?,
                ChainTarget::Table(name) => {
                    let Some(idx) = self.tables.iter().position(|(n, _)| n == name) else {
                        self.chain_target = ChainTarget::Root;
                        return Err(Error::InvalidFormat);
                    };
                    self.tables[idx].1.parse_and_put(value)?;
                }
            }
            return Ok(());
        }
        self.set.parse_and_put(value)?;
        self.chain_target = ChainTarget::Root;
        Ok(())
    }

    /// Upstream `Config.Keybinds.init` (non-Darwin defaults). Every binding
    /// below is a literal translation of an upstream `set.put` call; the
    /// Darwin-only branch is excluded by this Linux port's build target.
    pub fn init_default(&mut self) {
        self.set = Set::default();
        self.tables.clear();
        self.chain_target = ChainTarget::Root;

        let ctrl = mods(false, true, false, false);
        let ctrl_shift = mods(true, true, false, false);
        let meta = mods(false, false, false, false);

        // Opening and reloading config (ctrlOrSuper is ctrl on Linux).
        self.set.put(uni(',', ctrl_shift), Action::ReloadConfig);
        self.set.put(uni(',', ctrl), Action::OpenConfig("default".into()));
        // Clipboard.
        self.set.put(phys(Key::copy, meta), Action::CopyToClipboard(CopyToClipboard::Mixed));
        self.set.put(phys(Key::paste, meta), Action::PasteFromClipboard);
        self.set.put(phys(Key::insert, ctrl), Action::CopyToClipboard(CopyToClipboard::Mixed));
        self.set.put(phys(Key::insert, mods(true, false, false, false)), Action::PasteFromClipboard);
        self.set.put_flags(uni('c', ctrl_shift), Action::CopyToClipboard(CopyToClipboard::Mixed),
            Flags { performable: true, ..Flags::default() });
        self.set.put_flags(uni('v', ctrl_shift), Action::PasteFromClipboard,
            Flags { performable: true, ..Flags::default() });
        // Font size.
        self.set.put(uni('=', ctrl), Action::IncreaseFontSize(1.0));
        self.set.put(uni('+', ctrl), Action::IncreaseFontSize(1.0));
        self.set.put(uni('-', ctrl), Action::DecreaseFontSize(1.0));
        self.set.put(uni('0', ctrl), Action::ResetFontSize);
        // Write screen file.
        self.set.put(uni('j', mods(true, true, false, true)), write_screen(WriteScreenAction::Copy));
        self.set.put(uni('j', ctrl_shift), write_screen(WriteScreenAction::Paste));
        self.set.put(uni('j', mods(true, true, true, false)), write_screen(WriteScreenAction::Open));
        // Expand selection.
        for (key, action) in [
            (Key::arrow_left, AdjustSelection::Left), (Key::arrow_right, AdjustSelection::Right),
            (Key::arrow_up, AdjustSelection::Up), (Key::arrow_down, AdjustSelection::Down),
            (Key::page_up, AdjustSelection::PageUp), (Key::page_down, AdjustSelection::PageDown),
            (Key::home, AdjustSelection::Home), (Key::end, AdjustSelection::End),
        ] {
            self.set.put_flags(phys(key, mods(true, false, false, false)),
                Action::AdjustSelection(action),
                Flags { performable: true, ..Flags::default() });
        }
        // Tabs common to all platforms.
        self.set.put(phys(Key::tab, ctrl_shift), Action::PreviousTab);
        self.set.put(phys(Key::tab, ctrl), Action::NextTab);
        // Windowing (non-Darwin).
        self.set.put(uni('n', ctrl_shift), Action::NewWindow);
        self.set.put(uni('w', ctrl_shift), Action::CloseSurface);
        self.set.put(uni('q', ctrl_shift), Action::Quit);
        self.set.put(phys(Key::f4, mods(false, false, true, false)), Action::CloseWindow);
        self.set.put(uni('t', ctrl_shift), Action::NewTab);
        self.set.put(uni('w', ctrl_shift), Action::CloseTab("this".into()));
        self.set.put_flags(phys(Key::arrow_left, ctrl_shift), Action::PreviousTab,
            Flags { performable: true, ..Flags::default() });
        self.set.put_flags(phys(Key::arrow_right, ctrl_shift), Action::NextTab,
            Flags { performable: true, ..Flags::default() });
        self.set.put_flags(phys(Key::page_up, ctrl), Action::PreviousTab,
            Flags { performable: true, ..Flags::default() });
        self.set.put_flags(phys(Key::page_down, ctrl), Action::NextTab,
            Flags { performable: true, ..Flags::default() });
        self.set.put(uni('o', ctrl_shift), Action::NewSplit(SplitDirection::Right));
        self.set.put(uni('e', ctrl_shift), Action::NewSplit(SplitDirection::Down));
        self.set.put_flags(uni('[', mods(false, true, false, true)),
            Action::GotoSplit(SplitFocusDirection::Previous),
            Flags { performable: true, ..Flags::default() });
        self.set.put_flags(uni(']', mods(false, true, false, true)),
            Action::GotoSplit(SplitFocusDirection::Next),
            Flags { performable: true, ..Flags::default() });
        for (key, dir) in [
            (Key::arrow_up, SplitFocusDirection::Up), (Key::arrow_down, SplitFocusDirection::Down),
            (Key::arrow_left, SplitFocusDirection::Left), (Key::arrow_right, SplitFocusDirection::Right),
        ] {
            self.set.put_flags(phys(key, mods(false, true, true, false)),
                Action::GotoSplit(dir), Flags { performable: true, ..Flags::default() });
        }
        for (key, dir) in [
            (Key::arrow_up, SplitResizeDirection::Up), (Key::arrow_down, SplitResizeDirection::Down),
            (Key::arrow_left, SplitResizeDirection::Left), (Key::arrow_right, SplitResizeDirection::Right),
        ] {
            self.set.put_flags(phys(key, mods(true, true, false, true)),
                Action::ResizeSplit(dir, 10), Flags { performable: true, ..Flags::default() });
        }
        // Viewport scrolling and semantic prompts.
        self.set.put(phys(Key::home, mods(true, false, false, false)), Action::ScrollToTop);
        self.set.put(phys(Key::end, mods(true, false, false, false)), Action::ScrollToBottom);
        self.set.put(phys(Key::page_up, mods(true, false, false, false)), Action::ScrollPageUp);
        self.set.put(phys(Key::page_down, mods(true, false, false, false)), Action::ScrollPageDown);
        self.set.put(phys(Key::arrow_up, ctrl_shift), Action::JumpToPrompt(-1));
        self.set.put(phys(Key::arrow_down, ctrl_shift), Action::JumpToPrompt(1));
        self.set.put_flags(phys(Key::page_up, ctrl_shift), Action::MoveTab(-1),
            Flags { performable: true, ..Flags::default() });
        self.set.put_flags(phys(Key::page_down, ctrl_shift), Action::MoveTab(1),
            Flags { performable: true, ..Flags::default() });
        // Search, inspector, terminal, selection paste.
        self.set.put_flags(uni('f', ctrl_shift), Action::StartSearch,
            Flags { performable: true, ..Flags::default() });
        self.set.put_flags(phys(Key::escape, meta), Action::EndSearch,
            Flags { performable: true, ..Flags::default() });
        self.set.put(uni('i', ctrl_shift), Action::Inspector(crate::input::binding::InspectorMode::Toggle));
        self.set.put(uni('a', ctrl_shift), Action::SelectAll);
        self.set.put(phys(Key::insert, mods(true, false, false, false)), Action::PasteFromSelection);
        // Alt+N / Alt+digitN goto-tab (non-Darwin uses alt).
        let alt = mods(false, false, true, false);
        for i in 1..=8u32 {
            let digit = Key::from_ascii(b'0' + i as u8).unwrap();
            self.set.put_flags(phys(digit, alt), Action::GotoTab(i as usize),
                Flags { performable: true, ..Flags::default() });
            self.set.put_flags(uni(char::from_digit(i, 10).unwrap(), alt),
                Action::GotoTab(i as usize), Flags { performable: true, ..Flags::default() });
        }
        self.set.put_flags(uni('9', alt), Action::LastTab,
            Flags { performable: true, ..Flags::default() });
        // Toggle fullscreen, split zoom and command palette.
        self.set.put(phys(Key::enter, ctrl), Action::ToggleFullscreen);
        self.set.put(phys(Key::enter, ctrl_shift), Action::ToggleSplitZoom);
        self.set.put(uni('p', ctrl_shift), Action::ToggleCommandPalette);
    }

    /// Upstream `Keybinds.equal` (primary bindings only, no reverse map).
    pub fn equal(&self, other: &Self) -> bool {
        if !equal_set(&self.set, &other.set) {
            return false;
        }
        if self.tables.len() != other.tables.len() {
            return false;
        }
        self.tables.iter().all(|(name, set)| {
            other.tables.iter().find(|(n, _)| n == name)
                .is_some_and(|(_, other_set)| equal_set(set, other_set))
        })
    }

    /// Upstream `Keybinds.formatEntry` (docs disabled).
    pub fn format_entry(&self, name: &str) -> String {
        let mut out = String::new();
        if self.set.bindings.is_empty() && self.tables.is_empty() {
            out.push_str(&format!("{name} = \n"));
            return out;
        }
        let formatter = |entry: &str| format!("{name} = {entry}\n");
        for (key, value) in &self.set.bindings {
            value.format_entries(&key.format(), &formatter, &mut out);
        }
        for (table_name, set) in &self.tables {
            for (key, value) in &set.bindings {
                let prefix = format!("{table_name}/{}", key.format());
                value.format_entries(&prefix, &formatter, &mut out);
            }
        }
        out
    }

    /// Upstream `config_trigger_`: reverse lookup defaulting to an empty trigger.
    pub fn config_trigger(&self, action: &str) -> Option<Trigger> {
        self.set.get_trigger(&Action::parse(action).ok()?)
    }
}

fn equal_set(a: &Set, b: &Set) -> bool {
    if a.bindings.len() != b.bindings.len() {
        return false;
    }
    a.bindings.iter().all(|(key, value)| {
        let Some((_, other)) = b.bindings.iter().find(|(k, _)| k == key) else { return false };
        match (value, other) {
            (Value::Leader(x), Value::Leader(y)) => equal_set(x, y),
            (Value::Leaf(x), Value::Leaf(y)) => x == y,
            (Value::LeafChained(x), Value::LeafChained(y)) => {
                x.flags == y.flags && x.actions == y.actions
            }
            _ => false,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table<'a>(kb: &'a Keybinds, name: &str) -> &'a Set {
        &kb.tables.iter().find(|(n, _)| n == name).expect("missing table").1
    }

    // upstream: parseCLI
    #[test]
    fn parse_cli() {
        let mut s = Keybinds::default();
        s.parse_cli(Some("shift+a=copy_to_clipboard")).unwrap();
        s.parse_cli(Some("shift+a=csi:hello")).unwrap();
        assert_eq!(s.set.bindings.len(), 1);
    }

    // upstream: formatConfig single
    #[test]
    fn format_config_single() {
        let mut list = Keybinds::default();
        list.parse_cli(Some("shift+a=csi:hello")).unwrap();
        assert_eq!(list.format_entry("a"), "a = shift+a=csi:hello\n");
    }

    // upstream: formatConfig multiple items (issue #2734)
    #[test]
    fn format_config_multiple_items() {
        let mut list = Keybinds::default();
        list.parse_cli(Some("ctrl+z>1=goto_tab:1")).unwrap();
        list.parse_cli(Some("ctrl+z>2=goto_tab:2")).unwrap();
        assert_eq!(list.format_entry("keybind"),
            "keybind = ctrl+z>1=goto_tab:1\nkeybind = ctrl+z>2=goto_tab:2\n");
    }

    // upstream: formatConfig multiple items nested
    #[test]
    fn format_config_multiple_items_nested() {
        let mut list = Keybinds::default();
        for binding in [
            "ctrl+a>ctrl+b>n=new_window", "ctrl+a>ctrl+b>w=close_window",
            "ctrl+a>ctrl+c>t=new_tab", "ctrl+b>ctrl+d>a=previous_tab",
        ] {
            list.parse_cli(Some(binding)).unwrap();
        }
        assert_eq!(list.format_entry("a"), concat!(
            "a = ctrl+a>ctrl+b>n=new_window\na = ctrl+a>ctrl+b>w=close_window\n",
            "a = ctrl+a>ctrl+c>t=new_tab\na = ctrl+b>ctrl+d>a=previous_tab\n"));
    }

    // upstream: parseCLI table definition
    #[test]
    fn parse_cli_table_definition() {
        let mut kb = Keybinds::default();
        kb.parse_cli(Some("foo/shift+a=copy_to_clipboard")).unwrap();
        assert_eq!(kb.tables.len(), 1);
        assert_eq!(table(&kb, "foo").bindings.len(), 1);
    }

    // upstream: parseCLI table clear
    #[test]
    fn parse_cli_table_clear() {
        let mut kb = Keybinds::default();
        kb.parse_cli(Some("foo/shift+a=copy_to_clipboard")).unwrap();
        assert_eq!(table(&kb, "foo").bindings.len(), 1);
        kb.parse_cli(Some("foo/")).unwrap();
        assert_eq!(table(&kb, "foo").bindings.len(), 0);
    }

    // upstream: parseCLI table multiple bindings
    #[test]
    fn parse_cli_table_multiple_bindings() {
        let mut kb = Keybinds::default();
        kb.parse_cli(Some("foo/shift+a=copy_to_clipboard")).unwrap();
        kb.parse_cli(Some("foo/shift+b=paste_from_clipboard")).unwrap();
        kb.parse_cli(Some("bar/ctrl+c=close_window")).unwrap();
        assert_eq!(kb.tables.len(), 2);
        assert_eq!(table(&kb, "foo").bindings.len(), 2);
        assert_eq!(table(&kb, "bar").bindings.len(), 1);
    }

    // upstream: parseCLI table does not affect root set
    #[test]
    fn parse_cli_table_does_not_affect_root_set() {
        let mut kb = Keybinds::default();
        kb.parse_cli(Some("shift+a=copy_to_clipboard")).unwrap();
        kb.parse_cli(Some("foo/shift+b=paste_from_clipboard")).unwrap();
        assert_eq!(kb.set.bindings.len(), 1);
        assert_eq!(table(&kb, "foo").bindings.len(), 1);
    }

    // upstream: parseCLI table empty name is invalid
    #[test]
    fn parse_cli_table_empty_name_is_invalid() {
        let mut kb = Keybinds::default();
        assert_eq!(Err(Error::InvalidFormat), kb.parse_cli(Some("/shift+a=copy_to_clipboard")));
    }

    // upstream: parseCLI table with key sequence
    #[test]
    fn parse_cli_table_with_key_sequence() {
        let mut kb = Keybinds::default();
        kb.parse_cli(Some("foo/ctrl+a>ctrl+b=new_window")).unwrap();
        assert_eq!(table(&kb, "foo").bindings.len(), 1);
    }

    // upstream: parseCLI slash in action argument is not a table
    #[test]
    fn parse_cli_slash_in_action_argument_is_not_a_table() {
        let mut kb = Keybinds::default();
        kb.parse_cli(Some("ctrl+a=text:/hello")).unwrap();
        assert_eq!(kb.set.bindings.len(), 1);
        assert!(kb.tables.is_empty());
    }

    // upstream: parseCLI slash as key with modifier is not a table
    #[test]
    fn parse_cli_slash_as_key_with_modifier_is_not_a_table() {
        let mut kb = Keybinds::default();
        kb.parse_cli(Some("ctrl+/=text:foo")).unwrap();
        assert_eq!(kb.set.bindings.len(), 1);
        assert!(kb.tables.is_empty());
    }

    // upstream: parseCLI shift+slash as key is not a table
    #[test]
    fn parse_cli_shift_slash_as_key_is_not_a_table() {
        let mut kb = Keybinds::default();
        kb.parse_cli(Some("shift+/=ignore")).unwrap();
        assert_eq!(kb.set.bindings.len(), 1);
        assert!(kb.tables.is_empty());
    }

    // upstream: parseCLI bare slash as key is not a table
    #[test]
    fn parse_cli_bare_slash_as_key_is_not_a_table() {
        let mut kb = Keybinds::default();
        kb.parse_cli(Some("/=text:foo")).unwrap();
        assert_eq!(kb.set.bindings.len(), 1);
        assert!(kb.tables.is_empty());
    }

    // upstream: parseCLI slash in key sequence is not a table
    #[test]
    fn parse_cli_slash_in_key_sequence_is_not_a_table() {
        let mut kb = Keybinds::default();
        kb.parse_cli(Some("ctrl+a>ctrl+/=new_window")).unwrap();
        assert_eq!(kb.set.bindings.len(), 1);
        assert!(kb.tables.is_empty());
    }

    // upstream: parseCLI table with slash in binding
    #[test]
    fn parse_cli_table_with_slash_in_binding() {
        let mut kb = Keybinds::default();
        kb.parse_cli(Some("mytable//=text:foo")).unwrap();
        assert_eq!(kb.set.bindings.len(), 0);
        assert_eq!(kb.tables.len(), 1);
        assert_eq!(table(&kb, "mytable").bindings.len(), 1);
    }

    // upstream: parseCLI table with sequence containing slash
    #[test]
    fn parse_cli_table_with_sequence_containing_slash() {
        let mut kb = Keybinds::default();
        kb.parse_cli(Some("mytable/a>/=new_window")).unwrap();
        assert_eq!(kb.set.bindings.len(), 0);
        assert_eq!(kb.tables.len(), 1);
        assert!(table(&kb, "mytable").get(uni('a', mods(false, false, false, false))).is_some());
    }

    // upstream: parseCLI chain without prior parsed binding is invalid
    #[test]
    fn parse_cli_chain_without_prior_parsed_binding_is_invalid() {
        let mut kb = Keybinds::default();
        assert_eq!(Err(Error::InvalidFormat), kb.parse_cli(Some("chain=new_tab")));
    }

    // upstream: parseCLI table chain syntax is invalid
    #[test]
    fn parse_cli_table_chain_syntax_is_invalid() {
        let mut kb = Keybinds::default();
        kb.parse_cli(Some("foo/a=text:hello")).unwrap();
        assert_eq!(Err(Error::InvalidFormat), kb.parse_cli(Some("foo/chain=deactivate_key_table")));
    }

    // upstream: parseCLI chain applies to most recent table binding
    #[test]
    fn parse_cli_chain_applies_to_most_recent_table_binding() {
        let mut kb = Keybinds::default();
        kb.parse_cli(Some("ctrl+n=activate_key_table:foo")).unwrap();
        kb.parse_cli(Some("foo/a=text:hello")).unwrap();
        kb.parse_cli(Some("chain=deactivate_key_table")).unwrap();
        let root = kb.set.get(ctrl('n')).expect("root entry");
        assert!(matches!(root, Value::Leaf(l) if l.action == Action::ActivateKeyTable("foo".into())));
        let entry = table(&kb, "foo").get(uni('a', mods(false, false, false, false))).unwrap();
        match entry {
            Value::LeafChained(l) => assert_eq!(l.actions,
                vec![Action::Text("hello".into()), Action::DeactivateKeyTable]),
            _ => panic!("expected chained leaf"),
        }
    }

    fn ctrl(c: char) -> Trigger {
        uni(c, mods(false, true, false, false))
    }

    // upstream: clone with tables
    #[test]
    fn clone_with_tables() {
        let mut kb = Keybinds::default();
        kb.parse_cli(Some("shift+a=copy_to_clipboard")).unwrap();
        kb.parse_cli(Some("foo/shift+b=paste_from_clipboard")).unwrap();
        kb.parse_cli(Some("bar/ctrl+c=close_window")).unwrap();
        let cloned = kb.clone();
        assert_eq!(kb.set.bindings.len(), cloned.set.bindings.len());
        assert_eq!(kb.tables.len(), cloned.tables.len());
        assert_eq!(table(&kb, "foo").bindings.len(), table(&cloned, "foo").bindings.len());
        assert_eq!(table(&kb, "bar").bindings.len(), table(&cloned, "bar").bindings.len());
    }

    // upstream: equal with tables
    #[test]
    fn equal_with_tables() {
        let mut a = Keybinds::default();
        a.parse_cli(Some("foo/shift+a=copy_to_clipboard")).unwrap();
        let mut b = Keybinds::default();
        b.parse_cli(Some("foo/shift+a=copy_to_clipboard")).unwrap();
        assert!(a.equal(&b));
    }

    // upstream: equal with tables different table count
    #[test]
    fn equal_with_tables_different_table_count() {
        let mut a = Keybinds::default();
        a.parse_cli(Some("foo/shift+a=copy_to_clipboard")).unwrap();
        let mut b = Keybinds::default();
        b.parse_cli(Some("foo/shift+a=copy_to_clipboard")).unwrap();
        b.parse_cli(Some("bar/shift+b=paste_from_clipboard")).unwrap();
        assert!(!a.equal(&b));
    }

    // upstream: equal with tables different table names
    #[test]
    fn equal_with_tables_different_table_names() {
        let mut a = Keybinds::default();
        a.parse_cli(Some("foo/shift+a=copy_to_clipboard")).unwrap();
        let mut b = Keybinds::default();
        b.parse_cli(Some("bar/shift+a=copy_to_clipboard")).unwrap();
        assert!(!a.equal(&b));
    }

    // upstream: equal with tables different bindings
    #[test]
    fn equal_with_tables_different_bindings() {
        let mut a = Keybinds::default();
        a.parse_cli(Some("foo/shift+a=copy_to_clipboard")).unwrap();
        let mut b = Keybinds::default();
        b.parse_cli(Some("foo/shift+b=paste_from_clipboard")).unwrap();
        assert!(!a.equal(&b));
    }

    // upstream: formatEntry with tables
    #[test]
    fn format_entry_with_tables() {
        let mut kb = Keybinds::default();
        kb.parse_cli(Some("foo/shift+a=csi:hello")).unwrap();
        assert_eq!(kb.format_entry("keybind"), "keybind = foo/shift+a=csi:hello\n");
    }

    // upstream: formatEntry with tables and root set
    #[test]
    fn format_entry_with_tables_and_root_set() {
        let mut kb = Keybinds::default();
        kb.parse_cli(Some("shift+b=csi:world")).unwrap();
        kb.parse_cli(Some("foo/shift+a=csi:hello")).unwrap();
        let output = kb.format_entry("keybind");
        assert!(output.contains("keybind = shift+b=csi:world\n"));
        assert!(output.contains("keybind = foo/shift+a=csi:hello\n"));
    }

    // upstream: parseCLI clear clears tables
    #[test]
    fn parse_cli_clear_clears_tables() {
        let mut kb = Keybinds::default();
        kb.parse_cli(Some("shift+a=copy_to_clipboard")).unwrap();
        kb.parse_cli(Some("foo/shift+b=paste_from_clipboard")).unwrap();
        kb.parse_cli(Some("bar/ctrl+c=close_window")).unwrap();
        assert_eq!(kb.set.bindings.len(), 1);
        assert_eq!(kb.tables.len(), 2);
        kb.parse_cli(Some("clear")).unwrap();
        assert_eq!(kb.set.bindings.len(), 0);
        assert_eq!(kb.tables.len(), 0);
    }

    // upstream: parseCLI reset clears tables
    #[test]
    fn parse_cli_reset_clears_tables() {
        let mut kb = Keybinds::default();
        kb.parse_cli(Some("foo/shift+a=copy_to_clipboard")).unwrap();
        kb.parse_cli(Some("bar/shift+b=paste_from_clipboard")).unwrap();
        assert_eq!(kb.tables.len(), 2);
        kb.parse_cli(Some("")).unwrap();
        assert_eq!(kb.tables.len(), 0);
        assert!(kb.set.bindings.len() > 0);
    }

    // upstream (CApi.zig): ghostty_config_trigger default keybind
    #[test]
    fn config_trigger_default_keybind() {
        let kb = Keybinds { set: Set::default(), tables: Vec::new(), chain_target: ChainTarget::Root };
        let mut defaults = kb;
        defaults.init_default();
        for action in ["open_config", "reload_config"] {
            let trigger = defaults.config_trigger(action).unwrap();
            assert_eq!(trigger.key, TriggerKey::Unicode(',' as u32));
        }
        // Performable bindings are not in the reverse map.
        assert!(defaults.config_trigger("adjust_selection:left").is_none());
    }
}
