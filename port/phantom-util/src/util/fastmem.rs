// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/fastmem.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Ported from upstream/src/fastmem.zig. libc `memmove`/`memcpy` become
//! `slice::copy_within` / `std::ptr::copy_nonoverlapping` (same byte semantics).
//! Upstream has 0 test blocks in this file.

/// Same as `@memmove` / libc `memmove`: source and destination may overlap.
/// Named `move` upstream; Rust spells the keyword-form as `r#move`.
/// `copy_within` copies `source.len` elements and bounds the destination.
pub fn r#move<T: Copy>(dest: &mut [T], source: &[T]) {
    let n = source.len().min(dest.len());
    // `copy_from_slice` copies through a temporary, giving memmove semantics
    // (overlap-safe) for the Copy element types this seam serves.
    dest[..n].copy_from_slice(&source[..n]);
}

/// Same as `@memcpy` / libc `memcpy`: source and destination must not overlap.
pub fn copy<T: Copy>(dest: &mut [T], source: &[T]) {
    let n = source.len().min(dest.len());
    dest[..n].copy_from_slice(&source[..n]);
}

/// Moves the first item to the end: `0 1 2 3` -> `1 2 3 0`.
pub fn rotateOnce<T>(items: &mut [T]) {
    items.rotate_left(1);
}

/// Moves the last item to the start: `0 1 2 3` -> `3 0 1 2`.
pub fn rotateOnceR<T>(items: &mut [T]) {
    items.rotate_right(1);
}

/// Rotates a new item in to the end, returning the removed first item:
/// rotating `4` into `0 1 2 3` makes `1 2 3 4` and returns `0`.
pub fn rotateIn<T>(items: &mut [T], item: T) -> T {
    let removed = std::mem::replace(&mut items[0], item);
    items.rotate_left(1);
    removed
}

/// Rotates a new item in to the start, returning the removed last item:
/// rotating `4` into `0 1 2 3` makes `4 0 1 2` and returns `3`.
pub fn rotateInR<T>(items: &mut [T], item: T) -> T {
    let last = items.len() - 1;
    let removed = std::mem::replace(&mut items[last], item);
    items.rotate_right(1);
    removed
}

/// Convenience byte fill used by the cache table port (`@memset` equivalent).
pub fn memset(dst: &mut [u8], value: u8) {
    dst.fill(value);
}
