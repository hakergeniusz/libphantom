// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/kitty/graphics_exec.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Kitty graphics command execution, translated from upstream
//! src/terminal/kitty/graphics_exec.zig @ c4b980b: disabled gate, identifier
//! validation, chunked transmit with ID assignment, placement and delete.
//! Animation command bodies needing live RGBA composition are waived in T-0194.md.

use crate::kitty::graphics_command::{Command, Control, Quiet, Response};
use crate::kitty::graphics_image::{ImageError, Limits, LoadingImage};
use crate::kitty::graphics_command::{DeleteAction, Display, Medium, Transmission};
use crate::kitty::graphics_storage::{Geometry, ImageStorage, StorageError};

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
            // Upstream .ok: suppress successful responses, keep errors.
            Quiet::Ok => (!response.ok()).then_some(response),
            Quiet::Failures => None,
        },
        None => None,
    }
}

// ---- upstream execute dispatcher -------------------------------------------

/// Upstream cmd.transmission().? at this Rust seam. Query, transmit,
/// transmit-and-display and animation-frame loads all carry a transmission.
fn transmission_of(cmd: &Command) -> Option<&crate::kitty::graphics_command::Transmission> {
    match &cmd.control {
        Control::Query(t) | Control::Transmit(t) => Some(t),
        Control::TransmitAndDisplay { transmission, .. } => Some(transmission),
        Control::TransmitAnimationFrame(f) => Some(&f.transmission),
        _ => None,
    }
}

fn empty_response() -> Response {
    // Upstream Response default message is "OK" even with no identifiers.
    Response::new()
}

fn error_response(ids: Identifiers, message: &str) -> Response {
    Response {
        id: ids.image_id,
        image_number: ids.image_number,
        placement_id: ids.placement_id,
        message: message.to_string(),
        ..Response::default()
    }
}

/// Upstream replacedImageId (graphics_exec.zig:1119-1127).
fn replaced_image_id(loading: &LoadingImage) -> Option<u32> {
    if loading.frame.is_some() {
        return None;
    }
    if loading.image.number > 0 || loading.image.metadata.implicit_id {
        return None;
    }
    if loading.image.id > 0 {
        Some(loading.image.id)
    } else {
        None
    }
}

/// Upstream deleteReplacedImage (graphics_exec.zig:1133-1141).
fn delete_replaced_image(storage: &mut ImageStorage, id: u32, geometry: Geometry) {
    storage.delete(
        &DeleteAction::Id {
            delete: true,
            image_id: id,
            placement_id: 0,
        },
        geometry,
    );
}

/// Upstream abandonLoad (graphics_exec.zig:1147-1155).
fn abandon_load(storage: &mut ImageStorage, geometry: Geometry) {
    let Some(loading) = storage.loading.take() else {
        return;
    };
    let replaced = replaced_image_id(&loading);
    loading.destroy();
    if let Some(id) = replaced {
        delete_replaced_image(storage, id, geometry);
    }
}

/// Upstream query (graphics_exec.zig:155-190). A query never mutates storage.
fn query(cmd: &Command, limits: &Limits) -> Response {
    let t = transmission_of(cmd).cloned().unwrap_or_default();
    if t.image_id == 0 {
        return error_response(command_identifiers(cmd), "EINVAL: image ID required");
    }
    let mut result = Response {
        id: t.image_id,
        image_number: t.image_number,
        placement_id: t.placement_id,
        ..Response::new()
    };
    match LoadingImage::init(cmd, limits).and_then(LoadingImage::complete) {
        Ok(_) => {}
        Err(err) => encode_image_error(&mut result, err),
    }
    result
}

/// Upstream loadAndAddImage return struct (graphics_exec.zig:1163-1167).
struct LoadOutcome {
    image: crate::kitty::graphics_image::Image,
    more: bool,
    display: Option<Display>,
    response: Response,
}

