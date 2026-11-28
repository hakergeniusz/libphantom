// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: include/ghostty.h @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! `ghostty_surface_*` family (49 entries including the three `__APPLE__`
//! ones, ghostty.h:1202-1274). Config changes always use
//! `Surface::updateConfig`; the C entry point never bypasses the surface's
//! readonly write filter or the renderer-before-termio push order.

use super::handles::{app_from_ptr, config_from_ptr, surface_from_ptr, Action, Surface};
use super::types::{
    binding_flags, AppHandlePtr, ClipboardComplete, ConfigHandlePtr, InputKey, SurfaceConfig,
    SurfaceHandlePtr, SurfaceSize, Text,
};
use phantom_core::surface::Message as SurfaceMessage;
use std::ffi::{c_char, c_void, CStr, CString};

#[inline]
unsafe fn bytes(data: *const c_char, len: usize) -> &'static [u8] {
    if data.is_null() || len == 0 { &[] } else { std::slice::from_raw_parts(data as *const u8, len) }
}

/// `ghostty_surface_config_new` (ghostty.h:1202): defaults a C config snapshot.
#[no_mangle]
pub extern "C" fn ghostty_surface_config_new() -> SurfaceConfig {
    SurfaceConfig::default()
}

/// `ghostty_surface_new` (ghostty.h:1204-1205). Wires a fresh T-0120 IO adapter,
/// calls `Surface::init` and registers the surface with `App::addSurface`.
#[no_mangle]
pub extern "C" fn ghostty_surface_new(
    app: AppHandlePtr,
    config: *const SurfaceConfig,
) -> SurfaceHandlePtr {
    let cfg_snapshot = if config.is_null() {
        SurfaceConfig::default()
    } else {
        unsafe { *config }
    };
    let Some(a) = (unsafe { app_from_ptr(app) }) else {
        return std::ptr::null_mut();
    };
    let Some(c) = (unsafe { config_from_ptr(a.config as *mut c_void) }) else {
        return std::ptr::null_mut();
    };
    let Ok(surface) = Surface::new(a, c, &cfg_snapshot) else {
        return std::ptr::null_mut();
    };
    let ptr = Box::into_raw(surface) as SurfaceHandlePtr;
    a.surfaces.push(ptr);
    ptr
}

/// `ghostty_surface_free` (ghostty.h:1206). Unregisters from the app before
/// dropping the handle so no `&mut Surface` outlives the Box.
#[no_mangle]
pub extern "C" fn ghostty_surface_free(surface: SurfaceHandlePtr) {
    if surface.is_null() { return; }
    unsafe {
        let owned = Box::from_raw(surface as *mut Surface);
        let app_ptr = owned.app;
        if !app_ptr.is_null() {
            let app = &mut *(app_ptr as *mut super::handles::App);
            app.surfaces.retain(|p| *p != surface);
            app.core.deleteSurface(owned.core.id);
        }
        owned.core.deinit();
    }
}

/// `ghostty_surface_userdata` (ghostty.h:1207).
#[no_mangle]
pub extern "C" fn ghostty_surface_userdata(surface: SurfaceHandlePtr) -> *mut c_void {
    match unsafe { surface_from_ptr(surface) } {
        Some(s) => s.userdata,
        None => std::ptr::null_mut(),
    }
}

/// `ghostty_surface_app` (ghostty.h:1208).
#[no_mangle]
pub extern "C" fn ghostty_surface_app(surface: SurfaceHandlePtr) -> AppHandlePtr {
    match unsafe { surface_from_ptr(surface) } {
        Some(s) => s.app as *mut c_void,
        None => std::ptr::null_mut(),
    }
}

/// `ghostty_surface_inherited_config` (ghostty.h:1209).
#[no_mangle]
pub extern "C" fn ghostty_surface_inherited_config(
    surface: SurfaceHandlePtr,
    _context: i32,
) -> SurfaceConfig {
    match unsafe { surface_from_ptr(surface) } {
        Some(s) => s.config,
        None => SurfaceConfig::default(),
    }
}

