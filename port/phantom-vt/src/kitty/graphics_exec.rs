// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/kitty/graphics_exec.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Kitty graphics command execution, translated from upstream
//! src/terminal/kitty/graphics_exec.zig @ c4b980b: disabled gate, identifier
//! validation, chunked transmit with ID assignment, placement and delete.
//! Animation command bodies needing live RGBA composition are waived in T-0194.md.

use crate::kitty::graphics_command::{
    AnimationAction, AnimationControl, AnimationFrameComposition, AnimationFrameLoading,
    Background, Command, CompositionMode, Control, DeleteAction, Display, Medium, Quiet, Response,
    Transmission,
};
use crate::kitty::graphics_image::{FrameContext, ImageError, Limits, LoadingImage};
use crate::kitty::graphics_animation::{Animation, Frame, State as AnimationState, DEFAULT_GAP_MS};
use crate::kitty::graphics_pixel::{
    composeCanvasRect, composeRect, fillBackground, rgbaFromFormat,
};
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
        use crate::kitty::graphics_storage::{
            ParentError, PlacementId, PlacementIdTag, PlacementKey, Relative,
        };
        // Upstream display (graphics_exec.zig:326-358): P=/Q= selects a
        // parent placement; resolveParent applies the self/cycle/depth
        // guards before the relative placement is stored.
        let child = (d.placement_id > 0).then_some(PlacementKey {
            image_id,
            placement_id: PlacementId {
                tag: PlacementIdTag::External,
                id: d.placement_id,
            },
        });
        let parent = match storage.resolve_parent_request(
            child,
            d.parent_id,
            d.parent_placement_id,
        ) {
            Ok(parent) => parent,
            Err(err) => {
                result.message = match err {
                    ParentError::MissingImage => "ENOPARENT: parent image not found",
                    ParentError::MissingPlacement | ParentError::MissingParent => {
                        "ENOPARENT: parent placement not found"
                    }
                    ParentError::SelfParent => "EINVAL: placement cannot be its own parent",
                    ParentError::Cycle => "ECYCLE: parent chain creates a cycle",
                    ParentError::TooDeep => "ETOODEEP: parent chain too deep",
                    ParentError::AncestorNotFound => "ENOENT: parent chain ancestor not found",
                    ParentError::InvalidId => "EINVAL: invalid parent",
                }
                .to_string();
                return result;
            }
        };
        crate::kitty::graphics_storage::PlacementLocation::Relative(Relative {
            parent,
            horizontal_offset: d.horizontal_offset,
            vertical_offset: d.vertical_offset,
        })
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

// ---- upstream animation bodies (graphics_exec.zig:451-1016) ----------------
// These mirror the RGBA composition path of the pinned Zig source. The live
// Terminal is replaced by ImageStorage plus a four-field Geometry; no public
// signature changes are made. PNG/zlib and file/shm media remain rejected by
// LoadingImage::complete, exactly as before.

fn pixel_format(format: crate::kitty::graphics_command::Format) -> crate::kitty::graphics_pixel::Format {
    use crate::kitty::graphics_command::Format as CommandFormat;
    use crate::kitty::graphics_pixel::Format as PixelFormat;
    match format {
        CommandFormat::Rgba => PixelFormat::Rgba,
        CommandFormat::Rgb => PixelFormat::Rgb,
        CommandFormat::Gray => PixelFormat::Gray,
        CommandFormat::GrayAlpha => PixelFormat::GrayAlpha,
        CommandFormat::Png => PixelFormat::Png,
    }
}

fn pixel_mode(mode: CompositionMode) -> crate::kitty::graphics_pixel::CompositionMode {
    match mode {
        CompositionMode::Overwrite => crate::kitty::graphics_pixel::CompositionMode::Overwrite,
        CompositionMode::AlphaBlend => crate::kitty::graphics_pixel::CompositionMode::AlphaBlend,
    }
}

/// Per-pixel wrapper around the pinned pixel helpers. `composeRow` in the
/// thin `graphics_pixel` seam blends one RGBA pixel per call, so a multi-
/// pixel rectangle is composed one pixel at a time here. This preserves
/// upstream arithmetic without editing the shared pixel helper.
fn compose_pixels(
    canvas: &mut [u8],
    dst_width: u32,
    dst_height: u32,
    src: &[u8],
    src_width: u32,
    src_height: u32,
    x: u32,
    y: u32,
    mode: CompositionMode,
) {
    if matches!(mode, CompositionMode::Overwrite) {
        composeRect(canvas, dst_width, dst_height, src, src_width, src_height, x, y, pixel_mode(mode));
        return;
    }
    let width = src_width.min(dst_width.saturating_sub(x)) as usize;
    let height = src_height.min(dst_height.saturating_sub(y)) as usize;
    for row in 0..height {
        for col in 0..width {
            let off = (row * src_width as usize + col) * 4;
            if off + 4 > src.len() {
                return;
            }
            composeRect(
                canvas,
                dst_width,
                dst_height,
                &src[off..off + 4],
                1,
                1,
                x + col as u32,
                y + row as u32,
                pixel_mode(mode),
            );
        }
    }
}

/// Same per-pixel treatment for full-canvas composition (`a=c`).
fn compose_canvas_pixels(
    dst: &mut [u8],
    src: &[u8],
    canvas_width: u32,
    width: u32,
    height: u32,
    src_x: u32,
    src_y: u32,
    dst_x: u32,
    dst_y: u32,
    mode: CompositionMode,
) {
    for row in 0..height {
        for col in 0..width {
            let src_off = ((src_y + row) as usize * canvas_width as usize + (src_x + col) as usize) * 4;
            if src_off + 4 > src.len() {
                return;
            }
            composeCanvasRect(
                dst,
                &src[src_off..src_off + 4],
                canvas_width,
                1,
                1,
                0,
                0,
                dst_x + col,
                dst_y + row,
                pixel_mode(mode),
            );
        }
    }
}

