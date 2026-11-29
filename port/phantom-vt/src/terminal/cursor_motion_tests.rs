// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/Terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! W8 secondary lane A: 1:1 ports of Terminal.zig cursor-motion blocks.

use crate::terminal::{Options, Terminal};
use crate::stream::{Mode, ModeState};

fn t(cols: u16, rows: u16) -> Terminal {
    let mut state = ModeState::default();
    state.setDefault(Mode::wraparound, true);
    Terminal::init(Options { cols, rows, default_modes: state.values,
                             ..Options::default() }).expect("non-zero dimensions")
}
fn dump(x: &Terminal) -> String { x.plainString().expect("plain string") }
fn print_str(t: &mut Terminal, s: &str) {
    for c in s.bytes() { t.print(c as u32).expect("print"); }
}
fn cur(t: &Terminal) -> (usize, usize) {
    let s = t.screens.activeScreen().expect("screen");
    (s.cursor.x as usize, s.cursor.y as usize)
}

// upstream test: "Terminal: cursorUp basic" (12372)
#[test]
fn Terminal_cursorUp_basic() {
    let mut t = t(5, 5);
    t.setCursorPos(3, 1);
    t.print('A' as u32).unwrap();
    t.cursorUp(10);
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), " X\n\nA");
}

// upstream test: "Terminal: cursorUp below top scroll margin" (12390)
#[test]
fn Terminal_cursorUp_below_top_scroll_margin() {
    let mut t = t(5, 5);
    t.setTopAndBottomMargin(2, 4);
    t.setCursorPos(3, 1);
    t.print('A' as u32).unwrap();
    t.cursorUp(5);
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "\n X\nA");
}

// upstream test: "Terminal: cursorUp above top scroll margin" (12409)
#[test]
fn Terminal_cursorUp_above_top_scroll_margin() {
    let mut t = t(5, 5);
    t.setTopAndBottomMargin(3, 5);
    t.setCursorPos(3, 1);
    t.print('A' as u32).unwrap();
    t.setCursorPos(2, 1);
    t.cursorUp(10);
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "X\n\nA");
}

// upstream test: "Terminal: cursorUp resets wrap" (12429)
#[test]
fn Terminal_cursorUp_resets_wrap() {
    let mut t = t(5, 5);
    print_str(&mut t, "ABCDE");
    assert!(cur(&t).0 == 0 || t.screens.activeScreen().unwrap().cursor.pending_wrap);
    t.cursorUp(1);
    assert!(!t.screens.activeScreen().unwrap().cursor.pending_wrap);
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "ABCDX");
}

// upstream test: "Terminal: cursorLeft no wrap" (12448)
#[test]
fn Terminal_cursorLeft_no_wrap() {
    let mut t = t(10, 5);
    t.print('A' as u32).unwrap();
    t.carriageReturn();
    t.linefeed().unwrap();
    t.print('B' as u32).unwrap();
    t.cursorLeft(10);
    assert_eq!(dump(&t), "A\nB");
}

// upstream test: "Terminal: cursorLeft stops at left margin" (12467)
#[test]
fn Terminal_cursorLeft_stops_at_left_margin() {
    let mut t = t(5, 5);
    t.scrolling_region.left = 2;
    t.setCursorPos(1, 4);
    t.cursorLeft(100);
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "  X");
}

// upstream test: "Terminal: cursorLeft left of left margin" (12485)
#[test]
fn Terminal_cursorLeft_left_of_left_margin() {
    let mut t = t(5, 5);
    t.scrolling_region.left = 3;
    t.setCursorPos(1, 3);
    t.cursorLeft(100);
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "X");
}

// upstream test: "Terminal: backspace at left margin" (12503)
#[test]
fn Terminal_backspace_at_left_margin() {
    let mut t = t(5, 5);
    t.scrolling_region.left = 2;
    t.setCursorPos(1, 3);
    t.backspace();
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "  X");
}

// upstream test: "Terminal: cursorLeft unsets pending wrap state" (12521)
#[test]
fn Terminal_cursorLeft_unsets_pending_wrap_state() {
    let mut t = t(5, 5);
    print_str(&mut t, "ABCDE");
    assert!(t.screens.activeScreen().unwrap().cursor.pending_wrap);
    t.cursorLeft(1);
    assert!(!t.screens.activeScreen().unwrap().cursor.pending_wrap);
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "ABCXE");
}

// upstream test: "Terminal: cursorLeft unsets pending wrap state with longer jump" (12540)
#[test]
fn Terminal_cursorLeft_unsets_pending_wrap_state_with_longer_jump() {
    let mut t = t(5, 5);
    print_str(&mut t, "ABCDE");
    t.cursorLeft(3);
    assert!(!t.screens.activeScreen().unwrap().cursor.pending_wrap);
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "AXCDE");
}

// upstream test: "Terminal: cursorLeft reverse wrap with pending wrap state" (12559)
#[test]
fn Terminal_cursorLeft_reverse_wrap_with_pending_wrap_state() {
    let mut t = t(5, 5);
    t.modes.set(Mode::wraparound, true);
    t.modes.set(Mode::reverse_wrap, true);
    print_str(&mut t, "ABCDE");
    t.cursorLeft(1);
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "ABCDX");
}

// upstream test: "Terminal: cursorLeft reverse wrap extended with pending wrap state" (12613)
#[test]
fn Terminal_cursorLeft_reverse_wrap_extended_with_pending_wrap_state() {
    let mut t = t(5, 5);
    t.modes.set(Mode::wraparound, true);
    t.modes.set(Mode::reverse_wrap_extended, true);
    print_str(&mut t, "ABCDE");
    t.cursorLeft(1);
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "ABCDX");
}

