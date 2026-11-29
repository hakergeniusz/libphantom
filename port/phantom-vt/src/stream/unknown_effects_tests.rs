// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/stream_terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! W7 wave 3, lane A: 1:1 ports of the two unknown-sequence effect blocks.

use super::*;
use crate::terminal::{Options, Terminal};
use std::cell::{Cell, RefCell};

fn terminal() -> Terminal {
    let mut state = ModeState::default();
    state.setDefault(Mode::wraparound, true);
    Terminal::init(Options { cols: 80, rows: 24, default_modes: state.values,
                             ..Options::default() }).expect("non-zero dimensions")
}

thread_local! {
    static COUNT: Cell<usize> = const { Cell::new(0) };
    static OSC_COUNT: Cell<usize> = const { Cell::new(0) };
    static CONTENT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static TRUNCATED: Cell<bool> = const { Cell::new(false) };
    static BEL: Cell<bool> = const { Cell::new(false) };
}
fn reset() {
    COUNT.with(|v| v.set(0));
    OSC_COUNT.with(|v| v.set(0));
    CONTENT.with(|v| v.borrow_mut().clear());
    TRUNCATED.with(|v| v.set(false));
    BEL.with(|v| v.set(false));
}
fn unknown(_: &mut TerminalHandler<'_>, value: &UnknownSequenceEvent) {
    COUNT.with(|v| v.set(v.get() + 1));
    match value {
        UnknownSequenceEvent::Apc { content, truncated } => {
            CONTENT.with(|v| *v.borrow_mut() = content.clone());
            TRUNCATED.with(|v| v.set(*truncated));
        }
        UnknownSequenceEvent::Osc { content, bel, .. } => {
            OSC_COUNT.with(|v| v.set(v.get() + 1));
            CONTENT.with(|v| *v.borrow_mut() = content.clone());
            BEL.with(|v| v.set(*bel));
        }
    }
}
fn content() -> String {
    String::from_utf8_lossy(&CONTENT.with(|v| v.borrow().clone())).into_owned()
}

// upstream test: "unknown OSC effect callback" (2579)
#[test]
fn unknown_osc_effect_callback() {
    reset();
    let mut t = terminal();
    let mut h = TerminalHandler::init(&mut t);
    h.effects.unknown_sequence = Some(unknown);
    h.osc_unknown_max_bytes = 24;
    let mut s = crate::stream::engine::Stream::init(h);
    s.parser.osc_parser.unknown_max_bytes = 24;
    s.write_slice(b"\x1b]7400;status=busy\x1b\\").expect("OSC ST");
    assert_eq!(COUNT.with(|v| v.get()), 1);
    assert_eq!(content(), "7400;status=busy");
    assert!(!BEL.with(|v| v.get()));
    s.write_slice(b"\x1b]7400;?\x07").expect("OSC BEL");
    assert_eq!(COUNT.with(|v| v.get()), 2);
    assert_eq!(content(), "7400;?");
    assert!(BEL.with(|v| v.get()));
    s.write_slice(b"\x1b]74").expect("split 1");
    s.write_slice(b"00;a").expect("split 2");
    s.write_slice(b"b\x07").expect("split 3");
    assert_eq!(COUNT.with(|v| v.get()), 3);
    assert_eq!(content(), "7400;ab");
    for ch in b"\x1b]7400;cd\x1b\\" { s.write_slice(&[*ch]).expect("scalar byte"); }
    assert_eq!(COUNT.with(|v| v.get()), 4);
    assert_eq!(content(), "7400;cd");
    s.write_slice(b"\x1b]7400;x\x18").expect("CAN");
    s.write_slice(b"\x1b]7400;x\x1a").expect("SUB");
    assert_eq!(COUNT.with(|v| v.get()), 4);
}

// upstream test: "unknown APC effect callback" (2529)
#[test]
fn unknown_apc_effect_callback() {
    reset();
    let mut t = terminal();
    let mut h = TerminalHandler::init(&mut t);
    h.effects.unknown_sequence = Some(unknown);
    h.apc_unknown_max_bytes = 8;
    let mut s = crate::stream::engine::Stream::init(h);
    // The APC limit does not enable OSC capture: unknown OSCs stay ignored.
    s.write_slice(b"\x1b]999;abcdef\x07").expect("OSC ignored");
    s.write_slice(b"\x1b_abcd;payload\x1b\\").expect("APC ST");
    assert_eq!(COUNT.with(|v| v.get()), 1);
    assert_eq!(OSC_COUNT.with(|v| v.get()), 0);
    assert_eq!(content(), "abcd;pay");
    assert!(TRUNCATED.with(|v| v.get()));
    s.write_slice(b"\x1b_Xpayload\x18").expect("APC CAN");
    assert_eq!(COUNT.with(|v| v.get()), 1);
}