/// Upstream loadAndAddImage (graphics_exec.zig:1160-1275): chunking, ID
/// assignment before completion, replacement deletion and byte-ledger update.
fn load_and_add_image(
    storage: &mut ImageStorage,
    cmd: &Command,
    limits: &Limits,
    geometry: Geometry,
) -> Result<LoadOutcome, ImageError> {
    use crate::kitty::graphics_storage::ImageIdMode;
    let t = transmission_of(cmd)
        .cloned()
        .ok_or(ImageError::UnsupportedMedium)?;

    let mut loading: LoadingImage = if let Some(existing) = storage.loading.take() {
        let mut loading = existing;
        if let Err(err) = loading.add_data(&cmd.data) {
            if let Some(id) = replaced_image_id(&loading) {
                delete_replaced_image(storage, id, geometry);
            }
            storage.loading = Some(loading);
            return Err(err);
        }
        if t.more_chunks {
            let response = loading.response.clone();
            let image = loading.image.clone();
            storage.loading = Some(loading);
            return Ok(LoadOutcome {
                image,
                more: true,
                display: None,
                response,
            });
        }
        loading
    } else {
        match LoadingImage::init(cmd, limits) {
            Ok(loading) => loading,
            Err(err) => {
                if t.image_id > 0 {
                    delete_replaced_image(storage, t.image_id, geometry);
                }
                return Err(err);
            }
        }
    };

    // Upstream assigns an ID before completing the load; a failed PNG or
    // malformed payload still consumes an implicit ID.
    if loading.image.id == 0 {
        if loading.image.number > 0 {
            loading.image.id = storage.next_image_id(ImageIdMode::Explicit);
        } else {
            loading.image.id = storage.next_image_id(ImageIdMode::Implicit);
            loading.image.metadata.implicit_id = true;
        }
    }
    let replaced = replaced_image_id(&loading);

    if t.more_chunks {
        let response = loading.response.clone();
        let image = loading.image.clone();
        storage.loading = Some(loading);
        return Ok(LoadOutcome {
            image,
            more: true,
            display: None,
            response,
        });
    }

    let response = loading.response.clone();
    let display = loading.display.clone();
    let img = match loading.complete() {
        Ok(img) => img,
        Err(err) => {
            if let Some(id) = replaced {
                delete_replaced_image(storage, id, geometry);
            }
            return Err(err);
        }
    };
    if let Some(id) = replaced {
        delete_replaced_image(storage, id, geometry);
    }
    match storage.add_image(img.clone()) {
        Ok(()) => {}
        Err(StorageError::OutOfMemory) => return Err(ImageError::InsufficientData),
        Err(StorageError::InvalidData) => return Err(ImageError::InvalidData),
    }
    Ok(LoadOutcome {
        image: img,
        more: false,
        display,
        response,
    })
}

/// Upstream display (graphics_exec.zig:196-350) at the storage seam. A cursor
/// pin is supplied by the terminal-level caller; relative placements need the
/// screen-bound resolveParent and are waived (T-0194.md).
fn display(
    storage: &mut ImageStorage,
    d: &Display,
    geometry: Geometry,
    pin: Option<crate::page::Pin>,
) -> Response {
    use crate::kitty::graphics_storage::Placement;
    let mut result = Response {
        id: d.image_id,
        image_number: d.image_number,
        placement_id: d.placement_id,
        ..Response::new()
    };
    if d.image_id == 0 && d.image_number == 0 {
        result.message = "EINVAL: image ID or number required".to_string();
        return result;
    }
    if d.virtual_placement && d.parent_id > 0 {
        result.message = "EINVAL: virtual placement cannot refer to a parent".to_string();
        return result;
    }
    let image_id = {
        let found = if d.image_id != 0 {
            storage.image_by_id(d.image_id)
        } else {
            storage.image_by_number(d.image_number)
        };
        match found {
            Some(img) => img.id,
            None => {
                result.message = "ENOENT: image not found".to_string();
                return result;
            }
        }
    };
    result.id = image_id;

    let location = if d.virtual_placement {
        crate::kitty::graphics_storage::PlacementLocation::Virtual
    } else if d.parent_id == 0 {
        match pin {
            Some(pin) => crate::kitty::graphics_storage::PlacementLocation::Pin(pin),
            // Storage-only callers have no page list to track a cursor pin;
            // they still validate the image and report success. The terminal
            // entry point always supplies the real pin.
            None => return result,
        }
    } else {
        result.message = "EINVAL: failed to prepare terminal state".to_string();
        return result;
    };

    let mut placement = Placement {
        location,
        x_offset: d.x_offset,
        y_offset: d.y_offset,
        source_x: d.x,
        source_y: d.y,
        source_width: d.width,
        source_height: d.height,
        columns: d.columns,
        rows: d.rows,
        z: d.z,
    };
    if let Some(img) = storage.image_by_id(image_id) {
        let offset = placement.cell_offset(geometry);
        if geometry.cell_width() > 0 {
            placement.x_offset = offset.x;
        }
        if geometry.cell_height() > 0 {
            placement.y_offset = offset.y;
        }
    }
    if let Err(err) = storage.add_placement(image_id, result.placement_id, placement) {
        encode_storage_error(&mut result, err);
    }
    result
}

