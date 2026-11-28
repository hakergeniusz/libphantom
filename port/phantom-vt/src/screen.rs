// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/Screen.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/render.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/style.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/color.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/Selection.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/SelectionGesture.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/search.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/snapshot/main.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/Tabstops.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Grid state, screen, selection, search, render snapshot (T-0101).
//!
//! Ported submodules (T-0101, A1b slice). Each carries its own provenance
//! header naming the exact upstream file it mirrors.
pub mod bitmap_allocator;
pub mod color;
pub mod compress_lz4;
pub mod fraction;
pub mod size;
pub mod tabstops;
pub mod x11_color;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorName {
    Black, Red, Green, Yellow, Blue, Magenta, Cyan, White,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DynamicColor {
    Foreground,
    Background,
    Cursor,
    CursorAccent,
    SelectionForeground,
    SelectionBackground,
}

pub type Palette = [Rgb; 256];

pub struct DynamicPalette {
    pub palette: Palette,
}

impl DynamicPalette {
    pub fn init(def: Palette) -> DynamicPalette {
        todo!()
    }
    pub fn set(&mut self, idx: u8, color: Rgb) {
        todo!()
    }
    pub fn reset(&mut self, idx: u8) {
        todo!()
    }
    pub fn resetAll(&mut self) {
        todo!()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Style(pub u128);
pub type StyleId = u16;
pub const default_id: StyleId = 0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CursorStyle {
    #[default]
    Block,
    BlinkBlock,
    Underline,
    BlinkUnderline,
    Bar,
    BlinkBar,
}

#[derive(Debug, Clone, Copy)]
pub struct Cursor {
    pub x: crate::page::CellCountInt,
    pub y: u32,
    pub style: CursorStyle,
}

#[derive(Debug, Clone, Copy)]
pub struct SavedCursor {
    pub x: crate::page::CellCountInt,
    pub y: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct Dirty {
    pub bits: u64,
}

#[derive(Debug, Clone, Copy)]
pub struct ScreenOptions {
    pub cols: crate::page::CellCountInt,
    pub rows: crate::page::CellCountInt,
    pub max_scrollback_bytes: Option<usize>,
    pub max_scrollback_lines: Option<usize>,
    pub kitty_image_storage_limit: usize,
}

impl ScreenOptions {
    pub const default: ScreenOptions = ScreenOptions {
        cols: 80,
        rows: 24,
        max_scrollback_bytes: Some(0),
        max_scrollback_lines: None,
        kitty_image_storage_limit: 10 * 1000 * 1000,
    };
}

#[derive(Debug, Clone, Copy)]
pub struct Resize {
    pub cols: crate::page::CellCountInt,
    pub rows: crate::page::CellCountInt,
}

#[derive(Debug, Clone, Copy)]
pub struct MemoryUsage {
    pub bytes: usize,
}

pub struct Screen {
    pub pages: crate::page::PageList,
    pub cursor: Cursor,
}

impl Screen {
    pub fn init(opts: ScreenOptions) -> Result<Screen, crate::page::AllocError> {
        todo!()
    }
    pub fn deinit(self) {
        todo!()
    }
    pub fn assertIntegrity(&self) {
        todo!()
    }
    pub fn memoryUsage(&self) -> MemoryUsage {
        todo!()
    }
    pub fn reset(&mut self) {
        todo!()
    }
    pub fn clone(&self) -> Result<Screen, crate::page::AllocError> {
        todo!()
    }
    pub fn cursorRight(&mut self, n: crate::page::CellCountInt) {
        todo!()
    }
    pub fn cursorLeft(&mut self, n: crate::page::CellCountInt) {
        todo!()
    }
    pub fn cursorUp(&mut self, n: crate::page::CellCountInt) {
        todo!()
    }
    pub fn cursorDown(&mut self, n: crate::page::CellCountInt) {
        todo!()
    }
    pub fn cursorAbsolute(&mut self, x: crate::page::CellCountInt, y: crate::page::CellCountInt) {
        todo!()
    }
    pub fn setAttribute(&mut self, attr: crate::stream::Attribute) {
        todo!()
    }
    pub fn appendGrapheme(&mut self, cp: u32) -> Result<(), crate::page::AllocError> {
        todo!()
    }
}

// ---- Selection.zig / SelectionGesture.zig ----

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectionBounds {
    Pin(crate::page::Pin),
    Range { start: crate::page::Pin, end: crate::page::Pin },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    Forward,
    Reverse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adjustment {
    None,
    Left,
    Right,
    Up,
    Down,
    Word,
    Line,
}

pub struct Selection {
    pub bounds: SelectionBounds,
}

impl Selection {
    pub fn init(start: crate::page::Pin, end: crate::page::Pin) -> Selection {
        todo!()
    }
    pub fn eql(self, other: Selection) -> bool {
        todo!()
    }
    pub fn start(self) -> crate::page::Pin {
        todo!()
    }
    pub fn end(self) -> crate::page::Pin {
        todo!()
    }
    pub fn order(self, s: &Screen) -> Order {
        todo!()
    }
    pub fn contains(self, s: &Screen, pin: crate::page::Pin) -> bool {
        todo!()
    }
}

pub struct SelectionGesture {
    pub selection: Option<Selection>,
}

impl SelectionGesture {
    pub fn init() -> SelectionGesture {
        todo!()
    }
    pub fn reset(&mut self) {
        todo!()
    }
}

// ---- search/ ----

pub struct ScreenSearch {
    pub needle: Vec<u8>,
}

impl ScreenSearch {
    pub fn init(needle: &[u8]) -> ScreenSearch {
        todo!()
    }
    pub fn next(&mut self, screen: &Screen) -> Option<Selection> {
        todo!()
    }
}

// ---- render.zig ----

#[derive(Debug, Clone, Copy)]
pub struct RenderColors {
    pub palette: Palette,
}

#[derive(Debug, Clone, Copy)]
pub struct RenderCursor {
    pub x: u16,
    pub y: u16,
}

pub struct RenderState {
    pub rows: crate::page::CellCountInt,
    pub cols: crate::page::CellCountInt,
    pub colors: RenderColors,
    pub cursor: RenderCursor,
}

impl RenderState {
    pub fn deinit(&mut self) {
        todo!()
    }
    pub fn update(&mut self, screen: &Screen) -> Result<(), crate::page::AllocError> {
        todo!()
    }
    pub fn beginUpdate(&mut self) {
        todo!()
    }
    pub fn endUpdate(&mut self) {
        todo!()
    }
    pub fn clean(&mut self) {
        todo!()
    }
    pub fn viewportStart(&self) -> usize {
        todo!()
    }
}
