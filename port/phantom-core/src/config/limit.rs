// SPDX-License-Identifier: MIT
// Copyright (c) 2024 Mitchell Hashimoto, Ghostty contributors (MIT)
// Upstream: src/config/limit.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Configurable integer limits with an `unlimited` sentinel
//! (mirrors `src/config/limit.zig`).

use super::formatter::{format_entry, EntryFormatter, FormatEntry};
use super::{ParseError, Result};
use std::str::FromStr;

/// A limit with a declared default value. `unlimited` is stored as `T::MAX`
/// so the value stays directly comparable without optional unwrapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limit<T> {
    pub value: T,
    pub default_value: T,
}

impl<T: Copy> Limit<T> {
    pub const fn new(default_value: T) -> Self {
        Self {
            value: default_value,
            default_value,
        }
    }

    pub const fn default_value(&self) -> T {
        self.default_value
    }
}

fn parse_radix<T: FromStr>(input: &str) -> Option<T> {
    let (radix, digits) = if let Some(rest) = input.strip_prefix("0x").or_else(|| input.strip_prefix("0X")) {
        (16, rest)
    } else if let Some(rest) = input.strip_prefix("0o").or_else(|| input.strip_prefix("0O")) {
        (8, rest)
    } else if let Some(rest) = input.strip_prefix("0b").or_else(|| input.strip_prefix("0B")) {
        (2, rest)
    } else {
        (10, input)
    };
    let digits = digits.replace('_', "");
    if digits.is_empty() {
        return None;
    }
    // FromStr handles decimal; for other radices convert via u128 when possible.
    if radix == 10 {
        return digits.parse::<T>().ok();
    }
    let v = u128::from_str_radix(&digits, radix).ok()?;
    // Round-trip through a decimal string so it works for all integer T.
    v.to_string().parse::<T>().ok()
}

impl<T> Limit<T>
where
    T: Copy + PartialEq + FromStr + bounded::Bounded + std::fmt::Display,
{
    /// Parses an integer limit or the special value "unlimited".
    pub fn parse_cli(input: Option<&str>) -> Result<Self> {
        let input = input.ok_or(ParseError::ValueRequired)?;
        if input == "unlimited" {
            return Ok(Self {
                value: T::MAX,
                default_value: T::MAX,
            });
        }
        let value = parse_radix::<T>(input).ok_or(ParseError::InvalidValue)?;
        Ok(Self {
            value,
            default_value: T::MAX,
        })
    }
}

/// Minimal stand-in for `num_traits::Bounded` (avoids a new dependency).
mod bounded {
    pub trait Bounded {
        const MAX: Self;
    }
    macro_rules! impl_bounded {
        ($($t:ty),*) => { $(impl Bounded for $t { const MAX: Self = <$t>::MAX; })* };
    }
    impl_bounded!(u8, u16, u32, u64, usize, i8, i16, i32, i64, isize);
}

impl<T> Limit<T>
where
    T: Copy + PartialEq + bounded::Bounded + std::fmt::Display,
{
    /// Formats `T::MAX` as "unlimited" and all other values as integers.
    pub fn format_entry(&self, formatter: &mut EntryFormatter<'_>) {
        if self.value == T::MAX {
            formatter
                .writer
                .push_str(&format!("{} = unlimited\n", formatter.name));
        } else {
            formatter
                .writer
                .push_str(&format!("{} = {}\n", formatter.name, self.value));
        }
    }

    /// Returns the configured value, or null for the unlimited sentinel.
    pub fn optional(self) -> Option<T> {
        if self.value == T::MAX {
            None
        } else {
            Some(self.value)
        }
    }
}

impl<T: FormatEntry + Copy + PartialEq + bounded::Bounded + std::fmt::Display> FormatEntry for Limit<T> {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        Limit::format_entry(self, f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "Limit default and parsing"
    #[test]
    fn limit_default_and_parsing() {
        let test_limit = Limit::new(42usize);
        assert_eq!(42usize, test_limit.value);
        assert_eq!(123usize, Limit::<usize>::parse_cli(Some("123")).unwrap().value);
        assert_eq!(usize::MAX, Limit::<usize>::parse_cli(Some("unlimited")).unwrap().value);
        assert!(matches!(
            Limit::<usize>::parse_cli(Some("invalid")),
            Err(ParseError::InvalidValue)
        ));
    }

    // upstream test: "Limit optional"
    #[test]
    fn limit_optional() {
        let test_limit = Limit::new(42u16);
        assert_eq!(Some(42u16), test_limit.optional());
        assert_eq!(None, Limit::<u16> { value: u16::MAX, default_value: 42 }.optional());
    }

    // upstream test: "Limit formatting"
    #[test]
    fn limit_formatting() {
        let mut buf = String::new();
        let limit = Limit::<usize> { value: 123, default_value: 42 };
        limit.format_entry(&mut EntryFormatter::new("limit", &mut buf));
        assert_eq!(buf, "limit = 123\n");

        buf.clear();
        let limit = Limit::<usize> { value: usize::MAX, default_value: 42 };
        limit.format_entry(&mut EntryFormatter::new("limit", &mut buf));
        assert_eq!(buf, "limit = unlimited\n");
    }
}
