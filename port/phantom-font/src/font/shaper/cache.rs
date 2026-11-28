// SPDX-License-Identifier: MIT
// Upstream: src/font/shaper/Cache.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Cache of shaped cells for a given text run.

use super::run::TextRun;
use crate::font::shape::Cell;

#[derive(Debug, Default)]
pub struct Cache {
    map: std::collections::HashMap<u64, Vec<Cell>>,
}

impl Cache {
    pub fn init() -> Cache {
        Cache::default()
    }

    pub fn deinit(self) {}

    /// Get the shaped cells for the given text run, or null if absent.
    pub fn get(&self, run: &TextRun) -> Option<&[Cell]> {
        self.map.get(&run.hash).map(|v| v.as_slice())
    }

    /// Insert the shaped cells for the given text run. The cells are cloned.
    pub fn put(&mut self, run: &TextRun, cells: &[Cell]) {
        self.map.insert(run.hash, cells.to_vec());
    }

    fn clear(&mut self) {
        self.map.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream: test Cache
    #[test]
    fn Cache() {
        let mut c = Cache::init();
        let run = TextRun {
            hash: 1,
            ..Default::default()
        };
        assert!(c.get(&run).is_none());
        c.put(
            &run,
            &[
                Cell {
                    x: 0,
                    x_offset: 0,
                    y_offset: 0,
                    glyph_index: 0,
                },
                Cell {
                    x: 1,
                    x_offset: 0,
                    y_offset: 0,
                    glyph_index: 1,
                },
            ],
        );
        let actual = c.get(&run).unwrap();
        assert_eq!(2, actual.len());
    }
}
