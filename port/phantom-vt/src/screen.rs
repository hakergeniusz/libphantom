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
// Upstream: src/terminal/style.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/c/style.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/snapshot/style.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/snapshot/hyperlink.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/snapshot/page.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/ref_counted_set.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Grid state, screen, selection, search, render snapshot (T-0101).
//!
//! Ported submodules (T-0101, A1b slice). Each carries its own provenance
//! header naming the exact upstream file it mirrors.
pub mod bitmap_allocator;
pub mod body;
pub mod color;
pub mod compress_lz4;
pub mod formatter;
pub mod fraction;
pub mod hash_map;
pub mod ref_counted_set;
pub mod size;
pub mod snapshot_hyperlink;
pub mod snapshot_page;
pub mod snapshot_style;
pub mod style;
pub mod style_c;
pub mod tabstops;
pub mod x11_color;

// T-144 backfill: `style` ports the self-contained Style bit layout, hashing
// and VT/HTML formatters; `style_c` ports the frozen C style ABI layout.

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
    /// Upstream `Screen.Cursor.pending_wrap` (the last-column flag, LCF).
    pub pending_wrap: bool,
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
    /// Upstream `Screen.init` (Screen.zig:315). Ported for the initialization
    /// path: a single page covering the viewport, a cursor at (0, 0), and the
    /// `no_scrollback` special case. Full pin tracking, Kitty image limits and
    /// page capacity layout remain with the PageList/Screen body cards (D2).
    pub fn init(opts: ScreenOptions) -> Result<Screen, crate::page::AllocError> {
        let page = crate::page::Page {
            size: crate::page::Size { rows: opts.rows, cols: opts.cols },
            capacity: crate::page::Capacity { cols: opts.cols, rows: opts.rows, ..Default::default() },
            rows: vec![crate::page::Row(0); opts.rows as usize],
            ..Default::default()
        };
        let pages = crate::page::PageList {
            pages: vec![page],
            opts: crate::page::PageListOptions {
                cols: opts.cols,
                rows: opts.rows,
                max_size: opts.max_scrollback_bytes,
                max_lines: opts.max_scrollback_lines,
            },
            pins: Vec::new(),
            ..Default::default()
        };
        Ok(Screen {
            pages,
            cursor: Cursor { x: 0, y: 0, style: CursorStyle::Block, pending_wrap: false },
        })
    }
    /// Upstream `Screen.deinit`; Rust's owned `Vec`s drop their memory, and
    /// the cursor holds no heap state in this incrementally ported body (D11).
    pub fn deinit(self) {}
    /// Upstream `Screen.no_scrollback`: only `max_scrollback_bytes == 0`
    /// triggers it; `null` (unlimited) does not.
    pub fn no_scrollback(&self) -> bool {
        self.pages.opts.max_size == Some(0)
    }
    /// Upstream `Screen.assertIntegrity` (Screen.zig:373). The thin seam
    /// carries only page geometry, so this checks page sizes against their
    /// capacities and keeps the cursor inside the active viewport.
    pub fn assertIntegrity(&self) {
        assert!(!self.pages.pages.is_empty());
        for page in &self.pages.pages {
            assert!(page.size.cols <= page.capacity.cols);
            assert!(page.size.rows <= page.capacity.rows);
            assert_eq!(page.size.rows as usize, page.rows.len());
        }
        let active = self.pages.pages.last().unwrap();
        assert!((self.cursor.x as u32) < active.size.cols as u32 || active.size.cols == 0);
        assert!(self.cursor.y < active.size.rows as u32 || active.size.rows == 0);
    }
    /// Upstream `Screen.memoryUsage` (Screen.zig:420): bytes of every page's
    /// backing store. Sub-allocator counters live in `page::layout`, which
    /// `Page::usage` already delegates to.
    pub fn memoryUsage(&self) -> MemoryUsage {
        let bytes = self.pages.pages.iter().map(|p| p.usage().bytes).sum();
        MemoryUsage { bytes }
    }
    /// Upstream `Screen.reset` (Screen.zig:441): rebuild one viewport page and
    /// zero the cursor (PageList::reset already drops pins and history).
    pub fn reset(&mut self) {
        self.pages.reset();
        self.cursor.x = 0;
        self.cursor.y = 0;
        self.cursor.style = CursorStyle::Block;
    }
    /// Upstream `Screen.clone` (Screen.zig:525) over the thin seam: deep-copy
    /// the page list and cursor. Style/hyperlink/history tables arrive with
    /// the T-0167 widening.
    pub fn clone(&self) -> Result<Screen, crate::page::AllocError> {
        Ok(Screen {
            pages: crate::page::PageList {
                pages: self.pages.pages.clone(),
                opts: self.pages.opts,
                pins: self.pages.pins.clone(),
                ..Default::default()
            },
            cursor: self.cursor,
        })
    }
    /// Upstream `Screen.cursorRight` (Screen.zig:840), narrow-cell path.
    pub fn cursorRight(&mut self, n: crate::page::CellCountInt) {
        let cols = self.pages.opts.cols;
        self.cursor.x = self.cursor.x.saturating_add(n).min(cols.saturating_sub(1));
    }
    /// Upstream `Screen.cursorLeft` (Screen.zig:851).
    pub fn cursorLeft(&mut self, n: crate::page::CellCountInt) {
        self.cursor.x = self.cursor.x.saturating_sub(n);
    }
    /// Upstream `Screen.cursorUp` (Screen.zig:864).
    pub fn cursorUp(&mut self, n: crate::page::CellCountInt) {
        self.cursor.y = self.cursor.y.saturating_sub(n as u32);
    }
    /// Upstream `Screen.cursorDown` (Screen.zig:887).
    pub fn cursorDown(&mut self, n: crate::page::CellCountInt) {
        let rows = self.pages.opts.rows;
        self.cursor.y = self.cursor.y.saturating_add(n as u32).min(rows.saturating_sub(1) as u32);
    }
    /// Upstream `Screen.cursorAbsolute` (Screen.zig:913).
    pub fn cursorAbsolute(&mut self, x: crate::page::CellCountInt, y: crate::page::CellCountInt) {
        self.cursor.x = x.min(self.pages.opts.cols.saturating_sub(1));
        self.cursor.y = (y as u32).min(self.pages.opts.rows.saturating_sub(1) as u32);
    }
    pub fn setAttribute(&mut self, attr: crate::stream::Attribute) {
        todo!()
    }
    pub fn appendGrapheme(&mut self, cp: u32) -> Result<(), crate::page::AllocError> {
        todo!()
    }

    // ---- T-0168 seam widening: declarations only, bodies belong to region cards ----

    /// Upstream `Screen.setAttributes`.
    pub fn setAttributes(&mut self, parser: crate::stream::sgr::SgrParser) {
        todo!()
    }
    /// Upstream `Screen.cursorHorizontalAbsolute` (origin-aware column move).
    pub fn cursorHorizontalAbsolute(&mut self, x: crate::page::CellCountInt) {
        todo!()
    }
    /// Upstream `Screen.dumpStringAlloc`; Rust owns the returned buffer.
    pub fn dumpStringAlloc(&self, alloc: crate::terminal::Allocator) -> Result<String, crate::page::AllocError> {
        todo!()
    }
    /// Upstream `Screen.dumpStringAllocUnwrapped`.
    pub fn dumpStringAllocUnwrapped(
        &self,
        alloc: crate::terminal::Allocator,
    ) -> Result<String, crate::page::AllocError> {
        todo!()
    }
    /// Upstream `Screen.startHyperlink` / `endHyperlink`.
    pub fn startHyperlink(
        &mut self,
        link: Option<body::Hyperlink>,
    ) -> Result<(), body::StartHyperlinkError> {
        todo!()
    }
    pub fn endHyperlink(&mut self) {
        todo!()
    }
    /// Upstream `Page.lookupHyperlink` / `Page.graphemeCount` as seen by Screen.
    pub fn lookupHyperlink(&self, id: u32) -> Option<&body::Hyperlink> {
        todo!()
    }
    pub fn graphemeCount(&self, cell: crate::page::Cell) -> usize {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// 1:1 port of upstream `test "Screen forwards optional scrollback limits"`
    /// (Screen.zig:3947). Same inputs and same three assertions; field reads
    /// become method calls for the Rust seam (`limits()`, `no_scrollback()`).
    #[test]
    fn Screen_forwards_optional_scrollback_limits() {
        let max_lines: usize = 123;
        let s = Screen::init(ScreenOptions {
            cols: 80,
            rows: 24,
            max_scrollback_bytes: None,
            max_scrollback_lines: Some(max_lines),
            kitty_image_storage_limit: 10 * 1000 * 1000,
        })
        .unwrap();

        assert_eq!(usize::MAX, s.pages.limits().bytes.explicit);
        assert_eq!(max_lines, s.pages.limits().lines.explicit);
        assert!(!s.no_scrollback());
        s.deinit();
    }
}
