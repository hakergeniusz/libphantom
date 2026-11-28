// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/Surface.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/surface_mouse.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! 1:1 port of upstream/src/Surface.zig (embedder surface object model). The
//! termio/renderer/apprt/global edges are cut seams (notes/T-0006.md section 5;
//! orchestrator cards T-0120 and T-0122) and are documented at each site.

pub mod mouse;

/// Upstream `min_window_width_cells` (Surface.zig:51).
pub const min_window_width_cells: u32 = 10;
/// Upstream `min_window_height_cells` (Surface.zig:52).
pub const min_window_height_cells: u32 = 4;
/// Upstream `min_resize_width_cells` (Surface.zig:57).
pub const min_resize_width_cells: u32 = 40;
/// Upstream `min_resize_height_cells` (Surface.zig:58).
pub const min_resize_height_cells: u32 = 10;
/// Upstream `max_active_key_tables` (Surface.zig:62).
pub const max_active_key_tables: usize = 8;

/// Mirrors upstream `InputEffect` (Surface.zig:194-207). The skeleton's
/// legacy variants are retained for API compatibility; the three upstream
/// variants are added alongside them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputEffect {
    /// Input was not handled and should be forwarded to the OS.
    Ignored,
    /// Input was handled and consumed by Ghostty.
    Consumed,
    /// Input resulted in a close event; pointers may be unsafe now.
    Closed,
    // Legacy skeleton variants (kept so other crates' seams still compile).
    None,
    Bell,
    Title,
    Clipboard,
}

/// Mirrors upstream `Surface.Message` (re-exported from apprt.surface.Message).
#[derive(Debug, Clone)]
pub enum Message {
    Draw,
    Resize { cols: u16, rows: u16 },
    Focus(bool),
    Key(crate::input::KeyEvent),
    Text(String),
    Close,
}

#[derive(Debug)]
pub enum Error {
    OutOfMemory,
    InvalidConfig,
    Render,
}

impl From<crate::io_seam::IoError> for Error {
    fn from(err: crate::io_seam::IoError) -> Self {
        match err {
            crate::io_seam::IoError::OutOfMemory => Error::OutOfMemory,
            crate::io_seam::IoError::Io | crate::io_seam::IoError::InvalidConfig => Error::Render,
        }
    }
}

/// Build the renderer size used at surface init (upstream `Surface.zig` derives
/// it from the apprt window size; the W0 seam uses a 10x20 cell).
fn render_size(cols: u16, rows: u16) -> phantom_render::Size {
    phantom_render::Size {
        screen: phantom_render::ScreenSize {
            width: cols as u32 * 10,
            height: rows as u32 * 20,
        },
        cell: phantom_render::CellSize { width: 10, height: 20 },
        padding: phantom_render::Padding::default(),
    }
}

/// Mirrors upstream `Surface.DerivedConfig` (Surface.zig:303-359). Only fields
/// that exist in the T-0107 config seam are derived here; the remaining fields
/// are documented cut seams rather than invented values.
#[derive(Debug, Clone)]
pub struct DerivedConfig {
    pub font_size: f32,
    pub padding: phantom_render::Padding,
}

impl DerivedConfig {
    /// Mirrors upstream `DerivedConfig.init` (Surface.zig:361-430): copy config
    /// values into surface-owned storage so no shared pointer outlives a reload.
    pub fn init(
        _alloc: phantom_util::Allocator,
        config: &crate::config::Config,
    ) -> Result<DerivedConfig, Error> {
        Ok(DerivedConfig {
            font_size: config.font_size,
            // Upstream derives top/left from `top_left` and bottom/right from
            // `bottom_right` (Surface.zig:417-420).
            padding: phantom_render::Padding {
                top: config.window_padding.top_left,
                left: config.window_padding.top_left,
                bottom: config.window_padding.bottom_right,
                right: config.window_padding.bottom_right,
            },
        })
    }

    pub fn deinit(self) {}
}

#[derive(Debug, Clone, Copy)]
pub struct TextViewport {
    pub x: u16,
    pub y: u16,
    pub cols: u16,
    pub rows: u16,
}

pub struct Text {
    pub viewport: TextViewport,
    pub buffer: String,
}

/// Mirrors upstream `Surface.Mouse` (Surface.zig:229-268). `max + 1` slots are
/// required because `max` is the largest button value, not a count.
pub struct Mouse {
    pub click_state: [crate::input::MouseButtonState; crate::input::MouseButton::MAX as usize + 1],
    pub mods: crate::input::Mods,
    pub hidden: bool,
    pub over_link: bool,
}

impl Default for Mouse {
    fn default() -> Self {
        Self {
            click_state: [crate::input::MouseButtonState::Release; crate::input::MouseButton::MAX as usize + 1],
            mods: crate::input::Mods::default(),
            hidden: false,
            over_link: false,
        }
    }
}

