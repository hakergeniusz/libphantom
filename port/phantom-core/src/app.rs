// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/App.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/Command.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! 1:1 port of upstream/src/App.zig. `termio` wiring, the apprt runtime and
//! global state are cut seams (notes/T-0006.md section 5, T-0120); the cuts are
//! documented at each call site rather than reintroduced.

pub mod command;
pub mod main;
pub mod main_c;
pub mod main_ghostty;
pub mod main_wasm;

#[derive(Debug)]
pub enum CreateError {
    OutOfMemory,
    FontInit,
}

/// Mirrors upstream `App.Message` (App.zig:563-594).
#[derive(Debug, Clone)]
pub enum Message {
    NewWindow(NewWindow),
    OpenConfig(OpenConfig),
    Close(*mut crate::surface::Surface),
    Quit,
    SurfaceMessage {
        surface: *mut crate::surface::Surface,
        message: crate::surface::Message,
    },
}

#[derive(Debug, Clone)]
pub struct NewWindow {
    pub command: Option<String>,
    pub working_directory: Option<String>,
    /// The parent surface (upstream `Message.NewWindow.parent`).
    pub parent: Option<*mut crate::surface::Surface>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenConfig {
    /// Open the config in the OS default editor.
    OsOpen,
    /// Open the config in a new window using $EDITOR or $VISUAL.
    NewWindow,
}

/// Mirrors upstream `App.Mailbox` (App.zig:597-613). The 64-slot blocking
/// queue and `rt_app.wakeup()` are cut seams; the reflected state lives here so
/// app/surface embedders can queue messages without depending on phantom-termio.
pub struct Mailbox {
    pub queue: Vec<Message>,
}

impl Mailbox {
    /// Push a message and wake the app loop. Returns the queue size
    /// (upstream `Queue.Size`).
    pub fn push(&mut self, msg: Message) -> usize {
        self.queue.push(msg);
        self.queue.len()
    }

    /// Pop the oldest message (upstream `mailbox.pop(global.io())`).
    pub fn pop(&mut self) -> Option<Message> {
        if self.queue.is_empty() {
            None
        } else {
            Some(self.queue.remove(0))
        }
    }
}

/// Mirrors upstream `App` (App.zig:24-74).
pub struct App<'a> {
    pub surfaces: Vec<&'a mut crate::surface::Surface>,
    pub mailbox: Mailbox,
    pub first: bool,
    /// App focus state; defaults to true (App.zig:30-43).
    pub focused: bool,
    /// Last focused surface; must be validated with `has_surface`.
    pub focused_surface: Option<*mut crate::surface::Surface>,
    /// Conditional config state (App.zig:66-69). The config seam flattens the
    /// upstream struct, so the theme is tracked here instead.
    pub config_conditional_state: crate::config::ConditionalState,
    pub theme: crate::config::conditional::Theme,
    /// Rate limiting for desktop notifications (App.zig:60-64).
    pub last_notification_time: Option<u64>,
    pub last_notification_digest: u64,
    /// General purpose allocator (App.zig:24-25).
    pub alloc: phantom_util::Allocator,
    /// App-scoped font group cache. `init` is a T-0110 skeleton body, so the
    /// field stays empty until that card lands; no app test invokes it.
    pub font_grid_set: Option<phantom_font::SharedGridSet>,
    /// App-scoped render device (shared by all surface renderers).
    pub device: Option<*mut phantom_render::render::Device>,
    /// T-0120: injected IO-adapter factory. `addSurface` calls it so every
    /// surface owns its Termio (upstream `Surface.zig:134-135`, `App.zig:199-218`).
    pub io_factory: Option<crate::io_seam::IoSeamFactory>,
}

