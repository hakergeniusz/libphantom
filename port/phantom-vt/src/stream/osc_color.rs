// SPDX-License-Identifier: MIT
// Upstream: src/terminal/osc/parsers/color.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! OSC color operations 4/5, 10-19, 104/105 and 110-119 (T-141 backfill).
//! Scalar-first 1:1 translation; color specs reuse the already-ported
//! `screen::color::Rgb::parse` (upstream `RGB.parse`).

use crate::screen::color::{Dynamic, Rgb, Special};

/// Mirrors upstream `osc/parsers/color.zig` `Operation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Osc4,
    Osc5,
    Osc10,
    Osc11,
    Osc12,
    Osc13,
    Osc14,
    Osc15,
    Osc16,
    Osc17,
    Osc18,
    Osc19,
    Osc104,
    Osc105,
    Osc110,
    Osc111,
    Osc112,
    Osc113,
    Osc114,
    Osc115,
    Osc116,
    Osc117,
    Osc118,
    Osc119,
}

impl Operation {
    fn from_prefix(prefix: &str) -> Option<Operation> {
        Some(match prefix {
            "4" => Operation::Osc4,
            "5" => Operation::Osc5,
            "10" => Operation::Osc10,
            "11" => Operation::Osc11,
            "12" => Operation::Osc12,
            "13" => Operation::Osc13,
            "14" => Operation::Osc14,
            "15" => Operation::Osc15,
            "16" => Operation::Osc16,
            "17" => Operation::Osc17,
            "18" => Operation::Osc18,
            "19" => Operation::Osc19,
            "104" => Operation::Osc104,
            "105" => Operation::Osc105,
            "110" => Operation::Osc110,
            "111" => Operation::Osc111,
            "112" => Operation::Osc112,
            "113" => Operation::Osc113,
            "114" => Operation::Osc114,
            "115" => Operation::Osc115,
            "116" => Operation::Osc116,
            "117" => Operation::Osc117,
            "118" => Operation::Osc118,
            "119" => Operation::Osc119,
            _ => return None,
        })
    }
}

/// Mirrors upstream `Target`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Palette(u8),
    Special(Special),
    Dynamic(Dynamic),
}

/// Mirrors upstream `Request`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
    Set { target: Target, color: Rgb },
    Query(Target),
    Reset(Target),
    ResetPalette,
    ResetSpecial,
}

/// Mirrors upstream `lib.parseInt(u9, ...)`: digits only, max 511.
fn parse_u9(s: &[u8]) -> Option<u16> {
    if s.is_empty() || !s.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let mut n: u32 = 0;
    for &c in s {
        n = n * 10 + u32::from(c - b'0');
        if n > 511 {
            return None;
        }
    }
    Some(n as u16)
}

fn ansi_target(op: Operation, color: u16) -> Option<Target> {
    match op {
        Operation::Osc5 => {
            if color > 4 {
                return None;
            }
            let special = [Special::Bold, Special::Underline, Special::Blink, Special::Reverse, Special::Italic][color as usize];
            Some(Target::Special(special))
        }
        Operation::Osc4 | Operation::Osc104 | Operation::Osc105 => {
            if color <= 255 {
                Some(Target::Palette(color as u8))
            } else {
                let idx = color.checked_sub(256)?;
                if idx > 4 {
                    return None;
                }
                let special = [Special::Bold, Special::Underline, Special::Blink, Special::Reverse, Special::Italic][idx as usize];
                Some(Target::Special(special))
            }
        }
        _ => None,
    }
}

/// Mirrors upstream `parseColor` and its four helpers.
pub fn parse_color(op: Operation, buf: &[u8]) -> Vec<Request> {
    let tokens: Vec<&[u8]> = buf
        .split(|&c| c == b';')
        .filter(|t| !t.is_empty())
        .collect();
    match op {
        Operation::Osc4 | Operation::Osc5 => parse_get_set_ansi(op, &tokens),
        Operation::Osc104 | Operation::Osc105 => parse_reset_ansi(op, &tokens),
        Operation::Osc10
        | Operation::Osc11
        | Operation::Osc12
        | Operation::Osc13
        | Operation::Osc14
        | Operation::Osc15
        | Operation::Osc16
        | Operation::Osc17
        | Operation::Osc18
        | Operation::Osc19 => parse_get_set_dynamic(dynamic_from_op(op), &tokens),
        Operation::Osc110
        | Operation::Osc111
        | Operation::Osc112
        | Operation::Osc113
        | Operation::Osc114
        | Operation::Osc115
        | Operation::Osc116
        | Operation::Osc117
        | Operation::Osc118
        | Operation::Osc119 => parse_reset_dynamic(dynamic_from_op_reset(op), &tokens),
    }
}

