// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/synthetic/cli/Osc.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Synthetic CLI wrapper around the OSC generator.

use crate::osc::Osc;
use crate::prng::Random;
use crate::writer::{FixedWriter, Writer};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Style {
    /// Write all OSC data, including ESC ] and ST for end-to-end tests.
    Streaming,
    /// Only data, prefixed with a length, for testing just the OSC parser.
    Parser,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    pub p_valid: f64,
    pub style: Style,
}

impl Default for Options {
    fn default() -> Self {
        Options { p_valid: 0.5, style: Style::Streaming }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct OscCli {
    pub opts: Options,
}

impl OscCli {
    pub fn create(opts: Options) -> OscCli {
        OscCli { opts }
    }

    pub fn destroy(self) {}

    pub fn run(&self, writer: &mut dyn Writer, rand: Random) {
        let mut gen = Osc {
            rand,
            p_valid: self.opts.p_valid,
            ..Osc::default()
        };
        let mut buf = [0u8; 1024];
        let len = buf.len();
        loop {
            let mut fixed = FixedWriter::new(&mut buf);
            if gen.next(&mut fixed, len).is_err() {
                return;
            }
            let data = fixed.buffered();
            let result = match self.opts.style {
                Style::Streaming => writer.write_all(data),
                Style::Parser => {
                    let inner_len = data.len() - 3;
                    writer
                        .write_all(&(inner_len as usize).to_le_bytes())
                        .and_then(|_| writer.write_all(&data[2..data.len() - 1]))
                }
            };
            if result.is_err() {
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Upstream bare-identifier test: Osc.
    #[test]
    fn osc() {
        let impl_ = OscCli::create(Options::default());
        let rand = Random::init(1);
        let mut buf = [0u8; 1024];
        let mut writer = FixedWriter::new(&mut buf);
        impl_.run(&mut writer, rand);
    }
}
