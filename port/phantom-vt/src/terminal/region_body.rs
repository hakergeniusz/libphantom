// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/Terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Terminal state-machine bodies for upstream `Terminal.zig:14000-15999` (T-0163e).
//!
//! That source range contains only the 82 behavioural test blocks; the bodies
//! they exercise are defined earlier in the same upstream file. This module is
//! a faithful translation of those bodies (cursor/cell/page arithmetic, wide
//! cells, grapheme clustering, hyperlinks, dirty tracking, margins, erase and
//! save/restore) into a self-contained model, following the T-0161/T-0162
//! precedent: the frozen `Terminal`/`Screen`/`PageList` seams stay untouched.

use crate::page::{CellCountInt, Coordinate, Point};
use crate::screen::formatter::model::{
    self as fmodel, Cell as FCell, PageModel as FPage, Row as FRow, TerminalModel as FTerminal,
};
use crate::screen::formatter::{
    Format, Options, ScreenContent, ScreenExtra, ScreenFormatter, Selection,
};
use crate::unicode::grapheme::BreakState;
use crate::unicode::{self, GraphemeWidthEffect};

/// Upstream `page.Cell.Wide`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Wide {
    #[default]
    Narrow,
    Wide,
    SpacerHead,
    SpacerTail,
}

/// Upstream `page.Cell.ContentTag` (only the tags these bodies write).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ContentTag {
    #[default]
    Codepoint,
    CodepointGrapheme,
    BgRgb,
}

/// Upstream `screen.CursorStyle` flags used by SGR (bold) plus a bg color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StyleState {
    pub bold: bool,
    pub bg: Option<Rgb>,
}

/// Upstream `Cell.RGB` direct-color value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

/// Upstream `page.Cell` fields used by the ported bodies and assertions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellState {
    pub cp: u32,
    pub wide: Wide,
    pub tag: ContentTag,
    pub style: StyleState,
    pub hyperlink: u32,
    pub protected: bool,
    pub grapheme: Vec<u32>,
    /// Mirrors `Cell.hasText`: a codepoint cell with a non-zero codepoint.
    pub has_text: bool,
}

impl Default for CellState {
    fn default() -> Self {
        CellState {
            cp: 0,
            wide: Wide::Narrow,
            tag: ContentTag::Codepoint,
            style: StyleState::default(),
            hyperlink: 0,
            protected: false,
            grapheme: Vec::new(),
            has_text: false,
        }
    }
}

/// Upstream `page.Row` fields used by the ported bodies.
#[derive(Debug, Clone)]
pub struct RowState {
    pub cells: Vec<CellState>,
    pub wrap: bool,
    pub wrap_continuation: bool,
    pub dirty: bool,
    pub written: bool,
    pub kitty_placeholder: bool,
}

impl RowState {
    fn new(cols: usize) -> Self {
        RowState {
            cells: vec![CellState::default(); cols],
            wrap: false,
            wrap_continuation: false,
            dirty: false,
            written: false,
            kitty_placeholder: false,
        }
    }
}

/// Upstream `ansi.ProtectedMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProtectedMode {
    #[default]
    None,
    Iso,
    Dec,
}

/// Upstream `csi.EraseLine` variants exercised by this region.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EraseLine {
    Right,
    Left,
    Complete,
}

/// Upstream `sgr.Attribute` variants exercised by this region.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attribute {
    Bold,
    Unset,
    DirectColorBg(Rgb),
}

/// Stand-in for upstream `Terminal.Error` (the ported bodies in this region
/// only return `InvalidValue`/`OutOfMemory`; neither is triggered here).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InvalidValue,
    OutOfMemory,
    Io,
}

/// Upstream `Terminal` modes exercised by this region.
#[derive(Debug, Clone, Copy)]
pub struct Modes {
    pub origin: bool,
    pub wraparound: bool,
    pub insert: bool,
    pub enable_left_and_right_margin: bool,
    pub grapheme_cluster: bool,
    pub linefeed: bool,
}

impl Default for Modes {
    fn default() -> Self {
        Modes {
            origin: false,
            wraparound: true,
            insert: false,
            enable_left_and_right_margin: false,
            grapheme_cluster: false,
            linefeed: false,
        }
    }
}

/// Upstream `Screen.Cursor` fields used by the ported bodies.
#[derive(Debug, Clone)]
pub struct CursorState {
    pub x: usize,
    pub y: usize,
    pub pending_wrap: bool,
    pub protected: bool,
    pub style: StyleState,
    pub hyperlink_id: u32,
    /// Upstream `semantic_content`: 0 output, 1 prompt, 2 input.
    pub semantic: u8,
    /// Upstream `charset.GR` slot (only the save/restore test inspects it).
    pub gr: u8,
}

impl Default for CursorState {
    fn default() -> Self {
        CursorState {
            x: 0,
            y: 0,
            pending_wrap: false,
            protected: false,
            style: StyleState::default(),
            hyperlink_id: 0,
            semantic: 0,
            gr: 2,
        }
    }
}

/// Upstream `Screen.SavedCursor`.
#[derive(Debug, Clone)]
pub struct SavedCursor {
    pub x: usize,
    pub y: usize,
    pub style: StyleState,
    pub protected: bool,
    pub pending_wrap: bool,
    pub origin: bool,
    pub gr: u8,
    pub hyperlink_id: u32,
}

/// Upstream `Terminal.scrolling_region`.
#[derive(Debug, Clone, Copy)]
pub struct Region {
    pub top: usize,
    pub bottom: usize,
    pub left: usize,
    pub right: usize,
}

