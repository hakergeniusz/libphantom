// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/stream_terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! T-0323/T-0324/T-0325: 1:1 ports of the upstream stream_terminal.zig
//! clipboard effect blocks. Names, byte sequences and assertions mirror the
//! Zig tests; the reply-ctx pair is represented by clipboard_io::Reply.

use super::*;
use crate::terminal::{Options, Terminal};
use clipboard_io::{Content, Direction, ReadResult, WriteResult};
use std::cell::{Cell, RefCell};

fn terminal() -> Terminal {
    let mut state = ModeState::default();
    state.setDefault(Mode::wraparound, true);
    Terminal::init(Options { cols: 80, rows: 24, default_modes: state.values,
                             ..Options::default() }).expect("non-zero dimensions")
}

thread_local! {
    static RESPONSES: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static WRITE_COUNT: Cell<usize> = const { Cell::new(0) };
    static WRITE_RESULT: RefCell<Option<WriteResult>> =
        const { RefCell::new(Some(WriteResult::Success { remember: false })) };
    static WRITE_REPLY_TWICE: Cell<bool> = const { Cell::new(false) };
    static LOCATION: Cell<clipboard_io::Location> = const { Cell::new(clipboard_io::Location::Standard) };
    static CONTENTS_LEN: Cell<usize> = const { Cell::new(0) };
    static MIMES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static DATAS: RefCell<Vec<Vec<u8>>> = const { RefCell::new(Vec::new()) };
    static NAME: RefCell<String> = const { RefCell::new(String::new()) };
    static GRANTED: Cell<bool> = const { Cell::new(false) };
    static CAN_REMEMBER: Cell<bool> = const { Cell::new(false) };
    static READ_COUNT: Cell<usize> = const { Cell::new(0) };
    static READ_RESULT: RefCell<Option<ReadResult>> = const { RefCell::new(None) };
    static READ_REPLY_TWICE: Cell<bool> = const { Cell::new(false) };
    static READ_MIMES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static READ_LIST: Cell<bool> = const { Cell::new(false) };
}

fn reset() {
    RESPONSES.with(|v| v.borrow_mut().clear());
    WRITE_COUNT.with(|v| v.set(0));
    WRITE_RESULT.with(|v| *v.borrow_mut() = Some(WriteResult::Success { remember: false }));
    WRITE_REPLY_TWICE.with(|v| v.set(false));
    LOCATION.with(|v| v.set(clipboard_io::Location::Standard));
    CONTENTS_LEN.with(|v| v.set(0));
    MIMES.with(|v| v.borrow_mut().clear());
    DATAS.with(|v| v.borrow_mut().clear());
    NAME.with(|v| v.borrow_mut().clear());
    GRANTED.with(|v| v.set(false));
    CAN_REMEMBER.with(|v| v.set(false));
    READ_COUNT.with(|v| v.set(0));
    READ_RESULT.with(|v| *v.borrow_mut() = None);
    READ_REPLY_TWICE.with(|v| v.set(false));
    READ_MIMES.with(|v| v.borrow_mut().clear());
    READ_LIST.with(|v| v.set(false));
}

fn write_pty(_: &mut TerminalHandler<'_>, data: &[u8]) {
    RESPONSES.with(|v| v.borrow_mut().extend_from_slice(data));
}
fn response() -> String {
    String::from_utf8_lossy(&RESPONSES.with(|v| v.borrow().clone())).into_owned()
}
fn write_result() -> Option<WriteResult> { WRITE_RESULT.with(|v| *v.borrow()) }
fn set_write_result(r: Option<WriteResult>) { WRITE_RESULT.with(|v| *v.borrow_mut() = r); }
fn read_result() -> Option<ReadResult> { READ_RESULT.with(|v| v.borrow().clone()) }
fn set_read_result(r: Option<ReadResult>) { READ_RESULT.with(|v| *v.borrow_mut() = r); }

fn clipboard_write(_: &mut TerminalHandler<'_>, w: &clipboard_io::Write<'_>) {
    WRITE_COUNT.with(|v| v.set(v.get() + 1));
    LOCATION.with(|v| v.set(w.location));
    CONTENTS_LEN.with(|v| v.set(w.contents.len()));
    MIMES.with(|v| *v.borrow_mut() = w.contents.iter().map(|c| c.mime.clone()).collect());
    DATAS.with(|v| *v.borrow_mut() = w.contents.iter().map(|c| c.data.clone()).collect());
    NAME.with(|v| *v.borrow_mut() = w.name.to_string());
    GRANTED.with(|v| v.set(w.granted));
    CAN_REMEMBER.with(|v| v.set(w.can_remember));
    if let Some(r) = write_result() { w.reply.set_once(r); }
    if WRITE_REPLY_TWICE.with(|v| v.get()) {
        w.reply.set_once(WriteResult::IoError);
    }
}

fn clipboard_read(_: &mut TerminalHandler<'_>, r: &clipboard_io::Read<'_>) {
    READ_COUNT.with(|v| v.set(v.get() + 1));
    LOCATION.with(|v| v.set(r.location));
    READ_MIMES.with(|v| *v.borrow_mut() = r.mimes.iter().map(|s| s.to_string()).collect());
    READ_LIST.with(|v| v.set(r.list));
    NAME.with(|v| *v.borrow_mut() = r.name.to_string());
    GRANTED.with(|v| v.set(r.granted));
    CAN_REMEMBER.with(|v| v.set(r.can_remember));
    if let Some(result) = read_result() { r.reply.set_once(result); }
    if READ_REPLY_TWICE.with(|v| v.get()) {
        r.reply.set_once(ReadResult::Success { contents: vec![], available: vec![], remember: false });
    }
}

