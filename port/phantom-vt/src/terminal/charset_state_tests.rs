// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/Terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/charsets.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! T-0180: upstream `Terminal.zig` charset blocks enabled by the terminal-owned
//! `CharsetState` seam. Names, cases and expected strings are 1:1.

use super::{Options, Terminal};
use crate::page::{Coordinate, Point};
use crate::stream::charsets::{Charset, CharsetActiveSlot, CharsetSlot};

fn terminal(cols: u16, rows: u16) -> Terminal {
    Terminal::init(Options { cols, rows, ..Options::default() }).expect("non-zero dimensions")
}
fn origin() -> Point { Point::Screen(Coordinate { x: 0, y: 0 }) }

// upstream test: "Terminal: print charset" (Terminal.zig:8211)
#[test]
fn Terminal_print_charset() {
    let mut t = terminal(80, 80);
    t.configureCharset(CharsetSlot::G1, Charset::DecSpecial);
    t.configureCharset(CharsetSlot::G2, Charset::DecSpecial);
    t.configureCharset(CharsetSlot::G3, Charset::DecSpecial);
    assert!(!t.isDirty(origin()));
    t.print(b'`' as u32).unwrap();
    t.configureCharset(CharsetSlot::G0, Charset::Utf8);
    t.print(b'`' as u32).unwrap();
    t.configureCharset(CharsetSlot::G0, Charset::Ascii);
    t.print(b'`' as u32).unwrap();
    t.configureCharset(CharsetSlot::G0, Charset::DecSpecial);
    t.print(b'`' as u32).unwrap();
    assert_eq!("```◆", t.plainString().unwrap());
    assert!(t.isDirty(origin()));
}

// upstream test: "Terminal: print charset outside of ASCII" (8240)
#[test]
fn Terminal_print_charset_outside_of_ASCII() {
    let mut t = terminal(80, 80);
    t.configureCharset(CharsetSlot::G1, Charset::DecSpecial);
    t.configureCharset(CharsetSlot::G2, Charset::DecSpecial);
    t.configureCharset(CharsetSlot::G3, Charset::DecSpecial);
    assert!(!t.isDirty(origin()));
    t.configureCharset(CharsetSlot::G0, Charset::DecSpecial);
    t.print(b'`' as u32).unwrap();
    t.print(0x1F600).unwrap();
    assert_eq!("◆😀", t.plainString().unwrap());
    assert!(t.isDirty(origin()));
}

// upstream test: "Terminal: print wide codepoint in a charset prints it unmapped" (8265)
#[test]
fn Terminal_print_wide_codepoint_in_a_charset_prints_it_unmapped() {
    let mut t = terminal(10, 2);
    t.configureCharset(CharsetSlot::G0, Charset::DecSpecial);
    t.print(b'`' as u32).unwrap();
    t.print(0x1F600).unwrap();
    t.print(b'a' as u32).unwrap();
    assert_eq!(4, t.screens.activeScreen().unwrap().cursor.x as usize);
    assert_eq!("◆😀▒", t.plainString().unwrap());
}

// upstream test: "Terminal: print invoke charset" (8325)
#[test]
fn Terminal_print_invoke_charset() {
    let mut t = terminal(80, 80);
    t.configureCharset(CharsetSlot::G1, Charset::DecSpecial);
    t.print(b'`' as u32).unwrap();
    t.clearDirty();
    t.invokeCharset(CharsetActiveSlot::GL, CharsetSlot::G1, false);
    assert!(!t.isDirty(origin()));
    t.print(b'`' as u32).unwrap();
    assert!(t.isDirty(origin()));
    t.print(b'`' as u32).unwrap();
    t.invokeCharset(CharsetActiveSlot::GL, CharsetSlot::G0, false);
    t.print(b'`' as u32).unwrap();
    assert_eq!("`◆◆`", t.plainString().unwrap());
}

// upstream test: "Terminal: print invoke charset single" (8349)
#[test]
fn Terminal_print_invoke_charset_single() {
    let mut t = terminal(80, 80);
    t.configureCharset(CharsetSlot::G1, Charset::DecSpecial);
    t.print(b'`' as u32).unwrap();
    t.invokeCharset(CharsetActiveSlot::GL, CharsetSlot::G1, true);
    t.print(b'`' as u32).unwrap();
    t.print(b'`' as u32).unwrap();
    assert_eq!("`◆`", t.plainString().unwrap());
}

// upstream test: "Terminal: print single shift is used up by a combining
// character" (8286). The cluster decision is existing T-0173 behavior; this
// block checks the new single-shift consumption on the terminal seam.
#[test]
fn Terminal_print_single_shift_is_used_up_by_a_combining_character() {
    for cluster in [false, true] {
        let mut t = terminal(10, 2);
        t.modes.set(crate::stream::Mode::grapheme_cluster, cluster);
        t.configureCharset(CharsetSlot::G2, Charset::British);
        t.print(b'#' as u32).unwrap();
        t.invokeCharset(CharsetActiveSlot::GL, CharsetSlot::G2, true);
        t.print(0x0301).unwrap();
        assert_eq!(None, t.charset.single_shift);
        t.print(b'#' as u32).unwrap();
        assert_eq!(2, t.screens.activeScreen().unwrap().cursor.x as usize);
    }
}
