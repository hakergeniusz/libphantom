// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/flatpak.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Flatpak detection and host command execution via GIO/GLib D-Bus.
//! The xev-specific `waitXev` API is deferred (D11 maps xev to tokio in
//! phantom-termio; this crate has no event loop).

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_uint, c_void};
use std::sync::{Condvar, Mutex};
use super::{passwd, EnvMap};

#[repr(C)]
struct GError {
    domain: u32,
    code: c_int,
    message: *mut c_char,
}

enum GDBusConnection {}
enum GMainContext {}
enum GMainLoop {}
enum GVariant {}
enum GVariantType {}
enum GUnixFDList {}

type GBusType = c_int;
const G_BUS_TYPE_SESSION: GBusType = 2;
const G_DBUS_CALL_FLAGS_NONE: c_int = 0;
const G_MAXINT: c_int = 2_147_483_647;

#[link(name = "gio-2.0")]
#[link(name = "gobject-2.0")]
#[link(name = "glib-2.0")]
extern "C" {
    fn g_bus_get_sync(bus_type: GBusType, cancellable: *mut c_void, error: *mut *mut GError) -> *mut GDBusConnection;
    fn g_main_context_new() -> *mut GMainContext;
    fn g_main_context_unref(ctx: *mut GMainContext);
    fn g_main_context_push_thread_default(ctx: *mut GMainContext);
    fn g_main_context_pop_thread_default(ctx: *mut GMainContext);
    fn g_main_loop_new(ctx: *mut GMainContext, is_running: c_int) -> *mut GMainLoop;
    fn g_main_loop_unref(loop_: *mut GMainLoop);
    fn g_main_loop_run(loop_: *mut GMainLoop);
    fn g_main_loop_quit(loop_: *mut GMainLoop);
    fn g_object_unref(object: *mut c_void);
    fn g_error_free(error: *mut GError);

    fn g_unix_fd_list_new() -> *mut GUnixFDList;
    fn g_unix_fd_list_append(list: *mut GUnixFDList, fd: c_int, error: *mut *mut GError) -> c_int;

    fn g_variant_type_new(type_string: *const c_char) -> *mut GVariantType;
    fn g_variant_type_free(type_: *mut GVariantType);
    fn g_variant_new_array(child_type: *const GVariantType, children: *const *mut GVariant, n: usize) -> *mut GVariant;
    fn g_variant_new_fixed_array(elem_type: *const GVariantType, data: *const c_void, n: usize, size: usize) -> *mut GVariant;
    fn g_variant_new_uint32(value: u32) -> *mut GVariant;
    fn g_variant_new_byte(value: u8) -> *mut GVariant;
    fn g_variant_new_boolean(value: c_int) -> *mut GVariant;
    fn g_variant_new_handle(value: c_int) -> *mut GVariant;
    fn g_variant_new_string(value: *const c_char) -> *mut GVariant;
    fn g_variant_new_dict_entry(key: *mut GVariant, value: *mut GVariant) -> *mut GVariant;
    fn g_variant_new_tuple(children: *mut *mut GVariant, n: usize) -> *mut GVariant;
    fn g_variant_ref_sink(value: *mut GVariant) -> *mut GVariant;
    fn g_variant_unref(value: *mut GVariant);
    fn g_variant_get_child_value(value: *mut GVariant, index: usize) -> *mut GVariant;
    fn g_variant_get_uint32(value: *mut GVariant) -> u32;

    fn g_get_current_dir() -> *mut c_char;
    fn g_free(ptr: *mut c_void);

    fn g_dbus_connection_signal_subscribe(
        connection: *mut GDBusConnection,
        sender: *const c_char,
        interface: *const c_char,
        member: *const c_char,
        object_path: *const c_char,
        arg0: *const c_char,
        flags: u32,
        callback: Option<unsafe extern "C" fn(*mut GDBusConnection, *const c_char, *const c_char, *const c_char, *const c_char, *mut GVariant, *mut c_void)>,
        user_data: *mut c_void,
        destroy_data: *mut c_void,
    ) -> u32;
    fn g_dbus_connection_signal_unsubscribe(connection: *mut GDBusConnection, id: u32);
    fn g_dbus_connection_call_sync(
        connection: *mut GDBusConnection,
        bus_name: *const c_char,
        object_path: *const c_char,
        interface: *const c_char,
        method_name: *const c_char,
        parameters: *mut GVariant,
        reply_type: *mut GVariantType,
        flags: c_int,
        timeout_msecs: c_int,
        cancellable: *mut c_void,
        error: *mut *mut GError,
    ) -> *mut GVariant;
    fn g_dbus_connection_call_with_unix_fd_list_sync(
        connection: *mut GDBusConnection,
        bus_name: *const c_char,
        object_path: *const c_char,
        interface: *const c_char,
        method_name: *const c_char,
        parameters: *mut GVariant,
        reply_type: *mut GVariantType,
        flags: c_int,
        timeout_msecs: c_int,
        fd_list: *mut GUnixFDList,
        out_fd_list: *mut *mut GUnixFDList,
        cancellable: *mut c_void,
        error: *mut *mut GError,
    ) -> *mut GVariant;
}

