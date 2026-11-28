// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/inspector/widgets/page.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Page inspector widgets (`upstream/src/inspector/widgets/page.zig`).
//!
//! DEFERRAL: imgui-rs cannot be pinned (D10 glow conflict); imgui bodies stay stubs.

use crate::inspector::seam::{CellCountInt, Page};

/// `page.zig:10-22`.
pub fn inspector(page: &Page) {
    let _ = page;
    todo!()
}

/// Metadata for a page tree node (`page.zig:27-42`, an anonymous struct upstream).
pub struct TreeNodeState {
    /// Page dimensions available without reading its backing memory.
    pub cols: CellCountInt,
    pub rows: CellCountInt,
    /// Index of the page in a page list, used for headers.
    pub index: usize,
    /// Inclusive range of rows this page covers.
    pub row_range: [usize; 2],
    pub active: bool,
    pub viewport: bool,
    pub compressed: bool,
    /// Dirty state is unavailable without restoring a compressed page.
    pub dirty: Option<bool>,
}

/// Draw a tree node header with page metadata; returns whether it is open
/// (`page.zig:27-95`). DEFERRAL: needs imgui-rs context.
pub fn treeNode(state: TreeNodeState) -> bool {
    let _ = state;
    todo!()
}

/// Managed-memory table (`page.zig:97-211`). DEFERRAL: needs imgui-rs context.
pub fn managedMemory(page: &Page) {
    let _ = page;
    todo!()
}

/// Rows / styles / hyperlinks sub-tables (private upstream) kept as stubs so
/// the structure of `page.zig` is preserved for the deferred card.
fn rowsTable(page: &Page) {
    let _ = page;
}
fn stylesList(page: &Page) {
    let _ = page;
}
fn hyperlinksList(page: &Page) {
    let _ = page;
}
fn flagCell(value: bool) {
    let _ = value;
}
