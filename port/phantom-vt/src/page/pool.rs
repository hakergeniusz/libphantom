// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/PageList.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Faithful translation of the PageList node pool, page serial/epoch pins and
//! the `Pin` cell/row movement algorithms (`PageList.zig` lines 56-96,
//! 401-431, 7970-8388).
//!
//! T-0167 widens the public `page::Pin`/`PageList`/`Page` seams to expose this
//! model directly; upstream's Pin carries `x`, `garbage` and a node reference
//! plus the serial/epoch validity pair (D2: serial+epoch pins). The types below
//! are the safe-Rust stand-ins for the upstream page metadata tables and the
//! PageList compression/growth state. Their bodies stay empty on purpose: this
//! card widens declarations only, body cards fill behavior.

use crate::page::CellCountInt;

/// Upstream `List.Node` fields relevant to pin resolution (PageList.zig:59).
#[derive(Debug, Clone, Copy)]
pub struct Node {
    pub cols: CellCountInt,
    pub rows: CellCountInt,
    pub serial: u64,
}

/// A pin plus the serial it was captured with (PageList.zig:7984 and 6548).
/// Re-exported as `page::Pin` so the public seam carries the serial+epoch pair.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Pin {
    pub node: usize,
    pub y: CellCountInt,
    pub x: CellCountInt,
    pub serial: u64,
    pub garbage: bool,
}

/// Upstream `StyleSet` (page.zig:216): unique styles in use on a page.
#[derive(Debug, Clone, Default)]
pub struct StyleSet {
    pub items: Vec<crate::screen::Style>,
}

/// Upstream `StringAlloc` (page.zig:200, 116): shared UTF-8 string table.
#[derive(Debug, Clone, Default)]
pub struct StringAlloc {
    pub bytes: Vec<u8>,
}

/// Upstream `GraphemeAlloc` (page.zig:206, 93): multi-codepoint grapheme data.
#[derive(Debug, Clone, Default)]
pub struct GraphemeAlloc {
    pub bytes: Vec<u8>,
}

/// Upstream `GraphemeMap` (page.zig:213, 96): cell offset to grapheme data.
#[derive(Debug, Clone, Default)]
pub struct GraphemeMap {
    pub entries: Vec<(usize, Vec<u32>)>,
}

/// Upstream `hyperlink.Map` (page.zig:222): cell offset to hyperlink ID.
#[derive(Debug, Clone, Default)]
pub struct HyperlinkMap {
    pub entries: Vec<(usize, u16)>,
}

/// Upstream `hyperlink.Set` (page.zig:223): ref-counted unique hyperlinks.
#[derive(Debug, Clone, Default)]
pub struct HyperlinkSet {
    pub items: Vec<crate::screen::snapshot_hyperlink::Hyperlink>,
}

/// Upstream `IncrementalCompressionState` (PageList.zig:5471). `u48` maps to
/// `u64` because stable Rust has no 48-bit integer; wrapping is preserved by
/// the body card when it ports `markActivity`.
#[derive(Debug, Clone, Copy, Default)]
pub struct IncrementalCompressionState {
    pub did_compress: bool,
    pub verifying: bool,
    pub activity_serial: u64,
    pub last_serial: Option<u64>,
    pub next_serial: u64,
}

/// Upstream `GrowHint.Used` (PageList.zig:4557): one flag per Capacity dimension.
#[derive(Debug, Clone, Copy, Default)]
pub struct GrowHintUsed {
    pub styles: bool,
    pub grapheme_bytes: bool,
    pub string_bytes: bool,
    pub hyperlink_bytes: bool,
    pub hyperlink_cells: bool,
}

/// Upstream `GrowHint` (PageList.zig:4551): what a remembered page needed.
#[derive(Debug, Clone, Copy, Default)]
pub struct GrowHint {
    pub need: crate::page::Capacity,
    pub used: GrowHintUsed,
}

/// Upstream `grow_hint_pages` (PageList.zig:4548).
pub const GROW_HINT_PAGES: usize = 3;

/// Upstream `Pin.downOverflow`/`upOverflow` result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Overflow {
    Offset(Pin),
    Overflow { end: Pin, remaining: usize },
}

