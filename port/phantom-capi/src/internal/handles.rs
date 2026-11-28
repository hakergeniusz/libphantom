// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: include/ghostty.h @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Opaque handle structs backing the four C handle typedefs in `ghostty.h`.
//! C only ever sees `void*`; no Rust layout crosses the FFI boundary.

use super::types::{Action as ActionC, ActionUnion, RuntimeConfig, SurfaceConfig, SurfaceSize, Target};
use phantom_app::AppIo;
use phantom_core::app::App as CoreApp;
use phantom_core::config::Config as CoreConfig;
use phantom_core::input::{Action as CoreAction, Binding as CoreBinding, Command as CoreCommand, Mods as CoreMods, Trigger as CoreTrigger};
use phantom_core::io_seam::IoSeam;
use phantom_core::surface::{DerivedConfig, Mouse, Surface as CoreSurface};
use phantom_util::input::Key as CoreKey;
use phantom_util::Allocator;
use std::ffi::CString;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_SURFACE_ID: AtomicU64 = AtomicU64::new(1);

/// `ghostty_config_t`: owns a deep copy of `phantom_core::config::Config`.
pub struct Config {
    pub(crate) core: CoreConfig,
    /// C-facing trigger map for `ghostty_config_trigger`. Upstream obtains this
    /// from the default keybind reverse map; the W0 config seam keeps keybinds
    /// empty, so the two default unicode triggers are mirrored here.
    pub(crate) unicode_triggers: Vec<(String, u32)>,
    /// NUL-terminated strings handed out by `ghostty_config_get`/`_get_diagnostic`.
    pub(crate) owned_cstrings: Vec<CString>,
}

impl Config {
    pub(crate) fn new() -> Self {
        let mut core = CoreConfig::new();
        // Upstream defaults: comma toggles the config UI and reloads it.
        let defaults = [("open_config", ','), ("reload_config", ',')];
        let mut unicode_triggers = Vec::with_capacity(defaults.len());
        for (name, cp) in defaults {
            let name = name.to_string();
            core.keybinds.push(CoreBinding {
                trigger: CoreTrigger {
                    key: CoreKey::unidentified,
                    mods: CoreMods::default(),
                    action: CoreAction::Press,
                },
                action: CoreCommand::Other(name.clone()),
            });
            unicode_triggers.push((name, cp as u32));
        }
        Self { core, unicode_triggers, owned_cstrings: Vec::new() }
    }

    pub(crate) fn from_core(core: CoreConfig) -> Self {
        Self { core, unicode_triggers: Vec::new(), owned_cstrings: Vec::new() }
    }
}

/// `ghostty_app_t`: owns `phantom_core::App` plus the runtime callbacks C gave
/// us at creation time. The config pointer is borrowed, never owned.
pub struct App {
    pub(crate) core: &'static mut CoreApp<'static>,
    pub(crate) runtime: RuntimeConfig,
    pub(crate) userdata: *mut std::ffi::c_void,
    pub(crate) config: *mut Config,
    /// C handles created through `ghostty_surface_new`; cleared on free so a
    /// late `ghostty_surface_free` cannot dereference a dead app.
    pub(crate) surfaces: Vec<*mut std::ffi::c_void>,
}

impl App {
    pub(crate) fn new(runtime: RuntimeConfig, config: &Config) -> Option<Box<Self>> {
        let core = CoreApp::create(Allocator, Some(AppIo::factory())).ok()?;
        Some(Box::new(Self {
            core,
            runtime,
            userdata: runtime.userdata,
            config: config as *const Config as *mut Config,
            surfaces: Vec::new(),
        }))
    }
}

/// `ghostty_surface_t`: owns `phantom_core::Surface`, a borrowed app pointer,
/// the inherited C config snapshot and every string buffer handed to C.
pub struct Surface {
    pub(crate) core: &'static mut CoreSurface,
    pub(crate) app: *mut App,
    pub(crate) userdata: *mut std::ffi::c_void,
    pub(crate) config: SurfaceConfig,
    pub(crate) size: SurfaceSize,
    pub(crate) owned_text: Vec<CString>,
}

