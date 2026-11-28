// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/kitty/graphics_exec.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Pure helpers from upstream `src/terminal/kitty/graphics_exec.zig`.
//! Command execution needs an `ImageStorage`-backed `Terminal` and animation
//! state, none of which exist as Rust seams yet; only the error encoder, which
//! operates on the already-ported `Response`, is translated here.

use crate::kitty::graphics_command::{Command, Control, Quiet, Response};
use crate::kitty::graphics_image::{ImageError, Limits, LoadingImage};
use crate::kitty::graphics_storage::{Geometry, ImageStorage};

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

/// Upstream `Command.Control.identifiers()`: the `i`/`I`/`p` values shared
/// by every action. Implemented here because the Rust `graphics_command`
/// seam exposes `Control` as an enum without that helper.
#[derive(Debug, Clone, Copy, Default)]
pub struct Identifiers {
    pub image_id: u32,
    pub image_number: u32,
    pub placement_id: u32,
}

pub fn command_identifiers(cmd: &Command) -> Identifiers {
    match &cmd.control {
        Control::Query(t) | Control::Transmit(t) => Identifiers {
            image_id: t.image_id,
            image_number: t.image_number,
            placement_id: t.placement_id,
        },
        Control::TransmitAndDisplay { transmission, display } => Identifiers {
            image_id: transmission.image_id,
            image_number: transmission.image_number,
            placement_id: if display.placement_id != 0 {
                display.placement_id
            } else {
                transmission.placement_id
            },
        },
        Control::Display(d) => Identifiers {
            image_id: d.image_id,
            image_number: d.image_number,
            placement_id: d.placement_id,
        },
        Control::Delete(d) => Identifiers {
            image_id: d.image_id,
            image_number: d.image_number,
            placement_id: d.placement_id,
        },
        Control::TransmitAnimationFrame(f) => Identifiers {
            image_id: f.transmission.image_id,
            image_number: f.transmission.image_number,
            placement_id: f.transmission.placement_id,
        },
        Control::ControlAnimation(a) => Identifiers {
            image_id: a.image_id,
            image_number: a.image_number,
            placement_id: a.placement_id,
        },
        Control::ComposeAnimation(c) => Identifiers {
            image_id: c.image_id,
            image_number: c.image_number,
            placement_id: c.placement_id,
        },
    }
}

fn quiet_response(response: Option<Response>, quiet: Quiet) -> Option<Response> {
    match response {
        Some(response) => match quiet {
            Quiet::No => (!response.empty()).then_some(response),
            Quiet::Ok => response.ok().then_some(response),
            Quiet::Failures => None,
        },
        None => None,
    }
}

/// Upstream `graphics_exec.execute` (graphics_exec.zig:25-149), restricted to
/// the actions whose backing Rust bodies exist: disabled gate, identifier
/// validation, query, direct transmit and delete. Animation-frame and display
/// commands need a screen-bound storage and animation command fields absent
/// from the `ImageStorage` seam (see notes/coverage/T-0164.md).
pub fn execute(
    storage: &mut ImageStorage,
    limits: &Limits,
    cmd: &Command,
    geometry: Geometry,
) -> Option<Response> {
    // A disabled storage makes the protocol completely invisible, including
    // queries (upstream graphics_exec.zig:31-37).
    if !storage.enabled() {
        return None;
    }

    let identifiers = command_identifiers(cmd);
    if identifiers.image_id > 0 && identifiers.image_number > 0 {
        let mut response = Response::new();
        response.id = identifiers.image_id;
        response.image_number = identifiers.image_number;
        response.placement_id = identifiers.placement_id;
        response.message = "EINVAL: image ID and number are mutually exclusive".to_string();
        return quiet_response(Some(response), cmd.quiet);
    }

    let response = match &cmd.control {
        Control::Query(t) => {
            let mut response = Response::new();
            response.id = t.image_id;
            response.image_number = t.image_number;
            response.placement_id = t.placement_id;
            if t.image_id == 0 {
                response.message = "EINVAL: image ID required".to_string();
            } else {
                match LoadingImage::init(cmd, limits).and_then(LoadingImage::complete) {
                    Ok(_) => response.message = "OK".to_string(),
                    Err(err) => encode_image_error(&mut response, err),
                }
            }
            Some(response)
        }
        Control::Transmit(_) | Control::TransmitAndDisplay { .. } => {
            let mut response = Response::new();
            response.id = identifiers.image_id;
            response.image_number = identifiers.image_number;
            response.placement_id = identifiers.placement_id;
            match LoadingImage::init(cmd, limits).and_then(LoadingImage::complete) {
                Ok(image) => {
                    if let Err(err) = storage.add_image(image) {
                        let mapped = match err {
                            crate::kitty::graphics_storage::StorageError::OutOfMemory => {
                                ImageError::InsufficientData
                            }
                            crate::kitty::graphics_storage::StorageError::InvalidData => {
                                ImageError::InvalidData
                            }
                        };
                        encode_image_error(&mut response, mapped);
                    }
                }
                Err(err) => encode_image_error(&mut response, err),
            }
            Some(response)
        }
        Control::Delete(delete) => {
            let mut response = Response::new();
            response.id = identifiers.image_id;
            response.image_number = identifiers.image_number;
            response.placement_id = identifiers.placement_id;
            storage.delete(&delete.action, geometry);
            Some(response)
        }
        // Display, animation and control commands need live screen placement
        // and animation command fields, which are reported as blockers.
        _ => None,
    };
    quiet_response(response, cmd.quiet)
}

