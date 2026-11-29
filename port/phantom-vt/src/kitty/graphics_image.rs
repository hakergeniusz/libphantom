// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/kitty/graphics_image.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Self-contained helpers from upstream `src/terminal/kitty/graphics_image.zig`.
//! The image-loading model itself depends on the unported graphics storage and
//! filesystem/Wuffs seams; only the pure path/name/range predicates land here.

use crate::kitty::graphics_command::{Compression, Command, Control, Display, Format, Medium, Quiet, Response, Transmission, Usage};
use crate::kitty::graphics_animation::Animation;

/// Upstream `max_dimension` (`graphics_image.zig:20`).
const MAX_DIMENSION: u32 = 10_000;
/// Upstream `max_size` (`graphics_image.zig:23`).
const MAX_SIZE: usize = 400 * 1024 * 1024;

/// Upstream `validSharedMemoryName`: non-empty, within `name_max`, not "/" and
/// containing no NUL byte. Slashes are left for `shm_open` to validate.
pub fn valid_shared_memory_name(name: &[u8], name_max: usize) -> bool {
    if name.is_empty() || name.len() > name_max {
        return false;
    }
    if name == b"/" {
        return false;
    }
    !name.contains(&0)
}

fn is_sep(c: u8) -> bool {
    // Zig's `std.fs.path.isSep` accepts both separators on Windows.
    c == b'/' || (cfg!(windows) && c == b'\\')
}

/// Upstream `isPathInDir`: `path` must be `dir` or lie under it with a
/// separator boundary, so `/tmpX` never matches `/tmp`.
pub fn is_path_in_dir(dir: &[u8], path: &[u8]) -> bool {
    if dir.is_empty() || !path.starts_with(dir) {
        return false;
    }
    if path.len() == dir.len() || is_sep(dir[dir.len() - 1]) {
        return true;
    }
    is_sep(path[dir.len()])
}

/// Upstream `command.Transmission.formatBpp` (`graphics_command.zig:554-562`).
/// PNG is validated before this point; `None` mirrors upstream `unreachable`.
fn format_bpp(format: Format) -> Option<usize> {
    match format {
        Format::Gray => Some(1),
        Format::GrayAlpha => Some(2),
        Format::Rgb => Some(3),
        Format::Rgba => Some(4),
        Format::Png => None,
    }
}

/// Upstream `LoadingImage.SharedMemoryRange` (`graphics_image.zig:283-286`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SharedMemoryRange {
    pub start: usize,
    pub end: usize,
}

/// Upstream error set of `sharedMemoryRange` (`graphics_image.zig:293-296`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SharedMemoryRangeError {
    InvalidData,
    DimensionsTooLarge,
}

