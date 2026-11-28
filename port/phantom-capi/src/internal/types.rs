// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: include/ghostty.h @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: upstream/src/config/CApi.zig @ c4b980bff796ec248a395241593779c5bfa08a29 (tests)
// Port date: 2026-11-28
//! Verbatim `#[repr(C)]` translations of the value types used by
//! `include/ghostty.h` (92 published internal-embedder functions). Nothing here
//! is an invented Rust type: field order, signedness and enum discriminants
//! match the pinned C header. Sizes are pinned by `layout_tests` in `tests.rs`.

use std::ffi::{c_char, c_int, c_void};

// ---- Opaque C handles (C sees `void*`; Rust hides the payload) -------------

pub type AppHandlePtr = *mut c_void;
pub type ConfigHandlePtr = *mut c_void;
pub type SurfaceHandlePtr = *mut c_void;
pub type InspectorHandlePtr = *mut c_void;

// ---- C scalar aliases -----------------------------------------------------

pub type Uintptr = usize;
pub type Ssize = isize;
pub type ScrollMods = c_int;

// ---- Enums (C `int` ABI) ---------------------------------------------------

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Invalid = 0,
    Macos = 1,
    Ios = 2,
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Clipboard {
    Standard = 0,
    Selection = 1,
    Primary = 2,
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipboardRequest {
    Paste = 0,
    Osc52Read = 1,
    Osc52Write = 2,
    KittyRead = 3,
    KittyWrite = 4,
    List = 5,
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipboardReadResult {
    Started = 0,
    Unavailable = 1,
    Unsupported = 2,
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseState {
    Release = 0,
    Press = 1,
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Unknown = 0,
    Left = 1,
    Right = 2,
    Middle = 3,
    Four = 4,
    Five = 5,
    Six = 6,
    Seven = 7,
    Eight = 8,
    Nine = 9,
    Ten = 10,
    Eleven = 11,
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorScheme {
    Light = 0,
    Dark = 1,
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputAction {
    Release = 0,
    Press = 1,
    Repeat = 2,
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriggerTag {
    Physical = 0,
    Unicode = 1,
    CatchAll = 2,
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildMode {
    Debug = 0,
    ReleaseSafe = 1,
    ReleaseFast = 2,
    ReleaseSmall = 3,
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointTag {
    Active = 0,
    Viewport = 1,
    Screen = 2,
    Surface = 3,
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointCoord {
    Exact = 0,
    TopLeft = 1,
    BottomRight = 2,
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceContext {
    Window = 0,
    Tab = 1,
    Split = 2,
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetTag {
    App = 0,
    Surface = 1,
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitDirection {
    Right = 0,
    Down = 1,
    Left = 2,
    Up = 3,
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GotoSplit {
    Previous = 0,
    Next = 1,
    Up = 2,
    Left = 3,
    Down = 4,
    Right = 5,
}

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResizeSplitDirection {
    Up = 0,
    Down = 1,
    Left = 2,
    Right = 3,
}

// Modifier and binding-flag values are bitfields, not ordinal enums.
pub mod mods {
    pub const NONE: i32 = 0;
    pub const SHIFT: i32 = 1 << 0;
    pub const CTRL: i32 = 1 << 1;
    pub const ALT: i32 = 1 << 2;
    pub const SUPER: i32 = 1 << 3;
    pub const CAPS: i32 = 1 << 4;
    pub const NUM: i32 = 1 << 5;
    pub const SHIFT_RIGHT: i32 = 1 << 6;
    pub const CTRL_RIGHT: i32 = 1 << 7;
    pub const ALT_RIGHT: i32 = 1 << 8;
    pub const SUPER_RIGHT: i32 = 1 << 9;
}

pub mod binding_flags {
    pub const CONSUMED: i32 = 1 << 0;
    pub const ALL: i32 = 1 << 1;
    pub const GLOBAL: i32 = 1 << 2;
    pub const PERFORMABLE: i32 = 1 << 3;
}

// ---- Value structs --------------------------------------------------------

/// `ghostty_info_s` (ghostty.h:449-453).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Info {
    pub build_mode: i32,
    pub version: *const c_char,
    pub version_len: usize,
}

/// `ghostty_clipboard_content_s` (ghostty.h:99-103).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ClipboardContent {
    pub mime: *const c_char,
    pub data: *const c_char,
    pub len: usize,
}

/// `ghostty_clipboard_complete_s` (ghostty.h:107-114).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ClipboardComplete {
    pub contents: *const ClipboardContent,
    pub contents_len: usize,
    pub available: *const *const c_char,
    pub available_len: usize,
    pub confirmed: bool,
    pub remember: bool,
}

/// `ghostty_clipboard_confirm_s` (ghostty.h:119-126).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ClipboardConfirm {
    pub contents: *const ClipboardContent,
    pub contents_len: usize,
    pub available: *const *const c_char,
    pub available_len: usize,
    pub name: *const c_char,
    pub can_remember: bool,
}

/// `ghostty_input_trigger_key_u` (ghostty.h:423-427).
#[repr(C)]
#[derive(Clone, Copy)]
pub union InputTriggerKey {
    pub physical: i32,
    pub unicode: u32,
}

/// `ghostty_input_trigger_s` (ghostty.h:429-433); C size 12, align 4.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputTrigger {
    pub tag: i32,
    pub key: InputTriggerKey,
    pub mods: i32,
}

/// `ghostty_input_key_s` (ghostty.h:407-415); C size 32, align 8.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct InputKey {
    pub action: i32,
    pub mods: i32,
    pub consumed_mods: i32,
    pub keycode: u32,
    pub text: *const c_char,
    pub unshifted_codepoint: u32,
    pub composing: bool,
}

/// `ghostty_diagnostic_s` (ghostty.h:455-457).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Diagnostic {
    pub message: *const c_char,
}

/// `ghostty_string_s` (ghostty.h:459-463); C size 24, align 8.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct StringS {
    pub ptr: *const c_char,
    pub len: usize,
    pub sentinel: bool,
}

impl StringS {
    /// Empty/zero string (upstream `String.empty`).
    pub const EMPTY: Self = Self { ptr: std::ptr::null(), len: 0, sentinel: false };

    /// Allocate a NUL-terminated copy; `ghostty_string_free` reverses this.
    pub fn from_str(value: &str) -> Self {
        match std::ffi::CString::new(value) {
            Ok(c) => {
                let len = c.as_bytes().len();
                Self { ptr: c.into_raw(), len, sentinel: true }
            }
            Err(_) => Self::EMPTY,
        }
    }
}

/// `ghostty_command_s` (ghostty.h:435-440).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Command {
    pub action_key: *const c_char,
    pub action: *const c_char,
    pub title: *const c_char,
    pub description: *const c_char,
}

/// `ghostty_point_s` (ghostty.h:487-492); C size 16, align 4.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Point {
    pub tag: i32,
    pub coord: i32,
    pub x: u32,
    pub y: u32,
}

/// `ghostty_selection_s` (ghostty.h:494-498); C size 36, align 4.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Selection {
    pub top_left: Point,
    pub bottom_right: Point,
    pub rectangle: bool,
}

/// `ghostty_text_s` (ghostty.h:465-472); C size 40, align 8.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Text {
    pub tl_px_x: f64,
    pub tl_px_y: f64,
    pub offset_start: u32,
    pub offset_len: u32,
    pub text: *const c_char,
    pub text_len: usize,
}

/// `ghostty_platform_macos_s` / `ghostty_platform_ios_s` / `ghostty_platform_u`.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct PlatformMacos {
    pub nsview: *mut c_void,
}
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct PlatformIos {
    pub uiview: *mut c_void,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub union PlatformUnion {
    pub macos: PlatformMacos,
    pub ios: PlatformIos,
}

/// `ghostty_env_var_s` (ghostty.h:500-503).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct EnvVar {
    pub key: *const c_char,
    pub value: *const c_char,
}