impl Surface {
    /// Build the surface-owned `Terminal` from public seam fields because
    /// `Terminal::init` is still a W0 `todo!()` (notes/T-0006.md). ScreenSet::init
    /// is the real upstream-derived constructor and is implemented.
    pub(crate) fn new(
        app: &mut App,
        config: &Config,
        c_config: &SurfaceConfig,
    ) -> Result<Box<Self>, ()> {
        use phantom_vt::screen::{CursorStyle, ScreenOptions};
        use phantom_vt::stream::modes::ModeState;
        use phantom_vt::terminal::{ScreenSet, ScrollingRegion, Terminal, TerminalCursor};

        let cols: u16 = 80;
        let rows: u16 = 24;
        let screens = ScreenSet::init(ScreenOptions {
            cols,
            rows,
            max_scrollback_bytes: Some(0),
            max_scrollback_lines: None,
            kitty_image_storage_limit: 10_000_000,
        })
        .map_err(|_| ())?;
        let terminal = Terminal {
            cols,
            rows,
            screens,
            cursor: TerminalCursor {
                is_default: true,
                default_style: CursorStyle::Block,
                default_blink: None,
            },
            modes: ModeState::default(),
            scrolling_region: ScrollingRegion { top: 0, bottom: rows as usize - 1, left: 0, right: cols as usize - 1 },
            ..Default::default()
        };

        let derived = DerivedConfig {
            font_size: c_config.font_size,
            padding: phantom_render::Padding {
                top: config.core.window_padding.top_left,
                left: config.core.window_padding.top_left,
                bottom: config.core.window_padding.bottom_right,
                right: config.core.window_padding.bottom_right,
            },
        };
        let mut core = Box::new(CoreSurface {
            id: NEXT_SURFACE_ID.fetch_add(1, Ordering::Relaxed),
            terminal,
            config: config.core.clone(),
            mailbox: Vec::new(),
            alloc: Allocator,
            derived_config: derived,
            mouse: Mouse::default(),
            focused: true,
            visible: true,
            readonly: false,
            child_exited: false,
            font_size_adjusted: false,
            pressed_key: None,
            last_binding_trigger: 0,
            closed: false,
            cols,
            rows,
            io: None,
            renderer_mailbox: Vec::new(),
        });
        // T-0120: the adapter owns real termio objects; start with a fresh one
        // per surface, then let Surface::init drive init -> spawn_threads.
        core.io = Some(Box::new(AppIo::new()) as Box<dyn IoSeam>);
        let core: &'static mut CoreSurface = Box::leak(core);
        // Keep a raw alias so the handle can be assembled after the `&'static
        // mut` is moved into the app's surface list.
        let core_ptr: *mut CoreSurface = core;
        core.init(Allocator, &config.core, &mut *app.core).map_err(|_| ())?;
        app.core.addSurface(core).map_err(|_| ())?;

        let size = SurfaceSize {
            columns: cols,
            rows,
            width_px: cols as u32 * 10,
            height_px: rows as u32 * 20,
            cell_width_px: 10,
            cell_height_px: 20,
        };
        Ok(Box::new(Self {
            core: unsafe { &mut *core_ptr },
            app: app as *mut App,
            userdata: c_config.userdata,
            config: *c_config,
            size,
            owned_text: Vec::new(),
        }))
    }
}

/// Internal `Action` handle. `ghostty.h` has no `ghostty_action_*` exported
/// functions; actions are produced from `ghostty_surface_binding_action` and
/// passed to `ghostty_runtime_config_s.action_cb`.
pub struct Action {
    pub(crate) raw: ActionC,
    pub(crate) target: Target,
    pub(crate) name: String,
    pub(crate) config: *mut Config,
}

impl Action {
    pub(crate) fn from_name(name: &str, target: Target, config: *mut Config) -> Option<Self> {
        use super::types::action_tag as tag;
        let (action_tag, payload) = match name {
            "quit" => (tag::QUIT, 0),
            "new_window" => (tag::NEW_WINDOW, 0),
            "new_tab" => (tag::NEW_TAB, 0),
            "close_tab" => (tag::CLOSE_TAB, 0),
            "new_split" => (tag::NEW_SPLIT, 0),
            "goto_split" => (tag::GOTO_SPLIT, 1),
            "resize_split" => (tag::RESIZE_SPLIT, 0),
            "equalize_splits" => (tag::EQUALIZE_SPLITS, 0),
            "inspector" => (tag::INSPECTOR, 0),
            "render_inspector" => (tag::RENDER_INSPECTOR, 0),
            "open_config" => (tag::OPEN_CONFIG, 0),
            "reload_config" => (tag::RELOAD_CONFIG, 0),
            "config_change" => (tag::CONFIG_CHANGE, config as u64),
            "readonly" => (tag::READONLY, 1),
            _ => return None,
        };
        Some(Self {
            raw: ActionC { tag: action_tag, action: ActionUnion { raw: [payload as u64, 0, 0] } },
            target,
            name: name.to_string(),
            config,
        })
    }
}

// ---- Safe pointer adapters -------------------------------------------------

#[inline]
pub(crate) unsafe fn config_from_ptr<'a>(ptr: *mut std::ffi::c_void) -> Option<&'a mut Config> {
    if ptr.is_null() { None } else { Some(&mut *(ptr as *mut Config)) }
}

#[inline]
pub(crate) unsafe fn app_from_ptr<'a>(ptr: *mut std::ffi::c_void) -> Option<&'a mut App> {
    if ptr.is_null() { None } else { Some(&mut *(ptr as *mut App)) }
}

#[inline]
pub(crate) unsafe fn surface_from_ptr<'a>(ptr: *mut std::ffi::c_void) -> Option<&'a mut Surface> {
    if ptr.is_null() { None } else { Some(&mut *(ptr as *mut Surface)) }
}
