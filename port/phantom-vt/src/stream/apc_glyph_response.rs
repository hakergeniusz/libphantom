// SPDX-License-Identifier: MIT
// Upstream: src/terminal/apc/glyph/response.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Kitty/Ghostty Glyph Protocol response wire format (T-141 backfill).
//! Scalar-first 1:1 translation of `formatWire` and the coverage/reason names.

/// Upstream `Coverage`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Coverage {
    pub system: bool,
    pub glossary: bool,
}

impl Coverage {
    /// Mirrors upstream `Coverage.init`: unknown names are ignored.
    pub fn init(value: &str) -> Coverage {
        let mut result = Coverage::default();
        for name in value.split(',') {
            match name {
                "system" => result.system = true,
                "glossary" => result.glossary = true,
                _ => {}
            }
        }
        result
    }
}

/// Upstream `Response.Support.Formats`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Formats {
    pub glyf: bool,
    pub colrv0: bool,
    pub colrv1: bool,
}

/// Upstream `Response.Register.Reason`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reason {
    OutOfNamespace,
    CompositeUnsupported,
    HintingUnsupported,
    MalformedPayload,
    PayloadTooLarge,
    Other(String),
}

impl Reason {
    /// Mirrors upstream `Reason.name`.
    pub fn name(&self) -> &str {
        match self {
            Reason::OutOfNamespace => "out_of_namespace",
            Reason::CompositeUnsupported => "composite_unsupported",
            Reason::HintingUnsupported => "hinting_unsupported",
            Reason::MalformedPayload => "malformed_payload",
            Reason::PayloadTooLarge => "payload_too_large",
            Reason::Other(s) => s,
        }
    }
}

/// Upstream `Response`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Response {
    Support { fmt: Formats },
    Query { cp: u32, status: Coverage },
    Register { cp: u32, status: u8, reason: Option<Reason> },
    Clear { status: u8, reason: Option<String> },
}

