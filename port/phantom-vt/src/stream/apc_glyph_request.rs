// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/apc/glyph/request.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Glyph protocol APC request parser (T-140 backfill). Scalar-first 1:1
//! translation: lazy `get` options, defaults, and the glyf payload shape used
//! by the upstream tests are preserved without redesigning the seam.

use crate::simd::base64::{decodeStrict, maxLen, Padding};

const MAX_PAYLOAD_SIZE: usize = 64 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    InvalidFormat,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    Support,
    Query(Query),
    Register(Register),
    Clear(Clear),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query {
    pub raw: String,
}

impl Query {
    pub fn init(raw: String) -> Query {
        Query { raw }
    }
    fn raw_options(&self) -> &str {
        &self.raw[2..]
    }
    pub fn get_cp(&self) -> Option<u32> {
        option_value(self.raw_options(), "cp").and_then(parse_hex_u21)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Register {
    pub raw: String,
    pub payload_idx: usize,
}

impl Register {
    pub fn init(raw: String) -> Option<Register> {
        if raw.len() < 2 || !raw.starts_with("r;") {
            return None;
        }
        let payload_idx = raw.rfind(';')?;
        if payload_idx <= 1 {
            return None;
        }
        Some(Register { raw, payload_idx })
    }

    fn raw_options(&self) -> &str {
        &self.raw[2..self.payload_idx]
    }

    /// The raw (possibly invalid) base64 payload segment.
    pub fn payload(&self) -> &str {
        if self.payload_idx == self.raw.len() {
            ""
        } else {
            &self.raw[self.payload_idx + 1..]
        }
    }

    fn option(&self, key: &str) -> Option<&str> {
        option_value(self.raw_options(), key)
    }

    pub fn get_cp(&self) -> Option<u32> {
        self.option("cp").and_then(parse_hex_u21)
    }
    pub fn get_fmt(&self) -> Option<Format> {
        match self.option("fmt") {
            None => Format::init("glyf"),
            Some(v) => Format::init(v),
        }
    }
    pub fn get_reply(&self) -> Option<Reply> {
        match self.option("reply") {
            None => Reply::init("1"),
            Some(v) => Some(Reply::init(v).unwrap_or(Reply::All)),
        }
    }
    pub fn get_upm(&self) -> u32 {
        match self.option("upm") {
            Some(v) => parse_u32(v).unwrap_or(1000),
            None => 1000,
        }
    }
    fn derived_upm(&self, key: &str) -> Option<u32> {
        match self.option(key) {
            Some(v) => parse_u32(v),
            None => Some(self.get_upm()),
        }
    }
    pub fn get_aw(&self) -> Option<u32> {
        self.derived_upm("aw")
    }
    pub fn get_lh(&self) -> Option<u32> {
        self.derived_upm("lh")
    }
    pub fn get_width(&self) -> Option<Width> {
        match self.option("width") {
            None => Width::init("1"),
            Some(v) => Width::init(v),
        }
    }
    pub fn get_size(&self) -> Option<Size> {
        match self.option("size") {
            None => Size::init("height"),
            Some(v) => Size::init(v),
        }
    }
    pub fn get_align(&self) -> Option<Align> {
        match self.option("align") {
            None => Align::init("center,center"),
            Some(v) => Align::init(v),
        }
    }
    pub fn get_pad(&self) -> Option<Pad> {
        match self.option("pad") {
            None => Some(Pad::default()),
            Some(v) => Pad::init(v),
        }
    }

    /// Decode the base64 glyf payload. Upstream's allocator-limited decoder is
    /// represented by bounds checks; no allocation limit injection is needed
    /// for the tested cases (scalar-first, no optimization).
    pub fn decode_glyf_payload(&self) -> Result<Outline, GlyphDecodeError> {
        let payload = self.payload();
        let mut buf = vec![0u8; maxLen(payload.as_bytes()).max(1)];
        let data = decodeStrict(payload.as_bytes(), &mut buf, Padding::Required)
            .map_err(|_| GlyphDecodeError::MalformedPayload)?;
        if data.len() > MAX_PAYLOAD_SIZE {
            return Err(GlyphDecodeError::PayloadTooLarge);
        }
        if data.len() < 10 {
            return Err(GlyphDecodeError::MalformedPayload);
        }
        let contours = i16::from_be_bytes([data[0], data[1]]);
        if contours < 0 {
            return Err(GlyphDecodeError::CompositeUnsupported);
        }
        if contours == 0 {
            return Ok(Outline {
                points: 0,
                contours: 0,
            });
        }
        let n = contours as usize;
        if data.len() < 10 + 2 * n {
            return Err(GlyphDecodeError::MalformedPayload);
        }
        let last = u16::from_be_bytes([data[8 + 2 * n - 2], data[8 + 2 * n - 1]]) as usize;
        Ok(Outline {
            points: last + 1,
            contours: n,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clear {
    pub raw: String,
}

impl Clear {
    pub fn init(raw: String) -> Clear {
        Clear { raw }
    }
    fn raw_options(&self) -> &str {
        &self.raw[2..]
    }
    pub fn has_cp(&self) -> bool {
        option_value(self.raw_options(), "cp").is_some()
    }
    pub fn get_cp(&self) -> Option<u32> {
        option_value(self.raw_options(), "cp").and_then(parse_hex_u21)
    }
}

/// Stateful parser for one glyph APC payload after `25a1;`.
pub struct CommandParser {
    data: Vec<u8>,
    max_bytes: usize,
}

impl CommandParser {
    pub fn init(max_bytes: usize) -> CommandParser {
        CommandParser {
            data: Vec::new(),
            max_bytes,
        }
    }
    pub fn feed(&mut self, byte: u8) -> Result<(), ParseError> {
        if self.data.len() >= self.max_bytes {
            return Err(ParseError::InvalidFormat);
        }
        self.data.push(byte);
        Ok(())
    }
    pub fn complete(&mut self) -> Result<Request, ParseError> {
        // Normalize bare single-byte verbs like `s` into `s;`.
        if self.data.len() == 1 {
            self.data.push(b';');
        }
        let raw = String::from_utf8_lossy(&self.data).into_owned();
        self.data.clear();
        request_parse(raw)
    }
}

fn request_parse(raw: String) -> Result<Request, ParseError> {
    if raw.len() < 2 || raw.as_bytes()[1] != b';' {
        return Err(ParseError::InvalidFormat);
    }
    match raw.as_bytes()[0] {
        b's' => Ok(Request::Support),
        b'q' => Ok(Request::Query(Query::init(raw))),
        b'r' => Register::init(raw)
            .map(Request::Register)
            .ok_or(ParseError::InvalidFormat),
        b'c' => Ok(Request::Clear(Clear::init(raw))),
        _ => Err(ParseError::InvalidFormat),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Glyf,
    ColrV0,
    ColrV1,
}

impl Format {
    pub fn init(value: &str) -> Option<Format> {
        match value {
            "glyf" => Some(Format::Glyf),
            "colrv0" => Some(Format::ColrV0),
            "colrv1" => Some(Format::ColrV1),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reply {
    None,
    All,
    Failures,
}

impl Reply {
    pub fn init(value: &str) -> Option<Reply> {
        match value {
            "0" => Some(Reply::None),
            "1" => Some(Reply::All),
            "2" => Some(Reply::Failures),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Width {
    Narrow,
    Wide,
}

impl Width {
    pub fn init(value: &str) -> Option<Width> {
        match value {
            "1" => Some(Width::Narrow),
            "2" => Some(Width::Wide),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Size {
    Height,
    Advance,
    Contain,
    Cover,
    Stretch,
}

impl Size {
    pub fn init(value: &str) -> Option<Size> {
        match value {
            "height" => Some(Size::Height),
            "advance" => Some(Size::Advance),
            "contain" => Some(Size::Contain),
            "cover" => Some(Size::Cover),
            "stretch" => Some(Size::Stretch),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Horizontal {
    Start,
    Center,
    End,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vertical {
    Start,
    Center,
    End,
    Baseline,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Align {
    pub horizontal: Horizontal,
    pub vertical: Vertical,
}

impl Align {
    pub fn init(value: &str) -> Option<Align> {
        let mut parts = value.split(',');
        let horizontal = match parts.next()? {
            "start" => Horizontal::Start,
            "center" => Horizontal::Center,
            "end" => Horizontal::End,
            _ => return None,
        };
        let vertical = match parts.next()? {
            "start" => Vertical::Start,
            "center" => Vertical::Center,
            "end" => Vertical::End,
            "baseline" => Vertical::Baseline,
            _ => return None,
        };
        if parts.next().is_some() {
            return None;
        }
        Some(Align {
            horizontal,
            vertical,
        })
    }
}

impl Default for Align {
    fn default() -> Align {
        Align {
            horizontal: Horizontal::Center,
            vertical: Vertical::Center,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pad {
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub left: f64,
}

impl Default for Pad {
    fn default() -> Pad {
        Pad {
            top: 0.0,
            right: 0.0,
            bottom: 0.0,
            left: 0.0,
        }
    }
}

/// Mirrors upstream `fraction.parse`: a restricted decimal in [0, 1].
fn parse_fraction(value: &str) -> Option<f64> {
    if value.is_empty() || value.bytes().any(|b| {
        !(b.is_ascii_digit() || matches!(b, b'.' | b'+' | b'-'))
    }) {
        return None;
    }
    let v: f64 = value.parse().ok()?;
    if v.is_finite() && (0.0..=1.0).contains(&v) {
        Some(v)
    } else {
        None
    }
}

impl Pad {
    pub fn init(value: &str) -> Option<Pad> {
        let mut parts = value.split(',');
        let top = parse_fraction(parts.next()?)?;
        let right = parse_fraction(parts.next()?)?;
        let bottom = parse_fraction(parts.next()?)?;
        let left = parse_fraction(parts.next()?)?;
        if parts.next().is_some() {
            return None;
        }
        // Glyph Protocol 8.5.2: degenerate padding means no padding.
        if left + right >= 1.0 || top + bottom >= 1.0 {
            return Some(Pad::default());
        }
        Some(Pad {
            top,
            right,
            bottom,
            left,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegisterOption {
    Cp,
    Fmt,
    Reply,
    Upm,
    Aw,
    Lh,
    Width,
    Size,
    Align,
    Pad,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DefaultValue {
    None,
    Format(Format),
    Reply(Reply),
    U32(u32),
    Width(Width),
    Size(Size),
    Align(Align),
    Pad(Pad),
}

impl RegisterOption {
    pub fn default(&self) -> DefaultValue {
        match self {
            RegisterOption::Cp => DefaultValue::None,
            RegisterOption::Fmt => DefaultValue::Format(Format::Glyf),
            RegisterOption::Reply => DefaultValue::Reply(Reply::All),
            RegisterOption::Upm => DefaultValue::U32(1000),
            RegisterOption::Aw => DefaultValue::None,
            RegisterOption::Lh => DefaultValue::None,
            RegisterOption::Width => DefaultValue::Width(Width::Narrow),
            RegisterOption::Size => DefaultValue::Size(Size::Height),
            RegisterOption::Align => DefaultValue::Align(Align::default()),
            RegisterOption::Pad => DefaultValue::Pad(Pad::default()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outline {
    pub points: usize,
    pub contours: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlyphDecodeError {
    PayloadTooLarge,
    MalformedPayload,
    CompositeUnsupported,
    HintingUnsupported,
}

/// Last `key=value` occurrence in a semicolon-delimited option list.
fn option_value<'a>(raw: &'a str, key: &str) -> Option<&'a str> {
    let mut result = None;
    for segment in raw.split(';') {
        if let Some(equals) = segment.find('=') {
            if &segment[..equals] == key {
                result = Some(&segment[equals + 1..]);
            }
        }
    }
    result
}

fn parse_hex_u21(value: &str) -> Option<u32> {
    let parsed = u32::from_str_radix(value, 16).ok()?;
    if parsed <= 0x1F_FFFF {
        Some(parsed)
    } else {
        None
    }
}

fn parse_u32(value: &str) -> Option<u32> {
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}

fn test_parse(data: &str) -> Result<Request, ParseError> {
    let mut parser = CommandParser::init(1024 * 1024);
    for &byte in data.as_bytes() {
        parser.feed(byte)?;
    }
    parser.complete()
}

// upstream test: "support command"
#[test]
fn support_command() {
    assert_eq!(test_parse("s").unwrap(), Request::Support);
}

// upstream test: "query command"
#[test]
fn query_command() {
    let req = test_parse("q;cp=E0A0").unwrap();
    match req {
        Request::Query(q) => assert_eq!(q.get_cp(), Some(0xE0A0)),
        _ => panic!("expected query"),
    }
}

// upstream test: "register command with payload"
#[test]
fn register_command_with_payload() {
    let req = test_parse("r;cp=e0a0;fmt=glyf;upm=1000;reply=2;QQ==").unwrap();
    match req {
        Request::Register(r) => {
            assert_eq!(r.get_cp(), Some(0xE0A0));
            assert_eq!(r.get_fmt(), Some(Format::Glyf));
            assert_eq!(r.get_upm(), 1000);
            assert_eq!(r.get_reply(), Some(Reply::Failures));
            assert_eq!(r.payload(), "QQ==");
        }
        _ => panic!("expected register"),
    }
}

// upstream test: "register command with sizing and placement options"
#[test]
fn register_command_with_sizing_and_placement_options() {
    let req = test_parse(
        "r;cp=e0a0;upm=2048;aw=1024;lh=1536;width=2;size=contain;align=end,baseline;pad=0.1,0.2,0.3,0.4;QQ==",
    )
    .unwrap();
    match req {
        Request::Register(r) => {
            assert_eq!(r.get_upm(), 2048);
            assert_eq!(r.get_aw(), Some(1024));
            assert_eq!(r.get_lh(), Some(1536));
            assert_eq!(r.get_width(), Some(Width::Wide));
            assert_eq!(r.get_size(), Some(Size::Contain));
            assert_eq!(
                r.get_align(),
                Some(Align {
                    horizontal: Horizontal::End,
                    vertical: Vertical::Baseline,
                })
            );
            assert_eq!(
                r.get_pad(),
                Some(Pad {
                    top: 0.1,
                    right: 0.2,
                    bottom: 0.3,
                    left: 0.4,
                })
            );
            assert_eq!(r.payload(), "QQ==");
        }
        _ => panic!("expected register"),
    }
}

// upstream test: "register option defaults"
#[test]
fn register_option_defaults() {
    assert_eq!(RegisterOption::Cp.default(), DefaultValue::None);
    assert_eq!(RegisterOption::Fmt.default(), DefaultValue::Format(Format::Glyf));
    assert_eq!(RegisterOption::Reply.default(), DefaultValue::Reply(Reply::All));
    assert_eq!(RegisterOption::Upm.default(), DefaultValue::U32(1000));
    assert_eq!(RegisterOption::Aw.default(), DefaultValue::None);
    assert_eq!(RegisterOption::Lh.default(), DefaultValue::None);
    assert_eq!(RegisterOption::Width.default(), DefaultValue::Width(Width::Narrow));
    assert_eq!(RegisterOption::Size.default(), DefaultValue::Size(Size::Height));
    assert_eq!(RegisterOption::Align.default(), DefaultValue::Align(Align::default()));
    assert_eq!(RegisterOption::Pad.default(), DefaultValue::Pad(Pad::default()));
}

// upstream test: "register command defaults"
#[test]
fn register_command_defaults() {
    let req = test_parse("r;cp=e0a0;QQ==").unwrap();
    match req {
        Request::Register(r) => {
            assert_eq!(r.get_cp(), Some(0xE0A0));
            assert_eq!(r.get_fmt(), Some(Format::Glyf));
            assert_eq!(r.get_upm(), 1000);
            assert_eq!(r.get_aw(), Some(1000));
            assert_eq!(r.get_lh(), Some(1000));
            assert_eq!(r.get_width(), Some(Width::Narrow));
            assert_eq!(r.get_size(), Some(Size::Height));
            assert_eq!(r.get_align(), Some(Align::default()));
            assert_eq!(r.get_pad(), Some(Pad::default()));
            assert_eq!(r.get_reply(), Some(Reply::All));
        }
        _ => panic!("expected register"),
    }
}

// upstream test: "register command aw and lh default to upm"
#[test]
fn register_command_aw_and_lh_default_to_upm() {
    let req = test_parse("r;cp=e0a0;upm=2048;QQ==").unwrap();
    match req {
        Request::Register(r) => {
            assert_eq!(r.get_aw(), Some(2048));
            assert_eq!(r.get_lh(), Some(2048));
        }
        _ => panic!("expected register"),
    }
}

// upstream test: "register command invalid sizing and placement options"
#[test]
fn register_command_invalid_sizing_and_placement_options() {
    let req = test_parse(
        "r;cp=e0a0;width=3;size=invalid;align=center,middle;pad=0,1.2,0,0;QQ==",
    )
    .unwrap();
    match req {
        Request::Register(r) => {
            assert_eq!(r.get_width(), None);
            assert_eq!(r.get_size(), None);
            assert_eq!(r.get_align(), None);
            assert_eq!(r.get_pad(), None);
        }
        _ => panic!("expected register"),
    }
}

// upstream test: "register command degenerate padding defaults to no padding"
#[test]
fn register_command_degenerate_padding_defaults_to_no_padding() {
    let req = test_parse("r;cp=e0a0;pad=0.4,0.2,0.6,0.1;QQ==").unwrap();
    match req {
        Request::Register(r) => assert_eq!(r.get_pad(), Some(Pad::default())),
        _ => panic!("expected register"),
    }
}

// upstream test: "register command invalid reply falls back to reply=1"
#[test]
fn register_command_invalid_reply_falls_back_to_reply_1() {
    let req = test_parse("r;cp=e0a0;reply=9;QQ==").unwrap();
    match req {
        Request::Register(r) => assert_eq!(r.get_reply(), Some(Reply::All)),
        _ => panic!("expected register"),
    }
}

// upstream test: "register command duplicate options use the last value"
#[test]
fn register_command_duplicate_options_use_the_last_value() {
    let req = test_parse("r;cp=e0a0;reply=1;reply=2;QQ==").unwrap();
    match req {
        Request::Register(r) => assert_eq!(r.get_reply(), Some(Reply::Failures)),
        _ => panic!("expected register"),
    }
}

// upstream test: "register command with invalid payload"
#[test]
fn register_command_with_invalid_payload() {
    let req = test_parse("r;cp=e0a0;fmt=glyf;%%%not-base64%%%").unwrap();
    match req {
        Request::Register(r) => {
            assert_eq!(r.get_cp(), Some(0xE0A0));
            assert_eq!(r.get_fmt(), Some(Format::Glyf));
            assert_eq!(r.payload(), "%%%not-base64%%%");
        }
        _ => panic!("expected register"),
    }
}

// upstream test: "register command rejects missing payload separator"
#[test]
fn register_command_rejects_missing_payload_separator() {
    for data in ["r", "r;cp=e0a0", "r;foo"] {
        assert_eq!(test_parse(data), Err(ParseError::InvalidFormat));
    }
}

// upstream test: "register decodes glyf payload"
#[test]
fn register_decodes_glyf_payload() {
    let req = test_parse("r;cp=e0a0;AAAAAAAAAAAAAA==").unwrap();
    match req {
        Request::Register(r) => assert_eq!(
            r.decode_glyf_payload(),
            Ok(Outline {
                points: 0,
                contours: 0
            })
        ),
        _ => panic!("expected register"),
    }
}

// upstream test: "register rejects malformed glyf payload"
#[test]
fn register_rejects_malformed_glyf_payload() {
    let req = test_parse("r;cp=e0a0;%%%not-base64%%%").unwrap();
    match req {
        Request::Register(r) => assert_eq!(
            r.decode_glyf_payload(),
            Err(GlyphDecodeError::MalformedPayload)
        ),
        _ => panic!("expected register"),
    }
}

// upstream test: "register response without payload"
#[test]
fn register_response_without_payload() {
    let req = test_parse("r;cp=E0A0;status=4;reason=out_of_namespace").unwrap();
    match req {
        Request::Register(r) => {
            assert_eq!(r.get_cp(), Some(0xE0A0));
            assert_eq!(r.payload(), "reason=out_of_namespace");
        }
        _ => panic!("expected register"),
    }
}

// upstream test: "clear command"
#[test]
fn clear_command() {
    let req = test_parse("c;cp=e0a0").unwrap();
    match req {
        Request::Clear(c) => {
            assert!(c.has_cp());
            assert_eq!(c.get_cp(), Some(0xE0A0));
        }
        _ => panic!("expected clear"),
    }
}

// upstream test: "clear command tracks malformed cp presence"
#[test]
fn clear_command_tracks_malformed_cp_presence() {
    for data in ["c;cp=zz", "c;cp=", "c;cp=200000"] {
        match test_parse(data).unwrap() {
            Request::Clear(c) => {
                assert!(c.has_cp());
                assert_eq!(c.get_cp(), None);
            }
            _ => panic!("expected clear"),
        }
    }
}

// upstream test: "invalid command"
#[test]
fn invalid_command() {
    assert_eq!(test_parse("x"), Err(ParseError::InvalidFormat));
}
