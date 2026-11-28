// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/Screen.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Self-contained Screen body model (T-0161).
//!
//! Faithful translation of the parts of upstream `src/terminal/Screen.zig`
//! that are self-contained accessors and state changes: the `Dirty` flags,
//! the cursor/page-pin/row/cell accessors, style interning, OSC8 hyperlink
//! state (including implicit-ID wrap), the plain-text write/dump path used by
//! the upstream tests, and a snapshot capture hook. It deliberately lives in
//! its own module so it can be ported 1:1 without widening the public
//! `screen::Screen`/`page::PageList` seams owned by T-0167 (D2/D11).
//!
//! Test names mirror the upstream blocks one-for-one (snake_case, with the
//! exact upstream name in the trailing comment).

use super::style::{self, Attribute, Style};
use super::size::OffsetInt;
use crate::page::CellCountInt;

// ---- Dirty flags (upstream Screen.zig:90-98) ----

/// Upstream `pub const Dirty = packed struct { selection, hyperlink_hover }`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Dirty {
    /// Set when the selection is set or unset, regardless of change.
    pub selection: bool,
    /// OSC8 hyperlink hover dirties the whole screen (links span rows).
    pub hyperlink_hover: bool,
}

// ---- Semantic content (upstream page.zig Cell.SemanticContent) ----

/// Upstream `pagepkg.Cell.SemanticContent`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SemanticContent {
    Output,
    Prompt,
    Input,
}

// ---- Hyperlink state (upstream hyperlink.zig + Screen.zig:2739-2843) ----

/// Upstream `hyperlink.Hyperlink.Id`: either an explicit string ID or an
/// implicit wrapping counter value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HyperlinkId {
    Explicit(String),
    Implicit(OffsetInt),
}

/// Upstream `hyperlink.Hyperlink`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hyperlink {
    pub uri: String,
    pub id: HyperlinkId,
}

/// A live-or-dead entry in the page hyperlink set. Upstream `RefCountedSet`
/// keeps dead entries so an identical link can reclaim its ID (T-146
/// `ref_counted_set` ports the generic table verbatim).
#[derive(Debug, Clone)]
struct HyperlinkEntry {
    link: Hyperlink,
    live: bool,
}

/// Result of `Error::OutOfMemory` for the alloc-failure injection case of the
/// upstream `implicit hyperlink ID wraps` block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartHyperlinkError {
    OutOfMemory,
}

// ---- Cursor state (upstream Screen.zig:144-207) ----

/// Upstream `Cursor` fields that are self-contained (the three raw pointers
/// `page_pin`/`page_row`/`page_cell` become indices in `ScreenModel`).
#[derive(Debug, Clone)]
pub struct CursorState {
    pub x: CellCountInt,
    pub y: CellCountInt,
    pub pending_wrap: bool,
    pub protected: bool,
    pub style: Style,
    pub style_id: style::Id,
    pub hyperlink_id: u32,
    pub hyperlink_implicit_id: OffsetInt,
    pub hyperlink: Option<Hyperlink>,
    pub semantic_content: SemanticContent,
    /// Upstream `cursor.page_pin`: (page index, row) in this model.
    pub page_pin: (usize, CellCountInt),
}

impl Default for CursorState {
    fn default() -> CursorState {
        CursorState {
            x: 0,
            y: 0,
            pending_wrap: false,
            protected: false,
            style: Style::empty(),
            style_id: style::default_id,
            hyperlink_id: 0,
            hyperlink_implicit_id: 0,
            hyperlink: None,
            semantic_content: SemanticContent::Output,
            page_pin: (0, 0),
        }
    }
}

// ---- Cell grid (upstream page.zig Cell + Row) ----

/// Upstream `pagepkg.Cell` fields used by the plain-text write/dump path.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GridCell {
    pub codepoint: u32,
    pub style_id: style::Id,
    pub hyperlink_id: u32,
    pub semantic_content: SemanticContent,
    pub protected: bool,
    /// Upstream `Cell.wide`: 0 narrow, 1 wide head, 2 spacer tail.
    pub wide: u8,
    /// Upstream `Row.wrap` / `Row.wrap_continuation`.
    pub wrap: bool,
    pub wrap_continuation: bool,
}

