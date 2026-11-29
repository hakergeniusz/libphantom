// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/Terminal.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/Screen.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/PageList.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! T-0173 function cluster: print/plainString, scroll/resize/reflow and the
//! erase/insert/delete editing paths of upstream `Terminal.zig`.
//!
//! Translation notes (D11/D2): upstream's `Screen.Cursor` carries a text
//! `style`, `protected`, `hyperlink_id`, `semantic_content` and a saved-cursor
//! snapshot. This port's `screen::Cursor` now carries `pen`/`style_id`, so
//! `fc_write_cell` takes the active text style from the cursor exactly as
//! upstream `Terminal.writeCell` does (Terminal.zig:2405); it no longer
//! inherits the style of the cell being overwritten. Saved-cursor state has
//! its own owner on this seam. Specific upstream behaviours still deferred
//! are listed as fresh waivers in `notes/coverage/T-0173.md`.

#[cfg(test)]
mod tests;

use super::*;
use crate::page::cell::{Cell as RawCell, Wide as CellWide};
use crate::stream::Mode;
use crate::unicode::props::GraphemeBreakNoControl;

/// Upstream `Row.wrap_continuation` bit 33 (page.zig row layout).
const ROW_WRAP_CONTINUATION_BIT: u64 = 1 << 33;

/// Upstream Screen.cursorCopy payload for modal screen switches.
#[derive(Clone, Copy)]
struct FcCursorSnapshot {
    x: crate::page::CellCountInt,
    y: u32,
    style: crate::screen::CursorStyle,
    pen: crate::screen::style::Style,
    protected: bool,
    pending_wrap: bool,
    hyperlink_id: u32,
    semantic_content: crate::screen::body::SemanticContent,
    semantic_content_clear_eol: bool,
}

#[inline]
fn ensure_grid(page: &mut crate::page::Page) {
    let need = page.size.rows as usize * page.size.cols as usize;
    if page.cells.len() < need {
        page.cells.resize(need, crate::page::Cell(0));
    }
    if page.rows.len() < page.size.rows as usize {
        page.rows
            .resize(page.size.rows as usize, crate::page::Row(0));
    }
}

#[inline]
fn cell_offset(page: &crate::page::Page, x: usize, y: usize) -> Option<usize> {
    if y >= page.size.rows as usize || x >= page.size.cols as usize {
        return None;
    }
    let i = y * page.size.cols as usize + x;
    (i < page.cells.len()).then_some(i)
}

#[inline]
fn blank_with_style(style_id: crate::screen::StyleId) -> crate::page::Cell {
    crate::page::Cell(RawCell::styled(style_id).0)
}

/// Upstream `Screen.clearCells` over a row span. The style ID is retained
/// because the thin seam has no separate `cursor.style` pen.
fn clear_span(page: &mut crate::page::Page, y: usize, start: usize, end: usize) {
    ensure_grid(page);
    for x in start..end.min(page.size.cols as usize) {
        if let Some(i) = cell_offset(page, x, y) {
            let style = page.cells[i].styleId();
            page.cells[i] = blank_with_style(style);
            page.cells[i].setDirty();
        }
    }
    if let Some(row) = page.rows.get_mut(y) {
        row.setDirty();
    }
}

fn mark_row_written(page: &mut crate::page::Page, y: usize) {
    if let Some(row) = page.rows.get_mut(y) {
        row.setDirty();
    }
}

/// Upstream rowClearWrap / rowClearWrapContinuation (Terminal.zig).
fn fc_clear_row_wrap(t: &mut Terminal, y: usize, continuation: bool) {
    let Some(page) = t
        .screens
        .activeScreenMut()
        .and_then(|s| s.pages.pages.last_mut())
    else {
        return;
    };
    if let Some(row) = page.rows.get_mut(y) {
        if continuation {
            row.0 &= !ROW_WRAP_CONTINUATION_BIT;
        } else {
            row.setWrap(false);
        }
    }
}

fn mark_terminal_row(t: &mut Terminal, y: usize) {
    if let Some(page) = t
        .screens
        .activeScreenMut()
        .and_then(|s| s.pages.pages.last_mut())
    {
        if let Some(row) = page.rows.get_mut(y) {
            row.setDirty();
        }
    }
}

impl Terminal {
    // ---- write path --------------------------------------------------------

    /// Upstream `Terminal.writeCell` (Terminal.zig:2301) over the owned page
    /// grid. T-0180 applies the upstream `printCell` charset mapping: UTF-8
    /// and ASCII pass through, single-shift is consumed once, and codepoints
    /// above 0xFF are never remapped (Terminal.zig:2278-2295). The style comes
    /// from the cursor's active pen (`Terminal.zig:2405`), not from the cell
    /// being overwritten (T-0192 STYLE_RUNS root cause).
    pub(crate) fn fc_write_cell(&mut self, c: u32, wide: CellWide) {
        let (x, y, style, hyperlink_id) = match self.screens.activeScreen() {
            Some(s) => (
                s.cursor.x as usize,
                s.cursor.y as usize,
                s.cursor.style_id,
                s.cursor.hyperlink_id,
            ),
            None => return,
        };
        let Some(page) = self
            .screens
            .activeScreenMut()
            .and_then(|s| s.pages.pages.last_mut())
        else {
            return;
        };
        ensure_grid(page);
        let Some(i) = cell_offset(page, x, y) else {
            return;
        };
        let old = page.cells[i];
        let had_hyperlink = old.hasHyperlink();
        if old.wide() != wide {
            match old.wide() {
                CellWide::Narrow => {}
                CellWide::Wide => {
                    if x + 1 < page.size.cols as usize {
                        clear_span(page, y, x + 1, x + 2);
                    }
                    if y > 0 && x <= 1 {
                        let last = page.size.cols as usize - 1;
                        if let Some(h) = cell_offset(page, last, y - 1) {
                            if page.cells[h].wide() == CellWide::SpacerHead {
                                page.cells[h].setWide(CellWide::Narrow);
                            }
                        }
                    }
                }
                CellWide::SpacerTail => {
                    if x > 0 {
                        clear_span(page, y, x - 1, x);
                    }
                    if y > 0 && x <= 1 {
                        let last = page.size.cols as usize - 1;
                        if let Some(h) = cell_offset(page, last, y - 1) {
                            if page.cells[h].wide() == CellWide::SpacerHead {
                                page.cells[h].setWide(CellWide::Narrow);
                            }
                        }
                    }
                }
                CellWide::SpacerHead => {}
            }
        }
        let set = self.charset.take_for_print(c);
        let mapped = if c <= 0xFF
            && matches!(set, crate::stream::Charset::British | crate::stream::Charset::DecSpecial)
        {
            crate::stream::charsetTableFn(set)[c as usize] as u32
        } else {
            c
        };
        let mut cell = crate::page::Cell(RawCell::init(mapped).withStyleId(style).withWide(wide).0);
        cell.setDirty();
        page.cells[i] = cell;
        // Upstream Terminal.writeCell (Terminal.zig:2430-2448): carry the
        // cursor's active OSC 8 link onto the written cell, otherwise clear a
        // link left by the previous cell contents.
        if hyperlink_id > 0 {
            let uri = page
                .hyperlink_set
                .items
                .get(hyperlink_id as usize - 1)
                .map(|link| link.uri.clone());
            if let Some(uri) = uri {
                if let Ok(uri) = std::str::from_utf8(&uri) {
                    let mut written = page.cells[i];
                    let _ = page.insertHyperlink(&mut written, uri);
                    page.cells[i] = written;
                }
            }
        } else if had_hyperlink {
            let mut written = page.cells[i];
            page.clearHyperlink(&mut written);
            page.cells[i] = written;
        }
        mark_row_written(page, y);
    }

    /// Upstream `Terminal.printWrap` (Terminal.zig:2451). Semantic prompt
    /// carry-over is skipped: neither `screen::Cursor` nor `page::Row` exposes
    /// a semantic-prompt setter on this seam (fresh waiver).
    pub(crate) fn fc_print_wrap(&mut self) -> Result<(), Error> {
        let (x, y, cols) = match self.screens.activeScreen() {
            Some(s) => (s.cursor.x as usize, s.cursor.y as usize, self.cols as usize),
            None => return Ok(()),
        };
        let mark_wrap = x == cols.saturating_sub(1);
        if mark_wrap {
            if let Some(page) = self
                .screens
                .activeScreenMut()
                .and_then(|s| s.pages.pages.last_mut())
            {
                if let Some(row) = page.rows.get_mut(y) {
                    row.setWrap(true);
                }
            }
        }
        // Upstream Terminal.zig:2459-2478 saves the semantic content before
        // index() and restores it (plus a continuation tag on the new row).
        let old_semantic = self
            .screens
            .activeScreen()
            .map(|s| (s.cursor.semantic_content, s.cursor.semantic_content_clear_eol));
        self.fc_index()?;
        let (left, next_y) = {
            let Some(s) = self.screens.activeScreenMut() else {
                return Ok(());
            };
            // Upstream Terminal.zig:2467 uses the origin-aware helper rather
            // than assigning the raw left margin.
            s.cursorHorizontalAbsolute(self.scrolling_region.left as crate::page::CellCountInt);
            if let Some((content, clear_eol)) = old_semantic {
                s.cursor.semantic_content = content;
                s.cursor.semantic_content_clear_eol = clear_eol;
            }
            (s.cursor.x as usize, s.cursor.y as usize)
        };
        let _ = left;
        if let (Some((crate::screen::body::SemanticContent::Prompt, _)), Some(page)) = (
            old_semantic,
            self.screens
                .activeScreenMut()
                .and_then(|s| s.pages.pages.last_mut()),
        ) {
            if let Some(row) = page.rows.get_mut(next_y) {
                row.setSemanticPrompt(2); // upstream Row.SemanticPrompt.prompt_continuation
            }
        }
        if mark_wrap {
            if let Some(page) = self
                .screens
                .activeScreenMut()
                .and_then(|s| s.pages.pages.last_mut())
            {
                if let Some(row) = page.rows.get_mut(next_y) {
                    row.0 |= ROW_WRAP_CONTINUATION_BIT;
                }
            }
        }
        Ok(())
    }