/// Returns true if we're running in a Flatpak environment.
pub fn is_flatpak() -> bool {
    if cfg!(not(target_os = "linux")) {
        return false;
    }
    std::path::Path::new("/.flatpak-info").exists()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    FlatpakMustBeStarted,
    FlatpakSpawnFail,
    FlatpakSetupFail,
    FlatpakRPCFail,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Init,
    Err,
    Started { pid: u32, subscription: u32, loop_ptr: usize },
    Exited { pid: u32, status: u8 },
}

/// Execute commands on the host via org.freedesktop.Flatpak.Development.
/// This runs its own thread and GLib event loop so the command behaves
/// synchronously, like a child process.
pub struct FlatpakHostCommand {
    pub argv: Vec<String>,
    pub cwd: Option<String>,
    pub env: Option<EnvMap>,
    pub stdin: c_int,
    pub stdout: c_int,
    pub stderr: c_int,
    state: Mutex<State>,
    state_cv: Condvar,
}

impl FlatpakHostCommand {
    pub fn new(argv: Vec<String>, stdin: c_int, stdout: c_int, stderr: c_int) -> FlatpakHostCommand {
        FlatpakHostCommand {
            argv,
            cwd: None,
            env: None,
            stdin,
            stdout,
            stderr,
            state: Mutex::new(State::Init),
            state_cv: Condvar::new(),
        }
    }

    fn update_state(&self, state: State) {
        *self.state.lock().unwrap() = state;
        self.state_cv.notify_all();
    }

    /// Spawn the command. The self pointer must remain stable.
    pub fn spawn(&mut self) -> Result<u32, Error> {
        let ptr = self as *mut FlatpakHostCommand as usize;
        let thread = std::thread::Builder::new()
            .name("flatpak-host-command".to_string())
            .spawn(move || thread_main(ptr as *mut FlatpakHostCommand))
            .map_err(|_| Error::FlatpakSpawnFail)?;
        let _ = thread; // detached: terminates on command exit

        let mut state = self.state.lock().unwrap();
        while *state == State::Init {
            state = self.state_cv.wait(state).unwrap();
        }
        match *state {
            State::Init => unreachable!(),
            State::Err => Err(Error::FlatpakSpawnFail),
            State::Started { pid, .. } | State::Exited { pid, .. } => Ok(pid),
        }
    }

    /// Wait for the process to end and return the exit status. Once this
    /// returns the state resets to Init.
    pub fn wait(&mut self) -> Result<u8, Error> {
        let mut state = self.state.lock().unwrap();
        loop {
            match *state {
                State::Init => return Err(Error::FlatpakMustBeStarted),
                State::Err => return Err(Error::FlatpakSpawnFail),
                State::Started { .. } => {}
                State::Exited { status, .. } => {
                    *state = State::Init;
                    self.state_cv.notify_all();
                    return Ok(status);
                }
            }
            state = self.state_cv.wait(state).unwrap();
        }
    }

