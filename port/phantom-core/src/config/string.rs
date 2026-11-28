// SPDX-License-Identifier: MIT
// Copyright (c) 2024 Mitchell Hashimoto, Ghostty contributors (MIT)
// Upstream: src/config/string.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! String literal escaping / codepoint iteration (mirrors `src/config/string.zig`).

use super::{ParseError, Result};

/// Decode a Zig string literal escape sequence starting at `*i`.
/// `Ok(None)` means a line continuation (the escape produced no codepoint).
fn parse_escape(bytes: &[u8], i: &mut usize) -> Result<Option<u32>> {
    if *i >= bytes.len() || bytes[*i] != b'\\' {
        return Err(ParseError::InvalidValue);
    }
    *i += 1;
    if *i >= bytes.len() {
        return Err(ParseError::InvalidValue);
    }
    let c = bytes[*i];
    *i += 1;
    let simple = match c {
        b'n' => Some(0x0a),
        b'r' => Some(0x0d),
        b't' => Some(0x09),
        b'0' => Some(0),
        b'a' => Some(0x07),
        b'b' => Some(0x08),
        b'f' => Some(0x0c),
        b'v' => Some(0x0b),
        b'e' => Some(0x1b),
        b'\\' => Some(b'\\' as u32),
        b'"' => Some(b'"' as u32),
        b'\'' => Some(b'\'' as u32),
        b'/' => Some(b'/' as u32),
        _ => None,
    };
    if let Some(cp) = simple {
        return Ok(Some(cp));
    }

    // Line continuation: backslash followed by newline (and surrounding spaces).
    if c == b'\n' {
        while *i < bytes.len() && matches!(bytes[*i], b' ' | b'\t' | b'\r' | b'\n') {
            *i += 1;
        }
        return Ok(None);
    }

    let hex_digit = |b: u8| -> Option<u32> {
        match b {
            b'0'..=b'9' => Some((b - b'0') as u32),
            b'a'..=b'f' => Some((b - b'a' + 10) as u32),
            b'A'..=b'F' => Some((b - b'A' + 10) as u32),
            _ => None,
        }
    };
    let read_hex = |n: usize, bytes: &[u8], i: &mut usize| -> Result<u32> {
        if *i + n > bytes.len() {
            return Err(ParseError::InvalidValue);
        }
        let mut value = 0u32;
        for _ in 0..n {
            let d = hex_digit(bytes[*i]).ok_or(ParseError::InvalidValue)?;
            value = value.checked_mul(16)
                .and_then(|v| v.checked_add(d))
                .ok_or(ParseError::InvalidValue)?;
            *i += 1;
        }
        Ok(value)
    };

    match c {
        b'x' => {
            // Zig's \xNN is exactly two hex digits.
            Ok(Some(read_hex(2, bytes, i)?))
        }
        b'u' | b'U' => {
            if *i < bytes.len() && bytes[*i] == b'{' {
                *i += 1;
                let start = *i;
                let mut cp = 0u32;
                let mut count = 0;
                while *i < bytes.len() && bytes[*i] != b'}' {
                    let d = hex_digit(bytes[*i]).ok_or(ParseError::InvalidValue)?;
                    cp = cp.checked_mul(16)
                        .and_then(|v| v.checked_add(d))
                        .ok_or(ParseError::InvalidValue)?;
                    *i += 1;
                    count += 1;
                    if count > 6 {
                        return Err(ParseError::InvalidValue);
                    }
                }
                if start == *i || *i >= bytes.len() {
                    return Err(ParseError::InvalidValue);
                }
                *i += 1; // closing '}'
                if cp > 0x10ffff {
                    return Err(ParseError::InvalidValue);
                }
                Ok(Some(cp))
            } else {
                let n = if c == b'u' { 4 } else { 8 };
                let cp = read_hex(n, bytes, i)?;
                if cp > 0x10ffff {
                    return Err(ParseError::InvalidValue);
                }
                Ok(Some(cp))
            }
        }
        _ => Err(ParseError::InvalidValue),
    }
}

/// Parse a string literal into a byte array. The output never needs to be
/// larger than the input; `\xNN` produces a single byte, other escapes
/// produce Unicode codepoints encoded as UTF-8.
pub fn parse_into(out: &mut [u8], bytes: &[u8]) -> Result<usize> {
    let mut dst = 0usize;
    let mut src = 0usize;
    while src < bytes.len() {
        if dst >= out.len() {
            return Err(ParseError::OutOfMemory);
        }
        let b = bytes[src];
        if b != b'\\' {
            out[dst] = b;
            dst += 1;
            src += 1;
            continue;
        }
        let is_byte_escape = src + 1 < bytes.len() && bytes[src + 1] == b'x';
        match parse_escape(bytes, &mut src)? {
            None => {}
            Some(cp) if is_byte_escape => {
                out[dst] = u8::try_from(cp).map_err(|_| ParseError::InvalidValue)?;
                dst += 1;
            }
            Some(cp) => {
                let ch = char::from_u32(cp).ok_or(ParseError::InvalidValue)?;
                let mut buf = [0u8; 4];
                let encoded = ch.encode_utf8(&mut buf).as_bytes();
                if dst + encoded.len() > out.len() {
                    return Err(ParseError::OutOfMemory);
                }
                out[dst..dst + encoded.len()].copy_from_slice(encoded);
                dst += encoded.len();
            }
        }
    }
    Ok(dst)
}

/// Allocating form of `parse_into`.
pub fn parse(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut out = vec![0u8; bytes.len()];
    let len = parse_into(&mut out, bytes)?;
    out.truncate(len);
    Ok(out)
}

/// An iterator that extracts codepoints from a string literal without
/// allocating, parsing escape sequences as it goes.
pub struct CodepointIterator<'a> {
    pub bytes: &'a [u8],
    pub i: usize,
}

