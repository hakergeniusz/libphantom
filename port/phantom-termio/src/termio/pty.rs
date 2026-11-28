// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/pty.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/pty.c @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Rust PTY glue. `src/pty.c` was only a platform-conditional list of C
//! includes for `openpty`, `ptsname_r`, `ioctl` and friends; per the A5 waiver
//! candidate those declarations are translated here instead of shipping a C
//! shim. The syscall sequence and all error cases mirror `src/pty.zig`.

use std::ffi::{c_char, c_int, c_ulong, CString};
use std::os::fd::RawFd;

/// Mirrors upstream `winsize` (`src/pty.zig:12-17`). The defaults are the
/// upstream "reasonable screen size" defaults.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Winsize {
    pub ws_row: u16,
    pub ws_col: u16,
    pub ws_xpixel: u16,
    pub ws_ypixel: u16,
}

impl Winsize {
    pub const DEFAULT: Self = Self {
        ws_row: 100,
        ws_col: 80,
        ws_xpixel: 800,
        ws_ypixel: 600,
    };
}

/// Linux `struct termios`. Mirrors the fields `src/pty.zig:174-179` touches.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Termios {
    pub c_iflag: u32,
    pub c_oflag: u32,
    pub c_cflag: u32,
    pub c_lflag: u32,
    pub c_line: u8,
    pub c_cc: [u8; 32],
    pub c_ispeed: u32,
    pub c_ospeed: u32,
}

const ICANON: u32 = 1 << 1;
const ECHO: u32 = 1 << 3;
const IUTF8: u32 = 1 << 14;
const TCSANOW: c_int = 0;
const TIOCSWINSZ: c_ulong = 0x5414;
const TIOCGWINSZ: c_ulong = 0x5413;
const TIOCSCTTY: c_ulong = 0x540E;
const F_GETFD: c_int = 1;
const F_SETFD: c_int = 2;
const FD_CLOEXEC: c_int = 1;

#[link(name = "util")]
extern "C" {
    fn openpty(
        master: *mut c_int,
        slave: *mut c_int,
        name: *mut c_char,
        termp: *const Termios,
        winp: *const Winsize,
    ) -> c_int;
    fn ptsname_r(fd: c_int, buf: *mut c_char, buflen: usize) -> c_int;
    fn tcgetattr(fd: c_int, termios: *mut Termios) -> c_int;
    fn tcsetattr(fd: c_int, action: c_int, termios: *const Termios) -> c_int;
    fn setsid() -> c_int;
    fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    fn fcntl(fd: c_int, cmd: c_int, ...) -> c_int;
    fn close(fd: c_int) -> c_int;
    fn tcgetpgrp(fd: c_int) -> c_int;
}

/// `src/pty.zig:31-37`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mode {
    /// ICANON on POSIX.
    pub canonical: bool,
    /// ECHO on POSIX.
    pub echo: bool,
}

/// `src/pty.zig:39-52`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProcessInfo {
    /// PID of the process that controls the PTY.
    ForegroundPid,
    /// Name of the slave PTY (points at an internal buffer upstream).
    TtyName,
}

/// Errors of the POSIX PTY implementation (`src/pty.zig:131,194,207,218,226`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PtyError {
    OpenptyFailed,
    GetModeFailed,
    IoctlFailed,
    ProcessGroupFailed,
    SetControllingTerminalFailed,
    OperationNotSupported,
}

/// `PosixPty` from `src/pty.zig:109-323`. The slave side is intentionally not
/// closed by `deinit` (upstream `:116-119`): the caller owns it.
pub struct PosixPty {
    pub master: RawFd,
    pub slave: RawFd,
    pub tty_name: Option<String>,
}

impl PosixPty {
    /// `src/pty.zig:134-187`.
    pub fn open(size: Winsize) -> Result<Self, PtyError> {
        let mut master: c_int = -1;
        let mut slave: c_int = -1;
        let mut size_copy = size;
        let rc = unsafe {
            openpty(
                &mut master,
                &mut slave,
                std::ptr::null_mut(),
                std::ptr::null(),
                &mut size_copy,
            )
        };
        if rc < 0 {
            return Err(PtyError::OpenptyFailed);
        }
        // errdefer { close(master); close(slave); } in upstream :148-151.
        let result = (|| {
            // Set CLOEXEC on master; only slave should reach the child (:155-170).
            let flags = unsafe { fcntl(master, F_GETFD) };
            if flags != -1 {
                unsafe { fcntl(master, F_SETFD, flags | FD_CLOEXEC) };
            }

            // Enable UTF-8 mode (:172-179).
            let mut attrs = Termios {
                c_iflag: 0,
                c_oflag: 0,
                c_cflag: 0,
                c_lflag: 0,
                c_line: 0,
                c_cc: [0; 32],
                c_ispeed: 0,
                c_ospeed: 0,
            };
            if unsafe { tcgetattr(master, &mut attrs) } != 0 {
                return Err(PtyError::OpenptyFailed);
            }
            attrs.c_iflag |= IUTF8;
            if unsafe { tcsetattr(master, TCSANOW, &attrs) } != 0 {
                return Err(PtyError::OpenptyFailed);
            }
            Ok(Self {
                master,
                slave,
                tty_name: None,
            })
        })();
        if result.is_err() {
            unsafe { close(master) };
            unsafe { close(slave) };
        }
        result
    }

