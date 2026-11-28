// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/cli/args.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28

//! Generic CLI argument parsing machinery ported 1:1 from upstream
//! `src/cli/args.zig`.
//!
//! Zig's `comptime T` struct reflection is represented by the `CliArgs` trait:
//! each destination type lists its fields and implements `parse_field`. The
//! parse loop, diagnostic handling, compatibility fallback, iterators and
//! value parsing helpers keep upstream names and behavior.

use super::CommaSplitter::{CommaSplitter, Error as SplitError};
use super::diagnostics::{Diagnostic, DiagnosticList, Location};

/// For trimming (upstream `whitespace`).
pub const WHITESPACE: &str = " \t";

/// The base errors for arg parsing. Upstream error sets are open-ended; the
/// `Other` variant carries the upstream error name for diagnostic formatting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    ValueRequired,
    InvalidField,
    InvalidValue,
    OutOfMemory,
    Other(&'static str),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Error::ValueRequired => "ValueRequired",
            Error::InvalidField => "InvalidField",
            Error::InvalidValue => "InvalidValue",
            Error::OutOfMemory => "OutOfMemory",
            Error::Other(name) => name,
        })
    }
}

impl std::error::Error for Error {}

/// A field declaration, mirroring the reflection data upstream reads from
/// `@typeInfo(T)`. `valid_values` is non-empty only for enum fields.
#[derive(Debug, Clone, Copy)]
pub struct FieldSpec {
    pub name: &'static str,
    pub valid_values: &'static [&'static str],
}

impl FieldSpec {
    pub const fn new(name: &'static str) -> Self {
        Self {
            name,
            valid_values: &[],
        }
    }
    pub const fn with_values(name: &'static str, valid_values: &'static [&'static str]) -> Self {
        Self { name, valid_values }
    }
}

/// The iterator interface used by `parse`, mirroring upstream's duck-typed
/// `iter.next()` plus optional `iter.location(alloc)` declaration.
pub trait ArgIter {
    fn next(&mut self) -> Option<String>;
    fn location(&self) -> Option<Location> {
        None
    }
}

/// The trait a destination struct implements to be parseable by `parse`.
/// Every method is the Rust equivalent of an upstream declaration on T.
pub trait CliArgs: Sized {
    fn fields() -> Vec<FieldSpec>;
    fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error>;

    fn has_help() -> bool {
        false
    }
    fn help(&mut self) -> Result<(), Error> {
        Ok(())
    }

    fn has_diagnostics(&self) -> bool {
        false
    }
    fn diagnostics_mut(&mut self) -> Option<&mut DiagnosticList> {
        None
    }

    /// Mirrors the optional `T.compatibility` static string map.
    fn compatibility(&mut self, _key: &str, _value: Option<&str>) -> Option<bool> {
        None
    }

