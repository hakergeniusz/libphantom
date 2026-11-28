// SPDX-License-Identifier: MIT
// Upstream: src/terminal/osc/parsers/program_status.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! OSC 7501 program-status protocol (T-141 backfill). Scalar-first 1:1
//! translation of the report validator, option reader and base64 text writer.

use super::osc_test_support::{is_safe_utf8, Terminator};
use crate::simd::base64::{decodeStrict, Padding};

pub const MAX_SEQUENCE_BYTES: usize = 4096;
pub const MAX_BODY_BYTES: usize = MAX_SEQUENCE_BYTES - b"\x1b]7501;".len() - b"\x1b\\".len();
pub const MAX_KEY_BYTES: usize = 16;
pub const MAX_MSG_ENCODED_BYTES: usize = 2732;
pub const MAX_MSG_BYTES: usize = 2048;
pub const MAX_TITLE_ENCODED_BYTES: usize = 256;
pub const MAX_TITLE_BYTES: usize = 192;
pub const MAX_APP_BYTES: usize = 32;
pub const MAX_ID_BYTES: usize = 128;
pub const MAX_ID_SEGMENT_BYTES: usize = 32;
pub const MAX_ID_DEPTH: usize = 8;

/// Upstream `query_reply`.
pub const QUERY_REPLY: &str =
    "?:states=idle,working,done,blocked,error:kinds=permission,question,auth";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Idle,
    Working,
    Done,
    Blocked,
    Error,
    Clear,
}

