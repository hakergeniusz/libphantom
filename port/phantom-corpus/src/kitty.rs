// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/synthetic/Kitty.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Generates random Kitty graphics protocol APC sequences (upstream `Kitty.zig`).
//! The payload is random base64, NOT a valid image: this exercises the stream,
//! APC and Kitty command parsing paths, never successful image loading.

use std::sync::LazyLock;

use crate::bytes::{generate_alphabet, Bytes};
use crate::generator::{Error, Generate, Generator};
use crate::prng::Random;
use crate::writer::Writer;

#[derive(Debug, Clone)]
pub struct Kitty {
    pub rand: Random,
    /// Base64 payload length, rounded down to a multiple of four.
    pub data_len: usize,
}

fn check_base64_alphabet(c: u8) -> bool {
    matches!(c, b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'+' | b'/')
}

/// The base64 alphabet, without the padding character.
pub static BASE64_ALPHABET: LazyLock<Vec<u8>> =
    LazyLock::new(|| generate_alphabet(check_base64_alphabet));

impl Kitty {
    pub fn generator(&mut self) -> Generator<'_> {
        Generator::init(self)
    }

    const PREFIX: &'static [u8] = b"\x1b_G";
    const ST: &'static [u8] = b"\x1b\\";

    /// A well-formed transmit command with a random base64 payload.
    pub fn next(
        &mut self,
        writer: &mut dyn Writer,
        max_len: usize,
    ) -> Result<(), Error> {
        let id = self.rand.int_range_at_most(32, 1, 1_000_000) as u32;
        let control = format!("a=t,f=100,i={};", id);

        let overhead = Self::PREFIX.len() + control.len() + Self::ST.len();
        assert!(max_len > overhead);

        let avail = self.data_len.min(max_len - overhead);
        let payload_len = avail - (avail % 4);

        writer.write_all(Self::PREFIX)?;
        writer.write_all(control.as_bytes())?;
        if payload_len > 0 {
            let bytes = Bytes {
                rand: self.rand.clone(),
                alphabet: Some(BASE64_ALPHABET.as_slice()),
                min_len: payload_len,
                max_len: payload_len,
            };
            let _ = bytes.write(writer)?;
        }
        writer.write_all(Self::ST)?;
        Ok(())
    }
}

impl Default for Kitty {
    fn default() -> Self {
        Kitty {
            rand: Random::init(0),
            data_len: 4096,
        }
    }
}

impl Generate for Kitty {
    fn next(&mut self, writer: &mut dyn Writer, max_len: usize) -> Result<(), Error> {
        Kitty::next(self, writer, max_len)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::writer::FixedWriter;

    // Upstream test: "kitty" (src/synthetic/Kitty.zig).
    #[test]
    fn kitty() {
        let mut buf = [0u8; 8192];
        let len = buf.len();
        let mut writer = FixedWriter::new(&mut buf);
        let mut v = Kitty {
            rand: Random::init(0),
            data_len: 4096,
        };
        let mut gen = v.generator();
        gen.next(&mut writer, len).unwrap();

        let data = writer.buffered();
        assert!(data.starts_with(b"\x1b_Ga=t,f=100,i="));
        assert!(data.ends_with(b"\x1b\\"));
    }
}