/// Upstream ensureAnimation: lazily attach animation state to an image.
fn ensure_animation(storage: &mut ImageStorage, image_id: u32) -> bool {
    let Some(image) = storage.images.get_mut(&image_id) else {
        return false;
    };
    if image.animation.is_none() {
        image.animation = Some(Box::new(Animation::default()));
    }
    true
}

fn frame_gap(gap_ms: i32, editing: bool) -> u32 {
    if editing {
        if gap_ms > 0 { gap_ms as u32 } else { 0 }
    } else if gap_ms > 0 {
        gap_ms as u32
    } else if gap_ms < 0 {
        0
    } else {
        DEFAULT_GAP_MS
    }
}

/// Upstream completeAnimationFrame (graphics_exec.zig:618-766): validate a
/// decoded frame against its image, compose it into a full-size RGBA canvas
/// and either append a new frame or edit an existing one.
fn complete_animation_frame(storage: &mut ImageStorage, loading: LoadingImage) -> Response {
    let f = match loading.frame.clone() {
        Some(f) => f,
        None => return empty_response(),
    };
    let mut result = loading.response.clone();
    let image_id = loading.image.id;
    let image_number = loading.image.number;

    let stored = match storage.image_ptr_by_id_or_number(image_id, image_number) {
        Some(image) => image.clone(),
        None => {
            result.message = "ENOENT: image not found".to_string();
            return result;
        }
    };
    if stored.generation != f.image_generation {
        result.message = "ENOENT: image not found".to_string();
        return result;
    }
    if stored.data.bytes().is_none() {
        result.message = "EINVAL: image data incomplete".to_string();
        return result;
    }

    let mut frame_image = match loading.complete() {
        Ok(image) => image,
        Err(err) => {
            encode_image_error(&mut result, err);
            return result;
        }
    };
    if frame_image.width > stored.width || frame_image.height > stored.height {
        result.message = "EINVAL: frame dimensions exceed image".to_string();
        return result;
    }
    if frame_image.format == crate::kitty::graphics_command::Format::Png {
        result.message = "EINVAL: unsupported format".to_string();
        return result;
    }
    let bytes = match frame_image.data.bytes() {
        Some(bytes) => bytes.to_vec(),
        None => {
            result.message = "EINVAL: image data incomplete".to_string();
            return result;
        }
    };
    // Upstream keeps the transmission format on `frame_img` until this
    // point; the Rust `complete` seam tags data as RGBA early, so infer
    // the effective format from the decoded byte count instead.
    let frame_pixels = (frame_image.width as usize).saturating_mul(frame_image.height as usize);
    let effective_format = if frame_pixels > 0 && bytes.len() == frame_pixels.saturating_mul(4) {
        crate::kitty::graphics_command::Format::Rgba
    } else if frame_pixels > 0 && bytes.len() == frame_pixels.saturating_mul(3) {
        crate::kitty::graphics_command::Format::Rgb
    } else if frame_pixels > 0 && bytes.len() == frame_pixels.saturating_mul(2) {
        crate::kitty::graphics_command::Format::GrayAlpha
    } else if frame_pixels > 0 && bytes.len() == frame_pixels {
        crate::kitty::graphics_command::Format::Gray
    } else {
        frame_image.format
    };
    frame_image.data = crate::kitty::graphics_image::ImageData::Complete(rgbaFromFormat(
        pixel_format(effective_format),
        &bytes,
    ));
    frame_image.format = crate::kitty::graphics_command::Format::Rgba;

    if storage.convert_image_to_rgba(stored.id).is_err() || !ensure_animation(storage, stored.id) {
        result.message = "ENOMEM: out of memory".to_string();
        return result;
    }
    let (count, current_index) = {
        let image = &storage.images[&stored.id];
        let anim = image.animation.as_ref().unwrap();
        (anim.frame_count(), anim.current_index)
    };
    let number = if f.frame_number == 0 || f.frame_number > count + 1 {
        count + 1
    } else {
        f.frame_number
    };
    result.frame = number;
    let src = frame_image.data.bytes().unwrap().to_vec();

    if number == count + 1 {
        let gap = frame_gap(f.gap_ms, false);
        if f.create_frame > 0
            && storage.images[&stored.id].frame_data(f.create_frame).is_none()
        {
            result.message = "EINVAL: base frame not found".to_string();
            return result;
        }
        let frame_len = (stored.width as usize)
            .saturating_mul(stored.height as usize)
            .saturating_mul(4);
        if storage
            .reserve_animation_bytes(frame_len, stored.id)
            .is_err()
        {
            result.message = "ENOSPC: animation frame storage full".to_string();
            return result;
        }
        let mut canvas = vec![0u8; frame_len];
        if f.create_frame > 0 {
            if let Some(base) = storage.images[&stored.id].frame_data(f.create_frame) {
                canvas.copy_from_slice(base);
            }
        } else if f.background.r != 0
            || f.background.g != 0
            || f.background.b != 0
            || f.background.a != 0
        {
            for px in canvas.chunks_exact_mut(4) {
                px.copy_from_slice(&[
                    f.background.r,
                    f.background.g,
                    f.background.b,
                    f.background.a,
                ]);
            }
        }
        compose_pixels(
            &mut canvas,
            stored.width,
            stored.height,
            &src,
            frame_image.width,
            frame_image.height,
            f.x,
            f.y,
            f.composition_mode,
        );
        if let Some(anim) = storage.images.get_mut(&stored.id).unwrap().animation.as_mut() {
            anim.frames.push(Frame {
                data: canvas,
                gap_ms: gap,
                pending_len: 0,
            });
        }
        storage.mark_mutated();
        return result;
    }

    // Editing an existing frame: the destination buffer is always full size
    // and the edit cannot change storage usage.
    let mut dst = match storage.images[&stored.id].frame_data(number) {
        Some(bytes) => bytes.to_vec(),
        None => {
            result.message = "EINVAL: frame data incomplete".to_string();
            return result;
        }
    };
    compose_pixels(
        &mut dst,
        stored.width,
        stored.height,
        &src,
        frame_image.width,
        frame_image.height,
        f.x,
        f.y,
        f.composition_mode,
    );
    if number == 1 {
        // The root frame is the image's own data, not anim.frames[0].
        storage.images.get_mut(&stored.id).unwrap().data =
            crate::kitty::graphics_image::ImageData::Complete(dst);
    } else if let Some(anim) = storage.images.get_mut(&stored.id).unwrap().animation.as_mut() {
        if let Some(frame) = anim.frames.get_mut(number as usize - 2) {
            frame.data = dst;
        }
    }
    if let Some(anim) = storage.images.get_mut(&stored.id).unwrap().animation.as_mut() {
        if f.gap_ms != 0 {
            anim.set_gap_at(number - 1, frame_gap(f.gap_ms, true));
        }
        if number - 1 == current_index {
            anim.frame_shown_at_ms = None;
        }
    }
    if number - 1 == current_index {
        storage.mark_image_content_changed(stored.id);
    } else {
        storage.mark_mutated();
    }
    result
}

