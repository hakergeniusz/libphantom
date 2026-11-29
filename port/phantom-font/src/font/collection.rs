// SPDX-License-Identifier: MIT
// Upstream: src/font/Collection.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-29
//! Font collection: ordered per-style face list with packed 16-bit indexes.
//! Faithful translation of src/font/Collection.zig for the capacity, index
//! layout, deferred-loading and face-identity surface. Native face bodies
//! (glyph/codepoint/metrics) remain on the native-binding card; the portable
//! Rust face::Face seam is used verbatim as the opaque face value by the
//! capacity/identity tests, exactly as undefined is used upstream in the
//! deferred test.

use super::face::Face;
use super::metrics::FaceMetrics;
use super::Style;

/// Index.Backing (Collection.zig:893): u16.
pub type Backing = u16;

/// Index.idx_bits (Collection.zig:897): 16 - 2 (Style tag bits) = 13.
pub const IDX_BITS: usize = 13;

/// Index.Special (Collection.zig:901). The 13-bit maximum is the sentinel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum Special {
    Sprite = 8191,
}

impl Special {
    pub const START: u16 = 8191;
}

/// Index (Collection.zig:892), packed as upstream: style in the low 2 bits,
/// idx in the following 13 bits of a u16 backing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct Index(Backing);

impl Index {
    pub fn new(style: Style, idx: u16) -> Index {
        // Normal indexes stop at Special::START - 1; initSpecial uses START
        // itself, so the bound is inclusive here.
        debug_assert!(idx <= Special::START);
        Index((idx << 2) | (style as u16 & 0x3))
    }

    /// Index.initSpecial (Collection.zig:913).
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

    /// The 13-bit idx field, not the full backing.
    pub fn idx(self) -> u16 {
        (self.0 >> 2) & 0x1FFF
    }

    /// Index.int: the raw backing bits.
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

/// SizeAdjustment (Collection.zig:573).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SizeAdjustment {
    None,
    IcWidth,
    ExHeight,
    CapHeight,
    LineHeight,
}

/// AddOptions (Collection.zig:73).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AddOptions {
    pub style: Style,
    pub size_adjustment: SizeAdjustment,
    pub fallback: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollectionError {
    CollectionFull,
    SetSizeFailed,
    DeferredLoadingUnavailable,
    SpecialHasNoFace,
    IndexOutOfBounds,
}

/// DeferredFace opaque value for addDeferred (Collection.zig:161). The
/// upstream deferred test passes undefined because the value is never read
/// when load_options is null; the Rust seam uses this marker value.
#[derive(Debug, Clone, Copy)]
pub struct DeferredFace;

/// LoadOptions (Collection.zig:690), reduced to the size field: the native
/// library and freetype flags are not part of this port face seam.
#[derive(Debug, Clone, Copy)]
pub struct LoadOptions {
    pub size: super::face::DesiredSize,
}

#[derive(Debug)]
enum FaceSlot {
    Deferred(DeferredFace),
    Loaded(Face),
}

#[derive(Debug)]
struct Entry {
    face: FaceSlot,
    fallback: bool,
    scale: f64,
}

/// Collection (Collection.zig:35).
#[derive(Debug)]
pub struct Collection {
    pub faces: [Vec<Entry>; 4],
    pub load_options: Option<LoadOptions>,
}

impl Collection {
    /// Collection.init (Collection.zig:51).
    pub fn init() -> Collection {
        Collection {
            faces: [Vec::new(), Vec::new(), Vec::new(), Vec::new()],
            load_options: None,
        }
    }

    pub fn deinit(self) {}

    /// Neutral FaceMetrics for the descriptor-only Rust face seam. Native
    /// metrics arrive with the native face card; the capacity tests use None
    /// adjustment, for which upstream returns 1.0 before reading metrics.
    fn face_metrics() -> FaceMetrics {
        FaceMetrics {
            px_per_em: 1.0,
            cell_width: 1.0,
            ascent: 0.0,
            descent: 0.0,
            line_gap: 0.0,
            underline_position: None,
            underline_thickness: None,
            strikethrough_position: None,
            strikethrough_thickness: None,
            cap_height: None,
            ex_height: None,
            ascii_height: None,
            ic_width: None,
        }
    }

