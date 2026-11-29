// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/Terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! W9 wave 1 lane A: 1:1 ports of Terminal.zig margin/erase/print blocks.

use crate::terminal::{Options, Terminal};
use crate::stream::{Mode, ModeState};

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
fn abc(x: &mut Terminal, rows_n: usize) {
    for s in ["ABC", "DEF", "GHI"].iter().take(rows_n) {
        for c in s.bytes() { x.print(c as u32).unwrap(); }
        x.carriageReturn(); x.linefeed().unwrap();
    }
}

// upstream test: "Terminal: carriage return left of left margin moves to zero" (9131)
#[test]
fn Terminal_carriage_return_left_of_left_margin_moves_to_zero() {
    let mut t = t(5, 80);
    t.screens.activeScreenMut().unwrap().cursor.x = 1;
    t.scrolling_region.left = 2;
    t.carriageReturn();
    assert_eq!(cur(&t).0, 0);
}

// upstream test: "Terminal: carriage return right of left margin moves to left margin" (9150)
#[test]
fn Terminal_carriage_return_right_of_left_margin_moves_to_left_margin() {
    let mut t = t(5, 80);
    t.screens.activeScreenMut().unwrap().cursor.x = 3;
    t.scrolling_region.left = 2;
    t.carriageReturn();
    assert_eq!(cur(&t).0, 2);
}

// upstream test: "Terminal: reverseIndex top/bottom margins" (11629)
#[test]
fn Terminal_reverseIndex_top_bottom_margins() {
    let mut t = t(5, 5);
    t.print('A' as u32).unwrap(); t.setCursorPos(2, 1); t.print('B' as u32).unwrap();
    t.setCursorPos(3, 1); t.print('C' as u32).unwrap();
    t.setTopAndBottomMargin(2, 3); t.setCursorPos(2, 1); t.reverseIndex();
    assert_eq!(dump(&t), "A\n\nB");
}

// upstream test: "Terminal: reverseIndex outside top/bottom margins" (11651)
#[test]
fn Terminal_reverseIndex_outside_top_bottom_margins() {
    let mut t = t(5, 5);
    t.print('A' as u32).unwrap(); t.setCursorPos(2, 1); t.print('B' as u32).unwrap();
    t.setCursorPos(3, 1); t.print('C' as u32).unwrap();
    t.setTopAndBottomMargin(2, 3); t.setCursorPos(1, 1); t.reverseIndex();
    assert_eq!(dump(&t), "A\nB\nC");
}

// upstream test: "Terminal: reverseIndex left/right margins" (11673)
#[test]
fn Terminal_reverseIndex_left_right_margins() {
    let mut t = t(5, 5);
    abc(&mut t, 3);
    t.modes.set(Mode::enable_left_and_right_margin, true);
    t.setLeftAndRightMargin(2, 3); t.setCursorPos(1, 2); t.reverseIndex();
    assert_eq!(dump(&t), "A\nDBC\nGEF\n HI");
}

// upstream test: "Terminal: reverseIndex outside left/right margins" (11696)
#[test]
fn Terminal_reverseIndex_outside_left_right_margins() {
    let mut t = t(5, 5);
    abc(&mut t, 3);
    t.modes.set(Mode::enable_left_and_right_margin, true);
    t.setLeftAndRightMargin(2, 3); t.setCursorPos(1, 1); t.reverseIndex();
    assert_eq!(dump(&t), "ABC\nDEF\nGHI");
}

// upstream test: "Terminal: tabClear single" (16035)
#[test]
fn Terminal_tabClear_single() {
    let mut t = t(30, 5);
    t.horizontalTab(); t.tabClear(crate::stream::csi::TabClear::Current);
    t.setCursorPos(1, 1); t.horizontalTab();
    assert_eq!(cur(&t).0, 16);
}

// upstream test: "Terminal: tabClear all" (16049)
#[test]
fn Terminal_tabClear_all() {
    let mut t = t(30, 5);
    t.tabClear(crate::stream::csi::TabClear::All);
    t.setCursorPos(1, 1); t.horizontalTab();
    assert_eq!(cur(&t).0, 29);
}

// upstream test: "Terminal: printRepeat simple" (16062)
#[test]
fn Terminal_printRepeat_simple() {
    let mut t = t(5, 5);
    t.printString("A").unwrap(); t.printRepeat(1).unwrap();
    assert_eq!(dump(&t), "AA");
}

// upstream test: "Terminal: printRepeat wrap" (16079)
#[test]
fn Terminal_printRepeat_wrap() {
    let mut t = t(5, 5);
    t.printString("    A").unwrap(); t.printRepeat(1).unwrap();
    assert_eq!(dump(&t), "    A\nA");
}

// upstream test: "Terminal: printRepeat no previous character" (16096)
#[test]
fn Terminal_printRepeat_no_previous_character() {
    let mut t = t(5, 5);
    t.printRepeat(1).unwrap();
    assert_eq!(dump(&t), "");
}

// upstream test: "Terminal: DECALN" (13824)
#[test]
fn Terminal_DECALN() {
    let mut t = t(2, 2);
    t.print('A' as u32).unwrap(); t.carriageReturn(); t.linefeed().unwrap();
    t.print('B' as u32).unwrap(); t.decaln();
    assert_eq!(cur(&t), (0, 0));
    assert_eq!(dump(&t), "EE\nEE");
}

// upstream test: "Terminal: decaln reset margins" (13852)
#[test]
fn Terminal_decaln_reset_margins() {
    let mut t = t(3, 3);
    t.modes.set(Mode::origin, true);
    t.setTopAndBottomMargin(2, 3); t.decaln(); t.scrollDown(1);
    assert_eq!(dump(&t), "\nEEE\nEEE");
}

// upstream test: "Terminal: index" (11719)
#[test]
fn Terminal_index() {
    let mut t = t(2, 5);
    t.index().unwrap(); t.print('A' as u32).unwrap();
    assert_eq!(dump(&t), "\nA");
}

// upstream test: "Terminal: eraseChars resets wrap" (11220)
#[test]
fn Terminal_eraseChars_resets_wrap() {
    let mut t = t(5, 5);
    for c in "ABCDE123".bytes() { t.print(c as u32).unwrap(); }
    t.setCursorPos(1, 1); t.eraseChars(1);
    assert_eq!(cur(&t), (0, 0), "cursor after erase");
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "XBCDE\n123");
}

// upstream test: "Terminal: setCursorPos (original test)" (9411)
#[test]
fn Terminal_setCursorPos_original() {
    let mut t = t(80, 80);
    assert_eq!(cur(&t), (0, 0));
    t.setCursorPos(0, 0); assert_eq!(cur(&t), (0, 0));
    t.setCursorPos(81, 81); assert_eq!(cur(&t), (79, 79));
}

// upstream test: "Terminal: cursorPos off the screen" (9333)
#[test]
fn Terminal_cursorPos_off_the_screen() {
    let mut t = t(80, 80);
    t.setCursorPos(usize::MAX, usize::MAX);
    assert_eq!(cur(&t), (79, 79));
}

// upstream test: "Terminal: cursorPos limits with full scroll region" (9389)
#[test]
fn Terminal_cursorPos_limits_with_full_scroll_region() {
    let mut t = t(5, 5);
    t.setTopAndBottomMargin(1, 3);
    t.setCursorPos(5, 5);
    assert_eq!(cur(&t), (4, 4));
}