fn mime_at(i: usize) -> String { MIMES.with(|v| v.borrow()[i].clone()) }
fn data_at(i: usize) -> Vec<u8> { DATAS.with(|v| v.borrow()[i].clone()) }
fn read_mime_at(i: usize) -> String { READ_MIMES.with(|v| v.borrow()[i].clone()) }

fn feed(s: &mut crate::stream::engine::Stream<TerminalHandler<'_>>, bytes: &str) {
    s.write_slice(bytes.as_bytes()).expect("VT dispatch succeeded");
}

// upstream test: "kitty clipboard write transaction round trip" (4774)
#[test]
fn kitty_clipboard_write_transaction_round_trip() {
    reset();
    let mut t = terminal();
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    h.effects.clipboard_write = Some(clipboard_write);
    let mut s = crate::stream::engine::Stream::init(h);
    feed(&mut s, "\x1b]5522;type=write:id=42\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata:mime=dGV4dC9wbGFpbg==;R2hvc3Q=\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata:mime=dGV4dC9wbGFpbg==;dHk=\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata:mime=dGV4dC9odG1s;PGI+aGk8L2I+\x1b\\");
    feed(&mut s, "\x1b]5522;type=walias:mime=dGV4dC9wbGFpbg==;VEVYVCBVVEY4X1NUUklORw==\x1b\\");
    assert_eq!(WRITE_COUNT.with(|v| v.get()), 0);
    assert_eq!(response(), "");
    feed(&mut s, "\x1b]5522;type=wdata\x1b\\");
    assert_eq!(WRITE_COUNT.with(|v| v.get()), 1);
    assert_eq!(LOCATION.with(|v| v.get()), clipboard_io::Location::Standard);
    assert_eq!(CONTENTS_LEN.with(|v| v.get()), 4);
    assert_eq!(mime_at(0), "text/plain");
    assert_eq!(data_at(0).as_slice(), b"Ghostty".as_slice());
    assert_eq!(mime_at(1), "text/html");
    assert_eq!(data_at(1).as_slice(), b"<b>hi</b>".as_slice());
    assert_eq!(mime_at(2), "TEXT");
    assert_eq!(data_at(2).as_slice(), b"Ghostty".as_slice());
    assert_eq!(mime_at(3), "UTF8_STRING");
    assert_eq!(data_at(3).as_slice(), b"Ghostty".as_slice());
    assert_eq!(response(), "\x1b]5522;type=write:status=DONE:id=42\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata\x1b\\");
    assert_eq!(WRITE_COUNT.with(|v| v.get()), 1);
}

// upstream test: "kitty clipboard write result maps to response status" (4820)
#[test]
fn kitty_clipboard_write_result_maps_to_response_status() {
    reset();
    let mut t = terminal();
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    h.effects.clipboard_write = Some(clipboard_write);
    let mut s = crate::stream::engine::Stream::init(h);
    let cases: [(Option<WriteResult>, &str); 7] = [
        (Some(WriteResult::Success { remember: false }), "\x1b]5522;type=write:status=DONE\x1b\\"),
        (Some(WriteResult::Denied), "\x1b]5522;type=write:status=EPERM\x1b\\"),
        (Some(WriteResult::Unsupported), "\x1b]5522;type=write:status=ENOSYS\x1b\\"),
        (Some(WriteResult::Busy), "\x1b]5522;type=write:status=EBUSY\x1b\\"),
        (Some(WriteResult::InvalidData), "\x1b]5522;type=write:status=EINVAL\x1b\\"),
        (Some(WriteResult::IoError), "\x1b]5522;type=write:status=EIO\x1b\\"),
        (None, "\x1b]5522;type=write:status=EPERM\x1b\\"),
    ];
    for (result, expected) in cases {
        reset();
        set_write_result(result);
        feed(&mut s, "\x1b]5522;type=write\x1b\\");
        feed(&mut s, "\x1b]5522;type=wdata\x1b\\");
        assert_eq!(WRITE_COUNT.with(|v| v.get()), 1);
        assert_eq!(CONTENTS_LEN.with(|v| v.get()), 0);
        assert_eq!(response(), expected);
    }
    reset();
    WRITE_REPLY_TWICE.with(|v| v.set(true));
    feed(&mut s, "\x1b]5522;type=write\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata\x1b\\");
    assert_eq!(response(), "\x1b]5522;type=write:status=DONE\x1b\\");
    reset();
    feed(&mut s, "\x1b]5522;type=write:loc=primary\x07");
    feed(&mut s, "\x1b]5522;type=wdata\x07");
    assert_eq!(LOCATION.with(|v| v.get()), clipboard_io::Location::Primary);
    assert_eq!(response(), "\x1b]5522;type=write:status=DONE\x07");
    reset();
    set_write_result(Some(WriteResult::Unsupported));
    feed(&mut s, "\x1b]5522;type=write:loc=primary:id=p1\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata\x1b\\");
    assert_eq!(response(), "\x1b]5522;type=write:status=ENOSYS:id=p1\x1b\\");
}

