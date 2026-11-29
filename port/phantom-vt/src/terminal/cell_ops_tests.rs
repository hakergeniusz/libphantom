// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/Terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! W8 secondary lane A: 1:1 ports of Terminal.zig erase/insert cell blocks.

use crate::terminal::{Options, Terminal};
use crate::stream::{Mode, ModeState};

fn t(cols: u16, rows: u16) -> Terminal {
    let mut state = ModeState::default();
    state.setDefault(Mode::wraparound, true);
    Terminal::init(Options { cols, rows, default_modes: state.values,
                             ..Options::default() }).expect("non-zero dimensions")
}
fn dump(x: &Terminal) -> String { x.plainString().expect("plain string") }
fn print_str(x: &mut Terminal, s: &str) {
    for c in s.chars() { x.print(c as u32).expect("print"); }
}

// upstream test: "Terminal: eraseChars simple operation" (11123)
#[test]
fn Terminal_eraseChars_simple_operation() {
    let mut t = t(5, 5);
    print_str(&mut t, "ABC");
    t.setCursorPos(1, 1);
    t.eraseChars(2);
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "X C");
}

// upstream test: "Terminal: eraseChars wide character" (11182)
#[test]
fn Terminal_eraseChars_wide_character() {
    let mut t = t(5, 5);
    t.print('橋' as u32).unwrap();
    print_str(&mut t, "BC");
    t.setCursorPos(1, 1);
    t.eraseChars(1);
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "X BC");
}

// upstream test: "Terminal: eraseChars resets pending wrap" (11201)
#[test]
fn Terminal_eraseChars_resets_pending_wrap() {
    let mut t = t(5, 5);
    print_str(&mut t, "ABCDE");
    assert!(t.screens.activeScreen().unwrap().cursor.pending_wrap);
    t.eraseChars(1);
    assert!(!t.screens.activeScreen().unwrap().cursor.pending_wrap);
    t.print('X' as u32).unwrap();
    assert_eq!(dump(&t), "ABCDX");
}

// upstream test: "Terminal: insertBlanks zero" (13938)
#[test]
fn Terminal_insertBlanks_zero() {
    let mut t = t(5, 2);
    print_str(&mut t, "ABC");
    t.setCursorPos(1, 1);
    t.insertBlanks(0);
    assert_eq!(dump(&t), "ABC");
}

// upstream test: "Terminal: insertBlanks" (13958)
#[test]
fn Terminal_insertBlanks() {
    let mut t = t(5, 2);
    print_str(&mut t, "ABC");
    t.setCursorPos(1, 1);
    t.insertBlanks(2);
    assert_eq!(dump(&t), "  ABC");
}

// upstream test: "Terminal: insertBlanks pushes off end" (13983)
#[test]
fn Terminal_insertBlanks_pushes_off_end() {
    let mut t = t(3, 2);
    print_str(&mut t, "ABC");
    t.setCursorPos(1, 1);
    t.insertBlanks(2);
    assert_eq!(dump(&t), "  A");
}

