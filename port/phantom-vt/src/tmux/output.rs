// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/tmux/output.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Mirrors upstream `src/terminal/tmux/output.zig`. Self-contained format
//! variable parser/formatter: no Terminal or Screen seam is needed.

/// Opaque tmux output packet used by the C-facing seam.
#[derive(Debug, Clone)]
pub struct Packet {
    pub bytes: Vec<u8>,
}

/// Upstream `ParseError` plus the two errors returned by Zig's `parseInt`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    MissingEntry,
    ExtraEntry,
    FormatError,
    InvalidCharacter,
    Overflow,
}

/// Parsed value of a tmux format variable. The three variants mirror the
/// `Variable.Type()` union of bool / usize / []const u8.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Parsed {
    Bool(bool),
    Usize(usize),
    Str(String),
}

impl Parsed {
    pub fn as_bool(&self) -> bool {
        match self {
            Parsed::Bool(v) => *v,
            _ => false,
        }
    }
    pub fn as_usize(&self) -> usize {
        match self {
            Parsed::Usize(v) => *v,
            _ => 0,
        }
    }
    pub fn as_str(&self) -> &str {
        match self {
            Parsed::Str(v) => v.as_str(),
            _ => "",
        }
    }
}

impl PartialEq<bool> for Parsed {
    fn eq(&self, other: &bool) -> bool {
        self.as_bool() == *other
    }
}
impl PartialEq<usize> for Parsed {
    fn eq(&self, other: &usize) -> bool {
        self.as_usize() == *other
    }
}
impl PartialEq<&str> for Parsed {
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}
impl PartialEq<Parsed> for bool {
    fn eq(&self, other: &Parsed) -> bool {
        other == self
    }
}
impl PartialEq<Parsed> for usize {
    fn eq(&self, other: &Parsed) -> bool {
        other == self
    }
}
impl PartialEq<Parsed> for &str {
    fn eq(&self, other: &Parsed) -> bool {
        other == self
    }
}

/// Rust mirror of the relevant `Variable` enum. Case spelling keeps the
/// upstream tag names visible in the source.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Variable {
    alternate_on,
    alternate_saved_x,
    alternate_saved_y,
    bracketed_paste,
    cursor_blinking,
    cursor_colour,
    cursor_flag,
    cursor_shape,
    cursor_x,
    cursor_y,
    focus_flag,
    insert_flag,
    keypad_cursor_flag,
    keypad_flag,
    mouse_all_flag,
    mouse_button_flag,
    mouse_sgr_flag,
    mouse_standard_flag,
    mouse_utf8_flag,
    origin_flag,
    pane_id,
    pane_tabs,
    scroll_region_lower,
    scroll_region_upper,
    session_id,
    version,
    window_id,
    window_width,
    window_height,
    window_layout,
    wrap_flag,
}

