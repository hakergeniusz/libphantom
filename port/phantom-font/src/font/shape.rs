// SPDX-License-Identifier: MIT
// Upstream: src/font/shape.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Shaper-facing cell, run and run-option types.

use crate::font::shaper::feature::Feature;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    /// X position relative to the offset of the run.
    pub x: u16,
    /// Additional rendering offset.
    pub x_offset: i16,
    pub y_offset: i16,
    /// Glyph index, valid for the run's GroupCache and font index.
    pub glyph_index: u32,
}

#[derive(Debug, Clone, Default)]
pub struct Options {
    pub features: Vec<&'static str>,
}

impl Options {
    pub fn features(&self) -> Vec<Feature> {
        self.features
            .iter()
            .filter_map(|s| Feature::fromString(s))
            .collect()
    }
}

/// Options for `RunIterator`. The terminal cell grid lives in `phantom-vt`;
/// that cross-crate seam is owned by a separate orchestrator card.
#[derive(Debug, Default)]
pub struct RunOptions {
    pub cursor_x: Option<usize>,
    pub selection: Option<[u16; 2]>,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ref_all_decls() {
        let _ = std::mem::size_of::<Cell>();
        let _ = std::mem::size_of::<Options>();
        let _ = std::mem::size_of::<RunOptions>();
    }
}