// upstream test: "kitty clipboard write without clipboard effect responds ENOSYS" (4892)
#[test]
fn kitty_clipboard_write_without_clipboard_effect_responds_enosys() {
    reset();
    let mut t = terminal();
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    let mut s = crate::stream::engine::Stream::init(h);
    feed(&mut s, "\x1b]5522;type=write:id=x\x1b\\");
    assert_eq!(response(), "\x1b]5522;type=write:status=ENOSYS:id=x\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata:mime=dGV4dC9wbGFpbg==;R2hvc3Q=\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata\x1b\\");
    assert_eq!(response(), "\x1b]5522;type=write:status=ENOSYS:id=x\x1b\\");
}

// upstream test: "kitty clipboard read without effect is denied with EPERM" (4919)
#[test]
fn kitty_clipboard_read_without_effect_is_denied_with_eperm() {
    reset();
    let mut t = terminal();
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    h.effects.clipboard_write = Some(clipboard_write);
    let mut s = crate::stream::engine::Stream::init(h);
    feed(&mut s, "\x1b]5522;type=read:loc=primary:id=*4 2*;dGV4dC9wbGFpbg==\x1b\\");
    assert_eq!(response(), "\x1b]5522;type=read:status=EPERM:id=42\x1b\\");
    reset();
    feed(&mut s, "\x1b]5522;type=read\x07");
    assert_eq!(response(), "\x1b]5522;type=read:status=EPERM\x07");
    reset();
    feed(&mut s, "\x1b]5522;type=read;!!!\x1b\\");
    assert_eq!(response(), "");
}

// upstream test: "kitty clipboard read round trip" (4954)
#[test]
fn kitty_clipboard_read_round_trip() {
    reset();
    let mut t = terminal();
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    h.effects.clipboard_read = Some(clipboard_read);
    let mut s = crate::stream::engine::Stream::init(h);
    set_read_result(Some(ReadResult::Success {
        contents: vec![
            Content { mime: "image/png".into(), data: b"\x89PNG".to_vec() },
            Content { mime: "text/html".into(), data: b"<b>hi</b>".to_vec() },
            Content { mime: "text/plain".into(), data: b"Ghostty".to_vec() },
        ],
        available: vec!["text/plain".into(), "text/html".into()], remember: false }));
    feed(&mut s, "\x1b]5522;type=read:loc=primary:id=r1;LiB0ZXh0L3BsYWluIHRleHQvaHRtbA==\x1b\\");
    assert_eq!(READ_COUNT.with(|v| v.get()), 1);
    assert_eq!(LOCATION.with(|v| v.get()), clipboard_io::Location::Primary);
    assert_eq!(READ_MIMES.with(|v| v.borrow().len()), 2);
    assert_eq!(read_mime_at(0), "text/plain");
    assert_eq!(read_mime_at(1), "text/html");
    assert!(READ_LIST.with(|v| v.get()));
    assert_eq!(NAME.with(|v| v.borrow().clone()), "");
    assert!(!GRANTED.with(|v| v.get()));
    assert!(!CAN_REMEMBER.with(|v| v.get()));
    assert_eq!(response(),
        concat!("\x1b]5522;type=read:status=OK:loc=primary:id=r1\x1b\\",
                "\x1b]5522;type=read:status=DATA:id=r1:mime=Lg==;dGV4dC9wbGFpbiB0ZXh0L2h0bWwK\x1b\\",
                "\x1b]5522;type=read:status=DATA:id=r1:mime=dGV4dC9wbGFpbg==;R2hvc3R0eQ==\x1b\\",
                "\x1b]5522;type=read:status=DATA:id=r1:mime=dGV4dC9odG1s;PGI+aGk8L2I+\x1b\\",
                "\x1b]5522;type=read:status=DONE:id=r1\x1b\\"));
    RESPONSES.with(|v| v.borrow_mut().clear());
    feed(&mut s, "\x1b]5522;type=read:id=r2;dGV4dC9wbGFpbg==\x07");
    assert_eq!(LOCATION.with(|v| v.get()), clipboard_io::Location::Standard);
    assert!(!READ_LIST.with(|v| v.get()));
    assert_eq!(response(),
        concat!("\x1b]5522;type=read:status=OK:id=r2\x07",
                "\x1b]5522;type=read:status=DATA:id=r2:mime=dGV4dC9wbGFpbg==;R2hvc3R0eQ==\x07",
                "\x1b]5522;type=read:status=DONE:id=r2\x07"));
    RESPONSES.with(|v| v.borrow_mut().clear());
    feed(&mut s, "\x1b]5522;type=read;Lg==\x1b\\");
    assert_eq!(READ_MIMES.with(|v| v.borrow().len()), 0);
    assert!(READ_LIST.with(|v| v.get()));
    assert_eq!(response(),
        concat!("\x1b]5522;type=read:status=OK\x1b\\",
                "\x1b]5522;type=read:status=DATA:mime=Lg==;dGV4dC9wbGFpbiB0ZXh0L2h0bWwK\x1b\\",
                "\x1b]5522;type=read:status=DONE\x1b\\"));
}