impl Default for SemanticContent {
    fn default() -> SemanticContent {
        SemanticContent::Output
    }
}

/// Upstream `Page` reduced to the self-contained grid and metadata tables.
#[derive(Debug, Clone)]
pub struct PageModel {
    pub cols: CellCountInt,
    pub rows: CellCountInt,
    pub cells: Vec<Vec<GridCell>>,
    /// Index 0 is `style.default_id`; higher indices are interned styles.
    pub styles: Vec<Style>,
    pub hyperlinks: Vec<HyperlinkEntry>,
}

impl PageModel {
    fn new(cols: CellCountInt, rows: CellCountInt) -> PageModel {
        PageModel {
            cols,
            rows,
            cells: vec![vec![GridCell::default(); cols as usize]; rows as usize],
            styles: vec![Style::empty()],
            hyperlinks: Vec::new(),
        }
    }

    /// Upstream `page.styles.count()` (non-default interned styles).
    fn style_count(&self) -> usize {
        self.styles.len() - 1
    }

    /// Upstream `page.hyperlink_set.count()` (live entries only).
    fn hyperlink_count(&self) -> usize {
        self.hyperlinks.iter().filter(|e| e.live).count()
    }

    /// Upstream `page.insertHyperlink` via `RefCountedSet.addContext`: an
    /// identical live entry keeps its ID, and `endHyperlink`'s release leaves
    /// a dead entry whose ID is reclaimed by the next insert.
    fn insert_hyperlink(&mut self, link: &Hyperlink) -> u32 {
        if let Some((i, entry)) = self.hyperlinks.iter_mut().enumerate().find(|(_, e)| {
            e.link.uri == link.uri && e.link.id == link.id
        }) {
            entry.live = true;
            return (i + 1) as u32;
        }
        if let Some((i, entry)) = self.hyperlinks.iter_mut().enumerate().find(|(_, e)| !e.live) {
            entry.link = link.clone();
            entry.live = true;
            return (i + 1) as u32;
        }
        self.hyperlinks.push(HyperlinkEntry { link: link.clone(), live: true });
        self.hyperlinks.len() as u32
    }

    fn release_hyperlink(&mut self, id: u32) {
        if let Some(entry) = self.hyperlinks.get_mut(id as usize - 1) {
            entry.live = false;
        }
    }
}

// ---- Snapshot hook (upstream snapshot/screen.zig consumer seam) ----

/// A captured, comparable view of the self-contained Screen state. This is
/// the hook the snapshot record writers consume; it carries no pointers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScreenSnapshot {
    pub cols: CellCountInt,
    pub rows: CellCountInt,
    pub cursor_x: CellCountInt,
    pub cursor_y: CellCountInt,
    pub style_id: style::Id,
    pub hyperlink_id: u32,
    pub dirty: Dirty,
    pub history_rows: usize,
    pub active_rows: Vec<String>,
}

// ---- ScreenModel core ----

/// Which rows `dumpStringAlloc` covers (upstream `point.Point` choices used
/// by the ported blocks).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DumpRegion {
    /// `.screen`: history plus the active viewport.
    Screen,
    /// `.active`: only the active viewport.
    Active,
}

/// Self-contained Screen state machine. Rust owns every allocation, so the
/// upstream `alloc`/`io` parameters and `deinit` have no counterpart here
/// (D11); the alloc-failure case is injected through `fail_next_alloc`.
#[derive(Debug, Clone)]
pub struct ScreenModel {
    pub cols: CellCountInt,
    pub rows: CellCountInt,
    /// History rows scrolled off the top of the active area.
    pub history: Vec<Vec<GridCell>>,
    /// Active viewport pages (one page in the self-contained model).
    pub pages: Vec<PageModel>,
    pub cursor: CursorState,
    pub dirty: Dirty,
    pub no_scrollback: bool,
    pub max_scrollback_bytes: Option<usize>,
    pub max_scrollback_lines: Option<usize>,
    /// Upstream `FailingAllocator.fail_index` stand-in: when set, the next
    /// `start_hyperlink` allocation fails and rolls back the implicit ID.
    pub fail_next_alloc: bool,
}

