// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/Terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! 1:1 ports of upstream `Terminal.zig:14000-15999` test blocks (T-0163e).
//! Test names mirror the upstream names in snake_case; every case, input and
//! expected value is the upstream one.

use super::*;
use crate::page::Point;
use crate::stream::ansi::ProtectedMode;

fn active(x: u32, y: u32) -> Point {
    Point::Active(Coordinate {
        x: x as CellCountInt,
        y,
    })
}

fn screen(x: u32, y: u32) -> Point {
    Point::Screen(Coordinate {
        x: x as CellCountInt,
        y,
    })
}

fn t(cols: usize, rows: usize) -> TerminalModel {
    TerminalModel::new(cols, rows).unwrap()
}

fn red() -> Rgb {
    Rgb {
        r: 0xFF,
        g: 0,
        b: 0,
    }
}

// ---- insertBlanks (Terminal.zig:14007-14397) -------------------------------

// upstream test: "Terminal: insertBlanks more than size" (14007)
#[test]
fn Terminal_insertBlanks_more_than_size() {
    let mut t = t(3, 2);
    for c in "ABC".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(1, 1);
    t.clear_dirty();
    t.insert_blanks(5);
    assert!(t.is_dirty(active(0, 0)));
    assert_eq!("", t.plain_string());
}

// upstream test: "Terminal: insertBlanks no scroll region, fits" (14031)
#[test]
fn Terminal_insertBlanks_no_scroll_region_fits() {
    let mut t = t(10, 10);
    for c in "ABC".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(1, 1);
    t.clear_dirty();
    t.insert_blanks(2);
    assert!(t.is_dirty(active(0, 0)));
    assert_eq!("  ABC", t.plain_string());
}

// upstream test: "Terminal: insertBlanks preserves background sgr" (14051)
#[test]
fn Terminal_insertBlanks_preserves_background_sgr() {
    let mut t = t(10, 10);
    for c in "ABC".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(1, 1);
    t.set_attribute(Attribute::DirectColorBg(red()));
    t.insert_blanks(2);
    assert_eq!("  ABC", t.plain_string());
    let cell = &t.grid[0].cells[0];
    assert_eq!(ContentTag::BgRgb, cell.tag);
    assert_eq!(Some(red()), cell.style.bg);
}

// upstream test: "Terminal: insertBlanks shift off screen" (14082)
#[test]
fn Terminal_insertBlanks_shift_off_screen() {
    let mut t = t(5, 10);
    for c in "  ABC".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(1, 3);
    t.clear_dirty();
    t.insert_blanks(2);
    assert!(t.is_dirty(active(0, 0)));
    t.print('X' as u32).unwrap();
    assert_eq!("  X A", t.plain_string());
}

// upstream test: "Terminal: insertBlanks split multi-cell character" (14102)
#[test]
fn Terminal_insertBlanks_split_multi_cell_character() {
    let mut t = t(5, 10);
    for c in "123".chars() {
        t.print(c as u32).unwrap();
    }
    t.print(0x6A4B).unwrap(); // 橋
    t.set_cursor_pos(1, 1);
    t.clear_dirty();
    t.insert_blanks(1);
    assert!(t.is_dirty(active(0, 0)));
    assert_eq!(" 123", t.plain_string());
}

// upstream test: "Terminal: insertBlanks inside left/right scroll region" (14122)
#[test]
fn Terminal_insertBlanks_inside_left_right_scroll_region() {
    let mut t = t(10, 10);
    t.scrolling_region.left = 2;
    t.scrolling_region.right = 4;
    t.set_cursor_pos(1, 3);
    for c in "ABC".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(1, 3);
    t.clear_dirty();
    t.insert_blanks(2);
    assert!(t.is_dirty(active(0, 0)));
    t.print('X' as u32).unwrap();
    assert_eq!("  X A", t.plain_string());
}

// upstream test: "Terminal: insertBlanks outside left/right scroll region" (14146)
#[test]
fn Terminal_insertBlanks_outside_left_right_scroll_region() {
    let mut t = t(6, 10);
    t.set_cursor_pos(1, 4);
    for c in "ABC".chars() {
        t.print(c as u32).unwrap();
    }
    t.scrolling_region.left = 2;
    t.scrolling_region.right = 4;
    assert!(t.cursor.pending_wrap);
    t.clear_dirty();
    t.insert_blanks(2);
    assert!(!t.is_dirty(active(0, 0)));
    assert!(!t.cursor.pending_wrap);
    t.print('X' as u32).unwrap();
    assert_eq!("   ABX", t.plain_string());
}

// upstream test: "Terminal: insertBlanks left/right scroll region large count" (14170)
#[test]
fn Terminal_insertBlanks_left_right_scroll_region_large_count() {
    let mut t = t(10, 10);
    t.modes.origin = true;
    t.modes.enable_left_and_right_margin = true;
    t.set_left_and_right_margin(3, 5);
    t.set_cursor_pos(1, 1);
    t.clear_dirty();
    t.insert_blanks(140);
    assert!(t.is_dirty(active(0, 0)));
    t.print('X' as u32).unwrap();
    assert_eq!("  X", t.plain_string());
}

// upstream test: "Terminal: insertBlanks deleting graphemes" (14192)
#[test]
fn Terminal_insertBlanks_deleting_graphemes() {
    let mut t = t(5, 5);
    t.modes.grapheme_cluster = true;
    t.print_string("ABC");
    for cp in [0x1F468, 0x200D, 0x1F469, 0x200D, 0x1F467] {
        t.print(cp).unwrap();
    }
    assert_eq!(1, t.grapheme_count_page());
    t.set_cursor_pos(1, 1);
    t.clear_dirty();
    t.insert_blanks(4);
    assert!(t.is_dirty(active(0, 0)));
    assert_eq!("    A", t.plain_string());
    assert_eq!(0, t.grapheme_count_page());
}

