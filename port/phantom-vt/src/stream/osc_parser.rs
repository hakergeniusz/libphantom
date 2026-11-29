// SPDX-License-Identifier: MIT
// Upstream: src/terminal/osc.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/osc/parsers/rxvt_extension.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/osc/parsers/change_window_icon.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/osc/parsers/mouse_shape.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/osc/parsers/report_pwd.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Local OSC prefix/capture state machine used by the byte parser.
//! 1:1 translation of upstream `osc.Parser` prefix states, allocator checks,
//! capture limits and `end` dispatch. Payload bodies live in the `osc_*`
//! modules of this directory and are called from `dispatch`; this file only
//! translates their results into the `crate::osc::Command` seam.

use super::osc9;
use super::osc_change_window_title;
use super::osc_clipboard_operation;
use super::osc_color;
use super::osc_hierarchical_context;
use super::osc_hyperlink;
use super::osc_iterm2;
use super::osc_kitty_clipboard;
use super::osc_kitty_color;
use super::osc_kitty_desktop_notification;
use super::osc_kitty_dnd;
use super::osc_kitty_text_sizing;
use super::osc_program_status;
use super::osc_semantic_prompt;
use crate::osc::{Command, ProgramStatus, ProgressReport, SemanticPrompt, Terminator, Unknown};

pub const MAX_BUF: usize = 2048;
pub const MAX_ALLOCATING_BUF: usize = 8 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Start,
    Invalid,
    Unknown,
    UnknownTruncated,
    Prefix(String),
    Capturing(String, Vec<u8>),
}

/// All supported OSC numeric prefixes from upstream `Parser.State` (osc.zig:439-490).
/// States that only bridge to longer numbers are included too; ending on one of
/// them is invalid upstream (`end`, osc.zig:1109-1124).
const PREFIXES: &[&str] = &[
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9",
    "10", "11", "12", "13", "14", "15", "16", "17", "18", "19",
    "21", "22", "30", "300", "3008", "52", "55", "66", "72", "75",
    "750", "7501", "77", "99", "104", "105", "110", "111", "112", "113",
    "114", "115", "116", "117", "118", "119", "133", "552", "777", "1337", "5522",
];

/// Prefixes whose `;` branch calls `ensureAllocator()` in upstream `next`
/// (osc.zig:904-956). With no allocator the state becomes invalid immediately.
fn needs_allocator(prefix: &str) -> bool {
    matches!(prefix,
        "4" | "5" | "10" | "11" | "12" | "13" | "14" | "15" | "16" | "17"
        | "18" | "19" | "21" | "104" | "105" | "110" | "111" | "112" | "113"
        | "114" | "115" | "116" | "117" | "118" | "119")
}

/// Prefixes that call `captureTrailing(.allocating)` upstream (osc.zig:977-1044,
/// 1053). Without an allocator these fall back to the fixed MAX_BUF buffer.
fn is_allocating(prefix: &str) -> bool {
    matches!(prefix, "52" | "66" | "72" | "99" | "7501" | "5522")
}

fn capture_limit(prefix: &str, alloc: bool, max_allocating_bytes: usize) -> usize {
    if alloc && is_allocating(prefix) {
        max_allocating_bytes
    } else {
        MAX_BUF
    }
}

pub struct Parser {
    pub alloc: bool,
    pub max_allocating_bytes: usize,
    pub unknown_max_bytes: usize,
    pub state: State,
    pub terminator: Terminator,
    /// Content collected for `Command.unknown` (upstream keeps it in the
    /// capture writer). Private: it is not part of the public seam.
    unknown_content: Vec<u8>,
    /// Upstream keeps `capture` alive after `captureFailed()` sets the state
    /// invalid; retain the bytes so the 1:1 capture-limit tests can observe them.
    failed_capture: Vec<u8>,
}

impl Parser {
    /// Mirrors `Parser.init`: `Parser.zig:236` constructs the OSC parser with
    /// `.init(null)`, so the byte parser has no allocator by default. Tests
    /// that need allocating captures enable `alloc` explicitly (as upstream
    /// does with `p.osc_parser.alloc = std.testing.allocator`).
    pub fn init() -> Parser {
        Parser {
            alloc: false,
            max_allocating_bytes: MAX_ALLOCATING_BUF,
            unknown_max_bytes: 0,
            state: State::Start,
            terminator: Terminator::St,
            unknown_content: Vec::new(),
            failed_capture: Vec::new(),
        }
    }

