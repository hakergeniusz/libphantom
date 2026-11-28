// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/cgroup.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! cgroup lookup through /proc (Linux).

/// Returns the path to the cgroup for the given pid by reading the first line
/// of /proc/<pid>/cgroup and taking the third field.
pub fn current<'a>(buf: &'a mut [u8], pid: u32) -> Option<&'a str> {
    let path = format!("/proc/{}/cgroup", pid);
    let file = std::fs::File::open(path).ok()?;
    use std::io::Read;
    let mut reader = std::io::BufReader::new(file);
    let len = reader.read(buf).ok()?;
    let contents = &buf[..len];
    let idx = contents.iter().rposition(|&b| b == b':')?;
    let tail = &contents[idx + 1..];
    let mut end = tail.len();
    while end > 0 && matches!(tail[end - 1], b' ' | b'\r' | b'\n') {
        end -= 1;
    }
    std::str::from_utf8(&tail[..end]).ok()
}

/// Seam helper retained from T-0006: whether this host uses cgroup v2.
pub fn is_v2() -> bool {
    let mut buf = [0u8; 64];
    match current(&mut buf, std::process::id()) {
        Some(path) => path.starts_with('/'),
        None => false,
    }
}