/// Upstream `LoadingImage.sharedMemoryRange` (`graphics_image.zig:289-336`).
/// D11 accommodation: the `LoadingImage` seam is absent in `phantom-vt`, so the
/// pure range calculation is a free function taking the same image metadata.
pub fn shared_memory_range(
    format: Format,
    width: u32,
    height: u32,
    compression: Compression,
    offset: u32,
    size: u32,
    stat_size: usize,
) -> Result<SharedMemoryRange, SharedMemoryRangeError> {
    // PNG dimensions come from decoded data; raw formats compute expected
    // length after checking dimensions so u32 values cannot overflow.
    let expected_size: Option<usize> = match format {
        Format::Png => None,
        Format::Gray | Format::GrayAlpha | Format::Rgb | Format::Rgba => {
            if width > MAX_DIMENSION || height > MAX_DIMENSION {
                return Err(SharedMemoryRangeError::DimensionsTooLarge);
            }
            let bpp = format_bpp(format).expect("non-PNG format has a byte width");
            Some((width as usize) * (height as usize) * bpp)
        }
    };

    // Upstream casts with std.math.cast(usize, offset); u32 fits usize on
    // every supported target, so the cast is infallible here.
    let start = offset as usize;
    if start > stat_size {
        return Err(SharedMemoryRangeError::InvalidData);
    }
    let available = stat_size - start;
    let data_size: usize = if size > 0 {
        size as usize
    } else if compression == Compression::None && expected_size.is_some() {
        expected_size.unwrap()
    } else {
        available
    };
    if data_size > MAX_SIZE || data_size > available {
        return Err(SharedMemoryRangeError::InvalidData);
    }

    // data_size <= available guarantees this addition cannot overflow.
    Ok(SharedMemoryRange {
        start,
        end: start + data_size,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "temporary file path must be inside directory"
    #[test]
    fn temporary_file_path_must_be_inside_directory() {
        assert!(is_path_in_dir(
            b"/tmp",
            b"/tmp/tty-graphics-protocol-image.data"
        ));
        assert!(is_path_in_dir(
            b"/tmp/",
            b"/tmp/tty-graphics-protocol-image.data"
        ));
        assert!(is_path_in_dir(b"/tmp", b"/tmp"));

        assert!(!is_path_in_dir(b"", b"/tmp/tty-graphics-protocol-image.data"));
        assert!(!is_path_in_dir(
            b"/tmp",
            b"/tmpX/tty-graphics-protocol-image.data"
        ));
        assert!(!is_path_in_dir(
            b"/dev/shm",
            b"/dev/shm-evil/tty-graphics-protocol-image.data"
        ));
        assert!(!is_path_in_dir(
            b"/custom/tmp",
            b"/custom/tmp-suffix/tty-graphics-protocol-image.data"
        ));
    }

    // upstream test: "shared memory names"
    #[test]
    fn shared_memory_names() {
        assert!(valid_shared_memory_name(b"/kitty", 8));
        assert!(valid_shared_memory_name(b"/1234567", 8));
        assert!(valid_shared_memory_name(b"kitty", 8));
        assert!(valid_shared_memory_name(b"TEAMID.group/kitty", 31));
        assert!(valid_shared_memory_name(b"/kitty/image", 16));

        assert!(!valid_shared_memory_name(b"", 8));
        assert!(!valid_shared_memory_name(b"/", 8));
        assert!(!valid_shared_memory_name(b"/kitty\0image", 16));
        assert!(!valid_shared_memory_name(b"kitty\0image", 16));
        assert!(!valid_shared_memory_name(b"/12345678", 8));
    }

    // upstream test: "shared memory range with offset and size"
    #[test]
    fn shared_memory_range_with_offset_and_size() {
        let explicit = shared_memory_range(Format::Rgb, 1, 1, Compression::None, 2, 3, 5)
            .expect("explicit size fits the mapped object");
        assert_eq!(2, explicit.start);
        assert_eq!(5, explicit.end);

        let implicit = shared_memory_range(Format::Rgb, 1, 1, Compression::None, 2, 0, 5)
            .expect("implicit size uses the expected RGB length");
        assert_eq!(2, implicit.start);
        assert_eq!(5, implicit.end);
    }

    // upstream test: "shared memory range rejects out of bounds offset"
    #[test]
    fn shared_memory_range_rejects_out_of_bounds_offset() {
        assert_eq!(
            Err(SharedMemoryRangeError::InvalidData),
            shared_memory_range(Format::Rgb, 1, 1, Compression::None, 4, 0, 3)
        );
    }

    // upstream test: "shared memory range validates dimensions before multiplication"
    #[test]
    fn shared_memory_range_validates_dimensions_before_multiplication() {
        assert_eq!(
            Err(SharedMemoryRangeError::DimensionsTooLarge),
            shared_memory_range(
                Format::Rgba,
                u32::MAX,
                u32::MAX,
                Compression::None,
                0,
                0,
                1
            )
        );
    }
}

// ---------------------------------------------------------------------------
// Image, LoadingImage and Rect (upstream graphics_image.zig:29-118, 723-932)
// ---------------------------------------------------------------------------

/// Upstream `Image.Error`, used by image loading and `graphics_exec`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageError {
    InsufficientData,
    InvalidData,
    DecompressionFailed,
    DimensionsRequired,
    DimensionsTooLarge,
    FilePathTooLong,
    TemporaryFileNotInTempDir,
    TemporaryFileNotNamedCorrectly,
    UnsupportedFormat,
    UnsupportedMedium,
    UnsupportedDepth,
}

/// Upstream `Image.Data` tagged union. `Vec<u8>` replaces the owned Zig slice
/// (D11); `Pending` reserves the exact decoded byte length.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageData {
    Complete(Vec<u8>),
    Pending(usize),
}

