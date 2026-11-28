// SPDX-License-Identifier: MIT
// Upstream: src/renderer/cell.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Cell contents and glyph constraint widths (upstream/src/renderer/cell.zig).

use super::opengl::shaders::{CellBg, CellText};
use super::{CursorStyle, GridSize};

/// The possible cell content keys that exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Bg,
    Text,
    Underline,
    Strikethrough,
    Overline,
}

/// The contents of all the cells in the terminal. Rows are indexed as
/// `fg_rows[y + 1]`; index 0 and `rows + 1` hold the cursor cells.
pub struct Contents {
    pub size: GridSize,
    pub bg_cells: Vec<CellBg>,
    pub fg_rows: Vec<Vec<CellText>>,
}

impl Default for Contents {
    fn default() -> Self {
        Self {
            size: GridSize::default(),
            bg_cells: Vec::new(),
            fg_rows: Vec::new(),
        }
    }
}

impl Contents {
    pub fn resize(&mut self, size: GridSize) {
        let rows = size.rows as usize;
        let cols = size.columns as usize;

        // Two extra lists hold cursor cells: index 0 before rows, and
        // index rows + 1 after them.
        let mut fg_rows: Vec<Vec<CellText>> = Vec::with_capacity(rows + 2);
        for _ in 0..(rows + 2) {
            fg_rows.push(Vec::new());
        }
        fg_rows[0].reserve_exact(1);
        fg_rows[rows + 1].reserve_exact(1);
        let fg_row_capacity = cols * 3;
        for row in &mut fg_rows[1..rows + 1] {
            row.reserve_exact(fg_row_capacity);
        }

        self.bg_cells.resize(rows * cols, [0, 0, 0, 0]);
        self.fg_rows = fg_rows;
        self.size = size;
        self.reset();
    }

    /// Reset to an empty state without resizing.
    pub fn reset(&mut self) {
        for cell in &mut self.bg_cells {
            *cell = [0, 0, 0, 0];
        }
        for row in &mut self.fg_rows {
            row.clear();
        }
    }

    /// Set the cursor value. `None` hides the cursor.
    pub fn setCursor(&mut self, v: Option<CellText>, cursor_style: Option<CursorStyle>) {
        if self.size.rows == 0 { return; }
        self.fg_rows[0].clear();
        self.fg_rows[self.size.rows as usize + 1].clear();

        let cell = match v { Some(c) => c, None => return };
        let style = match cursor_style { Some(s) => s, None => return };

        // Block cursors are drawn first; other styles drawn last.
        match style {
            CursorStyle::Block => self.fg_rows[0].push(cell),
            CursorStyle::BlockHollow
            | CursorStyle::Underline
            | CursorStyle::Bar
            | CursorStyle::Lock => self.fg_rows[self.size.rows as usize + 1].push(cell),
        }
    }

    /// Returns the current cursor glyph if present.
    pub fn getCursorGlyph(&self) -> Option<CellText> {
        if self.size.rows == 0 { return None; }
        if let Some(c) = self.fg_rows[0].first() { return Some(*c); }
        if let Some(c) = self.fg_rows[self.size.rows as usize + 1].first() { return Some(*c); }
        None
    }

    /// Access a background cell by row/column.
    pub fn bgCell(&self, row: usize, col: usize) -> &CellBg {
        &self.bg_cells[row * self.size.columns as usize + col]
    }
    pub fn bgCellMut(&mut self, row: usize, col: usize) -> &mut CellBg {
        let columns = self.size.columns as usize;
        &mut self.bg_cells[row * columns + col]
    }

    /// Add a foreground cell to the appropriate row.
    pub fn add(&mut self, cell: CellText) {
        let y = cell.grid_pos[1] as usize;
        assert!(y < self.size.rows as usize);
        self.fg_rows[y + 1].push(cell);
    }

    /// Clear all cell contents for a given row.
    pub fn clear(&mut self, y: usize) {
        assert!(y < self.size.rows as usize);
        let columns = self.size.columns as usize;
        let start = y * columns;
        for cell in &mut self.bg_cells[start..start + columns] {
            *cell = [0, 0, 0, 0];
        }
        self.fg_rows[y + 1].clear();
    }
}

/// Returns true if a codepoint covers the entire cell (U+2588 FULL BLOCK).
pub fn isCovering(cp: u32) -> bool {
    cp == 0x2588
}

/// Returns true if the codepoint is "symbol-like" (upstream uses the uucode
/// symbols table, ported in phantom-vt T-0104).
pub fn isSymbol(cp: u32) -> bool {
    phantom_vt::unicode::symbols_uucode::get(cp)
}

/// Local mirror of the terminal cell fields that `constraintWidth` reads.
/// Upstream takes `[]const terminal.page.Cell`; the vt Cell body belongs to
/// T-0102, so the port keeps the same algorithm over this POD view.
#[derive(Debug, Clone, Copy)]
pub struct CellInfo {
    pub cp: u32,
    pub grid_width: u8,
}

