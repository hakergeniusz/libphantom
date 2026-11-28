// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/inspector/widgets/terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Terminal information widget (`upstream/src/inspector/widgets/terminal.zig`).
//!
//! DEFERRAL: imgui-rs cannot be pinned (D10 glow conflict); imgui bodies stay stubs.

use super::{screen, DetachableHeader};
use crate::inspector::seam::{ScreenKey, Terminal};

/// One `screen::Info` per screen key (`terminal.zig:142-145` mirrors
/// `std.EnumMap(ScreenSet.Key, screen.Info)`).
pub struct ScreenMap {
    pub primary: screen::Info,
    pub alternate: screen::Info,
}

impl ScreenMap {
    #[allow(non_upper_case_globals)]
    pub const empty: ScreenMap = ScreenMap {
        primary: screen::Info::empty,
        alternate: screen::Info::empty,
    };

    #[allow(dead_code)]
    fn get(&self, key: ScreenKey) -> &screen::Info {
        match key {
            ScreenKey::Primary => &self.primary,
            ScreenKey::Alternate => &self.alternate,
        }
    }
}

/// Terminal information inspector widget (`terminal.zig:12-34`).
pub struct Info {
    /// True when the 256-color palette window is shown.
    pub show_palette: bool,
    pub misc_header: DetachableHeader,
    pub layout_header: DetachableHeader,
    pub mouse_header: DetachableHeader,
    pub color_header: DetachableHeader,
    pub modes_header: DetachableHeader,
    pub screens: ScreenMap,
}

impl Info {
    /// Mirror `terminal.zig:26-34`.
    #[allow(non_upper_case_globals)]
    pub const empty: Info = Info {
        show_palette: false,
        misc_header: DetachableHeader {
            detached: false,
            dock: true,
            window_first: true,
        },
        layout_header: DetachableHeader {
            detached: false,
            dock: true,
            window_first: true,
        },
        mouse_header: DetachableHeader {
            detached: false,
            dock: true,
            window_first: true,
        },
        color_header: DetachableHeader {
            detached: false,
            dock: true,
            window_first: true,
        },
        modes_header: DetachableHeader {
            detached: false,
            dock: true,
            window_first: true,
        },
        screens: ScreenMap::empty,
    };

    /// Draw the terminal info window (`terminal.zig:37-140`).
    /// DEFERRAL: needs imgui-rs context with `docking`.
    pub fn draw(&mut self, open: bool, t: &mut Terminal) {
        let _ = (open, t);
        todo!()
    }
}