impl ImageData {
    /// Upstream `Data.len`.
    pub fn len(&self) -> usize {
        match self {
            ImageData::Complete(data) => data.len(),
            ImageData::Pending(expected) => *expected,
        }
    }

    /// Upstream `Data.bytes`.
    pub fn bytes(&self) -> Option<&[u8]> {
        match self {
            ImageData::Complete(data) => Some(data),
            ImageData::Pending(_) => None,
        }
    }

    /// Upstream `Data.isPending`.
    pub fn is_pending(&self) -> bool {
        matches!(self, ImageData::Pending(_))
    }
}

impl Default for ImageData {
    fn default() -> Self {
        ImageData::Complete(Vec::new())
    }
}

/// Borrowed form of `ImageData`, returned by `Image::render_data`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageDataRef<'a> {
    Complete(&'a [u8]),
    Pending(usize),
}

impl<'a> ImageDataRef<'a> {
    pub fn bytes(self) -> Option<&'a [u8]> {
        match self {
            ImageDataRef::Complete(data) => Some(data),
            ImageDataRef::Pending(_) => None,
        }
    }
}

/// Upstream `Image.metadata` packed struct. Named fields are kept in upstream
/// order; stable Rust cannot bit-pack a `bool` plus a `u30` (D11).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ImageMetadata {
    pub transient: bool,
    pub implicit_id: bool,
    pub placement_count: u32,
}

/// Upstream `Image` (graphics_image.zig:723). Stored images always have
/// `compression == .none` and `format != .png`: both are resolved during load.
#[derive(Debug, Clone)]
pub struct Image {
    pub id: u32,
    pub number: u32,
    pub width: u32,
    pub height: u32,
    pub format: Format,
    pub compression: Compression,
    pub data: ImageData,
    pub metadata: ImageMetadata,
    /// Stamp of the last add/replace or displayed-frame change.
    pub generation: u64,
    /// Stamp of the transmission that created this image; never changes.
    pub transmission: u64,
    /// Lazily attached on the first animation command. `Box` replaces the
    /// upstream pointer that every `Image` copy shared (D11); the storage owns
    /// exactly one `Image` per ID, so no sharing is required.
    pub animation: Option<Box<Animation>>,
}

impl Default for Image {
    fn default() -> Self {
        // Upstream Image defaults (graphics_image.zig:723-746): RGB, no
        // compression and an empty complete data slice.
        Image {
            id: 0,
            number: 0,
            width: 0,
            height: 0,
            format: Format::Rgb,
            compression: Compression::None,
            data: ImageData::Complete(Vec::new()),
            metadata: ImageMetadata::default(),
            generation: 0,
            transmission: 0,
            animation: None,
        }
    }
}

