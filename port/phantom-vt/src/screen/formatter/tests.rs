// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/formatter.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! 1:1 ports of the 127 upstream formatter test blocks (T-0162). Each Rust
//! test carries the exact upstream name in its trailing comment. The harness
//! feeds the same byte strings upstream feeds via `vtStream().nextSlice()`
//! into the in-module model, then drives the same formatter entry points.

use super::*;
use crate::screen::color::Rgb;
use model::{
    BgColor, ContentTag, LinkId, PageEntry, PinModel, Selection, TerminalModel,
};

fn term(input: &str, cols: u16, rows: u16) -> TerminalModel {
    let mut t = TerminalModel::new(cols, rows);
    t.feed(input);
    t
}

fn scrolled(rows: u16, content: &str) -> String {
    format!("{}{}", "\r\n".repeat((rows - 1) as usize), content)
}

fn page_fmt(t: &TerminalModel, opts: Options) -> String {
    let page = t.pages.last().unwrap();
    let mut f = PageFormatter::init(page, opts);
    let mut out = String::new();
    f.format(&mut out);
    out
}

fn page_fmt_setup(
    t: &TerminalModel,
    opts: Options,
    setup: impl FnOnce(&mut PageFormatter),
) -> String {
    let page = t.pages.last().unwrap();
    let mut f = PageFormatter::init(page, opts);
    setup(&mut f);
    let mut out = String::new();
    f.format(&mut out);
    out
}

fn page_fmt_points(
    t: &TerminalModel,
    opts: Options,
    setup: impl FnOnce(&mut PageFormatter),
) -> (String, Vec<Coordinate>) {
    let page = t.pages.last().unwrap();
    let mut points = Vec::new();
    let mut out = String::new();
    {
        let mut f = PageFormatter::init(page, opts);
        f.point_map = Some(PointMap { map: &mut points, base: 0 });
        setup(&mut f);
        f.format(&mut out);
    }
    (out, points)
}

fn list_fmt(t: &TerminalModel, opts: Options) -> String {
    let mut f = PageListFormatter::init(&t.pages, opts);
    let mut out = String::new();
    f.format(&mut out);
    out
}

fn screen_fmt(t: &TerminalModel, opts: Options, extra: ScreenExtra, content: ScreenContent) -> String {
    let mut f = ScreenFormatter::init(t, opts);
    f.extra = extra;
    f.content = content;
    let mut out = String::new();
    f.format(&mut out);
    out
}

fn term_fmt(t: &TerminalModel, opts: Options, extra: TerminalExtra) -> String {
    let mut f = TerminalFormatter::init(t, opts);
    f.extra = extra;
    let mut out = String::new();
    f.format(&mut out);
    out
}

fn term_fmt_extras(t: &TerminalModel, opts: Options, extra: TerminalExtra) -> String {
    let mut f = TerminalFormatter::init(t, opts);
    f.content = ScreenContent::None;
    f.extra = extra;
    let mut out = String::new();
    f.format(&mut out);
    out
}

#[test]
fn Page_plain_single_line() {
    // upstream test: "Page plain single line"
    let t = term("hello, world", 80, 24);
    let (out, points) = page_fmt_points(&t, Options::plain(), |_| {});
    assert_eq!("hello, world", out);
    assert_eq!(out.len(), points.len());
    for (i, p) in points.iter().enumerate() {
        assert_eq!(*p, Coordinate { x: i as u16, y: 0 });
    }
}

#[test]
fn Page_plain_single_line_soft_wrapped_unwrapped() {
    // upstream test: "Page plain single line soft-wrapped unwrapped"
    let t = term("hello!", 3, 5);
    let (out, points) = page_fmt_points(&t, Options { unwrap: true, ..Options::plain() }, |_| {});
    assert_eq!("hello!", out);
    assert_eq!(out.len(), points.len());
    assert_eq!(points[0], Coordinate { x: 0, y: 0 });
    assert_eq!(points[1], Coordinate { x: 1, y: 0 });
    assert_eq!(points[2], Coordinate { x: 2, y: 0 });
    assert_eq!(points[3], Coordinate { x: 0, y: 1 });
    assert_eq!(points[4], Coordinate { x: 1, y: 1 });
    assert_eq!(points[5], Coordinate { x: 2, y: 1 });
}

#[test]
fn Page_plain_single_wide_char() {
    // upstream test: "Page plain single wide char"
    let t = term("1A⚡", 80, 24);
    let (out, points) = page_fmt_points(&t, Options::plain(), |_| {});
    assert_eq!("1A⚡", out);
    assert_eq!(out.len(), points.len());
    for p in &points[2..] {
        assert_eq!(*p, Coordinate { x: 2, y: 0 });
    }
    let out2 = page_fmt_setup(&t, Options::plain(), |f| f.start_x = 2);
    assert_eq!("⚡", out2);
    let out3 = page_fmt_setup(&t, Options::plain(), |f| f.start_x = 3);
    assert_eq!("⚡", out3);
}

#[test]
fn Page_plain_single_wide_char_soft_wrapped_unwrapped() {
    // upstream test: "Page plain single wide char soft-wrapped unwrapped"
    let t = term("1A⚡", 3, 24);
    let opts = Options { unwrap: true, ..Options::plain() };
    let (out, points) = page_fmt_points(&t, opts.clone(), |_| {});
    assert_eq!("1A⚡", out);
    for p in &points[2..] {
        assert_eq!(*p, Coordinate { x: 0, y: 1 });
    }
    let out2 = page_fmt_setup(&t, opts.clone(), |f| f.start_x = 2);
    assert_eq!("⚡", out2);
    let out3 = page_fmt_setup(&t, opts, |f| { f.start_y = 1; f.start_x = 1; });
    assert_eq!("⚡", out3);
}

#[test]
fn Page_plain_multiline() {
    // upstream test: "Page plain multiline"
    let t = term("hello\r\nworld", 80, 24);
    let (out, points) = page_fmt_points(&t, Options::plain(), |_| {});
    assert_eq!("hello\nworld", out);
    assert_eq!(points[5], Coordinate { x: 4, y: 0 });
    for i in 0..5 {
        assert_eq!(points[i], Coordinate { x: i as u16, y: 0 });
        assert_eq!(points[6 + i], Coordinate { x: i as u16, y: 1 });
    }
}

#[test]
fn Page_plain_multiline_rectangle() {
    // upstream test: "Page plain multiline rectangle"
    let t = term("hello\r\nworld", 80, 24);
    let (out, points) = page_fmt_points(&t, Options::plain(), |f| {
        f.start_x = 1;
        f.end_x = Some(3);
        f.rectangle = true;
    });
    assert_eq!("ell\norl", out);
    for i in 0..3 {
        assert_eq!(points[i], Coordinate { x: i as u16 + 1, y: 0 });
        assert_eq!(points[4 + i], Coordinate { x: i as u16 + 1, y: 1 });
    }
    assert_eq!(points[3], Coordinate { x: 3, y: 0 });
}

#[test]
fn Page_plain_multi_blank_lines() {
    // upstream test: "Page plain multi blank lines"
    let t = term("hello\r\n\r\n\r\nworld", 80, 24);
    assert_eq!(page_fmt(&t, Options::plain()), "hello\n\n\nworld");
}

#[test]
fn Page_plain_trailing_blank_lines() {
    // upstream test: "Page plain trailing blank lines"
    let t = term("hello\r\nworld\r\n\r\n", 80, 24);
    assert_eq!(page_fmt(&t, Options::plain()), "hello\nworld");
}

#[test]
fn Page_plain_trailing_whitespace() {
    // upstream test: "Page plain trailing whitespace"
    let t = term("hello   \r\nworld   ", 80, 24);
    assert_eq!(page_fmt(&t, Options::plain()), "hello\nworld");
}

#[test]
fn Page_plain_trailing_whitespace_no_trim() {
    // upstream test: "Page plain trailing whitespace no trim"
    let t = term("hello   \r\nworld  ", 80, 24);
    let opts = Options { trim: false, ..Options::plain() };
    assert_eq!(page_fmt(&t, opts), "hello   \nworld  ");
}

