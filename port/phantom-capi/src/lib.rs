// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/c/main.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/lib_vt.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/c/abi/symbols.txt @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: include/ghostty/vt.h @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
#![allow(non_snake_case, unused_variables, clippy::not_unsafe_ptr_arg_deref)]
//! libghostty-vt C ABI (T-0202). Symbol inventory: the 209 entries of upstream
//! `src/terminal/c/abi/symbols.txt`, cross-checked against the force exports in
//! `src/lib_vt.zig:195-236` and the declarations in `include/ghostty/vt*.h`.
//! All `#[repr(C)]` layouts are verbatim translations of those headers; opaque
//! handles are `*mut c_void` because C only ever sees an opaque pointer.

use std::ffi::{c_char, c_int, c_void};
use std::ptr;

// T-0203: internal embedder C ABI (include/ghostty.h, 92 declarations), kept
// in its own module family so the T-0202 vt exports stay untouched.
pub mod internal;

pub use phantom_util::input;

/// `GhosttyResult` mirrors the upstream C enum (`GHOSTTY_ENUM_TYPED`: c_int).
pub mod result {
    use std::ffi::c_int;
    pub const SUCCESS: c_int = 0;
    pub const OUT_OF_MEMORY: c_int = -1;
    pub const INVALID_VALUE: c_int = -2;
    pub const OUT_OF_SPACE: c_int = -3;
    pub const NO_VALUE: c_int = -4;
    pub const IO_ERROR: c_int = -5;
    pub const LIMIT_EXCEEDED: c_int = -6;
    pub const REJECTED: c_int = -7;
    pub const UNSUPPORTED: c_int = -8;
}

// ---------------------------------------------------------------------------
// Verbatim `#[repr(C)]` value types from include/ghostty/vt/*.h
// ---------------------------------------------------------------------------

/// `GhosttyAllocatorVtable` (allocator.h): 4 fn pointers + 4 reserved slots.
#[repr(C)]
pub struct GhosttyAllocatorVtable {
    pub alloc: Option<unsafe extern "C" fn(*mut c_void, usize, u8, usize) -> *mut c_void>,
    pub resize: Option<unsafe extern "C" fn(*mut c_void, *mut c_void, usize, u8, usize, usize) -> bool>,
    pub remap: Option<unsafe extern "C" fn(*mut c_void, *mut c_void, usize, u8, usize, usize) -> *mut c_void>,
    pub free: Option<unsafe extern "C" fn(*mut c_void, *mut c_void, usize, u8, usize)>,
    pub reserved: [*mut c_void; 4],
}

/// `GhosttyAllocator` (allocator.h): ctx + vtable pointer.
#[repr(C)]
pub struct GhosttyAllocator {
    pub ctx: *mut c_void,
    pub vtable: *const GhosttyAllocatorVtable,
}

/// `GhosttyReader` / `GhosttyWriter` / `GhosttyMimeReader` (io.h).
#[repr(C)]
pub struct GhosttyReader {
    pub read: unsafe extern "C" fn(*mut c_void, *mut u8, usize, *mut usize) -> bool,
    pub userdata: *mut c_void,
}
#[repr(C)]
pub struct GhosttyWriter {
    pub write: unsafe extern "C" fn(*mut c_void, *const u8, usize) -> bool,
    pub userdata: *mut c_void,
}
#[repr(C)]
pub struct GhosttyMimeReader {
    pub read: unsafe extern "C" fn(*mut c_void, GhosttyString, GhosttyWriter) -> bool,
    pub userdata: *mut c_void,
}

/// `GhosttyString` (types.h): borrowed pointer + length.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct GhosttyString {
    pub ptr: *const u8,
    pub len: usize,
}

/// `GhosttyBuffer` (types.h).
#[repr(C)]
pub struct GhosttyBuffer {
    pub ptr: *mut u8,
    pub cap: usize,
    pub len: usize,
}

/// `GhosttyCodepoints` (types.h).
#[repr(C)]
pub struct GhosttyCodepoints {
    pub ptr: *const u32,
    pub len: usize,
}

/// `GhosttySurfacePosition` (types.h).
#[repr(C)]
pub struct GhosttySurfacePosition {
    pub x: f64,
    pub y: f64,
}

/// Opaque-by-pointer types from the pinned headers. Their C definitions are
/// never dereferenced by the C API, so no Rust layout is invented for them.
#[repr(C)] pub struct GhosttyGridRef { _private: [u8; 0] }
#[repr(C)] pub struct GhosttyStyle { _private: [u8; 0] }
#[repr(C)] pub struct GhosttySelection { _private: [u8; 0] }
#[repr(C)] pub struct GhosttySgrAttribute { _private: [u8; 0] }
#[repr(C)] pub struct GhosttySgrUnknown { _private: [u8; 0] }
#[repr(C)] pub struct GhosttyTerminalWriteStop { _private: [u8; 0] }
#[repr(C)] pub struct GhosttyTerminalCompressionResult { _private: [u8; 0] }
/// `GhosttyKittyGraphicsImage` is a typedef for a const opaque pointer.
pub type GhosttyKittyGraphicsImage = *const c_void;

/// `GhosttyColorRgb`, palette mask and X11 name entry (color.h).
#[derive(Clone, Copy, Default)]
#[repr(C)]
pub struct GhosttyColorRgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}
#[repr(C)]
pub struct GhosttyColorPaletteMask {
    pub bits: [u64; 4],
}
#[repr(C)]
pub struct GhosttyColorX11Entry {
    pub name: *const c_char,
    pub color: GhosttyColorRgb,
}

/// `GhosttySizeReportSize` (size_report.h): 2 x u16 + 2 x u32.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct GhosttySizeReportSize {
    pub rows: u16,
    pub columns: u16,
    pub cell_width: u32,
    pub cell_height: u32,
}

/// `GhosttyMousePosition` (mouse/event.h): x/y in surface pixels.
#[derive(Clone, Copy, Default)]
#[repr(C)]
pub struct GhosttyMousePosition {
    pub x: f32,
    pub y: f32,
}

/// `GhosttyPointCoordinate`, `GhosttyPointValue` and `GhosttyPoint` (point.h).
#[derive(Clone, Copy)]
#[repr(C)]
pub struct GhosttyPointCoordinate {
    pub x: u16,
    pub y: u32,
}
#[derive(Clone, Copy)]
#[repr(C)]
pub union GhosttyPointValue {
    pub coordinate: GhosttyPointCoordinate,
    pub _padding: [u64; 2],
}
#[derive(Clone, Copy)]
#[repr(C)]
pub struct GhosttyPoint {
    pub tag: c_int,
    pub value: GhosttyPointValue,
}

/// `GhosttyPaste` (paste.h): sized struct; the first field must be `size`.
#[repr(C)]
pub struct GhosttyPaste {
    pub size: usize,
    pub location: c_int,
    pub source: c_int,
    pub mimes: *const GhosttyString,
    pub mimes_len: usize,
    pub reader: GhosttyMimeReader,
    pub allow_unsafe: bool,
}

// ---------------------------------------------------------------------------
// C ABI value-type assertions (byte-for-byte parity with the pinned headers)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod layout_tests {
    use super::*;
    #[test]
    fn value_types_match_upstream_headers() {
        assert_eq!(3, std::mem::size_of::<GhosttyColorRgb>());
        assert_eq!(16, std::mem::size_of::<GhosttyString>());
        assert_eq!(24, std::mem::size_of::<GhosttyBuffer>());
        assert_eq!(32, std::mem::size_of::<GhosttyColorPaletteMask>());
        assert_eq!(16, std::mem::size_of::<GhosttyColorX11Entry>());
        assert_eq!(12, std::mem::size_of::<GhosttySizeReportSize>());
        assert_eq!(8, std::mem::size_of::<GhosttyMousePosition>());
        assert_eq!(8, std::mem::size_of::<GhosttyPointCoordinate>());
        assert_eq!(16, std::mem::size_of::<GhosttyPointValue>());
        assert_eq!(24, std::mem::size_of::<GhosttyPoint>());
        assert_eq!(8, std::mem::size_of::<GhosttyPointCoordinate>());
        assert_eq!(64, std::mem::size_of::<GhosttyAllocatorVtable>());
    }
}

// ---------------------------------------------------------------------------
// Helpers shared by the implemented exports
// ---------------------------------------------------------------------------

/// Write `bytes` through the (buf, buf_len, out_written) triple used by every
/// upstream encode API: report the required size and return OUT_OF_SPACE when
/// the caller's buffer is too small. Mirrors `terminal/c/result.zig` + `io.zig`.
unsafe fn write_fixed(bytes: &[u8], buf: *mut u8, buf_len: usize, out_written: *mut usize) -> c_int {
    if out_written.is_null() {
        return result::INVALID_VALUE;
    }
    *out_written = bytes.len();
    if buf.is_null() || buf_len < bytes.len() {
        if !buf.is_null() && buf_len > 0 && !bytes.is_empty() {
            ptr::copy_nonoverlapping(bytes.as_ptr(), buf, buf_len.min(bytes.len()));
        }
        return result::OUT_OF_SPACE;
    }
    ptr::copy_nonoverlapping(bytes.as_ptr(), buf, bytes.len());
    result::SUCCESS
}

unsafe fn slice_from_raw<'a>(ptr: *const u8, len: usize) -> &'a [u8] {
    if ptr.is_null() || len == 0 { &[] } else { std::slice::from_raw_parts(ptr, len) }
}

unsafe fn slice_from_raw_mut<'a>(ptr: *mut u8, len: usize) -> &'a mut [u8] {
    if ptr.is_null() || len == 0 { &mut [] } else { std::slice::from_raw_parts_mut(ptr, len) }
}

/// Allocate through the supplied vtable, or via Rust's system allocator when
/// `allocator` is NULL (upstream `lib.alloc.default` -> `c_allocator`).
unsafe fn capi_alloc(allocator: *const GhosttyAllocator, len: usize) -> *mut u8 {
    if len == 0 { return ptr::null_mut(); }
    if !allocator.is_null() && !(*allocator).vtable.is_null() {
        let vt = &*(*allocator).vtable;
        if let Some(alloc) = vt.alloc {
            return alloc((*allocator).ctx, len, 0, 0) as *mut u8;
        }
    }
    let layout = std::alloc::Layout::from_size_align(len, 1).unwrap();
    std::alloc::alloc(layout)
}

/// Allocation with the caller's alignment exponent. Upstream's
/// `lib.alloc.default(...).create(T)` passes `alignOf(T)` to the vtable; the
/// `capi_alloc` helper above is the byte-buffer path (alignment exponent 0).
unsafe fn capi_alloc_layout(allocator: *const GhosttyAllocator, len: usize, align_exp: u8) -> *mut u8 {
    if len == 0 { return ptr::null_mut(); }
    if !allocator.is_null() && !(*allocator).vtable.is_null() {
        let vt = &*(*allocator).vtable;
        if let Some(alloc) = vt.alloc {
            return alloc((*allocator).ctx, len, align_exp, 0) as *mut u8;
        }
    }
    let layout = std::alloc::Layout::from_size_align(len, 1usize << align_exp).unwrap();
    std::alloc::alloc(layout)
}

/// Free a block allocated by `capi_alloc_layout`. Uses the matching alignment
/// exponent so custom C allocators see the same values on alloc and free.
unsafe fn capi_free_layout(allocator: *const GhosttyAllocator, ptr_: *mut u8, len: usize, align_exp: u8) {
    if ptr_.is_null() { return; }
    if !allocator.is_null() && !(*allocator).vtable.is_null() {
        let vt = &*(*allocator).vtable;
        if let Some(free) = vt.free {
            free((*allocator).ctx, ptr_ as *mut c_void, len, align_exp, 0);
            return;
        }
    }
    if len == 0 { return; }
    std::alloc::dealloc(ptr_, std::alloc::Layout::from_size_align(len, 1usize << align_exp).unwrap());
}

/// T-0177: the parser bytes carried across `ghostty_terminal_vt_write` calls.
/// Upstream keeps one `TerminalWrapper.stream`, so a CSI (or a UTF-8 scalar)
/// split across two C writes resumes instead of being parsed twice from a
/// fresh ground state. The Rust `TerminalHandler` borrows the terminal, so the
/// stream cannot be stored directly; only its owned parser state lives here
/// behind `RefCell` interior mutability. `Stream::init` uses the same defaults
/// (`Parser::init`, `UTF8Decoder::default`, no continuation tracker).
pub struct VtParserState {
    pub parser: phantom_vt::stream::Parser,
    pub utf8decoder: phantom_vt::stream::utf8_decoder::UTF8Decoder,
    pub continuation: Option<phantom_vt::stream::Tracker>,
}

impl Default for VtParserState {
    fn default() -> Self {
        VtParserState {
            parser: phantom_vt::stream::Parser::init(),
            utf8decoder: phantom_vt::stream::utf8_decoder::UTF8Decoder::default(),
            continuation: None,
        }
    }
}

/// Opaque `GhosttyTerminal` (include/ghostty/vt/terminal.h): a live Rust
/// `Terminal` plus the allocation metadata needed to free it through the
/// embedder's allocator. C only ever sees the pointer (D11/D2).
#[repr(C)]
pub struct GhosttyTerminalImpl {
    pub terminal: phantom_vt::terminal::Terminal,
    /// T-0177: persistent VT parser state, borrowed mutably for one write at
    /// a time. Never held across the handler's borrow of `terminal`.
    pub vt_parser: std::cell::RefCell<VtParserState>,
    pub allocator: *const GhosttyAllocator,
    pub alloc_len: usize,
    pub align_exp: u8,
}

/// Opaque `GhosttyFormatter` (include/ghostty/vt/formatter.h): a view over a
/// live terminal handle plus the allocation metadata needed to free it through
/// the embedder allocator. T-0178: plain-text formatting delegates to the
/// already-ported `Terminal::plainString` (upstream's default emit mode).
#[repr(C)]
pub struct GhosttyFormatterImpl {
    pub terminal: *mut GhosttyTerminalImpl,
    pub allocator: *const GhosttyAllocator,
    pub alloc_len: usize,
    pub align_exp: u8,
    // formatter.h defaults: emit=PLAIN(0), unwrap=false, trim=true.
    pub emit: c_int,
    pub unwrap: bool,
    pub trim: bool,
}

/// Render a formatter's plain-text view. Upstream's default formatter emits
/// plain text; VT/HTML option state has no C seam yet and is a documented
/// deferral (notes/abi/vt-symbols.md).
unsafe fn formatter_plain_text(a0: *mut std::ffi::c_void) -> Result<String, c_int> {
    if a0.is_null() { return Err(result::INVALID_VALUE); }
    let formatter = &*(a0 as *const GhosttyFormatterImpl);
    if formatter.terminal.is_null() { return Err(result::INVALID_VALUE); }
    if formatter.unwrap {
        (*formatter.terminal).terminal.plainStringUnwrapped().map_err(|_| result::IO_ERROR)
    } else {
        (*formatter.terminal).terminal.plainString().map_err(|_| result::IO_ERROR)
    }
}

/// Free memory allocated by `capi_alloc`. Upstream always frees `alloc(u8)`
/// blocks with alignment exponent 0.
unsafe fn capi_free(allocator: *const GhosttyAllocator, ptr_: *mut u8, len: usize) {
    if ptr_.is_null() { return; }
    if !allocator.is_null() && !(*allocator).vtable.is_null() {
        let vt = &*(*allocator).vtable;
        if let Some(free) = vt.free {
            free((*allocator).ctx, ptr_ as *mut c_void, len, 0, 0);
            return;
        }
    }
    if len == 0 { return; }
    std::alloc::dealloc(ptr_, std::alloc::Layout::from_size_align(len, 1).unwrap());
}

fn vt_color(c: &GhosttyColorRgb) -> phantom_vt::screen::color::Rgb {
    phantom_vt::screen::color::Rgb { r: c.r, g: c.g, b: c.b }
}

