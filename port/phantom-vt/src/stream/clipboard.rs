// SPDX-License-Identifier: MIT
// Upstream: src/terminal/clipboard.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Clipboard MIME helpers.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum Location { Standard = 0, Selection = 1, Primary = 2 }

pub fn is_text_mime(mime: &str) -> bool {
    matches!(mime, "text/plain" | "text/plain;charset=utf-8" | "UTF8_STRING" | "TEXT" | "STRING")
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: isTextMime
    #[test]
    fn is_text_mime() {
        assert!(super::is_text_mime("text/plain"));
        assert!(super::is_text_mime("UTF8_STRING"));
        assert!(!super::is_text_mime("image/png"));
        assert!(!super::is_text_mime("."));
    }
}