    pub fn reset(&mut self) {
        self.state = State::Start;
        self.terminator = Terminator::St;
        self.unknown_content.clear();
        self.failed_capture.clear();
    }

    /// Mirrors upstream `Parser.next` (osc.zig:832-1069).
    pub fn next(&mut self, c: u8) {
        if matches!(self.state, State::Invalid | State::UnknownTruncated) { return; }

        if let State::Capturing(prefix, buf) = &mut self.state {
            let limit = capture_limit(prefix, self.alloc, self.max_allocating_bytes);
            if buf.len() >= limit {
                self.failed_capture = buf.clone();
                self.state = State::Invalid;
                return;
            }
            buf.push(c);
            return;
        }

        // Unknown states always have an active capture upstream.
        if matches!(self.state, State::Unknown) {
            let limit = self.unknown_limit();
            if self.unknown_content.len() >= limit {
                self.state = State::UnknownTruncated;
                return;
            }
            self.unknown_content.push(c);
            return;
        }

        let prefix = match &self.state {
            State::Start => String::new(),
            State::Prefix(s) => s.clone(),
            _ => return,
        };

        if prefix.is_empty() {
            if c.is_ascii_digit() {
                self.state = State::Prefix((c as char).to_string());
            } else {
                self.unknown_or_invalid(Some(c));
            }
            return;
        }

        if c == b';' {
            if needs_allocator(&prefix) && !self.alloc {
                self.state = State::Invalid;
                return;
            }
            self.state = State::Capturing(prefix, Vec::new());
            return;
        }

        let mut candidate = prefix.clone();
        candidate.push(c as char);
        if PREFIXES.contains(&candidate.as_str()) {
            self.state = State::Prefix(candidate);
        } else {
            self.unknown_or_invalid(Some(c));
        }
    }

    /// Mirrors upstream `Parser.nextSlice` (osc.zig:808-829). Byte-at-a-time
    /// semantics are identical; optimization is a W3 concern, not this card.
    pub fn next_slice(&mut self, input: &[u8]) {
        for &c in input {
            self.next(c);
        }
    }

    fn unknown_limit(&self) -> usize {
        if self.unknown_max_bytes > MAX_BUF && self.alloc {
            self.unknown_max_bytes.min(self.max_allocating_bytes)
        } else {
            self.unknown_max_bytes.min(MAX_BUF)
        }
    }

    /// Mirrors upstream `unknownOrInvalid` (osc.zig:748-778). The state name is
    /// exactly the digits consumed, so it doubles as the recovered prefix.
    fn unknown_or_invalid(&mut self, c: Option<u8>) {
        if self.unknown_max_bytes == 0 {
            self.state = State::Invalid;
            return;
        }
        let prefix = match &self.state {
            State::Start => "",
            State::Prefix(s) => s.as_str(),
            _ => return,
        };
        let mut content = prefix.as_bytes().to_vec();
        if let Some(byte) = c { content.push(byte); }
        let limit = self.unknown_limit();
        let truncated = content.len() > limit;
        content.truncate(limit);
        self.unknown_content = content;
        self.state = if truncated { State::UnknownTruncated } else { State::Unknown };
    }

    /// Mirrors upstream `capture.trailing()`: the retained bytes stay readable
    /// after a failed capture write (the state is invalid but `capture` is kept).
    fn capture_trailing(&self) -> &[u8] {
        match &self.state {
            State::Capturing(_, buf) => buf,
            _ => &self.failed_capture,
        }
    }

    /// Mirrors upstream `Parser.end` (osc.zig:1092-1188).
    pub fn unknown_truncated(&self) -> bool {
        matches!(self.state, State::UnknownTruncated)
    }

