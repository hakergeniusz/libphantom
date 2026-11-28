// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/input/paste.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Bracketed paste encoding (upstream/src/input/paste.zig).

pub const BRACKETED_PREFIX: &str = "\x1b[200~";
pub const BRACKETED_SUFFIX: &str = "\x1b[201~";
pub const MAX_FRAME_SIZE: usize = BRACKETED_PREFIX.len() + BRACKETED_SUFFIX.len();

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    pub bracketed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    MutableRequired,
}

/// Bytes always replaced with a space, copied from xterm's source.
const STRIP: &[u8] = &[
    0x00, 0x08, 0x05, 0x04, 0x1B, 0x7F,
    0x03, 0x1C, 0x15, 0x1A, 0x11, 0x13, 0x17, 0x16, 0x12, 0x0F,
];

/// Encode mutable data in place, returning the three slices (upstream
/// `encode` for `[]u8`). This form never returns an error.
pub fn encode_mut<'a>(data: &'a mut [u8], opts: Options) -> [&'a [u8]; 3] {
    if data.iter().any(|b| STRIP.contains(b)) {
        for byte in data.iter_mut() {
            if STRIP.contains(byte) {
                *byte = b' ';
            }
        }
    }

    if opts.bracketed {
        return [BRACKETED_PREFIX.as_bytes(), data, BRACKETED_SUFFIX.as_bytes()];
    }

    for byte in data.iter_mut() {
        if *byte == b'\n' {
            *byte = b'\r';
        }
    }
    [b"", data, b""]
}

/// Encode const data (upstream `encode` for `[]const u8`). Returns
/// `MutableRequired` if the input would have to be modified.
pub fn encode_const(data: &[u8], opts: Options) -> Result<Vec<u8>, Error> {
    if data.iter().any(|b| STRIP.contains(b)) {
        return Err(Error::MutableRequired);
    }
    if !opts.bracketed && data.contains(&b'\n') {
        return Err(Error::MutableRequired);
    }
    let mut copy = data.to_vec();
    let slices = encode_mut(&mut copy, opts);
    let mut out = Vec::with_capacity(slices[0].len() + slices[1].len() + slices[2].len());
    out.extend_from_slice(slices[0]);
    out.extend_from_slice(slices[1]);
    out.extend_from_slice(slices[2]);
    Ok(out)
}

/// Encode into a single owned buffer (convenience wrapper for the C API).
pub fn encode(data: &[u8], opts: Options) -> Result<Vec<u8>, Error> {
    encode_const(data, opts)
}

/// Same transformation as `encode`, writing directly into `writer` in
/// 4-byte chunks (upstream `encodeWriter` with a small staging buffer).
pub fn encode_writer(out: &mut Vec<u8>, data: &[u8], opts: Options) -> Result<(), Error> {
    if opts.bracketed {
        out.extend_from_slice(BRACKETED_PREFIX.as_bytes());
    }
    let mut remaining = data;
    const CHUNK: usize = 4;
    while !remaining.is_empty() {
        let n = CHUNK.min(remaining.len());
        let mut chunk = remaining[..n].to_vec();
        encode_mut(&mut chunk, opts);
        out.extend_from_slice(&chunk);
        remaining = &remaining[n..];
    }
    if opts.bracketed {
        out.extend_from_slice(BRACKETED_SUFFIX.as_bytes());
    }
    Ok(())
}

/// True if data looks safe to paste (upstream `isSafe`).
pub fn is_safe(data: &[u8]) -> bool {
    !data.iter().any(|b| *b == b'\r' || *b == b'\n')
        && !data.windows(BRACKETED_SUFFIX.len()).any(|w| w == BRACKETED_SUFFIX.as_bytes())
}

