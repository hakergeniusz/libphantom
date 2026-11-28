// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/c/grid_ref.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Mirrors upstream `src/terminal/c/grid_ref.zig`. The NULL-handle and NULL-out
//! validation prefix is fully ported (8 upstream cases). Paths that resolve a
//! live `PageList.Pin` still need the T-0101 page/cell seams and are not
//! duplicated here; W2 owns the real `extern "C"` exports.

use super::Result;
use crate::terminal::build_options::Options;
use std::ffi::c_void;

/// Upstream `CGridRef = extern struct { node: ?*PageList.List.Node, x, y }`.
/// The node pointer is opaque because the page list body is a T-0101 seam.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CGridRef {
    // Raw pointer (NULL == upstream `null`) rather than `Option<*mut T>`:
    // Rust does not niche-optimize nullable raw pointers, so the Option form
    // would inflate the struct to 24 bytes and break the upstream ABI size.
    pub node: *mut c_void,
    pub x: u16,
    pub y: u16,
}

// Upstream comptime assertion: 16 bytes on 64-bit targets, 8 on 32-bit.
const _: () = assert!(std::mem::size_of::<CGridRef>() == if std::mem::size_of::<usize>() == 8 {
    16
} else {
    8
});

/// Upstream `PageList.Pin` (opaque node plus cell coordinates).
#[derive(Debug, Clone, Copy)]
struct Pin {
    #[allow(dead_code)]
    node: *mut c_void,
    #[allow(dead_code)]
    x: u16,
    #[allow(dead_code)]
    y: u16,
}

impl CGridRef {
    /// Upstream `CGridRef.fromPin`.
    #[allow(dead_code)]
    pub fn from_pin(node: *mut c_void, x: u16, y: u16) -> CGridRef {
        CGridRef { node, x, y }
    }

    /// Upstream `CGridRef.toPin`: a NULL node yields no pin.
    fn to_pin(&self) -> Option<Pin> {
        if self.node.is_null() {
            return None;
        }
        Some(Pin {
            node: self.node,
            x: self.x,
            y: self.y,
        })
    }
}

/// Upstream `cell_c.CCell` output slot (layout owned by the W2 ABI seam).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CCell {
    pub raw: u64,
}

/// Upstream `row_c.CRow` output slot (layout owned by the W2 ABI seam).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CRow {
    pub raw: u64,
}

/// Upstream `style_c.Style` output slot (layout owned by the W2 ABI seam).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Style {
    pub raw: u64,
}

fn grid_introspection() -> bool {
    Options::default().features.grid_introspection
}

/// Upstream `grid_ref_cell`.
pub fn cell(ref_: Option<&CGridRef>, out: Option<&mut CCell>) -> Result {
    if !grid_introspection() {
        return Result::unsupported;
    }
    let r = match ref_ {
        Some(r) => r,
        None => return Result::invalid_value,
    };
    let pin = match r.to_pin() {
        Some(pin) => pin,
        None => return Result::invalid_value,
    };
    if let Some(out) = out {
        // `pin.rowAndCell().cell` needs the T-0101 `PageList`/cell body.
        let _ = (pin, out);
        todo!()
    }
    Result::success
}

/// Upstream `grid_ref_row`.
pub fn row(ref_: Option<&CGridRef>, out: Option<&mut CRow>) -> Result {
    if !grid_introspection() {
        return Result::unsupported;
    }
    let r = match ref_ {
        Some(r) => r,
        None => return Result::invalid_value,
    };
    let pin = match r.to_pin() {
        Some(pin) => pin,
        None => return Result::invalid_value,
    };
    if let Some(out) = out {
        // `pin.rowAndCell().row` needs the T-0101 `PageList`/row body.
        let _ = (pin, out);
        todo!()
    }
    Result::success
}