impl Variable {
    pub fn name(self) -> &'static str {
        match self {
            Variable::alternate_on => "alternate_on",
            Variable::alternate_saved_x => "alternate_saved_x",
            Variable::alternate_saved_y => "alternate_saved_y",
            Variable::bracketed_paste => "bracketed_paste",
            Variable::cursor_blinking => "cursor_blinking",
            Variable::cursor_colour => "cursor_colour",
            Variable::cursor_flag => "cursor_flag",
            Variable::cursor_shape => "cursor_shape",
            Variable::cursor_x => "cursor_x",
            Variable::cursor_y => "cursor_y",
            Variable::focus_flag => "focus_flag",
            Variable::insert_flag => "insert_flag",
            Variable::keypad_cursor_flag => "keypad_cursor_flag",
            Variable::keypad_flag => "keypad_flag",
            Variable::mouse_all_flag => "mouse_all_flag",
            Variable::mouse_button_flag => "mouse_button_flag",
            Variable::mouse_sgr_flag => "mouse_sgr_flag",
            Variable::mouse_standard_flag => "mouse_standard_flag",
            Variable::mouse_utf8_flag => "mouse_utf8_flag",
            Variable::origin_flag => "origin_flag",
            Variable::pane_id => "pane_id",
            Variable::pane_tabs => "pane_tabs",
            Variable::scroll_region_lower => "scroll_region_lower",
            Variable::scroll_region_upper => "scroll_region_upper",
            Variable::session_id => "session_id",
            Variable::version => "version",
            Variable::window_id => "window_id",
            Variable::window_width => "window_width",
            Variable::window_height => "window_height",
            Variable::window_layout => "window_layout",
            Variable::wrap_flag => "wrap_flag",
        }
    }

    /// Upstream `Variable.parse`: flags are true only for the literal "1";
    /// numeric fields use base-10 `parseInt`; prefix-bearing IDs need a
    /// second character or `FormatError`.
    pub fn parse(self, value: &str) -> Result<Parsed, ParseError> {
        use Variable::*;
        Ok(match self {
            alternate_on
            | bracketed_paste
            | cursor_blinking
            | cursor_flag
            | focus_flag
            | insert_flag
            | keypad_cursor_flag
            | keypad_flag
            | mouse_all_flag
            | mouse_button_flag
            | mouse_sgr_flag
            | mouse_standard_flag
            | mouse_utf8_flag
            | origin_flag
            | wrap_flag => Parsed::Bool(value == "1"),
            alternate_saved_x
            | alternate_saved_y
            | cursor_x
            | cursor_y
            | scroll_region_lower
            | scroll_region_upper
            | window_width
            | window_height => Parsed::Usize(parse_usize(value)?),
            session_id => Parsed::Usize(parse_prefixed(value, '$')?),
            window_id => Parsed::Usize(parse_prefixed(value, '@')?),
            pane_id => Parsed::Usize(parse_prefixed(value, '%')?),
            cursor_colour | cursor_shape | pane_tabs | version | window_layout => {
                Parsed::Str(value.to_string())
            }
        })
    }

    /// Typed helper used by the format-struct macro below.
    pub fn parse_as<T: FromParsed>(self, value: &str) -> Result<T, ParseError> {
        T::from_parsed(self.parse(value)?)
    }
}

/// Conversion used by the generated struct fields.
pub trait FromParsed: Sized {
    fn from_parsed(p: Parsed) -> Result<Self, ParseError>;
}
impl FromParsed for bool {
    fn from_parsed(p: Parsed) -> Result<Self, ParseError> {
        match p {
            Parsed::Bool(v) => Ok(v),
            _ => Err(ParseError::FormatError),
        }
    }
}
impl FromParsed for usize {
    fn from_parsed(p: Parsed) -> Result<Self, ParseError> {
        match p {
            Parsed::Usize(v) => Ok(v),
            _ => Err(ParseError::FormatError),
        }
    }
}
impl FromParsed for String {
    fn from_parsed(p: Parsed) -> Result<Self, ParseError> {
        match p {
            Parsed::Str(v) => Ok(v),
            _ => Err(ParseError::FormatError),
        }
    }
}

fn parse_usize(value: &str) -> Result<usize, ParseError> {
    // Zig's parseInt reports a leading '-' on an unsigned type as Overflow.
    if let Some(rest) = value.strip_prefix('-') {
        if !rest.is_empty() && rest.bytes().all(|c| c.is_ascii_digit()) {
            return Err(ParseError::Overflow);
        }
    }
    if value.is_empty() || !value.bytes().all(|c| c.is_ascii_digit()) {
        return Err(ParseError::InvalidCharacter);
    }
    value.parse::<usize>().map_err(|_| ParseError::Overflow)
}

fn parse_prefixed(value: &str, prefix: char) -> Result<usize, ParseError> {
    if value.len() < 2 || !value.starts_with(prefix) {
        return Err(ParseError::FormatError);
    }
    parse_usize(&value[1..])
}

/// Mirrors upstream `FormatStruct` + `parseFormatStruct`: the generated struct
/// has one typed field per requested variable, in declaration order.
pub fn parse_format_struct(vars: &[Variable], str: &str, delimiter: char) -> Result<Vec<Parsed>, ParseError> {
    let mut it = str.split(delimiter);
    let mut result = Vec::with_capacity(vars.len());
    for &variable in vars {
        let part = it.next().ok_or(ParseError::MissingEntry)?;
        // Upstream maps every variable parse failure to `FormatError` here.
        result.push(variable.parse(part).map_err(|_| ParseError::FormatError)?);
    }
    if it.next().is_some() {
        return Err(ParseError::ExtraEntry);
    }
    Ok(result)
}

