// SPDX-License-Identifier: MIT
// Upstream: src/terminal/parse_table.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! State transition table, ported 1:1 from `parse_table.zig`.
//! The Zig comptime-generated table becomes a `const fn` producing the same
//! `[256][14]Transition` array (D11 section 3).

use super::parser::{ParserState, TransitionAction};

pub const N_STATES: usize = 14;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Transition {
    pub state: ParserState,
    pub action: TransitionAction,
}

const fn state_at(i: usize) -> ParserState {
    match i {
        0 => ParserState::Ground,
        1 => ParserState::Escape,
        2 => ParserState::EscapeIntermediate,
        3 => ParserState::CsiEntry,
        4 => ParserState::CsiIntermediate,
        5 => ParserState::CsiParam,
        6 => ParserState::CsiIgnore,
        7 => ParserState::DcsEntry,
        8 => ParserState::DcsParam,
        9 => ParserState::DcsIntermediate,
        10 => ParserState::DcsPassthrough,
        11 => ParserState::DcsIgnore,
        12 => ParserState::OscString,
        13 => ParserState::SosPmApcString,
        _ => panic!("invalid state index"),
    }
}

const fn single(t: &mut [[Option<Transition>; N_STATES]; 256], c: u8, s0: ParserState, s1: ParserState, a: TransitionAction) {
    t[c as usize][s0 as usize] = Some(Transition { state: s1, action: a });
}

const fn range(t: &mut [[Option<Transition>; N_STATES]; 256], from: u8, to: u8, s0: ParserState, s1: ParserState, a: TransitionAction) {
    let mut i = from as u16;
    while i <= to as u16 {
        single(t, i as u8, s0, s1, a);
        if i == to as u16 { break; }
        i += 1;
    }
}

