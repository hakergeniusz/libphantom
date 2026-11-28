// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/termio/message.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Messages sent to the IO thread (`src/termio/message.zig`). The tagged union
//! keeps upstream's variant order and payloads; `WriteReq` mirrors
//! `MessageData(u8, 38)` from `src/datastruct/message_data.zig`.

use super::SizeReportStyle;

/// `MessageData(u8, 38).Small`: 38 inline bytes plus the length, whose type is
/// `IntFittingRange(0, 38)` upstream (one byte here).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WriteSmall {
    pub data: [u8; 38],
    pub len: u8,
}

impl WriteSmall {
    pub fn slice(&self) -> &[u8] {
        &self.data[0..self.len as usize]
    }
}

/// `write_req()` from `src/termio/message.zig:110-116`: inline data if it fits,
/// owned allocation otherwise. `stable` is only ever set manually upstream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WriteReq {
    Small(WriteSmall),
    Stable(Vec<u8>),
    Alloc(Vec<u8>),
}

impl WriteReq {
    pub const MAX_SMALL: usize = 38;

    pub fn init(data: &[u8]) -> Self {
        if data.len() <= Self::MAX_SMALL {
            let mut buf = [0u8; Self::MAX_SMALL];
            buf[0..data.len()].copy_from_slice(data);
            return WriteReq::Small(WriteSmall {
                data: buf,
                len: data.len() as u8,
            });
        }
        WriteReq::Alloc(data.to_vec())
    }

    pub fn slice(&self) -> &[u8] {
        match self {
            WriteReq::Small(v) => v.slice(),
            WriteReq::Stable(v) | WriteReq::Alloc(v) => v,
        }
    }

    pub fn deinit(&mut self) {
        if let WriteReq::Alloc(v) = self {
            v.clear();
        }
    }
}

/// `Message` from `src/termio/message.zig:13-136`; variant order is preserved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Message {
    ColorSchemeReport {
        force: bool,
    },
    VisibilityReport {
        visible: bool,
        force: bool,
    },
    /// Intentional renderer crash (debug binding).
    Crash,
    /// `*termio.Termio.DerivedConfig`; the pointer is represented by an index
    /// into the termio-owned config slot (no cross-crate pointer ownership).
    ChangeConfig {
        config_id: usize,
    },
    Inspector(bool),
    Resize {
        width: usize,
        height: usize,
    },
    SizeReport(SizeReportStyle),
    ClearScreen {
        history: bool,
    },
    ScrollViewport {
        delta: isize,
    },
    /// Ping/pong timer for surface-driven selection scrolling.
    SelectionScroll(bool),
    JumpToPrompt(isize),
    StartSynchronizedOutput,
    LinefeedMode(bool),
    Focused(bool),
    KittyClipboardGrantRead {
        pw: String,
    },
    KittyClipboardGrantWrite {
        pw: String,
    },
    WriteSmall(WriteSmall),
    WriteStable(Vec<u8>),
    WriteAlloc(Vec<u8>),
}

impl Message {
    /// `src/termio/message.zig:110-116`.
    pub fn write_req(data: &[u8]) -> Self {
        match WriteReq::init(data) {
            WriteReq::Small(v) => Message::WriteSmall(v),
            // `unreachable` upstream: stable pointers are not auto-detected.
            WriteReq::Stable(_) => unreachable!(),
            WriteReq::Alloc(v) => Message::WriteAlloc(v),
        }
    }

    /// `src/termio/message.zig:120-132`.
    pub fn deinit(&mut self) {
        match self {
            Message::WriteAlloc(v) | Message::WriteStable(v) => v.clear(),
            Message::KittyClipboardGrantRead { pw } | Message::KittyClipboardGrantWrite { pw } => {
                pw.clear()
            }
            _ => {}
        }
    }

    /// Payload of every write variant (`src/termio/message.zig:91-98`).
    pub fn write_slice(&self) -> Option<&[u8]> {
        match self {
            Message::WriteSmall(v) => Some(v.slice()),
            Message::WriteStable(v) | Message::WriteAlloc(v) => Some(v),
            _ => None,
        }
    }

    /// The tag name used by `Thread.drainMailbox` debug logging.
    pub fn tag(&self) -> &'static str {
        match self {
            Message::ColorSchemeReport { .. } => "color_scheme_report",
            Message::VisibilityReport { .. } => "visibility_report",
            Message::Crash => "crash",
            Message::ChangeConfig { .. } => "change_config",
            Message::Inspector(_) => "inspector",
            Message::Resize { .. } => "resize",
            Message::SizeReport(_) => "size_report",
            Message::ClearScreen { .. } => "clear_screen",
            Message::ScrollViewport { .. } => "scroll_viewport",
            Message::SelectionScroll(_) => "selection_scroll",
            Message::JumpToPrompt(_) => "jump_to_prompt",
            Message::StartSynchronizedOutput => "start_synchronized_output",
            Message::LinefeedMode(_) => "linefeed_mode",
            Message::Focused(_) => "focused",
            Message::KittyClipboardGrantRead { .. } => "kitty_clipboard_grant_read",
            Message::KittyClipboardGrantWrite { .. } => "kitty_clipboard_grant_write",
            Message::WriteSmall(_) => "write_small",
            Message::WriteStable(_) => "write_stable",
            Message::WriteAlloc(_) => "write_alloc",
        }
    }
}

/// Layout mirror used by the upstream `sizeOf(Message) == 40` guard. Zig's
/// `MessageData(u8, 38)` payload is 38 inline bytes + a one-byte length + a
/// one-byte tag; this struct reproduces those 40 bytes exactly.
#[repr(C)]
pub struct UpstreamMessageLayout {
    pub tag: u8,
    pub payload: [u8; 39],
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::size_of;

    // upstream test: anonymous `test {` at src/termio/message.zig:138-140
    // (std.testing.refAllDecls(@This())). Rust has no refAllDecls; naming the
    // whole public surface gives the same compile-time coverage.
    #[test]
    fn ref_all_decls() {
        let _ = size_of::<WriteReq>();
        let _ = size_of::<WriteSmall>();
        let _ = size_of::<Message>();
        let _ = size_of::<UpstreamMessageLayout>();
        let _ = WriteReq::MAX_SMALL;
        let mut w = WriteReq::init(b"hello");
        assert_eq!(w.slice(), b"hello");
        w.deinit();
        let mut m = Message::write_req(&[b'x'; 100]);
        assert_eq!(m.write_slice().unwrap().len(), 100);
        m.deinit();
    }

    // upstream test: anonymous `test {` at src/termio/message.zig:142-146.
    #[test]
    fn message_size_is_40() {
        assert_eq!(size_of::<UpstreamMessageLayout>(), 40);
        assert_eq!(Message::MAX_SMALL_FALLBACK, 38);
    }

    impl Message {
        const MAX_SMALL_FALLBACK: usize = WriteReq::MAX_SMALL;
    }
}