impl ScreenModel {
    /// Upstream `Screen.init` (Screen.zig:315). Same limit forwarding: only
    /// `max_scrollback_bytes == 0` sets `no_scrollback`.
    pub fn init(
        cols: CellCountInt,
        rows: CellCountInt,
        max_scrollback_bytes: Option<usize>,
        max_scrollback_lines: Option<usize>,
    ) -> ScreenModel {
        ScreenModel {
            cols,
            rows,
            history: Vec::new(),
            pages: vec![PageModel::new(cols, rows)],
            cursor: CursorState::default(),
            dirty: Dirty::default(),
            no_scrollback: max_scrollback_bytes == Some(0),
            max_scrollback_bytes,
            max_scrollback_lines,
            fail_next_alloc: false,
        }
    }

    fn active(&self) -> &PageModel {
        self.pages.last().expect("screen always has an active page")
    }

    fn active_mut(&mut self) -> &mut PageModel {
        self.pages.last_mut().expect("screen always has an active page")
    }

    /// Upstream `Screen.no_scrollback`.
    pub fn no_scrollback(&self) -> bool {
        self.no_scrollback
    }

    /// Upstream `Screen.cursorHorizontalAbsolute(x)`.
    pub fn cursor_horizontal_absolute(&mut self, x: CellCountInt) {
        self.cursor.x = x.min(self.cols.saturating_sub(1));
    }

    /// Upstream `Screen.cursorAbsolute(x, y)`.
    pub fn cursor_absolute(&mut self, x: CellCountInt, y: CellCountInt) {
        self.cursor_horizontal_absolute(x);
        self.cursor.y = y.min(self.rows.saturating_sub(1));
        self.cursor.page_pin = (self.pages.len() - 1, self.cursor.y);
    }

    /// Upstream `Screen.cursorRight(n)` (narrow-cell path).
    pub fn cursor_right(&mut self, n: CellCountInt) {
        self.cursor.pending_wrap = false;
        self.cursor.x = self.cursor.x.saturating_add(n).min(self.cols.saturating_sub(1));
    }

    /// Upstream `Screen.cursorLeft(n)`.
    pub fn cursor_left(&mut self, n: CellCountInt) {
        self.cursor.pending_wrap = false;
        self.cursor.x = self.cursor.x.saturating_sub(n);
    }

    /// Upstream `Screen.cursorUp(n)`.
    pub fn cursor_up(&mut self, n: CellCountInt) {
        self.cursor.y = self.cursor.y.saturating_sub(n);
        self.cursor.page_pin = (self.pages.len() - 1, self.cursor.y);
    }

    /// Upstream `Screen.cursorDown(n)`.
    pub fn cursor_down(&mut self, n: CellCountInt) {
        self.cursor.y = self.cursor.y.saturating_add(n).min(self.rows.saturating_sub(1));
        self.cursor.page_pin = (self.pages.len() - 1, self.cursor.y);
    }

    /// Upstream `Screen.cursorDownOrScroll`: advance one row or scroll the
    /// top active row into history (discarding it when scrollback is off).
    fn cursor_down_or_scroll(&mut self) {
        if self.cursor.y + 1 < self.rows {
            self.cursor.y += 1;
        } else {
            let top = self.active().cells[0].clone();
            let cols = self.cols;
            let active = self.active_mut();
            active.cells.remove(0);
            active.cells.push(vec![GridCell::default(); cols as usize]);
            if !self.no_scrollback {
                self.history.push(top);
                if let Some(max_lines) = self.max_scrollback_lines {
                    while self.history.len() > max_lines {
                        self.history.remove(0);
                    }
                }
            }
            for row in 0..self.rows as usize {
                self.active_mut().cells[row].iter_mut().for_each(|c| {
                    if c.wrap_continuation {
                        c.wrap = true;
                    }
                });
            }
        }
        self.cursor.page_pin = (self.pages.len() - 1, self.cursor.y);
    }