/// Terminal-state-aware safety check (upstream `isSafeWith`).
pub fn is_safe_with(data: &[u8], opts: Options) -> bool {
    if opts.bracketed {
        !data.windows(BRACKETED_SUFFIX.len()).any(|w| w == BRACKETED_SUFFIX.as_bytes())
    } else {
        is_safe(data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn encoded(s: &str, bracketed: bool) -> String {
        let mut data = s.as_bytes().to_vec();
        let slices = encode_mut(&mut data, Options { bracketed });
        let mut out = Vec::new();
        for part in slices {
            out.extend_from_slice(part);
        }
        String::from_utf8(out).unwrap()
    }
    fn written(s: &str, bracketed: bool) -> String {
        let mut out = Vec::new();
        encode_writer(&mut out, s.as_bytes(), Options { bracketed }).unwrap();
        String::from_utf8(out).unwrap()
    }

    // upstream test isSafe
    #[test]
    fn is_safe_test() {
        assert!(is_safe(b"hello"));
        assert!(is_safe(b"hello\tworld"));
        assert!(!is_safe(b"hello\n"));
        assert!(!is_safe(b"hello\nworld"));
        assert!(!is_safe(b"he\x1b[201~llo"));
        assert!(!is_safe(b"hello\r"));
        assert!(!is_safe(b"hello\rworld"));
        assert!(!is_safe(b"hello\r\nworld"));
        assert!(!is_safe(b"\r"));
    }

    // upstream test isSafeWith
    #[test]
    fn is_safe_with_test() {
        assert!(is_safe_with(b"hello", Options { bracketed: true }));
        assert!(is_safe_with(b"hello\nworld", Options { bracketed: true }));
        assert!(is_safe_with(b"hello\rworld", Options { bracketed: true }));
        assert!(is_safe_with(b"hello\r\nworld", Options { bracketed: true }));
        assert!(!is_safe_with(b"he\x1b[201~llo", Options { bracketed: true }));
        assert!(!is_safe_with(b"hello\n\x1b[201~", Options { bracketed: true }));
        assert!(is_safe_with(b"hello", Options { bracketed: false }));
        assert!(!is_safe_with(b"hello\nworld", Options { bracketed: false }));
        assert!(!is_safe_with(b"hello\rworld", Options { bracketed: false }));
        assert!(!is_safe_with(b"hello\r", Options { bracketed: false }));
        assert!(!is_safe_with(b"he\x1b[201~llo", Options { bracketed: false }));
    }

    // upstream test "encodeWriter bracketed"
    #[test]
    fn encode_writer_bracketed() {
        assert_eq!("\x1b[200~hel lo\nworld\x1b[201~", written("hel\x1blo\nworld", true));
    }

    // upstream test "encodeWriter unbracketed"
    #[test]
    fn encode_writer_unbracketed() {
        assert_eq!("hel lo\r\rworld", written("hel\x00lo\r\nworld", false));
    }

    // upstream test "encodeWriter empty"
    #[test]
    fn encode_writer_empty() {
        assert_eq!("\x1b[200~\x1b[201~", written("", true));
        assert_eq!("", written("", false));
    }

    // upstream test "encodeWriter chunks through a small writer buffer"
    #[test]
    fn encode_writer_chunks_through_a_small_writer_buffer() {
        let data = "line one\nline\x1btwo\nline three\n";
        assert_eq!(
            "\x1b[200~line one\nline two\nline three\n\x1b[201~",
            written(data, true),
        );
    }

    // upstream test "encodeWriter too small": our Vec-based writer is unbounded;
    // the equivalent check is that a 4-byte staging chunk still encodes fully.
    #[test]
    fn encode_writer_too_small() {
        let mut out = Vec::new();
        encode_writer(&mut out, b"hello", Options { bracketed: true }).unwrap();
        assert_eq!("\x1b[200~hello\x1b[201~", String::from_utf8(out).unwrap());
    }

    // upstream test max_frame_size
    #[test]
    fn max_frame_size_test() {
        assert_eq!(MAX_FRAME_SIZE, BRACKETED_PREFIX.len() + BRACKETED_SUFFIX.len());
    }

    // upstream test "encode bracketed"
    #[test]
    fn encode_bracketed() {
        let out = encode_const(b"hello", Options { bracketed: true }).unwrap();
        assert_eq!("\x1b[200~hello\x1b[201~", String::from_utf8(out).unwrap());
    }

    // upstream test "encode unbracketed no newlines"
    #[test]
    fn encode_unbracketed_no_newlines() {
        let out = encode_const(b"hello", Options { bracketed: false }).unwrap();
        assert_eq!("hello", String::from_utf8(out).unwrap());
    }

    // upstream test "encode unbracketed newlines const"
    #[test]
    fn encode_unbracketed_newlines_const() {
        assert_eq!(Err(Error::MutableRequired), encode_const(b"hello\nworld", Options { bracketed: false }).map(|_| ()));
    }

    // upstream test "encode unbracketed newlines"
    #[test]
    fn encode_unbracketed_newlines() {
        assert_eq!("hello\rworld", encoded("hello\nworld", false));
    }

    // upstream test "encode unbracketed windows-stye newline"
    #[test]
    fn encode_unbracketed_windows_stye_newline() {
        assert_eq!("hello\r\rworld", encoded("hello\r\nworld", false));
    }

    // upstream test "encode strip unsafe bytes const"
    #[test]
    fn encode_strip_unsafe_bytes_const() {
        assert_eq!(Err(Error::MutableRequired), encode_const(b"hello\x00world", Options { bracketed: true }).map(|_| ()));
    }

    // upstream test "encode strip unsafe bytes mutable bracketed"
    #[test]
    fn encode_strip_unsafe_bytes_mutable_bracketed() {
        assert_eq!("\x1b[200~hel lo world\x1b[201~", encoded("hel\x1blo\x00world", true));
    }

    // upstream test "encode strip unsafe bytes mutable unbracketed"
    #[test]
    fn encode_strip_unsafe_bytes_mutable_unbracketed() {
        assert_eq!("hel lo", encoded("hel\x03lo", false));
    }

    // upstream test "encode strip multiple unsafe bytes"
    #[test]
    fn encode_strip_multiple_unsafe_bytes() {
        assert_eq!("   ", encoded("\x00\x08\x7f", true).trim_start_matches(BRACKETED_PREFIX).trim_end_matches(BRACKETED_SUFFIX));
    }
}
