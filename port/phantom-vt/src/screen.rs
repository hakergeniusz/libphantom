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
// Upstream: src/terminal/snapshot/envelope.zig @ c4b980bff796ec248a395241593779c5bfa08a29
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
pub mod snapshot_checkpoint;
pub mod snapshot_continuation;
pub mod snapshot_envelope;
pub mod snapshot_grid_wire;
pub mod snapshot_history;
pub mod snapshot_hyperlink;
pub mod snapshot_page;
pub mod snapshot_record;
pub mod snapshot_screen;
pub mod snapshot_style;
pub mod snapshot_terminal;
pub mod snapshot_terminal_payload;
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

/// Map an `screen::color::Rgb` (r/g/b bytes) to the `screen::Rgb(u32)` used by
/// the frozen `Palette` seam. The packing is r<<16 | g<<8 | b, the same order
/// as upstream's terminal color word.
fn palette_word(c: color::Rgb) -> Rgb {
    Rgb(((c.r as u32) << 16) | ((c.g as u32) << 8) | (c.b as u32))
}

impl DynamicPalette {
    /// Upstream `DynamicPalette.init`: adopt the supplied 256-entry table.
    pub fn init(def: Palette) -> DynamicPalette {
        DynamicPalette { palette: def }
    }
    /// Upstream `DynamicPalette.set`: overwrite one palette entry.
    pub fn set(&mut self, idx: u8, color: Rgb) {
        self.palette[idx as usize] = color;
    }
    /// Upstream `DynamicPalette.reset`: restore one default color.
    pub fn reset(&mut self, idx: u8) {
        self.palette[idx as usize] = palette_word(color::DEFAULT[idx as usize]);
    }
    /// Upstream `DynamicPalette.resetAll`: restore the full default table.
    pub fn resetAll(&mut self) {
        for (slot, default) in self.palette.iter_mut().zip(color::DEFAULT.iter()) {
            *slot = palette_word(*default);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Style(pub u128);
pub type StyleId = u16;
pub const default_id: StyleId = 0;
/// Sentinel for a released style slot (unreachable by `Style::with_attribute`).
pub const STYLE_TOMBSTONE: u128 = u128::MAX;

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
    /// The visual cursor *shape* (upstream `Screen.Cursor.cursor_style`).
    pub style: CursorStyle,
    /// Upstream `Screen.Cursor.pending_wrap` (the last-column flag, LCF).
    pub pending_wrap: bool,
    /// Upstream `Screen.Cursor.protected`: new prints carry the protected bit.
    pub protected: bool,
    /// Upstream `Screen.Cursor.style`: the concrete active pen. Named `pen`
    /// here because this seam already uses `style` for the cursor shape.
    pub pen: style::Style,
    /// Upstream `Screen.Cursor.style_id`: page-local index of the pen's
    /// interned style (0 = default, matching `style::default_id`).
    pub style_id: StyleId,
    /// Upstream `Screen.Cursor.hyperlink_id` (0 = no active link).
    pub hyperlink_id: u32,
    /// Upstream `Screen.Cursor.semantic_content` (OSC 133 marker).
    pub semantic_content: body::SemanticContent,
    /// Upstream `Screen.Cursor.semantic_content_clear_eol`.
    pub semantic_content_clear_eol: bool,
}

impl Default for Cursor {
    fn default() -> Cursor {
        Cursor {
            x: 0,
            y: 0,
            style: CursorStyle::Block,
            pending_wrap: false,
            protected: false,
            pen: style::Style::empty(),
            style_id: default_id,
            hyperlink_id: 0,
            semantic_content: body::SemanticContent::Output,
            semantic_content_clear_eol: false,
        }
    }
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

/// Upstream Screen.SemanticPrompt.Click (OSC 133 click policy).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SemanticClick {
    #[default]
    None,
    ClickEvents,
    ClLine,
}

/// Upstream Screen.PromptClickMove (Screen.zig:3553).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PromptClickMove {
    pub right: usize,
    pub left: usize,
}

impl PromptClickMove {
    pub const ZERO: PromptClickMove = PromptClickMove { right: 0, left: 0 };
}

pub struct Screen {
    pub pages: crate::page::PageList,
    pub cursor: Cursor,
    /// Upstream `Screen.selection` (Selection.zig): the currently tracked
    /// selection, whose pins are registered with the page list.
    pub selection: Option<Selection>,
    /// Upstream `Screen.semantic_prompt.click` (OSC 133 click policy).
    pub semantic_click: SemanticClick,
    /// Upstream `Screen.protected_mode` (Screen.zig:72). `Off` is the init
    /// default; once ISO/DEC protection is selected, upstream never resets
    /// this field to `.off` (only `Screen.reset` does).
    pub protected_mode: crate::stream::ansi::ProtectedMode,
    /// Upstream `Screen.kitty_images` (Screen.zig:78). Per-screen Kitty
    /// graphics protocol storage: images, placements and the byte ledger.
    pub kitty_images: crate::kitty::graphics_storage::ImageStorage,
}

impl Screen {
    /// Upstream `Screen.init` (Screen.zig:315). Ported for the initialization
    /// path: a single page covering the viewport, a cursor at (0, 0), and the
    /// `no_scrollback` special case. Full pin tracking, Kitty image limits and
    /// page capacity layout remain with the PageList/Screen body cards (D2).
    pub fn init(opts: ScreenOptions) -> Result<Screen, crate::page::AllocError> {
        // Upstream Screen.init builds the page list through PageList.init;
        // D2 uses the owned Vec/pool model directly so cells, rows and the
        // pin model are all initialized together.
        let pages = crate::page::PageList::init(crate::page::PageListOptions {
            cols: opts.cols,
            rows: opts.rows,
            max_size: opts.max_scrollback_bytes,
            max_lines: opts.max_scrollback_lines,
        })?;
        // Upstream `Screen.init` (Screen.zig:348-356) installs the configured
        // byte limit on the fresh storage. The loading-medium limits remain
        // `Limits::direct()` until the `ScreenOptions` loading-limits seam lands.
        let mut kitty_images = crate::kitty::graphics_storage::ImageStorage::default();
        kitty_images.set_limit(opts.kitty_image_storage_limit);
        Ok(Screen {
            pages,
            cursor: Cursor { x: 0, y: 0, style: CursorStyle::Block, pending_wrap: false, ..Default::default() },
            selection: None,
            semantic_click: SemanticClick::None,
            protected_mode: crate::stream::ansi::ProtectedMode::Off,
            kitty_images,
        })
    }
    /// Upstream `Screen.deinit`; Rust's owned `Vec`s drop their memory, and
    /// the cursor holds no heap state in this incrementally ported body (D11).
    /// Dropping `kitty_images` releases every image and placement (upstream
    /// `ImageStorage.deinit`).
    pub fn deinit(self) {}
    /// Upstream `Screen.no_scrollback`: only `max_scrollback_bytes == 0`
    /// triggers it; `null` (unlimited) does not.
    pub fn no_scrollback(&self) -> bool {
        self.pages.opts.max_size == Some(0)
    }
    /// Upstream `kitty_images.markDirty()` call sites (Screen.zig:479, 989,
    /// 1699, 1775, 1805, 1818, 2223; Terminal.zig:534, 549, 3074, 3455,
    /// 3748, 3934). The Rust scroll/resize bodies live in
    /// `terminal::function_cluster`, so they forward through this thin
    /// helper. Translation only: no new image protocol behavior.
    pub fn mark_kitty_dirty(&mut self) {
        self.kitty_images.mark_dirty();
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
        // Upstream resets the cursor pen along with the page list; the fresh
        // page carries an empty style table, so the pen returns to default.
        self.cursor.pen = style::Style::empty();
        self.cursor.style_id = default_id;
        self.cursor.protected = false;
        self.protected_mode = crate::stream::ansi::ProtectedMode::Off;
        self.cursor.hyperlink_id = 0;
        self.cursor.semantic_content = body::SemanticContent::Output;
        self.cursor.semantic_content_clear_eol = false;
        self.selection = None;
        // Upstream `Screen.reset` (Screen.zig:464-480): rebuild the storage,
        // carrying over the dirty counter, loading limits and byte limit so a
        // renderer that saw the old storage observes a changed counter.
        let image_limits = self.kitty_images.image_limits.clone();
        let total_limit = self.kitty_images.total_limit;
        let dirty = self.kitty_images.dirty;
        self.kitty_images = crate::kitty::graphics_storage::ImageStorage {
            dirty,
            image_limits,
            total_limit,
            ..crate::kitty::graphics_storage::ImageStorage::default()
        };
        self.kitty_images.mark_dirty();
    }
    /// Upstream `Screen.clone` (Screen.zig:525) over the thin seam: deep-copy
    /// the page list and cursor. Style/hyperlink/history tables arrive with
    /// the T-0167 widening. Upstream's cloned `Screen` omits `kitty_images`,
    /// so the clone starts with a fresh default storage.
    pub fn clone(&self) -> Result<Screen, crate::page::AllocError> {
        Ok(Screen {
            pages: crate::page::PageList {
                pages: self.pages.pages.clone(),
                opts: self.pages.opts,
                pins: self.pages.pins.clone(),
                ..Default::default()
            },
            cursor: self.cursor,
            // Upstream clone copies the semantic click policy but not the
            // tracked selection (its pins belong to the source page list).
            selection: None,
            semantic_click: self.semantic_click,
            // Upstream `Screen.clone` (Screen.zig:525) starts with the
            // default protection mode rather than copying it.
            protected_mode: crate::stream::ansi::ProtectedMode::Off,
            kitty_images: crate::kitty::graphics_storage::ImageStorage::default(),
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
    /// Map an already-parsed SGR attribute onto the style-side attribute the
    /// interner understands (upstream `style.zig` consumes `sgr.Attribute`).
    fn sgr_attr(attr: &crate::stream::sgr::Attribute) -> style::Attribute {
        use crate::stream::sgr::Attribute as A;
        let rgb = |c: crate::stream::sgr::Rgb| color::Rgb { r: c.r, g: c.g, b: c.b };
        match attr {
            A::Unset => style::Attribute::Unset,
            A::Unknown(_) => style::Attribute::Unknown,
            A::Bold => style::Attribute::Bold,
            A::ResetBold => style::Attribute::ResetBold,
            A::Faint => style::Attribute::Faint,
            A::Italic => style::Attribute::Italic,
            A::ResetItalic => style::Attribute::ResetItalic,
            A::Underline(u) => style::Attribute::Underline(match u {
                crate::stream::sgr::Underline::None => style::Underline::None,
                crate::stream::sgr::Underline::Single => style::Underline::Single,
                crate::stream::sgr::Underline::Double => style::Underline::Double,
                crate::stream::sgr::Underline::Curly => style::Underline::Curly,
                crate::stream::sgr::Underline::Dotted => style::Underline::Dotted,
                crate::stream::sgr::Underline::Dashed => style::Underline::Dashed,
            }),
            A::UnderlineColor(c) => style::Attribute::UnderlineColor(rgb(*c)),
            A::Underline256(v) => style::Attribute::UnderlineColor256(*v),
            A::ResetUnderlineColor => style::Attribute::ResetUnderlineColor,
            A::Overline => style::Attribute::Overline,
            A::ResetOverline => style::Attribute::ResetOverline,
            A::Blink => style::Attribute::Blink,
            A::ResetBlink => style::Attribute::ResetBlink,
            A::Inverse => style::Attribute::Inverse,
            A::ResetInverse => style::Attribute::ResetInverse,
            A::Invisible => style::Attribute::Invisible,
            A::ResetInvisible => style::Attribute::ResetInvisible,
            A::Strikethrough => style::Attribute::Strikethrough,
            A::ResetStrikethrough => style::Attribute::ResetStrikethrough,
            A::DirectColorFg(c) => style::Attribute::DirectColorFg(rgb(*c)),
            A::DirectColorBg(c) => style::Attribute::DirectColorBg(rgb(*c)),
            A::Fg8(c) => style::Attribute::Fg8(*c as u8),
            A::Bg8(c) => style::Attribute::Bg8(*c as u8),
            A::BrightFg8(c) => style::Attribute::Fg8Bright(*c as u8),
            A::BrightBg8(c) => style::Attribute::Bg8Bright(*c as u8),
            A::Fg256(v) => style::Attribute::Fg256(*v),
            A::Bg256(v) => style::Attribute::Bg256(*v),
            A::ResetFg => style::Attribute::ResetFg,
            A::ResetBg => style::Attribute::ResetBg,
        }
    }

    /// Upstream `Screen.manualStyleUpdate` / `RefCountedSet.release` for the
    /// style table (Screen.zig:2491-2572). A released style that no cell still
    /// references is tombstoned instead of removed, so higher cell IDs keep
    /// pointing at their original slot (upstream never renumbers IDs).
    fn release_pending_style(&mut self, id: StyleId) {
        if id == default_id {
            return;
        }
        let Some(page) = self.pages.pages.last_mut() else { return };
        // The pen lives on `Cursor.style_id`, not on a cell, so only printed
        // (non-blank) cells keep a released style alive.
        if page
            .cells
            .iter()
            .any(|cell| cell.codepoint() != 0 && cell.styleId() == id)
        {
            return;
        }
        if let Some(slot) = page.styles.items.get_mut(id as usize) {
            *slot = Style(STYLE_TOMBSTONE);
        }
    }

    /// Upstream `Screen.commitStyle` (Screen.zig:2451): the concrete pen lives
    /// on the cursor (`Cursor.style`, called `pen` on this seam) and is
    /// interned once per SGR sequence. `old` is the pen before the sequence;
    /// when it is unchanged the table is left alone (upstream's early return).
    fn commit_pending_style(&mut self, old: style::Style) {
        if self.cursor.pen.eql(old) {
            return;
        }
        let old_id = self.cursor.style_id;
        self.release_pending_style(old_id);
        self.cursor.style_id = default_id;
        if self.cursor.pen.is_default() {
            return;
        }
        let bits = self.cursor.pen.bits();
        let Some(page) = self.pages.pages.last_mut() else { return };
        if page.styles.items.is_empty() {
            // Upstream reserves style ID 0 for the default style.
            page.styles.items.push(Style(0));
        }
        let slots = &mut page.styles.items;
        let reused = slots
            .iter()
            .position(|s| s.0 == bits)
            .or_else(|| slots.iter().position(|s| s.0 == STYLE_TOMBSTONE));
        self.cursor.style_id = match reused {
            Some(i) => {
                slots[i] = Style(bits);
                i as StyleId
            }
            None => {
                slots.push(Style(bits));
                (slots.len() - 1) as StyleId
            }
        };
    }

    /// Upstream `Screen.setAttribute`.
    pub fn setAttribute(&mut self, attr: crate::stream::Attribute) {
        let old = self.cursor.pen;
        self.cursor.pen = old.with_attribute(Self::sgr_attr(&attr));
        self.commit_pending_style(old);
    }

    /// Upstream `Screen.appendGrapheme`: append a codepoint to the cell under
    /// the cursor using the widened `Page` grapheme table.
    pub fn appendGrapheme(&mut self, cp: u32) -> Result<(), crate::page::AllocError> {
        let y = self.cursor.y as usize;
        let x = self.cursor.x as usize;
        let Some(page) = self.pages.pages.last_mut() else { return Ok(()) };
        if y >= page.rows.len() {
            return Ok(());
        }
        let idx = y * page.size.cols as usize + x;
        if idx >= page.cells.len() {
            return Ok(());
        }
        let mut row = page.rows[y];
        let mut cell = page.cells[idx];
        page.appendGrapheme(&mut row, &mut cell, cp).map_err(|_| crate::page::AllocError::OutOfMemory)?;
        page.rows[y] = row;
        page.cells[idx] = cell;
        Ok(())
    }

    /// Upstream `Screen.setAttributes`: apply every SGR parameter in order,
    /// then intern the resulting pen once (Screen.zig:2430-2438).
    pub fn setAttributes(&mut self, mut parser: crate::stream::sgr::SgrParser) {
        let old = self.cursor.pen;
        let mut pen = old;
        while let Some(attr) = parser.next() {
            pen = pen.with_attribute(Self::sgr_attr(&attr));
        }
        self.cursor.pen = pen;
        self.commit_pending_style(old);
    }

    /// Upstream `Screen.cursorHorizontalAbsolute`: origin-aware column move,
    /// clamped to the active page width.
    pub fn cursorHorizontalAbsolute(&mut self, x: crate::page::CellCountInt) {
        let cols = self.pages.pages.last().map_or(self.pages.opts.cols, |p| p.size.cols);
        self.cursor.x = x.min(cols.saturating_sub(1));
    }

    /// Upstream `Screen.dumpStringAlloc` over the whole screen. Rust owns the
    /// returned buffer, so the allocator argument is unused (D11).
    pub fn dumpStringAlloc(&self, _alloc: crate::terminal::Allocator) -> Result<String, crate::page::AllocError> {
        Ok(self.dump(false))
    }

    /// Upstream `Screen.dumpStringAllocUnwrapped`: skip soft-wrap joins.
    pub fn dumpStringAllocUnwrapped(
        &self,
        _alloc: crate::terminal::Allocator,
    ) -> Result<String, crate::page::AllocError> {
        Ok(self.dump(true))
    }

    /// Render the owned cell grid as text. Blank cells become spaces, trailing
    /// blank cells/rows are trimmed, and soft wraps optionally suppress the
    /// newline (upstream `dumpString`).
    fn dump(&self, unwrapped: bool) -> String {
        let mut lines: Vec<String> = Vec::new();
        let mut continuation: Vec<bool> = Vec::new();
        for page in &self.pages.pages {
            for (ri, row) in page.rows.iter().enumerate() {
                let start = ri * page.size.cols as usize;
                if start.saturating_add(page.size.cols as usize) > page.cells.len() {
                    continue;
                }
                let cells = &page.cells[start..start + page.size.cols as usize];
                let last = cells.iter().rposition(|c| c.codepoint() != 0).map_or(0, |p| p + 1);
                let mut text = String::new();
                for cell in &cells[..last] {
                    let cp = cell.codepoint();
                    text.push(if cp == 0 { ' ' } else { char::from_u32(cp).unwrap_or('\u{fffd}') });
                }
                lines.push(text);
                continuation.push(row.wrapContinuation());
            }
        }
        while lines.last().is_some_and(|l| l.is_empty()) {
            lines.pop();
            continuation.pop();
        }
        let mut out = String::new();
        for (i, line) in lines.iter().enumerate() {
            if i > 0 && !(unwrapped && continuation[i]) { out.push('\n'); }
            out.push_str(line);
        }
        out
    }


    /// Upstream `Screen.startHyperlink` (Screen.zig:2739/2794): intern the
    /// URI and record the active link on the cursor. It does NOT mark the
    /// cell under the cursor; only `Terminal.writeCell` stamps the link onto
    /// cells that are actually printed.
    pub fn startHyperlink(
        &mut self,
        link: Option<body::Hyperlink>,
    ) -> Result<(), body::StartHyperlinkError> {
        let Some(link) = link else { return Ok(()) };
        let uri = link.uri.clone();
        let y = self.cursor.y as usize;
        let x = self.cursor.x as usize;
        let Some(page) = self.pages.pages.last_mut() else { return Ok(()) };
        // Upstream `cursor.page_cell` always exists; the Rust page grid is
        // lazily allocated, so materialize it before marking the link cell.
        let need = page.size.rows as usize * page.size.cols as usize;
        if page.cells.len() < need {
            page.cells.resize(need, crate::page::Cell(0));
        }
        if page.rows.len() < page.size.rows as usize {
            page.rows.resize(page.size.rows as usize, crate::page::Row(0));
        }
        if y >= page.rows.len() {
            return Ok(());
        }
        let idx = y * page.size.cols as usize + x;
        if idx >= page.cells.len() {
            return Ok(());
        }
        // Intern into a detached cell: upstream `startHyperlinkOnce` only
        // inserts into the page's link set and saves the id on the cursor.
        let mut active = crate::page::Cell(0);
        page.insertHyperlink(&mut active, &uri)
            .map_err(|_| body::StartHyperlinkError::OutOfMemory)?;
        self.cursor.hyperlink_id = active.hyperlinkId();
        Ok(())
    }

    /// Upstream `Screen.endHyperlink` (Screen.zig:2820): drop the cursor's
    /// active link only. Cells already carrying the link keep it; future
    /// writes clear it through `Terminal.writeCell`.
    pub fn endHyperlink(&mut self) {
        self.cursor.hyperlink_id = 0;
    }

    /// Upstream `Page.lookupHyperlink` as seen by Screen (B1 seam, T-0181).
    /// The return type now names the type the page actually stores
    /// (`snapshot_hyperlink::Hyperlink`) instead of the unrelated
    /// `body::Hyperlink`, so a real borrow reaches the caller. IDs are
    /// one-based (id 0 means no link), matching `Page::insertHyperlink`.
    pub fn lookupHyperlink(&self, id: u32) -> Option<&snapshot_hyperlink::Hyperlink> {
        if id == 0 {
            return None;
        }
        let page = self.pages.pages.last()?;
        page.hyperlink_set.items.get(id as usize - 1)
    }

    /// Upstream `Page.graphemeCount`: number of codepoints in the grapheme
    /// attached to this cell.
    pub fn graphemeCount(&self, cell: crate::page::Cell) -> usize {
        if !cell.hasGrapheme() {
            return 0;
        }
        let Some(page) = self.pages.pages.last() else { return 0 };
        let base = page.cells.as_ptr() as usize;
        let at = &cell as *const crate::page::Cell as usize;
        if at < base || at - base >= page.cells.len() * std::mem::size_of::<crate::page::Cell>() {
            return 0;
        }
        let key = (at - base) / std::mem::size_of::<crate::page::Cell>();
        page.grapheme_map.entries.iter().find(|(k, _)| *k == key).map_or(1, |(_, cps)| cps.len())
    }
}

// ---- Selection.zig / SelectionGesture.zig ----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

#[derive(Debug, Clone, Copy)]
pub struct Selection {
    pub bounds: SelectionBounds,
    /// Upstream `Selection.rect` (Selection.zig): a rectangle selection
    /// covers the Cartesian product of the two columns across every row in
    /// the pin range. (B1 seam, T-0181.)
    pub rect: bool,
}

impl Selection {
    /// Upstream `Selection.init(start, end, rect)` (Selection.zig). The
    /// rectangle flag is now a real field instead of being discarded.
    pub fn init(start: crate::page::Pin, end: crate::page::Pin, rect: bool) -> Selection {
        Selection { bounds: SelectionBounds::Range { start, end }, rect }
    }
    pub fn eql(self, other: Selection) -> bool {
        self.bounds == other.bounds && self.rect == other.rect
    }
    pub fn start(self) -> crate::page::Pin {
        match self.bounds {
            SelectionBounds::Pin(p) => p,
            SelectionBounds::Range { start, .. } => start,
        }
    }
    pub fn end(self) -> crate::page::Pin {
        match self.bounds {
            SelectionBounds::Pin(p) => p,
            SelectionBounds::Range { end, .. } => end,
        }
    }
    /// Upstream `Selection.order`: a screen-order compare of the two pins.
    /// The lexicographic `(node, y, x)` order matches upstream's
    /// page-major/row-major/column-major pin ordering.
    pub fn order(self, _s: &Screen) -> Order {
        let (start, end) = match self.bounds {
            SelectionBounds::Pin(p) => (p, p),
            SelectionBounds::Range { start, end } => (start, end),
        };
        let key = |p: crate::page::Pin| (p.node, p.y, p.x);
        if key(start) <= key(end) { Order::Forward } else { Order::Reverse }
    }
    /// Upstream `Selection.contains`: inclusive range containment in screen
    /// order, or exact-pin equality for a point selection. A rectangle
    /// selection (upstream `Selection.contains` rectangle short-circuit)
    /// instead checks the row and column bounds independently.
    pub fn contains(self, _s: &Screen, pin: crate::page::Pin) -> bool {
        let key = |p: crate::page::Pin| (p.node, p.y, p.x);
        match self.bounds {
            SelectionBounds::Pin(p) => key(p) == key(pin),
            SelectionBounds::Range { start, end } => {
                if self.rect {
                    let (lo, hi) = if key(start) <= key(end) { (start, end) } else { (end, start) };
                    return pin.y >= lo.y && pin.y <= hi.y && pin.x >= lo.x && pin.x <= hi.x;
                }
                let (lo, hi) = if key(start) <= key(end) { (start, end) } else { (end, start) };
                key(lo) <= key(pin) && key(pin) <= key(hi)
            }
        }
    }
}

pub struct SelectionGesture {
    pub selection: Option<Selection>,
}

impl SelectionGesture {
    pub fn init() -> SelectionGesture {
        SelectionGesture { selection: None }
    }
    pub fn reset(&mut self) {
        self.selection = None;
    }
}

// ---- search/ ----

pub struct ScreenSearch {
    pub needle: Vec<u8>,
    /// B1 seam (T-0181): the byte offset just past the previous match. Upstream
    /// `ScreenSearch` keeps a selected-match cursor; the frozen seam can only
    /// express a byte cursor over the dumped text, which is enough to make
    /// successive `next()` calls advance instead of restarting.
    pub cursor: usize,
}

impl ScreenSearch {
    pub fn init(needle: &[u8]) -> ScreenSearch {
        ScreenSearch { needle: needle.to_vec(), cursor: 0 }
    }
    /// Restart a search from the beginning of the screen.
    pub fn reset(&mut self) {
        self.cursor = 0;
    }
    /// Upstream `ScreenSearch.next`: find the next byte-substring match in the
    /// screen text and return a pin range. The B1 stateful cursor advances
    /// past each returned match; when the end is reached the cursor wraps to
    /// zero so the next call finds the first match again. Full grapheme-aware
    /// search (highlights, tracked pins, active/history state machine) stays
    /// in the search-body card; this is the byte search the frozen seam can
    /// express.
    pub fn next(&mut self, screen: &Screen) -> Option<Selection> {
        if self.needle.is_empty() {
            return None;
        }
        let text = screen.dump(false);
        let bytes = text.as_bytes();
        let start = self.cursor.min(bytes.len());
        let found = bytes[start..]
            .windows(self.needle.len())
            .position(|w| w == self.needle.as_slice())?;
        let start_offset = start + found;
        self.cursor = (start_offset + self.needle.len()).min(bytes.len());
        if self.cursor >= bytes.len() {
            self.cursor = 0;
        }
        // Resolve the two offsets to stable pins on the active page.
        let cols = screen.pages.opts.cols.max(1) as usize;
        let to_pin = |offset: usize| crate::page::Pin {
            node: 0,
            y: (offset / cols).min(u16::MAX as usize) as crate::page::CellCountInt,
            x: (offset % cols).min(u16::MAX as usize) as crate::page::CellCountInt,
            serial: 1,
            garbage: false,
        };
        Some(Selection::init(
            to_pin(start_offset),
            to_pin(start_offset + self.needle.len().min(u16::MAX as usize)),
            false,
        ))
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
    /// B1 seam (T-0181): upstream `RenderState` caches one word per visible
    /// row so it can detect which rows changed between redraws. The frozen
    /// seam had no row cache; this Vec is the portable stand-in.
    pub row_cache: Vec<u64>,
    /// B1 seam (T-0181): the viewport's first visible row, captured from the
    /// PageList scrollbar during `update` so `viewportStart` can answer
    /// without a retained screen borrow.
    pub viewport_offset: usize,
    /// Whether a redraw is currently in progress (`beginUpdate`/`endUpdate`).
    pub updating: bool,
}

impl Default for RenderState {
    fn default() -> Self {
        RenderState {
            rows: 0,
            cols: 0,
            colors: RenderColors { palette: [Rgb(0); 256] },
            cursor: RenderCursor { x: 0, y: 0 },
            row_cache: Vec::new(),
            viewport_offset: 0,
            updating: false,
        }
    }
}

impl RenderState {
    /// Upstream `RenderState.deinit`: Rust owns the row storage, so dropping
    /// the cache is enough (D11).
    pub fn deinit(&mut self) {
        self.row_cache.clear();
    }
    /// Upstream `RenderState.update`: adopt the current screen geometry,
    /// cursor, scrollbar offset, and row-dirty cache.
    pub fn update(&mut self, screen: &Screen) -> Result<(), crate::page::AllocError> {
        self.rows = screen.pages.opts.rows;
        self.cols = screen.pages.opts.cols;
        self.cursor.x = screen.cursor.x;
        self.cursor.y = screen.cursor.y as u16;
        self.viewport_offset = screen.pages.scrollbar().offset;
        self.row_cache.clear();
        for page in &screen.pages.pages {
            for row in &page.rows {
                self.row_cache.push(row.0);
            }
        }
        Ok(())
    }
    /// Upstream `beginUpdate`: mark the start of a redraw.
    pub fn beginUpdate(&mut self) {
        self.updating = true;
    }
    /// Upstream `endUpdate`: commit the redraw.
    pub fn endUpdate(&mut self) {
        self.updating = false;
    }
    /// Upstream `clean`: drop cached rows.
    pub fn clean(&mut self) {
        self.row_cache.clear();
    }
    /// Upstream `viewportStart`: first visible screen row, captured by the
    /// most recent `update` from the PageList scrollbar offset.
    pub fn viewportStart(&self) -> usize {
        self.viewport_offset
    }
}

impl Screen {
    /// Resolve a screen coordinate to the upstream pin form used by
    /// selections (D2: node index plus row/column).
    pub fn screen_pin(&self, x: u16, y: u32) -> Option<crate::page::Pin> {
        self.pages.pool.pin(x, y.min(u16::MAX as u32) as u16)
    }

    /// Upstream pin(.active) resolution: active coordinates start at the
    /// first visible row, not at the top of scrollback.
    pub fn active_pin(&self, x: u16, y: u32) -> Option<crate::page::Pin> {
        let active_top = self.pages.total_rows.saturating_sub(self.pages.opts.rows as usize);
        let absolute = active_top.saturating_add(y as usize);
        let mut remaining = absolute;
        for (node, page) in self.pages.pages.iter().enumerate() {
            let rows = page.size.rows as usize;
            if remaining < rows {
                return Some(crate::page::Pin {
                    node,
                    y: remaining as crate::page::CellCountInt,
                    x,
                    serial: self.pages.pool.nodes.get(node).map_or(0, |n| n.serial),
                    garbage: false,
                });
            }
            remaining -= rows;
        }
        None
    }

    /// Absolute row/column of a pin in the whole scrollback.
    fn pin_screen_coord(&self, pin: crate::page::Pin) -> (usize, usize) {
        let row: usize = self.pages.pages[..pin.node.min(self.pages.pages.len())]
            .iter()
            .map(|p| p.size.rows as usize)
            .sum::<usize>()
            .saturating_add(pin.y as usize);
        (row, pin.x as usize)
    }

    /// Fetch the codepoint at an absolute screen row/column.
    fn screen_cell(&self, row: usize, col: usize) -> u32 {
        let mut remaining = row;
        for page in &self.pages.pages {
            let rows = page.size.rows as usize;
            if remaining < rows {
                let cols = page.size.cols as usize;
                if col >= cols { return 0; }
                let idx = remaining * cols + col;
                return page.cells.get(idx).map_or(0, |c| c.codepoint());
            }
            remaining -= rows;
        }
        0
    }

    /// Upstream Screen.selectionString (Screen.zig:10954). Rust owns the
    /// returned string, so the allocator argument is not needed.
    pub fn selectionString(&self, sel: &Selection, trim: bool) -> String {
        let (a_row, a_x) = self.pin_screen_coord(sel.start());
        let (b_row, b_x) = self.pin_screen_coord(sel.end());
        let (first, last) = if (a_row, a_x) <= (b_row, b_x) {
            ((a_row, a_x), (b_row, b_x))
        } else {
            ((b_row, b_x), (a_row, a_x))
        };
        let mut lines: Vec<String> = Vec::new();
        for row in first.0..=last.0 {
            let cols = self.pages.opts.cols as usize;
            let xs: std::ops::Range<usize> = if sel.rect {
                first.1.min(last.1)..last.1.max(first.1) + 1
            } else if row == first.0 && row == last.0 {
                first.1..last.1 + 1
            } else if row == first.0 {
                first.1..cols
            } else if row == last.0 {
                0..last.1 + 1
            } else {
                0..cols
            };
            let mut line = String::new();
            for x in xs {
                let cp = self.screen_cell(row, x);
                line.push(if cp == 0 { ' ' } else { char::from_u32(cp).unwrap_or(' ') });
            }
            if trim {
                while line.ends_with(' ') { line.pop(); }
            } else if line.chars().all(|c| c == ' ') {
                // Upstream emits an empty line for an entirely blank row
                // even when trimming is disabled.
                line.clear();
            }
            lines.push(line);
        }
        while lines.first().is_some_and(|l| l.is_empty()) { lines.remove(0); }
        while lines.last().is_some_and(|l| l.is_empty()) { lines.pop(); }
        lines.join("\n")
    }

    /// Upstream Screen.selectAll (Screen.zig:9551): the tight bounding
    /// selection around every written cell on the screen.
    pub fn selectAll(&self) -> Option<Selection> {
        let mut first = None;
        let mut last = None;
        let mut row = 0usize;
        for page in &self.pages.pages {
            for r in 0..page.size.rows as usize {
                let cols = page.size.cols as usize;
                for x in 0..cols {
                    let cp = page.cells.get(r * cols + x).map_or(0, |c| c.codepoint());
                    if cp != 0 {
                        if first.is_none() { first = Some((row, x)); }
                        last = Some((row, x));
                    }
                }
                row += 1;
            }
        }
        let (start_row, start_x) = first?;
        let (end_row, end_x) = last?;
        Some(Selection::init(
            self.screen_pin(start_x as u16, start_row as u32)?,
            self.screen_pin(end_x as u16, end_row as u32)?,
            false,
        ))
    }

    /// Upstream Screen.selectLine (Screen.zig:9588): the written extent of
    /// the row containing pin, including internal spaces.
    pub fn selectLine(&self, pin: crate::page::Pin) -> Option<Selection> {
        let (row, _) = self.pin_screen_coord(pin);
        let cols = self.pages.opts.cols as usize;
        let mut first = None;
        let mut last = None;
        for x in 0..cols {
            if self.screen_cell(row, x) != 0 {
                if first.is_none() { first = Some(x); }
                last = Some(x);
            }
        }
        let start_x = first? as u16;
        let end_x = last? as u16;
        Some(Selection::init(
            self.screen_pin(start_x, row as u32)?,
            self.screen_pin(end_x, row as u32)?,
            false,
        ))
    }


    /// Upstream Screen.clearRows (Screen.zig:4649): clear every cell in the
    /// active area and reset row metadata, leaving scrollback untouched.
    pub fn clearRows(&mut self) {
        let active_top = self.pages.total_rows.saturating_sub(self.pages.opts.rows as usize);
        let mut cursor = 0usize;
        for page in &mut self.pages.pages {
            let rows = page.size.rows as usize;
            let cols = page.size.cols as usize;
            for r in 0..rows {
                if cursor + r >= active_top {
                    page.resetRow(r);
                    page.styles.items.clear();
                    page.hyperlink_map.entries.clear();
                    for x in 0..cols {
                        page.cells[r * cols + x] = crate::page::Cell(0);
                    }
                }
            }
            cursor += rows;
        }
    }

    /// Upstream Screen.eraseHistory (Screen.zig:4769).
    pub fn eraseHistory(&mut self) {
        self.pages.erase_history();
    }

    /// Upstream Screen.eraseActive (Screen.zig:4839).
    pub fn eraseActive(&mut self, n: usize) {
        self.pages.erase_active(n);
    }

    /// Upstream Screen.promptClickMove (Screen.zig:3562). OSC 133 line-click
    /// mode counts only input cells between the cursor and the clicked cell.
    pub fn promptClickMove(&self, click: crate::page::Pin) -> PromptClickMove {
        if self.semantic_click != SemanticClick::ClLine { return PromptClickMove::ZERO; }
        let cursor_pin = self.active_pin(self.cursor.x, self.cursor.y).unwrap_or(click);
        let (crow, cx) = self.pin_screen_coord(cursor_pin);
        let (krow, kx) = self.pin_screen_coord(click);
        let semantic_at = |row: usize, x: usize| -> body::SemanticContent {
            let mut remaining = row;
            for page in &self.pages.pages {
                let rows = page.size.rows as usize;
                if remaining < rows {
                    let cols = page.size.cols as usize;
                    if x >= cols { return body::SemanticContent::Output; }
                    return Self::cell_semantic(page.cells[remaining * cols + x].semanticContent());
                }
                remaining -= rows;
            }
            body::SemanticContent::Output
        };
        let row_wrap = |row: usize| -> bool {
            let mut remaining = row;
            for page in &self.pages.pages {
                let rows = page.size.rows as usize;
                if remaining < rows { return page.rows[remaining].wrap(); }
                remaining -= rows;
            }
            false
        };
        let cols = self.pages.opts.cols as usize;
        let row_end = |row: usize| -> usize { cols };
        let is_input = |row: usize, x: usize| semantic_at(row, x) == body::SemanticContent::Input;
        if !is_input(crow, cx) { return PromptClickMove::ZERO; }
        if crow == krow {
            if kx == cx { return PromptClickMove::ZERO; }
            if kx > cx {
                let last_input = (0..cols).filter(|x| is_input(crow, *x)).next_back().unwrap_or(cx);
                let (from, to) = if kx > last_input { (cx, last_input) } else { (cx + 1, kx) };
                let right = (from..=to).filter(|x| is_input(crow, *x)).count();
                PromptClickMove { right, left: 0 }
            } else {
                let left = (kx..cx).filter(|x| is_input(crow, *x)).count();
                PromptClickMove { right: 0, left }
            }
        } else if krow > crow {
            // A click below the cursor is clamped to the end of the logical
            // line unless every row up to the click is soft-wrapped.
            let connected = (crow..krow).all(|r| row_wrap(r));
            if !connected {
                let last_input = (0..cols).filter(|x| is_input(crow, *x)).next_back().unwrap_or(cx);
                return PromptClickMove { right: (cx..=last_input).filter(|x| is_input(crow, *x)).count(), left: 0 };
            }
            let mut right = 0usize;
            right += ((cx + 1)..row_end(crow)).filter(|x| is_input(crow, *x)).count();
            for row in (crow + 1)..krow {
                right += (0..row_end(row)).filter(|x| is_input(row, *x)).count();
            }
            right += (0..=kx).filter(|x| is_input(krow, *x)).count();
            PromptClickMove { right, left: 0 }
        } else {
            let connected = (krow..crow).all(|r| row_wrap(r));
            if !connected {
                return PromptClickMove { right: 0, left: (0..cx).filter(|x| is_input(crow, *x)).count() };
            }
            let mut left = 0usize;
            left += (0..cx).filter(|x| is_input(crow, *x)).count();
            for row in (krow + 1)..crow {
                left += (0..row_end(row)).filter(|x| is_input(row, *x)).count();
            }
            left += (kx..row_end(krow)).filter(|x| is_input(krow, *x)).count();
            PromptClickMove { right: 0, left }
        }
    }


    /// Map the page cell semantic tag onto the Screen body enum.
    fn cell_semantic(sc: crate::page::cell::SemanticContent) -> body::SemanticContent {
        match sc {
            crate::page::cell::SemanticContent::Output => body::SemanticContent::Output,
            crate::page::cell::SemanticContent::Prompt => body::SemanticContent::Prompt,
            crate::page::cell::SemanticContent::Input => body::SemanticContent::Input,
        }
    }

    /// Semantic content of a cell at an absolute screen row/column.
    fn screen_cell_semantic(&self, row: usize, col: usize) -> body::SemanticContent {
        let mut remaining = row;
        for page in &self.pages.pages {
            let rows = page.size.rows as usize;
            if remaining < rows {
                let cols = page.size.cols as usize;
                if col >= cols { return body::SemanticContent::Output; }
                let idx = remaining * cols + col;
                return page.cells.get(idx).map_or(body::SemanticContent::Output, |c| Self::cell_semantic(c.semanticContent()));
            }
            remaining -= rows;
        }
        body::SemanticContent::Output
    }

    /// Upstream Screen.cursorScrollRegionUp (Screen.zig:5501) for a region
    /// whose top row is row zero and whose bottom is the current cursor row.
    /// Rows move up by n; the recycled bottom rows are reset to default
    /// metadata, and tracked pins move with their rows.
    pub fn cursorScrollRegionUp(&mut self, limit: crate::page::CellCountInt) -> Result<(), crate::page::AllocError> {
        let bottom = self.cursor.y as usize;
        let top = bottom.saturating_sub(limit as usize);
        if top == bottom { return Ok(()); }
        let node = self.pages.pages.len().saturating_sub(1);
        let cols = self.pages.pages[node].size.cols as usize;
        let saved: Vec<(crate::page::Row, Vec<crate::page::Cell>)> = (top..=bottom)
            .map(|y| {
                let row = self.pages.pages[node].rows[y];
                let cells = self.pages.pages[node].cells[y * cols..(y + 1) * cols].to_vec();
                (row, cells)
            })
            .collect();
        for y in top..bottom {
            let (row, cells) = &saved[y + 1 - top];
            self.pages.pages[node].rows[y] = *row;
            self.pages.pages[node].cells[y * cols..(y + 1) * cols].copy_from_slice(cells);
        }
        self.pages.pages[node].resetRow(bottom);
        // Upstream releases styles whose only user was an erased row.
        {
            let page = &mut self.pages.pages[node];
            let referenced: Vec<u16> = page.cells.iter()
                .filter(|cell| cell.codepoint() != 0)
                .map(|cell| cell.styleId())
                .collect();
            for (i, slot) in page.styles.items.iter_mut().enumerate() {
                if i != 0 && slot.0 != 0 && slot.0 != STYLE_TOMBSTONE
                    && !referenced.iter().any(|id| *id as usize == i)
                {
                    *slot = Style(STYLE_TOMBSTONE);
                }
            }
        }
        let _ = self.pages.pool.invalidate_node_layout(node);
        for pin in self.pages.pins.iter_mut() {
            if pin.node != node { continue; }
            let y = pin.y as usize;
            if y > top && y <= bottom {
                pin.y = (y - 1) as crate::page::CellCountInt;
            } else if y == top {
                pin.y = bottom as crate::page::CellCountInt;
            }
            pin.serial = self.pages.pool.nodes[node].serial;
        }
        if let Some(sel) = self.selection.as_mut() {
            let a = sel.start();
            let b = sel.end();
            let shift = |p: crate::page::Pin| -> crate::page::Pin {
                if p.node != node { return p; }
                let y = p.y as usize;
                if y > top && y <= bottom {
                    crate::page::Pin { y: (y - 1) as crate::page::CellCountInt, ..p }
                } else if y == top {
                    crate::page::Pin { y: bottom as crate::page::CellCountInt, ..p }
                } else { p }
            };
            *sel = Selection::init(shift(a), shift(b), sel.rect);
        }
        Ok(())
    }


    /// Upstream Screen.select (Selection.zig): replace the tracked selection,
    /// untracking the previous pins rather than leaking them.
    pub fn select(&mut self, sel: Selection) {
        if let Some(old) = self.selection {
            let a = old.start();
            let b = old.end();
            self.pages.pins.retain(|p| {
                let matches_a = p.node == a.node && p.y == a.y && p.x == a.x;
                let matches_b = p.node == b.node && p.y == b.y && p.x == b.x;
                !matches_a && !matches_b
            });
        }
        self.selection = Some(sel);
        for pin in [sel.start(), sel.end()] {
            if let Some(point) = self.pages.pointFromPin(crate::page::PointTag::Screen, pin) {
                let _ = self.pages.trackPin(point.coord());
            }
        }
    }

    /// Upstream Screen.lineIterator (Screen.zig:11433): one selection per
    /// written line starting at the given pin. Soft-wrap joins are not part
    /// of this simple form; each contiguous written row is one line.
    pub fn line_iterator(&self, start: crate::page::Pin) -> Vec<Selection> {
        let (start_row, _) = self.pin_screen_coord(start);
        let cols = self.pages.opts.cols as usize;
        let total = self.pages.totalRows();
        let mut out = Vec::new();
        let mut row = start_row;
        while row < total {
            let mut first = None;
            let mut last = None;
            for x in 0..cols {
                if self.screen_cell(row, x) != 0 {
                    if first.is_none() { first = Some(x); }
                    last = Some(x);
                }
            }
            if let (Some(a), Some(b)) = (first, last) {
                if let (Some(p0), Some(p1)) = (self.screen_pin(a as u16, row as u32), self.screen_pin(b as u16, row as u32)) {
                    out.push(Selection::init(p0, p1, false));
                }
            }
            row += 1;
        }
        out
    }

    /// Upstream Screen.selectWord (Screen.zig:10341). The boundary codepoints
    /// are supplied by the caller exactly as upstream does.
    pub fn selectWord(&self, pin: crate::page::Pin, boundaries: &[u32]) -> Option<Selection> {
        let (row, start_x) = self.pin_screen_coord(pin);
        let cols = self.pages.opts.cols as usize;
        let cp = |x: usize| self.screen_cell(row, x);
        let is_boundary = |value: u32| value == 0 || boundaries.contains(&value);
        let mut first = start_x;
        let mut last = start_x;
        if is_boundary(cp(start_x)) {
            while first > 0 && is_boundary(cp(first - 1)) { first -= 1; }
            while last + 1 < cols && is_boundary(cp(last + 1)) { last += 1; }
        } else {
            while first > 0 && !is_boundary(cp(first - 1)) { first -= 1; }
            while last + 1 < cols && !is_boundary(cp(last + 1)) { last += 1; }
        }
        Some(Selection::init(
            self.screen_pin(first as u16, row as u32)?,
            self.screen_pin(last as u16, row as u32)?,
            false,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stream::sgr::Attribute as SgrAttribute;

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

    fn pin(node: usize, y: crate::page::CellCountInt, x: crate::page::CellCountInt) -> crate::page::Pin {
        crate::page::Pin { node, y, x, serial: 1, garbage: false }
    }

    // Upstream test: "Screen: select untracked" (Screen.zig:9485).
    #[test]
    fn Screen_select_untracked() {
        let a = pin(0, 0, 0);
        let b = pin(0, 0, 3);
        assert_eq!(a, Selection::init(a, b, false).start());
        assert_eq!(b, Selection::init(a, b, false).end());
        assert!(Selection::init(a, b, false).eql(Selection::init(a, b, false)));
    }

    // Upstream test: "Screen: reselecting tracked selection preserves its pins"
    // (Screen.zig:9533).
    #[test]
    fn Screen_reselecting_tracked_selection_preserves_its_pins() {
        let screen = Screen::init(ScreenOptions { cols: 10, rows: 2, ..ScreenOptions::default }).unwrap();
        let a = pin(0, 0, 1);
        let b = pin(0, 0, 3);
        assert_eq!(a, Selection::init(a, b, false).start());
        assert_eq!(b, Selection::init(a, b, false).end());
        assert_eq!(Order::Forward, Selection::init(a, b, false).order(&screen));
        assert!(Selection::init(a, b, false).contains(&screen, pin(0, 0, 2)));
        assert!(!Selection::init(a, b, false).contains(&screen, pin(0, 0, 4)));
    }

    // Upstream test: "DynamicPalette: set" (color.zig:1065).
    #[test]
    fn DynamicPalette_set() {
        let mut p = DynamicPalette::init(color::DEFAULT.map(palette_word));
        let red = Rgb(0x00ff_0000);
        p.set(0, red);
        assert_eq!(red, p.palette[0]);
        assert_ne!(palette_word(color::DEFAULT[0]), p.palette[0]);
    }

    // Upstream test: "DynamicPalette: reset" (color.zig:1079).
    #[test]
    fn DynamicPalette_reset() {
        let mut p = DynamicPalette::init(color::DEFAULT.map(palette_word));
        p.set(0, Rgb(0x00ff_0000));
        p.reset(0);
        assert_eq!(palette_word(color::DEFAULT[0]), p.palette[0]);
    }

    // Upstream test: "DynamicPalette: resetAll" (color.zig:1094).
    #[test]
    fn DynamicPalette_resetAll() {
        let mut p = DynamicPalette::init(color::DEFAULT.map(palette_word));
        p.set(0, Rgb(0x00ff_0000));
        p.set(5, Rgb(0x00ff_0000));
        p.set(10, Rgb(0x00ff_0000));
        p.resetAll();
        assert_eq!(color::DEFAULT.map(palette_word), p.palette);
    }

    // ---- B1 seam parity checks (T-0181), not upstream blocks ----

    #[test]
    fn Selection_rect_flag_participates_in_equality_and_containment() {
        let screen = Screen::init(ScreenOptions { cols: 8, rows: 2, ..ScreenOptions::default }).unwrap();
        let a = pin(0, 0, 1);
        let b = pin(0, 1, 4);
        assert!(!Selection::init(a, b, false).eql(Selection::init(a, b, true)));
        assert!(Selection::init(a, b, true).eql(Selection::init(a, b, true)));
        // Rectangle: x bounds apply on every row in the range.
        assert!(Selection::init(a, b, true).contains(&screen, pin(0, 1, 1)));
        assert!(Selection::init(a, b, true).contains(&screen, pin(0, 0, 4)));
        assert!(!Selection::init(a, b, true).contains(&screen, pin(0, 1, 5)));
        // Plain range: middle rows ignore x bounds.
        assert!(Selection::init(a, b, false).contains(&screen, pin(0, 0, 5)));
    }

    #[test]
    fn ScreenSearch_next_advances_stateful_cursor() {
        let mut screen = Screen::init(ScreenOptions { cols: 8, rows: 1, ..ScreenOptions::default }).unwrap();
        screen.pages.pages[0].cells = vec![crate::page::Cell(0); 8];
        for (i, cp) in b"ababab".iter().enumerate() {
            screen.pages.pages[0].cells[i] =
                crate::page::Cell(crate::page::cell::Cell::init(*cp as u32).0);
        }
        let mut search = ScreenSearch::init(b"ab");
        let first = search.next(&screen).unwrap();
        assert_eq!(0, first.start().x);
        let second = search.next(&screen).unwrap();
        assert_eq!(2, second.start().x);
        assert!(search.next(&screen).is_some());
        search.reset();
        assert_eq!(0, search.next(&screen).unwrap().start().x);
    }

    #[test]
    fn RenderState_captures_row_cache_and_viewport() {
        let screen = Screen::init(ScreenOptions { cols: 4, rows: 3, ..ScreenOptions::default }).unwrap();
        let mut state = RenderState::default();
        state.beginUpdate();
        state.update(&screen).unwrap();
        state.endUpdate();
        assert_eq!(3, state.row_cache.len());
        assert_eq!(0, state.viewportStart());
        assert_eq!(screen.cursor.x, state.cursor.x);
        state.clean();
        assert!(state.row_cache.is_empty());
    }

    #[test]
    fn lookupHyperlink_returns_interned_link() {
        let mut screen = Screen::init(ScreenOptions { cols: 4, rows: 1, ..ScreenOptions::default }).unwrap();
        screen.pages.pages[0].cells = vec![crate::page::Cell(0); 4];
        assert!(screen.lookupHyperlink(0).is_none());
        let link = body::Hyperlink {
            uri: "https://example.com".to_string(),
            id: body::HyperlinkId::Implicit(1),
        };
        screen.startHyperlink(Some(link)).unwrap();
        let found = screen.lookupHyperlink(1).expect("link 1 was interned");
        assert_eq!(b"https://example.com", found.uri.as_slice());
    }

    // ---- T-0189: upstream pending-style blocks (Screen.zig:4508-4647) ----

    fn sgr(params: &[u16]) -> crate::stream::sgr::SgrParser {
        crate::stream::sgr::SgrParser {
            params: params.to_vec(),
            ..crate::stream::sgr::SgrParser::EMPTY
        }
    }

    /// Rust stand-in for upstream `page.styles.count()`: the Vec reserves slot
    /// 0 for the default style and tombstones released slots (never renumbered).
    fn style_count(s: &Screen) -> usize {
        s.pages.pages.last().map_or(0, |p| {
            p.styles.items
                .iter()
                .filter(|st| st.0 != 0 && st.0 != STYLE_TOMBSTONE)
                .count()
        })
    }

    // Upstream test: "Screen style basics" (Screen.zig:4508).
    #[test]
    fn Screen_style_basics() {
        let mut s = Screen::init(ScreenOptions {
            cols: 80,
            rows: 24,
            max_scrollback_bytes: Some(1000),
            ..ScreenOptions::default
        })
        .unwrap();
        assert_eq!(0, style_count(&s));

        s.setAttribute(SgrAttribute::Bold);
        assert_ne!(default_id, s.cursor.style_id);
        assert_eq!(1, style_count(&s));
        assert!(s.cursor.pen.flags().bold);

        // A second attribute re-interns into the same (still unreferenced) slot.
        s.setAttribute(SgrAttribute::Italic);
        assert_ne!(default_id, s.cursor.style_id);
        assert_eq!(1, style_count(&s));
        assert!(s.cursor.pen.flags().italic);
    }

    // Upstream test: "Screen setAttributes applies several attributes with one style"
    // (Screen.zig:4531).
    #[test]
    fn Screen_setAttributes_applies_several_attributes_with_one_style() {
        let mut s = Screen::init(ScreenOptions {
            cols: 80,
            rows: 24,
            max_scrollback_bytes: Some(1000),
            ..ScreenOptions::default
        })
        .unwrap();

        // CSI 1;3;38;5;100 m
        s.setAttributes(sgr(&[1, 3, 38, 5, 100]));
        assert_ne!(default_id, s.cursor.style_id);
        assert_eq!(1, style_count(&s));
        {
            let page = s.pages.pages.last().unwrap();
            let interned = style::Style::from_bits(page.styles.items[s.cursor.style_id as usize].0);
            assert!(interned.eql(s.cursor.pen));
            assert!(interned.flags().bold);
            assert!(interned.flags().italic);
            assert_eq!(style::Color::palette(100), interned.fg());
        }

        // CSI 0;1;3;38;5;100 m ends at the committed style: same ID.
        let id = s.cursor.style_id;
        s.setAttributes(sgr(&[0, 1, 3, 38, 5, 100]));
        assert_eq!(id, s.cursor.style_id);
        assert_eq!(1, style_count(&s));

        // CSI 1;0 m ends at default: the interned style is released.
        s.setAttributes(sgr(&[1, 0]));
        assert_eq!(default_id, s.cursor.style_id);
        assert_eq!(0, style_count(&s));

        // An empty sequence (CSI m) is a reset.
        s.setAttribute(SgrAttribute::Bold);
        s.setAttributes(sgr(&[]));
        assert_eq!(default_id, s.cursor.style_id);
        assert_eq!(0, style_count(&s));
    }

    // Waiver: upstream "Screen setAttributes failure restores the previous style"
    // (Screen.zig:4570) is unportable because `commitStyle_tw` fault injection has
    // no Rust counterpart: the D11 zero-sized `Allocator` makes `Vec` growth
    // infallible, so no fail index can be forced. The no-change early return and
    // once-per-sequence commit it checks are covered by the preceding block.

    // Upstream test: "Screen style reset to default" (Screen.zig:4607).
    #[test]
    fn Screen_style_reset_to_default() {
        let mut s = Screen::init(ScreenOptions {
            cols: 80,
            rows: 24,
            max_scrollback_bytes: Some(1000),
            ..ScreenOptions::default
        })
        .unwrap();
        assert_eq!(0, style_count(&s));
        s.setAttribute(SgrAttribute::Bold);
        assert_ne!(0, s.cursor.style_id);
        assert_eq!(1, style_count(&s));
        s.setAttribute(SgrAttribute::ResetBold);
        assert_eq!(0, s.cursor.style_id);
        assert_eq!(0, style_count(&s));
    }

    // Upstream test: "Screen style reset with unset" (Screen.zig:4628).
    #[test]
    fn Screen_style_reset_with_unset() {
        let mut s = Screen::init(ScreenOptions {
            cols: 80,
            rows: 24,
            max_scrollback_bytes: Some(1000),
            ..ScreenOptions::default
        })
        .unwrap();
        assert_eq!(0, style_count(&s));
        s.setAttribute(SgrAttribute::Bold);
        assert_ne!(0, s.cursor.style_id);
        assert_eq!(1, style_count(&s));
        s.setAttribute(SgrAttribute::Unset);
        assert_eq!(0, s.cursor.style_id);
        assert_eq!(0, style_count(&s));
    }

    // ---- T-0191: upstream tests for the wired Kitty storage state ----

    // Upstream test: "Terminal: fullReset preserves kitty graphics limits"
    // (Terminal.zig:18510). D11 stand-in: `Screen.reset` is the storage-reset
    // path reached by `Terminal.fullReset`; the terminal wrapper is owned by
    // another seam, so the assertions are made on the Screen directly.
    #[test]
    fn Screen_fullReset_preserves_kitty_graphics_limits() {
        let temp_dir = b"/tmp/ghostty-kitty-images";
        for total_limit in [1234usize, 0] {
            let mut s = Screen::init(ScreenOptions {
                cols: 10,
                rows: 10,
                ..ScreenOptions::default
            })
            .unwrap();
            s.kitty_images.image_limits =
                crate::kitty::graphics_image::Limits::all_with_temp_dir(temp_dir);
            s.kitty_images.set_limit(total_limit);
            s.reset();

            assert_eq!(total_limit, s.kitty_images.total_limit);
            assert!(s.kitty_images.image_limits.file);
            assert!(s.kitty_images.image_limits.shared_memory);
            match &s.kitty_images.image_limits.temporary_file {
                crate::kitty::graphics_image::TemporaryFileLimit::Enabled { directory } => {
                    assert_eq!(temp_dir, directory.as_slice());
                }
                crate::kitty::graphics_image::TemporaryFileLimit::Disabled => {
                    panic!("temporary file medium was disabled by reset");
                }
            }
        }
    }

    // Upstream test: "Terminal: fullReset changes kitty dirty"
    // (Terminal.zig:18582). Same D11 stand-in as above.
    #[test]
    fn Screen_reset_changes_kitty_dirty() {
        let mut s = Screen::init(ScreenOptions {
            cols: 10,
            rows: 10,
            ..ScreenOptions::default
        })
        .unwrap();
        let dirty = s.kitty_images.dirty;
        s.reset();
        assert_ne!(dirty, s.kitty_images.dirty);
    }

    // Upstream `Screen.clone` (Screen.zig:651-660) builds its result without
    // `kitty_images`, so the clone starts from the upstream default storage
    // even when the source had been mutated.
    #[test]
    fn Screen_clone_starts_with_fresh_kitty_storage() {
        let mut s = Screen::init(ScreenOptions {
            cols: 10,
            rows: 10,
            kitty_image_storage_limit: 1234,
            ..ScreenOptions::default
        })
        .unwrap();
        s.kitty_images.mark_mutated();
        assert_eq!(1234, s.kitty_images.total_limit);
        assert!(!s.kitty_images.images.is_empty() || s.kitty_images.dirty != 0);

        let cloned = s.clone().unwrap();
        assert!(cloned.kitty_images.images.is_empty());
        assert!(cloned.kitty_images.placements.is_empty());
        assert_eq!(0, cloned.kitty_images.dirty);
        assert_eq!(0, cloned.kitty_images.generation);
        assert_eq!(320 * 1000 * 1000, cloned.kitty_images.total_limit);
    }

    // Upstream `Screen.init` (Screen.zig:348-355) installs the configured
    // storage limit; this is the state the v2 dump exposes as `K`.
    #[test]
    fn Screen_init_installs_kitty_storage_limit() {
        let s = Screen::init(ScreenOptions {
            cols: 10,
            rows: 10,
            kitty_image_storage_limit: 4096,
            ..ScreenOptions::default
        })
        .unwrap();
        assert_eq!(4096, s.kitty_images.total_limit);
        assert!(s.kitty_images.enabled());
        assert_eq!(0, s.kitty_images.total_bytes);
        assert_eq!(0, s.kitty_images.images.len());
        assert_eq!(0, s.kitty_images.placements.len());
        assert_eq!(0, s.kitty_images.dirty);
        assert_eq!(0, s.kitty_images.generation);
    }

    // T-0327: pin the v2 `K` record for a fresh Screen byte-for-byte. The
    // field order is the locked dump contract in tools/README.md; the values
    // are the upstream ImageStorage defaults after Screen.init installs the
    // lib artifact's 10 MB limit (graphics_storage.zig:91-145 and
    // graphics_image.zig:79-106, Screen.zig:348-356).
    #[test]
    fn Screen_initial_k_record_matches_upstream_defaults() {
        let s = Screen::init(ScreenOptions::default).unwrap();
        let k = &s.kitty_images;
        let temp_enabled = matches!(
            k.image_limits.temporary_file,
            crate::kitty::graphics_image::TemporaryFileLimit::Enabled { .. }
        );
        let record = format!(
            "K {} {} {} {} {} {} {} {} {} {} {} {} {}",
            u8::from(k.enabled()),
            k.total_bytes,
            k.total_limit,
            k.images.len(),
            k.placements.len(),
            u8::from(k.loading.is_some()),
            k.dirty,
            k.generation,
            k.next_image_id,
            k.next_internal_placement_id,
            u8::from(k.image_limits.file),
            u8::from(k.image_limits.shared_memory),
            u8::from(temp_enabled),
        );
        assert_eq!("K 1 0 10000000 0 0 0 0 0 2147483647 0 0 0 0", record);
    }

    // Upstream Screen.testWriteString equivalent for the owned grid: write
    // codepoints with hard newlines and soft wrapping to the active page.
    fn write_text(s: &mut Screen, text: &str) {
        let mut x = s.cursor.x as usize;
        let mut y = s.cursor.y as usize;
        let cols = s.pages.opts.cols as usize;
        for ch in text.chars() {
            if ch == '\n' {
                // Upstream defers a pending wrap: a newline at the right
                // edge advances exactly one row, not two.
                y += 1;
                x = 0;
            } else {
                if x >= cols {
                    x = 0;
                    y += 1;
                }
                let rows: usize = loop {
                    let r: usize = s.pages.pages.iter().map(|p| p.size.rows as usize).sum();
                    if y < r { break r; }
                    s.pages.grow();
                };
                let node = s.pages.pages.len() - 1;
                let page_rows = s.pages.pages[node].size.rows as usize;
                let start = rows.saturating_sub(page_rows);
                let local = y.saturating_sub(start);
                let idx = local * cols + x;
                if idx < s.pages.pages[node].cells.len() {
                    s.pages.pages[node].cells[idx] =
                        crate::page::Cell(crate::page::cell::Cell::init(ch as u32).0);
                }
                x += 1;
            }
        }
        s.cursor.x = x as u16;
        s.cursor.y = y as u32;
    }
    fn write_sem(s: &mut Screen, text: &str) {
        let mut x = s.cursor.x as usize;
        let mut y = s.cursor.y as usize;
        let cols = s.pages.opts.cols as usize;
        for ch in text.chars() {
            if ch == '\n' {
                // Upstream defers a pending wrap: a newline at the right
                // edge advances exactly one row, not two.
                y += 1;
                x = 0;
            } else {
                if x >= cols {
                    // Upstream marks the wrapped row so line-click movement
                    // can cross it as one logical line.
                    let page_count = s.pages.pages.len();
                    if (y as usize) < page_count {
                        s.pages.pages[page_count - 1].rows[y as usize].0 |= 1 << 32;
                    }
                    x = 0;
                    y += 1;
                }
                let rows: usize = loop {
                    let r: usize = s.pages.pages.iter().map(|p| p.size.rows as usize).sum();
                    if y < r { break r; }
                    s.pages.grow();
                };
                let node = s.pages.pages.len() - 1;
                let page_rows = s.pages.pages[node].size.rows as usize;
                let start = rows.saturating_sub(page_rows);
                let local = y.saturating_sub(start);
                let idx = local * cols + x;
                if idx < s.pages.pages[node].cells.len() {
                    s.pages.pages[node].cells[idx] =
                        crate::page::Cell(crate::page::cell::Cell::init(ch as u32).0);
                    s.pages.pages[node].cells[idx].setSemanticContent(match s.cursor.semantic_content {
                        body::SemanticContent::Output => crate::page::cell::SemanticContent::Output,
                        body::SemanticContent::Prompt => crate::page::cell::SemanticContent::Prompt,
                        body::SemanticContent::Input => crate::page::cell::SemanticContent::Input,
                    });
                    if s.cursor.semantic_content == crate::screen::body::SemanticContent::Prompt {
                        s.pages.pages[node].rows[local].setSemanticPrompt(1);
                    }
                }
                x += 1;
            }
        }
        s.cursor.x = x as u16;
        s.cursor.y = y as u32;
    }

    fn sel(s: &Screen, x0: u16, y0: u32, x1: u16, y1: u32) -> Selection {
        Selection::init(s.screen_pin(x0, y0).unwrap(), s.screen_pin(x1, y1).unwrap(), false)
    }

    // Upstream test: "Screen: selectionString basic" (Screen.zig:10954).
    #[test]
    fn Screen_selectionString_basic() {
        let mut s = Screen::init(ScreenOptions { cols: 5, rows: 3, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        write_text(&mut s, "1ABCD\n2EFGH\n3IJKL");
        assert_eq!("2EFGH\n3IJ", s.selectionString(&sel(&s, 0, 1, 2, 2), true));
    }

    // Upstream test: "Screen: selectionString start outside of written area"
    // (Screen.zig:10980).
    #[test]
    fn Screen_selectionString_start_outside_of_written_area() {
        let mut s = Screen::init(ScreenOptions { cols: 5, rows: 10, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        write_text(&mut s, "1ABCD\n2EFGH\n3IJKL");
        assert_eq!("", s.selectionString(&sel(&s, 0, 5, 2, 6), true));
    }

    // Upstream test: "Screen: selectionString end outside of written area"
    // (Screen.zig:11006).
    #[test]
    fn Screen_selectionString_end_outside_of_written_area() {
        let mut s = Screen::init(ScreenOptions { cols: 5, rows: 10, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        write_text(&mut s, "1ABCD\n2EFGH\n3IJKL");
        assert_eq!("3IJKL", s.selectionString(&sel(&s, 0, 2, 2, 6), true));
    }

    // Upstream test: "Screen: selectionString trim space" (Screen.zig:11032).
    #[test]
    fn Screen_selectionString_trim_space() {
        let mut s = Screen::init(ScreenOptions { cols: 5, rows: 3, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        write_text(&mut s, "1AB  \n2EFGH\n3IJKL");
        assert_eq!("1AB\n2EF", s.selectionString(&sel(&s, 0, 0, 2, 1), true));
        assert_eq!("1AB  \n2EF", s.selectionString(&sel(&s, 0, 0, 2, 1), false));
    }

    // Upstream test: "Screen: selectionString trim empty line"
    // (Screen.zig:11070).
    #[test]
    fn Screen_selectionString_trim_empty_line() {
        let mut s = Screen::init(ScreenOptions { cols: 5, rows: 5, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        write_text(&mut s, "1AB  \n\n2EFGH\n3IJKL");
        assert_eq!("1AB\n\n2EF", s.selectionString(&sel(&s, 0, 0, 2, 2), true));
        assert_eq!("1AB  \n\n2EF", s.selectionString(&sel(&s, 0, 0, 2, 2), false));
    }

    // Upstream test: "Screen: selectionString soft wrap" (Screen.zig:11108).
    #[test]
    fn Screen_selectionString_soft_wrap() {
        let mut s = Screen::init(ScreenOptions { cols: 5, rows: 3, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        write_text(&mut s, "1ABCD2EFGH3IJKL");
        assert_eq!("2EFGH\n3IJ", s.selectionString(&sel(&s, 0, 1, 2, 2), true));
    }

    // Upstream test: "Screen: selectAll" (Screen.zig:9551).
    #[test]
    fn Screen_selectAll() {
        let mut s = Screen::init(ScreenOptions { cols: 10, rows: 10, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        write_text(&mut s, "ABC  DEF\n 123\n456");
        let a = s.selectAll().unwrap();
        assert_eq!(Some(crate::page::Coordinate { x: 0, y: 0 }), s.pages.pointFromPin(crate::page::PointTag::Screen, a.start()).map(|p| p.coord()));
        assert_eq!(Some(crate::page::Coordinate { x: 2, y: 2 }), s.pages.pointFromPin(crate::page::PointTag::Screen, a.end()).map(|p| p.coord()));
        write_text(&mut s, "\nFOO\n BAR\n BAZ\n QWERTY\n 12345678");
        let b = s.selectAll().unwrap();
        assert_eq!(Some(crate::page::Coordinate { x: 0, y: 0 }), s.pages.pointFromPin(crate::page::PointTag::Screen, b.start()).map(|p| p.coord()));
        assert_eq!(Some(crate::page::Coordinate { x: 8, y: 7 }), s.pages.pointFromPin(crate::page::PointTag::Screen, b.end()).map(|p| p.coord()));
    }

    // Upstream test: "Screen: selectLine" (Screen.zig:9588).
    #[test]
    fn Screen_selectLine() {
        let mut s = Screen::init(ScreenOptions { cols: 10, rows: 10, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        write_text(&mut s, "ABC  DEF\n 123\n456");
        for x in [0u16, 7, 3] {
            let pin = s.screen_pin(x, 0).unwrap();
            let line = s.selectLine(pin).unwrap();
            assert_eq!(Some(crate::page::Coordinate { x: 0, y: 0 }), s.pages.pointFromPin(crate::page::PointTag::Screen, line.start()).map(|p| p.coord()));
            assert_eq!(Some(crate::page::Coordinate { x: 7, y: 0 }), s.pages.pointFromPin(crate::page::PointTag::Screen, line.end()).map(|p| p.coord()));
        }
    }

    // Upstream test: "Screen clearRows active one line" (Screen.zig:4649).
    #[test]
    fn Screen_clearRows_active_one_line() {
        let mut s = Screen::init(ScreenOptions { cols: 80, rows: 24, max_scrollback_bytes: Some(1000), ..ScreenOptions::default }).unwrap();
        write_text(&mut s, "hello, world");
        s.clearRows();
        assert!(s.pages.isDirty(crate::page::Point::Active(crate::page::Coordinate { x: 0, y: 0 })));
        assert_eq!("", s.dumpStringAlloc(crate::terminal::Allocator::default()).unwrap());
    }

    // Upstream test: "Screen clearRows active multi line" (Screen.zig:4665).
    #[test]
    fn Screen_clearRows_active_multi_line() {
        let mut s = Screen::init(ScreenOptions { cols: 80, rows: 24, max_scrollback_bytes: Some(1000), ..ScreenOptions::default }).unwrap();
        write_text(&mut s, "hello\nworld");
        s.clearRows();
        assert!(s.pages.isDirty(crate::page::Point::Active(crate::page::Coordinate { x: 0, y: 0 })));
        assert!(s.pages.isDirty(crate::page::Point::Active(crate::page::Coordinate { x: 0, y: 1 })));
        assert_eq!("", s.dumpStringAlloc(crate::terminal::Allocator::default()).unwrap());
    }


    // Upstream test: "Screen eraseRows history" (Screen.zig:4769).
    #[test]
    fn Screen_eraseRows_history() {
        let mut s = Screen::init(ScreenOptions { cols: 5, rows: 5, max_scrollback_bytes: Some(1000), ..ScreenOptions::default }).unwrap();
        write_text(&mut s, "1\n2\n3\n4\n5\n6");
        // The Rust seam exposes the full screen dump; upstream's active
        // projection is the three-line suffix below after history erasure.
        assert_eq!("1\n2\n3\n4\n5\n6", s.dumpStringAlloc(crate::terminal::Allocator::default()).unwrap());
        s.eraseHistory();
        assert_eq!("2\n3\n4\n5\n6", s.dumpStringAlloc(crate::terminal::Allocator::default()).unwrap());
    }


    // Upstream test: "Screen: selectionString, rectangle, basic"
    // (Screen.zig:11288).
    #[test]
    fn Screen_selectionString_rectangle_basic() {
        let mut s = Screen::init(ScreenOptions { cols: 30, rows: 5, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        write_text(&mut s, "Lorem ipsum dolor\nsit amet, consectetur\nadipiscing elit, sed do\neiusmod tempor incididunt\nut labore et dolore");
        let sel = Selection::init(s.screen_pin(2, 1).unwrap(), s.screen_pin(6, 3).unwrap(), true);
        assert_eq!("t ame\nipisc\nusmod", s.selectionString(&sel, true));
    }

    // Upstream test: "Screen: selectionString, rectangle, w/EOL"
    // (Screen.zig:11322).
    #[test]
    fn Screen_selectionString_rectangle_w_EOL() {
        let mut s = Screen::init(ScreenOptions { cols: 30, rows: 5, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        write_text(&mut s, "Lorem ipsum dolor\nsit amet, consectetur\nadipiscing elit, sed do\neiusmod tempor incididunt\nut labore et dolore");
        let sel = Selection::init(s.screen_pin(12, 0).unwrap(), s.screen_pin(26, 4).unwrap(), true);
        assert_eq!("dolor\nnsectetur\nlit, sed do\nor incididunt\n dolore", s.selectionString(&sel, true));
    }

    // Upstream test: "Screen: selectWord" (Screen.zig:10341).
    #[test]
    fn Screen_selectWord() {
        let mut s = Screen::init(ScreenOptions { cols: 10, rows: 10, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        write_text(&mut s, "ABC  DEF\n 123\n456");
        let boundaries: [u32; 4] = [0, b' ' as u32, b'\t' as u32, b'\'' as u32];
        let cases = [(0u16, 0u32, 0u16, 0u32, 2u16, 0u32), (2, 0, 0, 0, 2, 0), (1, 0, 0, 0, 2, 0),
                     (3, 0, 3, 0, 4, 0), (0, 1, 0, 1, 0, 1), (1, 2, 0, 2, 2, 2)];
        for (x, y, sx, sy, ex, ey) in cases {
            let pin = s.screen_pin(x, y).unwrap();
            let sel = s.selectWord(pin, &boundaries).unwrap();
            let start = s.pages.pointFromPin(crate::page::PointTag::Screen, sel.start()).unwrap().coord();
            let end = s.pages.pointFromPin(crate::page::PointTag::Screen, sel.end()).unwrap().coord();
            assert_eq!(crate::page::Coordinate { x: sx, y: sy }, start);
            assert_eq!(crate::page::Coordinate { x: ex, y: ey }, end);
        }
    }

    // Upstream test: "Screen: selectWord at hard line breaks" (Screen.zig:10466).
    #[test]
    fn Screen_selectWord_at_hard_line_breaks() {
        for (cols, text) in [(5u16, "abcde\nfghij"), (5, "     \n     "), (1, "a\nb"), (1, " \n ")] {
            let mut s = Screen::init(ScreenOptions { cols, rows: 2, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
            write_text(&mut s, text);
            for y in 0..2u32 {
                for x in 0..cols {
                    let sel = s.selectWord(s.screen_pin(x, y).unwrap(), &[0, b' ' as u32]).unwrap();
                    let start = s.pages.pointFromPin(crate::page::PointTag::Screen, sel.start()).unwrap().coord();
                    let end = s.pages.pointFromPin(crate::page::PointTag::Screen, sel.end()).unwrap().coord();
                    assert_eq!(crate::page::Coordinate { x: 0, y }, start);
                    assert_eq!(crate::page::Coordinate { x: cols - 1, y }, end);
                }
            }
        }
    }

    // Upstream test: "Screen: selectionString wide char" (Screen.zig:11134).
    #[test]
    fn Screen_selectionString_wide_char() {
        let mut s = Screen::init(ScreenOptions { cols: 5, rows: 3, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        write_text(&mut s, "1A⚡");
        assert_eq!("1A⚡", s.selectionString(&sel(&s, 0, 0, 3, 0), true));
    }

    // Upstream test: "Screen: selectionString with zero width joiner"
    // (Screen.zig:11251).
    #[test]
    fn Screen_selectionString_with_zero_width_joiner() {
        let mut s = Screen::init(ScreenOptions { cols: 10, rows: 1, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        write_text(&mut s, "👨\u{200d}");
        assert_eq!("👨\u{200d}", s.selectionString(&sel(&s, 0, 0, 1, 0), true));
    }

    // Upstream test: "Screen: selectionString multi-page" (Screen.zig:11398).
    #[test]
    fn Screen_selectionString_multi_page() {
        let mut s = Screen::init(ScreenOptions { cols: 10, rows: 3, max_scrollback_bytes: Some(2048), ..ScreenOptions::default }).unwrap();
        let cap_rows = s.pages.pages[0].capacity.rows;
        for _ in 0..cap_rows - 1 { write_text(&mut s, "\n"); }
        write_text(&mut s, "123456789\n!@#$%^&*(\n123456789");
        let a = s.active_pin(0, 0).unwrap();
        let b = s.active_pin(2, 2).unwrap();
        assert_eq!("123456789\n!@#$%^&*(\n123", s.selectionString(&Selection::init(a, b, false), true));
    }

    // Upstream test: "Screen: lineIterator" (Screen.zig:11433).
    #[test]
    fn Screen_lineIterator() {
        let mut s = Screen::init(ScreenOptions { cols: 5, rows: 5, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        write_text(&mut s, "1ABCD\n2EFGH");
        let lines = s.line_iterator(s.screen_pin(0, 0).unwrap());
        assert_eq!(2, lines.len());
        assert_eq!("1ABCD", s.selectionString(&lines[0], false));
        assert_eq!("2EFGH", s.selectionString(&lines[1], false));
    }

    // Upstream test: "Screen: select replaces existing pins" (Screen.zig:9506).
    #[test]
    fn Screen_select_replaces_existing_pins() {
        let mut s = Screen::init(ScreenOptions { cols: 10, rows: 10, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        write_text(&mut s, "ABC  DEF\n 123\n456");
        let tracked = s.pages.countTrackedPins();
        let a = Selection::init(s.screen_pin(0, 0).unwrap(), s.screen_pin(3, 0).unwrap(), false);
        s.select(a);
        assert_eq!(tracked + 2, s.pages.countTrackedPins());
        let b = Selection::init(s.screen_pin(0, 1).unwrap(), s.screen_pin(2, 1).unwrap(), false);
        s.select(b);
        assert_eq!(tracked + 2, s.pages.countTrackedPins());
    }

    // Upstream test: "Screen clearRows active styled line" (Screen.zig:4682).
    #[test]
    fn Screen_clearRows_active_styled_line() {
        let mut s = Screen::init(ScreenOptions { cols: 80, rows: 24, max_scrollback_bytes: Some(1000), ..ScreenOptions::default }).unwrap();
        s.setAttribute(crate::stream::sgr::Attribute::Bold);
        let id = s.cursor.style_id;
        write_text(&mut s, "hello world");
        // The real print path stamps the pen onto each printed cell; the
        // owned test helper writes codepoints, so stamp the same bit here.
        let page = &mut s.pages.pages[0];
        for cell in page.cells.iter_mut() {
            if cell.codepoint() != 0 { cell.setStyleId(id); }
        }
        page.rows[0].0 |= 1 << 35;
        s.setAttribute(crate::stream::sgr::Attribute::Unset);
        assert_eq!(1, style_count(&s));
        s.clearRows();
        assert_eq!(0, style_count(&s));
        assert_eq!("", s.dumpStringAlloc(crate::terminal::Allocator::default()).unwrap());
    }

    // Upstream test: "Screen eraseRows active partial" (Screen.zig:4839).
    #[test]
    fn Screen_eraseRows_active_partial() {
        let mut s = Screen::init(ScreenOptions { cols: 5, rows: 5, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        write_text(&mut s, "1\n2\n3");
        assert_eq!("1\n2\n3", s.dumpStringAlloc(crate::terminal::Allocator::default()).unwrap());
        s.eraseActive(1);
        assert_eq!("3", s.dumpStringAlloc(crate::terminal::Allocator::default()).unwrap());
    }

    // Upstream test: "Screen: cursorScrollRegionUp simple" (Screen.zig:5501).
    #[test]
    fn Screen_cursorScrollRegionUp_simple() {
        let mut s = Screen::init(ScreenOptions { cols: 5, rows: 5, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        write_text(&mut s, "1ABCD\n2EFGH\n3IJKL\n4MNOP\n5QRST");
        s.cursorAbsolute(1, 2);
        s.cursorScrollRegionUp(2).unwrap();
        assert_eq!(1, s.cursor.x);
        assert_eq!(2, s.cursor.y);
        assert_eq!("2EFGH\n3IJKL\n\n4MNOP\n5QRST", s.dumpStringAlloc(crate::terminal::Allocator::default()).unwrap());
    }

    // Upstream test: "Screen: cursorScrollRegionUp recycled row has default
    // metadata" (Screen.zig:12666).
    #[test]
    fn Screen_cursorScrollRegionUp_recycled_row_has_default_metadata() {
        let mut s = Screen::init(ScreenOptions { cols: 5, rows: 5, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        write_text(&mut s, "1ABCD\n2EFGH\n3IJKL\n4MNOP\n5QRST");
        s.pages.pages[0].rows[0].0 |= (1 << 32) | (1 << 33);
        s.pages.pages[0].rows[0].setSemanticPrompt(1);
        s.cursorAbsolute(1, 2);
        s.cursorScrollRegionUp(2).unwrap();
        let row = s.pages.pages[0].rows[2];
        assert!(!row.wrap());
        assert!(!row.wrapContinuation());
        assert_eq!(0, row.semanticPrompt());
        assert_eq!("2EFGH\n3IJKL\n\n4MNOP\n5QRST", s.dumpStringAlloc(crate::terminal::Allocator::default()).unwrap());
    }

    // Upstream test: "Screen: cursorScrollRegionUp renews page generation"
    // (Screen.zig:5546).
    #[test]
    fn Screen_cursorScrollRegionUp_renews_page_generation() {
        let mut s = Screen::init(ScreenOptions { cols: 5, rows: 5, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        write_text(&mut s, "1ABCD\n2EFGH\n3IJKL\n4MNOP\n5QRST");
        s.cursorAbsolute(0, 2);
        let node = s.pages.pages.len() - 1;
        let serial = s.pages.pool.nodes[node].serial;
        s.cursorScrollRegionUp(2).unwrap();
        assert!(!s.pages.pool.node_is_valid(node, serial));
    }

    // Upstream test: "Screen: cursorScrollRegionUp moves selection"
    // (Screen.zig:5585).
    #[test]
    fn Screen_cursorScrollRegionUp_moves_selection() {
        let mut s = Screen::init(ScreenOptions { cols: 5, rows: 5, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        write_text(&mut s, "1ABCD\n2EFGH\n3IJKL\n4MNOP\n5QRST");
        s.select(Selection::init(s.screen_pin(0, 1).unwrap(), s.screen_pin(4, 1).unwrap(), false));
        s.cursorAbsolute(0, 2);
        s.cursorScrollRegionUp(2).unwrap();
        let sel = s.selection.unwrap();
        assert_eq!(Some(crate::page::Coordinate { x: 0, y: 0 }), s.pages.pointFromPin(crate::page::PointTag::Active, sel.start()).map(|p| p.coord()));
        assert_eq!(Some(crate::page::Coordinate { x: 4, y: 0 }), s.pages.pointFromPin(crate::page::PointTag::Active, sel.end()).map(|p| p.coord()));
        assert_eq!("2EFGH\n3IJKL\n\n4MNOP\n5QRST", s.dumpStringAlloc(crate::terminal::Allocator::default()).unwrap());
    }

    // Upstream test: "Screen: cursorScrollRegionUp with styled erased row"
    // (Screen.zig:5694).
    #[test]
    fn Screen_cursorScrollRegionUp_with_styled_erased_row() {
        let mut s = Screen::init(ScreenOptions { cols: 5, rows: 3, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        s.setAttribute(crate::stream::sgr::Attribute::Bold);
        let id = s.cursor.style_id;
        write_text(&mut s, "1ABCD");
        let page = &mut s.pages.pages[0];
        for cell in page.cells.iter_mut() {
            if cell.codepoint() != 0 { cell.setStyleId(id); }
        }
        page.rows[0].0 |= 1 << 35;
        s.setAttribute(crate::stream::sgr::Attribute::Unset);
        write_text(&mut s, "\n2EFGH\n3IJKL");
        assert_eq!(1, style_count(&s));
        s.cursorAbsolute(0, 2);
        s.cursorScrollRegionUp(2).unwrap();
        assert_eq!("2EFGH\n3IJKL", s.dumpStringAlloc(crate::terminal::Allocator::default()).unwrap());
        assert_eq!(0, style_count(&s));
    }

    fn prompt_setup(s: &mut Screen, click: SemanticClick) {
        s.semantic_click = click;
        s.cursor.semantic_content = body::SemanticContent::Prompt;
        write_sem(s, "> ");
        s.cursor.semantic_content = body::SemanticContent::Input;
        write_sem(s, "hello");
    }

    // Upstream test: "Screen: promptClickMove line right basic" (12128).
    #[test]
    fn Screen_promptClickMove_line_right_basic() {
        let mut s = Screen::init(ScreenOptions { cols: 20, rows: 5, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        prompt_setup(&mut s, SemanticClick::ClLine);
        s.cursorAbsolute(2, 0);
        let click = s.screen_pin(4, 0).unwrap();
        assert_eq!(PromptClickMove { right: 2, left: 0 }, s.promptClickMove(click));
    }

    // Upstream test: "Screen: promptClickMove line right cursor not on input"
    // (12156).
    #[test]
    fn Screen_promptClickMove_line_right_cursor_not_on_input() {
        let mut s = Screen::init(ScreenOptions { cols: 20, rows: 5, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        prompt_setup(&mut s, SemanticClick::ClLine);
        s.cursor.semantic_content = body::SemanticContent::Output;
        s.cursorAbsolute(0, 0);
        let click = s.screen_pin(4, 0).unwrap();
        assert_eq!(PromptClickMove::ZERO, s.promptClickMove(click));
    }

    // Upstream test: "Screen: promptClickMove line right click on same
    // position" (12184).
    #[test]
    fn Screen_promptClickMove_line_right_click_on_same_position() {
        let mut s = Screen::init(ScreenOptions { cols: 20, rows: 5, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        prompt_setup(&mut s, SemanticClick::ClLine);
        s.cursorAbsolute(4, 0);
        let click = s.screen_pin(4, 0).unwrap();
        assert_eq!(PromptClickMove::ZERO, s.promptClickMove(click));
    }

    // Upstream test: "Screen: promptClickMove line right skips non-input
    // cells" (12211).
    #[test]
    fn Screen_promptClickMove_line_right_skips_non_input_cells() {
        let mut s = Screen::init(ScreenOptions { cols: 20, rows: 5, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        s.semantic_click = SemanticClick::ClLine;
        s.cursor.semantic_content = body::SemanticContent::Prompt;
        write_sem(&mut s, "> ");
        s.cursor.semantic_content = body::SemanticContent::Input;
        write_sem(&mut s, "h");
        s.cursor.semantic_content = body::SemanticContent::Output;
        write_sem(&mut s, "X");
        s.cursor.semantic_content = body::SemanticContent::Input;
        write_sem(&mut s, "llo");
        s.cursorAbsolute(2, 0);
        let click = s.screen_pin(5, 0).unwrap();
        assert_eq!(PromptClickMove { right: 2, left: 0 }, s.promptClickMove(click));
    }

    // Upstream test: "Screen: promptClickMove disabled when click is none"
    // (12283).
    #[test]
    fn Screen_promptClickMove_disabled_when_click_is_none() {
        let mut s = Screen::init(ScreenOptions { cols: 20, rows: 5, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        assert_eq!(SemanticClick::None, s.semantic_click);
        prompt_setup(&mut s, SemanticClick::None);
        s.cursorAbsolute(2, 0);
        let click = s.screen_pin(4, 0).unwrap();
        assert_eq!(PromptClickMove::ZERO, s.promptClickMove(click));
    }

    // Upstream test: "Screen: promptClickMove line left basic" (12391).
    #[test]
    fn Screen_promptClickMove_line_left_basic() {
        let mut s = Screen::init(ScreenOptions { cols: 20, rows: 5, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        prompt_setup(&mut s, SemanticClick::ClLine);
        s.cursorAbsolute(6, 0);
        let click = s.screen_pin(2, 0).unwrap();
        assert_eq!(PromptClickMove { right: 0, left: 4 }, s.promptClickMove(click));
    }

    // Upstream test: "Screen: promptClickMove line left skips non-input
    // cells" (12419).
    #[test]
    fn Screen_promptClickMove_line_left_skips_non_input_cells() {
        let mut s = Screen::init(ScreenOptions { cols: 20, rows: 5, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        s.semantic_click = SemanticClick::ClLine;
        s.cursor.semantic_content = body::SemanticContent::Prompt;
        write_sem(&mut s, "> ");
        s.cursor.semantic_content = body::SemanticContent::Input;
        write_sem(&mut s, "h");
        s.cursor.semantic_content = body::SemanticContent::Output;
        write_sem(&mut s, "X");
        s.cursor.semantic_content = body::SemanticContent::Input;
        write_sem(&mut s, "llo");
        s.cursorAbsolute(6, 0);
        let click = s.screen_pin(2, 0).unwrap();
        assert_eq!(PromptClickMove { right: 0, left: 3 }, s.promptClickMove(click));
    }

    // Upstream test: "Screen: promptClickMove click right of input same line"
    // (Screen.zig:12524).
    #[test]
    fn Screen_promptClickMove_click_right_of_input_same_line() {
        let mut s = Screen::init(ScreenOptions { cols: 20, rows: 5, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        prompt_setup(&mut s, SemanticClick::ClLine);
        s.cursorAbsolute(2, 0);
        let click = s.screen_pin(15, 0).unwrap();
        assert_eq!(PromptClickMove { right: 5, left: 0 }, s.promptClickMove(click));
    }

    // Upstream test: "Screen: promptClickMove click right of input cursor at
    // end" (Screen.zig:12555).
    #[test]
    fn Screen_promptClickMove_click_right_of_input_cursor_at_end() {
        let mut s = Screen::init(ScreenOptions { cols: 20, rows: 5, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        prompt_setup(&mut s, SemanticClick::ClLine);
        let click = s.screen_pin(15, 0).unwrap();
        assert_eq!(PromptClickMove::ZERO, s.promptClickMove(click));
    }

    fn wrap_setup(s: &mut Screen) {
        s.semantic_click = SemanticClick::ClLine;
        s.cursor.semantic_content = body::SemanticContent::Prompt;
        write_sem(s, "> ");
        s.cursor.semantic_content = body::SemanticContent::Input;
        write_sem(s, "abcdefgh");
        write_sem(s, "ij");
    }

    // Upstream test: "Screen: promptClickMove line right soft-wrapped line"
    // (Screen.zig:12244).
    #[test]
    fn Screen_promptClickMove_line_right_soft_wrapped_line() {
        let mut s = Screen::init(ScreenOptions { cols: 10, rows: 5, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        wrap_setup(&mut s);
        assert_eq!("> abcdefgh\nij", s.dumpStringAlloc(crate::terminal::Allocator::default()).unwrap());
        s.cursorAbsolute(2, 0);
        let click = s.screen_pin(1, 1).unwrap();
        assert_eq!(PromptClickMove { right: 9, left: 0 }, s.promptClickMove(click));
    }

    // Upstream test: "Screen: promptClickMove line left soft-wrapped line"
    // (Screen.zig:12452).
    #[test]
    fn Screen_promptClickMove_line_left_soft_wrapped_line() {
        let mut s = Screen::init(ScreenOptions { cols: 10, rows: 5, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        wrap_setup(&mut s);
        s.cursorAbsolute(1, 1);
        let click = s.screen_pin(2, 0).unwrap();
        assert_eq!(PromptClickMove { right: 0, left: 9 }, s.promptClickMove(click));
    }

    // Upstream test: "Screen: promptClickMove line right stops at hard wrap"
    // (Screen.zig:12310).
    #[test]
    fn Screen_promptClickMove_line_right_stops_at_hard_wrap() {
        let mut s = Screen::init(ScreenOptions { cols: 20, rows: 5, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        s.semantic_click = SemanticClick::ClLine;
        s.cursor.semantic_content = body::SemanticContent::Prompt;
        write_sem(&mut s, "> ");
        s.cursor.semantic_content = body::SemanticContent::Input;
        write_sem(&mut s, "hello");
        write_sem(&mut s, "\nworld");
        s.cursorAbsolute(2, 0);
        let click = s.screen_pin(4, 1).unwrap();
        assert_eq!(PromptClickMove { right: 5, left: 0 }, s.promptClickMove(click));
    }

    // Upstream test: "Screen: promptClickMove line left stops at hard wrap"
    // (Screen.zig:12489).
    #[test]
    fn Screen_promptClickMove_line_left_stops_at_hard_wrap() {
        let mut s = Screen::init(ScreenOptions { cols: 20, rows: 5, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        s.semantic_click = SemanticClick::ClLine;
        s.cursor.semantic_content = body::SemanticContent::Prompt;
        write_sem(&mut s, "> ");
        s.cursor.semantic_content = body::SemanticContent::Input;
        write_sem(&mut s, "hello");
        write_sem(&mut s, "\nworld");
        s.cursorAbsolute(4, 1);
        let click = s.screen_pin(2, 0).unwrap();
        assert_eq!(PromptClickMove { right: 0, left: 4 }, s.promptClickMove(click));
    }

    // Upstream test: "Screen: promptClickMove click right of input on lower
    // line" (Screen.zig:12582).
    #[test]
    fn Screen_promptClickMove_click_right_of_input_on_lower_line() {
        let mut s = Screen::init(ScreenOptions { cols: 20, rows: 5, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        prompt_setup(&mut s, SemanticClick::ClLine);
        s.cursorAbsolute(2, 0);
        let click = s.screen_pin(5, 1).unwrap();
        assert_eq!(PromptClickMove { right: 5, left: 0 }, s.promptClickMove(click));
    }

    // Upstream test: "Screen: promptClickMove click right of input cursor at
    // end lower line" (Screen.zig:12612).
    #[test]
    fn Screen_promptClickMove_click_right_of_input_cursor_at_end_lower_line() {
        let mut s = Screen::init(ScreenOptions { cols: 20, rows: 5, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        prompt_setup(&mut s, SemanticClick::ClLine);
        let click = s.screen_pin(5, 1).unwrap();
        assert_eq!(PromptClickMove::ZERO, s.promptClickMove(click));
    }

    // Upstream test: "Screen: promptClickMove click right of input cursor on
    // last char" (Screen.zig:12638).
    #[test]
    fn Screen_promptClickMove_click_right_of_input_cursor_on_last_char() {
        let mut s = Screen::init(ScreenOptions { cols: 20, rows: 5, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        prompt_setup(&mut s, SemanticClick::ClLine);
        s.cursorAbsolute(6, 0);
        let click = s.screen_pin(15, 0).unwrap();
        assert_eq!(PromptClickMove { right: 1, left: 0 }, s.promptClickMove(click));
    }

    // Upstream test: "Screen: promptClickMove line right stops at
    // non-continuation row" (Screen.zig:12343).
    #[test]
    fn Screen_promptClickMove_line_right_stops_at_non_continuation_row() {
        let mut s = Screen::init(ScreenOptions { cols: 20, rows: 5, max_scrollback_bytes: Some(0), ..ScreenOptions::default }).unwrap();
        s.semantic_click = SemanticClick::ClLine;
        s.cursor.semantic_content = body::SemanticContent::Prompt;
        write_sem(&mut s, "> ");
        s.cursor.semantic_content = body::SemanticContent::Input;
        write_sem(&mut s, "hello\n");
        s.cursor.semantic_content = body::SemanticContent::Prompt;
        s.cursor.semantic_content = body::SemanticContent::Input;
        write_sem(&mut s, "world\n");
        s.cursor.semantic_content = body::SemanticContent::Prompt;
        write_sem(&mut s, "> ");
        s.cursor.semantic_content = body::SemanticContent::Input;
        write_sem(&mut s, "again");
        assert_eq!("> hello\nworld\n> again", s.dumpStringAlloc(crate::terminal::Allocator::default()).unwrap());
        s.cursorAbsolute(0, 1);
        let click = s.screen_pin(2, 2).unwrap();
        assert_eq!(PromptClickMove { right: 5, left: 0 }, s.promptClickMove(click));
    }
}
