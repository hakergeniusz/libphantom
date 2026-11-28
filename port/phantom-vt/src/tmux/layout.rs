// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/tmux/layout.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Mirrors upstream `src/terminal/tmux/layout.zig`. Owned `Vec` children replace
//! the Zig arena-allocated slices; parse order, validation and wire bytes match.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    SyntaxError,
    ChecksumMismatch,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Content {
    Pane(usize),
    Horizontal(Vec<Layout>),
    Vertical(Vec<Layout>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    pub width: usize,
    pub height: usize,
    pub x: usize,
    pub y: usize,
    pub content: Content,
}

impl Layout {
    /// Parse a layout string that starts with a 4-character checksum.
    pub fn parse_with_checksum(str: &str) -> Result<Layout, ParseError> {
        let bytes = str.as_bytes();
        if bytes.len() < 5 || bytes[4] != b',' {
            return Err(ParseError::SyntaxError);
        }
        let checksum = Checksum::calculate(&str[5..]);
        if !str.starts_with(&checksum.as_string()) {
            return Err(ParseError::ChecksumMismatch);
        }
        Layout::parse(&str[5..])
    }

    /// Parse a bare layout string into an owned tree.
    pub fn parse(str: &str) -> Result<Layout, ParseError> {
        let mut offset = 0;
        let root = parse_next(str.as_bytes(), &mut offset)?;
        if offset != str.len() {
            return Err(ParseError::SyntaxError);
        }
        Ok(root)
    }
}

fn parse_uint(s: &[u8]) -> Result<usize, ParseError> {
    if s.is_empty() || !s.iter().all(|c| c.is_ascii_digit()) {
        return Err(ParseError::SyntaxError);
    }
    std::str::from_utf8(s)
        .ok()
        .and_then(|v| v.parse().ok())
        .ok_or(ParseError::SyntaxError)
}

fn parse_next(str: &[u8], offset: &mut usize) -> Result<Layout, ParseError> {
    // Width: read up to the first 'x'.
    let rest = &str[*offset..];
    let idx = rest.iter().position(|&c| c == b'x').ok_or(ParseError::SyntaxError)?;
    let width = parse_uint(&rest[..idx])?;
    *offset += idx + 1;

    // Height: read up to the next ','.
    let rest = &str[*offset..];
    let idx = rest.iter().position(|&c| c == b',').ok_or(ParseError::SyntaxError)?;
    let height = parse_uint(&rest[..idx])?;
    *offset += idx + 1;

    // tmux never produces zero-sized nodes.
    if width == 0 || height == 0 {
        return Err(ParseError::SyntaxError);
    }

    // X: read up to the next ','.
    let rest = &str[*offset..];
    let idx = rest.iter().position(|&c| c == b',').ok_or(ParseError::SyntaxError)?;
    let x = parse_uint(&rest[..idx])?;
    *offset += idx + 1;

    // Y: ends in ',', '{' or '['; the delimiter is left for the switch.
    let rest = &str[*offset..];
    let idx = rest
        .iter()
        .position(|&c| matches!(c, b',' | b'{' | b'['))
        .ok_or(ParseError::SyntaxError)?;
    let y = parse_uint(&rest[..idx])?;
    *offset += idx;
    if *offset >= str.len() {
        return Err(ParseError::SyntaxError);
    }

    let content = match str[*offset] {
        b',' => {
            *offset += 1;
            let rest = &str[*offset..];
            let idx = rest
                .iter()
                .position(|&c| matches!(c, b',' | b'}' | b']'))
                .unwrap_or(rest.len());
            let pane = parse_uint(&rest[..idx])?;
            *offset += idx;
            Content::Pane(pane)
        }
        opening @ (b'{' | b'[') => {
            *offset += 1;
            let mut nodes = Vec::new();
            loop {
                nodes.push(parse_next(str, offset)?);
                if *offset >= str.len() {
                    return Err(ParseError::SyntaxError);
                }
                if str[*offset] == b',' {
                    *offset += 1;
                    continue;
                }
                let expected = if opening == b'{' { b'}' } else { b']' };
                if str[*offset] != expected {
                    return Err(ParseError::SyntaxError);
                }
                *offset += 1;
                break if opening == b'{' {
                    Content::Horizontal(nodes)
                } else {
                    Content::Vertical(nodes)
                };
            }
        }
        _ => return Err(ParseError::SyntaxError),
    };

    Ok(Layout {
        width,
        height,
        x,
        y,
        content,
    })
}

/// Upstream `Checksum`: 16-bit rotate-right-1 plus each byte, wrapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Checksum(u16);

impl Checksum {
    pub fn calculate(str: &str) -> Checksum {
        Self::calculate_bytes(str.as_bytes())
    }

    /// Byte-oriented form so callers can feed non-UTF-8 bytes (the upstream
    /// wraparound test uses eight raw 0xff bytes).
    pub fn calculate_bytes(bytes: &[u8]) -> Checksum {
        let mut result: u16 = 0;
        for &c in bytes {
            result = (result >> 1) | ((result & 1) << 15);
            result = result.wrapping_add(c as u16);
        }
        Checksum(result)
    }

    pub fn value(self) -> u16 {
        self.0
    }

    /// Four lowercase hex digits, zero-padded (tmux `layout-custom.c`).
    pub fn as_string(self) -> String {
        const CHARSET: &[u8; 16] = b"0123456789abcdef";
        let v = self.0;
        String::from_utf8(vec![
            CHARSET[((v >> 12) & 0xf) as usize],
            CHARSET[((v >> 8) & 0xf) as usize],
            CHARSET[((v >> 4) & 0xf) as usize],
            CHARSET[(v & 0xf) as usize],
        ])
        .unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pane(l: &Layout) -> usize {
        match &l.content {
            Content::Pane(id) => *id,
            _ => panic!("expected pane"),
        }
    }
    fn children(l: &Layout, horizontal: bool) -> &[Layout] {
        match (&l.content, horizontal) {
            (Content::Horizontal(v), true) | (Content::Vertical(v), false) => v,
            _ => panic!("expected split"),
        }
    }

    // upstream test: "simple single pane"
    #[test]
    fn simple_single_pane() {
        let layout = Layout::parse("80x24,0,0,42").unwrap();
        assert_eq!(80, layout.width);
        assert_eq!(24, layout.height);
        assert_eq!(0, layout.x);
        assert_eq!(0, layout.y);
        assert_eq!(42, pane(&layout));
    }

    // upstream test: "single pane with offset"
    #[test]
    fn single_pane_with_offset() {
        let layout = Layout::parse("40x12,10,5,7").unwrap();
        assert_eq!(40, layout.width);
        assert_eq!(12, layout.height);
        assert_eq!(10, layout.x);
        assert_eq!(5, layout.y);
        assert_eq!(7, pane(&layout));
    }

    // upstream test: "single pane large values"
    #[test]
    fn single_pane_large_values() {
        let layout = Layout::parse("1920x1080,100,200,999").unwrap();
        assert_eq!(1920, layout.width);
        assert_eq!(1080, layout.height);
        assert_eq!(100, layout.x);
        assert_eq!(200, layout.y);
        assert_eq!(999, pane(&layout));
    }

    // upstream test: "horizontal split two panes"
    #[test]
    fn horizontal_split_two_panes() {
        let layout = Layout::parse("80x24,0,0{40x24,0,0,1,40x24,40,0,2}").unwrap();
        assert_eq!(80, layout.width);
        assert_eq!(24, layout.height);
        assert_eq!(0, layout.x);
        assert_eq!(0, layout.y);
        let children = children(&layout, true);
        assert_eq!(2, children.len());
        assert_eq!(40, children[0].width);
        assert_eq!(24, children[0].height);
        assert_eq!(0, children[0].x);
        assert_eq!(0, children[0].y);
        assert_eq!(1, pane(&children[0]));
        assert_eq!(40, children[1].width);
        assert_eq!(24, children[1].height);
        assert_eq!(40, children[1].x);
        assert_eq!(0, children[1].y);
        assert_eq!(2, pane(&children[1]));
    }

    // upstream test: "vertical split two panes"
    #[test]
    fn vertical_split_two_panes() {
        let layout = Layout::parse("80x24,0,0[80x12,0,0,1,80x12,0,12,2]").unwrap();
        assert_eq!(80, layout.width);
        assert_eq!(24, layout.height);
        assert_eq!(0, layout.x);
        assert_eq!(0, layout.y);
        let children = children(&layout, false);
        assert_eq!(2, children.len());
        assert_eq!(80, children[0].width);
        assert_eq!(12, children[0].height);
        assert_eq!(0, children[0].x);
        assert_eq!(0, children[0].y);
        assert_eq!(1, pane(&children[0]));
        assert_eq!(80, children[1].width);
        assert_eq!(12, children[1].height);
        assert_eq!(0, children[1].x);
        assert_eq!(12, children[1].y);
        assert_eq!(2, pane(&children[1]));
    }

    // upstream test: "horizontal split three panes"
    #[test]
    fn horizontal_split_three_panes() {
        let layout = Layout::parse("120x24,0,0{40x24,0,0,1,40x24,40,0,2,40x24,80,0,3}").unwrap();
        assert_eq!(120, layout.width);
        assert_eq!(24, layout.height);
        let children = children(&layout, true);
        assert_eq!(3, children.len());
        assert_eq!(1, pane(&children[0]));
        assert_eq!(2, pane(&children[1]));
        assert_eq!(3, pane(&children[2]));
    }

    // upstream test: "nested horizontal in vertical"
    #[test]
    fn nested_horizontal_in_vertical() {
        let layout =
            Layout::parse("80x24,0,0[80x12,0,0,1,80x12,0,12{40x12,0,12,2,40x12,40,12,3}]")
                .unwrap();
        assert_eq!(80, layout.width);
        assert_eq!(24, layout.height);
        let vert = children(&layout, false);
        assert_eq!(2, vert.len());
        assert_eq!(1, pane(&vert[0]));
        let horiz = children(&vert[1], true);
        assert_eq!(2, horiz.len());
        assert_eq!(2, pane(&horiz[0]));
        assert_eq!(3, pane(&horiz[1]));
    }

    // upstream test: "nested vertical in horizontal"
    #[test]
    fn nested_vertical_in_horizontal() {
        let layout =
            Layout::parse("80x24,0,0{40x24,0,0,1,40x24,40,0[40x12,40,0,2,40x12,40,12,3]}")
                .unwrap();
        assert_eq!(80, layout.width);
        assert_eq!(24, layout.height);
        let horiz = children(&layout, true);
        assert_eq!(2, horiz.len());
        assert_eq!(1, pane(&horiz[0]));
        let vert = children(&horiz[1], false);
        assert_eq!(2, vert.len());
        assert_eq!(2, pane(&vert[0]));
        assert_eq!(3, pane(&vert[1]));
    }

    // upstream test: "deeply nested layout"
    #[test]
    fn deeply_nested_layout() {
        let layout =
            Layout::parse("80x24,0,0{40x24,0,0[40x12,0,0,1,40x12,0,12,2],40x24,40,0,3}")
                .unwrap();
        let horiz = children(&layout, true);
        assert_eq!(2, horiz.len());
        let vert = children(&horiz[0], false);
        assert_eq!(2, vert.len());
        assert_eq!(1, pane(&vert[0]));
        assert_eq!(2, pane(&vert[1]));
        assert_eq!(3, pane(&horiz[1]));
    }

    // upstream test: "syntax error empty string"
    #[test]
    fn syntax_error_empty_string() {
        assert_eq!(Err(ParseError::SyntaxError), Layout::parse(""));
    }
    // upstream test: "syntax error missing width"
    #[test]
    fn syntax_error_missing_width() {
        assert_eq!(Err(ParseError::SyntaxError), Layout::parse("x24,0,0,1"));
    }
    // upstream test: "syntax error missing height"
    #[test]
    fn syntax_error_missing_height() {
        assert_eq!(Err(ParseError::SyntaxError), Layout::parse("80x,0,0,1"));
    }
    // upstream test: "syntax error zero width"
    #[test]
    fn syntax_error_zero_width() {
        assert_eq!(Err(ParseError::SyntaxError), Layout::parse("0x24,0,0,1"));
    }
    // upstream test: "syntax error zero height"
    #[test]
    fn syntax_error_zero_height() {
        assert_eq!(Err(ParseError::SyntaxError), Layout::parse("80x0,0,0,1"));
    }
    // upstream test: "syntax error zero size child in split"
    #[test]
    fn syntax_error_zero_size_child_in_split() {
        assert_eq!(
            Err(ParseError::SyntaxError),
            Layout::parse("80x24,0,0{40x24,0,0,1,0x24,40,0,2}")
        );
        assert_eq!(
            Err(ParseError::SyntaxError),
            Layout::parse("80x24,0,0[80x12,0,0,1,80x0,0,13,2]")
        );
    }

    // upstream test: "parseWithChecksum zero size with valid checksum"
    #[test]
    fn parseWithChecksum_zero_size_with_valid_checksum() {
        let str = "83x44,0,0[83x22,0,0,0,0x21,0,23,2]";
        assert_eq!("52aa", Checksum::calculate(str).as_string());
        assert_eq!(
            Err(ParseError::SyntaxError),
            Layout::parse_with_checksum(&format!("52aa,{str}"))
        );
    }

    // upstream test: "syntax error missing x"
    #[test]
    fn syntax_error_missing_x() {
        assert_eq!(Err(ParseError::SyntaxError), Layout::parse("80x24,,0,1"));
    }
    // upstream test: "syntax error missing y"
    #[test]
    fn syntax_error_missing_y() {
        assert_eq!(Err(ParseError::SyntaxError), Layout::parse("80x24,0,,1"));
    }
    // upstream test: "syntax error missing pane id"
    #[test]
    fn syntax_error_missing_pane_id() {
        assert_eq!(Err(ParseError::SyntaxError), Layout::parse("80x24,0,0,"));
    }
    // upstream test: "syntax error non-numeric width"
    #[test]
    fn syntax_error_non_numeric_width() {
        assert_eq!(Err(ParseError::SyntaxError), Layout::parse("abcx24,0,0,1"));
    }
    // upstream test: "syntax error non-numeric pane id"
    #[test]
    fn syntax_error_non_numeric_pane_id() {
        assert_eq!(Err(ParseError::SyntaxError), Layout::parse("80x24,0,0,abc"));
    }
    // upstream test: "syntax error unclosed horizontal bracket"
    #[test]
    fn syntax_error_unclosed_horizontal_bracket() {
        assert_eq!(
            Err(ParseError::SyntaxError),
            Layout::parse("80x24,0,0{40x24,0,0,1")
        );
    }
    // upstream test: "syntax error unclosed vertical bracket"
    #[test]
    fn syntax_error_unclosed_vertical_bracket() {
        assert_eq!(
            Err(ParseError::SyntaxError),
            Layout::parse("80x24,0,0[40x24,0,0,1")
        );
    }
    // upstream test: "syntax error mismatched brackets"
    #[test]
    fn syntax_error_mismatched_brackets() {
        assert_eq!(
            Err(ParseError::SyntaxError),
            Layout::parse("80x24,0,0{40x24,0,0,1]")
        );
        assert_eq!(
            Err(ParseError::SyntaxError),
            Layout::parse("80x24,0,0[40x24,0,0,1}")
        );
    }
    // upstream test: "syntax error trailing data"
    #[test]
    fn syntax_error_trailing_data() {
        assert_eq!(
            Err(ParseError::SyntaxError),
            Layout::parse("80x24,0,0,1extra")
        );
    }
    // upstream test: "syntax error no x separator"
    #[test]
    fn syntax_error_no_x_separator() {
        assert_eq!(Err(ParseError::SyntaxError), Layout::parse("8024,0,0,1"));
    }
    // upstream test: "syntax error no content delimiter"
    #[test]
    fn syntax_error_no_content_delimiter() {
        assert_eq!(Err(ParseError::SyntaxError), Layout::parse("80x24,0,0"));
    }

    // upstream test: "parseWithChecksum valid"
    #[test]
    fn parseWithChecksum_valid() {
        let layout =
            Layout::parse_with_checksum("f8f9,80x24,0,0{40x24,0,0,1,40x24,40,0,2}").unwrap();
        assert_eq!(80, layout.width);
        assert_eq!(24, layout.height);
    }
    // upstream test: "parseWithChecksum mismatch"
    #[test]
    fn parseWithChecksum_mismatch() {
        assert_eq!(
            Err(ParseError::ChecksumMismatch),
            Layout::parse_with_checksum("0000,80x24,0,0{40x24,0,0,1,40x24,40,0,2}")
        );
    }
    // upstream test: "parseWithChecksum too short"
    #[test]
    fn parseWithChecksum_too_short() {
        assert_eq!(
            Err(ParseError::SyntaxError),
            Layout::parse_with_checksum("bb62")
        );
        assert_eq!(Err(ParseError::SyntaxError), Layout::parse_with_checksum(""));
    }
    // upstream test: "parseWithChecksum missing comma"
    #[test]
    fn parseWithChecksum_missing_comma() {
        assert_eq!(
            Err(ParseError::SyntaxError),
            Layout::parse_with_checksum("bb62x159x48,0,0")
        );
    }

    // upstream test: "checksum empty string"
    #[test]
    fn checksum_empty_string() {
        let checksum = Checksum::calculate("");
        assert_eq!(0, checksum.value());
        assert_eq!("0000", checksum.as_string());
    }
    // upstream test: "checksum single character"
    #[test]
    fn checksum_single_character() {
        let checksum = Checksum::calculate("A");
        assert_eq!(65, checksum.value());
        assert_eq!("0041", checksum.as_string());
    }
    // upstream test: "checksum two characters"
    #[test]
    fn checksum_two_characters() {
        let checksum = Checksum::calculate("AB");
        assert_eq!(32866, checksum.value());
        assert_eq!("8062", checksum.as_string());
    }
    // upstream test: "checksum simple layout"
    #[test]
    fn checksum_simple_layout() {
        assert_eq!("d962", Checksum::calculate("80x24,0,0,42").as_string());
    }
    // upstream test: "checksum horizontal split layout"
    #[test]
    fn checksum_horizontal_split_layout() {
        assert_eq!(
            "f8f9",
            Checksum::calculate("80x24,0,0{40x24,0,0,1,40x24,40,0,2}").as_string()
        );
    }
    // upstream test: "checksum asString zero padding"
    #[test]
    fn checksum_asString_zero_padding() {
        assert_eq!("000f", Checksum(0x000f).as_string());
    }
    // upstream test: "checksum asString all digits"
    #[test]
    fn checksum_asString_all_digits() {
        assert_eq!("1234", Checksum(0x1234).as_string());
    }
    // upstream test: "checksum asString with letters"
    #[test]
    fn checksum_asString_with_letters() {
        assert_eq!("abcd", Checksum(0xabcd).as_string());
    }
    // upstream test: "checksum asString max value"
    #[test]
    fn checksum_asString_max_value() {
        assert_eq!("ffff", Checksum(0xffff).as_string());
    }
    // upstream test: "checksum wraparound"
    #[test]
    fn checksum_wraparound() {
        assert_eq!("03fc", Checksum::calculate_bytes(&[0xff; 8]).as_string());
    }
    // upstream test: "checksum deterministic"
    #[test]
    fn checksum_deterministic() {
        let str = "159x48,0,0{79x48,0,0,79x48,80,0}";
        assert_eq!(Checksum::calculate(str), Checksum::calculate(str));
    }
    // upstream test: "checksum different inputs different outputs"
    #[test]
    fn checksum_different_inputs_different_outputs() {
        assert_ne!(
            Checksum::calculate("80x24,0,0,1").value(),
            Checksum::calculate("80x24,0,0,2").value()
        );
    }
    // upstream test: "checksum known tmux layout bb62"
    #[test]
    fn checksum_known_tmux_layout_bb62() {
        assert_eq!(
            "bb62",
            Checksum::calculate("159x48,0,0{79x48,0,0,79x48,80,0}").as_string()
        );
    }
}