// upstream test: "Terminal: insertBlanks shift graphemes" (14229)
#[test]
fn Terminal_insertBlanks_shift_graphemes() {
    let mut t = t(5, 5);
    t.modes.grapheme_cluster = true;
    t.print_string("A");
    for cp in [0x1F468, 0x200D, 0x1F469, 0x200D, 0x1F467] {
        t.print(cp).unwrap();
    }
    assert_eq!(1, t.grapheme_count_page());
    t.set_cursor_pos(1, 1);
    t.clear_dirty();
    t.insert_blanks(1);
    assert!(t.is_dirty(active(0, 0)));
    assert_eq!(" A👨‍👩‍👧", t.plain_string());
    assert_eq!(1, t.grapheme_count_page());
}

// upstream test: "Terminal: insertBlanks split multi-cell character from tail" (14266)
#[test]
fn Terminal_insertBlanks_split_multi_cell_character_from_tail() {
    let mut t = t(5, 10);
    t.print_string("橋123");
    t.set_cursor_pos(1, 2);
    t.insert_blanks(1);
    assert_eq!("   12", t.plain_string());
}

// upstream test: "Terminal: insertBlanks shifts hyperlinks" (14283)
#[test]
fn Terminal_insertBlanks_shifts_hyperlinks() {
    let mut t = t(10, 2);
    t.start_hyperlink("http://example.com", None);
    t.print_string("ABC");
    t.set_cursor_pos(1, 1);
    t.insert_blanks(2);
    assert_eq!("  ABC", t.plain_string());
    for x in 2..5 {
        assert!(t.grid[0].cells[x].hyperlink > 0);
        assert_eq!(Some(1), t.lookup_hyperlink(x, 0));
    }
    for x in 0..2 {
        assert_eq!(0, t.grid[0].cells[x].hyperlink);
        assert_eq!(None, t.lookup_hyperlink(x, 0));
    }
}

// upstream test: "Terminal: insertBlanks pushes hyperlink off end completely" (14333)
#[test]
fn Terminal_insertBlanks_pushes_hyperlink_off_end_completely() {
    let mut t = t(3, 2);
    t.start_hyperlink("http://example.com", None);
    t.print_string("ABC");
    t.set_cursor_pos(1, 1);
    t.insert_blanks(3);
    assert_eq!("", t.plain_string());
    for x in 0..3 {
        assert_eq!(0, t.grid[0].cells[x].hyperlink);
        assert_eq!(None, t.lookup_hyperlink(x, 0));
    }
}

// upstream test: "Terminal: insertBlanks wide char straddling right margin" (14364)
#[test]
fn Terminal_insertBlanks_wide_char_straddling_right_margin() {
    let mut t = t(10, 5);
    t.set_cursor_pos(1, 1);
    for c in "ABCD".chars() {
        t.print(c as u32).unwrap();
    }
    t.print(0x6A4B).unwrap();
    t.scrolling_region.right = 4;
    t.set_cursor_pos(1, 3);
    t.insert_blanks(1);
    assert_eq!("AB CD", t.plain_string());
}

// upstream test: "Terminal: insertBlanks wide char spacer_tail orphaned beyond right margin" (14399)
#[test]
fn Terminal_insertBlanks_wide_char_spacer_tail_orphaned_beyond_right_margin() {
    let mut t = t(10, 5);
    for _ in 0..5 {
        t.print(0x4E2D).unwrap();
    }
    t.modes.enable_left_and_right_margin = true;
    t.set_left_and_right_margin(1, 9);
    t.print('a' as u32).unwrap();
    t.insert_blanks(8);
    assert_eq!("a", t.plain_string());
}

// ---- insert mode (Terminal.zig:14437-14542) --------------------------------

// upstream test: "Terminal: insert mode with space" (14437)
#[test]
fn Terminal_insert_mode_with_space() {
    let mut t = t(10, 2);
    for c in "hello".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(1, 2);
    t.modes.insert = true;
    t.print('X' as u32).unwrap();
    assert_eq!("hXello", t.plain_string());
}

// upstream test: "Terminal: insert mode doesn't wrap pushed characters" (14455)
#[test]
fn Terminal_insert_mode_doesnt_wrap_pushed_characters() {
    let mut t = t(5, 2);
    for c in "hello".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(1, 2);
    t.modes.insert = true;
    t.print('X' as u32).unwrap();
    assert_eq!("hXell", t.plain_string());
}

// upstream test: "Terminal: insert mode does nothing at the end of the line" (14473)
#[test]
fn Terminal_insert_mode_does_nothing_at_the_end_of_the_line() {
    let mut t = t(5, 2);
    for c in "hello".chars() {
        t.print(c as u32).unwrap();
    }
    t.modes.insert = true;
    t.print('X' as u32).unwrap();
    assert_eq!("hello\nX", t.plain_string());
}

// upstream test: "Terminal: insert mode with wide characters" (14490)
#[test]
fn Terminal_insert_mode_with_wide_characters() {
    let mut t = t(5, 2);
    for c in "hello".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(1, 2);
    t.modes.insert = true;
    t.print(0x1F600).unwrap();
    assert_eq!("h😀el", t.plain_string());
}

// upstream test: "Terminal: insert mode with wide characters at end" (14508)
#[test]
fn Terminal_insert_mode_with_wide_characters_at_end() {
    let mut t = t(5, 2);
    for c in "well".chars() {
        t.print(c as u32).unwrap();
    }
    t.modes.insert = true;
    t.print(0x1F600).unwrap();
    assert_eq!("well\n😀", t.plain_string());
}

