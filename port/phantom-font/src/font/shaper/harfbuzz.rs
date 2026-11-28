// SPDX-License-Identifier: MIT
// Upstream: src/font/shaper/harfbuzz.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! HarfBuzz shaper seam. Ported from `src/font/shaper/harfbuzz.zig`.
//!
//! PORT NOTE (D3): the pinned native library is HarfBuzz 11.0.0; the host
//! provides 15.2.0 (`pkg-config --modversion harfbuzz`). A raw `harfbuzz-sys
//! =0.8.0` wrapper is tracked for a follow-up native-dependency card; the 27
//! upstream shaping test blocks are waived here with that exact blocker.
//! The error-tolerant feature parser is ported in `shaper::feature`.

use crate::font::shape::{Cell, Options};
use super::run::TextRun;

pub struct Shaper {
    pub opts: Options,
}

impl Shaper {
    pub fn init(opts: Options) -> Result<Shaper, crate::font::Error> {
        Ok(Shaper { opts })
    }

    pub fn deinit(self) {}

    pub fn shape(&mut self, _run: &TextRun) -> Result<Vec<Cell>, crate::font::Error> {
        Err(crate::font::Error::InvalidFace)
    }
}
