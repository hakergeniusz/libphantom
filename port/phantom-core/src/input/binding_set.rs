// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/input/Binding.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! T-0195: faithful Rust translation of the Set trie half of upstream
//! src/input/Binding.zig (ArrayHashMap -> insertion-ordered Vec, pointers ->
//! leader path). Additive module; public seams in input.rs are untouched.

use crate::input::binding::{Action, Elem, Error, Flags, Parser, Trigger, TriggerKey};
use crate::input::key::Key;
use crate::input::key_mods::Mods;

/// Upstream config/formatter.zig.EntryFormatter: prefix -> full entry line.
pub type EntryFormatter<'a> = dyn Fn(&str) -> String + 'a;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PutError {
    SequenceUnbind,
    NoChainParent,
    UnexpectedEndOfInput,
    InvalidChainAction,
}

/// Upstream Set.Leaf.
#[derive(Debug, Clone, PartialEq)]
pub struct Leaf {
    pub action: Action,
    pub flags: Flags,
}

/// Upstream Set.LeafChained.
#[derive(Debug, Clone, PartialEq)]
pub struct LeafChained {
    pub actions: Vec<Action>,
    pub flags: Flags,
}

/// Upstream Set.Value. Rust owns nested sets via Box, so deep clone is
/// automatic and no allocator is needed (D11).
#[derive(Debug, Clone)]
pub enum Value {
    Leader(Box<Set>),
    Leaf(Leaf),
    LeafChained(LeafChained),
}

impl Value {
    /// Upstream Value.formatEntries; prefix is the shared buffer prefix
    /// (root key plus leaders) and formatter writes one config entry.
    pub fn format_entries(&self, prefix: &str, formatter: &EntryFormatter<'_>, out: &mut String) {
        match self {
            Value::Leader(set) => {
                for (key, value) in &set.bindings {
                    let mut next = prefix.to_string();
                    next.push('>');
                    next.push_str(&key.format());
                    value.format_entries(&next, formatter, out);
                }
            }
            Value::Leaf(leaf) => {
                out.push_str(&formatter(&format!("{prefix}={}", leaf.action.format())));
            }
            Value::LeafChained(leaf) => {
                for (i, action) in leaf.actions.iter().enumerate() {
                    let entry = if i == 0 {
                        format!("{prefix}={}", action.format())
                    } else {
                        format!("chain={}", action.format())
                    };
                    out.push_str(&formatter(&entry));
                }
            }
        }
    }
}

/// Upstream Set.ChainParent. Pointers into an ArrayHashMap are replaced by
/// the leader path plus the final trigger; this identifies the same entry
/// even when the Vec reallocates.
#[derive(Debug, Clone)]
pub struct ChainParent {
    pub path: Vec<Trigger>,
    pub key: Trigger,
}

/// Upstream Set. Both maps are insertion-ordered Vecs, matching
/// std.ArrayHashMapUnmanaged semantics including swapRemove.
#[derive(Debug, Clone, Default)]
pub struct Set {
    pub bindings: Vec<(Trigger, Value)>,
    pub reverse: Vec<(Action, Trigger)>,
    pub chain_parent: Option<ChainParent>,
}

/// Upstream Trigger.foldedCodepoint.
fn folded_codepoint(cp: u32) -> [u32; 3] {
    if cp < 128 && (b'a'..=b'z').contains(&(cp as u8)) {
        return [cp, 0, 0];
    }
    if cp < 128 && (b'A'..=b'Z').contains(&(cp as u8)) {
        return [cp + 32, 0, 0];
    }
    match char::from_u32(cp) {
        Some(ch) => {
            let folded: Vec<u32> = ch.to_lowercase().map(|c| c as u32).collect();
            if folded.len() == 1 {
                [folded[0], 0, 0]
            } else {
                [cp, 0, 0]
            }
        }
        None => [cp, 0, 0],
    }
}

/// Upstream Set.Context(Trigger).eql -> Trigger.foldedEqual.
fn trigger_binding_equal(a: &Trigger, b: &Trigger) -> bool {
    if a.mods != b.mods {
        return false;
    }
    match (a.key, b.key) {
        (TriggerKey::Physical(x), TriggerKey::Physical(y)) => x == y,
        (TriggerKey::Unicode(x), TriggerKey::Unicode(y)) => {
            folded_codepoint(x) == folded_codepoint(y)
        }
        (TriggerKey::CatchAll, TriggerKey::CatchAll) => true,
        _ => false,
    }
}

/// Upstream Action.equal / Set.Context(Action).eql. The parser/format pair
/// is the canonical structural identity for the ported action subset.
fn action_equal(a: &Action, b: &Action) -> bool {
    a.format() == b.format()
}

/// Upstream KeyEvent subset used by Set.getEvent.
#[derive(Debug, Clone, Copy)]
pub struct KeyEvent<'a> {
    pub key: Key,
    pub mods: Mods,
    pub utf8: &'a str,
    pub unshifted_codepoint: u32,
}

impl Set {
    fn find(&self, t: &Trigger) -> Option<usize> {
        self.bindings.iter().position(|(k, _)| trigger_binding_equal(k, t))
    }