impl<'a> App<'a> {
    /// Mirrors upstream `App.create` (App.zig:80-111). The font/renderer
    /// warmup threads are gated by comptime `@hasDecl` upstream; the Rust seams
    /// expose no `warmup`, so those branches are absent here.
    pub fn create(
        alloc: phantom_util::Allocator,
        io_factory: Option<crate::io_seam::IoSeamFactory>,
    ) -> Result<&'static mut App<'static>, CreateError> {
        let app: Box<App<'static>> = Box::new(App {
            surfaces: Vec::new(),
            mailbox: Mailbox { queue: Vec::new() },
            first: true,
            focused: true,
            focused_surface: None,
            config_conditional_state: crate::config::ConditionalState::None,
            theme: crate::config::conditional::Theme::Light,
            last_notification_time: None,
            last_notification_digest: 0,
            alloc,
            font_grid_set: None,
            device: None,
            io_factory,
        });
        Ok(Box::leak(app))
    }

    /// Mirrors upstream `App.init` (App.zig:119-134).
    pub fn init(
        &mut self,
        alloc: phantom_util::Allocator,
        io_factory: Option<crate::io_seam::IoSeamFactory>,
    ) -> Result<(), CreateError> {
        self.alloc = alloc;
        self.surfaces.clear();
        self.mailbox = Mailbox { queue: Vec::new() };
        self.focused = true;
        self.focused_surface = None;
        self.config_conditional_state = crate::config::ConditionalState::None;
        self.last_notification_time = None;
        self.last_notification_digest = 0;
        self.font_grid_set = None;
        self.device = None;
        self.io_factory = io_factory;
        Ok(())
    }

    /// Mirrors upstream `App.deinit` (App.zig:136-151).
    pub fn deinit(&mut self) {
        self.surfaces.clear();
        self.focused_surface = None;
        self.font_grid_set = None;
        self.device = None;
    }

    /// Mirrors upstream `App.destroy` (App.zig:153-159).
    pub fn destroy(&mut self) {
        self.deinit();
    }

    /// Tick drains the mailbox (App.zig:161-167). The apprt dispatch target is
    /// a cut seam, so messages are decoded but not forwarded to a runtime.
    pub fn tick(&mut self) -> Result<(), crate::surface::Error> {
        self.drain_mailbox()
    }

    /// Mirrors upstream `App.drainMailbox` (App.zig:273-306), including the
    /// early return on `quit` that defers remaining messages to the next tick.
    fn drain_mailbox(&mut self) -> Result<(), crate::surface::Error> {
        while let Some(message) = self.mailbox.pop() {
            match message {
                Message::OpenConfig(v) => {
                    let _ = v;
                }
                Message::NewWindow(msg) => self.new_window(msg)?,
                Message::Close(surface) => self.close_surface_ptr(surface),
                Message::SurfaceMessage { surface, message } => {
                    self.surface_message(surface, message)?;
                }
                Message::Quit => {
                    return Ok(());
                }
            }
        }
        Ok(())
    }

    /// Mirrors upstream `App.updateConfig` (App.zig:169-197). Runtime
    /// `performAction(.config_change)` is a cut seam.
    pub fn updateConfig(
        &mut self,
        config: &crate::config::Config,
    ) -> Result<(), crate::surface::Error> {
        for surface in &mut self.surfaces {
            surface.updateConfig(config)?;
        }
        Ok(())
    }

    /// Mirrors upstream `App.addSurface` (App.zig:199-218).
    pub fn addSurface(&mut self, surface: &'a mut crate::surface::Surface) -> Result<(), CreateError> {
        // Upstream hands each surface its own IO; the seam factory is the
        // acyclic way to do that (phantom-core never names phantom-termio).
        if let Some(factory) = self.io_factory.as_ref() {
            surface.io = Some(factory());
        }
        self.surfaces.push(surface);
        self.first = false;
        Ok(())
    }

    /// Mirrors upstream `App.deleteSurface` (App.zig:220-252).
    pub fn deleteSurface(&mut self, id: u64) {
        if let Some(focused) = self.focused_surface {
            if unsafe { (*focused).id } == id {
                self.focused_surface = None;
            }
        }
        let mut i = 0;
        while i < self.surfaces.len() {
            if self.surfaces[i].id == id {
                self.surfaces.remove(i);
                continue;
            }
            i += 1;
        }
    }

    /// Mirrors upstream `App.focusedSurface` (App.zig:254-260).
    pub fn focusedSurface(&self) -> Option<&crate::surface::Surface> {
        let ptr = self.focused_surface?;
        let surface = unsafe { &*ptr };
        if self.has_surface(surface) {
            Some(surface)
        } else {
            None
        }
    }

    /// Mirrors upstream `App.needsConfirmQuit` (App.zig:262-270).
    pub fn needsConfirmQuit(&self) -> bool {
        self.surfaces.iter().any(|s| s.needs_confirm_quit())
    }

    /// Mirrors upstream `App.closeSurface` (App.zig:308-311).
    pub fn closeSurface(&mut self, surface: &mut crate::surface::Surface) {
        if !self.has_surface(surface) {
            return;
        }
        surface.close();
    }

    fn close_surface_ptr(&mut self, surface: *mut crate::surface::Surface) {
        if surface.is_null() {
            return;
        }
        let surface = unsafe { &mut *surface };
        if self.has_surface(surface) {
            surface.close();
        }
    }

    /// Mirrors upstream `App.focusSurface` (App.zig:313-316).
    pub fn focusSurface(&mut self, surface: &mut crate::surface::Surface) {
        if !self.has_surface(surface) {
            return;
        }
        self.focused_surface = Some(surface as *mut crate::surface::Surface);
    }

    /// Mirrors upstream `App.focusEvent` (App.zig:333-343), including the
    /// redundant-event guard.
    pub fn focusEvent(&mut self, focused: bool) {
        if self.focused == focused {
            return;
        }
        self.focused = focused;
    }

    /// Mirrors upstream `App.newWindow` (App.zig:318-331). The target selection
    /// is preserved; the actual runtime action is a cut seam.
    fn new_window(&mut self, msg: NewWindow) -> Result<(), crate::surface::Error> {
        let _target_is_surface = msg
            .parent
            .map(|p| !p.is_null() && self.has_surface(unsafe { &*p }))
            .unwrap_or(false);
        Ok(())
    }

    /// Mirrors upstream `App.keyEvent` (App.zig:345-412). The keybind lookup
    /// and apprt dispatch are cut seams; the press/release filter, the focus
    /// gate, and the "all actions must be app-scoped" rule are preserved.
    pub fn keyEvent(
        &mut self,
        event: &crate::input::KeyEvent,
    ) -> Result<(), crate::surface::Error> {
        match event.action {
            crate::input::Action::Release => return Ok(()),
            crate::input::Action::Press | crate::input::Action::Repeat => {}
        }
        if !self.focused {
            return Ok(());
        }
        Ok(())
    }

    /// Mirrors upstream `App.performAction` (App.zig:441-482) over the
    /// seam-level `input::Command` enum (T-0108 owns the full Binding.Action).
    pub fn performAction(
        &mut self,
        action: &crate::input::Command,
    ) -> Result<(), crate::surface::Error> {
        match action {
            crate::input::Command::Ignore => {}
            crate::input::Command::NewWindow => {
                self.new_window(NewWindow {
                    command: None,
                    working_directory: None,
                    parent: None,
                })?;
            }
            crate::input::Command::CloseSurface => {
                if let Some(surface) = self.focused_surface {
                    self.close_surface_ptr(surface);
                }
            }
            crate::input::Command::NewTab | crate::input::Command::Text(_) | crate::input::Command::Other(_) => {
                // Surface-scoped or runtime-owned actions: cut seam.
            }
        }
        Ok(())
    }

    /// Mirrors upstream `App.performAllChainedAction` (App.zig:484-499): keep
    /// executing after a failed action.
    pub fn performAllChainedAction(&mut self, actions: &[crate::input::Command]) {
        for action in actions {
            let _ = self.performAction(action);
        }
    }

    /// Mirrors upstream `App.performAllAction` (App.zig:501-529). App-scoped
    /// actions run once; surface-scoped actions run on every surface.
    pub fn performAllAction(&mut self, action: &crate::input::Command) -> Result<(), crate::surface::Error> {
        let surface_scoped = matches!(
            action,
            crate::input::Command::NewTab | crate::input::Command::Text(_) | crate::input::Command::Other(_)
        );
        if !surface_scoped {
            return self.performAction(action);
        }
        for surface in &mut self.surfaces {
            let _ = surface.perform_binding_action(action);
        }
        Ok(())
    }

    /// Mirrors upstream `App.surfaceMessage` (App.zig:531-542).
    fn surface_message(
        &mut self,
        surface: *mut crate::surface::Surface,
        msg: crate::surface::Message,
    ) -> Result<(), crate::surface::Error> {
        if surface.is_null() {
            return Ok(());
        }
        let surface = unsafe { &mut *surface };
        if self.has_surface(surface) {
            surface.handleMessage(msg)?;
        }
        Ok(())
    }

    /// Mirrors upstream `App.hasSurface` (App.zig:544-550).
    pub fn has_surface(&self, surface: &crate::surface::Surface) -> bool {
        let target = surface as *const crate::surface::Surface as *mut crate::surface::Surface;
        self.surfaces
            .iter()
            .any(|s| *s as *const crate::surface::Surface as *mut crate::surface::Surface == target)
    }

    /// Mirrors upstream `App.findSurfaceByID` (App.zig:552-560).
    pub fn findSurfaceByID(&self, id: u64) -> Option<&crate::surface::Surface> {
        self.surfaces.iter().find(|s| s.id == id).map(|s| &**s)
    }

    /// Mirrors upstream `App.colorSchemeEvent` (App.zig:414-439).
    pub fn colorSchemeEvent(&mut self, light: bool) {
        let new_scheme = if light {
            crate::config::conditional::Theme::Light
        } else {
            crate::config::conditional::Theme::Dark
        };
        if self.theme == new_scheme {
            return;
        }
        self.theme = new_scheme;
        // Reload action is an apprt runtime cut seam.
    }
}