const fn gen_table() -> [[Transition; N_STATES]; 256] {
    let mut result: [[Option<Transition>; N_STATES]; 256] = [[None; N_STATES]; 256];

    // anywhere transitions
    let mut si = 0;
    while si < N_STATES {
        let source = state_at(si);
        single(&mut result, 0x18, source, ParserState::Ground, TransitionAction::Execute);
        single(&mut result, 0x1A, source, ParserState::Ground, TransitionAction::Execute);
        range(&mut result, 0x80, 0x8F, source, ParserState::Ground, TransitionAction::Execute);
        range(&mut result, 0x91, 0x97, source, ParserState::Ground, TransitionAction::Execute);
        single(&mut result, 0x99, source, ParserState::Ground, TransitionAction::Execute);
        single(&mut result, 0x9A, source, ParserState::Ground, TransitionAction::Execute);
        single(&mut result, 0x9C, source, ParserState::Ground, TransitionAction::None);
        single(&mut result, 0x1B, source, ParserState::Escape, TransitionAction::None);
        single(&mut result, 0x98, source, ParserState::SosPmApcString, TransitionAction::None);
        single(&mut result, 0x9E, source, ParserState::SosPmApcString, TransitionAction::None);
        single(&mut result, 0x9F, source, ParserState::SosPmApcString, TransitionAction::None);
        single(&mut result, 0x9B, source, ParserState::CsiEntry, TransitionAction::None);
        single(&mut result, 0x90, source, ParserState::DcsEntry, TransitionAction::None);
        single(&mut result, 0x9D, source, ParserState::OscString, TransitionAction::None);
        si += 1;
    }

    // ground
    single(&mut result, 0x19, ParserState::Ground, ParserState::Ground, TransitionAction::Execute);
    range(&mut result, 0, 0x17, ParserState::Ground, ParserState::Ground, TransitionAction::Execute);
    range(&mut result, 0x1C, 0x1F, ParserState::Ground, ParserState::Ground, TransitionAction::Execute);
    range(&mut result, 0x20, 0x7F, ParserState::Ground, ParserState::Ground, TransitionAction::Print);

    // escape_intermediate
    {
        let s = ParserState::EscapeIntermediate;
        single(&mut result, 0x19, s, s, TransitionAction::Execute);
        range(&mut result, 0, 0x17, s, s, TransitionAction::Execute);
        range(&mut result, 0x1C, 0x1F, s, s, TransitionAction::Execute);
        range(&mut result, 0x20, 0x2F, s, s, TransitionAction::Collect);
        single(&mut result, 0x7F, s, s, TransitionAction::Ignore);
        range(&mut result, 0x30, 0x7E, s, ParserState::Ground, TransitionAction::EscDispatch);
    }

    // sos_pm_apc_string
    {
        let s = ParserState::SosPmApcString;
        single(&mut result, 0x19, s, s, TransitionAction::ApcPut);
        range(&mut result, 0, 0x17, s, s, TransitionAction::ApcPut);
        range(&mut result, 0x1C, 0x1F, s, s, TransitionAction::ApcPut);
        range(&mut result, 0x20, 0x7F, s, s, TransitionAction::ApcPut);
    }

    // escape
    {
        let s = ParserState::Escape;
        single(&mut result, 0x19, s, s, TransitionAction::Execute);
        range(&mut result, 0, 0x17, s, s, TransitionAction::Execute);
        range(&mut result, 0x1C, 0x1F, s, s, TransitionAction::Execute);
        single(&mut result, 0x7F, s, s, TransitionAction::Ignore);
        range(&mut result, 0x30, 0x4F, s, ParserState::Ground, TransitionAction::EscDispatch);
        range(&mut result, 0x51, 0x57, s, ParserState::Ground, TransitionAction::EscDispatch);
        range(&mut result, 0x60, 0x7E, s, ParserState::Ground, TransitionAction::EscDispatch);
        single(&mut result, 0x59, s, ParserState::Ground, TransitionAction::EscDispatch);
        single(&mut result, 0x5A, s, ParserState::Ground, TransitionAction::EscDispatch);
        single(&mut result, 0x5C, s, ParserState::Ground, TransitionAction::EscDispatch);
        range(&mut result, 0x20, 0x2F, s, ParserState::EscapeIntermediate, TransitionAction::Collect);
        single(&mut result, 0x58, s, ParserState::SosPmApcString, TransitionAction::None);
        single(&mut result, 0x5E, s, ParserState::SosPmApcString, TransitionAction::None);
        single(&mut result, 0x5F, s, ParserState::SosPmApcString, TransitionAction::None);
        single(&mut result, 0x50, s, ParserState::DcsEntry, TransitionAction::None);
        single(&mut result, 0x5B, s, ParserState::CsiEntry, TransitionAction::None);
        single(&mut result, 0x5D, s, ParserState::OscString, TransitionAction::None);
    }

    // dcs_entry
    {
        let s = ParserState::DcsEntry;
        single(&mut result, 0x19, s, s, TransitionAction::Ignore);
        range(&mut result, 0, 0x17, s, s, TransitionAction::Ignore);
        range(&mut result, 0x1C, 0x1F, s, s, TransitionAction::Ignore);
        single(&mut result, 0x7F, s, s, TransitionAction::Ignore);
        range(&mut result, 0x20, 0x2F, s, ParserState::DcsIntermediate, TransitionAction::Collect);
        single(&mut result, 0x3A, s, ParserState::DcsIgnore, TransitionAction::None);
        range(&mut result, 0x30, 0x39, s, ParserState::DcsParam, TransitionAction::Param);
        single(&mut result, 0x3B, s, ParserState::DcsParam, TransitionAction::Param);
        range(&mut result, 0x3C, 0x3F, s, ParserState::DcsParam, TransitionAction::Collect);
        range(&mut result, 0x40, 0x7E, s, ParserState::DcsPassthrough, TransitionAction::None);
    }

    // dcs_intermediate
    {
        let s = ParserState::DcsIntermediate;
        single(&mut result, 0x19, s, s, TransitionAction::Ignore);
        range(&mut result, 0, 0x17, s, s, TransitionAction::Ignore);
        range(&mut result, 0x1C, 0x1F, s, s, TransitionAction::Ignore);
        range(&mut result, 0x20, 0x2F, s, s, TransitionAction::Collect);
        single(&mut result, 0x7F, s, s, TransitionAction::Ignore);
        range(&mut result, 0x30, 0x3F, s, ParserState::DcsIgnore, TransitionAction::None);
        range(&mut result, 0x40, 0x7E, s, ParserState::DcsPassthrough, TransitionAction::None);
    }

    // dcs_ignore
    {
        let s = ParserState::DcsIgnore;
        single(&mut result, 0x19, s, s, TransitionAction::Ignore);
        range(&mut result, 0, 0x17, s, s, TransitionAction::Ignore);
        range(&mut result, 0x1C, 0x1F, s, s, TransitionAction::Ignore);
        range(&mut result, 0x80, 0xFF, s, s, TransitionAction::Ignore);
    }

    // dcs_param
    {
        let s = ParserState::DcsParam;
        single(&mut result, 0x19, s, s, TransitionAction::Ignore);
        range(&mut result, 0, 0x17, s, s, TransitionAction::Ignore);
        range(&mut result, 0x1C, 0x1F, s, s, TransitionAction::Ignore);
        range(&mut result, 0x30, 0x39, s, s, TransitionAction::Param);
        single(&mut result, 0x3B, s, s, TransitionAction::Param);
        single(&mut result, 0x7F, s, s, TransitionAction::Ignore);
        single(&mut result, 0x3A, s, ParserState::DcsIgnore, TransitionAction::None);
        range(&mut result, 0x3C, 0x3F, s, ParserState::DcsIgnore, TransitionAction::None);
        range(&mut result, 0x20, 0x2F, s, ParserState::DcsIntermediate, TransitionAction::Collect);
        range(&mut result, 0x40, 0x7E, s, ParserState::DcsPassthrough, TransitionAction::None);
    }

    // dcs_passthrough
    {
        let s = ParserState::DcsPassthrough;
        single(&mut result, 0x19, s, s, TransitionAction::Put);
        range(&mut result, 0, 0x17, s, s, TransitionAction::Put);
        range(&mut result, 0x1C, 0x1F, s, s, TransitionAction::Put);
        range(&mut result, 0x20, 0x7E, s, s, TransitionAction::Put);
        single(&mut result, 0x7F, s, s, TransitionAction::Ignore);
        range(&mut result, 0x80, 0xFF, s, s, TransitionAction::Put);
    }

    // csi_param
    {
        let s = ParserState::CsiParam;
        single(&mut result, 0x19, s, s, TransitionAction::Execute);
        range(&mut result, 0, 0x17, s, s, TransitionAction::Execute);
        range(&mut result, 0x1C, 0x1F, s, s, TransitionAction::Execute);
        range(&mut result, 0x30, 0x39, s, s, TransitionAction::Param);
        single(&mut result, 0x3A, s, s, TransitionAction::Param);
        single(&mut result, 0x3B, s, s, TransitionAction::Param);
        single(&mut result, 0x7F, s, s, TransitionAction::Ignore);
        range(&mut result, 0x40, 0x7E, s, ParserState::Ground, TransitionAction::CsiDispatch);
        range(&mut result, 0x3C, 0x3F, s, ParserState::CsiIgnore, TransitionAction::None);
        range(&mut result, 0x20, 0x2F, s, ParserState::CsiIntermediate, TransitionAction::Collect);
    }

    // csi_ignore
    {
        let s = ParserState::CsiIgnore;
        single(&mut result, 0x19, s, s, TransitionAction::Execute);
        range(&mut result, 0, 0x17, s, s, TransitionAction::Execute);
        range(&mut result, 0x1C, 0x1F, s, s, TransitionAction::Execute);
        range(&mut result, 0x20, 0x3F, s, s, TransitionAction::Ignore);
        single(&mut result, 0x7F, s, s, TransitionAction::Ignore);
        range(&mut result, 0x40, 0x7E, s, ParserState::Ground, TransitionAction::None);
    }

    // csi_intermediate
    {
        let s = ParserState::CsiIntermediate;
        single(&mut result, 0x19, s, s, TransitionAction::Execute);
        range(&mut result, 0, 0x17, s, s, TransitionAction::Execute);
        range(&mut result, 0x1C, 0x1F, s, s, TransitionAction::Execute);
        range(&mut result, 0x20, 0x2F, s, s, TransitionAction::Collect);
        single(&mut result, 0x7F, s, s, TransitionAction::Ignore);
        range(&mut result, 0x40, 0x7E, s, ParserState::Ground, TransitionAction::CsiDispatch);
        range(&mut result, 0x30, 0x3F, s, ParserState::CsiIgnore, TransitionAction::None);
    }

    // csi_entry
    {
        let s = ParserState::CsiEntry;
        single(&mut result, 0x19, s, s, TransitionAction::Execute);
        range(&mut result, 0, 0x17, s, s, TransitionAction::Execute);
        range(&mut result, 0x1C, 0x1F, s, s, TransitionAction::Execute);
        single(&mut result, 0x7F, s, s, TransitionAction::Ignore);
        range(&mut result, 0x40, 0x7E, s, ParserState::Ground, TransitionAction::CsiDispatch);
        single(&mut result, 0x3A, s, ParserState::CsiIgnore, TransitionAction::None);
        range(&mut result, 0x20, 0x2F, s, ParserState::CsiIntermediate, TransitionAction::Collect);
        range(&mut result, 0x30, 0x39, s, ParserState::CsiParam, TransitionAction::Param);
        single(&mut result, 0x3B, s, ParserState::CsiParam, TransitionAction::Param);
        range(&mut result, 0x3C, 0x3F, s, ParserState::CsiParam, TransitionAction::Collect);
    }

    // osc_string
    {
        let s = ParserState::OscString;
        single(&mut result, 0x19, s, s, TransitionAction::Ignore);
        range(&mut result, 0, 0x06, s, s, TransitionAction::Ignore);
        range(&mut result, 0x08, 0x17, s, s, TransitionAction::Ignore);
        range(&mut result, 0x1C, 0x1F, s, s, TransitionAction::Ignore);
        range(&mut result, 0x20, 0xFF, s, s, TransitionAction::OscPut);
        single(&mut result, 0x07, s, ParserState::Ground, TransitionAction::None);
    }

    // Fill unspecified transitions with (same state, none).
    let mut final_table = [[Transition { state: ParserState::Ground, action: TransitionAction::None }; N_STATES]; 256];
    let mut i = 0;
    while i < 256 {
        let mut j = 0;
        while j < N_STATES {
            final_table[i][j] = match result[i][j] {
                Some(t) => t,
                None => Transition { state: state_at(j), action: TransitionAction::None },
            };
            j += 1;
        }
        i += 1;
    }
    final_table
}

