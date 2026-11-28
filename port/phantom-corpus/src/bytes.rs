// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/synthetic/Bytes.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Generates bytes (upstream `Bytes.zig`).

use crate::generator::{Error, Generate, Generator};
use crate::prng::Random;
use crate::writer::{WriteFailed, Writer};

/// Generate an alphabet given a function returning true/false for a byte.
pub fn generate_alphabet(f: impl Fn(u8) -> bool) -> Vec<u8> {
    let mut alphabet = Vec::new();
    for c in 0..=u8::MAX {
        if f(c) {
            alphabet.push(c);
        }
    }
    alphabet
}

#[derive(Debug, Clone)]
pub struct Bytes {
    /// Random number generator (`std.Random` handle).
    pub rand: Random,
    pub min_len: usize,
    pub max_len: usize,
    /// Possible bytes. A duplicated byte is more likely to be generated.
    pub alphabet: Option<&'static [u8]>,
}

impl Bytes {
    pub fn generator(&mut self) -> Generator<'_> {
        Generator::init(self)
    }

    /// Return a copy of the Bytes, but with a new alphabet.
    pub fn new_alphabet(&self, new_alphabet: Option<&'static [u8]>) -> Bytes {
        Bytes {
            rand: self.rand.clone(),
            alphabet: new_alphabet,
            min_len: self.min_len,
            max_len: self.max_len,
        }
    }

    /// Return a copy with a new min_len (capped at the previous max_len).
    pub fn at_least(&self, new_min_len: usize) -> Bytes {
        Bytes {
            rand: self.rand.clone(),
            alphabet: self.alphabet,
            min_len: self.max_len.min(new_min_len),
            max_len: self.max_len,
        }
    }

    /// Return a copy with a new max_len (never above the previous max_len).
    pub fn at_most(&self, new_max_len: usize) -> Bytes {
        Bytes {
            rand: self.rand.clone(),
            alphabet: self.alphabet,
            min_len: self.min_len.min(self.max_len.min(new_max_len)),
            max_len: self.max_len.min(new_max_len),
        }
    }

    pub fn next(&self, writer: &mut dyn Writer, max_len: usize) -> Result<(), Error> {
        let _ = self.at_most(max_len).write(writer)?;
        Ok(())
    }

    pub fn format(&self, writer: &mut dyn Writer) -> Result<(), Error> {
        let _ = self.write(writer)?;
        Ok(())
    }

    /// Write random data and return the number of bytes written.
    pub fn write(&self, writer: &mut dyn Writer) -> Result<usize, WriteFailed> {
        assert!(self.min_len >= 1);
        assert!(self.max_len >= self.min_len);

        let len = self.rand.int_range_at_most_biased(
            64,
            self.min_len as u64,
            self.max_len as u64,
        ) as usize;

        let mut buf = [0u8; 8];
        let mut remaining = len;
        while remaining > 0 {
            let n = remaining.min(buf.len());
            let data = &mut buf[..n];
            self.rand.bytes(data);
            if let Some(alphabet) = self.alphabet {
                for byte in data.iter_mut() {
                    *byte = alphabet[(*byte as usize) % alphabet.len()];
                }
            }
            writer.write_all(data)?;
            remaining -= n;
        }

        Ok(len)
    }
}

impl Generate for Bytes {
    fn next(&mut self, writer: &mut dyn Writer, max_len: usize) -> Result<(), Error> {
        Bytes::next(self, writer, max_len)
    }
}

impl Default for Bytes {
    fn default() -> Self {
        Bytes {
            rand: Random::init(0),
            min_len: 1,
            max_len: usize::MAX,
            alphabet: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::writer::FixedWriter;

    // Upstream test: "bytes" (src/synthetic/Bytes.zig).
    #[test]
    fn bytes() {
        let mut buf = [0u8; 256];
        let len = buf.len();
        let mut writer = FixedWriter::new(&mut buf);
        let mut v = Bytes {
            rand: Random::init(0),
            min_len: len,
            max_len: len,
            alphabet: None,
        };
        let mut gen = v.generator();
        gen.next(&mut writer, len).unwrap();
        assert_eq!(len, writer.buffered().len());
    }
}
