// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/stream_terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/stream.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/dcs.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminfo/Source.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! T-0324/T-0325/T-0326: response-delivery blocks unlocked by the wired DCS
//! handler, Effects.write_pty, DECRQM and the kitty keyboard flag stack.
//! Names, byte sequences and assertions mirror the upstream test blocks 1:1.

use super::*;
use crate::terminal::{Options, Terminal};
use std::cell::{Cell, RefCell};

fn terminal(cols: u16, rows: u16) -> Terminal {
    let mut state = ModeState::default();
    state.setDefault(Mode::wraparound, true);
    Terminal::init(Options {
        cols,
        rows,
        default_modes: state.values,
        ..Options::default()
    })
    .expect("non-zero dimensions")
}

thread_local! {
    static LAST: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static CALLS: Cell<usize> = const { Cell::new(0) };
}

fn reset() {
    LAST.with(|v| v.borrow_mut().clear());
    CALLS.with(|c| c.set(0));
}

fn write_pty(_: &mut TerminalHandler<'_>, data: &[u8]) {
    LAST.with(|v| *v.borrow_mut() = data.to_vec());
    CALLS.with(|c| c.set(c.get() + 1));
}

fn build<'a>(t: &'a mut Terminal, with_write: bool) -> Stream<TerminalHandler<'a>> {
    let mut handler = TerminalHandler::init(t);
    if with_write {
        handler.effects.write_pty = Some(write_pty);
    }
    Stream::init(handler)
}

fn last() -> String {
    String::from_utf8_lossy(&LAST.with(|v| v.borrow().clone())).into_owned()
}
fn calls() -> usize { CALLS.with(|c| c.get()) }

fn hex(input: &[u8]) -> String {
    const D: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(input.len() * 2);
    for &b in input {
        out.push(D[(b >> 4) as usize] as char);
        out.push(D[(b & 0xF) as usize] as char);
    }
    out
}

// upstream test: "DECRQSS responses" (stream_terminal.zig:3098)
#[test]
fn decrqss_responses() {
    reset();
    let mut t = terminal(80, 24);
    let mut s = build(&mut t, true);
    for (input, expected) in [
        ("\x1B[1m\x1BP$qm\x1B\\", "\x1BP1$r0;1m\x1B\\"),
        ("\x1B[0;53m\x1BP$qm\x1B\\", "\x1BP1$r0;53m\x1B\\"),
        (
            "\x1B[0;1;3;4:3;38;5;100;48;2;1;2;3m\x1BP$qm\x1B\\",
            "\x1BP1$r0;1;3;4:3;38:5:100;48:2::1:2:3m\x1B\\",
        ),
    ] {
        reset();
        s.write_slice(input.as_bytes()).unwrap();
        assert_eq!(1, calls());
        assert_eq!(expected, last());
    }
    s.write_slice(b"\x1B[0;53m").unwrap();
    // Requests larger than the parser's fixed request buffer are ignored,
    // and the next DCS command must still be processed normally.
    reset();
    s.write_slice(b"\x1BP$qfoo\x1B\\").unwrap();
    assert_eq!(0, calls());
    assert!(!s.handler.semantic_failure);
    s.write_slice(b"\x1BP$qm\x1B\\").unwrap();
    assert_eq!(1, calls());
    assert_eq!("\x1BP1$r0;53m\x1B\\", last());
}

// upstream test: "DECRQSS without write effect is ignored" (3160)
#[test]
fn decrqss_without_write_effect_is_ignored() {
    reset();
    let mut t = terminal(80, 24);
    let mut s = build(&mut t, false);
    s.write_slice(b"\x1BP$qm\x1B\\").unwrap();
    assert!(!s.handler.semantic_failure);
}

// upstream test: "XTGETTCAP responses" (3175)
#[test]
fn xtgettcap_responses() {
    reset();
    let mut t = terminal(80, 24);
    let mut s = build(&mut t, true);
    let co = format!("\x1BP+q{}\x1B\\", hex(b"Co"));
    let am = format!("\x1BP+q{}\x1B\\", hex(b"am"));
    let expected_co = format!("\x1BP1+r{}={}\x1B\\", hex(b"Co"), hex(b"256"));
    let expected_am = format!("\x1BP1+r{}\x1B\\", hex(b"am"));

    reset();
    s.write_slice(co.as_bytes()).unwrap();
    assert_eq!(1, calls());
    assert_eq!(expected_co, last());
    reset();
    s.write_slice(am.as_bytes()).unwrap();
    assert_eq!(1, calls());
    assert_eq!(expected_am, last());

    // One response per requested key; lowercase hex is normalised by the
    // DCS unhook. The capture holds the last ("Co") reply.
    reset();
    let mixed = format!("\x1BP+q616d;436f\x1B\\");
    s.write_slice(mixed.as_bytes()).unwrap();
    assert_eq!(2, calls());
    assert_eq!(expected_co, last());

    // Unknown and malformed keys are skipped without an error.
    reset();
    s.write_slice(b"\x1BP+q57484f;35;4747\x1B\\").unwrap();
    assert_eq!(0, calls());
    assert!(!s.handler.semantic_failure);
}

