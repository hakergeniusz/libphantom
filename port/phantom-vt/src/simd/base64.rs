// SPDX-License-Identifier: MIT
// Upstream: src/simd/base64.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Base64 decode strict/streaming helpers, ported 1:1 from upstream
//! `src/simd/base64.zig`. Scalar-only (D8): the C++ kernel externs are
//! documented but not called; `scalarInput` still trims padding so the
//! scalar path returns the same bytes as the SIMD path upstream.

use super::base64_scalar::{is_alphabet_char, SCALAR_DECODER};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Base64Invalid,
}

/// For non-SIMD builds, trim the padding from the end of the base64 input
/// to get identical output with the SIMD version.
fn scalar_input(input: &[u8]) -> &[u8] {
    let mut end = input.len();
    while end > 0 && input[end - 1] == b'=' {
        end -= 1;
    }
    &input[0..end]
}

pub fn maxLen(input: &[u8]) -> usize {
    maxLenScalar(input)
}

fn maxLenScalar(input: &[u8]) -> usize {
    match SCALAR_DECODER.calcSizeForSlice(scalar_input(input)) {
        Ok(len) => len,
        Err(err) => {
            // log.warn("failed to calculate base64 size for payload: {}", .{err});
            let _ = err;
            0
        }
    }
}

pub fn decode<'a>(input: &[u8], output: &'a mut [u8]) -> Result<&'a [u8], Error> {
    decodeScalar(input, output)
}

fn decodeScalar<'a>(input_raw: &[u8], output: &'a mut [u8]) -> Result<&'a [u8], Error> {
    let input = scalar_input(input_raw);
    let size = maxLenScalar(input);
    if size == 0 {
        return Ok(&output[0..0]);
    }
    assert!(output.len() >= size);
    SCALAR_DECODER
        .decode(output, scalar_input(input))
        .map_err(|_| Error::Base64Invalid)?;
    Ok(&output[0..size])
}

/// Whether strict decoding requires the input to be padded to a multiple
/// of four bytes (RFC 4648 section 3.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Padding {
    Required,
    Optional,
}

/// Decode strict RFC 4648 standard-alphabet base64. Characters outside
/// the alphabet (including whitespace) and misplaced padding are errors;
/// padding is validated per the given requirement.
pub fn decodeStrict<'a>(
    input: &[u8],
    output: &'a mut [u8],
    padding: Padding,
) -> Result<&'a [u8], Error> {
    // Padding can only be a suffix of at most two bytes; any '=' elsewhere
    // is rejected by the underlying decode.
    let mut pad: usize = 0;
    if !input.is_empty() && input[input.len() - 1] == b'=' {
        pad += 1;
    }
    if input.len() > 1 && input[input.len() - 2] == b'=' {
        pad += 1;
    }

    match padding {
        Padding::Required => {
            if input.len() % 4 != 0 {
                return Err(Error::Base64Invalid);
            }
        }
        // Present padding must still complete a four byte group; only
        // fully absent padding is tolerated.
        Padding::Optional => {
            if pad > 0 {
                if input.len() % 4 != 0 {
                    return Err(Error::Base64Invalid);
                }
            } else if input.len() % 4 == 1 {
                return Err(Error::Base64Invalid);
            }
        }
    }

    // The permissive decode rejects every invalid character except
    // whitespace, which simdutf silently skips. Comparing the decoded
    // length with the length implied by the input rejects whitespace.
    let decoded = decode(input, output)?;
    let expected = match input.len() % 4 {
        0 => input.len() / 4 * 3 - pad,
        2 => input.len() / 4 * 3 + 1,
        3 => input.len() / 4 * 3 + 2,
        _ => unreachable!(), // rejected above
    };
    if decoded.len() != expected {
        return Err(Error::Base64Invalid);
    }
    Ok(decoded)
}

/// A streaming strict base64 decoder for one logical payload split across
/// multiple chunks at arbitrary byte boundaries. Padding is terminal within
/// a feed; a feed that ends exactly at terminal padding resets the decoder.
pub struct Streaming {
    /// Partial group carried between feeds.
    pub carry: [u8; 4],
    pub carry_len: usize,
}

impl Default for Streaming {
    fn default() -> Self {
        Self {
            carry: [0; 4],
            carry_len: 0,
        }
    }
}

impl Streaming {
    /// Maximum decoded bytes one feed of input can produce.
    pub fn maxLen(&self, input: &[u8]) -> usize {
        (self.carry_len + input.len()) / 4 * 3
    }