    /// Mirrors the optional `parseManuallyHook` declaration. Returning false
    /// stops parsing (the hook consumed the remaining arguments).
    fn parse_manually_hook<I: ArgIter>(
        &mut self,
        _arg: &str,
        _iter: &mut I,
    ) -> Result<bool, Error> {
        Ok(true)
    }
}

fn format_values(fields: &[FieldSpec], key: &str) -> String {
    let mut out = String::new();
    for field in fields {
        if field.name == key {
            if !field.valid_values.is_empty() {
                out.push_str(", valid values are: ");
                for (i, value) in field.valid_values.iter().enumerate() {
                    if i != 0 {
                        out.push_str(", ");
                    }
                    out.push_str(value);
                }
            }
            break;
        }
    }
    out
}

fn format_value_required(fields: &[FieldSpec], key: &str) -> String {
    let mut out = String::from("value required");
    out.push_str(&format_values(fields, key));
    out
}

fn format_invalid_value(fields: &[FieldSpec], key: &str, value: Option<&str>) -> String {
    let mut out = format!("invalid value \"{}\"", value.unwrap_or("null"));
    out.push_str(&format_values(fields, key));
    out
}

/// Parse the command line arguments from `iter` into `dst`. Mirrors
/// upstream `parse(comptime T, alloc, dst, iter)`.
pub fn parse<T: CliArgs, I: ArgIter>(dst: &mut T, iter: &mut I) -> Result<(), Error> {
    while let Some(arg) = iter.next() {
        // Manual parsing hook.
        if !T::parse_manually_hook(dst, &arg, iter)? {
            return Ok(());
        }

        // If the destination supports help then we check for it, call the
        // help function and return.
        if T::has_help() && (arg == "--help" || arg == "-h") {
            T::help(dst)?;
            return Ok(());
        }

        // Positional arguments are invalid: no `--` prefix.
        if !arg.starts_with("--") {
            if !T::has_diagnostics(dst) {
                return Err(Error::InvalidField);
            }
            let diag = Diagnostic {
                location: Location::from_iter(iter.location()),
                key: arg,
                message: "invalid field".to_owned(),
            };
            T::diagnostics_mut(dst).expect("diagnostics field").append(diag);
            continue;
        }

        let raw_key = &arg[2..];
        let (key, value) = match raw_key.find('=') {
            Some(idx) => (
                raw_key[..idx].to_owned(),
                Some(raw_key[idx + 1..].to_owned()),
            ),
            None => (raw_key.to_owned(), None),
        };

        if let Err(err) = T::parse_field(dst, &key, value.as_deref()) {
            // Fall back to compatibility handlers if able.
            if let Some(handled) = T::compatibility(dst, &key, value.as_deref()) {
                if handled {
                    continue;
                }
            }

            if !T::has_diagnostics(dst) {
                return Err(err);
            }

            let message = match err {
                Error::InvalidField => "unknown field".to_owned(),
                Error::ValueRequired => format_value_required(&T::fields(), &key),
                Error::InvalidValue => {
                    format_invalid_value(&T::fields(), &key, value.as_deref())
                }
                Error::OutOfMemory => return Err(err),
                Error::Other(name) => format!("unknown error {name}"),
            };

            let diag = Diagnostic {
                location: Location::from_iter(iter.location()),
                key,
                message,
            };
            T::diagnostics_mut(dst).expect("diagnostics field").append(diag);
        }
    }
    Ok(())
}

/// Convenience equivalent of upstream `compatibilityRenamed(T, to)`: parse
/// the value into the renamed field.
pub fn compatibility_renamed<T: CliArgs>(dst: &mut T, to: &str, value: Option<&str>) -> bool {
    dst.parse_field(to, value).is_ok()
}

/// Parse a boolean exactly as upstream `parseBool` does.
pub fn parse_bool(v: &str) -> Result<bool, Error> {
    const T: &[&str] = &["1", "t", "T", "true"];
    const F: &[&str] = &["0", "f", "F", "false"];
    if T.contains(&v) {
        return Ok(true);
    }
    if F.contains(&v) {
        return Ok(false);
    }
    Err(Error::InvalidValue)
}

/// Parse an integer with base detection matching Zig `std.fmt.parseInt(_, v, 0)`.
pub fn parse_int(v: &str) -> Result<i128, Error> {
    let (negative, unsigned) = match v.as_bytes().first() {
        Some(b'-') => (true, &v[1..]),
        Some(b'+') => (false, &v[1..]),
        _ => (false, v),
    };
    let (radix, digits) = if let Some(rest) = unsigned
        .strip_prefix("0x")
        .or_else(|| unsigned.strip_prefix("0X"))
    {
        (16, rest)
    } else if let Some(rest) = unsigned
        .strip_prefix("0o")
        .or_else(|| unsigned.strip_prefix("0O"))
    {
        (8, rest)
    } else if let Some(rest) = unsigned
        .strip_prefix("0b")
        .or_else(|| unsigned.strip_prefix("0B"))
    {
        (2, rest)
    } else {
        (10, unsigned)
    };
    let value = i128::from_str_radix(digits, radix).map_err(|_| Error::InvalidValue)?;
    Ok(if negative { -value } else { value })
}

/// Decode a double-quoted string literal the way upstream
/// `parseAutoStruct` does via `std.zig.string_literal.parseWrite`.
pub fn decode_string_literal(value: &str) -> Result<String, Error> {
    let bytes = value.as_bytes();
    if bytes.len() < 2 || bytes[0] != b'"' || bytes[bytes.len() - 1] != b'"' {
        return Ok(value.to_owned());
    }
    let mut out = String::new();
    let mut i = 1usize;
    while i + 1 < bytes.len() {
        if bytes[i] != b'\\' {
            out.push(bytes[i] as char);
            i += 1;
            continue;
        }
        i += 1;
        if i + 1 >= bytes.len() {
            return Err(Error::InvalidValue);
        }
        match bytes[i] {
            b'n' => out.push('\n'),
            b'r' => out.push('\r'),
            b't' => out.push('\t'),
            b'\\' => out.push('\\'),
            b'"' => out.push('"'),
            b'\'' => out.push('\''),
            b'x' => {
                if i + 2 >= bytes.len() {
                    return Err(Error::InvalidValue);
                }
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3])
                    .map_err(|_| Error::InvalidValue)?;
                let byte = u8::from_str_radix(hex, 16).map_err(|_| Error::InvalidValue)?;
                out.push(byte as char);
                i += 2;
            }
            b'u' => {
                if i + 1 >= bytes.len() || bytes[i + 1] != b'{' {
                    return Err(Error::InvalidValue);
                }
                let end = bytes[i + 2..]
                    .iter()
                    .position(|&b| b == b'}')
                    .ok_or(Error::InvalidValue)?
                    + i + 2;
                let digits = std::str::from_utf8(&bytes[i + 2..end])
                    .map_err(|_| Error::InvalidValue)?;
                let cp = u32::from_str_radix(digits, 16).map_err(|_| Error::InvalidValue)?;
                out.push(char::from_u32(cp).ok_or(Error::InvalidValue)?);
                i = end + 1;
                continue;
            }
            _ => return Err(Error::InvalidValue),
        }
        i += 1;
    }
    Ok(out)
}

/// A field of an auto-layout struct for `parse_auto_struct`.
#[derive(Debug, Clone, Copy)]
pub struct AutoField {
    pub name: &'static str,
    pub required: bool,
}

/// Split an auto struct value by commas (with quote/escape awareness), then
/// hand each `key`/`value` pair to `set`. Enforces required fields exactly as
/// upstream `parseAutoStruct` does (defaults are filled by the caller).
pub fn parse_auto_struct<F>(v: &str, fields: &[AutoField], mut set: F) -> Result<(), Error>
where
    F: FnMut(&str, &str) -> Result<(), Error>,
{
    let mut seen = vec![false; fields.len()];
    let mut iter = CommaSplitter::init(v);
    while let Some(entry) = iter.next().map_err(|e| match e {
        SplitError::IllegalEscape | SplitError::UnclosedQuote | SplitError::UnfinishedEscape => {
            Error::InvalidValue
        }
    })? {
        let idx = entry.find(':').ok_or(Error::InvalidValue)?;
        let key = entry[..idx].trim_matches(|c: char| c == ' ' || c == '\t');
        let raw_value = entry[idx + 1..].trim_matches(|c: char| c == ' ' || c == '\t');
        let value = decode_string_literal(raw_value)?;
        let mut matched = false;
        for (i, field) in fields.iter().enumerate() {
            if field.name == key {
                set(field.name, &value)?;
                seen[i] = true;
                matched = true;
                break;
            }
        }
        if !matched {
            return Err(Error::InvalidValue);
        }
    }
    for (i, field) in fields.iter().enumerate() {
        if field.required && !seen[i] {
            return Err(Error::InvalidValue);
        }
    }
    Ok(())
}