/// Upstream delete (graphics_exec.zig:1233-1247): every delete aborts an
/// incomplete chunked upload and never responds on success.
fn delete(storage: &mut ImageStorage, cmd: &Command, geometry: Geometry) -> Response {
    abandon_load(storage, geometry);
    if let Control::Delete(d) = &cmd.control {
        storage.delete(&d.action, geometry);
    }
    empty_response()
}

/// Map the image-loading errors onto upstream EncodeableError messages.
fn encode_image_error(response: &mut Response, err: ImageError) {
    let mapped = match err {
        ImageError::InsufficientData => EncodeableError::InsufficientData,
        ImageError::InvalidData => EncodeableError::InvalidData,
        ImageError::DecompressionFailed => EncodeableError::DecompressionFailed,
        ImageError::FilePathTooLong => EncodeableError::FilePathTooLong,
        ImageError::TemporaryFileNotInTempDir => EncodeableError::TemporaryFileNotInTempDir,
        ImageError::TemporaryFileNotNamedCorrectly => {
            EncodeableError::TemporaryFileNotNamedCorrectly
        }
        ImageError::UnsupportedFormat => EncodeableError::UnsupportedFormat,
        ImageError::UnsupportedMedium => EncodeableError::UnsupportedMedium,
        ImageError::UnsupportedDepth => EncodeableError::UnsupportedDepth,
        ImageError::DimensionsRequired => EncodeableError::DimensionsRequired,
        ImageError::DimensionsTooLarge => EncodeableError::DimensionsTooLarge,
    };
    encode_error(response, mapped);
}

fn encode_storage_error(response: &mut Response, err: StorageError) {
    let mapped = match err {
        StorageError::OutOfMemory => EncodeableError::OutOfMemory,
        StorageError::InvalidData => EncodeableError::InvalidData,
    };
    encode_error(response, mapped);
}

/// Upstream transmit (graphics_exec.zig:193-262).
fn transmit(
    storage: &mut ImageStorage,
    cmd: &Command,
    limits: &Limits,
    geometry: Geometry,
    pin: Option<crate::page::Pin>,
    quiet: Quiet,
) -> Response {
    let t = transmission_of(cmd).cloned().unwrap_or_default();
    let mut result = match storage.loading.as_ref() {
        Some(loading) => {
            if loading.frame.is_some() {
                let mut r = loading.response.clone();
                r.message = "EINVAL: animation frame needs a live terminal".to_string();
                return r;
            }
            loading.response.clone()
        }
        None => Response {
            id: t.image_id,
            image_number: t.image_number,
            placement_id: t.placement_id,
            ..Response::new()
        },
    };
    match load_and_add_image(storage, cmd, limits, geometry) {
        Ok(outcome) => {
            if let Some(mut d) = outcome.display {
                d.image_id = outcome.image.id;
                result = display(storage, &d, geometry, pin);
            }
            if outcome.more || outcome.image.metadata.implicit_id {
                return empty_response();
            }
            result.id = outcome.image.id;
            result
        }
        Err(err) => {
            encode_image_error(&mut result, err);
            result
        }
    }
}

/// Upstream graphics_exec.execute (graphics_exec.zig:25-149) over the wired
/// Screen.kitty_images. The storage-level entry passes no cursor pin;
/// Terminal::kittyGraphics uses execute_with_pin with the active cursor.
pub fn execute(
    storage: &mut ImageStorage,
    limits: &Limits,
    cmd: &Command,
    geometry: Geometry,
) -> Option<Response> {
    execute_with_pin(storage, limits, cmd, geometry, None)
}

