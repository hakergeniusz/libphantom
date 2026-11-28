// SPDX-License-Identifier: MIT
// Upstream: src/terminal/x11_color.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! The X11 rgb.txt color table. Mirrors upstream `src/terminal/x11_color.zig`.
//! The embedded `res/rgb.txt` data is copied verbatim from
//! `upstream/src/terminal/res/rgb.txt` (MIT/X11 licensed, sourced from the
//! X11 project) with its attribution preserved here.

use super::color::Rgb;
use std::collections::HashMap;
use std::sync::OnceLock;

/// A single X11 color entry.
#[derive(Debug, Clone, Copy)]
pub struct Entry {
    /// Color name. Kept with a trailing NUL so it can be exposed through
    /// the C API without runtime allocation.
    pub name: &'static str,
    pub name_z: &'static [u8],
    pub color: Rgb,
}

/// All X11 colors in rgb.txt file order.
pub fn entries() -> &'static [Entry] {
    static ENTRIES: OnceLock<Vec<Entry>> = OnceLock::new();
    ENTRIES.get_or_init(|| {
        let mut result: Vec<Entry> = Vec::new();
        // Parse the line. This is not very robust parsing, because we expect
        // a very exact format for rgb.txt.
        for raw_line in DATA.lines() {
            // Trim \r so this works with both LF and CRLF line endings.
            let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
            if line.is_empty() {
                continue;
            }
            let r: u8 = line[0..3].trim().parse().expect("bad rgb.txt entry");
            let g: u8 = line[4..7].trim().parse().expect("bad rgb.txt entry");
            let b: u8 = line[8..11].trim().parse().expect("bad rgb.txt entry");
            let name = line[12..].trim_matches(|c| c == ' ' || c == '\t');
            let mut name_z = name.as_bytes().to_vec();
            name_z.push(0);
            let name_z: &'static [u8] = Box::leak(name_z.into_boxed_slice());
            result.push(Entry {
                name,
                name_z,
                color: Rgb { r, g, b },
            });
        }
        result
    })
}

/// The map of all available X11 colors. Keys are lowercased so lookups are
/// ASCII case-insensitive, matching upstream's `eqlAsciiIgnoreCase`.
pub fn map() -> &'static HashMap<String, Rgb> {
    static MAP: OnceLock<HashMap<String, Rgb>> = OnceLock::new();
    MAP.get_or_init(|| {
        let mut result = HashMap::with_capacity(entries().len());
        for entry in entries() {
            result.insert(entry.name.to_ascii_lowercase(), entry.color);
        }
        result
    })
}

/// Look up a named color, ASCII case-insensitively.
pub fn get(name: &str) -> Option<Rgb> {
    map().get(&name.to_ascii_lowercase()).copied()
}

/// This is the rgb.txt file from the X11 project. This was last sourced
/// from: https://gitlab.freedesktop.org/xorg/app/rgb
const DATA: &str = include_str!("res/rgb.txt");

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: anonymous `test { }` block
    #[test]
    fn anonymous_map_lookup() {
        assert_eq!(None, get("nosuchcolor"));
        assert_eq!(Some(Rgb { r: 255, g: 255, b: 255 }), get("white"));
        assert_eq!(Some(Rgb { r: 0, g: 250, b: 154 }), get("medium spring green"));
        assert_eq!(Some(Rgb { r: 34, g: 139, b: 34 }), get("ForestGreen"));
        assert_eq!(Some(Rgb { r: 34, g: 139, b: 34 }), get("FoReStGReen"));
        assert_eq!(Some(Rgb { r: 0, g: 0, b: 0 }), get("black"));
        assert_eq!(Some(Rgb { r: 255, g: 0, b: 0 }), get("red"));
        assert_eq!(Some(Rgb { r: 0, g: 255, b: 0 }), get("green"));
        assert_eq!(Some(Rgb { r: 0, g: 0, b: 255 }), get("blue"));
        assert_eq!(Some(Rgb { r: 255, g: 255, b: 255 }), get("white"));
        assert_eq!(Some(Rgb { r: 124, g: 252, b: 0 }), get("lawngreen"));
        assert_eq!(Some(Rgb { r: 0, g: 250, b: 154 }), get("mediumspringgreen"));
        assert_eq!(Some(Rgb { r: 34, g: 139, b: 34 }), get("forestgreen"));
    }

    // upstream test: "entries"
    #[test]
    fn entries_() {
        let entries = entries();
        assert!(entries.len() > 700);
        for entry in entries {
            assert_eq!(Some(entry.color), get(entry.name));
            assert_eq!(0u8, entry.name_z[entry.name.len()]);
        }
        assert_eq!("snow", entries[0].name);
    }
}