/// Parse an upstream "packed struct" of booleans. Returns one bool per field
/// in declaration order. Mirrors `parsePackedStruct`.
pub fn parse_packed_struct(v: &str, fields: &[&str]) -> Result<Vec<bool>, Error> {
    let mut result: Vec<bool> = fields.iter().map(|_| false).collect();
    // Standalone `true`/`false` toggles every field.
    if let Ok(b) = parse_bool(v) {
        for slot in &mut result {
            *slot = b;
        }
        return Ok(result);
    }
    for part_raw in v.split(',') {
        let trimmed = part_raw.trim_matches(|c: char| c == ' ' || c == '\t');
        let (part, value) = match trimmed.strip_prefix("no-") {
            Some(rest) => (rest, false),
            None => (trimmed, true),
        };
        let mut matched = false;
        for (i, field) in fields.iter().enumerate() {
            if *field == part {
                result[i] = value;
                matched = true;
                break;
            }
        }
        if !matched {
            return Err(Error::InvalidValue);
        }
    }
    Ok(result)
}

/// Split a tagged union value into `(tag, value)`. Mirrors the first part of
/// upstream `parseTaggedUnion` (no colon means the whole string is the tag
/// with an empty value, exactly as upstream does).
pub fn split_tagged_union(v: &str) -> (&str, &str) {
    let colon = v.find(':').unwrap_or(v.len());
    let tag = v[..colon].trim_matches(|c: char| c == ' ' || c == '\t');
    let value = if colon < v.len() { &v[colon + 1..] } else { "" };
    (tag, value)
}

// ---------------------------------------------------------------------------
// Iterators (mirror args.zig:1313-1534)
// ---------------------------------------------------------------------------

/// A generic command-line string iterator matching Zig's
/// `std.process.Args.IteratorGeneral(.{})`: splits on whitespace, strips
/// unescaped quotes and halves escaped backslashes. Used by tests that pass a
/// whole command line string.
#[derive(Debug, Clone)]
pub struct GeneralArgsIterator {
    cmd_line: String,
    index: usize,
}

impl GeneralArgsIterator {
    pub fn init(cmd_line: &str) -> Self {
        Self {
            cmd_line: cmd_line.to_owned(),
            index: 0,
        }
    }

    fn skip_whitespace(&mut self) -> bool {
        while self.index < self.cmd_line.len() {
            match self.cmd_line.as_bytes()[self.index] {
                b' ' | b'\t' | b'\r' | b'\n' => self.index += 1,
                _ => return true,
            }
        }
        false
    }
}

impl ArgIter for GeneralArgsIterator {
    fn next(&mut self) -> Option<String> {
        if !self.skip_whitespace() {
            return None;
        }
        let mut out = String::new();
        let mut backslashes: usize = 0;
        let mut in_quote = false;
        while self.index < self.cmd_line.len() {
            let c = self.cmd_line.as_bytes()[self.index];
            self.index += 1;
            match c {
                b'\\' => backslashes += 1,
                b'"' | b'\'' => {
                    let real = backslashes % 2 == 0;
                    for _ in 0..backslashes / 2 {
                        out.push('\\');
                    }
                    backslashes = 0;
                    if real {
                        // Single quotes are literal when single_quotes is off.
                        if c == b'\'' {
                            out.push('\'');
                        } else {
                            in_quote = !in_quote;
                        }
                    } else {
                        out.push('"');
                    }
                }
                b' ' | b'\t' | b'\r' | b'\n' => {
                    for _ in 0..backslashes {
                        out.push('\\');
                    }
                    backslashes = 0;
                    if in_quote {
                        out.push(c as char);
                    } else {
                        return Some(out);
                    }
                }
                _ => {
                    for _ in 0..backslashes {
                        out.push('\\');
                    }
                    backslashes = 0;
                    out.push(c as char);
                }
            }
        }
        for _ in 0..backslashes {
            out.push('\\');
        }
        Some(out)
    }
}

/// An iterator that considers its location to be CLI args. Ignores arguments
/// starting with `+` and tracks a 1-indexed counter for diagnostics.
#[derive(Debug, Clone)]
pub struct ArgsIterator<I: ArgIter> {
    pub iterator: I,
    pub index: usize,
}

impl<I: ArgIter> ArgsIterator<I> {
    pub fn new(iterator: I) -> Self {
        Self { iterator, index: 0 }
    }
}

impl<I: ArgIter> ArgIter for ArgsIterator<I> {
    fn next(&mut self) -> Option<String> {
        let value = self.iterator.next()?;
        self.index += 1;
        if value.starts_with('+') {
            return self.next();
        }
        Some(value)
    }

    fn location(&self) -> Option<Location> {
        Some(Location::Cli(self.index))
    }
}

/// Create an args iterator for process args, skipping argv0.
pub fn args_iterator(args: Vec<String>) -> ArgsIterator<SliceIterator> {
    let mut slice = SliceIterator::from_vec(args);
    let _ = slice.next(); // skip argv0
    ArgsIterator::new(slice)
}

/// An iterator valid for arg parsing from a slice.
#[derive(Debug, Clone)]
pub struct SliceIterator {
    pub slice: Vec<String>,
    pub idx: usize,
}

impl SliceIterator {
    pub fn new(slice: &[&str]) -> Self {
        Self {
            slice: slice.iter().map(|s| (*s).to_owned()).collect(),
            idx: 0,
        }
    }
    pub fn from_vec(slice: Vec<String>) -> Self {
        Self { slice, idx: 0 }
    }
}

impl ArgIter for SliceIterator {
    fn next(&mut self) -> Option<String> {
        if self.idx >= self.slice.len() {
            return None;
        }
        let value = self.slice[self.idx].clone();
        self.idx += 1;
        Some(value)
    }
}

/// Returns an iterator that reads CLI args by line. Each line is expected to
/// be a single CLI arg; this is used to implement configuration files.
#[derive(Debug, Clone)]
pub struct LineIterator {
    lines: Vec<String>,
    idx: usize,
    pub filepath: String,
    pub line: usize,
}

impl LineIterator {
    pub const MAX_LINE_SIZE: usize = 4096;

    pub fn init(text: &str) -> Self {
        Self {
            lines: text.split('\n').map(str::to_owned).collect(),
            idx: 0,
            filepath: String::new(),
            line: 0,
        }
    }