    /// Upstream `Terminal.print` (Terminal.zig:1893). The batched
    /// `printSlice` fast paths are an optimization that upstream documents as
    /// semantically identical to calling `print` per codepoint, so the port
    /// uses the scalar path (no premature optimization, PLAN section 11).
    pub(crate) fn fc_print(&mut self, c: u32) -> Result<(), Error> {
        if self.status_display != crate::stream::ansi::StatusDisplay::Main {
            return Ok(());
        }
        let cols = self.cols as usize;
        let mut right_limit = if self
            .screens
            .activeScreen()
            .map_or(0, |s| s.cursor.x as usize)
            > self.scrolling_region.right
        {
            cols
        } else {
            self.scrolling_region.right + 1
        };

        // Upstream applies grapheme clustering (mode 2027) before the width
        // lookup (Terminal.zig:1926-2126). The cluster state machine, including
        // the VS15/VS16 width transition, is ported in `fc_try_grapheme_attach`
        // using the per-cell vector in `page::Page::grapheme_map`.
        if c > 255 && self.modes.get(Mode::grapheme_cluster) {
            if crate::unicode::codepointWidth(c) == 0 {
                // A combining mark consumes the pending single shift even
                // when it clusters with the preceding cell (T-0180).
                self.charset.single_shift = None;
            }
            if self.fc_try_grapheme_attach(c, right_limit)? {
                return Ok(());
            }
        }

        let width = if c <= 0xFF {
            1usize
        } else {
            crate::unicode::codepointWidth(c) as usize
        };

        if width == 0 {
            // T-0180: a single shift is consumed by the next printed
            // codepoint, including a zero-width combining mark (Terminal.zig:8296).
            self.charset.single_shift = None;
            // Upstream attaches zero-width codepoints to the preceding cell.
            if self.modes.get(Mode::grapheme_cluster) {
                return Ok(());
            }
            let (x, y) = match self.screens.activeScreen() {
                Some(s) => (s.cursor.x as usize, s.cursor.y as usize),
                None => return Ok(()),
            };
            // Upstream Terminal.zig:2151: with wraparound and a pending wrap
            // the character being attached is still under the cursor (left 0);
            // otherwise it is the cell to the left (left 1).
            let pending_wrap = self
                .screens
                .activeScreen()
                .is_some_and(|s| s.cursor.pending_wrap);
            let left = if self.modes.get(Mode::wraparound) && pending_wrap {
                0usize
            } else {
                1usize
            };
            if x == 0 && left == 1 {
                return Ok(());
            }
            let immediate = x.saturating_sub(left);
            let prev_x = self
                .spacer_base(immediate, y)
                .unwrap_or(immediate)
                .min(cols.saturating_sub(1));
            let prev_cp = self.cell_codepoint(prev_x, y).unwrap_or(0);
            if prev_cp == 0 {
                return Ok(());
            }
            if (c == 0xFE0F || c == 0xFE0E)
                && crate::unicode::table.get(prev_cp).grapheme_break()
                    != GraphemeBreakNoControl::ExtendedPictographic
            {
                return Ok(());
            }
            self.append_grapheme(prev_x, y, c);
            return Ok(());
        }

        self.previous_char = Some(c);
        if self
            .screens
            .activeScreen()
            .is_some_and(|s| s.cursor.pending_wrap)
        {
            if self.modes.get(Mode::wraparound) {
                self.fc_print_wrap()?;
                // Upstream Terminal.zig:2192 refreshes the effective right
                // limit after wrapping before deciding cell placement.
                right_limit = self.scrolling_region.right + 1;
            } else if let Some(s) = self.screens.activeScreenMut() {
                s.cursor.pending_wrap = false;
            }
        }
        if self.modes.get(Mode::insert) {
            let x = self
                .screens
                .activeScreen()
                .map_or(0, |s| s.cursor.x as usize);
            if x + width < cols {
                self.fc_insert_blanks(width);
            }
        }

        if width == 1 {
            self.fc_write_cell(c, CellWide::Narrow);
        } else if right_limit.saturating_sub(self.scrolling_region.left) > 1 {
            let x = self
                .screens
                .activeScreen()
                .map_or(0, |s| s.cursor.x as usize);
            if x == right_limit.saturating_sub(1) {
                if !self.modes.get(Mode::wraparound) {
                    return Ok(());
                }
                let spacer_head = right_limit == cols;
                let wrap_y = y_of(self);
                if let Some(page) = self
                    .screens
                    .activeScreenMut()
                    .and_then(|s| s.pages.pages.last_mut())
                {
                    if let Some(row) = page.rows.get_mut(wrap_y) {
                        row.setWrap(true);
                    }
                }
                self.fc_write_cell(
                    0,
                    if spacer_head {
                        CellWide::SpacerHead
                    } else {
                        CellWide::Narrow
                    },
                );
                self.fc_print_wrap()?;
                // Upstream Terminal.zig:2243 refreshes the limit here; the
                // shared trailing recompute below yields the same value.
            }
            self.fc_write_cell(c, CellWide::Wide);
            if let Some(s) = self.screens.activeScreenMut() {
                s.cursorRight(1);
            }
            self.fc_write_cell(0, CellWide::SpacerTail);
        } else {
            self.fc_write_cell(0, CellWide::Narrow);
        }

        // Recompute the limit after a possible wrap, as upstream does.
        let x = self
            .screens
            .activeScreen()
            .map_or(0, |s| s.cursor.x as usize);
        right_limit = if x > self.scrolling_region.right {
            cols
        } else {
            self.scrolling_region.right + 1
        };
        if x == right_limit.saturating_sub(1) {
            if let Some(s) = self.screens.activeScreenMut() {
                s.cursor.pending_wrap = true;
            }
        } else if let Some(s) = self.screens.activeScreenMut() {
            s.cursorRight(1);
        }
        Ok(())
    }

    // ---- small cell/row accessors ------------------------------------------

    fn cell_codepoint(&self, x: usize, y: usize) -> Option<u32> {
        let page = self.screens.activeScreen()?.pages.pages.last()?;
        cell_offset(page, x, y).map(|i| page.cells[i].codepoint())
    }

    fn spacer_base(&self, x: usize, y: usize) -> Option<usize> {
        let page = self.screens.activeScreen()?.pages.pages.last()?;
        let i = cell_offset(page, x, y)?;
        if page.cells[i].wide() == CellWide::SpacerTail && x > 0 {
            Some(x - 1)
        } else {
            Some(x)
        }
    }

    /// Upstream `Screen.appendGrapheme`: append to the grapheme vector keyed by
    /// the cell's offset in the page. The Rust `Page::appendGrapheme` derives
    /// its key from the cell's address, which is not stable for the copied
    /// `Cell` this seam owns; write the index-keyed entry directly so the
    /// dumpers (and `Page.graphemeCount`) resolve the same cell.
    fn append_grapheme(&mut self, x: usize, y: usize, cp: u32) {
        let Some(page) = self
            .screens
            .activeScreenMut()
            .and_then(|s| s.pages.pages.last_mut())
        else {
            return;
        };
        ensure_grid(page);
        let Some(i) = cell_offset(page, x, y) else {
            return;
        };
        if let Some((_, cps)) = page.grapheme_map.entries.iter_mut().find(|(k, _)| *k == i) {
            cps.push(cp);
        } else {
            page.grapheme_map.entries.push((i, vec![cp]));
        }
        page.grapheme_alloc.bytes.extend_from_slice(&cp.to_le_bytes());
        // Upstream `Cell.setGrapheme` only changes the content tag; the
        // `page::Cell::setGrapheme` stand-in replaces the codepoint and drops
        // the wide bits. Restore the base cell and flip just the tag bit.
        let base_cp = page.cells[i].codepoint();
        let preserved = page.cells[i].0 & !((0x1f_ffffu64) << 2);
        page.cells[i] = crate::page::Cell(
            preserved | ((base_cp as u64 & 0x1f_ffff) << 2) | 1,
        );
        if let Some(row) = page.rows.get_mut(y) {
            row.0 |= 1 << 34; // upstream `Row.grapheme`
        }
    }

    /// Grapheme data stored on a cell, keyed by its page offset. Mirrors
    /// upstream `cursor.page_pin.grapheme(cell)`.
    fn grapheme_data(&self, x: usize, y: usize) -> Vec<u32> {
        let Some(page) = self.screens.activeScreen().and_then(|s| s.pages.pages.last()) else {
            return Vec::new();
        };
        if !self.cell_has_text(x, y) {
            return Vec::new();
        }
        let Some(i) = cell_offset(page, x, y) else {
            return Vec::new();
        };
        page.grapheme_map
            .entries
            .iter()
            .find(|(k, _)| *k == i)
            .map_or_else(Vec::new, |(_, cps)| cps.clone())
    }

    fn cell_has_text(&self, x: usize, y: usize) -> bool {
        let Some(page) = self.screens.activeScreen().and_then(|s| s.pages.pages.last()) else {
            return false;
        };
        cell_offset(page, x, y).is_some_and(|i| page.cells[i].codepoint() != 0)
    }

    fn set_cell_wide(&mut self, x: usize, y: usize, wide: CellWide) {
        let Some(page) = self
            .screens
            .activeScreenMut()
            .and_then(|s| s.pages.pages.last_mut())
        else {
            return;
        };
        ensure_grid(page);
        if let Some(i) = cell_offset(page, x, y) {
            page.cells[i].setWide(wide);
            mark_row_written(page, y);
        }
    }

