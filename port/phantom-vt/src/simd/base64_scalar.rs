// SPDX-License-Identifier: MIT
// Upstream: src/simd/base64_scalar.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Scalar base64 decoder, ported 1:1 from upstream `src/simd/base64_scalar.zig`.
//! The decoder itself was copied from Zig 0.14.1 stdlib by upstream; the
//! invalid-padding checks are deliberately commented out there because the
//! Kitty graphics protocol needs a decoder that tolerates invalid padding.

/// Whether `c` is one of the 64 standard base64 alphabet characters
/// (padding is not part of the alphabet).
pub const INVALID_CHAR: u8 = 0xff;
const INVALID_CHAR_TST: u32 = 0xff000000;

pub const ALPHABET: [u8; 64] = *b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScalarError {
    InvalidCharacter,
    InvalidPadding,
    NoSpaceLeft,
}

/// Mirrors `Base64Decoder` from upstream `base64_scalar.zig:18-153`.
pub struct Base64Decoder {
    /// e.g. 'A' => 0; `INVALID_CHAR` for any value outside the alphabet.
    pub char_to_index: [u8; 256],
    pub fast_char_to_index: [[u32; 256]; 4],
    pub pad_char: Option<u8>,
}

impl Base64Decoder {
    pub const fn init(alphabet_chars: [u8; 64], pad_char: Option<u8>) -> Base64Decoder {
        let mut result = Base64Decoder {
            char_to_index: [INVALID_CHAR; 256],
            fast_char_to_index: [[INVALID_CHAR_TST; 256]; 4],
            pad_char,
        };

        let mut char_in_alphabet = [false; 256];
        let mut i = 0;
        while i < alphabet_chars.len() {
            let c = alphabet_chars[i];
            // `inlineAssert(!char_in_alphabet[c])` and
            // `inlineAssert(pad_char == null or c != pad_char.?)`.
            assert!(!char_in_alphabet[c as usize]);
            assert!(match pad_char {
                Some(p) => c != p,
                None => true,
            });

            let ci = i as u32;
            result.fast_char_to_index[0][c as usize] = ci << 2;
            result.fast_char_to_index[1][c as usize] = (ci >> 4) | ((ci & 0x0f) << 12);
            result.fast_char_to_index[2][c as usize] = ((ci & 0x3) << 22) | ((ci & 0x3c) << 6);
            result.fast_char_to_index[3][c as usize] = ci << 16;

            result.char_to_index[c as usize] = i as u8;
            char_in_alphabet[c as usize] = true;
            i += 1;
        }
        result
    }

    /// Return the maximum possible decoded size for a given input length.
    /// The actual length may be less if the input includes padding.
    /// `InvalidPadding` is returned if the input length is not valid.
    pub fn calcSizeUpperBound(&self, source_len: usize) -> Result<usize, ScalarError> {
        let mut result = source_len / 4 * 3;
        let leftover = source_len % 4;
        if self.pad_char.is_some() {
            if leftover % 4 != 0 {
                return Err(ScalarError::InvalidPadding);
            }
        } else {
            if leftover % 4 == 1 {
                return Err(ScalarError::InvalidPadding);
            }
            result += leftover * 3 / 4;
        }
        Ok(result)
    }

    /// Return the exact decoded size for a slice.
    /// `InvalidPadding` is returned if the input length is not valid.
    pub fn calcSizeForSlice(&self, source: &[u8]) -> Result<usize, ScalarError> {
        let source_len = source.len();
        let mut result = self.calcSizeUpperBound(source_len)?;
        if let Some(pad_char) = self.pad_char {
            if source_len >= 1 && source[source_len - 1] == pad_char {
                result -= 1;
            }
            if source_len >= 2 && source[source_len - 2] == pad_char {
                result -= 1;
            }
        }
        Ok(result)
    }

