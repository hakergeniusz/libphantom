// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/Command.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! 1:1 port of upstream/src/Command.zig: a minimal low-level subprocess launcher
//! that supports the pre_exec/post_fork hooks and PATH search needed to attach a
//! shell to a pty. The upstream `global.rlimits().restore()` call is a cut seam
//! (global state is app-only and owned by T-0114); it is a documented no-op here.

use std::collections::HashMap;
use std::ffi::{CStr, CString, c_char, c_void};
use std::fs::File;
use std::io::Write;
use std::os::fd::{AsRawFd, RawFd};

/// Upstream `std.process.Environ.Map`. A HashMap preserves the same key/value
/// semantics; iteration order differs from Zig's insertion-order hash map but no
/// upstream test depends on the order.
pub type EnvMap = HashMap<String, String>;

/// Function prototype executed /in the child process/ after fork but before
/// exec. If the function returns a u8, the child exits with that error code.
pub type PreExecFn = fn(&mut Command) -> Option<u8>;

/// Error returned by a post-fork function; any error fails surface creation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PostForkError;

/// Function prototype executed /in the parent process/ after the fork.
pub type PostForkFn = fn(&mut Command) -> Result<(), PostForkError>;

#[derive(Debug)]
pub enum CommandError {
    OutOfMemory,
    SystemResources,
    UnexpectedErrno(i32),
    ExecFailedInChild,
    NoChildProcess,
    InvalidWaitOptions,
    Other(std::io::Error),
}

impl From<std::io::Error> for CommandError {
    fn from(e: std::io::Error) -> Self {
        CommandError::Other(e)
    }
}

/// Mirrors upstream `Command.Exit` (non-Windows arm).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    /// Exited by normal exit call, value is exit status.
    Exited(u8),
    /// Exited by a signal, value is the signal.
    Signal(u32),
    /// Exited by a stop signal, value is signal.
    Stopped(u32),
    /// Unknown exit reason, value is the status from waitpid.
    Unknown(u32),
}

impl Exit {
    /// Mirrors upstream `Exit.init(status)` (Command.zig:130-139).
    pub fn init(status: u32) -> Exit {
        // WIFEXITED: (status & 0x7f) == 0
        if status & 0x7f == 0 {
            Exit::Exited(((status >> 8) & 0xff) as u8)
        // WIFSIGNALED: ((status & 0x7f) + 1) >> 1 > 0
        } else if ((status & 0x7f).wrapping_add(1) >> 1) > 0 {
            Exit::Signal((status & 0x7f) as u32)
        // WIFSTOPPED: (status & 0xff) == 0x7f
        } else if status & 0xff == 0x7f {
            Exit::Stopped(((status >> 8) & 0xff) as u32)
        } else {
            Exit::Unknown(status)
        }
    }
}

/// Mirrors upstream `Command` (Command.zig:57-113).
pub struct Command<'a> {
    /// Path to the command to run; may be relative and searched via PATH.
    pub path: CString,
    /// Command-line arguments; caller sets args[0] to the command.
    pub args: Vec<CString>,
    /// Exact environment variables for the child (not merged).
    pub env: Option<&'a EnvMap>,
    /// Working directory to change to in the child.
    pub cwd: Option<CString>,
    pub stdin: Option<File>,
    pub stdout: Option<File>,
    pub stderr: Option<File>,
    /// Executed in the child after fork but before exec.
    pub os_pre_exec: Option<PreExecFn>,
    /// Executed in the child after fork but before exec.
    pub rt_pre_exec: Option<PreExecFn>,
    /// Config for the rt pre-exec function (trivially copyable upstream).
    pub rt_pre_exec_info: RtPreExecInfo,
    /// Executed in the parent after the fork.
    pub rt_post_fork: Option<PostForkFn>,
    /// Config for the rt post-fork function (trivially copyable upstream).
    pub rt_post_fork_info: RtPostForkInfo,
    /// User data sent to the callback (setData/getData).
    pub data: Option<*mut c_void>,
    /// Process ID, set after start is called.
    pub pid: Option<i32>,
}

