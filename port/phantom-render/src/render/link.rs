// SPDX-License-Identifier: MIT
// Upstream: src/renderer/link.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Regex link highlighting (upstream/src/renderer/link.zig).
//! The four upstream tests build a real Terminal/RenderState and use
//! oniguruma regexes; both are T-0102/T-0118 seams, so they are waived in
//! notes/coverage/T-0111.md. The highlight-selection logic is ported 1:1.

use super::state::{Mods, Mouse};

/// The situations in which a link should be highlighted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Highlight {
    Always,
    AlwaysMods(Mods),
    Hover,
    HoverMods(Mods),
}

/// Regex search seam. Upstream uses `oni.Regex.search`; the regex engine
/// itself is provided by the app layer so that phantom-render has no native
/// Oniguruma dependency (D6 keeps it scoped to link config).
pub trait Regex {
    fn search(&self, haystack: &str, offset: usize) -> Option<(usize, usize)>;
}

/// A link configuration needed for renderers.
pub struct Link<R: Regex> {
    pub regex: R,
    pub highlight: Highlight,
}

impl<R: Regex> Link<R> {
    /// Returns true if this link's highlight condition matches the mouse.
    fn active(&self, mouse_viewport: bool, mouse_mods: Mods) -> bool {
        match self.highlight {
            Highlight::Always => true,
            Highlight::AlwaysMods(v) => mouse_mods.equal(v),
            Highlight::Hover => mouse_viewport,
            Highlight::HoverMods(v) => mouse_viewport && mouse_mods.equal(v),
        }
    }
}

/// A set of links, matched against a viewport to determine if cells are part
/// of a link.
pub struct Set<R: Regex> {
    pub links: Vec<Link<R>>,
}

impl<R: Regex> Set<R> {
    /// Fast path used by upstream: if no link is active, the caller skips
    /// building the string and byte-to-cell map entirely.
    pub fn anyActive(&self, mouse_viewport: bool, mouse_mods: Mods) -> bool {
        self.links.iter().any(|link| link.active(mouse_viewport, mouse_mods))
    }

    /// Returns the byte ranges of all active matches in `text`, mirroring the
    /// `renderCellMap` loop. The caller maps byte ranges to cells via the
    /// render state's string map.
    pub fn matchRanges(
        &self,
        text: &str,
        mouse: &Mouse,
    ) -> Vec<(usize, usize)> {
        if self.links.is_empty() { return Vec::new(); }
        let hovering = mouse.point.is_some();
        if !self.anyActive(hovering, mouse.mods) { return Vec::new(); }

        let mut result = Vec::new();
        for link in &self.links {
            if !link.active(hovering, mouse.mods) { continue; }
            let mut offset = 0usize;
            while offset < text.len() {
                let (start, end) = match link.regex.search(text, offset) {
                    Some(v) => v,
                    None => break,
                };
                result.push((offset + start, offset + end));
                // Advance by the number of bytes in the match.
                offset = offset + end;
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Literal(&'static str);
    impl Regex for Literal {
        fn search(&self, haystack: &str, offset: usize) -> Option<(usize, usize)> {
            let rest = &haystack.as_bytes()[offset..];
            let needle = self.0.as_bytes();
            if needle.is_empty() { return None; }
            rest.windows(needle.len()).position(|w| w == needle).map(|p| (p, p + needle.len()))
        }
    }

    // Parity signal for the ported active/highlight logic (not upstream test).
    #[test]
    fn active_highlight_conditions() {
        let link = Link {
            regex: Literal("AB"),
            highlight: Highlight::Always,
        };
        assert!(link.active(false, Mods::default()));
        let link = Link {
            regex: Literal("AB"),
            highlight: Highlight::Hover,
        };
        assert!(!link.active(false, Mods::default()));
        assert!(link.active(true, Mods::default()));
        let mods = Mods { ctrl: true, ..Default::default() };
        let link = Link {
            regex: Literal("AB"),
            highlight: Highlight::AlwaysMods(mods),
        };
        assert!(!link.active(true, Mods::default()));
        assert!(link.active(true, mods));
    }
}