// upstream test: "Terminal: insert mode pushing off wide character" (14525)
#[test]
fn Terminal_insert_mode_pushing_off_wide_character() {
    let mut t = t(5, 2);
    for c in "123".chars() {
        t.print(c as u32).unwrap();
    }
    t.print(0x1F600).unwrap();
    t.modes.insert = true;
    t.set_cursor_pos(1, 1);
    t.print('X' as u32).unwrap();
    assert_eq!("X123", t.plain_string());
}

// ---- deleteChars (Terminal.zig:14544-15072) --------------------------------

// upstream test: "Terminal: deleteChars" (14544)
#[test]
fn Terminal_deleteChars() {
    let mut t = t(5, 5);
    for c in "ABCDE".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(1, 2);
    t.clear_dirty();
    t.delete_chars(2);
    assert!(t.is_dirty(active(0, 0)));
    assert_eq!("ADE", t.plain_string());
}

// upstream test: "Terminal: deleteChars zero count" (14564)
#[test]
fn Terminal_deleteChars_zero_count() {
    let mut t = t(5, 5);
    for c in "ABCDE".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(1, 2);
    t.clear_dirty();
    t.delete_chars(0);
    assert!(!t.is_dirty(active(0, 0)));
    assert_eq!("ABCDE", t.plain_string());
}

// upstream test: "Terminal: deleteChars more than half" (14584)
#[test]
fn Terminal_deleteChars_more_than_half() {
    let mut t = t(5, 5);
    for c in "ABCDE".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(1, 2);
    t.clear_dirty();
    t.delete_chars(3);
    assert!(t.is_dirty(active(0, 0)));
    assert_eq!("AE", t.plain_string());
}

// upstream test: "Terminal: deleteChars more than line width" (14604)
#[test]
fn Terminal_deleteChars_more_than_line_width() {
    let mut t = t(5, 5);
    for c in "ABCDE".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(1, 2);
    t.clear_dirty();
    t.delete_chars(10);
    assert!(t.is_dirty(active(0, 0)));
    assert_eq!("A", t.plain_string());
}

// upstream test: "Terminal: deleteChars should shift left" (14624)
#[test]
fn Terminal_deleteChars_should_shift_left() {
    let mut t = t(5, 5);
    for c in "ABCDE".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(1, 2);
    t.clear_dirty();
    t.delete_chars(1);
    assert!(t.is_dirty(active(0, 0)));
    assert_eq!("ACDE", t.plain_string());
}

// upstream test: "Terminal: deleteChars resets pending wrap" (14644)
#[test]
fn Terminal_deleteChars_resets_pending_wrap() {
    let mut t = t(5, 5);
    for c in "ABCDE".chars() {
        t.print(c as u32).unwrap();
    }
    assert!(t.cursor.pending_wrap);
    t.delete_chars(1);
    assert!(!t.cursor.pending_wrap);
    t.print('X' as u32).unwrap();
    assert_eq!("ABCDX", t.plain_string());
}

// upstream test: "Terminal: deleteChars resets wrap" (14663)
#[test]
fn Terminal_deleteChars_resets_wrap() {
    let mut t = t(5, 5);
    for c in "ABCDE123".chars() {
        t.print(c as u32).unwrap();
    }
    assert!(t.grid[0].wrap);
    t.set_cursor_pos(1, 1);
    t.delete_chars(1);
    assert!(!t.grid[0].wrap);
    t.print('X' as u32).unwrap();
    assert_eq!("XCDE\n123", t.plain_string());
}

// upstream test: "Terminal: deleteChars simple operation" (14693)
#[test]
fn Terminal_deleteChars_simple_operation() {
    let mut t = t(10, 10);
    t.print_string("ABC123");
    t.set_cursor_pos(1, 3);
    t.clear_dirty();
    t.delete_chars(2);
    assert!(t.is_dirty(active(0, 0)));
    assert_eq!("AB23", t.plain_string());
}

// upstream test: "Terminal: deleteChars preserves background sgr" (14713)
#[test]
fn Terminal_deleteChars_preserves_background_sgr() {
    let mut t = t(10, 10);
    for c in "ABC123".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(1, 3);
    t.set_attribute(Attribute::DirectColorBg(red()));
    t.delete_chars(2);
    assert_eq!("AB23", t.plain_string());
    for x in 8..10 {
        let cell = &t.grid[0].cells[x];
        assert_eq!(ContentTag::BgRgb, cell.tag);
        assert_eq!(Some(red()), cell.style.bg);
    }
}

// upstream test: "Terminal: deleteChars outside scroll region" (14747)
#[test]
fn Terminal_deleteChars_outside_scroll_region() {
    let mut t = t(6, 10);
    t.print_string("ABC123");
    t.scrolling_region.left = 2;
    t.scrolling_region.right = 4;
    assert!(t.cursor.pending_wrap);
    t.clear_dirty();
    t.delete_chars(2);
    assert!(!t.is_dirty(active(0, 0)));
    assert!(t.cursor.pending_wrap);
    assert_eq!("ABC123", t.plain_string());
}

// upstream test: "Terminal: deleteChars inside scroll region" (14769)
#[test]
fn Terminal_deleteChars_inside_scroll_region() {
    let mut t = t(6, 10);
    t.print_string("ABC123");
    t.scrolling_region.left = 2;
    t.scrolling_region.right = 4;
    t.set_cursor_pos(1, 4);
    t.clear_dirty();
    t.delete_chars(1);
    assert!(t.is_dirty(active(0, 0)));
    assert_eq!("ABC2 3", t.plain_string());
}

