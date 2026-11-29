// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/Terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! W9 wave 1 lane A: 1:1 ports of Terminal.zig soft-reset blocks.

use crate::terminal::{Options, Terminal};
use crate::stream::{Mode, ModeState};

fn t(cols: u16, rows: u16) -> Terminal {
    let mut state = ModeState::default();
    state.setDefault(Mode::wraparound, true);
    Terminal::init(Options { cols, rows, default_modes: state.values,
                             ..Options::default() }).expect("non-zero dimensions")
}
fn dump(x: &Terminal) -> String { x.plainString().expect("plain string") }

// upstream test: "Terminal: softReset margins" (18683)
#[test]
fn Terminal_softReset_margins() {
    let mut t = t(10, 10);
    t.setTopAndBottomMargin(3, 4);
    t.modes.set(Mode::enable_left_and_right_margin, true);
    t.setLeftAndRightMargin(5, 6);
    t.softReset();
    assert!(!t.modes.get(Mode::enable_left_and_right_margin));
    let s = t.scrolling_region;
    assert_eq!((s.top, s.bottom, s.left, s.right), (0, 9, 0, 9));
}

// upstream test: "Terminal: softReset keeps the cursor and screen" (18701)
#[test]
fn Terminal_softReset_keeps_the_cursor_and_screen() {
    let mut t = t(10, 10);
    t.printString("hello").unwrap(); t.setCursorPos(6, 5);
    let cursor = (t.screens.activeScreen().unwrap().cursor.x, t.screens.activeScreen().unwrap().cursor.y);
    t.softReset();
    assert_eq!((t.screens.activeScreen().unwrap().cursor.x, t.screens.activeScreen().unwrap().cursor.y), cursor);
    assert_eq!(dump(&t), "hello");
}