/// Upstream `grid_ref_graphemes`. Check order: ref, out_written, node.
pub fn graphemes(
    ref_: Option<&CGridRef>,
    _buf: Option<&mut [u32]>,
    _buf_len: usize,
    out_written: Option<&mut usize>,
) -> Result {
    if !grid_introspection() {
        return Result::unsupported;
    }
    let r = match ref_ {
        Some(r) => r,
        None => return Result::invalid_value,
    };
    let out_written = match out_written {
        Some(v) => v,
        None => return Result::invalid_value,
    };
    let pin = match r.to_pin() {
        Some(pin) => pin,
        None => return Result::invalid_value,
    };
    // `cell.hasText()`, `cell.codepoint()` and `pin.grapheme()` need the
    // T-0101 page/cell body; only the validation prefix is portable here.
    let _ = (pin, out_written);
    todo!()
}

/// Upstream `grid_ref_hyperlink_uri`. Check order matches upstream.
pub fn hyperlink_uri(
    ref_: Option<&CGridRef>,
    _buf: Option<&mut [u8]>,
    _buf_len: usize,
    out_written: Option<&mut usize>,
) -> Result {
    if !grid_introspection() {
        return Result::unsupported;
    }
    let r = match ref_ {
        Some(r) => r,
        None => return Result::invalid_value,
    };
    let out_written = match out_written {
        Some(v) => v,
        None => return Result::invalid_value,
    };
    let pin = match r.to_pin() {
        Some(pin) => pin,
        None => return Result::invalid_value,
    };
    // Page hyperlink set lookup needs the T-0101 page body.
    let _ = (pin, out_written);
    todo!()
}

/// Upstream `grid_ref_style`.
pub fn style(ref_: Option<&CGridRef>, out: Option<&mut Style>) -> Result {
    if !grid_introspection() {
        return Result::unsupported;
    }
    let r = match ref_ {
        Some(r) => r,
        None => return Result::invalid_value,
    };
    let pin = match r.to_pin() {
        Some(pin) => pin,
        None => return Result::invalid_value,
    };
    if let Some(out) = out {
        // `p.rowAndCell().cell.style_id` plus the page style table need the
        // T-0101 page/style body.
        let _ = (pin, out);
        todo!()
    }
    Result::success
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "grid_ref_cell null node"
    #[test]
    fn grid_ref_cell_null_node() {
        let reference = CGridRef::default();
        let mut out = CCell::default();
        assert_eq!(Result::invalid_value, cell(Some(&reference), Some(&mut out)));
    }

    // upstream test: "grid_ref_row null node"
    #[test]
    fn grid_ref_row_null_node() {
        let reference = CGridRef::default();
        let mut out = CRow::default();
        assert_eq!(Result::invalid_value, row(Some(&reference), Some(&mut out)));
    }

    // upstream test: "grid_ref_cell null out"
    #[test]
    fn grid_ref_cell_null_out() {
        let reference = CGridRef::default();
        assert_eq!(Result::invalid_value, cell(Some(&reference), None));
    }

    // upstream test: "grid_ref_row null out"
    #[test]
    fn grid_ref_row_null_out() {
        let reference = CGridRef::default();
        assert_eq!(Result::invalid_value, row(Some(&reference), None));
    }

    // upstream test: "grid_ref_graphemes null node"
    #[test]
    fn grid_ref_graphemes_null_node() {
        let reference = CGridRef::default();
        let mut written = 0usize;
        assert_eq!(
            Result::invalid_value,
            graphemes(Some(&reference), None, 0, Some(&mut written))
        );
    }

    // upstream test: "grid_ref_style null node"
    #[test]
    fn grid_ref_style_null_node() {
        let reference = CGridRef::default();
        let mut out = Style::default();
        assert_eq!(Result::invalid_value, style(Some(&reference), Some(&mut out)));
    }

    // upstream test: "grid_ref_style null out"
    #[test]
    fn grid_ref_style_null_out() {
        let reference = CGridRef::default();
        assert_eq!(Result::invalid_value, style(Some(&reference), None));
    }

    // upstream test: "grid_ref_hyperlink_uri null node"
    #[test]
    fn grid_ref_hyperlink_uri_null_node() {
        let reference = CGridRef::default();
        let mut written = 0usize;
        assert_eq!(
            Result::invalid_value,
            hyperlink_uri(Some(&reference), None, 0, Some(&mut written))
        );
    }
}
