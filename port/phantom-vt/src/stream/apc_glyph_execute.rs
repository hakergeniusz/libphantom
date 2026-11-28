// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/apc/glyph/execute.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Glyph protocol request execution (T-140 backfill). Scalar-first 1:1
//! translation: reply suppression, error mapping and glossary coverage are
//! preserved against the request parser in `apc_glyph_request`.

use std::collections::HashSet;

use super::apc_glyph_request::{
    Clear, CommandParser, GlyphDecodeError, ParseError, Query, Register, Reply, Request,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Formats {
    pub glyf: bool,
}

pub const SUPPORTED_FORMATS: Formats = Formats { glyf: true };

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueryStatus {
    pub glossary: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Ok,
    Err,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reason {
    None,
    Other(String),
    OutOfNamespace,
    PayloadTooLarge,
    MalformedPayload,
    CompositeUnsupported,
    HintingUnsupported,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Response {
    Support { fmt: Formats },
    Query { cp: u32, status: QueryStatus },
    Register { cp: u32, status: Status, reason: Reason },
    Clear { status: Status, reason: String },
}

fn register_ok(cp: u32) -> Response {
    Response::Register {
        cp,
        status: Status::Ok,
        reason: Reason::None,
    }
}

fn register_err(cp: u32, reason: Reason) -> Response {
    Response::Register {
        cp,
        status: Status::Err,
        reason,
    }
}

fn clear_ok() -> Response {
    Response::Clear {
        status: Status::Ok,
        reason: String::new(),
    }
}

fn clear_err(reason: &str) -> Response {
    Response::Clear {
        status: Status::Err,
        reason: reason.to_string(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RegisterError {
    OutOfNamespace,
    PayloadTooLarge,
    MalformedPayload,
    CompositeUnsupported,
    HintingUnsupported,
}

fn reason_for(err: RegisterError) -> Reason {
    match err {
        RegisterError::OutOfNamespace => Reason::OutOfNamespace,
        RegisterError::PayloadTooLarge => Reason::PayloadTooLarge,
        RegisterError::MalformedPayload => Reason::MalformedPayload,
        RegisterError::CompositeUnsupported => Reason::CompositeUnsupported,
        RegisterError::HintingUnsupported => Reason::HintingUnsupported,
    }
}

fn from_decode_error(err: GlyphDecodeError) -> RegisterError {
    match err {
        GlyphDecodeError::PayloadTooLarge => RegisterError::PayloadTooLarge,
        GlyphDecodeError::MalformedPayload => RegisterError::MalformedPayload,
        GlyphDecodeError::CompositeUnsupported => RegisterError::CompositeUnsupported,
        GlyphDecodeError::HintingUnsupported => RegisterError::HintingUnsupported,
    }
}

fn is_pua(cp: u32) -> bool {
    (0xE000..=0xF8FF).contains(&cp)
        || (0xF0000..=0xFFFFD).contains(&cp)
        || (0x100000..=0x10FFFD).contains(&cp)
}

/// Mirror of upstream `Glyphary`: the set of registered codepoints.
#[derive(Debug, Default)]
pub struct Glossary {
    entries: HashSet<u32>,
}

impl Glossary {
    pub fn empty() -> Glossary {
        Glossary::default()
    }

    pub fn contains(&self, cp: u32) -> bool {
        self.entries.contains(&cp)
    }

    fn register(&mut self, cp: u32) -> Result<(), RegisterError> {
        if !is_pua(cp) {
            return Err(RegisterError::OutOfNamespace);
        }
        self.entries.insert(cp);
        Ok(())
    }

    fn delete(&mut self, cp: u32) -> Result<(), RegisterError> {
        if !is_pua(cp) {
            return Err(RegisterError::OutOfNamespace);
        }
        self.entries.remove(&cp);
        Ok(())
    }

    fn clear(&mut self) {
        self.entries.clear();
    }
}

/// Mirrors upstream `execute`: never fails, but the response may carry an
/// error and the glossary may be left unchanged.
pub fn execute(req: &Request, glossary: &mut Glossary) -> Option<Response> {
    match req {
        Request::Support => Some(Response::Support { fmt: SUPPORTED_FORMATS }),
        Request::Query(qry) => execute_query(qry, glossary),
        Request::Register(reg) => execute_register(reg, glossary),
        Request::Clear(clr) => execute_clear(clr, glossary),
    }
}

fn execute_query(qry: &Query, glossary: &Glossary) -> Option<Response> {
    let cp = qry.get_cp()?;
    Some(Response::Query {
        cp,
        status: QueryStatus {
            glossary: glossary.contains(cp),
        },
    })
}

fn register_fallible(reg: &Register, glossary: &mut Glossary) -> Result<u32, RegisterError> {
    let cp = reg.get_cp().ok_or(RegisterError::MalformedPayload)?;
    if !is_pua(cp) {
        return Err(RegisterError::OutOfNamespace);
    }
    reg.decode_glyf_payload().map_err(from_decode_error)?;
    glossary.register(cp)?;
    Ok(cp)
}

fn execute_register(reg: &Register, glossary: &mut Glossary) -> Option<Response> {
    let reply = reg.get_reply().unwrap_or(Reply::All);
    match register_fallible(reg, glossary) {
        Ok(cp) => match reply {
            Reply::None | Reply::Failures => None,
            Reply::All => Some(register_ok(cp)),
        },
        Err(err) => match reply {
            Reply::None => None,
            Reply::All | Reply::Failures => Some(register_err(
                reg.get_cp().unwrap_or(0),
                reason_for(err),
            )),
        },
    }
}

fn execute_clear(clr: &Clear, glossary: &mut Glossary) -> Option<Response> {
    if let Some(cp) = clr.get_cp() {
        if glossary.delete(cp).is_err() {
            return Some(clear_err("out_of_namespace"));
        }
    } else if clr.has_cp() {
        return Some(clear_err("malformed_payload"));
    } else {
        glossary.clear();
    }
    Some(clear_ok())
}

fn test_parse(data: &str) -> Result<Request, ParseError> {
    let mut parser = CommandParser::init(1024 * 1024);
    for &byte in data.as_bytes() {
        parser.feed(byte)?;
    }
    parser.complete()
}

// upstream test: "execute register stores glyph and returns success"
#[test]
fn execute_register_stores_glyph_and_returns_success() {
    let mut glossary = Glossary::empty();
    let req = test_parse("r;cp=e0a0;AAAAAAAAAAAAAA==").unwrap();
    assert_eq!(
        execute(&req, &mut glossary),
        Some(register_ok(0xE0A0))
    );
    assert!(glossary.contains(0xE0A0));
}

// upstream test: "execute register reply failures suppresses success"
#[test]
fn execute_register_reply_failures_suppresses_success() {
    let mut glossary = Glossary::empty();
    let req = test_parse("r;cp=e0a0;reply=2;AAAAAAAAAAAAAA==").unwrap();
    assert_eq!(execute(&req, &mut glossary), None);
    assert!(glossary.contains(0xE0A0));
}

// upstream test: "execute register reply none suppresses failure"
#[test]
fn execute_register_reply_none_suppresses_failure() {
    let mut glossary = Glossary::empty();
    let req = test_parse("r;cp=41;reply=0;%%%not-base64%%%").unwrap();
    assert_eq!(execute(&req, &mut glossary), None);
    assert!(!glossary.contains(b'A' as u32));
}

// upstream test: "execute register rejects non-PUA"
#[test]
fn execute_register_rejects_non_pua() {
    let mut glossary = Glossary::empty();
    let req = test_parse("r;cp=41;AAAAAAAAAAAAAA==").unwrap();
    assert_eq!(
        execute(&req, &mut glossary),
        Some(register_err(b'A' as u32, Reason::OutOfNamespace))
    );
    assert!(!glossary.contains(b'A' as u32));
}

// upstream test: "execute register reports malformed payload"
#[test]
fn execute_register_reports_malformed_payload() {
    let mut glossary = Glossary::empty();
    let req = test_parse("r;cp=e0a0;%%%not-base64%%%").unwrap();
    assert_eq!(
        execute(&req, &mut glossary),
        Some(register_err(0xE0A0, Reason::MalformedPayload))
    );
    assert!(!glossary.contains(0xE0A0));
}

fn register(glossary: &mut Glossary, data: &str) {
    let req = test_parse(data).unwrap();
    let _ = execute(&req, glossary);
}

// upstream test: "execute clear removes all glyphs"
#[test]
fn execute_clear_removes_all_glyphs() {
    let mut glossary = Glossary::empty();
    register(&mut glossary, "r;cp=e0a0;AAAAAAAAAAAAAA==");
    register(&mut glossary, "r;cp=e0a1;AAAAAAAAAAAAAA==");
    let req = test_parse("c").unwrap();
    assert_eq!(execute(&req, &mut glossary), Some(clear_ok()));
    assert!(!glossary.contains(0xE0A0));
    assert!(!glossary.contains(0xE0A1));
}

// upstream test: "execute clear removes one glyph"
#[test]
fn execute_clear_removes_one_glyph() {
    let mut glossary = Glossary::empty();
    register(&mut glossary, "r;cp=e0a0;AAAAAAAAAAAAAA==");
    register(&mut glossary, "r;cp=e0a1;AAAAAAAAAAAAAA==");
    let req = test_parse("c;cp=e0a0").unwrap();
    assert_eq!(execute(&req, &mut glossary), Some(clear_ok()));
    assert!(!glossary.contains(0xE0A0));
    assert!(glossary.contains(0xE0A1));
}

// upstream test: "execute clear rejects non-PUA"
#[test]
fn execute_clear_rejects_non_pua() {
    let mut glossary = Glossary::empty();
    let req = test_parse("c;cp=41").unwrap();
    assert_eq!(
        execute(&req, &mut glossary),
        Some(clear_err("out_of_namespace"))
    );
}

// upstream test: "execute clear rejects malformed cp without clearing glossary"
#[test]
fn execute_clear_rejects_malformed_cp_without_clearing_glossary() {
    let mut glossary = Glossary::empty();
    register(&mut glossary, "r;cp=e0a0;AAAAAAAAAAAAAA==");
    register(&mut glossary, "r;cp=e0a1;AAAAAAAAAAAAAA==");
    for data in ["c;cp=zz", "c;cp=", "c;cp=200000"] {
        let req = test_parse(data).unwrap();
        assert_eq!(
            execute(&req, &mut glossary),
            Some(clear_err("malformed_payload"))
        );
        assert!(glossary.contains(0xE0A0));
        assert!(glossary.contains(0xE0A1));
    }
}

// upstream test: "execute query reports no coverage"
#[test]
fn execute_query_reports_no_coverage() {
    let mut glossary = Glossary::empty();
    let req = test_parse("q;cp=e0a0").unwrap();
    assert_eq!(
        execute(&req, &mut glossary),
        Some(Response::Query {
            cp: 0xE0A0,
            status: QueryStatus { glossary: false },
        })
    );
}

// upstream test: "execute query reports glossary coverage"
#[test]
fn execute_query_reports_glossary_coverage() {
    let mut glossary = Glossary::empty();
    register(&mut glossary, "r;cp=e0a0;AAAAAAAAAAAAAA==");
    let req = test_parse("q;cp=e0a0").unwrap();
    assert_eq!(
        execute(&req, &mut glossary),
        Some(Response::Query {
            cp: 0xE0A0,
            status: QueryStatus { glossary: true },
        })
    );
}

// upstream test: "execute query without cp returns no response"
#[test]
fn execute_query_without_cp_returns_no_response() {
    let mut glossary = Glossary::empty();
    let req = test_parse("q;foo=bar").unwrap();
    assert_eq!(execute(&req, &mut glossary), None);
}
