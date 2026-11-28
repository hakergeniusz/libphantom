// SPDX-License-Identifier: MIT
// Upstream: src/renderer/cursor.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Cursor styles and visibility (upstream/src/renderer/cursor.zig).

/// Available cursor styles for drawing that renderers must support. This is a
/// superset of terminal cursor styles (hollow block, lock).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Block,
    BlockHollow,
    Bar,
    Underline,
    Lock,
}

impl Style {
    /// Create a cursor style from the terminal style request.
    pub fn fromTerminal(term: TerminalCursorStyle) -> Style {
        match term {
            TerminalCursorStyle::Bar => Style::Bar,
            TerminalCursorStyle::Block => Style::Block,
            TerminalCursorStyle::BlockHollow => Style::BlockHollow,
            TerminalCursorStyle::Underline => Style::Underline,
        }
    }
}

/// Mirror of `terminal.CursorStyle` (the four styles requested by the
/// terminal). The vt body is a T-0102 seam, so the renderer keeps this local
/// enum; it has the same variants and conversion behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalCursorStyle {
    Bar,
    Block,
    BlockHollow,
    Underline,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StyleOptions {
    pub preedit: bool,
    pub focused: bool,
    pub blink_visible: bool,
}

/// The renderer-relevant view of `terminal.RenderState.cursor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CursorView {
    /// Whether the cursor is in the viewport.
    pub in_viewport: bool,
    pub password_input: bool,
    pub visible: bool,
    pub blinking: bool,
    pub visual_style: TerminalCursorStyle,
}

/// Returns the cursor style to use for the current render state, or None if
/// no cursor should be rendered. The order of conditionals is a priority
/// system and mirrors upstream exactly.
pub fn style(state: &CursorView, opts: StyleOptions) -> Option<Style> {
    // The cursor must be visible in the viewport to be rendered.
    if !state.in_viewport { return None; }

    // In preedit we always show the block cursor, even if the cursor is
    // explicitly not visible: it is an important editing state.
    if opts.preedit { return Some(Style::Block); }

    // Password input is always a lock.
    if state.password_input { return Some(Style::Lock); }

    // Explicitly not visible by terminal mode.
    if !state.visible { return None; }

    // Not focused: always visible as a hollow box.
    if !opts.focused { return Some(Style::BlockHollow); }

    // Blinking cursor in an invisible blink phase: don't show it.
    if state.blinking && !opts.blink_visible { return None; }

    Some(Style::fromTerminal(state.visual_style))
}

/// Mirror of upstream's module-level `cursorStyle` constant.
pub const style_default: Style = Style::Block;

#[cfg(test)]
mod tests {
    use super::*;

    fn view(style: TerminalCursorStyle, blinking: bool) -> CursorView {
        CursorView {
            in_viewport: true,
            password_input: false,
            visible: true,
            blinking,
            visual_style: style,
        }
    }

    // upstream test: "cursor: default uses configured style"
    #[test]
    fn cursor_default_uses_configured_style() {
        let mut state = view(TerminalCursorStyle::Bar, true);
        assert_eq!(
            Some(Style::Bar),
            style(&state, StyleOptions { preedit: false, focused: true, blink_visible: true })
        );
        assert_eq!(
            Some(Style::BlockHollow),
            style(&state, StyleOptions { preedit: false, focused: false, blink_visible: true })
        );
        assert_eq!(
            Some(Style::BlockHollow),
            style(&state, StyleOptions { preedit: false, focused: false, blink_visible: false })
        );
        assert_eq!(
            None,
            style(&state, StyleOptions { preedit: false, focused: true, blink_visible: false })
        );
        state.in_viewport = false;
        assert_eq!(None, style(&state, StyleOptions::default()));
    }

    // upstream test: "cursor: blinking disabled"
    #[test]
    fn cursor_blinking_disabled() {
        let state = view(TerminalCursorStyle::Bar, false);
        assert_eq!(
            Some(Style::Bar),
            style(&state, StyleOptions { focused: true, blink_visible: true, ..Default::default() })
        );
        assert_eq!(
            Some(Style::Bar),
            style(&state, StyleOptions { focused: true, blink_visible: false, ..Default::default() })
        );
        assert_eq!(
            Some(Style::BlockHollow),
            style(&state, StyleOptions { focused: false, blink_visible: true, ..Default::default() })
        );
        assert_eq!(
            Some(Style::BlockHollow),
            style(&state, StyleOptions { focused: false, blink_visible: false, ..Default::default() })
        );
    }

    // upstream test: "cursor: explicitly not visible"
    #[test]
    fn cursor_explicitly_not_visible() {
        let state = CursorView {
            visible: false,
            ..view(TerminalCursorStyle::Bar, false)
        };
        assert_eq!(None, style(&state, StyleOptions { focused: true, blink_visible: true, ..Default::default() }));
        assert_eq!(None, style(&state, StyleOptions { focused: true, blink_visible: false, ..Default::default() }));
        assert_eq!(None, style(&state, StyleOptions { focused: false, blink_visible: true, ..Default::default() }));
        assert_eq!(None, style(&state, StyleOptions { focused: false, blink_visible: false, ..Default::default() }));
    }

    // upstream test: "cursor: always block with preedit"
    #[test]
    fn cursor_always_block_with_preedit() {
        let state = view(TerminalCursorStyle::Block, false);
        // In any bool state
        assert_eq!(Some(Style::Block), style(&state, StyleOptions { preedit: true, focused: false, blink_visible: false }));
        assert_eq!(Some(Style::Block), style(&state, StyleOptions { preedit: true, focused: true, blink_visible: false }));
        assert_eq!(Some(Style::Block), style(&state, StyleOptions { preedit: true, focused: true, blink_visible: true }));
        assert_eq!(Some(Style::Block), style(&state, StyleOptions { preedit: true, focused: false, blink_visible: true }));

        // If we're scrolled though, then we don't show the cursor.
        let scrolled = CursorView { in_viewport: false, ..state };
        assert_eq!(None, style(&scrolled, StyleOptions { preedit: true, focused: false, blink_visible: false }));
        assert_eq!(None, style(&scrolled, StyleOptions { preedit: true, focused: true, blink_visible: false }));
        assert_eq!(None, style(&scrolled, StyleOptions { preedit: true, focused: true, blink_visible: true }));
        assert_eq!(None, style(&scrolled, StyleOptions { preedit: true, focused: false, blink_visible: true }));
    }
}