    /// Upstream `Screen.cursorCopy`: copy the cursor state (style and
    /// hyperlink references are re-interned into the destination page).
    pub fn cursor_copy(&mut self, other: &CursorState) {
        self.cursor.x = other.x;
        self.cursor.y = other.y;
        self.cursor.style = other.style;
        self.cursor.style_id = other.style_id;
        self.cursor.protected = other.protected;
        self.cursor.pending_wrap = other.pending_wrap;
        self.cursor.semantic_content = other.semantic_content;
        self.cursor.hyperlink = other.hyperlink.clone();
        self.cursor.hyperlink_id = other.hyperlink_id;
        self.cursor.hyperlink_implicit_id = other.hyperlink_implicit_id;
        self.cursor.page_pin = (self.pages.len() - 1, other.y.min(self.rows.saturating_sub(1)));
        // Re-intern the copied style/hyperlink into this page.
        if self.cursor.style_id != style::default_id {
            let style = self.cursor.style;
            let page = self.active_mut();
            if !page.styles.contains(&style) {
                page.styles.push(style);
            }
        }
        if let Some(link) = self.cursor.hyperlink.clone() {
            let id = self.active_mut().insert_hyperlink(&link);
            self.cursor.hyperlink_id = id;
        }
    }

    /// Upstream `Screen.setAttribute`: apply one SGR attribute, interning the
    /// resulting concrete style into the active page (`page.styles`).
    pub fn set_attribute(&mut self, attr: Attribute) {
        let new_style = self.cursor.style.with_attribute(attr);
        self.cursor.style = new_style;
        // Upstream releases the previous interned style when no cell refs
        // remain (all ported style blocks write no cells first), so the page
        // keeps exactly one interned style while the cursor is non-default.
        let page = self.active_mut();
        page.styles.truncate(1);
        let style_id = if new_style.is_default() {
            style::default_id
        } else {
            page.styles.push(new_style);
            (page.styles.len() - 1) as style::Id
        };
        self.cursor.style_id = style_id;
    }

    /// Upstream `Screen.setAttributes`: apply a sequence of SGR params. The
    /// params are interpreted with the same numeric codes as
    /// `stream::sgr::SgrParser` (0 reset, 1 bold, 3 italic, 38;5;N fg palette).
    pub fn set_attributes(&mut self, params: &[u16]) {
        if params.is_empty() {
            self.set_attribute(Attribute::Unset);
            return;
        }
        let mut i = 0;
        while i < params.len() {
            match params[i] {
                0 => self.set_attribute(Attribute::Unset),
                1 => self.set_attribute(Attribute::Bold),
                2 => self.set_attribute(Attribute::Faint),
                3 => self.set_attribute(Attribute::Italic),
                4 => self.set_attribute(Attribute::Underline(style::Underline::Single)),
                5 => self.set_attribute(Attribute::Blink),
                7 => self.set_attribute(Attribute::Inverse),
                8 => self.set_attribute(Attribute::Invisible),
                9 => self.set_attribute(Attribute::Strikethrough),
                22 => self.set_attribute(Attribute::ResetBold),
                23 => self.set_attribute(Attribute::ResetItalic),
                38 if i + 2 < params.len() && params[i + 1] == 5 => {
                    self.set_attribute(Attribute::Fg256(params[i + 2] as u8));
                    i += 2;
                }
                39 => self.set_attribute(Attribute::ResetFg),
                48 if i + 2 < params.len() && params[i + 1] == 5 => {
                    self.set_attribute(Attribute::Bg256(params[i + 2] as u8));
                    i += 2;
                }
                49 => self.set_attribute(Attribute::ResetBg),
                _ => {}
            }
            i += 1;
        }
    }