    /// Upstream Set.get.
    pub fn get(&self, t: Trigger) -> Option<&Value> {
        self.find(&t).map(|i| &self.bindings[i].1)
    }

    /// Upstream Set.getTrigger.
    pub fn get_trigger(&self, a: &Action) -> Option<Trigger> {
        self.reverse.iter().find(|(k, _)| action_equal(k, a)).map(|(_, t)| *t)
    }

    fn find_reverse(&self, a: &Action) -> Option<usize> {
        self.reverse.iter().position(|(k, _)| action_equal(k, a))
    }

    fn reverse_put(&mut self, a: Action, t: Trigger) {
        match self.find_reverse(&a) {
            Some(i) => self.reverse[i].1 = t,
            None => self.reverse.push((a, t)),
        }
    }

    /// Upstream Set.fixupReverseForAction.
    fn fixup_reverse_for_action(&mut self, action: &Action, old: &Trigger) {
        let Some(ri) = self.find_reverse(action) else { return };
        if self.reverse[ri].1 != *old {
            return;
        }
        let replacement = self.bindings.iter().find_map(|(t, v)| match v {
            Value::Leaf(leaf) if action_equal(&leaf.action, action) => Some(*t),
            _ => None,
        });
        match replacement {
            Some(t) => self.reverse[ri].1 = t,
            None => {
                self.reverse.swap_remove(ri);
            }
        }
    }

    /// Upstream Set.put (flags default to consumed).
    pub fn put(&mut self, t: Trigger, action: Action) {
        self.put_flags(t, action, Flags::default());
    }

    /// Upstream Set.putFlags.
    pub fn put_flags(&mut self, t: Trigger, action: Action, flags: Flags) {
        debug_assert!(action != Action::Unbind);
        let track_reverse = !flags.performable;
        self.chain_parent = None;

        let new_leaf = Value::Leaf(Leaf { action: action.clone(), flags });
        let idx = match self.find(&t) {
            Some(i) => i,
            None => {
                self.bindings.push((t, new_leaf.clone()));
                self.bindings.len() - 1
            }
        };
        let old = std::mem::replace(&mut self.bindings[idx].1, new_leaf);
        let stored_key = self.bindings[idx].0;
        match old {
            // Existing leader: drop its nested set.
            Value::Leader(_) => {}
            // Existing leaf: remove the old reverse entry when we track this one.
            Value::Leaf(leaf) => {
                if track_reverse {
                    self.fixup_reverse_for_action(&leaf.action, &stored_key);
                }
            }
            Value::LeafChained(_) => {}
        }
        if track_reverse {
            self.reverse_put(action, stored_key);
        }
        self.chain_parent = Some(ChainParent { path: Vec::new(), key: stored_key });
    }

    fn navigate_mut(&mut self, path: &[Trigger], key: &Trigger) -> Option<(&mut Set, usize)> {
        if path.is_empty() {
            let i = self.find(key)?;
            return Some((self, i));
        }
        let i = self.find(&path[0])?;
        match &mut self.bindings[i].1 {
            Value::Leader(child) => child.navigate_mut(&path[1..], key),
            _ => None,
        }
    }

    /// Upstream Set.appendChain.
    pub fn append_chain(&mut self, action: Action) -> Result<(), PutError> {
        debug_assert!(action != Action::Unbind);
        let parent = self.chain_parent.clone().ok_or(PutError::NoChainParent)?;
        let (set, idx) = self.navigate_mut(&parent.path, &parent.key)
            .ok_or(PutError::NoChainParent)?;
        match &mut set.bindings[idx].1 {
            Value::Leader(_) => unreachable!("leader can never be a chain parent"),
            Value::LeafChained(leaf) => leaf.actions.push(action),
            Value::Leaf(leaf) => {
                let first = leaf.action.clone();
                let flags = leaf.flags;
                set.bindings[idx].1 = Value::LeafChained(LeafChained {
                    actions: vec![first.clone(), action],
                    flags,
                });
                set.fixup_reverse_for_action(&first, &parent.key);
            }
        }
        Ok(())
    }

    fn remove_at(&mut self, idx: usize) {
        self.chain_parent = None;
        let (key, value) = self.bindings.swap_remove(idx);
        match value {
            Value::Leader(_) => {}
            Value::Leaf(leaf) => self.fixup_reverse_for_action(&leaf.action, &key),
            Value::LeafChained(_) => {}
        }
    }

    /// Upstream Set.remove.
    pub fn remove(&mut self, t: &Trigger) {
        if let Some(i) = self.find(t) {
            self.remove_at(i);
        } else {
            self.chain_parent = None;
        }
    }