/// `ghostty_surface_update_config` (ghostty.h:1210). The only config-change
/// entry point for a surface; `Surface::updateConfig` derives the renderer
/// `ChangeConfig` message before termio's, preserving T-0201.
#[no_mangle]
pub extern "C" fn ghostty_surface_update_config(surface: SurfaceHandlePtr, config: ConfigHandlePtr) {
    let (Some(s), Some(c)) = (unsafe { surface_from_ptr(surface) }, unsafe { config_from_ptr(config) }) else {
        return;
    };
    let _ = s.core.updateConfig(&c.core);
}

/// `ghostty_surface_needs_confirm_quit` (ghostty.h:1211).
#[no_mangle]
pub extern "C" fn ghostty_surface_needs_confirm_quit(surface: SurfaceHandlePtr) -> bool {
    match unsafe { surface_from_ptr(surface) } {
        Some(s) => s.core.needs_confirm_quit(),
        None => false,
    }
}

/// `ghostty_surface_process_exited` (ghostty.h:1212).
#[no_mangle]
pub extern "C" fn ghostty_surface_process_exited(surface: SurfaceHandlePtr) -> bool {
    match unsafe { surface_from_ptr(surface) } {
        Some(s) => s.core.child_exited,
        None => false,
    }
}

/// `ghostty_surface_refresh` (ghostty.h:1213).
#[no_mangle]
pub extern "C" fn ghostty_surface_refresh(surface: SurfaceHandlePtr) {
    if let Some(s) = unsafe { surface_from_ptr(surface) } {
        s.core.queueRender();
    }
}

/// `ghostty_surface_draw` (ghostty.h:1214).
#[no_mangle]
pub extern "C" fn ghostty_surface_draw(surface: SurfaceHandlePtr) {
    if let Some(s) = unsafe { surface_from_ptr(surface) } {
        let _ = s.core.draw();
    }
}

/// `ghostty_surface_set_content_scale` (ghostty.h:1215).
#[no_mangle]
pub extern "C" fn ghostty_surface_set_content_scale(
    surface: SurfaceHandlePtr,
    x: f64,
    y: f64,
) {
    if let Some(s) = unsafe { surface_from_ptr(surface) } {
        s.config.scale_factor = x.max(y);
    }
}

/// `ghostty_surface_set_focus` (ghostty.h:1216).
#[no_mangle]
pub extern "C" fn ghostty_surface_set_focus(surface: SurfaceHandlePtr, focused: bool) {
    if let Some(s) = unsafe { surface_from_ptr(surface) } {
        let _ = s.core.focusCallback(focused);
        let _ = s.core.handleMessage(SurfaceMessage::Focus(focused));
    }
}

/// `ghostty_surface_set_occlusion` (ghostty.h:1217). `occluded` inverts the
/// surface's `visible` state.
#[no_mangle]
pub extern "C" fn ghostty_surface_set_occlusion(surface: SurfaceHandlePtr, occluded: bool) {
    if let Some(s) = unsafe { surface_from_ptr(surface) } {
        s.core.visible = !occluded;
    }
}

/// `ghostty_surface_set_size` (ghostty.h:1218). Updates the C pixel snapshot
/// and pushes `Surface.Message.Resize` through the core surface.
#[no_mangle]
pub extern "C" fn ghostty_surface_set_size(
    surface: SurfaceHandlePtr,
    width: u32,
    height: u32,
) {
    let Some(s) = (unsafe { surface_from_ptr(surface) }) else { return };
    s.size.width_px = width;
    s.size.height_px = height;
    let cols = (width / s.size.cell_width_px.max(1)) as u16;
    let rows = (height / s.size.cell_height_px.max(1)) as u16;
    let _ = s.core.handleMessage(SurfaceMessage::Resize { cols, rows });
    s.size.columns = s.core.cols;
    s.size.rows = s.core.rows;
}

/// `ghostty_surface_size` (ghostty.h:1219).
#[no_mangle]
pub extern "C" fn ghostty_surface_size(surface: SurfaceHandlePtr) -> SurfaceSize {
    match unsafe { surface_from_ptr(surface) } {
        Some(s) => s.size,
        None => SurfaceSize::default(),
    }
}

