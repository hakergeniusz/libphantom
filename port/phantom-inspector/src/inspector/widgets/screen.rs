// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/inspector/widgets/screen.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Screen information widgets (`upstream/src/inspector/widgets/screen.zig`).
//!
//! DEFERRAL: imgui-rs cannot be pinned (D10 glow conflict); imgui bodies stay stubs.

use super::pagelist;
use crate::inspector::seam::{
    DynamicPalette, KittyImageStorage, Palette, Screen, ScreenCursor, ScreenKey, SemanticPrompt,
};

/// Window names for the screen dockspace (`screen.zig:12-14`).
const WINDOW_INFO: &str = "Info";
const WINDOW_CELL: &str = "Cell";
const WINDOW_PAGELIST: &str = "PageList";

/// Screen information inspector widget (`screen.zig:17-25`).
pub struct Info {
    pub pagelist: pagelist::Inspector,
    pub cell_chooser: pagelist::CellChooser,
}

impl Info {
    #[allow(non_upper_case_globals)]
    pub const empty: Info = Info {
        pagelist: pagelist::Inspector::empty,
        cell_chooser: pagelist::CellChooser::empty,
    };

    /// Data bundle for `draw` (`screen.zig:27-42`, an anonymous struct upstream).
    /// DEFERRAL: needs imgui-rs context with `docking`.
    pub fn draw(&mut self, open: bool, data: ScreenData) {
        let _ = (open, data);
        let _ = (WINDOW_INFO, WINDOW_CELL, WINDOW_PAGELIST);
        todo!()
    }
}

/// Mirror of the anonymous `data` struct in `Info::draw` (`screen.zig:27-42`).
pub struct ScreenData {
    pub screen: Screen,
    pub key: ScreenKey,
    pub active_key: ScreenKey,
    pub modify_other_keys_2: bool,
    pub color_palette: DynamicPalette,
}

/// `screen.zig:162-164`. DEFERRAL: needs imgui-rs context.
pub fn cursorTable(cursor: &ScreenCursor) {
    let _ = cursor;
    todo!()
}

/// `screen.zig:216`. DEFERRAL: needs imgui-rs context.
pub fn cursorStyle(cursor: &ScreenCursor, palette: Option<&Palette>) {
    let _ = (cursor, palette);
    todo!()
}

/// `screen.zig:287-289`. DEFERRAL: needs imgui-rs context.
pub fn kittyGraphicsTable(kitty_images: &KittyImageStorage) {
    let _ = kitty_images;
    todo!()
}

/// `screen.zig:334-336`. DEFERRAL: needs imgui-rs context.
pub fn internalStateTable(screen: &Screen) {
    let _ = screen;
    todo!()
}

/// `screen.zig:371-373`. DEFERRAL: needs imgui-rs context.
pub fn semanticPromptTable(semantic_prompt: &SemanticPrompt) {
    let _ = semantic_prompt;
    todo!()
}