/// A live/dead entry in the page hyperlink set (upstream `RefCountedSet`).
#[derive(Debug, Clone)]
pub struct HyperlinkEntry {
    pub uri: String,
    pub live: bool,
    pub refs: usize,
}

/// Self-contained Terminal body model for this region. `grid` is the active
/// screen area, `history` the rows scrolled off its top.
#[derive(Debug, Clone)]
pub struct TerminalModel {
    pub cols: usize,
    pub rows: usize,
    pub grid: Vec<RowState>,
    pub history: Vec<RowState>,
    pub scrolling_region: Region,
    pub modes: Modes,
    pub cursor: CursorState,
    pub saved: Option<SavedCursor>,
    pub protected_mode: ProtectedMode,
    pub hyperlinks: Vec<HyperlinkEntry>,
    pub previous_char: Option<u32>,
    /// Stand-in for the upstream `manualStyleUpdate` OutOfSpace tripwire:
    /// when set, `restoreCursor` must fall back to the default style.
    pub fail_style_update: bool,
}

impl TerminalModel {
    /// Upstream `Terminal.init`: zero dimensions are rejected before any
    /// allocation; defaults come from `Options`/`ModeState.default`.
    pub fn new(cols: usize, rows: usize) -> Option<TerminalModel> {
        if cols == 0 || rows == 0 {
            return None;
        }
        Some(TerminalModel {
            cols,
            rows,
            grid: (0..rows).map(|_| RowState::new(cols)).collect(),
            history: Vec::new(),
            scrolling_region: Region {
                top: 0,
                bottom: rows - 1,
                left: 0,
                right: cols - 1,
            },
            modes: Modes::default(),
            cursor: CursorState::default(),
            saved: None,
            protected_mode: ProtectedMode::None,
            hyperlinks: Vec::new(),
            previous_char: None,
            fail_style_update: false,
        })
    }

    // ---- cell / row access -------------------------------------------------

    fn blank_cell(&self) -> CellState {
        let mut cell = CellState::default();
        if let Some(rgb) = self.cursor.style.bg {
            cell.tag = ContentTag::BgRgb;
            cell.style.bg = Some(rgb);
        }
        cell
    }

    fn clear_cells(&mut self, y: usize, start: usize, end: usize) {
        if start >= end || y >= self.grid.len() {
            return;
        }
        let blank = self.blank_cell();
        if end.saturating_sub(start) >= self.cols {
            self.grid[y].kitty_placeholder = false;
        }
        for x in start..end.min(self.cols) {
            let link = self.grid[y].cells[x].hyperlink;
            if link > 0 {
                self.release_hyperlink(link);
            }
            self.grid[y].cells[x] = blank.clone();
        }
    }

    fn clear_unprotected_cells(&mut self, y: usize, start: usize, end: usize) {
        let mut x0 = start;
        while x0 < end {
            while x0 < end && self.grid[y].cells[x0].protected {
                x0 += 1;
            }
            if x0 >= end {
                break;
            }
            let mut x1 = x0 + 1;
            while x1 < end && !self.grid[y].cells[x1].protected {
                x1 += 1;
            }
            self.clear_cells(y, x0, x1);
            x0 = x1;
        }
    }

    /// Upstream `Screen.splitCellBoundary`.
    fn split_cell_boundary(&mut self, x: usize) {
        let y = self.cursor.y;
        if x == self.cols {
            if !self.grid[y].wrap {
                return;
            }
            if self.grid[y].cells[self.cols - 1].wide == Wide::SpacerHead {
                self.clear_cells(y, self.cols - 1, self.cols);
            }
            return;
        }
        if (x == 0 || x == 1) && self.grid[y].wrap_continuation {
            if self.grid[y].cells[0].wide == Wide::Wide && y > 0 {
                let last = self.grid[y - 1].cells.len() - 1;
                if self.grid[y - 1].cells[last].wide == Wide::SpacerHead {
                    self.clear_cells(y - 1, last, last + 1);
                    self.grid[y - 1].dirty = true;
                }
            }
        }
        if x == 0 {
            return;
        }
        if self.grid[y].cells[x - 1].wide == Wide::Wide {
            self.clear_cells(y, x - 1, (x + 1).min(self.cols));
        }
    }

    fn mark_dirty(&mut self) {
        if self.cursor.y < self.grid.len() {
            self.grid[self.cursor.y].dirty = true;
        }
    }

    /// Upstream `Screen.cursorResetWrap`.
    fn cursor_reset_wrap(&mut self) {
        self.cursor.pending_wrap = false;
        let y = self.cursor.y;
        if y >= self.grid.len() || !self.grid[y].wrap {
            return;
        }
        self.grid[y].wrap = false;
        if y + 1 < self.grid.len() {
            self.grid[y + 1].wrap_continuation = false;
        }
    }

    /// Upstream `Screen.cursorMarkDirty` plus the row's `markWritten` flag.
    fn cursor_mark_written(&mut self) {
        if self.cursor.y < self.grid.len() {
            self.grid[self.cursor.y].written = true;
        }
    }

    /// Upstream `isDirty`/`clearDirty` at a `page.Point`.
    pub fn is_dirty(&self, pt: Point) -> bool {
        let c: Coordinate = pt.coord();
        match pt {
            Point::History(_) => self.history.get(c.y as usize).is_some_and(|r| r.dirty),
            Point::Screen(_) => {
                let y = c.y as usize;
                if y < self.history.len() {
                    self.history[y].dirty
                } else {
                    self.grid
                        .get(y - self.history.len())
                        .is_some_and(|r| r.dirty)
                }
            }
            Point::Active(_) | Point::Viewport(_) => {
                self.grid.get(c.y as usize).is_some_and(|r| r.dirty)
            }
        }
    }

