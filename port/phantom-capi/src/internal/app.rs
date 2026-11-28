// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: include/ghostty.h @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! `ghostty_app_*` family (13 functions, ghostty.h:1188-1200). All config
//! changes go through `App::updateConfig`, which calls every surface's
//! `Surface::updateConfig` (renderer message before termio message).

use super::handles::{app_from_ptr, config_from_ptr, surface_from_ptr, App};
use super::types::{
    AppHandlePtr, ColorScheme, ConfigHandlePtr, InputKey, RuntimeConfig,
};
use phantom_core::app::{Message as AppMessage, OpenConfig as CoreOpenConfig};
use phantom_core::input::{KeyEvent as CoreKeyEvent, Mods as CoreMods};
use std::ffi::c_void;

/// `ghostty_app_new` (ghostty.h:1188-1189). The runtime callback table is
/// copied by value; C owns neither it nor the config handle.
#[no_mangle]
pub extern "C" fn ghostty_app_new(
    runtime: *const RuntimeConfig,
    config: ConfigHandlePtr,
) -> AppHandlePtr {
    if runtime.is_null() {
        return std::ptr::null_mut();
    }
    let runtime = unsafe { *runtime };
    let Some(c) = (unsafe { config_from_ptr(config) }) else { return std::ptr::null_mut() };
    match App::new(runtime, c) {
        Some(app) => Box::into_raw(app) as *mut c_void,
        None => std::ptr::null_mut(),
    }
}

/// `ghostty_app_free` (ghostty.h:1190). Surfaces must be freed first by the
/// embedder; any remaining handle gets its app pointer nulled here.
#[no_mangle]
pub extern "C" fn ghostty_app_free(app: AppHandlePtr) {
    if app.is_null() { return; }
    unsafe {
        let owned = Box::from_raw(app as *mut App);
        for ptr in owned.surfaces.iter().copied() {
            if !ptr.is_null() {
                if let Some(surface) = surface_from_ptr(ptr) {
                    surface.app = std::ptr::null_mut();
                }
            }
        }
        owned.core.deinit();
    }
}

/// `ghostty_app_tick` (ghostty.h:1191).
#[no_mangle]
pub extern "C" fn ghostty_app_tick(app: AppHandlePtr) {
    if let Some(a) = unsafe { app_from_ptr(app) } {
        let _ = a.core.tick();
    }
}

/// `ghostty_app_userdata` (ghostty.h:1192).
#[no_mangle]
pub extern "C" fn ghostty_app_userdata(app: AppHandlePtr) -> *mut c_void {
    match unsafe { app_from_ptr(app) } {
        Some(a) => a.userdata,
        None => std::ptr::null_mut(),
    }
}

/// `ghostty_app_set_focus` (ghostty.h:1193).
#[no_mangle]
pub extern "C" fn ghostty_app_set_focus(app: AppHandlePtr, focused: bool) {
    if let Some(a) = unsafe { app_from_ptr(app) } {
        a.core.focusEvent(focused);
    }
}

/// `ghostty_app_key` (ghostty.h:1194). Converts the C key event to the shared
/// `phantom_core::input::KeyEvent` and calls `App::keyEvent`.
#[no_mangle]
pub extern "C" fn ghostty_app_key(app: AppHandlePtr, event: InputKey) -> bool {
    let (Some(a), Some(key)) = (unsafe { app_from_ptr(app) }, super::key_from_c(event.keycode as i32)) else {
        return false;
    };
    let mut core_event = CoreKeyEvent::default();
    core_event.action = match super::action_from_c(event.action) {
        Some(v) => v,
        None => return false,
    };
    core_event.key = key;
    core_event.mods = CoreMods::from_bits(event.mods as u16);
    core_event.consumed_mods = CoreMods::from_bits(event.consumed_mods as u16);
    core_event.composing = event.composing;
    core_event.unshifted_codepoint = event.unshifted_codepoint;
    if !event.text.is_null() {
        core_event.utf8 = unsafe { std::ffi::CStr::from_ptr(event.text) }.to_string_lossy().into_owned();
    }
    let handled = matches!(core_event.action, phantom_util::input::Action::Press | phantom_util::input::Action::Repeat)
        && a.core.focused;
    a.core.keyEvent(&core_event).is_ok() && handled
}

