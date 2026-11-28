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
pub mod limits;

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
    pub fn coord(self) -> Coordinate {
        todo!()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Coordinate {
    pub x: CellCountInt,
    pub y: u32,
}

impl Coordinate {
    pub fn eql(self, other: Coordinate) -> bool {
        todo!()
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

impl Capacity {
    pub fn maxCols(self) -> Option<CellCountInt> {
        todo!()
    }
    pub fn adjust(self, req: Adjustment) -> Result<Capacity, AllocError> {
        todo!()
    }
    pub fn fitRows(self, total_size: usize) -> Option<Capacity> {
        todo!()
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
    pub fn verifyIntegrity(&self) -> Result<(), IntegrityError> {
        todo!()
    }
    pub fn exactRowCapacity(cols: CellCountInt, rows: CellCountInt) -> Capacity {
        todo!()
    }
    pub fn usage(&self) -> Usage {
        todo!()
    }
    pub fn clearHyperlink(&mut self, cell: &mut Cell) {
        todo!()
    }
    pub fn insertHyperlink(&mut self, cell: &mut Cell, uri: &str) -> Result<(), HyperlinkError> {
        todo!()
    }
    pub fn appendGrapheme(&mut self, row: &mut Row, cell: &mut Cell, cp: u32) -> Result<(), GraphemeError> {
        todo!()
    }
    pub fn clearGrapheme(&mut self, cell: &mut Cell) {
        todo!()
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
    pub fn init(opts: PageListOptions) -> Result<PageList, AllocError> {
        todo!()
    }
    pub fn deinit(self) {
        todo!()
    }
    pub fn reset(&mut self) {
        todo!()
    }
    pub fn resize(&mut self, opts: Resize) -> Result<(), AllocError> {
        todo!()
    }
    pub fn scroll(&mut self, behavior: Scroll) {
        todo!()
    }
    pub fn scrollbar(&self) -> Scrollbar {
        todo!()
    }
    pub fn trackPin(&mut self, point: Coordinate) -> Result<Pin, AllocError> {
        todo!()
    }
    pub fn untrackPin(&mut self, pin: &Pin) {
        todo!()
    }
    pub fn setMaxBytes(&mut self, max: Option<usize>) {
        todo!()
    }
    pub fn setMaxLines(&mut self, max: Option<usize>) {
        todo!()
    }
    /// Upstream `PageList.limits` exposed as a method so the existing seam
    /// (constructed directly in `terminal.rs`) needs no new fields.
    pub fn limits(&self) -> limits::Limits {
        limits::Limits::from_explicit(self.opts.max_size, self.opts.max_lines)
    }
}