    pub fn clear_dirty(&mut self) {
        for row in self.grid.iter_mut().chain(self.history.iter_mut()) {
            row.dirty = false;
        }
    }

    // ---- hyperlink set -----------------------------------------------------

    fn insert_hyperlink(&mut self, uri: &str) -> u32 {
        if let Some(i) = self.hyperlinks.iter().position(|e| e.live && e.uri == uri) {
            self.hyperlinks[i].refs += 1;
            return (i + 1) as u32;
        }
        if let Some(i) = self.hyperlinks.iter().position(|e| !e.live) {
            self.hyperlinks[i] = HyperlinkEntry {
                uri: uri.to_string(),
                live: true,
                refs: 1,
            };
            return (i + 1) as u32;
        }
        self.hyperlinks.push(HyperlinkEntry {
            uri: uri.to_string(),
            live: true,
            refs: 1,
        });
        self.hyperlinks.len() as u32
    }

    fn release_hyperlink(&mut self, id: u32) {
        if let Some(e) = self.hyperlinks.get_mut(id as usize - 1) {
            if e.refs > 0 {
                e.refs -= 1;
            }
            if e.refs == 0 {
                e.live = false;
            }
        }
    }

    /// Upstream `Screen.startHyperlinkOnce`.
    pub fn start_hyperlink(&mut self, uri: &str, _explicit_id: Option<&str>) {
        self.end_hyperlink();
        let id = self.insert_hyperlink(uri);
        self.cursor.hyperlink_id = id;
    }

    /// Upstream `Screen.endHyperlink`.
    pub fn end_hyperlink(&mut self) {
        if self.cursor.hyperlink_id == 0 {
            return;
        }
        self.release_hyperlink(self.cursor.hyperlink_id);
        self.cursor.hyperlink_id = 0;
    }

    pub fn hyperlink_count(&self) -> usize {
        self.hyperlinks.iter().filter(|e| e.live).count()
    }

    pub fn lookup_hyperlink(&self, x: usize, y: usize) -> Option<u32> {
        let id = self.grid.get(y)?.cells.get(x)?.hyperlink;
        if id > 0 && self.hyperlinks.get(id as usize - 1).is_some_and(|e| e.live) {
            Some(id)
        } else {
            None
        }
    }

    // ---- cursor movement ---------------------------------------------------

    /// Upstream `Screen.cursorHorizontalAbsolute`.
    pub fn cursor_horizontal_absolute(&mut self, x: usize) {
        self.cursor.x = x.min(self.cols.saturating_sub(1));
        self.cursor.page_pin_sync();
    }

    /// Upstream `Screen.cursorAbsolute`.
    pub fn cursor_absolute(&mut self, x: usize, y: usize) {
        self.cursor.x = x.min(self.cols.saturating_sub(1));
        self.cursor.y = y.min(self.rows.saturating_sub(1));
    }

    /// Upstream `Screen.cursorRight`.
    pub fn cursor_right(&mut self, n: usize) {
        self.cursor.x = self
            .cursor
            .x
            .saturating_add(n)
            .min(self.cols.saturating_sub(1));
    }

    /// Upstream `Screen.cursorLeft`.
    pub fn cursor_left(&mut self, n: usize) {
        self.cursor.x = self.cursor.x.saturating_sub(n);
    }

    /// Upstream `Terminal.carriageReturn`.
    pub fn carriage_return(&mut self) {
        self.cursor.pending_wrap = false;
        let x = if self.modes.origin {
            self.scrolling_region.left
        } else if self.cursor.x >= self.scrolling_region.left {
            self.scrolling_region.left
        } else {
            0
        };
        self.cursor_horizontal_absolute(x);
    }

    /// Upstream `Terminal.index`: move down one row or scroll the region up.
    pub fn index(&mut self) {
        // Upstream `Terminal.index` unsets pending wrap before moving.
        self.cursor.pending_wrap = false;
        let y = self.cursor.y;
        if y < self.scrolling_region.bottom {
            self.cursor.y = y + 1;
            return;
        }
        let top = self.scrolling_region.top;
        let bottom = self.scrolling_region.bottom;
        if top == 0 {
            let blank = RowState::new(self.cols);
            if self.grid[0].written {
                self.history.push(self.grid.remove(0));
            } else {
                self.grid.remove(0);
            }
            self.grid.push(blank);
        } else {
            let row = self.grid.remove(top);
            self.grid.insert(bottom, row);
            self.grid[bottom] = RowState::new(self.cols);
        }
        self.cursor.y = bottom;
    }

    /// Upstream `Terminal.linefeed`.
    pub fn linefeed(&mut self) {
        self.index();
        if self.modes.linefeed {
            self.carriage_return();
        }
    }

    // ---- SGR / protected mode ----------------------------------------------

    /// Upstream `Terminal.setAttribute` for the attributes in this region.
    pub fn set_attribute(&mut self, attr: Attribute) -> Result<(), Error> {
        match attr {
            Attribute::Bold => self.cursor.style.bold = true,
            Attribute::Unset => self.cursor.style = StyleState::default(),
            Attribute::DirectColorBg(rgb) => self.cursor.style.bg = Some(rgb),
        }
        Ok(())
    }

