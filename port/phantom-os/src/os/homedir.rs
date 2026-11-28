// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/homedir.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Home directory detection and tilde expansion (Linux arms).

use super::{passwd, EnvMap};

pub const MAX_PATH_BYTES: usize = 4096; // std.Io.Dir.max_path_bytes on Linux

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The output buffer is not large enough to store the value.
    BufferTooSmall,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpandError {
    HomeDetectionFailed,
    BufferTooSmall,
}

/// Determine the home directory for the currently executing user. This is
/// generally an expensive process so the value should be cached.
pub fn home(environ_map: &EnvMap, buf: &mut [u8]) -> Result<Option<String>, Error> {
    home_unix(environ_map, buf)
}

fn home_unix(environ_map: &EnvMap, buf: &mut [u8]) -> Result<Option<String>, Error> {
    // First: if we have a HOME env var, then we use that.
    if let Some(result) = environ_map.get("HOME") {
        if buf.len() < result.len() {
            return Err(Error::BufferTooSmall);
        }
        buf[..result.len()].copy_from_slice(result.as_bytes());
        return Ok(Some(result.clone()));
    }

    // macOS NSFileManager lookup is deferred on Linux.

    // Everything below here requires temporary storage.
    let mut temp_buf = [0u8; 1024];

    // We try passwd.
    if let Ok(entry) = passwd::get(&mut temp_buf) {
        if let Some(result) = entry.home {
            if buf.len() < result.len() {
                return Err(Error::BufferTooSmall);
            }
            buf[..result.len()].copy_from_slice(result.as_bytes());
            return Ok(Some(result));
        }
    }

    // If all else fails, have the shell tell us.
    let mut cmd = std::process::Command::new("/bin/sh");
    cmd.args(["-c", "cd && pwd"]);
    cmd.env_clear();
    for (k, v) in environ_map {
        cmd.env(k, v);
    }
    if let Ok(output) = cmd.output() {
        if output.status.success() {
            let result = trim_space(&output.stdout);
            if buf.len() < result.len() {
                return Err(Error::BufferTooSmall);
            }
            buf[..result.len()].copy_from_slice(result);
            return Ok(Some(String::from_utf8_lossy(result).into_owned()));
        }
    }

    Ok(None)
}

fn trim_space(input: &[u8]) -> &[u8] {
    let mut start = 0;
    let mut end = input.len();
    while start < end && matches!(input[start], b' ' | b'\n' | b'\t') {
        start += 1;
    }
    while end > start && matches!(input[end - 1], b' ' | b'\n' | b'\t') {
        end -= 1;
    }
    &input[start..end]
}

/// Expands a path that starts with a tilde (~) to the home directory of the
/// current user.
pub fn expand_home(environ_map: &EnvMap, path: &str, buf: &mut [u8]) -> Result<String, ExpandError> {
    expand_home_unix(environ_map, path, buf)
}

fn expand_home_unix(environ_map: &EnvMap, path: &str, buf: &mut [u8]) -> Result<String, ExpandError> {
    if !path.starts_with("~/") {
        return Ok(path.to_string());
    }
    let home_dir = match home(environ_map, buf) {
        Ok(Some(home_)) => home_,
        _ => return Err(ExpandError::HomeDetectionFailed),
    };
    let rest = &path[1..]; // skip the ~
    let expanded_len = home_dir.len() + rest.len();
    if expanded_len > buf.len() {
        return Err(ExpandError::BufferTooSmall);
    }
    buf[home_dir.len()..expanded_len].copy_from_slice(rest.as_bytes());
    Ok(String::from_utf8_lossy(&buf[..expanded_len]).into_owned())
}

/// Seam helper retained from T-0006: home directory for the current env.
pub fn home_string() -> String {
    let map = super::environ_map();
    let mut buf = [0u8; MAX_PATH_BYTES];
    home(&map, &mut buf).ok().flatten().unwrap_or_default()
}

/// Seam helper retained from T-0006: tilde expansion for the current env.
pub fn expand_home_string(path: &str) -> String {
    let map = super::environ_map();
    let mut buf = [0u8; MAX_PATH_BYTES];
    expand_home(&map, path, &mut buf).unwrap_or_else(|_| path.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "expandHomeUnix"
    #[test]
    fn expand_home_unix_test() {
        if cfg!(windows) {
            return;
        }
        let map = super::super::environ_map();
        let mut buf = [0u8; MAX_PATH_BYTES];
        let home_dir = expand_home_unix(&map, "~/", &mut buf).unwrap();
        // Joining ~ with / leaves a trailing separator (e.g. /home/user/).
        assert_eq!(home_dir.as_bytes()[home_dir.len() - 1], b'/');
        assert!(home_dir.ends_with('/'));

        let downloads = expand_home_unix(&map, "~/Downloads/shader.glsl", &mut buf).unwrap();
        let expected_downloads = format!("{}Downloads/shader.glsl", home_dir);
        assert_eq!(downloads, expected_downloads);

        assert_eq!(expand_home_unix(&map, "~", &mut buf).unwrap(), "~");
        assert_eq!(expand_home_unix(&map, "~abc/", &mut buf).unwrap(), "~abc/");
        assert_eq!(expand_home_unix(&map, "/home/user", &mut buf).unwrap(), "/home/user");
        assert_eq!(expand_home_unix(&map, "", &mut buf).unwrap(), "");

        // Buffer large enough for the home dir but not the expanded path.
        let mut small_buf = vec![0u8; home_dir.len()];
        assert_eq!(
            expand_home_unix(&map, "~/Downloads", &mut small_buf),
            Err(ExpandError::BufferTooSmall)
        );
    }

    // upstream test: anonymous test in homedir.zig:175
    #[test]
    fn home_detect() {
        let map = super::super::environ_map();
        let mut buf = [0u8; 1024];
        let result = home(&map, &mut buf).unwrap();
        assert!(result.is_some());
        assert!(!result.unwrap().is_empty());
    }
}
