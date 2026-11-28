// SPDX-License-Identifier: MIT
// Upstream: src/terminal/csi.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! CSI command enums (0 test blocks upstream).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum EraseDisplay { Below = 0, Above = 1, Complete = 2, Scrollback = 3, ScrollComplete = 22 }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum EraseLine { Right = 0, Left = 1, Complete = 2, RightUnlessPendingWrap = 4 }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TabClear { Current = 0, All = 3 }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SizeReportStyle {
    Csi14T, Csi16T, Csi18T, Csi19T, Csi21T,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TitlePushPop { pub op: Op, pub index: u16 }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op { Push, Pop }
