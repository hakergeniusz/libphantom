// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/stream_terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/paste.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! W7 wave-2 lane A: 1:1 ports of the upstream stream_terminal.zig paste and
//! fault-injection blocks. Names, byte sequences and assertions are unchanged.

use super::*;
use crate::terminal::{Options, Terminal};
use std::cell::{Cell, RefCell};

fn terminal(cols: u16, rows: u16) -> Terminal {
    let mut state = ModeState::default();
    state.setDefault(Mode::wraparound, true);
    Terminal::init(Options { cols, rows, default_modes: state.values,
                             ..Options::default() }).expect("non-zero dimensions")
}

thread_local! {
    static WRITTEN: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static WRITE_COUNT: Cell<usize> = const { Cell::new(0) };
    static READ_COUNT: Cell<usize> = const { Cell::new(0) };
    static LAST_READ_GRANTED: Cell<bool> = const { Cell::new(false) };
    static READ_GRANTED_COUNT: Cell<usize> = const { Cell::new(0) };
    static LAST_READ_NAME: RefCell<String> = const { RefCell::new(String::new()) };
    static READER: RefCell<Reader> = const { RefCell::new(Reader::new()) };
}

#[derive(Default)]
struct Reader {
    mimes: Vec<String>,
    data: Vec<Vec<u8>>,
    reads: Vec<usize>,
    fail_after: Option<usize>,
}
impl Reader {
    const fn new() -> Reader {
        Reader { mimes: Vec::new(), data: Vec::new(), reads: Vec::new(), fail_after: None }
    }
}

fn reset() {
    WRITTEN.with(|v| v.borrow_mut().clear());
    WRITE_COUNT.with(|v| v.set(0));
    READ_COUNT.with(|v| v.set(0));
    LAST_READ_GRANTED.with(|v| v.set(false));
    READ_GRANTED_COUNT.with(|v| v.set(0));
    LAST_READ_NAME.with(|v| v.borrow_mut().clear());
    READER.with(|v| *v.borrow_mut() = Reader::new());
}

fn write_pty(_: &mut TerminalHandler<'_>, data: &[u8]) {
    WRITTEN.with(|v| v.borrow_mut().extend_from_slice(data));
    WRITE_COUNT.with(|v| v.set(v.get() + 1));
}
fn written() -> String {
    String::from_utf8_lossy(&WRITTEN.with(|v| v.borrow().clone())).into_owned()
}
fn clipboard_read(_: &mut TerminalHandler<'_>, r: &clipboard_io::Read<'_>) {
    READ_COUNT.with(|v| v.set(v.get() + 1));
    LAST_READ_GRANTED.with(|v| v.set(r.granted));
    if r.granted { READ_GRANTED_COUNT.with(|v| v.set(v.get() + 1)); }
    LAST_READ_NAME.with(|v| *v.borrow_mut() = r.name.to_string());
    r.reply.set_once(clipboard_io::ReadResult::Success {
        contents: vec![clipboard_io::Content { mime: "text/plain".into(), data: b"Ghostty".to_vec() }],
        available: vec![], remember: false,
    });
}

fn reader_contents(mimes: &[&str], data: &[&[u8]]) -> PasteContents {
    READER.with(|v| {
        let mut r = v.borrow_mut();
        r.mimes = mimes.iter().map(|m| m.to_string()).collect();
        r.data = data.iter().map(|d| d.to_vec()).collect();
        r.reads = vec![0; mimes.len()];
    });
    PasteContents::Reader {
        mimes: mimes.iter().map(|m| m.to_string()).collect(),
        read: |mime| -> Result<Vec<u8>, ()> {
            READER.with(|v| {
                let mut r = v.borrow_mut();
                let idx = r.mimes.iter().position(|m| m == mime).ok_or(())?;
                r.reads[idx] += 1;
                let limit = r.fail_after.unwrap_or(usize::MAX);
                if r.data[idx].len() > limit { return Err(()); }
                Ok(r.data[idx].clone())
            })
        },
    }
}
fn reader_reads(i: usize) -> usize { READER.with(|v| v.borrow().reads[i]) }
fn set_fail_after(n: usize) { READER.with(|v| v.borrow_mut().fail_after = Some(n)); }
fn text(mime: &str, data: &[u8]) -> PasteContent {
    PasteContent { mime: mime.to_string(), data: data.to_vec() }
}
fn req(contents: PasteContents) -> PasteRequest {
    PasteRequest { source: PasteSource::Clipboard(PasteLocation::Standard),
                   contents, allow_unsafe: false }
}