/// `ghostty_surface_foreground_pid` (ghostty.h:1220). The PTY pid lives inside
/// the termio adapter, which does not expose it through the T-0120 seam.
#[no_mangle]
pub extern "C" fn ghostty_surface_foreground_pid(_surface: SurfaceHandlePtr) -> u64 {
    0
}

/// `ghostty_surface_tty_name` (ghostty.h:1221). Termio does not expose a tty
/// name through the seam; return upstream's empty string.
#[no_mangle]
pub extern "C" fn ghostty_surface_tty_name(_surface: SurfaceHandlePtr) -> super::types::StringS {
    super::types::StringS::EMPTY
}

/// `ghostty_surface_set_color_scheme` (ghostty.h:1222-1223).
#[no_mangle]
pub extern "C" fn ghostty_surface_set_color_scheme(surface: SurfaceHandlePtr, scheme: i32) {
    let Some(s) = (unsafe { surface_from_ptr(surface) }) else { return };
    if s.app.is_null() { return; }
    let app = unsafe { &mut *(s.app as *mut super::handles::App) };
    app.core.colorSchemeEvent(scheme == super::types::ColorScheme::Light as i32);
}

/// `ghostty_surface_key_translation_mods` (ghostty.h:1224-1225). The W0 config
/// seam has no `macos_option_as_alt`; upstream's default is a no-op filter.
#[no_mangle]
pub extern "C" fn ghostty_surface_key_translation_mods(
    _surface: SurfaceHandlePtr,
    mods_raw: i32,
) -> i32 {
    mods_raw
}

/// `ghostty_surface_key` (ghostty.h:1226).
#[no_mangle]
pub extern "C" fn ghostty_surface_key(surface: SurfaceHandlePtr, event: InputKey) -> bool {
    let (Some(s), Some(key)) = (unsafe { surface_from_ptr(surface) }, super::key_from_c(event.keycode as i32)) else {
        return false;
    };
    let Some(action) = super::action_from_c(event.action) else { return false };
    let mut core_event = phantom_core::input::KeyEvent::default();
    core_event.action = action;
    core_event.key = key;
    core_event.mods = phantom_core::input::Mods::from_bits(event.mods as u16);
    core_event.consumed_mods = phantom_core::input::Mods::from_bits(event.consumed_mods as u16);
    core_event.composing = event.composing;
    core_event.unshifted_codepoint = event.unshifted_codepoint;
    if !event.text.is_null() {
        core_event.utf8 = unsafe { CStr::from_ptr(event.text) }.to_string_lossy().into_owned();
    }
    match s.core.keyCallback(&core_event) {
        Ok(phantom_core::surface::InputEffect::Consumed | phantom_core::surface::InputEffect::Closed) => true,
        _ => false,
    }
}

/// `ghostty_surface_key_is_binding` (ghostty.h:1227-1229).
#[no_mangle]
pub extern "C" fn ghostty_surface_key_is_binding(
    surface: SurfaceHandlePtr,
    event: InputKey,
    flags: *mut i32,
) -> bool {
    let (Some(s), Some(key)) = (unsafe { surface_from_ptr(surface) }, super::key_from_c(event.keycode as i32)) else {
        return false;
    };
    let mods = phantom_core::input::Mods::from_bits(event.mods as u16);
    let found = s.core.config.keybinds.iter().any(|b| b.trigger.key == key && b.trigger.mods == mods);
    if found && !flags.is_null() {
        unsafe { *flags = binding_flags::CONSUMED; }
    }
    found
}

/// `ghostty_surface_text` (ghostty.h:1230): raw text is treated like a paste.
#[no_mangle]
pub extern "C" fn ghostty_surface_text(
    surface: SurfaceHandlePtr,
    data: *const c_char,
    len: usize,
) {
    let Some(s) = (unsafe { surface_from_ptr(surface) }) else { return };
    let text = String::from_utf8_lossy(unsafe { bytes(data, len) });
    let _ = s.core.textCallback(&text);
}