    pub fn end(&mut self, terminator_ch: Option<u8>) -> Option<Command> {
        if matches!(terminator_ch, Some(0x18 | 0x1a)) {
            return None;
        }

        // Upstream `Terminator.init`: BEL ends with BEL, everything else ST.
        self.terminator = match terminator_ch {
            Some(0x07) => Terminator::Bel,
            _ => Terminator::St,
        };

        if matches!(self.state, State::Unknown | State::UnknownTruncated) {
            let content = self.unknown_content.clone();
            let code = content.iter()
                .take_while(|&&b| b.is_ascii_digit())
                .fold(0u32, |n, &b| n.saturating_mul(10).saturating_add((b - b'0') as u32));
            return Some(Command::Unknown(Unknown {
                code: code.min(u16::MAX as u32) as u16,
                data: String::from_utf8_lossy(&content).into_owned(),
            }));
        }

        // Prefix-only states (including the bridge states 3/30/300/55/552/6/
        // 75/750/77) have no capture. Upstream's color.parse accepts a missing
        // capture as an empty body; every other payload parser returns null.
        let (prefix, body) = match &self.state {
            State::Capturing(p, buf) => (p.clone(), buf.clone()),
            State::Prefix(p) if needs_allocator(p) && self.alloc => (p.clone(), Vec::new()),
            _ => return None,
        };

        self.dispatch(&prefix, &body, terminator_ch)
    }

    fn dispatch(&mut self, prefix: &str, body: &[u8], terminator_ch: Option<u8>) -> Option<Command> {
        let limit = capture_limit(prefix, self.alloc, self.max_allocating_bytes);
        // Several upstream parsers write a NUL sentinel into the capture before
        // reading it; that write fails when the capture is exactly full.
        let nul_fits = body.len() < limit;

        match prefix {
            "0" | "2" => {
                if !nul_fits { self.failed_capture = body.to_vec(); self.state = State::Invalid; return None; }
                osc_change_window_title::parse(body).map(Command::ChangeWindowTitle)
            }
            "1" => {
                // OSC 1: change_window_icon.parse (upstream 1:1 body).
                if !nul_fits { self.failed_capture = body.to_vec(); self.state = State::Invalid; return None; }
                Some(Command::ChangeWindowIcon(String::from_utf8_lossy(body).into_owned()))
            }
            "4" | "5" | "10" | "11" | "12" | "13" | "14" | "15" | "16" | "17"
            | "18" | "19" | "104" | "105" | "110" | "111" | "112" | "113"
            | "114" | "115" | "116" | "117" | "118" | "119" => {
                // color.parse checks `parser.alloc` itself; with the byte
                // parser's init(null) these never dispatch (T-0300 parity).
                if !self.alloc { return None; }
                osc_color::parse(prefix, body, true).map(|(op, requests)| {
                    let requests = requests.iter().map(|r| match r {
                        osc_color::Request::Set { .. } => 1,
                        osc_color::Request::Query(_) => 2,
                        osc_color::Request::Reset(_) => 3,
                        osc_color::Request::ResetPalette => 4,
                        osc_color::Request::ResetSpecial => 5,
                    }).collect();
                    Command::ColorOperation(crate::osc::ColorOperation {
                        op: prefix.parse::<u8>().unwrap_or(0),
                        requests,
                    })
                })
            }
            "7" => {
                // report_pwd.parse (upstream 1:1 body).
                if !nul_fits { self.failed_capture = body.to_vec(); self.state = State::Invalid; return None; }
                Some(Command::ReportPwd { value: String::from_utf8_lossy(body).into_owned() })
            }
            "8" => {
                if !nul_fits { self.failed_capture = body.to_vec(); self.state = State::Invalid; return None; }
                osc_hyperlink::parse(body).map(|h| match h {
                    osc_hyperlink::Hyperlink::Start { id, uri } => {
                        Command::HyperlinkStart { id, uri }
                    }
                    osc_hyperlink::Hyperlink::End => Command::HyperlinkEnd,
                })
            }
            "9" => {
                if !nul_fits { self.failed_capture = body.to_vec(); self.state = State::Invalid; return None; }
                Some(map_osc9(osc9::parse(body)))
            }
            "21" => {
                if !self.alloc { return None; }
                osc_kitty_color::parse(body, terminator_ch).map(|osc| {
                    Command::KittyColorProtocol(crate::kitty::color::Osc {
                        kind: osc.list.len() as u16,
                        data: body.to_vec(),
                    })
                })
            }
            "22" => {
                // mouse_shape.parse (upstream 1:1 body).
                if !nul_fits { self.failed_capture = body.to_vec(); self.state = State::Invalid; return None; }
                Some(Command::MouseShape { value: String::from_utf8_lossy(body).into_owned() })
            }
            "52" => {
                if !nul_fits { self.failed_capture = body.to_vec(); self.state = State::Invalid; return None; }
                osc_clipboard_operation::parse(body, terminator_ch).map(|c| {
                    Command::ClipboardContents {
                        kind: c.kind,
                        data: c.data,
                        terminator: match c.terminator {
                            super::osc_test_support::Terminator::Bel => Terminator::Bel,
                            super::osc_test_support::Terminator::St => Terminator::St,
                        },
                    }
                })
            }
            "66" => {
                if !nul_fits { self.failed_capture = body.to_vec(); self.state = State::Invalid; return None; }
                osc_kitty_text_sizing::parse(body)
                    .map(|_| Command::KittyTextSizing(Vec::new()))
            }
            "72" => Some(Command::KittyDndProtocol(map_kitty_dnd(
                osc_kitty_dnd::parse(body, terminator_ch),
            ))),
            "99" => osc_kitty_desktop_notification::parse(body, terminator_ch).map(|osc| {
                Command::KittyDesktopNotification(vec![osc.metadata, osc.payload])
            }),
            "3008" => osc_hierarchical_context::parse(body).map(|cmd| {
                Command::HierarchicalContext(vec![cmd.id, cmd.metadata])
            }),
            "7501" => osc_program_status::parse(body, terminator_ch).map(map_program_status),
            "133" => osc_semantic_prompt::parse(body).map(map_semantic_prompt),
            "777" => {
                if !nul_fits { self.failed_capture = body.to_vec(); self.state = State::Invalid; return None; }
                parse_rxvt_notify(body).map(|(title, body)| {
                    Command::ShowDesktopNotification { title, body }
                })
            }
            "1337" => {
                if !nul_fits { self.failed_capture = body.to_vec(); self.state = State::Invalid; return None; }
                osc_iterm2::parse(body).map(|cmd| match cmd {
                    osc_iterm2::Command::ClipboardContents { kind, data } => {
                        Command::ClipboardContents { kind, data, terminator: self.terminator }
                    }
                    osc_iterm2::Command::ReportPwd { value } => {
                        Command::ReportPwd { value }
                    }
                    osc_iterm2::Command::Invalid => Command::Invalid,
                })
            }
            "5522" => osc_kitty_clipboard::parse(body, terminator_ch).map(|osc| {
                Command::KittyClipboardProtocol(crate::osc::KittyClipboardProtocol {
                    action: osc.metadata,
                    data: osc.payload.unwrap_or_default(),
                })
            }),
            _ => None,
        }
    }
}