/// The pool-backed node list with serial+epoch validity.
#[derive(Debug, Clone)]
pub struct PageListModel {
    pub nodes: Vec<Node>,
    /// Upstream `page_serial`: the next globally unique generation.
    pub page_serial: u64,
    /// Upstream `page_serial_epoch`: only `reset` advances it.
    pub page_serial_epoch: u64,
    /// Desired screen width; pages may be narrower after partial reflow.
    pub cols: CellCountInt,
}

impl PageListModel {
    /// Upstream `init` with the first viewport page and serial one.
    pub fn init(cols: CellCountInt, rows: CellCountInt) -> PageListModel {
        PageListModel {
            nodes: vec![Node { cols, rows, serial: 0 }],
            page_serial: 1,
            page_serial_epoch: 0,
            cols,
        }
    }

    /// Upstream `createPage`/`allocatePage`: a fresh pooled node receives a
    /// new serial (PageList.zig:5320-5324).
    pub fn create_page(&mut self, cols: CellCountInt, rows: CellCountInt) -> usize {
        let index = self.nodes.len();
        let serial = self.page_serial;
        self.page_serial = self.page_serial.wrapping_add(1);
        self.nodes.push(Node { cols, rows, serial });
        index
    }

    /// Upstream `invalidateNodeLayout` (PageList.zig:3855): a node changed in
    /// place gets a fresh generation, without advancing the epoch.
    pub fn invalidate_node_layout(&mut self, node: usize) -> u64 {
        let serial = self.page_serial;
        self.page_serial = self.page_serial.wrapping_add(1);
        self.nodes[node].serial = serial;
        serial
    }

    /// Upstream `nodeIsValid` (PageList.zig:6551): reject pre-epoch serials in
    /// O(1), then compare the serial of the live node.
    pub fn node_is_valid(&self, node: usize, serial: u64) -> bool {
        if serial < self.page_serial_epoch {
            return false;
        }
        self.nodes.get(node).is_some_and(|n| n.serial == serial)
    }

    /// Upstream `reset` (PageList.zig:1003-1006): begin a new validity epoch
    /// before rebuilding every page.
    pub fn reset(&mut self, cols: CellCountInt, rows: CellCountInt) {
        self.page_serial_epoch = self.page_serial;
        self.nodes.clear();
        self.nodes.push(Node { cols, rows, serial: self.page_serial });
        self.page_serial = self.page_serial.wrapping_add(1);
        self.cols = cols;
    }

    /// Upstream `Pin.eql`.
    pub fn pin_eql(a: Pin, b: Pin) -> bool {
        a.node == b.node && a.y == b.y && a.x == b.x
    }

    /// Upstream `PageList.pin(.screen)` (PageList.zig:6478): bounds-check x
    /// against the desired width and the destination page width.
    pub fn pin(&self, x: CellCountInt, y: CellCountInt) -> Option<Pin> {
        if x >= self.cols {
            return None;
        }
        let start = Pin { node: 0, y: 0, x: 0, serial: self.nodes.first()?.serial, garbage: false };
        let mut p = start.down(y as usize, self)?;
        if x >= self.nodes[p.node].cols {
            return None;
        }
        p.x = x;
        Some(p)
    }

    /// Upstream `Pin.leftWrap` (PageList.zig:8246).
    pub fn left_wrap(&self, self_pin: Pin, n: usize) -> Option<Pin> {
        let mut result = self_pin;
        let mut remaining = n;
        while remaining > result.x as usize {
            remaining -= result.x as usize + 1;
            result = result.up(1, self)?;
            result.x = self.nodes[result.node].cols - 1;
        }
        result.x -= remaining as CellCountInt;
        Some(result)
    }

    /// Upstream `Pin.rightWrap` (PageList.zig:8266).
    pub fn right_wrap(&self, self_pin: Pin, n: usize) -> Option<Pin> {
        let mut result = self_pin;
        let mut remaining = n;
        loop {
            let row_remaining = self.nodes[result.node].cols - result.x - 1;
            if remaining <= row_remaining as usize {
                result.x += remaining as CellCountInt;
                return Some(result);
            }
            remaining -= row_remaining as usize + 1;
            result = result.down(1, self)?;
            result.x = 0;
        }
    }