    /// Upstream `Terminal.setProtectedMode`.
    pub fn set_protected_mode(&mut self, mode: crate::stream::ansi::ProtectedMode) {
        use crate::stream::ansi::ProtectedMode as P;
        match mode {
            P::Off => self.cursor.protected = false,
            P::Iso => {
                self.cursor.protected = true;
                self.protected_mode = ProtectedMode::Iso;
            }
            P::Dec => {
                self.cursor.protected = true;
                self.protected_mode = ProtectedMode::Dec;
            }
        }
    }

    // ---- write path --------------------------------------------------------

    /// Upstream `Terminal.writeCell`.
    fn write_cell(&mut self, cp: u32, wide: Wide) {
        let x = self.cursor.x;
        let y = self.cursor.y;
        let old = self.grid[y].cells[x].wide;
        if old != wide {
            match old {
                Wide::Narrow => {}
                Wide::Wide => {
                    if x + 1 < self.cols {
                        self.grid[y].cells[x + 1] = self.blank_cell();
                        if y > 0 && x <= 1 {
                            let last = self.cols - 1;
                            if self.grid[y - 1].cells[last].wide == Wide::SpacerHead {
                                self.grid[y - 1].cells[last].wide = Wide::Narrow;
                            }
                        }
                    }
                }
                Wide::SpacerTail => {
                    if x > 0 {
                        self.grid[y].cells[x - 1] = self.blank_cell();
                        if y > 0 && x <= 1 {
                            let last = self.cols - 1;
                            if self.grid[y - 1].cells[last].wide == Wide::SpacerHead {
                                self.grid[y - 1].cells[last].wide = Wide::Narrow;
                            }
                        }
                    }
                }
                Wide::SpacerHead => {}
            }
        }
        let had_hyperlink = self.grid[y].cells[x].hyperlink;
        if had_hyperlink > 0 {
            self.release_hyperlink(had_hyperlink);
        }
        let style = self.cursor.style;
        let protected = self.cursor.protected;
        let link = self.cursor.hyperlink_id;
        if link > 0 {
            if let Some(e) = self.hyperlinks.get_mut(link as usize - 1) {
                e.refs += 1;
            }
        }
        let cell = &mut self.grid[y].cells[x];
        cell.cp = cp;
        cell.wide = wide;
        cell.grapheme.clear();
        cell.has_text = cp != 0 && !matches!(wide, Wide::SpacerHead | Wide::SpacerTail);
        cell.tag = ContentTag::Codepoint;
        cell.style = style;
        cell.protected = protected;
        cell.hyperlink = link;
        if cp == 0x10_EEEE {
            self.grid[y].kitty_placeholder = true;
        }
        self.cursor_mark_written();
        self.mark_dirty();
    }

    /// Upstream `Terminal.printWrap`.
    fn print_wrap(&mut self) {
        let x = self.cursor.x;
        let mark_wrap = x == self.cols - 1;
        if mark_wrap {
            self.grid[self.cursor.y].wrap = true;
        }
        let semantic = self.cursor.semantic;
        self.index();
        self.cursor_horizontal_absolute(self.scrolling_region.left);
        self.cursor.semantic = semantic;
        if mark_wrap && self.cursor.y < self.grid.len() {
            self.grid[self.cursor.y].wrap_continuation = true;
        }
    }

    fn append_grapheme(&mut self, x: usize, y: usize, cp: u32) {
        let cell = &mut self.grid[y].cells[x];
        cell.grapheme.push(cp);
        cell.tag = ContentTag::CodepointGrapheme;
        self.grid[y].dirty = true;
    }

    /// Upstream `Terminal.print` (Terminal.zig:1893).
    pub fn print(&mut self, c: u32) -> Result<(), Error> {
        self.print_inner(c);
        Ok(())
    }

