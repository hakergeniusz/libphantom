// SPDX-License-Identifier: MIT
// Upstream: src/font/discovery.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Font discovery: descriptor, fontconfig backend, CoreText/Windows deferred.

use crate::font::face::Variation;
use crate::font::Error;

/// Descriptor is used to search for fonts. The only required field is
/// "family". The rest are ignored unless set to a non-zero value.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Descriptor {
    pub family: Option<String>,
    pub style: Option<String>,
    pub codepoint: u32,
    pub size: f32,
    pub bold: bool,
    pub italic: bool,
    pub monospace: bool,
    pub variations: Vec<Variation>,
}

/// Hash the descriptor. Mirrors `Descriptor.hash` (autoHash with deep string
/// hashing). The port uses FNV-1a over the same fields; only relative hash
/// identity is observable upstream.
impl Descriptor {
    pub fn hash_into(&self, hash: &mut u64) {
        fn mix(hash: &mut u64, bytes: &[u8]) {
            for &b in bytes {
                *hash ^= b as u64;
                *hash = hash.wrapping_mul(0x100000001b3);
            }
            *hash ^= 0xff;
            *hash = hash.wrapping_mul(0x100000001b3);
        }
        mix(hash, self.family.as_deref().unwrap_or("").as_bytes());
        mix(hash, self.style.as_deref().unwrap_or("").as_bytes());
        mix(hash, &self.codepoint.to_ne_bytes());
        mix(hash, &self.size.to_bits().to_ne_bytes());
        mix(hash, &[self.bold as u8, self.italic as u8, self.monospace as u8]);
        mix(hash, &(self.variations.len() as u64).to_ne_bytes());
        for variation in &self.variations {
            mix(hash, &variation.id.as_u32().to_ne_bytes());
            mix(hash, &(variation.value as i64).to_ne_bytes());
        }
    }

    /// Returns a hash code that can be used to uniquely identify this action.
    pub fn hashcode(&self) -> u64 {
        let mut hash = 0xcbf29ce484222325u64;
        self.hash_into(&mut hash);
        hash
    }
}


// ---------------------------------------------------------------------------
// Native fontconfig backend (yeslogic-fontconfig-sys 6.0.1 + pinned 2.18.3).
// Faithful translation of src/font/discovery.zig Fontconfig and
// src/font/DeferredFace.zig's fontconfig path.
// ---------------------------------------------------------------------------

use fontconfig_sys as fc;

/// fontconfig.DeferredFace (DeferredFace.zig), the fontconfig variant.
pub struct DeferredFace {
    file: std::ffi::CString,
    index: i32,
    charset: *mut fc::FcCharSet,
    family: Option<std::ffi::CString>,
}

impl DeferredFace {
    /// DeferredFace.name (DeferredFace.zig): the family string.
    pub fn name<'a>(&self, buf: &'a mut [u8]) -> Result<&'a [u8], Error> {
        if let Some(family) = &self.family {
            let bytes = family.as_bytes();
            let n = bytes.len().min(buf.len());
            buf[..n].copy_from_slice(&bytes[..n]);
            return Ok(&buf[..n]);
        }
        Ok(&buf[..0])
    }

    /// DeferredFace.hasCodepoint: the pattern charset predicate.
    pub fn has_codepoint(&self, cp: u32, _p: Option<crate::font::Presentation>) -> bool {
        if self.charset.is_null() {
            return false;
        }
        unsafe { fc::FcCharSetHasChar(self.charset, cp) != 0 }
    }

    /// DeferredFace.load: create an FT face from the discovered file/index.
    pub fn load(&self, lib: &crate::font::face::freetype::Library, size: crate::font::face::DesiredSize) -> Result<crate::font::face::freetype::Face, crate::font::face::freetype::Error> {
        use crate::font::face::{FreetypeLoadFlags, Options};
        // The FT face init path needs a memory face; read the file bytes.
        let bytes = std::fs::read(self.file.as_c_str().to_str().unwrap_or("")).map_err(|_| crate::font::face::freetype::Error::InvalidArgument)?;
        crate::font::face::freetype::Face::init(lib, &bytes, Options { size, freetype_load_flags: FreetypeLoadFlags {} })
    }

    pub fn deinit(self) {
        if !self.charset.is_null() {
            unsafe { fc::FcCharSetDestroy(self.charset) };
        }
    }
}