// upstream test: "XTGETTCAP without write effect is ignored" (3241)
#[test]
fn xtgettcap_without_write_effect_is_ignored() {
    reset();
    let mut t = terminal(80, 24);
    let mut s = build(&mut t, false);
    let query = format!("\x1BP+q{};{}\x1B\\", hex(b"TN"), hex(b"am"));
    s.write_slice(query.as_bytes()).unwrap();
    assert!(!s.handler.semantic_failure);
}

// upstream test: "XTGETTCAP TN responses" (3257)
#[test]
fn xtgettcap_tn_responses() {
    reset();
    let mut t = terminal(80, 24);
    let mut s = build(&mut t, true);
    let tn = format!("\x1BP+q{}\x1B\\", hex(b"TN"));
    s.write_slice(tn.as_bytes()).unwrap();
    assert_eq!(0, calls());

    s.handler.terminfo_name = Some(b"xterm-256color".to_vec());
    s.write_slice(tn.as_bytes()).unwrap();
    assert_eq!(1, calls());
    assert_eq!(format!("\x1BP1+r{}={}\x1B\\", hex(b"TN"), hex(b"xterm-256color")), last());

    const MAX_NAME: usize = 128;
    let max_name = vec![b'a'; MAX_NAME];
    s.handler.terminfo_name = Some(max_name.clone());
    reset();
    s.write_slice(tn.as_bytes()).unwrap();
    assert_eq!(1, calls());
    assert_eq!(format!("\x1BP1+r{}={}\x1B\\", hex(b"TN"), hex(&max_name)), last());

    // An empty name is silent; "Co" is still answered.
    s.handler.terminfo_name = Some(Vec::new());
    reset();
    let both = format!("\x1BP+q{};{}\x1B\\", hex(b"TN"), hex(b"Co"));
    s.write_slice(both.as_bytes()).unwrap();
    assert_eq!(1, calls());
    assert_eq!(format!("\x1BP1+r{}={}\x1B\\", hex(b"Co"), hex(b"256")), last());

    // As are names beyond the maximum length.
    s.handler.terminfo_name = Some(vec![b'a'; MAX_NAME + 1]);
    reset();
    s.write_slice(tn.as_bytes()).unwrap();
    assert_eq!(0, calls());
    assert!(!s.handler.semantic_failure);
}

// upstream test: "ignores query actions" (3428)
#[test]
fn ignores_query_actions() {
    reset();
    let mut t = terminal(80, 24);
    let mut s = build(&mut t, false);
    for bytes in [
        &b"\x1B[c"[..], &b"\x1B[5n"[..], &b"\x1B[6n"[..],
        &b"\x1B]4;0;?\x1B\\"[..], &b"\x1B]21;foreground=?\x1B\\"[..],
        &b"\x1B]52;c;%%%invalid-base64%%%\x1B\\"[..],
        &b"\x1B_Ga=p,i=999\x1B\\"[..], &b"\x1B_25a1;r;cp=41;%%%invalid%%%\x1B\\"[..],
    ] {
        s.write_slice(bytes).unwrap();
    }
    assert!(!s.handler.semantic_failure);
    drop(s);
    t.print('T' as u32).unwrap();
    t.print('e' as u32).unwrap();
    t.print('s' as u32).unwrap();
    t.print('t' as u32).unwrap();
    assert_eq!("Test", t.plainString().unwrap());
}

// upstream test: "request mode DECRQM with write_pty callback" (5594)
#[test]
fn request_mode_decrqm_with_write_pty_callback() {
    reset();
    let mut t = terminal(80, 24);
    {
        let mut s = build(&mut t, false);
        s.write_slice(b"\x1B[?7$p").unwrap();
        s.write_slice(b"\x1B[4$p").unwrap();
    }
    t.fullReset();

    let mut s = build(&mut t, true);
    s.write_slice(b"\x1B[?7$p").unwrap();
    assert_eq!("\x1B[?7;1$y", last());
    s.write_slice(b"\x1B[?7l").unwrap();
    s.write_slice(b"\x1B[?7$p").unwrap();
    assert_eq!("\x1B[?7;2$y", last());
    s.write_slice(b"\x1B[?32775$p").unwrap();
    assert_eq!("\x1B[?32775;0$y", last());
    s.write_slice(b"\x1B[?9999$p").unwrap();
    assert_eq!("\x1B[?9999;0$y", last());
    s.write_slice(b"\x1B[?117$p").unwrap();
    assert_eq!("\x1B[?117;4$y", last());
}

