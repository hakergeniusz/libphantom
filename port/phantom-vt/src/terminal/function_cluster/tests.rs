// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/Terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! 1:1 ports of upstream `Terminal.zig` test blocks satisfied by the T-0173
//! function cluster. Each `// upstream test:` marker names the pinned block.

use super::*;
use crate::page::cell::Wide;
use crate::page::{CellCountInt, Coordinate, Point};
use crate::stream::Mode;
use crate::terminal::{Options, Resize, Terminal};

/// Upstream `init(testing.io, alloc, .{ .cols, .rows })` also applies the
/// upstream `ModePacked` defaults, where `wraparound` is set. The Rust seam's
/// `ModePacked::default()` is all-zero (see `stream/modes.rs`), so the port
/// sets that one bit explicitly in every helper.
fn t(cols: CellCountInt, rows: CellCountInt) -> Terminal {
    let mut terminal = Terminal::init(Options {
        cols,
        rows,
        ..Options::default()
    })
    .unwrap();
    terminal.modes.set(Mode::wraparound, true);
    terminal
}

fn cell(terminal: &Terminal, x: usize, y: usize) -> crate::page::Cell {
    let page = terminal
        .screens
        .activeScreen()
        .unwrap()
        .pages
        .pages
        .last()
        .unwrap();
    page.cells[y * page.size.cols as usize + x]
}

fn dirty(terminal: &Terminal, x: u16, y: u32) -> bool {
    terminal.isDirty(Point::Screen(Coordinate { x, y }))
}

// upstream test: "Terminal: resize rejects zero dimensions before mutation" (5334)
#[test]
fn Terminal_resize_rejects_zero_dimensions_before_mutation() {
    let mut terminal = t(10, 5);
    terminal.width_px = 100;
    terminal.height_px = 100;
    terminal.flags.dirty.clear = false;
    assert!(matches!(
        terminal.resize(Resize {
            cols: 0,
            rows: 5,
            cell_size_px: Some(crate::terminal::CellSizePx {
                width: 9,
                height: 18
            })
        }),
        Err(Error::InvalidValue)
    ));
    assert!(matches!(
        terminal.resize(Resize {
            cols: 10,
            rows: 0,
            cell_size_px: Some(crate::terminal::CellSizePx {
                width: 9,
                height: 18
            })
        }),
        Err(Error::InvalidValue)
    ));
    assert_eq!(terminal.cols, 10);
    assert_eq!(terminal.rows, 5);
    assert_eq!(terminal.width_px, 100);
    assert_eq!(terminal.height_px, 100);
    assert!(!terminal.flags.dirty.clear);
}

// upstream test: "Terminal: resize preserves pixel dimensions when omitted" (5376)
#[test]
fn Terminal_resize_preserves_pixel_dimensions_when_omitted() {
    let mut terminal = t(10, 5);
    terminal.width_px = 90;
    terminal.height_px = 90;
    terminal
        .resize(Resize {
            cols: 20,
            rows: 10,
            cell_size_px: None,
        })
        .unwrap();
    assert_eq!(terminal.width_px, 90);
    assert_eq!(terminal.height_px, 90);
}

// upstream test: "Terminal: resize updates pixels without changing cell dimensions" (5390)
#[test]
fn Terminal_resize_updates_pixels_without_changing_cell_dimensions() {
    let mut terminal = t(10, 5);
    terminal
        .resize(Resize {
            cols: 10,
            rows: 5,
            cell_size_px: Some(crate::terminal::CellSizePx {
                width: 9,
                height: 18,
            }),
        })
        .unwrap();
    assert_eq!(terminal.width_px, 90);
    assert_eq!(terminal.height_px, 90);
}

// upstream test: "Terminal: resize pixel dimensions saturate" (5406)
#[test]
fn Terminal_resize_pixel_dimensions_saturate() {
    let mut terminal = t(2, 3);
    terminal
        .resize(Resize {
            cols: 2,
            rows: 3,
            cell_size_px: Some(crate::terminal::CellSizePx {
                width: u32::MAX,
                height: u32::MAX,
            }),
        })
        .unwrap();
    assert_eq!(terminal.width_px, u32::MAX);
    assert_eq!(terminal.height_px, u32::MAX);
}

// upstream test: "Terminal: resize resets synchronized output" (5323)
#[test]
fn Terminal_resize_resets_synchronized_output() {
    let mut terminal = t(10, 5);
    terminal.modes.set(Mode::synchronized_output, true);
    terminal
        .resize(Resize {
            cols: 10,
            rows: 5,
            cell_size_px: None,
        })
        .unwrap();
    assert!(!terminal.modes.get(Mode::synchronized_output));
}

