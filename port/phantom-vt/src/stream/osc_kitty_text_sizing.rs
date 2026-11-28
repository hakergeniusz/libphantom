// SPDX-License-Identifier: MIT
// Upstream: src/terminal/osc/parsers/kitty_text_sizing.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Kitty text-sizing protocol (OSC 66, T-141 backfill). Scalar-first 1:1
//! translation of the numeric argument scan and safe-UTF-8 payload gate.

use super::osc_test_support::is_safe_utf8;

/// Upstream `max_payload_length`.
pub const MAX_PAYLOAD_LENGTH: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VAlign {
    Top,
    Bottom,
    Center,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HAlign {
    Left,
    Right,
    Center,
}

/// Mirrors upstream `kitty_text_sizing.OSC`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Osc {
    pub scale: u8,
    pub width: u8,
    pub numerator: u8,
    pub denominator: u8,
    pub valign: VAlign,
    pub halign: HAlign,
    pub text: String,
}

impl Default for Osc {
    fn default() -> Osc {
        Osc {
            scale: 1,
            width: 0,
            numerator: 0,
            denominator: 0,
            valign: VAlign::Top,
            halign: HAlign::Left,
            text: String::new(),
        }
    }
}

impl Osc {
    /// Mirrors upstream `OSC.update`: numeric keys only, strict ranges.
    fn update(&mut self, key: u8, value: &[u8]) -> Result<(), ()> {
        // Upstream uses lib.parseInt(u4, ...), which rejects digit separators.
        if value.is_empty() || !value.iter().all(u8::is_ascii_digit) {
            return Err(());
        }
        let v: u16 = std::str::from_utf8(value)
            .map_err(|_| ())?
            .parse()
            .map_err(|_| ())?;
        if v > 15 {
            return Err(());
        }
        match key {
            b's' => {
                if v == 0 || v > 7 {
                    return Err(());
                }
                self.scale = v as u8;
            }
            b'w' => {
                if v > 7 {
                    return Err(());
                }
                self.width = v as u8;
            }
            b'n' => self.numerator = v as u8,
            b'd' => self.denominator = v as u8,
            b'v' => {
                self.valign = match v {
                    0 => VAlign::Top,
                    1 => VAlign::Bottom,
                    2 => VAlign::Center,
                    _ => return Err(()),
                };
            }
            b'h' => {
                self.halign = match v {
                    0 => HAlign::Left,
                    1 => HAlign::Right,
                    2 => HAlign::Center,
                    _ => return Err(()),
                };
            }
            _ => return Err(()),
        }
        Ok(())
    }
}

/// Mirrors upstream `parse`: split at the first `;` into arguments and payload,
/// validate the payload and apply each `key=value` argument if valid.
pub fn parse(body: &[u8]) -> Option<Osc> {
    let payload_start = body.iter().position(|&c| c == b';')?;
    let payload = &body[payload_start + 1..];
    if payload.len() > MAX_PAYLOAD_LENGTH || !is_safe_utf8(payload) {
        return None;
    }
    let mut cmd = Osc {
        text: String::from_utf8_lossy(payload).into_owned(),
        ..Osc::default()
    };
    if payload_start > 0 {
        for kv in body[..payload_start].split(|&c| c == b':') {
            let mut it = kv.splitn(2, |&c| c == b'=');
            let k = match it.next() {
                Some(k) => k,
                None => continue,
            };
            if k.len() != 1 {
                continue;
            }
            let value = match it.next() {
                Some(v) => v,
                None => continue,
            };
            let _ = cmd.update(k[0], value);
        }
    }
    Some(cmd)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stream::osc_test_support::BodyParser;

    fn run(input: &str) -> Option<Osc> {
        let p = BodyParser::feed(input);
        parse(p.body()?)
    }

    // upstream test: "OSC 66: numeric fields reject digit separators"
    #[test]
    fn osc66_numeric_fields_reject_digit_separators() {
        assert_eq!(
            run("66;s=0_2;text").unwrap(),
            Osc { text: "text".into(), ..Osc::default() }
        );
    }

    // upstream test: "OSC 66: empty parameters"
    #[test]
    fn osc66_empty_parameters() {
        let cmd = run("66;;bobr").unwrap();
        assert_eq!(cmd.scale, 1);
        assert_eq!(cmd.text, "bobr");
    }

    // upstream test: "OSC 66: single parameter"
    #[test]
    fn osc66_single_parameter() {
        let cmd = run("66;s=2;kurwa").unwrap();
        assert_eq!(cmd.scale, 2);
        assert_eq!(cmd.text, "kurwa");
    }

    // upstream test: "OSC 66: multiple parameters"
    #[test]
    fn osc66_multiple_parameters() {
        let cmd = run("66;s=2:w=7:n=13:d=15:v=1:h=2;long").unwrap();
        assert_eq!(cmd.scale, 2);
        assert_eq!(cmd.width, 7);
        assert_eq!(cmd.numerator, 13);
        assert_eq!(cmd.denominator, 15);
        assert_eq!(cmd.valign, VAlign::Bottom);
        assert_eq!(cmd.halign, HAlign::Center);
        assert_eq!(cmd.text, "long");
    }

    // upstream test: "OSC 66: scale is zero"
    #[test]
    fn osc66_scale_is_zero() {
        let cmd = run("66;s=0;nope").unwrap();
        assert_eq!(cmd.scale, 1);
    }

    // upstream test: "OSC 66: invalid parameters"
    #[test]
    fn osc66_invalid_parameters() {
        let cmd = run("66;w=8:v=3:n=16;").unwrap();
        assert_eq!(cmd.width, 0);
        assert_eq!(cmd.valign, VAlign::Top);
        assert_eq!(cmd.numerator, 0);
    }

    // upstream test: "OSC 66: UTF-8"
    #[test]
    fn osc66_utf8() {
        let cmd = run("66;;👻魑魅魍魉ゴースッティ").unwrap();
        assert_eq!(cmd.text, "👻魑魅魍魉ゴースッティ");
    }

    // upstream test: "OSC 66: unsafe UTF-8"
    #[test]
    fn osc66_unsafe_utf8() {
        assert_eq!(run("66;;\n"), None);
    }

    // upstream test: "OSC 66: overlong UTF-8"
    #[test]
    fn osc66_overlong_utf8() {
        let mut input = String::from("66;;");
        for _ in 0..1025 {
            input.push_str("bobr");
        }
        assert_eq!(run(&input), None);
    }
}
