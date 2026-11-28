// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/file.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! File descriptor limits and temporary path helpers.

use std::os::raw::{c_int, c_ulong};
use super::EnvMap;

const RLIMIT_NOFILE: c_int = 7;
const RLIM_INFINITY: u64 = u64::MAX;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Rlimit {
    pub cur: c_ulong,
    pub max: c_ulong,
}

extern "C" {
    fn getrlimit(resource: c_int, rlim: *mut Rlimit) -> c_int;
    fn setrlimit(resource: c_int, rlim: *const Rlimit) -> c_int;
}

pub fn rlimit() -> Option<Rlimit> {
    let mut lim = Rlimit { cur: 0, max: 0 };
    if unsafe { getrlimit(RLIMIT_NOFILE, &mut lim) } != 0 {
        return None;
    }
    Some(lim)
}

/// Maximize the number of file descriptors we can have open. Each window
/// consumes at least a handful of fds. Returns the previous limit.
pub fn fix_max_files() -> Option<Rlimit> {
    let old = rlimit()?;

    // If we're already at the max, we're done.
    if old.cur >= old.max {
        return Some(old);
    }

    // Do a binary search for the limit.
    let mut lim = old;
    let mut min = lim.cur;
    let mut max: u64 = 1 << 20;
    // If there's a defined upper bound, don't search, just set it.
    if lim.max as u64 != RLIM_INFINITY {
        min = lim.max as u64;
        max = lim.max as u64;
    }

    loop {
        lim.cur = (min + (max - min) / 2) as c_ulong;
        if unsafe { setrlimit(RLIMIT_NOFILE, &lim) } == 0 {
            min = lim.cur as u64;
        } else {
            max = lim.cur as u64;
        }
        if min + 1 >= max {
            break;
        }
    }
    Some(old)
}

pub fn restore_max_files(lim: Rlimit) {
    unsafe {
        setrlimit(RLIMIT_NOFILE, &lim);
    }
}

/// Return the recommended path for temporary files, stripping trailing path
/// separators so callers can safely join with their own separator.
pub fn alloc_tmp_dir(environ_map: &EnvMap) -> String {
    let tmpdir = environ_map
        .get("TMPDIR")
        .or_else(|| environ_map.get("TMP"))
        .map(String::as_str)
        .unwrap_or("/tmp");
    tmpdir.trim_end_matches('/').to_string()
}

const RANDOM_BASENAME_BYTES: usize = 16;
pub const RANDOM_BASENAME_LEN: usize = 22; // base64 url-safe, no padding

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RandomBasenameError {
    BufferTooSmall,
}

fn random_bytes(buf: &mut [u8; RANDOM_BASENAME_BYTES]) -> bool {
    use std::io::Read;
    if let Ok(mut file) = std::fs::File::open("/dev/urandom") {
        return file.read_exact(buf).is_ok();
    }
    false
}

/// Write a random filesystem-safe base64 basename into `buf`.
pub fn random_basename(buf: &mut [u8]) -> Result<&[u8], RandomBasenameError> {
    if buf.len() < RANDOM_BASENAME_LEN {
        return Err(RandomBasenameError::BufferTooSmall);
    }
    let mut rand_buf = [0u8; RANDOM_BASENAME_BYTES];
    if !random_bytes(&mut rand_buf) {
        // Best-effort fallback; still filesystem safe.
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        rand_buf.copy_from_slice(&now.to_le_bytes());
    }
    const ALPHABET: &[u8; 64] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = 0;
    let mut i = 0;
    while i + 3 <= rand_buf.len() {
        let n = ((rand_buf[i] as u32) << 16) | ((rand_buf[i + 1] as u32) << 8) | rand_buf[i + 2] as u32;
        buf[out] = ALPHABET[((n >> 18) & 63) as usize];
        buf[out + 1] = ALPHABET[((n >> 12) & 63) as usize];
        buf[out + 2] = ALPHABET[((n >> 6) & 63) as usize];
        buf[out + 3] = ALPHABET[(n & 63) as usize];
        out += 4;
        i += 3;
    }
    // 16 bytes -> 22 chars (last group of 1 byte yields 2 chars).
    let n = (rand_buf[15] as u32) << 16;
    buf[out] = ALPHABET[((n >> 18) & 63) as usize];
    buf[out + 1] = ALPHABET[((n >> 12) & 63) as usize];
    Ok(&buf[..RANDOM_BASENAME_LEN])
}

/// Return a freshly built (not created) path `{TMPDIR}/{prefix}{random}`.
pub fn random_tmp_path(prefix: &str) -> String {
    let mut name_buf = [0u8; RANDOM_BASENAME_LEN];
    let basename = random_basename(&mut name_buf).unwrap();
    let base = alloc_tmp_dir(&super::environ_map());
    format!("{}/{}{}", base, prefix, String::from_utf8_lossy(basename))
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: randomBasename
    #[test]
    fn random_basename_test() {
        let mut buf = [0u8; RANDOM_BASENAME_LEN];
        let name = random_basename(&mut buf).unwrap();
        assert_eq!(name.len(), RANDOM_BASENAME_LEN);
        for &c in name {
            assert!(c.is_ascii_alphanumeric() || c == b'-' || c == b'_');
        }
        let mut small = [0u8; RANDOM_BASENAME_LEN - 1];
        assert_eq!(random_basename(&mut small), Err(RandomBasenameError::BufferTooSmall));
    }
}