impl State {
    fn from_str(s: &str) -> Option<State> {
        Some(match s {
            "idle" => State::Idle,
            "working" => State::Working,
            "done" => State::Done,
            "blocked" => State::Blocked,
            "error" => State::Error,
            "clear" => State::Clear,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Permission,
    Question,
    Auth,
}

impl Kind {
    fn from_str(s: &str) -> Option<Kind> {
        Some(match s {
            "permission" => Kind::Permission,
            "question" => Kind::Question,
            "auth" => Kind::Auth,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionKey {
    Id,
    Kind,
    Progress,
    App,
    Title,
    Msg,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OptionValue {
    Str(String),
    Kind(Kind),
    Progress(u8),
}

/// Mirrors upstream `program_status.Report`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub state: State,
    /// Everything after `7501;`, already validated.
    pub data: String,
}

const NAME_BYTES: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_.+-";
const VALUE_BYTES: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_.+-,/=";

fn trim_ws(s: &[u8]) -> &[u8] {
    let start = s.iter().position(|c| !c.is_ascii_whitespace()).unwrap_or(s.len());
    let end = s.iter().rposition(|c| !c.is_ascii_whitespace()).map(|p| p + 1).unwrap_or(start);
    &s[start..end]
}

/// Mirrors upstream `kitty_metadata.ValueIterator`: every matching value,
/// trimmed of whitespace, optionally filtered to an allowed alphabet.
fn values<'a>(data: &'a [u8], key: &[u8], valid: Option<&'a [u8]>) -> Vec<&'a [u8]> {
    let mut out = Vec::new();
    for field in data.split(|&c| c == b':') {
        let eq = match field.iter().position(|&c| c == b'=') {
            Some(p) => p,
            None => continue,
        };
        if trim_ws(&field[..eq]) != key {
            continue;
        }
        let value = trim_ws(&field[eq + 1..]);
        if let Some(valid) = valid {
            if !value.iter().all(|c| valid.contains(c)) {
                continue;
            }
        }
        out.push(value);
    }
    out
}

fn last_value<'a>(data: &'a [u8], key: &[u8]) -> Option<&'a [u8]> {
    values(data, key, Some(VALUE_BYTES)).into_iter().last()
}

fn is_name(s: &[u8]) -> bool {
    !s.is_empty() && s.iter().all(|c| NAME_BYTES.contains(c))
}

fn validate_id(value: &[u8]) -> Result<(), ()> {
    if value.len() > MAX_ID_BYTES {
        return Err(());
    }
    let mut depth = 0usize;
    for segment in value.split(|&c| c == b'/') {
        depth += 1;
        if depth > MAX_ID_DEPTH || segment.len() > MAX_ID_SEGMENT_BYTES || !is_name(segment) {
            return Err(());
        }
    }
    Ok(())
}

fn parse_progress(value: &[u8]) -> Option<u8> {
    if value.is_empty() {
        return None;
    }
    let mut n: u16 = 0;
    for &c in value {
        if !c.is_ascii_digit() {
            return None;
        }
        n = n * 10 + u16::from(c - b'0');
        if n > 100 {
            return None;
        }
    }
    Some(n as u8)
}

/// Decode a base64 title/msg, tolerating absent padding, and check the text is
/// safe UTF-8 and within `MAX_MSG_BYTES`.
fn decode_text(encoded: &[u8]) -> Result<String, ()> {
    if encoded.is_empty() {
        return Ok(String::new());
    }
    let size = crate::simd::base64::maxLen(encoded);
    if size == 0 || size > MAX_MSG_BYTES {
        return Err(());
    }
    let mut buf = vec![0u8; size];
    let decoded = decodeStrict(encoded, &mut buf, Padding::Optional).map_err(|_| ())?;
    if !is_safe_utf8(decoded) {
        return Err(());
    }
    Ok(String::from_utf8_lossy(decoded).into_owned())
}

fn validate(data: &[u8]) -> Result<State, ()> {
    // A key that is too long breaks a limit, even an unknown key.
    for pair in data.split(|&c| c == b':') {
        let eq = match pair.iter().position(|&c| c == b'=') {
            Some(p) => p,
            None => continue,
        };
        if trim_ws(&pair[..eq]).len() > MAX_KEY_BYTES {
            return Err(());
        }
    }
    // Length limits apply to raw values, including ones a later pair replaces.
    for v in values(data, b"id", None) {
        validate_id(v)?;
    }
    for (key, limit) in [
        (b"app".as_slice(), MAX_APP_BYTES),
        (b"title".as_slice(), MAX_TITLE_ENCODED_BYTES),
        (b"msg".as_slice(), MAX_MSG_ENCODED_BYTES),
    ] {
        for v in values(data, key, None) {
            if v.len() > limit {
                return Err(());
            }
        }
    }
    if let Some(v) = last_value(data, b"title") {
        if decode_text(v)?.len() > MAX_TITLE_BYTES {
            return Err(());
        }
    }
    if let Some(v) = last_value(data, b"msg") {
        let _ = decode_text(v)?;
    }
    let state = last_value(data, b"state").ok_or(())?;
    State::from_str(std::str::from_utf8(state).map_err(|_| ())?).ok_or(())
}

impl Report {
    pub fn read_option(&self, option: OptionKey) -> Option<OptionValue> {
        let v = last_value(self.data.as_bytes(), match option {
            OptionKey::Id => b"id",
            OptionKey::Kind => b"kind",
            OptionKey::Progress => b"progress",
            OptionKey::App => b"app",
            OptionKey::Title => b"title",
            OptionKey::Msg => b"msg",
        })?;
        match option {
            OptionKey::Id => Some(OptionValue::Str(String::from_utf8_lossy(v).into_owned())),
            OptionKey::App => {
                if is_name(v) {
                    Some(OptionValue::Str(String::from_utf8_lossy(v).into_owned()))
                } else {
                    None
                }
            }
            OptionKey::Kind => {
                if self.state == State::Blocked {
                    Kind::from_str(std::str::from_utf8(v).ok()?).map(OptionValue::Kind)
                } else {
                    None
                }
            }
            OptionKey::Progress => match self.state {
                State::Working | State::Blocked => {
                    parse_progress(v).map(OptionValue::Progress)
                }
                _ => None,
            },
            OptionKey::Title | OptionKey::Msg => {
                if v.is_empty() {
                    None
                } else {
                    Some(OptionValue::Str(String::from_utf8_lossy(v).into_owned()))
                }
            }
        }
    }

    pub fn write_text(&self, option: OptionKey) -> Option<String> {
        debug_assert!(matches!(option, OptionKey::Title | OptionKey::Msg));
        match self.read_option(option) {
            Some(OptionValue::Str(s)) => decode_text(s.as_bytes()).ok(),
            _ => None,
        }
    }
}

/// Mirrors upstream `program_status.Command`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Query(Terminator),
    Report(Report),
}

/// Mirrors upstream `parse`: a `?` body is a support query, otherwise a
/// report that must pass `validate`.
pub fn parse(body: &[u8], terminator_ch: Option<u8>) -> Option<Command> {
    if body.len() > MAX_BODY_BYTES {
        return None;
    }
    if body == b"?" {
        return Some(Command::Query(Terminator::init(terminator_ch)));
    }
    let state = validate(body).ok()?;
    Some(Command::Report(Report {
        state,
        data: String::from_utf8_lossy(body).into_owned(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(input: &str, term: Option<u8>) -> Option<Command> {
        // Upstream's OSC prefix state machine only dispatches an exact
        // `7501;` prefix; near misses ("75;", "75010;") are not commands.
        let body = input.strip_prefix("7501;")?;
        parse(body.as_bytes(), term)
    }

    fn report(cmd: Option<Command>) -> Report {
        match cmd.unwrap() {
            Command::Report(r) => r,
            other => panic!("expected report, got {other:?}"),
        }
    }

    // upstream test: "OSC 7501: query"
    #[test]
    fn osc7501_query() {
        assert_eq!(run("7501;?", Some(b'\x1b')), Some(Command::Query(Terminator::St)));
        assert_eq!(run("7501;?", Some(0x07)), Some(Command::Query(Terminator::Bel)));
    }

    // upstream test: "OSC 7501: query reply lists every state and kind"
    #[test]
    fn osc7501_query_reply_lists_every_state_and_kind() {
        assert_eq!(
            QUERY_REPLY,
            "?:states=idle,working,done,blocked,error:kinds=permission,question,auth"
        );
    }

    // upstream test: "OSC 7501: minimal report"
    #[test]
    fn osc7501_minimal_report() {
        let r = report(run("7501;state=idle", Some(b'\x1b')));
        assert_eq!(r.state, State::Idle);
        assert_eq!(r.read_option(OptionKey::Kind), None);
        assert_eq!(r.read_option(OptionKey::Progress), None);
        assert_eq!(r.read_option(OptionKey::Id), None);
        assert_eq!(r.read_option(OptionKey::App), None);
        assert_eq!(r.read_option(OptionKey::Title), None);
        assert_eq!(r.read_option(OptionKey::Msg), None);
    }

    // upstream test: "OSC 7501: all keys"
    #[test]
    fn osc7501_all_keys() {
        let r = report(run("7501;state=blocked:kind=permission:progress=42:id=tf/plan:app=terraform:title=UGxhbg==:msg=QXBwbHkgMyB0byBhZGQsIDEgdG8gY2hhbmdlLCAwIHRvIGRlc3Ryb3k/", Some(b'\x1b')));
        assert_eq!(r.state, State::Blocked);
        assert_eq!(r.read_option(OptionKey::Kind), Some(OptionValue::Kind(Kind::Permission)));
        assert_eq!(r.read_option(OptionKey::Progress), Some(OptionValue::Progress(42)));
        assert_eq!(r.read_option(OptionKey::Id), Some(OptionValue::Str("tf/plan".into())));
        assert_eq!(r.read_option(OptionKey::App), Some(OptionValue::Str("terraform".into())));
        assert_eq!(r.write_text(OptionKey::Title).as_deref(), Some("Plan"));
        assert_eq!(
            r.write_text(OptionKey::Msg).as_deref(),
            Some("Apply 3 to add, 1 to change, 0 to destroy?")
        );
    }

    // upstream test: "OSC 7501: base64 padding is optional"
    #[test]
    fn osc7501_base64_padding_is_optional() {
        let r = report(run("7501;state=done:msg=UGxhbg", Some(b'\x1b')));
        assert_eq!(r.write_text(OptionKey::Msg).as_deref(), Some("Plan"));
    }

    // upstream test: "OSC 7501: whitespace around keys and values"
    #[test]
    fn osc7501_whitespace_around_keys_and_values() {
        let r = report(run("7501; state = working :\tapp=cargo\t", Some(b'\x1b')));
        assert_eq!(r.state, State::Working);
        assert_eq!(r.read_option(OptionKey::App), Some(OptionValue::Str("cargo".into())));
    }

    // upstream test: "OSC 7501: last value wins"
    #[test]
    fn osc7501_last_value_wins() {
        let r = report(run("7501;state=idle:app=a:state=done:app=b", Some(b'\x1b')));
        assert_eq!(r.state, State::Done);
        assert_eq!(r.read_option(OptionKey::App), Some(OptionValue::Str("b".into())));
    }

    // upstream test: "OSC 7501: malformed pairs and unknown keys are skipped"
    #[test]
    fn osc7501_malformed_pairs_and_unknown_keys_are_skipped() {
        let r = report(run("7501;garbage:=x:Bad=1:app=b@d:future=yes:state=working:app=ok:::", Some(b'\x1b')));
        assert_eq!(r.state, State::Working);
        assert_eq!(r.read_option(OptionKey::App), Some(OptionValue::Str("ok".into())));
    }

    // upstream test: "OSC 7501: kind and progress only apply to some states"
    #[test]
    fn osc7501_kind_and_progress_only_apply_to_some_states() {
        let r = report(run("7501;state=working:kind=auth:progress=10", Some(b'\x1b')));
        assert_eq!(r.read_option(OptionKey::Kind), None);
        assert_eq!(r.read_option(OptionKey::Progress), Some(OptionValue::Progress(10)));

        let r = report(run("7501;state=done:kind=auth:progress=10", Some(b'\x1b')));
        assert_eq!(r.read_option(OptionKey::Kind), None);
        assert_eq!(r.read_option(OptionKey::Progress), None);

        let r = report(run("7501;state=blocked:kind=dance", Some(b'\x1b')));
        assert_eq!(r.read_option(OptionKey::Kind), None);
    }

    // upstream test: "OSC 7501: out of range progress is absent"
    #[test]
    fn osc7501_out_of_range_progress_is_absent() {
        let cases: [(&str, Option<u8>); 11] = [
            ("0", Some(0)),
            ("100", Some(100)),
            ("101", None),
            ("256", None),
            ("99999999999999999999", None),
            ("-1", None),
            ("+1", None),
            ("4.5", None),
            ("1_0", None),
            ("007", Some(7)),
            ("", None),
        ];
        for (value, expected) in cases {
            let r = report(run(&format!("7501;state=working:progress={value}"), Some(b'\x1b')));
            assert_eq!(
                r.read_option(OptionKey::Progress),
                expected.map(OptionValue::Progress),
                "progress {value:?}"
            );
        }
    }

    // upstream test: "OSC 7501: invalid app is ignored"
    #[test]
    fn osc7501_invalid_app_is_ignored() {
        let r = report(run("7501;state=idle:app=a/b", Some(b'\x1b')));
        assert_eq!(r.read_option(OptionKey::App), None);
    }

    // upstream test: "OSC 7501: ids"
    #[test]
    fn osc7501_ids() {
        let max_segment = "a".repeat(MAX_ID_SEGMENT_BYTES);
        let valid = [
            "a",
            "build/test",
            "A-Z_0.9+",
            &max_segment,
            "a/b/c/d/e/f/g/h",
        ];
        for id in valid {
            let r = report(run(&format!("7501;state=clear:id={id}"), Some(b'\x1b')));
            assert_eq!(r.read_option(OptionKey::Id), Some(OptionValue::Str(id.into())));
        }

        let long_segment = "a".repeat(31);
        let long = format!("{}/", long_segment).repeat(128);
        let long_max = format!("{max_segment}a");
        let long_depth = format!("{long}a");
        let invalid: Vec<&str> = vec![
            "",
            "/",
            "a/",
            "/a",
            "a//b",
            "a,b",
            "a=b",
            "a@b",
            "a b",
            "a%20b",
            &long_max,
            "a/b/c/d/e/f/g/h/i",
            &long_depth,
        ];
        for id in invalid {
            for term in [Some(b'\x1b'), Some(0x07)] {
                assert_eq!(run(&format!("7501;state=clear:id={id}"), term), None, "id {id:?}");
            }
            assert_eq!(
                run(&format!("7501;state=clear:id={id}:id=a"), Some(b'\x1b')),
                None,
                "id replaced {id:?}"
            );
        }
    }

    // upstream test: "OSC 7501: limits apply to values with disallowed bytes"
    #[test]
    fn osc7501_limits_apply_to_values_with_disallowed_bytes() {
        let long_app = "a".repeat(MAX_APP_BYTES);
        assert_eq!(run(&format!("7501;state=idle:app=@{}", long_app), Some(b'\x1b')), None);
    }

    // upstream test: "OSC 7501: text must decode to safe UTF-8"
    #[test]
    fn osc7501_text_must_decode_to_safe_utf8() {
        let invalid = [
            "7501;state=done:msg=a",
            "7501;state=done:msg=QQ=",
            "7501;state=done:title=a",
            "7501;state=done:msg=YQpi", // "a\nb"
            "7501;state=done:msg=wps=", // C1 as UTF-8
            "7501;state=done:msg=/w==", // invalid UTF-8
        ];
        for input in invalid {
            assert_eq!(run(input, Some(b'\x1b')), None, "input {input:?}");
        }
        let r = report(run("7501;state=done:msg=5a6J5YWo", Some(b'\x1b')));
        assert_eq!(r.write_text(OptionKey::Msg).as_deref(), Some("安全"));
    }

    // upstream test: "OSC 7501: empty text is absent"
    #[test]
    fn osc7501_empty_text_is_absent() {
        let r = report(run("7501;state=done:msg=:title=", Some(b'\x1b')));
        assert_eq!(r.read_option(OptionKey::Msg), None);
        assert_eq!(r.read_option(OptionKey::Title), None);
    }

    // upstream test: "OSC 7501: discarded reports"
    #[test]
    fn osc7501_discarded_reports() {
        // "QUFB" decodes to "AAA"; "QUE" decodes to "AA".
        let title = "QUFB".repeat(MAX_TITLE_ENCODED_BYTES / 4);
        let main = "QUFB".repeat(MAX_MSG_BYTES / 3);
        let msg = format!("{main}QUE");
        let fill = MAX_SEQUENCE_BYTES - b"\x1b]7501;state=idle:".len() - b"\x1b\\".len();

        let key_ok = format!("7501;state=idle:{}=1", "a".repeat(MAX_KEY_BYTES));
        let key_long = format!("7501;state=idle:{}=1", "a".repeat(MAX_KEY_BYTES + 1));
        let app_long = format!("7501;state=idle:app={}", "a".repeat(MAX_APP_BYTES + 1));
        let app_long_then_ok = format!("7501;state=idle:app={}:app=ok", "a".repeat(MAX_APP_BYTES + 1));
        let title_ok = format!("7501;state=idle:title={title}");
        let title_long = format!("7501;state=idle:title={title}QUFB");
        let msg_ok = format!("7501;state=idle:msg={msg}");
        let msg_long = format!("7501;state=idle:msg={main}QUFB");
        let fill_ok = format!("7501;state=idle:{}", "x".repeat(fill));
        let fill_long = format!("7501;state=idle:{}", "x".repeat(fill + 1));
        let cases: Vec<(&str, bool)> = vec![
            ("7501;", false),
            ("7501;app=cargo", false),
            ("7501;state=sleeping", false),
            ("7501;state=", false),
            ("7501;state=IDLE", false),
            (&key_ok, true),
            (&key_long, false),
            (&app_long, false),
            (&app_long_then_ok, false),
            (&title_ok, true),
            (&title_long, false),
            (&msg_ok, true),
            (&msg_long, false),
            (&fill_ok, true),
            (&fill_long, false),
            // Numbers that only start like 7501 are not dispatched at all.
            ("75;state=idle", false),
            ("750;state=idle", false),
            ("75010;state=idle", false),
            ("7501", false),
        ];
        for (input, expected) in cases {
            assert_eq!(run(input, Some(b'\x1b')).is_some(), expected, "input {input:?}");
        }
    }

    // upstream test: "OSC 7501: no allocator"
    #[test]
    fn osc7501_no_allocator() {
        // The port uses owned Strings, so the allocator/no-allocator split is
        // invisible; the same input and expected values are asserted.
        let r = report(run("7501;state=working:app=cargo", Some(b'\x1b')));
        assert_eq!(r.state, State::Working);
        assert_eq!(r.read_option(OptionKey::App), Some(OptionValue::Str("cargo".into())));
    }
}
