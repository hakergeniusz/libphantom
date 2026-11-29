// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/page.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Faithful translation of the `Page.Layout` / `Page.MetaLayout` / `Capacity`
//! arithmetic in `upstream/src/terminal/page.zig` (lines 1929-2269).
//!
//! The thin `page::Capacity` seam only carries `rows`/`cols`, while upstream
//! also carries the five metadata capacities. This module keeps the full
//! upstream capacity as an internal type so the layout math is translated
//! exactly (D2: mirror page semantics, no redesign). The thin `page::Capacity`
//! bodies delegate here with the upstream default metadata fields.
//!
//! All sizes below were verified against the pinned Zig oracle at
//! c4b980b (Zig 0.17, x86_64 Linux): `@sizeOf` / `@alignOf` and the
//! `std_capacity` layout values are asserted in the tests at the bottom.

use crate::page::{AllocError, CellCountInt};

pub type CellCountIntFull = u16;
pub type BytesInt = u32;

/// Upstream `page.Capacity` (page.zig:2116).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capacity {
    pub cols: CellCountIntFull,
    pub rows: CellCountIntFull,
    pub styles: CellCountIntFull,
    pub hyperlink_bytes: CellCountIntFull,
    pub hyperlink_cells: CellCountIntFull,
    pub grapheme_bytes: BytesInt,
    pub string_bytes: BytesInt,
}

/// Upstream `std_capacity` (page.zig:2094) under `builtin.is_test`, which is
/// how the upstream test blocks are compiled.
pub const STD_CAPACITY: Capacity = Capacity {
    cols: 215,
    rows: 215,
    styles: 128,
    hyperlink_bytes: 192,
    hyperlink_cells: 64,
    grapheme_bytes: 512,
    string_bytes: 2048,
};

/// Upstream `Capacity.Adjustment` (page.zig:2143).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Adjustment {
    pub cols: Option<CellCountIntFull>,
}

// Verified with the pinned Zig toolchain (`@sizeOf` / `@alignOf`):
//   Style = 16/16, RefCountedSet(Style).Item = 32/16, base_align = 16
//   PageEntry = 40/8, hyperlink.Set.Item = 48/8, base_align = 8
//   Offset(Cell) = u32; Offset(u21).Slice = 16/8; hyperlink.Id = u16
const ROW_SIZE: usize = 8;
const CELL_SIZE: usize = 8;
const CELLS_ALIGN: usize = 128; // max(align(Cell), min(cache_line=128, page_size_min=4096))
const PAGE_SIZE_MIN: usize = 4096;
const STYLE_ITEM_SIZE: usize = 32;
const STYLE_ITEM_ALIGN: usize = 16;
const STYLE_ID_SIZE: usize = 2;
const HYPERLINK_SET_ITEM_SIZE: usize = 48;
const HYPERLINK_SET_ITEM_ALIGN: usize = 8;
const HYPERLINK_ID_SIZE: usize = 2;
const GRAPHEME_CHUNK: usize = 16; // grapheme_chunk_len(4) * @sizeOf(u21)(4)
const STRING_CHUNK: usize = 32;
const BITMAP_ALIGN: usize = 8; // @alignOf(u64)
const BITMAP_BITS: usize = 64;
const HASH_HEADER_SIZE: usize = 4; // @sizeOf(Unmanaged.Size) = @sizeOf(u32)
const HASH_METADATA_SIZE: usize = 1;
const OFFSET_CELL_SIZE: usize = 4;
const OFFSET_CELL_ALIGN: usize = 4;
const GRAPHEME_SLICE_SIZE: usize = 16; // { offset: u32, len: usize }
const GRAPHEME_SLICE_ALIGN: usize = 8;
const DEFAULT_MAX_LOAD_PERCENTAGE: usize = 100;
const HYPERLINK_MAP_LOAD_PERCENTAGE: usize = 80;
const REF_COUNTED_SET_LOAD_FACTOR: f64 = 0.8125;

#[inline]
fn align_forward(value: usize, alignment: usize) -> usize {
    (value + alignment - 1) & !(alignment - 1)
}

#[inline]
fn align_backward(value: usize, alignment: usize) -> usize {
    value & !(alignment - 1)
}