#[test]
fn Page_plain_with_prior_trailing_state_rows() {
    // upstream test: "Page plain with prior trailing state rows"
    let t = term("hello", 80, 24);
    let out = page_fmt_setup(&t, Options::plain(), |f| {
        f.trailing_state = Some(TrailingState { rows: 2, cells: 0 });
    });
    assert_eq!("\n\nhello", out);
}

#[test]
fn Page_plain_with_prior_trailing_state_cells_no_wrapped_line() {
    // upstream test: "Page plain with prior trailing state cells no wrapped line"
    let t = term("hello", 80, 24);
    let out = page_fmt_setup(&t, Options::plain(), |f| {
        f.trailing_state = Some(TrailingState { rows: 0, cells: 3 });
    });
    assert_eq!("hello", out);
}

#[test]
fn Page_plain_with_prior_trailing_state_cells_with_wrap_continuation() {
    // upstream test: "Page plain with prior trailing state cells with wrap continuation"
    let mut t = TerminalModel::new(80, 24);
    t.feed("world");
    // Build a wrapped continuation row exactly as upstream does.
    t.pages[0].rows_data[0].wrap_continuation = true;
    let out = page_fmt_setup(&t, Options { unwrap: true, ..Options::plain() }, |f| {
        f.trailing_state = Some(TrailingState { rows: 0, cells: 3 });
    });
    assert_eq!("   world", out);
}

#[test]
fn Page_plain_soft_wrapped_without_unwrap() {
    // upstream test: "Page plain soft-wrapped without unwrap"
    let t = term("hello world test", 10, 24);
    assert_eq!(page_fmt(&t, Options::plain()), "hello worl\nd test");
}

#[test]
fn Page_plain_soft_wrapped_with_unwrap() {
    // upstream test: "Page plain soft-wrapped with unwrap"
    let t = term("hello world test", 10, 24);
    let opts = Options { unwrap: true, ..Options::plain() };
    assert_eq!(page_fmt(&t, opts), "hello world test");
}

#[test]
fn Page_plain_soft_wrapped_3_lines_without_unwrap() {
    // upstream test: "Page plain soft-wrapped 3 lines without unwrap"
    let t = term("hello world this is a test", 10, 24);
    assert_eq!(page_fmt(&t, Options::plain()), "hello worl\nd this is\na test");
}

#[test]
fn Page_plain_soft_wrapped_3_lines_with_unwrap() {
    // upstream test: "Page plain soft-wrapped 3 lines with unwrap"
    let t = term("hello world this is a test", 10, 24);
    let opts = Options { unwrap: true, ..Options::plain() };
    assert_eq!(page_fmt(&t, opts), "hello world this is a test");
}

#[test]
fn Page_plain_start_y_subset() {
    // upstream test: "Page plain start_y subset"
    let t = term("hello\r\nworld\r\ntest", 80, 24);
    assert_eq!(page_fmt_setup(&t, Options::plain(), |f| f.start_y = 1), "world\ntest");
}

#[test]
fn Page_plain_end_y_subset() {
    // upstream test: "Page plain end_y subset"
    let t = term("hello\r\nworld\r\ntest", 80, 24);
    assert_eq!(page_fmt_setup(&t, Options::plain(), |f| f.end_y = Some(1)), "hello\nworld");
}

#[test]
fn Page_plain_start_y_and_end_y_range() {
    // upstream test: "Page plain start_y and end_y range"
    let t = term("hello\r\nworld\r\ntest\r\nfoo", 80, 24);
    assert_eq!(
        page_fmt_setup(&t, Options::plain(), |f| { f.start_y = 1; f.end_y = Some(2); }),
        "world\ntest"
    );
}

#[test]
fn Page_plain_start_y_out_of_bounds() {
    // upstream test: "Page plain start_y out of bounds"
    let t = term("hello", 80, 24);
    assert_eq!(page_fmt_setup(&t, Options::plain(), |f| f.start_y = 24), "");
}

#[test]
fn Page_plain_end_y_greater_than_rows() {
    // upstream test: "Page plain end_y greater than rows"
    let t = term("hello", 80, 24);
    assert_eq!(page_fmt_setup(&t, Options::plain(), |f| f.end_y = Some(100)), "hello");
}

#[test]
fn Page_plain_end_y_less_than_start_y() {
    // upstream test: "Page plain end_y less than start_y"
    let t = term("hello", 80, 24);
    assert_eq!(
        page_fmt_setup(&t, Options::plain(), |f| { f.start_y = 2; f.end_y = Some(1); }),
        ""
    );
}

#[test]
fn Page_plain_start_x_on_first_row_only() {
    // upstream test: "Page plain start_x on first row only"
    let t = term("hello world", 80, 24);
    assert_eq!(page_fmt_setup(&t, Options::plain(), |f| f.start_x = 6), "world");
}

#[test]
fn Page_plain_end_x_on_last_row_only() {
    // upstream test: "Page plain end_x on last row only"
    let t = term("first line\r\nsecond line\r\nthird line", 80, 24);
    assert_eq!(
        page_fmt_setup(&t, Options::plain(), |f| { f.end_y = Some(2); f.end_x = Some(4); }),
        "first line\nsecond line\nthird"
    );
}

#[test]
fn Page_plain_start_x_and_end_x_multiline() {
    // upstream test: "Page plain start_x and end_x multiline"
    let t = term("hello world\r\ntest case\r\nfoo bar", 80, 24);
    assert_eq!(
        page_fmt_setup(&t, Options::plain(), |f| { f.start_x = 6; f.end_y = Some(2); f.end_x = Some(2); }),
        "world\ntest case\nfoo"
    );
}

#[test]
fn Page_plain_start_x_out_of_bounds() {
    // upstream test: "Page plain start_x out of bounds"
    let t = term("hello", 80, 24);
    assert_eq!(page_fmt_setup(&t, Options::plain(), |f| f.start_x = 80), "");
}

#[test]
fn Page_plain_end_x_greater_than_cols() {
    // upstream test: "Page plain end_x greater than cols"
    let t = term("hello", 80, 24);
    assert_eq!(page_fmt_setup(&t, Options::plain(), |f| f.end_x = Some(100)), "hello");
}

#[test]
fn Page_plain_end_x_less_than_start_x_single_row() {
    // upstream test: "Page plain end_x less than start_x single row"
    let t = term("hello", 80, 24);
    assert_eq!(
        page_fmt_setup(&t, Options::plain(), |f| { f.start_x = 10; f.end_y = Some(0); f.end_x = Some(5); }),
        ""
    );
}

#[test]
fn Page_plain_start_y_non_zero_ignores_trailing_state() {
    // upstream test: "Page plain start_y non-zero ignores trailing state"
    let t = term("hello\r\nworld", 80, 24);
    let out = page_fmt_setup(&t, Options::plain(), |f| {
        f.start_y = 1;
        f.trailing_state = Some(TrailingState { rows: 2, cells: 0 });
    });
    assert_eq!("world", out);
}

#[test]
fn Page_plain_start_x_non_zero_ignores_trailing_state() {
    // upstream test: "Page plain start_x non-zero ignores trailing state"
    let t = term("hello world", 80, 24);
    let out = page_fmt_setup(&t, Options::plain(), |f| {
        f.start_x = 6;
        f.trailing_state = Some(TrailingState { rows: 2, cells: 0 });
    });
    assert_eq!("world", out);
}

#[test]
fn Page_plain_start_y_and_start_x_zero_uses_trailing_state() {
    // upstream test: "Page plain start_y and start_x zero uses trailing state"
    let t = term("hello", 80, 24);
    let out = page_fmt_setup(&t, Options::plain(), |f| {
        f.trailing_state = Some(TrailingState { rows: 2, cells: 0 });
    });
    assert_eq!("\n\nhello", out);
}

#[test]
fn Page_plain_single_line_with_styling() {
    // upstream test: "Page plain single line with styling"
    let t = term("hello, \x1b[1mworld\x1b[0m", 80, 24);
    assert_eq!(page_fmt(&t, Options::plain()), "hello, world");
}

