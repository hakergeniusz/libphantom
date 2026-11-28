// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/path.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Executable lookup through PATH.

use std::os::unix::fs::PermissionsExt;
use super::EnvMap;

pub const MAX_PATH_BYTES: usize = 4096; // std.Io.Dir.max_path_bytes on Linux

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Io,
    PathTooLong,
    AccessDenied,
}

/// Search for `cmd` in PATH and return the absolute path. If the command
/// already contains a slash it is returned as-is.
pub fn expand(environ_map: &EnvMap, cmd: &str) -> Result<Option<String>, Error> {
    if cmd.contains('/') {
        return Ok(Some(cmd.to_string()));
    }

    let path = match environ_map.get("PATH") {
        Some(path) => path,
        None => return Ok(None),
    };

    let mut seen_eacces = false;
    for search_path in path.split(':') {
        let path_len = search_path.len() + cmd.len() + 1;
        if MAX_PATH_BYTES <= path_len {
            return Err(Error::PathTooLong);
        }

        let full_path = format!("{}/{}", search_path, cmd);
        let meta = match std::fs::metadata(&full_path) {
            Ok(meta) => meta,
            Err(err) => match err.kind() {
                std::io::ErrorKind::NotFound => continue,
                std::io::ErrorKind::PermissionDenied => {
                    // Accumulate this and keep trying other paths.
                    seen_eacces = true;
                    continue;
                }
                _ => return Err(Error::Io),
            },
        };
        if !meta.is_dir() && is_executable(meta.permissions().mode()) {
            return Ok(Some(full_path));
        }
    }

    if seen_eacces {
        return Err(Error::AccessDenied);
    }

    Ok(None)
}

fn is_executable(perms: u32) -> bool {
    perms & 0o111 != 0
}

/// Seam helper retained from T-0006.
pub fn is_absolute(path: &str) -> bool {
    std::path::Path::new(path).is_absolute()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &[(&str, &str)]) -> EnvMap {
        let mut map = super::super::environ_map();
        for (k, v) in pairs {
            map.insert((*k).to_string(), (*v).to_string());
        }
        map
    }

    // upstream test: "expand: hostname" (`uname -n` is the *nix equivalent)
    #[test]
    fn expand_hostname() {
        let map = env(&[]);
        let executable = if cfg!(windows) { "hostname.exe" } else { "uname" };
        let path = expand(&map, executable).unwrap().unwrap();
        assert!(path.len() > executable.len());
    }

    // upstream test: "expand: does not exist"
    #[test]
    fn expand_does_not_exist() {
        let map = env(&[]);
        let path = expand(&map, "thisreallyprobablydoesntexist123").unwrap();
        assert!(path.is_none());
    }

    // upstream test: "expand: slash"
    #[test]
    fn expand_slash() {
        let map = env(&[]);
        let path = expand(&map, "foo/env").unwrap().unwrap();
        assert_eq!(path.len(), 7);
    }

    // upstream test: "expand: reject path without room for null terminator"
    #[test]
    fn expand_reject_path_without_room_for_null_terminator() {
        let mut map = EnvMap::new();
        // The directory, separator and command exactly fill the buffer,
        // leaving no room for the null terminator.
        let search_path = "a".repeat(MAX_PATH_BYTES - "/x".len());
        map.insert("PATH".to_string(), search_path);
        assert_eq!(expand(&map, "x"), Err(Error::PathTooLong));
    }
}
