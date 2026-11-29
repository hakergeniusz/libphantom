// SPDX-License-Identifier: MIT
// Upstream: src/terminal/stream.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Byte-in/action-out stream processor (scalar path, D8).

use super::{Action, ApcEnd, Boundary, BoundarySet, ClipboardContents, Csi, CursorMovement,
            CursorPos, Handler, KittyClipboardRequest, Margin, Parser, ParserAction, Print,
            SetAttributes, SizeReportStyle, Stop, Pending};
use super::parser::ParserState;
use super::utf8_decoder::UTF8Decoder;

pub struct Stream<H> {
    pub parser: Parser,
    pub handler: H,
    pub utf8decoder: UTF8Decoder,
    pub continuation: Option<super::Tracker>,
}

impl<H: Handler> Stream<H> {
    pub fn init(handler: H) -> Self {
        Stream { parser: Parser::init(), handler, utf8decoder: UTF8Decoder::default(), continuation: None }
    }
    pub fn deinit(&mut self) { self.parser.deinit(); }

    pub fn ground(&self) -> bool {
        self.parser.state == ParserState::Ground && self.utf8decoder.state == 0
    }

    /// Process one byte from the PTY.
    pub fn next(&mut self, c: u8) -> Result<(), H::Error> {
        self.next_untracked(c)?;
        let at_ground = self.ground();
        let pending_vt = self.parser.state != ParserState::Ground;
        if let Some(tracker) = &mut self.continuation {
            if at_ground { tracker.reset(); }
            else if pending_vt { tracker.append(Pending::Vt, &[c]); }
            else { tracker.append(Pending::Utf8, &[c]); }
        }
        Ok(())
    }

    fn next_untracked(&mut self, c: u8) -> Result<(), H::Error> {
        if self.parser.state == ParserState::Ground {
            let (cp, consumed) = self.utf8decoder.next(c);
            if let Some(cp) = cp { self.handle_codepoint(cp)?; }
            if !consumed {
                let (cp2, _) = self.utf8decoder.next(c);
                if let Some(cp) = cp2 { self.handle_codepoint(cp)?; }
            }
        } else {
            let end_byte = c;
            let actions = self.parser.next(c);
            for action in actions.into_iter().flatten() {
                self.handle_parser_action(action, end_byte)?;
            }
        }
        Ok(())
    }

    pub fn write(&mut self, bytes: &[u8]) -> Result<usize, H::Error> { self.write_slice(bytes) }

    pub fn write_slice(&mut self, bytes: &[u8]) -> Result<usize, H::Error> {
        for &c in bytes { self.next(c)?; }
        Ok(bytes.len())
    }

    /// Process bytes until the first requested boundary is reached.
    pub fn next_slice_until(&mut self, bytes: &[u8], boundaries: &BoundarySet) -> Result<Option<Stop>, H::Error> {
        if boundaries.reached(Boundary::Ground) && self.ground() {
            return Ok(Some(Stop { consumed: 0, reached: BoundarySet::one(Boundary::Ground),
                introducer: super::Introducer::Esc, end_reason: super::EndReason::StEsc }));
        }
        for (i, &c) in bytes.iter().enumerate() {
            let prev = self.parser.state;
            self.next_untracked(c)?;
            let mut reached = BoundarySet::empty();
            if boundaries.reached(Boundary::Ground) && self.ground() { reached.insert(Boundary::Ground); }
            if boundaries.reached(Boundary::ApcStart) && prev != ParserState::SosPmApcString
                && self.parser.state == ParserState::SosPmApcString { reached.insert(Boundary::ApcStart); }
            if boundaries.reached(Boundary::ApcEnd) && prev == ParserState::SosPmApcString
                && self.parser.state != ParserState::SosPmApcString { reached.insert(Boundary::ApcEnd); }
            if boundaries.reached(Boundary::OscStart) && prev != ParserState::OscString
                && self.parser.state == ParserState::OscString { reached.insert(Boundary::OscStart); }
            if boundaries.reached(Boundary::OscEnd) && prev == ParserState::OscString
                && self.parser.state != ParserState::OscString { reached.insert(Boundary::OscEnd); }
            if boundaries.reached(Boundary::DcsStart) && prev != ParserState::DcsPassthrough
                && self.parser.state == ParserState::DcsPassthrough { reached.insert(Boundary::DcsStart); }
            if boundaries.reached(Boundary::DcsEnd) && prev == ParserState::DcsPassthrough
                && self.parser.state != ParserState::DcsPassthrough { reached.insert(Boundary::DcsEnd); }
            if !reached.is_empty() {
                return Ok(Some(Stop { consumed: i + 1, reached,
                    introducer: if c >= 0x80 { super::Introducer::C1 } else { super::Introducer::Esc },
                    end_reason: if c == 0x07 { super::EndReason::Bel } else { super::EndReason::StEsc } }));
            }
        }
        Ok(None)
    }