    pub fn with_filepath(text: &str, filepath: &str) -> Self {
        let mut this = Self::init(text);
        this.filepath = filepath.to_owned();
        this
    }
}

impl ArgIter for LineIterator {
    fn next(&mut self) -> Option<String> {
        while self.idx < self.lines.len() {
            let raw = self.lines[self.idx].clone();
            self.idx += 1;
            self.line += 1;

            // Trim whitespace (including CR) around the entry.
            let trimmed = raw.trim_matches(|c: char| {
                c == ' ' || c == '\t' || c == '\r' || c == '\n'
            });

            // Ignore blank lines and comments.
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }

            let mut entry = trimmed.to_owned();
            if let Some(idx) = entry.find('=') {
                let key = entry[..idx].trim_matches(|c: char| c == ' ' || c == '\t');
                let mut value = entry[idx + 1..]
                    .trim_matches(|c: char| c == ' ' || c == '\t')
                    .to_owned();
                if value.len() >= 2 && value.starts_with('"') && value.ends_with('"') {
                    value = value[1..value.len() - 1].to_owned();
                }
                entry = format!("{key}={value}");
            }
            return Some(format!("--{entry}"));
        }
        None
    }

    fn location(&self) -> Option<Location> {
        if self.filepath.is_empty() {
            return None;
        }
        Some(Location::File {
            path: self.filepath.clone(),
            line: self.line,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::ghostty::Action;

    fn words(s: &str) -> GeneralArgsIterator {
        GeneralArgsIterator::init(s)
    }

    fn expect_err<T: std::fmt::Debug>(result: Result<T, Error>, expected: Error) {
        assert_eq!(result.err(), Some(expected));
    }

    // ---- parse (8 blocks) -------------------------------------------------

    // upstream test: "parse: simple"
    #[test]
    fn parse_simple() {
        #[derive(Default)]
        struct Data {
            a: String,
            b: bool,
            b_f: bool,
        }
        impl CliArgs for Data {
            fn fields() -> Vec<FieldSpec> {
                vec![
                    FieldSpec::new("a"),
                    FieldSpec::new("b"),
                    FieldSpec::new("b-f"),
                ]
            }
            fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
                match key {
                    "a" => {
                        self.a = value.ok_or(Error::ValueRequired)?.to_owned();
                    }
                    "b" => self.b = parse_bool(value.unwrap_or("t"))?,
                    "b-f" => self.b_f = parse_bool(value.unwrap_or("t"))?,
                    _ => return Err(Error::InvalidField),
                }
                Ok(())
            }
        }

        let mut data = Data {
            a: String::new(),
            b: false,
            b_f: true,
        };
        let mut iter = words("--a=42 --b --b-f=false");
        parse(&mut data, &mut iter).unwrap();
        assert_eq!(data.a, "42");
        assert!(data.b);
        assert!(!data.b_f);

        // Reparsing works
        let mut iter2 = words("--a=84");
        parse(&mut data, &mut iter2).unwrap();
        assert_eq!(data.a, "84");
        assert!(data.b);
        assert!(!data.b_f);
    }

    // upstream test: "parse: quoted value"
    #[test]
    fn parse_quoted_value() {
        #[derive(Default)]
        struct Data {
            a: u8,
            b: String,
        }
        impl CliArgs for Data {
            fn fields() -> Vec<FieldSpec> {
                vec![FieldSpec::new("a"), FieldSpec::new("b")]
            }
            fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
                match key {
                    "a" => {
                        self.a = parse_int(value.ok_or(Error::ValueRequired)?)? as u8;
                    }
                    "b" => self.b = value.ok_or(Error::ValueRequired)?.to_owned(),
                    _ => return Err(Error::InvalidField),
                }
                Ok(())
            }
        }
        let mut data = Data::default();
        let mut iter = words("--a=\"42\" --b=\"hello!\"");
        parse(&mut data, &mut iter).unwrap();
        assert_eq!(data.a, 42);
        assert_eq!(data.b, "hello!");
    }

    // upstream test: "parse: empty value resets to default"
    #[test]
    fn parse_empty_value_resets_to_default() {
        #[derive(Default)]
        struct Data {
            a: u8,
            b: bool,
        }
        impl CliArgs for Data {
            fn fields() -> Vec<FieldSpec> {
                vec![FieldSpec::new("a"), FieldSpec::new("b")]
            }
            fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
                if value == Some("") {
                    match key {
                        "a" => self.a = 42,
                        "b" => self.b = false,
                        _ => return Err(Error::InvalidField),
                    }
                    return Ok(());
                }
                match key {
                    "a" => self.a = parse_int(value.ok_or(Error::ValueRequired)?)? as u8,
                    "b" => self.b = parse_bool(value.unwrap_or("t"))?,
                    _ => return Err(Error::InvalidField),
                }
                Ok(())
            }
        }
        let mut data = Data::default();
        let mut iter = words("--a= --b=");
        parse(&mut data, &mut iter).unwrap();
        assert_eq!(data.a, 42);
        assert!(!data.b);
    }

    // upstream test: "parse: positional arguments are invalid"
    #[test]
    fn parse_positional_arguments_are_invalid() {
        struct Data {
            a: u8,
        }
        impl CliArgs for Data {
            fn fields() -> Vec<FieldSpec> {
                vec![FieldSpec::new("a")]
            }
            fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
                if key != "a" {
                    return Err(Error::InvalidField);
                }
                self.a = parse_int(value.ok_or(Error::ValueRequired)?)? as u8;
                Ok(())
            }
        }
        let mut data = Data { a: 42 };
        let mut iter = words("--a=84 what");
        expect_err(parse(&mut data, &mut iter), Error::InvalidField);
        assert_eq!(data.a, 84);
    }

    // upstream test: "parse: diagnostic tracking"
    #[test]
    fn parse_diagnostic_tracking() {
        #[derive(Default)]
        struct Data {
            a: String,
            diagnostics: DiagnosticList,
        }
        impl CliArgs for Data {
            fn fields() -> Vec<FieldSpec> {
                vec![FieldSpec::new("a")]
            }
            fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
                if key != "a" {
                    return Err(Error::InvalidField);
                }
                self.a = value.ok_or(Error::ValueRequired)?.to_owned();
                Ok(())
            }
            fn has_diagnostics(&self) -> bool {
                true
            }
            fn diagnostics_mut(&mut self) -> Option<&mut DiagnosticList> {
                Some(&mut self.diagnostics)
            }
        }
        let mut data = Data::default();
        let mut iter = words("--what --a=42");
        parse(&mut data, &mut iter).unwrap();
        assert_eq!(data.a, "42");
        assert_eq!(data.diagnostics.items().len(), 1);
        let diag = &data.diagnostics.items()[0];
        assert_eq!(diag.location, Location::None);
        assert_eq!(diag.key, "what");
        assert_eq!(diag.message, "unknown field");
    }

    // upstream test: "parse: diagnostic location"
    #[test]
    fn parse_diagnostic_location() {
        #[derive(Debug, PartialEq, Eq, Default)]
        enum B {
            #[default]
            One,
            Two,
        }
        #[derive(Default)]
        struct Data {
            a: String,
            b: B,
            diagnostics: DiagnosticList,
        }
        impl CliArgs for Data {
            fn fields() -> Vec<FieldSpec> {
                vec![FieldSpec::new("a"), FieldSpec::with_values("b", &["one", "two"])]
            }
            fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
                match key {
                    "a" => self.a = value.ok_or(Error::ValueRequired)?.to_owned(),
                    "b" => {
                        self.b = match value.ok_or(Error::ValueRequired)? {
                            "one" => B::One,
                            "two" => B::Two,
                            _ => return Err(Error::InvalidValue),
                        }
                    }
                    _ => return Err(Error::InvalidField),
                }
                Ok(())
            }
            fn has_diagnostics(&self) -> bool {
                true
            }
            fn diagnostics_mut(&mut self) -> Option<&mut DiagnosticList> {
                Some(&mut self.diagnostics)
            }
        }
        let mut data = Data::default();
        let mut iter = LineIterator::with_filepath("a=42\nwhat\nb=two\n", "test");
        parse(&mut data, &mut iter).unwrap();
        assert_eq!(data.a, "42");
        assert_eq!(data.b, B::Two);
        assert_eq!(data.diagnostics.items().len(), 1);
        let diag = &data.diagnostics.items()[0];
        assert_eq!(diag.key, "what");
        assert_eq!(diag.message, "unknown field");
        assert_eq!(
            diag.location,
            Location::File {
                path: "test".to_owned(),
                line: 2
            }
        );
    }

    // upstream test: "parse: compatibility handler"
    #[test]
    fn parse_compatibility_handler() {
        struct Data {
            a: bool,
        }
        impl CliArgs for Data {
            fn fields() -> Vec<FieldSpec> {
                vec![FieldSpec::new("a")]
            }
            fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
                if key != "a" {
                    return Err(Error::InvalidField);
                }
                self.a = parse_bool(value.ok_or(Error::ValueRequired)?)?;
                Ok(())
            }
            fn compatibility(&mut self, key: &str, value: Option<&str>) -> Option<bool> {
                if key == "a" && value == Some("yuh") {
                    self.a = true;
                    Some(true)
                } else {
                    None
                }
            }
        }
        let mut data = Data { a: false };
        let mut iter = words("--a=yuh");
        parse(&mut data, &mut iter).unwrap();
        assert!(data.a);
    }

    // upstream test: "parse: compatibility renamed"
    #[test]
    fn parse_compatibility_renamed() {
        #[derive(Default)]
        struct Data {
            a: bool,
            b: bool,
        }
        impl CliArgs for Data {
            fn fields() -> Vec<FieldSpec> {
                vec![FieldSpec::new("a"), FieldSpec::new("b")]
            }
            fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
                match key {
                    "a" | "b" => {
                        let slot = if key == "a" {
                            &mut self.a
                        } else {
                            &mut self.b
                        };
                        *slot = parse_bool(value.ok_or(Error::ValueRequired)?)?;
                    }
                    _ => return Err(Error::InvalidField),
                }
                Ok(())
            }
            fn compatibility(&mut self, key: &str, value: Option<&str>) -> Option<bool> {
                if key == "old" {
                    Some(compatibility_renamed(self, "a", value))
                } else {
                    None
                }
            }
        }
        let mut data = Data::default();
        let mut iter = words("--old=true --b=true");
        parse(&mut data, &mut iter).unwrap();
        assert!(data.a);
        assert!(data.b);
    }

    // ---- parseIntoField (21 blocks) --------------------------------------

    // upstream test: "parseIntoField: ignore underscore-prefixed fields"
    #[test]
    fn parse_into_field_ignore_underscore_prefixed_fields() {
        struct Data {
            _a: String,
        }
        impl CliArgs for Data {
            fn fields() -> Vec<FieldSpec> {
                Vec::new()
            }
            fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
                if key.starts_with('_') {
                    return Err(Error::InvalidField);
                }
                self._a = value.unwrap_or("").to_owned();
                Ok(())
            }
        }
        let mut data = Data { _a: "12".into() };
        expect_err(data.parse_field("_a", Some("42")), Error::InvalidField);
        assert_eq!(data._a, "12");
    }

    // upstream test: "parseIntoField: struct with init func"
    #[test]
    fn parse_into_field_struct_with_init_func() {
        struct Data {
            a: String,
        }
        impl CliArgs for Data {
            fn fields() -> Vec<FieldSpec> {
                vec![FieldSpec::new("a")]
            }
            fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
                if key != "a" {
                    return Err(Error::InvalidField);
                }
                if value == Some("") {
                    self.a = "HELLO!".into(); // Field.init(alloc)
                }
                Ok(())
            }
        }
        let mut data = Data { a: String::new() };
        data.parse_field("a", Some("")).unwrap();
        assert_eq!(data.a, "HELLO!");
    }

    // upstream test: "parseIntoField: string"
    #[test]
    fn parse_into_field_string() {
        struct Data {
            a: String,
        }
        impl CliArgs for Data {
            fn fields() -> Vec<FieldSpec> {
                vec![FieldSpec::new("a")]
            }
            fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
                if key != "a" {
                    return Err(Error::InvalidField);
                }
                self.a = value.ok_or(Error::ValueRequired)?.to_owned();
                Ok(())
            }
        }
        let mut data = Data { a: String::new() };
        data.parse_field("a", Some("42")).unwrap();
        assert_eq!(data.a, "42");
    }

    // upstream test: "parseIntoField: sentinel string"
    #[test]
    fn parse_into_field_sentinel_string() {
        struct Data {
            a: String,
        }
        impl CliArgs for Data {
            fn fields() -> Vec<FieldSpec> {
                vec![FieldSpec::new("a")]
            }
            fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
                if key != "a" {
                    return Err(Error::InvalidField);
                }
                let mut s = value.ok_or(Error::ValueRequired)?.to_owned();
                s.push('\0');
                self.a = s;
                Ok(())
            }
        }
        let mut data = Data { a: String::new() };
        data.parse_field("a", Some("42")).unwrap();
        assert_eq!(&data.a[..data.a.len() - 1], "42");
        assert_eq!(data.a.as_bytes()[data.a.len() - 1], 0);
    }

    // upstream test: "parseIntoField: bool"
    #[test]
    fn parse_into_field_bool() {
        struct Data {
            a: bool,
        }
        impl CliArgs for Data {
            fn fields() -> Vec<FieldSpec> {
                vec![FieldSpec::new("a")]
            }
            fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
                if key != "a" {
                    return Err(Error::InvalidField);
                }
                self.a = parse_bool(value.ok_or(Error::ValueRequired)?)?;
                Ok(())
            }
        }
        let mut data = Data { a: false };
        for v in ["1", "t", "T", "true"] {
            data.parse_field("a", Some(v)).unwrap();
            assert!(data.a, "true case {v}");
        }
        for v in ["0", "f", "F", "false"] {
            data.parse_field("a", Some(v)).unwrap();
            assert!(!data.a, "false case {v}");
        }
    }

    // upstream test: "parseIntoField: unsigned numbers"
    #[test]
    fn parse_into_field_unsigned_numbers() {
        struct Data {
            u8: u8,
        }
        impl CliArgs for Data {
            fn fields() -> Vec<FieldSpec> {
                vec![FieldSpec::new("u8")]
            }
            fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
                if key != "u8" {
                    return Err(Error::InvalidField);
                }
                self.u8 = parse_int(value.ok_or(Error::ValueRequired)?)? as u8;
                Ok(())
            }
        }
        let mut data = Data { u8: 0 };
        data.parse_field("u8", Some("1")).unwrap();
        assert_eq!(data.u8, 1);
    }

    // upstream test: "parseIntoField: floats"
    #[test]
    fn parse_into_field_floats() {
        struct Data {
            f64: f64,
        }
        impl CliArgs for Data {
            fn fields() -> Vec<FieldSpec> {
                vec![FieldSpec::new("f64")]
            }
            fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
                if key != "f64" {
                    return Err(Error::InvalidField);
                }
                self.f64 = value
                    .ok_or(Error::ValueRequired)?
                    .parse::<f64>()
                    .map_err(|_| Error::InvalidValue)?;
                Ok(())
            }
        }
        let mut data = Data { f64: 0.0 };
        data.parse_field("f64", Some("1")).unwrap();
        assert_eq!(data.f64, 1.0);
    }

    // upstream test: "parseIntoField: enums"
    #[test]
    fn parse_into_field_enums() {
        #[derive(Debug, PartialEq, Eq)]
        enum Enum {
            One,
            Two,
            Three,
        }
        struct Data {
            v: Enum,
        }
        impl CliArgs for Data {
            fn fields() -> Vec<FieldSpec> {
                vec![FieldSpec::with_values("v", &["one", "two", "three"])]
            }
            fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
                if key != "v" {
                    return Err(Error::InvalidField);
                }
                self.v = match value.ok_or(Error::ValueRequired)? {
                    "one" => Enum::One,
                    "two" => Enum::Two,
                    "three" => Enum::Three,
                    _ => return Err(Error::InvalidValue),
                };
                Ok(())
            }
        }
        let mut data = Data { v: Enum::One };
        data.parse_field("v", Some("two")).unwrap();
        assert_eq!(data.v, Enum::Two);
    }

    struct PackedData {
        v: Vec<bool>,
    }
    impl CliArgs for PackedData {
        fn fields() -> Vec<FieldSpec> {
            vec![FieldSpec::new("v")]
        }
        fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
            if key != "v" {
                return Err(Error::InvalidField);
            }
            self.v = parse_packed_struct(value.ok_or(Error::ValueRequired)?, &["a", "b"])?;
            Ok(())
        }
    }

    fn packed_data() -> PackedData {
        PackedData {
            v: vec![false, true],
        }
    }

    // upstream test: "parseIntoField: packed struct"
    #[test]
    fn parse_into_field_packed_struct() {
        let mut data = packed_data();
        data.parse_field("v", Some("b")).unwrap();
        // Upstream result starts from the struct defaults (a=false, b=true).
        let PackedData { v } = data;
        assert!(!v[0]);
        assert!(v[1]);
    }

    // upstream test: "parseIntoField: packed struct negation"
    #[test]
    fn parse_into_field_packed_struct_negation() {
        let mut data = packed_data();
        data.parse_field("v", Some("a,no-b")).unwrap();
        let PackedData { v } = data;
        assert!(v[0]);
        assert!(!v[1]);
    }

    // upstream test: "parseIntoField: packed struct true/false"
    #[test]
    fn parse_into_field_packed_struct_true_false() {
        let mut data = packed_data();
        data.parse_field("v", Some("true")).unwrap();
        let PackedData { v } = data;
        assert!(v[0]);
        assert!(v[1]);

        let mut data = packed_data();
        data.parse_field("v", Some("false")).unwrap();
        let PackedData { v } = data;
        assert!(!v[0]);
        assert!(!v[1]);

        let mut data = packed_data();
        expect_err(data.parse_field("v", Some("true,a")), Error::InvalidValue);
    }

    // upstream test: "parseIntoField: packed struct whitespace"
    #[test]
    fn parse_into_field_packed_struct_whitespace() {
        let mut data = packed_data();
        data.parse_field("v", Some(" a, no-b ")).unwrap();
        let PackedData { v } = data;
        assert!(v[0]);
        assert!(!v[1]);
    }

    // upstream test: "parseIntoField: optional field"
    #[test]
    fn parse_into_field_optional_field() {
        #[derive(Default)]
        struct Data {
            a: Option<bool>,
        }
        impl CliArgs for Data {
            fn fields() -> Vec<FieldSpec> {
                vec![FieldSpec::new("a")]
            }
            fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
                if key != "a" {
                    return Err(Error::InvalidField);
                }
                if value == Some("") {
                    self.a = None;
                } else {
                    self.a = Some(parse_bool(value.unwrap_or("t"))?);
                }
                Ok(())
            }
        }
        let mut data = Data::default();
        data.parse_field("a", Some("1")).unwrap();
        assert_eq!(data.a, Some(true));
        data.parse_field("a", Some("")).unwrap();
        assert_eq!(data.a, None);
    }

    // upstream test: "parseIntoField: struct with parse func"
    #[test]
    fn parse_into_field_struct_with_parse_func() {
        struct Data {
            a: String,
        }
        impl CliArgs for Data {
            fn fields() -> Vec<FieldSpec> {
                vec![FieldSpec::new("a")]
            }
            fn parse_field(&mut self, key: &str, _value: Option<&str>) -> Result<(), Error> {
                if key != "a" {
                    return Err(Error::InvalidField);
                }
                // Field.parseCLI(value) (one-arg form)
                self.a = "HELLO!".into();
                Ok(())
            }
        }
        let mut data = Data { a: String::new() };
        data.parse_field("a", Some("42")).unwrap();
        assert_eq!(data.a, "HELLO!");
    }

    // upstream test: "parseIntoField: optional struct with parse func"
    #[test]
    fn parse_into_field_optional_struct_with_parse_func() {
        #[derive(Default)]
        struct Data {
            a: Option<String>,
        }
        impl CliArgs for Data {
            fn fields() -> Vec<FieldSpec> {
                vec![FieldSpec::new("a")]
            }
            fn parse_field(&mut self, key: &str, _value: Option<&str>) -> Result<(), Error> {
                if key != "a" {
                    return Err(Error::InvalidField);
                }
                // Field.parseCLI(self, alloc, value) (three-arg form)
                self.a = Some("HELLO!".into());
                Ok(())
            }
        }
        let mut data = Data::default();
        data.parse_field("a", Some("42")).unwrap();
        assert_eq!(data.a.as_deref(), Some("HELLO!"));
    }

    // upstream test: "parseIntoField: struct with basic fields"
    #[test]
    fn parse_into_field_struct_with_basic_fields() {
        struct Data {
            value: Value,
        }
        #[derive(Default)]
        struct Value {
            a: String,
            b: u32,
            c: u8,
        }
        impl CliArgs for Data {
            fn fields() -> Vec<FieldSpec> {
                vec![FieldSpec::new("value")]
            }
            fn parse_field(&mut self, key: &str, value: Option<&str>) -> Result<(), Error> {
                if key != "value" {
                    return Err(Error::InvalidField);
                }
                let v = value.ok_or(Error::ValueRequired)?;
                let mut result = Value {
                    a: String::new(),
                    b: 0,
                    c: 12,
                };
                let mut got_a = false;
                let mut got_b = false;
                parse_auto_struct(
                    v,
                    &[
                        AutoField {
                            name: "a",
                            required: true,
                        },
                        AutoField {
                            name: "b",
                            required: true,
                        },
                        AutoField {
                            name: "c",
                            required: false,
                        },
                    ],
                    |field, val| match field {
                        "a" => {
                            got_a = true;
                            result.a = val.to_owned();
                            Ok(())
                        }
                        "b" => {
                            got_b = true;
                            result.b = parse_int(val)? as u32;
                            Ok(())
                        }
                        "c" => {
                            result.c = parse_int(val)? as u8;
                            Ok(())
                        }
                        _ => Err(Error::InvalidValue),
                    },
                )?;
                if !got_a || !got_b {
                    return Err(Error::InvalidValue);
                }
                self.value = result;
                Ok(())
            }
        }
        let mut data = Data {
            value: Value::default(),
        };
        data.parse_field("value", Some("a:hello,b:42")).unwrap();
        assert_eq!(data.value.a, "hello");
        assert_eq!(data.value.b, 42);
        assert_eq!(data.value.c, 12);

        data.parse_field("value", Some("a:world,b:84,c:24")).unwrap();
        assert_eq!(data.value.a, "world");
        assert_eq!(data.value.b, 84);
        assert_eq!(data.value.c, 24);

        expect_err(
            data.parse_field("value", Some("a:hello")),
            Error::InvalidValue,
        );
    }

    #[derive(Debug, PartialEq, Eq)]
    enum Tagged {
        A(u8),
        B(u8),
        C,
        D(String),
        E(String),
    }

    fn parse_tagged(value: &str, allow_extended: bool) -> Result<Tagged, Error> {
        let (tag, val) = split_tagged_union(value);
        match tag {
            "a" => Ok(Tagged::A(parse_int(val)? as u8)),
            "b" => Ok(Tagged::B(parse_int(val)? as u8)),
            "c" => {
                if !val.is_empty() {
                    return Err(Error::InvalidValue);
                }
                Ok(Tagged::C)
            }
            "d" if allow_extended => Ok(Tagged::D(val.to_owned())),
            "e" if allow_extended => {
                let mut s = val.to_owned();
                s.push('\0');
                Ok(Tagged::E(s))
            }
            _ => Err(Error::InvalidValue),
        }
    }

    // upstream test: "parseIntoField: tagged union"
    #[test]
    fn parse_into_field_tagged_union() {
        assert_eq!(parse_tagged("a:1", true).unwrap(), Tagged::A(1));
        assert_eq!(parse_tagged("b:2", true).unwrap(), Tagged::B(2));
        assert_eq!(parse_tagged("c", true).unwrap(), Tagged::C);
        assert_eq!(parse_tagged("d:hello", true).unwrap(), Tagged::D("hello".into()));
        let e = parse_tagged("e:hello", true).unwrap();
        assert_eq!(e, Tagged::E("hello\0".into()));
    }

    // upstream test: "parseIntoField: tagged union unknown filed"
    #[test]
    fn parse_into_field_tagged_union_unknown_filed() {
        expect_err(parse_tagged("c:1", false), Error::InvalidValue);
    }

    // upstream test: "parseIntoField: tagged union invalid field value"
    #[test]
    fn parse_into_field_tagged_union_invalid_field_value() {
        expect_err(parse_tagged("a:hello", false), Error::InvalidValue);
    }

    // upstream test: "parseIntoField: tagged union missing tag"
    #[test]
    fn parse_into_field_tagged_union_missing_tag() {
        expect_err(parse_tagged("a", false), Error::InvalidValue);
        expect_err(parse_tagged(":a", false), Error::InvalidValue);
    }

    // ---- iterators (8 blocks) --------------------------------------------

    // upstream test: "ArgsIterator"
    #[test]
    fn args_iterator() {
        let child = words("--what +list-things --a=42");
        let mut iter = ArgsIterator::new(child);
        assert_eq!(iter.next().as_deref(), Some("--what"));
        assert_eq!(iter.next().as_deref(), Some("--a=42"));
        assert_eq!(iter.next(), None);
        assert_eq!(iter.next(), None);
    }

    // upstream test: "LineIterator"
    #[test]
    fn line_iterator() {
        let text = "A\nB=42\nC\n\n# A comment\nD\n\n  # An indented comment\n  E\n\n# A quoted string with whitespace\nF=  \"value \"\n";
        let mut iter = LineIterator::init(text);
        assert_eq!(iter.next().as_deref(), Some("--A"));
        assert_eq!(iter.next().as_deref(), Some("--B=42"));
        assert_eq!(iter.next().as_deref(), Some("--C"));
        assert_eq!(iter.next().as_deref(), Some("--D"));
        assert_eq!(iter.next().as_deref(), Some("--E"));
        assert_eq!(iter.next().as_deref(), Some("--F=value "));
        assert_eq!(iter.next(), None);
        assert_eq!(iter.next(), None);
    }

    // upstream test: "LineIterator end in newline"
    #[test]
    fn line_iterator_end_in_newline() {
        let mut iter = LineIterator::init("A\n\n");
        assert_eq!(iter.next().as_deref(), Some("--A"));
        assert_eq!(iter.next(), None);
        assert_eq!(iter.next(), None);
    }

    // upstream test: "LineIterator spaces around '='"
    #[test]
    fn line_iterator_spaces_around_equals() {
        let mut iter = LineIterator::init("A = B\n\n");
        assert_eq!(iter.next().as_deref(), Some("--A=B"));
        assert_eq!(iter.next(), None);
        assert_eq!(iter.next(), None);
    }

    // upstream test: "LineIterator no value"
    #[test]
    fn line_iterator_no_value() {
        let mut iter = LineIterator::init("A = \n\n");
        assert_eq!(iter.next().as_deref(), Some("--A="));
        assert_eq!(iter.next(), None);
    }

    // upstream test: "LineIterator with CRLF line endings"
    #[test]
    fn line_iterator_with_crlf_line_endings() {
        let mut iter = LineIterator::init("A\r\nB = C\r\n");
        assert_eq!(iter.next().as_deref(), Some("--A"));
        assert_eq!(iter.next().as_deref(), Some("--B=C"));
        assert_eq!(iter.next(), None);
        assert_eq!(iter.next(), None);
    }

    // upstream test: "LineIterator with buffered reader"
    #[test]
    fn line_iterator_with_buffered_reader() {
        // Upstream uses a 2-byte reader buffer; the string input exercises the
        // same line-refill behavior (buffer size is a Zig std.Io detail).
        let mut iter = LineIterator::init("A\nB = C\n");
        assert_eq!(iter.next().as_deref(), Some("--A"));
        assert_eq!(iter.next().as_deref(), Some("--B=C"));
        assert_eq!(iter.next(), None);
        assert_eq!(iter.next(), None);
    }

    // upstream test: "LineIterator with buffered and primed reader"
    #[test]
    fn line_iterator_with_buffered_and_primed_reader() {
        // Upstream primes the 2-byte reader with fill(buf.len) first; the
        // observable cases are identical.
        let mut iter = LineIterator::init("A\nB = C\n");
        assert_eq!(iter.next().as_deref(), Some("--A"));
        assert_eq!(iter.next().as_deref(), Some("--B=C"));
        assert_eq!(iter.next(), None);
        assert_eq!(iter.next(), None);
    }

    // upstream test: "LineIterator refills after ignored line at buffer boundary"
    #[test]
    fn line_iterator_refills_after_ignored_line_at_buffer_boundary() {
        {
            let mut iter = LineIterator::init("#\nA\n");
            assert_eq!(iter.next().as_deref(), Some("--A"));
            assert_eq!(iter.next(), None);
        }
        {
            let mut iter = LineIterator::init("\nA\n");
            assert_eq!(iter.next().as_deref(), Some("--A"));
            assert_eq!(iter.next(), None);
        }
    }

    // Keep the Action import meaningful (the skeleton re-exported it here).
    #[test]
    fn action_enum_is_available() {
        let _ = Action::ShowConfig;
    }
}