#[inline]
fn div_ceil(a: usize, b: usize) -> usize {
    (a + b - 1) / b
}

/// `RefCountedSet.Layout.init` (ref_counted_set.zig:188-222).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefSetLayout {
    pub cap: usize,
    pub table_cap: usize,
    pub total_size: usize,
    pub base_align: usize,
}

pub fn ref_set_layout(cap: usize, item_size: usize, item_align: usize, id_size: usize, base_align: usize) -> RefSetLayout {
    if cap == 0 {
        return RefSetLayout { cap: 0, table_cap: 0, total_size: 0, base_align };
    }
    let table_cap = cap.next_power_of_two();
    // Zig: @intFromFloat(load_factor * @as(f64, @floatFromInt(table_cap))).
    let items_cap = (REF_COUNTED_SET_LOAD_FACTOR * table_cap as f64) as usize;
    let table_end = table_cap * id_size;
    let items_start = align_forward(table_end, item_align);
    let total_size = items_start + items_cap * item_size;
    RefSetLayout { cap: items_cap, table_cap, total_size, base_align }
}

/// `BitmapAllocator.layout` (bitmap_allocator.zig:242).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BitmapLayout {
    pub total_size: usize,
    pub bitmap_count: usize,
    pub bitmap_start: usize,
    pub chunks_start: usize,
}

pub fn bitmap_layout(cap: usize, chunk: usize) -> BitmapLayout {
    let aligned_cap = align_forward(cap, chunk);
    let chunk_count = aligned_cap / chunk;
    let aligned_chunk_count = align_forward(chunk_count, BITMAP_BITS);
    let bitmap_count = aligned_chunk_count / BITMAP_BITS;
    let bitmap_start = 0;
    let bitmap_end = BITMAP_BITS / 8 * bitmap_count;
    let chunks_start = bitmap_end;
    let total_size = chunks_start + aligned_chunk_count * chunk;
    BitmapLayout { total_size, bitmap_count, bitmap_start, chunks_start }
}

/// `HashMapUnmanaged.Layout` (hash_map.zig:940-986).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapLayout {
    pub total_size: usize,
    pub metadata_start: usize,
    pub keys_start: usize,
    pub vals_start: usize,
    pub capacity: usize,
    pub base_align: usize,
}

/// Mirrors `OffsetHashMap.layout(cap)` -> `layoutForSize(cap)`.
pub fn map_layout(cap: usize, key_size: usize, key_align: usize, val_size: usize, val_align: usize, base_align: usize, max_load_percentage: usize) -> MapLayout {
    if cap == 0 {
        return MapLayout { total_size: 0, metadata_start: 0, keys_start: 0, vals_start: 0, capacity: 0, base_align };
    }
    let minimum_capacity = div_ceil(cap * 100, max_load_percentage);
    let max_capacity = 1usize << 31;
    let raw_capacity = if minimum_capacity > max_capacity {
        max_capacity
    } else {
        minimum_capacity.next_power_of_two()
    };
    map_layout_capacity(raw_capacity, key_size, key_align, val_size, val_align, base_align)
}

fn map_layout_capacity(cap: usize, key_size: usize, key_align: usize, val_size: usize, val_align: usize, base_align: usize) -> MapLayout {
    let metadata_start = HASH_HEADER_SIZE;
    let meta_end = metadata_start + cap * HASH_METADATA_SIZE;
    let keys_start = align_forward(meta_end, key_align);
    let keys_end = keys_start + cap * key_size;
    let vals_start = align_forward(keys_end, val_align);
    let vals_end = vals_start + cap * val_size;
    let total_size = align_forward(vals_end, base_align);
    MapLayout { total_size, metadata_start, keys_start, vals_start, capacity: cap, base_align }
}

/// Upstream `Page.MetaLayout` (page.zig:2003-2086).
#[derive(Debug, Clone, Copy)]
pub struct MetaLayout {
    pub total_size: usize,
    pub styles_start: usize,
    pub styles_layout: RefSetLayout,
    pub grapheme_alloc_start: usize,
    pub grapheme_alloc_layout: BitmapLayout,
    pub grapheme_map_start: usize,
    pub grapheme_map_layout: MapLayout,
    pub string_alloc_start: usize,
    pub string_alloc_layout: BitmapLayout,
    pub hyperlink_set_start: usize,
    pub hyperlink_set_layout: RefSetLayout,
    pub hyperlink_map_start: usize,
    pub hyperlink_map_layout: MapLayout,
}