    fn handle_codepoint(&mut self, cp: u32) -> Result<(), H::Error> {
        if (cp & !0x9F) == 0 {
            if cp == 0x1B {
                self.parser.state = ParserState::Escape;
                self.parser.clear();
                return Ok(());
            }
            if cp > 0x1F { return Ok(()); }
            return self.execute(cp as u8);
        }
        self.handler.vt(Action::Print(Print { codepoint: cp, width: 1 }))
    }

    fn handle_parser_action(&mut self, action: ParserAction, end_byte: u8) -> Result<(), H::Error> {
        match action {
            ParserAction::Print(cp) => self.handle_codepoint(cp),
            ParserAction::Execute(c) => self.execute(c),
            ParserAction::CsiDispatch(csi) => self.csi_dispatch(&csi),
            ParserAction::EscDispatch(esc) => self.esc_dispatch(&esc),
            ParserAction::OscDispatch(cmd) => self.osc_dispatch(cmd),
            ParserAction::DcsHook(dcs) => self.handler.vt(Action::DcsHook(dcs)),
            ParserAction::DcsPut(b) => self.handler.vt(Action::DcsPut(b)),
            ParserAction::DcsUnhook => self.handler.vt(Action::DcsUnhook),
            ParserAction::ApcStart => self.handler.vt(Action::ApcStart),
            ParserAction::ApcPut(b) => self.handler.vt(Action::ApcPut(b)),
            ParserAction::ApcEnd => self.handler.vt(Action::ApcEnd(ApcEnd {
                terminated: end_byte == 0x1B || end_byte == 0x9C,
            })),
        }
    }

    fn execute(&mut self, c: u8) -> Result<(), H::Error> {
        if c > 0x7F {
            return self.esc_dispatch(&super::Esc { intermediates: Vec::new(), final_byte: c - 0x40 });
        }
        match c {
            0x00..=0x02 => Ok(()),
            0x05 => self.handler.vt(Action::Enquiry),
            0x07 => self.handler.vt(Action::Bell),
            0x08 => self.handler.vt(Action::Backspace),
            0x09 => self.handler.vt(Action::HorizontalTab(1)),
            0x0A | 0x0B | 0x0C => self.handler.vt(Action::Linefeed),
            0x0D => self.handler.vt(Action::CarriageReturn),
            0x0E => self.handler.vt(Action::InvokeCharset(super::ConfigureCharset {
                slot: super::CharsetActiveSlot::GL, set: super::CharsetSlot::G1,
                 charset: super::Charset::Utf8 })),
            0x0F => self.handler.vt(Action::InvokeCharset(super::ConfigureCharset {
                slot: super::CharsetActiveSlot::GL, set: super::CharsetSlot::G0,
                 charset: super::Charset::Utf8 })),
            _ => Ok(()),
        }
    }