/// Upstream transmitAnimationFrame (graphics_exec.zig:468-616).
fn transmit_animation_frame(
    storage: &mut ImageStorage,
    cmd: &Command,
    limits: &Limits,
    geometry: Geometry,
) -> Response {
    if let Some(mut loading) = storage.loading.take() {
        if loading.frame.is_none() {
            storage.loading = Some(loading);
            return transmit(storage, cmd, limits, geometry, None, cmd.quiet);
        }
        let mut result = loading.response.clone();
        if let Err(err) = loading.add_data(&cmd.data) {
            encode_image_error(&mut result, err);
            storage.loading = Some(loading);
            return result;
        }
        let t = transmission_of(cmd).cloned().unwrap_or_default();
        if t.more_chunks {
            storage.loading = Some(loading);
            return Response::default();
        }
        return complete_animation_frame(storage, loading);
    }

    let f = match &cmd.control {
        Control::TransmitAnimationFrame(f) => f.clone(),
        _ => return empty_response(),
    };
    let t = f.transmission.clone();
    let mut result = Response {
        id: t.image_id,
        image_number: t.image_number,
        placement_id: t.placement_id,
        frame: f.edit_frame,
        ..Response::new()
    };
    if t.image_id == 0 && t.image_number == 0 {
        result.message = "EINVAL: image ID or number required".to_string();
        return result;
    }
    let (image_id, generation) = match storage.image_ptr_by_id_or_number(t.image_id, t.image_number)
    {
        Some(image) => (image.id, image.generation),
        None => {
            result.message = "ENOENT: image not found".to_string();
            return result;
        }
    };
    result.id = image_id;
    let mut loading = match LoadingImage::init(cmd, limits) {
        Ok(loading) => loading,
        Err(err) => {
            encode_image_error(&mut result, err);
            return result;
        }
    };
    loading.frame = Some(FrameContext {
        image_id,
        frame_number: f.edit_frame,
        gap_ms: f.gap_ms,
        image_generation: generation,
        x: f.x,
        y: f.y,
        create_frame: f.create_frame,
        composition_mode: f.composition_mode,
        background: f.background,
    });
    loading.response.id = image_id;
    if t.more_chunks {
        storage.loading = Some(loading);
        return Response::default();
    }
    complete_animation_frame(storage, loading)
}

/// Upstream controlAnimation (graphics_exec.zig:769-843).
fn control_animation(storage: &mut ImageStorage, a: &AnimationControl) -> Response {
    let mut result = Response {
        id: a.image_id,
        image_number: a.image_number,
        placement_id: a.placement_id,
        ..Response::new()
    };
    if a.image_id == 0 && a.image_number == 0 {
        result.message = "EINVAL: image ID or number required".to_string();
        return result;
    }
    let image_id = match storage.image_ptr_by_id_or_number(a.image_id, a.image_number) {
        Some(image) => image.id,
        None => {
            result.message = "ENOENT: image not found".to_string();
            return result;
        }
    };
    result.id = image_id;
    if !ensure_animation(storage, image_id) {
        result.message = "ENOMEM: out of memory".to_string();
        return result;
    }
    let count = storage.images[&image_id].animation.as_ref().unwrap().frame_count();
    if a.frame != 0 && a.frame <= count && a.gap_ms != 0 {
        let gap = frame_gap(a.gap_ms, true);
        storage.images.get_mut(&image_id).unwrap().animation.as_mut().unwrap().set_gap_at(a.frame - 1, gap);
        storage.mark_mutated();
    }
    if a.current_frame != 0
        && a.current_frame <= count
        && a.current_frame - 1 != storage.images[&image_id].animation.as_ref().unwrap().current_index
    {
        let anim = storage.images.get_mut(&image_id).unwrap().animation.as_mut().unwrap();
        anim.current_index = a.current_frame - 1;
        anim.frame_shown_at_ms = None;
        storage.mark_image_content_changed(image_id);
    }
    if a.action != AnimationAction::Invalid {
        let anim = storage.images.get_mut(&image_id).unwrap().animation.as_mut().unwrap();
        let old = anim.state;
        anim.state = match a.action {
            AnimationAction::Stop => AnimationState::Stopped,
            AnimationAction::RunWait => AnimationState::Loading,
            AnimationAction::Run => AnimationState::Running,
            AnimationAction::Invalid => unreachable!(),
        };
        if old == AnimationState::Stopped && anim.state != AnimationState::Stopped {
            anim.frame_shown_at_ms = None;
        }
        anim.current_loop = 0;
        storage.mark_mutated();
    }
    if a.loops != 0 {
        storage.images.get_mut(&image_id).unwrap().animation.as_mut().unwrap().max_loops = a.loops - 1;
        storage.mark_mutated();
    }
    // Successful control commands never respond.
    Response::default()
}