    fn print_inner(&mut self, c: u32) {
        let mut right_limit = if self.cursor.x > self.scrolling_region.right {
            self.cols
        } else {
            self.scrolling_region.right + 1
        };

        if c > 255 && self.modes.grapheme_cluster && self.cursor.x > 0 {
            let left: usize = if self.modes.wraparound {
                usize::from(!self.cursor.pending_wrap)
            } else if self.cursor.x != right_limit - 1 {
                1
            } else {
                usize::from(self.cell_at_cursor().cp == 0)
            };
            let immediate = self.cursor.x.saturating_sub(left);
            let prev_x = if immediate < self.cols
                && self.grid[self.cursor.y].cells[immediate].wide == Wide::SpacerTail
            {
                self.cursor.x.saturating_sub(left + 1)
            } else {
                immediate
            }
            .min(self.cols.saturating_sub(1));
            if self.grid[self.cursor.y].cells[prev_x].cp != 0 {
                let mut previous_cp = self.grid[self.cursor.y].cells[prev_x].cp;
                let mut state = BreakState::DEFAULT;
                let mut gps = self.grid[self.cursor.y].cells[prev_x].grapheme.clone();
                // Feed stored grapheme codepoints through the state machine.
                for cp2 in &gps {
                    unicode::graphemeBreak(
                        unicode::table.get(previous_cp).grapheme_break(),
                        unicode::table.get(*cp2).grapheme_break(),
                        &mut state,
                    );
                    previous_cp = *cp2;
                }
                let grapheme_break = unicode::graphemeBreak(
                    unicode::table.get(previous_cp).grapheme_break(),
                    unicode::table.get(c).grapheme_break(),
                    &mut state,
                );
                if !grapheme_break {
                    match unicode::graphemeWidthEffect(previous_cp, c) {
                        GraphemeWidthEffect::Ignore => return,
                        GraphemeWidthEffect::Wide => {
                            let mut base_x = prev_x;
                            if self.grid[self.cursor.y].cells[prev_x].wide != Wide::Wide {
                                self.cursor_left(self.cursor.x - prev_x);
                                if self.cursor.x == right_limit.saturating_sub(1) {
                                    if !self.modes.wraparound {
                                        return;
                                    }
                                    let row_wrap = right_limit == self.cols;
                                    if row_wrap {
                                        self.grid[self.cursor.y].wrap = true;
                                    }
                                    let prev_cp = self.cell_at_cursor().cp;
                                    gps = self.cell_at_cursor().grapheme.clone();
                                    self.write_cell(
                                        0,
                                        if row_wrap {
                                            Wide::SpacerHead
                                        } else {
                                            Wide::Narrow
                                        },
                                    );
                                    self.print_wrap();
                                    right_limit = self.scrolling_region.right + 1;
                                    base_x = self.cursor.x;
                                    self.write_cell(prev_cp, Wide::Wide);
                                    for cp in gps {
                                        self.append_grapheme(base_x, self.cursor.y, cp);
                                    }
                                } else {
                                    self.grid[self.cursor.y].cells[base_x].wide = Wide::Wide;
                                }
                                self.cursor_right(1);
                                self.write_cell(0, Wide::SpacerTail);
                                if self.cursor.x == right_limit.saturating_sub(1) {
                                    self.cursor.pending_wrap = true;
                                } else {
                                    self.cursor_right(1);
                                }
                            }
                            self.grid[self.cursor.y].cells[base_x].wide = Wide::Wide;
                            self.append_grapheme(base_x, self.cursor.y, c);
                            return;
                        }
                        GraphemeWidthEffect::Narrow => {
                            if self.grid[self.cursor.y].cells[prev_x].wide == Wide::Wide {
                                let distance = self.cursor.x - prev_x;
                                let tail = self.cursor.x.saturating_sub(distance) + 1;
                                if tail < self.cols {
                                    self.grid[self.cursor.y].cells[tail] = self.blank_cell();
                                }
                                self.cursor.pending_wrap = false;
                                let nx = tail.min(right_limit.saturating_sub(1));
                                self.cursor_horizontal_absolute(nx);
                            }
                        }
                        GraphemeWidthEffect::NoChange => {}
                    }
                    self.append_grapheme(prev_x, self.cursor.y, c);
                    return;
                }
            }
        }

        let width = if c <= 0xFF {
            1usize
        } else {
            unicode::codepointWidth(c) as usize
        };

        if width == 0 {
            if self.modes.grapheme_cluster {
                return;
            }
            let left = usize::from(self.modes.wraparound && self.cursor.pending_wrap);
            if self.cursor.x == 0 && left == 1 {
                return;
            }
            let immediate = self.cursor.x.saturating_sub(left);
            let prev_x = if immediate < self.cols
                && self.grid[self.cursor.y].cells[immediate].wide == Wide::SpacerTail
            {
                self.cursor.x.saturating_sub(left + 1).min(self.cols - 1)
            } else {
                immediate.min(self.cols - 1)
            };
            let prev = &self.grid[self.cursor.y].cells[prev_x];
            if !prev.has_text {
                return;
            }
            if (c == 0xFE0F || c == 0xFE0E)
                && unicode::table.get(prev.cp).grapheme_break()
                    != crate::unicode::props::GraphemeBreakNoControl::ExtendedPictographic
            {
                return;
            }
            self.append_grapheme(prev_x, self.cursor.y, c);
            return;
        }

        self.previous_char = Some(c);
        if self.cursor.pending_wrap {
            if self.modes.wraparound {
                self.print_wrap();
                right_limit = self.scrolling_region.right + 1;
            } else {
                self.cursor.pending_wrap = false;
            }
        }
        if self.modes.insert && self.cursor.x + width < self.cols {
            self.insert_blanks(width);
        }

        if width == 1 {
            self.write_cell(c, Wide::Narrow);
        } else if right_limit.saturating_sub(self.scrolling_region.left) > 1 {
            if self.cursor.x == right_limit - 1 {
                if !self.modes.wraparound {
                    return;
                }
                if right_limit == self.cols {
                    self.grid[self.cursor.y].wrap = true;
                    self.write_cell(0, Wide::SpacerHead);
                } else {
                    self.write_cell(0, Wide::Narrow);
                }
                self.print_wrap();
                right_limit = self.scrolling_region.right + 1;
            }
            self.write_cell(c, Wide::Wide);
            self.cursor_right(1);
            self.write_cell(0, Wide::SpacerTail);
        } else {
            self.write_cell(0, Wide::Narrow);
        }

        if self.cursor.x == right_limit.saturating_sub(1) {
            self.cursor.pending_wrap = true;
        } else {
            self.cursor_right(1);
        }
    }

    fn cell_at_cursor(&self) -> &CellState {
        &self.grid[self.cursor.y].cells[self.cursor.x.min(self.cols - 1)]
    }

    pub fn print_string(&mut self, s: &str) -> Result<(), Error> {
        for c in s.chars() {
            if c == '\n' {
                // Upstream `Terminal.printString` sends CR then LF.
                self.carriage_return();
                self.linefeed();
                continue;
            }
            if c == '\r' {
                self.carriage_return();
                continue;
            }
            self.print(c as u32)?;
        }
        Ok(())
    }

    pub fn print_slice(&mut self, cps: &[u32]) -> Result<(), Error> {
        for &cp in cps {
            self.print(cp)?;
        }
        Ok(())
    }

    // ---- insert/delete -----------------------------------------------------