// upstream test: "Terminal: cursorLeft reverse wrap" (12635)
#[test]
fn Terminal_cursorLeft_reverse_wrap() {
    let mut t = t(5, 5);
    t.modes.set(Mode::wraparound, true);
    t.modes.set(Mode::reverse_wrap, true);
    print_str(&mut t, "ABCDE1");
    t.cursorLeft(2);
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "ABCDX\n1");
}

// upstream test: "Terminal: cursorLeft reverse wrap with no soft wrap" (12656)
#[test]
fn Terminal_cursorLeft_reverse_wrap_with_no_soft_wrap() {
    let mut t = t(5, 5);
    t.modes.set(Mode::wraparound, true);
    t.modes.set(Mode::reverse_wrap, true);
    print_str(&mut t, "ABCDE");
    t.carriageReturn();
    t.linefeed().unwrap();
    t.print('1' as u32).unwrap();
    t.cursorLeft(2);
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "ABCDE\nX");
}

// upstream test: "Terminal: cursorLeft extended reverse wrap" (12700)
#[test]
fn Terminal_cursorLeft_extended_reverse_wrap() {
    let mut t = t(5, 5);
    t.modes.set(Mode::wraparound, true);
    t.modes.set(Mode::reverse_wrap_extended, true);
    print_str(&mut t, "ABCDE");
    t.carriageReturn();
    t.linefeed().unwrap();
    t.print('1' as u32).unwrap();
    t.cursorLeft(2);
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "ABCDX\n1");
}
// upstream test: "Terminal: cursorLeft reverse wrap before left margin" (12679)
#[test]
fn Terminal_cursorLeft_reverse_wrap_before_left_margin() {
    let mut t = t(5, 5);
    t.modes.set(Mode::wraparound, true);
    t.modes.set(Mode::reverse_wrap, true);
    t.setTopAndBottomMargin(3, 0);
    t.cursorLeft(1);
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "\n\nX");
}

// upstream test: "Terminal: cursorLeft extended reverse wrap bottom wraparound" (12721)
#[test]
fn Terminal_cursorLeft_extended_reverse_wrap_bottom_wraparound() {
    let mut t = t(5, 3);
    t.modes.set(Mode::wraparound, true);
    t.modes.set(Mode::reverse_wrap_extended, true);
    print_str(&mut t, "ABCDE");
    t.carriageReturn();
    t.linefeed().unwrap();
    t.print('1' as u32).unwrap();
    t.cursorLeft(1 + 5 + 1);
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "ABCDE\n1\n    X");
}

// upstream test: "Terminal: cursorLeft reverse wrap on first row" (12785)
#[test]
fn Terminal_cursorLeft_reverse_wrap_on_first_row() {
    let mut t = t(5, 5);
    t.modes.set(Mode::wraparound, true);
    t.modes.set(Mode::reverse_wrap, true);
    t.setTopAndBottomMargin(3, 0);
    t.setCursorPos(1, 2);
    t.cursorLeft(1000);
    assert_eq!(cur(&t), (0, 0));
}

// upstream test: "Terminal: cursorDown basic" (12802)
#[test]
fn Terminal_cursorDown_basic() {
    let mut t = t(5, 5);
    t.print('A' as u32).unwrap();
    t.cursorDown(10);
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "A\n\n\n\n X");
}

// upstream test: "Terminal: cursorDown above bottom scroll margin" (12819)
#[test]
fn Terminal_cursorDown_above_bottom_scroll_margin() {
    let mut t = t(5, 5);
    t.setTopAndBottomMargin(1, 3);
    t.print('A' as u32).unwrap();
    t.cursorDown(10);
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "A\n\n X");
}

// upstream test: "Terminal: cursorDown below bottom scroll margin" (12837)
#[test]
fn Terminal_cursorDown_below_bottom_scroll_margin() {
    let mut t = t(5, 5);
    t.setTopAndBottomMargin(1, 3);
    t.print('A' as u32).unwrap();
    t.setCursorPos(4, 1);
    t.cursorDown(10);
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "A\n\n\n\nX");
}

// upstream test: "Terminal: cursorDown resets wrap" (12856)
#[test]
fn Terminal_cursorDown_resets_wrap() {
    let mut t = t(5, 5);
    print_str(&mut t, "ABCDE");
    assert!(t.screens.activeScreen().unwrap().cursor.pending_wrap);
    t.cursorDown(1);
    assert!(!t.screens.activeScreen().unwrap().cursor.pending_wrap);
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "ABCDE\n    X");
}

// upstream test: "Terminal: cursorRight resets wrap" (12875)
#[test]
fn Terminal_cursorRight_resets_wrap() {
    let mut t = t(5, 5);
    print_str(&mut t, "ABCDE");
    assert!(t.screens.activeScreen().unwrap().cursor.pending_wrap);
    t.cursorRight(1);
    assert!(!t.screens.activeScreen().unwrap().cursor.pending_wrap);
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "ABCDX");
}

// upstream test: "Terminal: cursorRight to the edge of screen" (12894)
#[test]
fn Terminal_cursorRight_to_the_edge_of_screen() {
    let mut t = t(5, 5);
    t.cursorRight(100);
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "    X");
}

// upstream test: "Terminal: cursorRight left of right margin" (12910)
#[test]
fn Terminal_cursorRight_left_of_right_margin() {
    let mut t = t(5, 5);
    t.scrolling_region.right = 2;
    t.cursorRight(100);
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "  X");
}

// upstream test: "Terminal: cursorRight right of right margin" (12927)
#[test]
fn Terminal_cursorRight_right_of_right_margin() {
    let mut t = t(5, 5);
    t.scrolling_region.right = 2;
    t.setCursorPos(1, 4);
    t.cursorRight(100);
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "    X");
}