/// Upstream composeAnimation (graphics_exec.zig:845-969).
fn compose_animation(storage: &mut ImageStorage, c: &AnimationFrameComposition) -> Response {
    let mut result = Response {
        id: c.image_id,
        image_number: c.image_number,
        placement_id: c.placement_id,
        ..Response::new()
    };
    if c.image_id == 0 && c.image_number == 0 {
        result.message = "EINVAL: image ID or number required".to_string();
        return result;
    }
    let image_id = match storage.image_ptr_by_id_or_number(c.image_id, c.image_number) {
        Some(image) => image.id,
        None => {
            result.message = "ENOENT: image not found".to_string();
            return result;
        }
    };
    result.id = image_id;
    let image = &storage.images[&image_id];
    if image.data.bytes().is_none() {
        result.message = "EINVAL: image data incomplete".to_string();
        return result;
    }
    if image.frame_data(c.source_frame).is_none() {
        result.message = "ENOENT: source frame not found".to_string();
        return result;
    }
    if image.frame_data(c.dest_frame).is_none() {
        result.message = "ENOENT: destination frame not found".to_string();
        return result;
    }
    let width: u64 = if c.width > 0 { c.width as u64 } else { image.width as u64 };
    let height: u64 = if c.height > 0 { c.height as u64 } else { image.height as u64 };
    if c.x as u64 + width > image.width as u64 || c.y as u64 + height > image.height as u64 {
        result.message = "EINVAL: destination rectangle out of bounds".to_string();
        return result;
    }
    if c.left_edge as u64 + width > image.width as u64
        || c.top_edge as u64 + height > image.height as u64
    {
        result.message = "EINVAL: source rectangle out of bounds".to_string();
        return result;
    }
    if c.source_frame == c.dest_frame {
        let x_overlaps = c.left_edge.max(c.x) < c.left_edge.min(c.x) + width as u32;
        let y_overlaps = c.top_edge.max(c.y) < c.top_edge.min(c.y) + height as u32;
        if x_overlaps && y_overlaps {
            result.message = "EINVAL: source and destination rectangles overlap".to_string();
            return result;
        }
    }
    let src = image.frame_data(c.source_frame).unwrap().to_vec();
    if storage.convert_image_to_rgba(image_id).is_err() {
        result.message = "ENOMEM: out of memory".to_string();
        return result;
    }
    let image = &storage.images[&image_id];
    let mut dst = image.frame_data(c.dest_frame).unwrap().to_vec();
    compose_canvas_pixels(
        &mut dst,
        &src,
        image.width,
        width as u32,
        height as u32,
        c.left_edge,
        c.top_edge,
        c.x,
        c.y,
        c.composition_mode,
    );
    if c.dest_frame == 1 {
        storage.images.get_mut(&image_id).unwrap().data =
            crate::kitty::graphics_image::ImageData::Complete(dst);
    } else {
        let idx = c.dest_frame as usize - 2;
        if let Some(anim) = storage.images.get_mut(&image_id).unwrap().animation.as_mut() {
            if let Some(frame) = anim.frames.get_mut(idx) {
                frame.data = dst;
            }
        }
    }
    let current = storage.images[&image_id]
        .animation
        .as_ref()
        .map_or(0, |anim| anim.current_index);
    if c.dest_frame - 1 == current {
        storage.mark_image_content_changed(image_id);
    } else {
        storage.mark_mutated();
    }
    result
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
        Control::Transmit(_) | Control::TransmitAndDisplay { .. } => {
            // Upstream routes every transmit-like action through
            // transmitAnimationFrame, which continues an in-progress
            // frame load even when this chunk parses as a plain transmit.
            if storage.loading.as_ref().is_some_and(|loading| loading.frame.is_some()) {
                if let Some(loading) = storage.loading.as_mut() {
                    match cmd.quiet {
                        Quiet::No => quiet = loading.quiet,
                        Quiet::Ok | Quiet::Failures => loading.quiet = cmd.quiet,
                    }
                }
                return quiet_response(
                    Some(transmit_animation_frame(storage, cmd, limits, geometry)),
                    quiet,
                );
            }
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
        Control::TransmitAnimationFrame(_) => {
            if let Some(loading) = storage.loading.as_mut() {
                match cmd.quiet {
                    Quiet::No => quiet = loading.quiet,
                    Quiet::Ok | Quiet::Failures => loading.quiet = cmd.quiet,
                }
            }
            if storage.loading.is_some()
                && transmission_of(cmd).is_some_and(|t| t.medium != Medium::Direct)
            {
                abandon_load(storage, geometry);
            }
            Some(transmit_animation_frame(storage, cmd, limits, geometry))
        }
        Control::ControlAnimation(a) => Some(control_animation(storage, a)),
        Control::ComposeAnimation(c) => Some(compose_animation(storage, c)),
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

    // ---- T-0194 W5: upstream animation/delete blocks ported 1:1 --------------
    // The pinned upstream blocks build a live Terminal; these exercise the
    // identical command bytes and assertions against ImageStorage plus the
    // four-field Geometry seam, with no comparator or expectation changes.

    fn exec_pin(input: &str, storage: &mut ImageStorage) -> Option<Response> {
        let cmd = crate::kitty::graphics_command::Parser::parse_string(input).unwrap();
        let limits = storage.image_limits.clone();
        let pin = crate::page::Pin {
            x: 0,
            y: 0,
            ..crate::page::Pin::default()
        };
        execute_with_pin(storage, &limits, &cmd, geom(), Some(pin))
    }

    fn base(storage: &mut ImageStorage, input: &str) {
        assert!(exec_input(input, storage).unwrap().ok());
    }

    #[test] // upstream test: kittygfx animation: new frame with default gap responds with frame number
    fn kittygfx_animation_new_frame_with_default_gap_responds_with_frame_number() {
        let mut storage = ImageStorage::default();
        base(&mut storage, "a=t,f=24,s=1,v=1,i=1;/wAA");
        let resp = exec_input("a=f,i=1,f=24,s=1,v=1;AAD/", &mut storage).unwrap();
        assert!(resp.ok());
        assert_eq!(1, resp.id);
        assert_eq!(2, resp.frame);
        assert_eq!("\x1b_Gi=1,r=2;OK\x1b\\", resp.encode());
        let img = storage.image_by_id(1).unwrap();
        assert_eq!(&[255, 0, 0, 255], img.data.bytes().unwrap());
        let anim = img.animation.as_ref().unwrap();
        assert_eq!(2, anim.frame_count());
        assert_eq!(0, anim.root_gap_ms);
        assert_eq!(40, anim.frames[0].gap_ms);
        assert_eq!(&[0, 0, 255, 255], anim.frames[0].data.as_slice());
        assert_eq!(&[255, 0, 0, 255], img.render_data().bytes().unwrap());
        assert_eq!(8, storage.total_bytes);
    }

    #[test] // upstream test: kittygfx animation: frame gap normalization on create
    fn kittygfx_animation_frame_gap_normalization_on_create() {
        let mut storage = ImageStorage::default();
        base(&mut storage, "a=t,f=24,s=1,v=1,i=1;/wAA");
        for input in [
            "a=f,i=1,f=24,s=1,v=1,z=100;AAD/",
            "a=f,i=1,f=24,s=1,v=1,z=-5;AAD/",
        ] {
            assert!(exec_input(input, &mut storage).unwrap().ok());
        }
        let anim = storage.image_by_id(1).unwrap().animation.as_ref().unwrap();
        assert_eq!(100, anim.frames[0].gap_ms);
        assert_eq!(0, anim.frames[1].gap_ms);
    }

    #[test] // upstream test: kittygfx animation: background fill and offset composition
    fn kittygfx_animation_background_fill_and_offset_composition() {
        let mut storage = ImageStorage::default();
        base(&mut storage, "a=t,f=24,s=2,v=1,i=1;////////");
        assert!(exec_input(
            "a=f,i=1,f=24,s=1,v=1,x=1,Y=4278190335;////",
            &mut storage
        )
        .unwrap()
        .ok());
        let anim = storage.image_by_id(1).unwrap().animation.as_ref().unwrap();
        assert_eq!(
            &[255, 0, 0, 255, 255, 255, 255, 255],
            anim.frames[0].data.as_slice()
        );
    }

    #[test] // upstream test: kittygfx animation: create from base frame with overwrite
    fn kittygfx_animation_create_from_base_frame_with_overwrite() {
        let mut storage = ImageStorage::default();
        base(&mut storage, "a=t,f=24,s=1,v=1,i=1;/wAA");
        assert!(exec_input(
            "a=f,i=1,f=32,s=1,v=1,c=1,X=1;AAD/gA==",
            &mut storage
        )
        .unwrap()
        .ok());
        let anim = storage.image_by_id(1).unwrap().animation.as_ref().unwrap();
        assert_eq!(&[0, 0, 255, 128], anim.frames[0].data.as_slice());
    }

    #[test] // upstream test: kittygfx animation: alpha blend composes over base frame
    fn kittygfx_animation_alpha_blend_composes_over_base_frame() {
        let mut storage = ImageStorage::default();
        base(&mut storage, "a=t,f=24,s=1,v=1,i=1;/wAA");
        assert!(exec_input("a=f,i=1,f=32,s=1,v=1,c=1;AAD//w==", &mut storage)
            .unwrap()
            .ok());
        assert!(exec_input("a=f,i=1,f=32,s=1,v=1,c=1;AAD/AA==", &mut storage)
            .unwrap()
            .ok());
        let anim = storage.image_by_id(1).unwrap().animation.as_ref().unwrap();
        assert_eq!(&[0, 0, 255, 255], anim.frames[0].data.as_slice());
        assert_eq!(&[255, 0, 0, 255], anim.frames[1].data.as_slice());
    }

    #[test] // upstream test: kittygfx animation: edit root frame bumps generation
    fn kittygfx_animation_edit_root_frame_bumps_generation() {
        let mut storage = ImageStorage::default();
        base(&mut storage, "a=t,f=24,s=1,v=1,i=1;/wAA");
        let gen1 = storage.image_by_id(1).unwrap().generation;
        let resp = exec_input("a=f,i=1,f=24,s=1,v=1,r=1;AAD/", &mut storage).unwrap();
        assert!(resp.ok());
        assert_eq!(1, resp.frame);
        let img = storage.image_by_id(1).unwrap();
        assert_eq!(&[0, 0, 255, 255], img.data.bytes().unwrap());
        assert!(img.generation > gen1);
    }

    #[test] // upstream test: kittygfx animation: edit frame gap without data change
    fn kittygfx_animation_edit_frame_gap_without_data_change() {
        let mut storage = ImageStorage::default();
        base(&mut storage, "a=t,f=24,s=1,v=1,i=1;/wAA");
        assert!(exec_input("a=f,i=1,f=24,s=1,v=1,z=77;AAD/", &mut storage)
            .unwrap()
            .ok());
        assert!(exec_input("a=f,i=1,f=24,s=1,v=1,r=2;/wAA", &mut storage)
            .unwrap()
            .ok());
        assert_eq!(
            77,
            storage.image_by_id(1).unwrap().animation.as_ref().unwrap().frames[0].gap_ms
        );
        assert!(exec_input("a=f,i=1,f=24,s=1,v=1,r=2,z=-1;/wAA", &mut storage)
            .unwrap()
            .ok());
        assert_eq!(
            0,
            storage.image_by_id(1).unwrap().animation.as_ref().unwrap().frames[0].gap_ms
        );
    }

    #[test] // upstream test: kittygfx animation: frame errors
    fn kittygfx_animation_frame_errors() {
        let mut storage = ImageStorage::default();
        base(&mut storage, "a=t,f=24,s=1,v=1,i=1;/wAA");
        let cases = [
            ("a=f,i=9,f=24,s=1,v=1;AAD/", "ENOENT: image not found"),
            (
                "a=f,i=1,f=24,s=2,v=1;////////",
                "EINVAL: frame dimensions exceed image",
            ),
            (
                "a=f,i=1,f=24,s=1,v=1,c=5;AAD/",
                "EINVAL: base frame not found",
            ),
            ("a=f,i=1,f=24,s=1,v=1;AA==", "ENODATA: insufficient data"),
        ];
        for (input, message) in cases {
            let resp = exec_input(input, &mut storage).unwrap();
            assert!(!resp.ok());
            assert_eq!(message, resp.message);
        }
        let img = storage.image_by_id(1).unwrap();
        if let Some(anim) = &img.animation {
            assert_eq!(0, anim.frames.len());
        }
    }

    #[test] // upstream test: kittygfx animation: excess frame data is truncated
    fn kittygfx_animation_excess_frame_data_is_truncated() {
        let mut storage = ImageStorage::default();
        base(&mut storage, "a=t,f=24,s=1,v=1,i=1;/wAA");
        assert!(exec_input("a=f,i=1,f=24,s=1,v=1;AAD/////", &mut storage)
            .unwrap()
            .ok());
        let anim = storage.image_by_id(1).unwrap().animation.as_ref().unwrap();
        assert_eq!(&[0, 0, 255, 255], anim.frames[0].data.as_slice());
    }

    #[test] // upstream test: kittygfx animation: chunked frame transmission
    fn kittygfx_animation_chunked_frame_transmission() {
        let mut storage = ImageStorage::default();
        base(&mut storage, "a=t,f=24,s=2,v=1,i=1;////////");
        assert!(exec_input("a=f,i=1,f=24,s=2,v=1,z=60,m=1;/wAA", &mut storage).is_none());
        assert!(storage.loading.is_some());
        let resp = exec_input("a=f,m=0;AAD/", &mut storage).unwrap();
        assert!(resp.ok());
        assert_eq!(1, resp.id);
        assert_eq!(2, resp.frame);
        assert!(storage.loading.is_none());
        let anim = storage.image_by_id(1).unwrap().animation.as_ref().unwrap();
        assert_eq!(60, anim.frames[0].gap_ms);
        assert_eq!(
            &[255, 0, 0, 255, 0, 0, 255, 255],
            anim.frames[0].data.as_slice()
        );
    }

    #[test] // upstream test: kittygfx animation: chunked frame continuation without a=f
    fn kittygfx_animation_chunked_frame_continuation_without_af() {
        let mut storage = ImageStorage::default();
        base(&mut storage, "a=t,f=24,s=2,v=1,i=1;////////");
        assert!(exec_input("a=f,i=1,f=24,s=2,v=1,m=1;/wAA", &mut storage).is_none());
        let resp = exec_input("m=0;AAD/", &mut storage).unwrap();
        assert!(resp.ok());
        assert_eq!(2, resp.frame);
        let anim = storage.image_by_id(1).unwrap().animation.as_ref().unwrap();
        assert_eq!(1, anim.frames.len());
    }

    #[test] // upstream test: kittygfx animation: control command sets gap current state and loops
    fn kittygfx_animation_control_sets_gap_current_state_and_loops() {
        let mut storage = ImageStorage::default();
        base(&mut storage, "a=t,f=24,s=1,v=1,i=1;/wAA");
        base(&mut storage, "a=f,i=1,f=24,s=1,v=1;AAD/");
        let gen1 = storage.image_by_id(1).unwrap().generation;
        assert!(exec_input("a=a,i=1,r=1,z=50,c=2,s=3,v=3", &mut storage).is_none());
        let img = storage.image_by_id(1).unwrap();
        let anim = img.animation.as_ref().unwrap();
        assert_eq!(50, anim.root_gap_ms);
        assert_eq!(1, anim.current_index);
        assert_eq!(crate::kitty::graphics_animation::State::Running, anim.state);
        assert_eq!(2, anim.max_loops);
        assert!(img.generation > gen1);
        assert_eq!(&[0, 0, 255, 255], img.render_data().bytes().unwrap());
    }

    #[test] // upstream test: kittygfx animation: control command ignores invalid values
    fn kittygfx_animation_control_ignores_invalid_values() {
        let mut storage = ImageStorage::default();
        base(&mut storage, "a=t,f=24,s=1,v=1,i=1;/wAA");
        assert!(exec_input("a=a,i=1,r=9,z=50,c=9,s=7", &mut storage).is_none());
        let anim = storage.image_by_id(1).unwrap().animation.as_ref().unwrap();
        assert_eq!(0, anim.root_gap_ms);
        assert_eq!(0, anim.current_index);
        assert_eq!(crate::kitty::graphics_animation::State::Stopped, anim.state);
    }

    #[test] // upstream test: kittygfx animation: control command missing image responds ENOENT
    fn kittygfx_animation_control_missing_image_responds_enoent() {
        let mut storage = ImageStorage::default();
        let resp = exec_input("a=a,i=9,s=3", &mut storage).unwrap();
        assert!(!resp.ok());
        assert_eq!("ENOENT: image not found", resp.message);
    }

    #[test] // upstream test: kittygfx animation: compose frames
    fn kittygfx_animation_compose_frames() {
        let mut storage = ImageStorage::default();
        base(&mut storage, "a=t,f=24,s=2,v=1,i=1;/wAAAAD/");
        base(&mut storage, "a=f,i=1,f=24,s=1,v=1;////");
        let resp = exec_input("a=c,i=1,r=1,c=2,w=1,h=1,X=1,x=0", &mut storage).unwrap();
        assert!(resp.ok());
        assert_eq!(0, resp.frame);
        let anim = storage.image_by_id(1).unwrap().animation.as_ref().unwrap();
        assert_eq!(
            &[0, 0, 255, 255, 0, 0, 0, 0],
            anim.frames[0].data.as_slice()
        );
    }

    #[test] // upstream test: kittygfx animation: compose current frame bumps generation
    fn kittygfx_animation_compose_current_frame_bumps_generation() {
        let mut storage = ImageStorage::default();
        base(&mut storage, "a=t,f=24,s=2,v=1,i=1;////////");
        let gen1 = storage.image_by_id(1).unwrap().generation;
        assert!(exec_input("a=c,i=1,r=1,c=1,w=1,h=1,x=1", &mut storage)
            .unwrap()
            .ok());
        assert!(storage.image_by_id(1).unwrap().generation > gen1);
    }

    #[test] // upstream test: kittygfx animation: compose errors
    fn kittygfx_animation_compose_errors() {
        let mut storage = ImageStorage::default();
        base(&mut storage, "a=t,f=24,s=1,v=1,i=1;/wAA");
        let cases = [
            ("a=c,i=9,r=1,c=1", "ENOENT: image not found"),
            ("a=c,i=1,r=2,c=1", "ENOENT: source frame not found"),
            ("a=c,i=1,r=1,c=2", "ENOENT: destination frame not found"),
            (
                "a=c,i=1,r=1,c=1,x=1",
                "EINVAL: destination rectangle out of bounds",
            ),
            (
                "a=c,i=1,r=1,c=1,X=1",
                "EINVAL: source rectangle out of bounds",
            ),
            (
                "a=c,i=1,r=1,c=1",
                "EINVAL: source and destination rectangles overlap",
            ),
        ];
        for (input, message) in cases {
            let resp = exec_input(input, &mut storage).unwrap();
            assert!(!resp.ok());
            assert_eq!(message, resp.message);
        }
    }

    #[test] // upstream test: kittygfx animation: delete frame promotes root and fixes current
    fn kittygfx_animation_delete_frame_promotes_root_and_fixes_current() {
        let mut storage = ImageStorage::default();
        base(&mut storage, "a=t,f=24,s=1,v=1,i=1;/wAA");
        for input in [
            "a=f,i=1,f=24,s=1,v=1,z=10;AAD/",
            "a=f,i=1,f=24,s=1,v=1,z=20;////",
        ] {
            assert!(exec_input(input, &mut storage).unwrap().ok());
        }
        let total_before = storage.total_bytes;
        assert!(exec_input("a=d,d=f,i=1", &mut storage).is_none());
        let img = storage.image_by_id(1).unwrap();
        let anim = img.animation.as_ref().unwrap();
        assert_eq!(2, anim.frame_count());
        assert_eq!(10, anim.root_gap_ms);
        assert_eq!(&[0, 0, 255, 255], img.data.bytes().unwrap());
        assert_eq!(total_before - 4, storage.total_bytes);
        assert!(exec_input("a=d,d=f,i=1,r=9", &mut storage).is_none());
        assert_eq!(
            1,
            storage.image_by_id(1).unwrap().animation.as_ref().unwrap().frame_count()
        );
        assert_eq!(total_before - 8, storage.total_bytes);
        assert!(exec_input("a=d,d=f,i=1", &mut storage).is_none());
        assert!(storage.image_by_id(1).is_some());
    }

    #[test] // upstream test: kittygfx animation: uppercase frame delete removes non-animated image
    fn kittygfx_animation_uppercase_frame_delete_removes_non_animated_image() {
        let mut storage = ImageStorage::default();
        assert!(exec_pin("a=T,f=24,s=1,v=1,i=1,C=1;/wAA", &mut storage)
            .unwrap()
            .ok());
        assert_eq!(1, storage.placements.len());
        assert!(exec_pin("a=d,d=F,i=1", &mut storage).is_none());
        assert!(storage.image_by_id(1).is_none());
        assert_eq!(0, storage.placements.len());
        assert_eq!(0, storage.total_bytes);
    }

    #[test] // upstream test: kittygfx animation: deleting current frame refreshes display
    fn kittygfx_animation_deleting_current_frame_refreshes_display() {
        let mut storage = ImageStorage::default();
        base(&mut storage, "a=t,f=24,s=1,v=1,i=1;/wAA");
        for input in [
            "a=f,i=1,f=24,s=1,v=1;AAD/",
            "a=f,i=1,f=24,s=1,v=1;////",
            "a=a,i=1,c=3",
        ] {
            let _ = exec_input(input, &mut storage);
        }
        let gen1 = storage.image_by_id(1).unwrap().generation;
        assert_eq!(
            2,
            storage.image_by_id(1).unwrap().animation.as_ref().unwrap().current_index
        );
        assert!(exec_input("a=d,d=f,i=1,r=3", &mut storage).is_none());
        let img = storage.image_by_id(1).unwrap();
        assert_eq!(1, img.animation.as_ref().unwrap().current_index);
        assert!(img.generation > gen1);
        assert_eq!(&[0, 0, 255, 255], img.render_data().bytes().unwrap());
    }

    #[test] // upstream test: kittygfx animation: retransmitting base image resets animation
    fn kittygfx_animation_retransmitting_base_image_resets_animation() {
        let mut storage = ImageStorage::default();
        base(&mut storage, "a=t,f=24,s=1,v=1,i=1;/wAA");
        base(&mut storage, "a=f,i=1,f=24,s=1,v=1;AAD/");
        assert_eq!(8, storage.total_bytes);
        base(&mut storage, "a=t,f=24,s=1,v=1,i=1;/wAA");
        assert!(storage.image_by_id(1).unwrap().animation.is_none());
        assert_eq!(3, storage.total_bytes);
    }

    #[test] // upstream test: kittygfx animation: control negative gap makes frame gapless
    fn kittygfx_animation_control_negative_gap_makes_frame_gapless() {
        let mut storage = ImageStorage::default();
        base(&mut storage, "a=t,f=24,s=1,v=1,i=1;/wAA");
        base(&mut storage, "a=f,i=1,f=24,s=1,v=1;AAD/");
        assert!(exec_input("a=a,i=1,r=2,z=-1", &mut storage).is_none());
        assert_eq!(
            0,
            storage.image_by_id(1).unwrap().animation.as_ref().unwrap().frames[0].gap_ms
        );
    }

    #[test] // upstream test: kittygfx conflicting identifiers are rejected before mutation
    fn kittygfx_conflicting_identifiers_are_rejected_before_mutation() {
        let mut storage = ImageStorage::default();
        base(&mut storage, "a=t,f=24,s=1,v=1,i=1;/wAA");
        let before_images = storage.images.len();
        let before_placements = storage.placements.len();
        for input in [
            "a=d,d=A,i=1,I=2,p=3",
            "a=T,f=24,s=1,v=1,i=1,I=2;AAAA",
            "a=f,i=1,I=2,p=3;AAAA",
            "a=a,i=1,I=2,p=3",
            "a=c,i=1,I=2,p=3",
        ] {
            let resp = exec_input(input, &mut storage).unwrap();
            assert!(!resp.ok());
            assert_eq!(
                "EINVAL: image ID and number are mutually exclusive",
                resp.message
            );
        }
        assert_eq!(before_images, storage.images.len());
        assert_eq!(before_placements, storage.placements.len());
    }

    #[test] // upstream test: kittygfx uppercase id delete preserves image when placement does not match
    fn kittygfx_uppercase_id_delete_preserves_image_when_placement_does_not_match() {
        let mut storage = ImageStorage::default();
        base(&mut storage, "a=t,f=24,s=1,v=1,i=1;AAAA");
        assert!(exec_input("a=d,d=I,i=1,p=7", &mut storage).is_none());
        assert!(storage.image_by_id(1).is_some());
    }

    #[test] // upstream test: kittygfx relative placement with missing parent image
    fn kittygfx_relative_placement_with_missing_parent_image() {
        let mut storage = ImageStorage::default();
        base(&mut storage, "a=t,f=24,s=1,v=1,i=1;AAAA");
        let resp = exec_pin("a=p,i=1,P=9", &mut storage).unwrap();
        assert_eq!("ENOPARENT: parent image not found", resp.message);
    }

    #[test] // upstream test: kittygfx relative placement with missing parent placement
    fn kittygfx_relative_placement_with_missing_parent_placement() {
        let mut storage = ImageStorage::default();
        base(&mut storage, "a=t,f=24,s=1,v=1,i=1;AAAA");
        let resp = exec_pin("a=p,i=1,P=1,Q=7", &mut storage).unwrap();
        assert_eq!("ENOPARENT: parent placement not found", resp.message);
    }

    #[test] // upstream test: kittygfx relative placement cannot parent itself
    fn kittygfx_relative_placement_cannot_parent_itself() {
        let mut storage = ImageStorage::default();
        base(&mut storage, "a=t,f=24,s=1,v=1,i=1;AAAA");
        assert!(exec_pin("a=T,f=24,s=1,v=1,i=1,p=5,C=1;AAAA", &mut storage)
            .unwrap()
            .ok());
        let resp = exec_pin("a=p,i=1,p=5,P=1,Q=5", &mut storage).unwrap();
        assert_eq!("EINVAL: placement cannot be its own parent", resp.message);
    }

    #[test] // upstream test: kittygfx virtual placement with parent rejected before image lookup
    fn kittygfx_virtual_placement_with_parent_rejected_before_image_lookup() {
        let mut storage = ImageStorage::default();
        let resp = exec_pin("a=p,i=9,U=1,P=1", &mut storage).unwrap();
        assert_eq!("EINVAL: virtual placement cannot refer to a parent", resp.message);
    }

}