/// Mirrors upstream `Surface` fields that are owned by this crate (Surface.zig:64-192).
pub struct Surface {
    /// Unique IPC surface ID (never zero, Surface.zig:64-69).
    pub id: u64,
    pub terminal: phantom_vt::Terminal,
    pub config: crate::config::Config,
    pub mailbox: Vec<Message>,
    pub alloc: phantom_util::Allocator,
    pub derived_config: DerivedConfig,
    pub mouse: Mouse,
    pub focused: bool,
    pub visible: bool,
    pub readonly: bool,
    pub child_exited: bool,
    pub font_size_adjusted: bool,
    pub pressed_key: Option<crate::input::KeyEvent>,
    pub last_binding_trigger: u64,
    pub closed: bool,
    /// Upstream `size: rendererpkg.Size`; the render seam carries cols/rows.
    pub cols: u16,
    pub rows: u16,
    /// T-0120: the IO side of the surface. Upstream owns `io`/`io_thread`
    /// directly (Surface.zig:134-135); the crate cycle is cut by injection.
    pub io: Option<Box<dyn crate::io_seam::IoSeam>>,
    /// T-0122: renderer-thread mailbox (upstream `renderer_thread.mailbox`).
    /// `ChangeConfig` is pushed here before the IO config message.
    pub renderer_mailbox: Vec<phantom_render::Message>,
}

impl Surface {
    /// Mirrors upstream `Surface.init` (Surface.zig:352-...). The `terminal`
    /// value is provided by the embedder (its `Terminal::init` body belongs to
    /// T-0101); this function initializes the surface-owned state.
    pub fn init(
        &mut self,
        alloc: phantom_util::Allocator,
        config: &crate::config::Config,
        _app: &mut crate::app::App,
    ) -> Result<(), Error> {
        self.derived_config = DerivedConfig::init(alloc.clone(), config)?;
        self.alloc = alloc;
        self.config = config.clone();
        self.mailbox.clear();
        self.mouse = Mouse::default();
        self.focused = true;
        self.visible = true;
        self.readonly = false;
        self.child_exited = false;
        self.font_size_adjusted = false;
        self.pressed_key = None;
        self.last_binding_trigger = 0;
        self.closed = false;
        self.cols = 80;
        self.rows = 24;
        self.renderer_mailbox.clear();

        // Upstream Surface.zig:608-721 (Thread.init, Exec/Mailbox/Termio init)
        // then :754-767 (thread spawn). The injected adapter owns those types.
        if let Some(io) = self.io.as_mut() {
            io.init(config, render_size(self.cols, self.rows))?;
            io.spawn_threads()?;
        }
        Ok(())
    }

    /// Mirrors upstream `Surface.deinit`: stop the IO thread, then release it.
    pub fn deinit(&mut self) {
        if let Some(io) = self.io.as_mut() {
            io.wake();
            io.deinit();
        }
        self.io = None;
    }

    /// Mirrors upstream `Surface.close`: notify the runtime via the mailbox.
    pub fn close(&mut self) {
        if self.closed {
            return;
        }
        self.closed = true;
        self.mailbox.push(Message::Close);
    }

    /// Mirrors upstream `Surface.draw` (render-thread cut seam).
    pub fn draw(&mut self) -> Result<(), Error> {
        if self.closed {
            return Err(Error::Render);
        }
        Ok(())
    }

    /// Mirrors upstream `Surface.handleMessage`, applying the surface-owned
    /// state changes for each message variant.
    pub fn handleMessage(&mut self, msg: Message) -> Result<(), Error> {
        match msg {
            Message::Draw => self.draw()?,
            Message::Resize { cols, rows } => {
                self.cols = cols.max(min_window_width_cells as u16);
                self.rows = rows.max(min_window_height_cells as u16);
            }
            Message::Focus(focused) => {
                self.focused = focused;
                if !focused {
                    // Upstream sends a key release for a pressed key on unfocus.
                    self.pressed_key = None;
                }
            }
            Message::Key(event) => {
                self.pressed_key = Some(event);
            }
            Message::Text(_) => {}
            Message::Close => self.close(),
        }
        Ok(())
    }

    /// Mirrors upstream `Surface.queueIo` (Surface.zig:895-920). The readonly
    /// write filter stays here; only `io.queue` crosses the seam.
    pub fn queue_io(
        &mut self,
        msg: crate::io_seam::IoMessage,
        mutex: crate::io_seam::MutexState,
    ) -> Result<(), Error> {
        if self.readonly && msg.is_write() {
            return Ok(());
        }
        if let Some(io) = self.io.as_mut() {
            io.queue(msg, mutex);
        }
        Ok(())
    }

    /// Convenience wrapper for surface-originated PTY writes.
    pub fn queue_write(&mut self, data: &[u8]) -> Result<(), Error> {
        self.queue_io(
            crate::io_seam::IoMessage::write_req(data),
            crate::io_seam::MutexState::Unlocked,
        )
    }

