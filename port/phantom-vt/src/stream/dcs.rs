// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/dcs.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/Terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! DCS command handler states (XTGETTCAP, DECRQSS, tmux).
//!
//! T-0184 (DECRQSS lifetime decision): upstream's request state owns a fixed
//! `[2]u8` buffer and the response is written into a caller-owned fixed buffer
//! whose slice is returned with that buffer's lifetime. Both are reproduced
//! here. The response never borrows the handler or the terminal, so no
//! self-reference or arena is needed. The remaining 8 upstream DCS/DECRQSS
//! blocks need the effects and cursor-pen seams; they are freshly waived in
//! `notes/coverage/T-0184.md`.

use super::parser::Dcs;
use super::Mode;
use crate::terminal::{Error, Terminal};

/// Upstream `Command.DECRQSS` (`dcs.zig:251-314`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecrQss {
    None,
    Sgr,
    DecScusr,
    DecStbm,
    DecSlrm,
}

impl DecrQss {
    /// Upstream `Command.DECRQSS.max_response_bytes` (dcs.zig:263).
    pub const MAX_RESPONSE_BYTES: usize = 256;

    /// Upstream `Command.DECRQSS.encode` (dcs.zig:266-313). The returned
    /// slice borrows only `response`, with its full lifetime: this is the
    /// T-0184 fix for the elided `&mut self` lifetime on `printAttributes`.
    pub fn encode<'b>(
        self,
        t: &mut Terminal,
        response: &'b mut [u8],
    ) -> Result<&'b [u8], Error> {
        // "\x1bP{d}$r" with the validity digit filled in at the end.
        let prefix_len = "\x1bP0$r".len();
        if response.len() < prefix_len + 2 {
            return Err(Error::OutOfMemory);
        }
        response[..prefix_len].copy_from_slice(b"\x1bP0$r");
        let mut end = prefix_len;
        match self {
            DecrQss::None => {}
            DecrQss::Sgr => {
                let n = {
                    // The returned slice borrows `response`; end the borrow
                    // before advancing the local writer position.
                    let tail = t.printAttributes(&mut response[end..])?;
                    tail.len()
                };
                end += n;
                put(response, &mut end, b'm')?;
            }
            DecrQss::DecScusr => {
                let blink = t.modes.get(Mode::cursor_blinking);
                let style = t
                    .screens
                    .activeScreen()
                    .map_or(crate::screen::CursorStyle::Block, |s| s.cursor.style);
                let style: u8 = match style {
                    crate::screen::CursorStyle::Block
                    | crate::screen::CursorStyle::BlinkBlock => {
                        if blink { 1 } else { 2 }
                    }
                    crate::screen::CursorStyle::Underline
                    | crate::screen::CursorStyle::BlinkUnderline => {
                        if blink { 3 } else { 4 }
                    }
                    crate::screen::CursorStyle::Bar
                    | crate::screen::CursorStyle::BlinkBar => {
                        if blink { 5 } else { 6 }
                    }
                };
                put_num(response, &mut end, style as u32)?;
                put(response, &mut end, b' ')?;
                put(response, &mut end, b'q')?;
            }
            DecrQss::DecStbm => {
                put_num(response, &mut end, t.scrolling_region.top as u32 + 1)?;
                put(response, &mut end, b';')?;
                put_num(response, &mut end, t.scrolling_region.bottom as u32 + 1)?;
                put(response, &mut end, b'r')?;
            }
            DecrQss::DecSlrm => {
                if t.modes.get(Mode::enable_left_and_right_margin) {
                    put_num(response, &mut end, t.scrolling_region.left as u32 + 1)?;
                    put(response, &mut end, b';')?;
                    put_num(response, &mut end, t.scrolling_region.right as u32 + 1)?;
                    put(response, &mut end, b's')?;
                }
            }
        }
        let valid = end > prefix_len;
        put_str(response, &mut end, b"\x1b\\")?;
        response[2] = if valid { b'1' } else { b'0' };
        Ok(&response[..end])
    }
}