/// Opaque key event state. C only sees the pointer, so this layout is private.
#[repr(C)]
pub struct GhosttyKeyEventImpl {
    pub event: input::key::KeyEvent,
    pub allocator: *const GhosttyAllocator,
}
/// Opaque mouse event state.
#[repr(C)]
pub struct GhosttyMouseEventImpl {
    pub action: input::mouse::Action,
    pub button: Option<input::mouse::Button>,
    pub mods: u16,
    pub position: GhosttyMousePosition,
    pub allocator: *const GhosttyAllocator,
}
/// Opaque key/mouse encoder state.
#[repr(C)]
pub struct GhosttyKeyEncoderImpl {
    pub options: input::key_encode::Options,
    pub allocator: *const GhosttyAllocator,
}
#[repr(C)]
pub struct GhosttyMouseEncoderImpl {
    pub event: input::mouse_encode::MouseEvent,
    pub format: input::mouse_encode::MouseFormat,
    pub size: input::mouse_encode::Size,
    pub any_button_pressed: bool,
    pub last_cell: Option<input::mouse_encode::Cell>,
    pub allocator: *const GhosttyAllocator,
}

/// `GhosttyMouseEncoderSize` (mouse/encoder.h): sized struct, all u32 after size.
#[repr(C)]
pub struct GhosttyMouseEncoderSize {
    pub size: usize,
    pub screen_width: u32,
    pub screen_height: u32,
    pub cell_width: u32,
    pub cell_height: u32,
    pub padding_top: u32,
    pub padding_bottom: u32,
    pub padding_right: u32,
    pub padding_left: u32,
}

fn key_from_c(value: c_int) -> Option<input::key::Key> {
    if value < 0 || value > input::key::Key::paste as c_int { return None; }
    // The Rust enum is #[repr(i32)] with the same discriminants as the header.
    Some(unsafe { std::mem::transmute::<c_int, input::key::Key>(value) })
}
fn mouse_button_from_c(value: c_int) -> Option<input::mouse::Button> {
    if value < 0 || value > input::mouse::Button::MAX { return None; }
    Some(unsafe { std::mem::transmute::<c_int, input::mouse::Button>(value) })
}
fn mouse_action_from_c(value: c_int) -> Option<input::mouse::Action> {
    match value { 0 => Some(input::mouse::Action::Press), 1 => Some(input::mouse::Action::Release), 2 => Some(input::mouse::Action::Motion), _ => None }
}

// ---------------------------------------------------------------------------
// Exported C symbols (inventory order). Implemented bodies delegate to backing
// Rust code in phantom-util / phantom-vt; deferred bodies carry a reason.
// ---------------------------------------------------------------------------
// upstream/include/ghostty/vt/allocator.h :: GHOSTTY_API uint8_t* ghostty_alloc(const GhosttyAllocator* allocator, size_t len);
#[no_mangle]
pub extern "C" fn ghostty_alloc(a0: *const GhosttyAllocator, a1: usize) -> *mut u8 {
    unsafe {
        capi_alloc(a0, a1)
    }
}

// upstream/include/ghostty/vt/build_info.h :: GHOSTTY_API GhosttyResult ghostty_build_info(GhosttyBuildInfo data, void *out);
#[no_mangle]
pub extern "C" fn ghostty_build_info(a0: std::ffi::c_int, a1: *mut std::ffi::c_void) -> std::ffi::c_int {
    unsafe {
        use phantom_vt::c::build_info::{self, BuildInfo};
        let out = a1 as *mut std::ffi::c_void;
        if out.is_null() || a0 < 0 || a0 > BuildInfo::FeatureGlyphProtocol as c_int {
            return result::INVALID_VALUE;
        }
        let key: BuildInfo = std::mem::transmute(a0);
        match key {
            BuildInfo::Invalid => result::INVALID_VALUE,
            BuildInfo::Simd | BuildInfo::KittyGraphics | BuildInfo::TmuxControlMode |
            BuildInfo::FeatureSnapshot | BuildInfo::FeatureFormatter | BuildInfo::FeatureSelection |
            BuildInfo::FeatureSearch | BuildInfo::FeatureRenderState | BuildInfo::FeatureInputEncode |
            BuildInfo::FeatureColor | BuildInfo::FeatureGridIntrospection | BuildInfo::FeatureGlyphProtocol => {
                let mut value = false;
                let r = build_info::get(key, &mut value) as c_int;
                *(out as *mut bool) = value;
                r
            }
            BuildInfo::Optimize => {
                let mut value = build_info::OptimizeMode::Debug;
                let r = build_info::get(key, &mut value) as c_int;
                *(out as *mut c_int) = value as c_int;
                r
            }
            BuildInfo::VersionMajor | BuildInfo::VersionMinor | BuildInfo::VersionPatch => {
                let mut value: usize = 0;
                let r = build_info::get(key, &mut value) as c_int;
                *(out as *mut usize) = value;
                r
            }
            BuildInfo::VersionString | BuildInfo::VersionPre | BuildInfo::VersionBuild => {
                let mut value = build_info::String::from("");
                let r = build_info::get(key, &mut value) as c_int;
                *(out as *mut GhosttyString) = GhosttyString { ptr: value.ptr, len: value.len };
                r
            }
        }
    }
}

