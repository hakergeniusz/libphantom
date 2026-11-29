// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/Terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! W8 secondary lane A: 1:1 ports of Terminal.zig index/reverseIndex blocks.

use crate::terminal::{Options, Terminal};
use crate::stream::{Mode, ModeState};

fn t(cols: u16, rows: u16) -> Terminal {
    let mut state = ModeState::default();
    state.setDefault(Mode::wraparound, true);
    Terminal::init(Options { cols, rows, default_modes: state.values,
                             ..Options::default() }).expect("non-zero dimensions")
}
fn dump(x: &Terminal) -> String { x.plainString().expect("plain string") }
fn nl(t: &mut Terminal) { t.carriageReturn(); t.linefeed().unwrap(); }

// upstream test: "Terminal: reverseIndex" (11489)
#[test]
fn Terminal_reverseIndex() {
    let mut t = t(2, 5);
    t.print('A' as u32).unwrap(); nl(&mut t);
    t.print('B' as u32).unwrap(); nl(&mut t);
    t.print('C' as u32).unwrap();
    t.reverseIndex();
    t.print('D' as u32).unwrap(); nl(&mut t); nl(&mut t);
    assert_eq!(dump(&t), "A\nBD\nC");
}

// upstream test: "Terminal: reverseIndex from the top" (11517)
#[test]
fn Terminal_reverseIndex_from_the_top() {
    let mut t = t(2, 5);
    t.print('A' as u32).unwrap(); nl(&mut t);
    t.print('B' as u32).unwrap(); nl(&mut t); nl(&mut t);
    t.setCursorPos(1, 1);
    t.reverseIndex();
    t.print('D' as u32).unwrap();
    nl(&mut t);
    t.setCursorPos(1, 1);
    t.reverseIndex();
    t.print('E' as u32).unwrap(); nl(&mut t);
    assert_eq!(dump(&t), "E\nD\nA\nB");
}

// upstream test: "Terminal: reverseIndex top of scrolling region" (11551)
#[test]
fn Terminal_reverseIndex_top_of_scrolling_region() {
    let mut t = t(2, 10);
    t.setCursorPos(2, 1);
    t.print('A' as u32).unwrap(); nl(&mut t);
    t.print('B' as u32).unwrap(); nl(&mut t);
    t.print('C' as u32).unwrap(); nl(&mut t);
    t.print('D' as u32).unwrap(); nl(&mut t);
    t.setTopAndBottomMargin(2, 5);
    t.setCursorPos(2, 1);
    t.reverseIndex();
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "\nX\nA\nB\nC");
}

// upstream test: "Terminal: reverseIndex top of screen" (11585)
#[test]
fn Terminal_reverseIndex_top_of_screen() {
    let mut t = t(5, 5);
    t.print('A' as u32).unwrap();
    t.setCursorPos(2, 1); t.print('B' as u32).unwrap();
    t.setCursorPos(3, 1); t.print('C' as u32).unwrap();
    t.setCursorPos(1, 1);
    t.reverseIndex();
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "X\nA\nB\nC");
}

// upstream test: "Terminal: reverseIndex not top of screen" (11607)
#[test]
fn Terminal_reverseIndex_not_top_of_screen() {
    let mut t = t(5, 5);
    t.print('A' as u32).unwrap();
    t.setCursorPos(2, 1); t.print('B' as u32).unwrap();
    t.setCursorPos(3, 1); t.print('C' as u32).unwrap();
    t.setCursorPos(2, 1);
    t.reverseIndex();
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "X\nB\nC");
}

// upstream test: "Terminal: index outside of scrolling region" (11808)
#[test]
fn Terminal_index_outside_of_scrolling_region() {
    let mut t = t(2, 5);
    let s = t.screens.activeScreen().unwrap();
    assert_eq!(s.cursor.y, 0);
    t.setTopAndBottomMargin(2, 5);
    t.index().unwrap();
    assert_eq!(t.screens.activeScreen().unwrap().cursor.y, 1);
}

// upstream test: "Terminal: index no scroll region, top of screen" (11841)
#[test]
fn Terminal_index_no_scroll_region_top_of_screen() {
    let mut t = t(5, 5);
    t.print('A' as u32).unwrap();
    t.index().unwrap();
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "A\n X");
}

// upstream test: "Terminal: index inside scroll region" (11918)
#[test]
fn Terminal_index_inside_scroll_region() {
    let mut t = t(5, 5);
    t.setTopAndBottomMargin(1, 3);
    t.print('A' as u32).unwrap();
    t.index().unwrap();
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "A\n X");
}

// upstream test: "Terminal: index from the bottom outside of scroll region" (11820)
#[test]
fn Terminal_index_from_the_bottom_outside_of_scroll_region() {
    let mut t = t(2, 5);
    t.setTopAndBottomMargin(1, 2);
    t.setCursorPos(5, 1);
    t.print('A' as u32).unwrap();
    t.index().unwrap();
    t.print('B' as u32).unwrap();
    assert_eq!(dump(&t), "\n\n\n\nAB");
}