fn put(response: &mut [u8], end: &mut usize, byte: u8) -> Result<(), Error> {
    if *end >= response.len() {
        return Err(Error::OutOfMemory);
    }
    response[*end] = byte;
    *end += 1;
    Ok(())
}

fn put_str(response: &mut [u8], end: &mut usize, bytes: &[u8]) -> Result<(), Error> {
    for &b in bytes {
        put(response, end, b)?;
    }
    Ok(())
}

fn put_num(response: &mut [u8], end: &mut usize, mut n: u32) -> Result<(), Error> {
    let mut digits = [0u8; 10];
    let mut len = 0;
    loop {
        digits[len] = b'0' + (n % 10) as u8;
        len += 1;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    while len > 0 {
        len -= 1;
        put(response, end, digits[len])?;
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Tmux,
    /// Upstream `dcs.Command.XTGETTCAP`: owns the raw (uppercased) payload
    /// bytes; the keys are split on ';' by the response encoder (T-0325).
    XtGetTcap(Vec<u8>),
    DecrQss(DecrQss),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Inactive,
    Ignore,
    XtGetTcap(Vec<u8>),
    /// Upstream `State.decrqss`: `[2]u8` plus a 2-bit length, not a `Vec`.
    DecrQss { data: [u8; 2], len: u8 },
    Tmux(Vec<u8>),
}

#[derive(Debug, Clone)]
pub struct Handler {
    pub state: State,
    pub max_bytes: usize,
}

impl Default for Handler {
    fn default() -> Self {
        Self {
            state: State::Inactive,
            max_bytes: 1024 * 1024,
        }
    }
}

impl Handler {
    pub fn hook(&mut self, dcs: &Dcs) -> Option<Command> {
        self.state = State::Ignore;
        let cmd = match (dcs.intermediates.as_slice(), dcs.final_byte) {
            (&[], b'p') if dcs.params.len() == 1 && dcs.params[0] == 1000 => {
                self.state = State::Tmux(Vec::with_capacity(128));
                Some(Command::Tmux)
            }
            (&[b'+'], b'q') => {
                self.state = State::XtGetTcap(Vec::with_capacity(128));
                Some(Command::XtGetTcap(Vec::new()))
            }
            (&[b'$'], b'q') => {
                self.state = State::DecrQss {
                    data: [0; 2],
                    len: 0,
                };
                Some(Command::DecrQss(DecrQss::None))
            }
            _ => None,
        };
        cmd
    }

    pub fn put(&mut self, byte: u8) -> Option<Command> {
        match &mut self.state {
            State::XtGetTcap(buf) | State::Tmux(buf) => {
                if buf.len() >= self.max_bytes {
                    self.discard();
                    self.state = State::Ignore;
                    return None;
                }
                buf.push(byte);
            }
            State::DecrQss { data, len } => {
                if *len as usize >= data.len() {
                    self.discard();
                    self.state = State::Ignore;
                    return None;
                }
                data[*len as usize] = byte;
                *len += 1;
            }
            State::Inactive | State::Ignore => {}
        }
        None
    }

    /// Upstream `Handler.unhook` (dcs.zig:157-199). State is always reset;
    /// memory ownership is transferred to the returned command, so no command
    /// buffer is freed here (D11: Rust buffers drop with the value).
    pub fn unhook(&mut self) -> Option<Command> {
        let state = std::mem::replace(&mut self.state, State::Inactive);
        match state {
            State::XtGetTcap(mut data) => {
                // Upstream `dcs.tryUnhook` uppercases the payload before the
                // terminfo map lookup (lowercase hex is normalised there).
                for b in &mut data { *b = b.to_ascii_uppercase(); }
                Some(Command::XtGetTcap(data))
            }
            State::Tmux(_) => Some(Command::Tmux),
            State::DecrQss { data, len } => {
                let request = if len == 0 {
                    DecrQss::None
                } else if len == 1 {
                    match data[0] {
                        b'm' => DecrQss::Sgr,
                        b'r' => DecrQss::DecStbm,
                        b's' => DecrQss::DecSlrm,
                        _ => DecrQss::None,
                    }
                } else if data[0] == b' ' && data[1] == b'q' {
                    DecrQss::DecScusr
                } else {
                    DecrQss::None
                };
                Some(Command::DecrQss(request))
            }
            State::Inactive | State::Ignore => None,
        }
    }

    pub fn discard(&mut self) {
        self.state = State::Inactive;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terminal::Options;

    fn dcs(intermediates: &[u8], final_byte: u8) -> Dcs {
        Dcs {
            intermediates: intermediates.to_vec(),
            params: Vec::new(),
            final_byte,
        }
    }

    // upstream test: "DECRQSS command" (dcs.zig:429)
    #[test]
    fn decrqss_command() {
        let mut h = Handler::default();
        assert_eq!(h.hook(&dcs(b"$", b'q')), Some(Command::DecrQss(DecrQss::None)));
        h.put(b'm');
        assert_eq!(h.unhook(), Some(Command::DecrQss(DecrQss::Sgr)));
    }

    // upstream test: "DECRQSS invalid command" (dcs.zig:443)
    #[test]
    fn decrqss_invalid_command() {
        let mut h = Handler::default();
        assert_eq!(h.hook(&dcs(b"$", b'q')), Some(Command::DecrQss(DecrQss::None)));
        h.put(b'z');
        assert_eq!(h.unhook(), Some(Command::DecrQss(DecrQss::None)));

        h.discard();
        assert_eq!(h.hook(&dcs(b"$", b'q')), Some(Command::DecrQss(DecrQss::None)));
        h.put(b'"');
        h.put(b' ');
        h.put(b'q');
        assert_eq!(h.unhook(), None);
    }

    // upstream test: "DECRQSS response encoding" (dcs.zig:465)
    #[test]
    fn decrqss_response_encoding() {
        let mut t = Terminal::init(Options { cols: 80, rows: 24, ..Options::default() }).unwrap();
        let mut buf = [0u8; DecrQss::MAX_RESPONSE_BYTES];
        let response = |t: &mut Terminal, req: DecrQss, buf: &mut [u8]| -> String {
            String::from_utf8(req.encode(t, buf).unwrap().to_vec()).unwrap()
        };
        assert_eq!(response(&mut t, DecrQss::None, &mut buf), "\x1BP0$r\x1B\\");
        assert_eq!(response(&mut t, DecrQss::Sgr, &mut buf), "\x1BP1$r0m\x1B\\");

        t.setAttribute(crate::stream::Attribute::Bold).unwrap();
        t.setAttribute(crate::stream::Attribute::Underline(curly())).unwrap();
        assert_eq!(
            response(&mut t, DecrQss::Sgr, &mut buf),
            "\x1BP1$r0;1;4:3m\x1B\\"
        );

        t.setCursorStyle(crate::screen::CursorStyle::Underline);
        assert_eq!(response(&mut t, DecrQss::DecScusr, &mut buf), "\x1BP1$r4 q\x1B\\");

        t.scrolling_region.top = 4;
        t.scrolling_region.bottom = 19;
        assert_eq!(response(&mut t, DecrQss::DecStbm, &mut buf), "\x1BP1$r5;20r\x1B\\");
        assert_eq!(response(&mut t, DecrQss::DecSlrm, &mut buf), "\x1BP0$r\x1B\\");
        t.modes.set(Mode::enable_left_and_right_margin, true);
        t.scrolling_region.left = 2;
        t.scrolling_region.right = 69;
        assert_eq!(response(&mut t, DecrQss::DecSlrm, &mut buf), "\x1BP1$r3;70s\x1B\\");
    }

    fn curly() -> crate::stream::sgr::Underline {
        crate::stream::sgr::Underline::Curly
    }

    // upstream test: "DECRQSS largest response fits fixed buffer" (dcs.zig:508)
    #[test]
    fn decrqss_largest_response_fits_fixed_buffer() {
        let mut t = Terminal::init(Options { cols: 80, rows: 24, ..Options::default() }).unwrap();
        let attrs = [
            crate::stream::Attribute::Bold,
            crate::stream::Attribute::Faint,
            crate::stream::Attribute::Italic,
            crate::stream::Attribute::Underline(crate::stream::sgr::Underline::Dashed),
            crate::stream::Attribute::Blink,
            crate::stream::Attribute::Inverse,
            crate::stream::Attribute::Invisible,
            crate::stream::Attribute::Strikethrough,
            crate::stream::Attribute::Overline,
            crate::stream::Attribute::DirectColorFg(crate::stream::sgr::Rgb { r: 255, g: 255, b: 255 }),
            crate::stream::Attribute::DirectColorBg(crate::stream::sgr::Rgb { r: 255, g: 255, b: 255 }),
        ];
        for attr in attrs {
            t.setAttribute(attr).unwrap();
        }
        let mut buf = [0u8; DecrQss::MAX_RESPONSE_BYTES];
        let encoded = DecrQss::Sgr.encode(&mut t, &mut buf).unwrap();
        let expected = "\x1BP1$r0;1;2;3;4:5;53;5;7;8;9;38:2::255:255:255;48:2::255:255:255m\x1B\\";
        assert_eq!(std::str::from_utf8(encoded).unwrap(), expected);
        assert!(encoded.len() <= DecrQss::MAX_RESPONSE_BYTES);
    }

    // upstream test: "unknown DCS command" (dcs.zig:355)
    #[test]
    fn unknown_dcs_command() {
        let mut h = Handler::default();
        assert_eq!(h.hook(&dcs(&[], b'A')), None);
        assert_eq!(h.state, State::Ignore);
        assert_eq!(h.unhook(), None);
        assert_eq!(h.state, State::Inactive);
    }

    // upstream test: "XTGETTCAP command" (dcs.zig:367)
    #[test]
    fn xtgettcap_command() {
        let mut h = Handler::default();
        assert_eq!(h.hook(&dcs(b"+", b'q')), Some(Command::XtGetTcap(Vec::new())));
        for byte in b"536D756C78" {
            let _ = h.put(*byte);
        }
        let Some(Command::XtGetTcap(data)) = h.unhook() else { panic!("expected XTGETTCAP") };
        assert_eq!(b"536D756C78", data.as_slice());
    }

    // upstream test: "XTGETTCAP mixed case" (dcs.zig:382)
    #[test]
    fn xtgettcap_mixed_case() {
        let mut h = Handler::default();
        assert_eq!(h.hook(&dcs(b"+", b'q')), Some(Command::XtGetTcap(Vec::new())));
        for byte in b"536d756C78" {
            let _ = h.put(*byte);
        }
        let Some(Command::XtGetTcap(data)) = h.unhook() else { panic!("expected XTGETTCAP") };
        assert_eq!(b"536D756C78", data.as_slice());
    }

    // upstream test: "XTGETTCAP command multiple keys" (dcs.zig:397)
    #[test]
    fn xtgettcap_command_multiple_keys() {
        let mut h = Handler::default();
        assert_eq!(h.hook(&dcs(b"+", b'q')), Some(Command::XtGetTcap(Vec::new())));
        for byte in b"536D756C78;536D756C78" {
            let _ = h.put(*byte);
        }
        let Some(Command::XtGetTcap(data)) = h.unhook() else { panic!("expected XTGETTCAP") };
        let keys: Vec<&[u8]> = data.split(|b| *b == b';').collect();
        assert_eq!(vec![&b"536D756C78"[..], &b"536D756C78"[..]], keys);
    }

    // upstream test: "XTGETTCAP command invalid data" (dcs.zig:413)
    #[test]
    fn xtgettcap_command_invalid_data() {
        let mut h = Handler::default();
        assert_eq!(h.hook(&dcs(b"+", b'q')), Some(Command::XtGetTcap(Vec::new())));
        for byte in b"who;536D756C78" {
            let _ = h.put(*byte);
        }
        let Some(Command::XtGetTcap(data)) = h.unhook() else { panic!("expected XTGETTCAP") };
        let keys: Vec<&[u8]> = data.split(|b| *b == b';').collect();
        assert_eq!(vec![&b"WHO"[..], &b"536D756C78"[..]], keys);
    }
}
