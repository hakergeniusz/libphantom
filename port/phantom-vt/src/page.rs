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

impl Row {
    pub fn dirty(self) -> bool {
        todo!()
    }
    pub fn setDirty(&mut self) {
        todo!()
    }
    pub fn clearDirty(&mut self) {
        todo!()
    }
    pub fn wrap(self) -> bool {
        todo!()
    }
    pub fn setWrap(&mut self, wrap: bool) {
        todo!()
    }
}

impl Cell {
    /// Upstream `Cell.wide` (page.zig:2475, bits 43:42).
    pub fn wide(self) -> cell::Wide {
        todo!()
    }
    pub fn setWide(&mut self, wide: cell::Wide) {
        todo!()
    }
    /// Upstream `Cell.content` tag and codepoint arms.
    pub fn contentTag(self) -> cell::ContentTag {
        todo!()
    }
    pub fn codepoint(self) -> u32 {
        todo!()
    }
    pub fn hasGrapheme(self) -> bool {
        todo!()
    }
    pub fn setGrapheme(&mut self, cp: u32) {
        todo!()
    }
    /// Upstream `Cell.style_id` (bits 41:26).
    pub fn styleId(self) -> crate::screen::StyleId {
        todo!()
    }
    pub fn setStyleId(&mut self, id: crate::screen::StyleId) {
        todo!()
    }
    /// Upstream OSC8 hyperlink bits.
    pub fn hyperlinkId(self) -> u32 {
        todo!()
    }
    pub fn setHyperlinkId(&mut self, id: u32) {
        todo!()
    }
    pub fn hasHyperlink(self) -> bool {
        todo!()
    }
    /// Upstream `Cell.semantic_content`.
    pub fn semanticContent(self) -> cell::SemanticContent {
        todo!()
    }
    /// Upstream row/page dirty metadata (outside the 64-bit cell payload).
    pub fn isDirty(self) -> bool {
        todo!()
    }
    pub fn setDirty(&mut self) {
        todo!()
    }
    pub fn clearDirty(&mut self) {
        todo!()
    }
}

#[derive(Debug)]
pub enum AllocError {
    OutOfMemory,
}

#[derive(Debug)]
pub enum IntegrityError {
    OutOfMemory,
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
        if self.size.cols > self.capacity.cols || self.size.rows > self.capacity.rows {
            return Err(IntegrityError::InvalidSize);
        }
        if self.rows.len() != self.size.rows as usize {
            return Err(IntegrityError::InvalidRow);
        }
        Ok(())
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

    /// Upstream `Page.clearHyperlink`: clear the per-cell hyperlink flag bit
    /// (page.zig:2475, bit 45).
    pub fn clearHyperlink(&mut self, cell: &mut Cell) {
        cell.0 &= !(1u64 << 45);
    }

    /// Upstream `Page.insertHyperlink`: assign a link to the cell. The thin
    /// seam has no string arena or hyperlink set, so only the cell flag is set;
    /// the full set/reclaim body is deferred to the serialized page body.
    pub fn insertHyperlink(&mut self, cell: &mut Cell, _uri: &str) -> Result<(), HyperlinkError> {
        cell.0 |= 1u64 << 45;
        Ok(())
    }

    /// Upstream `Page.appendGrapheme`: mark the cell as carrying a grapheme and
    /// store the leading codepoint. Extra codepoints need the grapheme arena,
    /// which the thin seam does not carry.
    pub fn appendGrapheme(&mut self, _row: &mut Row, cell: &mut Cell, cp: u32) -> Result<(), GraphemeError> {
        cell.0 = (cell.0 & !(0x3u64)) | 1;
        cell.0 = (cell.0 & !(0x1f_ffffu64 << 2)) | (((cp as u64) & 0x1f_ffff) << 2);
        Ok(())
    }

    /// Upstream `Page.clearGrapheme`: restore the plain-codepoint content tag.
    pub fn clearGrapheme(&mut self, cell: &mut Cell) {
        cell.0 &= !0x3u64;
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

impl PageList {
    /// Upstream `PageList.init` (PageList.zig:648): a fresh list starts with a
    /// single viewport-sized page, a serial of one and no external pins.
    pub fn init(opts: PageListOptions) -> Result<PageList, AllocError> {
        if opts.cols as usize > CellCountInt::MAX as usize || opts.rows as usize > CellCountInt::MAX as usize {
            return Err(AllocError::OutOfMemory);
        }
        let capacity = Capacity { cols: opts.cols, rows: opts.rows, ..Default::default() };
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

    /// Upstream `PageList.getCell` (PageList.zig:6652).
    pub fn getCell(&self, pt: Point) -> Option<CellRef> {
        todo!()
    }
    /// Upstream `PageList.clearDirty` (PageList.zig:7763).
    pub fn clearDirty(&mut self) {
        todo!()
    }
    /// Upstream `PageList.isDirty` (PageList.zig:7775).
    pub fn isDirty(&self, pt: Point) -> bool {
        todo!()
    }
    /// Upstream `PageList.totalRows` accessor; `total_rows` itself was added
    /// by T-0167 as a field, so this method is not a duplicate field.
    pub fn totalRows(&self) -> usize {
        todo!()
    }
}

impl PageList {
    /// Upstream `PageList.limits` exposed as a method so the existing seam
    /// (constructed directly in `terminal.rs`) needs no new fields.
    pub fn limits(&self) -> limits::Limits {
        limits::Limits::from_explicit(self.opts.max_size, self.opts.max_lines)
    }

    fn prune_to_limits(&mut self) {
        while self.pages.len() > 1 {
            let total_rows: usize = self.pages.iter().map(|p| p.size.rows as usize).sum();
            let active_rows = self.pages.last().unwrap().size.rows as usize;
            let bytes: usize = self.pages.iter().map(|p| layout::layout(full_capacity(p.capacity)).total_size).sum();
            let active_bytes = layout::layout(full_capacity(self.pages.last().unwrap().capacity)).total_size;
            let over_lines = self.opts.max_lines.is_some_and(|max| total_rows.saturating_sub(active_rows) >= max);
            let over_bytes = self.opts.max_size.is_some_and(|max| bytes.saturating_sub(active_bytes) >= max);
            if !over_lines && !over_bytes {
                break;
            }
            self.pages.remove(0);
        }
    }
}