// upstream test: "kitty clipboard read result maps to response status" (5028)
#[test]
fn kitty_clipboard_read_result_maps_to_response_status() {
    reset();
    let mut t = terminal();
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    h.effects.clipboard_read = Some(clipboard_read);
    let mut s = crate::stream::engine::Stream::init(h);
    let cases: [(Option<ReadResult>, &str); 6] = [
        (Some(ReadResult::Denied), "\x1b]5522;type=read:status=EPERM:id=x\x1b\\"),
        (Some(ReadResult::Unsupported), "\x1b]5522;type=read:status=ENOSYS:id=x\x1b\\"),
        (Some(ReadResult::Busy), "\x1b]5522;type=read:status=EBUSY:id=x\x1b\\"),
        (Some(ReadResult::IoError), "\x1b]5522;type=read:status=EIO:id=x\x1b\\"),
        (None, "\x1b]5522;type=read:status=EPERM:id=x\x1b\\"),
        (Some(ReadResult::Success { contents: vec![], available: vec![], remember: false }),
         concat!("\x1b]5522;type=read:status=OK:id=x\x1b\\",
                 "\x1b]5522;type=read:status=DONE:id=x\x1b\\")),
    ];
    for (result, expected) in cases {
        reset();
        set_read_result(result);
        feed(&mut s, "\x1b]5522;type=read:id=x;dGV4dC9wbGFpbg==\x1b\\");
        assert_eq!(READ_COUNT.with(|v| v.get()), 1);
        assert_eq!(response(), expected);
    }
    reset();
    set_read_result(Some(ReadResult::Success {
        contents: vec![Content { mime: "text/plain".into(), data: b"hello".to_vec() }],
        available: vec![], remember: false }));
    READ_REPLY_TWICE.with(|v| v.set(true));
    feed(&mut s, "\x1b]5522;type=read;dGV4dC9wbGFpbg==\x1b\\");
    assert_eq!(response(),
        concat!("\x1b]5522;type=read:status=OK\x1b\\",
                "\x1b]5522;type=read:status=DATA:mime=dGV4dC9wbGFpbg==;aGVsbG8=\x1b\\",
                "\x1b]5522;type=read:status=DONE\x1b\\"));
}

// upstream test: "kitty clipboard read caps requested types" (5076)
#[test]
fn kitty_clipboard_read_caps_requested_types() {
    reset();
    let mut t = terminal();
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    h.effects.clipboard_read = Some(clipboard_read);
    let mut s = crate::stream::engine::Stream::init(h);
    set_read_result(Some(ReadResult::Success { contents: vec![], available: vec![], remember: false }));
    feed(&mut s, "\x1b]5522;type=read;YS8wIGEvMSBhLzIgYS8zIGEvNCBhLzUgLg==\x1b\\");
    assert_eq!(READ_COUNT.with(|v| v.get()), 1);
    assert_eq!(READ_MIMES.with(|v| v.borrow().len()), clipboard_io::MAX_READ_MIMES);
    assert_eq!(read_mime_at(0), "a/0");
    assert_eq!(read_mime_at(clipboard_io::MAX_READ_MIMES - 1), "a/3");
    assert!(READ_LIST.with(|v| v.get()));
}

// upstream test: "kitty clipboard read password grants" (5100)
#[test]
fn kitty_clipboard_read_password_grants() {
    reset();
    let mut t = terminal();
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    h.effects.clipboard_read = Some(clipboard_read);
    let mut s = crate::stream::engine::Stream::init(h);
    set_read_result(Some(ReadResult::Success { contents: vec![], available: vec![], remember: true }));
    feed(&mut s, "\x1b]5522;type=read:pw=c2VjcmV0:name=YXBw;dGV4dC9wbGFpbg==\x1b\\");
    assert_eq!(READ_COUNT.with(|v| v.get()), 1);
    assert_eq!(NAME.with(|v| v.borrow().clone()), "app");
    assert!(!GRANTED.with(|v| v.get()));
    assert!(CAN_REMEMBER.with(|v| v.get()));
    set_read_result(Some(ReadResult::Success { contents: vec![], available: vec![], remember: false }));
    feed(&mut s, "\x1b]5522;type=read:pw=c2VjcmV0:name=YXBw;dGV4dC9wbGFpbg==\x1b\\");
    assert!(GRANTED.with(|v| v.get()));
    feed(&mut s, "\x1b]5522;type=read:pw=b3RoZXI=:name=YXBw;dGV4dC9wbGFpbg==\x1b\\");
    assert!(!GRANTED.with(|v| v.get()));
    assert!(CAN_REMEMBER.with(|v| v.get()));
    set_read_result(Some(ReadResult::Success { contents: vec![], available: vec![], remember: true }));
    feed(&mut s, "\x1b]5522;type=read:pw=c2VjcmV0;dGV4dC9wbGFpbg==\x1b\\");
    assert_eq!(NAME.with(|v| v.borrow().clone()), "");
    assert!(!GRANTED.with(|v| v.get()));
    assert!(!CAN_REMEMBER.with(|v| v.get()));
    feed(&mut s, "\x1b]5522;type=read:pw=b3RoZXI=;dGV4dC9wbGFpbg==\x1b\\");
    assert!(!CAN_REMEMBER.with(|v| v.get()));
    set_read_result(Some(ReadResult::Success { contents: vec![], available: vec![], remember: false }));
    feed(&mut s, "\x1b]5522;type=read:pw=b3RoZXI=:name=YXBw;dGV4dC9wbGFpbg==\x1b\\");
    assert!(!GRANTED.with(|v| v.get()));
    RESPONSES.with(|v| v.borrow_mut().clear());
    set_read_result(Some(ReadResult::Denied));
    feed(&mut s, "\x1b]5522;type=read:id=d:pw=c2VjcmV0:name=YXBw;dGV4dC9wbGFpbg==\x1b\\");
    assert!(GRANTED.with(|v| v.get()));
    assert_eq!(response(), "\x1b]5522;type=read:status=EPERM:id=d\x1b\\");
}