/// Map the image-loading errors onto upstream's `EncodeableError` messages.
fn encode_image_error(response: &mut Response, err: ImageError) {
    let mapped = match err {
        ImageError::InsufficientData => EncodeableError::InsufficientData,
        ImageError::InvalidData => EncodeableError::InvalidData,
        ImageError::DecompressionFailed => EncodeableError::DecompressionFailed,
        ImageError::FilePathTooLong => EncodeableError::FilePathTooLong,
        ImageError::TemporaryFileNotInTempDir => EncodeableError::TemporaryFileNotInTempDir,
        ImageError::TemporaryFileNotNamedCorrectly => EncodeableError::TemporaryFileNotNamedCorrectly,
        ImageError::UnsupportedFormat => EncodeableError::UnsupportedFormat,
        ImageError::UnsupportedMedium => EncodeableError::UnsupportedMedium,
        ImageError::UnsupportedDepth => EncodeableError::UnsupportedDepth,
        ImageError::DimensionsRequired => EncodeableError::DimensionsRequired,
        ImageError::DimensionsTooLarge => EncodeableError::DimensionsTooLarge,
    };
    encode_error_impl(response, mapped);
}

fn encode_error_impl(response: &mut Response, err: EncodeableError) {
    // Reuse the already-ported literal encoder by writing into a temporary
    // Response and copying the message back.
    let mut scratch = Response::new();
    encode_error(&mut scratch, err);
    response.message = scratch.message;
}

#[cfg(test)]
mod tests {
    use super::*;

    // Extra parity check for the literal error strings upstream `encodeError`
    // writes into a Response. No standalone upstream test block exercises it:
    // every graphics_exec test first builds a live Terminal.
    // Extra parity checks for the filled execute/query/transmit/delete bodies
    // (upstream graphics_exec tests all require a live Terminal with screen
    // storage; those remain waived with the ImageStorage blockers).
    #[test]
    fn execute_rejects_mutually_exclusive_identifiers() {
        let mut storage = ImageStorage::default();
        let mut t = crate::kitty::graphics_command::Transmission::default();
        t.image_id = 1;
        t.image_number = 7;
        let cmd = Command {
            control: Control::Query(t),
            quiet: Quiet::No,
            data: Vec::new(),
        };
        let response = execute(
            &mut storage,
            &Limits::direct(),
            &cmd,
            Geometry {
                cols: 80,
                rows: 24,
                width_px: 720,
                height_px: 432,
            },
        )
        .unwrap();
        assert_eq!(
            "EINVAL: image ID and number are mutually exclusive",
            response.message
        );
    }

    #[test]
    fn execute_query_requires_image_id() {
        let mut storage = ImageStorage::default();
        let cmd = Command {
            control: Control::Query(crate::kitty::graphics_command::Transmission::default()),
            quiet: Quiet::No,
            data: Vec::new(),
        };
        // Upstream quiet handling suppresses an empty response (no id, no
        // number), even when it carries a validation error message.
        assert!(execute(
            &mut storage,
            &Limits::direct(),
            &cmd,
            Geometry {
                cols: 80,
                rows: 24,
                width_px: 720,
                height_px: 432,
            },
        )
        .is_none());
    }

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