impl Response {
    /// Mirrors upstream `Response.formatWire`: `ESC _ 25a1 ; <verb> ;
    /// <key=value>* ESC \`.
    pub fn format_wire(&self) -> String {
        let mut out = String::from("\x1b_25a1;");
        match self {
            Response::Support { fmt } => {
                out.push_str("s;fmt=");
                let mut names: Vec<&str> = Vec::new();
                if fmt.glyf {
                    names.push("glyf");
                }
                if fmt.colrv0 {
                    names.push("colrv0");
                }
                if fmt.colrv1 {
                    names.push("colrv1");
                }
                out.push_str(&names.join(","));
            }
            Response::Query { cp, status } => {
                out.push_str(&format!("q;cp={cp:x};status="));
                let mut names: Vec<&str> = Vec::new();
                if status.system {
                    names.push("system");
                }
                if status.glossary {
                    names.push("glossary");
                }
                out.push_str(&names.join(","));
            }
            Response::Register { cp, status, reason } => {
                out.push_str(&format!("r;cp={cp:x};status={status}"));
                if let Some(reason) = reason {
                    out.push_str(";reason=");
                    out.push_str(reason.name());
                }
            }
            Response::Clear { status, reason } => {
                out.push_str(&format!("c;status={status}"));
                if let Some(reason) = reason {
                    out.push_str(";reason=");
                    out.push_str(reason);
                }
            }
        }
        out.push('\x1b');
        out.push('\\');
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "support formats default to no advertised formats"
    #[test]
    fn support_formats_default_to_no_advertised_formats() {
        assert_eq!(Formats::default(), Formats { glyf: false, colrv0: false, colrv1: false });
    }

    // upstream test: "response support formatWire"
    #[test]
    fn response_support_format_wire() {
        let resp = Response::Support { fmt: Formats { glyf: true, colrv0: true, colrv1: false } };
        assert_eq!(resp.format_wire(), "\x1b_25a1;s;fmt=glyf,colrv0\x1b\\");
    }

    // upstream test: "response support formatWire with no formats"
    #[test]
    fn response_support_format_wire_with_no_formats() {
        let resp = Response::Support { fmt: Formats::default() };
        assert_eq!(resp.format_wire(), "\x1b_25a1;s;fmt=\x1b\\");
    }

    // upstream test: "response query formatWire"
    #[test]
    fn response_query_format_wire() {
        let resp = Response::Query {
            cp: 0xE0A0,
            status: Coverage { system: true, glossary: true },
        };
        assert_eq!(resp.format_wire(), "\x1b_25a1;q;cp=e0a0;status=system,glossary\x1b\\");
    }

    // upstream test: "response query formatWire with no coverage"
    #[test]
    fn response_query_format_wire_with_no_coverage() {
        let resp = Response::Query { cp: 0xE0A0, status: Coverage::default() };
        assert_eq!(resp.format_wire(), "\x1b_25a1;q;cp=e0a0;status=\x1b\\");
    }

    // upstream test: "coverage parses comma-separated names"
    #[test]
    fn coverage_parses_comma_separated_names() {
        assert_eq!(Coverage::init(""), Coverage::default());
        assert_eq!(Coverage::init("system"), Coverage { system: true, glossary: false });
        assert_eq!(Coverage::init("glossary"), Coverage { system: false, glossary: true });
        assert_eq!(Coverage::init("system,glossary"), Coverage { system: true, glossary: true });
        assert_eq!(Coverage::init("glossary,system"), Coverage { system: true, glossary: true });
        assert_eq!(Coverage::init("system,future"), Coverage { system: true, glossary: false });
        assert_eq!(Coverage::init("future"), Coverage::default());
    }

    // upstream test: "response register success formatWire"
    #[test]
    fn response_register_success_format_wire() {
        let resp = Response::Register { cp: 0xE0A0, status: 0, reason: None };
        assert_eq!(resp.format_wire(), "\x1b_25a1;r;cp=e0a0;status=0\x1b\\");
    }

    // upstream test: "response register error formatWire"
    #[test]
    fn response_register_error_format_wire() {
        let resp = Response::Register {
            cp: 0xE0A0,
            status: 1,
            reason: Some(Reason::OutOfNamespace),
        };
        assert_eq!(
            resp.format_wire(),
            "\x1b_25a1;r;cp=e0a0;status=1;reason=out_of_namespace\x1b\\"
        );
    }

    // upstream test: "response register arbitrary status formatWire"
    #[test]
    fn response_register_arbitrary_status_format_wire() {
        let resp = Response::Register {
            cp: 0xE0A0,
            status: 37,
            reason: Some(Reason::PayloadTooLarge),
        };
        assert_eq!(
            resp.format_wire(),
            "\x1b_25a1;r;cp=e0a0;status=37;reason=payload_too_large\x1b\\"
        );
    }

    // upstream test: "register reason names"
    #[test]
    fn register_reason_names() {
        assert_eq!(Reason::OutOfNamespace.name(), "out_of_namespace");
        assert_eq!(Reason::CompositeUnsupported.name(), "composite_unsupported");
        assert_eq!(Reason::HintingUnsupported.name(), "hinting_unsupported");
        assert_eq!(Reason::MalformedPayload.name(), "malformed_payload");
        assert_eq!(Reason::PayloadTooLarge.name(), "payload_too_large");
        assert_eq!(Reason::Other("future_reason".into()).name(), "future_reason");
    }

    // upstream test: "response clear formatWire"
    #[test]
    fn response_clear_format_wire() {
        let resp = Response::Clear { status: 0, reason: None };
        assert_eq!(resp.format_wire(), "\x1b_25a1;c;status=0\x1b\\");
    }

    // upstream test: "response clear error formatWire"
    #[test]
    fn response_clear_error_format_wire() {
        let resp = Response::Clear {
            status: 1,
            reason: Some("out_of_namespace".into()),
        };
        assert_eq!(
            resp.format_wire(),
            "\x1b_25a1;c;status=1;reason=out_of_namespace\x1b\\"
        );
    }
}