    /// Upstream `nodeIsValid` for a captured pin.
    pub fn pin_is_valid(&self, p: Pin) -> bool {
        self.node_is_valid(p.node, p.serial)
    }
}

impl Pin {
    /// Upstream `Pin.down` (PageList.zig:8284).
    pub fn down(self, n: usize, list: &PageListModel) -> Option<Pin> {
        match self.down_overflow(n, list) {
            Overflow::Offset(v) => Some(v),
            Overflow::Overflow { .. } => None,
        }
    }

    /// Upstream `Pin.up` (PageList.zig:8293).
    pub fn up(self, n: usize, list: &PageListModel) -> Option<Pin> {
        match self.up_overflow(n, list) {
            Overflow::Offset(v) => Some(v),
            Overflow::Overflow { .. } => None,
        }
    }

    /// Upstream `Pin.downOverflow` (PageList.zig:8302).
    pub fn down_overflow(self, n: usize, list: &PageListModel) -> Overflow {
        let rows = list.nodes[self.node].rows - (self.y + 1);
        if n <= rows as usize {
            return Overflow::Offset(Pin { y: self.y + n as CellCountInt, ..self });
        }
        let mut node = self.node;
        let mut n_left = n - rows as usize;
        loop {
            node += 1;
            if node == list.nodes.len() {
                return Overflow::Overflow {
                    end: Pin {
                        node: node - 1,
                        y: list.nodes[node - 1].rows - 1,
                        x: self.x.min(list.nodes[node - 1].cols - 1),
                        serial: list.nodes[node - 1].serial,
                        garbage: self.garbage,
                    },
                    remaining: n_left,
                };
            }
            if n_left <= list.nodes[node].rows as usize {
                return Overflow::Offset(Pin {
                    node,
                    y: (n_left - 1) as CellCountInt,
                    x: self.x.min(list.nodes[node].cols - 1),
                    serial: list.nodes[node].serial,
                    garbage: self.garbage,
                });
            }
            n_left -= list.nodes[node].rows as usize;
        }
    }