// upstream/include/ghostty/vt/screen.h :: GHOSTTY_API GhosttyResult ghostty_cell_get(GhosttyCell cell, GhosttyCellData data, void *out);
#[no_mangle]
pub extern "C" fn ghostty_cell_get(a0: u64, a1: std::ffi::c_int, a2: *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/screen.h :: GHOSTTY_API GhosttyResult ghostty_cell_get_multi(GhosttyCell cell, size_t count, const GhosttyCellData* keys, void** values, size_t* out_written);
#[no_mangle]
pub extern "C" fn ghostty_cell_get_multi(a0: u64, a1: usize, a2: *const std::ffi::c_int, a3: *mut *mut std::ffi::c_void, a4: *mut usize) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/color.h :: GHOSTTY_API double ghostty_color_contrast(const GhosttyColorRgb* a, const GhosttyColorRgb* b);
#[no_mangle]
pub extern "C" fn ghostty_color_contrast(a0: *const GhosttyColorRgb, a1: *const GhosttyColorRgb) -> f64 {
    unsafe {
        if a0.is_null() || a1.is_null() { return 0.0; }
        vt_color(&*a0).contrast(vt_color(&*a1))
    }
}

// upstream/include/ghostty/vt/color.h :: GHOSTTY_API double ghostty_color_luminance(const GhosttyColorRgb* color);
#[no_mangle]
pub extern "C" fn ghostty_color_luminance(a0: *const GhosttyColorRgb) -> f64 {
    unsafe {
        if a0.is_null() { return 0.0; }
        vt_color(&*a0).luminance()
    }
}

// upstream/include/ghostty/vt/color.h :: GHOSTTY_API void ghostty_color_palette_default(GhosttyColorRgb* out);
#[no_mangle]
pub extern "C" fn ghostty_color_palette_default(a0: *mut GhosttyColorRgb) -> () {
    unsafe {
        if a0.is_null() { return; }
        let c = phantom_vt::screen::color::palette_cval(&phantom_vt::screen::color::DEFAULT);
        ptr::copy_nonoverlapping(c.as_ptr() as *const GhosttyColorRgb, a0, 256);
    }
}

// upstream/include/ghostty/vt/color.h :: GHOSTTY_API void ghostty_color_palette_generate( const GhosttyColorRgb* base, const GhosttyColorPaletteMask* skip, const GhosttyColorRgb* bg, const GhosttyColorRgb* fg, bool harmonious, GhosttyColorRgb* out);
#[no_mangle]
pub extern "C" fn ghostty_color_palette_generate(a0: *const GhosttyColorRgb, a1: *const GhosttyColorPaletteMask, a2: *const GhosttyColorRgb, a3: *const GhosttyColorRgb, a4: bool, a5: *mut GhosttyColorRgb) -> () {
    unsafe {
        if a0.is_null() || a1.is_null() || a2.is_null() || a3.is_null() || a5.is_null() { return; }
        let base = {
            let mut p = phantom_vt::screen::color::DEFAULT;
            for i in 0..256 { p[i] = vt_color(&*a0.add(i)); }
            p
        };
        let mut skip = phantom_vt::screen::color::PaletteMask::empty();
        for i in 0..256 { if (*a1).bits[i >> 6] & (1u64 << (i & 63)) != 0 { skip.set(i); } }
        let palette = phantom_vt::screen::color::generate_256_color(
            base, skip, vt_color(&*a2), vt_color(&*a3), a4,
        );
        let c = phantom_vt::screen::color::palette_cval(&palette);
        ptr::copy_nonoverlapping(c.as_ptr() as *const GhosttyColorRgb, a5, 256);
    }
}

// upstream/include/ghostty/vt/color.h :: GHOSTTY_API GhosttyResult ghostty_color_parse( const char* value, size_t len, GhosttyColorRgb* out);
#[no_mangle]
pub extern "C" fn ghostty_color_parse(a0: *const std::os::raw::c_char, a1: usize, a2: *mut GhosttyColorRgb) -> std::ffi::c_int {
    unsafe {
        if a0.is_null() || a2.is_null() { return result::INVALID_VALUE; }
        let text = match std::str::from_utf8(slice_from_raw(a0 as *const u8, a1)) {
            Ok(v) => v,
            Err(_) => return result::INVALID_VALUE,
        };
        match phantom_vt::screen::color::Rgb::parse(text) {
            Ok(rgb) => { *a2 = GhosttyColorRgb { r: rgb.r, g: rgb.g, b: rgb.b }; result::SUCCESS }
            Err(_) => result::INVALID_VALUE,
        }
    }
}

// upstream/include/ghostty/vt/color.h :: GHOSTTY_API GhosttyResult ghostty_color_parse_palette_entry( const char* value, size_t len, uint8_t* out_index, GhosttyColorRgb* out_rgb);
#[no_mangle]
pub extern "C" fn ghostty_color_parse_palette_entry(a0: *const std::os::raw::c_char, a1: usize, a2: *mut u8, a3: *mut GhosttyColorRgb) -> std::ffi::c_int {
    unsafe {
        if a0.is_null() || a2.is_null() || a3.is_null() { return result::INVALID_VALUE; }
        let text = match std::str::from_utf8(slice_from_raw(a0 as *const u8, a1)) {
            Ok(v) => v,
            Err(_) => return result::INVALID_VALUE,
        };
        match phantom_vt::screen::color::parse_palette_entry(text) {
            Ok(entry) => {
                *a2 = entry.index;
                *a3 = GhosttyColorRgb { r: entry.color.r, g: entry.color.g, b: entry.color.b };
                result::SUCCESS
            }
            Err(_) => result::INVALID_VALUE,
        }
    }
}

// upstream/include/ghostty/vt/color.h :: GHOSTTY_API GhosttyResult ghostty_color_parse_x11( const char* name, size_t len, GhosttyColorRgb* out);
#[no_mangle]
pub extern "C" fn ghostty_color_parse_x11(a0: *const std::os::raw::c_char, a1: usize, a2: *mut GhosttyColorRgb) -> std::ffi::c_int {
    unsafe {
        if a0.is_null() || a2.is_null() { return result::INVALID_VALUE; }
        let name = match std::str::from_utf8(slice_from_raw(a0 as *const u8, a1)) {
            Ok(v) => v,
            Err(_) => return result::INVALID_VALUE,
        };
        match phantom_vt::screen::x11_color::get(name) {
            Some(rgb) => { *a2 = GhosttyColorRgb { r: rgb.r, g: rgb.g, b: rgb.b }; result::SUCCESS }
            None => result::INVALID_VALUE,
        }
    }
}

// upstream/include/ghostty/vt/color.h :: GHOSTTY_API double ghostty_color_perceived_luminance(const GhosttyColorRgb* color);
#[no_mangle]
pub extern "C" fn ghostty_color_perceived_luminance(a0: *const GhosttyColorRgb) -> f64 {
    unsafe {
        if a0.is_null() { return 0.0; }
        vt_color(&*a0).perceived_luminance()
    }
}

// upstream/include/ghostty/vt/color.h :: ~GHOSTTY_COLOR_PALETTE_MASK_BIT(index)) (((mask)->bits[GHOSTTY_COLOR_PALETTE_MASK_WORD(index)] & GHOSTTY_COLOR_PALETTE_MASK_BIT(index)) != 0) GHOSTTY_API void ghostty_color_rgb_get(const GhosttyColorRgb* color, uint8_t* r, uint8_t* g, uint8_t* b);
#[no_mangle]
pub extern "C" fn ghostty_color_rgb_get(a0: *const GhosttyColorRgb, a1: *mut u8, a2: *mut u8, a3: *mut u8) -> () {
    unsafe {
        if a0.is_null() { return; }
        if !a1.is_null() { *a1 = (*a0).r; }
        if !a2.is_null() { *a2 = (*a0).g; }
        if !a3.is_null() { *a3 = (*a0).b; }
    }
}

// upstream/include/ghostty/vt/color_scheme.h :: extern "C" { GHOSTTY_API GhosttyResult ghostty_color_scheme_report_encode( GhosttyColorScheme scheme, uint8_t* buf, size_t buf_len, size_t* out_written);
#[no_mangle]
pub extern "C" fn ghostty_color_scheme_report_encode(a0: std::ffi::c_int, a1: *mut u8, a2: usize, a3: *mut usize) -> std::ffi::c_int {
    unsafe {
        let buf = if a1.is_null() { None } else { Some(slice_from_raw_mut(a1, a2)) };
        let written = if a3.is_null() { None } else { Some(&mut *a3) };
        phantom_vt::c::color_scheme::report_encode(a0 as i64, buf, written) as c_int
    }
}

// upstream/include/ghostty/vt/color.h :: GHOSTTY_API size_t ghostty_color_x11_name_count(void);
#[no_mangle]
pub extern "C" fn ghostty_color_x11_name_count() -> usize {
    phantom_vt::screen::x11_color::entries().len()
}

// upstream/include/ghostty/vt/color.h :: GHOSTTY_API const GhosttyColorX11Entry* ghostty_color_x11_names(void);
#[no_mangle]
pub extern "C" fn ghostty_color_x11_names() -> *const GhosttyColorX11Entry {
    struct PtrSlice(*const GhosttyColorX11Entry);
    unsafe impl Send for PtrSlice {}
    unsafe impl Sync for PtrSlice {}
    static TABLE: std::sync::OnceLock<PtrSlice> = std::sync::OnceLock::new();
    let table = TABLE.get_or_init(|| {
        let entries: Vec<GhosttyColorX11Entry> =
            phantom_vt::screen::x11_color::entries().iter().map(|e| GhosttyColorX11Entry {
                name: e.name_z.as_ptr() as *const c_char,
                color: GhosttyColorRgb { r: e.color.r, g: e.color.g, b: e.color.b },
            }).chain(std::iter::once(GhosttyColorX11Entry {
                name: ptr::null(),
                color: GhosttyColorRgb::default(),
            })).collect();
        PtrSlice(Box::leak(entries.into_boxed_slice()).as_ptr())
    });
    table.0
}

// upstream/include/ghostty/vt/focus.h :: GHOSTTY_API GhosttyResult ghostty_focus_encode( GhosttyFocusEvent event, uint8_t* buf, size_t buf_len, size_t* out_written);
#[no_mangle]
pub extern "C" fn ghostty_focus_encode(a0: std::ffi::c_int, a1: *mut u8, a2: usize, a3: *mut usize) -> std::ffi::c_int {
    unsafe {
        write_fixed(
            if a0 == 0 { b"\x1b[I" } else if a0 == 1 { b"\x1b[O" } else { return result::INVALID_VALUE },
            a1, a2, a3,
        )
    }
}

// upstream/include/ghostty/vt/formatter.h :: GHOSTTY_API GhosttyResult ghostty_formatter_format( GhosttyFormatter formatter, GhosttyWriter writer);
#[no_mangle]
pub extern "C" fn ghostty_formatter_format(a0: *mut std::ffi::c_void, a1: GhosttyWriter) -> std::ffi::c_int {
    unsafe {
        let text = match formatter_plain_text(a0) { Ok(t) => t, Err(rc) => return rc };
        if (a1.write)(a1.userdata, text.as_ptr(), text.len()) {
            result::SUCCESS
        } else {
            result::IO_ERROR
        }
    }
}

// upstream/include/ghostty/vt/formatter.h :: GHOSTTY_API GhosttyResult ghostty_formatter_format_alloc(GhosttyFormatter formatter, const GhosttyAllocator* allocator, uint8_t** out_ptr, size_t* out_len);
#[no_mangle]
pub extern "C" fn ghostty_formatter_format_alloc(a0: *mut std::ffi::c_void, a1: *const GhosttyAllocator, a2: *mut *mut u8, a3: *mut usize) -> std::ffi::c_int {
    unsafe {
        let text = match formatter_plain_text(a0) { Ok(t) => t, Err(rc) => return rc };
        if a2.is_null() || a3.is_null() { return result::INVALID_VALUE; }
        *a2 = std::ptr::null_mut();
        *a3 = text.len();
        if text.is_empty() { return result::SUCCESS; }
        let out = capi_alloc(a1, text.len());
        if out.is_null() { return result::OUT_OF_MEMORY; }
        std::ptr::copy_nonoverlapping(text.as_ptr(), out, text.len());
        *a2 = out;
        result::SUCCESS
    }
}

// upstream/include/ghostty/vt/formatter.h :: GHOSTTY_API GhosttyResult ghostty_formatter_format_buf(GhosttyFormatter formatter, uint8_t* buf, size_t buf_len, size_t* out_written);
#[no_mangle]
pub extern "C" fn ghostty_formatter_format_buf(a0: *mut std::ffi::c_void, a1: *mut u8, a2: usize, a3: *mut usize) -> std::ffi::c_int {
    unsafe {
        let text = match formatter_plain_text(a0) { Ok(t) => t, Err(rc) => return rc };
        write_fixed(text.as_bytes(), a1, a2, a3)
    }
}

// upstream/include/ghostty/vt/formatter.h :: GHOSTTY_API void ghostty_formatter_free(GhosttyFormatter formatter);
#[no_mangle]
pub extern "C" fn ghostty_formatter_free(a0: *mut std::ffi::c_void) -> () {
    unsafe {
        if a0.is_null() { return; }
        let formatter = &*(a0 as *const GhosttyFormatterImpl);
        let raw = a0 as *mut u8;
        let (len, align_exp) = (formatter.alloc_len, formatter.align_exp);
        std::ptr::drop_in_place(a0 as *mut GhosttyFormatterImpl);
        capi_free_layout(formatter.allocator, raw, len, align_exp);
    }
}

// upstream/include/ghostty/vt/formatter.h :: GHOSTTY_API GhosttyResult ghostty_formatter_get(GhosttyFormatter formatter, GhosttyFormatterOption option, void* out);
#[no_mangle]
pub extern "C" fn ghostty_formatter_get(a0: *mut std::ffi::c_void, a1: std::ffi::c_int, a2: *mut std::ffi::c_void) -> std::ffi::c_int {
    unsafe {
        if a0.is_null() || a2.is_null() { return result::INVALID_VALUE; }
        let formatter = &*(a0 as *const GhosttyFormatterImpl);
        match a1 {
            1 => { *(a2 as *mut c_int) = formatter.emit; result::SUCCESS }
            2 => { *(a2 as *mut bool) = formatter.unwrap; result::SUCCESS }
            3 => { *(a2 as *mut bool) = formatter.trim; result::SUCCESS }
            _ => result::UNSUPPORTED,
        }
    }
}

// upstream/include/ghostty/vt/formatter.h :: GHOSTTY_API GhosttyResult ghostty_formatter_set(GhosttyFormatter formatter, GhosttyFormatterOption option, const void* value);
#[no_mangle]
pub extern "C" fn ghostty_formatter_set(a0: *mut std::ffi::c_void, a1: std::ffi::c_int, a2: *const std::ffi::c_void) -> std::ffi::c_int {
    unsafe {
        if a0.is_null() { return result::INVALID_VALUE; }
        let formatter = &mut *(a0 as *mut GhosttyFormatterImpl);
        // Upstream: a NULL value resets the option to its formatter.h default.
        match a1 {
            1 => {
                let value = if a2.is_null() { 0 } else { *(a2 as *const c_int) };
                if !(0..=2).contains(&value) { return result::INVALID_VALUE; }
                // VT/HTML emit use the same plain buffer today; recorded as a
                // documented deferral in notes/abi/vt-symbols.md.
                formatter.emit = value;
                result::SUCCESS
            }
            2 => {
                formatter.unwrap = if a2.is_null() { false } else { *(a2 as *const bool) };
                result::SUCCESS
            }
            3 => {
                formatter.trim = if a2.is_null() { true } else { *(a2 as *const bool) };
                result::SUCCESS
            }
            _ => result::UNSUPPORTED,
        }
    }
}

// upstream/include/ghostty/vt/formatter.h :: GHOSTTY_API GhosttyResult ghostty_formatter_terminal_new( const GhosttyAllocator* allocator, GhosttyFormatter* formatter, GhosttyTerminal terminal);
#[no_mangle]
pub extern "C" fn ghostty_formatter_terminal_new(a0: *const GhosttyAllocator, a1: *mut *mut std::ffi::c_void, a2: *mut std::ffi::c_void) -> std::ffi::c_int {
    unsafe {
        if a1.is_null() || a2.is_null() { return result::INVALID_VALUE; }
        *a1 = std::ptr::null_mut();
        const ALIGN_EXP: u8 = 3; // align_of::<GhosttyFormatterImpl>() == 8
        let raw = capi_alloc_layout(a0, std::mem::size_of::<GhosttyFormatterImpl>(), ALIGN_EXP);
        if raw.is_null() { return result::OUT_OF_MEMORY; }
        std::ptr::write(raw as *mut GhosttyFormatterImpl, GhosttyFormatterImpl {
            terminal: a2 as *mut GhosttyTerminalImpl,
            allocator: a0,
            alloc_len: std::mem::size_of::<GhosttyFormatterImpl>(),
            align_exp: ALIGN_EXP,
            emit: 0, // GHOSTTY_FORMATTER_FORMAT_PLAIN
            unwrap: false,
            trim: true,
        });
        *a1 = raw as *mut std::ffi::c_void;
        result::SUCCESS
    }
}

// upstream/include/ghostty/vt/allocator.h :: GHOSTTY_API void ghostty_free(const GhosttyAllocator* allocator, uint8_t* ptr, size_t len);
#[no_mangle]
pub extern "C" fn ghostty_free(a0: *const GhosttyAllocator, a1: *mut u8, a2: usize) -> () {
    unsafe {
        capi_free(a0, a1, a2);
    }
}

// upstream/include/ghostty/vt/grid_ref.h :: GHOSTTY_API GhosttyResult ghostty_grid_ref_cell(const GhosttyGridRef *ref, GhosttyCell *out_cell);
#[no_mangle]
pub extern "C" fn ghostty_grid_ref_cell(a0: *const GhosttyGridRef, a1: *mut u64) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/grid_ref.h :: GHOSTTY_API GhosttyResult ghostty_grid_ref_graphemes(const GhosttyGridRef *ref, uint32_t *buf, size_t buf_len, size_t *out_written);
#[no_mangle]
pub extern "C" fn ghostty_grid_ref_graphemes(a0: *const GhosttyGridRef, a1: *mut u32, a2: usize, a3: *mut usize) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/grid_ref.h :: GHOSTTY_API GhosttyResult ghostty_grid_ref_hyperlink_uri( const GhosttyGridRef *ref, uint8_t *buf, size_t buf_len, size_t *out_written);
#[no_mangle]
pub extern "C" fn ghostty_grid_ref_hyperlink_uri(a0: *const GhosttyGridRef, a1: *mut u8, a2: usize, a3: *mut usize) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/grid_ref.h :: GHOSTTY_API GhosttyResult ghostty_grid_ref_row(const GhosttyGridRef *ref, GhosttyRow *out_row);
#[no_mangle]
pub extern "C" fn ghostty_grid_ref_row(a0: *const GhosttyGridRef, a1: *mut u64) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/grid_ref.h :: GHOSTTY_API GhosttyResult ghostty_grid_ref_style(const GhosttyGridRef *ref, GhosttyStyle *out_style);
#[no_mangle]
pub extern "C" fn ghostty_grid_ref_style(a0: *const GhosttyGridRef, a1: *mut GhosttyStyle) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/key/encoder.h :: GHOSTTY_API GhosttyResult ghostty_key_encoder_encode(GhosttyKeyEncoder encoder, GhosttyKeyEvent event, uint8_t *buf, size_t buf_len, size_t *out_written);
#[no_mangle]
pub extern "C" fn ghostty_key_encoder_encode(a0: *mut std::ffi::c_void, a1: *mut std::ffi::c_void, a2: *mut u8, a3: usize, a4: *mut usize) -> std::ffi::c_int {
    unsafe {
        if a0.is_null() || a1.is_null() { return result::INVALID_VALUE; }
        let event = &*(a1 as *const GhosttyKeyEventImpl);
        let mut out = Vec::new();
        if input::key_encode::encode(&mut out, &event.event, (*(a0 as *const GhosttyKeyEncoderImpl)).options).is_err() {
            return result::OUT_OF_MEMORY;
        }
        write_fixed(&out, a2, a3, a4)
    }
}

// upstream/include/ghostty/vt/key/encoder.h :: GHOSTTY_API void ghostty_key_encoder_free(GhosttyKeyEncoder encoder);
#[no_mangle]
pub extern "C" fn ghostty_key_encoder_free(a0: *mut std::ffi::c_void) -> () {
    unsafe {
        if a0.is_null() { return; }
        let alloc = (*(a0 as *const GhosttyKeyEncoderImpl)).allocator;
        ptr::drop_in_place(a0 as *mut GhosttyKeyEncoderImpl);
        capi_free(alloc, a0 as *mut u8, std::mem::size_of::<GhosttyKeyEncoderImpl>());
    }
}

// upstream/include/ghostty/vt/key/encoder.h :: GHOSTTY_API GhosttyResult ghostty_key_encoder_new(const GhosttyAllocator *allocator, GhosttyKeyEncoder *encoder);
#[no_mangle]
pub extern "C" fn ghostty_key_encoder_new(a0: *const GhosttyAllocator, a1: *mut *mut std::ffi::c_void) -> std::ffi::c_int {
    unsafe {
        if a1.is_null() { return result::INVALID_VALUE; }
        let len = std::mem::size_of::<GhosttyKeyEncoderImpl>();
        let mem = capi_alloc(a0, len) as *mut GhosttyKeyEncoderImpl;
        if mem.is_null() { return result::OUT_OF_MEMORY; }
        ptr::write(mem, GhosttyKeyEncoderImpl {
            options: input::key_encode::Options::default(),
            allocator: a0,
        });
        *a1 = mem as *mut c_void;
        result::SUCCESS
    }
}

// upstream/include/ghostty/vt/key/encoder.h :: GHOSTTY_API GhosttyResult ghostty_key_encoder_set(GhosttyKeyEncoder encoder, GhosttyKeyEncoderOption option, const void *value);
#[no_mangle]
pub extern "C" fn ghostty_key_encoder_set(a0: *mut std::ffi::c_void, a1: std::ffi::c_int, a2: *const std::ffi::c_void) -> std::ffi::c_int {
    unsafe {
        if a0.is_null() || a2.is_null() { return result::INVALID_VALUE; }
        let enc = &mut *(a0 as *mut GhosttyKeyEncoderImpl);
        let value = a2 as *const c_void;
        match a1 {
            1 => enc.options.cursor_key_application = *(value as *const bool),
            2 => enc.options.keypad_key_application = *(value as *const bool),
            3 => enc.options.ignore_keypad_with_numlock = *(value as *const bool),
            4 => enc.options.alt_esc_prefix = *(value as *const bool),
            5 => enc.options.modify_other_keys_state_2 = *(value as *const bool),
            6 => {
                let flags = *(value as *const u8);
                enc.options.kitty_flags = input::key_encode::KittyFlags {
                    disambiguate: flags & 1 != 0,
                    report_events: flags & 2 != 0,
                    report_alternates: flags & 4 != 0,
                    report_all: flags & 8 != 0,
                    report_associated: flags & 16 != 0,
                };
            }
            7 => {
                enc.options.macos_option_as_alt = match *(value as *const c_int) {
                    0 => input::key_encode::OptionAsAlt::False,
                    1 => input::key_encode::OptionAsAlt::True,
                    2 => input::key_encode::OptionAsAlt::Left,
                    3 => input::key_encode::OptionAsAlt::Right,
                    _ => return result::INVALID_VALUE,
                };
            }
            8 => enc.options.backarrow_key_mode = *(value as *const bool),
            _ => return result::INVALID_VALUE,
        }
        result::SUCCESS
    }
}

// upstream/include/ghostty/vt/key/encoder.h :: GHOSTTY_API GhosttyResult ghostty_key_encoder_set_from_terminal(GhosttyKeyEncoder encoder, GhosttyTerminal terminal);
#[no_mangle]
pub extern "C" fn ghostty_key_encoder_set_from_terminal(a0: *mut std::ffi::c_void, a1: *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/key/event.h :: GHOSTTY_API void ghostty_key_event_free(GhosttyKeyEvent event);
#[no_mangle]
pub extern "C" fn ghostty_key_event_free(a0: *mut std::ffi::c_void) -> () {
    unsafe {
        if a0.is_null() { return; }
        let alloc = (*(a0 as *const GhosttyKeyEventImpl)).allocator;
        ptr::drop_in_place(a0 as *mut GhosttyKeyEventImpl);
        capi_free(alloc, a0 as *mut u8, std::mem::size_of::<GhosttyKeyEventImpl>());
    }
}

// upstream/include/ghostty/vt/key/event.h :: GHOSTTY_API GhosttyKeyAction ghostty_key_event_get_action(GhosttyKeyEvent event);
#[no_mangle]
pub extern "C" fn ghostty_key_event_get_action(a0: *mut std::ffi::c_void) -> std::ffi::c_int {
    unsafe {
        if a0.is_null() { return 0; }
        (*(a0 as *const GhosttyKeyEventImpl)).event.action as c_int
    }
}

// upstream/include/ghostty/vt/key/event.h :: GHOSTTY_API bool ghostty_key_event_get_composing(GhosttyKeyEvent event);
#[no_mangle]
pub extern "C" fn ghostty_key_event_get_composing(a0: *mut std::ffi::c_void) -> bool {
    unsafe {
        if a0.is_null() { return false; }
        (*(a0 as *const GhosttyKeyEventImpl)).event.composing
    }
}

// upstream/include/ghostty/vt/key/event.h :: GHOSTTY_API GhosttyMods ghostty_key_event_get_consumed_mods(GhosttyKeyEvent event);
#[no_mangle]
pub extern "C" fn ghostty_key_event_get_consumed_mods(a0: *mut std::ffi::c_void) -> u16 {
    unsafe {
        if a0.is_null() { return 0; }
        (*(a0 as *const GhosttyKeyEventImpl)).event.consumed_mods.int()
    }
}

// upstream/include/ghostty/vt/key/event.h :: GHOSTTY_API GhosttyKey ghostty_key_event_get_key(GhosttyKeyEvent event);
#[no_mangle]
pub extern "C" fn ghostty_key_event_get_key(a0: *mut std::ffi::c_void) -> std::ffi::c_int {
    unsafe {
        if a0.is_null() { return 0; }
        (*(a0 as *const GhosttyKeyEventImpl)).event.key as c_int
    }
}

// upstream/include/ghostty/vt/key/event.h :: GHOSTTY_API GhosttyMods ghostty_key_event_get_mods(GhosttyKeyEvent event);
#[no_mangle]
pub extern "C" fn ghostty_key_event_get_mods(a0: *mut std::ffi::c_void) -> u16 {
    unsafe {
        if a0.is_null() { return 0; }
        (*(a0 as *const GhosttyKeyEventImpl)).event.mods.int()
    }
}

// upstream/include/ghostty/vt/key/event.h :: GHOSTTY_API uint32_t ghostty_key_event_get_unshifted_codepoint(GhosttyKeyEvent event);
#[no_mangle]
pub extern "C" fn ghostty_key_event_get_unshifted_codepoint(a0: *mut std::ffi::c_void) -> u32 {
    unsafe {
        if a0.is_null() { return 0; }
        (*(a0 as *const GhosttyKeyEventImpl)).event.unshifted_codepoint
    }
}

// upstream/include/ghostty/vt/key/event.h :: GHOSTTY_API GhosttyString ghostty_key_event_get_utf8(GhosttyKeyEvent event);
#[no_mangle]
pub extern "C" fn ghostty_key_event_get_utf8(a0: *mut std::ffi::c_void) -> GhosttyString {
    unsafe {
        if a0.is_null() { return GhosttyString { ptr: ptr::null(), len: 0 }; }
        let text = &(*(a0 as *const GhosttyKeyEventImpl)).event.utf8;
        GhosttyString { ptr: text.as_ptr(), len: text.len() }
    }
}

// upstream/include/ghostty/vt/key/event.h :: GHOSTTY_API GhosttyResult ghostty_key_event_new(const GhosttyAllocator *allocator, GhosttyKeyEvent *event);
#[no_mangle]
pub extern "C" fn ghostty_key_event_new(a0: *const GhosttyAllocator, a1: *mut *mut std::ffi::c_void) -> std::ffi::c_int {
    unsafe {
        if a1.is_null() { return result::INVALID_VALUE; }
        let len = std::mem::size_of::<GhosttyKeyEventImpl>();
        let mem = capi_alloc(a0, len) as *mut GhosttyKeyEventImpl;
        if mem.is_null() { return result::OUT_OF_MEMORY; }
        ptr::write(mem, GhosttyKeyEventImpl {
            event: input::key::KeyEvent::default(),
            allocator: a0,
        });
        *a1 = mem as *mut c_void;
        result::SUCCESS
    }
}

// upstream/include/ghostty/vt/key/event.h :: GHOSTTY_API GhosttyResult ghostty_key_event_set_action(GhosttyKeyEvent event, GhosttyKeyAction action);
#[no_mangle]
pub extern "C" fn ghostty_key_event_set_action(a0: *mut std::ffi::c_void, a1: std::ffi::c_int) -> std::ffi::c_int {
    unsafe {
        if a0.is_null() || a1 < 0 || a1 > 2 { return result::INVALID_VALUE; }
        (*(a0 as *mut GhosttyKeyEventImpl)).event.action =
            std::mem::transmute::<c_int, input::Action>(a1);
        result::SUCCESS
    }
}

// upstream/include/ghostty/vt/key/event.h :: GHOSTTY_API GhosttyResult ghostty_key_event_set_composing(GhosttyKeyEvent event, bool composing);
#[no_mangle]
pub extern "C" fn ghostty_key_event_set_composing(a0: *mut std::ffi::c_void, a1: bool) -> std::ffi::c_int {
    unsafe {
        if a0.is_null() { return result::INVALID_VALUE; }
        (*(a0 as *mut GhosttyKeyEventImpl)).event.composing = a1;
        result::SUCCESS
    }
}

// upstream/include/ghostty/vt/key/event.h :: GHOSTTY_API GhosttyResult ghostty_key_event_set_consumed_mods(GhosttyKeyEvent event, GhosttyMods consumed_mods);
#[no_mangle]
pub extern "C" fn ghostty_key_event_set_consumed_mods(a0: *mut std::ffi::c_void, a1: u16) -> std::ffi::c_int {
    unsafe {
        if a0.is_null() { return result::INVALID_VALUE; }
        (*(a0 as *mut GhosttyKeyEventImpl)).event.consumed_mods = input::key_mods::Mods::from_bits(a1 as u16);
        result::SUCCESS
    }
}

// upstream/include/ghostty/vt/key/event.h :: GHOSTTY_API GhosttyResult ghostty_key_event_set_key(GhosttyKeyEvent event, GhosttyKey key);
#[no_mangle]
pub extern "C" fn ghostty_key_event_set_key(a0: *mut std::ffi::c_void, a1: std::ffi::c_int) -> std::ffi::c_int {
    unsafe {
        if a0.is_null() { return result::INVALID_VALUE; }
        let key = match key_from_c(a1) { Some(k) => k, None => return result::INVALID_VALUE };
        (*(a0 as *mut GhosttyKeyEventImpl)).event.key = key;
        result::SUCCESS
    }
}

// upstream/include/ghostty/vt/key/event.h :: GHOSTTY_API GhosttyResult ghostty_key_event_set_mods(GhosttyKeyEvent event, GhosttyMods mods);
#[no_mangle]
pub extern "C" fn ghostty_key_event_set_mods(a0: *mut std::ffi::c_void, a1: u16) -> std::ffi::c_int {
    unsafe {
        if a0.is_null() { return result::INVALID_VALUE; }
        (*(a0 as *mut GhosttyKeyEventImpl)).event.mods = input::key_mods::Mods::from_bits(a1 as u16);
        result::SUCCESS
    }
}

// upstream/include/ghostty/vt/key/event.h :: GHOSTTY_API GhosttyResult ghostty_key_event_set_unshifted_codepoint(GhosttyKeyEvent event, uint32_t codepoint);
#[no_mangle]
pub extern "C" fn ghostty_key_event_set_unshifted_codepoint(a0: *mut std::ffi::c_void, a1: u32) -> std::ffi::c_int {
    unsafe {
        if a0.is_null() { return result::INVALID_VALUE; }
        (*(a0 as *mut GhosttyKeyEventImpl)).event.unshifted_codepoint = a1;
        result::SUCCESS
    }
}

// upstream/include/ghostty/vt/key/event.h :: GHOSTTY_API GhosttyResult ghostty_key_event_set_utf8(GhosttyKeyEvent event, GhosttyString utf8);
#[no_mangle]
pub extern "C" fn ghostty_key_event_set_utf8(a0: *mut std::ffi::c_void, a1: GhosttyString) -> std::ffi::c_int {
    unsafe {
        if a0.is_null() { return result::INVALID_VALUE; }
        let text = std::str::from_utf8(slice_from_raw(a1.ptr, a1.len)).unwrap_or("");
        (*(a0 as *mut GhosttyKeyEventImpl)).event.utf8 = text.to_owned();
        result::SUCCESS
    }
}

// upstream/include/ghostty/vt/kitty_graphics.h :: GHOSTTY_API GhosttyResult ghostty_kitty_graphics_animation_tick( GhosttyKittyGraphics graphics, uint64_t now_ms, uint64_t* next_ms);
#[no_mangle]
pub extern "C" fn ghostty_kitty_graphics_animation_tick(a0: *mut std::ffi::c_void, a1: u64, a2: *mut u64) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/kitty_graphics.h :: GHOSTTY_API GhosttyResult ghostty_kitty_graphics_get( GhosttyKittyGraphics graphics, GhosttyKittyGraphicsData data, void* out);
#[no_mangle]
pub extern "C" fn ghostty_kitty_graphics_get(a0: *mut std::ffi::c_void, a1: std::ffi::c_int, a2: *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/kitty_graphics.h :: GHOSTTY_API GhosttyKittyGraphicsImage ghostty_kitty_graphics_image( GhosttyKittyGraphics graphics, uint32_t image_id);
#[no_mangle]
pub extern "C" fn ghostty_kitty_graphics_image(a0: *mut std::ffi::c_void, a1: u32) -> GhosttyKittyGraphicsImage {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/kitty_graphics.h :: GHOSTTY_API GhosttyResult ghostty_kitty_graphics_image_get( GhosttyKittyGraphicsImage image, GhosttyKittyGraphicsImageData data, void* out);
#[no_mangle]
pub extern "C" fn ghostty_kitty_graphics_image_get(a0: GhosttyKittyGraphicsImage, a1: std::ffi::c_int, a2: *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/kitty_graphics.h :: GHOSTTY_API GhosttyResult ghostty_kitty_graphics_image_get_multi( GhosttyKittyGraphicsImage image, size_t count, const GhosttyKittyGraphicsImageData* keys, void** values, size_t* out_written);
#[no_mangle]
pub extern "C" fn ghostty_kitty_graphics_image_get_multi(a0: GhosttyKittyGraphicsImage, a1: usize, a2: *const std::ffi::c_int, a3: *mut *mut std::ffi::c_void, a4: *mut usize) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/kitty_graphics.h :: GHOSTTY_API GhosttyResult ghostty_kitty_graphics_placement_get( GhosttyKittyGraphicsPlacementIterator iterator, GhosttyKittyGraphicsPlacementData data, void* out);
#[no_mangle]
pub extern "C" fn ghostty_kitty_graphics_placement_get(a0: *mut std::ffi::c_void, a1: std::ffi::c_int, a2: *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/kitty_graphics.h :: GHOSTTY_API GhosttyResult ghostty_kitty_graphics_placement_get_multi( GhosttyKittyGraphicsPlacementIterator iterator, size_t count, const GhosttyKittyGraphicsPlacementData* keys, void** values, size_t* out_written);
#[no_mangle]
pub extern "C" fn ghostty_kitty_graphics_placement_get_multi(a0: *mut std::ffi::c_void, a1: usize, a2: *const std::ffi::c_int, a3: *mut *mut std::ffi::c_void, a4: *mut usize) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/kitty_graphics.h :: GHOSTTY_API GhosttyResult ghostty_kitty_graphics_placement_grid_size( GhosttyKittyGraphicsPlacementIterator iterator, GhosttyKittyGraphicsImage image, GhosttyTerminal terminal, uint32_t* out_cols, uint32_t* out_rows);
#[no_mangle]
pub extern "C" fn ghostty_kitty_graphics_placement_grid_size(a0: *mut std::ffi::c_void, a1: GhosttyKittyGraphicsImage, a2: *mut std::ffi::c_void, a3: *mut u32, a4: *mut u32) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/kitty_graphics.h :: GHOSTTY_API void ghostty_kitty_graphics_placement_iterator_free( GhosttyKittyGraphicsPlacementIterator iterator);
#[no_mangle]
pub extern "C" fn ghostty_kitty_graphics_placement_iterator_free(a0: *mut std::ffi::c_void) -> () {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/kitty_graphics.h :: GHOSTTY_API GhosttyResult ghostty_kitty_graphics_placement_iterator_new( const GhosttyAllocator* allocator, GhosttyKittyGraphicsPlacementIterator* out_iterator);
#[no_mangle]
pub extern "C" fn ghostty_kitty_graphics_placement_iterator_new(a0: *const GhosttyAllocator, a1: *mut *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/kitty_graphics.h :: GHOSTTY_API GhosttyResult ghostty_kitty_graphics_placement_iterator_set( GhosttyKittyGraphicsPlacementIterator iterator, GhosttyKittyGraphicsPlacementIteratorOption option, const void* value);
#[no_mangle]
pub extern "C" fn ghostty_kitty_graphics_placement_iterator_set(a0: *mut std::ffi::c_void, a1: std::ffi::c_int, a2: *const std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/kitty_graphics.h :: GHOSTTY_API bool ghostty_kitty_graphics_placement_next( GhosttyKittyGraphicsPlacementIterator iterator);
#[no_mangle]
pub extern "C" fn ghostty_kitty_graphics_placement_next(a0: *mut std::ffi::c_void) -> bool {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/kitty_graphics.h :: GHOSTTY_API GhosttyResult ghostty_kitty_graphics_placement_pixel_size( GhosttyKittyGraphicsPlacementIterator iterator, GhosttyKittyGraphicsImage image, GhosttyTerminal terminal, uint32_t* out_width, uint32_t* out_height);
#[no_mangle]
pub extern "C" fn ghostty_kitty_graphics_placement_pixel_size(a0: *mut std::ffi::c_void, a1: GhosttyKittyGraphicsImage, a2: *mut std::ffi::c_void, a3: *mut u32, a4: *mut u32) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/kitty_graphics.h :: GHOSTTY_API GhosttyResult ghostty_kitty_graphics_placement_rect( GhosttyKittyGraphicsPlacementIterator iterator, GhosttyKittyGraphicsImage image, GhosttyTerminal terminal, GhosttySelection* out_selection);
#[no_mangle]
pub extern "C" fn ghostty_kitty_graphics_placement_rect(a0: *mut std::ffi::c_void, a1: GhosttyKittyGraphicsImage, a2: *mut std::ffi::c_void, a3: *mut GhosttySelection) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/kitty_graphics.h :: GHOSTTY_API GhosttyResult ghostty_kitty_graphics_placement_render_info( GhosttyKittyGraphicsPlacementIterator iterator, GhosttyKittyGraphicsImage image, GhosttyTerminal terminal, GhosttyKittyGraphicsPlacementRenderInfo* out_info);
#[no_mangle]
pub extern "C" fn ghostty_kitty_graphics_placement_render_info(a0: *mut std::ffi::c_void, a1: GhosttyKittyGraphicsImage, a2: *mut std::ffi::c_void, a3: *mut std::ffi::c_int) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/kitty_graphics.h :: GHOSTTY_API GhosttyResult ghostty_kitty_graphics_placement_source_rect( GhosttyKittyGraphicsPlacementIterator iterator, GhosttyKittyGraphicsImage image, uint32_t* out_x, uint32_t* out_y, uint32_t* out_width, uint32_t* out_height);
#[no_mangle]
pub extern "C" fn ghostty_kitty_graphics_placement_source_rect(a0: *mut std::ffi::c_void, a1: GhosttyKittyGraphicsImage, a2: *mut u32, a3: *mut u32, a4: *mut u32, a5: *mut u32) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/kitty_graphics.h :: GHOSTTY_API GhosttyResult ghostty_kitty_graphics_placement_viewport_pos( GhosttyKittyGraphicsPlacementIterator iterator, GhosttyKittyGraphicsImage image, GhosttyTerminal terminal, int32_t* out_col, int32_t* out_row);
#[no_mangle]
pub extern "C" fn ghostty_kitty_graphics_placement_viewport_pos(a0: *mut std::ffi::c_void, a1: GhosttyKittyGraphicsImage, a2: *mut std::ffi::c_void, a3: *mut i32, a4: *mut i32) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/modes.h :: GHOSTTY_API GhosttyResult ghostty_mode_report_encode( GhosttyMode mode, GhosttyModeReportState state, uint8_t* buf, size_t buf_len, size_t* out_written);
#[no_mangle]
pub extern "C" fn ghostty_mode_report_encode(a0: std::ffi::c_int, a1: std::ffi::c_int, a2: *mut u8, a3: usize, a4: *mut usize) -> std::ffi::c_int {
    unsafe {
        let buf = if a2.is_null() { None } else { Some(slice_from_raw_mut(a2, a3)) };
        let written = if a4.is_null() { None } else { Some(&mut *a4) };
        phantom_vt::c::modes::report_encode(a0 as u16, a1, buf, written) as c_int
    }
}

// upstream/include/ghostty/vt/mouse/encoder.h :: GHOSTTY_API GhosttyResult ghostty_mouse_encoder_encode(GhosttyMouseEncoder encoder, GhosttyMouseEvent event, uint8_t *buf, size_t buf_len, size_t *out_written);
#[no_mangle]
pub extern "C" fn ghostty_mouse_encoder_encode(a0: *mut std::ffi::c_void, a1: *mut std::ffi::c_void, a2: *mut u8, a3: usize, a4: *mut usize) -> std::ffi::c_int {
    unsafe {
        if a0.is_null() || a1.is_null() { return result::INVALID_VALUE; }
        let enc = &mut *(a0 as *mut GhosttyMouseEncoderImpl);
        let event = &*(a1 as *const GhosttyMouseEventImpl);
        let mut opts = input::mouse_encode::Options {
            event: enc.event, format: enc.format, size: enc.size,
            any_button_pressed: enc.any_button_pressed,
            last_cell: Some(&mut enc.last_cell),
        };
        let mut out = Vec::new();
        input::mouse_encode::encode(&mut out, input::mouse_encode::Event {
            action: event.action,
            button: event.button,
            mods: input::key_mods::Mods::from_bits(event.mods),
            pos: input::mouse_encode::Pos { x: event.position.x, y: event.position.y },
        }, &mut opts);
        write_fixed(&out, a2, a3, a4)
    }
}

// upstream/include/ghostty/vt/mouse/encoder.h :: GHOSTTY_API void ghostty_mouse_encoder_free(GhosttyMouseEncoder encoder);
#[no_mangle]
pub extern "C" fn ghostty_mouse_encoder_free(a0: *mut std::ffi::c_void) -> () {
    unsafe {
        if a0.is_null() { return; }
        let alloc = (*(a0 as *const GhosttyMouseEncoderImpl)).allocator;
        ptr::drop_in_place(a0 as *mut GhosttyMouseEncoderImpl);
        capi_free(alloc, a0 as *mut u8, std::mem::size_of::<GhosttyMouseEncoderImpl>());
    }
}

// upstream/include/ghostty/vt/mouse/encoder.h :: GHOSTTY_API GhosttyResult ghostty_mouse_encoder_new(const GhosttyAllocator *allocator, GhosttyMouseEncoder *encoder);
#[no_mangle]
pub extern "C" fn ghostty_mouse_encoder_new(a0: *const GhosttyAllocator, a1: *mut *mut std::ffi::c_void) -> std::ffi::c_int {
    unsafe {
        if a1.is_null() { return result::INVALID_VALUE; }
        let len = std::mem::size_of::<GhosttyMouseEncoderImpl>();
        let mem = capi_alloc(a0, len) as *mut GhosttyMouseEncoderImpl;
        if mem.is_null() { return result::OUT_OF_MEMORY; }
        ptr::write(mem, GhosttyMouseEncoderImpl {
            event: input::mouse_encode::MouseEvent::None,
            format: input::mouse_encode::MouseFormat::X10,
            size: input::mouse_encode::Size::default(),
            any_button_pressed: false,
            last_cell: None,
            allocator: a0,
        });
        *a1 = mem as *mut c_void;
        result::SUCCESS
    }
}

// upstream/include/ghostty/vt/mouse/encoder.h :: GHOSTTY_API GhosttyResult ghostty_mouse_encoder_reset(GhosttyMouseEncoder encoder);
#[no_mangle]
pub extern "C" fn ghostty_mouse_encoder_reset(a0: *mut std::ffi::c_void) -> std::ffi::c_int {
    unsafe {
        if a0.is_null() { return result::INVALID_VALUE; }
        (*(a0 as *mut GhosttyMouseEncoderImpl)).last_cell = None;
        result::SUCCESS
    }
}

// upstream/include/ghostty/vt/mouse/encoder.h :: GHOSTTY_API GhosttyResult ghostty_mouse_encoder_set(GhosttyMouseEncoder encoder, GhosttyMouseEncoderOption option, const void *value);
#[no_mangle]
pub extern "C" fn ghostty_mouse_encoder_set(a0: *mut std::ffi::c_void, a1: std::ffi::c_int, a2: *const std::ffi::c_void) -> std::ffi::c_int {
    unsafe {
        if a0.is_null() || a2.is_null() { return result::INVALID_VALUE; }
        let enc = &mut *(a0 as *mut GhosttyMouseEncoderImpl);
        let value = a2 as *const c_void;
        match a1 {
            1 => {
                enc.event = match *(value as *const c_int) {
                    0 => input::mouse_encode::MouseEvent::None,
                    1 => input::mouse_encode::MouseEvent::X10,
                    2 => input::mouse_encode::MouseEvent::Normal,
                    3 => input::mouse_encode::MouseEvent::Button,
                    4 => input::mouse_encode::MouseEvent::Any,
                    _ => return result::INVALID_VALUE,
                };
                enc.last_cell = None;
            }
            2 => {
                enc.format = match *(value as *const c_int) {
                    0 => input::mouse_encode::MouseFormat::X10,
                    1 => input::mouse_encode::MouseFormat::Utf8,
                    2 => input::mouse_encode::MouseFormat::Sgr,
                    3 => input::mouse_encode::MouseFormat::Urxvt,
                    4 => input::mouse_encode::MouseFormat::SgrPixels,
                    _ => return result::INVALID_VALUE,
                };
                enc.last_cell = None;
            }
            3 => {
                let size = &*(value as *const GhosttyMouseEncoderSize);
                enc.size = input::mouse_encode::Size {
                    screen: input::mouse_encode::ScreenSize {
                        width: size.screen_width, height: size.screen_height,
                    },
                    cell: input::mouse_encode::CellSize {
                        width: size.cell_width, height: size.cell_height,
                    },
                    padding: input::mouse_encode::Padding {
                        left: size.padding_left, top: size.padding_top,
                        right: size.padding_right, bottom: size.padding_bottom,
                    },
                };
                enc.last_cell = None;
            }
            4 => enc.any_button_pressed = *(value as *const bool),
            5 => { if !*(value as *const bool) { enc.last_cell = None; } }
            _ => return result::INVALID_VALUE,
        }
        result::SUCCESS
    }
}

// upstream/include/ghostty/vt/mouse/encoder.h :: GHOSTTY_API GhosttyResult ghostty_mouse_encoder_set_from_terminal(GhosttyMouseEncoder encoder, GhosttyTerminal terminal);
#[no_mangle]
pub extern "C" fn ghostty_mouse_encoder_set_from_terminal(a0: *mut std::ffi::c_void, a1: *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/mouse/event.h :: GHOSTTY_API GhosttyResult ghostty_mouse_event_clear_button(GhosttyMouseEvent event);
#[no_mangle]
pub extern "C" fn ghostty_mouse_event_clear_button(a0: *mut std::ffi::c_void) -> std::ffi::c_int {
    unsafe {
        if a0.is_null() { return result::INVALID_VALUE; }
        (*(a0 as *mut GhosttyMouseEventImpl)).button = None;
        result::SUCCESS
    }
}

// upstream/include/ghostty/vt/mouse/event.h :: GHOSTTY_API void ghostty_mouse_event_free(GhosttyMouseEvent event);
#[no_mangle]
pub extern "C" fn ghostty_mouse_event_free(a0: *mut std::ffi::c_void) -> () {
    unsafe {
        if a0.is_null() { return; }
        let alloc = (*(a0 as *const GhosttyMouseEventImpl)).allocator;
        ptr::drop_in_place(a0 as *mut GhosttyMouseEventImpl);
        capi_free(alloc, a0 as *mut u8, std::mem::size_of::<GhosttyMouseEventImpl>());
    }
}

// upstream/include/ghostty/vt/mouse/event.h :: GHOSTTY_API GhosttyMouseAction ghostty_mouse_event_get_action(GhosttyMouseEvent event);
#[no_mangle]
pub extern "C" fn ghostty_mouse_event_get_action(a0: *mut std::ffi::c_void) -> std::ffi::c_int {
    unsafe {
        if a0.is_null() { return 0; }
        match (*(a0 as *const GhosttyMouseEventImpl)).action {
            input::mouse::Action::Press => 0,
            input::mouse::Action::Release => 1,
            input::mouse::Action::Motion => 2,
        }
    }
}

// upstream/include/ghostty/vt/mouse/event.h :: GHOSTTY_API GhosttyResult ghostty_mouse_event_get_button(GhosttyMouseEvent event, GhosttyMouseButton *out_button);
#[no_mangle]
pub extern "C" fn ghostty_mouse_event_get_button(a0: *mut std::ffi::c_void, a1: *mut std::ffi::c_int) -> std::ffi::c_int {
    unsafe {
        if a0.is_null() || a1.is_null() { return result::INVALID_VALUE; }
        match (*(a0 as *const GhosttyMouseEventImpl)).button {
            Some(button) => { *a1 = button as c_int; result::SUCCESS }
            None => result::NO_VALUE,
        }
    }
}

// upstream/include/ghostty/vt/mouse/event.h :: GHOSTTY_API GhosttyMods ghostty_mouse_event_get_mods(GhosttyMouseEvent event);
#[no_mangle]
pub extern "C" fn ghostty_mouse_event_get_mods(a0: *mut std::ffi::c_void) -> u16 {
    unsafe {
        if a0.is_null() { return 0; }
        (*(a0 as *const GhosttyMouseEventImpl)).mods
    }
}

// upstream/include/ghostty/vt/mouse/event.h :: GHOSTTY_API GhosttyMousePosition ghostty_mouse_event_get_position(GhosttyMouseEvent event);
#[no_mangle]
pub extern "C" fn ghostty_mouse_event_get_position(a0: *mut std::ffi::c_void) -> GhosttyMousePosition {
    unsafe {
        if a0.is_null() { return GhosttyMousePosition::default(); }
        (*(a0 as *const GhosttyMouseEventImpl)).position
    }
}

// upstream/include/ghostty/vt/mouse/event.h :: GHOSTTY_API GhosttyResult ghostty_mouse_event_new(const GhosttyAllocator *allocator, GhosttyMouseEvent *event);
#[no_mangle]
pub extern "C" fn ghostty_mouse_event_new(a0: *const GhosttyAllocator, a1: *mut *mut std::ffi::c_void) -> std::ffi::c_int {
    unsafe {
        if a1.is_null() { return result::INVALID_VALUE; }
        let len = std::mem::size_of::<GhosttyMouseEventImpl>();
        let mem = capi_alloc(a0, len) as *mut GhosttyMouseEventImpl;
        if mem.is_null() { return result::OUT_OF_MEMORY; }
        ptr::write(mem, GhosttyMouseEventImpl {
            action: input::mouse::Action::Press,
            button: None,
            mods: 0,
            position: GhosttyMousePosition::default(),
            allocator: a0,
        });
        *a1 = mem as *mut c_void;
        result::SUCCESS
    }
}

// upstream/include/ghostty/vt/mouse/event.h :: GHOSTTY_API GhosttyResult ghostty_mouse_event_set_action(GhosttyMouseEvent event, GhosttyMouseAction action);
#[no_mangle]
pub extern "C" fn ghostty_mouse_event_set_action(a0: *mut std::ffi::c_void, a1: std::ffi::c_int) -> std::ffi::c_int {
    unsafe {
        if a0.is_null() { return result::INVALID_VALUE; }
        match mouse_action_from_c(a1) {
            Some(action) => { (*(a0 as *mut GhosttyMouseEventImpl)).action = action; result::SUCCESS }
            None => result::INVALID_VALUE,
        }
    }
}

// upstream/include/ghostty/vt/mouse/event.h :: GHOSTTY_API GhosttyResult ghostty_mouse_event_set_button(GhosttyMouseEvent event, GhosttyMouseButton button);
#[no_mangle]
pub extern "C" fn ghostty_mouse_event_set_button(a0: *mut std::ffi::c_void, a1: std::ffi::c_int) -> std::ffi::c_int {
    unsafe {
        if a0.is_null() { return result::INVALID_VALUE; }
        match mouse_button_from_c(a1) {
            Some(button) => { (*(a0 as *mut GhosttyMouseEventImpl)).button = Some(button); result::SUCCESS }
            None => result::INVALID_VALUE,
        }
    }
}

// upstream/include/ghostty/vt/mouse/event.h :: GHOSTTY_API GhosttyResult ghostty_mouse_event_set_mods(GhosttyMouseEvent event, GhosttyMods mods);
#[no_mangle]
pub extern "C" fn ghostty_mouse_event_set_mods(a0: *mut std::ffi::c_void, a1: u16) -> std::ffi::c_int {
    unsafe {
        if a0.is_null() { return result::INVALID_VALUE; }
        (*(a0 as *mut GhosttyMouseEventImpl)).mods = a1 as u16;
        result::SUCCESS
    }
}

// upstream/include/ghostty/vt/mouse/event.h :: GHOSTTY_API GhosttyResult ghostty_mouse_event_set_position(GhosttyMouseEvent event, GhosttyMousePosition position);
#[no_mangle]
pub extern "C" fn ghostty_mouse_event_set_position(a0: *mut std::ffi::c_void, a1: GhosttyMousePosition) -> std::ffi::c_int {
    unsafe {
        if a0.is_null() { return result::INVALID_VALUE; }
        (*(a0 as *mut GhosttyMouseEventImpl)).position = a1;
        result::SUCCESS
    }
}

// upstream/include/ghostty/vt/osc.h :: GHOSTTY_API GhosttyResult ghostty_osc_command_data(GhosttyOscCommand command, GhosttyOscCommandData data, void *out);
#[no_mangle]
pub extern "C" fn ghostty_osc_command_data(a0: *mut std::ffi::c_void, a1: std::ffi::c_int, a2: *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/osc.h :: GHOSTTY_API GhosttyOscCommandType ghostty_osc_command_type(GhosttyOscCommand command);
#[no_mangle]
pub extern "C" fn ghostty_osc_command_type(a0: *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/osc.h :: GHOSTTY_API GhosttyOscCommand ghostty_osc_end(GhosttyOscParser parser, uint8_t terminator);
#[no_mangle]
pub extern "C" fn ghostty_osc_end(a0: *mut std::ffi::c_void, a1: u8) -> *mut std::ffi::c_void {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/osc.h :: GHOSTTY_API void ghostty_osc_free(GhosttyOscParser parser);
#[no_mangle]
pub extern "C" fn ghostty_osc_free(a0: *mut std::ffi::c_void) -> () {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/osc.h :: GHOSTTY_API GhosttyResult ghostty_osc_new(const GhosttyAllocator *allocator, GhosttyOscParser *parser);
#[no_mangle]
pub extern "C" fn ghostty_osc_new(a0: *const GhosttyAllocator, a1: *mut *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/osc.h :: GHOSTTY_API void ghostty_osc_next(GhosttyOscParser parser, uint8_t byte);
#[no_mangle]
pub extern "C" fn ghostty_osc_next(a0: *mut std::ffi::c_void, a1: u8) -> () {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/osc.h :: GHOSTTY_API void ghostty_osc_reset(GhosttyOscParser parser);
#[no_mangle]
pub extern "C" fn ghostty_osc_reset(a0: *mut std::ffi::c_void) -> () {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/osc.h :: GHOSTTY_API GhosttyResult ghostty_osc_set(GhosttyOscParser parser, GhosttyOscOption option, const void* value);
#[no_mangle]
pub extern "C" fn ghostty_osc_set(a0: *mut std::ffi::c_void, a1: std::ffi::c_int, a2: *const std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/paste.h :: GHOSTTY_API GhosttyResult ghostty_paste_encode( char* data, size_t data_len, bool bracketed, uint8_t* buf, size_t buf_len, size_t* out_written);
#[no_mangle]
pub extern "C" fn ghostty_paste_encode(a0: *mut std::os::raw::c_char, a1: usize, a2: bool, a3: *mut u8, a4: usize, a5: *mut usize) -> std::ffi::c_int {
    unsafe {
        if a5.is_null() { return result::INVALID_VALUE; }
        let data = slice_from_raw_mut(a0 as *mut u8, a1);
        let parts = input::paste::encode_mut(data, input::paste::Options { bracketed: a2 });
        let mut out = Vec::with_capacity(a1 + input::paste::MAX_FRAME_SIZE);
        for part in parts { out.extend_from_slice(part); }
        write_fixed(&out, a3, a4, a5)
    }
}

// upstream/include/ghostty/vt/paste.h :: GHOSTTY_API bool ghostty_paste_is_safe(const char* data, size_t len);
#[no_mangle]
pub extern "C" fn ghostty_paste_is_safe(a0: *const std::os::raw::c_char, a1: usize) -> bool {
    unsafe {
        input::paste::is_safe(slice_from_raw(a0 as *const u8, a1))
    }
}

// upstream/include/ghostty/vt/render.h :: GHOSTTY_API GhosttyResult ghostty_render_state_begin_update(GhosttyRenderState state, GhosttyTerminal terminal);
#[no_mangle]
pub extern "C" fn ghostty_render_state_begin_update(a0: *mut std::ffi::c_void, a1: *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/render.h :: GHOSTTY_API GhosttyResult ghostty_render_state_clean(GhosttyRenderState state);
#[no_mangle]
pub extern "C" fn ghostty_render_state_clean(a0: *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/render.h :: GHOSTTY_API GhosttyResult ghostty_render_state_end_update(GhosttyRenderState state);
#[no_mangle]
pub extern "C" fn ghostty_render_state_end_update(a0: *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/render.h :: GHOSTTY_API void ghostty_render_state_free(GhosttyRenderState state);
#[no_mangle]
pub extern "C" fn ghostty_render_state_free(a0: *mut std::ffi::c_void) -> () {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/render.h :: GHOSTTY_API GhosttyResult ghostty_render_state_get(GhosttyRenderState state, GhosttyRenderStateData data, void* out);
#[no_mangle]
pub extern "C" fn ghostty_render_state_get(a0: *mut std::ffi::c_void, a1: std::ffi::c_int, a2: *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/render.h :: GHOSTTY_API GhosttyResult ghostty_render_state_get_multi( GhosttyRenderState state, size_t count, const GhosttyRenderStateData* keys, void** values, size_t* out_written);
#[no_mangle]
pub extern "C" fn ghostty_render_state_get_multi(a0: *mut std::ffi::c_void, a1: usize, a2: *const std::ffi::c_int, a3: *mut *mut std::ffi::c_void, a4: *mut usize) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/render.h :: GHOSTTY_API GhosttyResult ghostty_render_state_image_get( GhosttyRenderStateImageIterator iterator, GhosttyRenderStateImageData data, void* out);
#[no_mangle]
pub extern "C" fn ghostty_render_state_image_get(a0: *mut std::ffi::c_void, a1: std::ffi::c_int, a2: *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/render.h :: GHOSTTY_API GhosttyResult ghostty_render_state_image_get_multi( GhosttyRenderStateImageIterator iterator, size_t count, const GhosttyRenderStateImageData* keys, void** values, size_t* out_written);
#[no_mangle]
pub extern "C" fn ghostty_render_state_image_get_multi(a0: *mut std::ffi::c_void, a1: usize, a2: *const std::ffi::c_int, a3: *mut *mut std::ffi::c_void, a4: *mut usize) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/render.h :: GHOSTTY_API void ghostty_render_state_image_iterator_free( GhosttyRenderStateImageIterator iterator);
#[no_mangle]
pub extern "C" fn ghostty_render_state_image_iterator_free(a0: *mut std::ffi::c_void) -> () {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/render.h :: GHOSTTY_API GhosttyResult ghostty_render_state_image_iterator_new( const GhosttyAllocator* allocator, GhosttyRenderStateImageIterator* out_iterator);
#[no_mangle]
pub extern "C" fn ghostty_render_state_image_iterator_new(a0: *const GhosttyAllocator, a1: *mut *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/render.h :: GHOSTTY_API bool ghostty_render_state_image_iterator_next( GhosttyRenderStateImageIterator iterator);
#[no_mangle]
pub extern "C" fn ghostty_render_state_image_iterator_next(a0: *mut std::ffi::c_void) -> bool {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/render.h :: GHOSTTY_API GhosttyResult ghostty_render_state_new(const GhosttyAllocator* allocator, GhosttyRenderState* state);
#[no_mangle]
pub extern "C" fn ghostty_render_state_new(a0: *const GhosttyAllocator, a1: *mut *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/render.h :: GHOSTTY_API void ghostty_render_state_row_cells_free(GhosttyRenderStateRowCells cells);
#[no_mangle]
pub extern "C" fn ghostty_render_state_row_cells_free(a0: *mut std::ffi::c_void) -> () {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/render.h :: GHOSTTY_API GhosttyResult ghostty_render_state_row_cells_get( GhosttyRenderStateRowCells cells, GhosttyRenderStateRowCellsData data, void* out);
#[no_mangle]
pub extern "C" fn ghostty_render_state_row_cells_get(a0: *mut std::ffi::c_void, a1: std::ffi::c_int, a2: *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/render.h :: GHOSTTY_API GhosttyResult ghostty_render_state_row_cells_get_multi( GhosttyRenderStateRowCells cells, size_t count, const GhosttyRenderStateRowCellsData* keys, void** values, size_t* out_written);
#[no_mangle]
pub extern "C" fn ghostty_render_state_row_cells_get_multi(a0: *mut std::ffi::c_void, a1: usize, a2: *const std::ffi::c_int, a3: *mut *mut std::ffi::c_void, a4: *mut usize) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/render.h :: GHOSTTY_API GhosttyResult ghostty_render_state_row_cells_new( const GhosttyAllocator* allocator, GhosttyRenderStateRowCells* out_cells);
#[no_mangle]
pub extern "C" fn ghostty_render_state_row_cells_new(a0: *const GhosttyAllocator, a1: *mut *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/render.h :: GHOSTTY_API bool ghostty_render_state_row_cells_next(GhosttyRenderStateRowCells cells);
#[no_mangle]
pub extern "C" fn ghostty_render_state_row_cells_next(a0: *mut std::ffi::c_void) -> bool {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/render.h :: GHOSTTY_API GhosttyResult ghostty_render_state_row_cells_select( GhosttyRenderStateRowCells cells, uint16_t x);
#[no_mangle]
pub extern "C" fn ghostty_render_state_row_cells_select(a0: *mut std::ffi::c_void, a1: u16) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/render.h :: GHOSTTY_API GhosttyResult ghostty_render_state_row_get( GhosttyRenderStateRowIterator iterator, GhosttyRenderStateRowData data, void* out);
#[no_mangle]
pub extern "C" fn ghostty_render_state_row_get(a0: *mut std::ffi::c_void, a1: std::ffi::c_int, a2: *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/render.h :: GHOSTTY_API GhosttyResult ghostty_render_state_row_get_multi( GhosttyRenderStateRowIterator iterator, size_t count, const GhosttyRenderStateRowData* keys, void** values, size_t* out_written);
#[no_mangle]
pub extern "C" fn ghostty_render_state_row_get_multi(a0: *mut std::ffi::c_void, a1: usize, a2: *const std::ffi::c_int, a3: *mut *mut std::ffi::c_void, a4: *mut usize) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/render.h :: GHOSTTY_API void ghostty_render_state_row_iterator_free(GhosttyRenderStateRowIterator iterator);
#[no_mangle]
pub extern "C" fn ghostty_render_state_row_iterator_free(a0: *mut std::ffi::c_void) -> () {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/render.h :: GHOSTTY_API GhosttyResult ghostty_render_state_row_iterator_new( const GhosttyAllocator* allocator, GhosttyRenderStateRowIterator* out_iterator);
#[no_mangle]
pub extern "C" fn ghostty_render_state_row_iterator_new(a0: *const GhosttyAllocator, a1: *mut *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/render.h :: GHOSTTY_API bool ghostty_render_state_row_iterator_next(GhosttyRenderStateRowIterator iterator);
#[no_mangle]
pub extern "C" fn ghostty_render_state_row_iterator_next(a0: *mut std::ffi::c_void) -> bool {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/render.h :: GHOSTTY_API bool ghostty_render_state_row_iterator_next_dirty( GhosttyRenderStateRowIterator iterator, uint16_t* out_y);
#[no_mangle]
pub extern "C" fn ghostty_render_state_row_iterator_next_dirty(a0: *mut std::ffi::c_void, a1: *mut u16) -> bool {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/render.h :: GHOSTTY_API GhosttyResult ghostty_render_state_row_set( GhosttyRenderStateRowIterator iterator, GhosttyRenderStateRowOption option, const void* value);
#[no_mangle]
pub extern "C" fn ghostty_render_state_row_set(a0: *mut std::ffi::c_void, a1: std::ffi::c_int, a2: *const std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/render.h :: GHOSTTY_API GhosttyResult ghostty_render_state_set(GhosttyRenderState state, GhosttyRenderStateOption option, const void* value);
#[no_mangle]
pub extern "C" fn ghostty_render_state_set(a0: *mut std::ffi::c_void, a1: std::ffi::c_int, a2: *const std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/render.h :: GHOSTTY_API GhosttyResult ghostty_render_state_update(GhosttyRenderState state, GhosttyTerminal terminal);
#[no_mangle]
pub extern "C" fn ghostty_render_state_update(a0: *mut std::ffi::c_void, a1: *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/screen.h :: GHOSTTY_API GhosttyResult ghostty_row_get(GhosttyRow row, GhosttyRowData data, void *out);
#[no_mangle]
pub extern "C" fn ghostty_row_get(a0: u64, a1: std::ffi::c_int, a2: *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/screen.h :: GHOSTTY_API GhosttyResult ghostty_row_get_multi(GhosttyRow row, size_t count, const GhosttyRowData* keys, void** values, size_t* out_written);
#[no_mangle]
pub extern "C" fn ghostty_row_get_multi(a0: u64, a1: usize, a2: *const std::ffi::c_int, a3: *mut *mut std::ffi::c_void, a4: *mut usize) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/search.h :: GHOSTTY_API GhosttyResult ghostty_search_feed(GhosttySearch search);
#[no_mangle]
pub extern "C" fn ghostty_search_feed(a0: *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/search.h :: GHOSTTY_API void ghostty_search_free(GhosttySearch search);
#[no_mangle]
pub extern "C" fn ghostty_search_free(a0: *mut std::ffi::c_void) -> () {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/search.h :: GHOSTTY_API GhosttyResult ghostty_search_get( GhosttySearch search, GhosttySearchData data, void* value);
#[no_mangle]
pub extern "C" fn ghostty_search_get(a0: *mut std::ffi::c_void, a1: std::ffi::c_int, a2: *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/search.h :: GHOSTTY_API GhosttyResult ghostty_search_get_multi( GhosttySearch search, size_t count, const GhosttySearchData* keys, void** values, size_t* out_written);
#[no_mangle]
pub extern "C" fn ghostty_search_get_multi(a0: *mut std::ffi::c_void, a1: usize, a2: *const std::ffi::c_int, a3: *mut *mut std::ffi::c_void, a4: *mut usize) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/search.h :: GHOSTTY_API GhosttyResult ghostty_search_new( const GhosttyAllocator* allocator, GhosttySearch* out_search, GhosttyTerminal terminal);
#[no_mangle]
pub extern "C" fn ghostty_search_new(a0: *const GhosttyAllocator, a1: *mut *mut std::ffi::c_void, a2: *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/search.h :: GHOSTTY_API GhosttyResult ghostty_search_run(GhosttySearch search);
#[no_mangle]
pub extern "C" fn ghostty_search_run(a0: *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/search.h :: GHOSTTY_API GhosttyResult ghostty_search_select_next(GhosttySearch search);
#[no_mangle]
pub extern "C" fn ghostty_search_select_next(a0: *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/search.h :: GHOSTTY_API GhosttyResult ghostty_search_select_prev(GhosttySearch search);
#[no_mangle]
pub extern "C" fn ghostty_search_select_prev(a0: *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/search.h :: GHOSTTY_API GhosttyResult ghostty_search_set( GhosttySearch search, GhosttySearchOption option, const void* value);
#[no_mangle]
pub extern "C" fn ghostty_search_set(a0: *mut std::ffi::c_void, a1: std::ffi::c_int, a2: *const std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/search.h :: GHOSTTY_API GhosttyResult ghostty_search_tick( GhosttySearch search, GhosttySearchStatus* out_status);
#[no_mangle]
pub extern "C" fn ghostty_search_tick(a0: *mut std::ffi::c_void, a1: *mut std::ffi::c_int) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/selection.h :: GHOSTTY_API GhosttyResult ghostty_selection_gesture_event( GhosttySelectionGesture gesture, GhosttyTerminal terminal, GhosttySelectionGestureEvent event, GhosttySelection* out_selection);
#[no_mangle]
pub extern "C" fn ghostty_selection_gesture_event(a0: *mut std::ffi::c_void, a1: *mut std::ffi::c_void, a2: *mut std::ffi::c_void, a3: *mut GhosttySelection) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/selection.h :: GHOSTTY_API void ghostty_selection_gesture_event_free( GhosttySelectionGestureEvent event);
#[no_mangle]
pub extern "C" fn ghostty_selection_gesture_event_free(a0: *mut std::ffi::c_void) -> () {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/selection.h :: GHOSTTY_API GhosttyResult ghostty_selection_gesture_event_new( const GhosttyAllocator* allocator, GhosttySelectionGestureEvent* out_event, GhosttySelectionGestureEventType type);
#[no_mangle]
pub extern "C" fn ghostty_selection_gesture_event_new(a0: *const GhosttyAllocator, a1: *mut *mut std::ffi::c_void, a2: std::ffi::c_int) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/selection.h :: GHOSTTY_API GhosttyResult ghostty_selection_gesture_event_set( GhosttySelectionGestureEvent event, GhosttySelectionGestureEventOption option, const void* value);
#[no_mangle]
pub extern "C" fn ghostty_selection_gesture_event_set(a0: *mut std::ffi::c_void, a1: std::ffi::c_int, a2: *const std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/selection.h :: GHOSTTY_API void ghostty_selection_gesture_free( GhosttySelectionGesture gesture, GhosttyTerminal terminal);
#[no_mangle]
pub extern "C" fn ghostty_selection_gesture_free(a0: *mut std::ffi::c_void, a1: *mut std::ffi::c_void) -> () {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/selection.h :: GHOSTTY_API GhosttyResult ghostty_selection_gesture_get( GhosttySelectionGesture gesture, GhosttyTerminal terminal, GhosttySelectionGestureData data, void* value);
#[no_mangle]
pub extern "C" fn ghostty_selection_gesture_get(a0: *mut std::ffi::c_void, a1: *mut std::ffi::c_void, a2: std::ffi::c_int, a3: *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/selection.h :: GHOSTTY_API GhosttyResult ghostty_selection_gesture_get_multi( GhosttySelectionGesture gesture, GhosttyTerminal terminal, size_t count, const GhosttySelectionGestureData* keys, void** values, size_t* out_written);
#[no_mangle]
pub extern "C" fn ghostty_selection_gesture_get_multi(a0: *mut std::ffi::c_void, a1: *mut std::ffi::c_void, a2: usize, a3: *const std::ffi::c_int, a4: *mut *mut std::ffi::c_void, a5: *mut usize) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/selection.h :: GHOSTTY_API GhosttyResult ghostty_selection_gesture_new( const GhosttyAllocator* allocator, GhosttySelectionGesture* out_gesture);
#[no_mangle]
pub extern "C" fn ghostty_selection_gesture_new(a0: *const GhosttyAllocator, a1: *mut *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/selection.h :: GHOSTTY_API void ghostty_selection_gesture_reset( GhosttySelectionGesture gesture, GhosttyTerminal terminal);
#[no_mangle]
pub extern "C" fn ghostty_selection_gesture_reset(a0: *mut std::ffi::c_void, a1: *mut std::ffi::c_void) -> () {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/sgr.h :: GHOSTTY_API GhosttySgrAttributeTag ghostty_sgr_attribute_tag( const GhosttySgrAttribute* attr);
#[no_mangle]
pub extern "C" fn ghostty_sgr_attribute_tag(a0: *const GhosttySgrAttribute) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/sgr.h :: GHOSTTY_API GhosttySgrAttributeValue* ghostty_sgr_attribute_value( GhosttySgrAttribute* attr);
#[no_mangle]
pub extern "C" fn ghostty_sgr_attribute_value(a0: *mut GhosttySgrAttribute) -> *mut std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/sgr.h :: GHOSTTY_API void ghostty_sgr_free(GhosttySgrParser parser);
#[no_mangle]
pub extern "C" fn ghostty_sgr_free(a0: *mut std::ffi::c_void) -> () {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/sgr.h :: GHOSTTY_API GhosttyResult ghostty_sgr_new(const GhosttyAllocator* allocator, GhosttySgrParser* parser);
#[no_mangle]
pub extern "C" fn ghostty_sgr_new(a0: *const GhosttyAllocator, a1: *mut *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/sgr.h :: GHOSTTY_API bool ghostty_sgr_next(GhosttySgrParser parser, GhosttySgrAttribute* attr);
#[no_mangle]
pub extern "C" fn ghostty_sgr_next(a0: *mut std::ffi::c_void, a1: *mut GhosttySgrAttribute) -> bool {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/sgr.h :: GHOSTTY_API void ghostty_sgr_reset(GhosttySgrParser parser);
#[no_mangle]
pub extern "C" fn ghostty_sgr_reset(a0: *mut std::ffi::c_void) -> () {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/sgr.h :: GHOSTTY_API GhosttyResult ghostty_sgr_set_params(GhosttySgrParser parser, const uint16_t* params, const char* separators, size_t len);
#[no_mangle]
pub extern "C" fn ghostty_sgr_set_params(a0: *mut std::ffi::c_void, a1: *const u16, a2: *const std::os::raw::c_char, a3: usize) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/sgr.h :: GHOSTTY_API size_t ghostty_sgr_unknown_full(GhosttySgrUnknown unknown, const uint16_t** ptr);
#[no_mangle]
pub extern "C" fn ghostty_sgr_unknown_full(a0: GhosttySgrUnknown, a1: *const *const u16) -> usize {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/sgr.h :: GHOSTTY_API size_t ghostty_sgr_unknown_partial(GhosttySgrUnknown unknown, const uint16_t** ptr);
#[no_mangle]
pub extern "C" fn ghostty_sgr_unknown_partial(a0: GhosttySgrUnknown, a1: *const *const u16) -> usize {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/size_report.h :: GHOSTTY_API GhosttyResult ghostty_size_report_encode( GhosttySizeReportStyle style, const GhosttySizeReportSize* size, uint8_t* buf, size_t buf_len, size_t* out_written);
#[no_mangle]
pub extern "C" fn ghostty_size_report_encode(a0: std::ffi::c_int, a1: *const GhosttySizeReportSize, a2: *mut u8, a3: usize, a4: *mut usize) -> std::ffi::c_int {
    unsafe {
        if a1.is_null() { return result::INVALID_VALUE; }
        let style = match a0 {
            0 => phantom_vt::terminal::size_report::Style::Mode2048,
            1 => phantom_vt::terminal::size_report::Style::Csi14T,
            2 => phantom_vt::terminal::size_report::Style::Csi16T,
            3 => phantom_vt::terminal::size_report::Style::Csi18T,
            4 => phantom_vt::terminal::size_report::Style::Csi19T,
            _ => return result::INVALID_VALUE,
        };
        let size = phantom_vt::terminal::size_report::Size {
            rows: (*a1).rows, columns: (*a1).columns,
            cell_width: (*a1).cell_width, cell_height: (*a1).cell_height,
        };
        let bytes = phantom_vt::terminal::size_report::encode(style, size);
        write_fixed(bytes.as_bytes(), a2, a3, a4)
    }
}

// upstream/include/ghostty/vt/types.h :: \ }()) ((type){ .size = sizeof(type) }) GHOSTTY_API void ghostty_sized_init(void* ptr, size_t size);
#[no_mangle]
pub extern "C" fn ghostty_sized_init(a0: *mut std::ffi::c_void, a1: usize) -> () {
    unsafe {
        if a0.is_null() { return; }
        *(a0 as *mut usize) = a1;
    }
}

// upstream/include/ghostty/vt/snapshot.h :: GHOSTTY_API GhosttyResult ghostty_snapshot_decoder_decode( GhosttySnapshotDecoder decoder, GhosttyTerminal* terminal);
#[no_mangle]
pub extern "C" fn ghostty_snapshot_decoder_decode(a0: *mut std::ffi::c_void, a1: *mut *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/snapshot.h :: GHOSTTY_API void ghostty_snapshot_decoder_free(GhosttySnapshotDecoder decoder);
#[no_mangle]
pub extern "C" fn ghostty_snapshot_decoder_free(a0: *mut std::ffi::c_void) -> () {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/snapshot.h :: GHOSTTY_API GhosttyResult ghostty_snapshot_decoder_get( GhosttySnapshotDecoder decoder, GhosttySnapshotDecoderData data, void* out);
#[no_mangle]
pub extern "C" fn ghostty_snapshot_decoder_get(a0: *mut std::ffi::c_void, a1: std::ffi::c_int, a2: *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/snapshot.h :: GHOSTTY_API GhosttyResult ghostty_snapshot_decoder_get_multi( GhosttySnapshotDecoder decoder, size_t count, const GhosttySnapshotDecoderData* keys, void** values, size_t* out_written);
#[no_mangle]
pub extern "C" fn ghostty_snapshot_decoder_get_multi(a0: *mut std::ffi::c_void, a1: usize, a2: *const std::ffi::c_int, a3: *mut *mut std::ffi::c_void, a4: *mut usize) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/snapshot.h :: GHOSTTY_API GhosttyResult ghostty_snapshot_decoder_new( const GhosttyAllocator* allocator, GhosttySnapshotDecoder* decoder, GhosttyReader reader);
#[no_mangle]
pub extern "C" fn ghostty_snapshot_decoder_new(a0: *const GhosttyAllocator, a1: *mut *mut std::ffi::c_void, a2: GhosttyReader) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/snapshot.h :: GHOSTTY_API GhosttyResult ghostty_snapshot_decoder_new_buf( const GhosttyAllocator* allocator, GhosttySnapshotDecoder* decoder, const uint8_t* ptr, size_t len);
#[no_mangle]
pub extern "C" fn ghostty_snapshot_decoder_new_buf(a0: *const GhosttyAllocator, a1: *mut *mut std::ffi::c_void, a2: *const u8, a3: usize) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/snapshot.h :: GHOSTTY_API GhosttyResult ghostty_snapshot_decoder_next( GhosttySnapshotDecoder decoder);
#[no_mangle]
pub extern "C" fn ghostty_snapshot_decoder_next(a0: *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/snapshot.h :: GHOSTTY_API GhosttyResult ghostty_snapshot_decoder_ready( GhosttySnapshotDecoder decoder, GhosttyTerminal* terminal);
#[no_mangle]
pub extern "C" fn ghostty_snapshot_decoder_ready(a0: *mut std::ffi::c_void, a1: *mut *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/snapshot.h :: GHOSTTY_API GhosttyResult ghostty_snapshot_decoder_set( GhosttySnapshotDecoder decoder, GhosttySnapshotDecoderOption option, const void* value);
#[no_mangle]
pub extern "C" fn ghostty_snapshot_decoder_set(a0: *mut std::ffi::c_void, a1: std::ffi::c_int, a2: *const std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/snapshot.h :: GHOSTTY_API GhosttyResult ghostty_snapshot_encode(GhosttyTerminal terminal, GhosttyWriter writer);
#[no_mangle]
pub extern "C" fn ghostty_snapshot_encode(a0: *mut std::ffi::c_void, a1: GhosttyWriter) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/snapshot.h :: GHOSTTY_API GhosttyResult ghostty_snapshot_encode_alloc( GhosttyTerminal terminal, const GhosttyAllocator* allocator, uint8_t** out_ptr, size_t* out_len);
#[no_mangle]
pub extern "C" fn ghostty_snapshot_encode_alloc(a0: *mut std::ffi::c_void, a1: *const GhosttyAllocator, a2: *mut *mut u8, a3: *mut usize) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/snapshot.h :: GHOSTTY_API GhosttyResult ghostty_snapshot_encode_buf( GhosttyTerminal terminal, uint8_t* buf, size_t buf_len, size_t* out_written);
#[no_mangle]
pub extern "C" fn ghostty_snapshot_encode_buf(a0: *mut std::ffi::c_void, a1: *mut u8, a2: usize, a3: *mut usize) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/style.h :: GHOSTTY_API void ghostty_style_default(GhosttyStyle* style);
#[no_mangle]
pub extern "C" fn ghostty_style_default(a0: *mut GhosttyStyle) -> () {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/style.h :: GHOSTTY_API bool ghostty_style_is_default(const GhosttyStyle* style);
#[no_mangle]
pub extern "C" fn ghostty_style_is_default(a0: *const GhosttyStyle) -> bool {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/sys.h :: GHOSTTY_API void ghostty_sys_log_stderr(void* userdata, GhosttySysLogLevel level, const uint8_t* scope, size_t scope_len, const uint8_t* message, size_t message_len);
#[no_mangle]
pub extern "C" fn ghostty_sys_log_stderr(a0: *mut std::ffi::c_void, a1: std::ffi::c_int, a2: *const u8, a3: usize, a4: *const u8, a5: usize) -> () {
    unsafe {
        let scope = std::str::from_utf8(slice_from_raw(a2, a3)).unwrap_or("");
        let message = std::str::from_utf8(slice_from_raw(a4, a5)).unwrap_or("");
        eprintln!("[ghostty:{}] {}", scope, message);
    }
}

// upstream/include/ghostty/vt/sys.h :: GHOSTTY_API GhosttyResult ghostty_sys_set(GhosttySysOption option, const void* value);
#[no_mangle]
pub extern "C" fn ghostty_sys_set(a0: std::ffi::c_int, a1: *const std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/terminal.h :: GHOSTTY_API GhosttyResult ghostty_terminal_compress( GhosttyTerminal terminal, GhosttyTerminalCompressionMode mode, GhosttyTerminalCompressionResult* out_result);
#[no_mangle]
pub extern "C" fn ghostty_terminal_compress(a0: *mut std::ffi::c_void, a1: std::ffi::c_int, a2: *mut GhosttyTerminalCompressionResult) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/terminal.h :: GHOSTTY_API GhosttyResult ghostty_terminal_compression_activity( GhosttyTerminal terminal, uint64_t* out_activity);
#[no_mangle]
pub extern "C" fn ghostty_terminal_compression_activity(a0: *mut std::ffi::c_void, a1: *mut u64) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/terminal.h :: GHOSTTY_API GhosttyResult ghostty_terminal_continuation_alloc( GhosttyTerminal terminal, const GhosttyAllocator* allocator, uint8_t** out_ptr, size_t* out_len);
#[no_mangle]
pub extern "C" fn ghostty_terminal_continuation_alloc(a0: *mut std::ffi::c_void, a1: *const GhosttyAllocator, a2: *mut *mut u8, a3: *mut usize) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/terminal.h :: GHOSTTY_API GhosttyResult ghostty_terminal_continuation_buf( GhosttyTerminal terminal, uint8_t* buf, size_t buf_len, size_t* out_written);
#[no_mangle]
pub extern "C" fn ghostty_terminal_continuation_buf(a0: *mut std::ffi::c_void, a1: *mut u8, a2: usize, a3: *mut usize) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/terminal.h :: GHOSTTY_API GhosttyResult ghostty_terminal_continuation_write( GhosttyTerminal terminal, GhosttyWriter writer);
#[no_mangle]
pub extern "C" fn ghostty_terminal_continuation_write(a0: *mut std::ffi::c_void, a1: GhosttyWriter) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/terminal.h :: GHOSTTY_API void ghostty_terminal_free(GhosttyTerminal terminal);
#[no_mangle]
pub extern "C" fn ghostty_terminal_free(a0: *mut std::ffi::c_void) -> () {
    unsafe {
        if a0.is_null() { return; }
        let wrapper = &*(a0 as *const GhosttyTerminalImpl);
        let raw = a0 as *mut u8;
        let (len, align_exp) = (wrapper.alloc_len, wrapper.align_exp);
        std::ptr::drop_in_place(a0 as *mut GhosttyTerminalImpl);
        capi_free_layout(wrapper.allocator, raw, len, align_exp);
    }
}

// upstream/include/ghostty/vt/terminal.h :: GHOSTTY_API GhosttyResult ghostty_terminal_get(GhosttyTerminal terminal, GhosttyTerminalData data, void *out);
#[no_mangle]
pub extern "C" fn ghostty_terminal_get(a0: *mut std::ffi::c_void, a1: std::ffi::c_int, a2: *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/terminal.h :: GHOSTTY_API GhosttyResult ghostty_terminal_get_multi(GhosttyTerminal terminal, size_t count, const GhosttyTerminalData* keys, void** values, size_t* out_written);
#[no_mangle]
pub extern "C" fn ghostty_terminal_get_multi(a0: *mut std::ffi::c_void, a1: usize, a2: *const std::ffi::c_int, a3: *mut *mut std::ffi::c_void, a4: *mut usize) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/terminal.h :: GHOSTTY_API GhosttyResult ghostty_terminal_grid_ref(GhosttyTerminal terminal, GhosttyPoint point, GhosttyGridRef *out_ref);
#[no_mangle]
pub extern "C" fn ghostty_terminal_grid_ref(a0: *mut std::ffi::c_void, a1: GhosttyPoint, a2: *mut GhosttyGridRef) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/terminal.h :: GHOSTTY_API GhosttyResult ghostty_terminal_grid_ref_track( GhosttyTerminal terminal, GhosttyPoint point, GhosttyTrackedGridRef *out_ref);
#[no_mangle]
pub extern "C" fn ghostty_terminal_grid_ref_track(a0: *mut std::ffi::c_void, a1: GhosttyPoint, a2: *mut *mut std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/terminal.h :: GHOSTTY_API GhosttyResult ghostty_terminal_new(const GhosttyAllocator* allocator, GhosttyTerminal* terminal, uint16_t cols, uint16_t rows);
#[no_mangle]
pub extern "C" fn ghostty_terminal_new(a0: *const GhosttyAllocator, a1: *mut *mut std::ffi::c_void, a2: u16, a3: u16) -> std::ffi::c_int {
    // Upstream `src/terminal/c/terminal.zig:1010-1064`: validate the out slot,
    // reject zero dimensions inside Terminal.init, allocate the wrapper through
    // the embedder allocator, then apply the libghostty-vt shell-redraw default.
    unsafe {
        if a1.is_null() {
            return result::INVALID_VALUE;
        }
        *a1 = ptr::null_mut();

        let opts = phantom_vt::terminal::Options {
            cols: a2,
            rows: a3,
            ..Default::default()
        };
        let mut terminal = match phantom_vt::terminal::Terminal::init(opts) {
            Ok(t) => t,
            Err(phantom_vt::terminal::Error::InvalidValue) => return result::INVALID_VALUE,
            Err(_) => return result::OUT_OF_MEMORY,
        };
        terminal.flags.shell_redraws_prompt =
            phantom_vt::stream::osc_semantic_prompt::Redraw::False;

        let layout = std::alloc::Layout::new::<GhosttyTerminalImpl>();
        let align_exp = layout.align().trailing_zeros() as u8;
        let raw = capi_alloc_layout(a0, layout.size(), align_exp);
        if raw.is_null() {
            return result::OUT_OF_MEMORY;
        }
        let handle = raw as *mut GhosttyTerminalImpl;
        ptr::write(handle, GhosttyTerminalImpl {
            terminal,
            vt_parser: std::cell::RefCell::new(VtParserState::default()),
            allocator: a0,
            alloc_len: layout.size(),
            align_exp,
        });
        *a1 = handle as *mut c_void;
        result::SUCCESS
    }
}

// upstream/include/ghostty/vt/paste.h :: GHOSTTY_API GhosttyResult ghostty_terminal_paste( GhosttyTerminal terminal, const GhosttyPaste* paste, bool* out_pasted);
#[no_mangle]
pub extern "C" fn ghostty_terminal_paste(a0: *mut std::ffi::c_void, a1: *const GhosttyPaste, a2: *mut bool) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/terminal.h :: GHOSTTY_API GhosttyResult ghostty_terminal_point_from_grid_ref( GhosttyTerminal terminal, const GhosttyGridRef *ref, GhosttyPointTag tag, GhosttyPointCoordinate *out);
#[no_mangle]
pub extern "C" fn ghostty_terminal_point_from_grid_ref(a0: *mut std::ffi::c_void, a1: *const GhosttyGridRef, a2: std::ffi::c_int, a3: *mut std::ffi::c_int) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/terminal.h :: GHOSTTY_API void ghostty_terminal_reset(GhosttyTerminal terminal);
#[no_mangle]
pub extern "C" fn ghostty_terminal_reset(a0: *mut std::ffi::c_void) -> () {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/terminal.h :: GHOSTTY_API GhosttyResult ghostty_terminal_resize(GhosttyTerminal terminal, uint16_t cols, uint16_t rows, uint32_t cell_width_px, uint32_t cell_height_px);
#[no_mangle]
pub extern "C" fn ghostty_terminal_resize(a0: *mut std::ffi::c_void, a1: u16, a2: u16, a3: u32, a4: u32) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/terminal.h :: GHOSTTY_API GhosttyResult ghostty_terminal_scroll_viewport( GhosttyTerminal terminal, GhosttyTerminalScrollViewport behavior);
#[no_mangle]
pub extern "C" fn ghostty_terminal_scroll_viewport(a0: *mut std::ffi::c_void, a1: std::ffi::c_int) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/selection.h :: GHOSTTY_API GhosttyResult ghostty_terminal_select_all( GhosttyTerminal terminal, GhosttySelection* out_selection);
#[no_mangle]
pub extern "C" fn ghostty_terminal_select_all(a0: *mut std::ffi::c_void, a1: *mut GhosttySelection) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/selection.h :: GHOSTTY_API GhosttyResult ghostty_terminal_select_line( GhosttyTerminal terminal, const GhosttyTerminalSelectLineOptions* options, GhosttySelection* out_selection);
#[no_mangle]
pub extern "C" fn ghostty_terminal_select_line(a0: *mut std::ffi::c_void, a1: *const std::ffi::c_int, a2: *mut GhosttySelection) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/selection.h :: GHOSTTY_API GhosttyResult ghostty_terminal_select_output( GhosttyTerminal terminal, const GhosttyGridRef* ref, GhosttySelection* out_selection);
#[no_mangle]
pub extern "C" fn ghostty_terminal_select_output(a0: *mut std::ffi::c_void, a1: *const GhosttyGridRef, a2: *mut GhosttySelection) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/selection.h :: GHOSTTY_API GhosttyResult ghostty_terminal_select_word( GhosttyTerminal terminal, const GhosttyTerminalSelectWordOptions* options, GhosttySelection* out_selection);
#[no_mangle]
pub extern "C" fn ghostty_terminal_select_word(a0: *mut std::ffi::c_void, a1: *const std::ffi::c_int, a2: *mut GhosttySelection) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/selection.h :: GHOSTTY_API GhosttyResult ghostty_terminal_select_word_between( GhosttyTerminal terminal, const GhosttyTerminalSelectWordBetweenOptions* options, GhosttySelection* out_selection);
#[no_mangle]
pub extern "C" fn ghostty_terminal_select_word_between(a0: *mut std::ffi::c_void, a1: *const std::ffi::c_int, a2: *mut GhosttySelection) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/selection.h :: GHOSTTY_API GhosttyResult ghostty_terminal_selection_adjust( GhosttyTerminal terminal, GhosttySelection* selection, GhosttySelectionAdjust adjustment);
#[no_mangle]
pub extern "C" fn ghostty_terminal_selection_adjust(a0: *mut std::ffi::c_void, a1: *mut GhosttySelection, a2: std::ffi::c_int) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/selection.h :: GHOSTTY_API GhosttyResult ghostty_terminal_selection_contains( GhosttyTerminal terminal, const GhosttySelection* selection, GhosttyPoint point, bool* out_contains);
#[no_mangle]
pub extern "C" fn ghostty_terminal_selection_contains(a0: *mut std::ffi::c_void, a1: *const GhosttySelection, a2: GhosttyPoint, a3: *mut bool) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/selection.h :: GHOSTTY_API GhosttyResult ghostty_terminal_selection_equal( GhosttyTerminal terminal, const GhosttySelection* a, const GhosttySelection* b, bool* out_equal);
#[no_mangle]
pub extern "C" fn ghostty_terminal_selection_equal(a0: *mut std::ffi::c_void, a1: *const GhosttySelection, a2: *const GhosttySelection, a3: *mut bool) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/selection.h :: GHOSTTY_API GhosttyResult ghostty_terminal_selection_order( GhosttyTerminal terminal, const GhosttySelection* selection, GhosttySelectionOrder* out_order);
#[no_mangle]
pub extern "C" fn ghostty_terminal_selection_order(a0: *mut std::ffi::c_void, a1: *const GhosttySelection, a2: *mut std::ffi::c_int) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/selection.h :: GHOSTTY_API GhosttyResult ghostty_terminal_selection_ordered( GhosttyTerminal terminal, const GhosttySelection* selection, GhosttySelectionOrder desired, GhosttySelection* out_selection);
#[no_mangle]
pub extern "C" fn ghostty_terminal_selection_ordered(a0: *mut std::ffi::c_void, a1: *const GhosttySelection, a2: std::ffi::c_int, a3: *mut GhosttySelection) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/terminal.h :: GHOSTTY_API GhosttyResult ghostty_terminal_set(GhosttyTerminal terminal, GhosttyTerminalOption option, const void* value);
#[no_mangle]
pub extern "C" fn ghostty_terminal_set(a0: *mut std::ffi::c_void, a1: std::ffi::c_int, a2: *const std::ffi::c_void) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/terminal.h :: GHOSTTY_API void ghostty_terminal_vt_write(GhosttyTerminal terminal, const uint8_t* data, size_t len);
#[no_mangle]
pub extern "C" fn ghostty_terminal_vt_write(a0: *mut std::ffi::c_void, a1: *const u8, a2: usize) -> () {
    // Upstream src/terminal/c/terminal.zig:1066-1074: a NULL terminal or
    // NULL data is a no-op; otherwise the bytes go to the wrapper's stream.
    if a0.is_null() || a1.is_null() || a2 == 0 {
        return;
    }
    unsafe {
        let wrapper = &mut *(a0 as *mut GhosttyTerminalImpl);
        let bytes = std::slice::from_raw_parts(a1, a2);

        // T-0177: move the persistent parser bytes out of the `RefCell` for
        // the duration of this call. The temporary stream owns them while the
        // handler borrows `wrapper.terminal`; no self-referential struct and
        // no change to the public C signature is needed. The `RefCell` borrow
        // is released before the bytes are fed and again before returning.
        let previous = std::mem::take(&mut *wrapper.vt_parser.borrow_mut());
        let mut stream = phantom_vt::stream::Stream {
            parser: previous.parser,
            handler: phantom_vt::stream::TerminalHandler::init(&mut wrapper.terminal),
            utf8decoder: previous.utf8decoder,
            continuation: previous.continuation,
        };
        // The C export returns void. The Rust handler propagates terminal
        // errors rather than carrying upstream's `semantic_failure` flag;
        // there is no diagnostic sink on this seam, so best-effort
        // continue-on-error is applied here.
        let _ = stream.write_slice(bytes);
        // Return the parser state to the opaque handle before the handler's
        // terminal borrow ends. Destructuring drops the handler, so the
        // `RefCell` is never borrowed while `stream` is alive.
        let phantom_vt::stream::Stream { parser, handler: _, utf8decoder, continuation } = stream;
        *wrapper.vt_parser.borrow_mut() = VtParserState { parser, utf8decoder, continuation };
    }
}

// upstream/include/ghostty/vt/terminal.h :: GHOSTTY_API GhosttyResult ghostty_terminal_vt_write_until( GhosttyTerminal terminal, const uint8_t* data, size_t len, uint32_t boundaries, GhosttyTerminalWriteStop* out);
#[no_mangle]
pub extern "C" fn ghostty_terminal_vt_write_until(a0: *mut std::ffi::c_void, a1: *const u8, a2: usize, a3: u32, a4: *mut GhosttyTerminalWriteStop) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/grid_ref_tracked.h :: extern "C" { GHOSTTY_API void ghostty_tracked_grid_ref_free(GhosttyTrackedGridRef ref);
#[no_mangle]
pub extern "C" fn ghostty_tracked_grid_ref_free(a0: *mut std::ffi::c_void) -> () {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/grid_ref_tracked.h :: GHOSTTY_API bool ghostty_tracked_grid_ref_has_value( GhosttyTrackedGridRef ref);
#[no_mangle]
pub extern "C" fn ghostty_tracked_grid_ref_has_value(a0: *mut std::ffi::c_void) -> bool {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/grid_ref_tracked.h :: GHOSTTY_API GhosttyResult ghostty_tracked_grid_ref_point( GhosttyTrackedGridRef ref, GhosttyPointTag tag, GhosttyPointCoordinate *out_point);
#[no_mangle]
pub extern "C" fn ghostty_tracked_grid_ref_point(a0: *mut std::ffi::c_void, a1: std::ffi::c_int, a2: *mut std::ffi::c_int) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/grid_ref_tracked.h :: GHOSTTY_API GhosttyResult ghostty_tracked_grid_ref_set( GhosttyTrackedGridRef ref, GhosttyTerminal terminal, GhosttyPoint point);
#[no_mangle]
pub extern "C" fn ghostty_tracked_grid_ref_set(a0: *mut std::ffi::c_void, a1: *mut std::ffi::c_void, a2: GhosttyPoint) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/grid_ref_tracked.h :: GHOSTTY_API GhosttyResult ghostty_tracked_grid_ref_snapshot( GhosttyTrackedGridRef ref, GhosttyGridRef *out_ref);
#[no_mangle]
pub extern "C" fn ghostty_tracked_grid_ref_snapshot(a0: *mut std::ffi::c_void, a1: *mut GhosttyGridRef) -> std::ffi::c_int {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/types.h :: GHOSTTY_API const char *ghostty_type_json(void);
#[no_mangle]
pub extern "C" fn ghostty_type_json() -> *const std::os::raw::c_char {
    todo!("DEFERRED: no backing Rust body in the T-0006 vt seam; see notes/abi/vt-symbols.md")
}

// upstream/include/ghostty/vt/unicode.h :: extern "C" { GHOSTTY_API uint8_t ghostty_unicode_codepoint_width(uint32_t cp);
#[no_mangle]
pub extern "C" fn ghostty_unicode_codepoint_width(a0: u32) -> u8 {
    phantom_vt::c::unicode::codepoint_width(a0)
}

// upstream/include/ghostty/vt/unicode.h :: GHOSTTY_API size_t ghostty_unicode_grapheme_width(const uint32_t *cps, size_t len, uint8_t *width);
#[no_mangle]
pub extern "C" fn ghostty_unicode_grapheme_width(a0: *const u32, a1: usize, a2: *mut u8) -> usize {
    unsafe {
        let cps = if a0.is_null() || a1 == 0 { None } else { Some(std::slice::from_raw_parts(a0, a1)) };
        phantom_vt::c::unicode::grapheme_width(cps, a1, if a2.is_null() { None } else { Some(&mut *a2) })
    }
}

// upstream/include/ghostty/vt/build_info.h :: GHOSTTY_API const char *ghostty_version(void);
#[no_mangle]
pub extern "C" fn ghostty_version() -> *const std::os::raw::c_char {
    // Rust strings are not NUL-terminated; C callers expect one.
    static VERSION: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    let bytes = VERSION.get_or_init(|| {
        let mut v = phantom_vt::c::build_info::version().as_bytes().to_vec();
        v.push(0);
        v
    });
    bytes.as_ptr() as *const c_char
}

// ---------------------------------------------------------------------------
// T-0171: live-handle wiring checks (not upstream Zig test blocks)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod terminal_new_tests {
    use super::*;

    #[test]
    fn terminal_new_rejects_null_out_slot() {
        let rc = ghostty_terminal_new(ptr::null(), ptr::null_mut(), 80, 24);
        assert_eq!(result::INVALID_VALUE, rc);
    }

    #[test]
    fn terminal_new_rejects_zero_dimensions() {
        let mut handle: *mut c_void = ptr::null_mut();
        let rc = ghostty_terminal_new(ptr::null(), &mut handle, 0, 24);
        assert_eq!(result::INVALID_VALUE, rc);
        assert!(handle.is_null());
        let rc = ghostty_terminal_new(ptr::null(), &mut handle, 80, 0);
        assert_eq!(result::INVALID_VALUE, rc);
        assert!(handle.is_null());
    }

    #[test]
    fn terminal_new_wires_live_terminal() {
        let mut handle: *mut c_void = ptr::null_mut();
        let rc = ghostty_terminal_new(ptr::null(), &mut handle, 80, 24);
        assert_eq!(result::SUCCESS, rc);
        assert!(!handle.is_null());
        unsafe {
            let wrapper = &*(handle as *const GhosttyTerminalImpl);
            assert_eq!(80, wrapper.terminal.cols);
            assert_eq!(24, wrapper.terminal.rows);
            assert_eq!(
                phantom_vt::stream::osc_semantic_prompt::Redraw::False,
                wrapper.terminal.flags.shell_redraws_prompt
            );
            assert!(wrapper.terminal.screens.activeScreen().is_some());
            assert_eq!(phantom_vt::terminal::ScreenKey::Primary, wrapper.terminal.screens.active_key);

            // `ghostty_terminal_free` is a live-handle card; release here so
            // the test does not leak the custom-allocation block.
            let raw = handle as *mut u8;
            let (len, align_exp) = (wrapper.alloc_len, wrapper.align_exp);
            ptr::drop_in_place(handle as *mut GhosttyTerminalImpl);
            capi_free_layout(wrapper.allocator, raw, len, align_exp);
        }
    }
}

// ---------------------------------------------------------------------------
// T-0172: vt write pump wiring checks (not upstream Zig test blocks)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod terminal_vt_write_tests {
    use super::*;

    unsafe fn new_handle() -> *mut c_void {
        let mut handle: *mut c_void = ptr::null_mut();
        assert_eq!(
            result::SUCCESS,
            ghostty_terminal_new(ptr::null(), &mut handle, 80, 24)
        );
        handle
    }

    unsafe fn drop_handle(handle: *mut c_void) {
        let wrapper = &*(handle as *const GhosttyTerminalImpl);
        let raw = handle as *mut u8;
        let (len, align_exp) = (wrapper.alloc_len, wrapper.align_exp);
        ptr::drop_in_place(handle as *mut GhosttyTerminalImpl);
        capi_free_layout(wrapper.allocator, raw, len, align_exp);
    }

    #[test]
    fn vt_write_ignores_null_arguments() {
        // Upstream `vt_write` returns immediately for NULL terminal/data.
        ghostty_terminal_vt_write(ptr::null_mut(), ptr::null(), 0);
        ghostty_terminal_vt_write(ptr::null_mut(), b"A".as_ptr(), 1);
    }

    #[test]
    fn vt_write_feeds_real_handler_state() {
        let mut handle: *mut c_void = ptr::null_mut();
        assert_eq!(
            result::SUCCESS,
            ghostty_terminal_new(ptr::null(), &mut handle, 80, 24)
        );
        // CSI ?7h disables no state that needs the print/plainString seams;
        // it goes through the real dispatch pump into ModeState.
        let sequence = b"\x1b[?7h";
        ghostty_terminal_vt_write(handle, sequence.as_ptr(), sequence.len());
        unsafe {
            let wrapper = &*(handle as *const GhosttyTerminalImpl);
            assert!(wrapper
                .terminal
                .modes
                .get(phantom_vt::stream::Mode::wraparound));
            let raw = handle as *mut u8;
            let (len, align_exp) = (wrapper.alloc_len, wrapper.align_exp);
            ptr::drop_in_place(handle as *mut GhosttyTerminalImpl);
            capi_free_layout(wrapper.allocator, raw, len, align_exp);
        }
    }

    // T-0177: a CSI split across two `ghostty_terminal_vt_write` calls must
    // behave as one write; a fresh stream per call would lose `CSI ? 7` and
    // treat the trailing `h` as printable ground-state input.
    #[test]
    fn vt_write_split_csi_preserves_parser_state() {
        unsafe {
            let handle = new_handle();
            let prefix = b"\x1b[?7";
            ghostty_terminal_vt_write(handle, prefix.as_ptr(), prefix.len());
            ghostty_terminal_vt_write(handle, b"h".as_ptr(), 1);
            let wrapper = &*(handle as *const GhosttyTerminalImpl);
            assert!(wrapper.terminal.modes.get(phantom_vt::stream::Mode::wraparound));
            drop_handle(handle);

            // Control: the same final byte alone starts in ground state on a
            // fresh handle and cannot dispatch the CSI action.
            let control = new_handle();
            ghostty_terminal_vt_write(control, b"h".as_ptr(), 1);
            let wrapper = &*(control as *const GhosttyTerminalImpl);
            assert!(!wrapper.terminal.modes.get(phantom_vt::stream::Mode::wraparound));
            drop_handle(control);
        }
    }

    // T-0177: arbitrary chunk boundaries must produce the same terminal state
    // as a single write (parser, UTF-8 decoder and dispatch together).
    #[test]
    fn vt_write_split_stream_matches_single_write() {
        let full = b"ab\x1b[?7h\x1b[5;10Hcd";
        unsafe {
            let single = new_handle();
            ghostty_terminal_vt_write(single, full.as_ptr(), full.len());
            let split = new_handle();
            for chunk in full.chunks(3) {
                ghostty_terminal_vt_write(split, chunk.as_ptr(), chunk.len());
            }
            let a = &*(single as *const GhosttyTerminalImpl);
            let b = &*(split as *const GhosttyTerminalImpl);
            let cursor = |w: &GhosttyTerminalImpl| {
                w.terminal.screens.activeScreen().map(|s| (s.cursor.x, s.cursor.y))
            };
            assert_eq!(a.terminal.modes.values, b.terminal.modes.values);
            assert_eq!(cursor(a), cursor(b));
            assert_eq!(a.terminal.plainString().unwrap(), b.terminal.plainString().unwrap());
            drop_handle(single);
            drop_handle(split);
        }
    }

    // T-0177: the UTF-8 decoder is part of the persisted state, so a scalar
    // split one byte per call must match a single write.
    #[test]
    fn vt_write_split_utf8_matches_single_write() {
        let full = "€".as_bytes();
        unsafe {
            let single = new_handle();
            ghostty_terminal_vt_write(single, full.as_ptr(), full.len());
            let split = new_handle();
            for byte in full {
                ghostty_terminal_vt_write(split, byte, 1);
            }
            let a = &*(single as *const GhosttyTerminalImpl);
            let b = &*(split as *const GhosttyTerminalImpl);
            assert_eq!(a.terminal.plainString().unwrap(), b.terminal.plainString().unwrap());
            drop_handle(single);
            drop_handle(split);
        }
    }
}

