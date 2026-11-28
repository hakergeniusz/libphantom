// SPDX-License-Identifier: MIT
// Upstream: src/simd/vt.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Bulk UTF-8 decode until ESC, ported 1:1 from upstream `src/simd/vt.zig`.
//! The scalar decoder follows the W3C/Unicode "U+FFFD Substitution of
//! Maximal Subparts" algorithm. The upstream C++ kernel and the Zig
//! `@Vector` ASCII fast path are not used here (D8: scalar first).

use super::index_of::indexOf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecodeResult {
    pub consumed: usize,
    pub decoded: usize,

    /// Every consumed byte is ASCII (printable or a C0 control), so the
    /// decoded codepoints are just those bytes, `decoded == consumed`,
    /// and output may not have been written: read the input instead.
    /// When false, output holds the decoded codepoints.
    pub ascii: bool,
}

/// Kept as a seam alias: the W0 skeleton called this `Decoded`.
pub type Decoded = DecodeResult;

/// Upstream C++ kernel extern (D8: not ported in v1):
/// ```zig
/// extern "c" fn ghostty_simd_decode_utf8_until_control_seq(
///     input: [*]const u8, count: usize, output: [*]u32,
///     output_count: *usize, ascii: *bool,
/// ) usize;
/// ```
pub fn utf8DecodeUntilControlSeq(input: &[u8], output: &mut [u32]) -> DecodeResult {
    assert!(output.len() >= input.len());
    utf8DecodeUntilControlSeqScalar(input, output)
}