    fn esc_dispatch(&mut self, esc: &super::Esc) -> Result<(), H::Error> {
        // T-0180: ESC ( A/B/0 selects a charset slot. Upstream
        // stream.zig:3116-3144 / 3173-3183.
        if esc.intermediates.len() == 1 {
            let slot = match esc.intermediates[0] {
                b'(' => super::CharsetSlot::G0,
                b')' => super::CharsetSlot::G1,
                b'*' => super::CharsetSlot::G2,
                b'+' => super::CharsetSlot::G3,
                b'#' => {
                    // DECALN - Fill Screen with E is ESC # 8, NEVER ESC \\.
                    // Upstream stream.zig:3206-3212 (T-0192 parity fix).
                    if esc.final_byte == b'8' { return self.handler.vt(Action::Decaln); }
                    return Ok(());
                }
                _ => return Ok(()),
            };
            let charset = match esc.final_byte {
                b'B' => super::Charset::Ascii,
                b'A' => super::Charset::British,
                b'0' => super::Charset::DecSpecial,
                _ => return Ok(()),
            };
            return self.handler.vt(Action::ConfigureCharset(super::ConfigureCharset {
                slot: super::CharsetActiveSlot::GL,
                set: slot,
                charset,
            }));
        }
        if !esc.intermediates.is_empty() { return Ok(()); }
        let a = match esc.final_byte {
            b'6' => Action::BackIndex,   // DECBI, upstream stream.zig:3227
            b'9' => Action::ForwardIndex, // DECFI, upstream stream.zig:3238
            b'c' => Action::FullReset,
            b'D' => Action::Index,
            b'E' => Action::NextLine,
            b'M' => Action::ReverseIndex,
            b'7' => Action::SaveCursor,
            b'8' => Action::RestoreCursor,
            // DECID is primary device attributes (upstream stream.zig:3330).
            b'Z' => Action::DeviceAttributes(crate::terminal::DeviceAttributeReq::Primary),
            // ESC \ is the String Terminator ST: a no-op upstream (3432-3436).
            // Dispatching DECALN here was a parity bug (T-0192).
            b'H' => Action::TabSet,           // HTS, upstream 3260
            b'V' => Action::ProtectedModeIso, // SPA, upstream 3317
            b'W' => Action::ProtectedModeOff, // EPA, upstream 3324
            b'=' => Action::SetMode(super::Mode::keypad_keys),   // upstream 3405
            b'>' => Action::ResetMode(super::Mode::keypad_keys), // upstream 3414
            _ => return Ok(()),
        };
        self.handler.vt(a)
    }

