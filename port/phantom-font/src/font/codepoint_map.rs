// SPDX-License-Identifier: MIT
// Upstream: src/font/CodepointMap.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Codepoint-to-descriptor map. Later entries take priority over earlier ones.

use crate::font::discovery::Descriptor;

#[derive(Debug, Clone)]
pub struct Entry {
    /// Inclusive Unicode codepoint range. Asserts range[0] <= range[1].
    pub range: [u32; 2],
    pub descriptor: Descriptor,
}

#[derive(Debug, Default)]
pub struct CodepointMap {
    pub list: Vec<Entry>,
}

impl CodepointMap {
    pub fn add(&mut self, entry: Entry) {
        debug_assert!(entry.range[0] <= entry.range[1]);
        self.list.push(entry);
    }

    /// Get a descriptor for a codepoint. Scans in reverse so later entries win.
    pub fn get(&self, cp: u32) -> Option<&Descriptor> {
        self.list
            .iter()
            .rev()
            .find(|entry| entry.range[0] <= cp && cp <= entry.range[1])
            .map(|entry| &entry.descriptor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream: test "codepointmap"
    #[test]
    fn codepointmap() {
        let mut m = CodepointMap::default();
        assert!(m.get(1).is_none());
        m.add(Entry {
            range: [1, 1],
            descriptor: Descriptor {
                family: Some("A".into()),
                ..Default::default()
            },
        });
        assert_eq!("A", m.get(1).unwrap().family.as_deref().unwrap());
        m.add(Entry {
            range: [1, 2],
            descriptor: Descriptor {
                family: Some("B".into()),
                ..Default::default()
            },
        });
        assert_eq!("B", m.get(1).unwrap().family.as_deref().unwrap());
        assert!(m.get(0).is_none());
        assert!(m.get(3).is_none());
        m.add(Entry {
            range: [3, 4],
            descriptor: Descriptor {
                family: Some("C".into()),
                ..Default::default()
            },
        });
        m.add(Entry {
            range: [5, 6],
            descriptor: Descriptor {
                family: Some("D".into()),
                ..Default::default()
            },
        });
        assert_eq!("C", m.get(3).unwrap().family.as_deref().unwrap());
        assert_eq!("B", m.get(1).unwrap().family.as_deref().unwrap());
    }
}