// upstream test: "kitty clipboard read targets-only never consumes a one-time grant" (5161)
#[test]
fn kitty_clipboard_read_targets_only_never_consumes_a_one_time_grant() {
    reset();
    let mut t = terminal();
    let mut h = TerminalHandler::init(&mut t);
    h.kitty_clipboard_grants.grant("otp", Direction::Read, true);
    h.effects.write_pty = Some(write_pty);
    h.effects.clipboard_read = Some(clipboard_read);
    let mut s = crate::stream::engine::Stream::init(h);
    set_read_result(Some(ReadResult::Success { contents: vec![], available: vec![], remember: false }));
    feed(&mut s, "\x1b]5522;type=read:pw=b3Rw:name=YXBw;Lg==\x1b\\");
    assert_eq!(READ_COUNT.with(|v| v.get()), 1);
    assert!(READ_LIST.with(|v| v.get()));
    assert_eq!(READ_MIMES.with(|v| v.borrow().len()), 0);
    assert!(!GRANTED.with(|v| v.get()));
    feed(&mut s, "\x1b]5522;type=read:pw=b3Rw:name=YXBw;dGV4dC9wbGFpbg==\x1b\\");
    assert!(GRANTED.with(|v| v.get()));
    feed(&mut s, "\x1b]5522;type=read:pw=b3Rw:name=YXBw;dGV4dC9wbGFpbg==\x1b\\");
    assert!(!GRANTED.with(|v| v.get()));
}

// upstream test: "kitty clipboard write password grants" (5193)
#[test]
fn kitty_clipboard_write_password_grants() {
    reset();
    let mut t = terminal();
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    h.effects.clipboard_write = Some(clipboard_write);
    h.effects.clipboard_read = Some(clipboard_read);
    let mut s = crate::stream::engine::Stream::init(h);
    set_write_result(Some(WriteResult::Success { remember: true }));
    feed(&mut s, "\x1b]5522;type=write:pw=c2VjcmV0:name=YXBw\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata\x1b\\");
    assert_eq!(WRITE_COUNT.with(|v| v.get()), 1);
    assert_eq!(NAME.with(|v| v.borrow().clone()), "app");
    assert!(!GRANTED.with(|v| v.get()));
    assert!(CAN_REMEMBER.with(|v| v.get()));
    set_write_result(Some(WriteResult::Success { remember: false }));
    feed(&mut s, "\x1b]5522;type=write:pw=c2VjcmV0:name=YXBw\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata\x1b\\");
    assert!(GRANTED.with(|v| v.get()));
    feed(&mut s, "\x1b]5522;type=write:pw=b3RoZXI=:name=YXBw\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata\x1b\\");
    assert!(!GRANTED.with(|v| v.get()));
    assert!(CAN_REMEMBER.with(|v| v.get()));
    set_read_result(Some(ReadResult::Success { contents: vec![], available: vec![], remember: false }));
    feed(&mut s, "\x1b]5522;type=read:pw=c2VjcmV0:name=YXBw\x1b\\");
    assert!(!GRANTED.with(|v| v.get()));
    set_write_result(Some(WriteResult::Success { remember: true }));
    feed(&mut s, "\x1b]5522;type=write:pw=c2VjcmV0\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata\x1b\\");
    assert_eq!(NAME.with(|v| v.borrow().clone()), "");
    assert!(!GRANTED.with(|v| v.get()));
    assert!(!CAN_REMEMBER.with(|v| v.get()));
    RESPONSES.with(|v| v.borrow_mut().clear());
    set_write_result(Some(WriteResult::Denied));
    feed(&mut s, "\x1b]5522;type=write:id=d:pw=c2VjcmV0:name=YXBw\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata\x1b\\");
    assert!(GRANTED.with(|v| v.get()));
    assert_eq!(response(), "\x1b]5522;type=write:status=EPERM:id=d\x1b\\");
}

// upstream test: "kitty clipboard malformed packets are silently dropped" (5257)
#[test]
fn kitty_clipboard_malformed_packets_are_silently_dropped() {
    reset();
    let mut t = terminal();
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    h.effects.clipboard_write = Some(clipboard_write);
    let mut s = crate::stream::engine::Stream::init(h);
    feed(&mut s, "\x1b]5522;loc=primary\x1b\\");
    feed(&mut s, "\x1b]5522;type=bobr\x1b\\");
    feed(&mut s, "\x1b]5522;type=read:bare\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata:mime=!!!;R2hvc3Q=\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata:mime=dGV4dC9wbGFpbg==;R2hvc3Q=\x1b\\");
    feed(&mut s, "\x1b]5522;type=walias:mime=dGV4dC9wbGFpbg==;VEVYVA==\x1b\\");
    assert_eq!(WRITE_COUNT.with(|v| v.get()), 0);
    assert_eq!(response(), "");
    assert!(!s.handler.semantic_failure);
    feed(&mut s, "ok");
    drop(s);
    assert_eq!(t.plainString().expect("plain string"), "ok");
}

// upstream test: "kitty clipboard new write replaces in-flight transaction" (5289)
#[test]
fn kitty_clipboard_new_write_replaces_in_flight_transaction() {
    reset();
    let mut t = terminal();
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    h.effects.clipboard_write = Some(clipboard_write);
    let mut s = crate::stream::engine::Stream::init(h);
    feed(&mut s, "\x1b]5522;type=write:id=old\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata:mime=dGV4dC9wbGFpbg==;b2xk\x1b\\");
    feed(&mut s, "\x1b]5522;type=write:id=new\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata:mime=dGV4dC9wbGFpbg==;bmV3\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata\x1b\\");
    assert_eq!(WRITE_COUNT.with(|v| v.get()), 1);
    assert_eq!(CONTENTS_LEN.with(|v| v.get()), 1);
    assert_eq!(data_at(0).as_slice(), b"new".as_slice());
    assert_eq!(response(), "\x1b]5522;type=write:status=DONE:id=new\x1b\\");
}