/// `ghostty_surface_config_s` (ghostty.h:524-537); C size 88, align 8.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SurfaceConfig {
    pub platform_tag: i32,
    pub platform: PlatformUnion,
    pub userdata: *mut c_void,
    pub scale_factor: f64,
    pub font_size: f32,
    pub working_directory: *const c_char,
    pub command: *const c_char,
    pub env_vars: *mut EnvVar,
    pub env_var_count: usize,
    pub initial_input: *const c_char,
    pub wait_after_command: bool,
    pub context: i32,
}

impl Default for SurfaceConfig {
    fn default() -> Self {
        Self {
            platform_tag: Platform::Invalid as i32,
            platform: PlatformUnion { macos: PlatformMacos { nsview: std::ptr::null_mut() } },
            userdata: std::ptr::null_mut(),
            scale_factor: 1.0,
            font_size: 12.0,
            working_directory: std::ptr::null(),
            command: std::ptr::null(),
            env_vars: std::ptr::null_mut(),
            env_var_count: 0,
            initial_input: std::ptr::null(),
            wait_after_command: false,
            context: SurfaceContext::Window as i32,
        }
    }
}

/// `ghostty_surface_size_s` (ghostty.h:539-546); C size 20, align 4.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct SurfaceSize {
    pub columns: u16,
    pub rows: u16,
    pub width_px: u32,
    pub height_px: u32,
    pub cell_width_px: u32,
    pub cell_height_px: u32,
}

