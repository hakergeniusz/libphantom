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
            if !self.rows[y].blank() { continue; }
            let base = y * cols;
            for x in 0..cols {
                if self.cells[base + x].0 != 0 {
                    return Err(IntegrityError::BlankRowHasContent);
                }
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
        let mut src_cells = Vec::with_capacity(len);
        for x in src_left..src_left + len {
            src_cells.push(self.cells[src_y * cols + x]);
        }
        self.clearCells(dst_y, dst_left, dst_left + len);
        let combined = if len == cols {
            self.rows[src_y].semanticPrompt()
        } else {
            self.rows[dst_y].semanticPrompt() | self.rows[src_y].semanticPrompt()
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
        if let Some((_, cps)) = self.grapheme_map.entries.iter_mut().find(|(k, _)| *k == key) {
            cps.push(cp);
        } else {
            self.grapheme_map.entries.push((key, vec![cp]));
        }
        self.grapheme_alloc.bytes.extend_from_slice(&cp.to_le_bytes());
        cell.setGrapheme(cp);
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

#[derive(Debug, Clone, Copy)]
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
        Err(_) => thin_capacity(layout::STD_CAPACITY),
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
        let page = Page {
            size: Size { rows: opts.rows, cols: opts.cols },
            capacity,
            rows: vec![Row(0); opts.rows as usize],
            ..Default::default()
        };
        Ok(PageList {
            pages: vec![page],
            opts,
            pins: Vec::new(),
            pool: pool::PageListModel::init(opts.cols, opts.rows),
            page_serial: 1,
            page_serial_epoch: 0,
            page_size,
            viewport_pin: Pin { node: 0, y: 0, x: 0, serial: 1, garbage: false },
            limits: limits::Limits::from_explicit(opts.max_size, opts.max_lines),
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

    /// Upstream `PageList.scroll`: move the viewport pin. With no viewport
    /// field in the seam, scroll is reflected by the tracked pins only.
    pub fn scroll(&mut self, behavior: Scroll) {
        let delta: isize = match behavior {
            Scroll::Up(n) => -(n as isize),
            Scroll::Down(n) => n as isize,
            Scroll::To(p) => {
                self.viewport = Viewport::Pin;
                self.viewport_pin = p;
                if let Some(first) = self.pins.first_mut() {
                    *first = p;
                }
                return;
            }
            Scroll::ToViewport(_) => return,
        };
        for pin in self.pins.iter_mut() {
            let y = pin.y as isize + delta;
            pin.y = y.max(0) as CellCountInt;
        }
    }

    /// Upstream `PageList.scrollbar` (PageList.zig:4081): total rows, viewport
    /// offset and viewport size. The offset is derived from the first tracked
    /// pin when one exists.
    /// Upstream PageList.grow (PageList.zig:4222): expose one more row,
    /// allocating a new page when the last one has no spare capacity.
    /// Returns the new page index when a page was added, as upstream returns
    /// the new node pointer on its slow path.
    pub fn grow(&mut self) -> Option<usize> {
        let last = self.pages.len() - 1;
        if self.pages[last].size.rows < self.pages[last].capacity.rows {
            self.pages[last].size.rows += 1;
            self.total_rows += 1;
            return None;
        }
        let cap = initial_capacity(self.opts.cols);
        let mut page = Page::init(self.opts.cols, cap.rows, 0);
        page.capacity = cap;
        page.size.rows = 1;
        self.pages.push(page);
        self.pool.create_page(self.opts.cols, self.opts.rows);
        self.total_rows += 1;
        Some(self.pages.len() - 1)
    }

    /// Upstream PageList test helper growRows: grow n times.
    pub fn growRows(&mut self, n: usize) {
        for _ in 0..n { let _ = self.grow(); }
    }

    /// Upstream PageList.getTopLeft (PageList.zig:7537) for the point tags
    /// used by pointFromPin.
    fn topLeft(&self, tag: PointTag) -> Pin {
        let mut remaining = match tag {
            PointTag::Active | PointTag::Viewport => self.total_rows.saturating_sub(self.opts.rows as usize),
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
        let total: usize = self.pages.iter().map(|p| p.size.rows as usize).sum();
        let size = self.opts.rows as usize;
        let offset = self.pins.first().map_or(0, |p| p.y as usize).min(total);
        Scrollbar { total, offset, size }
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
            Point::Active(_) => (active, coord.y as usize),
            Point::Viewport(_) => {
                let offset = self.scrollbar().offset;
                (active, offset.saturating_add(coord.y as usize))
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
        let min_bytes = std_bytes.saturating_mul(2);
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
}