    /// Upstream `Terminal.insertBlanks` (Terminal.zig:4092).
    pub fn insert_blanks(&mut self, count: usize) {
        self.cursor.pending_wrap = false;
        if count == 0 {
            return;
        }
        let x = self.cursor.x;
        let y = self.cursor.y;
        if x < self.scrolling_region.left || x > self.scrolling_region.right {
            return;
        }
        if self.grid[y].cells[x].wide == Wide::SpacerTail && x > 0 {
            self.clear_cells(y, x - 1, x + 1);
        }
        let rem = self.scrolling_region.right - x + 1;
        let right_cell = x + rem - 1;
        if right_cell < self.cols && self.grid[y].cells[right_cell].wide == Wide::Wide {
            self.clear_cells(y, right_cell, (right_cell + 2).min(self.cols));
        }
        let adjusted = count.min(rem);
        let scroll_amount = rem - adjusted;
        if scroll_amount > 0 {
            let end = x + scroll_amount - 1;
            if end < self.cols && self.grid[y].cells[end].wide == Wide::Wide {
                self.clear_cells(y, end, (end + 2).min(self.cols));
            }
            for i in (x..=end).rev() {
                self.grid[y].cells.swap(i, i + adjusted);
            }
        }
        self.clear_cells(y, x, x + adjusted);
        self.grid[y].dirty = true;
    }

    /// Upstream `Terminal.deleteChars` (Terminal.zig:4193).
    pub fn delete_chars(&mut self, count_req: usize) {
        if count_req == 0 {
            return;
        }
        let x0 = self.cursor.x;
        let y = self.cursor.y;
        if x0 < self.scrolling_region.left || x0 > self.scrolling_region.right {
            return;
        }
        let rem = self.scrolling_region.right - x0 + 1;
        let count = count_req.min(rem);
        self.split_cell_boundary(x0);
        self.split_cell_boundary(x0 + count);
        self.split_cell_boundary(self.scrolling_region.right + 1);
        let scroll_amount = rem - count;
        if scroll_amount > 0 {
            let right = x0 + scroll_amount - 1;
            for i in x0..=right {
                self.grid[y].cells.swap(i, i + count);
            }
        }
        self.clear_cells(y, x0 + scroll_amount, x0 + rem);
        self.cursor_reset_wrap();
        self.grid[y].dirty = true;
    }

    fn cursor_in_scrolling_region(&self) -> bool {
        let c = &self.cursor;
        c.x >= self.scrolling_region.left
            && c.x <= self.scrolling_region.right
            && c.y >= self.scrolling_region.top
            && c.y <= self.scrolling_region.bottom
    }

    /// Upstream `Terminal.insertColumns` (DECIC).
    pub fn insert_columns(&mut self, count: usize) {
        if !self.cursor_in_scrolling_region() {
            return;
        }
        let old_x = self.cursor.x;
        let old_y = self.cursor.y;
        for y in self.scrolling_region.top..=self.scrolling_region.bottom {
            self.cursor_absolute(old_x, y);
            self.insert_blanks(count);
        }
        self.cursor_absolute(old_x, old_y);
    }

    /// Upstream `Terminal.deleteColumns` (DECDC).
    pub fn delete_columns(&mut self, count: usize) {
        if !self.cursor_in_scrolling_region() {
            return;
        }
        let old_x = self.cursor.x;
        let old_y = self.cursor.y;
        for y in self.scrolling_region.top..=self.scrolling_region.bottom {
            self.cursor_absolute(old_x, y);
            self.delete_chars(count);
        }
        self.cursor_absolute(old_x, old_y);
    }

    /// Upstream `Terminal.backIndex` (DECBI).
    pub fn back_index(&mut self) {
        self.cursor.pending_wrap = false;
        if self.cursor.x == self.scrolling_region.left {
            self.insert_columns(1);
            return;
        }
        if self.cursor.x > 0 {
            self.cursor_left(1);
        }
    }

    /// Upstream `Terminal.forwardIndex` (DECFI).
    pub fn forward_index(&mut self) {
        self.cursor.pending_wrap = false;
        if self.cursor.x == self.scrolling_region.right {
            let old_x = self.cursor.x;
            let old_y = self.cursor.y;
            self.cursor_absolute(self.scrolling_region.left, old_y);
            self.delete_columns(1);
            self.cursor_absolute(old_x, old_y);
            return;
        }
        if self.cursor.x < self.cols - 1 {
            self.cursor_right(1);
        }
    }

    /// Upstream `Terminal.eraseChars`.
    pub fn erase_chars(&mut self, count_req: usize) {
        let remaining = self.cols.saturating_sub(self.cursor.x);
        let mut end = remaining.min(count_req.max(1));
        if end != remaining {
            let last = self.cursor.x + end - 1;
            if self.grid[self.cursor.y].cells[last].wide == Wide::Wide {
                end += 1;
            }
        }
        self.split_cell_boundary(self.cursor.x);
        self.split_cell_boundary(self.cursor.x + end);
        self.cursor_reset_wrap();
        self.mark_dirty();
        let y = self.cursor.y;
        if self.protected_mode != ProtectedMode::Iso {
            self.clear_cells(y, self.cursor.x, self.cursor.x + end);
        } else {
            self.clear_unprotected_cells(y, self.cursor.x, self.cursor.x + end);
        }
    }