// upstream test: "paste: no write_pty effect is an error" (7357)
#[test]
fn paste_no_write_pty_effect_is_an_error() {
    reset();
    let mut t = terminal(80, 24);
    let mut h = TerminalHandler::init(&mut t);
    assert_eq!(h.paste(req(PasteContents::Memory(vec![text("text/plain", b"hello")]))),
               Err(PasteError::NoWritePty));
}

// upstream test: "paste: plain text converts newlines and strips unsafe bytes" (7368)
#[test]
fn paste_plain_text_converts_newlines_and_strips_unsafe_bytes() {
    reset();
    let mut t = terminal(80, 24);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    let mut r = req(PasteContents::Memory(vec![text("text/plain", b"hel\x1blo\nwor\x00ld")]));
    r.allow_unsafe = true;
    assert_eq!(h.paste(r), Ok(true));
    assert_eq!(written(), "hel lo\rwor ld");
    assert_eq!(WRITE_COUNT.with(|v| v.get()), 1);
    WRITTEN.with(|v| v.borrow_mut().clear());
    assert_eq!(h.paste(req(PasteContents::Memory(vec![
        text("image/png", b"\x89PNG"), text("UTF8_STRING", b"hi"),
        text("text/plain", b"ignored")]))), Ok(true));
    assert_eq!(written(), "hi");
    assert_eq!(WRITE_COUNT.with(|v| v.get()), 2);
}

// upstream test: "paste: unsafe text is refused unless allowed" (7401)
#[test]
fn paste_unsafe_text_is_refused_unless_allowed() {
    reset();
    let mut t = terminal(80, 24);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    for data in [&b"rm -rf /\n"[..], &b"rm -rf /\r"[..]] {
        WRITTEN.with(|v| v.borrow_mut().clear());
        WRITE_COUNT.with(|v| v.set(0));
        assert_eq!(h.paste(req(PasteContents::Memory(vec![text("text/plain", data)]))),
                   Err(PasteError::UnsafePaste));
        assert_eq!(WRITE_COUNT.with(|v| v.get()), 0);
        let mut r = req(PasteContents::Memory(vec![text("text/plain", data)]));
        r.allow_unsafe = true;
        assert_eq!(h.paste(r), Ok(true));
        assert_eq!(written(), "rm -rf /\r");
    }
}

// upstream test: "paste: bracketed paste frames the text" (7439)
#[test]
fn paste_bracketed_paste_frames_the_text() {
    reset();
    let mut t = terminal(80, 24);
    t.modes.set(Mode::bracketed_paste, true);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    assert_eq!(h.paste(req(PasteContents::Memory(vec![text("text/plain", b"hello\nworld")]))), Ok(true));
    assert_eq!(written(), "\x1b[200~hello\nworld\x1b[201~");
    WRITTEN.with(|v| v.borrow_mut().clear());
    assert_eq!(h.paste(req(PasteContents::Memory(vec![text("text/plain", b"hello\r\nworld")]))), Ok(true));
    assert_eq!(written(), "\x1b[200~hello\r\nworld\x1b[201~");
    assert_eq!(h.paste(req(PasteContents::Memory(vec![text("text/plain", b"he\x1b[201~llo")]))),
               Err(PasteError::UnsafePaste));
    WRITTEN.with(|v| v.borrow_mut().clear());
    let mut r = req(PasteContents::Memory(vec![text("text/plain", b"he\x1b[201~llo")]));
    r.allow_unsafe = true;
    assert_eq!(h.paste(r), Ok(true));
    assert_eq!(written(), "\x1b[200~he [201~llo\x1b[201~");
}

// upstream test: "paste: no text representation writes nothing" (7480)
#[test]
fn paste_no_text_representation_writes_nothing() {
    reset();
    let mut t = terminal(80, 24);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    assert_eq!(h.paste(req(PasteContents::Memory(vec![text("image/png", b"\x89PNG")]))), Ok(false));
    assert_eq!(h.paste(req(PasteContents::Memory(vec![]))), Ok(false));
    assert_eq!(h.paste(req(PasteContents::Memory(vec![text("text/plain", b"")]))), Ok(false));
    assert_eq!(WRITE_COUNT.with(|v| v.get()), 0);
}