// upstream test: "Terminal: deleteChars split wide character from spacer tail" (14791)
#[test]
fn Terminal_deleteChars_split_wide_character_from_spacer_tail() {
    let mut t = t(6, 10);
    t.print_string("A橋123");
    t.set_cursor_pos(1, 3);
    t.delete_chars(1);
    assert_eq!("A 123", t.plain_string());
}

// upstream test: "Terminal: deleteChars split wide character from wide" (14808)
#[test]
fn Terminal_deleteChars_split_wide_character_from_wide() {
    let mut t = t(6, 10);
    t.print_string("橋123");
    t.set_cursor_pos(1, 1);
    t.delete_chars(1);
    assert_eq!(0, t.grid[0].cells[0].cp);
    assert_eq!(Wide::Narrow, t.grid[0].cells[0].wide);
    assert_eq!('1' as u32, t.grid[0].cells[1].cp);
    assert_eq!(Wide::Narrow, t.grid[0].cells[1].wide);
}

// upstream test: "Terminal: deleteChars split wide character from end" (14832)
#[test]
fn Terminal_deleteChars_split_wide_character_from_end() {
    let mut t = t(6, 10);
    t.print_string("A橋123");
    t.set_cursor_pos(1, 1);
    t.delete_chars(1);
    assert_eq!(0x6A4B, t.grid[0].cells[0].cp);
    assert_eq!(Wide::Wide, t.grid[0].cells[0].wide);
    assert_eq!(0, t.grid[0].cells[1].cp);
    assert_eq!(Wide::SpacerTail, t.grid[0].cells[1].wide);
}

// upstream test: "Terminal: deleteChars with a spacer head at the end" (14856)
#[test]
fn Terminal_deleteChars_with_a_spacer_head_at_the_end() {
    let mut t = t(5, 10);
    t.print_string("0123橋123");
    assert_eq!(Wide::SpacerHead, t.grid[0].cells[4].wide);
    assert!(t.grid[0].wrap);
    t.set_cursor_pos(1, 1);
    t.delete_chars(1);
    assert_eq!(0, t.grid[0].cells[3].cp);
    assert_eq!(Wide::Narrow, t.grid[0].cells[3].wide);
}

// upstream test: "Terminal: deleteChars split wide character tail" (14882)
#[test]
fn Terminal_deleteChars_split_wide_character_tail() {
    let mut t = t(5, 10);
    t.set_cursor_pos(1, t.cols - 1);
    t.print(0x6A4B).unwrap();
    t.carriage_return();
    t.delete_chars(t.cols - 1);
    t.print('0' as u32).unwrap();
    assert_eq!("0", t.plain_string());
}

// upstream test: "Terminal: deleteChars wide char boundary conditions" (14901)
#[test]
fn Terminal_deleteChars_wide_char_boundary_conditions() {
    let mut t = t(8, 1);
    t.print_string("😀a😀b😀");
    assert_eq!("😀a😀b😀", t.plain_string());
    t.set_cursor_pos(1, 2);
    t.delete_chars(3);
    t.assert_integrity();
    assert_eq!("  b😀", t.plain_string());
}

// upstream test: "Terminal: deleteChars wide char wrap boundary conditions" (14966)
#[test]
fn Terminal_deleteChars_wide_char_wrap_boundary_conditions() {
    let mut t = t(8, 3);
    t.print_string(".......😀abcde😀......");
    assert_eq!(".......\n😀abcde\n😀......", t.plain_string());
    assert_eq!(".......😀abcde😀......", t.plain_string_unwrapped());
    t.set_cursor_pos(2, 2);
    t.clear_dirty();
    t.delete_chars(3);
    t.assert_integrity();
    assert!(t.is_dirty(screen(0, 0)));
    assert!(t.is_dirty(screen(0, 1)));
    assert!(!t.is_dirty(screen(0, 2)));
    assert_eq!(".......\n cde\n😀......", t.plain_string());
    assert_eq!(".......  cde\n😀......", t.plain_string_unwrapped());
}

// upstream test: "Terminal: deleteChars wide char across right margin" (15030)
#[test]
fn Terminal_deleteChars_wide_char_across_right_margin() {
    let mut t = t(8, 3);
    t.print_string("123456橋");
    t.modes.enable_left_and_right_margin = true;
    t.set_left_and_right_margin(2, 7);
    assert_eq!("123456橋", t.plain_string());
    t.set_cursor_pos(1, 2);
    t.delete_chars(1);
    t.assert_integrity();
    assert_eq!("13456", t.plain_string());
}

// ---- insertColumns / deleteColumns / indexes (15074-15277) ------------------

// upstream test: "Terminal: insertColumns" (15074)
#[test]
fn Terminal_insertColumns() {
    let mut t = t(8, 3);
    t.print_string("abcdefg\nABCDEFG\nzyxwvut").unwrap();
    t.set_cursor_pos(2, 2);
    t.insert_columns(2);
    assert_eq!(1, t.cursor.x);
    assert_eq!(1, t.cursor.y);
    assert_eq!("a  bcdef\nA  BCDEF\nz  yxwvu", t.plain_string());
}

// upstream test: "Terminal: insertColumns with margins" (15093)
#[test]
fn Terminal_insertColumns_with_margins() {
    let mut t = t(8, 4);
    t.print_string("abcdefg\nABCDEFG\nzyxwvut\nZYXWVUT")
        .unwrap();
    t.modes.enable_left_and_right_margin = true;
    t.set_left_and_right_margin(2, 5);
    t.set_top_and_bottom_margin(2, 3);
    t.set_cursor_pos(2, 3);
    t.insert_columns(1);
    assert_eq!("abcdefg\nAB CDFG\nzy xwut\nZYXWVUT", t.plain_string());
}

