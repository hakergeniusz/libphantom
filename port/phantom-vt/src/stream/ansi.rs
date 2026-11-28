// SPDX-License-Identifier: MIT
// Upstream: src/terminal/ansi.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! ANSI C0 controls and rendition aspects (0 test blocks upstream).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum C0 {
    Nul = 0x00, Soh = 0x01, Stx = 0x02, Enq = 0x05, Bel = 0x07, Bs = 0x08,
    Ht = 0x09, Lf = 0x0A, Vt = 0x0B, Ff = 0x0C, Cr = 0x0D, So = 0x0E, Si = 0x0F,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum RenditionAspect { Default = 0, Bold = 1, DefaultFg = 39, DefaultBg = 49 }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum StatusLineType { None = 0, Indicator = 1, HostWritable = 2 }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusDisplay { Main, StatusLine }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModifyKeyFormat {
    Legacy, CursorKeys, FunctionKeys, OtherKeysNone, OtherKeysNumericExcept, OtherKeysNumeric,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtectedMode { Off, Iso, Dec }

/// Upstream `ansi.CursorStyle` (DECSCUSR).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorStyle {
    Default,
    BlinkingBlock,
    SteadyBlock,
    BlinkingUnderline,
    SteadyUnderline,
    BlinkingBar,
    SteadyBar,
}
