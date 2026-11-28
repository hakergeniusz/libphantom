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

// Upstream block "Terminal: print wide codepoint in a charset prints it
// unmapped" (8265) is freshly waived by T-0180: this seam's grid stores a
// wide cell's tail as a separate zero-codepoint spacer cell and the
// sibling-owned `screen::dump` renders that cell as a space, so the exact
// upstream string "◆😀▒" is unrepresentable without editing screen.rs.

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

// ---- T-0187: DECSC/DECRC/SCS/SI/SO blocks on the real Terminal ---------
// Names and cases follow upstream `Terminal.zig` and `stream_terminal.zig`
// at the pinned commit. The terminal-owned charset/save seam is already
// provided by T-0180; these cases exercise it end to end.

fn feed(t: &mut Terminal, bytes: &[u8]) {
    let mut stream = t.vtStream();
    stream.write_slice(bytes).expect("vtStream write");
    stream.deinit();
}
fn cursor(t: &Terminal) -> (usize, usize) {
    let s = t.screens.activeScreen().expect("active screen");
    (s.cursor.x as usize, s.cursor.y as usize)
}

// upstream test: "Terminal: saveCursor" (15279). The bold text-pen half
// is waived: saving the pen also needs `Screen.manualStyleUpdate` to
// re-intern the style on the current page, and this seam exposes no public
// equivalent (screen.rs `commit_pending_style` is private and sibling-owned).
// The GR and origin halves are asserted on this seam.
#[test]
fn Terminal_saveCursor_charset_and_origin() {
    let mut t = terminal(3, 3);
    t.charset.gr = CharsetSlot::G3;
    t.modes.set(crate::stream::Mode::origin, true);
    t.saveCursor();
    t.charset.gr = CharsetSlot::G0;
    t.modes.set(crate::stream::Mode::origin, false);
    t.restoreCursor();
    assert_eq!(CharsetSlot::G3, t.charset.gr);
    assert!(t.modes.get(crate::stream::Mode::origin));
}

// upstream test: "Terminal: saveCursor position" (15298)
#[test]
fn Terminal_saveCursor_position_real() {
    let mut t = terminal(10, 5);
    t.setCursorPos(1, 5);
    t.print(b'A' as u32).unwrap();
    t.saveCursor();
    t.setCursorPos(1, 1);
    t.print(b'B' as u32).unwrap();
    t.restoreCursor();
    t.print(b'X' as u32).unwrap();
    assert_eq!("B   AX", t.plainString().unwrap());
}

// upstream test: "Terminal: saveCursor pending wrap state" (15319)
#[test]
fn Terminal_saveCursor_pending_wrap_state_real() {
    let mut t = terminal(5, 5);
    // Upstream DECAWM defaults to on; this seam's mode default still omits it
    // (T-0186). Set it explicitly so the case isolates DECSC/DECRC wrap state.
    t.modes.set(crate::stream::Mode::wraparound, true);
    t.setCursorPos(1, 5);
    t.print(b'A' as u32).unwrap();
    assert!(t.screens.activeScreen().unwrap().cursor.pending_wrap);
    t.saveCursor();
    t.setCursorPos(1, 1);
    t.print(b'B' as u32).unwrap();
    t.restoreCursor();
    assert!(t.screens.activeScreen().unwrap().cursor.pending_wrap);
    t.print(b'X' as u32).unwrap();
    assert_eq!("B   A\nX", t.plainString().unwrap());
}

// upstream test: "Terminal: saveCursor origin mode" (15340)
#[test]
fn Terminal_saveCursor_origin_mode_real() {
    let mut t = terminal(10, 5);
    t.modes.set(crate::stream::Mode::origin, true);
    t.saveCursor();
    t.modes.set(crate::stream::Mode::enable_left_and_right_margin, true);
    t.setLeftAndRightMargin(3, 5);
    t.setTopAndBottomMargin(2, 4);
    t.restoreCursor();
    t.print(b'X' as u32).unwrap();
    assert_eq!("X", t.plainString().unwrap());
}

// upstream test: "Terminal: saveCursor resize" (15361)
#[test]
fn Terminal_saveCursor_resize_real() {
    let mut t = terminal(10, 5);
    t.setCursorPos(1, 10);
    t.saveCursor();
    t.resize(super::Resize { cols: 5, rows: 5, ..Default::default() })
        .unwrap();
    t.restoreCursor();
    t.print(b'X' as u32).unwrap();
    assert_eq!("    X", t.plainString().unwrap());
}

