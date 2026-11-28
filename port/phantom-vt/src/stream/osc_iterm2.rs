// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/osc/parsers/iterm2.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! OSC 1337 iTerm2 protocol (T-140 backfill). Scalar-first 1:1 translation.
//! Upstream's `StaticStringMapWithEql(Key, ascii.eqlIgnoreCase)` is mirrored by
//! a linear case-insensitive table; every key, value and rejection case is
//! preserved verbatim.

/// Mirrors upstream `osc/parsers/iterm2.zig` `Key`.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    AddAnnotation,
    AddHiddenAnnotation,
    Block,
    Button,
    ClearCapturedOutput,
    ClearScrollback,
    Copy,
    CopyToClipboard,
    CurrentDir,
    CursorShape,
    Custom,
    Disinter,
    EndCopy,
    File,
    FileEnd,
    FilePart,
    HighlightCursorLine,
    MultipartFile,
    OpenURL,
    PopKeyLabels,
    PushKeyLabels,
    RemoteHost,
    ReportCellSize,
    ReportVariable,
    RequestAttention,
    RequestUpload,
    SetBackgroundImageFile,
    SetBadgeFormat,
    SetColors,
    SetKeyLabel,
    SetMark,
    SetProfile,
    SetUserVar,
    ShellIntegrationVersion,
    StealFocus,
    UnicodeVersion,
}

const KEYS: &[(&str, Key)] = &[
    ("AddAnnotation", Key::AddAnnotation),
    ("AddHiddenAnnotation", Key::AddHiddenAnnotation),
    ("Block", Key::Block),
    ("Button", Key::Button),
    ("ClearCapturedOutput", Key::ClearCapturedOutput),
    ("ClearScrollback", Key::ClearScrollback),
    ("Copy", Key::Copy),
    ("CopyToClipboard", Key::CopyToClipboard),
    ("CurrentDir", Key::CurrentDir),
    ("CursorShape", Key::CursorShape),
    ("Custom", Key::Custom),
    ("Disinter", Key::Disinter),
    ("EndCopy", Key::EndCopy),
    ("File", Key::File),
    ("FileEnd", Key::FileEnd),
    ("FilePart", Key::FilePart),
    ("HighlightCursorLine", Key::HighlightCursorLine),
    ("MultipartFile", Key::MultipartFile),
    ("OpenURL", Key::OpenURL),
    ("PopKeyLabels", Key::PopKeyLabels),
    ("PushKeyLabels", Key::PushKeyLabels),
    ("RemoteHost", Key::RemoteHost),
    ("ReportCellSize", Key::ReportCellSize),
    ("ReportVariable", Key::ReportVariable),
    ("RequestAttention", Key::RequestAttention),
    ("RequestUpload", Key::RequestUpload),
    ("SetBackgroundImageFile", Key::SetBackgroundImageFile),
    ("SetBadgeFormat", Key::SetBadgeFormat),
    ("SetColors", Key::SetColors),
    ("SetKeyLabel", Key::SetKeyLabel),
    ("SetMark", Key::SetMark),
    ("SetProfile", Key::SetProfile),
    ("SetUserVar", Key::SetUserVar),
    ("ShellIntegrationVersion", Key::ShellIntegrationVersion),
    ("StealFocus", Key::StealFocus),
    ("UnicodeVersion", Key::UnicodeVersion),
];

fn lookup_key(bytes: &[u8]) -> Option<Key> {
    let s = std::str::from_utf8(bytes).ok()?;
    KEYS.iter().find(|(name, _)| name.eq_ignore_ascii_case(s)).map(|(_, k)| *k)
}

/// Mirrors the subset of upstream `osc.Command` produced by OSC 1337.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    ClipboardContents { kind: u8, data: String },
    ReportPwd { value: String },
    /// Upstream `parser.command = .invalid` -> `Parser.end()` returns null.
    Invalid,
}

/// Parse an OSC 1337 payload (everything after `1337;`, terminator excluded).
/// Mirrors upstream `parse(parser, terminator)` byte-for-byte.
pub fn parse(data: &[u8]) -> Option<Command> {
    let (key_bytes, value): (&[u8], Option<&[u8]>) = match data.iter().position(|&b| b == b'=') {
        Some(index) => (&data[..index], Some(&data[index + 1..])),
        None => (data, None),
    };
    let key = lookup_key(key_bytes)?;
    match key {
        Key::Copy => {
            let mut value = value?;
            // A blank entry to clear the clipboard is an OSC 52-ism.
            if value.is_empty() || value[0] != b':' {
                return None;
            }
            value = &value[1..];
            if value.is_empty() || (value.len() == 1 && value[0] == b'?') {
                return None;
            }
            // Upstream deliberately does not validate base64 here.
            Some(Command::ClipboardContents {
                kind: b'c',
                data: String::from_utf8_lossy(value).into_owned(),
            })
        }
        Key::CurrentDir => {
            let value = value?;
            if value.is_empty() {
                return None;
            }
            Some(Command::ReportPwd {
                value: String::from_utf8_lossy(value).into_owned(),
            })
        }
        // All other recognized keys are logged as unimplemented upstream and
        // resolve to `.invalid`.
        _ => None,
    }
}