    /// Mode-2027 clustering: return `true` when `c` was consumed as a
    /// continuation of the previous cell. 1:1 with upstream
    /// `Terminal.print` (Terminal.zig:1926-2125), including the VS15 narrow
    /// and VS16/emoji-modifier wide transitions.
    fn fc_try_grapheme_attach(&mut self, c: u32, right_limit: usize) -> Result<bool, Error> {
        let (x, y) = match self.screens.activeScreen() {
            Some(s) if s.cursor.x > 0 => (s.cursor.x as usize, s.cursor.y as usize),
            _ => return Ok(false),
        };
        let pending_wrap = self
            .screens
            .activeScreen()
            .is_some_and(|s| s.cursor.pending_wrap);

        // Terminal.zig:1941-1954: choose the cell to attach to.
        let left: usize = if self.modes.get(Mode::wraparound) {
            usize::from(!pending_wrap)
        } else if x != right_limit.saturating_sub(1) {
            1
        } else {
            usize::from(!self.cell_has_text(x, y))
        };
        let immediate = x.saturating_sub(left);
        let prev_x = self
            .spacer_base(immediate, y)
            .unwrap_or(immediate)
            .min(self.cols.saturating_sub(1) as usize);
        // Terminal.zig:1960-1966: a spacer tail means the real cell is one
        // further left, and the cursor distance grows with it.
        let prev_left = left + usize::from(prev_x != immediate);
        let mut prev_cp = match self.cell_codepoint(prev_x, y) {
            Some(cp) if cp != 0 => cp,
            _ => return Ok(false),
        };

        // Terminal.zig:1974-2001: feed already-stored graphemes into the
        // break state so a late-enabled mode 2027 sees the same boundary.
        let mut state = crate::unicode::grapheme::BreakState::DEFAULT;
        for cp2 in self.grapheme_data(prev_x, y) {
            let _ = crate::unicode::graphemeBreak(
                crate::unicode::table.get(prev_cp).grapheme_break(),
                crate::unicode::table.get(cp2).grapheme_break(),
                &mut state,
            );
            prev_cp = cp2;
        }
        if crate::unicode::graphemeBreak(
            crate::unicode::table.get(prev_cp).grapheme_break(),
            crate::unicode::table.get(c).grapheme_break(),
            &mut state,
        ) {
            return Ok(false);
        }

        // Terminal.zig:2006-2115: width effect on the existing cluster.
        let mut attach_x = prev_x;
        let mut attach_y = y;
        match crate::unicode::graphemeWidthEffect(prev_cp, c) {
            crate::unicode::GraphemeWidthEffect::Ignore => return Ok(true),
            crate::unicode::GraphemeWidthEffect::Wide => {
                let already_wide = self.cell_wide(attach_x, attach_y) == Some(CellWide::Wide);
                if !already_wide {
                    self.cursorLeft(prev_left);
                    let at_edge = self
                        .screens
                        .activeScreen()
                        .is_some_and(|s| s.cursor.x as usize == right_limit.saturating_sub(1));
                    if at_edge {
                        if !self.modes.get(Mode::wraparound) {
                            return Ok(true);
                        }
                        let row_wrap = right_limit == self.cols as usize;
                        if row_wrap {
                            if let Some(page) = self
                                .screens
                                .activeScreenMut()
                                .and_then(|s| s.pages.pages.last_mut())
                            {
                                if let Some(row) = page.rows.get_mut(attach_y) {
                                    row.setWrap(true);
                                }
                            }
                        }
                        let saved_graphemes = self.grapheme_data(attach_x, attach_y);
                        self.fc_write_cell(0, if row_wrap { CellWide::SpacerHead } else { CellWide::Narrow });
                        self.fc_print_wrap()?;
                        attach_y = self
                            .screens
                            .activeScreen()
                            .map_or(attach_y, |s| s.cursor.y as usize);
                        attach_x = self
                            .screens
                            .activeScreen()
                            .map_or(attach_x, |s| s.cursor.x as usize);
                        self.fc_write_cell(prev_cp, CellWide::Wide);
                        for cp2 in saved_graphemes {
                            self.append_grapheme(attach_x, attach_y, cp2);
                        }
                    } else {
                        self.set_cell_wide(attach_x, attach_y, CellWide::Wide);
                    }
                    self.cursorRight(1);
                    self.fc_write_cell(0, CellWide::SpacerTail);
                    let pending = self
                        .screens
                        .activeScreen()
                        .is_some_and(|s| s.cursor.x as usize == right_limit.saturating_sub(1));
                    if pending {
                        if let Some(s) = self.screens.activeScreenMut() {
                            s.cursor.pending_wrap = true;
                        }
                    } else {
                        self.cursorRight(1);
                    }
                }
            }
            crate::unicode::GraphemeWidthEffect::Narrow => {
                let is_wide = self.cell_wide(attach_x, attach_y) == Some(CellWide::Wide);
                if is_wide {
                    self.set_cell_wide(attach_x, attach_y, CellWide::Narrow);
                    let base_x = self
                        .screens
                        .activeScreen()
                        .map_or(attach_x, |s| s.cursor.x as usize)
                        .saturating_sub(prev_left);
                    if base_x < self.cols.saturating_sub(1) as usize {
                        self.set_cell_wide(base_x + 1, attach_y, CellWide::Narrow);
                    }
                    if let Some(s) = self.screens.activeScreenMut() {
                        s.cursor.pending_wrap = false;
                    }
                    let target = base_x.saturating_add(1).min(right_limit.saturating_sub(1));
                    if let Some(s) = self.screens.activeScreenMut() {
                        s.cursorHorizontalAbsolute(target as crate::page::CellCountInt);
                    }
                }
            }
            crate::unicode::GraphemeWidthEffect::NoChange => {}
        }

        // Terminal.zig:2122-2124: append and mark dirty.
        self.append_grapheme(attach_x, attach_y, c);
        self.mark_row_written_for(attach_y);
        Ok(true)
    }

    fn cell_wide(&self, x: usize, y: usize) -> Option<CellWide> {
        let page = self.screens.activeScreen()?.pages.pages.last()?;
        cell_offset(page, x, y).map(|i| page.cells[i].wide())
    }

    fn mark_row_written_for(&mut self, y: usize) {
        mark_terminal_row(self, y);
    }

    // ---- print family ------------------------------------------------------

    pub(crate) fn fc_print_string(&mut self, s: &str) -> Result<(), Error> {
        for c in s.chars() {
            if c == '\n' {
                self.fc_carriage_return();
                self.fc_linefeed()?;
            } else {
                self.fc_print(c as u32)?;
            }
        }
        Ok(())
    }

    pub(crate) fn fc_print_slice(&mut self, cps: &[u32]) -> Result<(), Error> {
        for &cp in cps {
            self.fc_print(cp)?;
        }
        Ok(())
    }

    pub(crate) fn fc_print_slice_ascii(&mut self, bytes: &[u8]) -> Result<(), Error> {
        for &b in bytes {
            self.fc_print(b as u32)?;
        }
        Ok(())
    }

    pub(crate) fn fc_print_repeat(&mut self, count: usize) -> Result<(), Error> {
        let Some(c) = self.previous_char else {
            return Ok(());
        };
        let mut remaining = count.max(1);
        let cps = vec![c; 4096];
        while remaining > 0 {
            let n = remaining.min(cps.len());
            self.fc_print_slice(&cps[..n])?;
            remaining -= n;
        }
        Ok(())
    }

    // ---- cursor movement ---------------------------------------------------

    pub(crate) fn fc_carriage_return(&mut self) {
        let Some(s) = self.screens.activeScreenMut() else {
            return;
        };
        s.cursor.pending_wrap = false;
        let x = if self.modes.get(Mode::origin) {
            self.scrolling_region.left
        } else if s.cursor.x as usize >= self.scrolling_region.left {
            self.scrolling_region.left
        } else {
            0
        };
        s.cursorHorizontalAbsolute(x as crate::page::CellCountInt);
    }

    pub(crate) fn fc_linefeed(&mut self) -> Result<(), Error> {
        self.fc_index()?;
        if self.modes.get(Mode::linefeed) {
            self.fc_carriage_return();
        }
        Ok(())
    }

    pub(crate) fn fc_backspace(&mut self) {
        self.fc_cursor_left(1);
    }

    pub(crate) fn fc_cursor_up(&mut self, count_req: usize) {
        let Some(s) = self.screens.activeScreenMut() else {
            return;
        };
        s.cursor.pending_wrap = false;
        let y = s.cursor.y as usize;
        let max = if y >= self.scrolling_region.top {
            y - self.scrolling_region.top
        } else {
            y
        };
        let count = max.min(count_req.max(1));
        s.cursorUp(count as crate::page::CellCountInt);
    }

    pub(crate) fn fc_cursor_down(&mut self, count_req: usize) {
        let Some(s) = self.screens.activeScreenMut() else {
            return;
        };
        s.cursor.pending_wrap = false;
        let y = s.cursor.y as usize;
        let max = if y <= self.scrolling_region.bottom {
            self.scrolling_region.bottom - y
        } else {
            (self.rows as usize).saturating_sub(y + 1)
        };
        let count = max.min(count_req.max(1));
        s.cursorDown(count as crate::page::CellCountInt);
    }

    pub(crate) fn fc_cursor_right(&mut self, count_req: usize) {
        let Some(s) = self.screens.activeScreenMut() else {
            return;
        };
        s.cursor.pending_wrap = false;
        let x = s.cursor.x as usize;
        let max = if x <= self.scrolling_region.right {
            self.scrolling_region.right - x
        } else {
            (self.cols as usize).saturating_sub(x + 1)
        };
        let count = max.min(count_req.max(1));
        s.cursorRight(count as crate::page::CellCountInt);
    }

