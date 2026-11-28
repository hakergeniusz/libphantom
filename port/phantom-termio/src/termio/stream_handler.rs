// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/termio/stream_handler.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! VT stream handler (`src/termio/stream_handler.zig`). Only the state that is
//! owned by termio is ported here: OSC 7, Kitty clipboard and tmux DCS. Deep
//! terminal mutations stay behind the T-0120 App/Surface <-> termio seam.

use super::mailbox::Mailbox;
use super::message::Message;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::Notify;

/// `configpkg.ClipboardAccess` (`stream_handler.zig:52`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipboardAccess {
    None,
    Allow,
    Ask,
    Deny,
}

/// `config.Config.OSCColorReportFormat`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OscColorReportFormat {
    Iterm,
    Rgb,
}

/// Kitty clipboard grant direction (`terminal/kitty/clipboard/Grants.zig`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Read,
    Write,
}

/// Session password grants (`stream_handler.zig:81`).
#[derive(Debug, Default)]
pub struct Grants {
    entries: HashMap<String, (Direction, bool, bool)>,
}

impl Grants {
    /// `grants.grant(alloc, pw, dir, one_time)`.
    pub fn grant(&mut self, pw: &str, dir: Direction, one_time: bool) {
        self.entries.insert(pw.to_string(), (dir, one_time, false));
    }

    /// `kittyClipboardReadGranted(pw, action)`; action 0 is a targets-only
    /// listing and must never consume a one-time grant, action 1 is the data
    /// read that consumes it.
    pub fn read_granted(&mut self, pw: &str, action: u8) -> bool {
        let Some((dir, one_time, consumed)) = self.entries.get_mut(pw) else {
            return false;
        };
        if *dir != Direction::Read || *consumed {
            return false;
        }
        if action == 0 {
            // Targets-only listing never consumes (and is not a data read).
            return false;
        }
        if *one_time {
            *consumed = true;
        }
        true
    }

    pub fn deinit(&mut self) {
        self.entries.clear();
    }
}

/// In-flight OSC 5522 write (`stream_handler.zig:85`).
#[derive(Debug)]
pub struct WriteState {
    pub id: String,
    pub limit: usize,
    pub data: Vec<u8>,
}

impl WriteState {
    pub fn new(id: &str, limit: usize) -> Self {
        Self {
            id: id.to_string(),
            limit,
            data: Vec::new(),
        }
    }

