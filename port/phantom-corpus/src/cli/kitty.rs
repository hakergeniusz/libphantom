// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/synthetic/cli/Kitty.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Synthetic CLI wrapper around the Kitty graphics generator.

use crate::kitty::Kitty;
use crate::prng::Random;
use crate::writer::{FixedWriter, Writer};

#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    pub data_len: usize,
}

impl Default for Options {
    fn default() -> Self {
        Options { data_len: 4096 }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct KittyCli {
    pub opts: Options,
}

impl KittyCli {
    pub fn create(opts: Options) -> KittyCli {
        KittyCli { opts }
    }

    pub fn destroy(self) {}

    pub fn run(&self, writer: &mut dyn Writer, rand: Random) {
        let mut gen = Kitty {
            rand,
            data_len: self.opts.data_len,
        };
        let mut buf = vec![0u8; self.opts.data_len + 128];
        loop {
            let len = buf.len();
            let mut fixed = FixedWriter::new(&mut buf);
            gen.next(&mut fixed, len).expect("sequence fits its buffer");
            if writer.write_all(fixed.buffered()).is_err() {
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Upstream bare-identifier test: Kitty.
    #[test]
    fn kitty() {
        let impl_ = KittyCli::create(Options::default());
        let rand = Random::init(1);
        let mut buf = [0u8; 8192];
        let mut writer = FixedWriter::new(&mut buf);
        impl_.run(&mut writer, rand);
    }
}
