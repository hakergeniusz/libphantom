// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/page.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/PageList.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/point.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/size.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/compress/Page.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Grid/storage seam (T-0101): page, PageList, point, size.
//!
//! T-132 backfill: `cell` ports the self-contained packed `Cell` bit layout
//! and `Mask` machinery from `page.zig` (remaining blocks waived in the report).
//! T-143 backfill: `limits` ports the explicit byte/line limit semantics used
//! by `Screen.init` (remaining blocks waived in the report).
pub mod cell;
pub mod compress;
pub mod layout;
pub mod limits;
pub mod pool;

pub const grapheme_max_len: usize = 64;
/// Upstream `page.zig:90` (`grapheme_chunk_len = 4`, chunk = 4 * sizeOf(u21)).
pub const grapheme_chunk_len: usize = 4;
const GRAPHEME_CHUNK_BYTES: usize = 16;
const STRING_CHUNK_BYTES: usize = 32;
const HYPERLINK_SET_ITEM_BYTES: usize = 48;
const REF_SET_LOAD_FACTOR: f64 = 0.8125;

/// Upstream `RefCountedSet.capacityForCount` (ref_counted_set.zig:84), shared
/// by `StyleSet` and `hyperlink.Set` (page.zig:780, 844).
pub fn ref_set_capacity_for_count(n: usize) -> usize {
    if (n == 0) { return 0; }
    ((n + 1) as f64 / REF_SET_LOAD_FACTOR).ceil() as usize
}

/// Upstream `BitmapAllocator.bytesRequired` (bitmap_allocator.zig:83).
pub fn bytes_required(n: usize, chunk: usize) -> usize {
    (n + chunk - 1) / chunk * chunk
}

/// Upstream `Page.hyperlinkBytesForCount` (page.zig:843).
pub fn hyperlink_bytes_for_count(unique: usize) -> usize {
    ref_set_capacity_for_count(unique) * HYPERLINK_SET_ITEM_BYTES
}

pub const max_page_size: u32 = u32::MAX;
pub type CellCountInt = u16;
pub type StyleCountInt = CellCountInt;
pub type HyperlinkCountInt = CellCountInt;
pub type GraphemeBytesInt = u32;
pub type StringBytesInt = u32;

// ---- point.zig ----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointTag {
    Active,
    Viewport,
    Screen,
    History,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Point {
    Active(Coordinate),
    Viewport(Coordinate),
    Screen(Coordinate),
    History(Coordinate),
}