// upstream test: "Terminal: insertColumns outside scrolling region" (15113)
#[test]
fn Terminal_insertColumns_outside_scrolling_region() {
    let mut t = t(8, 4);
    t.print_string("abcdefg\nABCDEFG").unwrap();
    t.modes.enable_left_and_right_margin = true;
    t.set_left_and_right_margin(2, 5);
    t.set_cursor_pos(1, 1);
    t.insert_columns(10);
    t.set_top_and_bottom_margin(3, 4);
    t.set_cursor_pos(1, 3);
    t.insert_columns(10);
    assert_eq!("abcdefg\nABCDEFG", t.plain_string());
}

// upstream test: "Terminal: deleteColumns" (15135)
#[test]
fn Terminal_deleteColumns() {
    let mut t = t(8, 3);
    t.print_string("abcdefg\nABCDEFG\nzyxwvut").unwrap();
    t.set_cursor_pos(2, 2);
    t.delete_columns(2);
    assert_eq!(1, t.cursor.x);
    assert_eq!(1, t.cursor.y);
    assert_eq!("adefg\nADEFG\nzwvut", t.plain_string());
}

// upstream test: "Terminal: deleteColumns with margins" (15154)
#[test]
fn Terminal_deleteColumns_with_margins() {
    let mut t = t(8, 4);
    t.print_string("abcdefg\nABCDEFG\nzyxwvut\nZYXWVUT")
        .unwrap();
    t.modes.enable_left_and_right_margin = true;
    t.set_left_and_right_margin(2, 5);
    t.set_top_and_bottom_margin(2, 3);
    t.set_cursor_pos(2, 3);
    t.delete_columns(99);
    assert_eq!("abcdefg\nAB   FG\nzy   ut\nZYXWVUT", t.plain_string());
}

// upstream test: "Terminal: backIndex moves cursor left" (15174)
#[test]
fn Terminal_backIndex_moves_cursor_left() {
    let mut t = t(8, 3);
    t.set_cursor_pos(2, 5);
    t.back_index();
    assert_eq!(3, t.cursor.x);
    assert_eq!(1, t.cursor.y);
    t.modes.enable_left_and_right_margin = true;
    t.set_left_and_right_margin(3, 5);
    t.set_cursor_pos(1, 2);
    t.back_index();
    assert_eq!(0, t.cursor.x);
    t.back_index();
    assert_eq!(0, t.cursor.x);
}

// upstream test: "Terminal: backIndex scrolls at left margin" (15195)
#[test]
fn Terminal_backIndex_scrolls_at_left_margin() {
    let mut t = t(8, 5);
    t.print_string(" abcde\n fghij\n klmno\n pqrst\n uvwxy")
        .unwrap();
    t.modes.enable_left_and_right_margin = true;
    t.set_left_and_right_margin(3, 5);
    t.set_top_and_bottom_margin(2, 4);
    t.set_cursor_pos(3, 3);
    t.back_index();
    assert_eq!(2, t.cursor.x);
    assert_eq!(2, t.cursor.y);
    assert_eq!(" abcde\n f ghj\n k lmo\n p qrt\n uvwxy", t.plain_string());
}

// upstream test: "Terminal: forwardIndex moves cursor right" (15217)
#[test]
fn Terminal_forwardIndex_moves_cursor_right() {
    let mut t = t(8, 3);
    t.set_cursor_pos(2, 5);
    t.forward_index();
    assert_eq!(5, t.cursor.x);
    assert_eq!(1, t.cursor.y);
    t.modes.enable_left_and_right_margin = true;
    t.set_left_and_right_margin(3, 5);
    t.set_cursor_pos(1, 7);
    t.forward_index();
    assert_eq!(7, t.cursor.x);
    t.forward_index();
    assert_eq!(7, t.cursor.x);
}

// upstream test: "Terminal: forwardIndex scrolls at right margin" (15238)
#[test]
fn Terminal_forwardIndex_scrolls_at_right_margin() {
    let mut t = t(8, 5);
    t.print_string(" abcde\n fghij\n klmno\n pqrst\n uvwxy")
        .unwrap();
    t.modes.enable_left_and_right_margin = true;
    t.set_left_and_right_margin(3, 5);
    t.set_top_and_bottom_margin(2, 4);
    t.set_cursor_pos(3, 5);
    t.forward_index();
    assert_eq!(4, t.cursor.x);
    assert_eq!(2, t.cursor.y);
    assert_eq!(" abcde\n fhi j\n kmn o\n prs t\n uvwxy", t.plain_string());
}

// upstream test: "Terminal: forwardIndex scrolls whole screen at right edge" (15260)
#[test]
fn Terminal_forwardIndex_scrolls_whole_screen_at_right_edge() {
    let mut t = t(4, 2);
    t.print_string("abcd").unwrap();
    assert!(t.cursor.pending_wrap);
    t.forward_index();
    assert!(!t.cursor.pending_wrap);
    assert_eq!(3, t.cursor.x);
    assert_eq!("bcd", t.plain_string());
}

// ---- save / restore / protected mode (15279-15483) --------------------------

// upstream test: "Terminal: saveCursor" (15279)
#[test]
fn Terminal_saveCursor() {
    let mut t = t(3, 3);
    t.set_attribute(Attribute::Bold).unwrap();
    t.cursor.gr = 3;
    t.modes.origin = true;
    t.save_cursor();
    t.cursor.gr = 0;
    t.set_attribute(Attribute::Unset).unwrap();
    t.modes.origin = false;
    t.restore_cursor();
    assert!(t.cursor.style.bold);
    assert_eq!(3, t.cursor.gr);
    assert!(t.modes.origin);
}

