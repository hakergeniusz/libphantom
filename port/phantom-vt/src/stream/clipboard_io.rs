// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/clipboard.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/kitty/clipboard_grants.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/kitty/clipboard_response.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! T-0323/T-0324/T-0325: synchronous clipboard effect request shapes and the
//! OSC 5522 response encoder. 1:1 translation of the Zig reply-ctx idiom:
//! the callback fills a Cell<Option<Result>> that the handler reads after the
//! call returns, so no self-reference and no public C ABI change (W3-B2 D3).

use std::cell::RefCell;

/// Upstream reply_ctx/reply_fn pair: the first reply wins, later ones are
/// ignored (as upstream's `replied` / `status != null` guards require).
#[derive(Debug)]
pub struct Reply<T> { first: RefCell<Option<T>> }
impl<T> Default for Reply<T> {
    fn default() -> Self { Reply { first: RefCell::new(None) } }
}
impl<T> Reply<T> {
    pub fn set_once(&self, value: T) {
        let mut slot = self.first.borrow_mut();
        if slot.is_none() { *slot = Some(value); }
    }
    pub fn take(&self) -> Option<T> { self.first.borrow_mut().take() }
}

/// Upstream `clipboard.Location`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Location { Standard, Selection, Primary }

/// Upstream `clipboard.Content`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Content { pub mime: String, pub data: Vec<u8> }

/// Upstream `clipboard.isTextMime`.
pub fn is_text_mime(mime: &str) -> bool {
    matches!(mime, "text/plain" | "text/plain;charset=utf-8" | "UTF8_STRING" | "TEXT" | "STRING")
}

/// Upstream `clipboard.Write.Result.Status` / `kitty.Status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status { Ok, Done, Data, Eperm, Enosys, Ebusy, Einval, Eio, Ebig }

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Ok => "OK", Status::Done => "DONE", Status::Data => "DATA",
            Status::Eperm => "EPERM",
            Status::Enosys => "ENOSYS", Status::Ebusy => "EBUSY", Status::Einval => "EINVAL",
            Status::Eio => "EIO", Status::Ebig => "EFBIG",
        }
    }
}

/// Upstream `clipboard.Write.Result`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteResult {
    Denied, Unsupported, Busy, InvalidData, IoError,
    Success { remember: bool },
}

/// Upstream `clipboard.Read.Result`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadResult {
    Denied, Unsupported, Busy, IoError,
    Success { contents: Vec<Content>, available: Vec<String>, remember: bool },
}

/// Upstream `clipboard.Write` request. The reply slot replaces the Zig
/// `reply_ctx`/`reply_fn` pair (D11 translation); the callback fills it.
#[derive(Debug)]
pub struct Write<'a> {
    pub location: Location,
    pub contents: Vec<Content>,
    pub name: &'a str,
    pub granted: bool,
    pub can_remember: bool,
    pub reply: &'a Reply<WriteResult>,
}

/// Upstream `clipboard.Read` request; the reply slot is the Rust form of
/// `reply_ctx`/`reply_fn`.
#[derive(Debug)]
pub struct Read<'a> {
    pub location: Location,
    pub mimes: Vec<&'a str>,
    pub list: bool,
    pub name: &'a str,
    pub granted: bool,
    pub can_remember: bool,
    pub reply: &'a Reply<ReadResult>,
}

/// Upstream `kitty.Grants`: a bounded list of session passwords with
/// per-direction permission and optional one-time consumption.
#[derive(Debug, Clone, Default)]
pub struct Grants { entries: Vec<Grant> }

#[derive(Debug, Clone)]
struct Grant { pw: String, read: bool, write: bool, one_time: bool }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction { Read, Write }

impl Grants {
    const MAX: usize = 32;
    /// Upstream `Grants.grant`.
    pub fn grant(&mut self, pw: &str, dir: Direction, one_time: bool) {
        if pw.is_empty() || pw.len() > 128 { return; }
        if let Some(g) = self.entries.iter_mut().find(|g| g.pw == pw) {
            g.one_time = g.one_time && one_time;
        } else {
            if self.entries.len() >= Self::MAX { self.entries.remove(0); }
            self.entries.push(Grant { pw: pw.to_string(), read: false, write: false, one_time });
        }
        let g = self.entries.iter_mut().find(|g| g.pw == pw).expect("grant just inserted");
        match dir { Direction::Read => g.read = true, Direction::Write => g.write = true }
    }
    /// Upstream `Grants.use`: a one-time entry is consumed even when the
    /// direction does not match (kitty pop-on-check behavior).
    pub fn use_grant(&mut self, pw: &str, dir: Direction) -> bool {
        if pw.is_empty() { return false; }
        let Some(idx) = self.entries.iter().position(|g| g.pw == pw) else { return false; };
        let g = &self.entries[idx];
        let allowed = match dir { Direction::Read => g.read, Direction::Write => g.write };
        if g.one_time { self.entries.remove(idx); }
        allowed
    }
    /// Upstream `Handler.fullReset` clears all session grants.
    pub fn clear(&mut self) { self.entries.clear(); }
    /// Number of live grant entries (upstream entries.items.len).
    pub fn len(&self) -> usize { self.entries.len() }
}

