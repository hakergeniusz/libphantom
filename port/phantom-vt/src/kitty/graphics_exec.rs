// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/kitty/graphics_exec.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Pure helpers from upstream `src/terminal/kitty/graphics_exec.zig`.
//! Command execution needs an `ImageStorage`-backed `Terminal` and animation
//! state, none of which exist as Rust seams yet; only the error encoder, which
//! operates on the already-ported `Response`, is translated here.

use crate::kitty::graphics_command::Response;

/// Upstream `EncodeableError = Image.Error || Allocator.Error`
/// (`graphics_exec.zig:1187`, `graphics_image.zig:792-804`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeableError {
    OutOfMemory,
    InsufficientData,
    InvalidData,
    DecompressionFailed,
    FilePathTooLong,
    TemporaryFileNotInTempDir,
    TemporaryFileNotNamedCorrectly,
    UnsupportedFormat,
    UnsupportedMedium,
    UnsupportedDepth,
    DimensionsRequired,
    DimensionsTooLarge,
}

/// Upstream `encodeError` (`graphics_exec.zig:1189-1205`). The message strings
/// are protocol-visible and are copied verbatim.
pub fn encode_error(r: &mut Response, err: EncodeableError) {
    r.message = match err {
        EncodeableError::OutOfMemory => "ENOMEM: out of memory",
        EncodeableError::InsufficientData => "ENODATA: insufficient data",
        EncodeableError::InvalidData => "EINVAL: invalid data",
        EncodeableError::DecompressionFailed => "EINVAL: decompression failed",
        EncodeableError::FilePathTooLong => "EINVAL: file path too long",
        EncodeableError::TemporaryFileNotInTempDir => "EINVAL: temporary file not in temp dir",
        EncodeableError::TemporaryFileNotNamedCorrectly => {
            "EINVAL: temporary file not named correctly"
        }
        EncodeableError::UnsupportedFormat => "EINVAL: unsupported format",
        EncodeableError::UnsupportedMedium => "EINVAL: unsupported medium",
        EncodeableError::UnsupportedDepth => "EINVAL: unsupported pixel depth",
        EncodeableError::DimensionsRequired => "EINVAL: dimensions required",
        EncodeableError::DimensionsTooLarge => "EINVAL: dimensions too large",
    }
    .to_string();
}

#[cfg(test)]
mod tests {
    use super::*;

    // Extra parity check for the literal error strings upstream `encodeError`
    // writes into a Response. No standalone upstream test block exercises it:
    // every graphics_exec test first builds a live Terminal.
    #[test]
    fn encode_error_writes_upstream_messages() {
        let cases = [
            (EncodeableError::OutOfMemory, "ENOMEM: out of memory"),
            (EncodeableError::InsufficientData, "ENODATA: insufficient data"),
            (EncodeableError::InvalidData, "EINVAL: invalid data"),
            (
                EncodeableError::DecompressionFailed,
                "EINVAL: decompression failed",
            ),
            (
                EncodeableError::FilePathTooLong,
                "EINVAL: file path too long",
            ),
            (
                EncodeableError::TemporaryFileNotInTempDir,
                "EINVAL: temporary file not in temp dir",
            ),
            (
                EncodeableError::TemporaryFileNotNamedCorrectly,
                "EINVAL: temporary file not named correctly",
            ),
            (
                EncodeableError::UnsupportedFormat,
                "EINVAL: unsupported format",
            ),
            (
                EncodeableError::UnsupportedMedium,
                "EINVAL: unsupported medium",
            ),
            (
                EncodeableError::UnsupportedDepth,
                "EINVAL: unsupported pixel depth",
            ),
            (
                EncodeableError::DimensionsRequired,
                "EINVAL: dimensions required",
            ),
            (
                EncodeableError::DimensionsTooLarge,
                "EINVAL: dimensions too large",
            ),
        ];
        for (err, message) in cases {
            let mut response = Response::new();
            encode_error(&mut response, err);
            assert_eq!(message, response.message);
            assert!(!response.ok());
        }
    }
}
