// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/synthetic/cli/Ascii.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Synthetic ASCII CLI generator (upstream `cli/Ascii.zig`).

use std::sync::LazyLock;

use crate::bytes::{generate_alphabet, Bytes};
use crate::prng::Random;
use crate::writer::{Error, Writer};

#[derive(Debug, Clone, Default)]
pub struct Options {
    /// When nonzero, emit lines whose printable length is uniformly
    /// distributed in `[line_min, line_max]`, each terminated by CR LF.
    pub line_min: usize,
    pub line_max: usize,
}

fn check_ascii_alphabet(c: u8) -> bool {
    c != b' ' && c.is_ascii_graphic()
}

pub static ASCII_ALPHABET: LazyLock<Vec<u8>> =
    LazyLock::new(|| generate_alphabet(check_ascii_alphabet));

#[derive(Debug, Clone)]
pub struct Ascii {
    pub opts: Options,
}

impl Ascii {
    pub fn create(opts: Options) -> Ascii {
        Ascii { opts }
    }

    pub fn destroy(self) {}

    pub fn run(&self, writer: &mut dyn Writer, rand: Random) -> Result<(), Error> {
        let line_max = self.opts.line_min.max(self.opts.line_max);
        let lines = line_max > 0;
        let gen = Bytes {
            rand,
            alphabet: Some(ASCII_ALPHABET.as_slice()),
            min_len: if lines { self.opts.line_min.max(1) } else { 1024 },
            max_len: if lines { line_max } else { 1024 },
        };

        loop {
            if write_chunk(&gen, writer, lines).is_err() {
                return Ok(()); // WriteFailed (fixed buffer full) or BrokenPipe
            }
        }
    }
}

fn write_chunk(gen: &Bytes, writer: &mut dyn Writer, lines: bool) -> Result<(), Error> {
    let _ = gen.write(writer)?;
    if lines {
        writer.write_all(b"\r\n")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::writer::FixedWriter;

    // Upstream bare-identifier test: Ascii.
    #[test]
    fn ascii() {
        let impl_ = Ascii::create(Options::default());
        let rand = Random::init(1);
        let mut buf = [0u8; 1024];
        let mut writer = FixedWriter::new(&mut buf);
        impl_.run(&mut writer, rand).unwrap();
    }

    // Upstream test: "Ascii lines".
    #[test]
    fn ascii_lines() {
        let impl_ = Ascii::create(Options { line_min: 5, line_max: 20 });
        let rand = Random::init(1);
        let mut buf = [0u8; 1024];
        let mut writer = FixedWriter::new(&mut buf);
        impl_.run(&mut writer, rand).unwrap();

        let lines: Vec<&[u8]> = writer.buffered().split(|b| *b == b'\r').collect();
        // Mirror Zig splitSequence by "\r\n" and the `it.rest().len() == 0`
        // early break that skips the final, possibly truncated line.
        let mut parts: Vec<&[u8]> = Vec::new();
        let data = writer.buffered();
        let sep = b"\r\n";
        let mut start = 0;
        while let Some(rel) = find_subslice(&data[start..], sep) {
            parts.push(&data[start..start + rel]);
            start += rel + sep.len();
        }
        parts.push(&data[start..]);
        for (i, line) in parts.iter().enumerate() {
            if i + 1 == parts.len() {
                break;
            }
            assert!(line.len() >= 5);
            assert!(line.len() <= 20);
        }
        let _ = lines;
    }

    #[cfg(test)]
    fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
        if needle.is_empty() || haystack.len() < needle.len() {
            return None;
        }
        (0..=haystack.len() - needle.len())
            .find(|&i| &haystack[i..i + needle.len()] == needle)
    }
}