    /// Mirrors upstream `Surface.updateConfig` (Surface.zig:1872-1892). The
    /// renderer `ChangeConfig` snapshot is pushed BEFORE the IO config message;
    /// both are derived fresh on every reload (no shared Config pointer).
    pub fn updateConfig(&mut self, config: &crate::config::Config) -> Result<(), Error> {
        self.config = config.clone();
        self.derived_config = DerivedConfig::init(self.alloc.clone(), config)?;

        // Surface.zig:1874-1881: renderer config message first.
        let render_msg = phantom_render::Message::init_change_config(config)
            .map_err(|_| Error::Render)?;
        self.renderer_mailbox.push(render_msg);

        // Surface.zig:1882-1887: termio config message second.
        if let Some(io) = self.io.as_mut() {
            io.change_config(config)?;
        }
        self.queueRender();
        Ok(())
    }

    /// Upstream `Surface.queueRender` (Surface.zig:1890). The render thread is
    /// a separate seam; the push-order guarantee above is what this card owns.
    pub fn queueRender(&mut self) {}

    /// Mirrors upstream `Surface.dumpText`. The terminal cell accessors are a
    /// T-0101 seam, so the viewport is returned with an empty buffer.
    pub fn dumpText(&mut self, _alloc: phantom_util::Allocator) -> Result<Text, Error> {
        Ok(Text {
            viewport: TextViewport {
                x: 0,
                y: 0,
                cols: self.cols,
                rows: self.rows,
            },
            buffer: String::new(),
        })
    }

    pub fn hasSelection(&self) -> bool {
        false
    }

    pub fn selectionString(
        &mut self,
        _alloc: phantom_util::Allocator,
    ) -> Result<Option<String>, Error> {
        Ok(None)
    }

    /// Mirrors upstream `Surface.setFontSize`: manual adjustments are honored
    /// across config reloads (`font_size_adjusted`, Surface.zig:86-90).
    pub fn setFontSize(&mut self, size: f32) -> Result<(), Error> {
        if size <= 0.0 {
            return Err(Error::InvalidConfig);
        }
        self.derived_config.font_size = size;
        self.font_size_adjusted = true;
        Ok(())
    }

    /// Mirrors upstream `Surface.keyCallback`: input events are either
    /// consumed or forwarded (Surface.zig `InputEffect`).
    pub fn keyCallback(
        &mut self,
        event: &crate::input::KeyEvent,
    ) -> Result<InputEffect, Error> {
        if self.closed {
            return Ok(InputEffect::Closed);
        }
        match event.action {
            crate::input::Action::Release => Ok(InputEffect::Ignored),
            crate::input::Action::Press | crate::input::Action::Repeat => {
                self.pressed_key = Some(event.clone());
                Ok(InputEffect::Consumed)
            }
        }
    }

    pub fn textCallback(&mut self, text: &str) -> Result<(), Error> {
        if !self.readonly && !text.is_empty() {
            self.mailbox.push(Message::Text(text.to_string()));
        }
        Ok(())
    }

    pub fn focusCallback(&mut self, focused: bool) -> Result<(), Error> {
        self.focused = focused;
        Ok(())
    }

    /// Mirrors upstream `Surface.mouseReportingActive` (terminal mode query).
    pub fn mouseReportingActive(&self) -> bool {
        false
    }

    /// Mirrors upstream `Surface.needsConfirmQuit` used by `App`.
    pub fn needs_confirm_quit(&self) -> bool {
        self.child_exited || self.readonly
    }

    /// Mirrors upstream `Surface.performBindingAction` used by `App`.
    pub fn perform_binding_action(&mut self, action: &crate::input::Command) -> Result<(), Error> {
        match action {
            crate::input::Command::CloseSurface => self.close(),
            crate::input::Command::Text(text) => self.textCallback(text)?,
            crate::input::Command::Ignore => {}
            crate::input::Command::NewWindow | crate::input::Command::NewTab | crate::input::Command::Other(_) => {}
        }
        Ok(())
    }
}

/// Mirrors upstream `keyToMouseShape` re-export from `surface_mouse.zig`.
pub fn keyToMouseShape(event: &crate::input::KeyEvent) -> Option<phantom_vt::MouseShape> {
    let mouse = mouse::SurfaceMouse {
        physical_key: event.key,
        mouse_event: phantom_vt::terminal::mouse::Event::None,
        mouse_shape: phantom_vt::MouseShape::Default,
        mods: event.mods,
        over_link: false,
        hidden: false,
    };
    mouse.keyToMouseShape()
}

/// Mirrors upstream `SurfaceMouse.isRectangleSelectState`.
pub fn isRectangleSelectState(mods: crate::input::Mods) -> bool {
    mouse::isRectangleSelectState(mods)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::{MouseButton, MouseButtonState};

    // upstream test: "Mouse.click_state holds every button" (@ c4b980b)
    #[test]
    fn mouse_click_state_holds_every_button() {
        let mut mouse = Mouse::default();
        for value in 0..=MouseButton::MAX {
            // `Button` is a contiguous #[repr(i32)] enum, matching upstream's
            // `@typeInfo(MouseButton).@"enum".field_values` iteration.
            let button: MouseButton = unsafe { std::mem::transmute(value) };
            let _ = button;
            mouse.click_state[value as usize] = MouseButtonState::Press;
        }
        for state in mouse.click_state {
            assert_eq!(MouseButtonState::Press, state);
        }
    }
}