fn dynamic_from_op(op: Operation) -> Dynamic {
    match op {
        Operation::Osc10 => Dynamic::Foreground,
        Operation::Osc11 => Dynamic::Background,
        Operation::Osc12 => Dynamic::Cursor,
        Operation::Osc13 => Dynamic::PointerForeground,
        Operation::Osc14 => Dynamic::PointerBackground,
        Operation::Osc15 => Dynamic::TektronixForeground,
        Operation::Osc16 => Dynamic::TektronixBackground,
        Operation::Osc17 => Dynamic::HighlightBackground,
        Operation::Osc18 => Dynamic::TektronixCursor,
        Operation::Osc19 => Dynamic::HighlightForeground,
        _ => unreachable!(),
    }
}

fn dynamic_from_op_reset(op: Operation) -> Dynamic {
    match op {
        Operation::Osc110 => Dynamic::Foreground,
        Operation::Osc111 => Dynamic::Background,
        Operation::Osc112 => Dynamic::Cursor,
        Operation::Osc113 => Dynamic::PointerForeground,
        Operation::Osc114 => Dynamic::PointerBackground,
        Operation::Osc115 => Dynamic::TektronixForeground,
        Operation::Osc116 => Dynamic::TektronixBackground,
        Operation::Osc117 => Dynamic::HighlightBackground,
        Operation::Osc118 => Dynamic::TektronixCursor,
        Operation::Osc119 => Dynamic::HighlightForeground,
        _ => unreachable!(),
    }
}

fn parse_get_set_ansi(op: Operation, tokens: &[&[u8]]) -> Vec<Request> {
    let mut result = Vec::new();
    let mut i = 0;
    while i + 1 < tokens.len() {
        let color_str = tokens[i];
        let spec_str = tokens[i + 1];
        i += 2;
        let color = match parse_u9(color_str) {
            Some(c) => c,
            None => return result,
        };
        let target = match ansi_target(op, color) {
            Some(t) => t,
            None => return result,
        };
        if spec_str == b"?" {
            result.push(Request::Query(target));
            continue;
        }
        let spec = match std::str::from_utf8(spec_str) {
            Ok(s) => s,
            Err(_) => return result,
        };
        match Rgb::parse(spec) {
            Ok(color) => result.push(Request::Set { target, color }),
            Err(_) => return result,
        }
    }
    result
}

fn parse_reset_ansi(op: Operation, tokens: &[&[u8]]) -> Vec<Request> {
    let mut result = Vec::new();
    for color_str in tokens {
        let color = match parse_u9(color_str) {
            Some(c) => c,
            None => continue,
        };
        if let Some(target) = ansi_target(op, color) {
            result.push(Request::Reset(target));
        }
    }
    if result.is_empty() {
        result.push(if op == Operation::Osc104 {
            Request::ResetPalette
        } else {
            Request::ResetSpecial
        });
    }
    result
}

fn parse_get_set_dynamic(start: Dynamic, tokens: &[&[u8]]) -> Vec<Request> {
    let mut result = Vec::new();
    let mut color = Some(start);
    for spec in tokens {
        let target = match color {
            Some(c) => Target::Dynamic(c),
            None => return result,
        };
        if *spec == b"?" {
            result.push(Request::Query(target));
        } else {
            let s = match std::str::from_utf8(spec) {
                Ok(s) => s,
                Err(_) => return result,
            };
            match Rgb::parse(s) {
                Ok(rgb) => result.push(Request::Set { target, color: rgb }),
                Err(_) => return result,
            }
        }
        color = color.and_then(Dynamic::next);
    }
    result
}

fn parse_reset_dynamic(color: Dynamic, tokens: &[&[u8]]) -> Vec<Request> {
    if !tokens.is_empty() {
        return Vec::new();
    }
    vec![Request::Reset(Target::Dynamic(color))]
}