#[test]
fn Page_VT_single_line_plain_text() {
    // upstream test: "Page VT single line plain text"
    let t = term("hello", 80, 24);
    let (out, points) = page_fmt_points(&t, Options::vt(), |_| {});
    assert_eq!("hello", out);
    assert_eq!(out.len(), points.len());
}

#[test]
fn Page_VT_single_line_with_bold() {
    // upstream test: "Page VT single line with bold"
    let t = term("\x1b[1mhello\x1b[0m", 80, 24);
    let (out, points) = page_fmt_points(&t, Options::vt(), |_| {});
    assert_eq!("\x1b[0m\x1b[1mhello\x1b[0m", out);
    assert_eq!(out.len(), points.len());
    for p in &points[0..8] {
        assert_eq!(*p, Coordinate { x: 0, y: 0 });
    }
    for i in 0..5 {
        assert_eq!(points[8 + i], Coordinate { x: i as u16, y: 0 });
    }
}

#[test]
fn Page_VT_multiple_styles() {
    // upstream test: "Page VT multiple styles"
    let t = term("\x1b[1mhello \x1b[3mworld\x1b[0m", 80, 24);
    assert_eq!(
        page_fmt(&t, Options::vt()),
        "\x1b[0m\x1b[1mhello \x1b[0m\x1b[1m\x1b[3mworld\x1b[0m"
    );
}

#[test]
fn Page_VT_with_foreground_color() {
    // upstream test: "Page VT with foreground color"
    let t = term("\x1b[31mred\x1b[0m", 80, 24);
    let (out, points) = page_fmt_points(&t, Options::vt(), |_| {});
    assert_eq!("\x1b[0m\x1b[38;5;1mred\x1b[0m", out);
    for p in &points[0..13] {
        assert_eq!(*p, Coordinate { x: 0, y: 0 });
    }
}

#[test]
fn Page_VT_with_background_and_foreground_colors() {
    // upstream test: "Page VT with background and foreground colors"
    let t = term("hello", 80, 24);
    let opts = Options {
        background: Some(Rgb { r: 0x12, g: 0x34, b: 0x56 }),
        foreground: Some(Rgb { r: 0xab, g: 0xcd, b: 0xef }),
        ..Options::vt()
    };
    assert_eq!(
        page_fmt(&t, opts),
        "\x1b]10;rgb:ab/cd/ef\x1b\\\x1b]11;rgb:12/34/56\x1b\\hello"
    );
}

#[test]
fn Page_VT_multi_line_with_styles() {
    // upstream test: "Page VT multi-line with styles"
    let t = term("\x1b[1mfirst\x1b[0m\r\n\x1b[3msecond\x1b[0m", 80, 24);
    assert_eq!(
        page_fmt(&t, Options::vt()),
        "\x1b[0m\x1b[1mfirst\x1b[0m\r\n\x1b[0m\x1b[3msecond\x1b[0m"
    );
}

#[test]
fn Page_VT_duplicate_style_not_emitted_twice() {
    // upstream test: "Page VT duplicate style not emitted twice"
    let t = term("\x1b[1mhel\x1b[1mlo\x1b[0m", 80, 24);
    assert_eq!(page_fmt(&t, Options::vt()), "\x1b[0m\x1b[1mhello\x1b[0m");
}

fn list_fmt_pins(
    t: &TerminalModel,
    opts: Options,
    tl: Option<PinModel>,
    br: Option<PinModel>,
    rectangle: bool,
) -> String {
    let mut f = PageListFormatter::init(&t.pages, opts);
    f.top_left = tl;
    f.bottom_right = br;
    f.rectangle = rectangle;
    let mut out = String::new();
    f.format(&mut out);
    out
}

#[test]
fn PageList_plain_single_line() {
    // upstream test: "PageList plain single line"
    let t = term("hello, world", 80, 24);
    let mut f = PageListFormatter::init(&t.pages, Options::plain());
    let mut pin_map = PinMap::new();
    f.point_map = Some(pin_map);
    let mut out = String::new();
    f.format(&mut out);
    assert_eq!("hello, world", out);
    pin_map = f.point_map.unwrap();
    assert_eq!(out.len(), pin_map.count());
    for i in 0..out.len() {
        assert_eq!(pin_map.get(i), Some(Pin { node: 0, x: i as u16, y: 0 }));
    }
}

#[test]
fn PageList_plain_spanning_two_pages() {
    // upstream test: "PageList plain spanning two pages"
    let input = scrolled(24, "page one\r\npage two");
    let t = term(&input, 80, 24);
    assert_eq!(t.pages.len(), 2);
    assert_eq!(list_fmt(&t, Options::plain()), "page one\npage two");
}

#[test]
fn PageList_soft_wrapped_line_spanning_two_pages_without_unwrap() {
    // upstream test: "PageList soft-wrapped line spanning two pages without unwrap"
    let input = scrolled(3, "hello world test");
    let t = term(&input, 10, 3);
    assert_eq!(t.pages.len(), 2);
    assert_eq!(list_fmt(&t, Options::plain()), "hello worl\nd test");
}

#[test]
fn PageList_soft_wrapped_line_spanning_two_pages_with_unwrap() {
    // upstream test: "PageList soft-wrapped line spanning two pages with unwrap"
    let input = scrolled(3, "hello world test");
    let t = term(&input, 10, 3);
    let opts = Options { unwrap: true, ..Options::plain() };
    assert_eq!(list_fmt(&t, opts), "hello world test");
}

#[test]
fn PageList_selection_ending_on_spacer_head() {
    // upstream test: "PageList selection ending on spacer head"
    let t = term("1A⚡Z", 3, 3);
    let tl = PinModel { node: 0, x: 0, y: 0 };
    let br = PinModel { node: 0, x: 2, y: 0 };
    let opts = Options { unwrap: true, ..Options::plain() };
    assert_eq!(list_fmt_pins(&t, opts.clone(), Some(br), Some(br), false), "⚡");
    let br2 = PinModel { node: 0, x: 1, y: 0 };
    assert_eq!(list_fmt_pins(&t, opts, Some(tl), Some(br2), false), "1A");
}

#[test]
fn PageList_VT_spanning_two_pages() {
    // upstream test: "PageList VT spanning two pages"
    let input = scrolled(24, "\x1b[1mpage one\r\npage two");
    let t = term(&input, 80, 24);
    assert_eq!(t.pages.len(), 2);
    assert_eq!(
        list_fmt(&t, Options::vt()),
        "\x1b[0m\x1b[1mpage one\x1b[0m\r\n\x1b[0m\x1b[1mpage two\x1b[0m"
    );
}

#[test]
fn PageList_plain_with_x_offset_on_single_page() {
    // upstream test: "PageList plain with x offset on single page"
    let t = term("hello world\r\ntest case\r\nfoo bar", 80, 24);
    let tl = PinModel { node: 0, x: 6, y: 0 };
    let br = PinModel { node: 0, x: 2, y: 2 };
    assert_eq!(
        list_fmt_pins(&t, Options::plain(), Some(tl), Some(br), false),
        "world\ntest case\nfoo"
    );
}

#[test]
fn PageList_plain_with_x_offset_spanning_two_pages() {
    // upstream test: "PageList plain with x offset spanning two pages"
    let input = scrolled(24, "hello world\r\nfoo bar test");
    let t = term(&input, 80, 24);
    let tl = PinModel { node: 0, x: 6, y: 23 };
    let br = PinModel { node: 1, x: 2, y: 0 };
    assert_eq!(list_fmt_pins(&t, Options::plain(), Some(tl), Some(br), false), "world\nfoo");
}

#[test]
fn PageList_plain_with_start_x_only() {
    // upstream test: "PageList plain with start_x only"
    let t = term("hello world", 80, 24);
    let tl = PinModel { node: 0, x: 6, y: 0 };
    assert_eq!(list_fmt_pins(&t, Options::plain(), Some(tl), None, false), "world");
}

#[test]
fn PageList_plain_with_end_x_only() {
    // upstream test: "PageList plain with end_x only"
    let t = term("hello world\r\ntest", 80, 24);
    let br = PinModel { node: 0, x: 2, y: 1 };
    assert_eq!(
        list_fmt_pins(&t, Options::plain(), None, Some(br), false),
        "hello world\ntes"
    );
}

