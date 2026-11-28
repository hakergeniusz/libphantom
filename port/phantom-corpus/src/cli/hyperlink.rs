// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/synthetic/cli/Hyperlink.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Generates lines where every character is inside an OSC 8 hyperlink.

use crate::prng::Random;
use crate::writer::{Error, Writer};

#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    pub seed: Option<u64>,
    pub uris: u32,
    pub line_min: usize,
    pub line_max: usize,
}

impl Default for Options {
    fn default() -> Self {
        Options { seed: None, uris: 1, line_min: 40, line_max: 80 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidValue;

#[derive(Debug, Clone, PartialEq)]
pub struct Hyperlink {
    pub opts: Options,
}

impl Hyperlink {
    pub fn create(opts: Options) -> Result<Hyperlink, InvalidValue> {
        if opts.uris == 0 {
            return Err(InvalidValue);
        }
        if opts.line_min == 0 {
            return Err(InvalidValue);
        }
        Ok(Hyperlink { opts })
    }

    pub fn destroy(self) {}

    pub fn run(&self, writer: &mut dyn Writer, rand: Random) -> Result<(), Error> {
        let gen_rand = match self.opts.seed {
            Some(seed) => Random::init(seed),
            None => rand,
        };
        loop {
            if self.write_line(writer, &gen_rand).is_err() {
                return Ok(());
            }
        }
    }

    fn write_line(&self, writer: &mut dyn Writer, rand: &Random) -> Result<(), Error> {
        let line_min = self.opts.line_min;
        let line_max = line_min.max(self.opts.line_max);
        let line_len = rand.int_range_at_most_biased(64, line_min as u64, line_max as u64);

        let uri = rand.uint_less_than(32, self.opts.uris as u64);
        writer.write_fmt(format_args!(
            "\x1b]8;;https://example.com/{}\x1b\\",
            uri
        ))?;
        for _ in 0..line_len {
            let c = rand.int_range_at_most_biased(8, 0x21, 0x7E) as u8;
            writer.write_byte(c)?;
        }
        writer.write_all(b"\x1b]8;;\x1b\\\r\n")?;
        Ok(())
    }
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
    use crate::writer::FixedWriter;

    // Upstream bare-identifier test: Hyperlink.
    #[test]
    fn hyperlink() {
        let impl_ = Hyperlink::create(Options {
            seed: Some(1),
            uris: 3,
            line_min: 4,
            line_max: 8,
        })
        .unwrap();
        let rand = Random::init(1);
        let mut buf = [0u8; 16384];
        let mut writer = FixedWriter::new(&mut buf);
        impl_.run(&mut writer, rand).unwrap();
        let output = writer.buffered();

        let open = b"\x1b]8;;https://example.com/";
        let close = b"\x1b]8;;\x1b\\";
        let mut parts: Vec<&[u8]> = Vec::new();
        let mut start = 0;
        while let Some(rel) = find_subslice(&output[start..], b"\r\n") {
            parts.push(&output[start..start + rel]);
            start += rel + 2;
        }
        parts.push(&output[start..]);

        let mut count: usize = 0;
        let mut seen = [false; 3];
        for (idx, line) in parts.iter().enumerate() {
            if idx + 1 == parts.len() {
                break; // buffer filled mid-line
            }
            count += 1;
            assert!(line.starts_with(open));
            assert!(line.ends_with(close));

            let rest = &line[open.len()..line.len() - close.len()];
            let st = find_subslice(rest, b"\x1b\\").unwrap();
            let uri = std::str::from_utf8(&rest[..st]).unwrap().parse::<usize>().unwrap();
            assert!(uri < seen.len());
            seen[uri] = true;

            let text = &rest[st + 2..];
            assert!((4..=8).contains(&text.len()));
            for c in text {
                assert!((0x21..=0x7E).contains(c));
            }
        }
        assert!(count > 100);
        for s in seen {
            assert!(s);
        }
    }

    // Upstream test: "Hyperlink invalid options".
    #[test]
    fn hyperlink_invalid_options() {
        assert_eq!(
            Err(InvalidValue),
            Hyperlink::create(Options { uris: 0, ..Options::default() })
        );
        assert_eq!(
            Err(InvalidValue),
            Hyperlink::create(Options { line_min: 0, ..Options::default() })
        );
    }
}