impl<'a> CodepointIterator<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, i: 0 }
    }

    pub fn next(&mut self) -> Result<Option<u32>> {
        if self.i >= self.bytes.len() {
            return Ok(None);
        }
        if self.bytes[self.i] == b'\\' {
            return parse_escape(self.bytes, &mut self.i);
        }
        let start = self.i;
        let len = match self.bytes[start] {
            0x00..=0x7f => 1,
            0xc2..=0xdf => 2,
            0xe0..=0xef => 3,
            0xf0..=0xf4 => 4,
            _ => return Err(ParseError::InvalidString),
        };
        if len > self.bytes.len() - start {
            return Err(ParseError::InvalidString);
        }
        let slice = &self.bytes[start..start + len];
        let ch = std::str::from_utf8(slice)
            .map_err(|_| ParseError::InvalidString)?
            .chars()
            .next()
            .ok_or(ParseError::InvalidString)?;
        self.i += len;
        Ok(Some(ch as u32))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "parse: empty"
    #[test]
    fn parse_empty() {
        assert_eq!(parse(b"").unwrap(), b"");
    }

    // upstream test: "parse: no escapes"
    #[test]
    fn parse_no_escapes() {
        assert_eq!(parse(b"hello world").unwrap(), b"hello world");
    }

    // upstream test: "parse: escapes"
    #[test]
    fn parse_escapes() {
        assert_eq!(parse(b"hello\\nworld").unwrap(), b"hello\nworld");
        assert_eq!(parse(b"hello\\u{1F601}world").unwrap(), "hello😁world".as_bytes());
    }

    // upstream test: "parse: hex escapes are bytes"
    #[test]
    fn parse_hex_escapes_are_bytes() {
        let result = parse(b"\\xe6\\x97\\xa5\\xe6\\x9c\\xac\\xe8\\xaa\\x9e").unwrap();
        assert_eq!(result, "日本語".as_bytes());
    }

    // upstream test: "codepointIterator: empty"
    #[test]
    fn codepoint_iterator_empty() {
        let mut it = CodepointIterator::new(b"");
        assert_eq!(it.next().unwrap(), None);
    }

    // upstream test: "codepointIterator: ascii no escapes"
    #[test]
    fn codepoint_iterator_ascii_no_escapes() {
        let mut it = CodepointIterator::new(b"abc");
        assert_eq!(it.next().unwrap(), Some('a' as u32));
        assert_eq!(it.next().unwrap(), Some('b' as u32));
        assert_eq!(it.next().unwrap(), Some('c' as u32));
        assert_eq!(it.next().unwrap(), None);
    }

    // upstream test: "codepointIterator: multibyte utf8"
    #[test]
    fn codepoint_iterator_multibyte_utf8() {
        let mut it = CodepointIterator::new("a│b".as_bytes());
        assert_eq!(it.next().unwrap(), Some('a' as u32));
        assert_eq!(it.next().unwrap(), Some('│' as u32));
        assert_eq!(it.next().unwrap(), Some('b' as u32));
        assert_eq!(it.next().unwrap(), None);
    }

    // upstream test: "codepointIterator: escape sequences"
    #[test]
    fn codepoint_iterator_escape_sequences() {
        let mut it = CodepointIterator::new(b"a\\tb\\n\\\\");
        assert_eq!(it.next().unwrap(), Some('a' as u32));
        assert_eq!(it.next().unwrap(), Some('\t' as u32));
        assert_eq!(it.next().unwrap(), Some('b' as u32));
        assert_eq!(it.next().unwrap(), Some('\n' as u32));
        assert_eq!(it.next().unwrap(), Some('\\' as u32));
        assert_eq!(it.next().unwrap(), None);
    }

    // upstream test: "codepointIterator: unicode escape"
    #[test]
    fn codepoint_iterator_unicode_escape() {
        let mut it = CodepointIterator::new(b"\\u{2502}x");
        assert_eq!(it.next().unwrap(), Some(0x2502));
        assert_eq!(it.next().unwrap(), Some('x' as u32));
        assert_eq!(it.next().unwrap(), None);
    }

    // upstream test: "codepointIterator: emoji unicode escape"
    #[test]
    fn codepoint_iterator_emoji_unicode_escape() {
        let mut it = CodepointIterator::new(b"\\u{1F601}");
        assert_eq!(it.next().unwrap(), Some(0x1f601));
        assert_eq!(it.next().unwrap(), None);
    }

    // upstream test: "codepointIterator: truncated UTF-8"
    #[test]
    fn codepoint_iterator_truncated_utf8() {
        let cases: [&[u8]; 6] = [
            b"\xc2", b"\xe2", b"\xe2\x94", b"\xf0", b"\xf0\x9f", b"\xf0\x9f\x98",
        ];
        for bytes in cases {
            let mut it = CodepointIterator::new(bytes);
            assert!(matches!(it.next(), Err(ParseError::InvalidString)));
        }
    }

    // upstream test: "codepointIterator: truncated UTF-8 after valid prefix"
    #[test]
    fn codepoint_iterator_truncated_utf8_after_valid_prefix() {
        let mut it = CodepointIterator::new(b"a\xc2");
        assert_eq!(it.next().unwrap(), Some('a' as u32));
        assert!(matches!(it.next(), Err(ParseError::InvalidString)));
    }

    // upstream test: "codepointIterator: valid two-byte UTF-8 at end"
    #[test]
    fn codepoint_iterator_valid_two_byte_utf8_at_end() {
        let mut it = CodepointIterator::new(b"\xc2\x80");
        assert_eq!(it.next().unwrap(), Some(0x80));
        assert_eq!(it.next().unwrap(), None);
    }
}