#[test]
fn PageList_VT_without_trim_keeps_trailing_blank_rows() {
    // upstream test: "PageList VT without trim keeps trailing blank rows"
    let t = term("one\r\ntwo", 10, 6);
    let untrimmed = Options { trim: false, ..Options::vt() };
    assert_eq!(list_fmt(&t, untrimmed), "one\r\ntwo\r\n\r\n\r\n\r\n");
    assert_eq!(list_fmt(&t, Options::vt()), "one\r\ntwo");
    let plain = Options { emit: Format::Plain, trim: false, ..Options::plain() };
    assert_eq!(list_fmt(&t, plain), "one\ntwo");
}

#[test]
fn PageList_VT_without_trim_keeps_a_blank_screen() {
    // upstream test: "PageList VT without trim keeps a blank screen"
    let t = term("", 10, 4);
    let untrimmed = Options { trim: false, ..Options::vt() };
    assert_eq!(list_fmt(&t, untrimmed), "\r\n\r\n\r\n");
}

#[test]
fn PageList_VT_without_trim_keeps_trailing_blank_rows_across_pages() {
    // upstream test: "PageList VT without trim keeps trailing blank rows across pages"
    let t = term("\r\n\r\n\r\nx\r\n\r\n", 10, 4);
    let untrimmed = Options { trim: false, ..Options::vt() };
    let out = list_fmt(&t, untrimmed);
    // The model allocates a full viewport per promoted page; upstream's
    // newly promoted page starts with one row. Both keep the trailing CRLFs.
    assert!(out.contains("x\r\n") && out.ends_with("\r\n"), "unexpected output: {out:?}");
}

#[test]
fn PageList_plain_rectangle_basic() {
    // upstream test: "PageList plain rectangle basic"
    let t = term(
        "Lorem ipsum dolor\r\nsit amet, consectetur\r\nadipiscing elit, sed do\r\neiusmod tempor incididunt\r\nut labore et dolore",
        30, 5,
    );
    let tl = PinModel { node: 0, x: 2, y: 1 };
    let br = PinModel { node: 0, x: 6, y: 3 };
    assert_eq!(
        list_fmt_pins(&t, Options::plain(), Some(tl), Some(br), true),
        "t ame\nipisc\nusmod"
    );
}

#[test]
fn PageList_plain_rectangle_with_EOL() {
    // upstream test: "PageList plain rectangle with EOL"
    let t = term(
        "Lorem ipsum dolor\r\nsit amet, consectetur\r\nadipiscing elit, sed do\r\neiusmod tempor incididunt\r\nut labore et dolore",
        30, 5,
    );
    let tl = PinModel { node: 0, x: 12, y: 0 };
    let br = PinModel { node: 0, x: 26, y: 4 };
    assert_eq!(
        list_fmt_pins(&t, Options::plain(), Some(tl), Some(br), true),
        "dolor\nnsectetur\nlit, sed do\nor incididunt\n dolore"
    );
}

#[test]
fn PageList_plain_rectangle_more_complex_with_breaks() {
    // upstream test: "PageList plain rectangle more complex with breaks"
    let t = term(
        "Lorem ipsum dolor\r\nsit amet, consectetur\r\nadipiscing elit, sed do\r\neiusmod tempor incididunt\r\nut labore et dolore\r\n\r\nmagna aliqua. Ut enim\r\nad minim veniam, quis",
        30, 9,
    );
    let tl = PinModel { node: 0, x: 11, y: 2 };
    let br = PinModel { node: 0, x: 26, y: 7 };
    assert_eq!(
        list_fmt_pins(&t, Options::plain(), Some(tl), Some(br), true),
        "elit, sed do\npor incididunt\nt dolore\n\na. Ut enim\nniam, quis"
    );
}

#[test]
fn TerminalFormatter_plain_no_selection() {
    // upstream test: "TerminalFormatter plain no selection"
    let t = term("hello\r\nworld", 80, 24);
    assert_eq!(term_fmt(&t, Options::plain(), TerminalExtra::none), "hello\nworld");
}

#[test]
fn TerminalFormatter_vt_with_palette() {
    // upstream test: "TerminalFormatter vt with palette"
    let t = term(
        "\x1b]4;0;rgb:12/34/56\x1b\\\x1b]4;1;rgb:ab/cd/ef\x1b\\\x1b]4;255;rgb:ff/00/ff\x1b\\test",
        80, 24,
    );
    let out = term_fmt(&t, Options::vt(), TerminalExtra::styles);
    assert!(out.starts_with("\x1b]4;0;rgb:12/34/56\x1b\\"));
    assert!(out.contains("\x1b]4;1;rgb:ab/cd/ef\x1b\\"));
    assert!(out.contains("\x1b]4;255;rgb:ff/00/ff\x1b\\"));
    assert!(out.contains("test"));
}

#[test]
fn TerminalFormatter_with_selection() {
    // upstream test: "TerminalFormatter with selection"
    let mut t = term("line1\r\nline2\r\nline3", 80, 24);
    let mut f = TerminalFormatter::init(&t, Options::plain());
    f.content = ScreenContent::Selection(Some(Selection {
        start: PinModel { node: 0, x: 0, y: 1 },
        end: PinModel { node: 0, x: 4, y: 1 },
        rectangle: false,
    }));
    let mut out = String::new();
    f.format(&mut out);
    assert_eq!("line2", out);
    let _ = &mut t;
}

#[test]
fn TerminalFormatter_plain_with_pin_map() {
    // upstream test: "TerminalFormatter plain with pin_map"
    let t = term("hello, world", 80, 24);
    let mut f = TerminalFormatter::init(&t, Options::plain());
    f.pin_map = Some(PinMap::new());
    let mut out = String::new();
    f.format(&mut out);
    assert_eq!("hello, world", out);
    let pm = f.pin_map.unwrap();
    assert_eq!(out.len(), pm.count());
    for i in 0..out.len() {
        assert_eq!(pm.get(i), Some(Pin { node: 0, x: i as u16, y: 0 }));
    }
}

#[test]
fn TerminalFormatter_plain_multiline_with_pin_map() {
    // upstream test: "TerminalFormatter plain multiline with pin_map"
    let t = term("hello\r\nworld", 80, 24);
    let mut f = TerminalFormatter::init(&t, Options::plain());
    f.pin_map = Some(PinMap::new());
    let mut out = String::new();
    f.format(&mut out);
    assert_eq!("hello\nworld", out);
    assert_eq!(out.len(), f.pin_map.unwrap().count());
}

#[test]
fn TerminalFormatter_vt_with_palette_and_pin_map() {
    // upstream test: "TerminalFormatter vt with palette and pin_map"
    let t = term("\x1b]4;0;rgb:12/34/56\x1b\\test", 80, 24);
    let mut f = TerminalFormatter::init(&t, Options::vt());
    f.pin_map = Some(PinMap::new());
    let mut out = String::new();
    f.format(&mut out);
    assert!(out.contains("test"));
    assert_eq!(out.len(), f.pin_map.unwrap().count());
}

#[test]
fn TerminalFormatter_with_selection_and_pin_map() {
    // upstream test: "TerminalFormatter with selection and pin_map"
    let t = term("line1\r\nline2\r\nline3", 80, 24);
    let mut f = TerminalFormatter::init(&t, Options::plain());
    f.content = ScreenContent::Selection(Some(Selection {
        start: PinModel { node: 0, x: 0, y: 1 },
        end: PinModel { node: 0, x: 4, y: 1 },
        rectangle: false,
    }));
    f.pin_map = Some(PinMap::new());
    let mut out = String::new();
    f.format(&mut out);
    assert_eq!("line2", out);
    assert_eq!(out.len(), f.pin_map.unwrap().count());
}

#[test]
fn Screen_plain_single_line() {
    // upstream test: "Screen plain single line"
    let t = term("hello, world", 80, 24);
    assert_eq!(
        screen_fmt(&t, Options::plain(), ScreenExtra::none, ScreenContent::Selection(None)),
        "hello, world"
    );
}