    fn csi_dispatch(&mut self, csi: &Csi) -> Result<(), H::Error> {
        let p = &csi.params;
        let one = |idx: usize, default: usize| -> usize {
            // T-0166: a parameter is present only when its index exists. The old
            // `n <= idx + 1` guard indexed p[idx] for len == idx + 1, panicking
            // on inputs such as ESC [ 3 r. Mirrors upstream's AFL regression
            // guard (stream_terminal.zig:5717-5729).
            match p.len() { n if n > idx => p[idx] as usize, _ => default }
        };
        let movement = |idx: usize| CursorMovement { n: one(idx, 1) };
        // T-0180: secondary/tertiary DA and XTVERSION use CSI intermediates.
        if csi.final_byte == b'c' && !csi.intermediates.is_empty() {
            return self.handler.vt(Action::DeviceAttributes(match csi.intermediates.first() {
                Some(b'>') => crate::terminal::DeviceAttributeReq::Secondary,
                Some(b'=') => crate::terminal::DeviceAttributeReq::Tertiary,
                _ => crate::terminal::DeviceAttributeReq::Primary,
            }));
        }
        if csi.final_byte == b'q' && csi.intermediates.first() == Some(&b'>') {
            return self.handler.vt(Action::Xtversion);
        }
        // T-0324/T-0325/T-0326: intermediate-bearing finals from upstream
        // stream.zig 2440-2489 ('p'), 2748-2812 ('u') and 2843-2881 ('y').
        match csi.final_byte {
            b'p' => {
                let ints = &csi.intermediates;
                if ints.len() == 1 && ints[0] == b'!' {
                    if p.is_empty() { return self.handler.vt(Action::SoftReset); }
                    return Ok(());
                }
                let ansi = match ints.as_slice() {
                    [b'$'] => true,
                    [b'?', b'$'] => false,
                    _ => return Ok(()),
                };
                if p.len() != 1 { return Ok(()); }
                let raw = p[0];
                let action = match super::mode_from_int(raw, ansi) {
                    Some(m) => Action::RequestMode(m),
                    None => Action::RequestModeUnknown(super::RawMode { params: vec![raw], ansi }),
                };
                return self.handler.vt(action);
            }
            b'u' if !csi.intermediates.is_empty() => {
                let action = match csi.intermediates.first() {
                    Some(b'?') => Action::KittyKeyboardQuery,
                    Some(b'>') => {
                        let flags = p.first().copied().unwrap_or(0);
                        if flags > 0x1F { return Ok(()); }
                        Action::KittyKeyboardPush(super::KittyKeyboardFlags { flags: flags as u16 })
                    }
                    Some(b'<') => Action::KittyKeyboardPop(p.first().copied().unwrap_or(1)),
                    Some(b'=') => {
                        let flags = p.first().copied().unwrap_or(0);
                        let number = p.get(1).copied().unwrap_or(1);
                        if flags > 0x1F { return Ok(()); }
                        let f = super::KittyKeyboardFlags { flags: flags as u16 };
                        match number {
                            1 => Action::KittyKeyboardSet(f),
                            2 => Action::KittyKeyboardSetOr(f),
                            3 => Action::KittyKeyboardSetNot(f),
                            _ => return Ok(()),
                        }
                    }
                    _ => return Ok(()),
                };
                return self.handler.vt(action);
            }
            b'y' => {
                match csi.intermediates.as_slice() {
                    [b'*'] => {
                        if p.len() > 6 { return Ok(()); }
                        let mut v = [0u16; 6];
                        v[..p.len()].copy_from_slice(p);
                        return self.handler.vt(Action::RequestXtChecksum(crate::terminal::XtChecksumRequest {
                            id: v[0], top: v[2], left: v[3], bottom: v[4], right: v[5],
                        }));
                    }
                    [b'#'] => {
                        if p.len() > 1 { return Ok(()); }
                        return self.handler.vt(Action::XtChecksumExtension(super::XtChecksumExtension {
                            params: p.clone(),
                        }));
                    }
                    _ => return Ok(()),
                }
            }
            _ => {}
        }
        if !csi.intermediates.is_empty() {
            let private = csi.intermediates.iter().any(|&b| b == b'?');
            if private {
                match csi.final_byte {
                    b'h' | b'l' => {
                        let set = csi.final_byte == b'h';
                        for &v in p {
                            if let Some(m) = super::mode_from_int(v, false) {
                                self.handler.vt(if set { Action::SetMode(m) } else { Action::ResetMode(m) })?;
                            }
                        }
                        return Ok(());
                    }
                    b's' => { for &v in p { if let Some(m) = super::mode_from_int(v, false) { self.handler.vt(Action::SaveMode(m))?; } } return Ok(()); }
                    b'r' => { for &v in p { if let Some(m) = super::mode_from_int(v, false) { self.handler.vt(Action::RestoreMode(m))?; } } return Ok(()); }
                    b'n' => { let kind = one(0, 0) as u16; return self.handler.vt(Action::DeviceStatus(super::DeviceStatus { kind, private: true })); }
                    _ => return Ok(()),
                }
            }
            return Ok(());
        }
        let action = match csi.final_byte {
            b'c' => Action::DeviceAttributes(crate::terminal::DeviceAttributeReq::Primary),
            b'A' | b'k' => Action::CursorUp(movement(0)),
            b'B' => Action::CursorDown(movement(0)),
            b'C' => Action::CursorRight(movement(0)),
            b'D' | b'j' => Action::CursorLeft(movement(0)),
            b'E' => { self.handler.vt(Action::CursorDown(movement(0)))?; Action::CarriageReturn }
            b'F' => { self.handler.vt(Action::CursorUp(movement(0)))?; Action::CarriageReturn }
            b'G' | b'`' => Action::CursorCol(movement(0)),
            b'H' | b'f' => Action::CursorPos(CursorPos { x: one(1, 1), y: one(0, 1) }),
            b'I' => Action::HorizontalTab(one(0, 1) as u16),
            b'J' => {
                let clear = one(0, 0) > 0;
                match one(0, 0) {
                    0 => Action::EraseDisplayBelow(clear), 1 => Action::EraseDisplayAbove(clear),
                    2 => Action::EraseDisplayComplete(clear), 3 => Action::EraseDisplayScrollback(clear),
                    _ => Action::EraseDisplayScrollComplete(clear),
                }
            }
            b'K' => {
                let clear = one(0, 0) > 0;
                match one(0, 0) {
                    0 => Action::EraseLineRight(clear), 1 => Action::EraseLineLeft(clear),
                    2 => Action::EraseLineComplete(clear), _ => Action::EraseLineRightUnlessPendingWrap(clear),
                }
            }
            b'L' => Action::InsertLines(one(0, 1)),
            b'M' => Action::DeleteLines(one(0, 1)),
            b'P' => Action::DeleteChars(one(0, 1)),
            b'X' => Action::EraseChars(one(0, 1)),
            b'S' => Action::ScrollUp(one(0, 1)),
            b'T' => Action::ScrollDown(one(0, 1)),
            b'@' => Action::InsertBlanks(one(0, 1)),
            b'Z' => Action::HorizontalTabBack(one(0, 1) as u16),
            b'd' => Action::CursorRow(movement(0)),
            b'e' => Action::CursorRowRelative(movement(0)),
            b'a' => Action::CursorColRelative(movement(0)),
            b'm' => Action::SetAttributes(SetAttributes { params: p.clone(), params_sep: csi.params_sep }),
            b'h' | b'l' => {
                let set = csi.final_byte == b'h';
                let mut last = Ok(());
                for &v in p {
                    if let Some(m) = super::mode_from_int(v, true) {
                        last = self.handler.vt(if set { Action::SetMode(m) } else { Action::ResetMode(m) });
                        if last.is_err() { break; }
                    }
                }
                return last;
            }
            b'r' => Action::TopAndBottomMargin(Margin { first: one(0, 0), second: one(1, 0) }),
            b's' => Action::SaveCursor,
            b'u' => Action::RestoreCursor,
            b'g' => if one(0, 0) == 3 { Action::TabClearAll } else { Action::TabClearCurrent },
            b'n' => Action::DeviceStatus(super::DeviceStatus { kind: one(0, 0) as u16, private: false }),
            b't' => match one(0, 0) {
                14 => Action::SizeReport(SizeReportStyle::Csi14T),
                16 => Action::SizeReport(SizeReportStyle::Csi16T),
                18 => Action::SizeReport(SizeReportStyle::Csi18T),
                19 => Action::SizeReport(SizeReportStyle::Csi19T),
                21 => Action::SizeReport(SizeReportStyle::Csi21T),
                8 => Action::ResizeWindow(super::ResizeWindow {
                    cols: one(2, 0) as u16,
                    rows: one(1, 0) as u16,
                }),
                _ => return Ok(()),
            },
            _ => return Ok(()),
        };
        self.handler.vt(action)
    }

