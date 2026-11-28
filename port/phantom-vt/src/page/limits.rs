// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/PageList.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Runtime-configurable byte and line limits for paged storage.
//!
//! Faithful translation of the `Limits`/`Limits.Limit` structs in
//! `upstream/src/terminal/PageList.zig` (`const Limits = struct { ... }` near
//! line 7803). Upstream builds these in two steps: `Limits.init(cols, rows)`
//! fills the minimums, then `Limits.set(key, value)` fills the explicit
//! maximums. The equivalent construction here takes the two explicit values
//! directly from `PageListOptions`; the minimums remain zero until the
//! `Page.layout`-derived `minMaxSize`/`minMaxLines` bodies land with the full
//! PageList card (D2). The T-143 Screen initialization block only asserts the
//! explicit values, which are ported 1:1 (`null` maps to `usize::MAX`).

/// One limit: an explicit maximum plus the minimum valid maximum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limit {
    /// The user-specified maximum, or `usize::MAX` when unlimited.
    pub explicit: usize,
    /// The smallest valid maximum for the current page geometry.
    ///
    /// Upstream derives this from `Page.layout` via `minMaxSize`/`minMaxLines`.
    /// The full layout arithmetic now lives in `page::layout` (T-0160), but
    /// the frozen `page::Capacity` seam still cannot feed per-page metadata
    /// into the limit minimums, so this incrementally ported form keeps the
    /// field at zero. `max()` remains correct for the explicit-only cases
    /// exercised by this batch.
    pub min: usize,
}

impl Limit {
    /// Upstream `Limits.max(key)`: effective maximum is `max(explicit, min)`.
    pub fn max(self) -> usize {
        self.explicit.max(self.min)
    }
}

/// The byte and line limits of a `PageList`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub bytes: Limit,
    pub lines: Limit,
}

impl Limits {
    /// Combine upstream's `Limits.init(cols, rows)` + `Limits.set(.bytes, ...)` +
    /// `Limits.set(.lines, ...)` for the initialization path only.
    ///
    /// `None` means unlimited, exactly as upstream's `value orelse maxInt(usize)`.
    pub fn from_explicit(max_size: Option<usize>, max_lines: Option<usize>) -> Limits {
        Limits {
            bytes: Limit { explicit: max_size.unwrap_or(usize::MAX), min: 0 },
            lines: Limit { explicit: max_lines.unwrap_or(usize::MAX), min: 0 },
        }
    }
}