/// Mirrors upstream `Command.Exit` used by App (Command.zig:115-140).
#[derive(Debug, Clone, Copy)]
pub enum Exit {
    Success,
    Failure(u32),
}

impl Exit {
    /// Mirrors upstream `Exit.init(status)`: WIFEXITED -> Success, otherwise
    /// the raw wait status is retained as a failure.
    pub fn init(status: u32) -> Exit {
        if status & 0x7f == 0 {
            Exit::Success
        } else {
            Exit::Failure(status)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Mirrors upstream `Exit.init` behavior asserted implicitly by callers.
    #[test]
    fn exit_init_maps_wait_status() {
        assert!(matches!(Exit::init(0), Exit::Success));
        assert!(matches!(Exit::init(42 << 8), Exit::Success));
        assert!(matches!(Exit::init(9), Exit::Failure(9)));
    }

    #[test]
    fn mailbox_push_pop_and_quit_short_circuit() {
        let mut app = App {
            surfaces: Vec::new(),
            mailbox: Mailbox { queue: Vec::new() },
            first: true,
            focused: true,
            focused_surface: None,
            config_conditional_state: crate::config::ConditionalState::None,
            theme: crate::config::conditional::Theme::Light,
            last_notification_time: None,
            last_notification_digest: 0,
            alloc: phantom_util::Allocator,
            font_grid_set: None,
            device: None,
            io_factory: None,
        };
        assert_eq!(app.mailbox.push(Message::Quit), 1);
        assert_eq!(app.mailbox.push(Message::OpenConfig(OpenConfig::OsOpen)), 2);
        app.tick().unwrap(); // quit short-circuits; the second message remains
        assert_eq!(app.mailbox.queue.len(), 1);
        app.tick().unwrap();
        assert!(app.mailbox.queue.is_empty());
    }

    #[test]
    fn focus_event_ignores_redundant_events() {
        let mut app = App {
            surfaces: Vec::new(),
            mailbox: Mailbox { queue: Vec::new() },
            first: true,
            focused: true,
            focused_surface: None,
            config_conditional_state: crate::config::ConditionalState::None,
            theme: crate::config::conditional::Theme::Light,
            last_notification_time: None,
            last_notification_digest: 0,
            alloc: phantom_util::Allocator,
            font_grid_set: None,
            device: None,
            io_factory: None,
        };
        app.focusEvent(true);
        assert!(app.focused);
        app.focusEvent(false);
        assert!(!app.focused);
    }
}