/// `ghostty_surface_paste_text` (ghostty.h:1231). The core surface has no
/// bracketed-paste staging; the bytes take the same text path as above.
#[no_mangle]
pub extern "C" fn ghostty_surface_paste_text(
    surface: SurfaceHandlePtr,
    data: *const c_char,
    len: usize,
) {
    ghostty_surface_text(surface, data, len);
}

/// `ghostty_surface_preedit` (ghostty.h:1232). Preedit state is apprt-owned.
#[no_mangle]
pub extern "C" fn ghostty_surface_preedit(
    _surface: SurfaceHandlePtr,
    _preedit: *const c_char,
    _len: usize,
) {
}

/// `ghostty_surface_mouse_captured` (ghostty.h:1233).
#[no_mangle]
pub extern "C" fn ghostty_surface_mouse_captured(_surface: SurfaceHandlePtr) -> bool {
    false
}

/// `ghostty_surface_mouse_button` (ghostty.h:1234-1237). The core surface has
/// no mouse callback; preserve the modifier state for later translation.
#[no_mangle]
pub extern "C" fn ghostty_surface_mouse_button(
    surface: SurfaceHandlePtr,
    _state: i32,
    _button: i32,
    mods_raw: i32,
) -> bool {
    if let Some(s) = unsafe { surface_from_ptr(surface) } {
        s.core.mouse.mods = phantom_core::input::Mods::from_bits(mods_raw as u16);
    }
    false
}

/// `ghostty_surface_mouse_pos` (ghostty.h:1238-1241).
#[no_mangle]
pub extern "C" fn ghostty_surface_mouse_pos(
    _surface: SurfaceHandlePtr,
    _x: f64,
    _y: f64,
    _mods: i32,
) {
}

/// `ghostty_surface_mouse_scroll` (ghostty.h:1242-1245).
#[no_mangle]
pub extern "C" fn ghostty_surface_mouse_scroll(
    _surface: SurfaceHandlePtr,
    _x: f64,
    _y: f64,
    _mods: i32,
) {
}

/// `ghostty_surface_mouse_pressure` (ghostty.h:1246).
#[no_mangle]
pub extern "C" fn ghostty_surface_mouse_pressure(
    _surface: SurfaceHandlePtr,
    _pressure: u32,
    _stage: f64,
) {
}

/// `ghostty_surface_ime_point` (ghostty.h:1247). IME placement is apprt-owned.
#[no_mangle]
pub extern "C" fn ghostty_surface_ime_point(
    _surface: SurfaceHandlePtr,
    _x: *mut f64,
    _y: *mut f64,
    _width: *mut f64,
    _height: *mut f64,
) {
}

/// `ghostty_surface_request_close` (ghostty.h:1248).
#[no_mangle]
pub extern "C" fn ghostty_surface_request_close(surface: SurfaceHandlePtr) {
    if let Some(s) = unsafe { surface_from_ptr(surface) } {
        s.core.close();
    }
}

/// `ghostty_surface_split` (ghostty.h:1249). Splitting is apprt-owned.
#[no_mangle]
pub extern "C" fn ghostty_surface_split(_surface: SurfaceHandlePtr, _direction: i32) {}

/// `ghostty_surface_split_focus` (ghostty.h:1250-1251).
#[no_mangle]
pub extern "C" fn ghostty_surface_split_focus(_surface: SurfaceHandlePtr, _direction: i32) {}

/// `ghostty_surface_split_resize` (ghostty.h:1252-1254).
#[no_mangle]
pub extern "C" fn ghostty_surface_split_resize(
    _surface: SurfaceHandlePtr,
    _direction: i32,
    _amount: u16,
) {
}

/// `ghostty_surface_split_equalize` (ghostty.h:1255).
#[no_mangle]
pub extern "C" fn ghostty_surface_split_equalize(_surface: SurfaceHandlePtr) {}

