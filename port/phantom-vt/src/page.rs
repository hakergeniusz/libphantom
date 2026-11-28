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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub rows: CellCountInt,
    pub cols: CellCountInt,
}

#[derive(Debug, Clone, Copy)]
pub struct Capacity {
    pub rows: CellCountInt,
    pub cols: CellCountInt,
}

#[derive(Debug, Clone, Copy)]
pub struct Adjustment {
    pub rows: Option<CellCountInt>,
    pub cols: Option<CellCountInt>,
}

/// The thin `Capacity` seam carries only `rows`/`cols`; upstream also carries
/// five metadata capacities. Until an orchestrator card widens the seam, the
/// bodies below use upstream's `std_capacity` metadata, which is the common
/// case for viewport-sized pages. The exact arithmetic lives in `layout`,
/// where it is translated 1:1 and covered by the ported upstream tests.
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
    Capacity { rows: cap.rows, cols: cap.cols }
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

#[derive(Debug, Clone, Copy)]
pub struct Row(pub u64);

#[derive(Debug, Clone, Copy)]
pub struct Cell(pub u64);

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

pub struct Page {
    pub size: Size,
    pub capacity: Capacity,
    pub rows: Vec<Row>,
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
        Capacity { rows, cols }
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pin {
    pub node_index: usize,
    pub row: u16,
}

#[derive(Debug, Clone, Copy)]
pub struct Scrollbar {
    pub total: usize,
    pub offset: usize,
    pub size: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct Viewport {
    pub top: usize,
    pub bottom: usize,
}

#[derive(Debug)]
pub enum Scroll {
    Up(usize),
    Down(usize),
    To(Pin),
    ToViewport(Viewport),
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

pub struct PageList {
    pub pages: Vec<Page>,
    pub opts: PageListOptions,
    pub pins: Vec<Pin>,
}

#[derive(Debug, Clone, Copy)]
pub struct PageListOptions {
    pub cols: CellCountInt,
    pub rows: CellCountInt,
    pub max_size: Option<usize>,
    pub max_lines: Option<usize>,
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
        let page = Page {
            size: Size { rows: opts.rows, cols: opts.cols },
            capacity: Capacity { rows: opts.rows, cols: opts.cols },
            rows: vec![Row(0); opts.rows as usize],
        };
        Ok(PageList { pages: vec![page], opts, pins: Vec::new() })
    }

    /// Rust owns every allocation; there is no Zig-style arena to release.
    pub fn deinit(self) {}

    /// Upstream `PageList.reset` (PageList.zig:997): start a new validity epoch
    /// and rebuild one viewport page, dropping all tracked pins.
    pub fn reset(&mut self) {
        self.pages.clear();
        self.pins.clear();
        self.pages.push(Page {
            size: Size { rows: self.opts.rows, cols: self.opts.cols },
            capacity: Capacity { rows: self.opts.rows, cols: self.opts.cols },
            rows: vec![Row(0); self.opts.rows as usize],
        });
    }

    /// Upstream `PageList.resize`: adopt the new viewport geometry. Existing
    /// pages keep their own size until reflow; the thin seam has no reflow
    /// state, so the active page is resized in place.
    pub fn resize(&mut self, opts: Resize) -> Result<(), AllocError> {
        self.opts.cols = opts.cols;
        self.opts.rows = opts.rows;
        if let Some(page) = self.pages.last_mut() {
            page.size = Size { rows: opts.rows, cols: opts.cols };
            page.capacity = Capacity { rows: opts.rows, cols: opts.cols };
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
                if let Some(first) = self.pins.first_mut() {
                    *first = p;
                }
                return;
            }
            Scroll::ToViewport(_) => return,
        };
        for pin in self.pins.iter_mut() {
            let y = pin.row as isize + delta;
            pin.row = y.max(0) as u16;
        }
    }

    /// Upstream `PageList.scrollbar` (PageList.zig:4081): total rows, viewport
    /// offset and viewport size. The offset is derived from the first tracked
    /// pin when one exists.
    pub fn scrollbar(&self) -> Scrollbar {
        let total: usize = self.pages.iter().map(|p| p.size.rows as usize).sum();
        let size = self.opts.rows as usize;
        let offset = self.pins.first().map_or(0, |p| p.row as usize).min(total);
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
        let pin = Pin { node_index, row: remaining.min(u16::MAX as usize) as u16 };
        self.pins.push(pin);
        Ok(pin)
    }

    pub fn untrackPin(&mut self, pin: &Pin) {
        if let Some(i) = self.pins.iter().position(|p| p.node_index == pin.node_index && p.row == pin.row) {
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