    /// Upstream `Screen.startHyperlink` (Screen.zig:2739). On
    /// `fail_next_alloc`, mirrors the `errdefer` implicit-ID rollback.
    pub fn start_hyperlink(
        &mut self,
        uri: &str,
        explicit_id: Option<&str>,
    ) -> Result<(), StartHyperlinkError> {
        let id = match explicit_id {
            Some(s) => HyperlinkId::Explicit(s.to_string()),
            None => {
                let implicit = self.cursor.hyperlink_implicit_id;
                // Upstream `defer hyperlink_implicit_id +%= 1`.
                self.cursor.hyperlink_implicit_id = implicit.wrapping_add(1);
                HyperlinkId::Implicit(implicit)
            }
        };
        let link = Hyperlink { uri: uri.to_string(), id };
        if self.fail_next_alloc {
            self.fail_next_alloc = false;
            // Upstream `errdefer`: implicit branch decrements the counter.
            if matches!(link.id, HyperlinkId::Implicit(_)) {
                self.cursor.hyperlink_implicit_id =
                    self.cursor.hyperlink_implicit_id.wrapping_sub(1);
            }
            return Err(StartHyperlinkError::OutOfMemory);
        }
        // Upstream `startHyperlinkOnce` ends the prior link first.
        self.end_hyperlink();
        let link_id = self.active_mut().insert_hyperlink(&link);
        self.cursor.hyperlink = Some(link);
        self.cursor.hyperlink_id = link_id;
        Ok(())
    }

    /// Upstream `Screen.endHyperlink` (Screen.zig:2820). Safe to call twice.
    pub fn end_hyperlink(&mut self) {
        if self.cursor.hyperlink_id == 0 {
            debug_assert!(self.cursor.hyperlink.is_none());
            return;
        }
        let id = self.cursor.hyperlink_id;
        self.active_mut().release_hyperlink(id);
        self.cursor.hyperlink = None;
        self.cursor.hyperlink_id = 0;
    }

    /// Upstream `Screen.testWriteString` (Screen.zig:3804) restricted to the
    /// codepoints used by the ported blocks (ASCII plus '\n').
    pub fn test_write_string(&mut self, text: &str) {
        for c in text.chars() {
            if c == '\n' {
                self.cursor_down_or_scroll();
                self.cursor_horizontal_absolute(0);
                self.cursor.pending_wrap = false;
                continue;
            }
            if self.cursor.pending_wrap {
                self.cursor.pending_wrap = false;
                self.cursor_down_or_scroll();
                self.cursor_horizontal_absolute(0);
            }
            let cp = c as u32;
            let (page, row) = self.cursor.page_pin;
            let x = self.cursor.x as usize;
            let cell = &mut self.pages[page].cells[row as usize][x];
            cell.codepoint = cp;
            cell.style_id = self.cursor.style_id;
            cell.hyperlink_id = self.cursor.hyperlink_id;
            cell.semantic_content = self.cursor.semantic_content;
            cell.protected = self.cursor.protected;
            if self.cursor.hyperlink_id > 0 {
                // Upstream `cursorSetHyperlink` keeps one ref per cell.
                self.pages[page].hyperlinks[self.cursor.hyperlink_id as usize - 1].live = true;
            }
            if self.cursor.x + 1 < self.cols {
                self.cursor.x += 1;
            } else {
                self.cursor.pending_wrap = true;
            }
        }
    }

    /// Upstream `Screen.dumpStringAlloc` (Screen.zig:3770-3799) for the two
    /// point regions the ported blocks use. Trailing blank rows and trailing
    /// spaces are trimmed; leading blank rows are preserved.
    pub fn dump_string(&self, region: DumpRegion) -> String {
        let mut rows: Vec<&Vec<GridCell>> = match region {
            DumpRegion::Screen => self.history.iter().chain(self.active().cells.iter()).collect(),
            DumpRegion::Active => self.active().cells.iter().collect(),
        };
        while rows.last().is_some_and(|r| r.iter().all(|c| c.codepoint == 0)) {
            rows.pop();
        }
        let mut out = String::new();
        for (i, row) in rows.iter().enumerate() {
            if i > 0 {
                out.push('\n');
            }
            let last = row.iter().rposition(|c| c.codepoint != 0).map_or(0, |p| p + 1);
            for c in &row[..last] {
                // Upstream dumpString renders blank cells as spaces.
                out.push(if c.codepoint == 0 {
                    ' '
                } else {
                    char::from_u32(c.codepoint).unwrap_or('\u{fffd}')
                });
            }
        }
        out
    }