/// Returns the appropriate constraint_width for the provided cell.
pub fn constraintWidth(raw_slice: &[CellInfo], x: usize, cols: usize) -> u8 {
    let cell = raw_slice[x];
    let cp = cell.cp;
    let grid_width = cell.grid_width;

    // If the grid width is 2, the constraint width is always 2.
    if grid_width > 1 { return grid_width; }

    // Symbol-like glyphs may extend to 2 cells if there's space and the
    // previous glyph wasn't also a symbol.
    if !isSymbol(cp) { return grid_width; }

    // At the end of the screen we must constrain to one cell.
    if x == cols - 1 { return 1; }

    // If the previous cell was a symbol (and not a graphics element) constrain.
    if x > 0 {
        let prev_cp = raw_slice[x - 1].cp;
        if isSymbol(prev_cp) && !isGraphicsElement(prev_cp) { return 1; }
    }

    // If the next cell is whitespace, allow up to two cells wide.
    let next_cp = raw_slice[x + 1].cp;
    if next_cp == 0 || isSpace(next_cp) { return 2; }

    1
}

/// Whether min contrast should be disabled for a given glyph.
pub fn noMinContrast(cp: u32) -> bool {
    isGraphicsElement(cp)
}

fn isSpace(char: u32) -> bool {
    matches!(char, 0x0020 | 0x2002)
}

fn isGraphicsElement(char: u32) -> bool {
    isBoxDrawing(char) || isBlockElement(char) || isLegacyComputing(char) || isPowerline(char)
}