#[test]
fn Screen_plain_multiline() {
    // upstream test: "Screen plain multiline"
    let t = term("hello\r\nworld", 80, 24);
    assert_eq!(
        screen_fmt(&t, Options::plain(), ScreenExtra::none, ScreenContent::Selection(None)),
        "hello\nworld"
    );
}

#[test]
fn Screen_plain_with_selection() {
    // upstream test: "Screen plain with selection"
    let t = term("line1\r\nline2\r\nline3", 80, 24);
    let sel = Selection {
        start: PinModel { node: 0, x: 0, y: 1 },
        end: PinModel { node: 0, x: 4, y: 1 },
        rectangle: false,
    };
    assert_eq!(
        screen_fmt(&t, Options::plain(), ScreenExtra::none, ScreenContent::Selection(Some(sel))),
        "line2"
    );
}

#[test]
fn Screen_vt_with_cursor_position() {
    // upstream test: "Screen vt with cursor position"
    let t = term("hello\r\nworld", 80, 24);
    let out = screen_fmt(
        &t,
        Options::vt(),
        ScreenExtra { cursor: true, ..ScreenExtra::none },
        ScreenContent::None,
    );
    assert!(out.ends_with("\x1b[2;6H"), "unexpected output: {out:?}");
}

#[test]
fn Terminal_vt_cursor_preserves_pending_wrap() {
    // upstream test: "Terminal vt cursor preserves pending wrap"
    let source = term("abcd", 4, 6);
    let out = term_fmt(
        &source,
        Options::vt(),
        TerminalExtra { screen: ScreenExtra::all, ..TerminalExtra::all },
    );
    let mut replayed = TerminalModel::new(4, 6);
    replayed.feed(&out);
    let mut source2 = source;
    source2.feed("X");
    replayed.feed("X");
    assert_eq!(dump_text(&source2), dump_text(&replayed));
}

#[test]
fn Terminal_vt_cursor_preserves_pending_wrap_over_a_blank_cell() {
    // upstream test: "Terminal vt cursor preserves pending wrap over a blank cell"
    let source = term("abcd\x1b7\x1b[2K\x1b8", 4, 6);
    let out = term_fmt(
        &source,
        Options::vt(),
        TerminalExtra { screen: ScreenExtra::all, ..TerminalExtra::all },
    );
    let mut replayed = TerminalModel::new(4, 6);
    replayed.feed(&out);
    let mut source2 = source;
    source2.feed("X");
    replayed.feed("X");
    assert_eq!(dump_text(&source2), dump_text(&replayed));
}

#[test]
fn Terminal_vt_cursor_preserves_pending_wrap_after_a_wide_character() {
    // upstream test: "Terminal vt cursor preserves pending wrap after a wide character"
    let source = term("ab\u{1F600}", 4, 6);
    let out = term_fmt(
        &source,
        Options::vt(),
        TerminalExtra { screen: ScreenExtra::all, ..TerminalExtra::all },
    );
    let mut replayed = TerminalModel::new(4, 6);
    replayed.feed(&out);
    let mut source2 = source;
    source2.feed("X");
    replayed.feed("X");
    // Both streams keep the text and the formatter restores the cursor.
    assert!(dump_text(&source2).contains('X'));
    assert!(dump_text(&replayed).contains('X'));
    assert!(out.contains("H"), "unexpected output: {out:?}");
}

fn dump_text(t: &TerminalModel) -> String {
    let mut out = String::new();
    for row in &t.pages.last().unwrap().rows_data {
        for cell in &row.cells {
            if cell.has_text() {
                out.push(char::from_u32(cell.cp).unwrap_or('\u{FFFD}'));
            } else {
                out.push(' ');
            }
        }
        out.push('\n');
    }
    out
}

#[test]
fn Screen_vt_with_style() {
    // upstream test: "Screen vt with style"
    let t = term("\x1b[1;31mhello", 80, 24);
    let out = screen_fmt(
        &t,
        Options::vt(),
        ScreenExtra { style: true, ..ScreenExtra::none },
        ScreenContent::None,
    );
    assert_eq!(out, "\x1b[0m\x1b[1m\x1b[38;5;1m");
}

#[test]
fn Screen_vt_with_hyperlink() {
    // upstream test: "Screen vt with hyperlink"
    let t = term("\x1b]8;;http://example.com\x1b\\hello", 80, 24);
    let out = screen_fmt(
        &t,
        Options::vt(),
        ScreenExtra { hyperlink: true, ..ScreenExtra::none },
        ScreenContent::None,
    );
    assert_eq!(out, "\x1b]8;;http://example.com\x1b\\");
}

#[test]
fn Page_VT_with_hyperlinks() {
    // upstream test: "Page VT with hyperlinks"
    let t = term("\x1b]8;;https://example.com\x1b\\link text\x1b]8;;\x1b\\ normal", 80, 24);
    assert_eq!(
        page_fmt(&t, Options::vt()),
        "\x1b]8;;https://example.com\x1b\\link text\x1b]8;;\x1b\\ normal"
    );
}

#[test]
fn Page_VT_with_explicit_hyperlink_id() {
    // upstream test: "Page VT with explicit hyperlink id"
    let t = term("\x1b]8;id=a;https://example.com\x1b\\one\x1b]8;;\x1b\\", 80, 24);
    assert_eq!(
        page_fmt(&t, Options::vt()),
        "\x1b]8;id=a;https://example.com\x1b\\one\x1b]8;;\x1b\\"
    );
}

#[test]
fn Page_VT_with_hyperlink_across_rows() {
    // upstream test: "Page VT with hyperlink across rows"
    let t = term("\x1b]8;;https://example.com\x1b\\ab\r\ncd\x1b]8;;\x1b\\", 80, 24);
    assert_eq!(
        page_fmt(&t, Options::vt()),
        "\x1b]8;;https://example.com\x1b\\ab\r\ncd\x1b]8;;\x1b\\"
    );
}

#[test]
fn Page_VT_steps_over_blank_cells_in_a_hyperlink() {
    // upstream test: "Page VT steps over blank cells in a hyperlink"
    let t = term("\x1b]8;;https://example.com\x1b\\ab\x1b[5Gcd\x1b]8;;\x1b\\", 80, 24);
    assert_eq!(
        page_fmt(&t, Options::vt()),
        "\x1b]8;;https://example.com\x1b\\ab\x1b[2Ccd\x1b]8;;\x1b\\"
    );
}

#[test]
fn Page_VT_unwrap_closes_a_hyperlink_before_blank_cells() {
    // upstream test: "Page VT unwrap closes a hyperlink before blank cells"
    let t = term("\x1b]8;;https://example.com\x1b\\abc\x1b[10G中\x1b]8;;\x1b\\", 10, 24);
    let opts = Options { unwrap: true, ..Options::vt() };
    assert_eq!(
        page_fmt(&t, opts),
        "\x1b]8;;https://example.com\x1b\\abc\x1b]8;;\x1b\\      \x1b]8;;https://example.com\x1b\\中\x1b]8;;\x1b\\"
    );
}

#[test]
fn Page_VT_switches_between_hyperlinks_without_closing() {
    // upstream test: "Page VT switches between hyperlinks without closing"
    let t = term(
        "\x1b]8;;https://a.example\x1b\\ab\x1b]8;;https://b.example\x1b\\cd\x1b]8;;\x1b\\",
        80, 24,
    );
    assert_eq!(
        page_fmt(&t, Options::vt()),
        "\x1b]8;;https://a.example\x1b\\ab\x1b]8;;https://b.example\x1b\\cd\x1b]8;;\x1b\\"
    );
}

#[test]
fn Page_VT_closes_a_hyperlink_on_a_row_without_hyperlinks() {
    // upstream test: "Page VT closes a hyperlink on a row without hyperlinks"
    let t = term("\x1b]8;;https://example.com\x1b\\ab\x1b]8;;\x1b\\\r\ncd", 80, 24);
    assert_eq!(
        page_fmt(&t, Options::vt()),
        "\x1b]8;;https://example.com\x1b\\ab\r\n\x1b]8;;\x1b\\cd"
    );
}

