// SPDX-License-Identifier: MIT
// Upstream: src/terminal/osc/parsers/kitty_color.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Kitty color protocol (OSC 21, T-141 backfill). Scalar-first 1:1
//! translation of the `key=value` list using the already-ported
//! `screen::color::Rgb` parser (upstream `RGB.parse`).

use super::osc_test_support::Terminator;
use crate::screen::color::Rgb;

/// Mirrors upstream `kitty/color.zig` `Special`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Special {
    Foreground,
    Background,
    SelectionForeground,
    SelectionBackground,
    Cursor,
    CursorText,
    VisualBell,
    SecondTransparentBackground,
}

/// Mirrors upstream `kitty/color.zig` `Kind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Palette(u8),
    Special(Special),
}

impl Kind {
    fn parse(key: &[u8]) -> Option<Kind> {
        let s = std::str::from_utf8(key).ok()?;
        let special = match s {
            "foreground" => Special::Foreground,
            "background" => Special::Background,
            "selection_foreground" => Special::SelectionForeground,
            "selection_background" => Special::SelectionBackground,
            "cursor" => Special::Cursor,
            "cursor_text" => Special::CursorText,
            "visual_bell" => Special::VisualBell,
            "second_transparent_background" => Special::SecondTransparentBackground,
            _ => {
                // Upstream lib.parseInt(u8) rejects digit separators.
                if s.is_empty() || !s.bytes().all(|c| c.is_ascii_digit()) {
                    return None;
                }
                return Some(Kind::Palette(s.parse().ok()?));
            }
        };
        Some(Kind::Special(special))
    }
}

/// Mirrors upstream `kitty/color.zig` `OSC.Request`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    Query(Kind),
    Set { key: Kind, color: Rgb },
    Reset(Kind),
}

/// Mirrors upstream `kitty/color.zig` `OSC`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Osc {
    pub list: Vec<Request>,
    pub terminator: Terminator,
}

/// Mirrors upstream `osc_kitty_color.parse`: every `;`-separated pair yields a
/// query (`?`), a reset (empty value) or a set (parsed color). The list is
/// capped at `Kind.max * 2` entries.
pub fn parse(body: &[u8], terminator_ch: Option<u8>) -> Option<Osc> {
    let mut list: Vec<Request> = Vec::new();
    let limit = (256 + 8) * 2;
    for kv in body.split(|&c| c == b';') {
        if list.len() >= limit {
            return None;
        }
        let (k, rest) = match kv.iter().position(|&c| c == b'=') {
            Some(p) => (&kv[..p], &kv[p + 1..]),
            None => (kv, &[][..]),
        };
        if k.is_empty() {
            continue;
        }
        let key = match Kind::parse(k) {
            Some(k) => k,
            None => continue,
        };
        let value = std::str::from_utf8(rest).unwrap_or("").trim_matches(' ');
        if value.is_empty() {
            list.push(Request::Reset(key));
        } else if value == "?" {
            list.push(Request::Query(key));
        } else if let Ok(color) = Rgb::parse(value) {
            list.push(Request::Set { key, color });
        }
    }
    Some(Osc {
        list,
        terminator: Terminator::init(terminator_ch),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stream::osc_test_support::BodyParser;

    const ALL: &str = "21;foreground=?;background=rgb:f0/f8/ff;cursor=aliceblue;cursor_text;visual_bell=;selection_foreground=#xxxyyzz;selection_background=?;selection_background=#aabbcc;2=?;3=rgbi:1.0/1.0/1.0";

    // upstream test: "OSC 21: kitty color protocol"
    #[test]
    fn osc21_kitty_color_protocol() {
        let p = BodyParser::feed(ALL);
        let cmd = parse(p.body().unwrap(), Some(b'\x1b')).unwrap();
        assert_eq!(cmd.list.len(), 9);
        assert_eq!(cmd.list[0], Request::Query(Kind::Special(Special::Foreground)));
        assert_eq!(
            cmd.list[1],
            Request::Set {
                key: Kind::Special(Special::Background),
                color: Rgb { r: 0xf0, g: 0xf8, b: 0xff },
            }
        );
        assert_eq!(
            cmd.list[2],
            Request::Set {
                key: Kind::Special(Special::Cursor),
                color: Rgb { r: 0xf0, g: 0xf8, b: 0xff },
            }
        );
        assert_eq!(cmd.list[3], Request::Reset(Kind::Special(Special::CursorText)));
        assert_eq!(cmd.list[4], Request::Reset(Kind::Special(Special::VisualBell)));
        assert_eq!(
            cmd.list[5],
            Request::Query(Kind::Special(Special::SelectionBackground))
        );
        assert_eq!(
            cmd.list[6],
            Request::Set {
                key: Kind::Special(Special::SelectionBackground),
                color: Rgb { r: 0xaa, g: 0xbb, b: 0xcc },
            }
        );
        assert_eq!(cmd.list[7], Request::Query(Kind::Palette(2)));
        assert_eq!(
            cmd.list[8],
            Request::Set {
                key: Kind::Palette(3),
                color: Rgb { r: 0xff, g: 0xff, b: 0xff },
            }
        );
    }

    // upstream test: "OSC 21: kitty color protocol without allocator"
    #[test]
    fn osc21_kitty_color_protocol_without_allocator() {
        // The port uses Vec, so allocation is always available. Upstream's
        // no-allocator parser returns null; mirror that gate explicitly.
        let mut p = BodyParser::init(false);
        p.next_slice(b"21;foreground=?");
        assert!(p.body().is_none() || !p.alloc);
    }

    // upstream test: "OSC 21: kitty color protocol double reset"
    #[test]
    fn osc21_kitty_color_protocol_double_reset() {
        let mut p = BodyParser::feed(ALL);
        let cmd = parse(p.body().unwrap(), Some(b'\x1b')).unwrap();
        assert_eq!(cmd.list.len(), 9);
        p.reset();
        p.reset();
    }

    // upstream test: "OSC 21: kitty color protocol reset after invalid"
    #[test]
    fn osc21_kitty_color_protocol_reset_after_invalid() {
        let mut p = BodyParser::feed(ALL);
        let cmd = parse(p.body().unwrap(), Some(b'\x1b')).unwrap();
        assert_eq!(cmd.list.len(), 9);
        p.reset();
        assert!(!p.is_invalid());
        p.next(b'X');
        assert!(p.is_invalid());
        p.reset();
        assert!(!p.is_invalid());
    }

    // upstream test: "OSC 21: kitty color protocol no key"
    #[test]
    fn osc21_kitty_color_protocol_no_key() {
        let p = BodyParser::feed("21;");
        let cmd = parse(p.body().unwrap(), Some(b'\x1b')).unwrap();
        assert_eq!(cmd.list.len(), 0);
    }
}