    /// Upstream `Terminal.eraseLine` (Terminal.zig:4387).
    pub fn erase_line(&mut self, mode: EraseLine, protected_req: bool) {
        let (start, end) = match mode {
            EraseLine::Right => {
                let mut x = self.cursor.x;
                if x > 0 && self.cell_at_cursor().wide == Wide::SpacerTail {
                    x -= 1;
                }
                self.cursor_reset_wrap();
                (x, self.cols)
            }
            EraseLine::Left => {
                let mut x = self.cursor.x;
                if self.cell_at_cursor().wide == Wide::Wide {
                    x += 1;
                }
                (0, x + 1)
            }
            EraseLine::Complete => {
                self.cursor_reset_wrap();
                (0, self.cols)
            }
        };
        self.cursor.pending_wrap = false;
        self.mark_dirty();
        let protected = self.protected_mode == ProtectedMode::Iso || protected_req;
        let y = self.cursor.y;
        if !protected {
            self.clear_cells(y, start, end);
        } else {
            self.clear_unprotected_cells(y, start, end);
        }
    }

    // ---- cursor position / margins ----------------------------------------

    /// Upstream `Terminal.setCursorPos` (Terminal.zig:3235).
    pub fn set_cursor_pos(&mut self, row_req: usize, col_req: usize) {
        let (x_offset, y_offset, x_max, y_max) = if self.modes.origin {
            (
                self.scrolling_region.left,
                self.scrolling_region.top,
                self.scrolling_region.right + 1,
                self.scrolling_region.bottom + 1,
            )
        } else {
            (0, 0, self.cols, self.rows)
        };
        self.cursor.pending_wrap = false;
        let row = if row_req == 0 { 1 } else { row_req };
        let col = if col_req == 0 { 1 } else { col_req };
        let x = x_max.min(col.saturating_add(x_offset)).saturating_sub(1);
        let y = y_max.min(row.saturating_add(y_offset)).saturating_sub(1);
        if y == self.cursor.y {
            if x > self.cursor.x {
                self.cursor_right(x - self.cursor.x);
            } else {
                self.cursor_left(self.cursor.x - x);
            }
            return;
        }
        self.cursor_absolute(x, y);
    }

    fn cursor_pos_for_set(&self) -> (usize, usize) {
        let origin = self.modes.origin;
        (
            self.cursor
                .y
                .saturating_sub(if origin { self.scrolling_region.top } else { 0 })
                + 1,
            self.cursor.x.saturating_sub(if origin {
                self.scrolling_region.left
            } else {
                0
            }) + 1,
        )
    }

    pub fn set_cursor_row(&mut self, row: usize) {
        let col = self.cursor_pos_for_set().1;
        self.set_cursor_pos(row, col);
    }

    pub fn set_cursor_col(&mut self, col: usize) {
        let row = self.cursor_pos_for_set().0;
        self.set_cursor_pos(row, col);
    }

    pub fn cursor_row_relative(&mut self, count: usize) {
        let (row, col) = self.cursor_pos_for_set();
        self.set_cursor_pos(row.saturating_add(count), col);
    }

    pub fn cursor_col_relative(&mut self, count: usize) {
        let (row, col) = self.cursor_pos_for_set();
        self.set_cursor_pos(row, col.saturating_add(count));
    }

    /// Upstream `Terminal.setTopAndBottomMargin`.
    pub fn set_top_and_bottom_margin(&mut self, top_req: usize, bottom_req: usize) {
        let top = top_req.max(1);
        let bottom = if bottom_req == 0 {
            self.rows
        } else {
            bottom_req.min(self.rows)
        };
        if top >= bottom {
            return;
        }
        self.scrolling_region.top = top - 1;
        self.scrolling_region.bottom = bottom - 1;
        self.set_cursor_pos(1, 1);
    }

    /// Upstream `Terminal.setLeftAndRightMargin` (DECSLRM).
    pub fn set_left_and_right_margin(&mut self, left_req: usize, right_req: usize) {
        if !self.modes.enable_left_and_right_margin {
            return;
        }
        let left = left_req.max(1);
        let right = if right_req == 0 {
            self.cols
        } else {
            right_req.min(self.cols)
        };
        if left >= right {
            return;
        }
        self.scrolling_region.left = left - 1;
        self.scrolling_region.right = right - 1;
        self.set_cursor_pos(1, 1);
    }

    // ---- save / restore ----------------------------------------------------

    pub fn save_cursor(&mut self) {
        self.saved = Some(SavedCursor {
            x: self.cursor.x,
            y: self.cursor.y,
            style: self.cursor.style,
            protected: self.cursor.protected,
            pending_wrap: self.cursor.pending_wrap,
            origin: self.modes.origin,
            gr: self.cursor.gr,
            hyperlink_id: self.cursor.hyperlink_id,
        });
    }

    pub fn restore_cursor(&mut self) {
        let saved = self.saved.clone().unwrap_or(SavedCursor {
            x: 0,
            y: 0,
            style: StyleState::default(),
            protected: false,
            pending_wrap: false,
            origin: false,
            gr: 2,
            hyperlink_id: 0,
        });
        // Upstream sets the style first because manualStyleUpdate can fail;
        // on any error it reverts to the default style and continues restoring
        // the rest of the cursor state.
        if self.fail_style_update {
            self.fail_style_update = false;
            self.cursor.style = StyleState::default();
        } else {
            self.cursor.style = saved.style;
        }
        self.cursor.gr = saved.gr;
        self.modes.origin = saved.origin;
        self.cursor.pending_wrap = saved.pending_wrap;
        self.cursor.protected = saved.protected;
        self.cursor.hyperlink_id = saved.hyperlink_id;
        self.cursor_absolute(saved.x.min(self.cols - 1), saved.y.min(self.rows - 1));
    }