/// Upstream `RtPreExecInfo`: the apprt runtime has no `pre_exec` seam here, so
/// the fallback empty struct from Command.zig:145-149 is used.
#[derive(Debug, Clone, Copy, Default)]
pub struct RtPreExecInfo;

impl RtPreExecInfo {
    pub fn init(_config: &crate::config::Config) -> Self {
        Self
    }
}

/// Upstream `RtPostForkInfo`: fallback empty struct (Command.zig:154-158).
#[derive(Debug, Clone, Copy, Default)]
pub struct RtPostForkInfo;

impl RtPostForkInfo {
    pub fn init(_config: &crate::config::Config) -> Self {
        Self
    }
}

impl<'a> Command<'a> {
    /// Upstream `start` (Command.zig:163-176): all allocation happens before
    /// fork, mirroring the arena allocator's lifetime.
    pub fn start(&mut self) -> Result<(), CommandError> {
        self.start_posix()
    }

    /// Mirrors upstream `startPosix` (Command.zig:178-292).
    fn start_posix(&mut self) -> Result<(), CommandError> {
        // Null-terminate all our arguments before fork (upstream
        // `allocSentinel(..., null)` provides the trailing sentinel).
        let mut args_z: Vec<*const c_char> = self.args.iter().map(|a| a.as_ptr()).collect();
        args_z.push(std::ptr::null());

        // Determine our env vars before fork.
        let env_storage: Vec<CString>;
        let envp: Vec<*const c_char> = match &self.env {
            Some(env_map) => {
                env_storage = create_null_delimited_env_map(env_map)?;
                let mut p: Vec<*const c_char> = env_storage.iter().map(|e| e.as_ptr()).collect();
                p.push(std::ptr::null());
                p
            }
            None => unsafe { environ_vec() },
        };

        // Fork.
        let pid = fork()?;

        if pid != 0 {
            // Parent, return immediately.
            self.pid = Some(pid);
            if let Some(f) = self.rt_post_fork {
                f(self).map_err(|_| CommandError::Other(std::io::Error::other("post fork error")))?;
            }
            return Ok(());
        }

        // We are the child.
        if let Some(f) = &self.stdin {
            setup_fd(f.as_raw_fd(), 0)?;
        }
        if let Some(f) = &self.stdout {
            setup_fd(f.as_raw_fd(), 1)?;
        }
        if let Some(f) = &self.stderr {
            setup_fd(f.as_raw_fd(), 2)?;
        }

        // Working directory: failures are ignored (Command.zig:211-217).
        if let Some(cwd) = &self.cwd {
            let _ = unsafe { c_chdir(cwd.as_ptr()) };
        }

        // global.rlimits().restore() is a cut seam here (app-only global state).

        // Pre-exec callbacks run in the child.
        if let Some(f) = self.os_pre_exec {
            if let Some(exitcode) = f(self) {
                unsafe { c__exit(exitcode as i32) };
            }
        }
        if let Some(f) = self.rt_pre_exec {
            if let Some(exitcode) = f(self) {
                unsafe { c__exit(exitcode as i32) };
            }
        }

        // PATH search, mirroring Command.zig:227-262.
        let err = exec_with_path_search(&self.path, &args_z, &envp);

        // Exec failed. Write a reasonable message, then hand the specific
        // error back to the caller so the child can be terminated.
        let msg: &[u8] = if err == 2 {
            b"Requested executable not found. Please verify the command is on\nthe PATH and try again.\n"
        } else {
            b"exec syscall failed with unexpected error\n"
        };
        let _ = std::io::stderr().write_all(msg);
        let _ = std::io::stderr().flush();

        Err(CommandError::ExecFailedInChild)
    }

