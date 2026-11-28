// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/cli/CommaSplitter.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28

//! Iterator that splits a string into fields by commas, honoring quotes and
//! escapes. Ported 1:1 from upstream `src/cli/CommaSplitter.zig`.
//!
//! Quotes and escapes are intentionally NOT decoded; that is a separate step.

/// Whether backslash acts as an escape character outside quoted strings.
/// On Windows, backslash is the path separator so it is always literal
/// outside quotes (mirrors upstream `escape_outside_quotes`).
pub const ESCAPE_OUTSIDE_QUOTES: bool = !cfg!(windows);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    UnclosedQuote,
    UnfinishedEscape,
    IllegalEscape,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            Error::UnclosedQuote => "UnclosedQuote",
            Error::UnfinishedEscape => "UnfinishedEscape",
            Error::IllegalEscape => "IllegalEscape",
        };
        f.write_str(name)
    }
}

impl std::error::Error for Error {}

#[derive(Debug, Clone)]
pub struct CommaSplitter<'a> {
    /// The string being split.
    pub str: &'a str,
    /// How much of the string has been consumed so far.
    pub index: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Normal,
    Quoted,
    Escape,
    HexEscape,
    UnicodeEscape,
}

impl<'a> CommaSplitter<'a> {
    pub fn init(str: &'a str) -> Self {
        Self { str, index: 0 }
    }

    /// Return the next field, or `None` when no fields remain.
    pub fn next(&mut self) -> Result<Option<&'a str>, Error> {
        if self.index >= self.str.len() {
            return Ok(None);
        }

        let start = self.index;
        let bytes = self.str.as_bytes();
        let mut state = State::Normal;
        let mut last = State::Normal;
        let mut hexescape_digits: usize = 0;
        let mut unicodeescape_start = true;
        let mut unicodeescape_digits: usize = 0;
        let mut unicodeescape_value: usize = 0;