    pub(crate) fn fc_cursor_left(&mut self, count_req: usize) {
        // Upstream Terminal.cursorLeft (Terminal.zig:2592-2692), including
        // reverse wrap / reverse wrap extended and the left margin rule.
        use crate::stream::Mode;
        let wrap_mode = if !self.modes.get(Mode::wraparound) {
            0
        } else if self.modes.get(Mode::reverse_wrap_extended) {
            2
        } else if self.modes.get(Mode::reverse_wrap) {
            1
        } else {
            0
        };
        let mut count = count_req.max(1);
        if wrap_mode == 0 {
            let (x, left) = match self.screens.activeScreen() {
                Some(s) => {
                    let x = s.cursor.x as usize;
                    let left = if x < self.scrolling_region.left { 0 } else { self.scrolling_region.left };
                    (x, left)
                }
                None => return,
            };
            if let Some(s) = self.screens.activeScreenMut() {
                s.cursorLeft(count.min(x.saturating_sub(left)) as crate::page::CellCountInt);
                s.cursor.pending_wrap = false;
            }
            return;
        }
        let pending = self.screens.activeScreen().is_some_and(|s| s.cursor.pending_wrap);
        if pending {
            count -= 1;
            if let Some(s) = self.screens.activeScreenMut() { s.cursor.pending_wrap = false; }
            if count == 0 { return; }
        }
        let (top, bottom, right) = (self.scrolling_region.top, self.scrolling_region.bottom,
            self.scrolling_region.right);
        let left = match self.screens.activeScreen() {
            Some(s) => {
                let x = s.cursor.x as usize;
                if x == self.scrolling_region.left && wrap_mode == 1 && s.cursor.y as usize <= top {
                    if let Some(s) = self.screens.activeScreenMut() {
                        s.cursorAbsolute(self.scrolling_region.left as crate::page::CellCountInt,
                            top as crate::page::CellCountInt);
                    }
                    return;
                }
                if x < self.scrolling_region.left { 0 } else { self.scrolling_region.left }
            }
            None => return,
        };
        loop {
            let x = match self.screens.activeScreen() { Some(s) => s.cursor.x as usize, None => return };
            let max = x.saturating_sub(left);
            let amount = max.min(count);
            count -= amount;
            if let Some(s) = self.screens.activeScreenMut() {
                s.cursorLeft(amount as crate::page::CellCountInt);
            }
            if count == 0 { break; }
            let y = match self.screens.activeScreen() { Some(s) => s.cursor.y as usize, None => return };
            if y == top {
                if wrap_mode != 2 { break; }
                if let Some(s) = self.screens.activeScreenMut() {
                    s.cursorAbsolute(right as crate::page::CellCountInt, bottom as crate::page::CellCountInt);
                }
                count -= 1;
                continue;
            }
            if y == 0 { break; }
            if wrap_mode != 2 {
                let prev_wrapped = self.screens.activeScreen().and_then(|s| {
                    s.pages.pages.last().and_then(|p| p.rows.get(y.saturating_sub(1)))
                }).is_some_and(|r| r.wrap());
                if !prev_wrapped { break; }
            }
            if let Some(s) = self.screens.activeScreenMut() {
                s.cursorAbsolute(right as crate::page::CellCountInt, (y - 1) as crate::page::CellCountInt);
            }
            count -= 1;
        }
    }

    /// Upstream `Terminal.index` semantic-content `defer` (Terminal.zig:3020).
    /// Called after the cursor move so a new row can inherit the prompt tag.
    fn fc_index_semantics(&mut self) {
        let (non_output, clear_eol, y) = match self.screens.activeScreen() {
            Some(s) => (
                s.cursor.semantic_content != crate::screen::body::SemanticContent::Output,
                s.cursor.semantic_content_clear_eol,
                s.cursor.y as usize,
            ),
            None => return,
        };
        if !non_output {
            return;
        }
        if clear_eol {
            if let Some(s) = self.screens.activeScreenMut() {
                s.cursor.semantic_content = crate::screen::body::SemanticContent::Output;
                s.cursor.semantic_content_clear_eol = false;
            }
        } else if let Some(page) = self
            .screens
            .activeScreenMut()
            .and_then(|s| s.pages.pages.last_mut())
        {
            if let Some(row) = page.rows.get_mut(y) {
                row.setSemanticPrompt(2); // upstream Row.SemanticPrompt.prompt_continuation
            }
        }
    }

    /// Upstream `Terminal.index` (Terminal.zig:2990).
    pub(crate) fn fc_index(&mut self) -> Result<(), Error> {
        let (y, x) = match self.screens.activeScreen() {
            Some(s) => (s.cursor.y as usize, s.cursor.x as usize),
            None => return Ok(()),
        };
        if let Some(s) = self.screens.activeScreenMut() {
            s.cursor.pending_wrap = false;
        }
        if y < self.scrolling_region.top || y > self.scrolling_region.bottom {
            if y + 1 < self.rows as usize {
                mark_terminal_row(self, y);
                if let Some(s) = self.screens.activeScreenMut() {
                    s.cursor.y += 1;
                }
                mark_terminal_row(self, y + 1);
            }
            self.fc_index_semantics();
            return Ok(());
        }
        if y == self.scrolling_region.bottom
            && x >= self.scrolling_region.left
            && x <= self.scrolling_region.right
        {
            // Upstream Terminal.index marks kitty geometry dirty here
            // (Terminal.zig:3074) before cursorScrollAbove.
            if let Some(s) = self.screens.activeScreenMut() {
                s.mark_kitty_dirty();
            }
            let top = self.scrolling_region.top;
            let bottom = self.scrolling_region.bottom;
            let left = self.scrolling_region.left;
            let right = self.scrolling_region.right;
            let history = top == 0 && left == 0 && right + 1 == self.cols as usize;
            self.fc_scroll_region_up(top, bottom, left, right, 1, history);
            self.fc_index_semantics();
            return Ok(());
        }
        if y < self.scrolling_region.bottom {
            mark_terminal_row(self, y);
            if let Some(s) = self.screens.activeScreenMut() {
                s.cursor.y += 1;
            }
            mark_terminal_row(self, y + 1);
        }
        self.fc_index_semantics();
        Ok(())
    }

    pub(crate) fn fc_reverse_index(&mut self) {
        let (y, x) = match self.screens.activeScreen() {
            Some(s) => (s.cursor.y as usize, s.cursor.x as usize),
            None => return,
        };
        if let Some(s) = self.screens.activeScreenMut() {
            s.cursor.pending_wrap = false;
        }
        // Upstream Terminal.reverseIndex (Terminal.zig:3217): outside the
        // scrolling region it is a plain cursorUp (which clamps at the top),
        // not a scroll; only at the region top with x inside the margins does
        // it delegate to scrollDown.
        if y != self.scrolling_region.top
            || x < self.scrolling_region.left
            || x > self.scrolling_region.right
        {
            self.fc_cursor_up(1);
        } else {
            self.fc_scroll_down(1);
        }
    }
}

impl Terminal {
    // ---- scrolling ---------------------------------------------------------

    /// Rotate a region up by `count` rows (upstream `Terminal.scrollUp` /
    /// `Screen.scrollUp`). With `history`, the displaced top row is retained
    /// as a history page copy before limits prune cold pages.
    pub(crate) fn fc_scroll_region_up(
        &mut self,
        top: usize,
        bottom: usize,
        left: usize,
        right: usize,
        count: usize,
        history: bool,
    ) {
        if count == 0 || top > bottom {
            return;
        }
        let cols = self.cols as usize;
        let n = count.min(bottom - top + 1);
        let keep_history = history
            && self
                .screens
                .activeScreen()
                .is_some_and(|s| !s.no_scrollback());
        // Upstream Screen.cursorDownScroll stamps dirty once per scrolled
        // row (Screen.zig:989); it runs for the full-region scrollback path
        // even when scrollback is disabled and rows are only shifted.
        // Delete-lines passes history=false and must not add these stamps.
        if history && top == 0 && left == 0 && right + 1 == cols {
            for _ in 0..n {
                if let Some(s) = self.screens.activeScreenMut() {
                    s.mark_kitty_dirty();
                }
            }
        }
        if keep_history {
            // Upstream `Screen.cursorScrollAbove`/`cursorDownScroll` grow the
            // page list by ONE row per scrolled line; the displaced top rows
            // become scrollback. A whole-page snapshot would add `rows`
            // history lines per scroll and break the v1 dump contract.
            // Translation of `src/terminal/Screen.zig` @ c4b980b,
            // port date 2026-11-28.
            let saved: Vec<(usize, crate::page::Row, Vec<crate::page::Cell>)> = {
                let Some(page) = self
                    .screens
                    .activeScreen()
                    .and_then(|s| s.pages.pages.last())
                else {
                    return;
                };
                let page_cols = page.size.cols as usize;
                (top..top.saturating_add(n))
                    .filter(|&y| y < page.rows.len())
                    .map(|y| {
                        let start = y * page_cols;
                        let end = start.saturating_add(page_cols).min(page.cells.len());
                        // `ensure_grid` runs after the history insert, so a
                        // fresh page can still have an empty cell vector.
                        let cells = page.cells.get(start..end).unwrap_or(&[]).to_vec();
                        (start, page.rows[y], cells)
                    })
                    .collect()
            };
            let metadata = self.screens.activeScreen().and_then(|s| s.pages.pages.last()).map(|p| {
                (
                    p.capacity,
                    p.styles.clone(),
                    p.hyperlink_set.clone(),
                    p.grapheme_map.clone(),
                    p.grapheme_alloc.clone(),
                    p.string_alloc.clone(),
                )
            });
            if let Some((capacity, styles, hyperlink_set, grapheme_map, grapheme_alloc, string_alloc)) = metadata {
                let s = self.screens.activeScreenMut().expect("active screen");
                for (start, row, cells) in saved {
                    let cells_len = cells.len();
                    let mut history = crate::page::Page {
                        size: crate::page::Size { rows: 1, cols: capacity.cols },
                        capacity: crate::page::Capacity { rows: 1, ..capacity },
                        rows: vec![row],
                        cells,
                        styles: styles.clone(),
                        hyperlink_set: hyperlink_set.clone(),
                        grapheme_alloc: grapheme_alloc.clone(),
                        string_alloc: string_alloc.clone(),
                        grapheme_map: Default::default(),
                        ..Default::default()
                    };
                    // Rekey grapheme runs from the source row offset to the
                    // new one-row page (D2: stable indices replace pointers).
                    for (key, cps) in &grapheme_map.entries {
                        if key >= &start && key - start < cells_len {
                            history.grapheme_map.entries.push((key - start, cps.clone()));
                        }
                    }
                    s.pages.push_history_page(history);
                }
            }
        }
        let Some(page) = self
            .screens
            .activeScreenMut()
            .and_then(|s| s.pages.pages.last_mut())
        else {
            return;
        };
        ensure_grid(page);
        let right = right.min(cols.saturating_sub(1));
        if left > right {
            return;
        }
        for y in top..=bottom {
            let src = y + n;
            let row_copy = page.rows.get(src).copied().unwrap_or(crate::page::Row(0));
            page.rows[y] = row_copy;
            for x in left..=right {
                // Upstream `Screen.cursorScrollRegionUp`* rotates rows UP:
                // the source is `y + n`, the destination is `y`. T-0173's
                // field names were inverted, which left the grid unscrolled
                // (fuzz blocker B3); fixed here 1:1 from Screen.zig @ c4b980b.
                let copied = cell_offset(page, x, src)
                    .map(|i| page.cells[i])
                    .unwrap_or(crate::page::Cell(0));
                if let Some(d) = cell_offset(page, x, y) {
                    page.cells[d] = copied;
                }
            }
        }
        for y in bottom.saturating_sub(n - 1)..=bottom {
            if let Some(row) = page.rows.get_mut(y) {
                *row = crate::page::Row(0);
            }
            for x in left..=right {
                if let Some(i) = cell_offset(page, x, y) {
                    page.cells[i] = crate::page::Cell(0);
                    page.cells[i].setDirty();
                }
            }
        }
    }