    fn osc_dispatch(&mut self, cmd: crate::osc::Command) -> Result<(), H::Error> {
        use crate::osc::Command;
        let a = match cmd {
            Command::ChangeWindowTitle(title) => Action::WindowTitle(super::WindowTitle { title }),
            Command::ReportPwd { value } => Action::ReportPwd(super::ReportPwd { uri: value }),
            Command::HyperlinkStart { id, uri } => {
                Action::StartHyperlink(super::StartHyperlink { id, uri })
            }
            Command::HyperlinkEnd => Action::EndHyperlink,
            Command::MouseShape { value } => Action::MouseShape(crate::terminal::MouseShape::Custom(value)),
            Command::ShowDesktopNotification { title, body } => {
                Action::ShowDesktopNotification(super::ShowDesktopNotification { title, body })
            }
            Command::ConemuProgressReport(p) => Action::ProgressReport(p),
            Command::ProgramStatus(p) => Action::ProgramStatus(p),
            Command::SemanticPrompt(p) => Action::SemanticPrompt(p),
            Command::ClipboardContents { kind, data, terminator } => {
                let bel = matches!(terminator, crate::osc::Terminator::Bel);
                Action::ClipboardContents(ClipboardContents { kind, data, bel })
            }
            Command::KittyClipboardProtocol(protocol) => {
                let bel = matches!(self.parser.osc_parser.terminator, crate::osc::Terminator::Bel);
                Action::KittyClipboard(KittyClipboardRequest { protocol, bel })
            }
            Command::Unknown(u) => {
                let bel = matches!(self.parser.osc_parser.terminator, crate::osc::Terminator::Bel);
                Action::OscUnknown(super::OscUnknown {
                    content: u.data, bel, truncated: self.parser.osc_parser.unknown_truncated(),
                })
            }
            _ => return Ok(()),
        };
        self.handler.vt(a)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct Collector(RefCell<Vec<String>>);
    impl Collector {
        fn new() -> Self { Collector(RefCell::new(Vec::new())) }
        fn take(&self) -> Vec<String> { std::mem::take(&mut *self.0.borrow_mut()) }
    }
    impl Handler for Collector {
        type Error = ();
        fn vt(&mut self, action: Action) -> Result<(), ()> {
            let name = match action {
                Action::Print(_) => "print", Action::Bell => "bell", Action::Linefeed => "linefeed",
                Action::CarriageReturn => "carriage_return", Action::CursorUp(_) => "cursor_up",
                Action::CursorRight(_) => "cursor_right", Action::SetAttributes(_) => "set_attributes",
                _ => "other",
            };
            self.0.borrow_mut().push(name.to_string());
            Ok(())
        }
    }

    // upstream test: "stream: print"
    #[test]
    fn stream_print() {
        let mut s = Stream::init(Collector::new());
        s.next(b'x').unwrap();
        assert_eq!(s.handler.take(), vec!["print"]);
    }

    // upstream test: "simd: print invalid utf-8"
    #[test]
    fn simd_print_invalid_utf_8() {
        let mut s = Stream::init(Collector::new());
        s.write_slice(&[0xFF]).unwrap();
        assert_eq!(s.handler.take(), vec!["print"]);
    }

    // upstream test: "simd: complete incomplete utf-8"
    #[test]
    fn simd_complete_incomplete_utf_8() {
        let mut s = Stream::init(Collector::new());
        s.write_slice(&[0xE0]).unwrap();
        assert!(s.handler.take().is_empty());
        s.write_slice(&[0xA0]).unwrap();
        assert!(s.handler.take().is_empty());
        s.write_slice(&[0x80]).unwrap();
        assert_eq!(s.handler.take(), vec!["print"]);
    }

    // upstream test: "stream: ground state C0 controls are executed, not printed"
    #[test]
    fn ground_state_c0_controls_are_executed_not_printed() {
        for c in 0u8..0x20 {
            if c == 0x1B { continue; }
            let mut s = Stream::init(Collector::new());
            s.next(b'A').unwrap(); s.next(c).unwrap(); s.next(b'B').unwrap();
            let actions = s.handler.take();
            assert_eq!(actions.iter().filter(|a| a.as_str() == "print").count(), 2, "byte {:#x}", c);
        }
    }

    // upstream test: "stream: cursor right (CUF)"
    #[test]
    fn cursor_right_cuf() {
        let mut s = Stream::init(Collector::new());
        for &b in b"\x1b[5C" { s.next(b).unwrap(); }
        assert_eq!(s.handler.take(), vec!["cursor_right"]);
    }

    // Collects printed codepoints, mirroring the handler in upstream's
    // "ground state UTF-8-decoded C1 controls are ignored" test.
    struct CpCollector(Vec<u32>);
    impl Handler for CpCollector {
        type Error = ();
        fn vt(&mut self, action: Action) -> Result<(), ()> {
            if let Action::Print(p) = action {
                self.0.push(p.codepoint);
            }
            Ok(())
        }
    }

    // upstream test: "stream: ground state UTF-8-decoded C1 controls are ignored"
    #[test]
    fn ground_state_utf8_decoded_c1_controls_are_ignored() {
        for c in 0x80u8..0xA0 {
            let enc: [u8; 2] = [0xC2, c];

            // Scalar path.
            let mut s = Stream::init(CpCollector(Vec::new()));
            for &b in &[b'A', enc[0], enc[1], b'B'] {
                s.next(b).unwrap();
            }
            assert_eq!(s.handler.0, vec![b'A' as u32, b'B' as u32]);

            // Batched path.
            let mut s = Stream::init(CpCollector(Vec::new()));
            s.write_slice(&[b'A', b'B', enc[0], enc[1], b'C', b'D']).unwrap();
            assert_eq!(s.handler.0, vec![b'A' as u32, b'B' as u32, b'C' as u32, b'D' as u32]);

            // Long printable run on either side of the control.
            let mut input = [b'A'; 66];
            input[32] = enc[0];
            input[33] = enc[1];
            let mut s = Stream::init(CpCollector(Vec::new()));
            s.write_slice(&input).unwrap();
            assert_eq!(s.handler.0.len(), 64);
            assert!(s.handler.0.iter().all(|&cp| cp == b'A' as u32));
        }

        // U+00A0 (NBSP) still prints.
        let mut s = Stream::init(CpCollector(Vec::new()));
        s.write_slice(&[0xC2, 0xA0]).unwrap();
        assert_eq!(s.handler.0, vec![0xA0]);

        // A continuation byte in the C1 range still prints: "Ü" is 0xC3 0x9C.
        let mut s = Stream::init(CpCollector(Vec::new()));
        s.write_slice("Ü".as_bytes()).unwrap();
        assert_eq!(s.handler.0, vec![0xDC]);

        // A raw C1 byte is ill-formed UTF-8: U+FFFD replacement.
        let mut s = Stream::init(CpCollector(Vec::new()));
        s.write_slice(&[0x9B]).unwrap();
        assert_eq!(s.handler.0, vec![0xFFFD]);
    }
}