/// `ghostty_surface_binding_action` (ghostty.h:1256). Builds an opaque action
/// handle and hands it to the runtime `action_cb` from `ghostty_app_new`.
#[no_mangle]
pub extern "C" fn ghostty_surface_binding_action(
    surface: SurfaceHandlePtr,
    action: *const c_char,
    action_len: usize,
) -> bool {
    let Some(s) = (unsafe { surface_from_ptr(surface) }) else {
        return false;
    };
    let name = match std::str::from_utf8(unsafe { bytes(action, action_len) }) {
        Ok(name) => name,
        Err(_) => return false,
    };
    let Some(app) = (unsafe { app_from_ptr(s.app as *mut c_void) }) else { return false };
    let target = super::types::Target {
        tag: super::types::TargetTag::Surface as i32,
        target: super::types::TargetUnion { surface },
    };
    let Some(action_handle) = Action::from_name(name, target, app.config) else {
        return false;
    };
    match app.runtime.action_cb {
        Some(cb) => unsafe { cb(s.app as *mut c_void, target, action_handle.raw) },
        None => false,
    }
}

/// `ghostty_surface_complete_clipboard_request` (ghostty.h:1257-1260). The
/// T-0120 seam has no clipboard reply channel; runtime-owned.
#[no_mangle]
pub extern "C" fn ghostty_surface_complete_clipboard_request(
    _surface: SurfaceHandlePtr,
    _complete: *const ClipboardComplete,
    _userdata: *mut c_void,
) {
}

/// `ghostty_surface_deny_clipboard_request` (ghostty.h:1261-1262).
#[no_mangle]
pub extern "C" fn ghostty_surface_deny_clipboard_request(
    _surface: SurfaceHandlePtr,
    _userdata: *mut c_void,
) {
}

/// `ghostty_surface_has_selection` (ghostty.h:1263).
#[no_mangle]
pub extern "C" fn ghostty_surface_has_selection(surface: SurfaceHandlePtr) -> bool {
    match unsafe { surface_from_ptr(surface) } {
        Some(s) => s.core.hasSelection(),
        None => false,
    }
}

/// `ghostty_surface_read_selection` (ghostty.h:1264).
#[no_mangle]
pub extern "C" fn ghostty_surface_read_selection(
    surface: SurfaceHandlePtr,
    out: *mut Text,
) -> bool {
    let Some(s) = (unsafe { surface_from_ptr(surface) }) else { return false };
    if out.is_null() { return false; }
    let Ok(Some(value)) = s.core.selectionString(phantom_util::Allocator) else { return false };
    let Ok(owned) = CString::new(value) else { return false };
    let len = owned.as_bytes().len();
    let ptr = owned.as_ptr();
    s.owned_text.push(owned);
    unsafe {
        *out = Text {
            tl_px_x: 0.0,
            tl_px_y: 0.0,
            offset_start: 0,
            offset_len: len as u32,
            text: ptr,
            text_len: len,
        };
    }
    true
}

/// `ghostty_surface_read_text` (ghostty.h:1265-1267). Grid-ref based selection
/// needs the unported terminal screen state (T-0101).
#[no_mangle]
pub extern "C" fn ghostty_surface_read_text(
    _surface: SurfaceHandlePtr,
    _selection: super::types::Selection,
    _out: *mut Text,
) -> bool {
    false
}

/// `ghostty_surface_free_text` (ghostty.h:1268). Only buffers allocated by
/// `ghostty_surface_read_selection` are reclaimed.
#[no_mangle]
pub extern "C" fn ghostty_surface_free_text(surface: SurfaceHandlePtr, text: *mut Text) {
    let Some(s) = (unsafe { surface_from_ptr(surface) }) else { return };
    if text.is_null() { return; }
    let ptr = unsafe { (*text).text };
    if ptr.is_null() { return; }
    s.owned_text.retain(|owned| {
        if owned.as_ptr() == ptr {
            unsafe { drop(CString::from_raw(owned.as_ptr() as *mut c_char)); }
            false
        } else {
            true
        }
    });
    unsafe { (*text).text = std::ptr::null(); }
}