    /// Decode complete groups of input (with carried bytes prepended) into
    /// output, which must be at least `maxLen(input)` bytes.
    pub fn feed<'a>(&mut self, input: &[u8], output: &'a mut [u8]) -> Result<&'a [u8], Error> {
        assert!(output.len() >= self.maxLen(input));
        if input.is_empty() {
            return Ok(&output[0..0]);
        }

        let mut rem = input;
        let mut written: usize = 0;

        // Complete a carried partial group first.
        if self.carry_len > 0 {
            let take = (4 - self.carry_len).min(rem.len());
            for (offset, &c) in rem[0..take].iter().enumerate() {
                if !Self::validPartialChar(self.carry_len + offset, c) {
                    return Err(Error::Base64Invalid);
                }
            }
            self.carry[self.carry_len..self.carry_len + take].copy_from_slice(&rem[0..take]);
            self.carry_len += take;
            rem = &rem[take..];
            if self.carry_len < 4 {
                return Ok(&output[0..0]);
            }
            self.carry_len = 0;
            let (decoded, padded) = Self::group(&self.carry, output)?;
            written += decoded;
            if padded {
                if !rem.is_empty() {
                    return Err(Error::Base64Invalid);
                }
                return Ok(&output[0..written]);
            }
        }

        // Bulk-decode all complete groups with the strict single-shot
        // decode, which also enforces that padding is a terminal suffix.
        let bulk_len = rem.len() - (rem.len() % 4);
        let bulk = &rem[0..bulk_len];
        written += decodeStrict(bulk, &mut output[written..], Padding::Required)?.len();
        if !bulk.is_empty() && bulk[bulk.len() - 1] == b'=' {
            if bulk.len() != rem.len() {
                return Err(Error::Base64Invalid);
            }
            return Ok(&output[0..written]);
        }

        // Carry the trailing partial group, validating it eagerly.
        let tail = &rem[bulk_len..];
        for (pos, &c) in tail.iter().enumerate() {
            if !Self::validPartialChar(pos, c) {
                return Err(Error::Base64Invalid);
            }
        }
        self.carry[0..tail.len()].copy_from_slice(tail);
        self.carry_len = tail.len();
        Ok(&output[0..written])
    }

    /// Decode one complete four character group, the only place padding
    /// is legal. Returns the decoded length and whether the group was padded.
    fn group(g: &[u8; 4], output: &mut [u8]) -> Result<(usize, bool), Error> {
        let padded = g[3] == b'=';
        let decoded = decodeStrict(g, output, Padding::Required)?;
        Ok((decoded.len(), padded))
    }

    /// Whether `c` is valid at the given position of a partial group.
    fn validPartialChar(pos: usize, c: u8) -> bool {
        is_alphabet_char(c) || (pos >= 2 && c == b'=')
    }

    /// Finish the stream. A carried partial group is an error; the decoder
    /// is ready for a fresh stream afterwards either way.
    pub fn finish(&mut self) -> Result<(), Error> {
        let incomplete = self.carry_len != 0;
        *self = Self::default();
        if incomplete {
            Err(Error::Base64Invalid)
        } else {
            Ok(())
        }
    }
}