impl MetaLayout {
    /// Upstream `MetaLayout.alignment`: max base alignment of every member.
    pub const ALIGNMENT: usize = 16;

    pub fn init(cap: Capacity) -> MetaLayout {
        let styles_layout = ref_set_layout(cap.styles as usize, STYLE_ITEM_SIZE, STYLE_ITEM_ALIGN, STYLE_ID_SIZE, 16);
        let styles_start = 0;
        let styles_end = styles_start + styles_layout.total_size;

        let grapheme_alloc_layout = bitmap_layout(cap.grapheme_bytes as usize, GRAPHEME_CHUNK);
        let grapheme_alloc_start = align_forward(styles_end, BITMAP_ALIGN);
        let grapheme_alloc_end = grapheme_alloc_start + grapheme_alloc_layout.total_size;

        let grapheme_count: usize = if cap.grapheme_bytes == 0 {
            0
        } else {
            let base = div_ceil(cap.grapheme_bytes as usize, GRAPHEME_CHUNK);
            base.next_power_of_two()
        };
        let grapheme_map_layout = map_layout(
            grapheme_count,
            OFFSET_CELL_SIZE,
            OFFSET_CELL_ALIGN,
            GRAPHEME_SLICE_SIZE,
            GRAPHEME_SLICE_ALIGN,
            8,
            DEFAULT_MAX_LOAD_PERCENTAGE,
        );
        let grapheme_map_start = align_forward(grapheme_alloc_end, grapheme_map_layout.base_align);
        let grapheme_map_end = grapheme_map_start + grapheme_map_layout.total_size;

        let string_alloc_layout = bitmap_layout(cap.string_bytes as usize, STRING_CHUNK);
        let string_alloc_start = align_forward(grapheme_map_end, BITMAP_ALIGN);
        let string_end = string_alloc_start + string_alloc_layout.total_size;

        let hyperlink_count = (cap.hyperlink_bytes as usize) / HYPERLINK_SET_ITEM_SIZE;
        let hyperlink_set_layout = ref_set_layout(
            hyperlink_count,
            HYPERLINK_SET_ITEM_SIZE,
            HYPERLINK_SET_ITEM_ALIGN,
            HYPERLINK_ID_SIZE,
            8,
        );
        let hyperlink_set_start = align_forward(string_end, hyperlink_set_layout.base_align);
        let hyperlink_set_end = hyperlink_set_start + hyperlink_set_layout.total_size;

        let hyperlink_map_layout = map_layout(
            cap.hyperlink_cells as usize,
            OFFSET_CELL_SIZE,
            OFFSET_CELL_ALIGN,
            HYPERLINK_ID_SIZE,
            HYPERLINK_ID_SIZE,
            4,
            HYPERLINK_MAP_LOAD_PERCENTAGE,
        );
        let hyperlink_map_start = align_forward(hyperlink_set_end, hyperlink_map_layout.base_align);
        let hyperlink_map_end = hyperlink_map_start + hyperlink_map_layout.total_size;

        MetaLayout {
            total_size: hyperlink_map_end,
            styles_start,
            styles_layout,
            grapheme_alloc_start,
            grapheme_alloc_layout,
            grapheme_map_start,
            grapheme_map_layout,
            string_alloc_start,
            string_alloc_layout,
            hyperlink_set_start,
            hyperlink_set_layout,
            hyperlink_map_start,
            hyperlink_map_layout,
        }
    }
}

/// Upstream `Page.Layout` (page.zig:1929-1948).
#[derive(Debug, Clone, Copy)]
pub struct Layout {
    pub total_size: usize,
    pub rows_start: usize,
    pub rows_size: usize,
    pub cells_start: usize,
    pub cells_size: usize,
    pub styles_start: usize,
    pub meta_layout: MetaLayout,
    pub capacity: Capacity,
}