// upstream test: "kitty clipboard invalid write packets abort with EINVAL" (5317)
#[test]
fn kitty_clipboard_invalid_write_packets_abort_with_einval() {
    reset();
    let mut t = terminal();
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    h.effects.clipboard_write = Some(clipboard_write);
    let mut s = crate::stream::engine::Stream::init(h);
    let invalid = [
        "\x1b]5522;type=walias:mime=dGV4dC9wbGFpbg==;/w==\x1b\\",
        "\x1b]5522;type=walias;VEVYVA==\x1b\\",
        "\x1b]5522;type=walias:mime=//4=;VEVYVA==\x1b\\",
        "\x1b]5522;type=wdata:mime=//4=;R2hvc3Q=\x1b\\",
    ];
    for packet in invalid {
        RESPONSES.with(|v| v.borrow_mut().clear());
        feed(&mut s, "\x1b]5522;type=write:id=w\x1b\\");
        feed(&mut s, "\x1b]5522;type=wdata:mime=dGV4dC9wbGFpbg==;R2hvc3Q=\x1b\\");
        feed(&mut s, packet);
        assert_eq!(response(), "\x1b]5522;type=write:status=EINVAL:id=w\x1b\\");
        assert!(!s.handler.semantic_failure);
        feed(&mut s, "\x1b]5522;type=wdata\x1b\\");
        assert_eq!(WRITE_COUNT.with(|v| v.get()), 0);
        assert_eq!(response(), "\x1b]5522;type=write:status=EINVAL:id=w\x1b\\");
    }
}

// upstream test: "kitty clipboard invalid read text does not abort a write" (5362)
#[test]
fn kitty_clipboard_invalid_read_text_does_not_abort_a_write() {
    reset();
    let mut t = terminal();
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    h.effects.clipboard_read = Some(clipboard_read);
    h.effects.clipboard_write = Some(clipboard_write);
    let mut s = crate::stream::engine::Stream::init(h);
    set_read_result(Some(ReadResult::Success { contents: vec![], available: vec![], remember: false }));
    feed(&mut s, "\x1b]5522;type=write:id=w\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata:mime=dGV4dC9wbGFpbg==;R2hvc3Q=\x1b\\");
    feed(&mut s, "\x1b]5522;type=read;/w==\x1b\\");
    assert_eq!(READ_COUNT.with(|v| v.get()), 0);
    assert_eq!(response(), "");
    feed(&mut s, "\x1b]5522;type=wdata\x1b\\");
    assert_eq!(WRITE_COUNT.with(|v| v.get()), 1);
    assert_eq!(response(), "\x1b]5522;type=write:status=DONE:id=w\x1b\\");
}

// upstream test: "kitty clipboard oversized text write aborts with EFBIG" (5394)
#[test]
fn kitty_clipboard_oversized_text_write_aborts_with_efbig() {
    reset();
    let mut t = terminal();
    let mut h = TerminalHandler::init(&mut t);
    h.kitty_clipboard_write_max_bytes = 4;
    h.effects.write_pty = Some(write_pty);
    h.effects.clipboard_write = Some(clipboard_write);
    let mut s = crate::stream::engine::Stream::init(h);
    feed(&mut s, "\x1b]5522;type=write:id=w\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata:mime=dGV4dC9wbGFpbg==;SGVsbA==\x1b\\");
    assert_eq!(response(), "");
    feed(&mut s, "\x1b]5522;type=wdata:mime=dGV4dC9wbGFpbg==;bw==\x1b\\");
    assert_eq!(response(), "\x1b]5522;type=write:status=EFBIG:id=w\x1b\\");
    assert!(!s.handler.semantic_failure);
    feed(&mut s, "\x1b]5522;type=wdata:mime=dGV4dC9wbGFpbg==;IQ==\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata\x1b\\");
    assert_eq!(WRITE_COUNT.with(|v| v.get()), 0);
    assert_eq!(response(), "\x1b]5522;type=write:status=EFBIG:id=w\x1b\\");
}

// upstream test: "kitty clipboard invalid wdata chunk aborts with EINVAL" (5431)
#[test]
fn kitty_clipboard_invalid_wdata_chunk_aborts_with_einval() {
    reset();
    let mut t = terminal();
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    h.effects.clipboard_write = Some(clipboard_write);
    let mut s = crate::stream::engine::Stream::init(h);
    feed(&mut s, "\x1b]5522;type=write:id=w\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata:mime=dGV4dC9wbGFpbg==;SGVsbG8=\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata:mime=dGV4dC9wbGFpbg==;!!!bad!!!\x1b\\");
    assert_eq!(response(), "\x1b]5522;type=write:status=EINVAL:id=w\x1b\\");
    assert!(!s.handler.semantic_failure);
    feed(&mut s, "\x1b]5522;type=wdata:mime=dGV4dC9wbGFpbg==;V29ybGQ=\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata\x1b\\");
    assert_eq!(WRITE_COUNT.with(|v| v.get()), 0);
    assert_eq!(response(), "\x1b]5522;type=write:status=EINVAL:id=w\x1b\\");
}

