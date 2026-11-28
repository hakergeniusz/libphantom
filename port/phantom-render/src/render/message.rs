// SPDX-License-Identifier: MIT
// Upstream: src/renderer/message.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Messages sent to a renderer thread (upstream/src/renderer/message.zig).

use super::{Health, Size};

/// Matches for the current viewport from the search thread.
#[derive(Debug, Clone)]
pub struct SearchMatches {
    pub matches: Vec<String>,
}

/// The selected match from the search thread.
#[derive(Debug, Clone)]
pub struct SearchMatch {
    pub match_text: String,
}

/// The messages that can be sent to a renderer thread.
#[derive(Debug, Clone)]
pub enum Message {
    /// Purposely crash the renderer (testing/debugging).
    Crash,
    /// Window focus changed.
    Focus(bool),
    /// View occlusion changed.
    Visible(bool),
    /// Reset the cursor blink timer.
    ResetCursorBlink,
    /// Change the font grid.
    FontGrid {
        grid: *mut phantom_font::SharedGrid,
        set: *mut phantom_font::SharedGridSet,
        new_key: u64,
        old_key: u64,
    },
    /// Screen size, padding or grid changed.
    Resize(Size),
    /// Derived configuration update. Upstream payload is a Config pointer;
    /// T-0122 owns wiring it, so the payload-less variant is kept here.
    ChangeConfig,
    /// Async viewport search matches.
    SearchViewportMatches(SearchMatches),
    /// Selected search match, or None.
    SearchSelectedMatch(Option<SearchMatch>),
    /// Activate or deactivate the inspector.
    Inspector(bool),
    /// macOS display ID changed (unused on Linux).
    MacosDisplayId(u32),
    /// Health of the current presentation state.
    PresentationHealth(Health),
}

impl Message {
    pub fn deinit(&self) {
        // All payloads are owned Rust values; nothing to free explicitly.
    }
}