/// Fontconfig discovery backend (discovery.zig:248).
pub struct Fontconfig {
    fc_config: *mut fc::FcConfig,
}

impl Fontconfig {
    pub fn init(lib: &crate::font::face::freetype::Library) -> Fontconfig {
        let _ = lib;
        unsafe {
            fc::FcInit();
        }
        Fontconfig {
            fc_config: unsafe { fc::FcInitLoadConfigAndFonts() },
        }
    }

    pub fn deinit(self) {
        unsafe {
            fc::FcConfigDestroy(self.fc_config);
        }
    }

    /// Fontconfig.discover (discovery.zig:264).
    pub fn discover(&self, desc: Descriptor) -> Result<DiscoverIterator, FontconfigError> {
        let pat = unsafe { fc::FcPatternCreate() };
        if pat.is_null() {
            return Err(FontconfigError::FontConfigFailed);
        }
        unsafe {
            if let Some(family) = &desc.family {
                if let Ok(c) = std::ffi::CString::new(family.as_bytes()) {
                    fc::FcPatternAddString(pat, fc::constants::FC_FAMILY.as_ptr(), c.as_ptr() as *const u8);
                }
            }
            if let Some(style) = &desc.style {
                if let Ok(c) = std::ffi::CString::new(style.as_bytes()) {
                    fc::FcPatternAddString(pat, fc::constants::FC_STYLE.as_ptr(), c.as_ptr() as *const u8);
                }
            }
            if desc.codepoint > 0 {
                let cs = fc::FcCharSetCreate();
                fc::FcCharSetAddChar(cs, desc.codepoint);
                fc::FcPatternAddCharSet(pat, fc::constants::FC_CHARSET.as_ptr(), cs);
                fc::FcCharSetDestroy(cs);
            }
            if desc.size > 0.0 {
                fc::FcPatternAddInteger(pat, fc::constants::FC_SIZE.as_ptr(), desc.size.round() as i32);
            }
            if desc.bold {
                fc::FcPatternAddInteger(pat, fc::constants::FC_WEIGHT.as_ptr(), fc::constants::FC_WEIGHT_BOLD);
            }
            if desc.italic {
                fc::FcPatternAddInteger(pat, fc::constants::FC_SLANT.as_ptr(), fc::constants::FC_SLANT_ITALIC);
            }
            fc::FcPatternAddInteger(pat, fc::constants::FC_SPACING.as_ptr(), fc::constants::FC_MONO);
            fc::FcConfigSubstitute(self.fc_config, pat, fc::FcMatchPattern);
            fc::FcDefaultSubstitute(pat);
        }
        let mut result = fc::FcResultNoMatch;
        let set = unsafe { fc::FcFontSort(self.fc_config, pat, 0, std::ptr::null_mut(), &mut result) };
        if set.is_null() || result != fc::FcResultMatch {
            unsafe { fc::FcPatternDestroy(pat) };
            return Err(FontconfigError::FontConfigFailed);
        }
        let nfont = unsafe { (*set).nfont };
        let fonts_ptr = unsafe { (*set).fonts };
        let mut fonts = Vec::new();
        for i in 0..nfont.max(0) as usize {
            fonts.push(unsafe { *fonts_ptr.add(i) });
        }
        Ok(DiscoverIterator {
            config: self.fc_config,
            pattern: pat,
            set,
            fonts,
            i: 0,
        })
    }
}

#[derive(Debug)]
pub enum FontconfigError {
    FontConfigFailed,
}

/// Fontconfig.DiscoverIterator (discovery.zig:301).
pub struct DiscoverIterator {
    config: *mut fc::FcConfig,
    pattern: *mut fc::FcPattern,
    set: *mut fc::FcFontSet,
    fonts: Vec<*mut fc::FcPattern>,
    i: usize,
}

impl DiscoverIterator {
    pub fn deinit(mut self) {
        unsafe {
            fc::FcFontSetDestroy(self.set);
            fc::FcPatternDestroy(self.pattern);
        }
        self.fonts.clear();
    }