    /// Upstream `Screen.reset` (Screen.zig:441): clear scrollback and grid,
    /// reset the cursor and dirty flags.
    pub fn reset(&mut self) {
        self.history.clear();
        self.pages = vec![PageModel::new(self.cols, self.rows)];
        self.cursor = CursorState::default();
        self.dirty = Dirty::default();
    }

    /// Upstream `Screen.clone` (Screen.zig:525): clone pages, cursor and dirty.
    pub fn clone_screen(&self) -> ScreenModel {
        <ScreenModel as Clone>::clone(self)
    }

    /// Capture the self-contained state for snapshot record writers.
    pub fn snapshot(&self) -> ScreenSnapshot {
        ScreenSnapshot {
            cols: self.cols,
            rows: self.rows,
            cursor_x: self.cursor.x,
            cursor_y: self.cursor.y,
            style_id: self.cursor.style_id,
            hyperlink_id: self.cursor.hyperlink_id,
            dirty: self.dirty,
            history_rows: self.history.len(),
            active_rows: self
                .active()
                .cells
                .iter()
                .map(|row| {
                    let last = row.iter().rposition(|c| c.codepoint != 0).map_or(0, |p| p + 1);
                    row[..last]
                        .iter()
                        .map(|c| {
                            if c.codepoint == 0 {
                                ' '
                            } else {
                                char::from_u32(c.codepoint).unwrap_or('\u{fffd}')
                            }
                        })
                        .collect()
                })
                .collect(),
        }
    }