/// Standard base64 encoder (upstream uses `std.base64.standard.Encoder`).
pub fn b64_encode(input: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((input.len() + 2) / 3 * 4);
    let mut i = 0;
    while i + 3 <= input.len() {
        let n = ((input[i] as u32) << 16) | ((input[i + 1] as u32) << 8) | input[i + 2] as u32;
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
        out.push(T[((n >> 6) & 63) as usize] as char);
        out.push(T[(n & 63) as usize] as char);
        i += 3;
    }
    match input.len() - i {
        1 => {
            let n = (input[i] as u32) << 16;
            out.push(T[((n >> 18) & 63) as usize] as char);
            out.push(T[((n >> 12) & 63) as usize] as char);
            out.push_str("==");
        }
        2 => {
            let n = ((input[i] as u32) << 16) | ((input[i + 1] as u32) << 8);
            out.push(T[((n >> 18) & 63) as usize] as char);
            out.push(T[((n >> 12) & 63) as usize] as char);
            out.push(T[((n >> 6) & 63) as usize] as char);
            out.push('=');
        }
        _ => {}
    }
    out
}

/// OSC string terminator. Upstream echoes the request terminator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Terminator { St, Bel }
impl Terminator {
    pub fn from_bel(bel: bool) -> Terminator { if bel { Terminator::Bel } else { Terminator::St } }
    pub fn as_bytes(self) -> &'static [u8] {
        match self { Terminator::St => b"\x1b\\", Terminator::Bel => b"\x07" }
    }
}

/// Upstream `kitty_clipboard.Response`: metadata byte order is
/// type,status,loc,id,mime,pw, then an optional payload.
pub struct Response<'a> {
    pub op: &'a str,
    pub status: Status,
    pub primary: bool,
    pub id: &'a str,
    pub mime: Option<&'a str>,
    pub pw: Option<&'a str>,
    pub payload: &'a [u8],
    pub terminator: Terminator,
}

impl<'a> Default for Response<'a> {
    fn default() -> Self {
        Response { op: "write", status: Status::Done, primary: false, id: "", mime: None,
                   pw: None, payload: &[], terminator: Terminator::St }
    }
}

impl Response<'_> {
    pub fn encode(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(b"\x1b]5522;type=");
        out.extend_from_slice(self.op.as_bytes());
        out.extend_from_slice(b":status=");
        out.extend_from_slice(self.status.as_str().as_bytes());
        if self.primary { out.extend_from_slice(b":loc=primary"); }
        if !self.id.is_empty() {
            out.extend_from_slice(b":id=");
            out.extend_from_slice(self.id.as_bytes());
        }
        if let Some(mime) = self.mime {
            out.extend_from_slice(b":mime=");
            out.extend_from_slice(b64_encode(mime.as_bytes()).as_bytes());
        }
        if let Some(pw) = self.pw {
            out.extend_from_slice(b":pw=");
            out.extend_from_slice(b64_encode(pw.as_bytes()).as_bytes());
        }
        if !self.payload.is_empty() {
            out.push(b';');
            out.extend_from_slice(b64_encode(self.payload).as_bytes());
        }
        out.extend_from_slice(self.terminator.as_bytes());
    }
}

pub const READ_CHUNK_SIZE: usize = 4096;
pub const MAX_READ_MIMES: usize = 4;
pub const TARGETS_MIME: &str = ".";

/// Upstream `kitty_clipboard.ReadSuccess.encode`.
pub fn encode_read_success(
    out: &mut Vec<u8>,
    primary: bool,
    id: &str,
    pw: Option<&str>,
    list: bool,
    available: &[String],
    contents: &[Content],
    terminator: Terminator,
) {
    Response { op: "read", status: Status::Ok, primary, id, pw, terminator, ..Default::default() }
        .encode(out);
    if list {
        let mut listing = Response {
            op: "read", status: Status::Data, mime: Some(TARGETS_MIME), pw, terminator,
            ..Default::default()
        };
        // encodeMetadata only: strip the terminator the encode() would add.
        let mut tmp = Vec::new();
        listing.id = id;
        listing.encode(&mut tmp);
        tmp.truncate(tmp.len() - terminator.as_bytes().len());
        out.extend_from_slice(&tmp);
        if !available.is_empty() {
            out.push(b';');
            let mut joined = String::new();
            for (i, mime) in available.iter().enumerate() {
                if i > 0 { joined.push(' '); }
                joined.push_str(mime);
            }
            joined.push('\n');
            out.extend_from_slice(b64_encode(joined.as_bytes()).as_bytes());
        }
        out.extend_from_slice(terminator.as_bytes());
    }
    for content in contents {
        let mut i = 0;
        while i < content.data.len() {
            let n = (content.data.len() - i).min(READ_CHUNK_SIZE);
            Response {
                op: "read", status: Status::Data, id,
                mime: Some(&content.mime), pw,
                payload: &content.data[i..i + n], terminator,
                ..Default::default()
            }.encode(out);
            i += n;
        }
    }
    Response { op: "read", status: Status::Done, id, pw, terminator, ..Default::default() }
        .encode(out);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn response_basic_status_packet() {
        let mut out = Vec::new();
        Response::default().encode(&mut out);
        assert_eq!(out.as_slice(), b"\x1b]5522;type=write:status=DONE\x1b\\".as_slice());
    }
    #[test]
    fn response_id_echo_and_terminator() {
        let mut out = Vec::new();
        Response { status: Status::Eperm, id: "42", terminator: Terminator::Bel, ..Default::default() }
            .encode(&mut out);
        assert_eq!(out.as_slice(), b"\x1b]5522;type=write:status=EPERM:id=42\x07".as_slice());
    }
}