    /// Rotate a region down by `count` rows (upstream `Terminal.scrollDown`).
    pub(crate) fn fc_scroll_region_down(
        &mut self,
        top: usize,
        bottom: usize,
        left: usize,
        right: usize,
        count: usize,
    ) {
        if count == 0 || top > bottom {
            return;
        }
        let cols = self.cols as usize;
        let n = count.min(bottom - top + 1);
        let Some(page) = self
            .screens
            .activeScreenMut()
            .and_then(|s| s.pages.pages.last_mut())
        else {
            return;
        };
        ensure_grid(page);
        let right = right.min(cols.saturating_sub(1));
        if left > right {
            return;
        }
        for y in (top..=bottom).rev() {
            let src = y.checked_sub(n);
            let row_copy = src
                .and_then(|s| page.rows.get(s).copied())
                .unwrap_or(crate::page::Row(0));
            page.rows[y] = row_copy;
            for x in left..=right {
                let s = src.and_then(|sy| cell_offset(page, x, sy));
                let copied = s.map(|si| page.cells[si]).unwrap_or(crate::page::Cell(0));
                if let Some(d) = cell_offset(page, x, y) {
                    page.cells[d] = copied;
                }
            }
        }
        for y in top..top + n {
            if let Some(row) = page.rows.get_mut(y) {
                *row = crate::page::Row(0);
            }
            for x in left..=right {
                if let Some(i) = cell_offset(page, x, y) {
                    page.cells[i] = crate::page::Cell(0);
                    page.cells[i].setDirty();
                }
            }
        }
    }

    /// Upstream `Terminal.scrollUp` (Terminal.zig:3400).
    pub(crate) fn fc_scroll_up(&mut self, count: usize) {
        let top = self.scrolling_region.top;
        let bottom = self.scrolling_region.bottom;
        let left = self.scrolling_region.left;
        let right = self.scrolling_region.right;
        // Upstream Terminal.scrollUp marks once (Terminal.zig:3455) in the
        // full-region path; its fallback calls deleteLines, which marks once
        // (Terminal.zig:3934) when the cursor is inside the region.
        let full = top == 0 && left == 0 && right + 1 == self.cols as usize;
        let in_region = self.screens.activeScreen().is_some_and(|s| {
            let y = s.cursor.y as usize;
            let x = s.cursor.x as usize;
            y >= top && y <= bottom && x >= left && x <= right
        });
        if count != 0 && (full || in_region) {
            if let Some(s) = self.screens.activeScreenMut() {
                s.mark_kitty_dirty();
            }
        }
        self.fc_scroll_region_up(top, bottom, left, right, count, true);
    }

    /// Upstream `Terminal.scrollDown` (Terminal.zig:3360).
    pub(crate) fn fc_scroll_down(&mut self, count: usize) {
        let top = self.scrolling_region.top;
        let bottom = self.scrolling_region.bottom;
        let left = self.scrolling_region.left;
        let right = self.scrolling_region.right;
        // Upstream `Terminal.scrollDown` (Terminal.zig:3450-3456) stamps the
        // active screen's Kitty storage only in the full-screen fast path.
        let full = top == 0 && left == 0 && right + 1 == self.cols as usize;
        let keep_scrollback = self
            .screens
            .activeScreen()
            .is_some_and(|s| !s.no_scrollback());
        if count != 0 && full && (keep_scrollback || bottom + 1 == self.rows as usize) {
            if let Some(s) = self.screens.activeScreenMut() {
                s.mark_kitty_dirty();
            }
        }
        self.fc_scroll_region_down(top, bottom, left, right, count);
    }

    pub(crate) fn fc_scroll_viewport(&mut self, behavior: ScrollViewport) {
        let pages = &mut self.screens;
        let Some(screen) = pages.activeScreenMut() else {
            return;
        };
        // Upstream Screen.scroll (Screen.zig:1699).
        screen.mark_kitty_dirty();
        match behavior {
            ScrollViewport::Top => screen.pages.scroll(crate::page::Scroll::ToViewport(
                crate::page::ViewportRange {
                    top: 0,
                    bottom: screen.pages.opts.rows as usize,
                },
            )),
            ScrollViewport::Bottom => screen
                .pages
                .scroll(crate::page::Scroll::Down(usize::MAX / 4)),
            ScrollViewport::Delta(d) => {
                if d < 0 {
                    screen
                        .pages
                        .scroll(crate::page::Scroll::Up(d.unsigned_abs()));
                } else {
                    screen.pages.scroll(crate::page::Scroll::Down(d as usize));
                }
            }
            ScrollViewport::Row(row) => {
                if let Ok(pin) = screen.pages.trackPin(crate::page::Coordinate {
                    x: 0,
                    y: row.min(u32::MAX as usize) as u32,
                }) {
                    screen.pages.scroll(crate::page::Scroll::To(pin));
                }
            }
            ScrollViewport::DeltaPrompt(_) => {
                // Semantic prompt offsets need `Cursor.semantic_content`;
                // no such field exists on `screen::Cursor` (fresh waiver).
            }
        }
    }

    // ---- line editing ------------------------------------------------------

    pub(crate) fn fc_insert_lines(&mut self, count: usize) {
        // Upstream Terminal.insertLines (Terminal.zig:3736-3770): a zero count
        // or a cursor outside the scrolling region (either axis) is a no-op;
        // only the successful path clears pending wrap and returns the cursor
        // to the left margin of the row it started on.
        if count == 0 { return; }
        let top = self.scrolling_region.top;
        let bottom = self.scrolling_region.bottom;
        let left = self.scrolling_region.left;
        let right = self.scrolling_region.right;
        if top > bottom { return; }
        let (x, y) = match self.screens.activeScreen() {
            Some(s) => (s.cursor.x as usize, y_of(self)),
            None => return,
        };
        if y < top || y > bottom || x < left || x > right { return; }
        if let Some(s) = self.screens.activeScreenMut() {
            s.mark_kitty_dirty();
        }
        self.fc_scroll_region_down(y, bottom, left, right, count);
        // Terminal.zig:3862-3876: rows that moved together keep their soft
        // wraps; only the broken neighbours are cleared.
        let cols = self.cols as usize;
        if left == 0 && right + 1 == cols {
            let rem = bottom - y + 1;
            let adjusted = count.min(rem);
            if y > 0 { fc_clear_row_wrap(self, y - 1, false); }
            if adjusted < rem { fc_clear_row_wrap(self, y + adjusted, true); }
            fc_clear_row_wrap(self, bottom, false);
            if bottom + 1 < self.rows as usize { fc_clear_row_wrap(self, bottom + 1, true); }
        }
        // Terminal.zig:3882/4062: every processed row (cursor row through
        // the bottom of the region) is marked dirty, including the rows
        // edited by a partial-width scroll.
        for row in y..=bottom {
            mark_terminal_row(self, row);
        }
        if let Some(s) = self.screens.activeScreenMut() {
            s.cursorAbsolute(
                left as crate::page::CellCountInt,
                y as crate::page::CellCountInt,
            );
            s.cursor.pending_wrap = false;
        }
    }

    pub(crate) fn fc_delete_lines(&mut self, count: usize) {
        // Upstream Terminal.deleteLines (Terminal.zig:3922-3956): same
        // guards and the same end-of-operation cursorAbsolute as IL.
        if count == 0 { return; }
        let top = self.scrolling_region.top;
        let bottom = self.scrolling_region.bottom;
        let left = self.scrolling_region.left;
        let right = self.scrolling_region.right;
        if top > bottom { return; }
        let (x, y) = match self.screens.activeScreen() {
            Some(s) => (s.cursor.x as usize, y_of(self)),
            None => return,
        };
        if y < top || y > bottom || x < left || x > right { return; }
        if let Some(s) = self.screens.activeScreenMut() {
            s.mark_kitty_dirty();
        }
        self.fc_scroll_region_up(y, bottom, left, right, count, false);
        // Terminal.zig:4057-4084: same neighbour-only wrap clearing as IL.
        let cols = self.cols as usize;
        if left == 0 && right + 1 == cols {
            let rem = bottom - y + 1;
            let adjusted = count.min(rem);
            if y > 0 { fc_clear_row_wrap(self, y - 1, false); }
            fc_clear_row_wrap(self, y, true);
            if adjusted < rem { fc_clear_row_wrap(self, bottom - adjusted, false); }
            if bottom + 1 < self.rows as usize { fc_clear_row_wrap(self, bottom + 1, true); }
        }
        for row in y..=bottom {
            mark_terminal_row(self, row);
        }
        if let Some(s) = self.screens.activeScreenMut() {
            s.cursorAbsolute(
                left as crate::page::CellCountInt,
                y as crate::page::CellCountInt,
            );
            s.cursor.pending_wrap = false;
        }
    }

    pub(crate) fn fc_insert_blanks(&mut self, count: usize) {
        if let Some(s) = self.screens.activeScreenMut() {
            s.cursor.pending_wrap = false;
        }
        if count == 0 {
            return;
        }
        let (x, y) = match self.screens.activeScreen() {
            Some(s) => (s.cursor.x as usize, s.cursor.y as usize),
            None => return,
        };
        let left = self.scrolling_region.left;
        let right = self.scrolling_region.right.min(self.cols as usize - 1);
        if x < left || x > right {
            return;
        }
        let rem = right - x + 1;
        let adjusted = count.min(rem);
        let Some(page) = self
            .screens
            .activeScreenMut()
            .and_then(|s| s.pages.pages.last_mut())
        else {
            return;
        };
        ensure_grid(page);
        for i in (x..right).rev() {
            let src = cell_offset(page, i, y);
            let dst = cell_offset(page, i + adjusted, y);
            if let (Some(s), Some(d)) = (src, dst) {
                page.cells[d] = page.cells[s];
            }
        }
        clear_span(page, y, x, x + adjusted);
    }