    /// Send a signal to the started command. Does nothing if not started.
    pub fn signal(&self, sig: u8, pg: bool) -> Result<(), Error> {
        let pid = match *self.state.lock().unwrap() {
            State::Started { pid, .. } => pid,
            _ => return Ok(()),
        };
        let mut g_err: *mut GError = std::ptr::null_mut();
        let bus = unsafe { g_bus_get_sync(G_BUS_TYPE_SESSION, std::ptr::null_mut(), &mut g_err) };
        if bus.is_null() {
            unsafe { g_error_free(g_err) };
            return Err(Error::FlatpakSetupFail);
        }
        let params = unsafe {
            let mut children = [
                g_variant_new_uint32(pid),
                g_variant_new_byte(sig),
                g_variant_new_boolean(if pg { 1 } else { 0 }),
            ];
            g_variant_ref_sink(g_variant_new_tuple(children.as_mut_ptr(), children.len()))
        };
        let reply_type = unsafe { c_variant_type("()") };
        let reply = unsafe {
            g_dbus_connection_call_sync(
                bus,
                c"org.freedesktop.Flatpak".as_ptr(),
                c"/org/freedesktop/Flatpak/Development".as_ptr(),
                c"org.freedesktop.Flatpak.Development".as_ptr(),
                c"HostCommandSignal".as_ptr(),
                params,
                reply_type,
                G_DBUS_CALL_FLAGS_NONE,
                G_MAXINT,
                std::ptr::null_mut(),
                &mut g_err,
            )
        };
        if !g_err.is_null() {
            unsafe { g_error_free(g_err) };
            return Ok(());
        }
        unsafe {
            if !reply.is_null() {
                g_variant_unref(reply);
            }
            g_variant_unref(params);
            g_variant_type_free(reply_type);
            g_object_unref(bus as *mut c_void);
        }
        Ok(())
    }

