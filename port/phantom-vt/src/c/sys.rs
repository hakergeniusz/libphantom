// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/c/sys.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Mirrors upstream `src/terminal/c/sys.zig` sys-callback dispatch. The
//! terminal sys seam (`terminal::sys`) is represented by a local installed
//! flag so this module stays self-contained.

use std::ffi::c_void;
use std::option::Option as Maybe;
use std::sync::Mutex;

use super::Result as CResult;

/// C: GhosttySysImage
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub data: *mut u8,
    pub data_len: usize,
}

impl Image {
    fn zeroed() -> Image {
        Image::default()
    }
}

/// C: GhosttySysDecodePngFn
pub type DecodePngFn = unsafe extern "C" fn(
    userdata: *mut c_void,
    alloc: *const c_void,
    data: *const u8,
    len: usize,
    out: *mut Image,
) -> bool;

/// C: GhosttySysRandomSecureFn
pub type RandomSecureFn =
    unsafe extern "C" fn(userdata: *mut c_void, buffer: *mut u8, len: usize) -> bool;

/// C: GhosttySysLogLevel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum LogLevel {
    Error = 0,
    Warning = 1,
    Info = 2,
    Debug = 3,
}

/// C: GhosttySysLogFn
pub type LogFn = unsafe extern "C" fn(
    userdata: *mut c_void,
    level: LogLevel,
    scope: *const u8,
    scope_len: usize,
    message: *const u8,
    message_len: usize,
);

/// C: GhosttySysOption
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum Option {
    Invalid = 0,
    Userdata = 1,
    DecodePng = 2,
    Log = 3,
    RandomSecure = 4,
}

#[derive(Default)]
struct Global {
    userdata: *mut c_void,
    decode_png: Maybe<DecodePngFn>,
    log: Maybe<LogFn>,
    random_secure: Maybe<RandomSecureFn>,
    /// Mirrors `terminal_sys.decode_png` being installed.
    terminal_decode_png_installed: bool,
    /// Mirrors `terminal_sys.random_secure` being installed.
    terminal_random_secure_installed: bool,
}

// Raw pointers are not `Send`; the global is only touched under `GLOBAL.lock()`.
struct GlobalCell(Mutex<Global>);
unsafe impl Send for GlobalCell {}
unsafe impl Sync for GlobalCell {}

impl GlobalCell {
    fn lock(&self) -> std::sync::MutexGuard<'_, Global> {
        self.0.lock().unwrap()
    }
}

static GLOBAL: GlobalCell = GlobalCell(Mutex::new(Global {
    userdata: std::ptr::null_mut(),
    decode_png: None,
    log: None,
    random_secure: None,
    terminal_decode_png_installed: false,
    terminal_random_secure_installed: false,
}));

/// Zig tests run sequentially; serialize these global-state tests in Rust too.
#[cfg(test)]
static TEST_LOCK: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    InvalidData,
}

/// Zig-compatible wrapper that calls through to the stored C callback.
pub fn decode_png_wrapper(data: &[u8]) -> std::result::Result<Image, DecodeError> {
    let func = GLOBAL
        .lock()
        .decode_png
        .ok_or(DecodeError::InvalidData)?;

    // Hand the callback a zeroed struct instead of an undefined one.
    let mut out = Image::zeroed();
    if !unsafe { func(std::ptr::null_mut(), std::ptr::null(), data.as_ptr(), data.len(), &mut out) } {
        return Err(DecodeError::InvalidData);
    }
    if out.data.is_null() {
        return Err(DecodeError::InvalidData);
    }
    Ok(out)
}

/// Set a C sys option. `value` is a pointer to the typed value, or NULL.
pub unsafe fn set(option: Option, value: *const c_void) -> CResult {
    match option {
        Option::Invalid => return CResult::invalid_value,
        Option::Userdata => GLOBAL.lock().userdata = value as *mut c_void,
        Option::DecodePng => {
            let mut global = GLOBAL.lock();
            global.decode_png = if value.is_null() {
                None
            } else {
                Some(std::mem::transmute::<*const c_void, DecodePngFn>(value))
            };
            global.terminal_decode_png_installed = !value.is_null();
        }
        Option::Log => {
            GLOBAL.lock().log = if value.is_null() {
                None
            } else {
                Some(std::mem::transmute::<*const c_void, LogFn>(value))
            };
        }
        Option::RandomSecure => {
            let mut global = GLOBAL.lock();
            global.random_secure = if value.is_null() {
                None
            } else {
                Some(std::mem::transmute::<*const c_void, RandomSecureFn>(value))
            };
            global.terminal_random_secure_installed = !value.is_null();
        }
    }
    CResult::success
}