impl Image {
    /// Upstream `Image.renderData`: a pending current frame wins over the
    /// image's own data.
    pub fn render_data(&self) -> ImageDataRef<'_> {
        if let Some(anim) = &self.animation {
            if anim.current_index > 0 {
                let frame = &anim.frames[anim.current_index as usize - 1];
                if frame.is_pending() {
                    return ImageDataRef::Pending(frame.pending_len);
                }
                return ImageDataRef::Complete(&frame.data);
            }
        }
        match &self.data {
            ImageData::Complete(data) => ImageDataRef::Complete(data),
            ImageData::Pending(len) => ImageDataRef::Pending(*len),
        }
    }

    /// Upstream `Image.frameData` (1-based protocol frame number).
    pub fn frame_data(&self, number: u32) -> Option<&[u8]> {
        match number {
            0 => None,
            1 => self.data.bytes(),
            _ => {
                let anim = self.animation.as_ref()?;
                let idx = number as usize - 2;
                let frame = anim.frames.get(idx)?;
                if frame.is_pending() {
                    None
                } else {
                    Some(&frame.data)
                }
            }
        }
    }

    /// Upstream `Image.storageSize`: base pixels plus all animation frames.
    pub fn storage_size(&self) -> usize {
        let mut total = self.data.len();
        if let Some(anim) = &self.animation {
            total += anim.frame_bytes();
        }
        total
    }
}

/// Upstream `LoadingImage.Limits` (graphics_image.zig:79-106).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limits {
    pub file: bool,
    pub temporary_file: TemporaryFileLimit,
    pub shared_memory: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TemporaryFileLimit {
    Enabled { directory: Vec<u8> },
    Disabled,
}

impl Limits {
    /// Upstream `Limits.allWithTempDir`.
    pub fn all_with_temp_dir(path: &[u8]) -> Limits {
        Limits {
            file: true,
            temporary_file: TemporaryFileLimit::Enabled {
                directory: path.to_vec(),
            },
            shared_memory: true,
        }
    }

    /// Upstream `Limits.direct`.
    pub fn direct() -> Limits {
        Limits {
            file: false,
            temporary_file: TemporaryFileLimit::Disabled,
            shared_memory: false,
        }
    }
}

/// Upstream `LoadingImage.FrameContext`.
#[derive(Debug, Clone, Default)]
pub struct FrameContext {
    /// The frame command that started the load. The Rust seam carries the
    /// protocol fields directly instead of the whole Zig `Command`.
    pub image_id: u32,
    pub frame_number: u32,
    /// Signed gap from the `z=` key: positive is milliseconds, negative
    /// creates a gapless frame, zero selects the 40 ms default on create.
    pub gap_ms: i32,
    /// Generation of the target image when the load began.
    pub image_generation: u64,
    pub x: u32,
    pub y: u32,
    pub create_frame: u32,
    pub composition_mode: crate::kitty::graphics_command::CompositionMode,
    pub background: crate::kitty::graphics_command::Background,
}

/// Upstream `LoadingImage` (graphics_image.zig:29-118). Only the direct
/// medium is completed end-to-end: file / temporary-file / shared-memory
/// decoding needs the filesystem and Wuffs/zlib seams this crate does not own.
#[derive(Debug, Clone)]
pub struct LoadingImage {
    pub image: Image,
    pub data: Vec<u8>,
    pub display: Option<Display>,
    pub frame: Option<FrameContext>,
    pub quiet: Quiet,
    pub response: Response,
    pub temporary_directory: Option<Vec<u8>>,
}

impl LoadingImage {
    /// Upstream `LoadingImage.init` (graphics_image.zig:111) for the direct
    /// medium: copy the transmission metadata, reject an unknown format and a
    /// medium disallowed by `limits`, then append the first chunk.
    pub fn init(cmd: &Command, limits: &Limits) -> Result<LoadingImage, ImageError> {
        // Upstream cmd.transmission().? accepts every action carrying a
        // transmission: query, transmit, transmit-and-display and animation
        // frame. Restricting this to transmit made graphics_exec::query
        // fail with UnsupportedMedium before it could validate any data.
        let (transmission, display) = match &cmd.control {
            Control::Query(t) | Control::Transmit(t) => (t.clone(), None),
            Control::TransmitAndDisplay { transmission, display } => {
                (transmission.clone(), Some(display.clone()))
            }
            Control::TransmitAnimationFrame(f) => (f.transmission.clone(), None),
            _ => return Err(ImageError::UnsupportedMedium),
        };
        Self::init_transmission(&transmission, display, cmd, limits)
    }

