// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/Terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! W8 secondary lane A: 1:1 ports of Terminal.zig tab and margin blocks.

use crate::terminal::{Options, Terminal};
use crate::stream::{Mode, ModeState};

fn t(cols: u16, rows: u16) -> Terminal {
    let mut state = ModeState::default();
    state.setDefault(Mode::wraparound, true);
    Terminal::init(Options { cols, rows, default_modes: state.values,
                             ..Options::default() }).expect("non-zero dimensions")
}
fn dump(x: &Terminal) -> String { x.plainString().expect("plain string") }
fn cx(x: &Terminal) -> usize { x.screens.activeScreen().unwrap().cursor.x as usize }

// upstream test: "Terminal: horizontal tabs" (9168)
#[test]
fn Terminal_horizontal_tabs() {
    let mut t = t(20, 5);
    t.print('1' as u32).unwrap();
    t.horizontalTab(); assert_eq!(cx(&t), 8);
    t.horizontalTab(); assert_eq!(cx(&t), 16);
    t.horizontalTab(); assert_eq!(cx(&t), 19);
    t.horizontalTab(); assert_eq!(cx(&t), 19);
}

// upstream test: "Terminal: horizontal tabs starting on tabstop" (9190)
#[test]
fn Terminal_horizontal_tabs_starting_on_tabstop() {
    let mut t = t(20, 5);
    t.setCursorPos(0, 9); t.print('X' as u32).unwrap();
    t.setCursorPos(0, 9); t.horizontalTab(); t.print('A' as u32).unwrap();
    assert_eq!(dump(&t), "        X       A");
}

// upstream test: "Terminal: horizontal tabs with right margin" (9209)
#[test]
fn Terminal_horizontal_tabs_with_right_margin() {
    let mut t = t(20, 5);
    t.scrolling_region.left = 2; t.scrolling_region.right = 5;
    t.setCursorPos(0, 1); t.print('X' as u32).unwrap();
    t.horizontalTab(); t.print('A' as u32).unwrap();
    assert_eq!(dump(&t), "X    A");
}

// upstream test: "Terminal: horizontal tabs back" (9229)
#[test]
fn Terminal_horizontal_tabs_back() {
    let mut t = t(20, 5);
    t.setCursorPos(0, 20);
    t.horizontalTabBack(); assert_eq!(cx(&t), 16);
    t.horizontalTabBack(); assert_eq!(cx(&t), 8);
    t.horizontalTabBack(); assert_eq!(cx(&t), 0);
    t.horizontalTabBack(); assert_eq!(cx(&t), 0);
}

// upstream test: "Terminal: horizontal tabs back starting on tabstop" (9253)
#[test]
fn Terminal_horizontal_tabs_back_starting_on_tabstop() {
    let mut t = t(20, 5);
    t.setCursorPos(0, 9); t.print('X' as u32).unwrap();
    t.setCursorPos(0, 9); t.horizontalTabBack(); t.print('A' as u32).unwrap();
    assert_eq!(dump(&t), "A       X");
}

// upstream test: "Terminal: horizontal tabs with left margin in origin mode" (9272)
#[test]
fn Terminal_horizontal_tabs_with_left_margin_in_origin_mode() {
    let mut t = t(20, 5);
    t.modes.set(Mode::origin, true);
    t.scrolling_region.left = 2; t.scrolling_region.right = 5;
    t.setCursorPos(1, 2); t.print('X' as u32).unwrap();
    t.horizontalTabBack(); t.print('A' as u32).unwrap();
    assert_eq!(dump(&t), "  AX");
}

// upstream test: "Terminal: setTopAndBottomMargin simple" (9463)
#[test]
fn Terminal_setTopAndBottomMargin_simple() {
    let mut t = t(5, 5);
    t.printString("ABC").unwrap(); t.carriageReturn(); t.linefeed().unwrap();
    t.printString("DEF").unwrap(); t.carriageReturn(); t.linefeed().unwrap();
    t.printString("GHI").unwrap();
    t.setTopAndBottomMargin(0, 0);
    t.scrollDown(1);
    assert_eq!(dump(&t), "\nABC\nDEF\nGHI");
}

// upstream test: "Terminal: setTopAndBottomMargin top only" (9494)
#[test]
fn Terminal_setTopAndBottomMargin_top_only() {
    let mut t = t(5, 5);
    t.printString("ABC").unwrap(); t.carriageReturn(); t.linefeed().unwrap();
    t.printString("DEF").unwrap(); t.carriageReturn(); t.linefeed().unwrap();
    t.printString("GHI").unwrap();
    t.setTopAndBottomMargin(2, 0);
    t.scrollDown(1);
    assert_eq!(dump(&t), "ABC\n\nDEF\nGHI");
}

