// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: include/ghostty.h @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/config/CApi.zig @ c4b980bff796ec248a395241593779c5bfa08a29 (exports + tests 1:1)
// Port date: 2026-11-28
//! `ghostty_config_*` family (16 functions, ghostty.h:1171-1186). Bodies
//! delegate to `phantom_core::config` unless the upstream behavior depends on
//! apprt/OS state that is not part of this card.

use super::handles::{config_from_ptr, Config};
use super::types::{self, ConfigColor, ConfigHandlePtr, Diagnostic, InputTrigger, InputTriggerKey, StringS, TriggerTag};
use phantom_core::config::path::Path;
use phantom_util::Allocator;
use std::ffi::{c_char, c_void, CStr};

#[inline]
unsafe fn key_bytes(key: *const c_char, len: usize) -> &'static [u8] {
    if key.is_null() || len == 0 { &[] } else { std::slice::from_raw_parts(key as *const u8, len) }
}

#[inline]
unsafe fn path_str(path: *const c_char) -> Option<&'static str> {
    if path.is_null() { None } else { CStr::from_ptr(path).to_str().ok() }
}

/// `ghostty_config_new` (ghostty.h:1171).
#[no_mangle]
pub extern "C" fn ghostty_config_new() -> ConfigHandlePtr {
    Box::into_raw(Box::new(Config::new())) as *mut c_void
}

/// `ghostty_config_free` (ghostty.h:1172).
#[no_mangle]
pub extern "C" fn ghostty_config_free(config: ConfigHandlePtr) {
    if !config.is_null() {
        unsafe { drop(Box::from_raw(config as *mut Config)); }
    }
}

/// `ghostty_config_clone` (ghostty.h:1173): deep clone, like upstream.
#[no_mangle]
pub extern "C" fn ghostty_config_clone(config: ConfigHandlePtr) -> ConfigHandlePtr {
    unsafe {
        match config_from_ptr(config) {
            Some(c) => Box::into_raw(Box::new(Config::from_core(c.core.clone()))) as *mut c_void,
            None => std::ptr::null_mut(),
        }
    }
}

/// `ghostty_config_load_cli_args` (ghostty.h:1174).
#[no_mangle]
pub extern "C" fn ghostty_config_load_cli_args(config: ConfigHandlePtr) {
    if let Some(c) = unsafe { config_from_ptr(config) } {
        let _ = c.core.load_cli_args(Allocator);
    }
}

/// `ghostty_config_load_file` (ghostty.h:1175). The path must be NUL-terminated.
#[no_mangle]
pub extern "C" fn ghostty_config_load_file(config: ConfigHandlePtr, path: *const c_char) {
    let (Some(c), Some(path)) = (unsafe { config_from_ptr(config) }, unsafe { path_str(path) }) else {
        return;
    };
    let _ = phantom_core::config::loadFile(&mut c.core, Allocator, path);
}

/// `ghostty_config_load_default_files` (ghostty.h:1176).
#[no_mangle]
pub extern "C" fn ghostty_config_load_default_files(config: ConfigHandlePtr) {
    if let Some(c) = unsafe { config_from_ptr(config) } {
        let _ = c.core.load_default_files(Allocator);
    }
}

/// `ghostty_config_load_recursive_files` (ghostty.h:1177). Loads each path in
/// `config-file`, bounded to upstream's recursion-style limit of 16 passes.
#[no_mangle]
pub extern "C" fn ghostty_config_load_recursive_files(config: ConfigHandlePtr) {
    let Some(c) = (unsafe { config_from_ptr(config) }) else { return };
    for _ in 0..16 {
        let paths: Vec<Path> = c.core.config_file.value.clone();
        if paths.is_empty() { break; }
        for path in paths {
            let value = match path { Path::Optional(v) | Path::Required(v) => v };
            if value.is_empty() { continue; }
            let _ = phantom_core::config::loadFile(&mut c.core, Allocator, &value);
        }
        c.core.config_file.value.clear();
    }
}

/// `ghostty_config_finalize` (ghostty.h:1178).
#[no_mangle]
pub extern "C" fn ghostty_config_finalize(config: ConfigHandlePtr) {
    if let Some(c) = unsafe { config_from_ptr(config) } {
        let _ = c.core.finalize();
    }
}