pub const TABLE: [[Transition; N_STATES]; 256] = gen_table();

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: anonymous test (forces comptime table creation)
    #[test]
    fn table_creation() {
        assert_eq!(TABLE.len(), 256);
    }

    // upstream test: "dcs_passthrough: high bytes are payload data"
    #[test]
    fn dcs_passthrough_high_bytes_are_payload_data() {
        for c in 0x80..0x100 {
            let entry = TABLE[c][ParserState::DcsPassthrough as usize];
            assert_eq!(entry.state, ParserState::DcsPassthrough);
            assert_eq!(entry.action, TransitionAction::Put);
        }
    }

    // upstream test: "dcs_ignore: high bytes are ignored payload data"
    #[test]
    fn dcs_ignore_high_bytes_are_ignored_payload_data() {
        for c in 0x80..0x100 {
            let entry = TABLE[c][ParserState::DcsIgnore as usize];
            assert_eq!(entry.state, ParserState::DcsIgnore);
            assert_eq!(entry.action, TransitionAction::Ignore);
        }
    }

    // upstream test: "dcs_passthrough: ESC, CAN, and SUB still exit"
    #[test]
    fn dcs_passthrough_esc_can_and_sub_still_exit() {
        let esc = TABLE[0x1B][ParserState::DcsPassthrough as usize];
        assert_eq!(esc.state, ParserState::Escape);
        let can = TABLE[0x18][ParserState::DcsPassthrough as usize];
        assert_eq!(can.state, ParserState::Ground);
        let sub = TABLE[0x1A][ParserState::DcsPassthrough as usize];
        assert_eq!(sub.state, ParserState::Ground);
    }
}