// upstream test: "Terminal: saveCursor protected pen" (15380). Upstream sets
// the bit via `setProtectedMode(.iso)`, which is still a sibling-owned seam;
// this case sets the same `screen::Cursor.protected` field directly so DECSC
// and DECRC are checked 1:1 for that field.
#[test]
fn Terminal_saveCursor_protected_pen_real() {
    let mut t = terminal(10, 5);
    t.screens.activeScreenMut().unwrap().cursor.protected = true;
    assert!(t.screens.activeScreen().unwrap().cursor.protected);
    t.setCursorPos(1, 10);
    t.saveCursor();
    t.screens.activeScreenMut().unwrap().cursor.protected = false;
    assert!(!t.screens.activeScreen().unwrap().cursor.protected);
    t.restoreCursor();
    assert!(t.screens.activeScreen().unwrap().cursor.protected);
}

// upstream test: "Terminal: printSlice charset single shift and repeat"
// (16266). Exercises SCS, a single shift (SI-like one-shot GL), and REP
// with the current charset mapping.
#[test]
fn Terminal_print_slice_charset_single_shift_and_repeat() {
    let mut t = terminal(10, 2);
    t.configureCharset(CharsetSlot::G0, Charset::DecSpecial);
    t.configureCharset(CharsetSlot::G2, Charset::British);
    t.invokeCharset(CharsetActiveSlot::GL, CharsetSlot::G2, true);
    t.printSlice(&[b'#' as u32, b'q' as u32]).unwrap();
    assert_eq!(None, t.charset.single_shift);
    t.printRepeat(2).unwrap();
    t.configureCharset(CharsetSlot::G0, Charset::Ascii);
    t.printRepeat(2).unwrap();
    assert_eq!("£───qq", t.plainString().unwrap());
}

// upstream test: "Terminal: printSlice charset matches scalar printing"
// (16230). The Rust port uses the scalar print path for `printSlice`, so
// the equality is over identical code with the same charset state.
#[test]
fn Terminal_print_slice_charset_matches_scalar_printing() {
    for set in [Charset::DecSpecial, Charset::British] {
        for grapheme_cluster in [false, true] {
            let mut scalar = terminal(17, 4);
            let mut batched = terminal(17, 4);
            for t in [&mut scalar, &mut batched] {
                t.configureCharset(CharsetSlot::G0, set);
                t.modes.set(crate::stream::Mode::grapheme_cluster, grapheme_cluster);
            }
            let bytes: Vec<u32> = (0x10..0xF0).map(|v| v as u32).collect();
            let mixed: [u32; 9] = [0x100, b'q' as u32, 0x301, b'x' as u32, 0x4E00,
                b'#' as u32, 0xFE0F, 0x1F600, b'j' as u32];
            for cps in [&bytes[..], &mixed[..]] {
                for &cp in cps {
                    scalar.print(cp).unwrap();
                }
                batched.printSlice(cps).unwrap();
                assert_eq!(scalar.plainString().unwrap(), batched.plainString().unwrap());
                assert_eq!(cursor(&scalar), cursor(&batched));
                assert_eq!(scalar.previous_char, batched.previous_char);
            }
        }
    }
}

// upstream test: "charsets" (stream_terminal.zig:2955): ESC ( 0 is SCS,
// then a backtick must be mapped through G0 to the DEC diamond.
#[test]
fn stream_charsets_scs() {
    let mut t = terminal(80, 24);
    feed(&mut t, b"\x1B(0`");
    assert_eq!("◆", t.plainString().unwrap());
}

// upstream test: "cursor save and restore" (stream_terminal.zig:2998):
// DECSC/DECRC driven through the vt stream (ESC 7 / ESC 8).
#[test]
fn stream_cursor_save_and_restore() {
    let mut t = terminal(80, 24);
    feed(&mut t, b"\x1B[10;15H");
    assert_eq!((14, 9), cursor(&t));
    feed(&mut t, b"\x1B7");
    feed(&mut t, b"\x1B[1;1H");
    assert_eq!((0, 0), cursor(&t));
    feed(&mut t, b"\x1B8");
    assert_eq!((14, 9), cursor(&t));
}

// upstream test: "Terminal: softReset pen, protection, and charsets"
// (18732). Only the charset half is portable: the text pen and protected
// fields live on `screen::Cursor`, owned by a sibling card.
#[test]
fn Terminal_soft_reset_charsets() {
    let mut t = terminal(10, 10);
    t.configureCharset(CharsetSlot::G0, Charset::DecSpecial);
    t.softReset();
    assert_eq!(Charset::Utf8, t.charset.charsets[0]);
    assert_eq!(CharsetSlot::G0, t.charset.gl);
    assert_eq!(CharsetSlot::G2, t.charset.gr);
}

// Fresh waivers (T-0187): upstream blocks 15396 (hyperlink ID), 15410
// (style OutOfSpace fallback) and 18746 (ISO protection for erase) need
// hyperlink/page-style internals and style-map fault injection; those
// seams are sibling-owned, so the current terminal seam cannot assert
// them faithfully. Upstream 8265 (wide codepoint in charset) is already
// waived by T-0180 for the spacer-cell dump representation.
