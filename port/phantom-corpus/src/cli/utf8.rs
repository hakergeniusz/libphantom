// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/synthetic/cli/Utf8.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Synthetic CLI wrapper around the UTF-8 generator.

use crate::prng::Random;
use crate::utf8::Utf8;
use crate::writer::{Error, Writer};

#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    pub seed: Option<u64>,
    pub weight_one: f64,
    pub weight_two: f64,
    pub weight_three: f64,
    pub weight_four: f64,
    pub ascii_printable_only: bool,
    pub invalid_rate: f64,
    pub weight_wide: f64,
    pub space_rate: f64,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            seed: None,
            weight_one: 1.0,
            weight_two: 1.0,
            weight_three: 1.0,
            weight_four: 1.0,
            ascii_printable_only: false,
            invalid_rate: 0.0,
            weight_wide: 0.0,
            space_rate: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidValue;

#[derive(Debug, Clone, PartialEq)]
pub struct Utf8Cli {
    pub opts: Options,
}

impl Utf8Cli {
    pub fn create(opts: Options) -> Result<Utf8Cli, InvalidValue> {
        if !(0.0..=1.0).contains(&opts.invalid_rate) {
            return Err(InvalidValue);
        }
        if !(0.0..=1.0).contains(&opts.space_rate) {
            return Err(InvalidValue);
        }
        let weights = [
            opts.weight_wide,
            opts.weight_one,
            opts.weight_two,
            opts.weight_three,
            opts.weight_four,
        ];
        let mut weight_sum: f64 = 0.0;
        for weight in weights {
            if weight < 0.0 {
                return Err(InvalidValue);
            }
            weight_sum += weight;
        }
        if weight_sum <= 0.0 {
            return Err(InvalidValue);
        }
        Ok(Utf8Cli { opts })
    }

    pub fn destroy(self) {}

    pub fn run(&self, writer: &mut dyn Writer, rand: Random) -> Result<(), Error> {
        let gen_rand = match self.opts.seed {
            Some(seed) => Random::init(seed),
            None => rand,
        };
        let mut gen = Utf8 {
            rand: gen_rand,
            min_len: 1,
            max_len: usize::MAX,
            p_length: [
                self.opts.weight_one,
                self.opts.weight_two,
                self.opts.weight_three,
                self.opts.weight_four,
            ],
            ascii_printable_only: self.opts.ascii_printable_only,
            invalid_rate: self.opts.invalid_rate,
            p_wide: self.opts.weight_wide,
            space_rate: self.opts.space_rate,
        };

        loop {
            if gen.next(writer, 1024).is_err() {
                return Ok(());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::writer::FixedWriter;

    // Upstream bare-identifier test: Utf8.
    #[test]
    fn utf8() {
        let impl_ = Utf8Cli::create(Options { seed: Some(1), ..Options::default() }).unwrap();
        let rand = Random::init(1);
        let mut buf = [0u8; 1024];
        let mut writer = FixedWriter::new(&mut buf);
        impl_.run(&mut writer, rand).unwrap();
        assert_eq!(1024, writer.buffered().len());
    }

    // Upstream test: "Utf8 wide only".
    #[test]
    fn utf8_wide_only() {
        let impl_ = Utf8Cli::create(Options {
            seed: Some(1),
            weight_one: 0.0,
            weight_two: 0.0,
            weight_three: 0.0,
            weight_four: 0.0,
            weight_wide: 1.0,
            space_rate: 0.3,
            ..Options::default()
        })
        .unwrap();
        let mut buf = [0u8; 1024];
        let mut writer = FixedWriter::new(&mut buf);
        impl_.run(&mut writer, Random::init(1)).unwrap();
        assert_eq!(1024, writer.buffered().len());
        assert_eq!(
            Err(InvalidValue),
            Utf8Cli::create(Options { space_rate: 2.0, ..Options::default() })
        );
    }
}
