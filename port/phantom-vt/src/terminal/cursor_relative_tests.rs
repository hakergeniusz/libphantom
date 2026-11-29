// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/Terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! W9 wave 3 lane A: 1:1 ports of Terminal.zig cursor-relative/reset blocks.

use crate::terminal::{Options, Terminal, ScrollingRegion};
use crate::stream::{Mode, ModeState};

fn t(cols: u16, rows: u16) -> Terminal {
    let mut state = ModeState::default();
    state.setDefault(Mode::wraparound, true);
    Terminal::init(Options { cols, rows, default_modes: state.values,
                             ..Options::default() }).expect("non-zero dimensions")
}
fn cur(x: &Terminal) -> (usize, usize) {
    let s = x.screens.activeScreen().unwrap();
    (s.cursor.x as usize, s.cursor.y as usize)
}
fn dump(x: &Terminal) -> String { x.plainString().expect("plain string") }

// upstream test: "Terminal: setCursorRow and setCursorCol in origin mode" (6055)
#[test]
fn Terminal_setCursorRow_and_setCursorCol_in_origin_mode() {
    let mut t = t(10, 10);
    t.scrolling_region = ScrollingRegion { top: 2, bottom: 7, left: 3, right: 8 };
    t.modes.set(Mode::origin, true); t.setCursorPos(2, 2);
    t.setCursorCol(1); assert_eq!(cur(&t), (3, 3));
    t.setCursorRow(1); assert_eq!(cur(&t), (3, 2));
}

// upstream test: "Terminal: cursorRowRelative and cursorColRelative in origin mode" (6080)
#[test]
fn Terminal_cursorRowRelative_and_cursorColRelative_in_origin_mode() {
    let mut t = t(10, 10);
    t.scrolling_region = ScrollingRegion { top: 2, bottom: 7, left: 3, right: 8 };
    t.modes.set(Mode::origin, true); t.setCursorPos(2, 2);
    t.cursorColRelative(2); assert_eq!(cur(&t), (6, 3));
    t.cursorRowRelative(2); assert_eq!(cur(&t), (6, 5));
    t.cursorColRelative(100); t.cursorRowRelative(100);
    assert_eq!(cur(&t), (8, 7));
}

// upstream test: "Terminal: cursorRowRelative and cursorColRelative stop at screen edge" (6110)
#[test]
fn Terminal_cursorRowRelative_and_cursorColRelative_stop_at_screen_edge() {
    let mut t = t(10, 10);
    t.setCursorPos(3, 4);
    t.cursorColRelative(2); t.cursorRowRelative(1);
    assert_eq!(cur(&t), (5, 3));
    t.cursorColRelative(usize::MAX); t.cursorRowRelative(usize::MAX);
    assert_eq!(cur(&t), (9, 9));
}

// upstream test: "Terminal: fullReset default modes" (18612)
#[test]
fn Terminal_fullReset_default_modes() {
    let mut state = ModeState::default();
    state.setDefault(Mode::grapheme_cluster, true);
    let mut t = Terminal::init(Options {
        cols: 10, rows: 10, default_modes: state.values, ..Options::default()
    }).unwrap();
    assert!(t.modes.get(Mode::grapheme_cluster));
    t.fullReset();
    assert!(t.modes.get(Mode::grapheme_cluster));
}

// upstream test: "Terminal: softReset modes" (18657)
#[test]
fn Terminal_softReset_modes() {
    let mut t = t(10, 10);
    for m in [Mode::insert, Mode::origin, Mode::reverse_wrap, Mode::cursor_keys,
              Mode::keypad_keys, Mode::bracketed_paste] { t.modes.set(m, true); }
    t.modes.set(Mode::wraparound, false);
    t.modes.set(Mode::cursor_visible, false);
    t.softReset();
    assert!(!t.modes.get(Mode::insert));
    assert!(!t.modes.get(Mode::origin));
    assert!(t.modes.get(Mode::wraparound));
    assert!(!t.modes.get(Mode::reverse_wrap));
    assert!(t.modes.get(Mode::cursor_visible));
    assert!(!t.modes.get(Mode::cursor_keys));
    assert!(!t.modes.get(Mode::keypad_keys));
    assert!(t.modes.get(Mode::bracketed_paste));
}

// upstream test: "Terminal: eraseDisplay scroll complete" (17824)
#[test]
fn Terminal_eraseDisplay_scroll_complete() {
    let mut t = t(10, 5);
    t.print('A' as u32).unwrap(); t.carriageReturn(); t.linefeed().unwrap();
    t.eraseDisplay(crate::stream::csi::EraseDisplay::ScrollComplete, false);
    assert_eq!(dump(&t), "");
}

// upstream test: "Terminal: softReset palette" (18775)
#[test]
fn Terminal_softReset_palette() {
    let mut t = t(10, 10);
    t.softReset();
    assert!(!t.flags.dirty.palette);
}