fn isBoxDrawing(char: u32) -> bool { (0x2500..=0x257F).contains(&char) }
fn isBlockElement(char: u32) -> bool { (0x2580..=0x259F).contains(&char) }
fn isLegacyComputing(char: u32) -> bool {
    (0x1FB00..=0x1FBFF).contains(&char) || (0x1CC00..=0x1CEBF).contains(&char)
}
fn isPowerline(char: u32) -> bool { (0xE0B0..=0xE0D7).contains(&char) }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::opengl::shaders::Atlas;

    fn cell(x: u16, y: u16) -> CellText {
        CellText {
            atlas: Atlas::Grayscale,
            grid_pos: [x, y],
            color: [0, 0, 0, 1],
            ..CellText::default()
        }
    }

    // upstream test: `test Contents` (bare identifier)
    #[test]
    fn contents() {
        let rows = 10usize;
        let cols = 10usize;

        let mut c = Contents::default();
        c.resize(GridSize { columns: cols as u16, rows: rows as u16 });

        // We should start off empty after resizing.
        for y in 0..rows {
            assert_eq!(0, c.fg_rows[y + 1].len());
            for x in 0..cols {
                assert_eq!([0, 0, 0, 0], *c.bgCell(y, x));
            }
        }
        // The cursor row should have a capacity of 1 and also be empty.
        assert_eq!(1, c.fg_rows[0].capacity());
        assert_eq!(0, c.fg_rows[0].len());

        // Add some contents.
        let bg_cell: CellBg = [0, 0, 0, 1];
        let fg_cell = cell(4, 1);
        *c.bgCellMut(1, 4) = bg_cell;
        c.add(fg_cell);
        assert_eq!(bg_cell, *c.bgCell(1, 4));
        // The fg row index is offset by 1 because of the cursor list.
        assert_eq!(fg_cell, c.fg_rows[2][0]);

        // And we should be able to clear it.
        c.clear(1);
        for y in 0..rows {
            assert_eq!(0, c.fg_rows[y + 1].len());
            for x in 0..cols {
                assert_eq!([0, 0, 0, 0], *c.bgCell(y, x));
            }
        }

        // Add a block cursor.
        let cursor_cell = CellText {
            bools: CellText::default().bools.with(2, true),
            ..cell(2, 3)
        };
        c.setCursor(Some(cursor_cell), Some(CursorStyle::Block));
        assert_eq!(cursor_cell, c.fg_rows[0][0]);
        assert_eq!(cursor_cell, c.getCursorGlyph().unwrap());

        // And remove it.
        c.setCursor(None, None);
        assert_eq!(0, c.fg_rows[0].len());
        assert!(c.getCursorGlyph().is_none());

        // Add a hollow cursor.
        c.setCursor(Some(cursor_cell), Some(CursorStyle::BlockHollow));
        assert_eq!(cursor_cell, c.fg_rows[rows + 1][0]);
        assert_eq!(cursor_cell, c.getCursorGlyph().unwrap());
    }

    // upstream test: "Contents resize grows and shrinks"
    #[test]
    fn contents_resize_grows_and_shrinks() {
        let mut c = Contents::default();
        c.resize(GridSize { columns: 2, rows: 2 });
        let mut cell_value = cell(1, 1);
        c.add(cell_value);
        *c.bgCellMut(1, 1) = [0, 0, 0, 1];
        c.setCursor(Some(cell_value), Some(CursorStyle::Bar));

        c.resize(GridSize { columns: 4, rows: 3 });
        assert_eq!([0, 0, 0, 0], *c.bgCell(1, 1));
        assert_eq!(0, c.fg_rows[2].len());
        assert!(c.getCursorGlyph().is_none());
        cell_value.grid_pos = [3, 2];
        c.add(cell_value);

        c.resize(GridSize { columns: 1, rows: 1 });
        let cell_value = cell(0, 0);
        c.add(cell_value);
    }

    // upstream test: "Contents clear retains other content"
    #[test]
    fn contents_clear_retains_other_content() {
        let mut c = Contents::default();
        c.resize(GridSize { columns: 10, rows: 10 });
        let bg_cell_1: CellBg = [0, 0, 0, 1];
        let fg_cell_1 = cell(4, 1);
        *c.bgCellMut(1, 4) = bg_cell_1;
        c.add(fg_cell_1);
        let bg_cell_2: CellBg = [0, 0, 0, 1];
        let fg_cell_2 = cell(4, 2);
        *c.bgCellMut(2, 4) = bg_cell_2;
        c.add(fg_cell_2);

        // Clear row 1, this should leave row 2 untouched.
        c.clear(1);
        assert_eq!(bg_cell_2, *c.bgCell(2, 4));
        assert_eq!(fg_cell_2, c.fg_rows[3][0]);
    }

    // upstream test: "Contents clear last added content"
    #[test]
    fn contents_clear_last_added_content() {
        let mut c = Contents::default();
        c.resize(GridSize { columns: 10, rows: 10 });
        let bg_cell_1: CellBg = [0, 0, 0, 1];
        let fg_cell_1 = cell(4, 1);
        *c.bgCellMut(1, 4) = bg_cell_1;
        c.add(fg_cell_1);
        let bg_cell_2: CellBg = [0, 0, 0, 1];
        let fg_cell_2 = cell(4, 2);
        *c.bgCellMut(2, 4) = bg_cell_2;
        c.add(fg_cell_2);

        // Clear row 2, this should leave row 1 untouched.
        c.clear(2);
        assert_eq!(bg_cell_1, *c.bgCell(1, 4));
        assert_eq!(fg_cell_1, c.fg_rows[2][0]);
    }

    // upstream test: "Contents with zero-sized screen"
    #[test]
    fn contents_with_zero_sized_screen() {
        let mut c = Contents::default();
        c.setCursor(None, None);
        assert!(c.getCursorGlyph().is_none());
    }

    // upstream test: "Cell constraint widths". Cases and expected values are
    // identical; the local CellInfo fixture replaces terminal.page.Cell
    // (whose body is a T-0102 seam).
    #[test]
    fn cell_constraint_widths() {
        const SYMBOL: u32 = 0xE8EF;
        const POWERLINE: u32 = 0xE0B2;
        fn row(cps: &[u32]) -> Vec<CellInfo> {
            cps.iter().map(|&cp| CellInfo { cp, grid_width: 1 }).collect()
        }

        // symbol->nothing: 2
        {
            let cells = row(&[SYMBOL, 0, 0, 0]);
            assert_eq!(2, constraintWidth(&cells, 0, 4));
        }
        // symbol->character: 1
        {
            let cells = row(&[SYMBOL, 'z' as u32, 0, 0]);
            assert_eq!(1, constraintWidth(&cells, 0, 4));
        }
        // symbol->space: 2
        {
            let cells = row(&[SYMBOL, 0x20, 0, 0]);
            assert_eq!(2, constraintWidth(&cells, 0, 4));
        }
        // symbol->no-break space: 1
        {
            let cells = row(&[SYMBOL, 0xA0, 'z' as u32, 0]);
            assert_eq!(1, constraintWidth(&cells, 0, 4));
        }
        // symbol->end of row: 1
        {
            let cells = row(&[0x20, 0x20, 0x20, SYMBOL]);
            assert_eq!(1, constraintWidth(&cells, 3, 4));
        }
        // character->symbol: 2
        {
            let cells = row(&['z' as u32, SYMBOL, 0, 0]);
            assert_eq!(2, constraintWidth(&cells, 1, 4));
        }
        // symbol->symbol: 1,1
        {
            let cells = row(&[SYMBOL, SYMBOL, 0, 0]);
            assert_eq!(1, constraintWidth(&cells, 0, 4));
            assert_eq!(1, constraintWidth(&cells, 1, 4));
        }
        // symbol->space->symbol: 2,2
        {
            let cells = row(&[SYMBOL, 0x20, SYMBOL, 0]);
            assert_eq!(2, constraintWidth(&cells, 0, 4));
            assert_eq!(2, constraintWidth(&cells, 2, 4));
        }
        // symbol->powerline: 1
        {
            let cells = row(&[SYMBOL, POWERLINE, 0, 0]);
            assert_eq!(1, constraintWidth(&cells, 0, 4));
        }
        // powerline->symbol: 2
        {
            let cells = row(&[POWERLINE, SYMBOL, 0, 0]);
            assert_eq!(2, constraintWidth(&cells, 1, 4));
        }
        // powerline->nothing: 2
        {
            let cells = row(&[POWERLINE, 0, 0, 0]);
            assert_eq!(2, constraintWidth(&cells, 0, 4));
        }
        // powerline->space: 2
        {
            let cells = row(&[POWERLINE, 0x20, 0, 0]);
            assert_eq!(2, constraintWidth(&cells, 0, 4));
        }
    }
}