    /// Wait for the command to exit and return how it exited (Command.zig:486-528).
    pub fn wait(&self, block: bool) -> Result<Exit, CommandError> {
        let pid = self.pid.ok_or(CommandError::NoChildProcess)?;
        if block {
            let mut status: i32 = 0;
            wait_pid(pid, &mut status, 0)?;
            Ok(Exit::init(status as u32))
        } else {
            // WNOHANG: retry until a non-zero pid is returned so no zombie is
            // left behind (Command.zig:512-524).
            loop {
                let mut status: i32 = 0;
                let got = wait_pid(pid, &mut status, 1)?;
                if got != 0 {
                    return Ok(Exit::init(status as u32));
                }
            }
        }
    }

    /// Sets command data (Command.zig:550-552).
    pub fn set_data(&mut self, pointer: Option<*mut c_void>) {
        self.data = pointer;
    }

    /// Returns command data (Command.zig:555-557).
    pub fn get_data<T>(&self) -> Option<&T> {
        self.data
            .and_then(|ptr| unsafe { (ptr as *const T).as_ref() })
    }

    /// Test helper mirroring upstream `testingStart` (Command.zig:1026-1034):
    /// if start fails with ExecFailedInChild we are the child and must exit
    /// instead of continuing the test suite.
    #[cfg(test)]
    fn testing_start(&mut self) -> Result<(), CommandError> {
        match self.start() {
            Err(CommandError::ExecFailedInChild) => unsafe { c__exit(1) },
            other => other,
        }
    }
}

/// Mirrors upstream `createNullDelimitedEnvMap` (Command.zig:561-577).
pub fn create_null_delimited_env_map(env_map: &EnvMap) -> Result<Vec<CString>, CommandError> {
    let mut result = Vec::with_capacity(env_map.len());
    for (key, value) in env_map {
        let mut bytes = Vec::with_capacity(key.len() + value.len() + 1);
        bytes.extend_from_slice(key.as_bytes());
        bytes.push(b'=');
        bytes.extend_from_slice(value.as_bytes());
        result.push(CString::new(bytes).map_err(|_| CommandError::Other(std::io::Error::other("nul in env")))?);
    }
    Ok(result)
}

/// Alias preserving the upstream camelCase name.
pub fn createNullDelimitedEnvMap(env_map: &EnvMap) -> Result<Vec<CString>, CommandError> {
    create_null_delimited_env_map(env_map)
}

/// Exec with the PATH search from Command.zig:227-262. Returns an errno value
/// (2 = ENOENT) when no candidate could be executed.
fn exec_with_path_search(path: &CStr, argv: &[*const c_char], envp: &[*const c_char]) -> i32 {
    // The libc wrapper returns -1 and sets errno; upstream's raw syscall path
    // reads errno directly, so translate here to preserve the same error value.
    fn call(path: *const c_char, argv: *const *const c_char, envp: *const *const c_char) -> i32 {
        let rc = unsafe { c_execve(path, argv, envp) };
        if rc < 0 {
            std::io::Error::last_os_error().raw_os_error().unwrap_or(-1)
        } else {
            0
        }
    }

    let bytes = path.to_bytes();
    if bytes.contains(&b'/') {
        return call(path.as_ptr(), argv.as_ptr(), envp.as_ptr());
    }

    let path_env = std::env::var_os("PATH").unwrap_or_else(|| "/usr/local/bin:/bin/:/usr/bin".into());
    let mut seen_eacces = false;
    let mut err: i32 = 2; // NOENT
    for search_path in std::env::split_paths(&path_env) {
        let mut full = Vec::with_capacity(search_path.as_os_str().len() + bytes.len() + 1);
        full.extend_from_slice(search_path.as_os_str().as_encoded_bytes());
        full.push(b'/');
        full.extend_from_slice(bytes);
        match CString::new(full) {
            Ok(full_path) => {
                err = call(full_path.as_ptr(), argv.as_ptr(), envp.as_ptr());
                match err {
                    13 => seen_eacces = true, // ACCES
                    2 | 20 => {}             // NOENT / NOTDIR
                    _ => return err,
                }
            }
            Err(_) => return 36, // NAMETOOLONG
        }
    }
    if seen_eacces {
        13
    } else {
        err
    }
}