// upstream test: "Terminal: saveCursor position" (15298)
#[test]
fn Terminal_saveCursor_position() {
    let mut t = t(10, 5);
    t.set_cursor_pos(1, 5);
    t.print('A' as u32).unwrap();
    t.save_cursor();
    t.set_cursor_pos(1, 1);
    t.print('B' as u32).unwrap();
    t.restore_cursor();
    t.print('X' as u32).unwrap();
    assert_eq!("B   AX", t.plain_string());
}

// upstream test: "Terminal: saveCursor pending wrap state" (15319)
#[test]
fn Terminal_saveCursor_pending_wrap_state() {
    let mut t = t(5, 5);
    t.set_cursor_pos(1, 5);
    t.print('A' as u32).unwrap();
    t.save_cursor();
    t.set_cursor_pos(1, 1);
    t.print('B' as u32).unwrap();
    t.restore_cursor();
    t.print('X' as u32).unwrap();
    assert_eq!("B   A\nX", t.plain_string());
}

// upstream test: "Terminal: saveCursor origin mode" (15340)
#[test]
fn Terminal_saveCursor_origin_mode() {
    let mut t = t(10, 5);
    t.modes.origin = true;
    t.save_cursor();
    t.modes.enable_left_and_right_margin = true;
    t.set_left_and_right_margin(3, 5);
    t.set_top_and_bottom_margin(2, 4);
    t.restore_cursor();
    t.print('X' as u32).unwrap();
    assert_eq!("X", t.plain_string());
}

// upstream test: "Terminal: saveCursor resize" (15361)
#[test]
fn Terminal_saveCursor_resize() {
    let mut t = t(10, 5);
    t.set_cursor_pos(1, 10);
    t.save_cursor();
    t.resize(5, 5);
    t.restore_cursor();
    t.print('X' as u32).unwrap();
    assert_eq!("    X", t.plain_string());
}

// upstream test: "Terminal: saveCursor protected pen" (15380)
#[test]
fn Terminal_saveCursor_protected_pen() {
    let mut t = t(10, 5);
    t.set_protected_mode(ProtectedMode::Iso);
    assert!(t.cursor.protected);
    t.set_cursor_pos(1, 10);
    t.save_cursor();
    t.set_protected_mode(ProtectedMode::Off);
    assert!(!t.cursor.protected);
    t.restore_cursor();
    assert!(t.cursor.protected);
}

// upstream test: "Terminal: saveCursor doesn't modify hyperlink state" (15396)
#[test]
fn Terminal_saveCursor_doesnt_modify_hyperlink_state() {
    let mut t = t(3, 3);
    t.start_hyperlink("http://example.com", None);
    let id = t.cursor.hyperlink_id;
    t.save_cursor();
    assert_eq!(id, t.cursor.hyperlink_id);
    t.restore_cursor();
    assert_eq!(id, t.cursor.hyperlink_id);
}

// upstream test: "Terminal: restoreCursor uses default style on OutOfSpace" (15410)
#[test]
fn Terminal_restoreCursor_uses_default_style_on_OutOfSpace() {
    let mut t = t(10, 1);
    t.set_attribute(Attribute::Bold).unwrap();
    t.save_cursor();
    t.set_attribute(Attribute::Unset).unwrap();
    assert!(!t.cursor.style.bold);
    t.fail_style_update = true;
    t.restore_cursor();
    assert!(!t.cursor.style.bold);
    assert_eq!(StyleState::default(), t.cursor.style);
}

// upstream test: "Terminal: setProtectedMode" (15468)
#[test]
fn Terminal_setProtectedMode() {
    let mut t = t(3, 3);
    assert!(!t.cursor.protected);
    t.set_protected_mode(ProtectedMode::Off);
    assert!(!t.cursor.protected);
    t.set_protected_mode(ProtectedMode::Iso);
    assert!(t.cursor.protected);
    t.set_protected_mode(ProtectedMode::Dec);
    assert!(t.cursor.protected);
    t.set_protected_mode(ProtectedMode::Off);
    assert!(!t.cursor.protected);
}

// ---- eraseLine (15485-16011) ------------------------------------------------

// upstream test: "Terminal: eraseLine simple erase right" (15485)
#[test]
fn Terminal_eraseLine_simple_erase_right() {
    let mut t = t(5, 5);
    for c in "ABCDE".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(1, 3);
    t.clear_dirty();
    t.erase_line(EraseLine::Right, false);
    assert!(t.is_dirty(active(0, 0)));
    assert_eq!("AB", t.plain_string());
}

// upstream test: "Terminal: eraseLine resets pending wrap" (15504)
#[test]
fn Terminal_eraseLine_resets_pending_wrap() {
    let mut t = t(5, 5);
    for c in "ABCDE".chars() {
        t.print(c as u32).unwrap();
    }
    assert!(t.cursor.pending_wrap);
    t.erase_line(EraseLine::Right, false);
    assert!(!t.cursor.pending_wrap);
    t.print('B' as u32).unwrap();
    assert_eq!("ABCDB", t.plain_string());
}

// upstream test: "Terminal: eraseLine resets wrap" (15523)
#[test]
fn Terminal_eraseLine_resets_wrap() {
    let mut t = t(5, 5);
    for c in "ABCDE123".chars() {
        t.print(c as u32).unwrap();
    }
    assert!(t.grid[0].wrap);
    t.set_cursor_pos(1, 1);
    t.erase_line(EraseLine::Right, false);
    assert!(!t.grid[0].wrap);
    t.print('X' as u32).unwrap();
    assert_eq!("X\n123", t.plain_string());
}

