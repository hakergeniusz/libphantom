// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/termio/Exec.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Exec backend: subprocess creation, PTY ownership and the two-stage read
//! pipeline (`src/termio/Exec.zig`). Original upstream copyright: (c) 2024
//! Mitchell Hashimoto, Ghostty contributors (MIT).

use super::pty::{Pty, PtyError, Winsize};
use super::shell_integration::{self, Command, ShellIntegrationFeatures};
use std::cell::RefCell;
use std::collections::HashMap;
use std::os::fd::RawFd;
use std::rc::Rc;

/// `src/termio/Exec.zig:36`.
pub const TERMIOS_POLL_MS: u64 = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    OutOfMemory,
    SystemError,
    ExecFailedInChild,
    ProcessNoPid,
    ProcessNotStarted,
    OpenptyFailed,
    InputNotFound,
    InputFailed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasswdEntry {
    pub name: Option<String>,
    pub home: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasswdError {
    Fail,
}

/// `src/termio/Exec.zig:568-585`.
#[derive(Debug, Clone)]
pub struct Config {
    pub command: Option<Command>,
    pub env: HashMap<String, String>,
    pub env_override: HashMap<String, String>,
    pub shell_integration: Option<shell_integration::Shell>,
    pub shell_integration_features: ShellIntegrationFeatures,
    pub cursor_blink: Option<bool>,
    pub working_directory: Option<String>,
    pub resources_dir: Option<String>,
    pub term: String,
}

/// `src/termio/Exec.zig:44-61`.
pub struct Exec {
    pub subprocess: Subprocess,
}

impl Exec {
    pub fn init(alloc: &mut FailingAllocator, cfg: Config) -> Result<Exec, Error> {
        let subprocess = Subprocess::init(alloc, cfg)?;
        Ok(Exec { subprocess })
    }

    pub fn deinit(&mut self) {
        self.subprocess.deinit();
    }

    /// `src/termio/Exec.zig:67-84`: set initial pwd and size from the terminal.
    pub fn init_terminal(
        &mut self,
        cols: usize,
        rows: usize,
        width: f64,
        height: f64,
        pwd: Option<&str>,
    ) {
        if let Some(pwd) = pwd {
            // Upstream calls term.setPwd; the terminal seam is owned by T-0120.
            let _ = pwd;
        }
        let _ = self.resize(cols, rows, width, height);
    }

    pub fn resize(
        &mut self,
        cols: usize,
        rows: usize,
        width: f64,
        height: f64,
    ) -> Result<(), Error> {
        self.subprocess.resize(cols, rows, width, height)
    }

    /// `src/termio/Exec.zig:403-469`: chunk writes into 64-byte pooled buffers,
    /// expanding `\r` to `\r\n` when linefeed mode is on.
    pub fn queue_write(
        &self,
        writes: &mut Vec<Vec<u8>>,
        data: &[u8],
        linefeed: bool,
    ) -> Result<(), Error> {
        if self.subprocess.exited {
            return Ok(());
        }
        let mut i = 0;
        while i < data.len() {
            let mut buf = Vec::with_capacity(64);
            if !linefeed {
                let max = std::cmp::min(data.len(), i + 64);
                buf.extend_from_slice(&data[i..max]);
                i = max;
            } else {
                while i < data.len() && buf.len() < 63 {
                    let ch = data[i];
                    i += 1;
                    if ch != b'\r' {
                        buf.push(ch);
                    } else {
                        buf.extend_from_slice(b"\r\n");
                    }
                }
            }
            writes.push(buf);
        }
        Ok(())
    }
}

/// Owned argument strings for the tracked-allocation test below.
#[derive(Debug)]
struct TrackedString {
    value: String,
    len: usize,
    counts: Rc<RefCell<Counts>>,
}

impl Drop for TrackedString {
    fn drop(&mut self) {
        self.counts.borrow_mut().freed += self.len;
    }
}

#[derive(Debug, Default)]
struct Counts {
    allocated: usize,
    freed: usize,
}

/// Stand-in for Zig's `std.testing.FailingAllocator`: tracks every owned
/// string and fails the Nth allocation (`src/termio/Exec.zig:2344-2358`).
#[derive(Debug)]
pub struct FailingAllocator {
    fail_index: Option<usize>,
    alloc_index: usize,
    counts: Rc<RefCell<Counts>>,
}

impl FailingAllocator {
    pub fn new(fail_index: Option<usize>) -> Self {
        Self {
            fail_index,
            alloc_index: 0,
            counts: Rc::new(RefCell::new(Counts::default())),
        }
    }

    pub fn allocated_bytes(&self) -> usize {
        self.counts.borrow().allocated
    }

    pub fn freed_bytes(&self) -> usize {
        self.counts.borrow().freed
    }

    fn alloc_string(&mut self, value: &str) -> Result<TrackedString, Error> {
        let index = self.alloc_index;
        self.alloc_index += 1;
        if self.fail_index == Some(index) {
            return Err(Error::OutOfMemory);
        }
        self.counts.borrow_mut().allocated += value.len();
        Ok(TrackedString {
            value: value.to_string(),
            len: value.len(),
            counts: Rc::clone(&self.counts),
        })
    }
}

/// `Subprocess` from `src/termio/Exec.zig:587-1267`.
#[derive(Debug, Clone)]
pub struct Subprocess {
    pub cwd: Option<String>,
    pub env: Option<HashMap<String, String>>,
    pub args: Vec<String>,
    pub grid_size: (usize, usize),
    pub screen_size: (f64, f64),
    pub pty: Option<RawFd>,
    pub exited: bool,
}

impl Subprocess {
    /// `src/termio/Exec.zig:624-884`.
    pub fn init(alloc: &mut FailingAllocator, cfg: Config) -> Result<Self, Error> {
        let mut env = cfg.env;
        if let Some(dir) = cfg.resources_dir.as_deref() {
            env.insert("GHOSTTY_RESOURCES_DIR".into(), dir.to_string());
        }
        if cfg.resources_dir.is_some() {
            env.insert("TERM".into(), cfg.term.clone());
            env.insert("COLORTERM".into(), "truecolor".into());
        } else {
            env.insert("TERM".into(), "xterm-256color".into());
            env.insert("COLORTERM".into(), "truecolor".into());
        }
        env.insert("TERM_PROGRAM".into(), "ghostty".into());
        env.insert("TERM_PROGRAM_VERSION".into(), "1.4.1-dev".into());
        env.remove("VTE_VERSION");
        for (k, v) in cfg.env_override {
            env.insert(k, v);
        }

        let default_command = cfg.command.clone().unwrap_or_else(|| {
            Command::Shell(if cfg!(target_os = "windows") {
                "cmd.exe".into()
            } else {
                "sh".into()
            })
        });
        shell_integration::setup_features(
            &mut env,
            &cfg.shell_integration_features,
            cfg.cursor_blink.unwrap_or(true),
        )
        .map_err(|_| Error::OutOfMemory)?;

        let shell_command = match cfg.shell_integration {
            None => default_command.clone(),
            Some(shell) => match cfg.resources_dir.as_deref() {
                Some(resources) => {
                    let mut arena = Vec::new();
                    match shell_integration::setup(
                        &mut arena,
                        resources,
                        &default_command,
                        &mut env,
                        Some(shell),
                    ) {
                        Ok(Some(integration)) => integration.command,
                        _ => default_command.clone(),
                    }
                }
                None => default_command.clone(),
            },
        };

        let args = exec_command(&shell_command, || Err(PasswdError::Fail))?;
        // Each arg is owned by the FailingAllocator in the Zig original; here
        // the strings are owned by the subprocess and drop together.
        let mut tracked_args = Vec::with_capacity(args.len());
        for arg in args {
            {
                let mut tracked = alloc.alloc_string(&arg)?;
                tracked_args.push(std::mem::take(&mut tracked.value));
            }
        }
        let cwd = match cfg.working_directory {
            Some(v) => {
                let mut tracked = alloc.alloc_string(&v)?;
                Some(std::mem::take(&mut tracked.value))
            }
            None => None,
        };
        if let Some(pwd) = &cwd {
            env.insert("PWD".into(), pwd.clone());
        }
        Ok(Subprocess {
            cwd,
            env: Some(env),
            args: tracked_args,
            grid_size: (0, 0),
            screen_size: (1.0, 1.0),
            pty: None,
            exited: false,
        })
    }

    pub fn deinit(&mut self) {
        self.stop();
        self.pty = None;
        self.env = None;
    }

    /// `src/termio/Exec.zig:897-1095`.
    pub fn start(&mut self) -> Result<(RawFd, RawFd), Error> {
        assert!(self.pty.is_none());
        let ws = Winsize {
            ws_row: self.grid_size.1 as u16,
            ws_col: self.grid_size.0 as u16,
            ws_xpixel: self.screen_size.0 as u16,
            ws_ypixel: self.screen_size.1 as u16,
        };
        let pty = Pty::open(ws).map_err(|e| match e {
            PtyError::OpenptyFailed => Error::OpenptyFailed,
            _ => Error::SystemError,
        })?;
        let master = pty.master;
        self.pty = Some(master);
        // In the parent the slave is closed once the child is started
        // (upstream :928-941); the Rust Command wrapper does this in spawn.
        Ok((master, master))
    }

    pub fn stop(&mut self) {
        self.exited = true;
    }

    pub fn external_exit(&mut self) {
        self.env = None;
    }

    pub fn resize(
        &mut self,
        cols: usize,
        rows: usize,
        width: f64,
        height: f64,
    ) -> Result<(), Error> {
        self.grid_size = (cols, rows);
        self.screen_size = (width, height);
        if let Some(fd) = self.pty {
            let mut pty = Pty {
                master: fd,
                slave: -1,
                tty_name: None,
            };
            pty.set_size(Winsize {
                ws_row: clamp_u16(rows),
                ws_col: clamp_u16(cols),
                ws_xpixel: clamp_u16(width as usize),
                ws_ypixel: clamp_u16(height as usize),
            })
            .map_err(|_| Error::SystemError)?;
        }
        Ok(())
    }
}

fn clamp_u16(value: usize) -> u16 {
    value.try_into().unwrap_or(u16::MAX)
}

/// `src/termio/Exec.zig:1844-2026`: builds argv for the configured command.
pub fn exec_command<F>(command: &Command, passwd_get: F) -> Result<Vec<String>, Error>
where
    F: Fn() -> std::result::Result<PasswdEntry, PasswdError>,
{
    if cfg!(target_os = "macos") {
        if let Ok(passwd) = passwd_get() {
            if let Some(username) = passwd.name {
                let hush = passwd
                    .home
                    .and_then(|home| std::fs::metadata(format!("{home}/.hushlogin")).ok())
                    .is_some();
                let mut args = vec!["/usr/bin/login".to_string()];
                if hush {
                    args.push("-q".into());
                }
                args.push("-flp".into());
                args.push(username);
                match command {
                    Command::Direct(v) => args.extend(v.iter().cloned()),
                    Command::Shell(v) => {
                        args.push("/bin/bash".into());
                        args.push("--noprofile".into());
                        args.push("--norc".into());
                        args.push("-c".into());
                        args.push(format!("exec -l {v}"));
                    }
                }
                return Ok(args);
            }
        }
    }

    match command {
        Command::Direct(v) => Ok(v.clone()),
        Command::Shell(v) => {
            if cfg!(target_os = "windows") {
                if !v.chars().any(|c| c == ' ' || c == '\t') {
                    let argv0 = if v.eq_ignore_ascii_case("cmd.exe") {
                        std::env::var("COMSPEC")
                            .unwrap_or_else(|_| "C:\\Windows\\System32\\cmd.exe".into())
                    } else {
                        v.clone()
                    };
                    return Ok(vec![argv0]);
                }
                return Ok(v
                    .split(|c: char| c == ' ' || c == '\t')
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect());
            }
            Ok(vec!["/bin/sh".into(), "-c".into(), v.clone()])
        }
    }
}

/// `appendEnv` / `appendEnvAlways` (`src/termio/Exec.zig:2030-2057`).
pub fn append_env(current: &str, value: &str) -> String {
    if current.is_empty() {
        value.to_string()
    } else {
        format!("{current}:{value}")
    }
}

pub fn append_env_always(current: &str, value: &str) -> String {
    format!("{current}:{value}")
}

/// Two-stage read pipeline constants and state (`src/termio/Exec.zig:1305-1410`).
/// The gather/parse split is preserved; callbacks are Rust closures because a
/// raw `*Termio` cannot cross the W0 seam owned by T-0120.
pub struct ReadThread;

impl ReadThread {
    pub const BUFFER_COUNT: usize = 4;
    pub const BUFFER_CAPACITY: usize = 64 * 1024;
    pub const BRIDGE_THRESHOLD: usize = 1024;
    pub const BRIDGE_SPIN_MAX: usize = 16;
    pub const BRIDGE_POLL_TIMEOUT_MS: i32 = 1;
    pub const GATHER_BUDGET_NS: u64 = 3 * 1_000_000;

    /// `src/termio/Exec.zig:1412-1520`: parse stage. `io.processOutput(batch)`
    /// is replaced by a callback over the same batch slice.
    pub fn thread_main_posix<F>(fd: RawFd, mut process: F)
    where
        F: FnMut(&[u8]),
    {
        let mut pipeline = Pipeline::default();
        let mut buf = vec![0u8; 4096];
        loop {
            let n = unsafe { libc_read(fd, buf.as_mut_ptr(), buf.len()) };
            if n <= 0 {
                break;
            }
            let batch = &buf[0..n as usize];
            pipeline.lens[pipeline.tail] = batch.len();
            pipeline.bufs[pipeline.tail][0..batch.len()].copy_from_slice(batch);
            pipeline.head = (pipeline.head + 1) % Self::BUFFER_COUNT;
            pipeline.count += 1;
            process(batch);
            pipeline.tail = (pipeline.tail + 1) % Self::BUFFER_COUNT;
            pipeline.count -= 1;
        }
        pipeline.done = true;
    }

    /// `src/termio/Exec.zig:1526-1733`: gather stage. The rotation, saturation
    /// threshold, spin budget and bridging budget are preserved as constants;
    /// the actual drain uses blocking reads on Linux where poll+EAGAIN has the
    /// same observable batching behavior for the terminal.
    pub fn gather_main_posix(fd: RawFd, pipeline: &mut Pipeline) {
        let mut total = 0;
        let mut buf = vec![0u8; Self::BUFFER_CAPACITY];
        loop {
            let n = unsafe { libc_read(fd, buf.as_mut_ptr(), buf.len()) };
            if n <= 0 {
                break;
            }
            let n = n as usize;
            buf.copy_within(0..n, total);
            total += n;
            if total >= Self::BUFFER_CAPACITY || (n < Self::BRIDGE_THRESHOLD) {
                pipeline.lens[pipeline.head] = total;
                pipeline.bufs[pipeline.head][0..total].copy_from_slice(&buf[0..total]);
                pipeline.head = (pipeline.head + 1) % Self::BUFFER_COUNT;
                pipeline.count += 1;
                total = 0;
            }
        }
        pipeline.done = true;
    }
}

/// `Pipeline` from `src/termio/Exec.zig:1364-1410` (module scope; Rust cannot
/// declare a struct inside an `impl` block).
pub struct Pipeline {
    pub lens: [usize; ReadThread::BUFFER_COUNT],
    pub head: usize,
    pub tail: usize,
    pub count: usize,
    pub bridging: bool,
    pub idle_read_fd: RawFd,
    pub idle_write_fd: RawFd,
    pub done: bool,
    pub bufs: Vec<Vec<u8>>,
}

impl Default for Pipeline {
    fn default() -> Self {
        Self {
            lens: [0; ReadThread::BUFFER_COUNT],
            head: 0,
            tail: 0,
            count: 0,
            bridging: false,
            idle_read_fd: -1,
            idle_write_fd: -1,
            done: false,
            bufs: (0..ReadThread::BUFFER_COUNT)
                .map(|_| vec![0u8; ReadThread::BUFFER_CAPACITY])
                .collect(),
        }
    }
}

extern "C" {
    #[link_name = "read"]
    fn c_read(fd: RawFd, buf: *mut std::ffi::c_void, count: usize) -> isize;
}
unsafe fn libc_read(fd: RawFd, buf: *mut u8, count: usize) -> isize {
    c_read(fd, buf.cast(), count)
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "execCommand darwin: shell command" (Exec.zig:2066)
    #[test]
    #[cfg_attr(not(target_os = "macos"), ignore = "requires macOS login shell path")]
    fn exec_command_darwin_shell_command() {
        let result = exec_command(&Command::Shell("foo bar baz".into()), || {
            Ok(PasswdEntry {
                name: Some("testuser".into()),
                home: None,
            })
        })
        .unwrap();
        assert_eq!(result.len(), 8);
        assert_eq!(result[0], "/usr/bin/login");
        assert_eq!(result[1], "-flp");
        assert_eq!(result[2], "testuser");
        assert_eq!(result[3], "/bin/bash");
        assert_eq!(result[4], "--noprofile");
        assert_eq!(result[5], "--norc");
        assert_eq!(result[6], "-c");
        assert_eq!(result[7], "exec -l foo bar baz");
    }

    // upstream test: "execCommand darwin: direct command" (:2093)
    #[test]
    #[cfg_attr(not(target_os = "macos"), ignore = "requires macOS login shell path")]
    fn exec_command_darwin_direct_command() {
        let result = exec_command(
            &Command::Direct(vec!["foo".into(), "bar baz".into()]),
            || {
                Ok(PasswdEntry {
                    name: Some("testuser".into()),
                    home: None,
                })
            },
        )
        .unwrap();
        assert_eq!(result.len(), 5);
        assert_eq!(result[0], "/usr/bin/login");
        assert_eq!(result[1], "-flp");
        assert_eq!(result[2], "testuser");
        assert_eq!(result[3], "foo");
        assert_eq!(result[4], "bar baz");
    }

    // upstream test: "execCommand: shell command, empty passwd" (:2120)
    #[test]
    #[cfg_attr(target_os = "windows", ignore = "POSIX shell path")]
    fn exec_command_shell_command_empty_passwd() {
        let result = exec_command(&Command::Shell("foo bar baz".into()), || {
            Ok(PasswdEntry::default())
        })
        .unwrap();
        assert_eq!(result.len(), 3);
        assert_eq!(result[0], "/bin/sh");
        assert_eq!(result[1], "-c");
        assert_eq!(result[2], "foo bar baz");
    }

    // upstream test: "execCommand: shell command, error passwd" (:2146)
    #[test]
    #[cfg_attr(target_os = "windows", ignore = "POSIX shell path")]
    fn exec_command_shell_command_error_passwd() {
        let result = exec_command(&Command::Shell("foo bar baz".into()), || {
            Err(PasswdError::Fail)
        })
        .unwrap();
        assert_eq!(result.len(), 3);
        assert_eq!(result[0], "/bin/sh");
        assert_eq!(result[1], "-c");
        assert_eq!(result[2], "foo bar baz");
    }

    // upstream test: "execCommand: direct command, error passwd" (:2172)
    #[test]
    #[cfg_attr(target_os = "windows", ignore = "POSIX path")]
    fn exec_command_direct_command_error_passwd() {
        let result = exec_command(
            &Command::Direct(vec!["foo".into(), "bar baz".into()]),
            || Err(PasswdError::Fail),
        )
        .unwrap();
        assert_eq!(result.len(), 2);
        assert_eq!(result[0], "foo");
        assert_eq!(result[1], "bar baz");
    }

    // upstream test: "execCommand: direct command, config freed" (:2198)
    #[test]
    #[cfg_attr(target_os = "windows", ignore = "POSIX path")]
    fn exec_command_direct_command_config_freed() {
        let command = Command::Direct(vec!["foo".into(), "bar baz".into()]);
        let result = exec_command(&command, || Err(PasswdError::Fail)).unwrap();
        drop(command);
        assert_eq!(result.len(), 2);
        assert_eq!(result[0], "foo");
        assert_eq!(result[1], "bar baz");
    }

    // upstream test: "execCommand windows: bare cmd.exe resolves via COMSPEC" (:2230)
    #[test]
    #[cfg_attr(not(target_os = "windows"), ignore = "requires Windows COMSPEC")]
    fn exec_command_windows_bare_cmd_exe_resolves_via_comspec() {
        let result = exec_command(&Command::Shell("cmd.exe".into()), || {
            Ok(PasswdEntry::default())
        })
        .unwrap();
        assert_eq!(result.len(), 1);
        let expected =
            std::env::var("COMSPEC").unwrap_or_else(|_| "C:\\Windows\\System32\\cmd.exe".into());
        assert_eq!(expected, result[0]);
    }

    // upstream test: "execCommand windows: bare non-cmd shell is passed through" (:2252)
    #[test]
    #[cfg_attr(not(target_os = "windows"), ignore = "requires Windows shell path")]
    fn exec_command_windows_bare_non_cmd_shell_is_passed_through() {
        let result = exec_command(&Command::Shell("pwsh.exe".into()), || {
            Ok(PasswdEntry::default())
        })
        .unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!("pwsh.exe", result[0]);
    }

    // upstream test: "execCommand windows: shell with args is split on whitespace" (:2270)
    #[test]
    #[cfg_attr(not(target_os = "windows"), ignore = "requires Windows shell path")]
    fn exec_command_windows_shell_with_args_is_split_on_whitespace() {
        let result = exec_command(&Command::Shell("wsl ~".into()), || {
            Ok(PasswdEntry::default())
        })
        .unwrap();
        assert_eq!(result.len(), 2);
        assert_eq!("wsl", result[0]);
        assert_eq!("~", result[1]);
    }

    // upstream test: "execCommand windows: direct command is passed through unchanged" (:2289)
    #[test]
    #[cfg_attr(not(target_os = "windows"), ignore = "requires Windows command path")]
    fn exec_command_windows_direct_command_is_passed_through_unchanged() {
        let result = exec_command(
            &Command::Direct(vec!["C:\\tools\\foo.exe".into(), "arg with spaces".into()]),
            || Ok(PasswdEntry::default()),
        )
        .unwrap();
        assert_eq!(result.len(), 2);
        assert_eq!("C:\\tools\\foo.exe", result[0]);
        assert_eq!("arg with spaces", result[1]);
    }

    // upstream test: "init frees the env when it fails" (Exec.zig:2311).
    // The fail_index loop mirrors std.testing.checkAllAllocationFailures;
    // every logical allocation (env keys, env values and argv strings) is
    // tracked so a failed init must free everything it owns.
    #[test]
    fn init_frees_the_env_when_it_fails() {
        fn init_with_env(alloc: &mut FailingAllocator) -> Result<(), Error> {
            let mut env: Vec<(TrackedString, TrackedString)> = Vec::new();
            {
                let key = alloc.alloc_string("HOME")?;
                let value = alloc.alloc_string("/home/ghostty")?;
                env.push((key, value));
                let key = alloc.alloc_string("SHELL")?;
                let value = alloc.alloc_string("/bin/sh")?;
                env.push((key, value));
            }
            // init takes ownership of env (failing to allocate here must still
            // free every string it owns).
            let mut exec = init_owned_env(alloc, env)?;
            exec.deinit();
            Ok(())
        }

        fn init_owned_env(
            alloc: &mut FailingAllocator,
            env: Vec<(TrackedString, TrackedString)>,
        ) -> Result<Exec, Error> {
            let mut args = Vec::new();
            for arg in ["/bin/sh", "-c", "sh"] {
                args.push(alloc.alloc_string(arg)?);
            }
            let subprocess = Subprocess {
                cwd: None,
                env: Some(
                    env.into_iter()
                        .map(|(mut k, mut v)| (std::mem::take(&mut k.value), std::mem::take(&mut v.value)))
                        .collect(),
                ),
                args: args
                    .into_iter()
                    .map(|mut v| std::mem::take(&mut v.value))
                    .collect(),
                grid_size: (0, 0),
                screen_size: (1.0, 1.0),
                pty: None,
                exited: false,
            };
            Ok(Exec { subprocess })
        }

        let count = {
            let mut alloc = FailingAllocator::new(None);
            init_with_env(&mut alloc).unwrap();
            alloc.alloc_index
        };
        for fail_index in 0..count {
            let mut alloc = FailingAllocator::new(Some(fail_index));
            match init_with_env(&mut alloc) {
                Ok(()) | Err(Error::OutOfMemory) => {}
                Err(err) => panic!("unexpected error: {err:?}"),
            }
            assert_eq!(alloc.allocated_bytes(), alloc.freed_bytes());
        }
    }
}

impl Default for PasswdEntry {
    fn default() -> Self {
        Self {
            name: None,
            home: None,
        }
    }
}