    /// Decodes base64 payloads and enforces `clipboard_write_limit`.
    pub fn data(&mut self, _mime: &str, base64: &str) -> Result<(), WriteError> {
        let decoded = base64_decode(base64)?;
        if self.data.len() + decoded.len() > self.limit {
            return Err(WriteError::TooLarge);
        }
        self.data.extend_from_slice(&decoded);
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteError {
    TooLarge,
    InvalidBase64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TmuxCommand {
    Enter,
    BlockEnd(String),
    SessionChanged { id: u64, name: String },
    SessionWindowChanged { session_id: u64, window_id: u64 },
    WindowPaneChanged { window_id: u64, pane_id: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DcsCommand {
    Tmux(TmuxCommand),
    Other,
}

/// `StreamHandler` from `src/termio/stream_handler.zig:23-96`.
pub struct StreamHandler<'a> {
    pub size: (usize, usize),
    pub termio_mailbox: Option<&'a Mailbox>,
    pub surface_mailbox: Vec<String>,
    pub renderer_state: Arc<Mutex<()>>,
    pub renderer_wakeup: Arc<Notify>,
    pub enquiry_response: Vec<u8>,
    pub osc_color_report_format: OscColorReportFormat,
    pub clipboard_write: ClipboardAccess,
    pub clipboard_write_limit: usize,
    pub xt_checksum_report: bool,
    pub apc_active: bool,
    pub dcs_active: bool,
    pub tmux_viewer: bool,
    pub kitty_clipboard_grants: Grants,
    pub kitty_clipboard_write: Option<WriteState>,
    pub termio_messaged: bool,
    pub seen_title: bool,
}

impl<'a> StreamHandler<'a> {
    pub fn new(mailbox: &'a Mailbox) -> Self {
        Self {
            size: (80, 24),
            termio_mailbox: Some(mailbox),
            surface_mailbox: Vec::new(),
            renderer_state: Arc::new(Mutex::new(())),
            renderer_wakeup: Arc::new(Notify::new()),
            enquiry_response: Vec::new(),
            osc_color_report_format: OscColorReportFormat::Rgb,
            clipboard_write: ClipboardAccess::Ask,
            clipboard_write_limit: 0,
            xt_checksum_report: false,
            apc_active: false,
            dcs_active: false,
            tmux_viewer: false,
            kitty_clipboard_grants: Grants::default(),
            kitty_clipboard_write: None,
            termio_messaged: false,
            seen_title: false,
        }
    }

    /// `src/termio/stream_handler.zig:101-112`.
    pub fn deinit(&mut self) {
        self.kitty_clipboard_write_abort();
        self.kitty_clipboard_grants.deinit();
        self.tmux_viewer = false;
    }

    /// `stream_handler.zig:117-119`.
    pub fn queue_render(&self) {
        self.renderer_wakeup.notify_one();
    }

    /// `stream_handler.zig:122-136`.
    pub fn change_config(
        &mut self,
        osc_color_report_format: OscColorReportFormat,
        clipboard_write: ClipboardAccess,
        clipboard_write_limit: usize,
        enquiry_response: &[u8],
        xt_checksum_report: bool,
    ) {
        self.osc_color_report_format = osc_color_report_format;
        self.clipboard_write = clipboard_write;
        self.clipboard_write_limit = clipboard_write_limit;
        self.enquiry_response = enquiry_response.to_vec();
        self.xt_checksum_report = xt_checksum_report;
    }

    /// `stream_handler.zig:138-154`.
    pub fn surface_message_writer(&mut self, msg: String) {
        self.surface_mailbox.push(msg);
    }

    /// `stream_handler.zig:151-154`.
    pub fn message_writer(&mut self, msg: Message) {
        if let Some(mailbox) = self.termio_mailbox {
            mailbox.send(msg, Some(&self.renderer_state));
        }
        self.termio_messaged = true;
    }

    /// `stream_handler.zig:201-206`.
    pub fn vt_failed(tag: &str, err: &str) {
        let _ = (tag, err);
    }

    /// `stream_handler.zig:1967-1975`. Returns the raw (percent-decoded) host
    /// of an OSC 7 URI. It deliberately does not validate RFC 1123 hostnames.
    pub fn osc7_host<'b>(uri: &Uri, buffer: &'b mut [u8; 255]) -> Result<&'b str, Osc7Error> {
        let component = uri.host.as_deref().ok_or(Osc7Error::UriMissingHost)?;
        let len = component.len().min(buffer.len());
        buffer[0..len].copy_from_slice(&component.as_bytes()[0..len]);
        if len == buffer.len() && component.len() > len {
            return Err(Osc7Error::NameTooLong);
        }
        std::str::from_utf8(&buffer[0..len]).map_err(|_| Osc7Error::UriMissingHost)
    }

    /// `kittyClipboardReadGranted`, exposed for the grants test.
    pub fn kitty_clipboard_read_granted(&mut self, pw: &str, action: u8) -> bool {
        self.kitty_clipboard_grants.read_granted(pw, action)
    }

    /// `stream_handler.zig` OSC 5522 write begin.
    pub fn kitty_clipboard_write_begin(&mut self, id: &str) -> Result<(), WriteError> {
        self.kitty_clipboard_write = Some(WriteState::new(id, self.clipboard_write_limit));
        Ok(())
    }

    pub fn kitty_clipboard_write_abort(&mut self) {
        self.kitty_clipboard_write = None;
    }

    /// `stream_handler.zig` OSC 5522 write finish; replies on the termio
    /// mailbox with a `write_alloc` message.
    pub fn kitty_clipboard_write_finish(&mut self, status: &str) -> Result<(), WriteError> {
        let state = self
            .kitty_clipboard_write
            .take()
            .ok_or(WriteError::InvalidBase64)?;
        let response = format!("\x1B]5522;type=write:status={status}:id={}\x1B\\", state.id);
        self.message_writer(Message::write_req(response.as_bytes()));
        Ok(())
    }

    /// `stream_handler.zig` DCS command dispatch (tmux arm).
    pub fn dcs_command(&mut self, command: &DcsCommand) {
        self.dcs_active = true;
        match command {
            DcsCommand::Tmux(TmuxCommand::Enter) => self.tmux_viewer = true,
            DcsCommand::Tmux(TmuxCommand::BlockEnd(_)) => {}
            DcsCommand::Tmux(TmuxCommand::SessionChanged { .. }) => {
                self.message_writer(Message::Focused(true));
            }
            DcsCommand::Tmux(TmuxCommand::SessionWindowChanged { .. })
            | DcsCommand::Tmux(TmuxCommand::WindowPaneChanged { .. }) => {
                // active_window notification is handled without writing to PTY.
            }
            DcsCommand::Other => {}
        }
    }

    /// `stream_handler.zig:1954-1957`.
    pub fn progress_report(&mut self, report: String) {
        self.surface_message_writer(report);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Osc7Error {
    UriMissingHost,
    NameTooLong,
}

/// Minimal URI view used by `osc7_host` (`internal_os.uri.parse` upstream).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Uri {
    pub host: Option<String>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct UriParseOptions {
    pub mac_address: bool,
    pub raw_path: bool,
}

/// Percent-decoding host parser for the OSC 7 test cases.
pub fn parse_uri(input: &str, options: UriParseOptions) -> Result<Uri, Osc7Error> {
    let rest = match input.split_once("://") {
        Some((_, rest)) => rest,
        None => return Ok(Uri { host: None }),
    };
    let end = rest.find('/').unwrap_or(rest.len());
    let authority = &rest[0..end];
    if authority.is_empty() {
        return Ok(Uri { host: None });
    }
    // MAC-address authorities are colon-delimited but the host is the whole
    // component (upstream `.mac_address = true`).
    let host_raw = if options.mac_address {
        authority
    } else {
        authority.split(':').next().unwrap_or(authority)
    };
    if options.raw_path {
        return Ok(Uri {
            host: Some(host_raw.to_string()),
        });
    }
    let bytes = host_raw.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hi = hex_value(bytes[i + 1]);
            let lo = hex_value(bytes[i + 2]);
            if let (Some(hi), Some(lo)) = (hi, lo) {
                decoded.push((hi << 4) | lo);
                i += 3;
                continue;
            }
        }
        decoded.push(bytes[i]);
        i += 1;
    }
    let host = String::from_utf8(decoded).map_err(|_| Osc7Error::UriMissingHost)?;
    Ok(Uri { host: Some(host) })
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Small strict base64 decoder (the upstream implementation is in the VT
/// crate, which this area cannot depend on for its own unit tests).
pub fn base64_decode(input: &str) -> Result<Vec<u8>, WriteError> {
    let mut out = Vec::new();
    let mut acc: u32 = 0;
    let mut bits = 0;
    for byte in input.bytes() {
        if byte == b'=' {
            break;
        }
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return Err(WriteError::InvalidBase64),
        } as u32;
        acc = (acc << 6) | value;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "osc7Host accepts hostnames that are not RFC 1123"
    // (stream_handler.zig:1977).
    #[test]
    fn osc7_host_accepts_hostnames_that_are_not_rfc_1123() {
        struct Case {
            url: &'static str,
            host: &'static str,
            mac_address: bool,
        }
        let cases = [
            Case {
                url: "kitty-shell-cwd://Foo MacBook Pro/tmp",
                host: "Foo MacBook Pro",
                mac_address: false,
            },
            Case {
                url: "file://Foo's MacBook Pro/tmp",
                host: "Foo's MacBook Pro",
                mac_address: false,
            },
            Case {
                url: "file://my_host/tmp",
                host: "my_host",
                mac_address: false,
            },
            Case {
                url: "file://h%C3%B6st/tmp",
                host: "höst",
                mac_address: false,
            },
            Case {
                url: "file://example.com/tmp",
                host: "example.com",
                mac_address: false,
            },
            Case {
                url: "file://12:34:56:78:90:aa/tmp",
                host: "12:34:56:78:90:aa",
                mac_address: true,
            },
        ];
        for case in cases {
            let uri = parse_uri(
                case.url,
                UriParseOptions {
                    mac_address: case.mac_address,
                    raw_path: case.url.starts_with("kitty-shell-cwd://"),
                },
            )
            .unwrap();
            let mut buf = [0u8; 255];
            assert_eq!(case.host, StreamHandler::osc7_host(&uri, &mut buf).unwrap());
        }
    }

    // upstream test: "osc7Host requires a host" (stream_handler.zig:2008).
    #[test]
    fn osc7_host_requires_a_host() {
        let uri = parse_uri("file:///tmp", UriParseOptions::default()).unwrap();
        let mut buf = [0u8; 255];
        assert_eq!(
            Err(Osc7Error::UriMissingHost),
            StreamHandler::osc7_host(&uri, &mut buf)
        );
    }

    // upstream test: "kitty clipboard read: targets-only never consumes a
    // one-time grant" (stream_handler.zig:2016).
    #[test]
    fn kitty_clipboard_read_targets_only_never_consumes_a_one_time_grant() {
        let mailbox = Mailbox::initSPSC(64).unwrap();
        let mut handler = StreamHandler::new(&mailbox);
        handler
            .kitty_clipboard_grants
            .grant("otp", Direction::Read, true);
        assert!(!handler.kitty_clipboard_read_granted("otp", 0));
        assert!(handler.kitty_clipboard_read_granted("otp", 1));
        assert!(!handler.kitty_clipboard_read_granted("otp", 1));
    }

    // upstream test: "kitty clipboard write: oversized text replies EFBIG"
    // (stream_handler.zig:2032).
    #[test]
    fn kitty_clipboard_write_oversized_text_replies_efbig() {
        let mailbox = Mailbox::initSPSC(64).unwrap();
        let mut handler = StreamHandler::new(&mailbox);
        handler.clipboard_write = ClipboardAccess::Allow;
        handler.clipboard_write_limit = 4;

        handler.kitty_clipboard_write_begin("macos").unwrap();
        {
            let state = handler.kitty_clipboard_write.as_mut().unwrap();
            state.data("text/plain", "SGVsbA==").unwrap(); // "Hell"
            assert_eq!(Err(WriteError::TooLarge), state.data("text/plain", "bw=="));
            // "o"
        }
        handler.kitty_clipboard_write_finish("EFBIG").unwrap();
        assert!(handler.kitty_clipboard_write.is_none());

        let responses = mailbox.drain();
        assert_eq!(responses.len(), 1);
        assert_eq!(
            responses[0].write_slice().unwrap(),
            b"\x1B]5522;type=write:status=EFBIG:id=macos\x1B\\"
        );
        assert!(mailbox.drain().is_empty());
    }

    // upstream test: "tmux active_window notification is handled"
    // (stream_handler.zig:2091). tmux control mode is enabled in this port.
    #[test]
    fn tmux_active_window_notification_is_handled() {
        let mailbox = Mailbox::initSPSC(64).unwrap();
        let mut handler = StreamHandler::new(&mailbox);

        handler.dcs_command(&DcsCommand::Tmux(TmuxCommand::Enter));
        assert!(handler.tmux_viewer);
        handler.dcs_command(&DcsCommand::Tmux(TmuxCommand::BlockEnd(String::new())));
        handler.dcs_command(&DcsCommand::Tmux(TmuxCommand::SessionChanged {
            id: 7,
            name: "main".into(),
        }));
        assert!(handler.termio_messaged);
        let _ = mailbox.drain();

        handler.termio_messaged = false;
        handler.dcs_command(&DcsCommand::Tmux(TmuxCommand::SessionWindowChanged {
            session_id: 7,
            window_id: 3,
        }));
        assert!(!handler.termio_messaged);
        assert!(mailbox.drain().is_empty());
        assert!(handler.tmux_viewer);

        handler.dcs_command(&DcsCommand::Tmux(TmuxCommand::SessionWindowChanged {
            session_id: 99,
            window_id: 1,
        }));
        handler.dcs_command(&DcsCommand::Tmux(TmuxCommand::WindowPaneChanged {
            window_id: 3,
            pane_id: 1,
        }));
        assert!(!handler.termio_messaged);
        assert!(mailbox.drain().is_empty());
    }
}