    /// Upstream `Pin.upOverflow` (PageList.zig:8342).
    pub fn up_overflow(self, n: usize, list: &PageListModel) -> Overflow {
        if n <= self.y as usize {
            return Overflow::Offset(Pin { y: self.y - n as CellCountInt, ..self });
        }
        let mut n_left = n - self.y as usize;
        if self.node == 0 {
            return Overflow::Overflow {
                end: Pin { node: 0, y: 0, x: self.x.min(list.nodes[0].cols - 1), serial: list.nodes[0].serial, garbage: self.garbage },
                remaining: n_left,
            };
        }
        let mut node = self.node;
        loop {
            node -= 1;
            if n_left <= list.nodes[node].rows as usize {
                return Overflow::Offset(Pin {
                    node,
                    y: list.nodes[node].rows - n_left as CellCountInt,
                    x: self.x.min(list.nodes[node].cols - 1),
                    serial: list.nodes[node].serial,
                    garbage: self.garbage,
                });
            }
            n_left -= list.nodes[node].rows as usize;
            if node == 0 {
                return Overflow::Overflow {
                    end: Pin { node: 0, y: 0, x: self.x.min(list.nodes[0].cols - 1), serial: list.nodes[0].serial, garbage: self.garbage },
                    remaining: n_left,
                };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Upstream fixture `mixedWidthPinListForTest` (PageList.zig:8953).
    fn mixed_width_pin_list_for_test() -> PageListModel {
        let mut result = PageListModel::init(2, 1);
        for cols in [4, 3] {
            let index = result.create_page(cols, 1);
            result.nodes[index].rows = 1;
        }
        // Desired geometry is wider than the first and last stored pages.
        result.cols = 4;
        result
    }

    fn pin(node: usize, x: CellCountInt, list: &PageListModel) -> Pin {
        Pin { node, y: 0, x, serial: list.nodes[node].serial, garbage: false }
    }

    // Upstream test: "PageList Pin row movement clamps across mixed-width pages"
    #[test]
    fn pin_row_movement_clamps_across_mixed_width_pages() {
        let list = mixed_width_pin_list_for_test();
        let (first, second, third) = (0, 1, 2);

        assert!(PageListModel::pin_eql(
            pin(third, 2, &list),
            pin(second, 3, &list).down(1, &list).unwrap()
        ));
        assert!(PageListModel::pin_eql(
            pin(first, 1, &list),
            pin(second, 3, &list).up(1, &list).unwrap()
        ));

        match pin(second, 3, &list).down_overflow(10, &list) {
            Overflow::Offset(_) => panic!("expected overflow"),
            Overflow::Overflow { end, .. } => {
                assert!(PageListModel::pin_eql(pin(third, 2, &list), end));
            }
        }
        match pin(second, 3, &list).up_overflow(10, &list) {
            Overflow::Offset(_) => panic!("expected overflow"),
            Overflow::Overflow { end, .. } => {
                assert!(PageListModel::pin_eql(pin(first, 1, &list), end));
            }
        }
    }

    // Upstream test: "PageList Pin wrapping crosses mixed-width pages"
    #[test]
    fn pin_wrapping_crosses_mixed_width_pages() {
        let list = mixed_width_pin_list_for_test();
        let (first, second, third) = (0, 1, 2);

        assert!(PageListModel::pin_eql(
            pin(third, 2, &list),
            list.right_wrap(pin(first, 1, &list), 7).unwrap()
        ));
        assert!(PageListModel::pin_eql(
            pin(second, 0, &list),
            list.left_wrap(pin(third, 2, &list), 6).unwrap()
        ));
        assert!(list.left_wrap(pin(first, 0, &list), 1).is_none());
        assert!(list.right_wrap(pin(third, 2, &list), 1).is_none());
    }

    // Upstream test: "PageList Pin rejects columns beyond mixed-width page bounds"
    #[test]
    fn pin_rejects_columns_beyond_mixed_width_page_bounds() {
        let list = mixed_width_pin_list_for_test();
        assert!(list.pin(1, 0).is_some());
        assert!(list.pin(2, 0).is_none());
        assert!(list.pin(3, 1).is_some());
        assert!(list.pin(3, 2).is_none());
    }

    // Upstream test: "PageList Pin rightWrap exact row multiple"
    #[test]
    fn pin_right_wrap_exact_row_multiple() {
        let list = PageListModel::init(10, 3);
        let start = list.pin(5, 0).unwrap();
        let wrapped = list.right_wrap(start, 14).unwrap();
        assert_eq!(9, wrapped.x);
        assert_eq!(1, wrapped.y);
        assert_eq!(0, wrapped.node);
    }

    // Upstream test: "PageList Pin leftWrap exact row multiple"
    #[test]
    fn pin_left_wrap_exact_row_multiple() {
        let list = PageListModel::init(10, 3);
        let start = list.pin(5, 2).unwrap();
        let wrapped = list.left_wrap(start, 15).unwrap();
        assert_eq!(0, wrapped.x);
        assert_eq!(1, wrapped.y);
        assert_eq!(0, wrapped.node);
    }

    // Upstream test: "PageList Pin rightWrap maximum distance"
    #[test]
    fn pin_right_wrap_maximum_distance() {
        let list = PageListModel::init(1, 3);
        let start = list.pin(0, 0).unwrap();
        assert!(list.right_wrap(start, usize::MAX).is_none());
    }

    // Upstream test: "PageList Pin leftWrap maximum distance"
    #[test]
    fn pin_left_wrap_maximum_distance() {
        let list = PageListModel::init(1, 3);
        let start = list.pin(0, 2).unwrap();
        assert!(list.left_wrap(start, usize::MAX).is_none());
    }

    // Extra parity checks for the serial+epoch rules (not an upstream block).
    #[test]
    fn node_serial_and_epoch_validity() {
        let mut list = PageListModel::init(2, 1);
        let index = list.create_page(2, 1);
        let serial = list.nodes[index].serial;
        assert!(list.node_is_valid(index, serial));
        assert!(!list.node_is_valid(index, serial.wrapping_add(1)));

        list.invalidate_node_layout(index);
        assert!(!list.node_is_valid(index, serial));
        let current = list.nodes[index].serial;
        assert!(list.node_is_valid(index, current));

        list.reset(2, 1);
        assert!(!list.node_is_valid(index, current));
        assert!(list.node_is_valid(0, list.nodes[0].serial));
    }
}