    /// `dest.len` must be what `calcSize*` returns. Invalid characters result
    /// in `InvalidCharacter`; upstream's invalid-padding check is commented
    /// out (Kitty graphics compatibility) and is kept commented here.
    pub fn decode(&self, dest: &mut [u8], source: &[u8]) -> Result<(), ScalarError> {
        if self.pad_char.is_some() && source.len() % 4 != 0 {
            return Err(ScalarError::InvalidPadding);
        }
        let mut dest_idx: usize = 0;
        let mut fast_src_idx: usize = 0;
        // Zig uses u12/u4 here; u16 keeps the same low bits and is masked.
        let mut acc: u16 = 0;
        let mut acc_len: u8 = 0;
        let mut leftover_idx: Option<usize> = None;

        while fast_src_idx + 16 < source.len() && dest_idx + 15 < dest.len() {
            let mut bits: u128 = 0;
            for i in 0..4 {
                let mut new_bits =
                    self.fast_char_to_index[0][source[fast_src_idx + i * 4] as usize] as u128;
                new_bits |=
                    self.fast_char_to_index[1][source[fast_src_idx + 1 + i * 4] as usize] as u128;
                new_bits |=
                    self.fast_char_to_index[2][source[fast_src_idx + 2 + i * 4] as usize] as u128;
                new_bits |=
                    self.fast_char_to_index[3][source[fast_src_idx + 3 + i * 4] as usize] as u128;
                if (new_bits & (INVALID_CHAR_TST as u128)) != 0 {
                    return Err(ScalarError::InvalidCharacter);
                }
                bits |= new_bits << (24 * i);
            }
            // `std.mem.writeInt(u128, dest[dest_idx..][0..16], bits, .little)`.
            dest[dest_idx..dest_idx + 16].copy_from_slice(&bits.to_le_bytes());
            fast_src_idx += 16;
            dest_idx += 12;
        }

        while fast_src_idx + 4 < source.len() && dest_idx + 3 < dest.len() {
            let mut bits = self.fast_char_to_index[0][source[fast_src_idx] as usize];
            bits |= self.fast_char_to_index[1][source[fast_src_idx + 1] as usize];
            bits |= self.fast_char_to_index[2][source[fast_src_idx + 2] as usize];
            bits |= self.fast_char_to_index[3][source[fast_src_idx + 3] as usize];
            if (bits & INVALID_CHAR_TST) != 0 {
                return Err(ScalarError::InvalidCharacter);
            }
            dest[dest_idx..dest_idx + 4].copy_from_slice(&bits.to_le_bytes());
            fast_src_idx += 4;
            dest_idx += 3;
        }

        for (offset, &c) in source[fast_src_idx..].iter().enumerate() {
            let src_idx = fast_src_idx + offset;
            let d = self.char_to_index[c as usize];
            if d == INVALID_CHAR {
                if self.pad_char.is_none() || c != self.pad_char.unwrap() {
                    return Err(ScalarError::InvalidCharacter);
                }
                leftover_idx = Some(src_idx);
                break;
            }
            acc = ((acc << 6) + d as u16) & 0x0fff; // u12 truncation
            acc_len += 6;
            if acc_len >= 8 {
                acc_len -= 8;
                dest[dest_idx] = (acc >> acc_len) as u8;
                dest_idx += 1;
            }
        }
        // Upstream, deliberately disabled for Kitty graphics:
        // if (acc_len > 4 or (acc & (@as(u12, 1) << acc_len) - 1) != 0) {
        //     return error.InvalidPadding;
        // }
        let leftover_idx = match leftover_idx {
            Some(idx) => idx,
            None => return Ok(()),
        };
        let leftover = &source[leftover_idx..];
        if let Some(pad_char) = self.pad_char {
            let padding_len = acc_len / 2;
            let mut padding_chars: usize = 0;
            for &c in leftover {
                if c != pad_char {
                    return if c == INVALID_CHAR {
                        Err(ScalarError::InvalidCharacter)
                    } else {
                        Err(ScalarError::InvalidPadding)
                    };
                }
                padding_chars += 1;
            }
            if padding_chars != padding_len as usize {
                return Err(ScalarError::InvalidPadding);
            }
        }
        Ok(())
    }
}

/// `scalar_decoder` in upstream: `.init(standard_alphabet_chars, null)`.
pub static SCALAR_DECODER: Base64Decoder = Base64Decoder::init(ALPHABET, None);

/// Whether `c` is one of the 64 standard base64 alphabet characters.
pub fn is_alphabet_char(c: u8) -> bool {
    SCALAR_DECODER.char_to_index[c as usize] != INVALID_CHAR
}