/// Local equivalent of feeding an OSC 1337 sequence to `osc.Parser` and
/// calling `end('\x1b')`: strips the fixed prefix and runs `parse`.
fn p(input: &str) -> Option<Command> {
    let payload = input.strip_prefix("1337;").expect("OSC 1337 prefix");
    parse(payload.as_bytes())
}

// upstream test: "OSC: 1337: test valid unimplemented key with no value"
#[test]
fn osc_1337_test_valid_unimplemented_key_with_no_value() {
    assert_eq!(p("1337;SetBadgeFormat"), None);
}

// upstream test: "OSC: 1337: test valid unimplemented key with empty value"
#[test]
fn osc_1337_test_valid_unimplemented_key_with_empty_value() {
    assert_eq!(p("1337;SetBadgeFormat="), None);
}

// upstream test: "OSC: 1337: test valid unimplemented key with non-empty value"
#[test]
fn osc_1337_test_valid_unimplemented_key_with_non_empty_value() {
    assert_eq!(p("1337;SetBadgeFormat=abc123"), None);
}

// upstream test: "OSC: 1337: test valid key with lower case and with no value"
#[test]
fn osc_1337_test_valid_key_with_lower_case_and_with_no_value() {
    assert_eq!(p("1337;setbadgeformat"), None);
}

// upstream test: "OSC: 1337: test valid key with lower case and with empty value"
#[test]
fn osc_1337_test_valid_key_with_lower_case_and_with_empty_value() {
    assert_eq!(p("1337;setbadgeformat="), None);
}

// upstream test: "OSC: 1337: test valid key with lower case and with non-empty value"
#[test]
fn osc_1337_test_valid_key_with_lower_case_and_with_non_empty_value() {
    assert_eq!(p("1337;setbadgeformat=abc123"), None);
}

// upstream test: "OSC: 1337: test invalid key with no value"
#[test]
fn osc_1337_test_invalid_key_with_no_value() {
    assert_eq!(p("1337;BobrKurwa"), None);
}

// upstream test: "OSC: 1337: test invalid key with empty value"
#[test]
fn osc_1337_test_invalid_key_with_empty_value() {
    assert_eq!(p("1337;BobrKurwa="), None);
}

// upstream test: "OSC: 1337: test invalid key with non-empty value"
#[test]
fn osc_1337_test_invalid_key_with_non_empty_value() {
    assert_eq!(p("1337;BobrKurwa=abc123"), None);
}

// upstream test: "OSC: 1337: test Copy with no value"
#[test]
fn osc_1337_test_copy_with_no_value() {
    assert_eq!(p("1337;Copy"), None);
}

// upstream test: "OSC: 1337: test Copy with empty value"
#[test]
fn osc_1337_test_copy_with_empty_value() {
    assert_eq!(p("1337;Copy="), None);
}

// upstream test: "OSC: 1337: test Copy with only prefix colon"
#[test]
fn osc_1337_test_copy_with_only_prefix_colon() {
    assert_eq!(p("1337;Copy=:"), None);
}

// upstream test: "OSC: 1337: test Copy with question mark"
#[test]
fn osc_1337_test_copy_with_question_mark() {
    assert_eq!(p("1337;Copy=:?"), None);
}

// upstream test: "OSC: 1337: test Copy with non-empty value that is invalid base64"
#[test]
#[ignore = "upstream error.SkipZigTest: base64 data is intentionally not validated for performance"]
fn osc_1337_test_copy_with_non_empty_value_that_is_invalid_base64() {
    assert_eq!(p("1337;Copy=:abc123"), None);
}

// upstream test: "OSC: 1337: test Copy with non-empty value that is valid base64 but not prefixed with a colon"
#[test]
fn osc_1337_test_copy_with_non_empty_value_that_is_valid_base64_but_not_prefixed_with_a_colon() {
    assert_eq!(p("1337;Copy=YWJjMTIz"), None);
}

// upstream test: "OSC: 1337: test Copy with non-empty value that is valid base64"
#[test]
fn osc_1337_test_copy_with_non_empty_value_that_is_valid_base64() {
    assert_eq!(
        p("1337;Copy=:YWJjMTIz"),
        Some(Command::ClipboardContents {
            kind: b'c',
            data: "YWJjMTIz".to_string(),
        })
    );
}

// upstream test: "OSC: 1337: test CurrentDir with no value"
#[test]
fn osc_1337_test_current_dir_with_no_value() {
    assert_eq!(p("1337;CurrentDir"), None);
}

// upstream test: "OSC: 1337: test CurrentDir with empty value"
#[test]
fn osc_1337_test_current_dir_with_empty_value() {
    assert_eq!(p("1337;CurrentDir="), None);
}

// upstream test: "OSC: 1337: test CurrentDir with non-empty value"
#[test]
fn osc_1337_test_current_dir_with_non_empty_value() {
    assert_eq!(
        p("1337;CurrentDir=abc123"),
        Some(Command::ReportPwd {
            value: "abc123".to_string(),
        })
    );
}
