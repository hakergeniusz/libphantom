// SPDX-License-Identifier: MIT
// Upstream: src/terminal/osc.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Local OSC prefix/capture state machine used by the byte parser.
//! Mirrors upstream `osc.Parser` prefix states and terminator handling; the
//! payload parsers that belong to T-0118 are represented here only to the
//! extent the byte-in/action-out seam needs them.

use crate::osc::{Command, Terminator};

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

/// All supported OSC numeric prefixes from upstream `Parser.State`.
const PREFIXES: &[&str] = &[
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9",
    "10", "11", "12", "13", "14", "15", "16", "17", "18", "19",
    "21", "22", "30", "300", "3008", "52", "55", "66", "72", "75",
    "750", "7501", "77", "99", "104", "105", "110", "111", "112", "113",
    "114", "115", "116", "117", "118", "119", "133", "552", "777", "1337", "5522",
];

pub struct Parser {
    pub alloc: bool,
    pub max_allocating_bytes: usize,
    pub unknown_max_bytes: usize,
    pub state: State,
    pub terminator: Terminator,
}

impl Parser {
    pub fn init() -> Parser {
        Parser {
            alloc: true,
            max_allocating_bytes: MAX_ALLOCATING_BUF,
            unknown_max_bytes: 0,
            state: State::Start,
            terminator: Terminator::St,
        }
    }

    pub fn reset(&mut self) {
        self.state = State::Start;
        self.terminator = Terminator::St;
    }

    pub fn next(&mut self, c: u8) {
        if matches!(self.state, State::Invalid | State::UnknownTruncated) { return; }
        if let State::Capturing(_, buf) = &mut self.state {
            let limit = self.max_allocating_bytes.min(MAX_BUF);
            if buf.len() >= limit { self.state = State::Invalid; return; }
            buf.push(c);
            return;
        }
        if matches!(self.state, State::Unknown) { return; }

        let prefix = match &self.state {
            State::Start => String::new(),
            State::Prefix(s) => s.clone(),
            _ => return,
        };
        if prefix.is_empty() {
            if c.is_ascii_digit() { self.state = State::Prefix((c as char).to_string()); }
            else { self.state = State::Invalid; }
            return;
        }
        if c == b';' {
            self.state = State::Capturing(prefix, Vec::new());
            return;
        }
        let mut candidate = prefix.clone();
        candidate.push(c as char);
        if PREFIXES.contains(&candidate.as_str()) {
            self.state = State::Prefix(candidate);
        } else {
            self.unknown_or_invalid(Some(c), &prefix);
        }
    }

    pub fn next_slice(&mut self, input: &[u8]) {
        for &c in input { self.next(c); }
    }

    fn unknown_or_invalid(&mut self, c: Option<u8>, prefix: &str) {
        if self.unknown_max_bytes == 0 {
            self.state = State::Invalid;
            return;
        }
        let mut content = prefix.as_bytes().to_vec();
        if let Some(b) = c { content.push(b); }
        let truncated = content.len() >= self.unknown_max_bytes;
        content.truncate(self.unknown_max_bytes);
        self.state = if truncated { State::UnknownTruncated } else { State::Unknown };
    }

    fn prefix_and_data(&self) -> Option<(String, Vec<u8>)> {
        match &self.state {
            State::Prefix(s) => Some((s.clone(), Vec::new())),
            State::Capturing(s, buf) => Some((s.clone(), buf.clone())),
            State::Unknown | State::UnknownTruncated => {
                let mut data = Vec::new();
                // Unknown content was stored in the state name in upstream; we
                // keep a simplified representation here.
                Some((String::new(), data))
            }
            _ => None,
        }
    }

    pub fn end(&mut self, terminator_ch: Option<u8>) -> Option<Command> {
        if let Some(ch) = terminator_ch {
            if ch == 0x18 || ch == 0x1A { return None; }
        }
        // Local equivalent of upstream `Terminator.init` (osc.zig:326-331);
        // the T-0118-owned skeleton method is still todo!().
        self.terminator = match terminator_ch {
            Some(0x07) => Terminator::Bel,
            _ => Terminator::St,
        };
        let (prefix, data) = self.prefix_and_data()?;
        let text = String::from_utf8_lossy(&data).into_owned();
        let cmd = match prefix.as_str() {
            "0" | "2" => Command::ChangeWindowTitle(text),
            "1" => Command::ChangeWindowIcon(text),
            "7" => Command::ReportPwd { value: text },
            "22" => Command::MouseShape { value: text },
            "4" | "5" | "10" | "11" | "12" | "13" | "14" | "15" | "16" | "17" | "18" | "19"
            | "104" | "105" | "110" | "111" | "112" | "113" | "114" | "115" | "116" | "117"
            | "118" | "119" => {
                let op = prefix.parse::<u8>().unwrap_or(0);
                let requests = color_requests(op, &data);
                Command::ColorOperation(crate::osc::ColorOperation { op, requests })
            }
            "52" => {
                let kind = data.first().copied().unwrap_or(b'c');
                let payload = if data.first() == Some(&b';') || data.len() > 1 { &data[1..] } else { &data[..] };
                Command::ClipboardContents {
                    kind,
                    data: String::from_utf8_lossy(payload).into_owned(),
                    terminator: self.terminator,
                }
            }
            "8" => {
                if text.is_empty() { Command::HyperlinkEnd }
                else {
                    let mut parts = text.splitn(2, ';');
                    let id = parts.next().unwrap_or("").to_string();
                    let uri = parts.next().unwrap_or("").to_string();
                    Command::HyperlinkStart { id: if id.is_empty() { None } else { Some(id) }, uri }
                }
            }
            _ => return None,
        };
        Some(cmd)
    }
}

/// Mirrors `osc/parsers/color.zig` request counts for the color operations the
/// parser seam needs (empty 104 -> reset_palette, empty 112 -> reset cursor).
fn color_requests(op: u8, data: &[u8]) -> Vec<u16> {
    let body = String::from_utf8_lossy(data);
    if body.is_empty() {
        return match op {
            104 | 105 => vec![1],
            112..=119 => vec![0],
            _ => vec![],
        };
    }
    body.split(';').filter_map(|s| s.parse::<u16>().ok()).collect()
}