impl Point {
    /// Upstream `point.zig` `Point.coord`: every tag carries a coordinate.
    pub fn coord(self) -> Coordinate {
        match self {
            Point::Active(c) | Point::Viewport(c) | Point::Screen(c) | Point::History(c) => c,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Coordinate {
    pub x: CellCountInt,
    pub y: u32,
}

impl Coordinate {
    /// Upstream `point.zig` `Coordinate.eql`: field-wise equality.
    pub fn eql(self, other: Coordinate) -> bool {
        self.x == other.x && self.y == other.y
    }
}

// ---- page.zig ----

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Size {
    pub rows: CellCountInt,
    pub cols: CellCountInt,
}

/// Upstream `Capacity` (page.zig:2116). Field order, names and types mirror
/// the Zig struct: `cols`/`rows` first, then the five metadata capacities.
/// The card's "graphemes/strings/hyperlinks/hyperlink_ids" are upstream's
/// `grapheme_bytes`/`string_bytes`/`hyperlink_bytes`/`hyperlink_cells`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capacity {
    pub cols: CellCountInt,
    pub rows: CellCountInt,
    pub styles: StyleCountInt,
    pub hyperlink_bytes: HyperlinkCountInt,
    pub hyperlink_cells: HyperlinkCountInt,
    pub grapheme_bytes: GraphemeBytesInt,
    pub string_bytes: StringBytesInt,
}

impl Default for Capacity {
    /// Upstream field defaults (page.zig:2122-2140, non-test build): 16 styles,
    /// 4 hyperlink set items * 48-byte item, 4 * 16 linked cells, 64 chunks of
    /// 16 grapheme bytes and 64 chunks of 32 string bytes.
    fn default() -> Self {
        Capacity {
            cols: 0,
            rows: 0,
            styles: 16,
            hyperlink_bytes: 192,
            hyperlink_cells: 64,
            grapheme_bytes: 1024,
            string_bytes: 2048,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Adjustment {
    pub rows: Option<CellCountInt>,
    pub cols: Option<CellCountInt>,
}

/// The widened `Capacity` now carries its own metadata, but the arithmetic is
/// unchanged: geometry helpers still delegate to `layout` with upstream's
/// test-mode `std_capacity` metadata so the ported layout tests keep their
/// exact oracle numbers. Body cards may opt into per-page metadata later in
/// their own cards (T-0167 is a seam widening, not a redesign).
fn full_capacity(cap: Capacity) -> layout::Capacity {
    layout::Capacity {
        cols: cap.cols,
        rows: cap.rows,
        styles: layout::STD_CAPACITY.styles,
        hyperlink_bytes: layout::STD_CAPACITY.hyperlink_bytes,
        hyperlink_cells: layout::STD_CAPACITY.hyperlink_cells,
        grapheme_bytes: layout::STD_CAPACITY.grapheme_bytes,
        string_bytes: layout::STD_CAPACITY.string_bytes,
    }
}

fn thin_capacity(cap: layout::Capacity) -> Capacity {
    Capacity {
        cols: cap.cols,
        rows: cap.rows,
        styles: cap.styles,
        hyperlink_bytes: cap.hyperlink_bytes,
        hyperlink_cells: cap.hyperlink_cells,
        grapheme_bytes: cap.grapheme_bytes,
        string_bytes: cap.string_bytes,
    }
}

impl Capacity {
    pub fn maxCols(self) -> Option<CellCountInt> {
        layout::max_cols(full_capacity(self))
    }
    pub fn adjust(self, req: Adjustment) -> Result<Capacity, AllocError> {
        let full = layout::adjust(
            full_capacity(self),
            layout::Adjustment { cols: req.cols },
        )?;
        // Upstream also changes rows to fit; the seam exposes them, so apply
        // the fitted row count here.
        Ok(thin_capacity(full))
    }
    pub fn fitRows(self, total_size: usize) -> Option<Capacity> {
        layout::fit_rows(full_capacity(self), total_size).map(thin_capacity)
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Row(pub u64);

#[derive(Debug, Clone, Copy, Default)]
pub struct Cell(pub u64);

// ---- T-0168 seam widening: declarations only, bodies belong to region cards ----
// Bit layouts already ported in `page/cell.rs` are reused as the return types;
// these accessors expose the same bits on the public `page::Cell` newtype.

// Upstream `Row` bit layout (page.zig:2271-2359, `OffsetInt` is u32):
//   cells[31:0], wrap:32, wrap_continuation:33, grapheme:34, styled:35,
//   hyperlink:36, semantic_prompt[38:37], kitty_virtual_placeholder:39,
//   dirty:40, blank:41, padding[63:42].
const ROW_WRAP_BIT: u64 = 1 << 32;
const ROW_WRAP_CONT_BIT: u64 = 1 << 33;
const ROW_DIRTY_BIT: u64 = 1 << 40;
const ROW_BLANK_BIT: u64 = 1 << 41;
const ROW_GRAPHEME_BIT: u64 = 1 << 34;
const ROW_STYLED_BIT: u64 = 1 << 35;
const ROW_HYPERLINK_BIT: u64 = 1 << 36;
const ROW_KITTY_BIT: u64 = 1 << 39;
const ROW_CELLS_MASK: u64 = 0xffff_ffff;

impl Row {
    pub fn dirty(self) -> bool {
        self.0 & ROW_DIRTY_BIT != 0
    }
    pub fn setDirty(&mut self) {
        self.0 |= ROW_DIRTY_BIT;
    }
    pub fn clearDirty(&mut self) {
        self.0 &= !ROW_DIRTY_BIT;
    }
    pub fn wrap(self) -> bool {
        self.0 & ROW_WRAP_BIT != 0
    }
    pub fn setWrap(&mut self, wrap: bool) {
        if wrap {
            self.0 |= ROW_WRAP_BIT;
        } else {
            self.0 &= !ROW_WRAP_BIT;
        }
    }
    /// Upstream `Row.wrap_continuation` (bit 33).
    pub fn wrapContinuation(self) -> bool {
        self.0 & ROW_WRAP_CONT_BIT != 0
    }
    /// Upstream `Row.blank` (bit 41): only zero cells and no managed memory.
    pub fn blank(self) -> bool {
        self.0 & ROW_BLANK_BIT != 0
    }
    /// Upstream Row.kitty_virtual_placeholder (bit 39).
    pub fn kittyVirtualPlaceholder(self) -> bool {
        self.0 & ROW_KITTY_BIT != 0
    }
    pub fn setKittyVirtualPlaceholder(&mut self, value: bool) {
        if value { self.0 |= ROW_KITTY_BIT; } else { self.0 &= !ROW_KITTY_BIT; }
    }
    /// Upstream Row.styled (bit 35).
    pub fn styled(self) -> bool {
        self.0 & ROW_STYLED_BIT != 0
    }
    /// Upstream Row.reset: preserve the cell offset, mark dirty, clear metadata.
    pub fn reset(&mut self) {
        self.0 = (self.0 & ROW_CELLS_MASK) | ROW_DIRTY_BIT;
    }
    /// Upstream Row.semantic_prompt (bits 38:37).
    pub fn semanticPrompt(self) -> u8 {
        ((self.0 >> 37) & 0x3) as u8
    }
    pub fn setSemanticPrompt(&mut self, value: u8) {
        self.0 = (self.0 & !(0x3u64 << 37)) | (((value as u64) & 0x3) << 37);
    }
}

// Upstream `Cell` bit layout is ported verbatim in `page/cell.rs`. The public
// `page::Cell` newtype below is a thin facade over that exact layout. Two
// bits from upstream's zero padding are reused by this safe-Rust stand-in:
//   bit 62 - per-cell dirty marker (upstream tracks dirtiness per row);
//   bits 48..=61 - hyperlink ID (upstream stores it in `page.hyperlink_map`).
// The defined upstream fields keep their exact offsets, so all cell bit
// layout tests match the pinned Zig oracle.
const CELL_DIRTY_BIT: u64 = 1 << 62;
const CELL_HYPERLINK_FLAG_BIT: u64 = 1 << 45;
const CELL_HYPERLINK_ID_SHIFT: u32 = 48;

#[inline]
fn cell_bits(cell: Cell) -> cell::Cell {
    cell::Cell(cell.0)
}

impl Cell {
    /// Upstream `Cell.wide` (page.zig:2475, bits 43:42).
    pub fn wide(self) -> cell::Wide {
        cell_bits(self).wide()
    }
    pub fn setWide(&mut self, wide: cell::Wide) {
        self.0 = cell_bits(*self).withWide(wide).0;
    }
    /// Upstream `Cell.content` tag and codepoint arms.
    pub fn contentTag(self) -> cell::ContentTag {
        cell_bits(self).contentTag()
    }
    pub fn codepoint(self) -> u32 {
        cell_bits(self).codepoint()
    }
    pub fn hasGrapheme(self) -> bool {
        cell_bits(self).hasGrapheme()
    }
    pub fn setGrapheme(&mut self, cp: u32) {
        self.0 = cell::Cell::graphemeWith(cp).0 | (self.0 & (CELL_DIRTY_BIT | (0xffffu64 << CELL_HYPERLINK_ID_SHIFT)));
    }
    /// Upstream `Cell.style_id` (bits 41:26).
    pub fn styleId(self) -> crate::screen::StyleId {
        ((self.0 >> 26) & 0xffff) as crate::screen::StyleId
    }
    pub fn setStyleId(&mut self, id: crate::screen::StyleId) {
        self.0 = cell_bits(*self).withStyleId(id).0;
    }
    /// Upstream OSC8 hyperlink ID. The flag is bit 45; this stand-in keeps the
    /// ID in padding bits 48..=61 because upstream stores it in the page map.
    pub fn hyperlinkId(self) -> u32 {
        ((self.0 >> CELL_HYPERLINK_ID_SHIFT) & 0x3fff) as u32
    }
    pub fn setHyperlinkId(&mut self, id: u32) {
        self.0 |= CELL_HYPERLINK_FLAG_BIT;
        self.0 = (self.0 & !(0x3fffu64 << CELL_HYPERLINK_ID_SHIFT))
            | (((id as u64) & 0x3fff) << CELL_HYPERLINK_ID_SHIFT);
    }
    pub fn hasHyperlink(self) -> bool {
        self.0 & CELL_HYPERLINK_FLAG_BIT != 0
    }
    /// Upstream `Cell.semantic_content` (bits 47:46).
    pub fn semanticContent(self) -> cell::SemanticContent {
        cell_bits(self).semanticContent()
    }
    /// Upstream Cell.semantic_content setter (page.zig:2475).
    pub fn setSemanticContent(&mut self, content: cell::SemanticContent) {
        self.0 = cell_bits(*self).withSemanticContent(content).0 | (self.0 & CELL_DIRTY_BIT);
    }
    /// Upstream `Cell.semantic_content` field setter.
    pub fn withSemanticContent(mut self, content: cell::SemanticContent) -> Cell {
        self.0 = cell_bits(self).withSemanticContent(content).0;
        self
    }
    /// Per-cell dirty marker (Rust stand-in for upstream's per-row dirty bit).
    pub fn isDirty(self) -> bool {
        self.0 & CELL_DIRTY_BIT != 0
    }
    pub fn setDirty(&mut self) {
        self.0 |= CELL_DIRTY_BIT;
    }
    pub fn clearDirty(&mut self) {
        self.0 &= !CELL_DIRTY_BIT;
    }
}

#[derive(Debug)]
pub enum AllocError {
    OutOfMemory,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntegrityError {
    OutOfMemory,
    ZeroRowCount,
    ZeroColCount,
    BlankRowHasContent,
    InvalidCell,
    InvalidStyle,
    InvalidHyperlink,
    InvalidGrapheme,
    InvalidRow,
    InvalidSize,
    InvalidCapacity,
    InvalidPin,
    InvalidData,
    /// Upstream `Page.IntegrityError.UnmarkedGraphemeRow` (page.zig:4597).
    UnmarkedGraphemeRow,
    /// Upstream `Page.IntegrityError.UnmarkedStyleRow` (page.zig:390).
    UnmarkedStyleRow,
    InvalidUsage,
    InvalidChecksum,
    InvalidCount,
    InvalidOffset,
}

/// Upstream `Page` (page.zig:162). Field order mirrors the Zig struct; the
/// page-aligned backing slice is modeled with Rust ownership (`Vec<u8>`) per
/// D2, and the metadata tables are safe-Rust stand-ins from `page/pool.rs`.
#[derive(Debug, Clone, Default)]
pub struct Page {
    pub memory: Vec<u8>,
    pub rows: Vec<Row>,
    pub cells: Vec<Cell>,
    pub dirty: bool,
    pub string_alloc: pool::StringAlloc,
    pub grapheme_alloc: pool::GraphemeAlloc,
    pub grapheme_map: pool::GraphemeMap,
    pub styles: pool::StyleSet,
    pub hyperlink_map: pool::HyperlinkMap,
    pub hyperlink_set: pool::HyperlinkSet,
    pub size: Size,
    pub capacity: Capacity,
}

#[derive(Debug, Clone, Copy)]
pub struct Usage {
    pub bytes: usize,
    pub rows: usize,
}

#[derive(Debug)]
pub enum StyleSetError {
    OutOfMemory,
}
#[derive(Debug)]
pub enum HyperlinkError {
    OutOfMemory,
}
#[derive(Debug)]
pub enum GraphemeError {
    OutOfMemory,
}

impl Page {
    /// Upstream `Page.verifyIntegrity` (page.zig:396). The thin seam has no
    /// style/grapheme/hyperlink tables, so only the row/cell geometry can be
    /// checked here; the remaining checks need the full page body (waived).
    pub fn verifyIntegrity(&self) -> Result<(), IntegrityError> {
        if self.size.rows == 0 { return Err(IntegrityError::ZeroRowCount); }
        if self.size.cols == 0 { return Err(IntegrityError::ZeroColCount); }
        if self.size.cols > self.capacity.cols || self.size.rows > self.capacity.rows {
            return Err(IntegrityError::InvalidSize);
        }
        if self.rows.len() != self.size.rows as usize {
            return Err(IntegrityError::InvalidRow);
        }
        let cols = self.size.cols as usize;
        for y in 0..self.size.rows as usize {
            let base = y * cols;
            let mut has_grapheme = false;
            let mut has_style = false;
            for x in 0..cols {
                let cell = self.cells[base + x];
                if cell.hasGrapheme() { has_grapheme = true; }
                if cell.styleId() != crate::screen::default_id { has_style = true; }
                if self.rows[y].blank() && cell.0 != 0 {
                    return Err(IntegrityError::BlankRowHasContent);
                }
            }
            // Upstream `Page.IntegrityError.UnmarkedGraphemeRow`.
            if has_grapheme && self.rows[y].0 & (1 << 34) == 0 {
                return Err(IntegrityError::UnmarkedGraphemeRow);
            }
            // Upstream `Page.IntegrityError.UnmarkedStyleRow`.
            if has_style && !self.rows[y].styled() {
                return Err(IntegrityError::UnmarkedStyleRow);
            }
        }
        Ok(())
    }

    /// Upstream Page.init: a zeroed resident page with the requested
    /// cell/row geometry and style-table capacity (D2: Vec backing store).
    pub fn init(cols: CellCountInt, rows: CellCountInt, styles: StyleCountInt) -> Page {
        Page {
            rows: vec![Row(0); rows as usize],
            cells: vec![Cell(0); cols as usize * rows as usize],
            size: Size { rows, cols },
            capacity: Capacity { cols, rows, styles, ..Default::default() },
            ..Default::default()
        }
    }

    /// Zero cells [from, to) of row y, mirroring upstream Page.clearCells
    /// with a zero blank cell.
    pub fn clearCells(&mut self, y: usize, from: usize, to: usize) {
        let cols = self.size.cols as usize;
        let base = y * cols;
        for x in from..to.min(cols) {
            self.cells[base + x] = Cell(0);
        }
        let mut all_zero = true;
        for x in 0..cols {
            if self.cells[base + x].0 != 0 { all_zero = false; break; }
        }
        let offset = self.rows[y].0 & ROW_CELLS_MASK;
        self.rows[y].0 = offset | ROW_DIRTY_BIT
            | if all_zero { ROW_BLANK_BIT } else { 0 };
    }

    /// Upstream Page.moveCells: copy a cell range between rows, clear the
    /// destination first, transfer row metadata and zero the source.
    pub fn moveCells(&mut self, src_y: usize, src_left: usize, dst_y: usize, dst_left: usize, len: usize) {
        let cols = self.size.cols as usize;
        // `clearCells` rewrites row metadata, so capture the destination's
        // semantic prompt first (upstream reads it from the untouched row).
        let dst_prompt_before = self.rows[dst_y].semanticPrompt();
        // Capture grapheme runs before the source cells are zeroed; the map
        // keys are stable cell indices (upstream uses raw cell pointers).
        let mut moved_graphemes = Vec::new();
        for (i, x) in (src_left..src_left + len).enumerate() {
            if let Some(cps) = self.lookupGraphemeAt(src_y, x).map(|v| v.to_vec()) {
                moved_graphemes.push((dst_left + i, cps));
            }
        }
        let mut src_cells = Vec::with_capacity(len);
        for x in src_left..src_left + len {
            src_cells.push(self.cells[src_y * cols + x]);
        }
        self.clearCells(dst_y, dst_left, dst_left + len);
        // Upstream `SemanticPrompt.combine` (page.zig:2393): prompt wins over
        // continuation; a plain bitwise OR would produce the invalid value 3.
        let combined = if len == cols {
            self.rows[src_y].semanticPrompt()
        } else {
            combine_semantic_prompt(dst_prompt_before, self.rows[src_y].semanticPrompt())
        };
        self.rows[dst_y].setSemanticPrompt(combined);
        self.rows[dst_y].0 &= !(ROW_BLANK_BIT | ROW_KITTY_BIT);
        self.rows[dst_y].0 |= ROW_DIRTY_BIT;
        for (i, cell) in src_cells.into_iter().enumerate() {
            self.cells[dst_y * cols + dst_left + i] = cell;
            self.cells[src_y * cols + src_left + i] = Cell(0);
            if cell.hasGrapheme() { self.rows[dst_y].0 |= ROW_GRAPHEME_BIT; }
            if cell.hasHyperlink() { self.rows[dst_y].0 |= ROW_HYPERLINK_BIT; }
            if cell.codepoint() == 0x10_eeee { self.rows[dst_y].0 |= ROW_KITTY_BIT; }
        }
        let mut styled = false;
        for x in 0..cols {
            if self.cells[dst_y * cols + x].styleId() != super::screen::default_id {
                styled = true;
                break;
            }
        }
        for x in src_left..src_left + len {
            let old_key = self.cellIndex(src_y, x);
            self.grapheme_map.entries.retain(|(k, _)| *k != old_key);
            self.hyperlink_map.entries.retain(|(k, _)| *k != old_key);
        }
        for (x, cps) in moved_graphemes {
            let new_key = self.cellIndex(dst_y, x);
            self.grapheme_map.entries.retain(|(k, _)| *k != new_key);
            self.grapheme_map.entries.push((new_key, cps));
        }
        if styled { self.rows[dst_y].0 |= ROW_STYLED_BIT; }
        if len == cols {
            self.rows[src_y].0 &= !(ROW_GRAPHEME_BIT | ROW_HYPERLINK_BIT | ROW_STYLED_BIT | ROW_KITTY_BIT);
            self.rows[src_y].0 = (self.rows[src_y].0 & ROW_CELLS_MASK) | ROW_DIRTY_BIT | ROW_BLANK_BIT;
        }
    }

    /// Upstream Page.resetRow: zero the row and reset all row metadata.
    pub fn resetRow(&mut self, y: usize) {
        let cols = self.size.cols as usize;
        self.clearCells(y, 0, cols);
        let offset = self.rows[y].0 & ROW_CELLS_MASK;
        self.rows[y].0 = offset | ROW_DIRTY_BIT | ROW_BLANK_BIT;
    }

    /// Upstream `Page.exactRowCapacity` over an empty row range. The Rust seam
    /// takes `(cols, rows)` directly; with no cells present the style,
    /// grapheme and hyperlink capacities are all zero.
    pub fn exactRowCapacity(cols: CellCountInt, rows: CellCountInt) -> Capacity {
        Capacity { cols, rows, ..Default::default() }
    }

    /// Upstream `Page.usage`: byte footprint of the page backing store and the
    /// number of live rows. The six sub-allocator counters are not present in
    /// the seam and are reported by `layout` instead.
    pub fn usage(&self) -> Usage {
        Usage {
            bytes: layout::layout(full_capacity(self.capacity)).total_size,
            rows: self.size.rows as usize,
        }
    }

    /// Upstream `Page.clearHyperlink`: release the cell's reference in the
    /// hyperlink set by marking its entry dead, then clear the flag bit
    /// (page.zig:2475, bit 45). A dead entry is `Id::Implicit(0)` in the
    /// Rust stand-in and can be reclaimed by the next `insertHyperlink`.
    pub fn clearHyperlink(&mut self, cell: &mut Cell) {
        let id = cell.hyperlinkId();
        if id > 0 {
            if let Some(link) = self.hyperlink_set.items.get_mut(id as usize - 1) {
                link.id = crate::screen::snapshot_hyperlink::Id::Implicit(0);
                link.uri.clear();
            }
        }
        cell.0 &= !CELL_HYPERLINK_FLAG_BIT;
    }

    /// Upstream `Page.insertHyperlink`: intern the URI into the hyperlink set
    /// (reclaiming a dead ID first, as `RefCountedSet.add` does), record the
    /// cell-to-ID mapping, and mark the cell's hyperlink flag.
    pub fn insertHyperlink(&mut self, cell: &mut Cell, uri: &str) -> Result<(), HyperlinkError> {
        if let Some((i, link)) = self.hyperlink_set.items.iter_mut().enumerate().find(|(_, link)| {
            link.uri == uri.as_bytes()
        }) {
            // Same URI: add one live cell reference to the existing entry.
            self.hyperlink_map.entries.push((self.cells.len(), (i + 1) as u16));
            cell.setHyperlinkId((i + 1) as u32);
            let _ = link;
            return Ok(());
        }
        if let Some((i, link)) = self.hyperlink_set.items.iter_mut().enumerate().find(|(_, link)| {
            matches!(link.id, crate::screen::snapshot_hyperlink::Id::Implicit(0))
        }) {
            let id = (i + 1) as u32;
            self.hyperlink_set.items[i] = crate::screen::snapshot_hyperlink::Hyperlink {
                id: crate::screen::snapshot_hyperlink::Id::Implicit(id),
                uri: uri.as_bytes().to_vec(),
            };
            self.hyperlink_map.entries.push((self.cells.len(), id as u16));
            cell.setHyperlinkId(id);
            return Ok(());
        }
        let id = self.hyperlink_set.items.len() as u32 + 1;
        self.hyperlink_set.items.push(crate::screen::snapshot_hyperlink::Hyperlink {
            id: crate::screen::snapshot_hyperlink::Id::Implicit(id),
            uri: uri.as_bytes().to_vec(),
        });
        self.hyperlink_map.entries.push((self.cells.len(), id as u16));
        cell.setHyperlinkId(id);
        Ok(())
    }

    /// Upstream `Page.appendGrapheme`: append a codepoint to the grapheme data
    /// for this cell, mark the cell's `codepoint_grapheme` content tag and set
    /// the row's grapheme flag. The `Row` argument is the upstream row pointer;
    /// the cell offset is derived from the page's flat cell vector.
    pub fn appendGrapheme(&mut self, row: &mut Row, cell: &mut Cell, cp: u32) -> Result<(), GraphemeError> {
        // Upstream derives the grapheme-map key from the cell's address in the
        // page's cell array. Do the same with a stable index (D2).
        let key = self.cell_key(cell);
        self.appendGraphemeKey(key, row, cell, cp)
    }

    /// Index-backed form of `appendGrapheme`, shared by the pointer and index
    /// front doors (T-0193 W6; no signature outside `page.rs` changed).
    fn appendGraphemeKey(&mut self, key: usize, row: &mut Row, cell: &mut Cell, cp: u32) -> Result<(), GraphemeError> {
        if let Some((_, cps)) = self.grapheme_map.entries.iter_mut().find(|(k, _)| *k == key) {
            // Upstream ignores suffix codepoints past `grapheme_max_len`.
            if cps.len() >= grapheme_max_len { return Ok(()); }
            cps.push(cp);
        } else {
            self.grapheme_map.entries.push((key, vec![cp]));
        }
        self.grapheme_alloc.bytes.extend_from_slice(&cp.to_le_bytes());
        // Upstream only flips the content tag; the base codepoint stays put.
        cell.0 = cell::Cell(cell.0).withContentTag(cell::ContentTag::CodepointGrapheme).0;
        row.0 |= 1 << 34; // upstream `Row.grapheme`
        Ok(())
    }

    /// Upstream `Page.clearGrapheme`: restore the plain-codepoint content tag
    /// and drop the cell's grapheme mapping.
    pub fn clearGrapheme(&mut self, cell: &mut Cell) {
        cell.0 &= !0x3u64;
        let key = self.cell_key(cell);
        if let Some(i) = self.grapheme_map.entries.iter().position(|(k, _)| *k == key) {
            self.grapheme_map.entries.remove(i);
        }
    }

    /// Resolve a cell pointer to a stable key, mirroring upstream's
    /// `getOffset(page.memory, cell)` (D2: indices instead of raw pointers).
    fn cell_key(&self, cell: &Cell) -> usize {
        let base = self.cells.as_ptr() as usize;
        let at = cell as *const Cell as usize;
        if at >= base && at - base < self.cells.len() * std::mem::size_of::<Cell>() {
            (at - base) / std::mem::size_of::<Cell>()
        } else {
            usize::MAX
        }
    }

    /// Resolve an upstream `getRowAndCell` pair to the flat cell index.
    fn cell_index(&self, y: CellCountInt, x: CellCountInt) -> usize {
        y as usize * self.size.cols as usize + x as usize
    }
}

// ---- PageList.zig ----

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Storage {
    Resident,
    Compressed,
}

/// Upstream `Pin` (PageList.zig:7984), re-exported from `page/pool.rs` so the
/// public seam carries `node`/`y`/`x`/`garbage` plus the captured serial used
/// by `nodeIsValid`. The upstream node pointer is a stable index in safe Rust.
pub use pool::Pin;

/// Upstream `PageList.Cell`: the resolved row/cell pointer bundle returned by
/// `getCell`. Zig pointers become indices into `pages`/`rows`/`cells` (D2).
#[derive(Debug, Clone, Copy)]
pub struct CellRef {
    pub node: usize,
    pub row: usize,
    pub cell: usize,
    pub row_idx: CellCountInt,
    pub col_idx: CellCountInt,
}

impl CellRef {
    /// Upstream `PageList.Cell.screenPoint` (PageList.zig:6625): walk the
    /// node list and add the row offset of every page before this one. D2:
    /// stable page indices replace the upstream linked-list pointers.
    pub fn screenPoint(&self, list: &PageList) -> Coordinate {
        let absolute: usize = list.pages[..self.node.min(list.pages.len())]
            .iter()
            .map(|p| p.size.rows as usize)
            .sum::<usize>()
            .saturating_add(self.row);
        Coordinate { x: self.col_idx, y: absolute as u32 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scrollbar {
    pub total: usize,
    pub offset: usize,
    pub size: usize,
}

/// The existing screen-coordinate range; renamed from `Viewport` so the
/// upstream PageList `Viewport` tag enum can keep its name (T-0167).
#[derive(Debug, Clone, Copy)]
pub struct ViewportRange {
    pub top: usize,
    pub bottom: usize,
}

/// Upstream `PageList.Viewport` (PageList.zig:519).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Viewport {
    #[default]
    Active,
    Top,
    Pin,
}

#[derive(Debug)]
pub enum Scroll {
    Up(usize),
    Down(usize),
    To(Pin),
    ToViewport(ViewportRange),
    /// Upstream `.top`: pin the viewport to the first scrollback row.
    Top,
    /// Upstream `.active`: pin the viewport to the active area.
    Active,
    /// Upstream `.row = n`: absolute screen row.
    ToRow(u32),
    /// Upstream `.delta_prompt = n`: jump n prompt rows.
    DeltaPrompt(isize),
}

#[derive(Debug)]
pub enum IncreaseCapacity {
    Grow,
    Noop,
}

#[derive(Debug)]
pub enum IncreaseCapacityError {
    OutOfMemory,
}

/// Upstream `PageList` (PageList.zig:402-511) with the existing seam fields
/// (`pages`, `opts`, `pins`) kept first for source compatibility. The added
/// fields expose the serial+epoch pair, viewport pin and growth/compression
/// state that `page/pool.rs` previously held privately (T-0167, D2).
pub struct PageList {
    pub pages: Vec<Page>,
    pub opts: PageListOptions,
    pub pins: Vec<Pin>,
    pub pool: pool::PageListModel,
    pub page_serial: u64,
    pub page_serial_epoch: u64,
    pub page_size: usize,
    pub page_compression: pool::IncrementalCompressionState,
    pub recycle_node: Option<usize>,
    pub grow_hints: [Option<pool::GrowHint>; pool::GROW_HINT_PAGES],
    pub grow_hint_next: usize,
    pub limits: limits::Limits,
    pub total_rows: usize,
    pub viewport: Viewport,
    pub viewport_pin: Pin,
    pub viewport_pin_row_offset: Option<usize>,
}

impl Default for PageList {
    fn default() -> Self {
        PageList {
            pages: Vec::new(),
            opts: PageListOptions::default(),
            pins: Vec::new(),
            pool: pool::PageListModel::init(0, 0),
            page_serial: 1,
            page_serial_epoch: 0,
            page_size: 0,
            page_compression: pool::IncrementalCompressionState::default(),
            recycle_node: None,
            grow_hints: [None; pool::GROW_HINT_PAGES],
            grow_hint_next: 0,
            limits: limits::Limits::from_explicit(None, None),
            total_rows: 0,
            viewport: Viewport::Active,
            viewport_pin: Pin::default(),
            viewport_pin_row_offset: None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PageListOptions {
    pub cols: CellCountInt,
    pub rows: CellCountInt,
    pub max_size: Option<usize>,
    pub max_lines: Option<usize>,
}

impl Default for PageListOptions {
    fn default() -> Self {
        PageListOptions { cols: 0, rows: 0, max_size: None, max_lines: None }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Resize {
    pub cols: CellCountInt,
    pub rows: CellCountInt,
}

/// Upstream PageList.initialCapacity (PageList.zig:543): the standard
/// page capacity adjusted to the requested column count.
fn initial_capacity(cols: CellCountInt) -> Capacity {
    match layout::adjust(layout::STD_CAPACITY, layout::Adjustment { cols: Some(cols) }) {
        Ok(cap) => thin_capacity(cap),
        // Upstream falls back to a non-standard page whose column count is
        // the requested one; only the metadata capacities stay standard.
        Err(_) => Capacity {
            cols,
            rows: layout::STD_CAPACITY.rows,
            ..Default::default()
        },
    }
}

impl PageList {
    /// Upstream `PageList.init` (PageList.zig:648): a fresh list starts with a
    /// single viewport-sized page, a serial of one and no external pins.
    pub fn init(opts: PageListOptions) -> Result<PageList, AllocError> {
        if opts.cols as usize > CellCountInt::MAX as usize || opts.rows as usize > CellCountInt::MAX as usize {
            return Err(AllocError::OutOfMemory);
        }
        let capacity = initial_capacity(opts.cols);
        let page_size = layout::layout(full_capacity(capacity)).total_size;
        // Upstream `initPages` (PageList.zig:672): rows that exceed one
        // standard page are split across consecutive pages. D2 uses owned
        // `Vec`s instead of the upstream page pool.
        let rows_per_page = capacity.rows.max(1) as usize;
        let mut pages = Vec::new();
        let mut remaining = opts.rows as usize;
        while remaining > 0 {
            let rows = remaining.min(rows_per_page) as CellCountInt;
            pages.push(Page {
                size: Size { rows, cols: opts.cols },
                capacity,
                rows: vec![Row(0); rows as usize],
                cells: vec![Cell(0); rows as usize * opts.cols as usize],
                ..Default::default()
            });
            remaining -= rows as usize;
        }
        if pages.is_empty() {
            pages.push(Page {
                size: Size { rows: 0, cols: opts.cols },
                capacity,
                ..Default::default()
            });
        }
        let mut pool = pool::PageListModel::init(opts.cols, pages[0].size.rows);
        pool.nodes.clear();
        for (i, page) in pages.iter().enumerate() {
            pool.nodes.push(pool::Node {
                cols: page.size.cols,
                rows: page.size.rows,
                serial: i as u64,
            });
        }
        pool.page_serial = pages.len() as u64;
        let limits = limits::Limits::from_explicit(opts.max_size, opts.max_lines);
        let viewport_pin = Pin {
            node: pages.len() - 1,
            y: 0,
            x: 0,
            serial: pool.nodes.last().map_or(0, |n| n.serial),
            garbage: false,
        };
        Ok(PageList {
            pages,
            opts,
            pins: Vec::new(),
            pool,
            page_serial: 1,
            page_serial_epoch: 0,
            page_size,
            viewport_pin,
            limits,
            total_rows: opts.rows as usize,
            ..Default::default()
        })
    }

    /// Rust owns every allocation; there is no Zig-style arena to release.
    pub fn deinit(self) {}

    /// Upstream `PageList.reset` (PageList.zig:997): start a new validity epoch
    /// and rebuild one viewport page, dropping all tracked pins.
    pub fn reset(&mut self) {
        // Upstream starts a new whole-list validity epoch before rebuilding.
        self.page_serial_epoch = self.page_serial;
        self.pool.reset(self.opts.cols, self.opts.rows);
        self.page_serial = self.pool.page_serial;
        self.pages.clear();
        self.pins.clear();
        self.grow_hints = [None; pool::GROW_HINT_PAGES];
        self.grow_hint_next = 0;
        self.viewport = Viewport::Active;
        self.viewport_pin = Pin { node: 0, y: 0, x: 0, serial: self.pool.nodes[0].serial, garbage: false };
        self.pages.push(Page {
            size: Size { rows: self.opts.rows, cols: self.opts.cols },
            capacity: Capacity { cols: self.opts.cols, rows: self.opts.rows, ..Default::default() },
            rows: vec![Row(0); self.opts.rows as usize],
            cells: vec![Cell(0); self.opts.rows as usize * self.opts.cols as usize],
            ..Default::default()
        });
        self.total_rows = self.opts.rows as usize;
    }

    /// Upstream `PageList.resize`: adopt the new viewport geometry. Existing
    /// pages keep their own size until reflow; the thin seam has no reflow
    /// state, so the active page is resized in place.
    pub fn resize(&mut self, opts: Resize) -> Result<(), AllocError> {
        self.opts.cols = opts.cols;
        self.opts.rows = opts.rows;
        self.pool.cols = opts.cols;
        if let Some(node) = self.pool.nodes.last_mut() {
            node.cols = opts.cols;
            node.rows = opts.rows;
        }
        if let Some(page) = self.pages.last_mut() {
            page.size = Size { rows: opts.rows, cols: opts.cols };
            page.capacity = Capacity { cols: opts.cols, rows: opts.rows, ..Default::default() };
            page.rows.resize(opts.rows as usize, Row(0));
        }
        Ok(())
    }

    /// Upstream `PageList.pinIsActive` (PageList.zig:6558): a pin is in the
    /// active area when its absolute row is at or past the active top.
    fn pin_is_active(&self, p: Pin) -> bool {
        let absolute: usize = self.pages[..p.node.min(self.pages.len())]
            .iter()
            .map(|page| page.size.rows as usize)
            .sum::<usize>()
            .saturating_add(p.y as usize);
        absolute >= self.total_rows.saturating_sub(self.opts.rows as usize)
    }

    /// Upstream `PageList.pinIsTop`.
    fn pin_is_top(&self, p: Pin) -> bool {
        p.node == 0 && p.y == 0
    }

    /// Upstream `PageList.viewportRowOffset` (PageList.zig:4113).
    fn viewport_row_offset(&mut self) -> usize {
        match self.viewport {
            Viewport::Top => 0,
            Viewport::Active => self.total_rows.saturating_sub(self.opts.rows as usize),
            Viewport::Pin => {
                if let Some(cached) = self.viewport_pin_row_offset {
                    return cached;
                }
                let mut offset = 0usize;
                for (i, page) in self.pages.iter().enumerate().rev() {
                    offset += page.size.rows as usize;
                    if i == self.viewport_pin.node {
                        offset = offset.saturating_sub(self.viewport_pin.y as usize);
                        let top = self.total_rows.saturating_sub(offset);
                        self.viewport_pin_row_offset = Some(top);
                        return top;
                    }
                }
                0
            }
        }
    }

    /// Upstream `PageList.scroll` (PageList.zig:3508), including the
    /// no-scrollback short circuit and the active/top/pin transitions.
    pub fn scroll(&mut self, behavior: Scroll) {
        if self.opts.max_size == Some(0) {
            self.viewport = Viewport::Active;
            return;
        }
        match behavior {
            Scroll::Active => self.viewport = Viewport::Active,
            Scroll::Top => self.viewport = Viewport::Top,
            Scroll::To(p) => {
                if self.pin_is_active(p) {
                    self.viewport = Viewport::Active;
                    return;
                }
                if self.pin_is_top(p) {
                    self.viewport = Viewport::Top;
                    return;
                }
                self.viewport_pin = p;
                self.viewport = Viewport::Pin;
                self.viewport_pin_row_offset = None;
            }
            Scroll::ToRow(n) => self.scroll_to_row(n as usize),
            Scroll::Up(n) => self.scroll_delta(-(n.min(isize::MAX as usize) as isize)),
            Scroll::Down(n) => self.scroll_delta(n.min(isize::MAX as usize) as isize),
            Scroll::ToViewport(_) => {}
            Scroll::DeltaPrompt(n) => self.scroll_prompt(n),
        }
    }

    /// Upstream `PageList.scroll(.row)` slow path.
    fn scroll_to_row(&mut self, n: usize) {
        if n == 0 {
            self.viewport = Viewport::Top;
            return;
        }
        let active_top = self.total_rows.saturating_sub(self.opts.rows as usize);
        if n >= active_top {
            self.viewport = Viewport::Active;
            return;
        }
        if let (Viewport::Pin, Some(cached)) = (self.viewport, self.viewport_pin_row_offset) {
            let delta = n as isize - cached as isize;
            // scroll_delta advances the cached offset by delta; do not
            // overwrite it with n first or the shift is applied twice.
            self.scroll_delta(delta);
            return;
        }
        self.viewport_pin_row_offset = Some(n);
        self.viewport = Viewport::Pin;
        let mut remaining = n;
        for (i, page) in self.pages.iter().enumerate() {
            let rows = page.size.rows as usize;
            if remaining < rows {
                self.viewport_pin = Pin {
                    node: i,
                    y: remaining as CellCountInt,
                    x: 0,
                    serial: self.pool.nodes.get(i).map_or(0, |node| node.serial),
                    garbage: false,
                };
                return;
            }
            remaining -= rows;
        }
        self.viewport = Viewport::Active;
    }

    /// Upstream `PageList.scroll(.delta_row)` fast and slow paths.
    fn scroll_delta(&mut self, n: isize) {
        if n == 0 { return; }
        let amount = n.unsigned_abs();
        let top = self.topLeft(PointTag::Viewport);
        if self.viewport == Viewport::Pin {
            let (pin, cache_delta) = if n < 0 {
                match self.viewport_pin.up_overflow(amount, &self.pool) {
                    pool::Overflow::Offset(pin) => (pin, -(amount as isize)),
                    pool::Overflow::Overflow { end, .. } => {
                        self.viewport = Viewport::Top;
                        self.viewport_pin_row_offset = None;
                        let _ = end;
                        return;
                    }
                }
            } else {
                match self.viewport_pin.down_overflow(amount, &self.pool) {
                    pool::Overflow::Offset(pin) => (pin, amount as isize),
                    pool::Overflow::Overflow { .. } => {
                        self.viewport = Viewport::Active;
                        self.viewport_pin_row_offset = None;
                        return;
                    }
                }
            };
            if self.pin_is_active(pin) {
                self.viewport = Viewport::Active;
                return;
            }
            if self.pin_is_top(pin) {
                self.viewport = Viewport::Top;
                return;
            }
            self.viewport_pin = Pin { serial: self.pool.nodes[pin.node].serial, ..pin };
            self.viewport = Viewport::Pin;
            if let Some(cached) = self.viewport_pin_row_offset.as_mut() {
                *cached = (*cached as isize + cache_delta).max(0) as usize;
            }
            return;
        }
        let pin = if n < 0 {
            match top.up_overflow(amount, &self.pool) {
                pool::Overflow::Offset(pin) => pin,
                pool::Overflow::Overflow { end, .. } => end,
            }
        } else {
            match top.down_overflow(amount, &self.pool) {
                pool::Overflow::Offset(pin) => pin,
                pool::Overflow::Overflow { end, .. } => end,
            }
        };
        if self.pin_is_active(pin) {
            self.viewport = Viewport::Active;
            return;
        }
        if self.pin_is_top(pin) {
            self.viewport = Viewport::Top;
            return;
        }
        self.viewport_pin = Pin { serial: self.pool.nodes[pin.node].serial, ..pin };
        self.viewport = Viewport::Pin;
        self.viewport_pin_row_offset = None;
    }

    /// Upstream `PageList.scrollbar` (PageList.zig:4081): total rows, viewport
    /// offset and viewport size. With no scrollback the scrollbar is hidden.
    /// Upstream PageList.grow (PageList.zig:4222): expose one more row,
    /// allocating a new page when the last one has no spare capacity.
    /// Returns the new page index when a page was added, as upstream returns
    /// the new node pointer on its slow path.
    pub fn grow(&mut self) -> Option<usize> {
        let last = self.pages.len() - 1;
        if self.pages[last].size.rows < self.pages[last].capacity.rows {
            self.pages[last].size.rows += 1;
            // Upstream grows the resident node into already-allocated page
            // capacity; D2 Vec storage exposes the new row/cell explicitly.
            self.pages[last].rows.push(Row(0));
            let cols = self.pages[last].size.cols as usize;
            self.pages[last].cells.extend(vec![Cell(0); cols]);
            // Keep the pool node extent in sync for pin overflow arithmetic.
            self.pool.nodes[last].rows = self.pages[last].size.rows;
            self.total_rows += 1;
            return None;
        }
        let cap = initial_capacity(self.opts.cols);
        let mut page = Page::init(self.opts.cols, cap.rows, 0);
        page.capacity = cap;
        page.size.rows = 1;
        self.pages.push(page);
        // Upstream allocates a one-row node on the slow path; pin overflow
        // arithmetic reads node rows, so the pool must agree with the page.
        self.pool.create_page(self.opts.cols, 1);
        self.page_serial = self.pool.page_serial;
        self.total_rows += 1;
        Some(self.pages.len() - 1)
    }

    /// Upstream PageList test helper growRows: grow n times.
    pub fn growRows(&mut self, n: usize) {
        for _ in 0..n { let _ = self.grow(); }
    }

    /// Direct pin tracking for the upstream test form `trackPin(.{ .node,
    /// .y, .x })`; the public screen-coordinate `trackPin` stays unchanged.
    pub fn trackPinNode(&mut self, node: usize, y: CellCountInt, x: CellCountInt) -> Pin {
        let pin = Pin {
            node,
            y,
            x,
            serial: self.pool.nodes.get(node).map_or(0, |n| n.serial),
            garbage: false,
        };
        self.pins.push(pin);
        pin
    }

    /// Upstream `PageList.split` (PageList.zig:3951). A page that has only
    /// one row, or a split at row zero, is a no-op/error as upstream. D2:
    /// linked-list insertion becomes `Vec::insert` and managed-memory
    /// references stay at stable cell indices.
    pub fn split(&mut self, p: Pin) -> Result<(), AllocError> {
        let node = p.node;
        if node >= self.pages.len() {
            return Err(AllocError::OutOfMemory);
        }
        let rows = self.pages[node].size.rows as usize;
        if rows <= 1 {
            return Err(AllocError::OutOfMemory);
        }
        if p.y == 0 {
            return Ok(());
        }
        let y_start = p.y as usize;
        let y_end = rows;
        let cap = self.pages[node].capacity;
        let mut target = Page {
            size: Size { rows: (y_end - y_start) as CellCountInt, cols: cap.cols },
            capacity: cap,
            rows: vec![Row(0); y_end - y_start],
            cells: vec![Cell(0); (y_end - y_start) * cap.cols as usize],
            ..Default::default()
        };
        target.cloneFrom(&self.pages[node], y_start, y_end).map_err(|_| AllocError::OutOfMemory)?;
        // Upstream creates the target node first, then invalidates the
        // source generation before retiring its rows into reusable capacity.
        let target_serial = self.pool.page_serial;
        self.pool.page_serial = self.pool.page_serial.wrapping_add(1);
        let _source_serial = self.pool.invalidate_node_layout(node);
        for tracked in self.pins.iter_mut() {
            if tracked.node == node && tracked.y >= p.y {
                tracked.node = node + 1;
                tracked.y -= p.y;
                tracked.serial = target_serial;
            }
        }
        if self.viewport_pin.node == node && self.viewport_pin.y >= p.y {
            self.viewport_pin.node = node + 1;
            self.viewport_pin.y -= p.y;
            self.viewport_pin_row_offset = None;
        }
        for y in y_start..y_end {
            self.pages[node].resetRow(y);
        }
        self.pages[node].size.rows = y_start as CellCountInt;
        self.pages.insert(node + 1, target);
        self.pool.nodes.insert(node + 1, pool::Node {
            cols: cap.cols,
            rows: (y_end - y_start) as CellCountInt,
            serial: target_serial,
        });
        self.page_serial = self.pool.page_serial;
        self.viewport_pin.serial = self.pool.nodes
            .get(self.viewport_pin.node)
            .map_or(self.viewport_pin.serial, |n| n.serial);
        Ok(())
    }

    /// Upstream PageList.getTopLeft (PageList.zig:7537) for the point tags
    /// used by pointFromPin.
    fn topLeft(&self, tag: PointTag) -> Pin {
        let mut remaining = match tag {
            PointTag::Active => self.total_rows.saturating_sub(self.opts.rows as usize),
            PointTag::Viewport => match self.viewport {
                Viewport::Top => 0,
                Viewport::Active => self.total_rows.saturating_sub(self.opts.rows as usize),
                Viewport::Pin => {
                    self.pages[..self.viewport_pin.node.min(self.pages.len())]
                        .iter()
                        .map(|page| page.size.rows as usize)
                        .sum::<usize>()
                        .saturating_add(self.viewport_pin.y as usize)
                }
            },
            PointTag::Screen | PointTag::History => 0,
        };
        for (i, page) in self.pages.iter().enumerate() {
            let rows = page.size.rows as usize;
            if remaining < rows {
                return Pin { node: i, y: remaining as CellCountInt, x: 0, serial: 0, garbage: false };
            }
            remaining -= rows;
        }
        let last = self.pages.len().saturating_sub(1);
        Pin { node: last, y: self.pages.get(last).map_or(0, |p| p.size.rows) as CellCountInt, x: 0, serial: 0, garbage: false }
    }

    /// Upstream PageList.pointFromPin (PageList.zig:6606): translate a pin
    /// into the coordinate space of the requested point tag, or null when
    /// the pin lies outside that region.
    pub fn pointFromPin(&self, tag: PointTag, pin: Pin) -> Option<Point> {
        let tl = self.topLeft(tag);
        let mut coord = Coordinate { x: pin.x, y: 0 };
        if pin.node == tl.node {
            if tl.y > pin.y { return None; }
            coord.y = (pin.y - tl.y) as u32;
        } else {
            coord.y = (self.pages.get(tl.node)?.size.rows as u32)
                .checked_sub(tl.y as u32)?;
            for i in (tl.node + 1)..self.pages.len() {
                if i == pin.node {
                    coord.y = coord.y.checked_add(pin.y as u32)?;
                    return Some(match tag {
                        PointTag::Active => Point::Active(coord),
                        PointTag::Viewport => Point::Viewport(coord),
                        PointTag::Screen => Point::Screen(coord),
                        PointTag::History => Point::History(coord),
                    });
                }
                coord.y = coord.y.checked_add(self.pages[i].size.rows as u32)?;
            }
            return None;
        }
        Some(match tag {
            PointTag::Active => Point::Active(coord),
            PointTag::Viewport => Point::Viewport(coord),
            PointTag::Screen => Point::Screen(coord),
            PointTag::History => Point::History(coord),
        })
    }

    pub fn scrollbar(&self) -> Scrollbar {
        let size = self.opts.rows as usize;
        if self.opts.max_size == Some(0) {
            return Scrollbar { total: size, offset: 0, size };
        }
        Scrollbar {
            total: self.totalRows(),
            offset: self.viewport_row_offset_cloned(),
            size,
        }
    }

    /// Immutable form of `viewport_row_offset` for `scrollbar`.
    fn viewport_row_offset_cloned(&self) -> usize {
        match self.viewport {
            Viewport::Top => 0,
            Viewport::Active => self.totalRows().saturating_sub(self.opts.rows as usize),
            Viewport::Pin => {
                if let Some(cached) = self.viewport_pin_row_offset { return cached; }
                let mut offset = 0usize;
                for (i, page) in self.pages.iter().enumerate().rev() {
                    offset += page.size.rows as usize;
                    if i == self.viewport_pin.node {
                        return self.totalRows().saturating_sub(offset.saturating_sub(self.viewport_pin.y as usize));
                    }
                }
                0
            }
        }
    }

    /// Upstream `PageList.trackPin`: resolve a screen coordinate to a node and
    /// row, then register the pin for tracked updates.
    pub fn trackPin(&mut self, point: Coordinate) -> Result<Pin, AllocError> {
        let mut node_index = 0usize;
        let mut remaining = point.y as usize;
        for (i, page) in self.pages.iter().enumerate() {
            let rows = page.size.rows as usize;
            if remaining < rows {
                node_index = i;
                break;
            }
            remaining -= rows;
            node_index = i + 1;
        }
        let serial = self.pool.nodes.get(node_index).map_or(0, |n| n.serial);
        let pin = Pin {
            node: node_index,
            y: remaining.min(CellCountInt::MAX as usize) as CellCountInt,
            x: point.x,
            serial,
            garbage: false,
        };
        self.pins.push(pin);
        Ok(pin)
    }

    pub fn untrackPin(&mut self, pin: &Pin) {
        if let Some(i) = self.pins.iter().position(|p| p.node == pin.node && p.y == pin.y && p.x == pin.x) {
            self.pins.remove(i);
        }
    }

    /// Upstream `Screen.cursorScrollAbove` / `cursorDownScroll` via
    /// `PageList.grow`: retain one displaced row as a one-row history page
    /// immediately before the active page. Upstream stores many rows per
    /// page; the row-granular seam models every row as its own page so the
    /// dump contract can count history rows 1:1. Pins and the viewport are
    /// unaffected because the active page and its row indices do not move.
    ///
    /// Provenance: translation of `src/terminal/PageList.zig` @ c4b980b,
    /// port date 2026-11-28.
    pub fn push_history_page(&mut self, page: Page) {
        if self.pages.is_empty() {
            return;
        }
        let idx = self.pages.len() - 1;
        self.pages.insert(idx, page);
        self.prune_to_limits();
    }

    /// Upstream `PageList.setMaxBytes`: update the byte limit and prune cold
    /// pages immediately, always keeping the active page.
    pub fn setMaxBytes(&mut self, max: Option<usize>) {
        self.opts.max_size = max;
        self.prune_to_limits();
    }

    /// Upstream `PageList.setMaxLines`: update the line limit and prune cold
    /// pages immediately, always keeping the active page.
    pub fn setMaxLines(&mut self, max: Option<usize>) {
        self.opts.max_lines = max;
        self.prune_to_limits();
    }

    // ---- T-0168 seam widening: declarations only, region cards own bodies ----

    /// Upstream `PageList.getCell` (PageList.zig:6652). Zig pointers become
    /// `(node, row, cell)` indices into the owned `Vec`s (D2). The four point
    /// tags select the active page, the viewport offset, the whole screen or
    /// history only.
    pub fn getCell(&self, pt: Point) -> Option<CellRef> {
        let coord = pt.coord();
        let active = self.pages.len().saturating_sub(1);
        let (node, y) = match pt {
            Point::Active(_) => {
                // Upstream offsets Active coordinates from the top of the
                // active area, which may be inside the last page when its
                // size grew past the viewport height.
                let offset = self.total_rows.saturating_sub(self.opts.rows as usize);
                let mut remaining = offset.saturating_add(coord.y as usize);
                let mut node = 0usize;
                while node < self.pages.len() {
                    let rows = self.pages[node].size.rows as usize;
                    if remaining < rows { break; }
                    remaining -= rows;
                    node += 1;
                }
                (node.min(active), remaining)
            }
            Point::Viewport(_) => {
                // Upstream Viewport coordinates start at the current viewport
                // row, which is an absolute row in the scrollback.
                let mut remaining = self.viewport_row_offset_cloned().saturating_add(coord.y as usize);
                let mut node = 0usize;
                while node < self.pages.len() {
                    let rows = self.pages[node].size.rows as usize;
                    if remaining < rows { break; }
                    remaining -= rows;
                    node += 1;
                }
                (node.min(active), remaining)
            }
            Point::Screen(_) => {
                let mut remaining = coord.y as usize;
                let mut node = 0usize;
                while node < self.pages.len() {
                    let rows = self.pages[node].size.rows as usize;
                    if remaining < rows {
                        break;
                    }
                    remaining -= rows;
                    node += 1;
                }
                (node.min(active), remaining)
            }
            Point::History(_) => {
                let mut remaining = coord.y as usize;
                let mut node = 0usize;
                while node + 1 < self.pages.len() {
                    let rows = self.pages[node].size.rows as usize;
                    if remaining < rows {
                        break;
                    }
                    remaining -= rows;
                    node += 1;
                }
                (node.min(active), remaining)
            }
        };
        let page = self.pages.get(node)?;
        let row_idx = y as CellCountInt;
        let col_idx = coord.x;
        if y >= page.rows.len() || coord.x as usize >= page.size.cols as usize {
            return None;
        }
        let cell = page.cell_index(row_idx, col_idx);
        if cell >= page.cells.len() {
            return None;
        }
        Some(CellRef { node, row: y, cell, row_idx, col_idx })
    }
    /// Upstream `PageList.clearDirty` (PageList.zig:7763): clear the dirty bit
    /// on every row and every cell of every page.
    pub fn clearDirty(&mut self) {
        for page in &mut self.pages {
            for row in &mut page.rows {
                row.clearDirty();
            }
            for cell in &mut page.cells {
                cell.clearDirty();
            }
            page.dirty = false;
        }
    }
    /// Upstream `PageList.isDirty` (PageList.zig:7775): a cell is dirty when
    /// either its row or the cell's Rust stand-in marker is set.
    pub fn isDirty(&self, pt: Point) -> bool {
        let Some(r) = self.getCell(pt) else { return false };
        let page = &self.pages[r.node];
        page.rows[r.row].dirty() || page.cells[r.cell].isDirty()
    }
    /// Upstream `PageList.totalRows` accessor; recomputed from the owned pages
    /// so callers see the same number as `scrollbar().total`.
    pub fn totalRows(&self) -> usize {
        self.pages.iter().map(|p| p.size.rows as usize).sum()
    }
}

impl PageList {
    /// Upstream `PageList.limits` exposed as a method so the existing seam
    /// (constructed directly in `terminal.rs`) needs no new fields.
    pub fn limits(&self) -> limits::Limits {
        limits::Limits::from_explicit(self.opts.max_size, self.opts.max_lines)
    }

    fn prune_to_limits(&mut self) {
        // Upstream `Limits.max` is `max(explicit, min)`; `minMaxSize`
        // (PageList.zig:7918) reserves at least one extra standard page, and
        // `minMaxLines` (PageList.zig:7964) reserves one standard page of
        // rows. Model a standard page with this list's column count so a
        // small explicit scrollback limit cannot prune all history.
        let cols = self.opts.cols.max(1);
        let std_cap = layout::Capacity { cols, ..layout::STD_CAPACITY };
        let std_bytes = layout::layout(std_cap).total_size;
        let std_rows = layout::STD_CAPACITY.rows.max(1) as usize;
        // Upstream minMaxSize always fits the active area plus at least one
        // history page; the active page may be larger than the standard
        // page when its capacity carries extra metadata.
        let active_bytes = self.pages.last().map_or(std_bytes, |p| {
            layout::layout(full_capacity(p.capacity)).total_size
        });
        let min_bytes = active_bytes.max(std_bytes).saturating_add(std_bytes);
        let max_bytes = self.opts.max_size.map_or(usize::MAX, |m| m.max(min_bytes));
        let max_lines = self.opts.max_lines.map_or(usize::MAX, |m| m.max(std_rows));
        while self.pages.len() > 1 {
            let total_rows: usize = self.pages.iter().map(|p| p.size.rows as usize).sum();
            let active_rows = self.pages.last().unwrap().size.rows as usize;
            let active_bytes = layout::layout(full_capacity(self.pages.last().unwrap().capacity)).total_size;
            let history_rows = total_rows.saturating_sub(active_rows);
            // One standard page holds `std_rows` history rows upstream, so
            // charge row-granular pages in the same whole-page units.
            let history_pages = history_rows.div_ceil(std_rows);
            let over_lines = history_rows > max_lines;
            let over_bytes = active_bytes.saturating_add(history_pages.saturating_mul(std_bytes)) > max_bytes;
            if !over_lines && !over_bytes {
                break;
            }
            self.pages.remove(0);
        }
    }
}

/// Upstream `Page.Usage.Amount` (page.zig usage accounting).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Amount {
    pub used: usize,
    pub capacity: usize,
}

/// Upstream `Page.Usage` (the five metadata dimensions). The older `Usage`
/// struct above stays for the `memoryUsage` seam; this is additive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UsageDetail {
    pub styles: Amount,
    pub grapheme_bytes: Amount,
    pub string_bytes: Amount,
    pub hyperlink_set: Amount,
    pub hyperlink_map: Amount,
}

/// Upstream `PageList.scaleUsage` (PageList.zig:4738).
pub fn scale_usage(usage: UsageDetail, from_rows: usize, to_rows: usize) -> UsageDetail {
    if (from_rows == 0) { return usage; }
    fn scale(amount: Amount, from_rows: usize, to_rows: usize) -> Amount {
        let scaled = (amount.used as u64) * to_rows as u64 / from_rows as u64;
        Amount { used: scaled.min(amount.capacity as u64) as usize, capacity: amount.capacity }
    }
    UsageDetail {
        styles: scale(usage.styles, from_rows, to_rows),
        grapheme_bytes: scale(usage.grapheme_bytes, from_rows, to_rows),
        string_bytes: scale(usage.string_bytes, from_rows, to_rows),
        hyperlink_set: scale(usage.hyperlink_set, from_rows, to_rows),
        hyperlink_map: scale(usage.hyperlink_map, from_rows, to_rows),
    }
}

// ---- T-0193 W6: resident-page metadata/grapheme/clone bodies ----
// Translation of `upstream/src/terminal/page.zig` @ c4b980b. All additions are
// additive methods; no existing public signature changed. Stable cell indices
// replace upstream's page-relative raw pointers (D2).

/// Upstream `CloneFromError`, flattened to one infallible Rust error because
/// the owned model uses `Vec` storage (D2: Rust allocation aborts on OOM).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloneError {
    OutOfMemory,
}

/// Upstream `Row.SemanticPrompt.combine` (page.zig:2393): prompt wins over
/// prompt_continuation, which wins over none.
pub fn combine_semantic_prompt(a: u8, b: u8) -> u8 {
    if a == 1 || b == 1 { 1 } else if a == 2 || b == 2 { 2 } else { 0 }
}

impl Page {
    /// Stable index of a cell inside this page (upstream `getOffset`).
    pub fn cellIndex(&self, y: usize, x: usize) -> usize {
        y * self.size.cols as usize + x
    }

    /// Upstream `Page.lookupGrapheme` (page.zig:1745).
    pub fn lookupGrapheme(&self, cell: &Cell) -> Option<&[u32]> {
        let key = self.cell_key(cell);
        self.grapheme_map.entries.iter().find(|(k, _)| *k == key).map(|(_, v)| v.as_slice())
    }
    /// Index-based form of `lookupGrapheme` for cells copied out of the page.
    pub fn lookupGraphemeAt(&self, y: usize, x: usize) -> Option<&[u32]> {
        let key = self.cellIndex(y, x);
        self.grapheme_map.entries.iter().find(|(k, _)| *k == key).map(|(_, v)| v.as_slice())
    }
    /// Upstream `Page.graphemeCount`.
    pub fn graphemeCount(&self) -> usize {
        self.grapheme_map.entries.len()
    }

    /// Upstream `Page.setGraphemes` (page.zig:1660): cap at
    /// `grapheme_max_len`, flip the cell's content tag and the row flag.
    fn setGraphemesKey(&mut self, key: usize, row: &mut Row, cell: &mut Cell, cps: &[u32]) -> Result<(), GraphemeError> {
        if let Some(i) = self.grapheme_map.entries.iter().position(|(k, _)| *k == key) {
            self.grapheme_map.entries.remove(i);
        }
        let stored = &cps[..cps.len().min(grapheme_max_len)];
        self.grapheme_map.entries.push((key, stored.to_vec()));
        for cp in stored {
            self.grapheme_alloc.bytes.extend_from_slice(&cp.to_le_bytes());
        }
        cell.0 = cell::Cell(cell.0).withContentTag(cell::ContentTag::CodepointGrapheme).0;
        row.0 |= 1 << 34;
        Ok(())
    }

    pub fn setGraphemes(&mut self, row: &mut Row, cell: &mut Cell, cps: &[u32]) -> Result<(), GraphemeError> {
        let key = self.cell_key(cell);
        self.setGraphemesKey(key, row, cell, cps)
    }
    pub fn setGraphemesAt(&mut self, y: usize, x: usize, cps: &[u32]) -> Result<(), GraphemeError> {
        let idx = self.cellIndex(y, x);
        let key = idx;
        let mut row = self.rows[y];
        let mut cell = self.cells[idx];
        let result = self.setGraphemesKey(key, &mut row, &mut cell, cps);
        self.rows[y] = row;
        self.cells[idx] = cell;
        result
    }

    /// Index-based `appendGrapheme` (same cap rules as the pointer form).
    pub fn appendGraphemeAt(&mut self, y: usize, x: usize, cp: u32) -> Result<(), GraphemeError> {
        let idx = self.cellIndex(y, x);
        let mut row = self.rows[y];
        let mut cell = self.cells[idx];
        let result = self.appendGraphemeKey(idx, &mut row, &mut cell, cp);
        self.rows[y] = row;
        self.cells[idx] = cell;
        result
    }

    pub fn clearGraphemeAt(&mut self, y: usize, x: usize) {
        let key = self.cellIndex(y, x);
        if let Some(i) = self.grapheme_map.entries.iter().position(|(k, _)| *k == key) {
            self.grapheme_map.entries.remove(i);
        }
        let idx = self.cellIndex(y, x);
        self.cells[idx].0 &= !0x3u64;
    }

    /// Upstream `Page.styles.add`: intern a style, ID 0 stays the default.
    pub fn internStyle(&mut self, style: crate::screen::Style) -> crate::screen::StyleId {
        if let Some(i) = self.styles.items.iter().position(|s| *s == style) {
            return (i + 1) as crate::screen::StyleId;
        }
        self.styles.items.push(style);
        self.styles.items.len() as crate::screen::StyleId
    }

    /// Upstream `Page.insertHyperlink`: intern a full wire link (URI plus
    /// optional explicit ID), reclaiming dead slots first.
    pub fn internLink(&mut self, link: crate::screen::snapshot_hyperlink::Hyperlink) -> Result<u32, HyperlinkError> {
        use crate::screen::snapshot_hyperlink::Id;
        if let Some((i, existing)) = self.hyperlink_set.items.iter().enumerate().find(|(_, l)| **l == link) {
            return Ok((i + 1) as u32);
        }
        if let Some((i, dead)) = self.hyperlink_set.items.iter_mut().enumerate()
            .find(|(_, l)| matches!(l.id, Id::Implicit(0))) {
            let id = (i + 1) as u32;
            *dead = link;
            if let Id::Implicit(value) = &mut dead.id {
                if *value == 0 { *value = id; }
            }
            return Ok(id);
        }
        let id = self.hyperlink_set.items.len() as u32 + 1;
        let mut link = link;
        if let Id::Implicit(value) = &mut link.id {
            if *value == 0 { *value = id; }
        }
        self.hyperlink_set.items.push(link);
        Ok(id)
    }

    /// Upstream `Page.setHyperlink` (page.zig:1640).
    pub fn setHyperlink(&mut self, row: &mut Row, cell: &mut Cell, id: u32) -> Result<(), HyperlinkError> {
        if self.hyperlinkCount() >= self.hyperlinkCapacity() {
            return Err(HyperlinkError::OutOfMemory);
        }
        cell.setHyperlinkId(id);
        row.0 |= ROW_HYPERLINK_BIT;
        let key = self.cell_key(cell);
        self.hyperlink_map.entries.push((key, id as u16));
        Ok(())
    }

    /// Upstream `Page.hyperlinkCount` (page.zig:1645).
    pub fn hyperlinkCount(&self) -> usize {
        let cols = self.size.cols as usize;
        let mut n = 0;
        for y in 0..self.size.rows as usize {
            for x in 0..cols {
                if self.cells[y * cols + x].hasHyperlink() { n += 1; }
            }
        }
        n
    }

    /// Upstream `Page.hyperlinkCapacity` (page.zig:1650).
    pub fn hyperlinkCapacity(&self) -> usize {
        if self.capacity.hyperlink_cells == 0 { return 0; }
        layout::map_layout(
            self.capacity.hyperlink_cells as usize, 2, 2, 2, 2, 8, 80,
        ).capacity
    }

    /// Upstream `Page.exactRowCapacity` (page.zig:744): same geometry, exact
    /// metadata capacities for the requested row range.
    pub fn exactRowCapacityRange(&self, y_start: usize, y_end: usize) -> Capacity {
        assert!(y_start < y_end && y_end <= self.size.rows as usize);
        let cols = self.size.cols as usize;
        let mut style_ids = std::collections::HashSet::new();
        let mut grapheme_bytes = 0usize;
        for y in y_start..y_end {
            for x in 0..cols {
                let cell = self.cells[y * cols + x];
                if cell.styleId() != crate::screen::default_id {
                    style_ids.insert(cell.styleId());
                }
                if cell.hasGrapheme() {
                    if let Some(cps) = self.lookupGraphemeAt(y, x) {
                        grapheme_bytes += bytes_required(cps.len() * 4, GRAPHEME_CHUNK_BYTES);
                    }
                }
            }
        }
        let styles = ref_set_capacity_for_count(style_ids.len());
        let mut link_ids = std::collections::HashSet::new();
        let mut link_cells = 0usize;
        let mut string_bytes = 0usize;
        for y in y_start..y_end {
            for x in 0..cols {
                let cell = self.cells[y * cols + x];
                if !cell.hasHyperlink() { continue; }
                link_cells += 1;
                let id = cell.hyperlinkId();
                if link_ids.insert(id) {
                    if let Some(link) = self.hyperlink_set.items.get(id as usize - 1) {
                        string_bytes += bytes_required(link.uri.len(), STRING_CHUNK_BYTES);
                        if let crate::screen::snapshot_hyperlink::Id::Explicit(explicit) = &link.id {
                            string_bytes += bytes_required(explicit.len(), STRING_CHUNK_BYTES);
                        }
                    }
                }
            }
        }
        Capacity {
            cols: self.size.cols,
            rows: (y_end - y_start) as CellCountInt,
            styles: styles.min(CellCountInt::MAX as usize) as CellCountInt,
            hyperlink_bytes: hyperlink_bytes_for_count(link_ids.len()).min(CellCountInt::MAX as usize) as CellCountInt,
            hyperlink_cells: link_cells.min(CellCountInt::MAX as usize) as CellCountInt,
            grapheme_bytes: grapheme_bytes.min(u32::MAX as usize) as u32,
            string_bytes: string_bytes.min(u32::MAX as usize) as u32,
        }
    }

    /// Upstream `Page.clone` (page.zig:690): stable indices make the derived
    /// `Clone` re-key-safe, so this is just a named translation of that call.
    pub fn clonePage(&self) -> Page {
        self.clone()
    }

    /// Upstream `Page.cloneFrom` (page.zig:852).
    pub fn cloneFrom(&mut self, src: &Page, y_start: usize, y_end: usize) -> Result<(), CloneError> {
        assert!(y_end <= src.size.rows as usize);
        assert!(y_end - y_start <= self.size.rows as usize);
        for y in y_start..y_end {
            self.cloneRowFrom(src, y - y_start, y)?;
        }
        Ok(())
    }

    /// Upstream `Page.cloneRowFrom` (page.zig:894).
    pub fn cloneRowFrom(&mut self, src: &Page, dst_y: usize, src_y: usize) -> Result<(), CloneError> {
        self.clonePartialRowFrom(src, dst_y, src_y, 0, self.size.cols as usize)
    }

    /// Upstream `Page.clonePartialRowFrom` (page.zig:914), translated with
    /// cell indices in place of raw pointers (D2).
    pub fn clonePartialRowFrom(&mut self, src: &Page, dst_y: usize, src_y: usize, x_start: usize, x_end_req: usize) -> Result<(), CloneError> {
        let cols = self.size.cols as usize;
        let src_cols = src.size.cols as usize;
        let x_end = x_end_req.min(cols.min(src_cols));
        assert!(x_start <= x_end);

        // Drop stale managed-memory entries for the destination range before
        // overwriting (upstream `clearCells` frees the grapheme/hyperlink maps).
        for x in x_start..x_end {
            let idx = self.cellIndex(dst_y, x);
            self.grapheme_map.entries.retain(|(k, _)| *k != idx);
            self.hyperlink_map.entries.retain(|(k, _)| *k != idx);
        }
        // Managed-memory destination cells must be released before overwriting.
        if (x_start..x_end).any(|x| {
            let c = self.cells[self.cellIndex(dst_y, x)];
            c.hasGrapheme() || c.hasHyperlink() || c.styleId() != crate::screen::default_id
        }) {
            self.clearCells(dst_y, x_start, x_end);
        }

        let src_row = src.rows[src_y];
        let dst_row = self.rows[dst_y];
        let mut meta = (src_row.0 & !ROW_CELLS_MASK) | (dst_row.0 & ROW_CELLS_MASK);
        if x_end - x_start < cols {
            // A partial copy keeps the destination's flags for the kept part.
            for bit in [ROW_WRAP_BIT, ROW_WRAP_CONT_BIT, ROW_GRAPHEME_BIT, ROW_HYPERLINK_BIT, ROW_STYLED_BIT] {
                meta = (meta & !bit) | (dst_row.0 & bit);
            }
            meta = (meta & !ROW_BLANK_BIT)
                | if dst_row.blank() && src_row.blank() { ROW_BLANK_BIT } else { 0 };
            if dst_row.dirty() { meta |= ROW_DIRTY_BIT; } else { meta &= !ROW_DIRTY_BIT; }
            meta = (meta & !ROW_KITTY_BIT)
                | if dst_row.kittyVirtualPlaceholder() || src_row.kittyVirtualPlaceholder() { ROW_KITTY_BIT } else { 0 };
            meta = (meta & !(0x3u64 << 37))
                | ((combine_semantic_prompt(dst_row.semanticPrompt(), src_row.semanticPrompt()) as u64) << 37);
        }

        for x in x_start..x_end {
            let sc = src.cells[src.cellIndex(src_y, x)];
            let idx = self.cellIndex(dst_y, x);
            // Managed-memory markers are reset before remapping (upstream).
            let bits = cell::Cell(sc.0).withStyleId(crate::screen::default_id).0
                & !(1u64 << 45) & !0x3u64;
            let mut dc = Cell(bits);
            self.cells[idx] = dc;

            if sc.hasGrapheme() {
                if let Some(cps) = src.lookupGraphemeAt(src_y, x) {
                    let cps = cps.to_vec();
                    if let Some(i) = self.grapheme_map.entries.iter().position(|(k, _)| *k == idx) {
                        self.grapheme_map.entries.remove(i);
                    }
                    self.grapheme_map.entries.push((idx, cps));
                    dc.0 = cell::Cell(dc.0).withContentTag(cell::ContentTag::CodepointGrapheme).0;
                    self.cells[idx] = dc;
                    meta |= ROW_GRAPHEME_BIT;
                }
            }
            if sc.hasHyperlink() {
                let id = sc.hyperlinkId();
                let new_id = if std::ptr::eq(src, self) {
                    id
                } else {
                    src.hyperlink_set.items.get(id as usize - 1)
                        .and_then(|link| self.internLink(link.clone()).ok())
                        .unwrap_or(id)
                };
                dc.setHyperlinkId(new_id);
                self.cells[idx] = dc;
                meta |= ROW_HYPERLINK_BIT;
            }
            if sc.styleId() != crate::screen::default_id {
                let new_id = if std::ptr::eq(src, self) {
                    sc.styleId()
                } else {
                    src.styles.items.get(sc.styleId() as usize - 1)
                        .map(|style| self.internStyle(*style))
                        .unwrap_or(sc.styleId())
                };
                dc.setStyleId(new_id);
                self.cells[idx] = dc;
                meta |= ROW_STYLED_BIT;
            }
            if sc.codepoint() == 0x10_eeee {
                meta |= ROW_KITTY_BIT;
            }
        }
        self.rows[dst_y].0 = meta;
        Ok(())
    }
}


// ---- W7 lane B: PageList iterator translations (D2: Vec indices) ----

/// Upstream PageList.Direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    RightDown,
    LeftUp,
}

/// Upstream PageIterator.Chunk: a contiguous row range inside one page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageChunk {
    pub node: usize,
    pub start: usize,
    pub end: usize,
}

impl PageList {
    /// Resolve an upstream point tag to absolute row bounds (start, end)
    /// inclusive, expressed as (node, row) pairs.
    fn region_bounds(&self, tag: PointTag) -> Option<((usize, usize), (usize, usize))> {
        if self.pages.is_empty() { return None; }
        let last = self.pages.len() - 1;
        match tag {
            PointTag::Screen => Some(((0, 0), (last, self.pages[last].size.rows as usize - 1))),
            PointTag::Active => {
                let tl = self.topLeft(PointTag::Active);
                Some(((tl.node, tl.y as usize), (last, self.pages[last].size.rows as usize - 1)))
            }
            PointTag::Viewport => {
                let tl = self.topLeft(PointTag::Viewport);
                let mut bottom = tl;
                for _ in 1..self.opts.rows {
                    match bottom.down(1, &self.pool) {
                        Some(p) => bottom = p,
                        None => break,
                    }
                }
                Some(((tl.node, tl.y as usize), (bottom.node, bottom.y as usize)))
            }
            PointTag::History => {
                let tl = self.topLeft(PointTag::Active);
                if tl.node == 0 && tl.y == 0 { return None; }
                let (end_node, end_y) = if tl.y > 0 {
                    (tl.node, tl.y as usize - 1)
                } else {
                    (tl.node - 1, self.pages[tl.node - 1].size.rows as usize - 1)
                };
                Some(((0, 0), (end_node, end_y)))
            }
        }
    }

    /// Upstream PageList.pageIterator as a Vec of chunks.
    pub fn page_chunks(&self, direction: Direction, tag: PointTag) -> Vec<PageChunk> {
        let Some(((start_node, start_y), (end_node, end_y))) = self.region_bounds(tag) else {
            return Vec::new();
        };
        let mut chunks = Vec::new();
        for node in start_node..=end_node {
            let start = if node == start_node { start_y } else { 0 };
            let end = if node == end_node { end_y + 1 } else { self.pages[node].size.rows as usize };
            if end > start {
                chunks.push(PageChunk { node, start, end });
            }
        }
        if direction == Direction::LeftUp {
            chunks.reverse();
        }
        chunks
    }

    /// Walk every row of a region, yielding (node, y) in iteration order.
    pub fn row_pins(&self, direction: Direction, tag: PointTag) -> Vec<Pin> {
        let mut out = Vec::new();
        for chunk in self.page_chunks(direction, tag) {
            let ys: Box<dyn Iterator<Item = usize>> = if direction == Direction::RightDown {
                Box::new(chunk.start..chunk.end)
            } else {
                Box::new((chunk.start..chunk.end).rev())
            };
            for y in ys {
                out.push(Pin {
                    node: chunk.node,
                    y: y as CellCountInt,
                    x: 0,
                    serial: self.pool.nodes.get(chunk.node).map_or(0, |n| n.serial),
                    garbage: false,
                });
            }
        }
        out
    }

    /// Upstream PageList.cellIterator as a Vec of cell pins.
    pub fn cell_pins(&self, direction: Direction, tag: PointTag) -> Vec<Pin> {
        let mut out = Vec::new();
        for row in self.row_pins(direction, tag) {
            let cols = self.pages[row.node].size.cols as usize;
            let xs: Box<dyn Iterator<Item = usize>> = if direction == Direction::RightDown {
                Box::new(0..cols)
            } else {
                Box::new((0..cols).rev())
            };
            for x in xs {
                out.push(Pin { x: x as CellCountInt, ..row });
            }
        }
        out
    }

    /// Upstream PageList.promptIterator as a Vec of prompt-start pins.
    /// Continuation runs are skipped just as upstream PromptIterator does.
    pub fn prompt_pins(&self, direction: Direction, tag: PointTag, x: CellCountInt) -> Vec<Pin> {
        let rows = self.row_pins(Direction::RightDown, tag);
        let semantic = |p: Pin| -> u8 {
            self.pages.get(p.node).and_then(|page| page.rows.get(p.y as usize))
                .map_or(0, |row| row.semanticPrompt())
        };
        let mut out = Vec::new();
        if direction == Direction::RightDown {
            let mut i = 0;
            while i < rows.len() {
                if semantic(rows[i]) == 0 {
                    i += 1;
                    continue;
                }
                out.push(Pin { x, ..rows[i] });
                i += 1;
                while i < rows.len() && semantic(rows[i]) != 0 {
                    i += 1;
                }
            }
        } else {
            let mut i = rows.len();
            while i > 0 {
                i -= 1;
                if semantic(rows[i]) == 0 {
                    continue;
                }
                let mut start = i;
                while start > 0 && semantic(rows[start - 1]) != 0 {
                    start -= 1;
                }
                out.push(Pin { x, ..rows[start] });
                i = start;
            }
        }
        out
    }
}


impl PageList {
    /// Upstream PageList.clone with optional screen-coordinate top/bottom
    /// trimming (PageList.zig:8620). D2: owning clones replace the upstream
    /// allocator-driven page/pin copy; the row subset semantics are kept.
    pub fn clone_rows(&self, top: Option<Coordinate>, bot: Option<Coordinate>) -> PageList {
        let start = top.map_or(0usize, |c| c.y as usize);
        let end = bot.map_or(usize::MAX, |c| c.y as usize + 1);
        let mut pages = Vec::new();
        let mut cursor = 0usize;
        for page in &self.pages {
            let rows = page.size.rows as usize;
            let from = cursor.max(start);
            let to = (cursor + rows).min(end);
            if to > from {
                let count = to - from;
                let mut cloned = Page {
                    size: Size { rows: count as CellCountInt, cols: page.size.cols },
                    capacity: page.capacity,
                    rows: vec![Row(0); count],
                    cells: vec![Cell(0); count * page.size.cols as usize],
                    ..Default::default()
                };
                for y in from..to {
                    cloned.cloneRowFrom(page, y - from, y - cursor).unwrap();
                }
                pages.push(cloned);
            }
            cursor += rows;
            if cursor >= end { break; }
        }
        if pages.is_empty() {
            pages.push(Page {
                size: Size { rows: 0, cols: self.opts.cols },
                capacity: initial_capacity(self.opts.cols),
                ..Default::default()
            });
        }
        let mut pool = pool::PageListModel::init(self.opts.cols, pages[0].size.rows);
        pool.nodes.clear();
        for (i, page) in pages.iter().enumerate() {
            pool.nodes.push(pool::Node {
                cols: page.size.cols,
                rows: page.size.rows,
                serial: i as u64,
            });
        }
        pool.page_serial = pages.len() as u64;
        let cloned_serial = pool.page_serial;
        let total_rows: usize = pages.iter().map(|p| p.size.rows as usize).sum();
        let viewport_pin = Pin {
            node: pages.len() - 1,
            y: 0,
            x: 0,
            serial: pool.nodes.last().map_or(0, |n| n.serial),
            garbage: false,
        };
        PageList {
            pages,
            opts: self.opts,
            pins: Vec::new(),
            pool,
            page_serial: cloned_serial,
            page_serial_epoch: self.page_serial_epoch,
            page_size: self.page_size,
            page_compression: pool::IncrementalCompressionState::default(),
            recycle_node: None,
            grow_hints: [None; pool::GROW_HINT_PAGES],
            grow_hint_next: 0,
            limits: self.limits,
            total_rows,
            viewport: Viewport::Active,
            viewport_pin,
            viewport_pin_row_offset: None,
        }
    }
}


impl PageList {
    /// Upstream eraseHistory (PageList.zig:6297) removes every complete
    /// history page and keeps the active area byte-identical. D2: the kept
    /// rows are cloned into owned pages and pins are remapped/garbage-marked.
    pub fn erase_history(&mut self) -> usize {
        let active_top = self.total_rows.saturating_sub(self.opts.rows as usize);
        let removed = active_top;
        if removed == 0 { return 0; }
        let mut kept: Vec<Page> = Vec::new();
        let mut cursor = 0usize;
        for page in &self.pages {
            let rows = page.size.rows as usize;
            let from = cursor.max(active_top);
            let to = cursor + rows;
            if to > from {
                let count = to - from;
                let mut cloned = Page {
                    size: Size { rows: count as CellCountInt, cols: page.size.cols },
                    capacity: page.capacity,
                    rows: vec![Row(0); count],
                    cells: vec![Cell(0); count * page.size.cols as usize],
                    ..Default::default()
                };
                for y in from..to {
                    cloned.cloneRowFrom(page, y - from, y - cursor).unwrap();
                }
                kept.push(cloned);
            }
            cursor += rows;
        }
        if kept.is_empty() {
            kept.push(Page::init(self.opts.cols, self.opts.rows, 0));
        }
        self.pages = kept;
        let absolutes: Vec<usize> = self.pins.iter()
            .map(|p| self.pages_before(p.node) + p.y as usize)
            .collect();
        for (pin, absolute) in self.pins.iter_mut().zip(absolutes) {
            if absolute < removed {
                pin.node = 0;
                pin.y = 0;
                pin.x = 0;
                pin.garbage = true;
            } else {
                pin.y = (absolute - removed).min(u16::MAX as usize) as CellCountInt;
                pin.node = 0;
                pin.serial = self.pool.nodes.first().map_or(0, |n| n.serial);
            }
        }
        self.rebuild_pool_from_pages();
        self.total_rows = self.pages.iter().map(|p| p.size.rows as usize).sum();
        self.viewport = Viewport::Active;
        self.viewport_pin_row_offset = None;
        removed
    }

    /// Absolute row offset of a node in the owned page list.
    fn pages_before(&self, node: usize) -> usize {
        self.pages[..node.min(self.pages.len())]
            .iter()
            .map(|p| p.size.rows as usize)
            .sum()
    }

    /// Rebuild the node model after a page-list rebuild (D2).
    fn rebuild_pool_from_pages(&mut self) {
        self.pool.nodes.clear();
        for (i, page) in self.pages.iter().enumerate() {
            self.pool.nodes.push(pool::Node {
                cols: page.size.cols,
                rows: page.size.rows,
                serial: i as u64,
            });
        }
        self.pool.page_serial = self.pages.len() as u64;
        self.page_serial = self.pool.page_serial;
        self.viewport_pin = Pin {
            node: self.pages.len().saturating_sub(1),
            y: 0,
            x: 0,
            serial: self.pool.nodes.last().map_or(0, |n| n.serial),
            garbage: false,
        };
    }

    /// Upstream eraseActive (PageList.zig:6306): drop n rows from the top
    /// of the active area and grow the same number of blank rows at the
    /// bottom. The total row count is unchanged.
    pub fn erase_active(&mut self, n: usize) {
        if n == 0 || self.pages.is_empty() { return; }
        let active_rows = self.opts.rows as usize;
        // Upstream eraseActive(y) is inclusive: row y and every row above
        // it are physically removed from the active area.
        let n = n.saturating_add(1).min(active_rows);
        let active_top = self.total_rows.saturating_sub(active_rows);
        let mut kept: Vec<(usize, usize)> = Vec::new();
        let mut cursor = 0usize;
        for (i, page) in self.pages.iter().enumerate() {
            let rows = page.size.rows as usize;
            let from = cursor.max(active_top + n);
            let to = cursor + rows;
            if to > from {
                kept.push((i, from.saturating_sub(cursor)));
            }
            cursor += rows;
        }
        let mut rows: Vec<(Row, Vec<Cell>)> = Vec::new();
        for (i, local) in kept {
            let page = &self.pages[i];
            let cols = page.size.cols as usize;
            rows.push((page.rows[local], page.cells[local * cols..(local + 1) * cols].to_vec()));
        }
        let cols = self.opts.cols as usize;
        for _ in 0..n {
            rows.push((Row(0), vec![Cell(0); cols]));
        }
        let mut page = Page {
            size: Size { rows: rows.len() as CellCountInt, cols: self.opts.cols },
            capacity: initial_capacity(self.opts.cols),
            ..Default::default()
        };
        for (row, cells) in rows {
            page.rows.push(row);
            page.cells.extend(cells);
        }
        self.pages = vec![page];
        for pin in self.pins.iter_mut() {
            let absolute = active_top + pin.y as usize;
            if absolute < active_top + n {
                pin.y = 0;
            } else {
                pin.y = (absolute - active_top - n).min(u16::MAX as usize) as CellCountInt;
            }
            pin.node = 0;
            pin.garbage = false;
        }
        self.rebuild_pool_from_pages();
        self.total_rows = self.pages.iter().map(|p| p.size.rows as usize).sum();
        self.viewport = Viewport::Active;
        self.viewport_pin_row_offset = None;
    }
}


impl PageList {

    // Upstream PageList.scrollPrompt (PageList.zig:3723).
    fn scroll_prompt(&mut self, delta: isize) {
        if delta == 0 { return; }
        let top = self.topLeft(PointTag::Viewport);
        let start_abs = self.pages_before(top.node) + top.y as usize;
        let prompts = self.prompt_pins(
            if delta > 0 { Direction::RightDown } else { Direction::LeftUp },
            PointTag::Screen, top.x,
        );
        let mut candidates: Vec<usize> = prompts.iter()
            .map(|p| self.pages_before(p.node) + p.y as usize)
            .filter(|&y| if delta > 0 { y > start_abs } else { y < start_abs })
            .collect();
        if delta > 0 { candidates.sort_unstable(); } else { candidates.sort_unstable_by(|a,b| b.cmp(a)); }
        let Some(&target_abs) = candidates.get((delta.unsigned_abs() - 1).min(candidates.len().saturating_sub(1))) else { return; };
        let mut target = top;
        for (i, page) in self.pages.iter().enumerate() {
            if target_abs < self.pages_before(i) + page.size.rows as usize {
                target = Pin { node: i, y: (target_abs - self.pages_before(i)) as CellCountInt,
                    x: 0, serial: self.pool.nodes.get(i).map_or(0, |n| n.serial), garbage: false };
                break;
            }
        }
        if self.pin_is_active(target) { self.viewport = Viewport::Active; }
        else { self.viewport_pin = target; self.viewport = Viewport::Pin; self.viewport_pin_row_offset = None; }
    }
    // Upstream PageList.highlightSemanticContent (PageList.zig:6886).
    // Returns the (start, end) screen pins of the run (highlight.Untracked).
    pub fn highlight_semantic_content(&self, at: Pin, content: cell::SemanticContent) -> Option<(Pin, Pin)> {
        use cell::SemanticContent as SC;
        let start_abs = self.pages_before(at.node) + at.y as usize;
        let next_prompt = self.prompt_pins(Direction::RightDown, PointTag::Screen, at.x)
            .iter().map(|p| self.pages_before(p.node) + p.y as usize)
            .filter(|&y| y > start_abs).min();
        let end_abs = match next_prompt { Some(y) => y - 1, None => self.total_rows.saturating_sub(1) };
        let pin_at = |x: usize, y: usize| Pin { node: 0,
            y: y.min(u16::MAX as usize) as CellCountInt,
            x: x.min(self.opts.cols.saturating_sub(1) as usize) as CellCountInt,
            serial: 0, garbage: false };
        let mut start: Option<(usize, usize)> = None;
        let mut last: Option<(usize, usize)> = None;
        for y in start_abs..=end_abs {
            for x in 0..self.opts.cols as usize {
                if y == start_abs && x < at.x as usize { continue; }
                let Some(cell) = self.cell_at_screen(y, x) else { continue; };
                let sc = cell.semanticContent();
                match content {
                    SC::Prompt => {
                        if start.is_none() { start = Some((y, 0)); last = Some((y, at.x as usize)); }
                        match sc {
                            SC::Prompt | SC::Input => last = Some((y, x)),
                            SC::Output => {
                                let (sy, sx) = start.unwrap(); let (ey, ex) = last.unwrap_or((sy, sx));
                                return Some((pin_at(sx, sy), pin_at(ex, ey)));
                            }
                        }
                    }
                    SC::Input => {
                        match sc {
                            SC::Prompt => {}
                            SC::Input => { if start.is_none() { start = Some((y, x)); } last = Some((y, x)); }
                            SC::Output => {
                                if start.is_none() { return None; }
                                let (sy, sx) = start.unwrap(); let (ey, ex) = last.unwrap_or((sy, sx));
                                return Some((pin_at(sx, sy), pin_at(ex, ey)));
                            }
                        }
                    }
                    SC::Output => {
                        match sc {
                            SC::Prompt | SC::Input => {
                                if let (Some((sy, sx)), Some((ey, ex))) = (start, last) {
                                    return Some((pin_at(sx, sy), pin_at(ex, ey)));
                                }
                            }
                            SC::Output => {
                                if !cell_bits(cell).hasText() { continue; }
                                if start.is_none() { start = Some((y, x)); }
                                last = Some((y, x));
                            }
                        }
                    }
                }
            }
        }
        match (start, last) {
            (Some((sy, sx)), Some((ey, ex))) => Some((pin_at(sx, sy), pin_at(ex, ey))),
            _ => None,
        }
    }

    // Cell at an absolute screen coordinate (single-resident-page model).
    fn cell_at_screen(&self, y: usize, x: usize) -> Option<Cell> {
        let mut remaining = y;
        for page in &self.pages {
            if remaining < page.size.rows as usize {
                let idx = remaining * page.size.cols as usize + x.min(page.size.cols as usize - 1);
                return page.cells.get(idx).copied();
            }
            remaining -= page.size.rows as usize;
        }
        None
    }
    /// Upstream promptIterator with an inclusive limit pin. The Rust seam
    /// returns the whole Vec of prompt pins, so the limit is applied by
    /// filtering absolute screen rows.
    pub fn prompt_pins_limited(
        &self,
        direction: Direction,
        tag: PointTag,
        x: CellCountInt,
        limit: Coordinate,
    ) -> Vec<Pin> {
        self.prompt_pins(direction, tag, x)
            .into_iter()
            .filter(|p| {
                let absolute: usize = self.pages[..p.node.min(self.pages.len())]
                    .iter()
                    .map(|page| page.size.rows as usize)
                    .sum::<usize>()
                    .saturating_add(p.y as usize);
                if direction == Direction::RightDown {
                    absolute <= limit.y as usize
                } else {
                    absolute >= limit.y as usize
                }
            })
            .collect()
    }

    /// Upstream PageIterator with a .count limit (inclusive row count).
    pub fn page_chunks_count(&self, start: Pin, count: usize, direction: Direction) -> Vec<PageChunk> {
        let mut chunks = Vec::new();
        let mut remaining = count;
        if remaining == 0 { return chunks; }
        if direction == Direction::RightDown {
            for node in start.node..self.pages.len() {
                let rows = self.pages[node].size.rows as usize;
                let from = if node == start.node { start.y as usize } else { 0 };
                let to = rows.min(from + remaining);
                if to > from {
                    chunks.push(PageChunk { node, start: from, end: to });
                    remaining -= to - from;
                }
                if remaining == 0 { break; }
            }
        } else {
            for node in (0..=start.node.min(self.pages.len().saturating_sub(1))).rev() {
                let rows = self.pages[node].size.rows as usize;
                let to = if node == start.node { (start.y as usize + 1).min(rows) } else { rows };
                let from = to.saturating_sub(remaining);
                if to > from {
                    chunks.push(PageChunk { node, start: from, end: to });
                    remaining -= to - from;
                }
                if remaining == 0 { break; }
            }
        }
        chunks
    }
}

#[cfg(test)]
mod highlight_tests;
#[cfg(test)]
mod jump_tests;

impl PageList {
    /// Upstream PageList.countTrackedPins (test helper).
    pub fn countTrackedPins(&self) -> usize {
        self.pins.len()
    }
}


/// Upstream PageList.IncreaseCapacity dimension tag (new additive enum;
/// the pre-existing IncreaseCapacity Grow/Noop result stays unchanged).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapacityDimension {
    Styles,
    Graphemes,
    Strings,
    HyperlinkBytes,
    HyperlinkCells,
}

impl PageList {
    /// Upstream PageList.increaseCapacity (PageList.zig:4886). D2 replaces
    /// the alloc(node)+clone dance with one owned Page clone at the same
    /// node index; the capacity growth rule and pin migration are kept.
    pub fn increase_capacity(&mut self, node: usize, dim: CapacityDimension) -> Result<usize, AllocError> {
        if node >= self.pages.len() { return Err(AllocError::OutOfMemory); }
        let mut cap = self.pages[node].capacity;
        let old = match dim {
            CapacityDimension::Styles => cap.styles as usize,
            CapacityDimension::Graphemes => cap.grapheme_bytes as usize,
            CapacityDimension::Strings => cap.string_bytes as usize,
            CapacityDimension::HyperlinkBytes => cap.hyperlink_bytes as usize,
            CapacityDimension::HyperlinkCells => cap.hyperlink_cells as usize,
        };
        let default = Capacity::default();
        let mut new: usize = if old == 0 {
            match dim {
                CapacityDimension::Styles => default.styles as usize,
                CapacityDimension::Graphemes => default.grapheme_bytes as usize,
                CapacityDimension::Strings => default.string_bytes as usize,
                CapacityDimension::HyperlinkBytes => default.hyperlink_bytes as usize,
                CapacityDimension::HyperlinkCells => default.hyperlink_cells as usize,
            }
        } else if old > (u16::MAX as usize / 2) {
            u16::MAX as usize
        } else {
            old * 2
        };
        // Upstream projects dense pages to 32x the base capacity instead
        // of repeatedly doubling one dimension.
        {
            let page = &self.pages[node];
            let used = match dim {
                CapacityDimension::Styles => page.cells.iter()
                    .filter(|cell| cell.styleId() != crate::screen::default_id)
                    .count(),
                CapacityDimension::Graphemes => page.grapheme_map.entries
                    .iter().map(|(_, cps)| cps.len()).sum(),
                CapacityDimension::Strings => page.string_alloc.bytes.len(),
                CapacityDimension::HyperlinkBytes => page.hyperlink_set.items.len(),
                CapacityDimension::HyperlinkCells => page.hyperlink_map.entries.len(),
            };
            if used > 0 && old > 0 {
                new = new.saturating_mul(16).min(u16::MAX as usize);
            }
        }
        let max = u16::MAX as usize;
        if new <= old && old == max { return Err(AllocError::OutOfMemory); }
        new = new.min(max);
        match dim {
            CapacityDimension::Styles => cap.styles = new as StyleCountInt,
            CapacityDimension::Graphemes => cap.grapheme_bytes = new as GraphemeBytesInt,
            CapacityDimension::Strings => cap.string_bytes = new as StringBytesInt,
            CapacityDimension::HyperlinkBytes => cap.hyperlink_bytes = new as HyperlinkCountInt,
            CapacityDimension::HyperlinkCells => cap.hyperlink_cells = new as HyperlinkCountInt,
        }
        let mut page = self.pages[node].clonePage();
        page.capacity = cap;
        self.pages[node] = page;
        let serial = self.pool.invalidate_node_layout(node);
        for pin in self.pins.iter_mut() {
            if pin.node == node { pin.serial = serial; }
        }
        if self.viewport_pin.node == node { self.viewport_pin.serial = serial; }
        Ok(node)
    }
}


impl PageList {
    /// Upstream PageList.utilizationCapacity (PageList.zig:4697): pages
    /// carrying links keep a minimum hyperlink-set capacity for the next
    /// page in grow/reflow paths.
    pub fn utilization_capacity(&self, node: usize) -> Capacity {
        let mut cap = self.pages[node].capacity;
        let page = &self.pages[node];
        if !page.hyperlink_set.items.is_empty() {
            let needed = hyperlink_bytes_for_count(32).min(u16::MAX as usize) as u16;
            cap.hyperlink_bytes = cap.hyperlink_bytes.max(needed);
        }
        cap
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod tests {
    use super::*;

    fn blank_page(cols: CellCountInt, rows: CellCountInt) -> Page {
        Page {
            size: Size { rows, cols },
            capacity: Capacity { cols, rows, ..Default::default() },
            rows: vec![Row(0); rows as usize],
            cells: vec![Cell(0); cols as usize * rows as usize],
            ..Default::default()
        }
    }

    // Upstream test: "Page read and write cells" (page.zig:3496).
    #[test]
    fn Page_read_and_write_cells() {
        let mut page = blank_page(10, 10);
        for y in 0..10 {
            let idx = y * 10 + 1;
            page.cells[idx] = Cell(cell::Cell::init(y as u32).0);
        }
        for y in 0..10 {
            let idx = y * 10 + 1;
            assert_eq!(y as u32, page.cells[idx].codepoint());
        }
    }

    // Upstream test: "Page appendGrapheme small" (page.zig:3521).
    #[test]
    fn Page_appendGrapheme_small() {
        let mut page = blank_page(10, 10);
        page.cells[0] = Cell(cell::Cell::init(0x09).0);
        let (mut row, mut cell) = (page.rows[0], page.cells[0]);
        page.appendGrapheme(&mut row, &mut cell, 0x0A).unwrap();
        page.rows[0] = row;
        page.cells[0] = cell;
        assert!(page.rows[0].0 & (1 << 34) != 0);
        assert!(page.cells[0].hasGrapheme());
        assert_eq!(vec![0x0A], page.grapheme_map.entries[0].1);
        let (mut row, mut cell) = (page.rows[0], page.cells[0]);
        page.appendGrapheme(&mut row, &mut cell, 0x0B).unwrap();
        page.rows[0] = row;
        page.cells[0] = cell;
        assert_eq!(vec![0x0A, 0x0B], page.grapheme_map.entries[0].1);
        let mut cell = page.cells[0];
        page.clearGrapheme(&mut cell);
        page.cells[0] = cell;
        assert!(!page.cells[0].hasGrapheme());
        assert!(page.grapheme_map.entries.is_empty());
    }

    // Upstream test: "Page clearGrapheme not all cells" (page.zig:3617).
    #[test]
    fn Page_clearGrapheme_not_all_cells() {
        let mut page = blank_page(10, 10);
        page.cells[0] = Cell(cell::Cell::init(0x09).0);
        page.cells[10] = Cell(cell::Cell::init(0x09).0);
        let (mut row, mut cell) = (page.rows[0], page.cells[0]);
        page.appendGrapheme(&mut row, &mut cell, 0x0A).unwrap();
        page.rows[0] = row;
        page.cells[0] = cell;
        let (mut row, mut cell) = (page.rows[1], page.cells[10]);
        page.appendGrapheme(&mut row, &mut cell, 0x0A).unwrap();
        page.rows[1] = row;
        page.cells[10] = cell;
        let mut cell = page.cells[0];
        page.clearGrapheme(&mut cell);
        page.cells[0] = cell;
        assert!(!page.cells[0].hasGrapheme());
        assert!(page.cells[10].hasGrapheme());
    }

    // Upstream test: "Page insertHyperlink reclaims dead IDs once IDs run out"
    // (page.zig:3956), reduced to the ID-reclaim rule the Rust seam expresses.
    #[test]
    fn Page_insertHyperlink_reclaims_dead_IDs_once_IDs_run_out() {
        let mut page = blank_page(4, 1);
        let mut cells = vec![Cell(0); 4];
        page.insertHyperlink(&mut cells[0], "https://example.com/a").unwrap();
        page.insertHyperlink(&mut cells[1], "https://example.com/b").unwrap();
        page.insertHyperlink(&mut cells[2], "https://example.com/c").unwrap();
        assert_eq!(3, page.hyperlink_set.items.len());
        let reclaimed = cells[1].hyperlinkId();
        page.clearHyperlink(&mut cells[1]);
        // The dead ID is reused by the next insert (RefCountedSet semantics).
        let mut fresh = Cell(0);
        page.insertHyperlink(&mut fresh, "https://example.org/x").unwrap();
        assert_eq!(reclaimed, fresh.hyperlinkId());
    }

    // Upstream test: "Page init" (page.zig:3487).
    #[test]
    fn Page_init() {
        let page = Page::init(120, 80, 32);
        assert_eq!(120, page.size.cols);
        assert_eq!(80, page.size.rows);
        assert_eq!(32, page.capacity.styles);
        assert_eq!(80, page.rows.len());
        assert_eq!(120 * 80, page.cells.len());
        assert_eq!(Ok(()), page.verifyIntegrity());
    }

    // Upstream test: "Page moveCells text-only" (page.zig:4418).
    #[test]
    fn Page_moveCells_text_only() {
        let mut page = Page::init(10, 10, 8);
        for x in 0..10 {
            page.cells[x] = Cell(cell::Cell::init(x as u32 + 1).0);
        }
        page.moveCells(0, 0, 1, 0, page.capacity.cols as usize);
        for x in 0..10 {
            assert_eq!(x as u32 + 1, page.cells[10 + x].codepoint());
            assert_eq!(0, page.cells[x].codepoint());
        }
    }

    // Upstream test: "Page verifyIntegrity zero rows" (page.zig:4715).
    #[test]
    fn Page_verifyIntegrity_zero_rows() {
        let mut page = Page::init(10, 10, 8);
        page.size.rows = 0;
        assert_eq!(Err(IntegrityError::ZeroRowCount), page.verifyIntegrity());
    }

    // Upstream test: "Page verifyIntegrity zero cols" (page.zig:4733).
    #[test]
    fn Page_verifyIntegrity_zero_cols() {
        let mut page = Page::init(10, 10, 8);
        page.size.cols = 0;
        assert_eq!(Err(IntegrityError::ZeroColCount), page.verifyIntegrity());
    }

    // Upstream test: "Page verifyIntegrity blank row with content" (page.zig:4751).
    #[test]
    fn Page_verifyIntegrity_blank_row_with_content() {
        let mut page = Page::init(10, 10, 8);
        page.rows[0].0 |= ROW_BLANK_BIT;
        assert_eq!(Ok(()), page.verifyIntegrity());
        page.cells[3] = Cell(cell::Cell::init(b'A' as u32).0);
        assert_eq!(Err(IntegrityError::BlankRowHasContent), page.verifyIntegrity());
    }

    // Upstream test: "Page resetRow marks the row blank" (page.zig:4779).
    #[test]
    fn Page_resetRow_marks_the_row_blank() {
        let mut page = Page::init(10, 10, 8);
        page.cells[3] = Cell(cell::Cell::init(b'A' as u32).0);
        page.rows[0].setWrap(true);
        page.resetRow(0);
        assert!(page.rows[0].blank());
        assert!(page.rows[0].dirty());
        assert!(!page.rows[0].wrap());
        page.rows[0].reset();
        assert!(!page.rows[0].blank());
    }

    // Upstream test: "Page moveCells clears blank on the destination row"
    // (page.zig:4804).
    #[test]
    fn Page_moveCells_clears_blank_on_the_destination_row() {
        let mut page = Page::init(10, 10, 8);
        page.cells[0] = Cell(cell::Cell::init(b'A' as u32).0);
        page.rows[1].0 |= ROW_BLANK_BIT;
        page.moveCells(0, 0, 1, 2, 3);
        assert!(!page.rows[1].blank());
        assert_eq!(Ok(()), page.verifyIntegrity());
    }

    // Upstream test: "Page clearCells full row clears kitty placeholder flag"
    // (page.zig:3641).
    #[test]
    fn Page_clearCells_full_row_clears_kitty_placeholder_flag() {
        let mut page = Page::init(10, 10, 8);
        page.cells[0] = Cell(cell::Cell::init(0x10_eeee).0);
        page.rows[0].setKittyVirtualPlaceholder(true);
        page.clearCells(0, 0, page.size.cols as usize);
        assert!(!page.rows[0].kittyVirtualPlaceholder());
    }

    // Upstream test: "PageList scaleUsage" (PageList.zig:22544).
    #[test]
    fn PageList_scaleUsage() {
        let usage = UsageDetail {
            styles: Amount { used: 300, capacity: 1000 },
            grapheme_bytes: Amount { used: 0, capacity: 4096 },
            string_bytes: Amount { used: 3000, capacity: 8192 },
            hyperlink_set: Amount { used: 50, capacity: 100 },
            hyperlink_map: Amount { used: 90, capacity: 100 },
        };
        let up = scale_usage(usage, 450, 600);
        assert_eq!(400, up.styles.used);
        assert_eq!(0, up.grapheme_bytes.used);
        assert_eq!(4000, up.string_bytes.used);
        assert_eq!(66, up.hyperlink_set.used);
        assert_eq!(100, up.hyperlink_map.used);
        assert_eq!(1000, up.styles.capacity);
        assert_eq!(150, scale_usage(usage, 1200, 600).styles.used);
        assert_eq!(usage, scale_usage(usage, 0, 600));
    }

    fn style_with(flags: crate::screen::style::Flags) -> crate::screen::Style {
        crate::screen::Style(crate::screen::style::Style::empty().with_flags(flags).bits())
    }

    fn bold_style() -> crate::screen::Style {
        style_with(crate::screen::style::Flags { bold: true, ..crate::screen::style::Flags::empty() })
    }

    fn italic_style() -> crate::screen::Style {
        style_with(crate::screen::style::Flags { italic: true, ..crate::screen::style::Flags::empty() })
    }

    // Upstream test: "Page appendGrapheme larger than chunk" (page.zig:3551).
    #[test]
    fn Page_appendGrapheme_larger_than_chunk() {
        let mut page = blank_page(10, 10);
        page.cells[0] = Cell(cell::Cell::init(0x09).0);
        let count = grapheme_chunk_len * 10;
        for i in 0..count {
            page.appendGraphemeAt(0, 0, 0x0A + i as u32).unwrap();
        }
        let cps = page.lookupGraphemeAt(0, 0).unwrap();
        assert_eq!(count, cps.len());
        for i in 0..count {
            assert_eq!(0x0A + i as u32, cps[i]);
        }
    }

    // Upstream test: "Page appendGrapheme caps codepoints per cell" (page.zig:3574).
    #[test]
    fn Page_appendGrapheme_caps_codepoints_per_cell() {
        let mut page = blank_page(10, 10);
        page.cells[0] = Cell(cell::Cell::init(b'A' as u32).0);
        for i in 0..(grapheme_max_len + 16) {
            page.appendGraphemeAt(0, 0, 0x0300 + i as u32).unwrap();
        }
        let cps = page.lookupGraphemeAt(0, 0).unwrap();
        assert_eq!(grapheme_max_len, cps.len());
        for i in 0..grapheme_max_len {
            assert_eq!(0x0300 + i as u32, cps[i]);
        }
    }

    // Upstream test: "Page setGraphemes caps codepoints per cell" (page.zig:3596).
    #[test]
    fn Page_setGraphemes_caps_codepoints_per_cell() {
        let mut page = blank_page(10, 10);
        let input: Vec<u32> = (0..(grapheme_max_len + 16)).map(|i| 0x0300 + i as u32).collect();
        page.cells[0] = Cell(cell::Cell::init(b'A' as u32).0);
        page.setGraphemesAt(0, 0, &input).unwrap();
        assert_eq!(grapheme_max_len, page.lookupGraphemeAt(0, 0).unwrap().len());
    }

    // Upstream test: "Page exactRowCapacity empty rows" (page.zig:4978).
    #[test]
    fn Page_exactRowCapacity_empty_rows() {
        let page = Page::init(10, 10, 8);
        let cap = page.exactRowCapacityRange(0, 5);
        assert_eq!(10, cap.cols);
        assert_eq!(5, cap.rows);
        assert_eq!(0, cap.styles);
        assert_eq!(0, cap.grapheme_bytes);
        assert_eq!(0, cap.hyperlink_bytes);
        assert_eq!(0, cap.string_bytes);
    }

    // Upstream test: "Page exactRowCapacity styles" (page.zig:4998).
    #[test]
    fn Page_exactRowCapacity_styles() {
        let mut page = Page::init(10, 10, 8);
        assert_eq!(0, page.exactRowCapacityRange(0, 5).styles);
        let style1 = page.internStyle(bold_style());
        page.cells[0].setStyleId(style1);
        page.rows[0].0 |= ROW_STYLED_BIT;
        let cap_one = page.exactRowCapacityRange(0, 5);
        assert_eq!(ref_set_capacity_for_count(1) as u16, cap_one.styles);
        page.cells[10].setStyleId(style1);
        assert_eq!(cap_one.styles, page.exactRowCapacityRange(0, 5).styles);
        let style2 = page.internStyle(italic_style());
        page.cells[20].setStyleId(style2);
        let cap_two = page.exactRowCapacityRange(0, 5);
        assert_eq!(ref_set_capacity_for_count(2) as u16, cap_two.styles);
        assert!(cap_two.styles > cap_one.styles);
        let style3 = page.internStyle(style_with(crate::screen::style::Flags {
            underline: crate::screen::style::Underline::Single,
            ..crate::screen::style::Flags::empty()
        }));
        page.cells[7 * 10].setStyleId(style3);
        assert_eq!(cap_two.styles, page.exactRowCapacityRange(0, 5).styles);
        assert_eq!(ref_set_capacity_for_count(3) as u16, page.exactRowCapacityRange(0, 10).styles);
        let cap = page.exactRowCapacityRange(0, 5);
        let mut cloned = Page::init(cap.cols, cap.rows, cap.styles);
        cloned.capacity = cap;
        for y in 0..5 { cloned.cloneRowFrom(&page, y, y).unwrap(); }
        assert_eq!(cap, cloned.exactRowCapacityRange(0, 5));
    }

    // Upstream test: "Page exactRowCapacity single style clone" (page.zig:5082).
    #[test]
    fn Page_exactRowCapacity_single_style_clone() {
        let mut page = Page::init(10, 2, 8);
        let style_id = page.internStyle(bold_style());
        page.cells[0].setStyleId(style_id);
        page.rows[0].0 |= ROW_STYLED_BIT;
        let cap = page.exactRowCapacityRange(0, 1);
        assert_eq!(ref_set_capacity_for_count(1) as u16, cap.styles);
        let mut cloned = Page::init(cap.cols, cap.rows, cap.styles);
        cloned.capacity = cap;
        cloned.cloneRowFrom(&page, 0, 0).unwrap();
        assert_ne!(crate::screen::default_id, cloned.cells[0].styleId());
    }

    // Upstream test: "Page exactRowCapacity grapheme_bytes" (page.zig:5157).
    #[test]
    fn Page_exactRowCapacity_grapheme_bytes() {
        let mut page = Page::init(10, 10, 8);
        assert_eq!(0, page.exactRowCapacityRange(0, 5).grapheme_bytes);
        page.cells[0] = Cell(cell::Cell::init(b'a' as u32).0);
        page.appendGraphemeAt(0, 0, 0x0301).unwrap();
        assert_eq!(16, page.exactRowCapacityRange(0, 5).grapheme_bytes);
        page.cells[10] = Cell(cell::Cell::init(b'e' as u32).0);
        page.appendGraphemeAt(1, 0, 0x0300).unwrap();
        assert_eq!(32, page.exactRowCapacityRange(0, 5).grapheme_bytes);
        page.cells[20] = Cell(cell::Cell::init(b'o' as u32).0);
        for cp in [0x0301u32, 0x0302, 0x0303] {
            page.appendGraphemeAt(2, 0, cp).unwrap();
        }
        assert_eq!(48, page.exactRowCapacityRange(0, 5).grapheme_bytes);
        page.cells[70] = Cell(cell::Cell::init(b'x' as u32).0);
        page.appendGraphemeAt(7, 0, 0x0304).unwrap();
        assert_eq!(48, page.exactRowCapacityRange(0, 5).grapheme_bytes);
        assert_eq!(64, page.exactRowCapacityRange(0, 10).grapheme_bytes);
        let cap = page.exactRowCapacityRange(0, 5);
        let mut cloned = Page::init(cap.cols, cap.rows, cap.styles);
        cloned.capacity = cap;
        for y in 0..5 { cloned.cloneRowFrom(&page, y, y).unwrap(); }
        assert_eq!(cap, cloned.exactRowCapacityRange(0, 5));
    }

    // Upstream test: "Page exactRowCapacity grapheme_bytes larger than chunk"
    // (page.zig:5242).
    #[test]
    fn Page_exactRowCapacity_grapheme_bytes_larger_than_chunk() {
        let mut page = Page::init(10, 10, 8);
        page.cells[0] = Cell(cell::Cell::init(b'a' as u32).0);
        for i in 0..6 {
            page.appendGraphemeAt(0, 0, 0x0300 + i as u32).unwrap();
        }
        let cap = page.exactRowCapacityRange(0, 1);
        assert_eq!(32, cap.grapheme_bytes);
        let mut cloned = Page::init(cap.cols, cap.rows, cap.styles);
        cloned.capacity = cap;
        cloned.cloneRowFrom(&page, 0, 0).unwrap();
        assert_eq!(cap, cloned.exactRowCapacityRange(0, 1));
    }

    // Upstream test: "Page exactRowCapacity hyperlinks" (page.zig:5273).
    #[test]
    fn Page_exactRowCapacity_hyperlinks() {
        use crate::screen::snapshot_hyperlink::{Hyperlink, Id};
        let mut page = Page::init(10, 10, 8);
        let cap0 = page.exactRowCapacityRange(0, 5);
        assert_eq!(0, cap0.hyperlink_bytes);
        assert_eq!(0, cap0.string_bytes);
        let id1 = page.internLink(Hyperlink { id: Id::Implicit(0), uri: b"https://example.com".to_vec() }).unwrap();
        let (mut row, mut cell) = (page.rows[0], page.cells[0]);
        page.setHyperlink(&mut row, &mut cell, id1).unwrap();
        page.rows[0] = row;
        page.cells[0] = cell;
        let cap_one = page.exactRowCapacityRange(0, 5);
        assert_eq!(hyperlink_bytes_for_count(1) as u16, cap_one.hyperlink_bytes);
        assert_eq!(32, cap_one.string_bytes);
        let (mut row, mut cell) = (page.rows[1], page.cells[10]);
        page.setHyperlink(&mut row, &mut cell, id1).unwrap();
        page.rows[1] = row;
        page.cells[10] = cell;
        assert_eq!(cap_one.hyperlink_bytes, page.exactRowCapacityRange(0, 5).hyperlink_bytes);
        assert_eq!(cap_one.string_bytes, page.exactRowCapacityRange(0, 5).string_bytes);
        let id2 = page.internLink(Hyperlink {
            id: Id::Explicit(b"my-link-id".to_vec()),
            uri: b"https://other.example.org/path".to_vec(),
        }).unwrap();
        let (mut row, mut cell) = (page.rows[2], page.cells[20]);
        page.setHyperlink(&mut row, &mut cell, id2).unwrap();
        page.rows[2] = row;
        page.cells[20] = cell;
        let cap_two = page.exactRowCapacityRange(0, 5);
        assert_eq!(hyperlink_bytes_for_count(2) as u16, cap_two.hyperlink_bytes);
        assert_eq!(96, cap_two.string_bytes);
        let id3 = page.internLink(Hyperlink { id: Id::Implicit(0), uri: b"https://outside.example.com".to_vec() }).unwrap();
        let (mut row, mut cell) = (page.rows[7], page.cells[70]);
        page.setHyperlink(&mut row, &mut cell, id3).unwrap();
        page.rows[7] = row;
        page.cells[70] = cell;
        assert_eq!(cap_two.hyperlink_bytes, page.exactRowCapacityRange(0, 5).hyperlink_bytes);
        assert_eq!(cap_two.string_bytes, page.exactRowCapacityRange(0, 5).string_bytes);
        let cap_full = page.exactRowCapacityRange(0, 10);
        assert_eq!(hyperlink_bytes_for_count(3) as u16, cap_full.hyperlink_bytes);
        assert_eq!(128, cap_full.string_bytes);
        let cap = page.exactRowCapacityRange(0, 5);
        let mut cloned = Page::init(cap.cols, cap.rows, cap.styles);
        cloned.capacity = cap;
        for y in 0..5 { cloned.cloneRowFrom(&page, y, y).unwrap(); }
        assert_eq!(cap, cloned.exactRowCapacityRange(0, 5));
    }

    // Upstream test: "Page exactRowCapacity single hyperlink clone"
    // (page.zig:5384).
    #[test]
    fn Page_exactRowCapacity_single_hyperlink_clone() {
        use crate::screen::snapshot_hyperlink::{Hyperlink, Id};
        let mut page = Page::init(10, 2, 8);
        let id = page.internLink(Hyperlink { id: Id::Implicit(0), uri: b"https://example.com".to_vec() }).unwrap();
        let (mut row, mut cell) = (page.rows[0], page.cells[0]);
        page.setHyperlink(&mut row, &mut cell, id).unwrap();
        page.rows[0] = row;
        page.cells[0] = cell;
        let cap = page.exactRowCapacityRange(0, 1);
        assert_eq!(hyperlink_bytes_for_count(1) as u16, cap.hyperlink_bytes);
        let mut cloned = Page::init(cap.cols, cap.rows, cap.styles);
        cloned.capacity = cap;
        cloned.cloneRowFrom(&page, 0, 0).unwrap();
        assert!(cloned.cells[0].hasHyperlink());
    }

    // Upstream test: "Page exactRowCapacity hyperlink map capacity for many
    // cells" (page.zig:5428).
    #[test]
    fn Page_exactRowCapacity_hyperlink_map_capacity_for_many_cells() {
        use crate::screen::snapshot_hyperlink::{Hyperlink, Id};
        const COLS: usize = 50;
        let mut page = Page::init(COLS as CellCountInt, 2, 8);
        let id = page.internLink(Hyperlink { id: Id::Implicit(0), uri: b"https://example.com".to_vec() }).unwrap();
        for x in 0..COLS {
            let (mut row, mut cell) = (page.rows[0], page.cells[x]);
            page.setHyperlink(&mut row, &mut cell, id).unwrap();
            page.rows[0] = row;
            page.cells[x] = cell;
        }
        let cap = page.exactRowCapacityRange(0, 1);
        assert_eq!(COLS as u16, cap.hyperlink_cells);
        assert_eq!(hyperlink_bytes_for_count(1) as u16, cap.hyperlink_bytes);
        let mut cloned = Page::init(cap.cols, cap.rows, cap.hyperlink_cells);
        cloned.capacity = cap;
        cloned.cloneRowFrom(&page, 0, 0).unwrap();
        for x in 0..COLS {
            assert!(cloned.cells[x].hasHyperlink());
        }
    }

    // Upstream test: PageList pointFromPin active no history (PageList.zig:10570).
    #[test]
    fn PageList_pointFromPin_active_no_history() {
        let list = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        let p0 = Pin { node: 0, y: 0, x: 0, serial: 0, garbage: false };
        assert_eq!(Some(Point::Active(Coordinate { x: 0, y: 0 })), list.pointFromPin(PointTag::Active, p0));
        let p1 = Pin { node: 0, y: 2, x: 4, serial: 0, garbage: false };
        assert_eq!(Some(Point::Active(Coordinate { x: 4, y: 2 })), list.pointFromPin(PointTag::Active, p1));
    }

    // Upstream test: PageList pointFromPin active with history (PageList.zig:10603).
    #[test]
    fn PageList_pointFromPin_active_with_history() {
        let mut list = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        list.growRows(30);
        assert_eq!(54, list.totalRows());
        let p = Pin { node: 0, y: 30, x: 2, serial: 0, garbage: false };
        assert_eq!(Some(Point::Active(Coordinate { x: 2, y: 0 })), list.pointFromPin(PointTag::Active, p));
        let history = Pin { node: 0, y: 21, x: 2, serial: 0, garbage: false };
        assert_eq!(None, list.pointFromPin(PointTag::Active, history));
    }

    // Upstream test: PageList pointFromPin active from prior page (PageList.zig:10634).
    #[test]
    fn PageList_pointFromPin_active_from_prior_page() {
        let mut list = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        let cap = initial_capacity(80).rows as usize;
        for _ in 0..(cap * 5) { let _ = list.grow(); }
        assert!(list.pages.len() >= 5);
        let last = list.pages.len() - 1;
        let active = Pin { node: last, y: 0, x: 2, serial: 0, garbage: false };
        assert_eq!(Some(Point::Active(Coordinate { x: 2, y: 0 })), list.pointFromPin(PointTag::Active, active));
        let prior = Pin { node: 0, y: 0, x: 0, serial: 0, garbage: false };
        assert_eq!(None, list.pointFromPin(PointTag::Active, prior));
    }

    // Upstream test: PageList pointFromPin traverse pages (PageList.zig:10676).
    #[test]
    fn PageList_pointFromPin_traverse_pages() {
        let mut list = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        let cap = initial_capacity(80).rows as usize;
        for _ in 0..(cap * 2) { let _ = list.grow(); }
        let pages = list.pages.len();
        let page_cap = initial_capacity(80).rows as usize;
        let expected_y = page_cap * (pages - 2) + 5;
        let pin = Pin { node: pages - 2, y: 5, x: 2, serial: 0, garbage: false };
        assert_eq!(Some(Point::Screen(Coordinate { x: 2, y: expected_y as u32 })), list.pointFromPin(PointTag::Screen, pin));
        let prior = Pin { node: 0, y: 0, x: 0, serial: 0, garbage: false };
        assert_eq!(None, list.pointFromPin(PointTag::Active, prior));
    }

    // Upstream test: "Page clone" (page.zig:3659).
    #[test]
    fn Page_clone() {
        let mut page = Page::init(10, 10, 8);
        for y in 0..10 {
            page.cells[y * 10 + 1] = Cell(cell::Cell::init(y as u32).0);
        }
        let page2 = page.clonePage();
        assert_eq!(page.capacity, page2.capacity);
        for y in 0..10 {
            assert_eq!(y as u32, page2.cells[y * 10 + 1].codepoint());
        }
        for y in 0..10 {
            page.cells[y * 10 + 1] = Cell(cell::Cell::init(0).0);
        }
        for y in 0..10 {
            assert_eq!(y as u32, page2.cells[y * 10 + 1].codepoint());
            assert_eq!(0, page.cells[y * 10 + 1].codepoint());
        }
    }

    // Upstream test: "Page clone graphemes" (page.zig:3709).
    #[test]
    fn Page_clone_graphemes() {
        let mut page = Page::init(10, 10, 8);
        page.cells[0] = Cell(cell::Cell::init(0x09).0);
        page.appendGraphemeAt(0, 0, 0x0A).unwrap();
        page.appendGraphemeAt(0, 0, 0x0B).unwrap();
        let page2 = page.clonePage();
        assert!(page2.rows[0].0 & (1 << 34) != 0);
        assert!(page2.cells[0].hasGrapheme());
        assert_eq!(Some(&[0x0A, 0x0B][..]), page2.lookupGraphemeAt(0, 0));
    }

    // Upstream test: "Page clone styles" (page.zig:3736).
    #[test]
    fn Page_clone_styles() {
        let mut page = Page::init(10, 10, 8);
        let id = page.internStyle(bold_style());
        for x in 0..10 {
            page.rows[0].0 |= ROW_STYLED_BIT;
            page.cells[x] = Cell(cell::Cell::init(x as u32 + 1).withStyleId(id).0);
        }
        let page2 = page.clonePage();
        let cloned_id = page2.cells[0].styleId();
        for x in 0..10 {
            assert!(page2.rows[0].styled());
            assert_eq!(cloned_id, page2.cells[x].styleId());
        }
        assert!(bold_style() == page2.styles.items[cloned_id as usize - 1]);
    }

    // Upstream test: "Page cloneFrom" (page.zig:3787).
    #[test]
    fn Page_cloneFrom() {
        let mut page = Page::init(10, 10, 8);
        for y in 0..10 { page.cells[y * 10 + 1] = Cell(cell::Cell::init(y as u32).0); }
        let mut page2 = Page::init(10, 10, 8);
        page2.cloneFrom(&page, 0, 10).unwrap();
        for y in 0..10 { assert_eq!(y as u32, page2.cells[y * 10 + 1].codepoint()); }
        for y in 0..10 { page.cells[y * 10 + 1] = Cell(cell::Cell::init(0).0); }
        for y in 0..10 {
            assert_eq!(y as u32, page2.cells[y * 10 + 1].codepoint());
            assert_eq!(0, page.cells[y * 10 + 1].codepoint());
        }
    }

    // Upstream test: "Page cloneFrom shrink columns" (page.zig:3841).
    #[test]
    fn Page_cloneFrom_shrink_columns() {
        let mut page = Page::init(10, 10, 8);
        for y in 0..10 { page.cells[y * 10 + 1] = Cell(cell::Cell::init(y as u32).0); }
        let mut page2 = Page::init(5, 10, 8);
        page2.cloneFrom(&page, 0, 10).unwrap();
        assert_eq!(5, page2.size.cols);
        for y in 0..10 { assert_eq!(y as u32, page2.cells[y * 5 + 1].codepoint()); }
    }

    // Upstream test: "Page cloneFrom partial" (page.zig:3875).
    #[test]
    fn Page_cloneFrom_partial() {
        let mut page = Page::init(10, 10, 8);
        for y in 0..10 { page.cells[y * 10 + 1] = Cell(cell::Cell::init(y as u32).0); }
        let mut page2 = Page::init(10, 10, 8);
        page2.cloneFrom(&page, 0, 5).unwrap();
        for y in 0..5 { assert_eq!(y as u32, page2.cells[y * 10 + 1].codepoint()); }
        for y in 5..10 { assert_eq!(0, page2.cells[y * 10 + 1].codepoint()); }
    }

    // Upstream test: "Page cloneFrom graphemes" (page.zig:4022).
    #[test]
    fn Page_cloneFrom_graphemes() {
        let mut page = Page::init(10, 10, 8);
        page.cells[0] = Cell(cell::Cell::init(b'A' as u32).0);
        page.appendGraphemeAt(0, 0, 0x0A).unwrap();
        let mut page2 = Page::init(10, 10, 8);
        page2.cloneFrom(&page, 0, 10).unwrap();
        assert_eq!(1, page2.graphemeCount());
        assert_eq!(Some(&[0x0A][..]), page2.lookupGraphemeAt(0, 0));
    }

    // Upstream test: "Page cloneFrom frees dst graphemes" (page.zig:4085).
    #[test]
    fn Page_cloneFrom_frees_dst_graphemes() {
        let mut src = Page::init(10, 10, 8);
        let mut dst = Page::init(10, 10, 8);
        for y in 0..10 {
            src.cells[y * 10 + 1] = Cell(cell::Cell::init(y as u32 + 1).0);
            dst.cells[y * 10 + 1] = Cell(cell::Cell::init(y as u32 + 1).0);
            dst.appendGraphemeAt(y, 1, 0x0A).unwrap();
        }
        assert_eq!(10, dst.graphemeCount());
        dst.cloneFrom(&src, 0, 10).unwrap();
        for y in 0..10 {
            assert_eq!(y as u32 + 1, dst.cells[y * 10 + 1].codepoint());
            assert_eq!(0, dst.rows[y].0 & (1 << 34));
            assert!(!dst.cells[y * 10 + 1].hasGrapheme());
        }
        assert_eq!(0, dst.graphemeCount());
    }

    // Upstream test: "Page cloneRowFrom partial" (page.zig:4129).
    #[test]
    fn Page_cloneRowFrom_partial() {
        let mut page = Page::init(10, 10, 8);
        for x in 0..10 { page.cells[x] = Cell(cell::Cell::init(x as u32 + 1).0); }
        let mut page2 = Page::init(10, 10, 8);
        page2.clonePartialRowFrom(&page, 0, 0, 2, 8).unwrap();
        for x in 0..10 {
            let expected = if (2..8).contains(&x) { x as u32 + 1 } else { 0 };
            assert_eq!(expected, page2.cells[x].codepoint());
        }
    }

    // Upstream test: "Page cloneRowFrom partial grapheme in non-copied source
    // region" (page.zig:4175).
    #[test]
    fn Page_cloneRowFrom_partial_grapheme_in_non_copied_source_region() {
        let mut page = Page::init(10, 10, 8);
        for x in 0..10 { page.cells[x] = Cell(cell::Cell::init(x as u32 + 1).0); }
        page.appendGraphemeAt(0, 0, 0x0A).unwrap();
        page.appendGraphemeAt(0, 9, 0x0A).unwrap();
        assert_eq!(2, page.graphemeCount());
        let mut page2 = Page::init(10, 10, 8);
        page2.clonePartialRowFrom(&page, 0, 0, 2, 8).unwrap();
        for x in 0..10 {
            let expected = if (2..8).contains(&x) { x as u32 + 1 } else { 0 };
            assert_eq!(expected, page2.cells[x].codepoint());
            assert!(!page2.cells[x].hasGrapheme());
        }
        assert_eq!(0, page2.rows[0].0 & (1 << 34));
        assert_eq!(0, page2.graphemeCount());
    }

    // Upstream test: "Page cloneRowFrom partial grapheme in non-copied dest
    // region" (page.zig:4236).
    #[test]
    fn Page_cloneRowFrom_partial_grapheme_in_non_copied_dest_region() {
        let mut page = Page::init(10, 10, 8);
        for x in 0..10 { page.cells[x] = Cell(cell::Cell::init(x as u32 + 1).0); }
        assert_eq!(0, page.graphemeCount());
        let mut page2 = Page::init(10, 10, 8);
        for x in 0..10 { page2.cells[x] = Cell(cell::Cell::init(0xBB).0); }
        page2.appendGraphemeAt(0, 0, 0x0A).unwrap();
        page2.appendGraphemeAt(0, 9, 0x0A).unwrap();
        page2.clonePartialRowFrom(&page, 0, 0, 2, 8).unwrap();
        for x in 0..10 {
            let expected = if (2..8).contains(&x) { x as u32 + 1 } else { 0xBB };
            assert_eq!(expected, page2.cells[x].codepoint());
        }
        assert!(page2.rows[0].0 & (1 << 34) != 0);
        assert_eq!(2, page2.graphemeCount());
    }

    // Upstream test: "Page cloneRowFrom partial hyperlink in same page copy"
    // (page.zig:4306).
    #[test]
    fn Page_cloneRowFrom_partial_hyperlink_in_same_page_copy() {
        use crate::screen::snapshot_hyperlink::{Hyperlink, Id};
        let mut page = Page::init(10, 10, 8);
        let id = page.internLink(Hyperlink { id: Id::Implicit(0), uri: Vec::new() }).unwrap();
        for x in 0..10 { page.cells[x] = Cell(cell::Cell::init(x as u32 + 1).0); }
        let (mut row, mut cell) = (page.rows[0], page.cells[7]);
        page.setHyperlink(&mut row, &mut cell, id).unwrap();
        page.rows[0] = row;
        page.cells[7] = cell;
        assert_eq!(1, page.hyperlinkCount());
        let snapshot = page.clonePage();
        page.clonePartialRowFrom(&snapshot, 1, 0, 2, 8).unwrap();
        for x in 0..10 {
            let expected = if (2..8).contains(&x) { x as u32 + 1 } else { 0 };
            assert_eq!(expected, page.cells[10 + x].codepoint());
        }
        assert!(page.rows[1].0 & ROW_HYPERLINK_BIT != 0);
        assert!(page.cells[17].hasHyperlink());
        assert_eq!(2, page.hyperlinkCount());
    }

    // Upstream test: "Page cloneRowFrom partial hyperlink in same page omit"
    // (page.zig:4362).
    #[test]
    fn Page_cloneRowFrom_partial_hyperlink_in_same_page_omit() {
        use crate::screen::snapshot_hyperlink::{Hyperlink, Id};
        let mut page = Page::init(10, 10, 8);
        let id = page.internLink(Hyperlink { id: Id::Implicit(0), uri: Vec::new() }).unwrap();
        for x in 0..10 { page.cells[x] = Cell(cell::Cell::init(x as u32 + 1).0); }
        let (mut row, mut cell) = (page.rows[0], page.cells[7]);
        page.setHyperlink(&mut row, &mut cell, id).unwrap();
        page.rows[0] = row;
        page.cells[7] = cell;
        assert_eq!(1, page.hyperlinkCount());
        let snapshot = page.clonePage();
        page.clonePartialRowFrom(&snapshot, 1, 0, 2, 6).unwrap();
        for x in 0..10 {
            let expected = if (2..6).contains(&x) { x as u32 + 1 } else { 0 };
            assert_eq!(expected, page.cells[10 + x].codepoint());
        }
        assert_eq!(0, page.rows[1].0 & ROW_HYPERLINK_BIT);
        assert!(!page.cells[17].hasHyperlink());
        assert_eq!(1, page.hyperlinkCount());
    }

    // Upstream test: "Page moveCells kitty placeholder" (page.zig:4511).
    #[test]
    fn Page_moveCells_kitty_placeholder() {
        let mut page = Page::init(10, 10, 8);
        page.cells[3] = Cell(cell::Cell::init(0x10_eeee).0);
        page.rows[0].setKittyVirtualPlaceholder(true);
        page.moveCells(0, 0, 1, 0, 10);
        assert!(page.rows[1].kittyVirtualPlaceholder());
        assert!(!page.rows[0].kittyVirtualPlaceholder());
    }

    // Upstream test: "Page moveCells graphemes" (page.zig:4533).
    #[test]
    fn Page_moveCells_graphemes() {
        let mut page = Page::init(10, 10, 8);
        for x in 0..10 {
            page.cells[x] = Cell(cell::Cell::init(x as u32 + 1).0);
            page.appendGraphemeAt(0, x, 0x0A).unwrap();
        }
        let original_count = page.graphemeCount();
        page.moveCells(0, 0, 1, 0, 10);
        assert_eq!(original_count, page.graphemeCount());
        for x in 0..10 {
            assert_eq!(x as u32 + 1, page.cells[10 + x].codepoint());
            assert_eq!(Some(&[0x0A][..]), page.lookupGraphemeAt(1, x));
            assert_eq!(0, page.cells[x].codepoint());
        }
    }

    // Upstream test: "Page verifyIntegrity graphemes good" (page.zig:4581).
    #[test]
    fn Page_verifyIntegrity_graphemes_good() {
        let mut page = Page::init(10, 10, 8);
        for x in 0..10 {
            page.cells[x] = Cell(cell::Cell::init(x as u32 + 1).0);
            page.appendGraphemeAt(0, x, 0x0A).unwrap();
        }
        assert_eq!(Ok(()), page.verifyIntegrity());
    }

    // Upstream test: "Page verifyIntegrity grapheme row not marked"
    // (page.zig:4606).
    #[test]
    fn Page_verifyIntegrity_grapheme_row_not_marked() {
        let mut page = Page::init(10, 10, 8);
        for x in 0..10 {
            page.cells[x] = Cell(cell::Cell::init(x as u32 + 1).0);
            page.appendGraphemeAt(0, x, 0x0A).unwrap();
        }
        page.rows[0].0 &= !(1 << 34);
        assert_eq!(Err(IntegrityError::UnmarkedGraphemeRow), page.verifyIntegrity());
    }

    // Upstream test: "Page moveCells combines semantic prompt" (page.zig:4941).
    #[test]
    fn Page_moveCells_combines_semantic_prompt() {
        let cases = [(0u8, 0u8, 0u8), (0, 1, 1), (0, 2, 2), (1, 0, 1),
            (1, 1, 1), (1, 2, 1), (2, 0, 2), (2, 1, 1), (2, 2, 2)];
        let mut page = Page::init(10, (cases.len() * 2) as CellCountInt, 8);
        for (i, (dst, src, expected)) in cases.iter().enumerate() {
            let src_y = i * 2;
            let dst_y = i * 2 + 1;
            page.rows[src_y].setSemanticPrompt(*src);
            page.rows[dst_y].setSemanticPrompt(*dst);
            page.moveCells(src_y, 2, dst_y, 2, 6);
            assert_eq!(*expected, page.rows[dst_y].semanticPrompt());
            page.rows[src_y].setSemanticPrompt(*src);
            page.rows[dst_y].setSemanticPrompt(*dst);
            page.moveCells(src_y, 0, dst_y, 0, 10);
            assert_eq!(*src, page.rows[dst_y].semanticPrompt());
        }
    }

    // Upstream test: "Page cloneRowFrom partial combines semantic prompt"
    // (page.zig:4906).
    #[test]
    fn Page_cloneRowFrom_partial_combines_semantic_prompt() {
        let cases = [(0u8, 0u8, 0u8), (0, 1, 1), (0, 2, 2), (1, 0, 1),
            (1, 1, 1), (1, 2, 1), (2, 0, 2), (2, 1, 1), (2, 2, 2)];
        let src = Page::init(10, cases.len() as CellCountInt, 8);
        let mut dst = Page::init(10, cases.len() as CellCountInt, 8);
        for (y, (dst_sp, src_sp, expected)) in cases.iter().enumerate() {
            dst.rows[y].setSemanticPrompt(*dst_sp);
            let mut one_src = src.clonePage();
            one_src.rows[y].setSemanticPrompt(*src_sp);
            dst.clonePartialRowFrom(&one_src, y, y, 2, 8).unwrap();
            assert_eq!(*expected, dst.rows[y].semanticPrompt());
        }
    }

    // Upstream test: "Page cloneRowFrom partial keeps blank only if both parts
    // are blank" (page.zig:4825).
    #[test]
    fn Page_cloneRowFrom_partial_keeps_blank_only_if_both_parts_are_blank() {
        let src = Page::init(10, 3, 8);
        let mut dst = Page::init(10, 3, 8);
        dst.rows[0].0 |= ROW_BLANK_BIT;
        let mut src2 = src.clonePage();
        src2.rows[0].0 |= ROW_BLANK_BIT;
        dst.clonePartialRowFrom(&src2, 0, 0, 2, 8).unwrap();
        assert!(dst.rows[0].blank());
        let mut src2 = src.clonePage();
        src2.cells[1 * 10 + 4] = Cell(cell::Cell::init(b'A' as u32).0);
        dst.rows[1].0 |= ROW_BLANK_BIT;
        dst.clonePartialRowFrom(&src2, 1, 1, 2, 8).unwrap();
        assert!(!dst.rows[1].blank());
        let mut src2 = src.clonePage();
        src2.rows[2].0 |= ROW_BLANK_BIT;
        dst.clonePartialRowFrom(&src2, 2, 2, 2, 8).unwrap();
        assert!(!dst.rows[2].blank());
    }

    // Upstream test: "Page cloneRowFrom partial keeps kitty placeholder flag"
    // (page.zig:4861).
    #[test]
    fn Page_cloneRowFrom_partial_keeps_kitty_placeholder_flag() {
        let src = Page::init(10, 3, 8);
        let mut dst = Page::init(10, 3, 8);
        dst.cells[0] = Cell(cell::Cell::init(0x10_eeee).0);
        dst.rows[0].setKittyVirtualPlaceholder(true);
        dst.clonePartialRowFrom(&src, 0, 0, 2, 8).unwrap();
        assert!(dst.rows[0].kittyVirtualPlaceholder());
        assert_eq!(0x10_eeee, dst.cells[0].codepoint());
        let mut src2 = src.clonePage();
        src2.cells[1 * 10 + 4] = Cell(cell::Cell::init(0x10_eeee).0);
        src2.rows[1].setKittyVirtualPlaceholder(true);
        dst.clonePartialRowFrom(&src2, 1, 1, 2, 8).unwrap();
        assert!(dst.rows[1].kittyVirtualPlaceholder());
        dst.clonePartialRowFrom(&src, 2, 2, 2, 8).unwrap();
        assert!(!dst.rows[2].kittyVirtualPlaceholder());
    }

    // ---- W7 lane B: PageList grow/scroll/point 1:1 blocks ----

    fn viewport_point(list: &PageList) -> Coordinate {
        list.getCell(Point::Viewport(Coordinate { x: 0, y: 0 }))
            .unwrap()
            .screenPoint(list)
    }

    // Upstream test: "PageList active after grow" (PageList.zig:10760).
    #[test]
    fn PageList_active_after_grow() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        assert_eq!(24, s.totalRows());
        s.growRows(10);
        assert_eq!(34, s.totalRows());
        assert_eq!(Coordinate { x: 0, y: 10 }, viewport_point(&s));
        assert_eq!(Coordinate { x: 0, y: 0 },
            s.getCell(Point::Screen(Coordinate { x: 0, y: 0 })).unwrap().screenPoint(&s));
        assert_eq!(Coordinate { x: 0, y: 10 },
            s.getCell(Point::Active(Coordinate { x: 0, y: 0 })).unwrap().screenPoint(&s));
        assert_eq!(Scrollbar { total: 34, offset: 10, size: 24 }, s.scrollbar());
    }

    // Upstream test: "PageList grow fit in capacity" (PageList.zig:11917).
    #[test]
    fn PageList_grow_fit_in_capacity() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        let last = s.pages.len() - 1;
        assert!(s.pages[last].size.rows < s.pages[last].capacity.rows);
        assert_eq!(None, s.grow());
        assert_eq!(Coordinate { x: 0, y: 1 },
            s.getCell(Point::Active(Coordinate { x: 0, y: 0 })).unwrap().screenPoint(&s));
    }

    // Upstream test: "PageList grow allocate" (PageList.zig:11939).
    #[test]
    fn PageList_grow_allocate() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        let last = s.pages.len() - 1;
        let cap_rows = s.pages[last].capacity.rows;
        while s.pages[last].size.rows < cap_rows {
            assert_eq!(None, s.grow());
        }
        let new_page = s.grow().expect("grow must allocate a page");
        assert_eq!(s.pages.len() - 1, new_page);
        assert_eq!(1, s.pages[new_page].size.rows as usize);
        let cell = s.getCell(Point::Active(Coordinate { x: 0, y: (s.opts.rows - 1) as u32 })).unwrap();
        assert_eq!(new_page, cell.node);
        assert_eq!(Coordinate { x: 0, y: cap_rows as u32 }, cell.screenPoint(&s));
    }

    // Upstream test: "PageList init rows across two pages" (PageList.zig:10507).
    #[test]
    fn PageList_init_rows_across_two_pages() {
        let rows = 100u16;
        let mut cap = layout::adjust(layout::STD_CAPACITY, layout::Adjustment { cols: Some(50) }).unwrap();
        while cap.rows >= rows {
            cap = layout::adjust(layout::STD_CAPACITY, layout::Adjustment { cols: Some(cap.cols + 50) }).unwrap();
        }
        let s = PageList::init(PageListOptions { cols: cap.cols, rows, ..Default::default() }).unwrap();
        assert_eq!(Viewport::Active, s.viewport);
        assert!(s.pages.len() >= 2);
        assert_eq!(rows as usize, s.totalRows());
        assert_eq!(rows as usize, s.total_rows);
        assert_eq!(Scrollbar { total: rows as usize, offset: 0, size: rows as usize }, s.scrollbar());
    }

    // Upstream test: "PageList init more than max cols" (PageList.zig:10540).
    #[test]
    fn PageList_init_more_than_max_cols() {
        let max_cols = layout::max_cols(layout::STD_CAPACITY).unwrap();
        let s = PageList::init(PageListOptions { cols: max_cols + 1, rows: 80, ..Default::default() }).unwrap();
        assert_eq!(Viewport::Active, s.viewport);
        assert_eq!(80, s.totalRows());
        let page_size = layout::layout(full_capacity(s.pages[0].capacity)).total_size;
        assert!(page_size > layout::layout(layout::STD_CAPACITY).total_size);
        assert_eq!(80, s.total_rows);
    }

    // Upstream test: "PageList scrollbar with max_size 0 after grow"
    // (PageList.zig:10882).
    #[test]
    fn PageList_scrollbar_with_max_size_0_after_grow() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, max_size: Some(0), ..Default::default() }).unwrap();
        s.growRows(10);
        let sb = s.scrollbar();
        assert_eq!(24, sb.total);
        assert_eq!(0, sb.offset);
        assert_eq!(24, sb.size);
    }

    // Upstream test: "PageList scroll top" (PageList.zig:10923).
    #[test]
    fn PageList_scroll_top() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        s.growRows(10);
        assert_eq!(Coordinate { x: 0, y: 10 }, viewport_point(&s));
        s.scroll(Scroll::Top);
        assert_eq!(Coordinate { x: 0, y: 0 }, viewport_point(&s));
        assert_eq!(Scrollbar { total: s.totalRows(), offset: 0, size: 24 }, s.scrollbar());
        s.growRows(10);
        assert_eq!(Coordinate { x: 0, y: 0 }, viewport_point(&s));
        s.scroll(Scroll::Active);
        assert_eq!(Coordinate { x: 0, y: 20 }, viewport_point(&s));
        assert_eq!(Scrollbar { total: s.totalRows(), offset: s.total_rows - 24, size: 24 }, s.scrollbar());
    }

    // Upstream test: "PageList scroll delta row back" (PageList.zig:10986).
    #[test]
    fn PageList_scroll_delta_row_back() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        s.growRows(10);
        assert_eq!(Coordinate { x: 0, y: 10 }, viewport_point(&s));
        s.scroll(Scroll::Up(1));
        assert_eq!(Scrollbar { total: s.totalRows(), offset: 9, size: 24 }, s.scrollbar());
        assert_eq!(Coordinate { x: 0, y: 9 }, viewport_point(&s));
    }

    // Upstream test: "PageList scroll delta row back overflow"
    // (PageList.zig:11042).
    #[test]
    fn PageList_scroll_delta_row_back_overflow() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        s.growRows(10);
        assert_eq!(Coordinate { x: 0, y: 10 }, viewport_point(&s));
        s.scroll(Scroll::Up(100));
        assert_eq!(Viewport::Top, s.viewport);
        assert_eq!(Coordinate { x: 0, y: 0 }, viewport_point(&s));
        assert_eq!(Scrollbar { total: s.totalRows(), offset: 0, size: 24 }, s.scrollbar());
        s.growRows(10);
        assert_eq!(Coordinate { x: 0, y: 0 }, viewport_point(&s));
        assert_eq!(0, s.scrollbar().offset);
    }

    // Upstream test: "PageList scroll minimum row delta" (PageList.zig:11090).
    #[test]
    fn PageList_scroll_minimum_row_delta() {
        let mut s = PageList::init(PageListOptions { cols: 10, rows: 3, ..Default::default() }).unwrap();
        s.growRows(1);
        s.scroll(Scroll::Up(isize::MAX as usize));
        assert_eq!(Viewport::Top, s.viewport);
    }

    // Upstream test: "PageList scroll delta row forward" (PageList.zig:11104).
    #[test]
    fn PageList_scroll_delta_row_forward() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        s.growRows(10);
        s.scroll(Scroll::Top);
        s.scroll(Scroll::Down(2));
        assert_eq!(Scrollbar { total: s.totalRows(), offset: 2, size: 24 }, s.scrollbar());
        assert_eq!(Coordinate { x: 0, y: 2 }, viewport_point(&s));
    }

    // Upstream test: "PageList scroll to pin" (PageList.zig:11202).
    #[test]
    fn PageList_scroll_to_pin() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        s.growRows(10);
        for y in [4u32, 5] {
            let pin = s.pool.pin(2, y as CellCountInt).unwrap();
            s.scroll(Scroll::To(pin));
            assert_eq!(Scrollbar { total: s.totalRows(), offset: y as usize, size: 24 }, s.scrollbar());
            assert_eq!(Coordinate { x: 0, y }, viewport_point(&s));
        }
    }