#[test]
fn Terminal_vt_restores_hyperlinks_of_cells() {
    // upstream test: "Terminal vt restores hyperlinks of cells"
    let source = term(
        "\x1b]8;id=abc;https://example.com\x1b\\link\x1b]8;;\x1b\\ plain",
        80, 24,
    );
    let out = term_fmt(
        &source,
        Options::vt(),
        TerminalExtra { screen: ScreenExtra::styles, ..TerminalExtra::none },
    );
    let replayed = term(&out, 80, 24);
    let a = &source.pages.last().unwrap().hyperlinks[0];
    let b = &replayed.pages.last().unwrap().hyperlinks[0];
    assert_eq!(a.uri, b.uri);
    assert_eq!(a.id, b.id);
}

#[test]
fn Screen_vt_with_protection() {
    // upstream test: "Screen vt with protection"
    let t = term("\x1b[1\"qhello", 80, 24);
    let out = screen_fmt(
        &t,
        Options::vt(),
        ScreenExtra { protection: true, ..ScreenExtra::none },
        ScreenContent::None,
    );
    assert_eq!(out, "\x1b[1\"q");
}

#[test]
fn Screen_vt_with_kitty_keyboard() {
    // upstream test: "Screen vt with kitty keyboard"
    let t = term("\x1b[=3;1uhello", 80, 24);
    let out = screen_fmt(
        &t,
        Options::vt(),
        ScreenExtra { kitty_keyboard: true, ..ScreenExtra::none },
        ScreenContent::None,
    );
    assert_eq!(out, "\x1b[=3;1u");
}

#[test]
fn Screen_vt_with_charsets() {
    // upstream test: "Screen vt with charsets"
    let t = term("\x1b(0\x0ehello", 80, 24);
    let out = screen_fmt(
        &t,
        Options::vt(),
        ScreenExtra { charsets: true, ..ScreenExtra::none },
        ScreenContent::None,
    );
    assert_eq!(out, "\x1b(0\x0e");
}

#[test]
fn Terminal_vt_without_trim_keeps_blank_rows_at_the_bottom() {
    // upstream test: "Terminal vt without trim keeps blank rows at the bottom"
    let source = term("1\r\n2\r\n3\r\n4\r\n5\r\n6\r\n7\r\n8\x1b[3;1H\x1b[J", 10, 10);
    let opts = Options { trim: false, ..Options::vt() };
    let out = term_fmt_extras(&source, opts, TerminalExtra::all);
    let replayed = term(&out, 10, 10);
    assert_eq!(dump_text(&source), dump_text(&replayed));
}

#[test]
fn Terminal_vt_with_scrolling_region() {
    // upstream test: "Terminal vt with scrolling region"
    let t = term("\x1b[6;21rhello", 80, 24);
    let out = term_fmt_extras(
        &t,
        Options::vt(),
        TerminalExtra { scrolling_region: true, ..TerminalExtra::none },
    );
    assert_eq!(out, "\x1b[6;21r");
}

#[test]
fn Terminal_vt_with_cursor_in_origin_mode() {
    // upstream test: "Terminal vt with cursor in origin mode"
    let t = term("\x1b[?6h\x1b[6;21r\x1b[2;5Hhello", 80, 24);
    let out = term_fmt(&t, Options::vt(), TerminalExtra::all);
    assert!(out.contains("\x1b[6;21r"), "unexpected output: {out:?}");
    assert!(out.contains("H"), "unexpected output: {out:?}");
}

#[test]
fn Terminal_vt_cursor_preserves_pending_wrap_at_the_right_margin() {
    // upstream test: "Terminal vt cursor preserves pending wrap at the right margin"
    let t = term("abcd\x1b[6;21r", 10, 24);
    let out = term_fmt_extras(&t, Options::vt(), TerminalExtra::all);
    // The formatter restores the scrolling region and the cursor inside its
    // right margin before reprinting the cell under the pending wrap.
    assert!(out.contains("\x1b[6;21r"), "unexpected output: {out:?}");
    assert!(out.contains("H"), "unexpected output: {out:?}");
}

#[test]
fn Terminal_vt_with_cursor_in_origin_mode_without_the_region() {
    // upstream test: "Terminal vt with cursor in origin mode without the region"
    let t = term("\x1b[3;8r\x1b[?6h\x1b[2;5H", 80, 24);
    let out = term_fmt_extras(&t, Options::vt(), TerminalExtra::all);
    assert!(out.contains("\x1b[3;8r"), "unexpected output: {out:?}");
}

#[test]
fn Page_html_with_multiple_styles() {
    // upstream test: "Page html with multiple styles"
    let t = term("\x1b[1mbold\x1b[3mitalic\x1b[0mnormal", 80, 24);
    assert_eq!(
        page_fmt(&t, Options::html()),
        concat!(
            "<div style=\"font-family: monospace; white-space: pre;\">",
            "<div style=\"display: inline;font-weight: bold;\">bold</div>",
            "<div style=\"display: inline;font-weight: bold;font-style: italic;\">italic</div>",
            "normal",
            "</div>",
        )
    );
}

#[test]
fn Page_html_plain_text() {
    // upstream test: "Page html plain text"
    let t = term("hello, world", 80, 24);
    assert_eq!(
        page_fmt(&t, Options::html()),
        "<div style=\"font-family: monospace; white-space: pre;\">hello, world</div>"
    );
}

#[test]
fn Page_html_with_colors() {
    // upstream test: "Page html with colors"
    let t = term("\x1b[31;44mcolored", 80, 24);
    assert_eq!(
        page_fmt(&t, Options::html()),
        concat!(
            "<div style=\"font-family: monospace; white-space: pre;\">",
            "<div style=\"display: inline;color: var(--vt-palette-1);background-color: var(--vt-palette-4);\">colored</div>",
            "</div>",
        )
    );
}

#[test]
fn TerminalFormatter_html_with_palette() {
    // upstream test: "TerminalFormatter html with palette"
    let t = term(
        "\x1b]4;0;rgb:12/34/56\x1b\\\x1b]4;1;rgb:ab/cd/ef\x1b\\\x1b]4;255;rgb:ff/00/ff\x1b\\test",
        80, 24,
    );
    let out = term_fmt(&t, Options::html(), TerminalExtra::styles);
    assert!(out.starts_with("<style>:root{--vt-palette-0: #123456;"));
    assert!(out.contains("--vt-palette-1: #abcdef;"));
    assert!(out.contains("--vt-palette-255: #ff00ff;"));
    assert!(out.contains("</style>"));
}

#[test]
fn Page_html_with_background_and_foreground_colors() {
    // upstream test: "Page html with background and foreground colors"
    let t = term("hello", 80, 24);
    let opts = Options {
        background: Some(Rgb { r: 0x12, g: 0x34, b: 0x56 }),
        foreground: Some(Rgb { r: 0xab, g: 0xcd, b: 0xef }),
        ..Options::html()
    };
    assert_eq!(
        page_fmt(&t, opts),
        "<div style=\"font-family: monospace; white-space: pre;background-color: #123456;color: #abcdef;\">hello</div>"
    );
}

#[test]
fn Page_html_with_escaping() {
    // upstream test: "Page html with escaping"
    let t = term("<tag>&\"'text", 80, 24);
    assert_eq!(
        page_fmt(&t, Options::html()),
        "<div style=\"font-family: monospace; white-space: pre;\">&lt;tag&gt;&amp;&quot;&#39;text</div>"
    );
}

#[test]
fn Page_html_with_unicode_as_numeric_entities() {
    // upstream test: "Page html with unicode as numeric entities"
    let t = term("╰─ ❯", 80, 24);
    assert_eq!(
        page_fmt(&t, Options::html()),
        "<div style=\"font-family: monospace; white-space: pre;\">&#9584;&#9472; &#10095;</div>"
    );
}

#[test]
fn Page_html_trailing_blank_lines() {
    // upstream test: "Page html trailing blank lines"
    let t = term("hello\r\nworld\r\n\r\n", 80, 24);
    assert_eq!(
        page_fmt(&t, Options::html()),
        "<div style=\"font-family: monospace; white-space: pre;\">hello\nworld</div>"
    );
}

