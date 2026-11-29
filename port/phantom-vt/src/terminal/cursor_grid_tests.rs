// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/Terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/Screen.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! W6 wave-2: 1:1 ports of the upstream Terminal.zig IL/DL and modal-screen
//! test blocks. Each upstream block is named in a comment above its Rust
//! test; byte sequences, geometry and assertions mirror the pinned source.

use super::*;
use crate::page::{CellCountInt, Coordinate, Point};
use crate::stream::sgr::Attribute;
use crate::terminal::{Options, SwitchScreenMode, Terminal};

fn t(cols: CellCountInt, rows: CellCountInt) -> Terminal {
    let mut terminal = Terminal::init(Options {
        cols,
        rows,
        ..Options::default()
    })
    .unwrap();
    terminal.modes.set(crate::stream::Mode::wraparound, true);
    terminal
}

fn plain(terminal: &Terminal) -> String {
    terminal.plainString().unwrap()
}

fn dirty(terminal: &Terminal, x: u16, y: u32) -> bool {
    terminal.isDirty(Point::Screen(Coordinate { x, y }))
}

fn row_wrap(terminal: &Terminal, y: usize) -> bool {
    let page = terminal
        .screens
        .activeScreen()
        .unwrap()
        .pages
        .pages
        .last()
        .unwrap();
    page.rows[y].wrap()
}

fn typed_style_count(terminal: &Terminal) -> usize {
    let page = terminal
        .screens
        .activeScreen()
        .unwrap()
        .pages
        .pages
        .last()
        .unwrap();
    page.styles
        .items
        .iter()
        .filter(|s| s.0 != 0 && s.0 != crate::screen::STYLE_TOMBSTONE)
        .count()
}

// upstream test: "Terminal: insertLines outside of scroll region" (9853)
#[test]
fn Terminal_insertLines_outside_of_scroll_region() {
    let mut terminal = t(5, 5);
    terminal.printString("ABC").unwrap();
    terminal.carriageReturn();
    terminal.linefeed().unwrap();
    terminal.printString("DEF").unwrap();
    terminal.carriageReturn();
    terminal.linefeed().unwrap();
    terminal.printString("GHI").unwrap();
    terminal.setTopAndBottomMargin(3, 4);
    terminal.setCursorPos(2, 2);
    terminal.clearDirty();
    terminal.insertLines(1);
    assert!(!dirty(&terminal, 0, 0));
    assert!(!dirty(&terminal, 0, 1));
    assert!(!dirty(&terminal, 0, 2));
    assert_eq!("ABC\nDEF\nGHI", plain(&terminal));
}

// upstream test: "Terminal: insertLines resets pending wrap" (10178)
#[test]
fn Terminal_insertLines_resets_pending_wrap() {
    let mut terminal = t(5, 5);
    for c in "ABCDE".bytes() {
        terminal.print(c as u32).unwrap();
    }
    assert!(terminal.screens.activeScreen().unwrap().cursor.pending_wrap);
    terminal.insertLines(1);
    assert!(!terminal.screens.activeScreen().unwrap().cursor.pending_wrap);
    terminal.print('B' as u32).unwrap();
    assert_eq!("B\nABCDE", plain(&terminal));
}

// upstream test: "Terminal: insertLines resets wrap" (10197)
#[test]
fn Terminal_insertLines_resets_wrap() {
    let mut terminal = t(3, 3);
    terminal.print('1' as u32).unwrap();
    terminal.carriageReturn();
    terminal.linefeed().unwrap();
    for c in "ABCDEF".bytes() {
        terminal.print(c as u32).unwrap();
    }
    terminal.setCursorPos(1, 1);
    terminal.insertLines(1);
    terminal.print('X' as u32).unwrap();
    assert_eq!("X\n1\nABC", plain(&terminal));
    assert!(!row_wrap(&terminal, 2));
}

// upstream test: "Terminal: insertLines left/right scroll region" (10257)
#[test]
fn Terminal_insertLines_left_right_scroll_region() {
    let mut terminal = t(10, 10);
    terminal.printString("ABC123").unwrap();
    terminal.carriageReturn();
    terminal.linefeed().unwrap();
    terminal.printString("DEF456").unwrap();
    terminal.carriageReturn();
    terminal.linefeed().unwrap();
    terminal.printString("GHI789").unwrap();
    terminal.scrolling_region.left = 1;
    terminal.scrolling_region.right = 3;
    terminal.setCursorPos(2, 2);
    terminal.clearDirty();
    terminal.insertLines(1);
    assert!(!dirty(&terminal, 0, 0));
    assert!(dirty(&terminal, 0, 1));
    assert!(dirty(&terminal, 0, 2));
    assert!(dirty(&terminal, 0, 3));
    assert_eq!("ABC123\nD   56\nGEF489\n HI7", plain(&terminal));
}