    pub fn next(&mut self) -> Result<Option<DeferredFace>, FontconfigError> {
        while self.i < self.fonts.len() {
            let font_pattern = unsafe {
                fc::FcFontRenderPrepare(self.config, self.pattern, self.fonts[self.i])
            };
            self.i += 1;
            if font_pattern.is_null() {
                continue;
            }
            let (file, index) = unsafe {
                let mut f: *mut fc::FcChar8 = std::ptr::null_mut();
                let mut idx: i32 = 0;
                let fr = fc::FcPatternGetString(font_pattern, fc::constants::FC_FILE.as_ptr(), 0, &mut f);
                let ir = fc::FcPatternGetInteger(font_pattern, fc::constants::FC_INDEX.as_ptr(), 0, &mut idx);
                if fr != fc::FcResultMatch || ir != fc::FcResultMatch || f.is_null() {
                    fc::FcPatternDestroy(font_pattern);
                    continue;
                }
                (std::ffi::CStr::from_ptr(f as *const i8).to_owned(), idx)
            };
            let family = unsafe {
                let mut f: *mut fc::FcChar8 = std::ptr::null_mut();
                if fc::FcPatternGetString(font_pattern, fc::constants::FC_FAMILY.as_ptr(), 0, &mut f) == fc::FcResultMatch && !f.is_null() {
                    Some(std::ffi::CStr::from_ptr(f as *const i8).to_owned())
                } else {
                    None
                }
            };
            let charset = unsafe {
                let mut cs: *mut fc::FcCharSet = std::ptr::null_mut();
                fc::FcPatternGetCharSet(font_pattern, fc::constants::FC_CHARSET.as_ptr(), 0, &mut cs);
                if cs.is_null() { std::ptr::null_mut() } else { fc::FcCharSetCopy(cs) }
            };
            unsafe { fc::FcPatternDestroy(font_pattern) };
            return Ok(Some(DeferredFace {
                file,
                index,
                charset,
                family,
            }));
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream: test "descriptor hash"
    #[test]
    fn descriptor_hash() {
        let d = Descriptor::default();
        assert_ne!(0, d.hashcode());
    }

    // upstream: test "descriptor hash family names"
    #[test]
    fn descriptor_hash_family_names() {
        let d1 = Descriptor {
            family: Some("A".into()),
            ..Default::default()
        };
        let d2 = Descriptor {
            family: Some("B".into()),
            ..Default::default()
        };
        assert_ne!(d1.hashcode(), d2.hashcode());
    }

    // upstream: test "fontconfig" (discovery.zig:1254)
    #[test]
    fn fontconfig_discovery() {
        let lib = crate::font::face::freetype::Library::init().unwrap();
        let fc = Fontconfig::init(&lib);
        let mut it = fc.discover(Descriptor { family: Some("monospace".into()), size: 12.0, ..Default::default() }).unwrap();
        while it.next().unwrap().is_some() {}
        it.deinit();
        fc.deinit();
        lib.deinit();
    }

    // upstream: test "fontconfig codepoint" (discovery.zig:1269)
    #[test]
    fn fontconfig_codepoint() {
        let lib = crate::font::face::freetype::Library::init().unwrap();
        let fc = Fontconfig::init(&lib);
        let mut it = fc.discover(Descriptor { codepoint: 'A' as u32, size: 12.0, ..Default::default() }).unwrap();
        let face = it.next().unwrap().expect("fontconfig must return a face for A");
        assert!(face.has_codepoint('A' as u32, None));
        assert!(face.has_codepoint('B' as u32, None));
        face.deinit();
        it.deinit();
        fc.deinit();
        lib.deinit();
    }

    // upstream: DeferredFace.zig:478 test "fontconfig"
    #[test]
    fn deferred_face_fontconfig() {
        use crate::font::face::DesiredSize;
        let lib = crate::font::face::freetype::Library::init().unwrap();
        let fc = Fontconfig::init(&lib);
        let def = {
            let mut it = fc.discover(Descriptor { family: Some("monospace".into()), size: 12.0, ..Default::default() }).unwrap();
            it.next().unwrap().expect("fontconfig must return a monospace face")
        };
        let mut buf = [0u8; 1024];
        let n = def.name(&mut buf).unwrap();
        assert!(!n.is_empty());
        let face = def.load(&lib, DesiredSize { points: 12.0, xdpi: 96, ydpi: 96 }).unwrap();
        assert!(face.glyph_index(' ' as u32).is_some());
        face.deinit();
        def.deinit();
        fc.deinit();
        lib.deinit();
    }
}
