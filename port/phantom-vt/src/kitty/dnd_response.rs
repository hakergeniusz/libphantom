// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/kitty/dnd_response.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Mirrors upstream `src/terminal/kitty/dnd_response.zig` (OSC 72 responses).
//! The only accommodation is a local `Terminator` mirror: upstream imports
//! `osc.zig`, whose Rust seam `Terminator::string()` is still `todo!()` and
//! belongs to a different card.

/// The maximum raw bytes per base64-encoded chunk, chosen by kitty so a
/// chunk is exactly 4096 base64 characters (the protocol's chunk limit).
pub const max_chunk_raw: usize = 3072;

/// The maximum bytes per plain-text (non-base64) chunk.
pub const max_chunk_plain: usize = 4096;

/// Local mirror of upstream `osc.Terminator` (the wire strings are identical).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Terminator {
    St,
    Bel,
}

impl Terminator {
    pub fn string(self) -> &'static str {
        match self {
            Terminator::St => "\x1b\\",
            Terminator::Bel => "\x07",
        }
    }
}

/// Error names used in protocol error payloads. The wire encoding is
/// the tag name itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Errno {
    OK,
    EPERM,
    ENOENT,
    EIO,
    EINVAL,
    EMFILE,
    ENOMEM,
    EFBIG,
    EISDIR,
    ENOSPC,
    EUNKNOWN,
}

impl Errno {
    fn name(self) -> &'static str {
        match self {
            Errno::OK => "OK",
            Errno::EPERM => "EPERM",
            Errno::ENOENT => "ENOENT",
            Errno::EIO => "EIO",
            Errno::EINVAL => "EINVAL",
            Errno::EMFILE => "EMFILE",
            Errno::ENOMEM => "ENOMEM",
            Errno::EFBIG => "EFBIG",
            Errno::EISDIR => "EISDIR",
            Errno::ENOSPC => "ENOSPC",
            Errno::EUNKNOWN => "EUNKNOWN",
        }
    }
}

/// The payload encoding for a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    /// Payload bytes are sent as-is (MIME lists, error strings).
    Plain,
    /// Payload bytes are base64-encoded (all binary data).
    Base64,
}

/// The `x`/`y`/`Y` keys of the data request currently being answered.
/// Only non-zero keys are written, matching kitty's
/// `drop_append_request_keys`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RequestKeys {
    pub x: i32,
    pub y: i32,
    pub Y: i32,
}

impl RequestKeys {
    pub fn format(self) -> String {
        let mut out = String::new();
        if self.x != 0 {
            out.push_str(&format!(":x={}", self.x));
        }
        if self.y != 0 {
            out.push_str(&format!(":y={}", self.y));
        }
        if self.Y != 0 {
            out.push_str(&format!(":Y={}", self.Y));
        }
        out
    }
}

/// Encode a complete protocol message: one bare OSC when `data` is
/// empty, otherwise one complete OSC per chunk of `data`, each
/// repeating the header. The final chunk carries `m=0`, earlier
/// chunks `m=1`.
///
/// `header` is the metadata without the OSC introducer, e.g. "t=q" or
/// "t=m:x=5:y=3". The client ID is appended as `:i=N` when non-zero.
pub fn encode(
    out: &mut Vec<u8>,
    header: &str,
    client_id: u32,
    data: &[u8],
    encoding: Encoding,
    terminator: Terminator,
) {
    // The client ID is part of the repeated header.
    let id = if client_id != 0 {
        format!(":i={client_id}")
    } else {
        String::new()
    };

    if data.is_empty() {
        out.extend_from_slice(format!("\x1b]72;{header}{id}{}", terminator.string()).as_bytes());
        return;
    }

    let limit = match encoding {
        Encoding::Base64 => max_chunk_raw,
        Encoding::Plain => max_chunk_plain,
    };

    let mut offset: usize = 0;
    while offset < data.len() {
        let chunk_len = (data.len() - offset).min(limit);
        let chunk = &data[offset..offset + chunk_len];
        offset += chunk_len;
        let last = if offset >= data.len() { '0' } else { '1' };

        out.extend_from_slice(
            format!("\x1b]72;{header}{id}:m={last};").as_bytes(),
        );
        match encoding {
            Encoding::Plain => out.extend_from_slice(chunk),
            Encoding::Base64 => out.extend_from_slice(&base64_encode(chunk)),
        }
        out.extend_from_slice(terminator.string().as_bytes());
    }
}

/// Encode an error response. `kind` selects the header: t=R for drop
/// data request errors, t=E for drag offer errors. The payload is
/// "NAME" or "NAME:description", sent plain (not base64).
pub fn encode_error(
    out: &mut Vec<u8>,
    kind: ErrorKind,
    keys: RequestKeys,
    client_id: u32,
    errno: Errno,
    desc: &str,
    terminator: Terminator,
) {
    let kind_char = match kind {
        ErrorKind::Drop => 'R',
        ErrorKind::Drag => 'E',
    };
    let header = format!("t={kind_char}{}", keys.format());

    let payload = if !desc.is_empty() {
        format!("{}:{desc}", errno.name())
    } else {
        errno.name().to_string()
    };

    encode(out, &header, client_id, payload.as_bytes(), Encoding::Plain, terminator);
}