// upstream test: "paste: large text streams to the pty in chunks" (7504)
#[test]
fn paste_large_text_streams_to_the_pty_in_chunks() {
    reset();
    let mut t = terminal(80, 24);
    t.modes.set(Mode::bracketed_paste, true);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    let data = vec![b'x'; 10_000];
    assert_eq!(h.paste(req(PasteContents::Memory(vec![text("text/plain", &data)]))), Ok(true));
    let total = data.len() + "\x1b[200~\x1b[201~".len();
    assert_eq!(WRITE_COUNT.with(|v| v.get()), (total + 4095) / 4096);
    assert_eq!(WRITTEN.with(|v| v.borrow().len()), total);
    assert!(written().starts_with("\x1b[200~xxx"));
    assert!(written().ends_with("xxx\x1b[201~"));
}

// upstream test: "paste: reader contents are read on demand" (7567)
#[test]
fn paste_reader_contents_are_read_on_demand() {
    reset();
    let mut t = terminal(80, 24);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    let contents = reader_contents(&["image/png", "text/plain"], &[b"\x89PNG", b"echo hi\nrm -rf /\n"]);
    assert_eq!(h.paste(req(contents)), Err(PasteError::UnsafePaste));
    assert_eq!(WRITE_COUNT.with(|v| v.get()), 0);
    assert_eq!(reader_reads(0), 0);
    assert_eq!(reader_reads(1), 1);
    let mut r = req(reader_contents(&["image/png", "text/plain"], &[b"\x89PNG", b"echo hi\nrm -rf /\n"]));
    r.allow_unsafe = true;
    assert_eq!(h.paste(r), Ok(true));
    assert_eq!(written(), "echo hi\rrm -rf /\r");
    assert_eq!(reader_reads(0), 0);
    assert_eq!(reader_reads(1), 1);
    WRITTEN.with(|v| v.borrow_mut().clear());
    assert_eq!(h.paste(req(reader_contents(&["text/plain"], &[b"hello world"]))), Ok(true));
    assert_eq!(written(), "hello world");
    assert_eq!(reader_reads(0), 1);
    WRITTEN.with(|v| v.borrow_mut().clear());
    assert_eq!(h.paste(req(reader_contents(&["text/plain"], &[b""]))), Ok(false));
    assert_eq!(WRITE_COUNT.with(|v| v.get()), 2);
    assert_eq!(reader_reads(0), 1);
    WRITTEN.with(|v| v.borrow_mut().clear());
    h.terminal.modes.set(Mode::kitty_paste_events, true);
    h.effects.clipboard_read = Some(clipboard_read);
    assert_eq!(h.paste(req(reader_contents(&["text/plain", "image/png"], &[b"secret", b"\x89PNG"]))), Ok(true));
    assert!(written().contains(";dGV4dC9wbGFpbiBpbWFnZS9wbmcK\x1b\\"));
    assert!(!written().contains("secret"));
    assert_eq!(reader_reads(0), 0);
    assert_eq!(reader_reads(1), 0);
}

// upstream test: "paste: reader failure writes nothing" (7637)
#[test]
fn paste_reader_failure_writes_nothing() {
    reset();
    let mut t = terminal(80, 24);
    t.modes.set(Mode::bracketed_paste, true);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    set_fail_after(6);
    assert_eq!(h.paste(req(reader_contents(&["text/plain"], &[b"hello world"]))),
               Err(PasteError::ReadFailed));
    assert_eq!(WRITE_COUNT.with(|v| v.get()), 0);
    let mut r = req(reader_contents(&["text/plain"], &[b"hello world"]));
    r.allow_unsafe = true;
    assert_eq!(h.paste(r), Err(PasteError::ReadFailed));
    assert_eq!(WRITE_COUNT.with(|v| v.get()), 0);
}