    pub(crate) fn fc_delete_chars(&mut self, count_req: usize) {
        if count_req == 0 {
            return;
        }
        let (x, y) = match self.screens.activeScreen() {
            Some(s) => (s.cursor.x as usize, s.cursor.y as usize),
            None => return,
        };
        let left = self.scrolling_region.left;
        let right = self.scrolling_region.right.min(self.cols as usize - 1);
        if x < left || x > right {
            return;
        }
        let rem = right - x + 1;
        let count = count_req.min(rem);
        let scroll_amount = rem - count;
        let Some(page) = self
            .screens
            .activeScreenMut()
            .and_then(|s| s.pages.pages.last_mut())
        else {
            return;
        };
        ensure_grid(page);
        for i in x..x + scroll_amount {
            let src = cell_offset(page, i + count, y);
            let dst = cell_offset(page, i, y);
            if let (Some(s), Some(d)) = (src, dst) {
                page.cells[d] = page.cells[s];
            }
        }
        clear_span(page, y, x + scroll_amount, x + rem);
    }

    pub(crate) fn fc_insert_columns(&mut self, count: usize) {
        let (x, y) = match self.screens.activeScreen() {
            Some(s) => (s.cursor.x as usize, s.cursor.y as usize),
            None => return,
        };
        let (top, bottom, left, right) = (
            self.scrolling_region.top,
            self.scrolling_region.bottom,
            self.scrolling_region.left,
            self.scrolling_region.right,
        );
        if x < left || x > right || y < top || y > bottom {
            return;
        }
        for row in top..=bottom {
            if let Some(s) = self.screens.activeScreenMut() {
                s.cursorAbsolute(
                    x as crate::page::CellCountInt,
                    row as crate::page::CellCountInt,
                );
            }
            self.fc_insert_blanks(count);
        }
        if let Some(s) = self.screens.activeScreenMut() {
            s.cursorAbsolute(
                x as crate::page::CellCountInt,
                y as crate::page::CellCountInt,
            );
        }
    }

    pub(crate) fn fc_delete_columns(&mut self, count: usize) {
        let (x, y) = match self.screens.activeScreen() {
            Some(s) => (s.cursor.x as usize, s.cursor.y as usize),
            None => return,
        };
        let (top, bottom, left, right) = (
            self.scrolling_region.top,
            self.scrolling_region.bottom,
            self.scrolling_region.left,
            self.scrolling_region.right,
        );
        if x < left || x > right || y < top || y > bottom {
            return;
        }
        for row in top..=bottom {
            if let Some(s) = self.screens.activeScreenMut() {
                s.cursorAbsolute(
                    x as crate::page::CellCountInt,
                    row as crate::page::CellCountInt,
                );
            }
            self.fc_delete_chars(count);
        }
        if let Some(s) = self.screens.activeScreenMut() {
            s.cursorAbsolute(
                x as crate::page::CellCountInt,
                y as crate::page::CellCountInt,
            );
        }
    }

    pub(crate) fn fc_back_index(&mut self) {
        if let Some(s) = self.screens.activeScreenMut() {
            s.cursor.pending_wrap = false;
        }
        let cx = self
            .screens
            .activeScreen()
            .map_or(0, |s| s.cursor.x as usize);
        if cx == self.scrolling_region.left {
            self.fc_insert_columns(1);
        } else if cx > 0 {
            self.fc_cursor_left(1);
        }
    }

    pub(crate) fn fc_forward_index(&mut self) {
        if let Some(s) = self.screens.activeScreenMut() {
            s.cursor.pending_wrap = false;
        }
        let (cx, cy) = match self.screens.activeScreen() {
            Some(s) => (s.cursor.x as usize, s.cursor.y as usize),
            None => return,
        };
        if cx == self.scrolling_region.right {
            if let Some(s) = self.screens.activeScreenMut() {
                s.cursorAbsolute(
                    self.scrolling_region.left as crate::page::CellCountInt,
                    cy as crate::page::CellCountInt,
                );
            }
            self.fc_delete_columns(1);
            if let Some(s) = self.screens.activeScreenMut() {
                s.cursorAbsolute(
                    cx as crate::page::CellCountInt,
                    cy as crate::page::CellCountInt,
                );
            }
        } else if cx + 1 < self.cols as usize {
            self.fc_cursor_right(1);
        }
    }
}

impl Terminal {
    // ---- erase -------------------------------------------------------------

    pub(crate) fn fc_erase_chars(&mut self, count_req: usize) {
        let (x, y) = match self.screens.activeScreen() {
            Some(s) => (s.cursor.x as usize, s.cursor.y as usize),
            None => return,
        };
        let cols = self.cols as usize;
        let remaining = cols.saturating_sub(x);
        let mut end = remaining.min(count_req.max(1));
        if end != remaining {
            if let Some(cp) = self.cell_codepoint(x + end - 1, y) {
                let _ = cp;
            }
            if let Some(page) = self
                .screens
                .activeScreen()
                .and_then(|s| s.pages.pages.last())
            {
                if let Some(i) = cell_offset(page, x + end - 1, y) {
                    if page.cells[i].wide() == CellWide::Wide {
                        end += 1;
                    }
                }
            }
        }
        if let Some(s) = self.screens.activeScreenMut() {
            s.cursor.pending_wrap = false;
        }
        if let Some(page) = self
            .screens
            .activeScreenMut()
            .and_then(|s| s.pages.pages.last_mut())
        {
            clear_span(page, y, x, x + end);
        }
    }

    pub(crate) fn fc_erase_line(
        &mut self,
        mode: crate::stream::csi::EraseLine,
        _protected_req: bool,
    ) {
        let (x, y) = match self.screens.activeScreen() {
            Some(s) => (s.cursor.x as usize, s.cursor.y as usize),
            None => return,
        };
        let cols = self.cols as usize;
        let start_end = match mode {
            crate::stream::csi::EraseLine::Right => {
                let x0 = if x > 0
                    && self
                        .screens
                        .activeScreen()
                        .and_then(|s| s.pages.pages.last())
                        .and_then(|p| cell_offset(p, x, y))
                        .is_some_and(|i| p_cell_wide(s_page(self), i) == CellWide::SpacerTail)
                {
                    x - 1
                } else {
                    x
                };
                (x0, cols)
            }
            crate::stream::csi::EraseLine::Left => {
                let x0 = if self
                    .screens
                    .activeScreen()
                    .and_then(|s| s.pages.pages.last())
                    .and_then(|p| cell_offset(p, x, y))
                    .is_some_and(|i| p_cell_wide(s_page(self), i) == CellWide::Wide)
                {
                    x + 1
                } else {
                    x
                };
                (0, (x0 + 1).min(cols))
            }
            crate::stream::csi::EraseLine::RightUnlessPendingWrap => (x, cols),
            crate::stream::csi::EraseLine::Complete => (0, cols),
        };
        if let Some(s) = self.screens.activeScreenMut() {
            s.cursor.pending_wrap = false;
        }
        if let Some(page) = self
            .screens
            .activeScreenMut()
            .and_then(|s| s.pages.pages.last_mut())
        {
            clear_span(page, y, start_end.0, start_end.1);
        }
    }

    pub(crate) fn fc_erase_display(
        &mut self,
        mode: crate::stream::csi::EraseDisplay,
        _protected_req: bool,
    ) {
        let (x, y) = match self.screens.activeScreen() {
            Some(s) => (s.cursor.x as usize, s.cursor.y as usize),
            None => return,
        };
        let cols = self.cols as usize;
        let rows = self.rows as usize;
        if let Some(s) = self.screens.activeScreenMut() {
            s.cursor.pending_wrap = false;
        }
        let Some(page) = self
            .screens
            .activeScreenMut()
            .and_then(|s| s.pages.pages.last_mut())
        else {
            return;
        };
        ensure_grid(page);
        match mode {
            crate::stream::csi::EraseDisplay::Below => {
                clear_span(page, y, x, cols);
                for row in y + 1..rows {
                    clear_span(page, row, 0, cols);
                }
            }
            crate::stream::csi::EraseDisplay::Above => {
                clear_span(page, y, 0, x + 1);
                for row in 0..y {
                    clear_span(page, row, 0, cols);
                }
            }
            crate::stream::csi::EraseDisplay::Complete => {
                for row in 0..rows {
                    clear_span(page, row, 0, cols);
                }
            }
            crate::stream::csi::EraseDisplay::Scrollback => {
                // Upstream erases retained history only; the thin
                // `PageList::scroll` seam has no history-only erase (waiver).
                // The kitty dirty stamp (Screen.zig:1805) is translated.
                if let Some(s) = self.screens.activeScreenMut() {
                    s.mark_kitty_dirty();
                }
            }
            crate::stream::csi::EraseDisplay::ScrollComplete => {
                for row in 0..rows {
                    clear_span(page, row, 0, cols);
                }
                // Upstream Screen.scrollClear (Screen.zig:1775).
                if let Some(s) = self.screens.activeScreenMut() {
                    s.mark_kitty_dirty();
                }
            }
        }
    }

    pub(crate) fn fc_decaln(&mut self) -> Result<(), Error> {
        let cols = self.cols as usize;
        let rows = self.rows as usize;
        // Upstream Terminal.decaln (Terminal.zig:4646): reset margins and
        // origin mode first, then move the cursor to top-left and fill E.
        self.scrolling_region = crate::terminal::ScrollingRegion {
            top: 0, bottom: rows.saturating_sub(1),
            left: 0, right: cols.saturating_sub(1),
        };
        self.modes.set(Mode::origin, false);
        if let Some(s) = self.screens.activeScreenMut() {
            s.cursor.pending_wrap = false;
            s.cursor.x = 0;
            s.cursor.y = 0;
        }
        let Some(page) = self
            .screens
            .activeScreenMut()
            .and_then(|s| s.pages.pages.last_mut())
        else {
            return Ok(());
        };
        ensure_grid(page);
        for row in 0..rows {
            for col in 0..cols {
                if let Some(i) = cell_offset(page, col, row) {
                    let style = page.cells[i].styleId();
                    page.cells[i] =
                        crate::page::Cell(RawCell::init(b'E' as u32).withStyleId(style).0);
                    page.cells[i].setDirty();
                }
            }
            if let Some(r) = page.rows.get_mut(row) {
                r.setDirty();
            }
        }
        Ok(())
    }

    // ---- resize / plain string ---------------------------------------------