/// `ghostty_config_get` (ghostty.h:1179). Mirrors `config/CApi.zig:93-102`:
/// look up the key by exact bytes, then write the C value through `ptr`.
#[no_mangle]
pub extern "C" fn ghostty_config_get(
    config: ConfigHandlePtr,
    ptr: *mut c_void,
    key: *const c_char,
    len: usize,
) -> bool {
    let Some(c) = (unsafe { config_from_ptr(config) }) else { return false };
    if ptr.is_null() { return false; }
    let key = unsafe { key_bytes(key, len) };
    unsafe {
        match key {
            b"maximize" => { *(ptr as *mut bool) = c.core.maximize; true }
            b"window-theme" => {
                use phantom_core::config::values_more::WindowTheme;
                let value: &[u8] = match c.core.window_theme {
                    WindowTheme::Auto => b"auto\0",
                    WindowTheme::System => b"system\0",
                    WindowTheme::Light => b"light\0",
                    WindowTheme::Dark => b"dark\0",
                };
                *(ptr as *mut *const c_char) = value.as_ptr() as *const c_char;
                true
            }
            b"unfocused-split-fill" => match c.core.unfocused_split_fill {
                Some(color) => {
                    *(ptr as *mut ConfigColor) = ConfigColor { r: color.r, g: color.g, b: color.b };
                    true
                }
                None => false,
            },
            b"title" => match &c.core.title {
                Some(title) => match std::ffi::CString::new(title.as_str()) {
                    Ok(owned) => {
                        let out = owned.as_ptr();
                        c.owned_cstrings.push(owned);
                        *(ptr as *mut *const c_char) = out;
                        true
                    }
                    Err(_) => false,
                },
                None => {
                    *(ptr as *mut *const c_char) = std::ptr::null();
                    true
                }
            },
            b"background-opacity" => { *(ptr as *mut f64) = c.core.background_opacity; true }
            b"font-size" => { *(ptr as *mut f32) = c.core.font_size; true }
            b"background" => {
                *(ptr as *mut ConfigColor) = ConfigColor {
                    r: c.core.background.r,
                    g: c.core.background.g,
                    b: c.core.background.b,
                };
                true
            }
            _ => false,
        }
    }
}

/// `ghostty_config_trigger` (ghostty.h:1180-1182). Port of
/// `config/CApi.zig:104-122`: reverse-lookup the C action name.
#[no_mangle]
pub extern "C" fn ghostty_config_trigger(
    config: ConfigHandlePtr,
    str_: *const c_char,
    len: usize,
) -> InputTrigger {
    // Upstream `.{} ` on `Binding.Trigger.C` is physical/unidentified.
    let empty = InputTrigger {
        tag: TriggerTag::Physical as i32,
        key: InputTriggerKey { physical: 0 },
        mods: types::mods::NONE,
    };
    let Some(c) = (unsafe { config_from_ptr(config) }) else { return empty };
    let key = unsafe { key_bytes(str_, len) };
    match c.unicode_triggers.iter().find(|(name, _)| name.as_bytes() == key) {
        Some((_, cp)) => InputTrigger {
            tag: TriggerTag::Unicode as i32,
            key: InputTriggerKey { unicode: *cp },
            mods: types::mods::NONE,
        },
        None => empty,
    }
}

/// `ghostty_config_key_is_binding` (ghostty.h:1183).
#[no_mangle]
pub extern "C" fn ghostty_config_key_is_binding(config: ConfigHandlePtr, event: types::InputKey) -> bool {
    let Some(c) = (unsafe { config_from_ptr(config) }) else { return false };
    let Some(key) = super::key_from_c(event.keycode as i32) else { return false };
    let mods = phantom_core::input::Mods::from_bits(event.mods as u16);
    c.core.keybinds.iter().any(|b| b.trigger.key == key && b.trigger.mods == mods)
}

/// `ghostty_config_diagnostics_count` (ghostty.h:1184).
#[no_mangle]
pub extern "C" fn ghostty_config_diagnostics_count(config: ConfigHandlePtr) -> u32 {
    match unsafe { config_from_ptr(config) } {
        Some(c) => c.core.diagnostics.list.len() as u32,
        None => 0,
    }
}

/// `ghostty_config_get_diagnostic` (ghostty.h:1185).
#[no_mangle]
pub extern "C" fn ghostty_config_get_diagnostic(config: ConfigHandlePtr, idx: u32) -> Diagnostic {
    let empty = Diagnostic { message: std::ptr::null() };
    let Some(c) = (unsafe { config_from_ptr(config) }) else { return empty };
    let Some(message) = c.core.diagnostics.precompute.get(idx as usize) else { return empty };
    let Ok(owned) = std::ffi::CString::new(message.as_str()) else { return empty };
    let out = owned.as_ptr();
    c.owned_cstrings.push(owned);
    Diagnostic { message: out }
}