/// Mirrors upstream `parse`: an allocated command carrying the parsed list.
pub fn parse(prefix: &str, body: &[u8], alloc: bool) -> Option<(Operation, Vec<Request>)> {
    if !alloc {
        return None;
    }
    let op = Operation::from_prefix(prefix)?;
    Some((op, parse_color(op, body)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stream::osc_test_support::BodyParser;

    const SPECIALS: [Special; 5] = [
        Special::Bold,
        Special::Underline,
        Special::Blink,
        Special::Reverse,
        Special::Italic,
    ];

    // upstream test: "OSC color indexes reject digit separators"
    #[test]
    fn osc_color_indexes_reject_digit_separators() {
        for op in [Operation::Osc4, Operation::Osc5] {
            let list = parse_color(op, b"1;red;0_3;blue;2;green");
            assert_eq!(list.len(), 1);
        }
        for op in [Operation::Osc104, Operation::Osc105] {
            let list = parse_color(op, b"1;0_3;2");
            assert_eq!(list.len(), 2);
        }
    }

    // upstream test: "OSC 4: empty param"
    #[test]
    fn osc4_empty_param() {
        let mut p = BodyParser::init(false);
        p.next_slice(b"4;;");
        assert!(p.body().is_some());
        // Upstream's no-allocator parser returns null.
        assert!(parse("4", p.body().unwrap(), false).is_none());
    }

    // upstream test: "OSC 4:"
    #[test]
    fn osc4() {
        for idx in 0..=255u16 {
            let body = format!("{idx};red");
            let list = parse_color(Operation::Osc4, body.as_bytes());
            assert_eq!(list.len(), 1);
            assert_eq!(
                list[0],
                Request::Set {
                    target: Target::Palette(idx as u8),
                    color: Rgb { r: 255, g: 0, b: 0 },
                }
            );

            let body = format!("{idx};?");
            let list = parse_color(Operation::Osc4, body.as_bytes());
            assert_eq!(list.len(), 1);
            assert_eq!(list[0], Request::Query(Target::Palette(idx as u8)));

            let body = format!("{idx};red;");
            let list = parse_color(Operation::Osc4, body.as_bytes());
            assert_eq!(list.len(), 1);

            let body = format!("{idx};red ");
            let list = parse_color(Operation::Osc4, body.as_bytes());
            assert_eq!(list.len(), 1);
            assert_eq!(
                list[0],
                Request::Set {
                    target: Target::Palette(idx as u8),
                    color: Rgb { r: 255, g: 0, b: 0 },
                }
            );
        }
        for (i, special) in SPECIALS.iter().enumerate() {
            let body = format!("{};red", 256 + i);
            let list = parse_color(Operation::Osc4, body.as_bytes());
            assert_eq!(list.len(), 1);
            assert_eq!(
                list[0],
                Request::Set {
                    target: Target::Special(*special),
                    color: Rgb { r: 255, g: 0, b: 0 },
                }
            );
        }
    }

    // upstream test: "OSC 5:"
    #[test]
    fn osc5() {
        for (i, special) in SPECIALS.iter().enumerate() {
            let body = format!("{i};red");
            let list = parse_color(Operation::Osc5, body.as_bytes());
            assert_eq!(list.len(), 1);
            assert_eq!(
                list[0],
                Request::Set {
                    target: Target::Special(*special),
                    color: Rgb { r: 255, g: 0, b: 0 },
                }
            );
        }
    }

    // upstream test: "OSC 4: multiple requests"
    #[test]
    fn osc4_multiple_requests() {
        let list = parse_color(Operation::Osc4, b"0;red;1;blue");
        assert_eq!(list.len(), 2);
        assert_eq!(
            list[0],
            Request::Set { target: Target::Palette(0), color: Rgb { r: 255, g: 0, b: 0 } }
        );
        assert_eq!(
            list[1],
            Request::Set { target: Target::Palette(1), color: Rgb { r: 0, g: 0, b: 255 } }
        );

        let list = parse_color(Operation::Osc4, b"0;red;0;blue");
        assert_eq!(list.len(), 2);
        assert_eq!(
            list[0],
            Request::Set { target: Target::Palette(0), color: Rgb { r: 255, g: 0, b: 0 } }
        );
        assert_eq!(
            list[1],
            Request::Set { target: Target::Palette(0), color: Rgb { r: 0, g: 0, b: 255 } }
        );
    }

    // upstream test: "OSC 104:"
    #[test]
    fn osc104() {
        for idx in 0..=255u16 {
            let body = format!("{idx}");
            let list = parse_color(Operation::Osc104, body.as_bytes());
            assert_eq!(list.len(), 1);
            assert_eq!(list[0], Request::Reset(Target::Palette(idx as u8)));
        }
        for (i, special) in SPECIALS.iter().enumerate() {
            let body = format!("{}", 256 + i);
            let list = parse_color(Operation::Osc104, body.as_bytes());
            assert_eq!(list.len(), 1);
            assert_eq!(list[0], Request::Reset(Target::Special(*special)));
        }
    }

    // upstream test: "OSC 104: empty index"
    #[test]
    fn osc104_empty_index() {
        let list = parse_color(Operation::Osc104, b"0;;1");
        assert_eq!(list.len(), 2);
        assert_eq!(list[0], Request::Reset(Target::Palette(0)));
        assert_eq!(list[1], Request::Reset(Target::Palette(1)));
    }

    // upstream test: "OSC 104: invalid index"
    #[test]
    fn osc104_invalid_index() {
        let list = parse_color(Operation::Osc104, b"ffff;1");
        assert_eq!(list.len(), 1);
        assert_eq!(list[0], Request::Reset(Target::Palette(1)));
    }

    // upstream test: "OSC 104: reset all"
    #[test]
    fn osc104_reset_all() {
        let list = parse_color(Operation::Osc104, b"");
        assert_eq!(list.len(), 1);
        assert_eq!(list[0], Request::ResetPalette);
    }

    // upstream test: "OSC 105: reset all"
    #[test]
    fn osc105_reset_all() {
        let list = parse_color(Operation::Osc105, b"");
        assert_eq!(list.len(), 1);
        assert_eq!(list[0], Request::ResetSpecial);
    }

    // upstream test: "OSC 10: ... OSC 19: dynamic"
    #[test]
    fn osc10_to_osc19_dynamic() {
        let cases: [(Operation, Dynamic); 10] = [
            (Operation::Osc10, Dynamic::Foreground),
            (Operation::Osc11, Dynamic::Background),
            (Operation::Osc12, Dynamic::Cursor),
            (Operation::Osc13, Dynamic::PointerForeground),
            (Operation::Osc14, Dynamic::PointerBackground),
            (Operation::Osc15, Dynamic::TektronixForeground),
            (Operation::Osc16, Dynamic::TektronixBackground),
            (Operation::Osc17, Dynamic::HighlightBackground),
            (Operation::Osc18, Dynamic::TektronixCursor),
            (Operation::Osc19, Dynamic::HighlightForeground),
        ];
        for (op, color) in cases {
            let list = parse_color(op, b"red");
            assert_eq!(list.len(), 1);
            assert_eq!(
                list[0],
                Request::Set {
                    target: Target::Dynamic(color),
                    color: Rgb { r: 255, g: 0, b: 0 },
                }
            );
        }
    }

    // upstream test: "OSC 10: ... OSC 19: dynamic multiple"
    #[test]
    fn osc10_to_osc19_dynamic_multiple() {
        let list = parse_color(Operation::Osc11, b"red;blue");
        assert_eq!(list.len(), 2);
        assert_eq!(
            list[0],
            Request::Set {
                target: Target::Dynamic(Dynamic::Background),
                color: Rgb { r: 255, g: 0, b: 0 },
            }
        );
        assert_eq!(
            list[1],
            Request::Set {
                target: Target::Dynamic(Dynamic::Cursor),
                color: Rgb { r: 0, g: 0, b: 255 },
            }
        );
    }

    // upstream test: "OSC 110: ... OSC 119: reset dynamic"
    #[test]
    fn osc110_to_osc119_reset_dynamic() {
        let cases: [(Operation, Dynamic); 10] = [
            (Operation::Osc110, Dynamic::Foreground),
            (Operation::Osc111, Dynamic::Background),
            (Operation::Osc112, Dynamic::Cursor),
            (Operation::Osc113, Dynamic::PointerForeground),
            (Operation::Osc114, Dynamic::PointerBackground),
            (Operation::Osc115, Dynamic::TektronixForeground),
            (Operation::Osc116, Dynamic::TektronixBackground),
            (Operation::Osc117, Dynamic::HighlightBackground),
            (Operation::Osc118, Dynamic::TektronixCursor),
            (Operation::Osc119, Dynamic::HighlightForeground),
        ];
        for (op, color) in cases {
            let list = parse_color(op, b"");
            assert_eq!(list.len(), 1);
            assert_eq!(list[0], Request::Reset(Target::Dynamic(color)));

            let list = parse_color(op, b";");
            assert_eq!(list.len(), 1);
            assert_eq!(list[0], Request::Reset(Target::Dynamic(color)));

            let list = parse_color(op, b" ");
            assert_eq!(list.len(), 0);
        }
    }
}