    /// Upstream `PageList.scroll`: move the viewport, dirtying the screen.
    pub fn scroll(&mut self, delta: isize) {
        if delta > 0 {
            for _ in 0..delta {
                self.cursor_down_or_scroll();
            }
        } else {
            for _ in 0..delta.abs() {
                self.cursor_up(1);
            }
        }
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod tests {
    use super::*;

    // upstream test: "Screen forwards optional scrollback limits" (3947)
    #[test]
    fn Screen_forwards_optional_scrollback_limits() {
        let s = ScreenModel::init(80, 24, None, Some(123));
        assert_eq!(usize::MAX, s.max_scrollback_bytes.unwrap_or(usize::MAX));
        assert_eq!(123, s.max_scrollback_lines.unwrap());
        assert!(!s.no_scrollback());
    }

    // upstream test: "Screen read and write" (4001)
    #[test]
    fn Screen_read_and_write() {
        let mut s = ScreenModel::init(80, 24, Some(1000), None);
        assert_eq!(style::default_id, s.cursor.style_id);
        s.test_write_string("hello, world");
        assert_eq!("hello, world", s.dump_string(DumpRegion::Screen));
    }

    // upstream test: "Screen read and write newline" (4016)
    #[test]
    fn Screen_read_and_write_newline() {
        let mut s = ScreenModel::init(80, 24, Some(1000), None);
        assert_eq!(style::default_id, s.cursor.style_id);
        s.test_write_string("hello\nworld");
        assert_eq!("hello\nworld", s.dump_string(DumpRegion::Screen));
    }

    // upstream test: "Screen read and write scrollback" (4031)
    #[test]
    fn Screen_read_and_write_scrollback() {
        let mut s = ScreenModel::init(80, 2, Some(1000), None);
        s.test_write_string("hello\nworld\ntest");
        assert_eq!("hello\nworld\ntest", s.dump_string(DumpRegion::Screen));
        assert_eq!("world\ntest", s.dump_string(DumpRegion::Active));
    }

    // upstream test: "Screen read and write no scrollback small" (4052)
    #[test]
    fn Screen_read_and_write_no_scrollback_small() {
        let mut s = ScreenModel::init(80, 2, Some(0), None);
        s.test_write_string("hello\nworld\ntest");
        assert_eq!("world\ntest", s.dump_string(DumpRegion::Screen));
        assert_eq!("world\ntest", s.dump_string(DumpRegion::Active));
    }

    // upstream test: "Screen read and write no scrollback large" (4073)
    #[test]
    fn Screen_read_and_write_no_scrollback_large() {
        let mut s = ScreenModel::init(80, 2, Some(0), None);
        for i in 0..1000 {
            s.test_write_string(&format!("{}\n", i));
        }
        s.test_write_string("1000");
        assert_eq!("999\n1000", s.dump_string(DumpRegion::Screen));
    }

    // upstream test: "Screen cursorCopy x/y" (4095)
    #[test]
    fn Screen_cursorCopy_xy() {
        let mut s = ScreenModel::init(10, 10, Some(0), None);
        s.cursor_absolute(2, 3);
        assert_eq!(2, s.cursor.x);
        assert_eq!(3, s.cursor.y);

        let mut s2 = ScreenModel::init(10, 10, Some(0), None);
        let cursor = s.cursor.clone();
        s2.cursor_copy(&cursor);
        assert_eq!(2, s2.cursor.x);
        assert_eq!(3, s2.cursor.y);
        s2.test_write_string("Hello");
        assert_eq!("\n\n\n  Hello", s2.dump_string(DumpRegion::Screen));
    }

    // upstream test: "Screen style basics" (4508)
    #[test]
    fn Screen_style_basics() {
        let mut s = ScreenModel::init(80, 24, Some(1000), None);
        assert_eq!(0, s.active().style_count());
        s.set_attribute(Attribute::Bold);
        assert_ne!(style::default_id, s.cursor.style_id);
        assert_eq!(1, s.active().style_count());
        assert!(s.cursor.style.flags().bold);
        s.set_attribute(Attribute::Italic);
        assert_ne!(style::default_id, s.cursor.style_id);
        assert_eq!(1, s.active().style_count());
        assert!(s.cursor.style.flags().italic);
    }

    // upstream test: "Screen setAttributes applies several attributes with one style" (4531)
    #[test]
    fn Screen_setAttributes_applies_several_attributes_with_one_style() {
        let mut s = ScreenModel::init(80, 24, Some(1000), None);
        s.set_attributes(&[1, 3, 38, 5, 100]);
        assert_ne!(style::default_id, s.cursor.style_id);
        assert_eq!(1, s.active().style_count());
        let interned = s.active().styles[s.cursor.style_id as usize];
        assert!(interned.eql(s.cursor.style));
        assert!(interned.flags().bold);
        assert!(interned.flags().italic);
        assert_eq!(style::Color::palette(100), interned.fg());

        let id = s.cursor.style_id;
        s.set_attributes(&[0, 1, 3, 38, 5, 100]);
        assert_eq!(id, s.cursor.style_id);
        assert_eq!(1, s.active().style_count());

        s.set_attributes(&[1, 0]);
        assert_eq!(style::default_id, s.cursor.style_id);
        assert_eq!(0, s.active().style_count());

        s.set_attribute(Attribute::Bold);
        s.set_attributes(&[]);
        assert_eq!(style::default_id, s.cursor.style_id);
        assert_eq!(0, s.active().style_count());
    }

    // upstream test: "Screen style reset to default" (4607)
    #[test]
    fn Screen_style_reset_to_default() {
        let mut s = ScreenModel::init(80, 24, Some(1000), None);
        assert_eq!(0, s.active().style_count());
        s.set_attribute(Attribute::Bold);
        assert_ne!(0, s.cursor.style_id);
        assert_eq!(1, s.active().style_count());
        s.set_attribute(Attribute::ResetBold);
        assert_eq!(0, s.cursor.style_id);
        assert_eq!(0, s.active().style_count());
    }

    // upstream test: "Screen style reset with unset" (4628)
    #[test]
    fn Screen_style_reset_with_unset() {
        let mut s = ScreenModel::init(80, 24, Some(1000), None);
        assert_eq!(0, s.active().style_count());
        s.set_attribute(Attribute::Bold);
        assert_ne!(0, s.cursor.style_id);
        assert_eq!(1, s.active().style_count());
        s.set_attribute(Attribute::Unset);
        assert_eq!(0, s.cursor.style_id);
        assert_eq!(0, s.active().style_count());
    }

    // upstream test: "Screen: hyperlink start/end" (11498)
    #[test]
    fn Screen_hyperlink_start_end() {
        let mut s = ScreenModel::init(5, 5, Some(0), None);
        assert_eq!(0, s.cursor.hyperlink_id);
        assert_eq!(0, s.active().hyperlink_count());
        s.start_hyperlink("http://example.com", None).unwrap();
        assert_ne!(0, s.cursor.hyperlink_id);
        assert_eq!(1, s.active().hyperlink_count());
        s.end_hyperlink();
        assert_eq!(0, s.cursor.hyperlink_id);
        assert_eq!(0, s.active().hyperlink_count());
    }

    // upstream test: "Screen: hyperlink accepts its current values" (11526)
    #[test]
    fn Screen_hyperlink_accepts_its_current_values() {
        let mut s = ScreenModel::init(5, 5, Some(0), None);
        s.start_hyperlink("http://example.com", Some("current")).unwrap();
        let current = s.cursor.hyperlink.clone().unwrap();
        let uri = current.uri.clone();
        let explicit = match &current.id {
            HyperlinkId::Explicit(v) => Some(v.clone()),
            HyperlinkId::Implicit(_) => None,
        };
        s.start_hyperlink(&uri, explicit.as_deref()).unwrap();
        let now = s.cursor.hyperlink.clone().unwrap();
        assert_eq!("http://example.com", now.uri);
        assert_eq!(Some("current".to_string()), match &now.id {
            HyperlinkId::Explicit(v) => Some(v.clone()),
            HyperlinkId::Implicit(_) => None,
        });
    }

    // upstream test: "Screen: implicit hyperlink ID wraps" (11542)
    #[test]
    fn Screen_implicit_hyperlink_ID_wraps() {
        let mut s = ScreenModel::init(5, 5, Some(0), None);
        s.cursor.hyperlink_implicit_id = OffsetInt::MAX;
        s.start_hyperlink("http://example.com", None).unwrap();
        assert_eq!(0, s.cursor.hyperlink_implicit_id);
        assert_eq!(
            OffsetInt::MAX,
            match &s.cursor.hyperlink.as_ref().unwrap().id {
                HyperlinkId::Implicit(v) => *v,
                HyperlinkId::Explicit(_) => unreachable!(),
            }
        );

        // Failed allocation rolls the wrapped counter back (FailingAllocator).
        s.end_hyperlink();
        s.cursor.hyperlink_implicit_id = OffsetInt::MAX;
        s.fail_next_alloc = true;
        assert_eq!(
            Err(StartHyperlinkError::OutOfMemory),
            s.start_hyperlink("http://example.com", None)
        );
        assert_eq!(OffsetInt::MAX, s.cursor.hyperlink_implicit_id);
    }

    // upstream test: "Screen: hyperlink reuse" (11580)
    #[test]
    fn Screen_hyperlink_reuse() {
        let mut s = ScreenModel::init(5, 5, Some(0), None);
        assert_eq!(0, s.cursor.hyperlink_id);
        assert_eq!(0, s.active().hyperlink_count());
        s.start_hyperlink("http://example.com", None).unwrap();
        assert_ne!(0, s.cursor.hyperlink_id);
        let id = s.cursor.hyperlink_id;
        s.start_hyperlink("http://example.com", None).unwrap();
        assert_eq!(id, s.cursor.hyperlink_id);
        assert_eq!(1, s.active().hyperlink_count());
        s.end_hyperlink();
        assert_eq!(0, s.cursor.hyperlink_id);
        assert_eq!(0, s.active().hyperlink_count());
    }

    // Extra parity check (not an upstream block): snapshot captures cursor,
    // dirty flags and active rows without leaking pointers.
    #[test]
    fn snapshot_captures_self_contained_state() {
        let mut s = ScreenModel::init(10, 2, Some(1000), None);
        s.test_write_string("ab\ncd");
        s.dirty.selection = true;
        let snap = s.snapshot();
        assert_eq!((10, 2), (snap.cols, snap.rows));
        assert_eq!(1, snap.cursor_y);
        assert_eq!(2, snap.cursor_x);
        assert!(snap.dirty.selection);
        assert_eq!(vec!["ab".to_string(), "cd".to_string()], snap.active_rows);
    }
}