// upstream test: "paste: mode 5522 sends an event the program can read with" (7669)
#[test]
fn paste_mode_5522_sends_an_event_the_program_can_read_with() {
    reset();
    let mut t = terminal(80, 24);
    t.modes.set(Mode::kitty_paste_events, true);
    t.modes.set(Mode::bracketed_paste, true);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    h.effects.clipboard_read = Some(clipboard_read);
    assert_eq!(h.paste(req(PasteContents::Memory(vec![
        text("text/plain", b"secret"), text("image/png", b"")]))), Ok(true));
    assert_eq!(WRITE_COUNT.with(|v| v.get()), 1);
    assert_eq!(written().matches("\x1b]5522;").count(), 3);
    assert!(!written().contains("secret"));
    assert!(!written().contains("\x1b[200~"));
    const PREFIX: &str = "\x1b]5522;type=read:status=OK:pw=";
    assert!(written().starts_with(PREFIX));
    let end = written()[PREFIX.len()..].find("\x1b\\").expect("ST") + PREFIX.len();
    let pw_b64 = &written()[PREFIX.len()..end];
    assert_eq!(pw_b64.len(), (22 + 2) / 3 * 4);
    let expected = format!(
        concat!("\x1b]5522;type=read:status=OK:pw={0}\x1b\\",
                "\x1b]5522;type=read:status=DATA:mime=Lg==:pw={0};dGV4dC9wbGFpbiBpbWFnZS9wbmcK\x1b\\",
                "\x1b]5522;type=read:status=DONE:pw={0}\x1b\\"), pw_b64);
    assert_eq!(written(), expected);
    let mut s = crate::stream::engine::Stream::init(h);
    let read = format!("\x1b]5522;type=read:pw={}:name=UGFzdGUgZXZlbnQ=;dGV4dC9wbGFpbg==\x1b\\", pw_b64);
    WRITTEN.with(|v| v.borrow_mut().clear());
    s.write_slice(read.as_bytes()).expect("read succeeds");
    assert_eq!(READ_COUNT.with(|v| v.get()), 1);
    assert!(LAST_READ_GRANTED.with(|v| v.get()));
    assert_eq!(LAST_READ_NAME.with(|v| v.borrow().clone()), "Paste event");
    assert_eq!(written(),
        concat!("\x1b]5522;type=read:status=OK\x1b\\",
                "\x1b]5522;type=read:status=DATA:mime=dGV4dC9wbGFpbg==;R2hvc3R0eQ==\x1b\\",
                "\x1b]5522;type=read:status=DONE\x1b\\"));
    WRITTEN.with(|v| v.borrow_mut().clear());
    s.write_slice(read.as_bytes()).expect("read succeeds");
    assert!(!LAST_READ_GRANTED.with(|v| v.get()));
    assert_eq!(READ_GRANTED_COUNT.with(|v| v.get()), 1);
    WRITTEN.with(|v| v.borrow_mut().clear());
    assert_eq!(s.handler.paste(req(PasteContents::Memory(vec![text("text/plain", b"secret")]))), Ok(true));
    assert!(!written().contains(pw_b64));
}

// upstream test: "paste: mode 5522 reports the selection as primary" (7757)
#[test]
fn paste_mode_5522_reports_the_selection_as_primary() {
    reset();
    let mut t = terminal(80, 24);
    t.modes.set(Mode::kitty_paste_events, true);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    h.effects.clipboard_read = Some(clipboard_read);
    for location in [PasteLocation::Primary, PasteLocation::Selection] {
        WRITTEN.with(|v| v.borrow_mut().clear());
        let mut r = req(PasteContents::Memory(vec![text("text/plain", b"x")]));
        r.source = PasteSource::Clipboard(location);
        assert_eq!(h.paste(r), Ok(true));
        assert!(written().starts_with("\x1b]5522;type=read:status=OK:loc=primary:pw="));
        assert_eq!(written().matches("loc=primary").count(), 1);
    }
    WRITTEN.with(|v| v.borrow_mut().clear());
    assert_eq!(h.paste(req(PasteContents::Memory(vec![text("text/plain", b"x")]))), Ok(true));
    assert!(!written().contains("loc="));
}

// upstream test: "paste: mode 5522 without clipboard_read pastes text" (7794)
#[test]
fn paste_mode_5522_without_clipboard_read_pastes_text() {
    reset();
    let mut t = terminal(80, 24);
    t.modes.set(Mode::kitty_paste_events, true);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    assert_eq!(h.paste(req(PasteContents::Memory(vec![text("text/plain", b"hello")]))), Ok(true));
    assert_eq!(written(), "hello");
    assert_eq!(h.kitty_clipboard_grants.len(), 0);
}

// upstream test: "paste: text source never becomes an event" (7814)
#[test]
fn paste_text_source_never_becomes_an_event() {
    reset();
    let mut t = terminal(80, 24);
    t.modes.set(Mode::kitty_paste_events, true);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    h.effects.clipboard_read = Some(clipboard_read);
    let mut r = req(PasteContents::Memory(vec![text("text/plain", b"committed")]));
    r.source = PasteSource::Text;
    assert_eq!(h.paste(r), Ok(true));
    assert_eq!(written(), "committed");
    assert_eq!(h.kitty_clipboard_grants.len(), 0);
}