// Upstream C++ kernel externs (not used in the scalar port, D8):
// extern "c" fn ghostty_simd_base64_max_length(input: [*]const u8, len: usize) usize;
// extern "c" fn ghostty_simd_base64_decode(input: [*]const u8, len: usize, output: [*]u8) isize;

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "base64 maxLen" (@ c4b980b)
    #[test]
    fn base64_maxLen() {
        let len = maxLen(b"aGVsbG8gd29ybGQ=");
        assert_eq!(11, len);
    }

    // upstream test: "base64 empty input" (@ c4b980b)
    #[test]
    fn base64_empty_input() {
        let mut output: [u8; 0] = [];
        assert_eq!(0, maxLen(b""));
        assert_eq!(b"", decode(b"", &mut output).unwrap());
    }

    // upstream test: "base64 decode" (@ c4b980b)
    #[test]
    fn base64_decode() {
        let input = b"aGVsbG8gd29ybGQ=";
        let len = maxLen(input);
        let mut output = vec![0u8; len];
        let str = decode(input, &mut output).unwrap();
        assert_eq!(b"hello world", str);
    }

    // upstream test: "base64 strict decode valid" (@ c4b980b)
    #[test]
    fn base64_strict_decode_valid() {
        let mut output = [0u8; 128];
        let cases: &[(&[u8], &[u8])] = &[
            (b"", b""),
            (b"aGVsbG8gd29ybGQ=", b"hello world"),
            (b"bGlnaHQgdw==", b"light w"),
            (b"Zm9vYmFy", b"foobar"),
            // Every alphabet character in one input.
            (
                b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/",
                b"\x00\x10\x83\x10\x51\x87\x20\x92\x8b\x30\xd3\x8f\x41\x14\x93\x51\x55\x97\x61\x96\x9b\x71\xd7\x9f\x82\x18\xa3\x92\x59\xa7\xa2\x9a\xab\xb2\xdb\xaf\xc3\x1c\xb3\xd3\x5d\xb7\xe3\x9e\xbb\xf3\xdf\xbf",
            ),
        ];
        for (input, expect) in cases {
            assert_eq!(
                *expect,
                decodeStrict(input, &mut output, Padding::Required).unwrap()
            );
            assert_eq!(
                *expect,
                decodeStrict(input, &mut output, Padding::Optional).unwrap()
            );
        }
    }

    // upstream test: "base64 strict decode invalid" (@ c4b980b)
    #[test]
    fn base64_strict_decode_invalid() {
        let mut output = [0u8; 128];
        let cases: &[&[u8]] = &[
            b"bGlnaHQgdw=",    // missing one padding byte
            b"bGln!!Qgdw==",   // invalid characters
            b"bGlnaHQgdw==\n", // trailing whitespace
            b"\nbGlnaHQgdw==", // leading whitespace
            b"bGlnaHQg dw==",  // interior whitespace
            b"!!!!",
            b"=",
            b"==",
            b"A===",
            b"AB=C", // padding must be the suffix
            b"Zm9v YmFy",
        ];
        for case in cases {
            assert_eq!(
                Err(Error::Base64Invalid),
                decodeStrict(case, &mut output, Padding::Required)
            );
            assert_eq!(
                Err(Error::Base64Invalid),
                decodeStrict(case, &mut output, Padding::Optional)
            );
        }
        assert_eq!(
            Err(Error::Base64Invalid),
            decodeStrict(b"bGlnaHQgdw", &mut output, Padding::Required)
        );
        assert_eq!(
            b"light w",
            decodeStrict(b"bGlnaHQgdw", &mut output, Padding::Optional).unwrap()
        );
        assert_eq!(
            Err(Error::Base64Invalid),
            decodeStrict(b"bGl", &mut output, Padding::Required)
        );
        assert_eq!(
            b"li",
            decodeStrict(b"bGl", &mut output, Padding::Optional).unwrap()
        );
        assert_eq!(
            Err(Error::Base64Invalid),
            decodeStrict(b"bGlna", &mut output, Padding::Optional)
        );
    }

    // upstream test: "base64 streaming decode chunk boundaries" (@ c4b980b)
    #[test]
    fn base64_streaming_decode_chunk_boundaries() {
        let input = b"c29tZSBsb25nZXIgZGF0YSB3aXRoIHBhZGRpbmc+Pz8=";
        let expect = b"some longer data with padding>??";
        for split in 0..input.len() + 1 {
            let mut s = Streaming::default();
            let mut result: Vec<u8> = Vec::new();
            let mut output = [0u8; 64];
            result.extend_from_slice(s.feed(&input[0..split], &mut output).unwrap());
            result.extend_from_slice(s.feed(&input[split..], &mut output).unwrap());
            s.finish().unwrap();
            assert_eq!(expect, result.as_slice());
        }
        {
            let mut s = Streaming::default();
            let mut result: Vec<u8> = Vec::new();
            let mut output = [0u8; 4];
            for i in 0..input.len() {
                result.extend_from_slice(s.feed(&input[i..][0..1], &mut output).unwrap());
            }
            s.finish().unwrap();
            assert_eq!(expect, result.as_slice());
        }
    }

    // upstream test: "base64 streaming decode invalid" (@ c4b980b)
    #[test]
    fn base64_streaming_decode_invalid() {
        let mut output = [0u8; 64];
        {
            let mut s = Streaming::default();
            assert_eq!(Err(Error::Base64Invalid), s.feed(b"!!!!", &mut output));
        }
        {
            let mut s = Streaming::default();
            assert_eq!(
                Err(Error::Base64Invalid),
                s.feed(b"SGVs!!!bG8=", &mut output)
            );
        }
        {
            let mut s = Streaming::default();
            assert_eq!(
                Err(Error::Base64Invalid),
                s.feed(b"\nc29tZSBkYXRh", &mut output)
            );
        }
        {
            let mut s = Streaming::default();
            assert_eq!(
                Err(Error::Base64Invalid),
                s.feed(b"Z29vZA==SGVsbG8=", &mut output)
            );
        }
        {
            let mut s = Streaming::default();
            let _ = s.feed(b"Z29vZA=", &mut output).unwrap();
            assert_eq!(Err(Error::Base64Invalid), s.feed(b"=SGVs", &mut output));
        }
        {
            let mut s = Streaming::default();
            assert_eq!(b"good", s.feed(b"Z29vZA==", &mut output).unwrap());
            assert_eq!(b"Hello", s.feed(b"SGVsbG8=", &mut output).unwrap());
            s.finish().unwrap();
        }
        {
            // Padding split across feeds resets too.
            let mut s = Streaming::default();
            assert_eq!(b"goo", s.feed(b"Z29vZA=", &mut output).unwrap());
            assert_eq!(b"d", s.feed(b"=", &mut output).unwrap());
            assert_eq!(b"more", s.feed(b"bW9yZQ==", &mut output).unwrap());
            s.finish().unwrap();
        }
        {
            let mut s = Streaming::default();
            assert_eq!(Err(Error::Base64Invalid), s.feed(b"YQ=X", &mut output));
        }
        {
            let mut s = Streaming::default();
            assert_eq!(Err(Error::Base64Invalid), s.feed(b"=AAA", &mut output));
        }
        {
            let mut s = Streaming::default();
            assert_eq!(b"Hel", s.feed(b"SGVsbG8", &mut output).unwrap());
            assert_eq!(Err(Error::Base64Invalid), s.finish());
            assert_eq!(b"Hel", s.feed(b"SGVsbG8", &mut output).unwrap());
            assert_eq!(b"lo", s.feed(b"=", &mut output).unwrap());
            s.finish().unwrap();
        }
    }
}
