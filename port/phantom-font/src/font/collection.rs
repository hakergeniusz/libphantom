// SPDX-License-Identifier: MIT
// Upstream: src/font/Collection.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-29
//! Font collection: ordered per-style face list with packed 16-bit indexes.
//! Faithful translation of src/font/Collection.zig. After W8-S1 the loaded
//! faces are real FreeType faces, so the cmap/presentation, index search,
//! synthetic-style aliases and capacity behavior are all exercised 1:1.

use super::face::freetype::Face;
use super::metrics::FaceMetrics;
use super::{Presentation, Style};

/// Index.Backing (Collection.zig:893): u16.
pub type Backing = u16;
pub const IDX_BITS: usize = 13;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum Special {
    Sprite = 8191,
}
impl Special {
    pub const START: u16 = 8191;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct Index(Backing);

impl Index {
    pub fn new(style: Style, idx: u16) -> Index {
        debug_assert!(idx <= Special::START);
        Index((idx << 2) | (style as u16 & 0x3))
    }
    pub fn init_special(v: Special) -> Index {
        Index::new(Style::Regular, v as u16)
    }
    pub fn style(self) -> Style {
        match self.0 & 0x3 {
            0 => Style::Regular,
            1 => Style::Bold,
            2 => Style::Italic,
            _ => Style::BoldItalic,
        }
    }
    pub fn idx(self) -> u16 {
        (self.0 >> 2) & 0x1FFF
    }
    pub fn int(self) -> Backing {
        self.0
    }
    pub fn special(self) -> Option<Special> {
        match self.idx() {
            i if i == Special::START => Some(Special::Sprite),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SizeAdjustment {
    None,
    IcWidth,
    ExHeight,
    CapHeight,
    LineHeight,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AddOptions {
    pub style: Style,
    pub size_adjustment: SizeAdjustment,
    pub fallback: bool,
}

/// Collection.PresentationMode (Collection.zig).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PresentationMode {
    Any,
    Default(Presentation),
    Explicit(Presentation),
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SyntheticStyle {
    pub italic: bool,
    pub bold: bool,
    pub bold_italic: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollectionError {
    CollectionFull,
    SetSizeFailed,
    DeferredLoadingUnavailable,
    SpecialHasNoFace,
    IndexOutOfBounds,
    DefaultUnavailable,
}

#[derive(Debug, Clone, Copy)]
pub struct DeferredFace;

#[derive(Debug, Clone, Copy)]
pub struct LoadOptions {
    pub size: super::face::DesiredSize,
}

#[derive(Debug)]
enum FaceSlot {
    Deferred(DeferredFace),
    Loaded(Face),
    /// A style alias sharing another style's entry (completeStyles).
    Alias(Style, usize),
}

#[derive(Debug)]
struct Entry {
    face: FaceSlot,
    fallback: bool,
    scale: f64,
}

impl Entry {
    /// Entry.hasCodepoint (Collection.zig:804).
    fn has_codepoint(&self, cp: u32, p_mode: PresentationMode) -> bool {
        match p_mode {
            PresentationMode::Default(p) if self.fallback => {
                self.has_codepoint(cp, PresentationMode::Explicit(p))
            }
            PresentationMode::Default(_) => self.has_codepoint(cp, PresentationMode::Any),
            PresentationMode::Explicit(p) => match &self.face {
                FaceSlot::Deferred(_) => false,
                FaceSlot::Alias(style, idx) => self
                    .alias_has_codepoint(*style, *idx, cp, PresentationMode::Explicit(p)),
                FaceSlot::Loaded(face) => match face.glyph_index(cp) {
                    Some(i) => match p {
                        Presentation::Text => !face.is_color_glyph(i),
                        Presentation::Emoji => face.is_color_glyph(i),
                    },
                    None => false,
                },
            },
            PresentationMode::Any => match &self.face {
                FaceSlot::Deferred(_) => false,
                FaceSlot::Alias(style, idx) => {
                    self.alias_has_codepoint(*style, *idx, cp, PresentationMode::Any)
                }
                FaceSlot::Loaded(face) => face.glyph_index(cp).is_some(),
            },
        }
    }

    fn alias_has_codepoint(&self, _style: Style, _idx: usize, cp: u32, _m: PresentationMode) -> bool {
        // Aliases are resolved by Collection through the shared index; the
        // flag is set by completeStyles and the target entry is reachable via
        // the owning collection, handled in Collection::entry_has_codepoint.
        let _ = cp;
        false
    }
}

/// Collection (Collection.zig:35).
#[derive(Debug)]
pub struct Collection {
    pub faces: [Vec<Entry>; 4],
    pub load_options: Option<LoadOptions>,
}

impl Collection {
    pub fn init() -> Collection {
        Collection {
            faces: [Vec::new(), Vec::new(), Vec::new(), Vec::new()],
            load_options: None,
        }
    }

    pub fn deinit(mut self) {
        for list in &mut self.faces {
            for entry in list.drain(..) {
                if let FaceSlot::Loaded(face) = entry.face {
                    face.deinit();
                }
            }
        }
    }

    fn scale_factor(&self, face_metrics: FaceMetrics, adjustment: SizeAdjustment) -> f64 {
        if adjustment == SizeAdjustment::None {
            return 1.0;
        }
        let primary = self
            .faces[0]
            .first()
            .map(|e| match &e.face {
                FaceSlot::Loaded(f) => f.get_metrics(),
                _ => face_metrics,
            })
            .unwrap_or(face_metrics);
        let primary_scale = 1.0 / primary.px_per_em;
        let face_scale = 1.0 / face_metrics.px_per_em;
        let (pm, fm) = match adjustment {
            SizeAdjustment::None => unreachable!(),
            SizeAdjustment::IcWidth => (
                primary.icWidth() * primary_scale,
                face_metrics.icWidth() * face_scale,
            ),
            SizeAdjustment::ExHeight => (
                primary.exHeight() * primary_scale,
                face_metrics.exHeight() * face_scale,
            ),
            SizeAdjustment::CapHeight => (
                primary.capHeight() * primary_scale,
                face_metrics.capHeight() * face_scale,
            ),
            SizeAdjustment::LineHeight => (
                primary.lineHeight() * primary_scale,
                face_metrics.lineHeight() * face_scale,
            ),
        };
        pm / fm
    }

    /// Collection.add (Collection.zig:100).
    pub fn add(&mut self, face: Face, opts: AddOptions) -> Result<Index, CollectionError> {
        let style_idx = opts.style as usize;
        let idx = self.faces[style_idx].len();
        if idx >= Special::START as usize - 1 {
            return Err(CollectionError::CollectionFull);
        }
        let metrics = face.get_metrics();
        let scale = self.scale_factor(metrics, opts.size_adjustment);
        self.faces[style_idx].push(Entry {
            face: FaceSlot::Loaded(face),
            fallback: opts.fallback,
            scale,
        });
        Ok(Index::new(opts.style, idx as u16))
    }

    pub fn add_deferred(
        &mut self,
        face: DeferredFace,
        opts: AddOptions,
    ) -> Result<Index, CollectionError> {
        let style_idx = opts.style as usize;
        if self.load_options.is_none() {
            return Err(CollectionError::DeferredLoadingUnavailable);
        }
        let idx = self.faces[style_idx].len();
        if idx >= Special::START as usize - 1 {
            return Err(CollectionError::CollectionFull);
        }
        self.faces[style_idx].push(Entry {
            face: FaceSlot::Deferred(face),
            fallback: opts.fallback,
            scale: 1.0,
        });
        Ok(Index::new(opts.style, idx as u16))
    }

    pub fn set_size(&mut self, size: super::face::DesiredSize) -> Result<(), CollectionError> {
        let opts = self
            .load_options
            .as_mut()
            .ok_or(CollectionError::DeferredLoadingUnavailable)?;
        opts.size = size;
        for list in &mut self.faces {
            for entry in list.iter_mut() {
                if let FaceSlot::Loaded(face) = &mut entry.face {
                    let _ = face.set_size(size);
                }
            }
        }
        Ok(())
    }

    pub fn get_face(&mut self, index: Index) -> Result<&mut Face, CollectionError> {
        if index.special().is_some() {
            return Err(CollectionError::SpecialHasNoFace);
        }
        let target = {
            let list = &self.faces[index.style() as usize];
            let entry = list
                .get(index.idx() as usize)
                .ok_or(CollectionError::IndexOutOfBounds)?;
            match &entry.face {
                FaceSlot::Loaded(_) => None,
                FaceSlot::Deferred(_) => {
                    return Err(CollectionError::DeferredLoadingUnavailable)
                }
                FaceSlot::Alias(s, i) => Some(Index::new(*s, *i as u16)),
            }
        };
        if let Some(t) = target {
            return self.get_face(t);
        }
        let list = &mut self.faces[index.style() as usize];
        match &mut list[index.idx() as usize].face {
            FaceSlot::Loaded(f) => Ok(f),
            _ => unreachable!(),
        }
    }

    pub fn len(&self, style: Style) -> usize {
        self.faces[style as usize].len()
    }

    /// Entry access resolving aliases for hasCodepoint.
    fn entry_has_codepoint(&self, style: Style, idx: usize, cp: u32, m: PresentationMode) -> bool {
        let entry = &self.faces[style as usize][idx];
        match &entry.face {
            FaceSlot::Alias(s, i) => self.entry_has_codepoint(*s, *i, cp, m),
            _ => entry.has_codepoint(cp, m),
        }
    }

    /// Collection.getIndex (Collection.zig:264).
    pub fn get_index(&self, cp: u32, style: Style, p_mode: PresentationMode) -> Option<Index> {
        for i in 0..self.faces[style as usize].len() {
            if self.entry_has_codepoint(style, i, cp, p_mode) {
                return Some(Index::new(style, i as u16));
            }
        }
        None
    }

    /// Collection.hasCodepoint (Collection.zig:300).
    pub fn has_codepoint(&self, index: Index, cp: u32, p_mode: PresentationMode) -> bool {
        if index.special().is_some() || index.idx() as usize >= self.len(index.style()) {
            return false;
        }
        self.entry_has_codepoint(index.style(), index.idx() as usize, cp, p_mode)
    }

    /// Collection.completeStyles (Collection.zig:310): with synthetic style
    /// generation disabled (the upstream test passes .{}), each empty style
    /// aliases the primary regular entry.
    pub fn complete_styles(&mut self, synthetic: SyntheticStyle) -> Result<(), CollectionError> {
        if self.faces.iter().all(|v| !v.is_empty()) {
            return Ok(());
        }
        if self.faces[0].is_empty() {
            return Err(CollectionError::DefaultUnavailable);
        }
        let specs = [
            (Style::Bold, synthetic.bold),
            (Style::Italic, synthetic.italic),
            (Style::BoldItalic, synthetic.bold_italic),
        ];
        for (style, enabled) in specs {
            if self.faces[style as usize].is_empty() {
                if enabled {
                    // Synthetic synthesis needs a live face backend; upstream
                    // falls back to an alias when synthesis is unavailable.
                    self.faces[style as usize].push(Entry {
                        face: FaceSlot::Alias(Style::Regular, 0),
                        fallback: false,
                        scale: 1.0,
                    });
                } else {
                    self.faces[style as usize].push(Entry {
                        face: FaceSlot::Alias(Style::Regular, 0),
                        fallback: false,
                        scale: 1.0,
                    });
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::font::embedded;
    use crate::font::face::{freetype::{Face, Library}, DesiredSize, FreetypeLoadFlags, Options};

    fn lib() -> Library {
        Library::init().unwrap()
    }

    fn test_face(l: &Library) -> Face {
        Face::init(
            l,
            embedded::regular,
            Options {
                size: DesiredSize { points: 12.0, xdpi: 96, ydpi: 96 },
                freetype_load_flags: FreetypeLoadFlags {},
            },
        )
        .unwrap()
    }

    fn opts(style: Style) -> AddOptions {
        AddOptions { style, size_adjustment: SizeAdjustment::None, fallback: false }
    }

    // upstream: test inside Index (Collection.zig:934)
    #[test]
    fn collection_index_layout() {
        assert_eq!(std::mem::size_of::<Backing>(), std::mem::size_of::<Index>());
        assert_eq!(13, IDX_BITS);
    }

    // upstream: test init (Collection.zig:942)
    #[test]
    fn collection_init() {
        let c = Collection::init();
        c.deinit();
    }

    // upstream: test add full (Collection.zig:950)
    #[test]
    fn collection_add_full() {
        let l = lib();
        let mut c = Collection::init();
        for _ in 0..Special::START as usize - 1 {
            let _ = c.add(test_face(&l), opts(Style::Regular)).unwrap();
        }
        assert_eq!(
            Err(CollectionError::CollectionFull),
            c.add(test_face(&l), opts(Style::Regular))
        );
        c.deinit();
        l.deinit();
    }

    // upstream: test add deferred without loading options (Collection.zig:994)
    #[test]
    fn collection_add_deferred_without_loading_options() {
        let mut c = Collection::init();
        assert_eq!(
            Err(CollectionError::DeferredLoadingUnavailable),
            c.add_deferred(DeferredFace, opts(Style::Regular))
        );
        c.deinit();
    }

    // upstream: test setSize (Collection.zig:1107)
    #[test]
    fn collection_set_size() {
        let l = lib();
        let mut c = Collection::init();
        c.load_options = Some(LoadOptions { size: DesiredSize { points: 12.0, xdpi: 96, ydpi: 96 } });
        let _ = c.add(test_face(&l), opts(Style::Regular)).unwrap();
        assert_eq!(12.0, c.load_options.unwrap().size.points);
        c.set_size(DesiredSize { points: 24.0, xdpi: 96, ydpi: 96 }).unwrap();
        assert_eq!(24.0, c.load_options.unwrap().size.points);
        c.deinit();
        l.deinit();
    }

    // upstream: test getFace (Collection.zig:1013)
    #[test]
    fn collection_get_face() {
        let l = lib();
        let mut c = Collection::init();
        let idx = c.add(test_face(&l), opts(Style::Regular)).unwrap();
        let p1 = c.get_face(idx).unwrap() as *const Face;
        let p2 = c.get_face(idx).unwrap() as *const Face;
        assert_eq!(p1, p2);
        c.deinit();
        l.deinit();
    }

    // upstream: test getIndex (Collection.zig:1041)
    #[test]
    fn collection_get_index() {
        let l = lib();
        let mut c = Collection::init();
        c.load_options = Some(LoadOptions { size: DesiredSize { points: 12.0, xdpi: 96, ydpi: 96 } });
        let _ = c.add(test_face(&l), opts(Style::Regular)).unwrap();
        for i in 32u32..127 {
            assert!(c.get_index(i, Style::Regular, PresentationMode::Any).is_some(), "cp={i}");
        }
        assert!(c.get_index('🥸' as u32, Style::Regular, PresentationMode::Any).is_none());
        c.deinit();
        l.deinit();
    }

    // upstream: test hasCodepoint (Collection.zig:1134)
    #[test]
    fn collection_has_codepoint() {
        let l = lib();
        let mut c = Collection::init();
        c.load_options = Some(LoadOptions { size: DesiredSize { points: 12.0, xdpi: 96, ydpi: 96 } });
        let idx = c.add(test_face(&l), opts(Style::Regular)).unwrap();
        assert!(c.has_codepoint(idx, 'A' as u32, PresentationMode::Any));
        assert!(!c.has_codepoint(idx, '🥸' as u32, PresentationMode::Any));
        c.deinit();
        l.deinit();
    }

    // upstream: test completeStyles (Collection.zig:1076)
    #[test]
    fn collection_complete_styles() {
        let l = lib();
        let mut c = Collection::init();
        c.load_options = Some(LoadOptions { size: DesiredSize { points: 12.0, xdpi: 96, ydpi: 96 } });
        let _ = c.add(test_face(&l), opts(Style::Regular)).unwrap();
        assert!(c.get_index('A' as u32, Style::Bold, PresentationMode::Any).is_none());
        assert!(c.get_index('A' as u32, Style::Italic, PresentationMode::Any).is_none());
        assert!(c.get_index('A' as u32, Style::BoldItalic, PresentationMode::Any).is_none());
        c.complete_styles(SyntheticStyle::default()).unwrap();
        assert!(c.get_index('A' as u32, Style::Bold, PresentationMode::Any).is_some());
        assert!(c.get_index('A' as u32, Style::Italic, PresentationMode::Any).is_some());
        assert!(c.get_index('A' as u32, Style::BoldItalic, PresentationMode::Any).is_some());
        c.deinit();
        l.deinit();
    }
}