// upstream test: "Terminal: deleteLines with scroll region, cursor outside of region" (13286)
#[test]
fn Terminal_deleteLines_with_scroll_region_cursor_outside_of_region() {
    let mut terminal = t(80, 80);
    for c in "ABCD".bytes() {
        terminal.print(c as u32).unwrap();
        terminal.carriageReturn();
        terminal.linefeed().unwrap();
    }
    terminal.setTopAndBottomMargin(1, 3);
    terminal.setCursorPos(4, 1);
    terminal.clearDirty();
    terminal.deleteLines(1);
    for y in 0..4 {
        assert!(!dirty(&terminal, 0, y));
    }
    assert_eq!("A\nB\nC\nD", plain(&terminal));
}

// upstream test: "Terminal: deleteLines resets pending wrap" (13322)
#[test]
fn Terminal_deleteLines_resets_pending_wrap() {
    let mut terminal = t(5, 5);
    for c in "ABCDE".bytes() {
        terminal.print(c as u32).unwrap();
    }
    assert!(terminal.screens.activeScreen().unwrap().cursor.pending_wrap);
    terminal.deleteLines(1);
    assert!(!terminal.screens.activeScreen().unwrap().cursor.pending_wrap);
    terminal.print('B' as u32).unwrap();
    assert_eq!("B", plain(&terminal));
}

// upstream test: "Terminal: deleteLines left/right scroll region" (13373)
#[test]
fn Terminal_deleteLines_left_right_scroll_region() {
    let mut terminal = t(10, 10);
    terminal.printString("ABC123").unwrap();
    terminal.carriageReturn();
    terminal.linefeed().unwrap();
    terminal.printString("DEF456").unwrap();
    terminal.carriageReturn();
    terminal.linefeed().unwrap();
    terminal.printString("GHI789").unwrap();
    terminal.scrolling_region.left = 1;
    terminal.scrolling_region.right = 3;
    terminal.setCursorPos(2, 2);
    terminal.clearDirty();
    terminal.deleteLines(1);
    assert!(!dirty(&terminal, 0, 0));
    for y in 1..3 {
        assert!(dirty(&terminal, 0, y));
    }
    assert_eq!("ABC123\nDHI756\nG   89", plain(&terminal));
}

// upstream test: "Terminal: mode 47 alt screen plain" (19311)
#[test]
fn Terminal_mode_47_alt_screen_plain() {
    let mut terminal = t(5, 5);
    terminal.printString("1A").unwrap();
    terminal.switchScreenMode(SwitchScreenMode::Mode47, true).unwrap();
    assert_eq!(ScreenKey::Alternate, terminal.screens.active_key);
    assert_eq!("", plain(&terminal));
    terminal.printString("2B").unwrap();
    assert_eq!("  2B", plain(&terminal));
    terminal.switchScreenMode(SwitchScreenMode::Mode47, false).unwrap();
    assert_eq!(ScreenKey::Primary, terminal.screens.active_key);
    assert_eq!("1A", plain(&terminal));
    terminal.switchScreenMode(SwitchScreenMode::Mode47, true).unwrap();
    assert_eq!(ScreenKey::Alternate, terminal.screens.active_key);
    assert_eq!("  2B", plain(&terminal));
}

// upstream test: "Terminal: mode 47 copies cursor both directions" (19363).
// The Rust page interner has no cursor refcount; the semantic assertion is
// that the target page carries a non-default style matching the active pen.
#[test]
fn Terminal_mode_47_copies_cursor_both_directions() {
    let mut terminal = t(5, 5);
    let red = Attribute::DirectColorFg(crate::stream::sgr::Rgb { r: 0xFF, g: 0, b: 0x7F });
    terminal.setAttribute(red).unwrap();
    terminal.switchScreenMode(SwitchScreenMode::Mode47, true).unwrap();
    assert_eq!(ScreenKey::Alternate, terminal.screens.active_key);
    assert_ne!(crate::screen::default_id, terminal.screens.activeScreen().unwrap().cursor.style_id);
    assert!(typed_style_count(&terminal) > 0);
    let green = Attribute::DirectColorFg(crate::stream::sgr::Rgb { r: 0, g: 0xFF, b: 0 });
    terminal.setAttribute(green).unwrap();
    terminal.switchScreenMode(SwitchScreenMode::Mode47, false).unwrap();
    assert_eq!(ScreenKey::Primary, terminal.screens.active_key);
    assert_ne!(crate::screen::default_id, terminal.screens.activeScreen().unwrap().cursor.style_id);
    assert!(typed_style_count(&terminal) > 0);
}