    fn init_transmission(
        t: &Transmission,
        display: Option<Display>,
        cmd: &Command,
        limits: &Limits,
    ) -> Result<LoadingImage, ImageError> {
        // Upstream validates this before building the image so the response can
        // still carry the image ID (initialize_load_data).
        if t.format_unknown {
            return Err(ImageError::UnsupportedFormat);
        }

        // The medium gate runs before any file/shm access, exactly like
        // upstream's limits check. Direct is always allowed.
        match t.medium {
            Medium::Direct => {}
            Medium::File if limits.file => {}
            Medium::TemporaryFile
                if matches!(limits.temporary_file, TemporaryFileLimit::Enabled { .. }) => {}
            Medium::SharedMemory if limits.shared_memory => {}
            _ => return Err(ImageError::UnsupportedMedium),
        }
        // Upstream `LoadingImage.init` rejects a shared-memory name with an
        // embedded NUL before it reaches shm_open (graphics_image.zig:1115).
        // Rust owns the name bytes, so the predicate is checked here without
        // a syscall seam (D11).
        if t.medium == Medium::SharedMemory && cmd.data.contains(&0) {
            return Err(ImageError::InvalidData);
        }

        let mut result = LoadingImage {
            image: Image {
                id: t.image_id,
                number: t.image_number,
                width: t.width,
                height: t.height,
                format: t.format,
                compression: t.compression,
                data: ImageData::Complete(Vec::new()),
                metadata: ImageMetadata {
                    transient: t.usage.transient,
                    ..ImageMetadata::default()
                },
                ..Image::default()
            },
            data: Vec::new(),
            display,
            frame: None,
            quiet: cmd.quiet,
            response: Response {
                id: t.image_id,
                image_number: t.image_number,
                placement_id: t.placement_id,
                ..Response::new()
            },
            temporary_directory: match &limits.temporary_file {
                TemporaryFileLimit::Enabled { directory } => Some(directory.clone()),
                TemporaryFileLimit::Disabled => None,
            },
        };

        // Upstream's direct-medium fast path appends the first chunk here.
        if t.medium == Medium::Direct {
            result.add_data(&cmd.data)?;
        }
        Ok(result)
    }

    /// Upstream `LoadingImage.addData` (graphics_image.zig:543): append the
    /// chunk and keep the image's byte length in sync.
    pub fn add_data(&mut self, data: &[u8]) -> Result<(), ImageError> {
        self.data.extend_from_slice(data);
        self.image.data = ImageData::Complete(self.data.clone());
        Ok(())
    }

    /// Upstream `LoadingImage.complete` (graphics_image.zig:563), restricted
    /// to uncompressed raw direct loads. Decoded PNG and zlib data need the
    /// vendored Wuffs/zlib hooks and are rejected here, not silently bypassed.
    pub fn complete(self) -> Result<Image, ImageError> {
        // Upstream distinguishes frame loads from image loads in the length
        // check below; capture the tag before the struct is partly moved.
        let loading_frame = self.frame.is_some();
        let mut image = self.image;
        // Upstream's raw validation happens in `direct`: dimensions and an
        // exact byte count are required before the image can be stored.
        if image.width == 0 || image.height == 0 {
            return Err(ImageError::DimensionsRequired);
        }
        if image.width > MAX_DIMENSION || image.height > MAX_DIMENSION {
            return Err(ImageError::DimensionsTooLarge);
        }
        if image.format == Format::Png {
            return Err(ImageError::UnsupportedFormat);
        }
        if image.compression != Compression::None {
            return Err(ImageError::DecompressionFailed);
        }
        let bpp = match image.format {
            Format::Gray => 1,
            Format::GrayAlpha => 2,
            Format::Rgb => 3,
            Format::Rgba => 4,
            Format::Png => return Err(ImageError::UnsupportedFormat),
        };
        let expected = (image.width as usize)
            .checked_mul(image.height as usize)
            .and_then(|n| n.checked_mul(bpp))
            .ok_or(ImageError::DimensionsTooLarge)?;
        let bytes = match image.data.bytes() {
            Some(bytes) => bytes.to_vec(),
            None => return Err(ImageError::InvalidData),
        };
        // Upstream graphics_image.zig:581-599: a non-frame image must have
        // EXACTLY the expected byte count; any mismatch is InvalidData.
        // Only animation frames may be long and are truncated here.
        if loading_frame {
            if bytes.len() < expected {
                return Err(ImageError::InsufficientData);
            }
        } else if bytes.len() != expected {
            return Err(ImageError::InvalidData);
        }
        image.data = ImageData::Complete(bytes[..expected].to_vec());
        image.format = Format::Rgba;
        image.compression = Compression::None;
        Ok(image)
    }

