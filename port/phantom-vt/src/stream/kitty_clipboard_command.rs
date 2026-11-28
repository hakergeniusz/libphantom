// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/kitty/clipboard_command.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Kitty clipboard protocol (OSC 5522) request decoding (T-140 backfill).
//! Scalar-first 1:1 translation against the already-ported strict base64
//! decoder in `simd::base64` (D8).

use crate::simd::base64::{decodeStrict, maxLen, Padding};

pub const MAX_ID_LEN: usize = 512;
pub const MAX_PW_LEN: usize = 128;
pub const MAX_MIME_LEN: usize = 256;
pub const MAX_NAME_LEN: usize = 256;

/// Mirror of upstream `kitty_clipboard_protocol.Operation` (the imported type
/// in the Zig source) so this module stays self-contained.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Read,
    Walias,
    Wdata,
    Write,
}

impl Operation {
    pub fn init(value: &str) -> Option<Operation> {
        match value {
            "read" => Some(Operation::Read),
            "walias" => Some(Operation::Walias),
            "wdata" => Some(Operation::Wdata),
            "write" => Some(Operation::Write),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Location {
    Standard,
    Primary,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetadataError {
    InvalidValue,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Metadata {
    pub op: Operation,
    pub loc: Location,
    pub id: String,
    pub mime: String,
    pub pw: String,
    pub name: String,
}

#[derive(Default)]
struct Raw<'a> {
    op: Option<&'a str>,
    loc: &'a str,
    id: &'a str,
    mime: &'a str,
    pw: &'a str,
    name: &'a str,
}

impl<'a> Raw<'a> {
    fn parse(raw: &'a str) -> Option<Raw<'a>> {
        let mut result = Raw::default();
        for record in raw.split(':') {
            let equals = record.find('=')?;
            let key = &record[..equals];
            let value = &record[equals + 1..];
            match key {
                "type" => result.op = Some(value),
                "loc" => result.loc = value,
                "id" => result.id = value,
                "mime" => result.mime = value,
                "pw" => result.pw = value,
                "name" => result.name = value,
                _ => {}
            }
        }
        Some(result)
    }
}

fn sanitize_id(value: &str) -> String {
    let mut out = String::new();
    for c in value.bytes() {
        if !(c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'+' | b'.')) {
            continue;
        }
        if out.len() >= MAX_ID_LEN {
            break;
        }
        out.push(c as char);
    }
    out
}

enum DecodeError {
    Overflow,
    InvalidBase64,
    InvalidUtf8,
}

/// Strict RFC 4648 base64 with required padding, then UTF-8 validation.
fn decode_value(value: &str, max_len: usize) -> Result<String, DecodeError> {
    let encoder_size = ((max_len + 2) / 3) * 4;
    if value.len() > encoder_size {
        return Err(DecodeError::Overflow);
    }
    let mut buf = vec![0u8; maxLen(value.as_bytes()).max(1)];
    let decoded = decodeStrict(value.as_bytes(), &mut buf, Padding::Required)
        .map_err(|_| DecodeError::InvalidBase64)?;
    let text = std::str::from_utf8(decoded).map_err(|_| DecodeError::InvalidUtf8)?;
    if text.len() > max_len {
        return Err(DecodeError::Overflow);
    }
    Ok(text.to_string())
}

impl Metadata {
    /// Mirrors upstream `Metadata.parse`: null means drop silently,
    /// `InvalidValue` means a decoded value was malformed.
    pub fn parse(raw: &str) -> Result<Option<Metadata>, MetadataError> {
        let fields = match Raw::parse(raw) {
            Some(v) => v,
            None => return Ok(None),
        };
        let op = match fields.op.and_then(Operation::init) {
            Some(v) => v,
            None => return Ok(None),
        };
        let loc = if fields.loc == "primary" {
            Location::Primary
        } else {
            Location::Standard
        };
        let mime = match decode_value(fields.mime, MAX_MIME_LEN) {
            Ok(v) => v,
            Err(DecodeError::Overflow | DecodeError::InvalidBase64 | DecodeError::InvalidUtf8) => {
                return Err(MetadataError::InvalidValue)
            }
        };
        let pw = match decode_value(fields.pw, MAX_PW_LEN) {
            Ok(v) => v,
            // Over-long passwords behave as if none was given.
            Err(DecodeError::Overflow) => String::new(),
            Err(DecodeError::InvalidBase64 | DecodeError::InvalidUtf8) => {
                return Err(MetadataError::InvalidValue)
            }
        };
        let name = match decode_value(fields.name, MAX_NAME_LEN) {
            Ok(v) => v,
            Err(DecodeError::Overflow | DecodeError::InvalidBase64 | DecodeError::InvalidUtf8) => {
                return Err(MetadataError::InvalidValue)
            }
        };
        Ok(Some(Metadata {
            op,
            loc,
            id: sanitize_id(fields.id),
            mime,
            pw,
            name,
        }))
    }

    /// Last recognized operation from syntactically valid raw metadata,
    /// without decoding any values.
    pub fn operation(raw: &str) -> Option<Operation> {
        Raw::parse(raw)?.op.and_then(Operation::init)
    }
}

/// Mirrors upstream `Payload`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Payload {
    pub data: Vec<u8>,
}

impl Payload {
    pub fn init(payload: &str) -> Result<Payload, ()> {
        let mut buf = vec![0u8; maxLen(payload.as_bytes()).max(1)];
        let decoded = decodeStrict(payload.as_bytes(), &mut buf, Padding::Required)
            .map_err(|_| ())?;
        Ok(Payload {
            data: decoded.to_vec(),
        })
    }

    pub fn is_valid_utf8(&self) -> bool {
        std::str::from_utf8(&self.data).is_ok()
    }

    /// Whitespace-separated MIME types (Python `str.split()` semantics).
    pub fn mime_iterator(&self) -> Vec<&str> {
        match std::str::from_utf8(&self.data) {
            Ok(text) => text.split_ascii_whitespace().collect(),
            Err(_) => Vec::new(),
        }
    }
}

/// Mirrors upstream `readPromptExempt`.
pub fn read_prompt_exempt(data_mimes: usize) -> bool {
    data_mimes == 0
}

// upstream test: "metadata: empty is dropped"
#[test]
fn metadata_empty_is_dropped() {
    assert!(Metadata::parse("").unwrap().is_none());
}

// upstream test: "metadata: record without = is dropped"
#[test]
fn metadata_record_without_equals_is_dropped() {
    assert!(Metadata::parse("type=read:bare").unwrap().is_none());
    assert!(Metadata::parse("bare:type=read").unwrap().is_none());
}

// upstream test: "metadata: missing or unknown type is dropped"
#[test]
fn metadata_missing_or_unknown_type_is_dropped() {
    assert!(Metadata::parse("loc=primary").unwrap().is_none());
    assert!(Metadata::parse("type=bobr").unwrap().is_none());
    assert!(Metadata::parse("type=").unwrap().is_none());
}

// upstream test: "metadata: duplicate keys keep the last occurrence"
#[test]
fn metadata_duplicate_keys_keep_the_last_occurrence() {
    assert_eq!(
        Metadata::parse("type=bobr:type=read").unwrap().unwrap().op,
        Operation::Read
    );
    assert!(Metadata::parse("type=read:type=bobr").unwrap().is_none());
}

// upstream test: "metadata: basic read"
#[test]
fn metadata_basic_read() {
    let meta = Metadata::parse("type=read").unwrap().unwrap();
    assert_eq!(meta.op, Operation::Read);
    assert_eq!(meta.loc, Location::Standard);
    assert_eq!(meta.id.len(), 0);
}

// upstream test: "metadata: unknown keys ignored"
#[test]
fn metadata_unknown_keys_ignored() {
    let meta = Metadata::parse("type=read:bobr=kurwa").unwrap().unwrap();
    assert_eq!(meta.op, Operation::Read);
}

// upstream test: "metadata: loc"
#[test]
fn metadata_loc() {
    assert_eq!(
        Metadata::parse("type=read:loc=primary").unwrap().unwrap().loc,
        Location::Primary
    );
    assert_eq!(
        Metadata::parse("type=read:loc=bobr").unwrap().unwrap().loc,
        Location::Standard
    );
}

// upstream test: "metadata: id sanitized"
#[test]
fn metadata_id_sanitized() {
    let meta = Metadata::parse("type=read:id=abc-123_x.Y+z").unwrap().unwrap();
    assert_eq!(meta.id, "abc-123_x.Y+z");
    let meta = Metadata::parse("type=read:id=*4 2*").unwrap().unwrap();
    assert_eq!(meta.id, "42");
}

// upstream test: "metadata: id truncated to max"
#[test]
fn metadata_id_truncated_to_max() {
    let raw = format!("type=read:id={}", "a".repeat(MAX_ID_LEN + 100));
    let meta = Metadata::parse(&raw).unwrap().unwrap();
    assert_eq!(meta.id.len(), MAX_ID_LEN);
}

// upstream test: "metadata: mime decoded"
#[test]
fn metadata_mime_decoded() {
    let meta = Metadata::parse("type=wdata:mime=dGV4dC9wbGFpbg==")
        .unwrap()
        .unwrap();
    assert_eq!(meta.mime, "text/plain");
}

// upstream test: "metadata: invalid mime base64 reported"
#[test]
fn metadata_invalid_mime_base64_reported() {
    let cases = [
        "type=wdata:mime=!!!",
        "type=wdata:mime=dGV4dC9wbGFpbg",
        "type=wdata:mime=dGV4dC9wbGFpbg=!",
        "type=wdata:mime=dGV4dC9w\nbGFpbg==",
    ];
    for case in cases {
        assert_eq!(Metadata::parse(case), Err(MetadataError::InvalidValue));
        assert_eq!(Metadata::operation(case), Some(Operation::Wdata));
    }
}

// upstream test: "metadata: invalid mime utf8 reported"
#[test]
fn metadata_invalid_mime_utf8_reported() {
    assert_eq!(
        Metadata::parse("type=wdata:mime=//4="),
        Err(MetadataError::InvalidValue)
    );
    assert_eq!(
        Metadata::operation("type=wdata:mime=//4="),
        Some(Operation::Wdata)
    );
}

// upstream test: "metadata: pw and name"
#[test]
fn metadata_pw_and_name() {
    let meta = Metadata::parse("type=read:pw=c2VjcmV0:name=YXBw")
        .unwrap()
        .unwrap();
    assert_eq!(meta.pw, "secret");
    assert_eq!(meta.name, "app");
}

// upstream test: "metadata: over-long name reported"
#[test]
fn metadata_over_long_name_reported() {
    // Encode without depending on an external base64 crate.
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut encoded = String::new();
    let name_bytes = vec![b'n'; MAX_NAME_LEN + 1];
    for chunk in name_bytes.chunks(3) {
        let a = chunk[0];
        let b = chunk.get(1).copied().unwrap_or(0);
        let c = chunk.get(2).copied().unwrap_or(0);
        encoded.push(TABLE[(a >> 2) as usize] as char);
        encoded.push(TABLE[(((a & 3) << 4) | (b >> 4)) as usize] as char);
        encoded.push(if chunk.len() > 1 { TABLE[(((b & 15) << 2) | (c >> 6)) as usize] as char } else { '=' });
        encoded.push(if chunk.len() > 2 { TABLE[(c & 63) as usize] as char } else { '=' });
    }
    let full = format!("type=read:name={encoded}");
    assert_eq!(Metadata::parse(&full), Err(MetadataError::InvalidValue));
}

// upstream test: "metadata: empty name"
#[test]
fn metadata_empty_name() {
    let meta = Metadata::parse("type=read:pw=c2VjcmV0:name=")
        .unwrap()
        .unwrap();
    assert_eq!(meta.name.len(), 0);
}

// upstream test: "read prompt exemption: only requests without data types"
#[test]
fn read_prompt_exemption_only_requests_without_data_types() {
    assert!(read_prompt_exempt(0));
    assert!(!read_prompt_exempt(1));
}

// upstream test: "payload: mime iterator"
#[test]
fn payload_mime_iterator() {
    let payload =
        Payload::init("dGV4dC9wbGFpbiAgdGV4dC9odG1sCnRleHQvdXJpLWxpc3Q=").unwrap();
    assert_eq!(
        payload.mime_iterator(),
        vec!["text/plain", "text/html", "text/uri-list"]
    );
}

// upstream test: "payload: invalid base64"
#[test]
fn payload_invalid_base64() {
    let cases = ["!!!", "dGV4dC9wbGFpbg", "dGV4dC9w\nbGFpbg=="];
    for case in cases {
        assert!(Payload::init(case).is_err());
    }
}

// upstream test: "payload: decoded text must be valid utf8"
#[test]
fn payload_decoded_text_must_be_valid_utf8() {
    let payload = Payload::init("/w==").unwrap();
    assert!(!payload.is_valid_utf8());
}