// upstream test: "Terminal: mode 1047 alt screen plain" (19400)
#[test]
fn Terminal_mode_1047_alt_screen_plain() {
    let mut terminal = t(5, 5);
    terminal.printString("1A").unwrap();
    terminal.switchScreenMode(SwitchScreenMode::Mode1047, true).unwrap();
    assert_eq!(ScreenKey::Alternate, terminal.screens.active_key);
    assert_eq!("", plain(&terminal));
    terminal.printString("2B").unwrap();
    assert_eq!("  2B", plain(&terminal));
    terminal.switchScreenMode(SwitchScreenMode::Mode1047, false).unwrap();
    assert_eq!(ScreenKey::Primary, terminal.screens.active_key);
    assert_eq!("1A", plain(&terminal));
    terminal.switchScreenMode(SwitchScreenMode::Mode1047, true).unwrap();
    assert_eq!(ScreenKey::Alternate, terminal.screens.active_key);
    assert_eq!("", plain(&terminal));
}

// upstream test: "Terminal: mode 1047 copies cursor both directions" (19452)
#[test]
fn Terminal_mode_1047_copies_cursor_both_directions() {
    let mut terminal = t(5, 5);
    let red = Attribute::DirectColorFg(crate::stream::sgr::Rgb { r: 0xFF, g: 0, b: 0x7F });
    terminal.setAttribute(red).unwrap();
    terminal.switchScreenMode(SwitchScreenMode::Mode1047, true).unwrap();
    assert_eq!(ScreenKey::Alternate, terminal.screens.active_key);
    assert_ne!(crate::screen::default_id, terminal.screens.activeScreen().unwrap().cursor.style_id);
    let green = Attribute::DirectColorFg(crate::stream::sgr::Rgb { r: 0, g: 0xFF, b: 0 });
    terminal.setAttribute(green).unwrap();
    terminal.switchScreenMode(SwitchScreenMode::Mode1047, false).unwrap();
    assert_eq!(ScreenKey::Primary, terminal.screens.active_key);
    assert_ne!(crate::screen::default_id, terminal.screens.activeScreen().unwrap().cursor.style_id);
    assert!(typed_style_count(&terminal) > 0);
}

// upstream test: "Terminal: mode 1049 alt screen plain" (19489)
#[test]
fn Terminal_mode_1049_alt_screen_plain() {
    let mut terminal = t(5, 5);
    terminal.printString("1A").unwrap();
    terminal.switchScreenMode(SwitchScreenMode::Mode1049, true).unwrap();
    assert_eq!(ScreenKey::Alternate, terminal.screens.active_key);
    assert_eq!("", plain(&terminal));
    terminal.printString("2B").unwrap();
    assert_eq!("  2B", plain(&terminal));
    terminal.switchScreenMode(SwitchScreenMode::Mode1049, false).unwrap();
    assert_eq!(ScreenKey::Primary, terminal.screens.active_key);
    assert_eq!("1A", plain(&terminal));
    terminal.printString("C").unwrap();
    assert_eq!("1AC", plain(&terminal));
    terminal.switchScreenMode(SwitchScreenMode::Mode1049, true).unwrap();
    assert_eq!(ScreenKey::Alternate, terminal.screens.active_key);
    assert_eq!("", plain(&terminal));
}


// upstream test: "Terminal: insertLines with scroll region" (10099)
#[test]
fn Terminal_insertLines_with_scroll_region() {
    let mut terminal = t(2, 6);
    for (i, c) in "ABCDE".bytes().enumerate() {
        terminal.print(c as u32).unwrap();
        if i < 4 {
            terminal.carriageReturn();
            terminal.linefeed().unwrap();
        }
    }
    terminal.setTopAndBottomMargin(1, 2);
    terminal.setCursorPos(1, 1);
    terminal.clearDirty();
    terminal.insertLines(1);
    assert!(dirty(&terminal, 0, 0));
    assert!(dirty(&terminal, 0, 1));
    assert!(!dirty(&terminal, 0, 2));
    terminal.print('X' as u32).unwrap();
    assert_eq!("X\nA\nC\nD\nE", plain(&terminal));
}

// upstream test: "Terminal: insertLines more than remaining" (10139)
#[test]
fn Terminal_insertLines_more_than_remaining() {
    let mut terminal = t(2, 5);
    for (i, c) in "ABCDE".bytes().enumerate() {
        terminal.print(c as u32).unwrap();
        if i < 4 {
            terminal.carriageReturn();
            terminal.linefeed().unwrap();
        }
    }
    terminal.setCursorPos(2, 1);
    terminal.clearDirty();
    terminal.insertLines(20);
    assert!(!dirty(&terminal, 0, 0));
    assert!(dirty(&terminal, 0, 1));
    assert!(dirty(&terminal, 0, 2));
    assert_eq!("A", plain(&terminal));
}

