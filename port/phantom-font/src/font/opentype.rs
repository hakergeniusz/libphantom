// SPDX-License-Identifier: MIT
// Upstream: src/font/opentype.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! OpenType table parsers (verbatim structure, ported from `src/font/opentype/`).

pub mod sfnt;
pub mod head;
pub mod hhea;
pub mod post;
pub mod os2;
pub mod glyf;
pub mod svg;

pub use glyf::Glyf;
pub use head::Head;
pub use hhea::Hhea;
pub use os2::OS2;
pub use post::Post;
pub use svg::SVG;

// upstream test { refAllDecls(@This()) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ref_all_decls() {
        // Touch every public type exactly as `refAllDecls` does.
        let _ = std::mem::size_of::<SFNT>();
        let _ = std::mem::size_of::<SVG>();
        let _ = std::mem::size_of::<OS2>();
        let _ = std::mem::size_of::<Post>();
        let _ = std::mem::size_of::<Hhea>();
        let _ = std::mem::size_of::<Head>();
        let _ = std::mem::size_of::<Glyf>();
    }
    use sfnt::SFNT;
}