// upstream test: "Terminal: setPwd accepts its current value" (5668)
#[test]
fn Terminal_setPwd_accepts_its_current_value() {
    let mut terminal = t(5, 1);
    terminal.setPwd(b"file:///tmp").unwrap();
    let current = terminal.getPwd().unwrap().to_vec();
    terminal.setPwd(&current).unwrap();
    assert_eq!(terminal.getPwd().unwrap(), b"file:///tmp");
}

// upstream test: "Terminal: setTitle accepts its current value" (5716)
#[test]
fn Terminal_setTitle_accepts_its_current_value() {
    let mut terminal = t(5, 1);
    terminal.setTitle(b"Ghostty").unwrap();
    let current = terminal.getTitle().unwrap().to_vec();
    terminal.setTitle(&current).unwrap();
    assert_eq!(terminal.getTitle().unwrap(), b"Ghostty");
}

// upstream test: "Terminal: linefeed and carriage return" (9051)
#[test]
fn Terminal_linefeed_and_carriage_return() {
    let mut terminal = t(80, 80);
    for c in b"hello" {
        terminal.print(*c as u32).unwrap();
    }
    terminal.clearDirty();
    terminal.carriageReturn();
    assert!(!dirty(&terminal, 0, 0));
    terminal.linefeed().unwrap();
    assert!(dirty(&terminal, 0, 0));
    assert!(dirty(&terminal, 0, 1));
    for c in b"world" {
        terminal.print(*c as u32).unwrap();
    }
    assert_eq!(terminal.screens.activeScreen().unwrap().cursor.y, 1);
    assert_eq!(terminal.screens.activeScreen().unwrap().cursor.x, 5);
    assert_eq!(terminal.plainString().unwrap(), "hello\nworld");
}

// upstream test: "Terminal: linefeed unsets pending wrap" (9079)
#[test]
fn Terminal_linefeed_unsets_pending_wrap() {
    let mut terminal = t(5, 80);
    for c in b"hello" {
        terminal.print(*c as u32).unwrap();
    }
    assert!(terminal.screens.activeScreen().unwrap().cursor.pending_wrap);
    terminal.clearDirty();
    terminal.linefeed().unwrap();
    assert!(dirty(&terminal, 0, 0));
    assert!(dirty(&terminal, 0, 1));
    assert!(!terminal.screens.activeScreen().unwrap().cursor.pending_wrap);
}

// upstream test: "Terminal: linefeed mode automatic carriage return" (9093)
#[test]
fn Terminal_linefeed_mode_automatic_carriage_return() {
    let mut terminal = t(10, 10);
    terminal.modes.set(Mode::linefeed, true);
    terminal.printString("123456").unwrap();
    terminal.linefeed().unwrap();
    terminal.print('X' as u32).unwrap();
    assert_eq!(terminal.plainString().unwrap(), "123456\nX");
}

// upstream test: "Terminal: carriage return unsets pending wrap" (9109)
#[test]
fn Terminal_carriage_return_unsets_pending_wrap() {
    let mut terminal = t(5, 80);
    for c in b"hello" {
        terminal.print(*c as u32).unwrap();
    }
    assert!(terminal.screens.activeScreen().unwrap().cursor.pending_wrap);
    terminal.carriageReturn();
    assert!(!terminal.screens.activeScreen().unwrap().cursor.pending_wrap);
}

// upstream test: "Terminal: carriage return origin mode moves to left margin" (9120)
#[test]
fn Terminal_carriage_return_origin_mode_moves_to_left_margin() {
    let mut terminal = t(5, 80);
    terminal.modes.set(Mode::origin, true);
    terminal.screens.activeScreenMut().unwrap().cursor.x = 0;
    terminal.scrolling_region.left = 2;
    terminal.carriageReturn();
    assert_eq!(terminal.screens.activeScreen().unwrap().cursor.x, 2);
}

// upstream test: "Terminal: backspace" (9151)
#[test]
fn Terminal_backspace() {
    let mut terminal = t(80, 80);
    for c in b"hello" {
        terminal.print(*c as u32).unwrap();
    }
    terminal.backspace();
    terminal.print('y' as u32).unwrap();
    assert_eq!(terminal.screens.activeScreen().unwrap().cursor.y, 0);
    assert_eq!(terminal.screens.activeScreen().unwrap().cursor.x, 5);
    assert_eq!(terminal.plainString().unwrap(), "helly");
}

// upstream test: "Terminal: print single very long line" (6300)
#[test]
fn Terminal_print_single_very_long_line() {
    let mut terminal = t(5, 5);
    for _ in 0..1000 {
        terminal.print('x' as u32).unwrap();
    }
}