// upstream test: "Terminal: eraseLine right preserves background sgr" (15551)
#[test]
fn Terminal_eraseLine_right_preserves_background_sgr() {
    let mut t = t(5, 5);
    for c in "ABCDE".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(1, 2);
    t.set_attribute(Attribute::DirectColorBg(red())).unwrap();
    t.erase_line(EraseLine::Right, false);
    assert_eq!("A", t.plain_string());
    for x in 1..5 {
        let cell = &t.grid[0].cells[x];
        assert_eq!(ContentTag::BgRgb, cell.tag);
        assert_eq!(Some(red()), cell.style.bg);
    }
}

// upstream test: "Terminal: eraseLine right wide character" (15585)
#[test]
fn Terminal_eraseLine_right_wide_character() {
    let mut t = t(10, 5);
    for c in "AB".chars() {
        t.print(c as u32).unwrap();
    }
    t.print(0x6A4B).unwrap();
    for c in "DE".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(1, 4);
    t.clear_dirty();
    t.erase_line(EraseLine::Right, false);
    assert!(t.is_dirty(active(0, 0)));
    assert_eq!("AB", t.plain_string());
}

// upstream test: "Terminal: eraseLine right protected attributes respected with iso" (15606)
#[test]
fn Terminal_eraseLine_right_protected_attributes_respected_with_iso() {
    let mut t = t(5, 5);
    t.set_protected_mode(ProtectedMode::Iso);
    for c in "ABC".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(1, 1);
    t.clear_dirty();
    t.erase_line(EraseLine::Right, false);
    assert!(t.is_dirty(active(0, 0)));
    assert_eq!("ABC", t.plain_string());
}

// upstream test: "Terminal: eraseLine right protected attributes ignored with dec most recent" (15626)
#[test]
fn Terminal_eraseLine_right_protected_attributes_ignored_with_dec_most_recent() {
    let mut t = t(5, 5);
    t.set_protected_mode(ProtectedMode::Iso);
    for c in "ABC".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_protected_mode(ProtectedMode::Dec);
    t.set_protected_mode(ProtectedMode::Off);
    t.set_cursor_pos(1, 2);
    t.clear_dirty();
    t.erase_line(EraseLine::Right, false);
    assert!(t.is_dirty(active(0, 0)));
    assert_eq!("A", t.plain_string());
}

// upstream test: "Terminal: eraseLine right protected attributes ignored with dec set" (15648)
#[test]
fn Terminal_eraseLine_right_protected_attributes_ignored_with_dec_set() {
    let mut t = t(5, 5);
    t.set_protected_mode(ProtectedMode::Dec);
    for c in "ABC".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(1, 2);
    t.clear_dirty();
    t.erase_line(EraseLine::Right, false);
    assert!(t.is_dirty(active(0, 0)));
    assert_eq!("A", t.plain_string());
}

// upstream test: "Terminal: eraseLine right protected requested" (15668)
#[test]
fn Terminal_eraseLine_right_protected_requested() {
    let mut t = t(10, 5);
    for c in "12345678".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(t.cursor.y + 1, 6);
    t.set_protected_mode(ProtectedMode::Dec);
    t.print('X' as u32).unwrap();
    t.set_cursor_pos(t.cursor.y + 1, 4);
    t.clear_dirty();
    t.erase_line(EraseLine::Right, true);
    assert!(t.is_dirty(active(0, 0)));
    assert_eq!("123  X", t.plain_string());
}

// upstream test: "Terminal: eraseLine simple erase left" (15690)
#[test]
fn Terminal_eraseLine_simple_erase_left() {
    let mut t = t(5, 5);
    for c in "ABCDE".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(1, 3);
    t.clear_dirty();
    t.erase_line(EraseLine::Left, false);
    assert!(t.is_dirty(active(0, 0)));
    assert_eq!("   DE", t.plain_string());
}

// upstream test: "Terminal: eraseLine left resets wrap" (15709)
#[test]
fn Terminal_eraseLine_left_resets_wrap() {
    let mut t = t(5, 5);
    for c in "ABCDE".chars() {
        t.print(c as u32).unwrap();
    }
    assert!(t.cursor.pending_wrap);
    t.clear_dirty();
    t.erase_line(EraseLine::Left, false);
    assert!(t.is_dirty(active(0, 0)));
    assert!(!t.cursor.pending_wrap);
    t.print('B' as u32).unwrap();
    assert_eq!("    B", t.plain_string());
}

// upstream test: "Terminal: eraseLine left preserves background sgr" (15730)
#[test]
fn Terminal_eraseLine_left_preserves_background_sgr() {
    let mut t = t(5, 5);
    for c in "ABCDE".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(1, 2);
    t.set_attribute(Attribute::DirectColorBg(red())).unwrap();
    t.erase_line(EraseLine::Left, false);
    assert_eq!("  CDE", t.plain_string());
    for x in 0..2 {
        let cell = &t.grid[0].cells[x];
        assert_eq!(ContentTag::BgRgb, cell.tag);
        assert_eq!(Some(red()), cell.style.bg);
    }
}

// upstream test: "Terminal: eraseLine left wide character" (15764)
#[test]
fn Terminal_eraseLine_left_wide_character() {
    let mut t = t(10, 5);
    for c in "AB".chars() {
        t.print(c as u32).unwrap();
    }
    t.print(0x6A4B).unwrap();
    for c in "DE".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(1, 3);
    t.clear_dirty();
    t.erase_line(EraseLine::Left, false);
    assert!(t.is_dirty(active(0, 0)));
    assert_eq!("    DE", t.plain_string());
}