// upstream test: "paste: mode 5522 without entropy fails and records no grant" (7836)
#[test]
fn paste_mode_5522_without_entropy_fails_and_records_no_grant() {
    reset();
    let mut t = terminal(80, 24);
    t.modes.set(Mode::kitty_paste_events, true);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    h.effects.clipboard_read = Some(clipboard_read);
    h.fail_entropy = true;
    assert_eq!(h.paste(req(PasteContents::Memory(vec![text("text/plain", b"secret")]))),
               Err(PasteError::EntropyUnavailable));
    assert_eq!(WRITE_COUNT.with(|v| v.get()), 0);
    assert_eq!(h.kitty_clipboard_grants.len(), 0);
    let mut r = req(PasteContents::Memory(vec![text("text/plain", b"hello")]));
    r.source = PasteSource::Text;
    assert_eq!(h.paste(r), Ok(true));
    assert_eq!(written(), "hello");
}

// upstream test: "resize failure preserves terminal state and does not write" (2735)
#[test]
fn resize_failure_preserves_terminal_state_and_does_not_write() {
    reset();
    let mut t = terminal(10, 1);
    t.modes.set(Mode::synchronized_output, true);
    t.modes.set(Mode::in_band_size_reports, true);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    h.fail_resize = true;
    assert!(h.resize(crate::terminal::Resize {
        cols: 513, rows: 1,
        cell_size_px: Some(crate::terminal::CellSizePx { width: 9, height: 18 }),
    }).is_err());
    assert!(h.terminal.modes.get(Mode::synchronized_output));
    assert_eq!(WRITE_COUNT.with(|v| v.get()), 0);
    assert_eq!(h.terminal.cols, 10);
    assert!(h.semantic_failure);
}

// upstream test: "semantic failure is sticky while processing continues" (2838)
#[test]
fn semantic_failure_is_sticky_while_processing_continues() {
    reset();
    let mut t = terminal(10, 2);
    let mut h = TerminalHandler::init(&mut t);
    assert!(!h.semantic_failure);
    h.fail_next_vt = true;
    let mut s = crate::stream::engine::Stream::init(h);
    let _ = s.write_slice(b"\x1b]2;unavailable\x1b\\");
    assert!(s.handler.semantic_failure);
    s.write_slice(b"ignored").expect("later print");
    s.write_slice(b"\x1bc").expect("RIS");
    s.write_slice(b"OK").expect("later print");
    assert!(s.handler.semantic_failure);
    drop(s);
    assert_eq!(t.plainString().expect("plain string"), "OK");
    let fresh = TerminalHandler::init(&mut t);
    assert!(!fresh.semantic_failure);
}
// upstream test: "paste: mode 5522 DECRQM requires clipboard read effect" (7864)
#[test]
fn paste_mode_5522_decrqm_requires_clipboard_read_effect() {
    reset();
    let mut t = terminal(80, 24);
    let mut h = TerminalHandler::init(&mut t);
    h.effects.write_pty = Some(write_pty);
    let mut s = crate::stream::engine::Stream::init(h);
    s.write_slice(b"\x1b[?5522$p").expect("DECRQM");
    assert_eq!(written(), "\x1b[?5522;0$y");
    WRITTEN.with(|v| v.borrow_mut().clear());
    s.write_slice(b"\x1b[?5522h").expect("enable");
    s.write_slice(b"\x1b[?5522$p").expect("DECRQM");
    assert_eq!(written(), "\x1b[?5522;0$y");
    assert!(s.handler.terminal.modes.get(Mode::kitty_paste_events));
    WRITTEN.with(|v| v.borrow_mut().clear());
    s.handler.effects.clipboard_read = Some(clipboard_read);
    s.write_slice(b"\x1b[?5522$p").expect("DECRQM");
    assert_eq!(written(), "\x1b[?5522;1$y");
    WRITTEN.with(|v| v.borrow_mut().clear());
    s.write_slice(b"\x1b[?5522l").expect("disable");
    s.write_slice(b"\x1b[?5522$p").expect("DECRQM");
    assert!(!s.handler.terminal.modes.get(Mode::kitty_paste_events));
    assert_eq!(written(), "\x1b[?5522;2$y");
    WRITTEN.with(|v| v.borrow_mut().clear());
    s.handler.effects.clipboard_read = None;
    s.write_slice(b"\x1b[?5522$p").expect("DECRQM");
    assert_eq!(written(), "\x1b[?5522;0$y");
}