// upstream test: "Terminal: setTopAndBottomMargin top and bottom" (9525)
#[test]
fn Terminal_setTopAndBottomMargin_top_and_bottom() {
    let mut t = t(5, 5);
    t.printString("ABC").unwrap(); t.carriageReturn(); t.linefeed().unwrap();
    t.printString("DEF").unwrap(); t.carriageReturn(); t.linefeed().unwrap();
    t.printString("GHI").unwrap();
    t.setTopAndBottomMargin(1, 2);
    t.scrollDown(1);
    assert_eq!(dump(&t), "\nABC\nGHI");
}

// upstream test: "Terminal: setTopAndBottomMargin top equal to bottom" (9554)
#[test]
fn Terminal_setTopAndBottomMargin_top_equal_to_bottom() {
    let mut t = t(5, 5);
    t.printString("ABC").unwrap(); t.carriageReturn(); t.linefeed().unwrap();
    t.printString("DEF").unwrap(); t.carriageReturn(); t.linefeed().unwrap();
    t.printString("GHI").unwrap();
    t.setTopAndBottomMargin(2, 2);
    t.scrollDown(1);
    assert_eq!(dump(&t), "\nABC\nDEF\nGHI");
}

// upstream test: "Terminal: setLeftAndRightMargin simple" (9584)
#[test]
fn Terminal_setLeftAndRightMargin_simple() {
    let mut t = t(5, 5);
    t.printString("ABC").unwrap(); t.carriageReturn(); t.linefeed().unwrap();
    t.printString("DEF").unwrap(); t.carriageReturn(); t.linefeed().unwrap();
    t.printString("GHI").unwrap();
    t.modes.set(Mode::enable_left_and_right_margin, true);
    t.setLeftAndRightMargin(0, 0);
    t.eraseChars(1);
    assert_eq!(dump(&t), " BC\nDEF\nGHI");
}

// upstream test: "Terminal: setLeftAndRightMargin left only" (9613)
#[test]
fn Terminal_setLeftAndRightMargin_left_only() {
    let mut t = t(5, 5);
    t.printString("ABC").unwrap(); t.carriageReturn(); t.linefeed().unwrap();
    t.printString("DEF").unwrap(); t.carriageReturn(); t.linefeed().unwrap();
    t.printString("GHI").unwrap();
    t.modes.set(Mode::enable_left_and_right_margin, true);
    t.setLeftAndRightMargin(2, 0);
    assert_eq!(t.scrolling_region.left, 1);
    assert_eq!(t.scrolling_region.right, 4);
    t.setCursorPos(1, 2);
    t.insertLines(1);
    assert_eq!(dump(&t), "A\nDBC\nGEF\n HI");
}

// upstream test: "Terminal: setLeftAndRightMargin left and right" (9647)
#[test]
fn Terminal_setLeftAndRightMargin_left_and_right() {
    let mut t = t(5, 5);
    t.printString("ABC").unwrap(); t.carriageReturn(); t.linefeed().unwrap();
    t.printString("DEF").unwrap(); t.carriageReturn(); t.linefeed().unwrap();
    t.printString("GHI").unwrap();
    t.modes.set(Mode::enable_left_and_right_margin, true);
    t.setLeftAndRightMargin(1, 2);
    t.setCursorPos(1, 2);
    t.insertLines(1);
    assert_eq!(dump(&t), "  C\nABF\nDEI\nGH");
}

// upstream test: "Terminal: setLeftAndRightMargin left equal right" (9679)
#[test]
fn Terminal_setLeftAndRightMargin_left_equal_right() {
    let mut t = t(5, 5);
    t.printString("ABC").unwrap(); t.carriageReturn(); t.linefeed().unwrap();
    t.printString("DEF").unwrap(); t.carriageReturn(); t.linefeed().unwrap();
    t.printString("GHI").unwrap();
    t.modes.set(Mode::enable_left_and_right_margin, true);
    t.setLeftAndRightMargin(2, 2);
    t.setCursorPos(1, 2);
    t.insertLines(1);
    assert_eq!(dump(&t), "\nABC\nDEF\nGHI");
}

// upstream test: "Terminal: setLeftAndRightMargin mode 69 unset" (9711)
#[test]
fn Terminal_setLeftAndRightMargin_mode_69_unset() {
    let mut t = t(5, 5);
    t.printString("ABC").unwrap(); t.carriageReturn(); t.linefeed().unwrap();
    t.printString("DEF").unwrap(); t.carriageReturn(); t.linefeed().unwrap();
    t.printString("GHI").unwrap();
    t.modes.set(Mode::enable_left_and_right_margin, false);
    t.setLeftAndRightMargin(1, 2);
    t.setCursorPos(1, 2);
    t.insertLines(1);
    assert_eq!(dump(&t), "\nABC\nDEF\nGHI");
}