// upstream test: "Terminal: eraseLine left protected attributes respected with iso" (15785)
#[test]
fn Terminal_eraseLine_left_protected_attributes_respected_with_iso() {
    let mut t = t(5, 5);
    t.set_protected_mode(ProtectedMode::Iso);
    for c in "ABC".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(1, 1);
    t.clear_dirty();
    t.erase_line(EraseLine::Left, false);
    assert!(t.is_dirty(active(0, 0)));
    assert_eq!("ABC", t.plain_string());
}

// upstream test: "Terminal: eraseLine left protected attributes ignored with dec most recent" (15805)
#[test]
fn Terminal_eraseLine_left_protected_attributes_ignored_with_dec_most_recent() {
    let mut t = t(5, 5);
    t.set_protected_mode(ProtectedMode::Iso);
    for c in "ABC".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_protected_mode(ProtectedMode::Dec);
    t.set_protected_mode(ProtectedMode::Off);
    t.set_cursor_pos(1, 2);
    t.clear_dirty();
    t.erase_line(EraseLine::Left, false);
    assert!(t.is_dirty(active(0, 0)));
    assert_eq!("  C", t.plain_string());
}

// upstream test: "Terminal: eraseLine left protected attributes ignored with dec set" (15827)
#[test]
fn Terminal_eraseLine_left_protected_attributes_ignored_with_dec_set() {
    let mut t = t(5, 5);
    t.set_protected_mode(ProtectedMode::Dec);
    for c in "ABC".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(1, 2);
    t.clear_dirty();
    t.erase_line(EraseLine::Left, false);
    assert!(t.is_dirty(active(0, 0)));
    assert_eq!("  C", t.plain_string());
}

// upstream test: "Terminal: eraseLine left protected requested" (15847)
#[test]
fn Terminal_eraseLine_left_protected_requested() {
    let mut t = t(10, 5);
    for c in "123456789".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(t.cursor.y + 1, 6);
    t.set_protected_mode(ProtectedMode::Dec);
    t.print('X' as u32).unwrap();
    t.set_cursor_pos(t.cursor.y + 1, 8);
    t.clear_dirty();
    t.erase_line(EraseLine::Left, true);
    assert!(t.is_dirty(active(0, 0)));
    assert_eq!("     X  9", t.plain_string());
}

// upstream test: "Terminal: eraseLine complete preserves background sgr" (15869)
#[test]
fn Terminal_eraseLine_complete_preserves_background_sgr() {
    let mut t = t(5, 5);
    for c in "ABCDE".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(1, 2);
    t.set_attribute(Attribute::DirectColorBg(red())).unwrap();
    t.erase_line(EraseLine::Complete, false);
    assert_eq!("", t.plain_string());
    for x in 0..5 {
        let cell = &t.grid[0].cells[x];
        assert_eq!(ContentTag::BgRgb, cell.tag);
        assert_eq!(Some(red()), cell.style.bg);
    }
}

// upstream test: "Terminal: eraseLine complete resets wrap" (15903)
#[test]
fn Terminal_eraseLine_complete_resets_wrap() {
    let mut t = t(5, 5);
    for c in "ABCDE123".chars() {
        t.print(c as u32).unwrap();
    }
    assert!(t.grid[0].wrap);
    t.set_cursor_pos(1, 1);
    t.erase_line(EraseLine::Complete, false);
    assert!(!t.grid[0].wrap);
    t.print('X' as u32).unwrap();
    t.resize(10, 5);
    assert_eq!("X\n123", t.plain_string());
}

// upstream test: "Terminal: eraseLine complete clears kitty placeholder flag" (15932)
// Upstream gate: `if (comptime !build_options.kitty_graphics) return error.SkipZigTest`.
#[test]
#[ignore = "upstream SkipZigTest gate when kitty_graphics is disabled"]
fn Terminal_eraseLine_complete_clears_kitty_placeholder_flag() {
    let mut t = t(5, 5);
    t.print(0x10_EEEE).unwrap();
    assert!(t.grid[0].kitty_placeholder);
    t.erase_line(EraseLine::Complete, false);
    assert!(!t.grid[0].kitty_placeholder);
}

// upstream test: "Terminal: eraseLine complete protected attributes respected with iso" (15951)
#[test]
fn Terminal_eraseLine_complete_protected_attributes_respected_with_iso() {
    let mut t = t(5, 5);
    t.set_protected_mode(ProtectedMode::Iso);
    for c in "ABC".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(1, 1);
    t.clear_dirty();
    t.erase_line(EraseLine::Complete, false);
    assert!(t.is_dirty(active(0, 0)));
    assert_eq!("ABC", t.plain_string());
}

// upstream test: "Terminal: eraseLine complete protected attributes ignored with dec most recent" (15971)
#[test]
fn Terminal_eraseLine_complete_protected_attributes_ignored_with_dec_most_recent() {
    let mut t = t(5, 5);
    t.set_protected_mode(ProtectedMode::Iso);
    for c in "ABC".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_protected_mode(ProtectedMode::Dec);
    t.set_protected_mode(ProtectedMode::Off);
    t.set_cursor_pos(1, 2);
    t.clear_dirty();
    t.erase_line(EraseLine::Complete, false);
    assert!(t.is_dirty(active(0, 0)));
    assert_eq!("", t.plain_string());
}

// upstream test: "Terminal: eraseLine complete protected attributes ignored with dec set" (15993)
#[test]
fn Terminal_eraseLine_complete_protected_attributes_ignored_with_dec_set() {
    let mut t = t(5, 5);
    t.set_protected_mode(ProtectedMode::Dec);
    for c in "ABC".chars() {
        t.print(c as u32).unwrap();
    }
    t.set_cursor_pos(1, 2);
    t.clear_dirty();
    t.erase_line(EraseLine::Complete, false);
    assert!(t.is_dirty(active(0, 0)));
    assert_eq!("", t.plain_string());
}