        loop {
            match state {
                State::Normal => {
                    if self.index >= self.str.len() {
                        return Ok(Some(&self.str[start..]));
                    }
                    match bytes[self.index] {
                        b',' => {
                            self.index += 1;
                            return Ok(Some(&self.str[start..self.index - 1]));
                        }
                        b'"' => {
                            self.index += 1;
                            state = State::Quoted;
                        }
                        b'\\' => {
                            self.index += 1;
                            if ESCAPE_OUTSIDE_QUOTES {
                                last = State::Normal;
                                state = State::Escape;
                            }
                        }
                        _ => self.index += 1,
                    }
                }
                State::Quoted => {
                    if self.index >= self.str.len() {
                        return Err(Error::UnclosedQuote);
                    }
                    match bytes[self.index] {
                        b'"' => {
                            self.index += 1;
                            state = State::Normal;
                        }
                        b'\\' => {
                            self.index += 1;
                            last = State::Quoted;
                            state = State::Escape;
                        }
                        _ => self.index += 1,
                    }
                }
                State::Escape => {
                    if self.index >= self.str.len() {
                        return Err(Error::UnfinishedEscape);
                    }
                    match bytes[self.index] {
                        b'n' | b'r' | b't' | b'\\' | b'\'' | b'"' => {
                            self.index += 1;
                            state = last;
                        }
                        b'x' => {
                            self.index += 1;
                            hexescape_digits = 0;
                            state = State::HexEscape;
                        }
                        b'u' => {
                            self.index += 1;
                            unicodeescape_start = true;
                            unicodeescape_digits = 0;
                            unicodeescape_value = 0;
                            state = State::UnicodeEscape;
                        }
                        _ => return Err(Error::IllegalEscape),
                    }
                }
                State::HexEscape => {
                    if self.index >= self.str.len() {
                        return Err(Error::UnfinishedEscape);
                    }
                    match bytes[self.index] {
                        b'0'..=b'9' | b'a'..=b'f' | b'A'..=b'F' => {
                            self.index += 1;
                            hexescape_digits += 1;
                            if hexescape_digits == 2 {
                                state = last;
                            }
                        }
                        _ => return Err(Error::IllegalEscape),
                    }
                }
                State::UnicodeEscape => {
                    if self.index >= self.str.len() {
                        return Err(Error::UnfinishedEscape);
                    }
                    if unicodeescape_start {
                        if bytes[self.index] == b'{' {
                            self.index += 1;
                            unicodeescape_value = 0;
                            unicodeescape_start = false;
                        } else {
                            return Err(Error::IllegalEscape);
                        }
                    } else {
                        match bytes[self.index] {
                            b'}' => {
                                self.index += 1;
                                if unicodeescape_digits == 0 {
                                    return Err(Error::IllegalEscape);
                                }
                                state = last;
                            }
                            b'0'..=b'9' => {
                                self.index += 1;
                                unicodeescape_digits += 1;
                                unicodeescape_value <<= 4;
                                unicodeescape_value += (bytes[self.index - 1] - b'0') as usize;
                            }
                            b'a'..=b'f' => {
                                self.index += 1;
                                unicodeescape_digits += 1;
                                unicodeescape_value <<= 4;
                                unicodeescape_value += (bytes[self.index - 1] - b'a' + 10) as usize;
                            }
                            b'A'..=b'F' => {
                                self.index += 1;
                                unicodeescape_digits += 1;
                                unicodeescape_value <<= 4;
                                unicodeescape_value += (bytes[self.index - 1] - b'A' + 10) as usize;
                            }
                            _ => return Err(Error::IllegalEscape),
                        }
                        if unicodeescape_value > 0x10ffff {
                            return Err(Error::IllegalEscape);
                        }
                    }
                }
            }
        }
    }

    /// Return any remaining string data, whether it has a comma or not.
    pub fn rest(&mut self) -> Option<&'a str> {
        if self.index >= self.str.len() {
            return None;
        }
        let rest = &self.str[self.index..];
        self.index = self.str.len();
        Some(rest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn split_once(s: &str) -> Result<Option<&str>, Error> {
        CommaSplitter::init(s).next()
    }

    // upstream test: "splitter 1"
    #[test]
    fn splitter_1() {
        let mut s = CommaSplitter::init("a,b,c");
        assert_eq!(s.next().unwrap(), Some("a"));
        assert_eq!(s.next().unwrap(), Some("b"));
        assert_eq!(s.next().unwrap(), Some("c"));
        assert_eq!(s.next().unwrap(), None);
    }

    // upstream test: "splitter 2"
    #[test]
    fn splitter_2() {
        let mut s = CommaSplitter::init("");
        assert_eq!(s.next().unwrap(), None);
    }

    // upstream test: "splitter 3"
    #[test]
    fn splitter_3() {
        let mut s = CommaSplitter::init("a");
        assert_eq!(s.next().unwrap(), Some("a"));
        assert_eq!(s.next().unwrap(), None);
    }

    // upstream test: "splitter 4"
    #[test]
    fn splitter_4() {
        let mut s = CommaSplitter::init("\\x5a");
        assert_eq!(s.next().unwrap(), Some("\\x5a"));
        assert_eq!(s.next().unwrap(), None);
    }

    // upstream test: "splitter 5"
    #[test]
    fn splitter_5() {
        let mut s = CommaSplitter::init("'a',b");
        assert_eq!(s.next().unwrap(), Some("'a'"));
        assert_eq!(s.next().unwrap(), Some("b"));
        assert_eq!(s.next().unwrap(), None);
    }

    // upstream test: "splitter 6"
    #[test]
    fn splitter_6() {
        let mut s = CommaSplitter::init("'a,b',c");
        assert_eq!(s.next().unwrap(), Some("'a"));
        assert_eq!(s.next().unwrap(), Some("b'"));
        assert_eq!(s.next().unwrap(), Some("c"));
        assert_eq!(s.next().unwrap(), None);
    }

    // upstream test: "splitter 7"
    #[test]
    fn splitter_7() {
        let mut s = CommaSplitter::init("\"a,b\",c");
        assert_eq!(s.next().unwrap(), Some("\"a,b\""));
        assert_eq!(s.next().unwrap(), Some("c"));
        assert_eq!(s.next().unwrap(), None);
    }

    // upstream test: "splitter 8"
    #[test]
    fn splitter_8() {
        let mut s = CommaSplitter::init(" a , b ");
        assert_eq!(s.next().unwrap(), Some(" a "));
        assert_eq!(s.next().unwrap(), Some(" b "));
        assert_eq!(s.next().unwrap(), None);
    }

    // upstream test: "splitter 9" (upstream SkipZigTest on Windows)
    #[test]
    fn splitter_9() {
        assert_eq!(split_once("\\x"), Err(Error::UnfinishedEscape));
    }

    // upstream test: "splitter 10"
    #[test]
    fn splitter_10() {
        assert_eq!(split_once("\\x5"), Err(Error::UnfinishedEscape));
    }

    // upstream test: "splitter 11"
    #[test]
    fn splitter_11() {
        assert_eq!(split_once("\\u"), Err(Error::UnfinishedEscape));
    }

    // upstream test: "splitter 12"
    #[test]
    fn splitter_12() {
        assert_eq!(split_once("\\u{"), Err(Error::UnfinishedEscape));
    }

    // upstream test: "splitter 13"
    #[test]
    fn splitter_13() {
        assert_eq!(split_once("\\u{}"), Err(Error::IllegalEscape));
    }

    // upstream test: "splitter 14"
    #[test]
    fn splitter_14() {
        assert_eq!(split_once("\\u{h1}"), Err(Error::IllegalEscape));
    }

    // upstream test: "splitter 15"
    #[test]
    fn splitter_15() {
        let mut s = CommaSplitter::init("\\u{10ffff}");
        assert_eq!(s.next().unwrap(), Some("\\u{10ffff}"));
        assert_eq!(s.next().unwrap(), None);
    }

    // upstream test: "splitter 16"
    #[test]
    fn splitter_16() {
        assert_eq!(split_once("\\u{110000}"), Err(Error::IllegalEscape));
    }

    // upstream test: "splitter 17"
    #[test]
    fn splitter_17() {
        assert_eq!(split_once("\\d"), Err(Error::IllegalEscape));
    }

    // upstream test: "splitter 18"
    #[test]
    fn splitter_18() {
        let mut s = CommaSplitter::init("\\n\\r\\t\\\"\\'\\\\");
        assert_eq!(s.next().unwrap(), Some("\\n\\r\\t\\\"\\'\\\\"));
        assert_eq!(s.next().unwrap(), None);
    }

    // upstream test: "splitter 19"
    #[test]
    fn splitter_19() {
        let mut s = CommaSplitter::init("\"abc'def'ghi\"");
        assert_eq!(s.next().unwrap(), Some("\"abc'def'ghi\""));
        assert_eq!(s.next().unwrap(), None);
    }

    // upstream test: "splitter 20"
    #[test]
    fn splitter_20() {
        let mut s = CommaSplitter::init("\",\",abc");
        assert_eq!(s.next().unwrap(), Some("\",\""));
        assert_eq!(s.next().unwrap(), Some("abc"));
        assert_eq!(s.next().unwrap(), None);
    }

    // upstream test: "splitter 21"
    #[test]
    fn splitter_21() {
        let mut s = CommaSplitter::init("'a','b', 'c'");
        assert_eq!(s.next().unwrap(), Some("'a'"));
        assert_eq!(s.next().unwrap(), Some("'b'"));
        assert_eq!(s.next().unwrap(), Some(" 'c'"));
        assert_eq!(s.next().unwrap(), None);
    }

    // upstream test: "splitter 22"
    #[test]
    fn splitter_22() {
        assert_eq!(split_once("abc\"def"), Err(Error::UnclosedQuote));
    }

    // upstream test: "splitter 23"
    #[test]
    fn splitter_23() {
        let mut s = CommaSplitter::init(
            "title:\"Focus Split: Up\",description:\"Focus the split above, if it exists.\",action:goto_split:up",
        );
        assert_eq!(s.next().unwrap(), Some("title:\"Focus Split: Up\""));
        assert_eq!(
            s.next().unwrap(),
            Some("description:\"Focus the split above, if it exists.\"")
        );
        assert_eq!(s.next().unwrap(), Some("action:goto_split:up"));
        assert_eq!(s.next().unwrap(), None);
    }

    // upstream test: "splitter 24"
    #[test]
    fn splitter_24() {
        let mut s = CommaSplitter::init("a,b,c,def");
        assert_eq!(s.next().unwrap(), Some("a"));
        assert_eq!(s.next().unwrap(), Some("b"));
        assert_eq!(s.rest(), Some("c,def"));
        assert_eq!(s.next().unwrap(), None);
    }

    // upstream test: "splitter 25"
    #[test]
    fn splitter_25() {
        let mut s = CommaSplitter::init("a,\\u{10,df}");
        assert_eq!(s.next().unwrap(), Some("a"));
        assert_eq!(s.next(), Err(Error::IllegalEscape));
    }

    // upstream test: "splitter rejects oversized Unicode escape with letters"
    #[test]
    fn splitter_rejects_oversized_unicode_escape_with_letters() {
        assert_eq!(split_once("\\u{aaaaaa}"), Err(Error::IllegalEscape));
    }

    // upstream test: "splitter rejects oversized Unicode escape with uppercase letters"
    #[test]
    fn splitter_rejects_oversized_unicode_escape_with_uppercase_letters() {
        assert_eq!(split_once("\\u{AAAAAA}"), Err(Error::IllegalEscape));
    }

    // upstream test: "splitter rejects oversized quoted Unicode escape with letters"
    #[test]
    fn splitter_rejects_oversized_quoted_unicode_escape_with_letters() {
        assert_eq!(split_once("\"\\u{aaaaaa}\""), Err(Error::IllegalEscape));
    }

    // upstream test: "splitter rejects oversized quoted Unicode escape with uppercase letters"
    #[test]
    fn splitter_rejects_oversized_quoted_unicode_escape_with_uppercase_letters() {
        assert_eq!(split_once("\"\\u{AAAAAA}\""), Err(Error::IllegalEscape));
    }

    // upstream test: "splitter: windows paths" (upstream SkipZigTest on non-Windows)
    #[test]
    #[ignore = "windows-only: backslash literal outside quotes (upstream SkipZigTest on Linux)"]
    fn splitter_windows_paths() {
        let mut s = CommaSplitter::init("light:C:\\Users\\foo\\theme,dark:C:\\Users\\bar\\theme");
        assert_eq!(s.next().unwrap(), Some("light:C:\\Users\\foo\\theme"));
        assert_eq!(s.next().unwrap(), Some("dark:C:\\Users\\bar\\theme"));
        assert_eq!(s.next().unwrap(), None);
    }

    // upstream test: "splitter: backslash literal outside quotes on windows"
    #[test]
    #[ignore = "windows-only: backslash literal outside quotes (upstream SkipZigTest on Linux)"]
    fn splitter_backslash_literal_outside_quotes_on_windows() {
        let mut s = CommaSplitter::init("\\n\\r\\t");
        assert_eq!(s.next().unwrap(), Some("\\n\\r\\t"));
        assert_eq!(s.next().unwrap(), None);
    }

    // upstream test: "splitter: backslash still escapes inside quotes on windows"
    #[test]
    #[ignore = "windows-only: backslash literal outside quotes (upstream SkipZigTest on Linux)"]
    fn splitter_backslash_still_escapes_inside_quotes_on_windows() {
        let mut s = CommaSplitter::init("\"hello\\nworld\"");
        assert_eq!(s.next().unwrap(), Some("\"hello\\nworld\""));
        assert_eq!(s.next().unwrap(), None);
    }
}