/// Upstream `Page.layout` (page.zig:1963-1999).
pub fn layout(cap: Capacity) -> Layout {
    let meta = MetaLayout::init(cap);
    let rows_count = cap.rows as usize;
    let rows_start = 0;
    let rows_end = rows_start + rows_count * ROW_SIZE;
    let cells_count = (cap.cols as usize) * (cap.rows as usize);
    let cells_start = align_forward(rows_end, CELLS_ALIGN);
    let cells_end = cells_start + cells_count * CELL_SIZE;
    let meta_start = align_forward(cells_end, MetaLayout::ALIGNMENT);
    let meta_end = meta_start + meta.total_size;
    let total_size = align_forward(meta_end, PAGE_SIZE_MIN);
    Layout {
        total_size,
        rows_start,
        rows_size: rows_end - rows_start,
        cells_start,
        cells_size: cells_end - cells_start,
        styles_start: meta_start + meta.styles_start,
        meta_layout: meta,
        capacity: cap,
    }
}

/// Upstream `Capacity.availableBytesForGrid` (page.zig:2257).
pub fn available_bytes_for_grid(cap: Capacity) -> usize {
    let total_size = layout(cap).total_size;
    let meta_size = MetaLayout::init(cap).total_size;
    align_backward(total_size - meta_size, MetaLayout::ALIGNMENT)
}

/// Upstream `Capacity.maxCols` (page.zig:2155).
pub fn max_cols(cap: Capacity) -> Option<CellCountIntFull> {
    let available = available_bytes_for_grid(cap);
    let row_region = align_forward(ROW_SIZE, CELLS_ALIGN);
    if available <= row_region {
        return None;
    }
    let max_cols = (available - row_region) / CELL_SIZE;
    Some(CellCountIntFull::MAX.min(max_cols as CellCountIntFull))
}

/// Upstream `Capacity.fitRows` (page.zig:2224).
pub fn fit_rows(cap: Capacity, total_size: usize) -> Option<Capacity> {
    let meta_size = MetaLayout::init(cap).total_size;
    if meta_size >= total_size {
        return None;
    }
    let bytes_per_row = ROW_SIZE + CELL_SIZE * cap.cols as usize;
    let mut rows = (total_size - meta_size) / bytes_per_row;
    rows = rows.min(CellCountIntFull::MAX as usize);
    let mut fitted = cap;
    // Zig: `while (rows > 0) : (rows -= 1)` checks the current value first
    // and only decrements in the continue expression.
    while rows > 0 {
        fitted.rows = rows as CellCountIntFull;
        if layout(fitted).total_size <= total_size {
            return Some(fitted);
        }
        rows -= 1;
    }
    None
}