fn utf8DecodeUntilControlSeqScalar(input: &[u8], output: &mut [u32]) -> DecodeResult {
    // Find our escape.
    let idx = indexOf(input, 0x1B).unwrap_or(input.len());
    let decode = &input[0..idx];

    // Decode one item at a time, following the W3C/Unicode "U+FFFD
    // Substitution of Maximal Subparts" algorithm for ill-formed
    // subsequences.
    let mut decode_offset: usize = 0;
    let mut decode_count: usize = 0;
    let mut ascii = true;
    while decode_offset < decode.len() {
        let b0 = decode[decode_offset];

        // ASCII fast path. Upstream additionally runs a `@Vector` loop here
        // when `suggestVectorLength(u8)` is available even with simd=false;
        // the scalar-only port (D8) starts with the literal scalar loop.
        if b0 < 0x80 {
            while decode_offset < decode.len() {
                let b = decode[decode_offset];
                if b >= 0x80 {
                    break;
                }
                output[decode_count] = b as u32;
                decode_count += 1;
                decode_offset += 1;
            }
            continue;
        }

        ascii = false;

        // Continuation byte (80-BF) or invalid byte (C0-C1, F5-FF) as
        // lead: each is its own maximal subpart -> one FFFD per byte.
        if b0 < 0xC2 || b0 > 0xF4 {
            output[decode_count] = 0xFFFD;
            decode_count += 1;
            decode_offset += 1;
            continue;
        }

        // Multi-byte sequence. Only the first continuation byte has a
        // lead-dependent valid range per Unicode Table 3-7; later
        // continuation bytes are always 80-BF.
        let seq_len: usize = if b0 < 0xE0 {
            2
        } else if b0 < 0xF0 {
            3
        } else {
            4
        };
        let (cb1_lo, cb1_hi): (u8, u8) = match b0 {
            0xE0 => (0xA0, 0xBF),
            0xED => (0x80, 0x9F),
            0xF0 => (0x90, 0xBF),
            0xF4 => (0x80, 0x8F),
            _ => (0x80, 0xBF),
        };

        // Check how many continuation bytes form a valid prefix (the
        // maximal subpart), accumulating codepoint bits as we go. The
        // lead byte contributes its low 7-len bits.
        let mut cp: u32 = (b0 as u32) & (0x7Fu32 >> seq_len);
        let mut valid: usize = 1; // lead byte is valid
        while valid < seq_len {
            if decode_offset + valid >= decode.len() {
                // Cut off by end of decode region. If the region ends at
                // the true end of the input it may be completed by future
                // input, so stop without consuming these bytes. If it was
                // bounded by an ESC the sequence can never be completed;
                // the valid-so-far prefix is a maximal subpart.
                if decode.len() == input.len() {
                    return DecodeResult {
                        consumed: decode_offset,
                        decoded: decode_count,
                        ascii: false,
                    };
                }
                break;
            }
            let cb = decode[decode_offset + valid];
            let lo = if valid == 1 { cb1_lo } else { 0x80 };
            let hi = if valid == 1 { cb1_hi } else { 0xBF };
            if cb < lo || cb > hi {
                break;
            }
            cp = (cp << 6) | (cb & 0x3F) as u32;
            valid += 1;
        }

        if valid == seq_len {
            output[decode_count] = cp;
            decode_count += 1;
            decode_offset += seq_len;
        } else {
            // Incomplete/ill-formed: the maximal subpart (valid bytes)
            // maps to a single FFFD.
            output[decode_count] = 0xFFFD;
            decode_count += 1;
            decode_offset += valid;
        }
    }

    DecodeResult {
        consumed: decode_offset,
        decoded: decode_count,
        ascii,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tiny deterministic PRNG used by the ported differential test.
    /// Upstream uses `std.Random.DefaultPrng.init(0xf00dface)`; the
    /// seed, 10,000 iterations, three styles and length range match.
    struct Prng {
        s: u64,
    }
    impl Prng {
        fn next_u64(&mut self) -> u64 {
            self.s = self.s.wrapping_add(0x9E3779B97F4A7C15);
            let mut z = self.s;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
            z ^ (z >> 31)
        }
        fn at_most(&mut self, max: u64) -> u64 {
            self.next_u64() % (max + 1)
        }
    }

    // upstream test: "decode simd matches scalar" (@ c4b980b). Upstream
    // gates this with `if (comptime !options.simd) return error.SkipZigTest;`;
    // the Rust port is scalar-only, so it is ignored for the same reason and
    // the 10k-case differential fuzz remains a W3 optimization gate (D8).
    #[test]
    #[ignore = "upstream skips when simd=false; scalar path is the parity oracle (D8)"]
    fn decode_simd_matches_scalar() {
        let mut prng = Prng { s: 0xf00dface };
        let mut input = [0u8; 257];
        let mut out_simd = [0u32; 257];
        let mut out_scalar = [0u32; 257];

        for _ in 0..10_000 {
            let len = prng.at_most(input.len() as u64) as usize;
            let style = prng.at_most(2) as u8;
            for b in input[0..len].iter_mut() {
                *b = match style {
                    // Mostly ASCII with occasional specials.
                    0 => match prng.at_most(20) {
                        0 => 0x1B,
                        1 => prng.at_most(0x1F) as u8,
                        2 => prng.next_u64() as u8,
                        _ => (0x20 + prng.at_most(0x7E - 0x20)) as u8,
                    },
                    // Heavy multi-byte/invalid UTF-8.
                    1 => match prng.at_most(3) {
                        0 => (0x80 + prng.at_most(0xBF - 0x80)) as u8,
                        1 => (0xC0 + prng.at_most(0xFF - 0xC0)) as u8,
                        2 => 0x1B,
                        _ => (0x20 + prng.at_most(0x7E - 0x20)) as u8,
                    },
                    // Fully random bytes.
                    _ => prng.next_u64() as u8,
                };
            }

            let res_simd = utf8DecodeUntilControlSeq(&input[0..len], &mut out_simd);
            let res_scalar = utf8DecodeUntilControlSeqScalar(&input[0..len], &mut out_scalar);
            assert_eq!(
                res_scalar.consumed,
                res_simd.consumed,
                "input={:x?}",
                &input[0..len]
            );
            assert_eq!(
                res_scalar.decoded,
                res_simd.decoded,
                "input={:x?}",
                &input[0..len]
            );
            assert_eq!(
                res_scalar.ascii,
                res_simd.ascii,
                "input={:x?}",
                &input[0..len]
            );
            if res_simd.ascii {
                for (b, cp) in input[0..res_simd.consumed]
                    .iter()
                    .zip(out_scalar[0..res_scalar.decoded].iter())
                {
                    assert_eq!(*b as u32, *cp);
                }
            } else {
                assert_eq!(
                    &out_scalar[0..res_scalar.decoded],
                    &out_simd[0..res_simd.decoded]
                );
            }
        }
    }

    // upstream test: "decode no escape" (@ c4b980b)
    #[test]
    fn decode_no_escape() {
        let mut output = [0u32; 1024];
        // `comptime std.simd.repeat(128 * 5, "hello".*)`.
        let mut str = [0u8; 128 * 5];
        for chunk in str.chunks_exact_mut(5) {
            chunk.copy_from_slice(b"hello");
        }
        assert_eq!(
            DecodeResult {
                consumed: str.len(),
                decoded: str.len(),
                ascii: true,
            },
            utf8DecodeUntilControlSeq(&str, &mut output)
        );
    }

    // upstream test: "decode ASCII to escape" (@ c4b980b)
    #[test]
    fn decode_ASCII_to_escape() {
        let mut output = [0u32; 1024];
        let mut prefix = [0u8; 64 * 5];
        for chunk in prefix.chunks_exact_mut(5) {
            chunk.copy_from_slice(b"hello");
        }
        let mut payload = [0u8; 64 * 5];
        for chunk in payload.chunks_exact_mut(5) {
            chunk.copy_from_slice(b"world");
        }
        let mut str = [0u8; 64 * 5 + 1 + 64 * 5];
        str[0..prefix.len()].copy_from_slice(&prefix);
        str[prefix.len()] = 0x1B;
        str[prefix.len() + 1..].copy_from_slice(&payload);
        assert_eq!(
            DecodeResult {
                consumed: prefix.len(),
                decoded: prefix.len(),
                ascii: true,
            },
            utf8DecodeUntilControlSeq(&str, &mut output)
        );
    }

    // upstream test: "decode ASCII ends at ESC and non-ASCII" (@ c4b980b)
    #[test]
    fn decode_ASCII_ends_at_ESC_and_non_ASCII() {
        let mut input = [0u8; 130];
        let mut output = [0u32; 130];
        // An ESC or a non-ASCII byte at offsets on both sides of the
        // 16-, 32- and 64-byte chunk boundaries and in the scalar tail.
        let offsets = [0usize, 1, 15, 16, 17, 31, 32, 33, 63, 64, 65, 127, 128];
        for offset in offsets {
            for (i, b) in input.iter_mut().enumerate() {
                *b = (i % 0x80) as u8;
            }
            for b in input[0..offset].iter_mut() {
                if *b == 0x1B {
                    *b = b'x';
                }
            }

            input[offset] = 0x1B;
            assert_eq!(
                DecodeResult {
                    consumed: offset,
                    decoded: offset,
                    ascii: true,
                },
                utf8DecodeUntilControlSeq(&input, &mut output)
            );

            // A lone continuation byte decodes to U+FFFD, and the ASCII
            // before it is widened.
            input[offset] = 0x80;
            let end = indexOf(&input[offset..], 0x1B)
                .map(|e| offset + e)
                .unwrap_or(input.len());
            let res = utf8DecodeUntilControlSeq(&input, &mut output);
            assert_eq!(
                DecodeResult {
                    consumed: end,
                    decoded: end,
                    ascii: false,
                },
                res
            );
            for (i, (&b, &cp)) in input[0..end].iter().zip(output[0..end].iter()).enumerate() {
                assert_eq!(if i == offset { 0xFFFD } else { b as u32 }, cp);
            }
        }
    }

    // upstream test: "decode immediate esc sequence" (@ c4b980b)
    #[test]
    fn decode_immediate_esc_sequence() {
        let mut output = [0u32; 64];
        let str = b"\x1b[?5s";
        assert_eq!(
            DecodeResult {
                consumed: 0,
                decoded: 0,
                ascii: true,
            },
            utf8DecodeUntilControlSeq(str, &mut output)
        );
    }

    // upstream test: "decode incomplete UTF-8" (@ c4b980b)
    #[test]
    fn decode_incomplete_UTF8() {
        let mut output = [0u32; 64];
        // 2-byte truncated at end of buffer
        {
            let str = b"hello\xc2";
            assert_eq!(
                DecodeResult {
                    consumed: 5,
                    decoded: 5,
                    ascii: false,
                },
                utf8DecodeUntilControlSeq(str, &mut output)
            );
        }
        // 3-byte: \xe0 expects A0-BF next, but \x00 is not in range.
        // \xe0 is a maximal subpart of length 1 -> FFFD, then \x00 is ASCII NUL.
        {
            let str = b"hello\xe0\x00";
            let result = utf8DecodeUntilControlSeq(str, &mut output);
            assert_eq!(7usize, result.consumed);
            assert_eq!(7usize, result.decoded);
            assert_eq!(0xFFFDu32, output[5]);
            assert_eq!(0x00u32, output[6]);
        }
        // 4-byte truncated at end of buffer (F0 90 is valid so far)
        {
            let str = b"hello\xf0\x90";
            assert_eq!(
                DecodeResult {
                    consumed: 5,
                    decoded: 5,
                    ascii: false,
                },
                utf8DecodeUntilControlSeq(str, &mut output)
            );
        }
    }

    // upstream test: "decode invalid UTF-8" (@ c4b980b)
    #[test]
    fn decode_invalid_UTF8() {
        let mut output = [0u32; 64];
        // Invalid leading 2-byte sequence
        {
            let str = b"hello\xc2\x01";
            assert_eq!(
                DecodeResult {
                    consumed: 7,
                    decoded: 7,
                    ascii: false,
                },
                utf8DecodeUntilControlSeq(str, &mut output)
            );
        }
        // Replacement will only replace the invalid leading byte.
        assert_eq!(0xFFFDu32, output[5]);
        assert_eq!(0x01u32, output[6]);
    }

    // Per the maximal subpart spec, bytes F5-FF are each replaced with FFFD.
    // upstream test: "decode invalid leading byte is replaced" (@ c4b980b)
    #[test]
    fn decode_invalid_leading_byte_is_replaced() {
        let mut output = [0u32; 64];
        {
            let str = b"hello\xFF";
            let result = utf8DecodeUntilControlSeq(str, &mut output);
            assert_eq!(6usize, result.consumed);
            assert_eq!(6usize, result.decoded);
            assert_eq!(0xFFFDu32, output[5]);
        }
    }

    // upstream test: "decode invalid continuation in 3-byte sequence" (@ c4b980b)
    #[test]
    fn decode_invalid_continuation_in_3_byte_sequence() {
        let mut output = [0u32; 64];
        // \xe2 expects two continuation bytes, \x28 is not one
        {
            let str = b"hello\xe2\x28world";
            let result = utf8DecodeUntilControlSeq(str, &mut output);
            assert_eq!(12usize, result.decoded);
            assert_eq!(0xFFFDu32, output[5]);
            assert_eq!('(' as u32, output[6]);
            assert_eq!('w' as u32, output[7]);
        }
    }

    // upstream test: "decode invalid continuation in 4-byte sequence" (@ c4b980b)
    #[test]
    fn decode_invalid_continuation_in_4_byte_sequence() {
        let mut output = [0u32; 64];
        // \xf0\x90 is a valid prefix of a 4-byte sequence, but \x28 breaks it.
        {
            let str = b"hello\xf0\x90\x28world";
            let result = utf8DecodeUntilControlSeq(str, &mut output);
            assert_eq!(12usize, result.decoded);
            assert_eq!(0xFFFDu32, output[5]);
            assert_eq!('(' as u32, output[6]);
            assert_eq!('w' as u32, output[7]);
        }
    }

    // upstream test: "decode multiple consecutive invalid bytes" (@ c4b980b)
    #[test]
    fn decode_multiple_consecutive_invalid_bytes() {
        let mut output = [0u32; 64];
        // Each lone continuation byte is its own maximal subpart -> one FFFD each.
        {
            let str = b"a\x80\x80b";
            let result = utf8DecodeUntilControlSeq(str, &mut output);
            assert_eq!(4usize, result.decoded);
            assert_eq!('a' as u32, output[0]);
            assert_eq!(0xFFFDu32, output[1]);
            assert_eq!(0xFFFDu32, output[2]);
            assert_eq!('b' as u32, output[3]);
        }
        // C0 is an invalid lead byte (< C2), each byte gets its own FFFD.
        {
            let str = b"a\xc0\xc0b";
            let result = utf8DecodeUntilControlSeq(str, &mut output);
            assert_eq!(4usize, result.decoded);
            assert_eq!('a' as u32, output[0]);
            assert_eq!(0xFFFDu32, output[1]);
            assert_eq!(0xFFFDu32, output[2]);
            assert_eq!('b' as u32, output[3]);
        }
    }

    // upstream test: "decode unexpected continuation byte as lead" (@ c4b980b)
    #[test]
    fn decode_unexpected_continuation_byte_as_lead() {
        let mut output = [0u32; 64];
        // 0x80 is a continuation byte appearing as a lead byte
        {
            let str = b"a\x80b";
            let result = utf8DecodeUntilControlSeq(str, &mut output);
            assert_eq!(3usize, result.decoded);
            assert_eq!('a' as u32, output[0]);
            assert_eq!(0xFFFDu32, output[1]);
            assert_eq!('b' as u32, output[2]);
        }
    }

    // upstream test: "decode overlong 2-byte encoding" (@ c4b980b)
    #[test]
    fn decode_overlong_2_byte_encoding() {
        let mut output = [0u32; 64];
        // \xc0\xaf: C0 is invalid lead (< C2) -> FFFD, AF lone continuation -> FFFD
        {
            let str = b"a\xc0\xafb";
            let result = utf8DecodeUntilControlSeq(str, &mut output);
            assert_eq!(4usize, result.decoded);
            assert_eq!('a' as u32, output[0]);
            assert_eq!(0xFFFDu32, output[1]);
            assert_eq!(0xFFFDu32, output[2]);
            assert_eq!('b' as u32, output[3]);
        }
    }

    // upstream test: "decode surrogate half" (@ c4b980b)
    #[test]
    fn decode_surrogate_half() {
        let mut output = [0u32; 64];
        // \xed\xa0\x80 encodes U+D800. Per Table 3-7, after ED the next
        // byte must be 80-9F; A0 is out of range, so ED maps to FFFD.
        {
            let str = b"a\xed\xa0\x80b";
            let result = utf8DecodeUntilControlSeq(str, &mut output);
            assert_eq!(5usize, result.decoded);
            assert_eq!('a' as u32, output[0]);
            assert_eq!(0xFFFDu32, output[1]);
            assert_eq!(0xFFFDu32, output[2]);
            assert_eq!(0xFFFDu32, output[3]);
            assert_eq!('b' as u32, output[4]);
        }
    }

    // upstream test: "decode valid multibyte surrounded by invalid" (@ c4b980b)
    #[test]
    fn decode_valid_multibyte_surrounded_by_invalid() {
        let mut output = [0u32; 64];
        // \xc3\xa9 = é (U+00E9), surrounded by invalid continuation bytes
        {
            let str = b"\x80\xc3\xa9\x80";
            let result = utf8DecodeUntilControlSeq(str, &mut output);
            assert_eq!(3usize, result.decoded);
            assert_eq!(0xFFFDu32, output[0]);
            assert_eq!(0x00E9u32, output[1]);
            assert_eq!(0xFFFDu32, output[2]);
        }
    }

    // upstream test: "decode partial UTF-8 before escape" (@ c4b980b)
    #[test]
    fn decode_partial_UTF8_before_escape() {
        let mut output = [0u32; 64];
        // 2-byte lead cut off by ESC.
        {
            let str = b"hi\xc2\x1b[0m";
            let result = utf8DecodeUntilControlSeq(str, &mut output);
            assert_eq!(3usize, result.consumed);
            assert_eq!(3usize, result.decoded);
            assert_eq!(0xFFFDu32, output[2]);
        }
        // 3-byte lead plus one valid continuation cut off by ESC:
        // the whole prefix is one maximal subpart, one U+FFFD.
        {
            let str = b"\xe0\xa0\x1bX";
            let result = utf8DecodeUntilControlSeq(str, &mut output);
            assert_eq!(2usize, result.consumed);
            assert_eq!(1usize, result.decoded);
            assert_eq!(0xFFFDu32, output[0]);
        }
    }

    // upstream test: "decode invalid byte before escape" (@ c4b980b)
    #[test]
    fn decode_invalid_byte_before_escape() {
        let mut output = [0u32; 64];
        // Invalid byte followed by ESC - should replace then stop
        {
            let str = b"hi\x80\x1b[0m";
            let result = utf8DecodeUntilControlSeq(str, &mut output);
            assert_eq!(3usize, result.consumed);
            assert_eq!(3usize, result.decoded);
            assert_eq!('h' as u32, output[0]);
            assert_eq!('i' as u32, output[1]);
            assert_eq!(0xFFFDu32, output[2]);
        }
    }

    // Unicode Table 3-8: U+FFFD for Non-Shortest Form Sequences
    // Bytes:  C0  AF  E0  80  BF  F0  81  82  41
    // upstream test: "Table 3-8: non-shortest form sequences" (@ c4b980b)
    #[test]
    fn Table_3_8_non_shortest_form_sequences() {
        let mut output = [0u32; 64];
        let str = b"\xC0\xAF\xE0\x80\xBF\xF0\x81\x82\x41";
        let result = utf8DecodeUntilControlSeq(str, &mut output);
        assert_eq!(9usize, result.consumed);
        assert_eq!(9usize, result.decoded);
        for cp in output[0..8].iter() {
            assert_eq!(0xFFFDu32, *cp);
        }
        assert_eq!(0x41u32, output[8]);
    }

    // Unicode Table 3-9: U+FFFD for Ill-Formed Sequences for Surrogates
    // Bytes:  ED  A0  80  ED  BF  BF  ED  AF  41
    // upstream test: "Table 3-9: surrogate sequences" (@ c4b980b)
    #[test]
    fn Table_3_9_surrogate_sequences() {
        let mut output = [0u32; 64];
        let str = b"\xED\xA0\x80\xED\xBF\xBF\xED\xAF\x41";
        let result = utf8DecodeUntilControlSeq(str, &mut output);
        assert_eq!(9usize, result.consumed);
        assert_eq!(9usize, result.decoded);
        for cp in output[0..8].iter() {
            assert_eq!(0xFFFDu32, *cp);
        }
        assert_eq!(0x41u32, output[8]);
    }

    // Unicode Table 3-10: U+FFFD for Other Ill-Formed Sequences
    // Bytes:  F4  91  92  93  FF  41  80  BF  42
    // upstream test: "Table 3-10: other ill-formed sequences" (@ c4b980b)
    #[test]
    fn Table_3_10_other_ill_formed_sequences() {
        let mut output = [0u32; 64];
        let str = b"\xF4\x91\x92\x93\xFF\x41\x80\xBF\x42";
        let result = utf8DecodeUntilControlSeq(str, &mut output);
        assert_eq!(9usize, result.consumed);
        assert_eq!(9usize, result.decoded);
        assert_eq!(0xFFFDu32, output[0]); // F4
        assert_eq!(0xFFFDu32, output[1]); // 91
        assert_eq!(0xFFFDu32, output[2]); // 92
        assert_eq!(0xFFFDu32, output[3]); // 93
        assert_eq!(0xFFFDu32, output[4]); // FF
        assert_eq!(0x0041u32, output[5]); // 41
        assert_eq!(0xFFFDu32, output[6]); // 80
        assert_eq!(0xFFFDu32, output[7]); // BF
        assert_eq!(0x0042u32, output[8]); // 42
    }

    // Unicode Table 3-11: U+FFFD for Truncated Sequences
    // Bytes:  E1  80  E2  F0  91  92  F1  BF  41
    // upstream test: "Table 3-11: truncated sequences" (@ c4b980b)
    #[test]
    fn Table_3_11_truncated_sequences() {
        let mut output = [0u32; 64];
        let str = b"\xE1\x80\xE2\xF0\x91\x92\xF1\xBF\x41";
        let result = utf8DecodeUntilControlSeq(str, &mut output);
        assert_eq!(9usize, result.consumed);
        assert_eq!(5usize, result.decoded);
        assert_eq!(0xFFFDu32, output[0]); // E1 80 (truncated 3-byte)
        assert_eq!(0xFFFDu32, output[1]); // E2 (truncated 3-byte)
        assert_eq!(0xFFFDu32, output[2]); // F0 91 92 (truncated 4-byte)
        assert_eq!(0xFFFDu32, output[3]); // F1 BF (truncated 4-byte)
        assert_eq!(0x0041u32, output[4]); // 41
    }
}
