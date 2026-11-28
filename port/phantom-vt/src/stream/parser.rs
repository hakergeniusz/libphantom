// SPDX-License-Identifier: MIT
// Upstream: src/terminal/Parser.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! VT-series byte parser, ported 1:1 from `Parser.zig`.

use super::parse_table::TABLE;
use super::osc_parser;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParserState {
    Ground, Escape, EscapeIntermediate, CsiEntry, CsiIntermediate, CsiParam, CsiIgnore,
    DcsEntry, DcsParam, DcsIntermediate, DcsPassthrough, DcsIgnore, OscString, SosPmApcString,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionAction {
    None, Ignore, Print, Execute, Collect, Param, EscDispatch, CsiDispatch, Put, OscPut, ApcPut,
}

pub const MAX_INTERMEDIATE: usize = 4;
pub const MAX_PARAMS: usize = 24;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sep { Semicolon, Colon }

/// Static bitset of param separators, mirroring `Action.CSI.SepList`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SepList(pub u32);

impl SepList {
    pub const EMPTY: SepList = SepList(0);
    pub fn set(&mut self, idx: usize) { self.0 |= 1 << idx; }
    pub fn is_set(self, idx: usize) -> bool { self.0 & (1 << idx) != 0 }
    pub fn count(self) -> u32 { self.0.count_ones() }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Csi {
    pub intermediates: Vec<u8>,
    pub params: Vec<u16>,
    pub params_sep: SepList,
    pub final_byte: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Esc {
    pub intermediates: Vec<u8>,
    pub final_byte: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dcs {
    pub intermediates: Vec<u8>,
    pub params: Vec<u16>,
    pub final_byte: u8,
}

#[derive(Debug, Clone)]
pub enum ParserAction {
    Print(u32),
    Execute(u8),
    CsiDispatch(Csi),
    EscDispatch(Esc),
    OscDispatch(crate::osc::Command),
    DcsHook(Dcs),
    DcsPut(u8),
    DcsUnhook,
    ApcStart,
    ApcPut(u8),
    ApcEnd,
}

pub struct Parser {
    pub state: ParserState,
    pub intermediates: [u8; MAX_INTERMEDIATE],
    pub intermediates_idx: u8,
    pub params: [u16; MAX_PARAMS],
    pub params_sep: SepList,
    pub params_idx: u8,
    pub param_acc: u16,
    pub param_acc_idx: u8,
    pub osc_parser: osc_parser::Parser,
    /// T-0180: a string (OSC/APC/DCS) ended with ESC; the following `\` is
    /// the ST byte, not a DECALN escape. Upstream's parser consumes it in
    /// the string grammar; the flat Rust table needs one byte of memory.
    pub st_pending: bool,
}

impl Parser {
    pub fn init() -> Parser {
        Parser {
            state: ParserState::Ground,
            intermediates: [0; MAX_INTERMEDIATE],
            intermediates_idx: 0,
            params: [0; MAX_PARAMS],
            params_sep: SepList::EMPTY,
            params_idx: 0,
            param_acc: 0,
            param_acc_idx: 0,
            osc_parser: osc_parser::Parser::init(),
            st_pending: false,
        }
    }

    pub fn deinit(&mut self) {
        self.osc_parser.reset();
    }

    /// Consumes one byte and returns up to three actions: exit, transition, entry.
    pub fn next(&mut self, c: u8) -> [Option<ParserAction>; 3] {
        if self.st_pending {
            self.st_pending = false;
            if c == b'\\' {
                self.state = ParserState::Ground;
                return [None, None, None];
            }
        }
        let effect = TABLE[c as usize][self.state as usize];
        let next_state = effect.state;
        let action = effect.action;
        let same = self.state == next_state;

        let exit = if same { None } else {
            match self.state {
                ParserState::OscString => self.osc_parser.end(Some(c)).map(ParserAction::OscDispatch),
                ParserState::DcsPassthrough => Some(ParserAction::DcsUnhook),
                ParserState::SosPmApcString => Some(ParserAction::ApcEnd),
                _ => None,
            }
        };
        if c == 0x1B && matches!(
            self.state,
            ParserState::OscString | ParserState::DcsPassthrough | ParserState::SosPmApcString
        ) {
            self.st_pending = true;
        }

        let transition = self.do_action(action, c);

        let entry = if same { None } else {
            match next_state {
                ParserState::Escape | ParserState::DcsEntry | ParserState::CsiEntry => {
                    self.clear();
                    None
                }
                ParserState::OscString => {
                    self.osc_parser.reset();
                    None
                }
                ParserState::DcsPassthrough => {
                    if self.params_idx as usize >= MAX_PARAMS { return [exit, transition, None]; }
                    if self.param_acc_idx > 0 {
                        self.params[self.params_idx as usize] = self.param_acc;
                        self.params_idx += 1;
                    }
                    Some(ParserAction::DcsHook(Dcs {
                        intermediates: self.intermediates[0..self.intermediates_idx as usize].to_vec(),
                        params: self.params[0..self.params_idx as usize].to_vec(),
                        final_byte: c,
                    }))
                }
                ParserState::SosPmApcString => Some(ParserAction::ApcStart),
                _ => None,
            }
        };

        self.state = next_state;
        [exit, transition, entry]
    }

    pub fn collect(&mut self, c: u8) {
        if self.intermediates_idx as usize >= MAX_INTERMEDIATE { return; }
        self.intermediates[self.intermediates_idx as usize] = c;
        self.intermediates_idx += 1;
    }

    fn do_action(&mut self, action: TransitionAction, c: u8) -> Option<ParserAction> {
        match action {
            TransitionAction::None | TransitionAction::Ignore => None,
            TransitionAction::Print => Some(ParserAction::Print(c as u32)),
            TransitionAction::Execute => Some(ParserAction::Execute(c)),
            TransitionAction::Collect => { self.collect(c); None }
            TransitionAction::Param => {
                if c == b';' || c == b':' {
                    if self.params_idx as usize >= MAX_PARAMS { return None; }
                    self.params[self.params_idx as usize] = self.param_acc;
                    if c == b':' { self.params_sep.set(self.params_idx as usize); }
                    self.params_idx += 1;
                    self.param_acc = 0;
                    self.param_acc_idx = 0;
                    return None;
                }
                self.param_acc = self.param_acc.wrapping_mul(10).wrapping_add(c.wrapping_sub(b'0') as u16);
                let (new_idx, overflow) = self.param_acc_idx.overflowing_add(1);
                if overflow { return None; }
                self.param_acc_idx = new_idx;
                None
            }
            TransitionAction::OscPut => { self.osc_parser.next(c); None }
            TransitionAction::CsiDispatch => {
                if self.params_idx as usize >= MAX_PARAMS { return None; }
                if self.param_acc_idx > 0 {
                    self.params[self.params_idx as usize] = self.param_acc;
                    self.params_idx += 1;
                }
                let result = ParserAction::CsiDispatch(Csi {
                    intermediates: self.intermediates[0..self.intermediates_idx as usize].to_vec(),
                    params: self.params[0..self.params_idx as usize].to_vec(),
                    params_sep: self.params_sep,
                    final_byte: c,
                });
                // Colon/mixed separators are only allowed for the 'm' command.
                if c != b'm' && self.params_sep.count() > 0 { return None; }
                Some(result)
            }
            TransitionAction::EscDispatch => Some(ParserAction::EscDispatch(Esc {
                intermediates: self.intermediates[0..self.intermediates_idx as usize].to_vec(),
                final_byte: c,
            })),
            TransitionAction::Put => Some(ParserAction::DcsPut(c)),
            TransitionAction::ApcPut => Some(ParserAction::ApcPut(c)),
        }
    }

    pub fn clear(&mut self) {
        self.intermediates_idx = 0;
        self.params_idx = 0;
        self.params_sep = SepList::EMPTY;
        self.param_acc = 0;
        self.param_acc_idx = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tag(a: &Option<ParserAction>) -> &'static str {
        match a {
            Some(ParserAction::Print(_)) => "print",
            Some(ParserAction::Execute(_)) => "execute",
            Some(ParserAction::CsiDispatch(_)) => "csi_dispatch",
            Some(ParserAction::EscDispatch(_)) => "esc_dispatch",
            Some(ParserAction::OscDispatch(_)) => "osc_dispatch",
            Some(ParserAction::DcsHook(_)) => "dcs_hook",
            Some(ParserAction::DcsPut(_)) => "dcs_put",
            Some(ParserAction::DcsUnhook) => "dcs_unhook",
            Some(ParserAction::ApcStart) => "apc_start",
            Some(ParserAction::ApcPut(_)) => "apc_put",
            Some(ParserAction::ApcEnd) => "apc_end",
            None => "none",
        }
    }

    // upstream test: anonymous test at Parser.zig:434
    #[test]
    fn parser_anonymous() {
        let mut p = Parser::init();
        let _ = p.next(0x9E);
        assert_eq!(p.state, ParserState::SosPmApcString);
        let _ = p.next(0x9C);
        assert_eq!(p.state, ParserState::Ground);
        let a = p.next(b'a');
        assert_eq!(p.state, ParserState::Ground);
        assert!(a[0].is_none());
        assert_eq!(tag(&a[1]), "print");
        assert!(a[2].is_none());
        let a = p.next(0x19);
        assert_eq!(p.state, ParserState::Ground);
        assert!(a[0].is_none());
        assert_eq!(tag(&a[1]), "execute");
        assert!(a[2].is_none());
    }

    // upstream test: "esc: ESC ( B"
    #[test]
    fn esc_esc_b() {
        let mut p = Parser::init();
        let _ = p.next(0x1B);
        let _ = p.next(b'(');
        let a = p.next(b'B');
        assert_eq!(p.state, ParserState::Ground);
        assert!(a[0].is_none());
        assert_eq!(tag(&a[1]), "esc_dispatch");
        assert!(a[2].is_none());
        if let Some(ParserAction::EscDispatch(d)) = &a[1] {
            assert_eq!(d.final_byte, b'B');
            assert_eq!(d.intermediates.len(), 1);
            assert_eq!(d.intermediates[0], b'(');
        } else { panic!("expected esc dispatch"); }
    }

    // upstream test: "csi: ESC [ H"
    #[test]
    fn csi_esc_h() {
        let mut p = Parser::init();
        let _ = p.next(0x1B);
        let _ = p.next(0x5B);
        let a = p.next(0x48);
        assert_eq!(p.state, ParserState::Ground);
        assert_eq!(tag(&a[1]), "csi_dispatch");
        if let Some(ParserAction::CsiDispatch(d)) = &a[1] {
            assert_eq!(d.final_byte, 0x48);
            assert!(d.params.is_empty());
        } else { panic!("expected csi dispatch"); }
    }

    // upstream test: "csi: ESC [ 1 ; 4 H"
    #[test]
    fn csi_esc_1_4_h() {
        let mut p = Parser::init();
        for c in [0x1B, b'[', b'1', b';', b'4'] { let _ = p.next(c); }
        let a = p.next(b'H');
        assert_eq!(p.state, ParserState::Ground);
        assert_eq!(tag(&a[1]), "csi_dispatch");
        if let Some(ParserAction::CsiDispatch(d)) = &a[1] {
            assert_eq!(d.final_byte, b'H');
            assert_eq!(d.params, vec![1, 4]);
        } else { panic!("expected csi dispatch"); }
    }

    // upstream test: "csi: SGR ESC [ 38 : 2 m"
    #[test]
    fn csi_sgr_esc_38_2_m() {
        let mut p = Parser::init();
        for c in [0x1B, b'[', b'3', b'8', b':', b'2'] { let _ = p.next(c); }
        let a = p.next(b'm');
        assert_eq!(p.state, ParserState::Ground);
        assert_eq!(tag(&a[1]), "csi_dispatch");
        if let Some(ParserAction::CsiDispatch(d)) = &a[1] {
            assert_eq!(d.final_byte, b'm');
            assert_eq!(d.params, vec![38, 2]);
            assert!(d.params_sep.is_set(0));
            assert!(!d.params_sep.is_set(1));
        } else { panic!("expected csi dispatch"); }
    }

    // upstream test: "csi: SGR colon followed by semicolon"
    #[test]
    fn csi_sgr_colon_followed_by_semicolon() {
        let mut p = Parser::init();
        let _ = p.next(0x1B);
        for c in b"[48:2" {
            let a = p.next(*c);
            assert!(a[0].is_none() && a[1].is_none() && a[2].is_none());
        }
        let a = p.next(b'm');
        assert_eq!(p.state, ParserState::Ground);
        assert_eq!(tag(&a[1]), "csi_dispatch");
        let _ = p.next(0x1B);
        let _ = p.next(b'[');
        let a = p.next(b'H');
        assert_eq!(p.state, ParserState::Ground);
        assert_eq!(tag(&a[1]), "csi_dispatch");
    }

    // upstream test: "csi: SGR mixed colon and semicolon"
    #[test]
    fn csi_sgr_mixed_colon_and_semicolon() {
        let mut p = Parser::init();
        let _ = p.next(0x1B);
        for c in b"[38:5:1;48:5:0" {
            let a = p.next(*c);
            assert!(a[0].is_none() && a[1].is_none() && a[2].is_none());
        }
        let a = p.next(b'm');
        assert_eq!(p.state, ParserState::Ground);
        assert_eq!(tag(&a[1]), "csi_dispatch");
    }

    // upstream test: "csi: SGR ESC [ 48 : 2 m"
    #[test]
    fn csi_sgr_esc_48_2_m() {
        let mut p = Parser::init();
        let _ = p.next(0x1B);
        for c in b"[48:2:240:143:104" {
            let a = p.next(*c);
            assert!(a[0].is_none() && a[1].is_none() && a[2].is_none());
        }
        let a = p.next(b'm');
        assert_eq!(tag(&a[1]), "csi_dispatch");
        if let Some(ParserAction::CsiDispatch(d)) = &a[1] {
            assert_eq!(d.params, vec![48, 2, 240, 143, 104]);
            for i in 0..4 { assert!(d.params_sep.is_set(i)); }
            assert!(!d.params_sep.is_set(4));
        } else { panic!("expected csi dispatch"); }
    }

    // upstream test: "csi: SGR ESC [4:3m colon"
    #[test]
    fn csi_sgr_esc_4_3_m_colon() {
        let mut p = Parser::init();
        for c in [0x1B, b'[', b'4', b':', b'3'] { let _ = p.next(c); }
        let a = p.next(b'm');
        assert_eq!(tag(&a[1]), "csi_dispatch");
        if let Some(ParserAction::CsiDispatch(d)) = &a[1] {
            assert_eq!(d.params, vec![4, 3]);
            assert!(d.params_sep.is_set(0));
            assert!(!d.params_sep.is_set(1));
        } else { panic!("expected csi dispatch"); }
    }

    // upstream test: "csi: SGR with many blank and colon"
    #[test]
    fn csi_sgr_with_many_blank_and_colon() {
        let mut p = Parser::init();
        let _ = p.next(0x1B);
        for c in b"[58:2::240:143:104" {
            let a = p.next(*c);
            assert!(a[0].is_none() && a[1].is_none() && a[2].is_none());
        }
        let a = p.next(b'm');
        if let Some(ParserAction::CsiDispatch(d)) = &a[1] {
            assert_eq!(d.params, vec![58, 2, 0, 240, 143, 104]);
            for i in 0..5 { assert!(d.params_sep.is_set(i)); }
            assert!(!d.params_sep.is_set(5));
        } else { panic!("expected csi dispatch"); }
    }

    // upstream test: "csi: SGR mixed colon and semicolon with blank"
    #[test]
    fn csi_sgr_mixed_colon_and_semicolon_with_blank() {
        let mut p = Parser::init();
        let _ = p.next(0x1B);
        for c in b"[;4:3;38;2;175;175;215;58:2::190:80:70" {
            let a = p.next(*c);
            assert!(a[0].is_none() && a[1].is_none() && a[2].is_none());
        }
        let a = p.next(b'm');
        if let Some(ParserAction::CsiDispatch(d)) = &a[1] {
            assert_eq!(d.params.len(), 14);
            assert_eq!(d.params[0], 0); assert!(!d.params_sep.is_set(0));
            assert_eq!(d.params[1], 4); assert!(d.params_sep.is_set(1));
            assert_eq!(d.params[2], 3); assert!(!d.params_sep.is_set(2));
            assert_eq!(d.params[3], 38); assert!(!d.params_sep.is_set(3));
            assert_eq!(d.params[8], 58); assert!(d.params_sep.is_set(8));
            assert_eq!(d.params[10], 0); assert!(d.params_sep.is_set(10));
            assert_eq!(d.params[13], 70); assert!(!d.params_sep.is_set(13));
        } else { panic!("expected csi dispatch"); }
    }

    // upstream test: "csi: SGR mixed colon and semicolon setting underline, bg, fg"
    #[test]
    fn csi_sgr_mixed_colon_and_semicolon_setting_underline_bg_fg() {
        let mut p = Parser::init();
        let _ = p.next(0x1B);
        for c in b"[4:3;38;2;51;51;51;48;2;170;170;170;58;2;255;97;136" {
            let a = p.next(*c);
            assert!(a[0].is_none() && a[1].is_none() && a[2].is_none());
        }
        let a = p.next(b'm');
        if let Some(ParserAction::CsiDispatch(d)) = &a[1] {
            assert_eq!(d.params.len(), 17);
            assert_eq!(d.params[0], 4); assert!(d.params_sep.is_set(0));
            assert_eq!(d.params[2], 38); assert!(!d.params_sep.is_set(2));
            assert_eq!(d.params[7], 48); assert!(!d.params_sep.is_set(7));
            assert_eq!(d.params[12], 58); assert!(!d.params_sep.is_set(12));
        } else { panic!("expected csi dispatch"); }
    }

    // upstream test: "csi: colon for non-m final"
    #[test]
    fn csi_colon_for_non_m_final() {
        let mut p = Parser::init();
        let _ = p.next(0x1B);
        for c in b"[38:2h" { let a = p.next(*c); assert!(a[0].is_none() && a[1].is_none() && a[2].is_none()); }
        assert_eq!(p.state, ParserState::Ground);
    }

    // upstream test: "csi: request mode decrqm"
    #[test]
    fn csi_request_mode_decrqm() {
        let mut p = Parser::init();
        let _ = p.next(0x1B);
        for c in b"[?2026$" { let a = p.next(*c); assert!(a[0].is_none() && a[1].is_none() && a[2].is_none()); }
        let a = p.next(b'p');
        assert_eq!(p.state, ParserState::Ground);
        assert_eq!(tag(&a[1]), "csi_dispatch");
        if let Some(ParserAction::CsiDispatch(d)) = &a[1] {
            assert_eq!(d.final_byte, b'p');
            assert_eq!(d.intermediates.len(), 2);
            assert_eq!(d.params, vec![2026]);
            assert_eq!(d.intermediates[0], b'?');
            assert_eq!(d.intermediates[1], b'$');
        } else { panic!("expected csi dispatch"); }
    }

    // upstream test: "csi: change cursor"
    #[test]
    fn csi_change_cursor() {
        let mut p = Parser::init();
        let _ = p.next(0x1B);
        for c in b"[3 " { let a = p.next(*c); assert!(a[0].is_none() && a[1].is_none() && a[2].is_none()); }
        let a = p.next(b'q');
        assert_eq!(tag(&a[1]), "csi_dispatch");
        if let Some(ParserAction::CsiDispatch(d)) = &a[1] {
            assert_eq!(d.final_byte, b'q');
            assert_eq!(d.intermediates.len(), 1);
            assert_eq!(d.params, vec![3]);
            assert_eq!(d.intermediates[0], b' ');
        } else { panic!("expected csi dispatch"); }
    }

    // upstream test: "osc: change window title"
    #[test]
    fn osc_change_window_title() {
        let mut p = Parser::init();
        for c in [0x1B, b']', b'0', b';', b'a', b'b', b'c'] { let _ = p.next(c); }
        let a = p.next(0x07);
        assert_eq!(p.state, ParserState::Ground);
        assert_eq!(tag(&a[0]), "osc_dispatch");
        assert!(a[1].is_none() && a[2].is_none());
        if let Some(ParserAction::OscDispatch(crate::osc::Command::ChangeWindowTitle(s))) = &a[0] {
            assert_eq!(s, "abc");
        } else { panic!("expected title"); }
    }

    // upstream test: "osc: change window title (end in esc)"
    #[test]
    fn osc_change_window_title_end_in_esc() {
        let mut p = Parser::init();
        for c in [0x1B, b']', b'0', b';', b'a', b'b', b'c'] { let _ = p.next(c); }
        let a = p.next(0x1B);
        let _ = p.next(b'\\');
        assert_eq!(p.state, ParserState::Ground);
        assert_eq!(tag(&a[0]), "osc_dispatch");
        if let Some(ParserAction::OscDispatch(crate::osc::Command::ChangeWindowTitle(s))) = &a[0] {
            assert_eq!(s, "abc");
        } else { panic!("expected title"); }
    }

    // upstream test: "osc: 112 incomplete sequence"
    // Adapted: color.Operation/Request payload types belong to T-0118; the
    // parser seam checks op, request count and terminator only.
    #[test]
    fn osc_112_incomplete_sequence() {
        let mut p = Parser::init();
        // upstream test: p.osc_parser.alloc = std.testing.allocator;
        p.osc_parser.alloc = true;
        for c in [0x1B, b']', b'1', b'1', b'2'] { let _ = p.next(c); }
        let a = p.next(0x07);
        assert_eq!(p.state, ParserState::Ground);
        assert_eq!(tag(&a[0]), "osc_dispatch");
        if let Some(ParserAction::OscDispatch(crate::osc::Command::ColorOperation(op))) = &a[0] {
            assert_eq!(op.op, 112);
            assert_eq!(op.requests.len(), 1);
        } else { panic!("expected color operation"); }
        assert_eq!(p.osc_parser.terminator, crate::osc::Terminator::Bel);
    }

    // upstream test: "osc: 104 empty"
    #[test]
    fn osc_104_empty() {
        let mut p = Parser::init();
        // upstream test: p.osc_parser.alloc = std.testing.allocator;
        p.osc_parser.alloc = true;
        for c in [0x1B, b']', b'1', b'0', b'4'] { let _ = p.next(c); }
        let a = p.next(0x07);
        assert_eq!(tag(&a[0]), "osc_dispatch");
        if let Some(ParserAction::OscDispatch(crate::osc::Command::ColorOperation(op))) = &a[0] {
            assert_eq!(op.op, 104);
            assert_eq!(op.requests.len(), 1);
        } else { panic!("expected color operation"); }
        assert_eq!(p.osc_parser.terminator, crate::osc::Terminator::Bel);
    }

    // upstream test: "osc: 105 empty"
    #[test]
    fn osc_105_empty() {
        let mut p = Parser::init();
        // upstream test: p.osc_parser.alloc = std.testing.allocator;
        p.osc_parser.alloc = true;
        for c in b"\x1b]105" { let _ = p.next(*c); }
        let a = p.next(0x07);
        if let Some(ParserAction::OscDispatch(crate::osc::Command::ColorOperation(op))) = &a[0] {
            assert_eq!(op.op, 105);
        } else { panic!("expected color operation"); }
    }

    // upstream test: "csi: too many params"
    #[test]
    fn csi_too_many_params() {
        let mut p = Parser::init();
        let _ = p.next(0x1B); let _ = p.next(b'[');
        for _ in 0..100 { let _ = p.next(b'1'); let _ = p.next(b';'); }
        let _ = p.next(b'1');
        let a = p.next(b'C');
        assert_eq!(p.state, ParserState::Ground);
        assert!(a[0].is_none() && a[1].is_none() && a[2].is_none());
    }

    // upstream test: "csi: sgr with up to our max parameters"
    #[test]
    fn csi_sgr_with_up_to_our_max_parameters() {
        for max in 1..=MAX_PARAMS {
            let mut p = Parser::init();
            let _ = p.next(0x1B); let _ = p.next(b'[');
            for _ in 0..max - 1 { let _ = p.next(b'1'); let _ = p.next(b';'); }
            let _ = p.next(b'2');
            let a = p.next(b'H');
            assert_eq!(p.state, ParserState::Ground);
            assert_eq!(tag(&a[1]), "csi_dispatch");
            if let Some(ParserAction::CsiDispatch(d)) = &a[1] {
                assert_eq!(d.params.len(), max);
                assert_eq!(d.params[max - 1], 2);
            } else { panic!("expected csi dispatch"); }
        }
    }

    // upstream test: "csi: sgr beyond our max drops it"
    #[test]
    fn csi_sgr_beyond_our_max_drops_it() {
        let max = MAX_PARAMS + 2;
        let mut p = Parser::init();
        let _ = p.next(0x1B); let _ = p.next(b'[');
        for _ in 0..max - 1 { let _ = p.next(b'1'); let _ = p.next(b';'); }
        let _ = p.next(b'2');
        let a = p.next(b'H');
        assert_eq!(p.state, ParserState::Ground);
        assert!(a[0].is_none() && a[1].is_none() && a[2].is_none());
    }

    // upstream test: "dcs: XTGETTCAP"
    #[test]
    fn dcs_xtgettcap() {
        let mut p = Parser::init();
        let _ = p.next(0x1B);
        for c in b"P+" { let a = p.next(*c); assert!(a[0].is_none() && a[1].is_none() && a[2].is_none()); }
        let a = p.next(b'q');
        assert_eq!(p.state, ParserState::DcsPassthrough);
        assert_eq!(tag(&a[2]), "dcs_hook");
        if let Some(ParserAction::DcsHook(h)) = &a[2] {
            assert_eq!(h.intermediates, vec![b'+']);
            assert!(h.params.is_empty());
            assert_eq!(h.final_byte, b'q');
        } else { panic!("expected dcs hook"); }
    }

    // upstream test: "dcs: params"
    #[test]
    fn dcs_params() {
        let mut p = Parser::init();
        let _ = p.next(0x1B);
        for c in b"P1000" { let a = p.next(*c); assert!(a[0].is_none() && a[1].is_none() && a[2].is_none()); }
        let a = p.next(b'p');
        assert_eq!(p.state, ParserState::DcsPassthrough);
        assert_eq!(tag(&a[2]), "dcs_hook");
        if let Some(ParserAction::DcsHook(h)) = &a[2] {
            assert_eq!(h.params, vec![1000]);
            assert_eq!(h.final_byte, b'p');
        } else { panic!("expected dcs hook"); }
    }

    // upstream test: "dcs: too many params"
    #[test]
    fn dcs_too_many_params() {
        let mut p = Parser::init();
        let _ = p.next(0x1B); let _ = p.next(b'P');
        let _ = p.next(b'6');
        for _ in 0..MAX_PARAMS { let _ = p.next(b';'); }
        let _ = p.next(b'7');
        let a = p.next(b'p');
        assert!(a[0].is_none() && a[1].is_none() && a[2].is_none());
    }
}
