// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/kitty/graphics_image.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Self-contained helpers from upstream `src/terminal/kitty/graphics_image.zig`.
//! The image-loading model itself depends on the unported graphics storage and
//! filesystem/Wuffs seams; only the two pure path/name predicates land here.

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
}