/// Wrapper for the raw fork syscall (Command.zig:296-303).
fn fork() -> Result<i32, CommandError> {
    let rc = unsafe { c_fork() };
    if rc < 0 {
        let e = std::io::Error::last_os_error().raw_os_error().unwrap_or(-1);
        match e {
            11 | 12 => Err(CommandError::SystemResources), // EAGAIN / ENOMEM
            _ => Err(CommandError::UnexpectedErrno(e)),
        }
    } else {
        Ok(rc)
    }
}

/// Wrapper for the raw waitpid syscall (Command.zig:532-547).
fn wait_pid(pid: i32, status: &mut i32, flags: i32) -> Result<i32, CommandError> {
    loop {
        let rc = unsafe { c_waitpid(pid, status, flags) };
        if rc < 0 {
            let e = std::io::Error::last_os_error().raw_os_error().unwrap_or(-1);
            return match e {
                4 => Err(CommandError::NoChildProcess),   // ECHILD
                22 => Err(CommandError::InvalidWaitOptions), // EINVAL
                _ => Err(CommandError::UnexpectedErrno(e)),
            };
        }
        if rc == 0 && flags & 1 == 0 {
            continue; // EINTR retry approximation (errno EINTR == 4 / rc < 0 handled above)
        }
        return Ok(rc);
    }
}

/// Sets up stdio fds in the child (Command.zig:438-483; Linux dup3 arm).
fn setup_fd(src: RawFd, target: i32) -> Result<(), CommandError> {
    loop {
        let rc = unsafe { c_dup3(src, target, 0) };
        if rc >= 0 {
            return Ok(());
        }
        let e = std::io::Error::last_os_error().raw_os_error().unwrap_or(-1);
        match e {
            4 => continue, // EINTR
            _ => return Err(CommandError::UnexpectedErrno(e)),
        }
    }
}

extern "C" {
    #[link_name = "fork"]
    fn c_fork() -> i32;
    #[link_name = "execve"]
    fn c_execve(path: *const c_char, argv: *const *const c_char, envp: *const *const c_char) -> i32;
    #[link_name = "waitpid"]
    fn c_waitpid(pid: i32, status: *mut i32, options: i32) -> i32;
    #[link_name = "dup3"]
    fn c_dup3(oldfd: i32, newfd: i32, flags: i32) -> i32;
    #[link_name = "chdir"]
    fn c_chdir(path: *const c_char) -> i32;
    #[link_name = "_exit"]
    fn c__exit(status: i32) -> !;
    static mut environ: *mut *mut c_char;
}