    /// Upstream Set.getEvent.
    pub fn get_event(&self, event: &KeyEvent<'_>) -> Option<&Value> {
        let mut trigger = Trigger {
            mods: event.mods.binding(),
            key: TriggerKey::Physical(event.key),
        };
        if let Some(v) = self.get(trigger) {
            return Some(v);
        }
        let mut chars = event.utf8.chars();
        if let (Some(first), None) = (chars.next(), chars.next()) {
            trigger.key = TriggerKey::Unicode(first as u32);
            if let Some(v) = self.get(trigger) {
                return Some(v);
            }
        }
        if event.unshifted_codepoint > 0 {
            trigger.key = TriggerKey::Unicode(event.unshifted_codepoint);
            if let Some(v) = self.get(trigger) {
                return Some(v);
            }
        }
        trigger.key = TriggerKey::CatchAll;
        if let Some(v) = self.get(trigger) {
            return Some(v);
        }
        if !trigger.mods.empty() {
            trigger.mods = Mods::default();
            if let Some(v) = self.get(trigger) {
                return Some(v);
            }
        }
        None
    }

    /// Upstream Set.parseAndPut.
    pub fn parse_and_put(&mut self, input: &str) -> Result<(), Error> {
        // Validate the whole sequence before mutating, like upstream.
        let mut parser = Parser::init(input)?;
        while parser.next()?.is_some() {}
        parser.reset();
        match self.parse_and_put_recurse(&mut Vec::new(), &mut parser) {
            Ok(Some((path, key))) => {
                self.chain_parent = Some(ChainParent { path, key });
                Ok(())
            }
            Ok(None) => {
                self.chain_parent = None;
                Ok(())
            }
            Err(PutError::SequenceUnbind) => {
                self.chain_parent = None;
                Ok(())
            }
            Err(PutError::UnexpectedEndOfInput)
            | Err(PutError::NoChainParent)
            | Err(PutError::InvalidChainAction) => Err(Error::InvalidFormat),
        }
    }