// upstream test: "kitty clipboard wdata chunks split one base64 stream" (5463)
#[test]
fn kitty_clipboard_wdata_chunks_split_one_base64_stream() {
    reset();
    let mut t = terminal();
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    h.effects.clipboard_write = Some(clipboard_write);
    let mut s = crate::stream::engine::Stream::init(h);
    feed(&mut s, "\x1b]5522;type=write\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata:mime=dGV4dC9wbGFpbg==;c29\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata:mime=dGV4dC9wbGFpbg==;tZSBk\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata:mime=dGV4dC9wbGFpbg==;YXRh\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata\x1b\\");
    assert_eq!(WRITE_COUNT.with(|v| v.get()), 1);
    assert_eq!(data_at(0).as_slice(), b"some data".as_slice());
    assert_eq!(response(), "\x1b]5522;type=write:status=DONE\x1b\\");
}

// upstream test: "kitty clipboard unpadded wdata stream aborts at commit" (5492)
#[test]
fn kitty_clipboard_unpadded_wdata_stream_aborts_at_commit() {
    reset();
    let mut t = terminal();
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    h.effects.clipboard_write = Some(clipboard_write);
    let mut s = crate::stream::engine::Stream::init(h);
    feed(&mut s, "\x1b]5522;type=write:id=w\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata:mime=dGV4dC9wbGFpbg==;SGVsbG8\x1b\\");
    assert_eq!(response(), "");
    feed(&mut s, "\x1b]5522;type=wdata\x1b\\");
    assert_eq!(WRITE_COUNT.with(|v| v.get()), 0);
    assert_eq!(response(), "\x1b]5522;type=write:status=EINVAL:id=w\x1b\\");
    assert!(!s.handler.semantic_failure);
}

// upstream test: "kitty clipboard without write_pty still commits writes" (5571)
#[test]
fn kitty_clipboard_without_write_pty_still_commits_writes() {
    reset();
    let mut t = terminal();
    let mut h = TerminalHandler::init(&mut t);
    h.effects.clipboard_write = Some(clipboard_write);
    let mut s = crate::stream::engine::Stream::init(h);
    feed(&mut s, "\x1b]5522;type=write\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata:mime=dGV4dC9wbGFpbg==;R2hvc3Q=\x1b\\");
    feed(&mut s, "\x1b]5522;type=wdata\x1b\\");
    assert_eq!(WRITE_COUNT.with(|v| v.get()), 1);
    assert_eq!(data_at(0).as_slice(), b"Ghost".as_slice());
    feed(&mut s, "\x1b]5522;type=read\x1b\\");
    assert_eq!(response(), "");
}

// upstream test: "clipboard_write effect callback" (4378)
#[test]
fn clipboard_write_effect_callback() {
    reset();
    {
        let mut t = terminal();
        let h = TerminalHandler::init(&mut t);
        let mut s = crate::stream::engine::Stream::init(h);
        feed(&mut s, "\x1b]52;c;aGVsbG8=\x1b\\");
        feed(&mut s, "AfterClipboard");
        assert_eq!(t.plainString().expect("plain string"), "AfterClipboard");
    }
    let mut t = terminal();
    t.fullReset();
    let mut h = TerminalHandler::init(&mut t);
    h.effects.clipboard_write = Some(clipboard_write);
    let mut s = crate::stream::engine::Stream::init(h);
    set_write_result(Some(WriteResult::Denied));
    let cases: [(&str, clipboard_io::Location, &[u8]); 7] = [
        ("\x1b]52;c;aGVsbG8=\x1b\\", clipboard_io::Location::Standard, b"hello"),
        ("\x1b]52;s;d29ybGQ=\x07", clipboard_io::Location::Selection, b"world"),
        ("\x1b]52;p;cHJpbWFyeQ==\x1b\\", clipboard_io::Location::Primary, b"primary"),
        ("\x1b]52;0;Y3V0\x1b\\", clipboard_io::Location::Standard, b"cut"),
        ("\x1b]52;x;ZmFsbGJhY2s=\x1b\\", clipboard_io::Location::Standard, b"fallback"),
        ("\x1b]52;c;YQBi\x1b\\", clipboard_io::Location::Standard, b"a\x00b"),
        ("\x1b]52;c;dW5wYWRkZWQ\x1b\\", clipboard_io::Location::Standard, b"unpadded"),
    ];
    for (i, (seq, location, data)) in cases.iter().enumerate() {
        feed(&mut s, seq);
        assert_eq!(WRITE_COUNT.with(|v| v.get()), i + 1);
        assert_eq!(LOCATION.with(|v| v.get()), *location);
        assert_eq!(CONTENTS_LEN.with(|v| v.get()), 1);
        assert_eq!(mime_at(0), "text/plain");
        assert_eq!(data_at(0).as_slice(), *data);
    }
    feed(&mut s, "\x1b]52;s;\x1b\\");
    assert_eq!(WRITE_COUNT.with(|v| v.get()), cases.len() + 1);
    assert_eq!(LOCATION.with(|v| v.get()), clipboard_io::Location::Selection);
    assert_eq!(CONTENTS_LEN.with(|v| v.get()), 0);
    feed(&mut s, "\x1b]52;c;?\x1b\\");
    feed(&mut s, "\x1b]52;c;***\x1b\\");
    feed(&mut s, "\x1b]52;c;SGVs!!!bG8=\x1b\\");
    feed(&mut s, "\x1b]52;c;aGVs bG8=\x1b\\");
    assert_eq!(WRITE_COUNT.with(|v| v.get()), cases.len() + 1);
    feed(&mut s, "\x1b]1337;Copy=:aVRlcm0y\x1b\\");
    assert_eq!(WRITE_COUNT.with(|v| v.get()), cases.len() + 2);
    assert_eq!(LOCATION.with(|v| v.get()), clipboard_io::Location::Standard);
    assert_eq!(data_at(0).as_slice(), b"iTerm2".as_slice());
    feed(&mut s, "\x1b]52;p;ZnJh");
    feed(&mut s, "Z21lbnRlZA==\x1b");
    feed(&mut s, "\\");
    assert_eq!(WRITE_COUNT.with(|v| v.get()), cases.len() + 3);
    assert_eq!(LOCATION.with(|v| v.get()), clipboard_io::Location::Primary);
    assert_eq!(data_at(0).as_slice(), b"fragmented".as_slice());
    assert_eq!(write_result(), Some(WriteResult::Denied));
}