    /// Start the command on the host. The self pointer must remain stable.
    fn start(&mut self, bus: *mut GDBusConnection, loop_: *mut GMainLoop) -> Result<(), Error> {
        let mut g_err: *mut GError = std::ptr::null_mut();
        let fd_list = unsafe { g_unix_fd_list_new() };
        for fd in [self.stdin, self.stdout, self.stderr] {
            let index = unsafe { g_unix_fd_list_append(fd_list, fd, &mut g_err) };
            if index < 0 {
                unsafe {
                    g_error_free(g_err);
                    g_object_unref(fd_list as *mut c_void);
                }
                return Err(Error::FlatpakSetupFail);
            }
        }

        let fd_child_type = unsafe { c_variant_type("a{uh}") };
        let env_child_type = unsafe { c_variant_type("a{ss}") };
        let byte_type = unsafe { c_variant_type("y") };

        // Build a{uh}: {0:stdin, 1:stdout, 2:stderr}
        let mut fd_entries: Vec<*mut GVariant> = Vec::new();
        for (index, fd) in [self.stdin, self.stdout, self.stderr].into_iter().enumerate() {
            unsafe {
                fd_entries.push(g_variant_new_dict_entry(
                    g_variant_new_uint32(index as u32),
                    g_variant_new_handle(fd),
                ));
            }
        }
        let fd_variant = unsafe { g_variant_new_array(fd_child_type, fd_entries.as_ptr(), fd_entries.len()) };

        // Build a{ss} from our environment, if any.
        let mut env_entries: Vec<*mut GVariant> = Vec::new();
        if let Some(env) = &self.env {
            for (key, value) in env {
                let k = CString::new(key.as_str()).unwrap_or_default();
                let v = CString::new(value.as_str()).unwrap_or_default();
                unsafe {
                    env_entries.push(g_variant_new_dict_entry(
                        g_variant_new_string(k.as_ptr()),
                        g_variant_new_string(v.as_ptr()),
                    ));
                }
            }
        }
        let env_variant = unsafe { g_variant_new_array(env_child_type, env_entries.as_ptr(), env_entries.len()) };

        // Build aay: each argv as a NUL-terminated byte array.
        let mut args: Vec<*mut GVariant> = Vec::new();
        let mut arg_cstrings: Vec<CString> = Vec::new();
        for arg in &self.argv {
            let c = CString::new(arg.as_str()).unwrap_or_default();
            arg_cstrings.push(c);
        }
        for c in &arg_cstrings {
            let bytes = c.as_bytes_with_nul();
            unsafe {
                args.push(g_variant_new_fixed_array(
                    byte_type,
                    bytes.as_ptr() as *const c_void,
                    bytes.len(),
                    1,
                ));
            }
        }
        let args_variant = unsafe { g_variant_new_array(c_variant_type("ay"), args.as_ptr(), args.len()) };

        let cwd_raw = unsafe { g_get_current_dir() };
        let cwd_c = unsafe { CStr::from_ptr(cwd_raw) }.to_owned();
        unsafe { g_free(cwd_raw as *mut c_void) };
        let cwd_bytes = cwd_c.as_bytes_with_nul();
        let cwd_variant = unsafe {
            g_variant_new_fixed_array(byte_type, cwd_bytes.as_ptr() as *const c_void, cwd_bytes.len(), 1)
        };

        // Flags: watch_bus = true (bit 1).
        let flags: c_uint = 1 << 1;
        let params = unsafe {
            let mut children = [
                cwd_variant,
                args_variant,
                fd_variant,
                env_variant,
                g_variant_new_uint32(flags),
            ];
            g_variant_ref_sink(g_variant_new_tuple(children.as_mut_ptr(), children.len()))
        };

        let subscription = unsafe {
            g_dbus_connection_signal_subscribe(
                bus,
                c"org.freedesktop.Flatpak".as_ptr(),
                c"org.freedesktop.Flatpak.Development".as_ptr(),
                c"HostCommandExited".as_ptr(),
                c"/org/freedesktop/Flatpak/Development".as_ptr(),
                std::ptr::null(),
                0,
                Some(on_exit),
                self as *mut FlatpakHostCommand as *mut c_void,
                std::ptr::null_mut(),
            )
        };

        let reply_type = unsafe { c_variant_type("(u)") };
        let reply = unsafe {
            g_dbus_connection_call_with_unix_fd_list_sync(
                bus,
                c"org.freedesktop.Flatpak".as_ptr(),
                c"/org/freedesktop/Flatpak/Development".as_ptr(),
                c"org.freedesktop.Flatpak.Development".as_ptr(),
                c"HostCommand".as_ptr(),
                params,
                reply_type,
                G_DBUS_CALL_FLAGS_NONE,
                G_MAXINT,
                fd_list,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &mut g_err,
            )
        };
        if reply.is_null() {
            unsafe {
                g_dbus_connection_signal_unsubscribe(bus, subscription);
                g_error_free(g_err);
                g_variant_unref(params);
                g_variant_type_free(reply_type);
                g_object_unref(fd_list as *mut c_void);
                g_variant_type_free(fd_child_type);
                g_variant_type_free(env_child_type);
                g_variant_type_free(byte_type);
            }
            return Err(Error::FlatpakRPCFail);
        }
        let pid = unsafe {
            let child = g_variant_get_child_value(reply, 0);
            let pid = g_variant_get_uint32(child);
            g_variant_unref(child);
            pid
        };

        self.update_state(State::Started {
            pid,
            subscription,
            loop_ptr: loop_ as usize,
        });

        unsafe {
            g_variant_unref(reply);
            g_variant_unref(params);
            g_variant_type_free(reply_type);
            g_variant_type_free(fd_child_type);
            g_variant_type_free(env_child_type);
            g_variant_type_free(byte_type);
            g_object_unref(fd_list as *mut c_void);
        }
        Ok(())
    }
}

