// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/inspector/widgets/pagelist.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! PageList inspector widgets (`upstream/src/inspector/widgets/pagelist.zig`).
//!
//! DEFERRAL: imgui-rs cannot be pinned (D10 glow conflict); imgui bodies stay stubs.

use crate::inspector::seam::{
    Cell, CellCountInt, Page, PageList, Point, PointTag, Coordinate, Row,
};

/// Cell pointers resolved against a preserved page (`pagelist.zig:14-19`).
/// Private upstream; public here so the Rust signature of `CellInfo::draw`
/// can name it without a cross-crate dependency.
#[derive(Debug, Default)]
pub struct InspectedCell {
    pub row: Row,
    pub cell: Cell,
    pub row_idx: CellCountInt,
    pub col_idx: CellCountInt,
}

/// PageList inspector widget (`pagelist.zig:22-25`).
pub struct Inspector;

impl Inspector {
    #[allow(non_upper_case_globals)]
    pub const empty: Inspector = Inspector;

    /// DEFERRAL: needs imgui-rs context.
    pub fn draw(&self, pages: &mut PageList) {
        let _ = pages;
        todo!()
    }
}

/// Choose a cell by coordinate space and X/Y (`pagelist.zig:582-596`).
pub struct CellChooser {
    pub lookup_region: PointTag,
    pub lookup_coord: Coordinate,
    pub cell_info: CellInfo,
}

impl CellChooser {
    /// Mirror `pagelist.zig:587-591`.
    #[allow(non_upper_case_globals)]
    pub const empty: CellChooser = CellChooser {
        lookup_region: PointTag::Viewport,
        lookup_coord: Coordinate { x: 0, y: 0 },
        cell_info: CellInfo::empty,
    };

    /// DEFERRAL: needs imgui-rs context.
    pub fn draw(&mut self, pages: &PageList) {
        let _ = pages;
        todo!()
    }
}

/// Detail view for a single cell (`pagelist.zig:857-865`).
pub struct CellInfo;

impl CellInfo {
    #[allow(non_upper_case_globals)]
    pub const empty: CellInfo = CellInfo;

    /// DEFERRAL: needs imgui-rs context.
    pub fn draw(&self, cell: InspectedCell, point: Point, page: &Page) {
        let _ = (cell, point, page);
        todo!()
    }
}