/// OSC 777 `notify;Title;Body` (upstream `rxvt_extension.parse`).
fn parse_rxvt_notify(data: &[u8]) -> Option<(String, String)> {
    let k = data.iter().position(|&c| c == b';')?;
    if &data[..k] != b"notify" { return None; }
    let rest = &data[k + 1..];
    let t = rest.iter().position(|&c| c == b';')?;
    Some((
        String::from_utf8_lossy(&rest[..t]).into_owned(),
        String::from_utf8_lossy(&rest[t + 1..]).into_owned(),
    ))
}

fn map_semantic_prompt(cmd: osc_semantic_prompt::Command) -> Command {
    Command::SemanticPrompt(SemanticPrompt {
        kind: format!("{:?}", cmd.action),
        value: cmd.options_unvalidated,
    })
}

fn map_osc9(cmd: osc9::Command) -> Command {
    use osc9::Command as C;
    match cmd {
        C::ConemuSleep { duration_ms } => Command::ConemuSleep { duration_ms },
        C::ConemuXtermEmulation { keyboard, output } => {
            Command::ConemuXtermEmulation { keyboard, output }
        }
        C::ConemuComment(s) => Command::ConemuComment(s),
        C::SemanticPrompt(action) => Command::SemanticPrompt(SemanticPrompt {
            kind: format!("{:?}", action),
            value: String::new(),
        }),
        C::ShowDesktopNotification { title, body } => {
            Command::ShowDesktopNotification { title, body }
        }
        C::ConemuShowMessageBox(s) => Command::ConemuShowMessageBox(s),
        C::ConemuChangeTabTitle(v) => Command::ConemuChangeTabTitle(match v {
            osc9::ChangeTabTitle::Reset => None,
            osc9::ChangeTabTitle::Value(s) => Some(s),
        }),
        C::ConemuProgressReport { state, progress } => {
            let state = match state {
                osc9::ProgressState::Remove => 0,
                osc9::ProgressState::Set => 1,
                osc9::ProgressState::Error => 2,
                osc9::ProgressState::Indeterminate => 3,
                osc9::ProgressState::Pause => 4,
            };
            Command::ConemuProgressReport(ProgressReport {
                state,
                progress: progress.unwrap_or(0),
            })
        }
        C::ConemuWaitInput => Command::ConemuWaitInput,
        C::ConemuGuiMacro(s) => Command::ConemuGuimacro(s),
        C::ConemuRunProcess(s) => Command::ConemuRunProcess(s),
        C::ConemuOutputEnvironmentVariable(s) => Command::ConemuOutputEnvironmentVariable(s),
        C::ReportPwd { value } => Command::ReportPwd { value },
    }
}