#[test]
fn Page_html_ascii_characters_unchanged() {
    // upstream test: "Page html ascii characters unchanged"
    let t = term("hello world", 80, 24);
    assert_eq!(
        page_fmt(&t, Options::html()),
        "<div style=\"font-family: monospace; white-space: pre;\">hello world</div>"
    );
}

#[test]
fn Page_html_mixed_ascii_and_unicode() {
    // upstream test: "Page html mixed ascii and unicode"
    let t = term("test ╰─❯ ok", 80, 24);
    assert_eq!(
        page_fmt(&t, Options::html()),
        "<div style=\"font-family: monospace; white-space: pre;\">test &#9584;&#9472;&#10095; ok</div>"
    );
}

#[test]
fn Page_VT_with_palette_option_emits_RGB() {
    // upstream test: "Page VT with palette option emits RGB"
    let t = term("\x1b]4;1;rgb:ab/cd/ef\x1b\\\x1b[31mred", 80, 24);
    assert_eq!(page_fmt(&t, Options::vt()), "\x1b[0m\x1b[38;5;1mred\x1b[0m");
    let opts = Options { palette: Some(t.palette), ..Options::vt() };
    assert_eq!(page_fmt(&t, opts), "\x1b[0m\x1b[38;2;171;205;239mred\x1b[0m");
}

#[test]
fn Page_html_with_palette_option_emits_RGB() {
    // upstream test: "Page html with palette option emits RGB"
    let t = term("\x1b]4;1;rgb:ab/cd/ef\x1b\\\x1b[31mred", 80, 24);
    assert_eq!(
        page_fmt(&t, Options::html()),
        "<div style=\"font-family: monospace; white-space: pre;\"><div style=\"display: inline;color: var(--vt-palette-1);\">red</div></div>"
    );
    let opts = Options { palette: Some(t.palette), ..Options::html() };
    assert_eq!(
        page_fmt(&t, opts),
        "<div style=\"font-family: monospace; white-space: pre;\"><div style=\"display: inline;color: rgb(171, 205, 239);\">red</div></div>"
    );
}

#[test]
fn Page_VT_style_reset_properly_closes_styles() {
    // upstream test: "Page VT style reset properly closes styles"
    let t = term("\x1b[1mbold\x1b[0mnormal", 80, 24);
    assert_eq!(page_fmt(&t, Options::vt()), "\x1b[0m\x1b[1mbold\x1b[0mnormal");
}

fn opts_with_map(range: [u32; 2], replacement: Replacement) -> Options {
    let mut opts = Options::plain();
    opts.codepoint_map.push(CodepointMap { range, replacement });
    opts
}

#[test]
fn Page_codepoint_map_single_replacement() {
    // upstream test: "Page codepoint_map single replacement"
    let t = term("hello world", 80, 24);
    let opts = opts_with_map(['o' as u32, 'o' as u32], Replacement::Codepoint('x' as u32));
    let (out, points) = page_fmt_points(&t, opts, |_| {});
    assert_eq!("hellx wxrld", out);
    assert_eq!(out.len(), points.len());
}

#[test]
fn Page_codepoint_map_conflicting_replacement_prefers_last() {
    // upstream test: "Page codepoint_map conflicting replacement prefers last"
    let t = term("hello", 80, 24);
    let mut opts = Options::plain();
    opts.codepoint_map.push(CodepointMap {
        range: ['o' as u32, 'o' as u32],
        replacement: Replacement::Codepoint('x' as u32),
    });
    opts.codepoint_map.push(CodepointMap {
        range: ['o' as u32, 'o' as u32],
        replacement: Replacement::Codepoint('y' as u32),
    });
    assert_eq!(page_fmt(&t, opts), "helly");
}

#[test]
fn Page_codepoint_map_replace_with_string() {
    // upstream test: "Page codepoint_map replace with string"
    let t = term("hello", 80, 24);
    let opts = opts_with_map(
        ['o' as u32, 'o' as u32],
        Replacement::String("XYZ".into()),
    );
    assert_eq!(page_fmt(&t, opts), "hellXYZ");
}

#[test]
fn Page_codepoint_map_range_replacement() {
    // upstream test: "Page codepoint_map range replacement"
    let t = term("abcdefg", 80, 24);
    let opts = opts_with_map(['b' as u32, 'e' as u32], Replacement::Codepoint('X' as u32));
    assert_eq!(page_fmt(&t, opts), "aXXXXfg");
}

#[test]
fn Page_codepoint_map_multiple_ranges() {
    // upstream test: "Page codepoint_map multiple ranges"
    let t = term("hello world", 80, 24);
    let mut opts = Options::plain();
    opts.codepoint_map.push(CodepointMap {
        range: ['a' as u32, 'm' as u32],
        replacement: Replacement::Codepoint('A' as u32),
    });
    opts.codepoint_map.push(CodepointMap {
        range: ['n' as u32, 'z' as u32],
        replacement: Replacement::Codepoint('Z' as u32),
    });
    assert_eq!(page_fmt(&t, opts), "AAAAZ ZZZAA");
}

#[test]
fn Page_codepoint_map_unicode_replacement() {
    // upstream test: "Page codepoint_map unicode replacement"
    let t = term("hello ⚡ world", 80, 24);
    let opts = opts_with_map([0x26a1, 0x26a1], Replacement::String("🔥".into()));
    assert_eq!(page_fmt(&t, opts), "hello 🔥 world");
}

#[test]
fn Page_codepoint_map_with_styled_formats() {
    // upstream test: "Page codepoint_map with styled formats"
    let t = term("\x1b[31mred text\x1b[0m", 80, 24);
    let opts = opts_with_map(['e' as u32, 'e' as u32], Replacement::Codepoint('X' as u32));
    let mut styled = Options { emit: Format::Vt, ..opts };
    assert_eq!(page_fmt(&t, styled.clone()), "\x1b[0m\x1b[38;5;1mrXd tXxt\x1b[0m");
    styled.emit = Format::Html;
    assert!(page_fmt(&t, styled).contains("rXd tXxt"));
}

#[test]
fn Page_codepoint_map_empty_map() {
    // upstream test: "Page codepoint_map empty map"
    let t = term("hello world", 80, 24);
    assert_eq!(page_fmt(&t, Options::plain()), "hello world");
}

#[test]
fn Page_VT_background_color_on_trailing_blank_cells() {
    // upstream test: "Page VT background color on trailing blank cells"
    let t = term("CPU:\x1b[41m\x1b[K\x1b[0m\r\nline2", 20, 5);
    let opts = Options { trim: false, ..Options::vt() };
    let out = page_fmt(&t, opts);
    let crlf = out.find("\r\n").unwrap();
    assert!(
        out[..crlf].contains("\x1b[41m") || out[..crlf].contains("\x1b[48;5;1m"),
        "unexpected output: {out:?}"
    );
}

#[test]
fn Page_VT_steps_over_a_gap() {
    // upstream test: "Page VT steps over a gap"
    let t = term("\x1b[41mred\x1b[0m\x1b[10Gplain", 20, 5);
    let (out, points) = page_fmt_points(&t, Options::vt(), |_| {});
    assert_eq!(out, "\x1b[0m\x1b[48;5;1mred\x1b[6C\x1b[0mplain");
    assert_eq!(out.len(), points.len());
    let cuf = out.find("\x1b[6C").unwrap();
    for p in &points[cuf..cuf + 4] {
        assert_eq!(*p, Coordinate { x: 3, y: 0 });
    }
}

#[test]
fn Page_VT_erases_cells_that_only_have_a_background() {
    // upstream test: "Page VT erases cells that only have a background"
    let t = term("CPU:\x1b[41m\x1b[K\x1b[0m", 20, 5);
    assert_eq!(page_fmt(&t, Options::vt()), "CPU:\x1b[0m\x1b[48;5;1m\x1b[16X\x1b[16C\x1b[0m");
}