// upstream test: "request mode DECRQM ANSI responses" (5653)
#[test]
fn request_mode_decrqm_ansi_responses() {
    reset();
    let mut t = terminal(80, 24);
    let mut s = build(&mut t, true);
    for (num, mode) in [(2u16, Mode::disable_keyboard), (4, Mode::insert),
                        (12, Mode::send_receive_mode), (20, Mode::linefeed)] {
        for enabled in [false, true, false] {
            let set = format!("\x1B[{}h", num);
            let clear = format!("\x1B[{}l", num);
            s.write_slice(if enabled { set.as_bytes() } else { clear.as_bytes() }).unwrap();
            assert_eq!(enabled, s.handler.terminal.modes.get(mode));
            let query = format!("\x1B[{} $p", num).replace(' ', "");
            let bytes = query.as_bytes();
            for split in 0..=bytes.len() {
                reset();
                s.write_slice(&bytes[..split]).unwrap();
                if split < bytes.len() { assert_eq!(0, calls()); }
                s.write_slice(&bytes[split..]).unwrap();
                assert_eq!(1, calls());
                assert_eq!(format!("\x1B[{};{}$y", num, if enabled { 1 } else { 2 }), last());
                assert_eq!(enabled, s.handler.terminal.modes.get(mode));
            }
        }
    }

    s.write_slice(b"\x1B[4h\x1B[?4l").unwrap();
    for (query, expected) in [
        ("\x1B[4$p", "\x1B[4;1$y"), ("\x1B[?4$p", "\x1B[?4;2$y"),
        ("\x1B[9999$p", "\x1B[9999;0$y"),
        ("\x1B[1$p", "\x1B[1;4$y"), ("\x1B[19$p", "\x1B[19;4$y"),
    ] {
        reset();
        s.write_slice(query.as_bytes()).unwrap();
        assert_eq!(1, calls());
        assert_eq!(expected, last());
    }
}

// upstream test: "kitty_keyboard_query" (5843)
#[test]
fn kitty_keyboard_query() {
    reset();
    let mut t = terminal(80, 24);
    let mut s = build(&mut t, true);
    s.write_slice(b"\x1B[?u").unwrap();
    assert_eq!("\x1B[?0u", last());
    s.write_slice(b"\x1B[>1u").unwrap();
    s.write_slice(b"\x1B[?u").unwrap();
    assert_eq!("\x1B[?1u", last());
}

// upstream test: "XTCHECKSUM ignored without xt checksum report" (6296)
#[test]
fn xtchecksum_ignored_without_xt_checksum_report() {
    let mut t = terminal(80, 24);
    let mut s = build(&mut t, false);
    assert_eq!(crate::terminal::XtChecksumFlags::default(), s.handler.terminal.flags.xt_checksum);
    s.write_slice(b"\x1B[1#y").unwrap();
    assert_eq!(crate::terminal::XtChecksumFlags::default(), s.handler.terminal.flags.xt_checksum);
    s.handler.xt_checksum_report = true;
    s.write_slice(b"\x1B[5#y").unwrap();
    let flags = s.handler.terminal.flags.xt_checksum;
    assert!(flags.positive);
    assert!(flags.no_trim);
    assert!(!flags.full);
}

// upstream test: "Terminal: default xt checksum survives resets" (Terminal.zig:18634)
#[test]
fn terminal_default_xt_checksum_survives_resets() {
    let mut t = terminal(10, 10);
    // Options.default_xt_checksum is absent from the T-0168 seam; the two
    // field assignments below are the faithful equivalent of that option.
    t.default_xt_checksum = crate::terminal::XtChecksumFlags { positive: true, ..Default::default() };
    t.flags.xt_checksum = t.default_xt_checksum;
    assert!(t.flags.xt_checksum.positive);

    t.flags.xt_checksum = crate::terminal::XtChecksumFlags { full: true, ..Default::default() };
    t.fullReset();
    assert!(t.flags.xt_checksum.positive);

    t.setDefaultXtChecksum(crate::terminal::XtChecksumFlags { no_trim: true, ..Default::default() });
    assert!(t.flags.xt_checksum.no_trim);
    t.fullReset();
    assert!(t.flags.xt_checksum.no_trim);

    t.flags.xt_checksum = crate::terminal::XtChecksumFlags { full: true, ..Default::default() };
    t.softReset();
    assert!(t.flags.xt_checksum.no_trim);
}