    pub fn deinit(mut self) {
        unsafe { close(self.master) };
        self.master = -1;
        self.slave = -1;
    }

    /// `src/pty.zig:196-205`.
    pub fn get_mode(&self) -> Result<Mode, PtyError> {
        let mut attrs = Termios {
            c_iflag: 0,
            c_oflag: 0,
            c_cflag: 0,
            c_lflag: 0,
            c_line: 0,
            c_cc: [0; 32],
            c_ispeed: 0,
            c_ospeed: 0,
        };
        if unsafe { tcgetattr(self.master, &mut attrs) } != 0 {
            return Err(PtyError::GetModeFailed);
        }
        Ok(Mode {
            canonical: attrs.c_lflag & ICANON != 0,
            echo: attrs.c_lflag & ECHO != 0,
        })
    }

    /// `src/pty.zig:210-216`.
    pub fn get_size(&self) -> Result<Winsize, PtyError> {
        let mut ws = Winsize::default();
        if unsafe { ioctl(self.master, TIOCGWINSZ, &mut ws) } < 0 {
            return Err(PtyError::IoctlFailed);
        }
        Ok(ws)
    }

    /// `src/pty.zig:221-224`.
    pub fn set_size(&mut self, size: Winsize) -> Result<(), PtyError> {
        let mut size = size;
        if unsafe { ioctl(self.master, TIOCSWINSZ, &mut size) } < 0 {
            return Err(PtyError::IoctlFailed);
        }
        Ok(())
    }

    /// Called in the forked child before exec (`src/pty.zig:230-266`).
    /// Signal reset is delegated to the Rust `Command` pre-exec hook in
    /// `Exec::start`; the tty-specific part lives here.
    pub fn child_pre_exec(&self) -> Result<(), PtyError> {
        if unsafe { setsid() } < 0 {
            return Err(PtyError::ProcessGroupFailed);
        }
        let rc = unsafe { ioctl(self.slave, TIOCSCTTY, 0 as c_ulong) };
        if rc < 0 {
            return Err(PtyError::SetControllingTerminalFailed);
        }
        unsafe { close(self.slave) };
        unsafe { close(self.master) };
        Ok(())
    }

    /// `src/pty.zig:271-322` (Linux arm).
    pub fn get_process_info(&mut self, info: ProcessInfo) -> Option<String> {
        match info {
            ProcessInfo::ForegroundPid => {
                let pgrp = unsafe { tcgetpgrp(self.master) };
                if pgrp < 0 {
                    None
                } else {
                    Some(pgrp.to_string())
                }
            }
            ProcessInfo::TtyName => {
                if let Some(name) = &self.tty_name {
                    return Some(name.clone());
                }
                let mut buf = [0 as c_char; 4096];
                let rc = unsafe { ptsname_r(self.master, buf.as_mut_ptr(), buf.len()) };
                if rc != 0 {
                    return None;
                }
                let name = unsafe { std::ffi::CStr::from_ptr(buf.as_ptr()) }
                    .to_string_lossy()
                    .into_owned();
                self.tty_name = Some(name.clone());
                Some(name)
            }
        }
    }
}

/// Upstream's platform dispatch (`src/pty.zig:19-23`): POSIX here, with the
/// iOS null and Windows arms mirrored below.
pub type Pty = PosixPty;

/// `NullPty` from `src/pty.zig:59-104`: iOS stopgap, mirrored for completeness.
#[derive(Clone, Copy)]
pub struct NullPty {
    pub master: RawFd,
    pub slave: RawFd,
}

impl NullPty {
    pub fn open(_: Winsize) -> Self {
        Self {
            master: 0,
            slave: 0,
        }
    }
    pub fn deinit(self) {}
    pub fn get_mode(self) -> Mode {
        Mode::default()
    }
    pub fn set_size(&mut self, _: Winsize) {}
    pub fn child_pre_exec(self) {}
    pub fn get_process_info(&mut self, _: ProcessInfo) -> Option<String> {
        None
    }
}

/// Build a C string for the PTY helpers (`src/pty.c` was pure declarations).
pub fn c_string(value: &str) -> Option<CString> {
    CString::new(value).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: anonymous `test {` at src/pty.zig:494-520.
    #[test]
    fn pty_winsize_roundtrip() {
        let mut ws = Winsize {
            ws_row: 50,
            ws_col: 80,
            ws_xpixel: 1,
            ws_ypixel: 1,
        };
        let mut pty = PosixPty::open(ws).expect("Pty.open");
        assert_eq!(ws, pty.get_size().expect("initial size"));

        ws.ws_row *= 2;
        pty.set_size(ws).expect("setSize");
        assert_eq!(ws, pty.get_size().expect("new size"));

        if cfg!(target_os = "linux") {
            let name = pty
                .get_process_info(ProcessInfo::TtyName)
                .expect("tty_name");
            assert!(name.starts_with("/dev/pts/"), "unexpected tty name: {name}");
        }
        // macOS/FreeBSD arms of the upstream test are not run on Linux.
        pty.deinit();
    }
}
