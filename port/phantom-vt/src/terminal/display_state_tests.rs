// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/Terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! W9 wave 2 lane A: 1:1 ports of Terminal.zig display/cursor-state blocks.

use crate::terminal::{Options, Terminal};
use crate::stream::{Mode, ModeState};
use crate::screen::CursorStyle;

fn t(cols: u16, rows: u16) -> Terminal {
    let mut state = ModeState::default();
    state.setDefault(Mode::wraparound, true);
    Terminal::init(Options { cols, rows, default_modes: state.values,
                             ..Options::default() }).expect("non-zero dimensions")
}
fn dump(x: &Terminal) -> String { x.plainString().expect("plain string") }
fn cur(x: &Terminal) -> (usize, usize) {
    let s = x.screens.activeScreen().unwrap();
    (s.cursor.x as usize, s.cursor.y as usize)
}
fn abc(x: &mut Terminal) {
    for s in ["ABC", "DEF", "GHI"] {
        for c in s.bytes() { x.print(c as u32).unwrap(); }
        x.carriageReturn(); x.linefeed().unwrap();
    }
}

// upstream test: "Terminal: horizontal tab back with cursor before left margin" (9293)
#[test]
fn Terminal_horizontal_tab_back_with_cursor_before_left_margin() {
    let mut t = t(20, 5);
    t.modes.set(Mode::origin, true); t.saveCursor();
    t.modes.set(Mode::enable_left_and_right_margin, true);
    t.setLeftAndRightMargin(5, 0); t.restoreCursor();
    t.horizontalTabBack(); t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "X");
}

// upstream test: "Terminal: index outside left/right margin" (12096)
#[test]
fn Terminal_index_outside_left_right_margin() {
    let mut t = t(10, 5);
    t.setTopAndBottomMargin(1, 3);
    t.scrolling_region.left = 3; t.scrolling_region.right = 5;
    t.setCursorPos(3, 3); t.print('A' as u32).unwrap();
    t.setCursorPos(3, 1); t.index().unwrap(); t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "\n\nX A");
}

// upstream test: "Terminal: index inside left/right margin" (12121)
#[test]
fn Terminal_index_inside_left_right_margin() {
    let mut t = t(10, 5);
    for _ in 0..3 {
        t.printString("AAAAAA").unwrap(); t.carriageReturn(); t.linefeed().unwrap();
    }
    t.modes.set(Mode::enable_left_and_right_margin, true);
    t.setTopAndBottomMargin(1, 3); t.setLeftAndRightMargin(1, 3);
    t.setCursorPos(3, 1); t.index().unwrap();
    assert_eq!(cur(&t), (0, 2));
}

// upstream test: "Terminal: deleteLines zero" (13714)
#[test]
fn Terminal_deleteLines_zero() {
    let mut t = t(2, 5);
    t.setCursorPos(1, 1); t.deleteLines(0);
    assert_eq!(dump(&t), "");
}

// upstream test: "Terminal: eraseDisplay simple erase below" (17391)
#[test]
fn Terminal_eraseDisplay_simple_erase_below() {
    let mut t = t(5, 5); abc(&mut t); t.setCursorPos(2, 2);
    t.eraseDisplay(crate::stream::csi::EraseDisplay::Below, false);
    assert_eq!(dump(&t), "ABC\nD");
}

// upstream test: "Terminal: eraseDisplay simple erase above" (17582)
#[test]
fn Terminal_eraseDisplay_simple_erase_above() {
    let mut t = t(5, 5); abc(&mut t); t.setCursorPos(2, 2);
    t.eraseDisplay(crate::stream::csi::EraseDisplay::Above, false);
    assert_eq!(dump(&t), "\n  F\nGHI");
}

// upstream test: "Terminal: cursor defaults update current default cursor" (18377)
#[test]
fn Terminal_cursor_defaults_update_current_default_cursor() {
    let mut state = ModeState::default();
    state.setDefault(Mode::wraparound, true);
    let mut t = Terminal::init(Options {
        cols: 10, rows: 10, default_modes: state.values,
        default_cursor_style: CursorStyle::Bar,
        default_cursor_blink: Some(true), ..Options::default()
    }).unwrap();
    assert!(t.cursor.is_default);
    assert_eq!(t.screens.activeScreen().unwrap().cursor.style, CursorStyle::Bar);
    assert!(t.modes.get(Mode::cursor_blinking));
    t.setDefaultCursorStyle(CursorStyle::Underline);
    t.setDefaultCursorBlink(Some(false));
    assert!(t.cursor.is_default);
    assert_eq!(t.screens.activeScreen().unwrap().cursor.style, CursorStyle::Underline);
    assert!(!t.modes.get(Mode::cursor_blinking));
    t.setDefaultCursorBlink(None);
    assert!(t.modes.get(Mode::cursor_blinking));
}

// upstream test: "Terminal: fullReset origin mode" (18487)
#[test]
fn Terminal_fullReset_origin_mode() {
    let mut t = t(10, 10);
    t.setCursorPos(3, 5); t.modes.set(Mode::origin, true); t.fullReset();
    assert_eq!(cur(&t), (0, 0));
    assert!(!t.modes.get(Mode::origin));
}

