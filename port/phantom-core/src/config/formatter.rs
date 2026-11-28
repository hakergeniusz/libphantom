// SPDX-License-Identifier: MIT
// Copyright (c) 2024 Mitchell Hashimoto, Ghostty contributors (MIT)
// Upstream: src/config/formatter.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Entry formatting for config values (mirrors `src/config/formatter.zig`).

/// The entry formatter type for a given writer. Zig passes a writer pointer;
/// Rust uses a `String` as the accumulating writer buffer.
#[derive(Debug)]
pub struct EntryFormatter<'a> {
    pub name: &'a str,
    pub writer: &'a mut String,
}

impl<'a> EntryFormatter<'a> {
    pub fn new(name: &'a str, writer: &'a mut String) -> Self {
        Self { name, writer }
    }
}

/// Mirrors `formatEntry` for a primitive value.
pub trait FormatEntry {
    fn format_entry(&self, formatter: &mut EntryFormatter<'_>);
}

impl FormatEntry for bool {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        f.writer.push_str(&format!("{} = {}\n", f.name, self));
    }
}

macro_rules! impl_format_display {
    ($($t:ty),*) => {
        $(impl FormatEntry for $t {
            fn format_entry(&self, f: &mut EntryFormatter<'_>) {
                f.writer.push_str(&format!("{} = {}\n", f.name, self));
            }
        })*
    };
}

impl_format_display!(u8, u16, u32, u64, usize, i8, i16, i32, i64, isize);

impl FormatEntry for f64 {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        f.writer.push_str(&format!("{} = {}\n", f.name, self));
    }
}

impl FormatEntry for f32 {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        f.writer.push_str(&format!("{} = {}\n", f.name, self));
    }
}

impl FormatEntry for str {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        f.writer.push_str(&format!("{} = {}\n", f.name, self));
    }
}

impl FormatEntry for String {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        self.as_str().format_entry(f);
    }
}

impl FormatEntry for &str {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        (*self).format_entry(f);
    }
}

impl<T: FormatEntry> FormatEntry for Option<T> {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        match self {
            Some(inner) => inner.format_entry(f),
            None => f.writer.push_str(&format!("{} = \n", f.name)),
        }
    }
}

/// The "void" case: `a = \n`.
impl FormatEntry for () {
    fn format_entry(&self, f: &mut EntryFormatter<'_>) {
        f.writer.push_str(&format!("{} = \n", f.name));
    }
}

/// Format a single named value, mirroring `formatter.formatEntry(T, name, value, writer)`.
pub fn format_entry<T: FormatEntry>(name: &str, value: &T, writer: &mut String) {
    value.format_entry(&mut EntryFormatter::new(name, writer));
}

/// Format a packed struct (a set of boolean flags) as `name = flag,no-flag`.
pub fn format_packed(name: &str, flags: &[(&str, bool)], writer: &mut String) {
    writer.push_str(&format!("{} = ", name));
    for (i, (field, value)) in flags.iter().enumerate() {
        if i > 0 {
            writer.push(',');
        }
        if !*value {
            writer.push_str("no-");
        }
        writer.push_str(field);
    }
    writer.push('\n');
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "formatEntry bool"
    #[test]
    fn format_entry_bool() {
        let mut buf = String::new();
        format_entry("a", &true, &mut buf);
        assert_eq!(buf, "a = true\n");
        buf.clear();
        format_entry("a", &false, &mut buf);
        assert_eq!(buf, "a = false\n");
    }

    // upstream test: "formatEntry int"
    #[test]
    fn format_entry_int() {
        let mut buf = String::new();
        format_entry("a", &123u8, &mut buf);
        assert_eq!(buf, "a = 123\n");
    }

    // upstream test: "formatEntry float"
    #[test]
    fn format_entry_float() {
        let mut buf = String::new();
        format_entry("a", &0.7f64, &mut buf);
        assert_eq!(buf, "a = 0.7\n");
    }

    // upstream test: "formatEntry enum" (Rust enums format via their tag name)
    #[test]
    fn format_entry_enum() {
        #[derive(Debug)]
        #[allow(dead_code)]
        enum Enum {
            One,
            Two,
            Three,
        }
        impl FormatEntry for Enum {
            fn format_entry(&self, f: &mut EntryFormatter<'_>) {
                let tag = match self {
                    Enum::One => "one",
                    Enum::Two => "two",
                    Enum::Three => "three",
                };
                f.writer.push_str(&format!("{} = {}\n", f.name, tag));
            }
        }
        let mut buf = String::new();
        format_entry("a", &Enum::Two, &mut buf);
        assert_eq!(buf, "a = two\n");
    }

    // upstream test: "formatEntry void"
    #[test]
    fn format_entry_void() {
        let mut buf = String::new();
        format_entry("a", &(), &mut buf);
        assert_eq!(buf, "a = \n");
    }

    // upstream test: "formatEntry optional"
    #[test]
    fn format_entry_optional() {
        let mut buf = String::new();
        format_entry("a", &None::<bool>, &mut buf);
        assert_eq!(buf, "a = \n");
        buf.clear();
        format_entry("a", &Some(false), &mut buf);
        assert_eq!(buf, "a = false\n");
    }

    // upstream test: "formatEntry string"
    #[test]
    fn format_entry_string() {
        let mut buf = String::new();
        format_entry("a", &"hello", &mut buf);
        assert_eq!(buf, "a = hello\n");
    }

    // upstream test: "formatEntry packed struct"
    #[test]
    fn format_entry_packed_struct() {
        let mut buf = String::new();
        format_packed("a", &[("one", true), ("two", false)], &mut buf);
        assert_eq!(buf, "a = one,no-two\n");
    }
}