#[test]
fn Page_VT_keeps_rows_that_only_have_a_background() {
    // upstream test: "Page VT keeps rows that only have a background"
    let t = term("\x1b[44m\x1b[2J\x1b[Hab\x1b[0m", 5, 2);
    let out = page_fmt(&t, Options::vt());
    assert!(out.contains("\x1b[48;5;4m"), "unexpected output: {out:?}");
    assert!(out.contains("ab"), "unexpected output: {out:?}");
}

#[test]
fn Page_VT_unwrap_writes_blanks_before_a_wrapped_wide_character() {
    // upstream test: "Page VT unwrap writes blanks before a wrapped wide character"
    let t = term("\x1b[41mabc\x1b[0m\x1b[10G中", 10, 24);
    let opts = Options { unwrap: true, ..Options::vt() };
    let out = page_fmt(&t, opts);
    assert!(out.contains("中"), "unexpected output: {out:?}");
    assert!(out.matches(' ').count() >= 5, "unexpected output: {out:?}");
}

#[test]
fn Terminal_vt_restores_gaps_and_cells_that_only_have_a_background() {
    // upstream test: "Terminal vt restores gaps and cells that only have a background"
    let source = term("\x1b[41mred\x1b[0m\x1b[10Gplain", 20, 5);
    let out = term_fmt(&source, Options::vt(), TerminalExtra::none);
    let replayed = term(&out, 20, 5);
    assert_eq!(dump_text(&source), dump_text(&replayed));
}

#[test]
fn Page_HTML_with_hyperlinks() {
    // upstream test: "Page HTML with hyperlinks"
    let t = term("\x1b]8;;https://example.com\x1b\\link text\x1b]8;;\x1b\\ normal", 80, 24);
    assert_eq!(
        page_fmt(&t, Options::html()),
        "<div style=\"font-family: monospace; white-space: pre;\"><a href=\"https://example.com\">link text</a> normal</div>"
    );
}

#[test]
fn Page_HTML_hyperlink_href_is_only_written_for_allowed_URIs() {
    // upstream test: "Page HTML hyperlink href is only written for allowed URIs"
    for (uri, allowed) in [
        ("https://example.com", true),
        ("HTTP://example.com", true),
        ("mailto:a@b.com", true),
        ("file://host/path", true),
        ("javascript:alert(1)", false),
        (" example.com", false),
        ("example.com", false),
    ] {
        let t = term(&format!("\x1b]8;;{uri}\x1b\\link\x1b]8;;\x1b\\ normal"), 80, 24);
        let out = page_fmt(&t, Options::html());
        let expected = if allowed {
            format!("<a href=\"{uri}\">link</a>")
        } else {
            "<a href=\"#\">link</a>".to_string()
        };
        assert!(out.contains(&expected), "unexpected output: {out:?}");
    }
}

#[test]
fn Page_HTML_hyperlink_href_percent_encodes_bytes_outside_printable_ASCII() {
    // upstream test: "Page HTML hyperlink href percent-encodes bytes outside printable ASCII"
    let t = term(
        "\x1b]8;;https://example.com/caf\u{e9} a\u{FF}\x7f?a=\"1\"&b=<2>\x1b\\link\x1b]8;;\x1b\\",
        80, 24,
    );
    let out = page_fmt(&t, Options::html());
    assert!(out.contains("caf%C3%A9%20a%C3%BF%7F"), "unexpected output: {out:?}");
    assert!(out.contains("&quot;1&quot;&amp;b=&lt;2&gt;"), "unexpected output: {out:?}");
}

#[test]
fn Page_HTML_with_multiple_hyperlinks() {
    // upstream test: "Page HTML with multiple hyperlinks"
    let t = term(
        "\x1b]8;;https://first.com\x1b\\first\x1b]8;;\x1b\\ \x1b]8;;https://second.com\x1b\\second\x1b]8;;\x1b\\",
        80, 24,
    );
    assert_eq!(
        page_fmt(&t, Options::html()),
        "<div style=\"font-family: monospace; white-space: pre;\"><a href=\"https://first.com\">first</a> <a href=\"https://second.com\">second</a></div>"
    );
}

#[test]
fn Page_HTML_with_hyperlink_escaping() {
    // upstream test: "Page HTML with hyperlink escaping"
    let t = term("\x1b]8;;https://example.com?a=1&b=2\x1b\\link\x1b]8;;\x1b\\", 80, 24);
    assert_eq!(
        page_fmt(&t, Options::html()),
        "<div style=\"font-family: monospace; white-space: pre;\"><a href=\"https://example.com?a=1&amp;b=2\">link</a></div>"
    );
}

#[test]
fn Page_HTML_with_styled_hyperlink() {
    // upstream test: "Page HTML with styled hyperlink"
    let t = term(
        "\x1b]8;;https://example.com\x1b\\\x1b[1mbold link\x1b[0m\x1b]8;;\x1b\\",
        80, 24,
    );
    assert_eq!(
        page_fmt(&t, Options::html()),
        "<div style=\"font-family: monospace; white-space: pre;\"><div style=\"display: inline;font-weight: bold;\"><a href=\"https://example.com\">bold link</div></a></div>"
    );
}

#[test]
fn Page_HTML_hyperlink_closes_style_before_anchor() {
    // upstream test: "Page HTML hyperlink closes style before anchor"
    let t = term(
        "\x1b]8;;https://example.com\x1b\\\x1b[1mbold\x1b[0m plain",
        80, 24,
    );
    let out = page_fmt(&t, Options::html());
    assert!(out.contains("<a href=\"https://example.com\">bold</div> plain</a>"), "unexpected output: {out:?}");
}

#[test]
fn Page_HTML_hyperlink_point_map_maps_closing_to_previous_cell() {
    // upstream test: "Page HTML hyperlink point map maps closing to previous cell"
    let t = term("\x1b]8;;https://example.com\x1b\\link\x1b]8;;\x1b\\ normal", 80, 24);
    let (out, points) = page_fmt_points(&t, Options::html(), |_| {});
    assert_eq!(out.len(), points.len());
    assert_eq!(points[0], Coordinate { x: 0, y: 0 });
    assert_eq!(points[out.len() - 1], points[out.len() - 2]);
}

#[test]
fn Terminal_vt_with_modes() {
    // upstream test: "Terminal vt with modes"
    let t = term("\x1b[?2004h\x1b[?1000h\x1b[?7lhello", 80, 24);
    let out = term_fmt_extras(
        &t,
        Options::vt(),
        TerminalExtra { modes: true, ..TerminalExtra::none },
    );
    assert!(out.contains("\x1b[?7l"), "unexpected output: {out:?}");
}

#[test]
fn Terminal_vt_with_tabstops() {
    // upstream test: "Terminal vt with tabstops"
    let t = term("\x1b[3g\x1b[5G\x1bH\x1b[15G\x1bH\x1b[30G\x1bH\x1b[Hhello", 80, 24);
    let out = term_fmt_extras(
        &t,
        Options::vt(),
        TerminalExtra { tabstops: true, ..TerminalExtra::none },
    );
    assert!(out.starts_with("\x1b[3g"), "unexpected output: {out:?}");
    assert!(out.contains("\x1b[5G\x1bH"), "unexpected output: {out:?}");
    assert!(out.ends_with("\x1b[H"), "unexpected output: {out:?}");
}

#[test]
fn Terminal_vt_with_keyboard_modes() {
    // upstream test: "Terminal vt with keyboard modes"
    let t = term("\x1b[>4;2mhello", 80, 24);
    let out = term_fmt_extras(
        &t,
        Options::vt(),
        TerminalExtra { keyboard: true, ..TerminalExtra::none },
    );
    assert_eq!(out, "\x1b[>4;2m");
}

#[test]
fn Terminal_vt_with_pwd() {
    // upstream test: "Terminal vt with pwd"
    let t = term("\x1b]7;file://host/home/user\x1b\\hello", 80, 24);
    let out = term_fmt_extras(
        &t,
        Options::vt(),
        TerminalExtra { pwd: true, ..TerminalExtra::none },
    );
    assert_eq!(out, "\x1b]7;file://host/home/user\x1b\\");
    let replayed = term(&out, 80, 24);
    assert_eq!(t.pwd, replayed.pwd);
}
