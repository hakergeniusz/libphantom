// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/kitty/graphics_image.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Self-contained helpers from upstream `src/terminal/kitty/graphics_image.zig`.
//! The image-loading model itself depends on the unported graphics storage and
//! filesystem/Wuffs seams; only the pure path/name/range predicates land here.

use crate::kitty::graphics_command::{Compression, Format};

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
