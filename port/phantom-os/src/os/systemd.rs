// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/systemd.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! systemd service detection and sd_notify protocol (Linux).

use std::os::raw::{c_int, c_void};
use super::EnvMap;

extern "C" {
    fn getppid() -> c_int;
    fn socket(domain: c_int, kind: c_int, protocol: c_int) -> c_int;
    fn connect(fd: c_int, addr: *const c_void, len: u32) -> c_int;
    fn write(fd: c_int, buf: *const c_void, count: usize) -> isize;
    fn close(fd: c_int) -> c_int;
    fn clock_gettime(clock_id: c_int, tp: *mut Timespec) -> c_int;
}

const AF_UNIX: c_int = 1;
const SOCK_DGRAM: c_int = 2;
const SOCK_CLOEXEC: c_int = 0x80000;
const TASK_COMM_LEN: usize = 16;

#[repr(C)]
struct Timespec {
    tv_sec: i64,
    tv_nsec: i64,
}

/// Returns true if the program was launched as a systemd service.
pub fn launched_by_systemd(environ_map: &EnvMap) -> bool {
    if !environ_map.contains_key("INVOCATION_ID") || !environ_map.contains_key("JOURNAL_STREAM") {
        return false;
    }
    let ppid = unsafe { getppid() };
    if ppid == 1 {
        return true;
    }
    let comm_path = format!("/proc/{}/comm", ppid);
    let mut buf = [0u8; TASK_COMM_LEN];
    let Ok(mut file) = std::fs::File::open(&comm_path) else {
        return false;
    };
    use std::io::Read;
    let Ok(size) = file.read(&mut buf) else {
        return false;
    };
    let data = &buf[..size];
    let data = data.strip_suffix(b"\n").unwrap_or(data);
    data == b"systemd"
}

/// Send a message to the UNIX socket in NOTIFY_SOCKET, if set.
fn send(message: &str) {
    let socket_path = match std::env::var("NOTIFY_SOCKET") {
        Ok(path) if !path.is_empty() => path,
        _ => return,
    };
    let bytes = socket_path.as_bytes();
    if bytes[0] != b'/' && bytes[0] != b'@' {
        return;
    }
    if bytes.len() >= 108 {
        return;
    }

    // sockaddr_un { family: u16, path: [u8; 108] }
    let mut address = [0u8; 110];
    address[..2].copy_from_slice(&(AF_UNIX as u16).to_ne_bytes());
    address[2..2 + bytes.len()].copy_from_slice(bytes);

    // Abstract namespace addresses need the leading '@' replaced by NUL.
    if bytes[0] == b'@' {
        address[2] = 0;
    }
    let fd = unsafe { socket(AF_UNIX, SOCK_DGRAM | SOCK_CLOEXEC, 0) };
    if fd < 0 {
        return;
    }
    let rc = unsafe {
        connect(
            fd,
            address.as_ptr() as *const c_void,
            2 + bytes.len() as u32,
        )
    };
    if rc != 0 {
        unsafe { close(fd) };
        return;
    }
    let _ = unsafe { write(fd, message.as_ptr() as *const c_void, message.len()) };
    unsafe { close(fd) };
}

pub fn ready() {
    send("READY=1");
}

pub fn reloading() {
    let mut ts = Timespec { tv_sec: 0, tv_nsec: 0 };
    let now = if unsafe { clock_gettime(1, &mut ts) } == 0 {
        ts.tv_sec as i128 * 1_000_000 + ts.tv_nsec as i128 / 1_000
    } else {
        0
    };
    let message = format!("RELOADING=1\nMONOTONIC_USEC={}", now);
    send(&message);
}