unsafe fn c_variant_type(s: &str) -> *mut GVariantType {
    let c = CString::new(s).unwrap_or_default();
    g_variant_type_new(c.as_ptr())
}

unsafe extern "C" fn on_exit(
    bus: *mut GDBusConnection,
    _sender: *const c_char,
    _interface: *const c_char,
    _member: *const c_char,
    _object: *const c_char,
    params: *mut GVariant,
    user_data: *mut c_void,
) {
    let self_ = &*(user_data as *const FlatpakHostCommand);
    let state = *self_.state.lock().unwrap();
    let State::Started { pid: expected, subscription, loop_ptr } = state else {
        return;
    };
    let (pid, raw_status) = unsafe {
        let p0 = g_variant_get_child_value(params, 0);
        let p1 = g_variant_get_child_value(params, 1);
        let pid = g_variant_get_uint32(p0);
        let status = g_variant_get_uint32(p1);
        g_variant_unref(p0);
        g_variant_unref(p1);
        (pid, status)
    };
    if pid != expected {
        return;
    }
    // W.EXITSTATUS(raw) == (raw >> 8) & 0xff
    let status = ((raw_status >> 8) & 0xff) as u8;
    self_.update_state(State::Exited { pid, status });
    unsafe {
        g_dbus_connection_signal_unsubscribe(bus, subscription);
        g_main_loop_quit(loop_ptr as *mut GMainLoop);
    }
}

fn thread_main(self_: *mut FlatpakHostCommand) {
    unsafe {
        let ctx = g_main_context_new();
        g_main_context_push_thread_default(ctx);
        let loop_ = g_main_loop_new(ctx, 1);
        let mut g_err: *mut GError = std::ptr::null_mut();
        let bus = g_bus_get_sync(G_BUS_TYPE_SESSION, std::ptr::null_mut(), &mut g_err);
        if bus.is_null() {
            (*self_).update_state(State::Err);
            if !g_err.is_null() {
                g_error_free(g_err);
            }
        } else {
            if let Err(_) = (*self_).start(bus, loop_) {
                (*self_).update_state(State::Err);
            } else {
                g_main_loop_run(loop_);
            }
            g_object_unref(bus as *mut c_void);
        }
        g_main_loop_unref(loop_);
        g_main_context_pop_thread_default(ctx);
        g_main_context_unref(ctx);
    }
}

/// Run `getent passwd <name>` on the host and parse the shell and home fields.
pub fn getent_passwd(name: &str, buf: &mut [u8]) -> Option<passwd::Entry> {
    let [read_fd, write_fd] = super::pipe::pipe().ok()?;
    let command = format!("getent passwd {}", name);
    let mut cmd = FlatpakHostCommand::new(
        vec!["/bin/sh".to_string(), "-l".to_string(), "-c".to_string(), command],
        read_fd,
        write_fd,
        write_fd,
    );
    cmd.spawn().ok()?;
    let _ = cmd.wait();
    // Close the child side so the read side observes EOF.
    unsafe { close(write_fd) };

    let mut output = Vec::new();
    loop {
        let n = unsafe {
            libc_read(read_fd, buf.as_mut_ptr() as *mut c_void, buf.len())
        };
        if n <= 0 {
            break;
        }
        output.extend_from_slice(&buf[..n as usize]);
        if output.len() > buf.len() {
            break;
        }
    }
    unsafe { close(read_fd) };
    let text = String::from_utf8_lossy(&output);
    let trimmed = text.trim_end_matches(|c| c == ' ' || c == '\r' || c == '\n');
    let mut fields = trimmed.rsplit(':');
    Some(passwd::Entry {
        shell: fields.next().map(str::to_string),
        home: fields.next().map(str::to_string),
        name: None,
    })
}

extern "C" {
    fn read(fd: c_int, buf: *mut c_void, count: usize) -> isize;
    fn close(fd: c_int) -> c_int;
}

unsafe fn libc_read(fd: c_int, buf: *mut c_void, count: usize) -> isize {
    read(fd, buf, count)
}
