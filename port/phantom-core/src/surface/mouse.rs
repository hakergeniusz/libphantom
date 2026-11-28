// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/surface_mouse.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! 1:1 port of upstream/src/surface_mouse.zig.
//! SurfaceMouse isolates mouse logic that grew complex (pointer shape handling
//! for key events), so it can be tested independently of the Surface.

use crate::input::{Key, Mods};
use phantom_vt::MouseShape;
use phantom_vt::terminal::mouse::Event as MouseEvent;

/// Mirrors upstream `SurfaceMouse`.
#[derive(Debug, Clone)]
pub struct SurfaceMouse {
    /// The key that was physically pressed on the keyboard.
    pub physical_key: Key,
    /// The mouse event tracking mode, if any.
    pub mouse_event: MouseEvent,
    /// The current terminal's mouse shape.
    pub mouse_shape: MouseShape,
    /// Mods state when the last mouse button was pressed/released.
    pub mods: Mods,
    /// True if the mouse position is currently over a link.
    pub over_link: bool,
    /// True if the mouse pointer is currently hidden.
    pub hidden: bool,
}

impl SurfaceMouse {
    /// Translates key state to mouse shape, called during key events.
    /// `None` is returned when the mouse shape does not need changing.
    ///
    /// Mirrors upstream `SurfaceMouse.keyToMouseShape` (surface_mouse.zig:40-84).
    pub fn key_to_mouse_shape(&self) -> Option<MouseShape> {
        // Filter for appropriate key events
        if !eligible_mouse_shape_key_event(self.physical_key) {
            return None;
        }

        // Exceptions: link hover or hidden state overrides any other shape
        // processing and does not change state.
        if self.over_link || self.hidden {
            return None;
        }

        // Handle possible overrides depending on mouse tracking state.
        match self.mouse_event != MouseEvent::None {
            true => {
                // In mouse tracking mode
                if is_mouse_mode_override_state(self.mods) && is_rectangle_select_state(self.mods) {
                    // Crosshair (rectangle select), only set if we are also
                    // overriding (e.g. shift+ctrl+alt)
                    return Some(MouseShape::Crosshair);
                } else if is_mouse_mode_override_state(self.mods) {
                    // Normal override state
                    return Some(MouseShape::Text);
                }
            }
            false => {
                // Default terminal mode
                if is_rectangle_select_state(self.mods) {
                    // Crosshair (rectangle select)
                    return Some(MouseShape::Crosshair);
                } else if is_mouse_mode_override_state(self.mods) {
                    // Shift shows an I-beam so selection is obvious even when
                    // the application cursor is not text (OSC 22). Release
                    // restores mouse_shape below.
                    return Some(MouseShape::Text);
                }
            }
        }

        // No overrides means we just revert back to the stored terminal mouse
        // shape. Note that this may be different than what has been currently sent
        // to the apprt, so this will force the reset.
        Some(self.mouse_shape.clone())
    }

    /// Alias preserving the upstream camelCase name.
    pub fn keyToMouseShape(&self) -> Option<MouseShape> {
        self.key_to_mouse_shape()
    }
}

/// Mirrors upstream `eligibleMouseShapeKeyEvent` (surface_mouse.zig:86-90).
fn eligible_mouse_shape_key_event(physical_key: Key) -> bool {
    physical_key.ctrl_or_super()
        || physical_key.left_or_right_shift()
        || physical_key.left_or_right_alt()
}

/// Mirrors upstream `isMouseModeOverrideState` (surface_mouse.zig:92-94).
fn is_mouse_mode_override_state(mods: Mods) -> bool {
    mods.shift()
}

/// Returns true if our modifiers put us in a state where dragging should
/// cause a rectangle select. Mirrors upstream `isRectangleSelectState`
/// (surface_mouse.zig:98-103); Linux takes the non-Darwin arm.
pub fn is_rectangle_select_state(mods: Mods) -> bool {
    if cfg!(target_os = "macos") {
        mods.alt()
    } else {
        mods.ctrl_or_super() && mods.alt()
    }
}