fn map_kitty_dnd(osc: osc_kitty_dnd::Osc) -> crate::osc::KittyDndProtocol {
    crate::osc::KittyDndProtocol {
        action: osc.metadata,
        data: osc.payload.unwrap_or_default(),
    }
}

fn map_program_status(cmd: osc_program_status::Command) -> Command {
    use osc_program_status::Command as C;
    match cmd {
        C::Query(_) => Command::ProgramStatus(ProgramStatus {
            state: 0,
            message: "?".to_string(),
        }),
        C::Report(r) => {
            let state = match r.state {
                osc_program_status::State::Idle => 0,
                osc_program_status::State::Working => 1,
                osc_program_status::State::Done => 2,
                osc_program_status::State::Blocked => 3,
                osc_program_status::State::Error => 4,
                osc_program_status::State::Clear => 5,
            };
            Command::ProgramStatus(ProgramStatus { state, message: r.data })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn captured(p: &Parser) -> &[u8] {
        p.capture_trailing()
    }

    // upstream test: "Parser end with CAN or SUB cancels the command"
    #[test]
    fn parser_end_with_can_or_sub_cancels_the_command() {
        let mut p = Parser::init();
        p.next_slice(b"2;title");
        assert!(p.end(Some(0x18)).is_none()); // CAN

        p.reset();
        p.next_slice(b"52;c;Zm9v");
        assert!(p.end(Some(0x1a)).is_none()); // SUB

        p.reset();
        p.next_slice(b"2;title");
        let cmd = p.end(Some(0x07)).expect("title command");
        assert!(matches!(cmd, Command::ChangeWindowTitle(ref s) if s == "title"));
    }

    // upstream test: "Parser allocating captures have a hard limit"
    #[test]
    fn parser_allocating_captures_have_a_hard_limit() {
        let limit = MAX_BUF + 1;
        for prefix in [b"52;".as_slice(), b"66;", b"72;", b"99;", b"5522;"] {
            let mut p = Parser::init();
            p.alloc = true;
            p.max_allocating_bytes = limit;
            p.next_slice(prefix);
            for _ in 0..limit { p.next(b'a'); }
            assert_eq!(captured(&p).len(), limit);
            p.next(b'a');
            assert_eq!(p.state, State::Invalid);
            assert_eq!(captured(&p).len(), limit);
        }
    }

    // upstream test: "Parser nextSlice allocating captures have a hard limit"
    #[test]
    fn parser_next_slice_allocating_captures_have_a_hard_limit() {
        let limit = MAX_BUF + 1;
        let data = vec![b'a'; limit];
        let mut p = Parser::init();
        p.alloc = true;
        p.max_allocating_bytes = limit;
        p.next_slice(b"52;");
        p.next_slice(&data);
        assert!(!matches!(p.state, State::Invalid));
        assert_eq!(captured(&p).len(), limit);
        p.next_slice(b"a");
        assert_eq!(p.state, State::Invalid);
        assert_eq!(captured(&p).len(), limit);
        assert!(p.end(None).is_none());
    }

    // upstream test: "Parser nextSlice overflowing slice is truncated at the limit"
    #[test]
    fn parser_next_slice_overflowing_slice_is_truncated_at_the_limit() {
        let mut p = Parser::init();
        p.alloc = true;
        p.max_allocating_bytes = 4;
        p.next_slice(b"52;abcdef");
        assert_eq!(p.state, State::Invalid);
        assert!(p.end(None).is_none());
        assert_eq!(captured(&p), b"abcd");
    }

    // upstream test: "Parser nextSlice matches per-byte parsing"
    #[test]
    fn parser_next_slice_matches_per_byte_parsing() {
        let input = b"52;c;aGVsbG8=";
        for split in 0..=input.len() {
            let mut p = Parser::init();
            p.next_slice(&input[..split]);
            p.next_slice(&input[split..]);
            let cmd = p.end(None).expect("clipboard command");
            match cmd {
                Command::ClipboardContents { kind, data, .. } => {
                    assert_eq!(kind, b'c');
                    assert_eq!(data, "aGVsbG8=");
                }
                _ => panic!("expected clipboard contents"),
            }
        }
    }

    // upstream test: "Parser allocating capture limit includes parser-added bytes"
    #[test]
    fn parser_allocating_capture_limit_includes_parser_added_bytes() {
        let mut p = Parser::init();
        p.alloc = true;
        p.max_allocating_bytes = 4;
        p.next_slice(b"52;abcd");
        assert!(p.end(None).is_none());
        assert_eq!(p.state, State::Invalid);
        assert_eq!(captured(&p).len(), 4);
    }

    // upstream test (osc/parsers/change_window_icon.zig): "OSC 1: change_window_icon"
    #[test]
    fn osc_1_change_window_icon() {
        let mut p = Parser::init();
        for ch in b"1;ab" { p.next(*ch); }
        let cmd = p.end(None).expect("icon command");
        assert!(matches!(cmd, Command::ChangeWindowIcon(ref s) if s == "ab"));
    }

    // upstream test (osc/parsers/mouse_shape.zig): "OSC 22: pointer cursor"
    #[test]
    fn osc_22_pointer_cursor() {
        let mut p = Parser::init();
        for ch in b"22;pointer" { p.next(*ch); }
        let cmd = p.end(None).expect("mouse shape command");
        assert!(matches!(cmd, Command::MouseShape { ref value } if value == "pointer"));
    }

    // upstream test (osc/parsers/report_pwd.zig): "OSC 7: report pwd"
    #[test]
    fn osc_7_report_pwd() {
        let mut p = Parser::init();
        for ch in b"7;file:///tmp/example" { p.next(*ch); }
        let cmd = p.end(None).expect("pwd command");
        assert!(matches!(cmd, Command::ReportPwd { ref value } if value == "file:///tmp/example"));
    }

    // upstream test (osc/parsers/report_pwd.zig): "OSC 7: report pwd empty"
    #[test]
    fn osc_7_report_pwd_empty() {
        let mut p = Parser::init();
        for ch in b"7;" { p.next(*ch); }
        let cmd = p.end(None).expect("pwd command");
        assert!(matches!(cmd, Command::ReportPwd { ref value } if value.is_empty()));
    }

    // upstream test (osc/parsers/rxvt_extension.zig):
    // "OSC: OSC 777 show desktop notification with title"
    #[test]
    fn osc_777_show_desktop_notification_with_title() {
        let mut p = Parser::init();
        for ch in b"777;notify;Title;Body" { p.next(*ch); }
        let cmd = p.end(Some(0x1b)).expect("notification command");
        match cmd {
            Command::ShowDesktopNotification { title, body } => {
                assert_eq!(title, "Title");
                assert_eq!(body, "Body");
            }
            _ => panic!("expected desktop notification"),
        }
    }

    // T-0170 regression: the 33 T-0300 skips were exactly these decision gaps.
    #[test]
    fn t0170_missing_commands_now_dispatch() {
        for input in [b"133;A".as_slice(), b"133;B", b"133;C", b"133;D;0",
                      b"9;hello", b"777;notify;Title;Body"] {
            let mut p = Parser::init();
            p.next_slice(input);
            assert!(p.end(Some(0x07)).is_some(), "input {:?}", input);
        }
    }

    // T-0170 regression: no allocator means no color dispatch, matching the
    // pinned vt `Parser.init()` used by the differential oracle.
    #[test]
    fn t0170_colors_need_allocator() {
        for input in [b"4;1;rgb:ff/00/00".as_slice(), b"10;rgb:ff/ff/ff",
                      b"114;p", b"18"] {
            let mut p = Parser::init();
            p.next_slice(input);
            assert!(p.end(Some(0x07)).is_none(), "input {:?}", input);
        }
    }

    // T-0170 regression: a bare numeric prefix has no capture and must not
    // produce a command (upstream payload parsers all require `capture`).
    #[test]
    fn t0170_prefix_without_semicolon_is_not_dispatched() {
        for input in [b"0".as_slice(), b"8", b"4", b"5"] {
            let mut p = Parser::init();
            p.next_slice(input);
            assert!(p.end(Some(0x07)).is_none(), "input {:?}", input);
        }
    }
}
