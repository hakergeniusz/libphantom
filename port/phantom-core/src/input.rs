// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/input.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/input/key.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/input/key_encode.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/input/key_mods.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/input/function_keys.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/input/kitty.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/input/keycodes.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/input/mouse.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/input/mouse_encode.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/input/paste.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/input/config.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/input/command.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/input/Binding.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Key encoding, triggers and bindings (A7). Mirrors upstream/src/input.zig.

pub mod binding;
pub mod binding_set;
pub mod command_table;
pub mod config;
pub mod function_keys;
pub mod key;
pub mod key_encode;
pub mod key_mods;
pub mod keycodes;
pub mod kitty;
pub mod mouse;
pub mod mouse_encode;
pub mod paste;

pub use config::OptionAsAlt;
pub use key::{Key, KeyEvent};
pub use key_encode::{Error, Options as KeyEncoderOptions};
pub use key_mods::Mods;
pub use mouse::{Action as MouseAction, Button as MouseButton, ButtonState as MouseButtonState};
pub use mouse::{Momentum as MouseMomentum, PressureStage as MousePressureStage, ScrollMods};

/// Input action (upstream `key.Action`, backed by a C int). T-0121 moved the
/// pure type to `phantom_util::input`; the app-facing wrappers stay here.
pub use phantom_util::input::Action;

/// Which encoding format to use (seam-level convenience wrapper).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyFormat {
    CsiU,
    Kitty,
    Xterm,
}

/// Seam-level key encode options. The full upstream options live in
/// `key_encode::Options`.
#[derive(Debug, Clone, Copy)]
pub struct KeyEncodeOptions {
    pub format: KeyFormat,
    pub disambiguate_escape_codes: bool,
}

impl KeyEncodeOptions {
    pub fn from_options(o: key_encode::Options) -> Self {
        let format = if o.kitty_flags.int() != 0 { KeyFormat::Kitty } else { KeyFormat::Xterm };
        Self { format, disambiguate_escape_codes: o.kitty_flags.disambiguate }
    }
    pub fn to_options(self) -> key_encode::Options {
        let kitty_flags = if self.format == KeyFormat::Kitty {
            key_encode::KittyFlags { disambiguate: true, ..key_encode::KittyFlags::default() }
        } else if self.disambiguate_escape_codes {
            key_encode::KittyFlags { disambiguate: true, ..key_encode::KittyFlags::default() }
        } else {
            key_encode::KittyFlags::DISABLED
        };
        key_encode::Options { kitty_flags, ..key_encode::Options::default() }
    }
}

/// Seam-level paste options.
#[derive(Debug, Clone)]
pub struct PasteOptions {
    pub max_bytes: usize,
}

/// Normalized mouse encode event (seam compatibility type).
#[derive(Debug, Clone, Copy)]
pub struct MouseEncodeEvent {
    pub action: MouseAction,
    pub button: MouseButton,
    pub mods: Mods,
    pub x: u16,
    pub y: u16,
}

/// Trigger for a binding (upstream `Binding.Trigger` seam).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trigger {
    pub key: Key,
    pub mods: Mods,
    pub action: Action,
}

/// A key binding (upstream `Binding` seam).
#[derive(Debug, Clone)]
pub struct Binding {
    pub trigger: Trigger,
    pub action: Command,
}

/// Command triggered by a binding (upstream `command.Command` seam).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    NewWindow,
    NewTab,
    CloseSurface,
    Ignore,
    Text(String),
    Other(String),
}

/// Binding parser (seam; full grammar lives in upstream `Binding.zig`).
#[derive(Debug, Clone)]
pub struct Parser {
    pub input: String,
}

impl Parser {
    pub fn init(raw_input: &str) -> Result<Parser, Error> {
        Ok(Parser { input: raw_input.to_string() })
    }
    pub fn next(&mut self) -> Result<Option<Trigger>, Error> {
        // Grammar port is tracked by the Binding.zig waivers in
        // notes/coverage/T-0108.md; the public seam stays unchanged.
        Ok(None)
    }
    pub fn reset(&mut self) {
        self.input.clear();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InspectorMode {
    All,
    None,
}

/// Sets ctrl (or super on macOS) on the given mods (upstream `ctrlOrSuper`).
pub fn ctrl_or_super(mods: Mods) -> Mods {
    key::ctrl_or_super(mods)
}
/// Alias matching the upstream camelCase name.
pub fn ctrlOrSuper(mods: Mods) -> Mods {
    ctrl_or_super(mods)
}

/// Encode a key event into `buf` (upstream `key_encode.encode`).
pub fn encodeKey(event: &KeyEvent, options: KeyEncodeOptions, buf: &mut [u8]) -> Result<usize, Error> {
    let mut out = Vec::new();
    key_encode::encode(&mut out, event, options.to_options())?;
    let n = out.len().min(buf.len());
    buf[..n].copy_from_slice(&out[..n]);
    Ok(n)
}

/// Encode a mouse event into `buf` (upstream `mouse_encode.encode`).
pub fn encodeMouse(event: MouseEncodeEvent, buf: &mut [u8]) -> Result<usize, Error> {
    let mut out = Vec::new();
    let size = mouse_encode::Size {
        screen: mouse_encode::ScreenSize { width: 1000, height: 1000 },
        cell: mouse_encode::CellSize { width: 1, height: 1 },
        padding: mouse_encode::Padding::default(),
    };
    let mut opts = mouse_encode::Options::new(
        mouse_encode::MouseEvent::Any,
        mouse_encode::MouseFormat::Sgr,
        size,
    );
    let mouse_event = mouse_encode::Event {
        action: event.action,
        button: Some(event.button),
        mods: event.mods,
        pos: mouse_encode::Pos { x: event.x as f32, y: event.y as f32 },
    };
    mouse_encode::encode(&mut out, mouse_event, &mut opts);
    let n = out.len().min(buf.len());
    buf[..n].copy_from_slice(&out[..n]);
    Ok(n)
}

/// Encode paste data into `buf` (upstream `paste.encode`).
pub fn encodePaste(bytes: &[u8], options: PasteOptions, buf: &mut [u8]) -> Result<usize, Error> {
    let data = &bytes[..bytes.len().min(options.max_bytes)];
    let out = paste::encode(data, paste::Options { bracketed: false })
        .map_err(|_| Error::InvalidInput)?;
    let n = out.len().min(buf.len());
    buf[..n].copy_from_slice(&out[..n]);
    Ok(n)
}

/// True if the data is safe to paste (upstream `paste.isSafe`).
pub fn isSafe(bytes: &[u8]) -> bool {
    paste::is_safe(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test { (refAllDecls(@This())) in src/input.zig }
    #[test]
    fn ref_all_decls() {
        let _ = Mods::default();
        let _ = Action::Press;
        let _ = Key::key_a;
        let _ = KeyEvent::default();
        let _ = MouseButton::Left;
        let _ = MouseAction::Press;
        let _ = OptionAsAlt::False;
        let _ = Trigger { key: Key::key_a, mods: Mods::default(), action: Action::Press };
        let _ = std::mem::size_of::<Binding>();
        let _ = Command::Ignore;
        let _ = InspectorMode::All;
        let _ = keycodes::MAX;
        let _ = function_keys::MODIFIERS.len();
        let _ = kitty::entries().len();
        assert!(paste::is_safe(b"hello"));
    }
}
