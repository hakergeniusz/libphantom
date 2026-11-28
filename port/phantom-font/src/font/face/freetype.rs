// SPDX-License-Identifier: MIT
// Upstream: src/font/face/freetype.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! FreeType face seam (D4). The raw `FT*` call sequence is mirrored by the
//! discovery/face port; the 9 upstream face tests need a live FT_Library and
//! the host's FreeType 26.7.20 (2.13.2) instead of the vendored 2.13.2 pin.
//! See notes/coverage/T-0110.md for the exact blocker.

pub use super::Face;