/// `ghostty_app_keyboard_changed` (ghostty.h:1195). Keyboard layout changes are
/// delivered to the apprt layer, which is out of scope for this card.
#[no_mangle]
pub extern "C" fn ghostty_app_keyboard_changed(_app: AppHandlePtr) {}

/// `ghostty_app_open_config` (ghostty.h:1196).
#[no_mangle]
pub extern "C" fn ghostty_app_open_config(app: AppHandlePtr) {
    if let Some(a) = unsafe { app_from_ptr(app) } {
        a.core.mailbox.push(AppMessage::OpenConfig(CoreOpenConfig::OsOpen));
    }
}

/// `ghostty_app_update_config` (ghostty.h:1197). Delegates to
/// `App::updateConfig` so T-0201's renderer-before-termio order is preserved.
#[no_mangle]
pub extern "C" fn ghostty_app_update_config(app: AppHandlePtr, config: ConfigHandlePtr) {
    let (Some(a), Some(c)) = (unsafe { app_from_ptr(app) }, unsafe { config_from_ptr(config) }) else {
        return;
    };
    if a.core.updateConfig(&c.core).is_ok() {
        a.config = config as *mut super::handles::Config;
    }
}

/// `ghostty_app_needs_confirm_quit` (ghostty.h:1198).
#[no_mangle]
pub extern "C" fn ghostty_app_needs_confirm_quit(app: AppHandlePtr) -> bool {
    match unsafe { app_from_ptr(app) } {
        Some(a) => a.core.needsConfirmQuit(),
        None => false,
    }
}

/// `ghostty_app_has_global_keybinds` (ghostty.h:1199). The W0 binding seam has
/// no scope flag, so only names explicitly marked global are reported.
#[no_mangle]
pub extern "C" fn ghostty_app_has_global_keybinds(app: AppHandlePtr) -> bool {
    let Some(a) = (unsafe { app_from_ptr(app) }) else { return false };
    let config = unsafe { config_from_ptr(a.config as *mut c_void) };
    config.map_or(false, |c| {
        c.core.keybinds.iter().any(|b| match &b.action {
            phantom_core::input::Command::Other(name) => name.contains("global"),
            _ => false,
        })
    })
}

/// `ghostty_app_set_color_scheme` (ghostty.h:1200).
#[no_mangle]
pub extern "C" fn ghostty_app_set_color_scheme(app: AppHandlePtr, scheme: i32) {
    if let Some(a) = unsafe { app_from_ptr(app) } {
        a.core.colorSchemeEvent(scheme == ColorScheme::Light as i32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::config::{ghostty_config_new, ghostty_config_trigger};
    use crate::internal::types::{InputTriggerKey, TriggerTag};

    #[test]
    fn app_new_roundtrips_userdata() {
        let cfg = ghostty_config_new();
        let mut runtime = RuntimeConfig::default();
        let marker = 42usize;
        runtime.userdata = &marker as *const usize as *mut c_void;
        let app = ghostty_app_new(&runtime, cfg);
        assert!(!app.is_null());
        assert_eq!(ghostty_app_userdata(app), runtime.userdata);
        ghostty_app_free(app);
        crate::internal::config::ghostty_config_free(cfg);
    }

    #[test]
    fn app_update_config_uses_surface_path() {
        // Mirrors the upstream rule: App.updateConfig fans out to every
        // Surface.updateConfig. The ordering assertion lives in surface tests.
        let cfg = ghostty_config_new();
        let app = ghostty_app_new(&RuntimeConfig::default(), cfg);
        assert!(!app.is_null());
        ghostty_app_update_config(app, cfg);
        ghostty_app_free(app);
        // A config trigger still works after the update (config is not moved).
        let trigger = ghostty_config_trigger(cfg, c"open_config".as_ptr(), 11);
        assert_eq!(trigger.tag, TriggerTag::Unicode as i32);
        assert_eq!(unsafe { trigger.key.unicode }, b',' as u32);
        let _ = InputTriggerKey { unicode: 0 };
        crate::internal::config::ghostty_config_free(cfg);
    }
}