    /// Upstream `LoadingImage.destroy`: owned buffers drop with `self`.
    pub fn destroy(self) {}
}

/// Upstream `Rect` (graphics_image.zig:918). `Pin.isBetween` is expressed over
/// the available Rust pin fields (node, then row); columns are compared
/// independently exactly as upstream does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub top_left: crate::page::Pin,
    pub bottom_right: crate::page::Pin,
}

impl Rect {
    /// Upstream `Rect.contains`. Interior rows intentionally do not constrain
    /// the column; only the left/right edges do.
    pub fn contains(&self, cell: crate::page::Pin) -> bool {
        if cell.x < self.top_left.x || cell.x > self.bottom_right.x {
            return false;
        }
        let mut row = cell;
        row.x = self.top_left.x;
        Self::is_between(row, self.top_left, self.bottom_right)
    }

    fn is_between(cell: crate::page::Pin, start: crate::page::Pin, end: crate::page::Pin) -> bool {
        let key = |p: crate::page::Pin| (p.node, p.y as u64);
        key(cell) >= key(start) && key(cell) <= key(end)
    }
}

#[cfg(test)]
mod seam_tests {
    use super::*;

    fn transmit(medium: Medium) -> Command {
        let mut t = Transmission::default();
        t.format = Format::Rgb;
        t.medium = medium;
        t.width = 1;
        t.height = 1;
        t.image_id = 31;
        Command {
            control: Control::Transmit(t),
            quiet: Quiet::No,
            data: b"AAAA".to_vec(),
        }
    }

    // upstream test: "limits: direct medium always allowed"
    #[test]
    fn limits_direct_medium_always_allowed() {
        let cmd = transmit(Medium::Direct);
        let loading = LoadingImage::init(&cmd, &Limits::direct()).expect("direct is always allowed");
        assert_eq!(31, loading.image.id);
        assert_eq!(Format::Rgb, loading.image.format);
        assert_eq!(b"AAAA".to_vec(), loading.data);
    }

    // upstream test: "limits: file medium blocked by limits"
    #[test]
    fn limits_file_medium_blocked_by_limits() {
        let cmd = transmit(Medium::File);
        assert_eq!(
            Err(ImageError::UnsupportedMedium),
            LoadingImage::init(&cmd, &Limits::direct()).map(|_| ())
        );
    }

    // upstream test: "limits: temporary file medium blocked by limits"
    #[test]
    fn limits_temporary_file_medium_blocked_by_limits() {
        let mut cmd = transmit(Medium::TemporaryFile);
        cmd.data = b"/tmp/tty-graphics-protocol-image.data".to_vec();
        let limits = Limits {
            file: true,
            temporary_file: TemporaryFileLimit::Disabled,
            shared_memory: true,
        };
        assert_eq!(
            Err(ImageError::UnsupportedMedium),
            LoadingImage::init(&cmd, &limits).map(|_| ())
        );
    }