/// Mirrors upstream `format`: emit `#{name}` separated by `delimiter`.
pub fn format(vars: &[Variable], delimiter: char) -> String {
    vars.iter()
        .map(|v| format!("#{{{}}}", v.name()))
        .collect::<Vec<_>>()
        .join(&delimiter.to_string())
}

/// Compile-time-shaped port of `comptimeFormat` (same output as `format`).
pub fn comptime_format(vars: &[Variable], delimiter: char) -> String {
    format(vars, delimiter)
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "parse alternate_on"
    #[test]
    fn parse_alternate_on() {
        assert_eq!(true, Variable::alternate_on.parse("1").unwrap());
        assert_eq!(false, Variable::alternate_on.parse("0").unwrap());
        assert_eq!(false, Variable::alternate_on.parse("").unwrap());
        assert_eq!(false, Variable::alternate_on.parse("true").unwrap());
        assert_eq!(false, Variable::alternate_on.parse("yes").unwrap());
    }

    // upstream test: "parse alternate_saved_x"
    #[test]
    fn parse_alternate_saved_x() {
        assert_eq!(0, Variable::alternate_saved_x.parse("0").unwrap());
        assert_eq!(42, Variable::alternate_saved_x.parse("42").unwrap());
        assert_eq!(
            Err(ParseError::InvalidCharacter),
            Variable::alternate_saved_x.parse("abc")
        );
    }

    // upstream test: "parse alternate_saved_y"
    #[test]
    fn parse_alternate_saved_y() {
        assert_eq!(0, Variable::alternate_saved_y.parse("0").unwrap());
        assert_eq!(42, Variable::alternate_saved_y.parse("42").unwrap());
        assert_eq!(
            Err(ParseError::InvalidCharacter),
            Variable::alternate_saved_y.parse("abc")
        );
    }

    // upstream test: "parse cursor_x"
    #[test]
    fn parse_cursor_x() {
        assert_eq!(0, Variable::cursor_x.parse("0").unwrap());
        assert_eq!(79, Variable::cursor_x.parse("79").unwrap());
        assert_eq!(
            Err(ParseError::InvalidCharacter),
            Variable::cursor_x.parse("abc")
        );
    }

    // upstream test: "parse cursor_y"
    #[test]
    fn parse_cursor_y() {
        assert_eq!(0, Variable::cursor_y.parse("0").unwrap());
        assert_eq!(23, Variable::cursor_y.parse("23").unwrap());
        assert_eq!(
            Err(ParseError::InvalidCharacter),
            Variable::cursor_y.parse("abc")
        );
    }

    // upstream test: "parse scroll_region_upper"
    #[test]
    fn parse_scroll_region_upper() {
        assert_eq!(0, Variable::scroll_region_upper.parse("0").unwrap());
        assert_eq!(5, Variable::scroll_region_upper.parse("5").unwrap());
        assert_eq!(
            Err(ParseError::InvalidCharacter),
            Variable::scroll_region_upper.parse("abc")
        );
    }

    // upstream test: "parse scroll_region_lower"
    #[test]
    fn parse_scroll_region_lower() {
        assert_eq!(0, Variable::scroll_region_lower.parse("0").unwrap());
        assert_eq!(23, Variable::scroll_region_lower.parse("23").unwrap());
        assert_eq!(
            Err(ParseError::InvalidCharacter),
            Variable::scroll_region_lower.parse("abc")
        );
    }

    // upstream test: "parse session id"
    #[test]
    fn parse_session_id() {
        assert_eq!(42, Variable::session_id.parse("$42").unwrap());
        assert_eq!(0, Variable::session_id.parse("$0").unwrap());
        assert_eq!(Err(ParseError::FormatError), Variable::session_id.parse("0"));
        assert_eq!(Err(ParseError::FormatError), Variable::session_id.parse("@0"));
        assert_eq!(Err(ParseError::FormatError), Variable::session_id.parse("$"));
        assert_eq!(Err(ParseError::FormatError), Variable::session_id.parse(""));
        assert_eq!(
            Err(ParseError::InvalidCharacter),
            Variable::session_id.parse("$abc")
        );
    }

    // upstream test: "parse window id"
    #[test]
    fn parse_window_id() {
        assert_eq!(42, Variable::window_id.parse("@42").unwrap());
        assert_eq!(0, Variable::window_id.parse("@0").unwrap());
        assert_eq!(12345, Variable::window_id.parse("@12345").unwrap());
        assert_eq!(Err(ParseError::FormatError), Variable::window_id.parse("0"));
        assert_eq!(Err(ParseError::FormatError), Variable::window_id.parse("$0"));
        assert_eq!(Err(ParseError::FormatError), Variable::window_id.parse("@"));
        assert_eq!(Err(ParseError::FormatError), Variable::window_id.parse(""));
        assert_eq!(
            Err(ParseError::InvalidCharacter),
            Variable::window_id.parse("@abc")
        );
    }

    // upstream test: "parse window width"
    #[test]
    fn parse_window_width() {
        assert_eq!(80, Variable::window_width.parse("80").unwrap());
        assert_eq!(0, Variable::window_width.parse("0").unwrap());
        assert_eq!(12345, Variable::window_width.parse("12345").unwrap());
        assert_eq!(
            Err(ParseError::InvalidCharacter),
            Variable::window_width.parse("abc")
        );
        assert_eq!(
            Err(ParseError::InvalidCharacter),
            Variable::window_width.parse("80px")
        );
        assert_eq!(
            Err(ParseError::Overflow),
            Variable::window_width.parse("-1")
        );
    }

    // upstream test: "parse window height"
    #[test]
    fn parse_window_height() {
        assert_eq!(24, Variable::window_height.parse("24").unwrap());
        assert_eq!(0, Variable::window_height.parse("0").unwrap());
        assert_eq!(12345, Variable::window_height.parse("12345").unwrap());
        assert_eq!(
            Err(ParseError::InvalidCharacter),
            Variable::window_height.parse("abc")
        );
        assert_eq!(
            Err(ParseError::InvalidCharacter),
            Variable::window_height.parse("24px")
        );
        assert_eq!(
            Err(ParseError::Overflow),
            Variable::window_height.parse("-1")
        );
    }

    // upstream test: "parse window layout"
    #[test]
    fn parse_window_layout() {
        assert_eq!("abc123", Variable::window_layout.parse("abc123").unwrap());
        assert_eq!("", Variable::window_layout.parse("").unwrap());
        assert_eq!(
            "a]b,c{d}e(f)",
            Variable::window_layout.parse("a]b,c{d}e(f)").unwrap()
        );
    }

    fn assert_flag(variable: Variable) {
        assert_eq!(true, variable.parse("1").unwrap());
        assert_eq!(false, variable.parse("0").unwrap());
        assert_eq!(false, variable.parse("").unwrap());
        assert_eq!(false, variable.parse("true").unwrap());
    }

    // upstream test: "parse cursor_flag"
    #[test]
    fn parse_cursor_flag() {
        assert_flag(Variable::cursor_flag);
    }
    // upstream test: "parse insert_flag"
    #[test]
    fn parse_insert_flag() {
        assert_flag(Variable::insert_flag);
    }
    // upstream test: "parse keypad_cursor_flag"
    #[test]
    fn parse_keypad_cursor_flag() {
        assert_flag(Variable::keypad_cursor_flag);
    }
    // upstream test: "parse keypad_flag"
    #[test]
    fn parse_keypad_flag() {
        assert_flag(Variable::keypad_flag);
    }
    // upstream test: "parse mouse_button_flag"
    #[test]
    fn parse_mouse_button_flag() {
        assert_flag(Variable::mouse_button_flag);
    }
    // upstream test: "parse mouse_sgr_flag"
    #[test]
    fn parse_mouse_sgr_flag() {
        assert_flag(Variable::mouse_sgr_flag);
    }
    // upstream test: "parse mouse_standard_flag"
    #[test]
    fn parse_mouse_standard_flag() {
        assert_flag(Variable::mouse_standard_flag);
    }
    // upstream test: "parse mouse_utf8_flag"
    #[test]
    fn parse_mouse_utf8_flag() {
        assert_flag(Variable::mouse_utf8_flag);
    }
    // upstream test: "parse wrap_flag"
    #[test]
    fn parse_wrap_flag() {
        assert_flag(Variable::wrap_flag);
    }
    // upstream test: "parse bracketed_paste"
    #[test]
    fn parse_bracketed_paste() {
        assert_flag(Variable::bracketed_paste);
    }
    // upstream test: "parse cursor_blinking"
    #[test]
    fn parse_cursor_blinking() {
        assert_flag(Variable::cursor_blinking);
    }
    // upstream test: "parse focus_flag"
    #[test]
    fn parse_focus_flag() {
        assert_flag(Variable::focus_flag);
    }
    // upstream test: "parse mouse_all_flag"
    #[test]
    fn parse_mouse_all_flag() {
        assert_flag(Variable::mouse_all_flag);
    }
    // upstream test: "parse origin_flag"
    #[test]
    fn parse_origin_flag() {
        assert_flag(Variable::origin_flag);
    }

    // upstream test: "parse pane_id"
    #[test]
    fn parse_pane_id() {
        assert_eq!(42, Variable::pane_id.parse("%42").unwrap());
        assert_eq!(0, Variable::pane_id.parse("%0").unwrap());
        assert_eq!(Err(ParseError::FormatError), Variable::pane_id.parse("0"));
        assert_eq!(Err(ParseError::FormatError), Variable::pane_id.parse("@0"));
        assert_eq!(Err(ParseError::FormatError), Variable::pane_id.parse("%"));
        assert_eq!(Err(ParseError::FormatError), Variable::pane_id.parse(""));
        assert_eq!(
            Err(ParseError::InvalidCharacter),
            Variable::pane_id.parse("%abc")
        );
    }

    // upstream test: "parse cursor_colour"
    #[test]
    fn parse_cursor_colour() {
        assert_eq!("red", Variable::cursor_colour.parse("red").unwrap());
        assert_eq!("#ff0000", Variable::cursor_colour.parse("#ff0000").unwrap());
        assert_eq!("", Variable::cursor_colour.parse("").unwrap());
    }

    // upstream test: "parse cursor_shape"
    #[test]
    fn parse_cursor_shape() {
        assert_eq!("block", Variable::cursor_shape.parse("block").unwrap());
        assert_eq!("underline", Variable::cursor_shape.parse("underline").unwrap());
        assert_eq!("bar", Variable::cursor_shape.parse("bar").unwrap());
        assert_eq!("", Variable::cursor_shape.parse("").unwrap());
    }

    // upstream test: "parse pane_tabs"
    #[test]
    fn parse_pane_tabs() {
        assert_eq!("0,8,16,24", Variable::pane_tabs.parse("0,8,16,24").unwrap());
        assert_eq!("", Variable::pane_tabs.parse("").unwrap());
        assert_eq!("0", Variable::pane_tabs.parse("0").unwrap());
    }

    // upstream test: "parse version"
    #[test]
    fn parse_version() {
        assert_eq!("3.5a", Variable::version.parse("3.5a").unwrap());
        assert_eq!("3.5", Variable::version.parse("3.5").unwrap());
        assert_eq!("next-3.5", Variable::version.parse("next-3.5").unwrap());
        assert_eq!("", Variable::version.parse("").unwrap());
    }

    // upstream test: "parseFormatStruct single field"
    #[test]
    fn parseFormatStruct_single_field() {
        let result = parse_format_struct(&[Variable::session_id], "$42", ' ').unwrap();
        assert_eq!(42, result[0]);
    }

    // upstream test: "parseFormatStruct multiple fields"
    #[test]
    fn parseFormatStruct_multiple_fields() {
        let result = parse_format_struct(
            &[
                Variable::session_id,
                Variable::window_id,
                Variable::window_width,
                Variable::window_height,
            ],
            "$1 @2 80 24",
            ' ',
        )
        .unwrap();
        assert_eq!(1, result[0]);
        assert_eq!(2, result[1]);
        assert_eq!(80, result[2]);
        assert_eq!(24, result[3]);
    }

    // upstream test: "parseFormatStruct with string field"
    #[test]
    fn parseFormatStruct_with_string_field() {
        let result =
            parse_format_struct(&[Variable::window_id, Variable::window_layout], "@5,abc123", ',')
                .unwrap();
        assert_eq!(5, result[0]);
        assert_eq!("abc123", result[1]);
    }

    // upstream test: "parseFormatStruct different delimiter"
    #[test]
    fn parseFormatStruct_different_delimiter() {
        let result = parse_format_struct(
            &[Variable::window_width, Variable::window_height],
            "120\t40",
            '\t',
        )
        .unwrap();
        assert_eq!(120, result[0]);
        assert_eq!(40, result[1]);
    }

    // upstream test: "parseFormatStruct missing entry"
    #[test]
    fn parseFormatStruct_missing_entry() {
        assert_eq!(
            Err(ParseError::MissingEntry),
            parse_format_struct(&[Variable::session_id, Variable::window_id], "$1", ' ')
        );
    }

    // upstream test: "parseFormatStruct extra entry"
    #[test]
    fn parseFormatStruct_extra_entry() {
        assert_eq!(
            Err(ParseError::ExtraEntry),
            parse_format_struct(&[Variable::session_id], "$1 @2", ' ')
        );
    }

    // upstream test: "parseFormatStruct format error"
    #[test]
    fn parseFormatStruct_format_error() {
        for input in ["42", "@42", "$abc"] {
            assert_eq!(
                Err(ParseError::FormatError),
                parse_format_struct(&[Variable::session_id], input, ' ')
            );
        }
    }

    // upstream test: "parseFormatStruct empty string"
    #[test]
    fn parseFormatStruct_empty_string() {
        assert_eq!(
            Err(ParseError::FormatError),
            parse_format_struct(&[Variable::session_id], "", ' ')
        );
    }

    // upstream test: "parseFormatStruct with empty layout field"
    #[test]
    fn parseFormatStruct_with_empty_layout_field() {
        let result =
            parse_format_struct(&[Variable::session_id, Variable::window_layout], "$1,", ',')
                .unwrap();
        assert_eq!(1, result[0]);
        assert_eq!("", result[1]);
    }

    fn test_format(vars: &[Variable], delimiter: char, expected: &str) {
        assert_eq!(expected, comptime_format(vars, delimiter));
        assert_eq!(expected, format(vars, delimiter));
    }

    // upstream test: "format single variable"
    #[test]
    fn format_single_variable() {
        test_format(&[Variable::session_id], ' ', "#{session_id}");
    }
    // upstream test: "format multiple variables"
    #[test]
    fn format_multiple_variables() {
        test_format(
            &[
                Variable::session_id,
                Variable::window_id,
                Variable::window_width,
                Variable::window_height,
            ],
            ' ',
            "#{session_id} #{window_id} #{window_width} #{window_height}",
        );
    }
    // upstream test: "format with comma delimiter"
    #[test]
    fn format_with_comma_delimiter() {
        test_format(
            &[Variable::window_id, Variable::window_layout],
            ',',
            "#{window_id},#{window_layout}",
        );
    }
    // upstream test: "format with tab delimiter"
    #[test]
    fn format_with_tab_delimiter() {
        test_format(
            &[Variable::window_width, Variable::window_height],
            '\t',
            "#{window_width}\t#{window_height}",
        );
    }
    // upstream test: "format empty variables"
    #[test]
    fn format_empty_variables() {
        test_format(&[], ' ', "");
    }
    // upstream test: "format all variables"
    #[test]
    fn format_all_variables() {
        test_format(
            &[
                Variable::session_id,
                Variable::window_id,
                Variable::window_width,
                Variable::window_height,
                Variable::window_layout,
            ],
            ' ',
            "#{session_id} #{window_id} #{window_width} #{window_height} #{window_layout}",
        );
    }
}