/// The `kind` argument of `encode_error` (upstream anonymous enum).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    Drop,
    Drag,
}

/// Local standard-alphabet padded base64 encoder, equivalent to Zig's
/// `std.base64.standard.Encoder.encode`. Kept local so this module does
/// not touch the shared `osc` seam.
fn base64_encode(data: &[u8]) -> Vec<u8> {
    const ALPHABET: &[u8; 64] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = Vec::with_capacity((data.len() + 2) / 3 * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(ALPHABET[((triple >> 18) & 0x3F) as usize]);
        out.push(ALPHABET[((triple >> 12) & 0x3F) as usize]);
        out.push(if chunk.len() > 1 {
            ALPHABET[((triple >> 6) & 0x3F) as usize]
        } else {
            b'='
        });
        out.push(if chunk.len() > 2 {
            ALPHABET[(triple & 0x3F) as usize]
        } else {
            b'='
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "encode: bare message"
    #[test]
    fn encode_bare_message() {
        let mut out = Vec::new();
        encode(&mut out, "t=q", 0, b"", Encoding::Plain, Terminator::St);
        assert_eq!("\x1b]72;t=q\x1b\\", String::from_utf8(out).unwrap());
    }

    // upstream test: "encode: bare message with client id"
    #[test]
    fn encode_bare_message_with_client_id() {
        let mut out = Vec::new();
        encode(&mut out, "t=q", 7, b"", Encoding::Plain, Terminator::St);
        assert_eq!("\x1b]72;t=q:i=7\x1b\\", String::from_utf8(out).unwrap());
    }

    // upstream test: "encode: plain payload single chunk"
    #[test]
    fn encode_plain_payload_single_chunk() {
        let mut out = Vec::new();
        encode(
            &mut out,
            "t=m:x=1:y=2",
            0,
            b"text/plain ",
            Encoding::Plain,
            Terminator::St,
        );
        assert_eq!(
            "\x1b]72;t=m:x=1:y=2:m=0;text/plain \x1b\\",
            String::from_utf8(out).unwrap()
        );
    }

    // upstream test: "encode: base64 payload chunking"
    #[test]
    fn encode_base64_payload_chunking() {
        // Exactly one byte more than a chunk to force two chunks.
        let data = [b'A'; max_chunk_raw + 1];
        let mut out = Vec::new();
        encode(&mut out, "t=r:x=1", 3, &data, Encoding::Base64, Terminator::St);

        // First chunk: full header, m=1, 4096 base64 chars.
        let prefix = b"\x1b]72;t=r:x=1:i=3:m=1;";
        assert!(out.starts_with(prefix));
        let first_end = out
            .windows(2)
            .position(|w| w == b"\x1b\\")
            .unwrap();
        assert_eq!(prefix.len() + 4096, first_end);

        // Second chunk: m=0 with the single remaining byte.
        let rest = &out[first_end + 2..];
        assert!(rest.starts_with(b"\x1b]72;t=r:x=1:i=3:m=0;"));

        // Decodes back to the original data.
        let mut decoded = Vec::new();
        for osc in out.split(|b| *b == b'\x1b') {
            if osc.is_empty() || osc[0] != b']' {
                continue;
            }
            let first_semi = osc.iter().position(|&b| b == b';').unwrap();
            let second_semi = osc[first_semi + 1..]
                .iter()
                .position(|&b| b == b';')
                .unwrap()
                + first_semi
                + 1;
            let payload = &osc[second_semi + 1..];
            let size = crate::simd::base64::maxLen(payload);
            let mut buf = vec![0u8; size];
            let decoded_part = crate::simd::base64::decode(payload, &mut buf).unwrap();
            decoded.extend_from_slice(decoded_part);
        }
        assert_eq!(&data[..], &decoded[..]);
    }

    // upstream test: "encodeError: with and without description"
    #[test]
    fn encode_error_with_and_without_description() {
        let mut out = Vec::new();
        encode_error(
            &mut out,
            ErrorKind::Drop,
            RequestKeys { x: 2, y: 0, Y: 0 },
            0,
            Errno::ENOENT,
            "drop data request index out of bounds",
            Terminator::St,
        );
        assert_eq!(
            "\x1b]72;t=R:x=2:m=0;ENOENT:drop data request index out of bounds\x1b\\",
            String::from_utf8(out).unwrap()
        );

        let mut out = Vec::new();
        encode_error(
            &mut out,
            ErrorKind::Drag,
            RequestKeys::default(),
            5,
            Errno::EPERM,
            "",
            Terminator::St,
        );
        assert_eq!(
            "\x1b]72;t=E:i=5:m=0;EPERM\x1b\\",
            String::from_utf8(out).unwrap()
        );
    }

    // upstream test: "RequestKeys: only non-zero keys written"
    #[test]
    fn request_keys_only_non_zero_keys_written() {
        assert_eq!("", RequestKeys::default().format());
        assert_eq!(
            ":x=1:y=2:Y=3",
            RequestKeys { x: 1, y: 2, Y: 3 }.format()
        );
        assert_eq!(":Y=4", RequestKeys { x: 0, y: 0, Y: 4 }.format());
    }
}