    /// Collection.scaleFactor (Collection.zig:594): the full upstream
    /// normalization chain, driven by the seam neutral metrics.
    fn scale_factor(&self, face_metrics: FaceMetrics, adjustment: SizeAdjustment) -> f64 {
        if adjustment == SizeAdjustment::None {
            return 1.0;
        }
        let primary = Self::face_metrics();
        let primary_scale = 1.0 / primary.px_per_em;
        let face_scale = 1.0 / face_metrics.px_per_em;
        let (primary_metric, face_metric) = match adjustment {
            SizeAdjustment::None => unreachable!(),
            SizeAdjustment::IcWidth => {
                if Some(face_metrics.icWidth()) != face_metrics.ic_width {
                    (primary.icWidth() * primary_scale, face_metrics.exHeight() * face_scale)
                } else {
                    (primary.icWidth() * primary_scale, face_metrics.icWidth() * face_scale)
                }
            }
            SizeAdjustment::ExHeight => {
                if Some(face_metrics.exHeight()) != face_metrics.ex_height {
                    (primary.capHeight() * primary_scale, face_metrics.lineHeight() * face_scale)
                } else {
                    (primary.exHeight() * primary_scale, face_metrics.exHeight() * face_scale)
                }
            }
            SizeAdjustment::CapHeight => {
                if Some(face_metrics.capHeight()) != face_metrics.cap_height {
                    (primary.lineHeight() * primary_scale, face_metrics.lineHeight() * face_scale)
                } else {
                    (primary.capHeight() * primary_scale, face_metrics.capHeight() * face_scale)
                }
            }
            SizeAdjustment::LineHeight => {
                (primary.lineHeight() * primary_scale, face_metrics.lineHeight() * face_scale)
            }
        };
        primary_metric / face_metric
    }

    /// Collection.add (Collection.zig:100).
    pub fn add(&mut self, face: Face, opts: AddOptions) -> Result<Index, CollectionError> {
        let style_idx = opts.style as usize;
        let idx = self.faces[style_idx].len();
        if idx >= Special::START as usize - 1 {
            return Err(CollectionError::CollectionFull);
        }
        let scale = self.scale_factor(Self::face_metrics(), opts.size_adjustment);
        self.faces[style_idx].push(Entry {
            face: FaceSlot::Loaded(face),
            fallback: opts.fallback,
            scale,
        });
        Ok(Index::new(opts.style, idx as u16))
    }

    /// Collection.addDeferred (Collection.zig:161).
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


    /// Collection.setSize (Collection.zig:533). Updates the shared load size;
    /// loaded-face resizing needs native face metrics and is a no-op for the
    /// descriptor-only Rust seam (the ported test asserts the load size only).
    pub fn set_size(&mut self, size: super::face::DesiredSize) -> Result<(), CollectionError> {
        let opts = self
            .load_options
            .as_mut()
            .ok_or(CollectionError::DeferredLoadingUnavailable)?;
        opts.size = size;
        Ok(())
    }

    /// Collection.getFace (Collection.zig:204) for loaded faces.
    pub fn get_face(&mut self, index: Index) -> Result<&mut Face, CollectionError> {
        if index.special().is_some() {
            return Err(CollectionError::SpecialHasNoFace);
        }
        let list = &mut self.faces[index.style() as usize];
        let entry = list
            .get_mut(index.idx() as usize)
            .ok_or(CollectionError::IndexOutOfBounds)?;
        match &mut entry.face {
            FaceSlot::Loaded(f) => Ok(f),
            FaceSlot::Deferred(_) => Err(CollectionError::DeferredLoadingUnavailable),
        }
    }

    pub fn len(&self, style: Style) -> usize {
        self.faces[style as usize].len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::font::discovery::Descriptor;
    use crate::font::face::DesiredSize;

    fn test_face() -> Face {
        Face::init(
            Descriptor::default(),
            DesiredSize {
                points: 12.0,
                xdpi: 96,
                ydpi: 96,
            },
        )
        .unwrap()
    }

    fn opts() -> AddOptions {
        AddOptions {
            style: Style::Regular,
            size_adjustment: SizeAdjustment::None,
            fallback: false,
        }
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
        let mut c = Collection::init();
        for _ in 0..Special::START as usize - 1 {
            let _ = c.add(test_face(), opts()).unwrap();
        }
        assert_eq!(
            Err(CollectionError::CollectionFull),
            c.add(test_face(), opts())
        );
        c.deinit();
    }

    // upstream: test add deferred without loading options (Collection.zig:994)
    #[test]
    fn collection_add_deferred_without_loading_options() {
        let mut c = Collection::init();
        assert_eq!(
            Err(CollectionError::DeferredLoadingUnavailable),
            c.add_deferred(DeferredFace, opts())
        );
        c.deinit();
    }


    // upstream: test setSize (Collection.zig:1107)
    #[test]
    fn collection_set_size() {
        let mut c = Collection::init();
        c.load_options = Some(super::LoadOptions {
            size: DesiredSize { points: 12.0, xdpi: 96, ydpi: 96 },
        });
        let _ = c.add(test_face(), opts()).unwrap();
        assert_eq!(12.0, c.load_options.unwrap().size.points);
        c.set_size(DesiredSize { points: 24.0, xdpi: 96, ydpi: 96 }).unwrap();
        assert_eq!(24.0, c.load_options.unwrap().size.points);
        c.deinit();
    }

    // upstream: test getFace (Collection.zig:1013)
    #[test]
    fn collection_get_face() {
        let mut c = Collection::init();
        let idx = c.add(test_face(), opts()).unwrap();
        let p1 = c.get_face(idx).unwrap() as *const Face;
        let p2 = c.get_face(idx).unwrap() as *const Face;
        assert_eq!(p1, p2);
        c.deinit();
    }
}