    /// Upstream `Terminal.resize` geometry (reflow is out of scope for this
    /// region; only the save/restore clamping test uses it).
    pub fn resize(&mut self, cols: usize, rows: usize) {
        if cols == 0 || rows == 0 {
            return;
        }
        self.cols = cols;
        self.rows = rows;
        self.grid.resize_with(rows, || RowState::new(cols));
        for row in self.grid.iter_mut() {
            row.cells.resize_with(cols, CellState::default);
        }
        self.scrolling_region = Region {
            top: 0,
            bottom: rows - 1,
            left: 0,
            right: cols - 1,
        };
        self.cursor_absolute(self.cursor.x, self.cursor.y);
    }

    // ---- dump --------------------------------------------------------------

    fn fmt_page(&self) -> FTerminal {
        let page_rows: Vec<FRow> = self
            .grid
            .iter()
            .map(|r| FRow {
                cells: r
                    .cells
                    .iter()
                    .map(|c| FCell {
                        cp: c.cp,
                        tag: match c.tag {
                            ContentTag::Codepoint => fmodel::ContentTag::Codepoint,
                            ContentTag::CodepointGrapheme => fmodel::ContentTag::CodepointGrapheme,
                            ContentTag::BgRgb => fmodel::ContentTag::BgRgb,
                        },
                        style_id: 0,
                        hyperlink: None,
                        wide: match c.wide {
                            Wide::Narrow => fmodel::Wide::Narrow,
                            Wide::Wide => fmodel::Wide::Wide,
                            Wide::SpacerHead => fmodel::Wide::SpacerHead,
                            Wide::SpacerTail => fmodel::Wide::SpacerTail,
                        },
                        bg: c.style.bg.map(|rgb| {
                            fmodel::BgColor::Rgb(crate::screen::color::Rgb {
                                r: rgb.r,
                                g: rgb.g,
                                b: rgb.b,
                            })
                        }),
                        grapheme: c.grapheme.clone(),
                        has_text: c.has_text,
                    })
                    .collect(),
                wrap: r.wrap,
                wrap_continuation: r.wrap_continuation,
            })
            .collect();
        let styles = vec![crate::screen::style::Style::empty()];
        let pages = vec![FPage {
            cols: self.cols as CellCountInt,
            rows: self.rows as CellCountInt,
            rows_data: page_rows,
            styles,
            hyperlinks: Vec::new(),
        }];
        FTerminal {
            cols: self.cols as CellCountInt,
            rows: self.rows as CellCountInt,
            pages,
            cursor: fmodel::CursorState {
                x: self.cursor.x as CellCountInt,
                y: self.cursor.y as u32,
                pending_wrap: self.cursor.pending_wrap,
                protected: self.cursor.protected,
                style: crate::screen::style::Style::empty(),
                hyperlink: None,
                page_node: 0,
                page_y: self.cursor.y as CellCountInt,
                page_cell_wide: fmodel::Wide::Narrow,
                page_cell_has_text: false,
            },
            palette: crate::screen::color::DEFAULT,
            modes: Vec::new(),
            tabstops: Vec::new(),
            scrolling_region: fmodel::Region {
                top: self.scrolling_region.top as CellCountInt,
                bottom: self.scrolling_region.bottom as CellCountInt,
                left: self.scrolling_region.left as CellCountInt,
                right: self.scrolling_region.right as CellCountInt,
            },
            flags: fmodel::TerminalFlags::default(),
            pwd: String::new(),
            charsets: fmodel::CharsetState::default(),
            kitty_keyboard_flags: 0,
        }
    }

    fn dump(&self, unwrap: bool) -> String {
        let fmt = self.fmt_page();
        let mut opts = Options::plain();
        opts.emit = Format::Plain;
        opts.unwrap = unwrap;
        opts.trim = false;
        let mut formatter = ScreenFormatter::init(&fmt, opts);
        formatter.content = ScreenContent::Selection(Some(Selection {
            start: fmodel::PinModel {
                node: 0,
                x: 0,
                y: 0,
            },
            end: fmodel::PinModel {
                node: 0,
                x: (self.cols - 1) as CellCountInt,
                y: (self.rows - 1) as CellCountInt,
            },
            rectangle: false,
        }));
        formatter.extra = ScreenExtra::none;
        let mut out = String::new();
        formatter.format(&mut out);
        out
    }

    /// Upstream `Terminal.plainString`.
    pub fn plain_string(&self) -> String {
        self.dump(false)
    }

    /// Upstream `Terminal.plainStringUnwrapped`.
    pub fn plain_string_unwrapped(&self) -> String {
        self.dump(true)
    }

    /// Upstream `page.graphemeCount` for the whole active page.
    pub fn grapheme_count_page(&self) -> usize {
        self.grid
            .iter()
            .flat_map(|r| r.cells.iter())
            .filter(|c| !c.grapheme.is_empty())
            .count()
    }

    /// Whether one cell carries grapheme data.
    pub fn grapheme_count(&self, x: usize, y: usize) -> usize {
        self.grid
            .get(y)
            .and_then(|r| r.cells.get(x))
            .map_or(0, |c| usize::from(!c.grapheme.is_empty()))
    }

    /// Upstream `Screen.assertIntegrity` (no-op over the model's invariants).
    pub fn assert_integrity(&self) {
        assert!(self.grid.len() == self.rows);
        assert!(self.grid.iter().all(|r| r.cells.len() == self.cols));
    }
}

impl CursorState {
    fn page_pin_sync(&mut self) {}
}

#[cfg(test)]
mod tests;