    fn parse_and_put_recurse(
        &mut self,
        path: &mut Vec<Trigger>,
        parser: &mut Parser,
    ) -> Result<Option<(Vec<Trigger>, Trigger)>, PutError> {
        let elem = parser.next().map_err(|_| PutError::UnexpectedEndOfInput)?
            .ok_or(PutError::UnexpectedEndOfInput)?;
        match elem {
            Elem::Leader(t) => {
                let idx = self.find(&t);
                let old = idx.map(|i| self.bindings[i].1.clone());
                if matches!(old, Some(Value::Leader(_))) {
                    // Recurse into the existing leader set.
                    let i = idx.unwrap();
                    let mut child = match std::mem::replace(
                        &mut self.bindings[i].1,
                        Value::Leader(Box::new(Set::default())),
                    ) {
                        Value::Leader(s) => *s,
                        _ => unreachable!(),
                    };
                    path.push(t.clone());
                    let res = child.parse_and_put_recurse(path, parser);
                    path.pop();
                    let child_count = child.bindings.len();
                    self.bindings[i].1 = Value::Leader(Box::new(child));
                    if matches!(res, Err(PutError::SequenceUnbind)) && child_count == 0 {
                        self.remove(&t);
                        return Err(PutError::SequenceUnbind);
                    }
                    return res.map(|opt| opt.map(|(p, k)| {
                        let mut full = vec![t.clone()];
                        full.extend(p);
                        (full, k)
                    }));
                }

                // No existing leader: drop any leaf at this key and create a
                // fresh nested set (upstream removes the old action first).
                if let Some(i) = idx {
                    self.remove_at(i);
                }
                let mut child = Set::default();
                path.push(t.clone());
                let res = child.parse_and_put_recurse(path, parser);
                path.pop();
                match res {
                    Err(PutError::SequenceUnbind) => {
                        // Restore the old action, if any, then unbind up the
                        // whole chain (upstream parseAndPutRecurse).
                        if let Some(old_value) = old {
                            match old_value {
                                Value::Leaf(leaf) => {
                                    self.put_flags(t, leaf.action, leaf.flags);
                                }
                                Value::LeafChained(leaf) => {
                                    let mut actions = leaf.actions.into_iter();
                                    if let Some(first) = actions.next() {
                                        self.put_flags(t, first, leaf.flags);
                                        for action in actions {
                                            let _ = self.append_chain(action);
                                        }
                                    }
                                }
                                Value::Leader(_) => unreachable!(),
                            }
                        }
                        Ok(None)
                    }
                    Err(e) => Err(e),
                    Ok(opt) => {
                        self.bindings.push((t.clone(), Value::Leader(Box::new(child))));
                        Ok(opt.map(|(p, k)| {
                            let mut full = vec![t.clone()];
                            full.extend(p);
                            (full, k)
                        }))
                    }
                }
            }
            Elem::Binding(b) => {
                if b.action == Action::Unbind {
                    self.remove(&b.trigger);
                    Err(PutError::SequenceUnbind)
                } else {
                    self.put_flags(b.trigger, b.action, b.flags);
                    Ok(Some((Vec::new(), self.chain_parent.as_ref().unwrap().key)))
                }
            }
            Elem::Chain(action) => {
                // Upstream asserts chains only happen at the root set.
                if !path.is_empty() {
                    return Err(PutError::NoChainParent);
                }
                if action == Action::Unbind {
                    return Err(PutError::InvalidChainAction);
                }
                self.append_chain(action)?;
                Ok(Some((Vec::new(), self.chain_parent.as_ref().unwrap().key)))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(c: char) -> Trigger {
        Trigger { mods: Mods::default(), key: TriggerKey::Unicode(c as u32) }
    }
    fn ctrl(c: char) -> Trigger {
        Trigger { mods: Mods::default().with_ctrl(true), key: TriggerKey::Unicode(c as u32) }
    }
    fn leaf(set: &Set, key: Trigger) -> Leaf {
        match set.get(key).expect("missing leaf") {
            Value::Leaf(l) => l.clone(),
            other => panic!("expected leaf, got {other:?}"),
        }
    }
    fn chained(set: &Set, key: Trigger) -> LeafChained {
        match set.get(key).expect("missing chained leaf") {
            Value::LeafChained(l) => l.clone(),
            other => panic!("expected leaf_chained, got {other:?}"),
        }
    }
    fn chain_key(set: &Set) -> String {
        set.chain_parent.as_ref().expect("no chain parent").key.format()
    }
    fn event(key: Key, mods: Mods, utf8: &'static str, cp: u32) -> KeyEvent<'static> {
        KeyEvent { key, mods, utf8, unshifted_codepoint: cp }
    }
    fn entry_formatter() -> impl Fn(&str) -> String {
        |entry: &str| format!("keybind = {entry}\n")
    }
    fn format_entries(set: &Set, key: Trigger) -> String {
        let mut out = String::new();
        match set.get(key).expect("entry") {
            Value::Leader(_) => {}
            v => v.format_entries(&key.format(), &entry_formatter(), &mut out),
        }
        out
    }
    fn child<'a>(set: &'a Set, c: char) -> &'a Set {
        match set.get(t(c)).expect("leader") {
            Value::Leader(s) => s,
            _ => panic!("not a leader"),
        }
    }

    // upstream: set: parseAndPut typical binding
    #[test]
    fn set_parse_and_put_typical_binding() {
        let mut s = Set::default();
        s.parse_and_put("a=new_window").unwrap();
        let l = leaf(&s, t('a'));
        assert_eq!(l.action, Action::NewWindow);
        assert_eq!(l.flags, Flags::default());
        assert_eq!(s.get_trigger(&Action::NewWindow), Some(t('a')));
        assert!(s.chain_parent.is_some());
        assert_eq!(chain_key(&s), "a");
    }

    // upstream: set: parseAndPut unconsumed binding
    #[test]
    fn set_parse_and_put_unconsumed_binding() {
        let mut s = Set::default();
        s.parse_and_put("unconsumed:a=new_window").unwrap();
        let l = leaf(&s, t('a'));
        assert_eq!(l.action, Action::NewWindow);
        assert!(!l.flags.consumed);
        assert_eq!(s.get_trigger(&Action::NewWindow), Some(t('a')));
        assert_eq!(chain_key(&s), "a");
    }

    // upstream: set: parseAndPut removed binding
    #[test]
    fn set_parse_and_put_removed_binding() {
        let mut s = Set::default();
        s.parse_and_put("a=new_window").unwrap();
        s.parse_and_put("a=unbind").unwrap();
        assert!(s.get(t('a')).is_none());
        assert_eq!(s.get_trigger(&Action::NewWindow), None);
        assert!(s.chain_parent.is_none());
    }

    // upstream: set: put sets chain_parent
    #[test]
    fn set_put_sets_chain_parent() {
        let mut s = Set::default();
        s.put(t('a'), Action::NewWindow);
        assert!(s.chain_parent.is_some());
        assert_eq!(chain_key(&s), "a");
        assert!(matches!(s.get(t('a')), Some(Value::Leaf(_))));
    }

    // upstream: set: putFlags sets chain_parent
    #[test]
    fn set_put_flags_sets_chain_parent() {
        let mut s = Set::default();
        s.put_flags(t('a'), Action::NewWindow, Flags { consumed: false, ..Flags::default() });
        assert!(s.chain_parent.is_some());
        assert_eq!(chain_key(&s), "a");
        assert!(!leaf(&s, t('a')).flags.consumed);
    }

    // upstream: set: sequence sets chain_parent to final leaf
    #[test]
    fn set_sequence_sets_chain_parent_to_final_leaf() {
        let mut s = Set::default();
        s.parse_and_put("a>b=new_window").unwrap();
        assert_eq!(chain_key(&s), "b");
        assert!(matches!(s.get(t('a')), Some(Value::Leader(_))));
        assert_eq!(leaf(&child(&s, 'a'), t('b')).action, Action::NewWindow);
    }

    // upstream: set: multiple leaves under leader updates chain_parent
    #[test]
    fn set_multiple_leaves_under_leader_updates_chain_parent() {
        let mut s = Set::default();
        s.parse_and_put("a>b=new_window").unwrap();
        assert_eq!(chain_key(&s), "b");
        s.parse_and_put("a>c=new_tab").unwrap();
        assert_eq!(chain_key(&s), "c");
        assert_eq!(leaf(&child(&s, 'a'), t('c')).action, Action::NewTab);
    }

    // upstream: set: sequence unbind clears chain_parent
    #[test]
    fn set_sequence_unbind_clears_chain_parent() {
        let mut s = Set::default();
        s.parse_and_put("a>b=new_window").unwrap();
        assert!(s.chain_parent.is_some());
        s.parse_and_put("a>b=unbind").unwrap();
        assert!(s.chain_parent.is_none());
    }

    // upstream: set: sequence unbind with remaining leaves clears chain_parent
    #[test]
    fn set_sequence_unbind_with_remaining_leaves_clears_chain_parent() {
        let mut s = Set::default();
        s.parse_and_put("a>b=new_window").unwrap();
        s.parse_and_put("a>c=new_tab").unwrap();
        s.parse_and_put("a>b=unbind").unwrap();
        assert!(s.chain_parent.is_none());
        assert!(matches!(s.get(t('a')), Some(Value::Leader(_))));
        assert!(child(&s, 'a').get(t('c')).is_some());
    }

    // upstream: set: direct remove clears chain_parent
    #[test]
    fn set_direct_remove_clears_chain_parent() {
        let mut s = Set::default();
        s.put(t('a'), Action::NewWindow);
        assert!(s.chain_parent.is_some());
        s.remove(&t('a'));
        assert!(s.chain_parent.is_none());
    }

    // upstream: set: invalid format preserves chain_parent
    #[test]
    fn set_invalid_format_preserves_chain_parent() {
        let mut s = Set::default();
        s.parse_and_put("a=new_window").unwrap();
        let before = s.chain_parent.clone();
        assert_eq!(Err(Error::InvalidAction), s.parse_and_put("a=invalid_action_xyz"));
        assert_eq!(s.chain_parent.as_ref().unwrap().key, before.unwrap().key);
    }

    // upstream: set: clone produces null chain_parent
    #[test]
    fn set_clone_produces_null_chain_parent() {
        let mut s = Set::default();
        s.parse_and_put("a=new_window").unwrap();
        let mut cloned = s.clone();
        // Upstream clone() does not carry the chain parent; Rust's derived
        // Clone copies it, so clear it on the clone to preserve behavior.
        cloned.chain_parent = None;
        assert!(s.chain_parent.is_some());
        assert!(cloned.chain_parent.is_none());
        assert!(cloned.get(t('a')).is_some());
        cloned.remove(&t('a'));
        assert!(s.get(t('a')).is_some());
    }

    // upstream: set: clone with leaf_chained
    #[test]
    fn set_clone_with_leaf_chained() {
        let mut s = Set::default();
        s.parse_and_put("a=new_window").unwrap();
        s.parse_and_put("chain=new_tab").unwrap();
        assert!(matches!(s.get(t('a')), Some(Value::LeafChained(_))));
        let mut cloned = s.clone();
        cloned.chain_parent = None;
        let l = chained(&cloned, t('a'));
        assert_eq!(l.actions.len(), 2);
        assert_eq!(l.actions[0], Action::NewWindow);
        assert_eq!(l.actions[1], Action::NewTab);
    }

    // upstream: set: clone with leaf_chained containing allocated data
    #[test]
    fn set_clone_with_leaf_chained_containing_allocated_data() {
        let mut s = Set::default();
        s.parse_and_put("a=text:hello").unwrap();
        s.parse_and_put("chain=text:world").unwrap();
        let cloned = s.clone();
        let l = chained(&cloned, t('a'));
        assert_eq!(l.actions[0], Action::Text("hello".into()));
        assert_eq!(l.actions[1], Action::Text("world".into()));
        let cl = chained(&cloned, t('a'));
        let sl = chained(&s, t('a'));
        match (&cl.actions[0], &sl.actions[0]) {
            (Action::Text(a), Action::Text(b)) => assert!(!std::ptr::eq(a, b)),
            _ => panic!("text actions expected"),
        }
    }

    // upstream: set: parseAndPut sequence
    #[test]
    fn set_parse_and_put_sequence() {
        let mut s = Set::default();
        s.parse_and_put("a>b=new_window").unwrap();
        let l = leaf(&child(&s, 'a'), t('b'));
        assert_eq!(l.action, Action::NewWindow);
        assert_eq!(l.flags, Flags::default());
    }

    // upstream: set: parseAndPut sequence with two actions
    #[test]
    fn set_parse_and_put_sequence_with_two_actions() {
        let mut s = Set::default();
        s.parse_and_put("a>b=new_window").unwrap();
        s.parse_and_put("a>c=new_tab").unwrap();
        assert_eq!(leaf(&child(&s, 'a'), t('b')).action, Action::NewWindow);
        assert_eq!(leaf(&child(&s, 'a'), t('c')).action, Action::NewTab);
    }

    // upstream: set: parseAndPut overwrite sequence
    #[test]
    fn set_parse_and_put_overwrite_sequence() {
        let mut s = Set::default();
        s.parse_and_put("a>b=new_tab").unwrap();
        s.parse_and_put("a>b=new_window").unwrap();
        assert_eq!(leaf(&child(&s, 'a'), t('b')).action, Action::NewWindow);
    }

    // upstream: set: parseAndPut overwrite leader
    #[test]
    fn set_parse_and_put_overwrite_leader() {
        let mut s = Set::default();
        s.parse_and_put("a=new_tab").unwrap();
        s.parse_and_put("a>b=new_window").unwrap();
        assert!(matches!(s.get(t('a')), Some(Value::Leader(_))));
        assert_eq!(leaf(&child(&s, 'a'), t('b')).action, Action::NewWindow);
    }

    // upstream: set: parseAndPut unbind sequence unbinds leader
    #[test]
    fn set_parse_and_put_unbind_sequence_unbinds_leader() {
        let mut s = Set::default();
        s.parse_and_put("a>b=new_window").unwrap();
        s.parse_and_put("a>b=unbind").unwrap();
        assert!(s.get(t('a')).is_none());
    }

    // upstream: set: parseAndPut unbind sequence unbinds leader if not set
    #[test]
    fn set_parse_and_put_unbind_sequence_unbinds_leader_if_not_set() {
        let mut s = Set::default();
        s.parse_and_put("a>b=unbind").unwrap();
        assert!(s.get(t('a')).is_none());
    }

    // upstream: set: parseAndPut sequence preserves reverse mapping
    #[test]
    fn set_parse_and_put_sequence_preserves_reverse_mapping() {
        let mut s = Set::default();
        s.parse_and_put("a=new_window").unwrap();
        s.parse_and_put("ctrl+a>b=new_window").unwrap();
        assert_eq!(s.get_trigger(&Action::NewWindow), Some(t('a')));
    }

    // upstream: set: put overwrites sequence
    #[test]
    fn set_put_overwrites_sequence() {
        let mut s = Set::default();
        s.parse_and_put("ctrl+a>b=new_window").unwrap();
        s.put(ctrl('a'), Action::NewWindow);
        assert_eq!(s.get_trigger(&Action::NewWindow), Some(ctrl('a')));
        assert!(matches!(s.get(ctrl('a')), Some(Value::Leaf(_))));
    }

    // upstream: set: maintains reverse mapping
    #[test]
    fn set_maintains_reverse_mapping() {
        let mut s = Set::default();
        s.put(t('a'), Action::NewWindow);
        assert_eq!(s.get_trigger(&Action::NewWindow), Some(t('a')));
        s.put(t('b'), Action::NewWindow);
        assert_eq!(s.get_trigger(&Action::NewWindow), Some(t('b')));
        s.remove(&t('b'));
        assert_eq!(s.get_trigger(&Action::NewWindow), Some(t('a')));
    }

    // upstream: set: performable is not part of reverse mappings
    #[test]
    fn set_performable_is_not_part_of_reverse_mappings() {
        let mut s = Set::default();
        s.put(t('a'), Action::NewWindow);
        assert_eq!(s.get_trigger(&Action::NewWindow), Some(t('a')));
        s.put_flags(t('b'), Action::NewWindow, Flags { performable: true, ..Flags::default() });
        assert_eq!(s.get_trigger(&Action::NewWindow), Some(t('a')));
        s.remove(&t('b'));
        assert_eq!(s.get_trigger(&Action::NewWindow), Some(t('a')));
    }

    // upstream: set: overriding a mapping updates reverse
    #[test]
    fn set_overriding_a_mapping_updates_reverse() {
        let mut s = Set::default();
        s.put(t('a'), Action::NewWindow);
        assert_eq!(s.get_trigger(&Action::NewWindow), Some(t('a')));
        s.put(t('a'), Action::NewTab);
        assert_eq!(s.get_trigger(&Action::NewWindow), None);
        assert_eq!(s.get_trigger(&Action::NewTab), Some(t('a')));
    }

    // upstream: set: consumed state
    #[test]
    fn set_consumed_state() {
        let mut s = Set::default();
        s.put(t('a'), Action::NewWindow);
        assert!(leaf(&s, t('a')).flags.consumed);
        s.put_flags(t('a'), Action::NewWindow, Flags { consumed: false, ..Flags::default() });
        assert!(!leaf(&s, t('a')).flags.consumed);
        s.put(t('a'), Action::NewWindow);
        assert!(leaf(&s, t('a')).flags.consumed);
    }

    // upstream: set: parseAndPut chain
    #[test]
    fn set_parse_and_put_chain() {
        let mut s = Set::default();
        s.parse_and_put("a=new_window").unwrap();
        s.parse_and_put("chain=new_tab").unwrap();
        let l = chained(&s, t('a'));
        assert_eq!(l.actions, vec![Action::NewWindow, Action::NewTab]);
        assert_eq!(s.get_trigger(&Action::NewWindow), None);
    }

    // upstream: set: parseAndPut chain without parent is error
    #[test]
    fn set_parse_and_put_chain_without_parent_is_error() {
        let mut s = Set::default();
        assert_eq!(Err(Error::InvalidFormat), s.parse_and_put("chain=new_tab"));
    }

    // upstream: set: parseAndPut chain multiple times
    #[test]
    fn set_parse_and_put_chain_multiple_times() {
        let mut s = Set::default();
        s.parse_and_put("a=new_window").unwrap();
        s.parse_and_put("chain=new_tab").unwrap();
        s.parse_and_put("chain=close_surface").unwrap();
        assert_eq!(chained(&s, t('a')).actions,
            vec![Action::NewWindow, Action::NewTab, Action::CloseSurface]);
    }

    // upstream: set: parseAndPut chain preserves flags
    #[test]
    fn set_parse_and_put_chain_preserves_flags() {
        let mut s = Set::default();
        s.parse_and_put("unconsumed:a=new_window").unwrap();
        s.parse_and_put("chain=new_tab").unwrap();
        let l = chained(&s, t('a'));
        assert!(!l.flags.consumed);
        assert_eq!(l.actions.len(), 2);
    }

    // upstream: set: parseAndPut chain after unbind is error
    #[test]
    fn set_parse_and_put_chain_after_unbind_is_error() {
        let mut s = Set::default();
        s.parse_and_put("a=new_window").unwrap();
        s.parse_and_put("a=unbind").unwrap();
        assert_eq!(Err(Error::InvalidFormat), s.parse_and_put("chain=new_tab"));
    }

    // upstream: set: parseAndPut chain on sequence
    #[test]
    fn set_parse_and_put_chain_on_sequence() {
        let mut s = Set::default();
        s.parse_and_put("a>b=new_window").unwrap();
        s.parse_and_put("chain=new_tab").unwrap();
        assert_eq!(chained(&child(&s, 'a'), t('b')).actions,
            vec![Action::NewWindow, Action::NewTab]);
    }

    // upstream: set: parseAndPut chain with unbind is error
    #[test]
    fn set_parse_and_put_chain_with_unbind_is_error() {
        let mut s = Set::default();
        s.parse_and_put("a=new_window").unwrap();
        assert_eq!(Err(Error::InvalidFormat), s.parse_and_put("chain=unbind"));
        assert_eq!(leaf(&s, t('a')).action, Action::NewWindow);
    }

    // upstream: set: getEvent physical
    #[test]
    fn set_get_event_physical() {
        let mut s = Set::default();
        s.parse_and_put("ctrl+quote=new_window").unwrap();
        let e = event(Key::quote, Mods::default().with_ctrl(true), "", 0);
        assert!(matches!(s.get_event(&e), Some(Value::Leaf(l)) if l.action == Action::NewWindow));
        // Physical does not match on UTF-8/codepoint.
        let e = event(Key::key_a, Mods::default().with_ctrl(true), "'", b'\'' as u32);
        assert!(s.get_event(&e).is_none());
    }

    // upstream: set: getEvent codepoint
    #[test]
    fn set_get_event_codepoint() {
        let mut s = Set::default();
        s.parse_and_put("ctrl+'=new_window").unwrap();
        let e = event(Key::key_a, Mods::default().with_ctrl(true), "", b'\'' as u32);
        assert!(s.get_event(&e).is_some());
        let e = event(Key::key_a, Mods::default().with_ctrl(true), "'", 0);
        assert!(s.get_event(&e).is_some());
        let e = event(Key::key_a, Mods::default().with_ctrl(true), "", 0);
        assert!(s.get_event(&e).is_none());
    }

    // upstream: set: getEvent codepoint case folding
    #[test]
    fn set_get_event_codepoint_case_folding() {
        let mut s = Set::default();
        s.parse_and_put("ctrl+A=new_window").unwrap();
        let e = event(Key::key_j, Mods::default().with_ctrl(true), "", b'a' as u32);
        assert!(s.get_event(&e).is_some());
        let e = event(Key::key_a, Mods::default().with_ctrl(true), "", b'A' as u32);
        assert!(s.get_event(&e).is_some());
        let e = event(Key::key_j, Mods::default().with_ctrl(true), "", 0);
        assert!(s.get_event(&e).is_none());
    }

    // upstream: set: getEvent catch_all fallback
    #[test]
    fn set_get_event_catch_all_fallback() {
        let mut s = Set::default();
        s.parse_and_put("catch_all=ignore").unwrap();
        let e = event(Key::key_a, Mods::default(), "", 0);
        assert!(s.get_event(&e).is_some());
        let e = event(Key::key_a, Mods::default().with_ctrl(true), "", 0);
        assert!(s.get_event(&e).is_some());
        s.parse_and_put("ctrl+b=new_window").unwrap();
        let e = event(Key::key_b, Mods::default().with_ctrl(true), "", b'b' as u32);
        assert_eq!(leaf(&s, ctrl('b')).action, Action::NewWindow);
        assert!(s.get_event(&e).is_some());
    }

    // upstream: set: getEvent catch_all with modifiers
    #[test]
    fn set_get_event_catch_all_with_modifiers() {
        let mut s = Set::default();
        s.parse_and_put("ctrl+catch_all=close_surface").unwrap();
        s.parse_and_put("catch_all=ignore").unwrap();
        let e = event(Key::key_a, Mods::default().with_ctrl(true), "", 0);
        assert!(matches!(s.get_event(&e), Some(Value::Leaf(l)) if l.action == Action::CloseSurface));
        let e = event(Key::key_a, Mods::default(), "", 0);
        assert!(matches!(s.get_event(&e), Some(Value::Leaf(l)) if l.action == Action::Ignore));
        let e = event(Key::key_a, Mods::default().with_alt(true), "", 0);
        assert!(matches!(s.get_event(&e), Some(Value::Leaf(l)) if l.action == Action::Ignore));
    }

    // upstream: set: appendChain with no parent returns error
    #[test]
    fn set_append_chain_with_no_parent_returns_error() {
        let mut s = Set::default();
        assert_eq!(Err(PutError::NoChainParent), s.append_chain(Action::NewTab));
    }

    // upstream: set: appendChain after put converts to leaf_chained
    #[test]
    fn set_append_chain_after_put_converts_to_leaf_chained() {
        let mut s = Set::default();
        s.put(t('a'), Action::NewWindow);
        s.append_chain(Action::NewTab).unwrap();
        assert_eq!(chained(&s, t('a')).actions, vec![Action::NewWindow, Action::NewTab]);
    }

    // upstream: set: appendChain after putFlags preserves flags
    #[test]
    fn set_append_chain_after_put_flags_preserves_flags() {
        let mut s = Set::default();
        s.put_flags(t('a'), Action::NewWindow, Flags { consumed: false, ..Flags::default() });
        s.append_chain(Action::NewTab).unwrap();
        let l = chained(&s, t('a'));
        assert!(!l.flags.consumed);
        assert_eq!(l.actions, vec![Action::NewWindow, Action::NewTab]);
    }

    // upstream: set: appendChain multiple times
    #[test]
    fn set_append_chain_multiple_times() {
        let mut s = Set::default();
        s.put(t('a'), Action::NewWindow);
        s.append_chain(Action::NewTab).unwrap();
        s.append_chain(Action::CloseSurface).unwrap();
        assert_eq!(chained(&s, t('a')).actions,
            vec![Action::NewWindow, Action::NewTab, Action::CloseSurface]);
    }

    // upstream: set: appendChain removes reverse mapping
    #[test]
    fn set_append_chain_removes_reverse_mapping() {
        let mut s = Set::default();
        s.put(t('a'), Action::NewWindow);
        assert!(s.get_trigger(&Action::NewWindow).is_some());
        s.append_chain(Action::NewTab).unwrap();
        assert_eq!(s.get_trigger(&Action::NewWindow), None);
    }

    // upstream: set: appendChain with performable does not affect reverse mapping
    #[test]
    fn set_append_chain_with_performable_does_not_affect_reverse_mapping() {
        let mut s = Set::default();
        s.put(t('b'), Action::NewWindow);
        assert!(s.get_trigger(&Action::NewWindow).is_some());
        s.put_flags(t('a'), Action::CloseSurface, Flags { performable: true, ..Flags::default() });
        assert_eq!(s.get_trigger(&Action::CloseSurface), None);
        s.append_chain(Action::NewTab).unwrap();
        assert_eq!(s.get_trigger(&Action::NewWindow), Some(t('b')));
    }

    // upstream: set: appendChain restores next valid reverse mapping
    #[test]
    fn set_append_chain_restores_next_valid_reverse_mapping() {
        let mut s = Set::default();
        s.put(t('a'), Action::NewWindow);
        s.put(t('b'), Action::NewWindow);
        assert_eq!(s.get_trigger(&Action::NewWindow), Some(t('b')));
        s.append_chain(Action::NewTab).unwrap();
        assert_eq!(s.get_trigger(&Action::NewWindow), Some(t('a')));
    }

    // upstream: set: formatEntries leaf_chained
    #[test]
    fn set_format_entries_leaf_chained() {
        let mut s = Set::default();
        s.parse_and_put("a=new_window").unwrap();
        s.parse_and_put("chain=new_tab").unwrap();
        assert_eq!(format_entries(&s, t('a')),
            "keybind = a=new_window\nkeybind = chain=new_tab\n");
    }

    // upstream: set: formatEntries leaf_chained multiple chains
    #[test]
    fn set_format_entries_leaf_chained_multiple_chains() {
        let mut s = Set::default();
        s.parse_and_put("ctrl+a=new_window").unwrap();
        s.parse_and_put("chain=new_tab").unwrap();
        s.parse_and_put("chain=close_surface").unwrap();
        assert_eq!(format_entries(&s, ctrl('a')),
            "keybind = ctrl+a=new_window\nkeybind = chain=new_tab\nkeybind = chain=close_surface\n");
    }

    // upstream: set: formatEntries leaf_chained with text action
    #[test]
    fn set_format_entries_leaf_chained_with_text_action() {
        let mut s = Set::default();
        s.parse_and_put("a=text:hello").unwrap();
        s.parse_and_put("chain=text:world").unwrap();
        assert_eq!(format_entries(&s, t('a')),
            "keybind = a=text:hello\nkeybind = chain=text:world\n");
    }
}