/// Upstream `Capacity.adjust` (page.zig:2205).
pub fn adjust(cap: Capacity, req: Adjustment) -> Result<Capacity, AllocError> {
    let mut adjusted = cap;
    if let Some(cols) = req.cols {
        adjusted.cols = cols;
        adjusted = fit_rows(adjusted, layout(cap).total_size)
            .ok_or(AllocError::OutOfMemory)?;
    }
    Ok(adjusted)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Upstream test: "Page.layout can take a maxed capacity"
    #[test]
    fn layout_can_take_a_maxed_capacity() {
        let cap = Capacity {
            cols: CellCountIntFull::MAX,
            rows: CellCountIntFull::MAX,
            styles: CellCountIntFull::MAX,
            hyperlink_bytes: CellCountIntFull::MAX,
            hyperlink_cells: CellCountIntFull::MAX,
            grapheme_bytes: u32::MAX,
            string_bytes: u32::MAX,
        };
        // A max capacity exceeds max_page_size but must still layout without
        // overflow (upstream issue #10258).
        let _ = layout(cap);
    }

    // Oracle values transcribed from the pinned Zig toolchain (non-test
    // `std_capacity` with grapheme_bytes=8192 and `builtin.is_test` likewise
    // forced off). This is an extra parity check, not an upstream block.
    #[test]
    fn layout_matches_zig_oracle() {
        let non_test = Capacity { grapheme_bytes: 8192, ..STD_CAPACITY };
        assert_eq!(16, MetaLayout::ALIGNMENT);
        assert_eq!(25708, MetaLayout::init(non_test).total_size);
        let l = layout(non_test);
        assert_eq!(397312, l.total_size);
        assert_eq!(0, l.rows_start);
        assert_eq!(1792, l.cells_start);
        assert_eq!(371600, l.styles_start);
        assert_eq!(Some(46434), max_cols(non_test));

        // The test-mode std_capacity used by the ported blocks below.
        assert_eq!(8404, MetaLayout::init(STD_CAPACITY).total_size);
        assert_eq!(380928, layout(STD_CAPACITY).total_size);
        assert_eq!(Some(46548), max_cols(STD_CAPACITY));
    }

    // Upstream test: "Page capacity adjust cols down"
    #[test]
    fn capacity_adjust_cols_down() {
        let original = STD_CAPACITY;
        let original_size = layout(original).total_size;
        let adjusted = adjust(original, Adjustment { cols: Some(original.cols / 2) }).unwrap();
        let adjusted_size = layout(adjusted).total_size;
        assert_eq!(original_size, adjusted_size);
        let mut bigger = adjusted;
        bigger.rows += 1;
        assert!(layout(bigger).total_size > original_size);
    }

    // Upstream test: "Page capacity adjust cols down to 1"
    #[test]
    fn capacity_adjust_cols_down_to_1() {
        let original = STD_CAPACITY;
        let original_size = layout(original).total_size;
        let adjusted = adjust(original, Adjustment { cols: Some(1) }).unwrap();
        let adjusted_size = layout(adjusted).total_size;
        assert_eq!(original_size, adjusted_size);
        let mut bigger = adjusted;
        bigger.rows += 1;
        assert!(layout(bigger).total_size > original_size);
    }

    // Upstream test: "Page capacity adjust cols up"
    #[test]
    fn capacity_adjust_cols_up() {
        let original = STD_CAPACITY;
        let original_size = layout(original).total_size;
        let adjusted = adjust(original, Adjustment { cols: Some(original.cols * 2) }).unwrap();
        let adjusted_size = layout(adjusted).total_size;
        assert_eq!(original_size, adjusted_size);
        let mut bigger = adjusted;
        bigger.rows += 1;
        assert!(layout(bigger).total_size > original_size);
    }

    // Upstream test: "Page capacity adjust cols sweep"
    #[test]
    fn capacity_adjust_cols_sweep() {
        let mut cap = STD_CAPACITY;
        let original_size = layout(cap).total_size;
        for c in 1..cap.cols as usize * 2 {
            cap = adjust(cap, Adjustment { cols: Some(c as CellCountIntFull) }).unwrap();
            let adjusted_size = layout(cap).total_size;
            assert_eq!(original_size, adjusted_size);
            let mut bigger = cap;
            bigger.rows += 1;
            assert!(layout(bigger).total_size > original_size);
        }
    }

    // Upstream test: "Page capacity adjust cols too high"
    #[test]
    fn capacity_adjust_cols_too_high() {
        let original = STD_CAPACITY;
        assert!(matches!(
            adjust(original, Adjustment { cols: Some(CellCountIntFull::MAX) }),
            Err(AllocError::OutOfMemory)
        ));
    }

    // Upstream test: "Capacity maxCols basic"
    #[test]
    fn capacity_max_cols_basic() {
        let cap = STD_CAPACITY;
        let max = max_cols(cap).unwrap();
        assert!(max >= cap.cols);
        let adjusted = adjust(cap, Adjustment { cols: Some(max) }).unwrap();
        assert!(adjusted.rows >= 1);
        assert!(matches!(adjust(cap, Adjustment { cols: Some(max + 1) }), Err(AllocError::OutOfMemory)));
    }

    // Upstream test: "Capacity maxCols preserves total size"
    #[test]
    fn capacity_max_cols_preserves_total_size() {
        let cap = STD_CAPACITY;
        let original_size = layout(cap).total_size;
        let max = max_cols(cap).unwrap();
        let adjusted = adjust(cap, Adjustment { cols: Some(max) }).unwrap();
        assert_eq!(original_size, layout(adjusted).total_size);
    }

    // Upstream test: "Capacity maxCols with 1 row exactly"
    #[test]
    fn capacity_max_cols_with_1_row_exactly() {
        let cap = STD_CAPACITY;
        let max = max_cols(cap).unwrap();
        let adjusted = adjust(cap, Adjustment { cols: Some(max) }).unwrap();
        assert_eq!(1, adjusted.rows);
    }

    // Upstream test: "Capacity adjust clamps rows to CellCountInt"
    #[test]
    fn capacity_adjust_clamps_rows_to_cell_count_int() {
        let cap = Capacity {
            cols: CellCountIntFull::MAX,
            rows: 4,
            styles: 0,
            grapheme_bytes: 0,
            hyperlink_bytes: 0,
            hyperlink_cells: 0,
            string_bytes: 0,
        };
        let adjusted = adjust(cap, Adjustment { cols: Some(1) }).unwrap();
        assert_eq!(CellCountIntFull::MAX, adjusted.rows);
        assert!(layout(adjusted).total_size <= layout(cap).total_size);
    }

    // Upstream test: "Capacity fitRows"
    #[test]
    fn capacity_fit_rows() {
        let cap = STD_CAPACITY;
        let total_size = layout(cap).total_size;
        let same = fit_rows(cap, total_size).unwrap();
        assert!(same.rows >= cap.rows);
        assert!(layout(same).total_size <= total_size);
        let mut more = same;
        more.rows += 1;
        assert!(layout(more).total_size > total_size);

        let half = fit_rows(cap, total_size / 2).unwrap();
        assert!(half.rows < cap.rows);
        assert!(layout(half).total_size <= total_size / 2);
        assert_eq!(cap.cols, half.cols);
        assert_eq!(cap.styles, half.styles);

        assert!(fit_rows(cap, 0).is_none());
        assert!(fit_rows(cap, MetaLayout::init(cap).total_size).is_none());
    }

    // Upstream test: "Page layout avoids double rounding hyperlink map
    // capacity" (page.zig:5486).
    #[test]
    fn Page_layout_avoids_double_rounding_hyperlink_map_capacity() {
        let cap = Capacity { cols: 1, rows: 1, hyperlink_cells: 48, ..STD_CAPACITY };
        // 48 usable entries / 80% load factor = 60 raw slots, rounded once
        // to 64; rounding before the load factor would allocate 128.
        assert_eq!(64, layout(cap).meta_layout.hyperlink_map_layout.capacity);
    }

    // Upstream test: "Page layout sizes hyperlink map and set independently"
    // (page.zig:5502).
    #[test]
    fn Page_layout_sizes_hyperlink_map_and_set_independently() {
        // Many linked cells, few unique links: large map, small set.
        let many_cells = Capacity {
            cols: 10, rows: 10, hyperlink_bytes: 2 * 48, hyperlink_cells: 4000,
            ..STD_CAPACITY
        };
        let big_map = layout(many_cells);
        assert!(big_map.meta_layout.hyperlink_map_layout.capacity >= 4000);
        assert!(big_map.meta_layout.hyperlink_set_layout.cap <= 2);
        assert!(big_map.meta_layout.hyperlink_set_layout.total_size
            < big_map.meta_layout.hyperlink_map_layout.total_size);

        // Many unique links, few cells: large set, small map.
        let many_links = Capacity {
            cols: 10, rows: 10, hyperlink_bytes: 512 * 48, hyperlink_cells: 8,
            ..STD_CAPACITY
        };
        let big_set = layout(many_links);
        assert!(big_set.meta_layout.hyperlink_set_layout.cap >= 400);
        assert!(big_set.meta_layout.hyperlink_map_layout.capacity >= 8);
        assert!(big_set.meta_layout.hyperlink_map_layout.capacity < 64);

        // The default capacity rounds 64 requests to 128 raw slots.
        assert_eq!(128, layout(STD_CAPACITY).meta_layout.hyperlink_map_layout.capacity);
        let no_map = Capacity { cols: 1, rows: 1, hyperlink_cells: 0, ..STD_CAPACITY };
        assert_eq!(0, layout(no_map).meta_layout.hyperlink_map_layout.capacity);
        assert!(layout(no_map).meta_layout.hyperlink_set_layout.total_size > 0);
        let no_set = Capacity { cols: 1, rows: 1, hyperlink_bytes: 0, ..STD_CAPACITY };
        assert_eq!(128, layout(no_set).meta_layout.hyperlink_map_layout.capacity);
    }
}
