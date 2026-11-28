// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/osc/parsers/kitty_desktop_notification.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Kitty desktop notification protocol (OSC 99) (T-140 backfill).
//! Scalar-first 1:1 translation: metadata options, value iterator, payload
//! limits and escape-code-safe UTF-8 validation are all preserved.

pub const MAX_PLAIN_PAYLOAD_BYTES: usize = 2048;
pub const MAX_ENCODED_PAYLOAD_BYTES: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Terminator {
    Bel,
    St,
}

impl Terminator {
    pub fn init(ch: Option<u8>) -> Terminator {
        match ch {
            Some(0x07) => Terminator::Bel,
            _ => Terminator::St,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Action {
    pub focus: bool,
    pub report: bool,
}

impl Action {
    pub const DEFAULT: Action = Action {
        focus: true,
        report: false,
    };

    /// Mirrors upstream `parsePackedStruct`: `-` negates, unknown fields
    /// restore the protocol default.
    pub fn init(value: &str) -> Action {
        let mut result = Action::DEFAULT;
        for raw in value.split(',') {
            let trimmed = raw.trim_ascii();
            let (field, setting) = match trimmed.strip_prefix('-') {
                Some(rest) => (rest, false),
                None => (trimmed, true),
            };
            match field {
                "focus" => result.focus = setting,
                "report" => result.report = setting,
                _ => return Action::DEFAULT,
            }
        }
        result
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Occasion {
    Always,
    Invisible,
    Unfocused,
}

impl Occasion {
    pub const DEFAULT: Occasion = Occasion::Always;
    pub fn init(value: &str) -> Occasion {
        match value {
            "always" => Occasion::Always,
            "invisible" => Occasion::Invisible,
            "unfocused" => Occasion::Unfocused,
            _ => Occasion::DEFAULT,
        }
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PayloadKind {
    alive,
    body,
    buttons,
    close,
    icon,
    query,
    title,
    unknown,
}

impl PayloadKind {
    pub const DEFAULT: PayloadKind = PayloadKind::title;
    pub fn init(value: &str) -> PayloadKind {
        if value == "?" {
            return PayloadKind::query;
        }
        // "query" is deliberately not the query value; only `?` is.
        if value == "query" {
            return PayloadKind::unknown;
        }
        match value {
            "alive" => PayloadKind::alive,
            "body" => PayloadKind::body,
            "buttons" => PayloadKind::buttons,
            "close" => PayloadKind::close,
            "icon" => PayloadKind::icon,
            "title" => PayloadKind::title,
            _ => PayloadKind::unknown,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Urgency {
    Low,
    Normal,
    High,
}

impl Urgency {
    pub const DEFAULT: Urgency = Urgency::Normal;
    pub fn init(value: &str) -> Urgency {
        if value.len() != 1 {
            return Urgency::DEFAULT;
        }
        match value.as_bytes()[0] {
            b'0' => Urgency::Low,
            b'1' => Urgency::Normal,
            b'2' => Urgency::High,
            _ => Urgency::DEFAULT,
        }
    }
}

/// Mirrors upstream `kitty_metadata.ValueIterator` with a fixed key and the
/// OSC 99 value character set. Values borrow from `metadata`.
pub struct ValueIter<'a> {
    metadata: &'a str,
    pos: usize,
    key: &'a str,
}

impl<'a> ValueIter<'a> {
    pub fn new(metadata: &'a str, key: &'a str) -> ValueIter<'a> {
        ValueIter { metadata, pos: 0, key }
    }

    pub fn next(&mut self) -> Option<&'a str> {
        let bytes = self.metadata.as_bytes();
        while self.pos < bytes.len() {
            let end = bytes[self.pos..]
                .iter()
                .position(|&b| b == b':')
                .map(|i| self.pos + i)
                .unwrap_or(bytes.len());
            let field = &self.metadata[self.pos..end];
            self.pos = if end < bytes.len() { end + 1 } else { end };

            let equals = match field.find('=') {
                Some(v) => v,
                None => continue,
            };
            if field[..equals].trim_ascii() != self.key {
                continue;
            }
            let value = field[equals + 1..].trim_ascii();
            if !value.bytes().all(is_valid_metadata_byte) {
                continue;
            }
            return Some(value);
        }
        None
    }
}

const VALID_IDENTIFIER_CHARS: &str =
    "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_+.";
const EXTRA_VALUE_CHARS: &str = "/,(){}[]*&^%$#@!`~=?";

fn is_valid_metadata_byte(b: u8) -> bool {
    VALID_IDENTIFIER_CHARS.as_bytes().contains(&b) || EXTRA_VALUE_CHARS.as_bytes().contains(&b)
}

fn parse_identifier(value: &str) -> Option<String> {
    if value.bytes().all(|b| VALID_IDENTIFIER_CHARS.as_bytes().contains(&b)) {
        Some(value.to_string())
    } else {
        None
    }
}

fn parse_bool(value: &str) -> Option<bool> {
    match value {
        "0" => Some(false),
        "1" => Some(true),
        _ => None,
    }
}

/// Strict signed decimal parse mirroring `lib.parseInt(i32, value, 10)`.
fn parse_i32(value: &str) -> Option<i32> {
    if value.is_empty() {
        return None;
    }
    let bytes = value.as_bytes();
    let (negative, digits) = match bytes[0] {
        b'-' => (true, &bytes[1..]),
        _ => (false, bytes),
    };
    if digits.is_empty() {
        return None;
    }
    let mut magnitude: i64 = 0;
    for &b in digits {
        if !b.is_ascii_digit() {
            return None;
        }
        magnitude = magnitude.checked_mul(10)?.checked_add((b - b'0') as i64)?;
    }
    let signed = if negative { -magnitude } else { magnitude };
    i32::try_from(signed).ok()
}

/// Kitty "escape code safe UTF-8": valid UTF-8 without C0, DEL or C1 controls.
fn is_safe_utf8(data: &[u8]) -> bool {
    match std::str::from_utf8(data) {
        Ok(s) => s.chars().all(|c| {
            let cp = c as u32;
            !(cp <= 0x1f || cp == 0x7f || (0x80..=0x9f).contains(&cp))
        }),
        Err(_) => false,
    }
}

/// Mirrors upstream `kitty_desktop_notification.OSC`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Osc {
    pub metadata: String,
    pub payload: String,
    pub terminator: Terminator,
}

impl Osc {
    pub fn read_action(&self) -> Action {
        ValueIter::new(&self.metadata, "a")
            .next()
            .map(Action::init)
            .unwrap_or(Action::DEFAULT)
    }
    pub fn read_bool(&self, key: &str, default: bool) -> bool {
        ValueIter::new(&self.metadata, key)
            .next()
            .and_then(parse_bool)
            .unwrap_or(default)
    }
    pub fn read_str(&self, key: &str) -> Option<String> {
        ValueIter::new(&self.metadata, key).next().map(str::to_string)
    }
    pub fn read_identifier(&self, key: &str) -> Option<String> {
        ValueIter::new(&self.metadata, key)
            .next()
            .and_then(parse_identifier)
    }
    pub fn read_values(&self, key: &str) -> Vec<String> {
        let mut iter = ValueIter::new(&self.metadata, key);
        let mut out = Vec::new();
        while let Some(value) = iter.next() {
            out.push(value.to_string());
        }
        out
    }
    pub fn read_occasion(&self) -> Occasion {
        ValueIter::new(&self.metadata, "o")
            .next()
            .map(Occasion::init)
            .unwrap_or(Occasion::DEFAULT)
    }
    pub fn read_payload_kind(&self) -> PayloadKind {
        ValueIter::new(&self.metadata, "p")
            .next()
            .map(PayloadKind::init)
            .unwrap_or(PayloadKind::DEFAULT)
    }
    pub fn read_sound(&self) -> String {
        self.read_str("s").unwrap_or_else(|| "system".to_string())
    }
    pub fn read_urgency(&self) -> Urgency {
        ValueIter::new(&self.metadata, "u")
            .next()
            .map(Urgency::init)
            .unwrap_or(Urgency::DEFAULT)
    }
    pub fn read_wait(&self) -> i32 {
        let value = ValueIter::new(&self.metadata, "w").next();
        match value.and_then(parse_i32) {
            Some(v) if v >= -1 => v,
            _ => -1,
        }
    }
}

/// Parse an OSC 99 payload (everything after `99;`, terminator excluded).
/// Mirrors upstream `parse(parser, terminator_ch)`.
pub fn parse(data: &[u8], terminator_ch: Option<u8>) -> Option<Osc> {
    let split = data.iter().position(|&b| b == b';')?;
    let metadata = String::from_utf8_lossy(&data[..split]).into_owned();
    let payload = String::from_utf8_lossy(&data[split + 1..]).into_owned();

    let max = if parse_bool(
        ValueIter::new(&metadata, "e").next().unwrap_or(""),
    ) == Some(true)
    {
        MAX_ENCODED_PAYLOAD_BYTES
    } else {
        MAX_PLAIN_PAYLOAD_BYTES
    };
    if payload.len() > max || !is_safe_utf8(payload.as_bytes()) {
        return None;
    }
    Some(Osc {
        metadata,
        payload,
        terminator: Terminator::init(terminator_ch),
    })
}

fn p(input: &str) -> Option<Osc> {
    parse(
        input.strip_prefix("99;").expect("OSC 99 prefix").as_bytes(),
        Some(0x1b),
    )
}

fn cmd(input: &str) -> Osc {
    p(input).unwrap_or_else(|| panic!("valid OSC 99 expected: {input}"))
}

// upstream test: "OSC 99: empty metadata and payload"
#[test]
fn osc_99_empty_metadata_and_payload() {
    let c = cmd("99;;");
    assert_eq!(c.metadata, "");
    assert_eq!(c.payload, "");
    assert_eq!(c.read_action(), Action::DEFAULT);
    assert!(!c.read_bool("c", false));
    assert!(c.read_bool("d", true));
    assert!(!c.read_bool("e", false));
    assert_eq!(c.read_str("f"), None);
    assert_eq!(c.read_identifier("g"), None);
    assert_eq!(c.read_identifier("i"), None);
    assert!(c.read_values("n").is_empty());
    assert_eq!(c.read_occasion(), Occasion::Always);
    assert_eq!(c.read_payload_kind(), PayloadKind::title);
    assert_eq!(c.read_sound(), "system");
    assert!(c.read_values("t").is_empty());
    assert_eq!(c.read_urgency(), Urgency::Normal);
    assert_eq!(c.read_wait(), -1);
    assert_eq!(c.terminator, Terminator::St);
}

// upstream test: "OSC 99: empty metadata with payload"
#[test]
fn osc_99_empty_metadata_with_payload() {
    let c = cmd("99;;bobr");
    assert_eq!(c.metadata, "");
    assert_eq!(c.payload, "bobr");
    assert_eq!(c.read_action(), Action::DEFAULT);
    assert!(!c.read_bool("c", false));
    assert!(c.read_bool("d", true));
    assert!(!c.read_bool("e", false));
    assert_eq!(c.read_str("f"), None);
    assert_eq!(c.read_identifier("g"), None);
    assert_eq!(c.read_identifier("i"), None);
    assert!(c.read_values("n").is_empty());
    assert_eq!(c.read_occasion(), Occasion::Always);
    assert_eq!(c.read_payload_kind(), PayloadKind::title);
    assert_eq!(c.read_sound(), "system");
    assert!(c.read_values("t").is_empty());
    assert_eq!(c.read_urgency(), Urgency::Normal);
    assert_eq!(c.read_wait(), -1);
}

// upstream test: "OSC 99: payload size limits"
#[test]
fn osc_99_payload_size_limits() {
    let cases = [
        ("", MAX_PLAIN_PAYLOAD_BYTES, true),
        ("", MAX_PLAIN_PAYLOAD_BYTES + 1, false),
        ("e=1", MAX_ENCODED_PAYLOAD_BYTES, true),
        ("e=1", MAX_ENCODED_PAYLOAD_BYTES + 1, false),
    ];
    for (metadata, size, valid) in cases {
        let input = format!("99;{metadata};{}", "a".repeat(size));
        assert_eq!(p(&input).is_some(), valid, "metadata={metadata} size={size}");
    }
}

// upstream test: "OSC 99: unknown prefix does not hide dotted identifier"
#[test]
fn osc_99_unknown_prefix_does_not_hide_dotted_identifier() {
    assert_eq!(
        cmd("99;invalid=wrong:i=org.ghostty;payload").read_identifier("i"),
        Some("org.ghostty".to_string())
    );
}

// upstream test: "OSC 99: single parameter i"
#[test]
fn osc_99_single_parameter_i() {
    let c = cmd("99;i=bobr;payload");
    assert_eq!(c.payload, "payload");
    assert_eq!(c.read_identifier("i"), Some("bobr".to_string()));
}

// upstream test: "OSC 99: repeated parameter i"
#[test]
fn osc_99_repeated_parameter_i() {
    let c = cmd("99;i=bobr:i=foobar;payload");
    assert_eq!(c.payload, "payload");
    assert_eq!(c.read_identifier("i"), Some("bobr".to_string()));
}

// upstream test: "OSC 99: multiple types"
#[test]
fn osc_99_multiple_types() {
    let c = cmd("99;t=mail: t = chat : t = alert ;notification");
    assert_eq!(c.payload, "notification");
    assert_eq!(
        c.read_values("t"),
        vec!["mail".to_string(), "chat".to_string(), "alert".to_string()]
    );
}

// upstream test: "OSC 99: a 1"
#[test]
fn osc_99_a_1() {
    let c = cmd("99;a=report,focus;foobar");
    assert_eq!(c.payload, "foobar");
    assert_eq!(c.read_action(), Action { report: true, focus: true });
}

// upstream test: "OSC 99: a 2"
#[test]
fn osc_99_a_2() {
    let c = cmd("99;a=report,-focus;foobar");
    assert_eq!(c.read_action(), Action { report: true, focus: false });
}

// upstream test: "OSC 99: a 3"
#[test]
fn osc_99_a_3() {
    let c = cmd("99;a=-report,focus;foobar");
    assert_eq!(c.read_action(), Action { report: false, focus: true });
}

// upstream test: "OSC 99: a 4"
#[test]
fn osc_99_a_4() {
    let c = cmd("99;a=-report,-focus;foobar");
    assert_eq!(c.read_action(), Action { report: false, focus: false });
}

// upstream test: "OSC 99: c 1"
#[test]
fn osc_99_c_1() {
    let c = cmd("99;c=0;foobar");
    assert_eq!(c.payload, "foobar");
    assert!(!c.read_bool("c", false));
}

// upstream test: "OSC 99: c 2"
#[test]
fn osc_99_c_2() {
    let c = cmd("99;c=1;foobar");
    assert!(c.read_bool("c", false));
}

// upstream test: "OSC 99: c 3"
#[test]
fn osc_99_c_3() {
    let c = cmd("99;c=bobr;foobar");
    assert!(!c.read_bool("c", false));
}

// upstream test: "OSC 99: d 1"
#[test]
fn osc_99_d_1() {
    let c = cmd("99;d=0;foobar");
    assert!(!c.read_bool("d", true));
}

// upstream test: "OSC 99: d 2"
#[test]
fn osc_99_d_2() {
    let c = cmd("99;d=1;foobar");
    assert!(c.read_bool("d", true));
}

// upstream test: "OSC 99: d 3"
#[test]
fn osc_99_d_3() {
    let c = cmd("99;d=bobr;foobar");
    assert!(c.read_bool("d", true));
}

// upstream test: "OSC 99: e 1"
#[test]
fn osc_99_e_1() {
    let c = cmd("99;e=0;foobar");
    assert!(!c.read_bool("e", false));
}

// upstream test: "OSC 99: e 2"
#[test]
fn osc_99_e_2() {
    let c = cmd("99;e=1;foobar");
    assert!(c.read_bool("e", false));
}

// upstream test: "OSC 99: e 3"
#[test]
fn osc_99_e_3() {
    let c = cmd("99;e=bobr;foobar");
    assert!(!c.read_bool("e", false));
}

// upstream test: "OSC 99: f 1"
#[test]
fn osc_99_f_1() {
    let c = cmd("99;f=R2hvc3R0eQ==;foobar");
    assert_eq!(c.read_str("f"), Some("R2hvc3R0eQ==".to_string()));
}

// upstream test: "OSC 99: f 2"
#[test]
fn osc_99_f_2() {
    let c = cmd("99;c=0:f= R2hvc3R0eQ== ;foobar");
    assert_eq!(c.read_str("f"), Some("R2hvc3R0eQ==".to_string()));
}

// upstream test: "OSC 99: g 1"
#[test]
fn osc_99_g_1() {
    let c = cmd("99;c=0:g=7f8a9129-a35d-4e9f-8043-ce2700e15e2c;foobar");
    assert_eq!(
        c.read_identifier("g"),
        Some("7f8a9129-a35d-4e9f-8043-ce2700e15e2c".to_string())
    );
}

// upstream test: "OSC 99: g 2"
#[test]
fn osc_99_g_2() {
    let c = cmd("99;c=0:g=aaa*bbb;foobar");
    assert_eq!(c.read_identifier("g"), None);
}

// upstream test: "OSC 99: i 1"
#[test]
fn osc_99_i_1() {
    assert_eq!(cmd("99;;foobar").read_identifier("i"), None);
}

// upstream test: "OSC 99: i 2"
#[test]
fn osc_99_i_2() {
    assert_eq!(cmd("99;i=bobr;foobar").read_identifier("i"), Some("bobr".to_string()));
}

// upstream test: "OSC 99: i 3"
#[test]
fn osc_99_i_3() {
    assert_eq!(cmd("99;i=;foobar").read_identifier("i"), Some(String::new()));
}

// upstream test: "OSC 99: i 4"
#[test]
fn osc_99_i_4() {
    assert_eq!(cmd("99;i= :;foobar").read_identifier("i"), Some(String::new()));
}

// upstream test: "OSC 99: i 5"
#[test]
fn osc_99_i_5() {
    assert_eq!(cmd("99;i= bobr ;foobar").read_identifier("i"), Some("bobr".to_string()));
}

// upstream test: "OSC 99: i 6"
#[test]
fn osc_99_i_6() {
    assert_eq!(
        cmd("99;i= bobr : i=kurwa ;foobar").read_identifier("i"),
        Some("bobr".to_string())
    );
}

// upstream test: "OSC 99: n 1"
#[test]
fn osc_99_n_1() {
    let c = cmd("99;n=R2hvc3R0eQ==;foobar");
    assert_eq!(c.read_values("n"), vec!["R2hvc3R0eQ==".to_string()]);
}

// upstream test: "OSC 99: n 2"
#[test]
fn osc_99_n_2() {
    let c = cmd("99;n=R2hvc3R0eQ==:n=R2hvc3R0eQ==;foobar");
    assert_eq!(
        c.read_values("n"),
        vec!["R2hvc3R0eQ==".to_string(), "R2hvc3R0eQ==".to_string()]
    );
}

// upstream test: "OSC 99: o 1"
#[test]
fn osc_99_o_1() {
    assert_eq!(cmd("99;o= ;foobar").read_occasion(), Occasion::Always);
}

// upstream test: "OSC 99: o 2"
#[test]
fn osc_99_o_2() {
    assert_eq!(cmd("99;o=always;foobar").read_occasion(), Occasion::Always);
}

// upstream test: "OSC 99: o 3"
#[test]
fn osc_99_o_3() {
    assert_eq!(cmd("99;o=unfocused;foobar").read_occasion(), Occasion::Unfocused);
}

// upstream test: "OSC 99: o 4"
#[test]
fn osc_99_o_4() {
    assert_eq!(cmd("99;o=invisible;foobar").read_occasion(), Occasion::Invisible);
}

// upstream test: "OSC 99: o 5"
#[test]
fn osc_99_o_5() {
    assert_eq!(cmd("99;o=bobr;foobar").read_occasion(), Occasion::Always);
}

// upstream test: "OSC 99: p 1"
#[test]
fn osc_99_p_1() {
    assert_eq!(cmd("99;p=alive;foobar").read_payload_kind(), PayloadKind::alive);
}

// upstream test: "OSC 99: p 2"
#[test]
fn osc_99_p_2() {
    assert_eq!(cmd("99;p=body;foobar").read_payload_kind(), PayloadKind::body);
}

// upstream test: "OSC 99: p 3"
#[test]
fn osc_99_p_3() {
    assert_eq!(cmd("99;p=buttons;foobar").read_payload_kind(), PayloadKind::buttons);
}

// upstream test: "OSC 99: p 4"
#[test]
fn osc_99_p_4() {
    assert_eq!(cmd("99;p=close;foobar").read_payload_kind(), PayloadKind::close);
}

// upstream test: "OSC 99: p 5"
#[test]
fn osc_99_p_5() {
    assert_eq!(cmd("99;p=icon;foobar").read_payload_kind(), PayloadKind::icon);
}

// upstream test: "OSC 99: p 6"
#[test]
fn osc_99_p_6() {
    assert_eq!(cmd("99;p=?;foobar").read_payload_kind(), PayloadKind::query);
}

// upstream test: "OSC 99: p 7"
#[test]
fn osc_99_p_7() {
    assert_eq!(cmd("99;p=title;foobar").read_payload_kind(), PayloadKind::title);
}

// upstream test: "OSC 99: p 8"
#[test]
fn osc_99_p_8() {
    assert_eq!(cmd("99;p=query;foobar").read_payload_kind(), PayloadKind::unknown);
}

// upstream test: "OSC 99: p 9"
#[test]
fn osc_99_p_9() {
    assert_eq!(cmd("99;p=bobr;foobar").read_payload_kind(), PayloadKind::unknown);
}

// upstream test: "OSC 99: s 1"
#[test]
fn osc_99_s_1() {
    assert_eq!(cmd("99;s=R2hvc3R0eQ==;foobar").read_sound(), "R2hvc3R0eQ==");
}

// upstream test: "OSC 99: t 1"
#[test]
fn osc_99_t_1() {
    let c = cmd("99;t=R2hvc3R0eQ==;foobar");
    assert_eq!(c.read_values("t"), vec!["R2hvc3R0eQ==".to_string()]);
}

// upstream test: "OSC 99: t 2"
#[test]
fn osc_99_t_2() {
    let c = cmd("99;t=R2hvc3R0eQ==:t=R2hvc3R0eQ==;foobar");
    assert_eq!(
        c.read_values("t"),
        vec!["R2hvc3R0eQ==".to_string(), "R2hvc3R0eQ==".to_string()]
    );
}

// upstream test: "OSC 99: u 1"
#[test]
fn osc_99_u_1() {
    assert_eq!(cmd("99;u=0;foobar").read_urgency(), Urgency::Low);
}

// upstream test: "OSC 99: u 2"
#[test]
fn osc_99_u_2() {
    assert_eq!(cmd("99;u=1;foobar").read_urgency(), Urgency::Normal);
}

// upstream test: "OSC 99: u 3"
#[test]
fn osc_99_u_3() {
    assert_eq!(cmd("99;u=2;foobar").read_urgency(), Urgency::High);
}

// upstream test: "OSC 99: u 4"
#[test]
fn osc_99_u_4() {
    assert_eq!(cmd("99;u=bobr;foobar").read_urgency(), Urgency::Normal);
}

// upstream test: "OSC 99: w 1"
#[test]
fn osc_99_w_1() {
    assert_eq!(cmd("99;w=0;foobar").read_wait(), 0);
}

// upstream test: "OSC 99: w 2"
#[test]
fn osc_99_w_2() {
    assert_eq!(cmd("99;w=-1;foobar").read_wait(), -1);
}

// upstream test: "OSC 99: w 3"
#[test]
fn osc_99_w_3() {
    assert_eq!(cmd("99;w=-42;foobar").read_wait(), -1);
}

// upstream test: "OSC 99: w 4"
#[test]
fn osc_99_w_4() {
    assert_eq!(cmd("99;w=4294967296;foobar").read_wait(), -1);
}

// upstream test: "OSC 99: w 5"
#[test]
fn osc_99_w_5() {
    assert_eq!(cmd("99;w=4_2;foobar").read_wait(), -1);
}