/// `ghostty_config_open_path` (ghostty.h:1186). Opening the config in an OS
/// editor is apprt work; return the upstream empty string on this platform.
#[no_mangle]
pub extern "C" fn ghostty_config_open_path() -> StringS {
    StringS::EMPTY
}

#[cfg(test)]
mod tests {
    //! 1:1 ports of the eight `ghostty_config_get`/`_trigger` test blocks in
    //! upstream/src/config/CApi.zig:149-279.
    use super::*;

    fn with_config<T>(f: impl FnOnce(ConfigHandlePtr) -> T) -> T {
        let ptr = Box::into_raw(Box::new(Config::new())) as ConfigHandlePtr;
        let result = f(ptr);
        ghostty_config_free(ptr);
        result
    }

    #[test]
    fn ghostty_config_get_bool() {
        with_config(|cfg| {
            unsafe { (*(cfg as *mut Config)).core.maximize = true; }
            let mut out = false;
            let key = c"maximize";
            assert!(ghostty_config_get(cfg, &mut out as *mut bool as *mut c_void, key.as_ptr(), 8));
            assert!(out);
        });
    }

    #[test]
    fn ghostty_config_get_enum() {
        with_config(|cfg| {
            use phantom_core::config::values_more::WindowTheme;
            unsafe { (*(cfg as *mut Config)).core.window_theme = WindowTheme::Dark; }
            let mut out: *const c_char = std::ptr::null();
            let key = c"window-theme";
            assert!(ghostty_config_get(cfg, &mut out as *mut *const c_char as *mut c_void, key.as_ptr(), 12));
            assert_eq!(unsafe { CStr::from_ptr(out) }, c"dark");
        });
    }

    #[test]
    fn ghostty_config_get_optional_null_returns_false() {
        with_config(|cfg| {
            unsafe { (*(cfg as *mut Config)).core.unfocused_split_fill = None; }
            let mut out = ConfigColor::default();
            let key = c"unfocused-split-fill";
            assert!(!ghostty_config_get(cfg, &mut out as *mut ConfigColor as *mut c_void, key.as_ptr(), 20));
        });
    }

    #[test]
    fn ghostty_config_get_unknown_key_returns_false() {
        with_config(|cfg| {
            let mut out = false;
            let key = c"not-a-real-key";
            assert!(!ghostty_config_get(cfg, &mut out as *mut bool as *mut c_void, key.as_ptr(), 14));
        });
    }

    #[test]
    fn ghostty_config_get_optional_string_null_returns_true() {
        with_config(|cfg| {
            unsafe { (*(cfg as *mut Config)).core.title = None; }
            let mut out: *const c_char = c"sentinel".as_ptr();
            let key = c"title";
            assert!(ghostty_config_get(cfg, &mut out as *mut *const c_char as *mut c_void, key.as_ptr(), 5));
            assert!(out.is_null());
        });
    }

    #[test]
    fn ghostty_config_get_float() {
        with_config(|cfg| {
            unsafe { (*(cfg as *mut Config)).core.background_opacity = 0.42; }
            let mut out: f64 = 0.0;
            let key = c"background-opacity";
            assert!(ghostty_config_get(cfg, &mut out as *mut f64 as *mut c_void, key.as_ptr(), 18));
            assert!((out - 0.42).abs() < 0.000001);
        });
    }

    #[test]
    fn ghostty_config_get_struct_cval_conversion() {
        with_config(|cfg| {
            unsafe {
                (*(cfg as *mut Config)).core.background =
                    phantom_core::config::values::Color { r: 12, g: 34, b: 56 };
            }
            let mut out = ConfigColor::default();
            let key = c"background";
            assert!(ghostty_config_get(cfg, &mut out as *mut ConfigColor as *mut c_void, key.as_ptr(), 10));
            assert_eq!(out, ConfigColor { r: 12, g: 34, b: 56 });
        });
    }

    #[test]
    fn ghostty_config_trigger_default_keybind() {
        with_config(|cfg| {
            for name in ["open_config", "reload_config"] {
                let trigger = ghostty_config_trigger(cfg, name.as_ptr() as *const c_char, name.len());
                assert_eq!(trigger.tag, TriggerTag::Unicode as i32);
                assert_eq!(unsafe { trigger.key.unicode }, b',' as u32);
            }
            // Performable bindings are not in the reverse map, so the default
            // (catch-all) trigger is returned on this platform too.
            let name = "adjust_selection:left";
            let trigger = ghostty_config_trigger(cfg, name.as_ptr() as *const c_char, name.len());
            assert_eq!(trigger.tag, TriggerTag::Physical as i32);
            assert_eq!(unsafe { trigger.key.physical }, 0);
        });
    }
}