    /// Upstream `Terminal.resize` (Terminal.zig:4972). Allocation-failure
    /// injection (`resize_tw.check`) has no Rust equivalent: `Vec` growth is
    /// infallible on this seam and is freshly waived.
    pub(crate) fn fc_resize(&mut self, size: Resize) -> Result<(), Error> {
        if size.cols == 0 || size.rows == 0 {
            return Err(Error::InvalidValue);
        }
        let old_cols = self.cols as usize;
        let old_rows = self.rows as usize;
        if let Some(px) = size.cell_size_px {
            self.width_px = (size.cols as u32).saturating_mul(px.width);
            self.height_px = (size.rows as u32).saturating_mul(px.height);
        }
        self.modes.set(Mode::synchronized_output, false);
        if old_cols == size.cols as usize && old_rows == size.rows as usize {
            return Ok(());
        }

        if old_cols != size.cols as usize {
            self.tabstops
                .resize(size.cols as usize)
                .map_err(|_| Error::OutOfMemory)?;
        }
        for screen in self.screens.screens.iter_mut().flatten() {
            let old_page_cols = screen.pages.opts.cols as usize;
            let old_page_rows = screen.pages.opts.rows as usize;
            // Upstream Screen.resize (Screen.zig:2223).
            screen.mark_kitty_dirty();
            screen
                .pages
                .resize(crate::page::Resize {
                    cols: size.cols,
                    rows: size.rows,
                })
                .map_err(|_| Error::OutOfMemory)?;
            // The alternate screen never reflows; primary does when
            // wraparound is enabled (upstream `Screen.resize.reflow`).
            if self.modes.get(Mode::wraparound)
                && screen.pages.pages.len() > 0
                && (old_page_cols != size.cols as usize)
            {
                reflow_last_page(
                    screen.pages.pages.last_mut().unwrap(),
                    old_page_cols,
                    old_page_rows,
                    size.cols as usize,
                    size.rows as usize,
                );
            }
            ensure_grid(screen.pages.pages.last_mut().unwrap());
            let cx = screen.cursor.x as usize;
            let cy = screen.cursor.y as usize;
            screen.cursor.x = cx.min(size.cols as usize - 1) as crate::page::CellCountInt;
            screen.cursor.y = cy.min(size.rows as usize - 1) as u32;
            screen.cursor.pending_wrap = false;
        }
        self.cols = size.cols;
        self.rows = size.rows;
        self.scrolling_region = ScrollingRegion {
            top: 0,
            bottom: size.rows as usize - 1,
            left: 0,
            right: size.cols as usize - 1,
        };
        self.flags.dirty.clear = true;
        Ok(())
    }

    pub(crate) fn fc_plain_string(&self) -> Result<String, Error> {
        let Some(screen) = self.screens.activeScreen() else {
            return Ok(String::new());
        };
        screen
            .dumpStringAlloc(self.gpa())
            .map_err(|_| Error::OutOfMemory)
    }

    pub(crate) fn fc_plain_string_unwrapped(&self) -> Result<String, Error> {
        let Some(screen) = self.screens.activeScreen() else {
            return Ok(String::new());
        };
        screen
            .dumpStringAllocUnwrapped(self.gpa())
            .map_err(|_| Error::OutOfMemory)
    }

    // ---- OSC 7 / OSC 0..2 stored strings -----------------------------------

    pub(crate) fn fc_set_pwd(&mut self, pwd: &[u8]) -> Result<(), Error> {
        if pwd.is_empty() {
            self.pwd.clear();
            return Ok(());
        }
        self.pwd.clear();
        self.pwd.extend_from_slice(pwd);
        self.pwd.push(0);
        Ok(())
    }

    /// Upstream `getPwd` returns `items[0..len-1]` (the NUL is omitted).
    pub(crate) fn fc_get_pwd(&self) -> Option<&[u8]> {
        if self.pwd.is_empty() {
            None
        } else {
            Some(&self.pwd[..self.pwd.len() - 1])
        }
    }

    pub(crate) fn fc_set_title(&mut self, title: &[u8]) -> Result<(), Error> {
        if title.is_empty() {
            self.title.clear();
            return Ok(());
        }
        self.title.clear();
        self.title.extend_from_slice(title);
        self.title.push(0);
        Ok(())
    }

    pub(crate) fn fc_get_title(&self) -> Option<&[u8]> {
        if self.title.is_empty() {
            None
        } else {
            Some(&self.title[..self.title.len() - 1])
        }
    }

    // ---- screen selection / reset ------------------------------------------

    pub(crate) fn fc_switch_screen(
        &mut self,
        key: ScreenKey,
    ) -> Result<Option<&mut crate::screen::Screen>, Error> {
        if key == ScreenKey::Alternate && self.screens.get(ScreenKey::Alternate).is_none() {
            // Upstream Terminal.zig:5750-5768 inherits the primary screen's
            // Kitty storage limit and loading limits when the alternate
            // screen is first initialized. The thin seam had hardcoded zero,
            // which disabled Kitty (K enabled=0, total_limit=0) on the alt
            // screen. Translation only; no interface change.
            let (kitty_limit, kitty_limits) = self
                .screens
                .get(ScreenKey::Primary)
                .map(|s| {
                    (
                        s.kitty_images.total_limit,
                        s.kitty_images.image_limits.clone(),
                    )
                })
                .unwrap_or((0, crate::kitty::graphics_image::Limits::direct()));
            let opts = crate::screen::ScreenOptions {
                cols: self.cols,
                rows: self.rows,
                max_scrollback_bytes: Some(0),
                max_scrollback_lines: None,
                kitty_image_storage_limit: kitty_limit,
            };
            let alternate = self.screens.getInit(opts, ScreenKey::Alternate);
            alternate.kitty_images.image_limits = kitty_limits;
        }
        self.screens.switchTo(key);
        Ok(self.screens.activeScreenMut())
    }

    /// Upstream Screen.cursorCopy state for a modal screen switch. Only
    /// fields carried by the Rust screen::Cursor seam are copied; the style
    /// interner is page-local, so the pen is re-interned on the target page.
    fn fc_cursor_snapshot(&self) -> Option<FcCursorSnapshot> {
        let c = self.screens.activeScreen()?.cursor;
        Some(FcCursorSnapshot {
            x: c.x,
            y: c.y,
            style: c.style,
            pen: c.pen,
            protected: c.protected,
            pending_wrap: c.pending_wrap,
            hyperlink_id: c.hyperlink_id,
            semantic_content: c.semantic_content,
            semantic_content_clear_eol: c.semantic_content_clear_eol,
        })
    }

    fn fc_cursor_copy(&mut self, snap: FcCursorSnapshot) {
        let Some(s) = self.screens.activeScreenMut() else { return };
        let cols = self.cols as usize;
        let rows = self.rows as usize;
        let style_id = if snap.pen.is_default() {
            crate::screen::default_id
        } else {
            match s.pages.pages.last_mut() {
                Some(page) => page.internStyle(crate::screen::Style(snap.pen.bits())),
                None => crate::screen::default_id,
            }
        };
        s.cursor.x = (snap.x as usize).min(cols.saturating_sub(1)) as crate::page::CellCountInt;
        s.cursor.y = (snap.y as usize).min(rows.saturating_sub(1)) as u32;
        s.cursor.style = snap.style;
        s.cursor.pen = snap.pen;
        s.cursor.style_id = style_id;
        s.cursor.protected = snap.protected;
        s.cursor.pending_wrap = snap.pending_wrap;
        s.cursor.hyperlink_id = snap.hyperlink_id;
        s.cursor.semantic_content = snap.semantic_content;
        s.cursor.semantic_content_clear_eol = snap.semantic_content_clear_eol;
    }

    /// Upstream Terminal.switchScreenMode (Terminal.zig:5818-5875). The
    /// 47/1047 modes copy the cursor when the screen actually changes; 1047
    /// clears the alternate screen on exit; 1049 saves the primary cursor on
    /// entry, clears the alternate screen on entry, and restores it on exit.
    pub(crate) fn fc_switch_screen_mode(
        &mut self,
        mode: SwitchScreenMode,
        enabled: bool,
    ) -> Result<(), Error> {
        use crate::stream::Mode as M;
        let target = if enabled { ScreenKey::Alternate } else { ScreenKey::Primary };
        let changed = self.screens.active_key != target;
        let copy = if changed { self.fc_cursor_snapshot() } else { None };
        match mode {
            SwitchScreenMode::Mode47 => {
                self.modes.set(M::alt_screen_legacy, enabled);
            }
            SwitchScreenMode::Mode1047 => {
                self.modes.set(M::alt_screen, enabled);
                if !enabled && self.screens.active_key == ScreenKey::Alternate {
                    self.eraseDisplay(crate::stream::csi::EraseDisplay::Complete, false);
                }
            }
            SwitchScreenMode::Mode1049 => {
                self.modes.set(M::alt_screen_save_cursor_clear_enter, enabled);
                // Upstream saves unconditionally on entry, even if already on
                // the alternate screen.
                if enabled {
                    self.saveCursor();
                }
            }
        }
        if enabled {
            self.fc_switch_screen(target)?;
        } else {
            self.screens.switchTo(target);
        }
        match mode {
            SwitchScreenMode::Mode47 | SwitchScreenMode::Mode1047 => {
                if let Some(snap) = copy {
                    self.fc_cursor_copy(snap);
                }
            }
            SwitchScreenMode::Mode1049 => {
                if enabled {
                    self.eraseDisplay(crate::stream::csi::EraseDisplay::Complete, false);
                    if let Some(snap) = copy {
                        self.fc_cursor_copy(snap);
                    }
                } else {
                    self.restoreCursor();
                }
            }
        }
        Ok(())
    }

