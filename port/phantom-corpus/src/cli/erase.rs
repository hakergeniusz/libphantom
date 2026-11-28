// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/synthetic/cli/Erase.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Generates a stream that clears and redraws the screen repeatedly.

use crate::cli::ascii::ASCII_ALPHABET;
use crate::bytes::Bytes;
use crate::prng::Random;
use crate::writer::{Error, Writer};

#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    pub seed: Option<u64>,
    pub text_min: usize,
    pub text_max: usize,
    pub erase_rate: f64,
    pub scroll_clear: bool,
    pub line_clears: usize,
    pub rows: u16,
    pub cols: u16,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            seed: None,
            text_min: 5,
            text_max: 10,
            erase_rate: 1.0,
            scroll_clear: false,
            line_clears: 0,
            rows: 24,
            cols: 80,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidValue;

#[derive(Debug, Clone, PartialEq)]
pub struct Erase {
    pub opts: Options,
}

impl Erase {
    pub fn create(opts: Options) -> Result<Erase, InvalidValue> {
        if opts.text_min == 0 {
            return Err(InvalidValue);
        }
        if !(0.0..=1.0).contains(&opts.erase_rate) {
            return Err(InvalidValue);
        }
        if opts.rows == 0 || opts.cols == 0 {
            return Err(InvalidValue);
        }
        Ok(Erase { opts })
    }

    pub fn destroy(self) {}

    pub fn run(&self, writer: &mut dyn Writer, rand: Random) -> Result<(), Error> {
        let gen_rand = match self.opts.seed {
            Some(seed) => Random::init(seed),
            None => rand,
        };

        let text = Bytes {
            rand: gen_rand.clone(),
            alphabet: Some(ASCII_ALPHABET.as_slice()),
            min_len: self.opts.text_min,
            max_len: self.opts.text_min.max(self.opts.text_max),
        };

        loop {
            if self.write_iteration(writer, &gen_rand, &text).is_err() {
                return Ok(()); // stdout closed or fixed buffer full
            }
        }
    }

    fn write_iteration(
        &self,
        writer: &mut dyn Writer,
        rand: &Random,
        text: &Bytes,
    ) -> Result<(), Error> {
        if rand.float64() >= self.opts.erase_rate {
            let _ = text.write(writer)?;
            writer.write_all(b"\r\n")?;
            return Ok(());
        }

        let row = rand.int_range_at_most_biased(16, 1, self.opts.rows as u64);
        let col = rand.int_range_at_most_biased(16, 1, self.opts.cols as u64);

        writer.write_all(if self.opts.scroll_clear { b"\x1b[22J" } else { b"\x1b[2J" })?;
        for i in 0..self.opts.line_clears {
            let clear_row = rand.int_range_at_most_biased(16, 1, self.opts.rows as u64);
            if i % 2 == 0 {
                writer.write_fmt(format_args!("\x1b[{};1H\x1b[2K", clear_row))?;
            } else {
                let clear_col = rand.int_range_at_most_biased(16, 1, self.opts.cols as u64);
                writer.write_fmt(format_args!("\x1b[{};{}H\x1b[K", clear_row, clear_col))?;
            }
        }
        writer.write_all(b"\x1b[H")?;
        let _ = text.write(writer)?;
        writer.write_fmt(format_args!("\x1b[{};{}H", row, col))?;
        let _ = text.write(writer)?;
        writer.write_fmt(format_args!("\x1b[2K\x1b[{};1H\x1b[31m", row))?;
        let _ = text.write(writer)?;
        writer.write_all(b"\x1b[0m\r\n")?;
        Ok(())
    }
}

#[cfg(test)]
fn count(haystack: &[u8], needle: &[u8]) -> usize {
    if needle.is_empty() {
        return 0;
    }
    haystack
        .windows(needle.len())
        .filter(|w| *w == needle)
        .count()
}