/// Dispatch a log message to the installed C callback, if any.
fn emit_log(level: LogLevel, scope: &[u8], message: &[u8]) {
    let func = match GLOBAL.lock().log {
        Some(func) => func,
        None => return,
    };
    unsafe {
        func(
            std::ptr::null_mut(),
            level,
            scope.as_ptr(),
            scope.len(),
            message.as_ptr(),
            message.len(),
        )
    }
}

/// Emit a formatted log through the C callback in 2048-byte chunks
/// (upstream `LogEmitter.buffer_size`).
pub fn log_fn(level: LogLevel, scope: &str, message: &str) {
    if GLOBAL.lock().log.is_none() {
        return;
    }
    const CHUNK: usize = 2048;
    let bytes = message.as_bytes();
    let mut offset = 0;
    while offset < bytes.len() {
        let n = CHUNK.min(bytes.len() - offset);
        emit_log(level, scope.as_bytes(), &bytes[offset..][..n]);
        offset += n;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reset() {
        let mut global = GLOBAL.lock();
        global.log = None;
        global.decode_png = None;
        global.userdata = std::ptr::null_mut();
        global.terminal_decode_png_installed = false;
    }

    // upstream test: "set decode_png with null clears"
    #[test]
    fn set_decode_png_with_null_clears() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset();
        assert_eq!(CResult::success, unsafe { set(Option::DecodePng, std::ptr::null()) });
        assert!(!GLOBAL.lock().terminal_decode_png_installed);
    }

    // upstream test: "set decode_png installs wrapper"
    #[test]
    fn set_decode_png_installs_wrapper() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset();
        unsafe extern "C" fn decode(
            _: *mut c_void,
            _: *const c_void,
            _: *const u8,
            _: usize,
            out: *mut Image,
        ) -> bool {
            unsafe { *out = Image { width: 1, height: 1, data: std::ptr::null_mut(), data_len: 0 } };
            true
        }
        let callback = decode as *const c_void;
        assert_eq!(CResult::success, unsafe { set(Option::DecodePng, callback) });
        assert!(GLOBAL.lock().terminal_decode_png_installed);

        assert_eq!(CResult::success, unsafe { set(Option::DecodePng, std::ptr::null()) });
        assert!(!GLOBAL.lock().terminal_decode_png_installed);
    }

    // upstream test: "decode_png output is zeroed before the callback"
    #[test]
    fn decode_png_output_is_zeroed_before_the_callback() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset();
        // The observed struct is stored as plain data so the static is Sync.
        static SEEN: Mutex<Maybe<(u32, u32, usize, bool)>> = Mutex::new(None);
        unsafe extern "C" fn decode(
            _: *mut c_void,
            _: *const c_void,
            _: *const u8,
            _: usize,
            out: *mut Image,
        ) -> bool {
            let out = unsafe { *out };
            *SEEN.lock().unwrap() = Some((out.width, out.height, out.data_len, out.data.is_null()));
            true
        }
        let callback = decode as *const c_void;
        assert_eq!(CResult::success, unsafe { set(Option::DecodePng, callback) });

        // Success with no data is rejected rather than read as garbage.
        assert_eq!(Err(DecodeError::InvalidData), decode_png_wrapper(b"png"));
        // The callback saw an all-zero struct.
        assert_eq!(Some((0, 0, 0, true)), *SEEN.lock().unwrap());

        unsafe { set(Option::DecodePng, std::ptr::null()) };
    }

    // upstream test: "set log with null clears"
    #[test]
    fn set_log_with_null_clears() {
        let _guard = TEST_LOCK.lock().unwrap();
        GLOBAL.lock().log = None;
        assert_eq!(CResult::success, unsafe { set(Option::Log, std::ptr::null()) });
        assert!(GLOBAL.lock().log.is_none());
    }

    // upstream test: "set log installs callback"
    #[test]
    fn set_log_installs_callback() {
        let _guard = TEST_LOCK.lock().unwrap();
        static CALLED: Mutex<bool> = Mutex::new(false);
        unsafe extern "C" fn log_cb(
            _: *mut c_void,
            _: LogLevel,
            _: *const u8,
            _: usize,
            _: *const u8,
            _: usize,
        ) {
            *CALLED.lock().unwrap() = true;
        }
        let callback = log_cb as *const c_void;
        assert_eq!(CResult::success, unsafe { set(Option::Log, callback) });
        assert!(GLOBAL.lock().log.is_some());

        emit_log(LogLevel::Info, b"test", b"hello");
        assert!(*CALLED.lock().unwrap());

        *CALLED.lock().unwrap() = false;
        assert_eq!(CResult::success, unsafe { set(Option::Log, std::ptr::null()) });
        assert!(GLOBAL.lock().log.is_none());

        emit_log(LogLevel::Info, b"test", b"should not arrive");
        assert!(!*CALLED.lock().unwrap());
    }

    // Helper for the four logFn chunking tests.
    fn check_log_chunks(message: &str, expected_calls: Maybe<usize>, expected_len: usize) {
        static CALL_COUNT: Mutex<usize> = Mutex::new(0);
        static TOTAL_LEN: Mutex<usize> = Mutex::new(0);
        unsafe extern "C" fn log_cb(
            _: *mut c_void,
            _: LogLevel,
            _: *const u8,
            _: usize,
            _: *const u8,
            msg_len: usize,
        ) {
            assert!(msg_len <= 2048);
            *CALL_COUNT.lock().unwrap() += 1;
            *TOTAL_LEN.lock().unwrap() += msg_len;
        }

        *CALL_COUNT.lock().unwrap() = 0;
        *TOTAL_LEN.lock().unwrap() = 0;
        GLOBAL.lock().log = Some(log_cb);
        log_fn(LogLevel::Info, "", message);
        GLOBAL.lock().log = None;

        if let Some(calls) = expected_calls {
            assert_eq!(calls, *CALL_COUNT.lock().unwrap());
        } else {
            assert!(*CALL_COUNT.lock().unwrap() >= 2);
        }
        assert_eq!(expected_len, *TOTAL_LEN.lock().unwrap());
    }

    // upstream test: "logFn small message single chunk"
    #[test]
    fn log_fn_small_message_single_chunk() {
        let _guard = TEST_LOCK.lock().unwrap();
        check_log_chunks("hello", Some(1), 5);
    }

    // upstream test: "logFn message exceeding chunk size is split"
    #[test]
    fn log_fn_message_exceeding_chunk_size_is_split() {
        let _guard = TEST_LOCK.lock().unwrap();
        check_log_chunks(&"A".repeat(3000), None, 3000);
    }

    // upstream test: "logFn message exactly at chunk boundary"
    #[test]
    fn log_fn_message_exactly_at_chunk_boundary() {
        let _guard = TEST_LOCK.lock().unwrap();
        check_log_chunks(&"B".repeat(2048), Some(1), 2048);
    }

    // upstream test: "logFn message exactly double chunk size"
    #[test]
    fn log_fn_message_exactly_double_chunk_size() {
        let _guard = TEST_LOCK.lock().unwrap();
        check_log_chunks(&"C".repeat(4096), Some(2), 4096);
    }

    // upstream test: "set userdata"
    #[test]
    fn set_userdata() {
        let _guard = TEST_LOCK.lock().unwrap();
        let mut data: u32 = 42;
        let ptr = &mut data as *mut u32 as *const c_void;
        assert_eq!(CResult::success, unsafe { set(Option::Userdata, ptr) });
        assert_eq!(ptr as *mut c_void, GLOBAL.lock().userdata);

        assert_eq!(CResult::success, unsafe { set(Option::Userdata, std::ptr::null()) });
        assert!(GLOBAL.lock().userdata.is_null());
    }
}
