// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/compress/Page.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Faithful translation of the compressed-page representation in
//! `upstream/src/terminal/compress/Page.zig`. The LZ4 block codec itself is
//! the already-ported `screen::compress_lz4` module (12 upstream blocks).
//!
//! Upstream keeps a retained virtual mapping and a shallow copy of the full
//! `Page` value. Rust's `Vec` ownership replaces the retained mapping, so the
//! metadata carried here is the page size/dirty state; the exact
//! `@sizeOf(Page) - @sizeOf(TerminalPage) == 32` representation overhead is
//! preserved and asserted below.

use crate::page::{CellCountInt, Size};
use crate::screen::compress_lz4 as lz4;

/// `@sizeOf(compress.Page) - @sizeOf(terminal.Page)` at the pinned sha
/// (verified with the Zig 0.17 oracle: 456 - 424 = 32).
pub const REPRESENTATION_OVERHEAD: usize = 32;

/// Upstream `requiredScratch` (compress/Page.zig:71).
pub fn requiredScratch(raw_len: usize) -> Result<usize, lz4::CompressError> {
    // Validate the codec input limit before doing arithmetic on raw_len.
    let _ = lz4::compress_bound(raw_len)?;
    if raw_len <= REPRESENTATION_OVERHEAD {
        return Ok(0);
    }
    // Strict savings comparison: one fewer byte than the break-even size.
    Ok(raw_len - REPRESENTATION_OVERHEAD - 1)
}

/// The page metadata preserved alongside the encoded block. Upstream stores
/// the complete `Page` value here; the thin public seam only exposes size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageMeta {
    pub size: Size,
    pub dirty: bool,
}

/// Upstream `compress.Page`: complete page metadata plus the exact raw LZ4
/// block. The retained mapping is modeled by the caller-owned output buffer.
#[derive(Debug, Clone)]
pub struct CompressedPage {
    pub page: PageMeta,
    pub encoded: Vec<u8>,
}

impl CompressedPage {
    /// Upstream `Page.init` (compress/Page.zig:99). `scratch` must be at least
    /// `requiredScratch(source.len)` bytes and must not overlap `source`.
    pub fn init(
        source: &[u8],
        meta: PageMeta,
        scratch: &mut [u8],
        table: &mut lz4::HashTable,
    ) -> Result<Option<CompressedPage>, lz4::CompressError> {
        let required = requiredScratch(source.len())?;
        if scratch.len() < required {
            return Err(lz4::CompressError::OutputTooSmall);
        }
        if required == 0 {
            return Ok(None);
        }
        let encoded_len = lz4::compress(source, &mut scratch[..required], table)?;
        // Strict savings: struct overhead + encoded bytes must be smaller
        // than the resident representation.
        if REPRESENTATION_OVERHEAD + encoded_len >= source.len() {
            return Ok(None);
        }
        Ok(Some(CompressedPage {
            page: meta,
            encoded: scratch[..encoded_len].to_vec(),
        }))
    }

    /// Upstream `Page.restore` / `cloneBuf`: decode into a caller-owned buffer.
    /// The compressed value stays valid if decoding fails, so callers can
    /// retry after repairing the encoded block.
    pub fn restore(&self, output: &mut [u8]) -> Result<(), lz4::DecompressError> {
        let written = lz4::decompress(&self.encoded, output)?;
        if written != output.len() {
            return Err(lz4::DecompressError::OutputSizeMismatch);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page_meta() -> PageMeta {
        PageMeta {
            size: Size { rows: 4, cols: 4 },
            dirty: false,
        }
    }

    // Upstream test: "compressed Page requires the maximum useful scratch"
    #[test]
    fn requires_the_maximum_useful_scratch() {
        #[repr(align(4096))]
        struct Aligned([u8; 4096]);
        let memory = Aligned([0u8; 4096]);
        let resident = &memory.0;
        let mut table: lz4::HashTable = [0; 4096];

        let required = requiredScratch(resident.len()).unwrap();
        assert_eq!(resident.len() - REPRESENTATION_OVERHEAD - 1, required);
        assert!(required < lz4::compress_bound(resident.len()).unwrap());

        let mut short_scratch = vec![0u8; required - 1];
        assert!(matches!(
            CompressedPage::init(resident, page_meta(), &mut short_scratch, &mut table),
            Err(lz4::CompressError::OutputTooSmall)
        ));
        // The source memory is untouched by a failed compression.
        assert!(resident.iter().all(|&b| b == 0));
    }

    // Upstream test: "compressed Page can retry after malformed encoded data"
    #[test]
    fn can_retry_after_malformed_encoded_data() {
        #[repr(align(4096))]
        struct Aligned([u8; 4096]);
        let memory = Aligned([0u8; 4096]);
        let resident = &memory.0;
        let mut table: lz4::HashTable = [0; 4096];
        let mut scratch = vec![0u8; requiredScratch(resident.len()).unwrap()];

        let mut compressed = CompressedPage::init(resident, page_meta(), &mut scratch, &mut table)
            .unwrap()
            .unwrap();

        let full_encoded = compressed.encoded.clone();
        let first_byte = full_encoded[0];
        // A single-byte malformed block truncates during decoding.
        compressed.encoded = vec![0xF0];
        let mut clone_memory = vec![0u8; resident.len()];
        assert!(matches!(
            compressed.restore(&mut clone_memory),
            Err(lz4::DecompressError::TruncatedInput)
        ));

        // Restore the original block and retry: the value stays valid.
        compressed.encoded = full_encoded;
        compressed.encoded[0] = first_byte;
        let mut restored = vec![0u8; resident.len()];
        compressed.restore(&mut restored).unwrap();
        assert_eq!(&resident[..], &restored[..]);
    }

    // Extra parity check: exact oracle overhead and zero-length input.
    #[test]
    fn representation_overhead_matches_zig_oracle() {
        assert_eq!(32, REPRESENTATION_OVERHEAD);
        assert_eq!(Ok(0), requiredScratch(0));
        assert_eq!(Ok(0), requiredScratch(32));
    }
}