    pub(crate) fn fc_soft_reset(&mut self) {
        // Upstream DECSTR restores a fixed set of modes to their configured
        // defaults (Terminal.zig:5983-6010) and leaves others (e.g. bracketed
        // paste) untouched.
        for mode in [Mode::insert, Mode::origin, Mode::wraparound, Mode::reverse_wrap,
                     Mode::cursor_visible, Mode::cursor_keys, Mode::keypad_keys] {
            let default = self.modes.getDefault(mode);
            self.modes.set(mode, default);
        }
        self.modes.set(Mode::enable_left_and_right_margin, false);
        self.scrolling_region = ScrollingRegion {
            top: 0,
            bottom: self.rows as usize - 1,
            left: 0,
            right: self.cols as usize - 1,
        };
        if let Some(s) = self.screens.activeScreenMut() {
            s.cursor.pending_wrap = false;
            s.cursor.style_id = crate::screen::default_id;
            s.cursor.protected = false;
        }
        // Upstream DECSTR returns the status display to the main screen.
        self.status_display = crate::stream::ansi::StatusDisplay::Main;
        self.flags.dirty.clear = true;
        // Upstream `Terminal.softReset`: DECSTR restores the configured
        // checksum variant (T-0192, Terminal.zig:5983-6010).
        self.flags.xt_checksum = self.default_xt_checksum;
        // DECSTR clears the active screen's saved cursor and resets
        // charsets and the text pen.
        self.saved_cursors[self.screens.active_key.index()] = None;
        self.charset = crate::terminal::CharsetState::default();
        self.text_pen_style = crate::screen::default_id;
    }

    pub(crate) fn fc_is_dirty(&self, pt: crate::page::Point) -> bool {
        self.screens
            .activeScreen()
            .is_some_and(|s| s.pages.isDirty(pt))
    }

    pub(crate) fn fc_clear_dirty(&mut self) {
        if let Some(s) = self.screens.activeScreenMut() {
            s.pages.clearDirty();
        }
    }

    pub(crate) fn fc_set_scrollback_max_bytes(&mut self, max: Option<usize>) {
        if let Some(primary) = self.screens.get(ScreenKey::Primary) {
            let _ = primary;
        }
        if let Some(s) = self.screens.screens[0].as_mut() {
            // Upstream Terminal.setScrollbackMaxBytes (Terminal.zig:534).
            s.mark_kitty_dirty();
            s.pages.setMaxBytes(max);
            if max == Some(0) {
                // Upstream erases retained history when scrollback is disabled.
                s.pages.pages.truncate(1);
                s.pages.total_rows = s.pages.opts.rows as usize;
            }
        }
    }

    pub(crate) fn fc_set_scrollback_max_lines(&mut self, max: Option<usize>) {
        if let Some(s) = self.screens.screens[0].as_mut() {
            // Upstream Terminal.setScrollbackMaxLines (Terminal.zig:549).
            s.mark_kitty_dirty();
            s.pages.setMaxLines(max);
        }
    }

    // ---- SGR ---------------------------------------------------------------

    pub(crate) fn fc_set_attribute(
        &mut self,
        attr: crate::stream::sgr::Attribute,
    ) -> Result<(), Error> {
        if let Some(s) = self.screens.activeScreenMut() {
            s.setAttribute(attr);
        }
        Ok(())
    }

    pub(crate) fn fc_set_attributes(
        &mut self,
        parser: crate::stream::sgr::SgrParser,
    ) -> Result<(), Error> {
        if let Some(s) = self.screens.activeScreenMut() {
            s.setAttributes(parser);
        }
        Ok(())
    }

    // ---- cursor position, margins and tab stops ----------------------------

    pub(crate) fn fc_set_cursor_pos(&mut self, row_req: usize, col_req: usize) {
        let (x_off, y_off, x_max, y_max) = if self.modes.get(Mode::origin) {
            (
                self.scrolling_region.left,
                self.scrolling_region.top,
                self.scrolling_region.right + 1,
                self.scrolling_region.bottom + 1,
            )
        } else {
            (0, 0, self.cols as usize, self.rows as usize)
        };
        if let Some(s) = self.screens.activeScreenMut() {
            s.cursor.pending_wrap = false;
        }
        let row = row_req.max(1);
        let col = col_req.max(1);
        let x = x_max.min(col.saturating_add(x_off)).saturating_sub(1);
        let y = y_max.min(row.saturating_add(y_off)).saturating_sub(1);
        if let Some(s) = self.screens.activeScreenMut() {
            if y == s.cursor.y as usize {
                if x > s.cursor.x as usize {
                    s.cursorRight((x - s.cursor.x as usize) as crate::page::CellCountInt);
                } else {
                    s.cursorLeft((s.cursor.x as usize - x) as crate::page::CellCountInt);
                }
            } else {
                s.cursorAbsolute(
                    x.min(self.cols as usize - 1) as crate::page::CellCountInt,
                    y.min(self.rows as usize - 1) as crate::page::CellCountInt,
                );
            }
        }
    }

    fn fc_cursor_pos_for_set(&self) -> (usize, usize) {
        let origin = self.modes.get(Mode::origin);
        let s = self.screens.activeScreen();
        let (cx, cy) = s.map_or((0, 0), |s| (s.cursor.x as usize, s.cursor.y as usize));
        (
            cy.saturating_sub(if origin { self.scrolling_region.top } else { 0 }) + 1,
            cx.saturating_sub(if origin {
                self.scrolling_region.left
            } else {
                0
            }) + 1,
        )
    }

    pub(crate) fn fc_set_cursor_row(&mut self, row: usize) {
        let col = self.fc_cursor_pos_for_set().1;
        self.fc_set_cursor_pos(row, col);
    }

    pub(crate) fn fc_set_cursor_col(&mut self, col: usize) {
        let row = self.fc_cursor_pos_for_set().0;
        self.fc_set_cursor_pos(row, col);
    }

    pub(crate) fn fc_cursor_row_relative(&mut self, count: usize) {
        let (row, col) = self.fc_cursor_pos_for_set();
        self.fc_set_cursor_pos(row.saturating_add(count), col);
    }

    pub(crate) fn fc_cursor_col_relative(&mut self, count: usize) {
        let (row, col) = self.fc_cursor_pos_for_set();
        self.fc_set_cursor_pos(row, col.saturating_add(count));
    }

    pub(crate) fn fc_set_top_and_bottom_margin(&mut self, top_req: usize, bottom_req: usize) {
        let top = top_req.max(1);
        let bottom = if bottom_req == 0 {
            self.rows as usize
        } else {
            bottom_req.min(self.rows as usize)
        };
        if top >= bottom {
            return;
        }
        self.scrolling_region.top = top - 1;
        self.scrolling_region.bottom = bottom - 1;
        self.fc_set_cursor_pos(1, 1);
    }

    pub(crate) fn fc_set_left_and_right_margin(&mut self, left_req: usize, right_req: usize) {
        if !self.modes.get(Mode::enable_left_and_right_margin) {
            return;
        }
        let left = left_req.max(1);
        let right = if right_req == 0 {
            self.cols as usize
        } else {
            right_req.min(self.cols as usize)
        };
        if left >= right {
            return;
        }
        self.scrolling_region.left = left - 1;
        self.scrolling_region.right = right - 1;
        self.fc_set_cursor_pos(1, 1);
    }

    pub(crate) fn fc_horizontal_tab(&mut self) {
        while self.screens.activeScreen().map_or(false, |s| {
            (s.cursor.x as usize) < self.scrolling_region.right
        }) {
            if let Some(s) = self.screens.activeScreenMut() {
                s.cursorRight(1);
            }
            let x = self
                .screens
                .activeScreen()
                .map_or(0, |s| s.cursor.x as usize);
            if self.tabstops.get(x) {
                return;
            }
        }
    }

    pub(crate) fn fc_horizontal_tab_back(&mut self) {
        let left_limit = if self.modes.get(Mode::origin) {
            self.scrolling_region.left
        } else {
            0
        };
        while self
            .screens
            .activeScreen()
            .map_or(false, |s| (s.cursor.x as usize) > left_limit)
        {
            if let Some(s) = self.screens.activeScreenMut() {
                s.cursorLeft(1);
            }
            let x = self
                .screens
                .activeScreen()
                .map_or(0, |s| s.cursor.x as usize);
            if self.tabstops.get(x) {
                return;
            }
        }
    }

    pub(crate) fn fc_tab_clear(&mut self, cmd: crate::stream::csi::TabClear) {
        match cmd {
            crate::stream::csi::TabClear::Current => {
                let x = self
                    .screens
                    .activeScreen()
                    .map_or(0, |s| s.cursor.x as usize);
                self.tabstops.unset(x);
            }
            crate::stream::csi::TabClear::All => self.tabstops.reset(0),
        }
    }

    pub(crate) fn fc_tab_set(&mut self) {
        let x = self
            .screens
            .activeScreen()
            .map_or(0, |s| s.cursor.x as usize);
        self.tabstops.set(x);
    }

    pub(crate) fn fc_tab_reset(&mut self) {
        self.tabstops.reset(TABSTOP_INTERVAL);
    }
}

/// Upstream `Screen.resize` reflow: re-chunk the old row-major cell stream
/// into the new geometry, joining rows marked soft-wrapped.
fn reflow_last_page(
    page: &mut crate::page::Page,
    old_cols: usize,
    _old_rows: usize,
    new_cols: usize,
    new_rows: usize,
) {
    ensure_grid(page);
    let old_cells = page.cells.clone();
    let old_rows = page.rows.clone();
    let old_row_count = old_cells.len() / old_cols.max(1);
    let mut next = vec![crate::page::Cell(0); new_cols * new_rows];
    let mut idx = 0usize;
    for y in 0..old_row_count {
        let mut n = old_cols;
        while n > 0 && old_cells[y * old_cols + n - 1].codepoint() == 0 {
            n -= 1;
        }
        for x in 0..n {
            if idx < next.len() {
                next[idx] = old_cells[y * old_cols + x];
                idx += 1;
            }
        }
        let wrapped = old_rows.get(y).is_some_and(|r| r.wrap());
        if !wrapped && y + 1 < old_row_count && idx % new_cols != 0 {
            idx += new_cols - (idx % new_cols);
        }
    }
    page.cells = next;
    page.rows = vec![crate::page::Row(0); new_rows];
    page.size = crate::page::Size {
        rows: new_rows as crate::page::CellCountInt,
        cols: new_cols as crate::page::CellCountInt,
    };
}

#[inline]
fn p_cell_wide(page: &crate::page::Page, i: usize) -> CellWide {
    page.cells.get(i).map_or(CellWide::Narrow, |c| c.wide())
}

#[inline]
fn s_page(t: &Terminal) -> &crate::page::Page {
    t.screens
        .activeScreen()
        .and_then(|s| s.pages.pages.last())
        .unwrap_or_else(|| unreachable!())
}

#[inline]
fn y_of(t: &Terminal) -> usize {
    t.screens.activeScreen().map_or(0, |s| s.cursor.y as usize)
}
