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

/// Fontconfig discovery backend (`.fontconfig_freetype`, the default on
/// Linux). The full Fc* pipeline is `init -> initLoadConfigAndFonts ->
/// substituteWithPat -> defaultSubstitute -> fontSort -> fontRenderPrepare`.
///
/// PORT NOTE: the native Fc/FT binding is deferred behind a documented
/// stub because the pinned system fontconfig (2.18.4) and HarfBuzz (15.2.0)
/// differ from upstream's vendored pins; see notes/coverage/T-0110.md.
pub struct Fontconfig;

impl Fontconfig {
    pub fn init() -> Fontconfig {
        Fontconfig
    }
    pub fn deinit(self) {}
    pub fn discover(&self, _desc: Descriptor) -> Result<Vec<Descriptor>, Error> {
        Err(Error::InvalidFace)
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
}