// upstream test: "clipboard_read effect callback" (4504)
#[test]
fn clipboard_read_effect_callback() {
    reset();
    {
        let mut t = terminal();
        let mut h = TerminalHandler::init(&mut t);
        h.effects.write_pty = Some(write_pty);
        let mut s = crate::stream::engine::Stream::init(h);
        feed(&mut s, "\x1b]52;c;?\x1b\\");
        assert_eq!(response(), "");
    }
    let mut t = terminal();
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    h.effects.clipboard_read = Some(clipboard_read);
    let mut s = crate::stream::engine::Stream::init(h);
    set_read_result(Some(ReadResult::Success {
        contents: vec![Content { mime: "text/plain".into(), data: b"hello".to_vec() }],
        available: vec![], remember: false }));
    feed(&mut s, "\x1b]52;c;?\x1b\\");
    assert_eq!(READ_COUNT.with(|v| v.get()), 1);
    assert_eq!(LOCATION.with(|v| v.get()), clipboard_io::Location::Standard);
    assert_eq!(READ_MIMES.with(|v| v.borrow()[0].clone()), "text/plain");
    assert!(!READ_LIST.with(|v| v.get()));
    assert_eq!(NAME.with(|v| v.borrow().clone()), "");
    assert!(!GRANTED.with(|v| v.get()));
    assert!(!CAN_REMEMBER.with(|v| v.get()));
    assert_eq!(response(), "\x1b]52;c;aGVsbG8=\x1b\\");
    RESPONSES.with(|v| v.borrow_mut().clear());
    feed(&mut s, "\x1b]52;p;?\x07");
    assert_eq!(LOCATION.with(|v| v.get()), clipboard_io::Location::Primary);
    assert_eq!(response(), "\x1b]52;p;aGVsbG8=\x07");
    RESPONSES.with(|v| v.borrow_mut().clear());
    set_read_result(Some(ReadResult::Success {
        contents: vec![
            Content { mime: "image/png".into(), data: b"\x89PNG".to_vec() },
            Content { mime: "UTF8_STRING".into(), data: b"hi".to_vec() },
        ], available: vec![], remember: true }));
    feed(&mut s, "\x1b]52;s;?\x1b\\");
    assert_eq!(LOCATION.with(|v| v.get()), clipboard_io::Location::Selection);
    assert_eq!(response(), "\x1b]52;s;aGk=\x1b\\");
    for result in [
        Some(ReadResult::Denied), Some(ReadResult::Unsupported), Some(ReadResult::Busy),
        Some(ReadResult::IoError),
        Some(ReadResult::Success { contents: vec![], available: vec![], remember: false }),
        None,
    ] {
        RESPONSES.with(|v| v.borrow_mut().clear());
        set_read_result(result);
        feed(&mut s, "\x1b]52;c;?\x1b\\");
        assert_eq!(response(), "\x1b]52;c;\x1b\\");
    }
    RESPONSES.with(|v| v.borrow_mut().clear());
    set_read_result(Some(ReadResult::Success {
        contents: vec![Content { mime: "text/plain".into(), data: b"hello".to_vec() }],
        available: vec![], remember: false }));
    READ_REPLY_TWICE.with(|v| v.set(true));
    feed(&mut s, "\x1b]52;c;?\x1b\\");
    assert_eq!(response(), "\x1b]52;c;aGVsbG8=\x1b\\");
}

// upstream test: "full reset drops kitty clipboard grants" (7909)
#[test]
fn full_reset_drops_kitty_clipboard_grants() {
    reset();
    let mut t = terminal();
    let mut h = TerminalHandler::init(&mut t);
    h.kitty_clipboard_grants.grant("pw", Direction::Read, false);
    assert_eq!(h.kitty_clipboard_grants.len(), 1);
    h.effects.write_pty = Some(write_pty);
    h.effects.clipboard_read = Some(clipboard_read);
    let mut s = crate::stream::engine::Stream::init(h);
    feed(&mut s, "\x1bc");
    assert_eq!(s.handler.kitty_clipboard_grants.len(), 0);
    RESPONSES.with(|v| v.borrow_mut().clear());
    set_read_result(Some(ReadResult::Success { contents: vec![], available: vec![], remember: false }));
    feed(&mut s, "\x1b]5522;type=read:pw=cHc=:name=YXBw;dGV4dC9wbGFpbg==\x1b\\");
    assert_eq!(READ_COUNT.with(|v| v.get()), 1);
    assert!(!GRANTED.with(|v| v.get()));
    s.handler.kitty_clipboard_grants.grant("pw", Direction::Read, false);
}