// upstream test: "Terminal: fullReset status display" (18505)
#[test]
fn Terminal_fullReset_status_display() {
    let mut t = t(10, 10);
    t.status_display = crate::stream::ansi::StatusDisplay::StatusLine;
    t.fullReset();
    assert_eq!(t.status_display, crate::stream::ansi::StatusDisplay::Main);
}

// upstream test: "Terminal: softReset saved cursor" (18717)
#[test]
fn Terminal_softReset_saved_cursor() {
    let mut t = t(10, 10);
    t.setCursorPos(6, 5);
    t.setAttribute(crate::stream::Attribute::Bold);
    t.saveCursor(); t.softReset(); t.restoreCursor();
    assert_eq!(cur(&t), (0, 0));
    assert_eq!(t.screens.activeScreen().unwrap().cursor.style_id, crate::screen::default_id);
}

// upstream test: "Terminal: default style is empty" (13725)
#[test]
fn Terminal_default_style_is_empty() {
    let mut t = t(5, 5);
    t.print('A' as u32).unwrap();
    let page = t.screens.activeScreen().unwrap().pages.pages.last().unwrap();
    assert_eq!(page.cells[0].codepoint(), b'A' as u32);
    assert_eq!(page.cells[0].styleId(), crate::screen::default_id);
}

// upstream test: "Terminal: eraseDisplay complete preserves cursor" (17865)
#[test]
fn Terminal_eraseDisplay_complete_preserves_cursor() {
    let mut t = t(5, 5);
    t.setAttribute(crate::stream::Attribute::Bold);
    t.printString("AAAA").unwrap();
    let style = t.screens.activeScreen().unwrap().cursor.style_id;
    assert_ne!(style, crate::screen::default_id);
    t.eraseDisplay(crate::stream::csi::EraseDisplay::Complete, false);
    assert_eq!(t.screens.activeScreen().unwrap().cursor.style_id, style);
}
// upstream test: "Terminal: softReset pen, protection, and charsets" (18732)
#[test]
fn Terminal_softReset_pen_protection_and_charsets() {
    let mut t = t(10, 10);
    t.setAttribute(crate::stream::Attribute::Bold).unwrap();
    t.setProtectedMode(crate::stream::ansi::ProtectedMode::Dec);
    t.configureCharset(crate::stream::charsets::CharsetSlot::G0, crate::stream::Charset::DecSpecial);
    t.softReset();
    assert_eq!(t.screens.activeScreen().unwrap().cursor.style_id, crate::screen::default_id);
    assert!(!t.screens.activeScreen().unwrap().cursor.protected);
    assert_eq!(t.charset.charsets[0], crate::stream::Charset::Utf8);
}

// upstream test: "Terminal: softReset ends ISO protection for erase" (18746)
#[test]
fn Terminal_softReset_ends_ISO_protection_for_erase() {
    let mut t = t(10, 10);
    t.setProtectedMode(crate::stream::ansi::ProtectedMode::Iso);
    t.print('A' as u32).unwrap();
    t.setProtectedMode(crate::stream::ansi::ProtectedMode::Off);
    t.softReset();
    t.eraseDisplay(crate::stream::csi::EraseDisplay::Complete, false);
    assert_eq!(dump(&t), "");
}

// upstream test: "Terminal: softReset status display and checksum" (18763)
#[test]
fn Terminal_softReset_status_display_and_checksum() {
    let mut t = t(10, 10);
    t.status_display = crate::stream::ansi::StatusDisplay::StatusLine;
    t.flags.xt_checksum = crate::terminal::XtChecksumFlags { positive: true, ..Default::default() };
    t.softReset();
    assert_eq!(t.status_display, crate::stream::ansi::StatusDisplay::Main);
    assert_eq!(t.flags.xt_checksum, crate::terminal::XtChecksumFlags::default());
}

// upstream test: "Terminal: fullReset with a non-empty pen" (18435)
#[test]
fn Terminal_fullReset_with_a_non_empty_pen() {
    let mut t = t(80, 80);
    t.setAttribute(crate::stream::Attribute::DirectColorFg(crate::stream::sgr::Rgb { r: 0xFF, g: 0, b: 0x7F })).unwrap();
    t.setAttribute(crate::stream::Attribute::DirectColorBg(crate::stream::sgr::Rgb { r: 0xFF, g: 0, b: 0x7F })).unwrap();
    t.screens.activeScreenMut().unwrap().cursor.semantic_content = crate::screen::body::SemanticContent::Input;
    t.fullReset();
    assert_eq!(t.screens.activeScreen().unwrap().cursor.style_id, crate::screen::default_id);
    assert_eq!(t.screens.activeScreen().unwrap().cursor.semantic_content, crate::screen::body::SemanticContent::Output);
}

// upstream test: "Terminal: fullReset hyperlink" (18457)
#[test]
fn Terminal_fullReset_hyperlink() {
    let mut t = t(80, 80);
    let link = crate::screen::body::Hyperlink {
        uri: "http://example.com".to_string(),
        id: crate::screen::body::HyperlinkId::Implicit(0),
    };
    let _ = t.screens.activeScreenMut().unwrap().startHyperlink(Some(link));
    t.fullReset();
    assert_eq!(t.screens.activeScreen().unwrap().cursor.hyperlink_id, 0);
}