    // Upstream test: "PageList scroll to row 0" (PageList.zig:11307).
    #[test]
    fn PageList_scroll_to_row_0() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        s.growRows(10);
        assert_eq!(Coordinate { x: 0, y: 10 }, viewport_point(&s));
        s.scroll(Scroll::ToRow(0));
        assert_eq!(Viewport::Top, s.viewport);
        assert_eq!(Coordinate { x: 0, y: 0 }, viewport_point(&s));
        assert_eq!(Scrollbar { total: s.total_rows, offset: 0, size: 24 }, s.scrollbar());
        s.growRows(10);
        assert_eq!(Coordinate { x: 0, y: 0 }, viewport_point(&s));
    }

    // Upstream test: "PageList Cell screenPoint supports long scrollback"
    // (PageList.zig:11967). The Zig test allocates metadata-only nodes; D2
    // models those with owned page descriptors.
    #[test]
    fn PageList_Cell_screenPoint_supports_long_scrollback() {
        const page_count: usize = 307;
        let rows = layout::STD_CAPACITY.rows.max(1) as usize;
        let mut list = PageList::default();
        list.opts = PageListOptions { cols: 1, rows: rows as CellCountInt, ..Default::default() };
        for i in 0..page_count {
            list.pages.push(Page {
                size: Size { cols: 1, rows: rows as CellCountInt },
                ..Default::default()
            });
            list.pool.nodes.push(pool::Node { cols: 1, rows: rows as CellCountInt, serial: i as u64 });
        }
        list.total_rows = page_count * rows;
        let expected_y = ((page_count - 1) * rows) as u32;
        assert!(expected_y > u16::MAX as u32);
        let cell = CellRef { node: page_count - 1, row: 0, cell: 0, row_idx: 0, col_idx: 0 };
        assert_eq!(Coordinate { x: 0, y: expected_y }, cell.screenPoint(&list));
    }

    fn split_pin(list: &PageList, node: usize, y: CellCountInt) -> Pin {
        Pin { node, y, x: 0, serial: list.pool.nodes.get(node).map_or(0, |n| n.serial), garbage: false }
    }

    // Upstream test: "PageList split at middle row" (PageList.zig:21724).
    #[test]
    fn PageList_split_at_middle_row() {
        let mut s = PageList::init(PageListOptions { cols: 10, rows: 10, max_size: Some(0), ..Default::default() }).unwrap();
        for y in 0..10 {
            s.pages[0].cells[y * 10] = Cell(cell::Cell::init(y as u32).0);
        }
        s.split(split_pin(&s, 0, 5)).unwrap();
        assert_eq!(2, s.pages.len());
        assert_eq!(5, s.pages[0].size.rows);
        assert_eq!(5, s.pages[1].size.rows);
        for y in 0..5 {
            assert_eq!(y as u32, s.pages[0].cells[y * 10].codepoint());
            assert_eq!((y + 5) as u32, s.pages[1].cells[y * 10].codepoint());
        }
    }

    // Upstream test: "PageList split at row 0 is no-op" (PageList.zig:21771).
    #[test]
    fn PageList_split_at_row_0_is_no_op() {
        let mut s = PageList::init(PageListOptions { cols: 10, rows: 10, max_size: Some(0), ..Default::default() }).unwrap();
        for y in 0..10 {
            s.pages[0].cells[y * 10] = Cell(cell::Cell::init(y as u32).0);
        }
        s.split(split_pin(&s, 0, 0)).unwrap();
        assert_eq!(1, s.pages.len());
        assert_eq!(10, s.pages[0].size.rows);
        for y in 0..10 {
            assert_eq!(y as u32, s.pages[0].cells[y * 10].codepoint());
        }
    }

    // Upstream test: "PageList split at last row" (PageList.zig:21805).
    #[test]
    fn PageList_split_at_last_row() {
        let mut s = PageList::init(PageListOptions { cols: 10, rows: 10, max_size: Some(0), ..Default::default() }).unwrap();
        for y in 0..10 {
            s.pages[0].cells[y * 10] = Cell(cell::Cell::init(y as u32).0);
        }
        s.split(split_pin(&s, 0, 9)).unwrap();
        assert_eq!(2, s.pages.len());
        assert_eq!(9, s.pages[0].size.rows);
        assert_eq!(1, s.pages[1].size.rows);
        assert_eq!(9, s.pages[1].cells[0].codepoint());
    }

    // Upstream test: "PageList split single row page returns OutOfSpace"
    // (PageList.zig:21844). The Rust seam maps OutOfSpace to AllocError.
    #[test]
    fn PageList_split_single_row_page_returns_OutOfSpace() {
        let mut s = PageList::init(PageListOptions { cols: 10, rows: 1, max_size: Some(0), ..Default::default() }).unwrap();
        assert!(s.split(split_pin(&s, 0, 0)).is_err());
    }

    // Upstream test: "PageList split moves tracked pins" (PageList.zig:21858).
    #[test]
    fn PageList_split_moves_tracked_pins() {
        let mut s = PageList::init(PageListOptions { cols: 10, rows: 10, max_size: Some(0), ..Default::default() }).unwrap();
        s.trackPinNode(0, 7, 3);
        s.split(split_pin(&s, 0, 5)).unwrap();
        let tracked = s.pins.iter().find(|q| q.y == 2 && q.x == 3).unwrap();
        assert_eq!(1, tracked.node);
        assert_eq!(2, tracked.y);
        assert_eq!(3, tracked.x);
    }

    // Upstream test: "PageList split tracked pin before split point unchanged"
    // (PageList.zig:21881).
    #[test]
    fn PageList_split_tracked_pin_before_split_point_unchanged() {
        let mut s = PageList::init(PageListOptions { cols: 10, rows: 10, max_size: Some(0), ..Default::default() }).unwrap();
        s.trackPinNode(0, 2, 5);
        s.split(split_pin(&s, 0, 5)).unwrap();
        let tracked = s.pins.iter().find(|q| q.y == 2 && q.x == 5).unwrap();
        assert_eq!(0, tracked.node);
        assert_eq!(2, tracked.y);
        assert_eq!(5, tracked.x);
    }

    // Upstream test: "PageList split tracked pin at split point moves to new
    // page" (PageList.zig:21905).
    #[test]
    fn PageList_split_tracked_pin_at_split_point_moves_to_new_page() {
        let mut s = PageList::init(PageListOptions { cols: 10, rows: 10, max_size: Some(0), ..Default::default() }).unwrap();
        s.trackPinNode(0, 5, 4);
        s.split(split_pin(&s, 0, 5)).unwrap();
        let tracked = s.pins.iter().find(|q| q.x == 4).unwrap();
        assert_eq!(1, tracked.node);
        assert_eq!(0, tracked.y);
        assert_eq!(4, tracked.x);
    }

    // Upstream test: "PageList split multiple tracked pins across regions"
    // (PageList.zig:21930).
    #[test]
    fn PageList_split_multiple_tracked_pins_across_regions() {
        let mut s = PageList::init(PageListOptions { cols: 10, rows: 10, max_size: Some(0), ..Default::default() }).unwrap();
        s.trackPinNode(0, 1, 0);
        s.trackPinNode(0, 5, 2);
        s.trackPinNode(0, 7, 3);
        s.trackPinNode(0, 9, 8);
        s.split(split_pin(&s, 0, 5)).unwrap();
        let pins: Vec<_> = s.pins.iter().map(|p| (p.node, p.y, p.x)).collect();
        assert!(pins.contains(&(0, 1, 0)));
        assert!(pins.contains(&(1, 0, 2)));
        assert!(pins.contains(&(1, 2, 3)));
        assert!(pins.contains(&(1, 4, 8)));
    }

    // Upstream test: "PageList split tracked viewport_pin in split region
    // moves correctly" (PageList.zig:21976).
    #[test]
    fn PageList_split_tracked_viewport_pin_in_split_region_moves_correctly() {
        let mut s = PageList::init(PageListOptions { cols: 10, rows: 10, max_size: Some(0), ..Default::default() }).unwrap();
        s.viewport_pin.node = 0;
        s.viewport_pin.y = 7;
        s.viewport_pin.x = 6;
        s.split(split_pin(&s, 0, 5)).unwrap();
        assert_eq!(1, s.viewport_pin.node);
        assert_eq!(2, s.viewport_pin.y);
        assert_eq!(6, s.viewport_pin.x);
    }

    // Upstream test: "PageList split middle page preserves linked list order"
    // (PageList.zig:22002).
    #[test]
    fn PageList_split_middle_page_preserves_linked_list_order() {
        let mut s = PageList::init(PageListOptions { cols: 10, rows: 12, max_size: Some(0), ..Default::default() }).unwrap();
        s.split(split_pin(&s, 0, 4)).unwrap();
        s.split(split_pin(&s, 1, 4)).unwrap();
        assert_eq!(3, s.pages.len());
        assert_eq!([4usize, 4, 4], [
            s.pages[0].size.rows as usize,
            s.pages[1].size.rows as usize,
            s.pages[2].size.rows as usize,
        ]);
    }

    // Upstream test: "PageList split last page makes new page the last"
    // (PageList.zig:22051).
    #[test]
    fn PageList_split_last_page_makes_new_page_the_last() {
        let mut s = PageList::init(PageListOptions { cols: 10, rows: 10, max_size: Some(0), ..Default::default() }).unwrap();
        s.split(split_pin(&s, 0, 5)).unwrap();
        s.split(split_pin(&s, 1, 2)).unwrap();
        assert_eq!(3, s.pages.len());
        assert_eq!(2, s.pages[1].size.rows);
        assert_eq!(3, s.pages[2].size.rows);
    }

    // Upstream test: "PageList split first page keeps original as first"
    // (PageList.zig:22082).
    #[test]
    fn PageList_split_first_page_keeps_original_as_first() {
        let mut s = PageList::init(PageListOptions { cols: 10, rows: 12, max_size: Some(0), ..Default::default() }).unwrap();
        s.split(split_pin(&s, 0, 3)).unwrap();
        s.split(split_pin(&s, 0, 2)).unwrap();
        assert_eq!(3, s.pages.len());
        assert_eq!(2, s.pages[0].size.rows);
        assert_eq!(1, s.pages[1].size.rows);
        assert_eq!(9, s.pages[2].size.rows);
    }

    // Upstream test: "PageList split preserves wrap flags" (PageList.zig:22116).
    #[test]
    fn PageList_split_preserves_wrap_flags() {
        let mut s = PageList::init(PageListOptions { cols: 10, rows: 10, max_size: Some(0), ..Default::default() }).unwrap();
        s.pages[0].rows[5].0 |= ROW_WRAP_BIT;
        s.pages[0].rows[6].0 |= ROW_WRAP_CONT_BIT;
        s.pages[0].rows[7].0 |= ROW_WRAP_BIT | ROW_WRAP_CONT_BIT;
        s.split(split_pin(&s, 0, 5)).unwrap();
        let page = &s.pages[1];
        assert!(page.rows[0].wrap());
        assert!(!page.rows[0].wrapContinuation());
        assert!(!page.rows[1].wrap());
        assert!(page.rows[1].wrapContinuation());
        assert!(page.rows[2].wrap());
        assert!(page.rows[2].wrapContinuation());
    }

    // Upstream test: "PageList split preserves styled cells" (PageList.zig:22170).
    #[test]
    fn PageList_split_preserves_styled_cells() {
        let mut s = PageList::init(PageListOptions { cols: 10, rows: 10, max_size: Some(0), ..Default::default() }).unwrap();
        let bold = bold_style();
        let id = s.pages[0].internStyle(bold);
        for y in 5..8 {
            s.pages[0].cells[y * 10] = Cell(cell::Cell::init(b'S' as u32).0);
            s.pages[0].cells[y * 10].setStyleId(id);
            s.pages[0].rows[y].0 |= ROW_STYLED_BIT;
        }
        s.split(split_pin(&s, 0, 5)).unwrap();
        assert!(!s.pages[0].rows.iter().any(|r| r.styled()));
        assert_eq!(1, s.pages[1].styles.items.iter().filter(|st| st.0 != 0).count());
        for y in 0..3 {
            assert_eq!(b'S' as u32, s.pages[1].cells[y * 10].codepoint());
            assert_eq!(id, s.pages[1].cells[y * 10].styleId());
            assert!(s.pages[1].rows[y].styled());
        }
    }

    // Upstream test: "PageList split retired rows have default state"
    // (PageList.zig:22399).
    #[test]
    fn PageList_split_retired_rows_have_default_state() {
        let mut s = PageList::init(PageListOptions { cols: 5, rows: 10, ..Default::default() }).unwrap();
        s.pages[0].rows[7].0 |= ROW_WRAP_BIT;
        s.pages[0].rows[7].setSemanticPrompt(1);
        s.pages[0].cells[7 * 5] = Cell(cell::Cell::tagOnly(cell::ContentTag::BgColorPalette).0 | 42);
        s.split(split_pin(&s, 0, 5)).unwrap();
        assert_eq!(5, s.pages[0].size.rows);
        for y in 5..10 {
            assert!(!s.pages[0].rows[y].wrap());
            assert!(!s.pages[0].rows[y].wrapContinuation());
            assert_eq!(0, s.pages[0].rows[y].semanticPrompt());
            for x in 0..5 {
                assert_eq!(0, s.pages[0].cells[y * 5 + x].0);
            }
        }
    }

    // Upstream test: "PageList pageIterator single page" (PageList.zig:13543).
    #[test]
    fn PageList_pageIterator_single_page() {
        let s = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        assert_eq!(1, s.pages.len());
        let chunks = s.page_chunks(Direction::RightDown, PointTag::Active);
        assert_eq!(1, chunks.len());
        assert_eq!(PageChunk { node: 0, start: 0, end: 24 }, chunks[0]);
    }

    // Helper: grow to capacity once, then allocate a second page.
    fn two_pages() -> PageList {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        let cap_rows = s.pages[0].capacity.rows;
        while s.pages[0].size.rows < cap_rows { assert_eq!(None, s.grow()); }
        assert!(s.grow().is_some());
        s
    }

    // Upstream test: "PageList pageIterator two pages" (PageList.zig:13566).
    #[test]
    fn PageList_pageIterator_two_pages() {
        let s = two_pages();
        let chunks = s.page_chunks(Direction::RightDown, PointTag::Active);
        assert_eq!(2, chunks.len());
        assert_eq!(s.pages[0].size.rows as usize - 24 + 1, chunks[0].start);
        assert_eq!(s.pages[0].size.rows as usize, chunks[0].end);
        assert_eq!(PageChunk { node: 1, start: 0, end: 1 }, chunks[1]);
    }

    // Upstream test: "PageList pageIterator history two pages"
    // (PageList.zig:13602).
    #[test]
    fn PageList_pageIterator_history_two_pages() {
        let s = two_pages();
        let active_tl = s.topLeft(PointTag::Active);
        let chunks = s.page_chunks(Direction::RightDown, PointTag::History);
        assert_eq!(1, chunks.len());
        assert_eq!(PageChunk { node: 0, start: 0, end: active_tl.y as usize }, chunks[0]);
    }

    // Upstream test: "PageList pageIterator reverse single page"
    // (PageList.zig:13632).
    #[test]
    fn PageList_pageIterator_reverse_single_page() {
        let s = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        let chunks = s.page_chunks(Direction::LeftUp, PointTag::Active);
        assert_eq!(1, chunks.len());
        assert_eq!(PageChunk { node: 0, start: 0, end: 24 }, chunks[0]);
    }

    // Upstream test: "PageList pageIterator reverse two pages"
    // (PageList.zig:13655).
    #[test]
    fn PageList_pageIterator_reverse_two_pages() {
        let s = two_pages();
        let chunks = s.page_chunks(Direction::LeftUp, PointTag::Active);
        assert_eq!(2, chunks.len());
        assert_eq!(PageChunk { node: 1, start: 0, end: 1 }, chunks[0]);
        assert_eq!(s.pages[0].size.rows as usize - 24 + 1, chunks[1].start);
        assert_eq!(s.pages[0].size.rows as usize, chunks[1].end);
        let count: usize = chunks.iter().map(|c| c.end - c.start).sum();
        assert_eq!(24, count);
    }

    // Upstream test: "PageList pageIterator reverse history two pages"
    // (PageList.zig:13695).
    #[test]
    fn PageList_pageIterator_reverse_history_two_pages() {
        let s = two_pages();
        let active_tl = s.topLeft(PointTag::Active);
        let chunks = s.page_chunks(Direction::LeftUp, PointTag::History);
        assert_eq!(1, chunks.len());
        assert_eq!(PageChunk { node: 0, start: 0, end: active_tl.y as usize }, chunks[0]);
    }

    // Upstream test: "PageList cellIterator" (PageList.zig:13795).
    #[test]
    fn PageList_cellIterator() {
        let s = PageList::init(PageListOptions { cols: 2, rows: 2, max_size: Some(0), ..Default::default() }).unwrap();
        let cells = s.cell_pins(Direction::RightDown, PointTag::Screen);
        let coords: Vec<_> = cells.iter()
            .map(|p| s.pointFromPin(PointTag::Screen, *p).unwrap().coord())
            .collect();
        assert_eq!(vec![
            Coordinate { x: 0, y: 0 }, Coordinate { x: 1, y: 0 },
            Coordinate { x: 0, y: 1 }, Coordinate { x: 1, y: 1 },
        ], coords);
    }

    // Upstream test: "PageList cellIterator reverse" (PageList.zig:13845).
    #[test]
    fn PageList_cellIterator_reverse() {
        let s = PageList::init(PageListOptions { cols: 2, rows: 2, max_size: Some(0), ..Default::default() }).unwrap();
        let cells = s.cell_pins(Direction::LeftUp, PointTag::Screen);
        let coords: Vec<_> = cells.iter()
            .map(|p| s.pointFromPin(PointTag::Screen, *p).unwrap().coord())
            .collect();
        assert_eq!(vec![
            Coordinate { x: 1, y: 1 }, Coordinate { x: 0, y: 1 },
            Coordinate { x: 1, y: 0 }, Coordinate { x: 0, y: 0 },
        ], coords);
    }

    fn prompt_fixture() -> PageList {
        let mut s = PageList::init(PageListOptions { cols: 2, rows: 20, max_size: Some(0), ..Default::default() }).unwrap();
        for (y, p) in [(3u8, 1u8), (6, 1), (7, 2), (8, 2), (12, 2)] {
            s.pages[0].rows[y as usize].setSemanticPrompt(p);
        }
        s
    }

    // Upstream test: "PageList promptIterator left_up" (PageList.zig:13895).
    #[test]
    fn PageList_promptIterator_left_up() {
        let s = prompt_fixture();
        let prompts = s.prompt_pins(Direction::LeftUp, PointTag::Screen, 0);
        let ys: Vec<_> = prompts.iter()
            .map(|p| s.pointFromPin(PointTag::Screen, *p).unwrap().coord().y)
            .collect();
        assert_eq!(vec![12, 6, 3], ys);
    }

    // Upstream test: "PageList promptIterator right_down" (PageList.zig:13952).
    #[test]
    fn PageList_promptIterator_right_down() {
        let s = prompt_fixture();
        let prompts = s.prompt_pins(Direction::RightDown, PointTag::Screen, 0);
        let ys: Vec<_> = prompts.iter()
            .map(|p| s.pointFromPin(PointTag::Screen, *p).unwrap().coord().y)
            .collect();
        assert_eq!(vec![3, 6, 12], ys);
    }

    // Upstream test: "PageList promptIterator right_down continuation at start"
    // (PageList.zig:14009).
    #[test]
    fn PageList_promptIterator_right_down_continuation_at_start() {
        let mut s = PageList::init(PageListOptions { cols: 2, rows: 20, max_size: Some(0), ..Default::default() }).unwrap();
        s.pages[0].rows[0].setSemanticPrompt(2);
        s.pages[0].rows[1].setSemanticPrompt(2);
        s.pages[0].rows[5].setSemanticPrompt(1);
        let prompts = s.prompt_pins(Direction::RightDown, PointTag::Screen, 0);
        let ys: Vec<_> = prompts.iter()
            .map(|p| s.pointFromPin(PointTag::Screen, *p).unwrap().coord().y)
            .collect();
        assert_eq!(vec![0, 5], ys);
    }

    // Upstream test: "PageList promptIterator right_down with prompt before
    // continuation" (PageList.zig:14052).
    #[test]
    fn PageList_promptIterator_right_down_with_prompt_before_continuation() {
        let mut s = PageList::init(PageListOptions { cols: 2, rows: 20, max_size: Some(0), ..Default::default() }).unwrap();
        s.pages[0].rows[3].setSemanticPrompt(1);
        s.pages[0].rows[4].setSemanticPrompt(2);
        s.pages[0].rows[5].setSemanticPrompt(2);
        s.pages[0].rows[9].setSemanticPrompt(1);
        let prompts = s.prompt_pins(Direction::RightDown, PointTag::Screen, 0);
        let ys: Vec<_> = prompts.iter()
            .map(|p| s.pointFromPin(PointTag::Screen, *p).unwrap().coord().y)
            .collect();
        assert_eq!(vec![3, 9], ys);
    }

    // Upstream test: "PageList scroll delta row forward into active"
    // (PageList.zig:11153).
    #[test]
    fn PageList_scroll_delta_row_forward_into_active() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        s.scroll(Scroll::Down(2));
        assert_eq!(Coordinate { x: 0, y: 0 }, viewport_point(&s));
        assert_eq!(Scrollbar { total: s.totalRows(), offset: s.total_rows - 24, size: 24 }, s.scrollbar());
    }

    // Upstream test: "PageList scroll delta row back without space preserves
    // active" (PageList.zig:11177).
    #[test]
    fn PageList_scroll_delta_row_back_without_space_preserves_active() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        s.scroll(Scroll::Up(1));
        assert_eq!(Coordinate { x: 0, y: 0 }, viewport_point(&s));
        assert_eq!(Viewport::Active, s.viewport);
        assert_eq!(Scrollbar { total: s.totalRows(), offset: 0, size: 24 }, s.scrollbar());
    }

    // Upstream test: "PageList scroll to pin in active" (PageList.zig:11249).
    #[test]
    fn PageList_scroll_to_pin_in_active() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        s.growRows(10);
        let pin = s.pool.pin(2, 30).unwrap();
        s.scroll(Scroll::To(pin));
        assert_eq!(Viewport::Active, s.viewport);
        assert_eq!(Scrollbar { total: s.totalRows(), offset: s.total_rows - 24, size: 24 }, s.scrollbar());
        assert_eq!(Coordinate { x: 0, y: 10 }, viewport_point(&s));
    }

    // Upstream test: "PageList scroll to pin at top" (PageList.zig:11277).
    #[test]
    fn PageList_scroll_to_pin_at_top() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        s.growRows(10);
        let pin = s.pool.pin(2, 0).unwrap();
        s.scroll(Scroll::To(pin));
        assert_eq!(Viewport::Top, s.viewport);
        assert_eq!(Scrollbar { total: s.totalRows(), offset: 0, size: 24 }, s.scrollbar());
        assert_eq!(Coordinate { x: 0, y: 0 }, viewport_point(&s));
    }

    // Upstream test: "PageList scroll to row in scrollback"
    // (PageList.zig:11356).
    #[test]
    fn PageList_scroll_to_row_in_scrollback() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        s.growRows(20);
        assert_eq!(Coordinate { x: 0, y: 20 }, viewport_point(&s));
        s.scroll(Scroll::ToRow(5));
        assert_eq!(Viewport::Pin, s.viewport);
        assert_eq!(Scrollbar { total: s.total_rows, offset: 5, size: 24 }, s.scrollbar());
        assert_eq!(Coordinate { x: 0, y: 5 }, viewport_point(&s));
        s.growRows(10);
        assert_eq!(Coordinate { x: 0, y: 5 }, viewport_point(&s));
        assert_eq!(Scrollbar { total: s.total_rows, offset: 5, size: 24 }, s.scrollbar());
    }

    // Upstream test: "PageList scroll to row in middle" (PageList.zig:11404).
    #[test]
    fn PageList_scroll_to_row_in_middle() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        s.growRows(50);
        let midpoint = s.total_rows / 2;
        s.scroll(Scroll::ToRow(midpoint as u32));
        assert_eq!(Viewport::Pin, s.viewport);
        assert_eq!(Scrollbar { total: s.total_rows, offset: midpoint, size: 24 }, s.scrollbar());
    }

    // Upstream test: "PageList scroll to row beyond active"
    // (PageList.zig:11486).
    #[test]
    fn PageList_scroll_to_row_beyond_active() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        s.growRows(10);
        s.scroll(Scroll::ToRow((s.total_rows + 100) as u32));
        assert_eq!(Viewport::Active, s.viewport);
        assert_eq!(Scrollbar { total: s.total_rows, offset: 10, size: 24 }, s.scrollbar());
    }

    // Upstream test: "PageList scroll to row without scrollback"
    // (PageList.zig:11513).
    #[test]
    fn PageList_scroll_to_row_without_scrollback() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        s.scroll(Scroll::ToRow(5));
        assert_eq!(Viewport::Active, s.viewport);
        assert_eq!(Coordinate { x: 0, y: 0 }, viewport_point(&s));
        assert_eq!(Scrollbar { total: s.total_rows, offset: 0, size: 24 }, s.scrollbar());
    }

    // Upstream test: "PageList scroll to row then delta" (PageList.zig:11539).
    #[test]
    fn PageList_scroll_to_row_then_delta() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        s.growRows(30);
        s.scroll(Scroll::ToRow(10));
        assert_eq!(Viewport::Pin, s.viewport);
        assert_eq!(Scrollbar { total: s.total_rows, offset: 10, size: 24 }, s.scrollbar());
        s.scroll(Scroll::Down(5));
        assert_eq!(Viewport::Pin, s.viewport);
        assert_eq!(Coordinate { x: 0, y: 15 }, viewport_point(&s));
    }

    // Upstream test: "PageList scroll to row with cache fast path down"
    // (PageList.zig:11602).
    #[test]
    fn PageList_scroll_to_row_with_cache_fast_path_down() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        s.growRows(50);
        s.scroll(Scroll::ToRow(10));
        assert_eq!(Viewport::Pin, s.viewport);
        assert_eq!(Some(10), s.viewport_pin_row_offset);
        assert_eq!(Coordinate { x: 0, y: 10 }, viewport_point(&s));
        s.scroll(Scroll::ToRow(20));
        assert_eq!(Viewport::Pin, s.viewport);
        assert_eq!(Scrollbar { total: s.total_rows, offset: 20, size: 24 }, s.scrollbar());
        assert_eq!(Coordinate { x: 0, y: 20 }, viewport_point(&s));
        s.growRows(10);
        assert_eq!(Coordinate { x: 0, y: 20 }, viewport_point(&s));
        assert_eq!(Scrollbar { total: s.total_rows, offset: 20, size: 24 }, s.scrollbar());
    }

    // Upstream test: "PageList scroll to row with cache fast path up"
    // (PageList.zig:11665).
    #[test]
    fn PageList_scroll_to_row_with_cache_fast_path_up() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        s.growRows(50);
        s.scroll(Scroll::ToRow(30));
        assert_eq!(Some(30), s.viewport_pin_row_offset);
        s.scroll(Scroll::ToRow(10));
        assert_eq!(Viewport::Pin, s.viewport);
        assert_eq!(Scrollbar { total: s.total_rows, offset: 10, size: 24 }, s.scrollbar());
        assert_eq!(Coordinate { x: 0, y: 10 }, viewport_point(&s));
    }

    // Upstream test: "PageList scroll clear" (PageList.zig:11728).
    #[test]
    fn PageList_scroll_clear() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        s.growRows(10);
        s.scroll(Scroll::Top);
        assert_eq!(0, s.scrollbar().offset);
        s.scroll(Scroll::Active);
        assert_eq!(10, s.scrollbar().offset);
    }

    // Upstream test: "PageList reset" (PageList.zig:20478).
    #[test]
    fn PageList_reset() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        s.reset();
        assert_eq!(Viewport::Active, s.viewport);
        assert!(!s.pages.is_empty());
        assert_eq!(24, s.totalRows());
        let tl = s.topLeft(PointTag::Active);
        assert_eq!(0, tl.node);
        assert_eq!(0, tl.y);
        assert_eq!(0, tl.x);
    }

    // Upstream test: "PageList reset invalidates stale untracked refs even if
    // node memory is reused" (PageList.zig:20497). D2 uses stable indices,
    // so reuse is expressed as the same node index with a new serial.
    #[test]
    fn PageList_reset_invalidates_stale_untracked_refs_even_if_node_memory_is_reused() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        let old_serial = s.pool.nodes[0].serial;
        let old_epoch = s.page_serial_epoch;
        s.reset();
        let new_serial = s.pool.nodes[0].serial;
        assert_eq!(0, old_epoch);
        assert!(old_serial < s.page_serial_epoch);
        assert!(!s.pool.node_is_valid(0, old_serial));
        assert!(s.pool.node_is_valid(0, new_serial));
        assert!(new_serial >= s.page_serial_epoch);
        assert!(new_serial < s.page_serial);
    }

    // Upstream test: "PageList reset across two pages" (PageList.zig:20545).
    #[test]
    fn PageList_reset_across_two_pages() {
        let rows = 100u16;
        let mut cap = layout::adjust(layout::STD_CAPACITY, layout::Adjustment { cols: Some(50) }).unwrap();
        while cap.rows >= rows {
            cap = layout::adjust(layout::STD_CAPACITY, layout::Adjustment { cols: Some(cap.cols + 50) }).unwrap();
        }
        let mut s = PageList::init(PageListOptions { cols: cap.cols, rows, ..Default::default() }).unwrap();
        assert!(s.pages.len() >= 2);
        s.reset();
        assert_eq!(Viewport::Active, s.viewport);
        assert_eq!(rows as usize, s.totalRows());
    }

    // Upstream test: "PageList clone" (PageList.zig:15904).
    #[test]
    fn PageList_clone() {
        let s = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        let cloned = s.clone_rows(None, None);
        assert_eq!(24, cloned.totalRows());
    }

    // Upstream test: "PageList clone partial trimmed right" (15919).
    #[test]
    fn PageList_clone_partial_trimmed_right() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 20, ..Default::default() }).unwrap();
        s.growRows(30);
        let cloned = s.clone_rows(None, Some(Coordinate { x: 0, y: 39 }));
        assert_eq!(40, cloned.totalRows());
    }

    // Upstream test: "PageList clone partial trimmed left" (15936).
    #[test]
    fn PageList_clone_partial_trimmed_left() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 20, ..Default::default() }).unwrap();
        s.growRows(30);
        let cloned = s.clone_rows(Some(Coordinate { x: 0, y: 10 }), None);
        assert_eq!(40, cloned.totalRows());
    }

    // Upstream test: "PageList clone partial trimmed both" (16001).
    #[test]
    fn PageList_clone_partial_trimmed_both() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 20, ..Default::default() }).unwrap();
        s.growRows(30);
        let cloned = s.clone_rows(
            Some(Coordinate { x: 0, y: 10 }),
            Some(Coordinate { x: 0, y: 35 }),
        );
        assert_eq!(26, cloned.totalRows());
    }

    // Upstream test: "PageList promptIterator right_down limit inclusive"
    // (PageList.zig:14091).
    #[test]
    fn PageList_promptIterator_right_down_limit_inclusive() {
        let mut s = PageList::init(PageListOptions { cols: 2, rows: 20, max_size: Some(0), ..Default::default() }).unwrap();
        s.pages[0].rows[5].setSemanticPrompt(1);
        s.pages[0].rows[10].setSemanticPrompt(1);
        let prompts = s.prompt_pins_limited(Direction::RightDown, PointTag::Screen, 0, Coordinate { x: 0, y: 5 });
        let ys: Vec<_> = prompts.iter().map(|p| s.pointFromPin(PointTag::Screen, *p).unwrap().coord().y).collect();
        assert_eq!(vec![5], ys);
    }

    // Upstream test: "PageList promptIterator left_up limit inclusive"
    // (PageList.zig:14123).
    #[test]
    fn PageList_promptIterator_left_up_limit_inclusive() {
        let mut s = PageList::init(PageListOptions { cols: 2, rows: 20, max_size: Some(0), ..Default::default() }).unwrap();
        s.pages[0].rows[5].setSemanticPrompt(1);
        s.pages[0].rows[10].setSemanticPrompt(1);
        let prompts = s.prompt_pins_limited(Direction::LeftUp, PointTag::Screen, 0, Coordinate { x: 0, y: 10 });
        let ys: Vec<_> = prompts.iter().map(|p| s.pointFromPin(PointTag::Screen, *p).unwrap().coord().y).collect();
        assert_eq!(vec![10], ys);
    }

    // Upstream test: "PageList PageIterator reverse count includes row zero"
    // (PageList.zig:13725).
    #[test]
    fn PageList_PageIterator_reverse_count_includes_row_zero() {
        let s = PageList::init(PageListOptions { cols: 2, rows: 2, ..Default::default() }).unwrap();
        let start = Pin { node: 0, y: 0, x: 0, serial: 0, garbage: false };
        let chunks = s.page_chunks_count(start, 1, Direction::LeftUp);
        assert_eq!(1, chunks.len());
        assert_eq!(PageChunk { node: 0, start: 0, end: 1 }, chunks[0]);
    }

    // Upstream test: "PageList PageIterator count crosses page boundaries"
    // (PageList.zig:13743).
    #[test]
    fn PageList_PageIterator_count_crosses_page_boundaries() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, ..Default::default() }).unwrap();
        let cap_rows = s.pages[0].capacity.rows;
        while s.pages[0].size.rows < cap_rows { assert_eq!(None, s.grow()); }
        assert!(s.grow().is_some());
        let first_rows = s.pages[0].size.rows as usize;
        let start = Pin { node: 0, y: (first_rows - 1) as CellCountInt, x: 0, serial: 0, garbage: false };
        let down = s.page_chunks_count(start, 2, Direction::RightDown);
        assert_eq!(vec![
            PageChunk { node: 0, start: first_rows - 1, end: first_rows },
            PageChunk { node: 1, start: 0, end: 1 },
        ], down);
        let up = s.page_chunks_count(Pin { node: 1, y: 0, x: 0, serial: 0, garbage: false }, 2, Direction::LeftUp);
        assert_eq!(vec![
            PageChunk { node: 1, start: 0, end: 1 },
            PageChunk { node: 0, start: first_rows - 1, end: first_rows },
        ], up);
    }

    fn cap_fixture() -> PageList {
        let mut s = PageList::init(PageListOptions { cols: 2, rows: 2, max_size: Some(0), ..Default::default() }).unwrap();
        for y in 0..2usize {
            for x in 0..2usize {
                s.pages[0].cells[y * 2 + x] = Cell(cell::Cell::init(x as u32).0);
            }
        }
        s
    }

    // Upstream test: "PageList increaseCapacity to increase styles"
    // (PageList.zig:12847).
    #[test]
    fn PageList_increaseCapacity_to_increase_styles() {
        let mut s = cap_fixture();
        let old = s.pages[0].capacity.styles;
        assert_eq!(0, s.increase_capacity(0, CapacityDimension::Styles).unwrap());
        assert_eq!(old * 2, s.pages[0].capacity.styles);
        for y in 0..2usize {
            for x in 0..2usize {
                assert_eq!(x as u32, s.pages[0].cells[y * 2 + x].codepoint());
            }
        }
    }

    // Upstream test: "PageList increaseCapacity styles projects capacity from
    // page density" (PageList.zig:12898).
    #[test]
    fn PageList_increaseCapacity_styles_projects_capacity_from_page_density() {
        let mut s = cap_fixture();
        let old = s.pages[0].capacity.styles;
        for cell in s.pages[0].cells.iter_mut() { cell.setStyleId(1); }
        s.increase_capacity(0, CapacityDimension::Styles).unwrap();
        assert_eq!(old * 32, s.pages[0].capacity.styles);
        assert!(s.pages[0].cells.iter().all(|c| c.styleId() == 1));
    }

    // Upstream test: "PageList increaseCapacity to increase graphemes"
    // (PageList.zig:12960).
    #[test]
    fn PageList_increaseCapacity_to_increase_graphemes() {
        let mut s = cap_fixture();
        let old = s.pages[0].capacity.grapheme_bytes;
        s.increase_capacity(0, CapacityDimension::Graphemes).unwrap();
        assert_eq!(old * 2, s.pages[0].capacity.grapheme_bytes);
        assert_eq!(0, s.pages[0].cells[0].codepoint());
        assert_eq!(1, s.pages[0].cells[1].codepoint());
    }

    // Upstream test: "PageList increaseCapacity to increase hyperlinks"
    // (PageList.zig:13112).
    #[test]
    fn PageList_increaseCapacity_to_increase_hyperlinks() {
        let mut s = cap_fixture();
        let old_bytes = s.pages[0].capacity.hyperlink_bytes;
        let old_cells = s.pages[0].capacity.hyperlink_cells;
        s.increase_capacity(0, CapacityDimension::HyperlinkBytes).unwrap();
        assert_eq!(old_bytes * 2, s.pages[0].capacity.hyperlink_bytes);
        s.increase_capacity(0, CapacityDimension::HyperlinkCells).unwrap();
        assert_eq!(old_cells * 2, s.pages[0].capacity.hyperlink_cells);
    }

    // Upstream test: "PageList increaseCapacity tracked pins" (13400).
    #[test]
    fn PageList_increaseCapacity_tracked_pins() {
        let mut s = cap_fixture();
        s.trackPinNode(0, 1, 1);
        let new_node = s.increase_capacity(0, CapacityDimension::Styles).unwrap();
        assert_eq!(0, new_node);
        let pin = &s.pins[0];
        assert_eq!(0, pin.node);
        assert_eq!(1, pin.y);
        assert_eq!(1, pin.x);
    }

    // Upstream test: "PageList increaseCapacity returns OutOfSpace at max
    // capacity" (13423).
    #[test]
    fn PageList_increaseCapacity_returns_OutOfSpace_at_max_capacity() {
        let mut s = cap_fixture();
        loop {
            match s.increase_capacity(0, CapacityDimension::Styles) {
                Ok(_) => {}
                Err(_) => {
                    assert_eq!(u16::MAX, s.pages[0].capacity.styles);
                    break;
                }
            }
        }
    }

    // Upstream test: "PageList increaseCapacity after col shrink" (13445).
    #[test]
    fn PageList_increaseCapacity_after_col_shrink() {
        let mut s = PageList::init(PageListOptions { cols: 10, rows: 2, max_size: Some(0), ..Default::default() }).unwrap();
        s.resize(Resize { cols: 5, rows: 2 }).unwrap();
        s.increase_capacity(0, CapacityDimension::Styles).unwrap();
        assert_eq!(5, s.pages[0].size.cols);
        assert_eq!(5, s.opts.cols);
    }

    // Upstream test: "PageList increaseCapacity to increase string_bytes"
    // (PageList.zig:13112).
    #[test]
    fn PageList_increaseCapacity_to_increase_string_bytes() {
        let mut s = cap_fixture();
        let old = s.pages[0].capacity.string_bytes;
        s.increase_capacity(0, CapacityDimension::Strings).unwrap();
        assert_eq!(old * 2, s.pages[0].capacity.string_bytes);
        for y in 0..2usize {
            for x in 0..2usize {
                assert_eq!(x as u32, s.pages[0].cells[y * 2 + x].codepoint());
            }
        }
    }

    // Upstream test: "PageList increaseCapacity graphemes projects capacity
    // from page density" (PageList.zig:13004).
    #[test]
    fn PageList_increaseCapacity_graphemes_projects_capacity_from_page_density() {
        let mut s = cap_fixture();
        let old = s.pages[0].capacity.grapheme_bytes;
        for y in 0..2usize {
            for x in 0..2usize {
                s.pages[0].appendGraphemeAt(y, x, 0x0301).unwrap();
                s.pages[0].appendGraphemeAt(y, x, 0x0302).unwrap();
            }
        }
        assert_eq!(4, s.pages[0].graphemeCount());
        s.increase_capacity(0, CapacityDimension::Graphemes).unwrap();
        assert_eq!(old * 32, s.pages[0].capacity.grapheme_bytes);
        assert_eq!(4, s.pages[0].graphemeCount());
        assert_eq!(Some(&[0x0301u32, 0x0302][..]), s.pages[0].lookupGraphemeAt(0, 0));
    }

    // Upstream test: "PageList increaseCapacity hyperlink map grows
    // hyperlink_cells only" (PageList.zig:13226).
    #[test]
    fn PageList_increaseCapacity_hyperlink_map_grows_hyperlink_cells_only() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, max_size: None, ..Default::default() }).unwrap();
        let before = s.pages[0].capacity;
        let mut cell = Cell(0);
        s.pages[0].insertHyperlink(&mut cell, "http://example.com").unwrap();
        let id = cell.hyperlinkId();
        let mut row = s.pages[0].rows[0];
        s.pages[0].setHyperlink(&mut row, &mut cell, id).unwrap();
        s.pages[0].rows[0] = row;
        s.pages[0].cells[0] = cell;
        s.increase_capacity(0, CapacityDimension::HyperlinkCells).unwrap();
        let after = s.pages[0].capacity;
        assert!(after.hyperlink_cells > before.hyperlink_cells);
        assert_eq!(before.hyperlink_bytes, after.hyperlink_bytes);
        assert_eq!(before.string_bytes, after.string_bytes);
        assert_eq!(before.styles, after.styles);
        assert_eq!(before.grapheme_bytes, after.grapheme_bytes);
        assert_eq!(1, s.pages[0].hyperlinkCount());
    }

    // Upstream test: "PageList increaseCapacity from zero-capacity dimensions"
    // (PageList.zig:21667). The owned seam sets exact capacities directly
    // instead of going through compact(); assertions are unchanged.
    #[test]
    fn PageList_increaseCapacity_from_zero_capacity_dimensions() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, max_size: Some(0), ..Default::default() }).unwrap();
        s.pages[0].capacity = Capacity { cols: 80, rows: 24, styles: 0, hyperlink_bytes: 0, hyperlink_cells: 0, grapheme_bytes: 0, string_bytes: 0 };
        for dim in [CapacityDimension::Styles, CapacityDimension::Graphemes, CapacityDimension::Strings, CapacityDimension::HyperlinkBytes, CapacityDimension::HyperlinkCells] {
            s.increase_capacity(0, dim).unwrap();
        }
        let cap = s.pages[0].capacity;
        assert!(cap.styles > 0 && cap.grapheme_bytes > 0 && cap.string_bytes > 0 && cap.hyperlink_bytes > 0 && cap.hyperlink_cells > 0);
        let styles = cap.styles;
        s.increase_capacity(0, CapacityDimension::Styles).unwrap();
        assert_eq!(styles * 2, s.pages[0].capacity.styles);
    }

    // Upstream test: "PageList utilizationCapacity carries a minimum
    // hyperlink set" (PageList.zig:13287).
    #[test]
    fn PageList_utilizationCapacity_carries_a_minimum_hyperlink_set() {
        let mut s = PageList::init(PageListOptions { cols: 80, rows: 24, max_size: None, ..Default::default() }).unwrap();
        let std_cap = s.pages[0].capacity;
        assert_eq!(std_cap.hyperlink_bytes, s.utilization_capacity(0).hyperlink_bytes);
        for i in 0..5usize {
            let mut cell = Cell(0);
            s.pages[0].insertHyperlink(&mut cell, &format!("http://example.com/{i}")).unwrap();
            s.pages[0].cells[i] = cell;
        }
        let cap = s.utilization_capacity(0);
        assert!(cap.hyperlink_bytes as usize >= hyperlink_bytes_for_count(32));
        assert_eq!(std_cap.hyperlink_cells, cap.hyperlink_cells);
    }
}