/// Alias preserving the upstream camelCase name.
pub fn isRectangleSelectState(mods: Mods) -> bool {
    is_rectangle_select_state(mods)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Mods;

    fn m(
        physical_key: Key,
        mouse_event: MouseEvent,
        mouse_shape: MouseShape,
        mods: Mods,
        over_link: bool,
        hidden: bool,
    ) -> SurfaceMouse {
        SurfaceMouse {
            physical_key,
            mouse_event,
            mouse_shape,
            mods,
            over_link,
            hidden,
        }
    }

    // upstream test: "keyToMouseShape" (@ c4b980b)
    #[test]
    fn keyToMouseShape() {
        // No specific key pressed
        let got = m(
            Key::unidentified,
            MouseEvent::None,
            MouseShape::Progress,
            Mods::default(),
            false,
            false,
        )
        .keyToMouseShape();
        assert_eq!(got, None);

        // Over a link. NOTE: This tests that we don't touch the inbound state,
        // not necessarily if we're over a link.
        let got = m(
            Key::shift_left,
            MouseEvent::None,
            MouseShape::Progress,
            Mods::default(),
            true,
            false,
        )
        .keyToMouseShape();
        assert_eq!(got, None);

        // Mouse is currently hidden
        let got = m(
            Key::shift_left,
            MouseEvent::None,
            MouseShape::Progress,
            Mods::default(),
            true,
            true,
        )
        .keyToMouseShape();
        assert_eq!(got, None);

        // default, no mods (mouse tracking)
        let got = m(
            Key::shift_left,
            MouseEvent::X10,
            MouseShape::Default,
            Mods::default(),
            false,
            false,
        )
        .keyToMouseShape();
        assert_eq!(got, Some(MouseShape::Default));

        // default -> crosshair (mouse tracking)
        let got = m(
            Key::alt_left,
            MouseEvent::X10,
            MouseShape::Default,
            Mods::new(true, true, true, true, false, false, 0),
            false,
            false,
        )
        .keyToMouseShape();
        assert_eq!(got, Some(MouseShape::Crosshair));

        // default -> text (mouse tracking)
        let got = m(
            Key::shift_left,
            MouseEvent::X10,
            MouseShape::Default,
            Mods::new(true, false, false, false, false, false, 0),
            false,
            false,
        )
        .keyToMouseShape();
        assert_eq!(got, Some(MouseShape::Text));

        // crosshair -> text (mouse tracking)
        let got = m(
            Key::alt_left,
            MouseEvent::X10,
            MouseShape::Crosshair,
            Mods::new(true, false, false, false, false, false, 0),
            false,
            false,
        )
        .keyToMouseShape();
        assert_eq!(got, Some(MouseShape::Text));

        // no override restores the application shape (mouse tracking)
        let got = m(
            Key::alt_left,
            MouseEvent::X10,
            MouseShape::Crosshair,
            Mods::default(),
            false,
            false,
        )
        .keyToMouseShape();
        assert_eq!(got, Some(MouseShape::Crosshair));

        // text -> crosshair (mouse tracking)
        let got = m(
            Key::alt_left,
            MouseEvent::X10,
            MouseShape::Text,
            Mods::new(true, true, true, true, false, false, 0),
            false,
            false,
        )
        .keyToMouseShape();
        assert_eq!(got, Some(MouseShape::Crosshair));

        // text, no mods (no mouse tracking)
        let got = m(
            Key::shift_left,
            MouseEvent::None,
            MouseShape::Text,
            Mods::default(),
            false,
            false,
        )
        .keyToMouseShape();
        assert_eq!(got, Some(MouseShape::Text));

        // text -> crosshair (no mouse tracking)
        let got = m(
            Key::alt_left,
            MouseEvent::None,
            MouseShape::Text,
            Mods::new(false, true, true, true, false, false, 0),
            false,
            false,
        )
        .keyToMouseShape();
        assert_eq!(got, Some(MouseShape::Crosshair));

        // no override restores the application shape (no mouse tracking)
        let got = m(
            Key::alt_left,
            MouseEvent::None,
            MouseShape::Crosshair,
            Mods::default(),
            false,
            false,
        )
        .keyToMouseShape();
        assert_eq!(got, Some(MouseShape::Crosshair));
    }
}