// upstream test: "Terminal: print wide char" (6309)
#[test]
fn Terminal_print_wide_char() {
    let mut terminal = t(80, 80);
    terminal.print(0x1F600).unwrap();
    assert_eq!(terminal.screens.activeScreen().unwrap().cursor.y, 0);
    assert_eq!(terminal.screens.activeScreen().unwrap().cursor.x, 2);
    assert_eq!(cell(&terminal, 0, 0).codepoint(), 0x1F600);
    assert_eq!(cell(&terminal, 0, 0).wide(), Wide::Wide);
    assert_eq!(cell(&terminal, 1, 0).wide(), Wide::SpacerTail);
    assert!(dirty(&terminal, 0, 0));
}

// upstream test: "Terminal: print wide char at edge creates spacer head" (6332)
#[test]
fn Terminal_print_wide_char_at_edge_creates_spacer_head() {
    let mut terminal = t(10, 10);
    terminal.setCursorPos(1, 10);
    terminal.print(0x1F600).unwrap();
    assert_eq!(terminal.screens.activeScreen().unwrap().cursor.y, 1);
    assert_eq!(terminal.screens.activeScreen().unwrap().cursor.x, 2);
    assert_eq!(cell(&terminal, 9, 0).wide(), Wide::SpacerHead);
    assert_eq!(cell(&terminal, 0, 1).codepoint(), 0x1F600);
    assert_eq!(cell(&terminal, 0, 1).wide(), Wide::Wide);
    assert_eq!(cell(&terminal, 1, 1).wide(), Wide::SpacerTail);
    assert!(dirty(&terminal, 0, 0));
    assert!(dirty(&terminal, 0, 1));
}

// upstream test: "Terminal: print wide char in single-width terminal" (6378)
#[test]
fn Terminal_print_wide_char_in_single_width_terminal() {
    let mut terminal = t(1, 80);
    terminal.print(0x1F600).unwrap();
    assert_eq!(terminal.screens.activeScreen().unwrap().cursor.y, 0);
    assert_eq!(terminal.screens.activeScreen().unwrap().cursor.x, 0);
    assert!(terminal.screens.activeScreen().unwrap().cursor.pending_wrap);
    assert_eq!(cell(&terminal, 0, 0).codepoint(), 0);
    assert_eq!(cell(&terminal, 0, 0).wide(), Wide::Narrow);
    assert!(dirty(&terminal, 0, 0));
}

// upstream test: "Terminal: soft wrap" (8387)
#[test]
fn Terminal_soft_wrap() {
    let mut terminal = t(3, 80);
    for c in b"hello" {
        terminal.print(*c as u32).unwrap();
    }
    assert_eq!(terminal.screens.activeScreen().unwrap().cursor.y, 1);
    assert_eq!(terminal.screens.activeScreen().unwrap().cursor.x, 2);
    assert_eq!(terminal.plainString().unwrap(), "hel\nlo");
}

// upstream test: "Terminal: eraseChars minimum one" (11145)
#[test]
fn Terminal_eraseChars_minimum_one() {
    let mut terminal = t(5, 5);
    for c in b"ABC" {
        terminal.print(*c as u32).unwrap();
    }
    terminal.setCursorPos(1, 1);
    terminal.clearDirty();
    terminal.eraseChars(0);
    terminal.print('X' as u32).unwrap();
    assert!(dirty(&terminal, 0, 0));
    assert_eq!(terminal.plainString().unwrap(), "XBC");
}

// upstream test: "Terminal: eraseChars beyond screen edge" (11165)
#[test]
fn Terminal_eraseChars_beyond_screen_edge() {
    let mut terminal = t(5, 5);
    for c in b"  ABC" {
        terminal.print(*c as u32).unwrap();
    }
    terminal.setCursorPos(1, 4);
    terminal.eraseChars(10);
    assert_eq!(terminal.plainString().unwrap(), "  A");
}

// upstream test: "Terminal: cursorPos resets wrap" (9314)
#[test]
fn Terminal_cursorPos_resets_wrap() {
    let mut terminal = t(5, 5);
    for c in b"ABCDE" {
        terminal.print(*c as u32).unwrap();
    }
    assert!(terminal.screens.activeScreen().unwrap().cursor.pending_wrap);
    terminal.setCursorPos(1, 1);
    assert!(!terminal.screens.activeScreen().unwrap().cursor.pending_wrap);
    terminal.print('X' as u32).unwrap();
    assert_eq!(terminal.plainString().unwrap(), "XBCDE");
}

// upstream test: "Terminal: insertLines zero" (10088)
#[test]
fn Terminal_insertLines_zero() {
    let mut terminal = t(2, 5);
    terminal.setCursorPos(1, 1);
    terminal.insertLines(0);
}