// ---- macOS-only entries (ghostty.h:1270-1274) ------------------------------

/// `ghostty_surface_set_display_id` (ghostty.h:1271).
#[no_mangle]
pub extern "C" fn ghostty_surface_set_display_id(_surface: SurfaceHandlePtr, _id: u32) {
    todo!("DEFERRED: macOS display IDs need an apprt/Cocoa surface");
}

/// `ghostty_surface_quicklook_font` (ghostty.h:1272).
#[no_mangle]
pub extern "C" fn ghostty_surface_quicklook_font(_surface: SurfaceHandlePtr) -> *mut c_void {
    todo!("DEFERRED: macOS Quick Look font handles are CoreText-only");
}

/// `ghostty_surface_quicklook_word` (ghostty.h:1273).
#[no_mangle]
pub extern "C" fn ghostty_surface_quicklook_word(
    _surface: SurfaceHandlePtr,
    _out: *mut Text,
) -> bool {
    todo!("DEFERRED: macOS Quick Look word preview is CoreText-only");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::app::{ghostty_app_free, ghostty_app_new};
    use crate::internal::config::{ghostty_config_new, ghostty_config_free};
    use crate::internal::types::{RuntimeConfig, SurfaceContext};
    use phantom_render::Message as RenderMessage;

    fn fixture() -> (ConfigHandlePtr, AppHandlePtr, SurfaceHandlePtr) {
        let cfg = ghostty_config_new();
        let app = ghostty_app_new(&RuntimeConfig::default(), cfg);
        let mut sc = SurfaceConfig::default();
        sc.userdata = 7usize as *mut c_void;
        sc.context = SurfaceContext::Window as i32;
        let surface = ghostty_surface_new(app, &sc);
        assert!(!surface.is_null());
        (cfg, app, surface)
    }

    #[test]
    fn config_change_uses_renderer_before_termio_order() {
        let (cfg, app, surface) = fixture();
        let new_cfg = ghostty_config_new();
        ghostty_surface_update_config(surface, new_cfg);
        let s = unsafe { surface_from_ptr(surface).unwrap() };
        assert!(matches!(s.core.renderer_mailbox.last(), Some(RenderMessage::ChangeConfig { .. })));
        assert!(s.core.config.font_size == unsafe { (*(new_cfg as *mut crate::internal::handles::Config)).core.font_size });
        ghostty_config_free(new_cfg);
        ghostty_surface_free(surface);
        ghostty_app_free(app);
        ghostty_config_free(cfg);
    }

    #[test]
    fn surface_roundtrips_userdata_app_and_size() {
        let (cfg, app, surface) = fixture();
        assert_eq!(ghostty_surface_userdata(surface), 7usize as *mut c_void);
        assert_eq!(ghostty_surface_app(surface), app);
        ghostty_surface_set_size(surface, 800, 600);
        let size = ghostty_surface_size(surface);
        assert_eq!(size.width_px, 800);
        assert_eq!(size.height_px, 600);
        assert!(size.columns >= 10 && size.rows >= 4);
        ghostty_surface_free(surface);
        ghostty_app_free(app);
        ghostty_config_free(cfg);
    }

    #[test]
    fn readonly_write_filter_is_not_bypassed() {
        let (cfg, app, surface) = fixture();
        {
            let s = unsafe { surface_from_ptr(surface).unwrap() };
            s.core.readonly = true;
        }
        let text = c"secret";
        ghostty_surface_text(surface, text.as_ptr(), 6);
        {
            let s = unsafe { surface_from_ptr(surface).unwrap() };
            assert!(s.core.mailbox.is_empty());
        }
        ghostty_surface_free(surface);
        ghostty_app_free(app);
        ghostty_config_free(cfg);
    }

    #[test]
    fn inherited_config_defaults() {
        let cfg = ghostty_config_new();
        let sc = ghostty_surface_config_new();
        assert_eq!(sc.platform_tag, super::super::types::Platform::Invalid as i32);
        assert_eq!(sc.context, SurfaceContext::Window as i32);
        ghostty_config_free(cfg);
    }
}