/// `ghostty_config_color_s` / `ghostty_color_s` C value used by config_get.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ConfigColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

/// `ghostty_target_u` / `ghostty_target_s` (ghostty.h:617-624).
#[repr(C)]
#[derive(Clone, Copy)]
pub union TargetUnion {
    pub surface: SurfaceHandlePtr,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Target {
    pub tag: i32,
    pub target: TargetUnion,
}

/// The `ghostty_action_u` union is 24 bytes / 8-byte aligned in C. Only the
/// members used by the C entry points are named; `raw` pins the C size and
/// alignment for every other variant.
#[repr(C)]
#[derive(Clone, Copy)]
pub union ActionUnion {
    pub raw: [u64; 3],
    pub new_split: i32,
    pub toggle_fullscreen: i32,
    pub goto_split: i32,
    pub goto_window: i32,
    pub move_tab: isize,
    pub goto_tab: i32,
    pub config_change: ConfigHandlePtr,
    pub reload_config: bool,
    pub close_tab_mode: i32,
    pub readonly: i32,
    pub open_config: i32,
    pub set_window_theme: i32,
}

/// `ghostty_action_s` (ghostty.h:1091-1094); C size 32, align 8.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Action {
    pub tag: i32,
    pub action: ActionUnion,
}

// ---- Callback typedefs (ghostty.h:1096-1117) ------------------------------

pub type WakeupCb = Option<unsafe extern "C" fn(*mut c_void)>;
pub type ReadClipboardCb = Option<
    unsafe extern "C" fn(*mut c_void, i32, *mut c_void, *const *const c_char, usize, bool) -> i32,
>;
pub type ConfirmReadClipboardCb =
    Option<unsafe extern "C" fn(*mut c_void, *const ClipboardConfirm, *mut c_void, i32)>;
pub type WriteClipboardCb =
    Option<unsafe extern "C" fn(*mut c_void, i32, *const ClipboardContent, usize, bool)>;
pub type CloseSurfaceCb = Option<unsafe extern "C" fn(*mut c_void, bool)>;
pub type ActionCb = Option<unsafe extern "C" fn(AppHandlePtr, Target, Action) -> bool>;

/// `ghostty_runtime_config_s` (ghostty.h:1119-1128); C size 64, align 8.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeConfig {
    pub userdata: *mut c_void,
    pub supports_selection_clipboard: bool,
    pub wakeup_cb: WakeupCb,
    pub action_cb: ActionCb,
    pub read_clipboard_cb: ReadClipboardCb,
    pub confirm_read_clipboard_cb: ConfirmReadClipboardCb,
    pub write_clipboard_cb: WriteClipboardCb,
    pub close_surface_cb: CloseSurfaceCb,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            userdata: std::ptr::null_mut(),
            supports_selection_clipboard: false,
            wakeup_cb: None,
            action_cb: None,
            read_clipboard_cb: None,
            confirm_read_clipboard_cb: None,
            write_clipboard_cb: None,
            close_surface_cb: None,
        }
    }
}

// Action tag values from `ghostty_action_tag_e` (ghostty.h:972-1044) used by
// the C entry points in this card.
pub mod action_tag {
    pub const QUIT: i32 = 0;
    pub const NEW_WINDOW: i32 = 1;
    pub const NEW_TAB: i32 = 2;
    pub const CLOSE_TAB: i32 = 3;
    pub const NEW_SPLIT: i32 = 4;
    pub const GOTO_SPLIT: i32 = 16;
    pub const RESIZE_SPLIT: i32 = 18;
    pub const EQUALIZE_SPLITS: i32 = 19;
    pub const INSPECTOR: i32 = 28;
    pub const RENDER_INSPECTOR: i32 = 30;
    pub const OPEN_CONFIG: i32 = 42;
    pub const RELOAD_CONFIG: i32 = 49;
    pub const CONFIG_CHANGE: i32 = 50;
    pub const READONLY: i32 = 66;
}
