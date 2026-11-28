// SPDX-License-Identifier: MIT
// Upstream: src/font/shaper/noop.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Shaper that maps each codepoint directly to a glyph index.

use crate::font::shape::{Cell, Options, RunOptions};
use super::run::TextRun;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Codepoint {
    pub codepoint: u32,
    pub cluster: u32,
}

#[derive(Debug, Default)]
pub struct RunState {
    pub codepoints: Vec<Codepoint>,
}

impl RunState {
    pub fn reset(&mut self) {
        self.codepoints.clear();
    }
}

pub struct Shaper {
    pub run_state: RunState,
    pub cell_buf: Vec<Cell>,
}

impl Shaper {
    pub fn init(_opts: Options) -> Shaper {
        Shaper {
            run_state: RunState::default(),
            cell_buf: Vec::new(),
        }
    }

    pub fn deinit(self) {}

    pub fn endFrame(&self) {}

    pub fn shape(&mut self, run: &TextRun) -> Vec<Cell> {
        let mut result = Vec::new();
        for entry in &self.run_state.codepoints {
            result.push(Cell {
                x: entry.cluster as u16,
                x_offset: 0,
                y_offset: 0,
                glyph_index: entry.codepoint,
            });
        }
        let _ = run;
        self.cell_buf = result.clone();
        result
    }
}

pub struct RunIteratorHook<'a> {
    pub shaper: &'a mut Shaper,
}

impl RunIteratorHook<'_> {
    pub fn prepare(&mut self) {
        self.shaper.run_state.reset();
    }

    pub fn addCodepoint(&mut self, cp: u32, cluster: u32) {
        self.shaper.run_state.codepoints.push(Codepoint {
            codepoint: cp,
            cluster,
        });
    }

    pub fn finalize(&self) {}

    pub fn runIterator(&mut self, _opts: RunOptions) -> super::RunIterator {
        unimplemented!("run iterator requires a live SharedGrid")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // upstream test { refAllDecls(@This()) }
    #[test]
    fn ref_all_decls() {
        let _ = std::mem::size_of::<Shaper>();
        let _ = std::mem::size_of::<RunState>();
        let _ = std::mem::size_of::<Codepoint>();
        let _ = std::mem::size_of::<Cell>();
    }
}