#[cfg(test)]
fn split_sequence<'a>(data: &'a [u8], sep: &[u8]) -> Vec<&'a [u8]> {
    let mut parts = Vec::new();
    let mut start = 0;
    while let Some(rel) = find_subslice(&data[start..], sep) {
        parts.push(&data[start..start + rel]);
        start += rel + sep.len();
    }
    parts.push(&data[start..]);
    parts
}

#[cfg(test)]
fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    (0..=haystack.len() - needle.len())
        .find(|&i| &haystack[i..i + needle.len()] == needle)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prng::Prng;
    use crate::writer::FixedWriter;

    // Upstream bare-identifier test: Erase.
    #[test]
    fn erase() {
        let impl_ = Erase::create(Options { seed: Some(1), ..Options::default() }).unwrap();
        let rand = Random::init(1);
        let mut buf = [0u8; 4096];
        let mut writer = FixedWriter::new(&mut buf);
        impl_.run(&mut writer, rand).unwrap();
        let output = writer.buffered();

        assert!(output.starts_with(b"\x1b[2J\x1b[H"));
        let erases = count(output, b"\x1b[2J");
        let lines = count(output, b"\r\n");
        assert!(erases > 1);
        assert_eq!(erases, count(output, b"\x1b[2J\x1b[H"));
        assert!(erases == lines || erases == lines + 1);
        assert!(find_subslice(output, b"\x1b[22J").is_none());
        let _ = Prng::init(1);
    }

    // Upstream test: "Erase scroll clear and erase rate".
    #[test]
    fn erase_scroll_clear_and_erase_rate() {
        let impl_ = Erase::create(Options {
            seed: Some(1),
            erase_rate: 0.25,
            scroll_clear: true,
            ..Options::default()
        })
        .unwrap();
        let rand = Random::init(1);
        let mut buf = [0u8; 16384];
        let mut writer = FixedWriter::new(&mut buf);
        impl_.run(&mut writer, rand).unwrap();
        let output = writer.buffered();

        let erases = count(output, b"\x1b[22J");
        let lines = count(output, b"\r\n");
        assert!(erases > 0);
        assert!(erases < lines);
        assert!(find_subslice(output, b"\x1b[2J").is_none());
    }

    // Upstream test: "Erase line clears".
    #[test]
    fn erase_line_clears() {
        let impl_ = Erase::create(Options {
            seed: Some(1),
            line_clears: 4,
            rows: 80,
            cols: 120,
            ..Options::default()
        })
        .unwrap();
        let rand = Random::init(1);
        let mut buf = [0u8; 16384];
        let mut writer = FixedWriter::new(&mut buf);
        impl_.run(&mut writer, rand).unwrap();
        let output = writer.buffered();

        let it = split_sequence(output, b"\x1b[2J");
        assert_eq!(0, it[0].len());
        let mut iterations: usize = 0;
        for (idx, iter) in it.iter().enumerate() {
            if idx == 0 {
                continue;
            }
            // Zig's `it.peek() == null` skips the final truncated segment.
            if idx + 1 == it.len() {
                break;
            }
            iterations += 1;
            let home = find_subslice(iter, b"\x1b[H").unwrap();
            let clears = &iter[..home];
            assert_eq!(2, count(clears, b"\x1b[2K"));
            assert_eq!(2, count(clears, b"H\x1b[K"));
            assert_eq!(4, count(clears, b"H"));
            assert_eq!(1, count(&iter[home..], b"\x1b[2K"));
        }
        assert!(iterations > 1);
    }

    // Upstream test: "Erase invalid options".
    #[test]
    fn erase_invalid_options() {
        assert_eq!(
            Err(InvalidValue),
            Erase::create(Options { text_min: 0, ..Options::default() })
        );
        assert_eq!(
            Err(InvalidValue),
            Erase::create(Options { erase_rate: 1.5, ..Options::default() })
        );
        assert_eq!(
            Err(InvalidValue),
            Erase::create(Options { rows: 0, ..Options::default() })
        );
    }
}