/// Same dispatcher with the cursor tracked pin for pin placements.
pub fn execute_with_pin(
    storage: &mut ImageStorage,
    limits: &Limits,
    cmd: &Command,
    geometry: Geometry,
    pin: Option<crate::page::Pin>,
) -> Option<Response> {
    if !storage.enabled() {
        return None;
    }

    // i/I are mutually exclusive for EVERY action, before dispatch and
    // before any storage mutation (upstream graphics_exec.zig:40-58).
    let ids = command_identifiers(cmd);
    if ids.image_id > 0 && ids.image_number > 0 {
        let response = error_response(ids, "EINVAL: image ID and number are mutually exclusive");
        return quiet_response(Some(response), cmd.quiet);
    }

    let mut quiet = cmd.quiet;
    let response = match &cmd.control {
        Control::Query(_) => Some(query(cmd, limits)),
        Control::Display(d) => Some(display(storage, d, geometry, pin)),
        Control::Delete(_) => Some(delete(storage, cmd, geometry)),
        Control::Transmit(_)
        | Control::TransmitAndDisplay { .. }
        | Control::TransmitAnimationFrame(_) => {
            if let Some(loading) = storage.loading.as_mut() {
                match cmd.quiet {
                    Quiet::No => quiet = loading.quiet,
                    Quiet::Ok | Quiet::Failures => loading.quiet = cmd.quiet,
                }
            }
            // Only direct data can continue a chunked load (upstream :54-69).
            if storage.loading.is_some()
                && transmission_of(cmd).is_some_and(|t| t.medium != Medium::Direct)
            {
                abandon_load(storage, geometry);
            }
            Some(transmit(storage, cmd, limits, geometry, pin, quiet))
        }
        // Display-only, animation-control, animation-compose and frame
        // commands need a live terminal and RGBA composition; T-0194.md.
        _ => None,
    };
    quiet_response(response, quiet)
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

    // ---- T-0194: upstream graphics_exec.zig test blocks ported 1:1 ------------
    // Upstream builds a live Terminal for each case; these cases exercise the
    // same command bytes and assertions against the wired ImageStorage seam.

    fn geom() -> Geometry {
        Geometry {
            cols: 5,
            rows: 5,
            width_px: 0,
            height_px: 0,
        }
    }

    fn exec_input(input: &str, storage: &mut ImageStorage) -> Option<Response> {
        let cmd = crate::kitty::graphics_command::Parser::parse_string(input).unwrap();
        let limits = storage.image_limits.clone();
        execute(storage, &limits, &cmd, geom())
    }

    fn direct_query(image_id: u32, data: Vec<u8>) -> Command {
        let mut t = crate::kitty::graphics_command::Transmission::default();
        t.format = crate::kitty::graphics_command::Format::Rgb;
        t.width = 1;
        t.height = 1;
        t.image_id = image_id;
        Command {
            control: Control::Query(t),
            quiet: Quiet::No,
            data,
        }
    }

    #[test] // upstream test: kittygfx query validates image data
    fn kittygfx_query_validates_image_data() {
        let mut storage = ImageStorage::default();
        let limits = storage.image_limits.clone();
        let cmd = direct_query(31, vec![0, 0]);
        let resp = execute(&mut storage, &limits, &cmd, geom()).unwrap();
        assert!(!resp.ok());
        assert_eq!(31, resp.id);
        assert_eq!("EINVAL: invalid data", resp.message);
        assert_eq!(0, storage.images.len());
    }

    #[test] // upstream test: kittygfx valid query does not replace or store image
    fn kittygfx_valid_query_does_not_replace_or_store_image() {
        let mut storage = ImageStorage::default();
        assert!(exec_input("a=t,f=24,s=1,v=1,i=31;/wAA", &mut storage)
            .unwrap()
            .ok());
        let limits = storage.image_limits.clone();
        let cmd = direct_query(31, vec![0, 0, 0]);
        let resp = execute(&mut storage, &limits, &cmd, geom()).unwrap();
        assert!(resp.ok());
        assert_eq!(1, storage.images.len());
        assert_eq!(
            &[255, 0, 0],
            storage.image_by_id(31).unwrap().data.bytes().unwrap()
        );
    }

    #[test] // upstream test: kittygfx image id and number are mutually exclusive for every action
    fn kittygfx_image_id_and_number_are_mutually_exclusive_for_every_action() {
        let inputs = [
            "a=q,f=24,s=1,v=1,i=1,I=2,p=3;AAAA",
            "a=t,f=24,s=1,v=1,i=1,I=2,p=3;AAAA",
            "a=T,f=24,s=1,v=1,i=1,I=2,p=3;AAAA",
            "a=p,i=1,I=2,p=3",
            "a=d,d=a,i=1,I=2,p=3",
            "a=f,i=1,I=2,p=3;AAAA",
            "a=a,i=1,I=2,p=3",
            "a=c,i=1,I=2,p=3",
        ];
        for input in inputs {
            let mut storage = ImageStorage::default();
            let resp = exec_input(input, &mut storage).unwrap();
            assert!(!resp.ok());
            assert_eq!(1, resp.id);
            assert_eq!(2, resp.image_number);
            assert_eq!(3, resp.placement_id);
            assert_eq!(
                "EINVAL: image ID and number are mutually exclusive",
                resp.message
            );
            assert_eq!(
                "\x1b_Gi=1,I=2,p=3;EINVAL: image ID and number are mutually exclusive\x1b\\",
                resp.encode()
            );
            assert_eq!(0, storage.images.len());
            assert_eq!(0, storage.placements.len());
        }
    }

    #[test] // upstream test: kittygfx chunked success response uses initial identifiers
    fn kittygfx_chunked_success_response_uses_initial_identifiers() {
        let mut storage = ImageStorage::default();
        assert!(exec_input(
            "a=t,f=24,s=1,v=2,I=93,p=7,m=1;AAAA",
            &mut storage
        )
        .is_none());
        let resp = exec_input("m=0;AAAA", &mut storage).unwrap();
        assert!(resp.ok());
        assert_eq!(1, resp.id);
        assert_eq!(93, resp.image_number);
        assert_eq!(7, resp.placement_id);
        assert_eq!("\x1b_Gi=1,I=93,p=7;OK\x1b\\", resp.encode());
    }

    #[test] // upstream test: kittygfx chunked error response uses initial identifiers
    fn kittygfx_chunked_error_response_uses_initial_identifiers() {
        let mut storage = ImageStorage::default();
        assert!(exec_input(
            "a=t,f=24,s=1,v=1,i=41,p=7,m=1;AA==",
            &mut storage
        )
        .is_none());
        let resp = exec_input("m=0;AA==", &mut storage).unwrap();
        assert!(!resp.ok());
        assert_eq!(41, resp.id);
        assert_eq!(7, resp.placement_id);
        assert_eq!("EINVAL: invalid data", resp.message);
    }

    #[test] // upstream test: kittygfx more chunks with q=1
    fn kittygfx_more_chunks_with_q1() {
        let mut storage = ImageStorage::default();
        assert!(exec_input(
            "a=T,f=24,t=d,i=1,s=1,v=2,c=10,r=1,m=1,q=1;////",
            &mut storage
        )
        .is_none());
        assert!(exec_input("m=0;////", &mut storage).is_none());
    }

    #[test] // upstream test: kittygfx more chunks with q=0
    fn kittygfx_more_chunks_with_q0() {
        let mut storage = ImageStorage::default();
        assert!(exec_input(
            "a=t,f=24,t=d,s=1,v=2,c=10,r=1,m=1,i=1,q=0;////",
            &mut storage
        )
        .is_none());
        assert!(exec_input("m=0;////", &mut storage).unwrap().ok());
    }

    #[test] // upstream test: kittygfx more chunks with chunk increasing q
    fn kittygfx_more_chunks_with_chunk_increasing_q() {
        let mut storage = ImageStorage::default();
        assert!(exec_input(
            "a=t,f=24,t=d,s=1,v=2,c=10,r=1,m=1,i=1,q=0;////",
            &mut storage
        )
        .is_none());
        assert!(exec_input("m=0,q=1;////", &mut storage).is_none());
    }

    #[test] // upstream test: kittygfx delete aborts chunked image load
    fn kittygfx_delete_aborts_chunked_image_load() {
        let mut storage = ImageStorage::default();
        assert!(exec_input(
            "a=t,f=24,s=1,v=2,i=1,m=1;AAAA",
            &mut storage
        )
        .is_none());
        assert!(storage.loading.is_some());
        assert!(exec_input("a=d", &mut storage).is_none());
        assert!(storage.loading.is_none());
        assert!(exec_input(
            "a=t,f=24,s=1,v=2,i=1,m=1;AAAA",
            &mut storage
        )
        .is_none());
        assert!(exec_input("m=0;AAAA", &mut storage).unwrap().ok());
        assert_eq!(6, storage.image_by_id(1).unwrap().data.len());
    }

    #[test] // upstream test: kittygfx default format is rgba
    fn kittygfx_default_format_is_rgba() {
        let mut storage = ImageStorage::default();
        assert!(exec_input(
            "a=t,t=d,i=1,s=1,v=2,c=10,r=1;///////////",
            &mut storage
        )
        .unwrap()
        .ok());
        assert_eq!(
            crate::kitty::graphics_command::Format::Rgba,
            storage.image_by_id(1).unwrap().format
        );
    }

    #[test] // upstream test: kittygfx test valid u32 (expect invalid image ID)
    fn kittygfx_test_valid_u32_expect_invalid_image_id() {
        let mut storage = ImageStorage::default();
        let resp = exec_input("a=p,i=4294967295", &mut storage).unwrap();
        assert!(!resp.ok());
        assert_eq!("ENOENT: image not found", resp.message);
    }

    #[test] // upstream test: kittygfx test valid i32 (expect invalid image ID)
    fn kittygfx_test_valid_i32_expect_invalid_image_id() {
        let mut storage = ImageStorage::default();
        let resp = exec_input("a=p,i=1,z=-2147483648", &mut storage).unwrap();
        assert!(!resp.ok());
        assert_eq!("ENOENT: image not found", resp.message);
    }

    #[test] // upstream test: kittygfx no response with no image ID or number
    fn kittygfx_no_response_with_no_image_id_or_number() {
        let mut storage = ImageStorage::default();
        assert!(exec_input(
            "a=t,f=24,t=d,s=1,v=2,c=10,r=1,i=0,I=0;////////",
            &mut storage
        )
        .is_none());
    }

    #[test] // upstream test: kittygfx no response with no image ID or number load and display
    fn kittygfx_no_response_with_no_image_id_or_number_load_and_display() {
        let mut storage = ImageStorage::default();
        assert!(exec_input(
            "a=T,f=24,t=d,s=1,v=2,c=10,r=1,i=0,I=0;////////",
            &mut storage
        )
        .is_none());
    }

    #[test] // upstream test: kittygfx retransmit same id gets fresh image generation
    fn kittygfx_retransmit_same_id_gets_fresh_image_generation() {
        let mut storage = ImageStorage::default();
        assert!(exec_input(
            "a=t,t=d,f=24,i=1,s=1,v=2;////////",
            &mut storage
        )
        .unwrap()
        .ok());
        let gen1 = storage.image_by_id(1).unwrap().generation;
        assert!(gen1 > 0);
        assert_eq!(gen1, storage.generation);
        assert!(exec_input(
            "a=t,t=d,f=24,i=1,s=1,v=2;AAAAAAAA",
            &mut storage
        )
        .unwrap()
        .ok());
        let gen2 = storage.image_by_id(1).unwrap().generation;
        assert!(gen2 > gen1);
        assert_eq!(gen2, storage.generation);
    }

    #[test] // upstream test: kittygfx delete then retransmit same id gets fresh generation
    fn kittygfx_delete_then_retransmit_same_id_gets_fresh_generation() {
        let mut storage = ImageStorage::default();
        assert!(exec_input(
            "a=t,t=d,f=24,i=1,s=1,v=2;////////",
            &mut storage
        )
        .unwrap()
        .ok());
        let gen1 = storage.image_by_id(1).unwrap().generation;
        assert!(exec_input("a=d,d=A", &mut storage).is_none());
        assert!(storage.image_by_id(1).is_none());
        let gen_delete = storage.generation;
        assert!(gen_delete > gen1);
        assert!(exec_input(
            "a=t,t=d,f=24,i=1,s=1,v=2;////////",
            &mut storage
        )
        .unwrap()
        .ok());
        let gen2 = storage.image_by_id(1).unwrap().generation;
        assert!(gen2 > gen1 && gen2 > gen_delete);
    }

    #[test] // upstream test: kittygfx number-based transmission assigns smallest free id
    fn kittygfx_number_based_transmission_assigns_smallest_free_id() {
        let mut storage = ImageStorage::default();
        let resp = exec_input("a=t,f=24,s=1,v=1,I=42;/wAA", &mut storage).unwrap();
        assert!(resp.ok());
        assert_eq!(1, resp.id);
        assert_eq!(42, resp.image_number);
        assert!(exec_input("a=t,f=24,s=1,v=1,i=2;/wAA", &mut storage)
            .unwrap()
            .ok());
        let resp = exec_input("a=t,f=24,s=1,v=1,I=43;/wAA", &mut storage).unwrap();
        assert!(resp.ok());
        assert_eq!(3, resp.id);
        assert!(exec_input("a=d,d=I,i=1", &mut storage).is_none());
        let resp = exec_input("a=t,f=24,s=1,v=1,I=44;/wAA", &mut storage).unwrap();
        assert!(resp.ok());
        assert_eq!(1, resp.id);
        assert_eq!(3, storage.images.len());
        assert_eq!(44, storage.image_by_id(1).unwrap().number);
        assert_eq!(0, storage.image_by_id(2).unwrap().number);
        assert_eq!(43, storage.image_by_id(3).unwrap().number);
    }

    #[test] // upstream test: kittygfx number-based id assignment does not replace client image
    fn kittygfx_number_based_id_assignment_does_not_replace_client_image() {
        let mut storage = ImageStorage::default();
        let cmd = crate::kitty::graphics_command::Parser::parse_string(
            "a=t,f=24,s=1,v=1,i=1;/wAA",
        )
        .unwrap();
        let limits = storage.image_limits.clone();
        assert!(execute(&mut storage, &limits, &cmd, geom()).unwrap().ok());
        let gen = storage.image_by_id(1).unwrap().generation;
        let resp = exec_input("a=t,f=24,s=1,v=1,I=42;/wAA", &mut storage).unwrap();
        assert!(resp.ok());
        assert!(resp.id != 1);
        assert_eq!(gen, storage.image_by_id(1).unwrap().generation);
    }

    #[test] // upstream test: kittygfx implicit id assignment does not replace client image
    fn kittygfx_implicit_id_assignment_does_not_replace_client_image() {
        let mut storage = ImageStorage::default();
        assert!(exec_input("a=t,f=24,s=1,v=1,i=1;/wAA", &mut storage)
            .unwrap()
            .ok());
        let gen = storage.image_by_id(1).unwrap().generation;
        assert!(exec_input("a=t,f=24,s=1,v=1;/wAA", &mut storage).is_none());
        assert_eq!(gen, storage.image_by_id(1).unwrap().generation);
        assert_eq!(2, storage.images.len());
    }

    #[test] // upstream test: kittygfx unknown format responds with EINVAL
    fn kittygfx_unknown_format_responds_with_einval() {
        let mut storage = ImageStorage::default();
        let resp = exec_input("a=t,f=42,t=d,i=31,s=1,v=1;AAAA", &mut storage).unwrap();
        assert!(!resp.ok());
        assert_eq!(31, resp.id);
        assert_eq!("EINVAL: unsupported format", resp.message);
        assert_eq!(0, storage.images.len());
    }

    #[test] // upstream test: kittygfx unknown format on query responds with EINVAL
    fn kittygfx_unknown_format_on_query_responds_with_einval() {
        let mut storage = ImageStorage::default();
        let resp = exec_input("a=q,f=42,t=d,i=31,s=1,v=1;AAAA", &mut storage).unwrap();
        assert!(!resp.ok());
        assert_eq!(31, resp.id);
        assert_eq!("EINVAL: unsupported format", resp.message);
    }

    #[test] // upstream test: kittygfx zero format is rgba
    fn kittygfx_zero_format_is_rgba() {
        let mut storage = ImageStorage::default();
        assert!(exec_input(
            "a=t,f=0,t=d,i=1,s=1,v=2,c=10,r=1;///////////",
            &mut storage
        )
        .unwrap()
        .ok());
        assert_eq!(
            crate::kitty::graphics_command::Format::Rgba,
            storage.image_by_id(1).unwrap().format
        );
    }

    #[test] // upstream test: kittygfx unknown format with q=3 has no response
    fn kittygfx_unknown_format_with_q3_has_no_response() {
        let mut storage = ImageStorage::default();
        assert!(exec_input(
            "a=t,f=42,t=d,i=31,q=3,s=1,v=1;AAAA",
            &mut storage
        )
        .is_none());
    }

    #[test] // extra parity guard for T-0194 (stream-initial/08-apc)
    fn kittygfx_implicit_id_is_allocated_before_failed_decode() {
        let mut storage = ImageStorage::default();
        let before = storage.next_image_id;
        assert!(exec_input("a=t,f=100,s=1,v=1;", &mut storage).is_none());
        assert_eq!(before.wrapping_add(1), storage.next_image_id);
        assert_eq!(0, storage.images.len());
    }

}