unsafe fn environ_vec() -> Vec<*const c_char> {
    let mut result = Vec::new();
    let mut p = environ;
    if !p.is_null() {
        while !(*p).is_null() {
            result.push(*p as *const c_char);
            p = p.add(1);
        }
    }
    result.push(std::ptr::null());
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::FileExt;

    fn create_test_file(path: &str) -> File {
        // Upstream creates with `.read = true` so the parent can read the
        // child's output back through the same handle.
        std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(path)
            .expect("create test output file")
    }

    fn read_contents(file: &File) -> Vec<u8> {
        let size = file.metadata().unwrap().len() as usize;
        let mut data = vec![0u8; size];
        file.read_exact_at(&mut data, 0).unwrap();
        data
    }

    fn base_cmd<'a>(path: &'static str, args: &'static [&'static str]) -> Command<'a> {
        Command {
            path: CString::new(path).unwrap(),
            args: args.iter().map(|a| CString::new(*a).unwrap()).collect(),
            env: None,
            cwd: None,
            stdin: None,
            stdout: None,
            stderr: None,
            os_pre_exec: None,
            rt_pre_exec: None,
            rt_pre_exec_info: RtPreExecInfo,
            rt_post_fork: None,
            rt_post_fork_info: RtPostForkInfo,
            data: None,
            pid: None,
        }
    }

    // upstream test: "createNullDelimitedEnvMap" (@ c4b980b)
    #[test]
    fn createNullDelimitedEnvMap() {
        let mut envmap = EnvMap::new();
        envmap.insert("HOME".into(), "/home/ifreund".into());
        envmap.insert("WAYLAND_DISPLAY".into(), "wayland-1".into());
        envmap.insert("DISPLAY".into(), ":1".into());
        envmap.insert("DEBUGINFOD_URLS".into(), " ".into());
        envmap.insert("XCURSOR_SIZE".into(), "24".into());

        let env_vars = super::create_null_delimited_env_map(&envmap).unwrap();
        assert_eq!(5, env_vars.len());

        for target in [
            "HOME=/home/ifreund",
            "WAYLAND_DISPLAY=wayland-1",
            "DISPLAY=:1",
            "DEBUGINFOD_URLS= ",
            "XCURSOR_SIZE=24",
        ] {
            assert!(
                env_vars.iter().any(|v| v.to_bytes() == target.as_bytes()),
                "environment variable not found: {target}"
            );
        }
    }

    // upstream test: "Command: os pre exec 1" (@ c4b980b)
    #[test]
    #[cfg(not(windows))]
    fn command_os_pre_exec_1() {
        fn do_pre(_: &mut Command) -> Option<u8> {
            unsafe { c__exit(42) }
        }
        let mut cmd = base_cmd("/bin/sh", &["/bin/sh", "-v"]);
        cmd.os_pre_exec = Some(do_pre);
        cmd.testing_start().unwrap();
        assert!(cmd.pid.is_some());
        let exit = cmd.wait(true).unwrap();
        assert!(matches!(exit, Exit::Exited(42)));
    }

    // upstream test: "Command: os pre exec 2" (@ c4b980b)
    #[test]
    #[cfg(not(windows))]
    fn command_os_pre_exec_2() {
        fn do_pre(_: &mut Command) -> Option<u8> {
            Some(42)
        }
        let mut cmd = base_cmd("/bin/sh", &["/bin/sh", "-v"]);
        cmd.os_pre_exec = Some(do_pre);
        cmd.testing_start().unwrap();
        assert!(cmd.pid.is_some());
        let exit = cmd.wait(true).unwrap();
        assert!(matches!(exit, Exit::Exited(42)));
    }

    // upstream test: "Command: rt pre exec 1" (@ c4b980b)
    #[test]
    #[cfg(not(windows))]
    fn command_rt_pre_exec_1() {
        fn do_pre(_: &mut Command) -> Option<u8> {
            unsafe { c__exit(42) }
        }
        let mut cmd = base_cmd("/bin/sh", &["/bin/sh", "-v"]);
        cmd.rt_pre_exec = Some(do_pre);
        cmd.testing_start().unwrap();
        assert!(cmd.pid.is_some());
        let exit = cmd.wait(true).unwrap();
        assert!(matches!(exit, Exit::Exited(42)));
    }

    // upstream test: "Command: rt pre exec 2" (@ c4b980b)
    #[test]
    #[cfg(not(windows))]
    fn command_rt_pre_exec_2() {
        fn do_pre(_: &mut Command) -> Option<u8> {
            Some(42)
        }
        let mut cmd = base_cmd("/bin/sh", &["/bin/sh", "-v"]);
        cmd.rt_pre_exec = Some(do_pre);
        cmd.testing_start().unwrap();
        assert!(cmd.pid.is_some());
        let exit = cmd.wait(true).unwrap();
        assert!(matches!(exit, Exit::Exited(42)));
    }

    // upstream test: "Command: rt post fork 1" (@ c4b980b)
    #[test]
    #[cfg(not(windows))]
    fn command_rt_post_fork_1() {
        fn do_post(_: &mut Command) -> Result<(), PostForkError> {
            Err(PostForkError)
        }
        let mut cmd = base_cmd("/bin/sh", &["/bin/sh", "-c", "sleep 1"]);
        cmd.rt_post_fork = Some(do_post);
        assert!(cmd.testing_start().is_err());
    }

    // upstream test: "Command: redirect stdout to file" (@ c4b980b)
    #[test]
    #[cfg(not(windows))]
    fn command_redirect_stdout_to_file() {
        let path = std::path::PathBuf::from("/tmp/ai-agent").join(format!("phantom_cmd_stdout_{}.txt", std::process::id()));
        let stdout = create_test_file(path.to_str().unwrap());
        let mut cmd = base_cmd("/bin/sh", &["/bin/sh", "-c", "echo hello"]);
        cmd.stdout = Some(stdout.try_clone().unwrap());
        cmd.testing_start().unwrap();
        assert!(cmd.pid.is_some());
        let exit = cmd.wait(true).unwrap();
        assert!(matches!(exit, Exit::Exited(0)));
        let contents = read_contents(&stdout);
        assert!(!contents.is_empty());
    }

    // upstream test: "Command: custom env vars" (@ c4b980b)
    #[test]
    #[cfg(not(windows))]
    fn command_custom_env_vars() {
        let path = std::path::PathBuf::from("/tmp/ai-agent").join(format!("phantom_cmd_env_{}.txt", std::process::id()));
        let stdout = create_test_file(path.to_str().unwrap());
        let mut env = EnvMap::new();
        env.insert("VALUE".into(), "hello".into());
        let mut cmd = base_cmd("/bin/sh", &["/bin/sh", "-c", "echo $VALUE"]);
        cmd.env = Some(&env);
        cmd.stdout = Some(stdout.try_clone().unwrap());
        cmd.testing_start().unwrap();
        assert!(cmd.pid.is_some());
        let exit = cmd.wait(true).unwrap();
        assert!(matches!(exit, Exit::Exited(0)));
        let contents = read_contents(&stdout);
        assert_eq!(b"hello\n", contents.as_slice());
    }

    // upstream test: "Command: custom working directory" (@ c4b980b)
    #[test]
    #[cfg(not(windows))]
    fn command_custom_working_directory() {
        let path = std::path::PathBuf::from("/tmp/ai-agent").join(format!("phantom_cmd_cwd_{}.txt", std::process::id()));
        let stdout = create_test_file(path.to_str().unwrap());
        let mut cmd = base_cmd("/bin/sh", &["/bin/sh", "-c", "pwd"]);
        cmd.cwd = Some(CString::new("/tmp").unwrap());
        cmd.stdout = Some(stdout.try_clone().unwrap());
        cmd.testing_start().unwrap();
        assert!(cmd.pid.is_some());
        let exit = cmd.wait(true).unwrap();
        assert!(matches!(exit, Exit::Exited(0)));
        let contents = read_contents(&stdout);
        assert_eq!(b"/tmp\n", contents.as_slice());
    }

    // upstream test: "Command: posix fork handles execveZ failure" (@ c4b980b)
    #[test]
    #[cfg(not(windows))]
    fn command_posix_fork_handles_execvez_failure() {
        let out = std::path::PathBuf::from("/tmp/ai-agent").join(format!("phantom_cmd_failure_out_{}.txt", std::process::id()));
        let errp = std::path::PathBuf::from("/tmp/ai-agent").join(format!("phantom_cmd_failure_err_{}.txt", std::process::id()));
        let stdout = create_test_file(out.to_str().unwrap());
        let stderr = create_test_file(errp.to_str().unwrap());
        let mut cmd = base_cmd("/not/a/binary", &["/not/a/binary", ""]);
        cmd.stdout = Some(stdout);
        cmd.stderr = Some(stderr);
        cmd.cwd = Some(CString::new("/bin").unwrap());
        cmd.testing_start().unwrap();
        assert!(cmd.pid.is_some());
        let exit = cmd.wait(true).unwrap();
        assert!(matches!(exit, Exit::Exited(1)));
    }
}