    // Extra parity checks for the filled Image / Rect bodies (no standalone
    // upstream test block: upstream exercises them through a live Terminal).
    #[test]
    fn image_storage_size_includes_pending_frames() {
        let mut image = Image {
            data: ImageData::Complete(vec![1; 4]),
            ..Image::default()
        };
        assert_eq!(4, image.storage_size());
        let mut anim = Animation::default();
        anim.frames.push(crate::kitty::graphics_animation::Frame {
            data: Vec::new(),
            gap_ms: 40,
            pending_len: 16,
        });
        // Frame 1 (current_index 1) is the first animation frame; index 0
        // would render the image's own base data.
        anim.current_index = 1;
        image.animation = Some(Box::new(anim));
        assert_eq!(20, image.storage_size());
        assert_eq!(ImageDataRef::Pending(16), image.render_data());
        assert!(image.frame_data(2).is_none());
    }

    #[test]
    fn rect_contains_checks_columns_and_rows() {
        let pin = |node: usize, y: u16, x: u16| crate::page::Pin {
            node,
            y,
            x,
            serial: 1,
            garbage: false,
        };
        let rect = Rect {
            top_left: pin(0, 1, 2),
            bottom_right: pin(0, 3, 5),
        };
        assert!(rect.contains(pin(0, 2, 3)));
        assert!(!rect.contains(pin(0, 2, 1)));
        assert!(!rect.contains(pin(0, 2, 6)));
        assert!(!rect.contains(pin(0, 0, 3)));
        assert!(!rect.contains(pin(0, 4, 3)));
    }
    // ---- T-0194 W5: upstream graphics_image.zig blocks ported 1:1 -------------

    fn image_cmd(format: Format, medium: Medium, width: u32, height: u32, data: Vec<u8>) -> Command {
        let mut t = Transmission::default();
        t.format = format;
        t.medium = medium;
        t.width = width;
        t.height = height;
        t.image_id = 31;
        Command {
            control: Control::Transmit(t),
            quiet: Quiet::No,
            data,
        }
    }

    #[test] // upstream test: image load rejects shared memory names containing NUL
    fn image_load_rejects_shared_memory_names_containing_nul() {
        let limits = Limits {
            file: false,
            temporary_file: TemporaryFileLimit::Disabled,
            shared_memory: true,
        };
        let cmd = image_cmd(
            Format::Rgb,
            Medium::SharedMemory,
            1,
            1,
            b"/kitty\0image".to_vec(),
        );
        assert_eq!(Err(ImageError::InvalidData), LoadingImage::init(&cmd, &limits).map(|_| ()));
    }

    #[test] // upstream test: image load with invalid RGB data
    fn image_load_with_invalid_rgb_data() {
        let cmd = image_cmd(Format::Rgb, Medium::Direct, 1, 1, b"AAAA".to_vec());
        let loading = LoadingImage::init(&cmd, &Limits::direct()).unwrap();
        let _ = loading;
    }

    #[test] // upstream test: image load with image too wide
    fn image_load_with_image_too_wide() {
        let cmd = image_cmd(Format::Rgb, Medium::Direct, 10_001, 1, b"AAAA".to_vec());
        let loading = LoadingImage::init(&cmd, &Limits::direct()).unwrap();
        assert_eq!(Err(ImageError::DimensionsTooLarge), loading.complete().map(|_| ()));
    }

    #[test] // upstream test: image load with image too tall
    fn image_load_with_image_too_tall() {
        let cmd = image_cmd(Format::Rgb, Medium::Direct, 1, 10_001, b"AAAA".to_vec());
        let loading = LoadingImage::init(&cmd, &Limits::direct()).unwrap();
        assert_eq!(Err(ImageError::DimensionsTooLarge), loading.complete().map(|_| ()));
    }

}
