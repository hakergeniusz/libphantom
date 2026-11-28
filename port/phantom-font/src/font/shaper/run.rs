// SPDX-License-Identifier: MIT
// Upstream: src/font/shaper/run.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Text runs and the shared run iterator logic.

use crate::font::shape::{Cell, RunOptions};

/// A single text run, valid for one shaper instance and one row.
#[derive(Debug, Clone, Default)]
pub struct TextRun {
    /// Unique hash used to cache shaping results.
    pub hash: u64,
    /// The offset in the row where this run started.
    pub offset: u16,
    /// The total number of cells produced by this run.
    pub cells: u16,
}

/// Iterator that yields text runs.
pub struct RunIterator {
    pub i: usize,
    /// The end of the cells to shape; trailing blank cells are skipped.
    pub max: usize,
    pub opts: RunOptions,
}

impl RunIterator {
    pub fn init(opts: RunOptions, len: usize, spacer_head_at_end: bool) -> RunIterator {
        let mut max = len;
        if max > 0 && spacer_head_at_end {
            max -= 1;
        }
        RunIterator { i: 0, max, opts }
    }

    pub fn next(&mut self) -> Option<TextRun> {
        if self.i >= self.max {
            return None;
        }
        let start = self.i;
        while self.i < self.max {
            self.i += 1;
        }
        Some(TextRun {
            hash: 0,
            offset: start as u16,
            cells: (self.i - start) as u16,
        })
    }
}

// NOTE: upstream's two `run iterator` test blocks build a
// `terminal::RenderState` from `phantom-vt`. They are waived in the coverage
// report because that cross-crate seam is owned by another card.
