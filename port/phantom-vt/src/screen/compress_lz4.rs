// SPDX-License-Identifier: MIT
// Upstream: src/terminal/compress/lz4.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Allocation-free raw LZ4 block codec. Mirrors upstream
//! `src/terminal/compress/lz4.zig`. Wide/blind copies are replaced with their
//! bytewise equivalents (D8 scalar-first); encoded bytes are identical.

/// Maximum input accepted by the reference LZ4 block API.
pub const max_input_size: usize = 0x7E000000;
const min_match: usize = 4;
const last_literals: usize = 5;
const match_find_limit: usize = 12;
const hash_log: u32 = 12;
const hash_multiplier: u32 = 2_654_435_761;

/// Scratch memory used while compressing one block.
pub type HashTable = [u32; 1 << hash_log];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompressError {
    InputTooLarge,
    OutputTooSmall,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecompressError {
    TruncatedInput,
    InvalidOffset,
    OutputTooSmall,
    OutputSizeMismatch,
}

/// Return the maximum number of bytes needed to encode `input_len` bytes.
pub fn compress_bound(input_len: usize) -> Result<usize, CompressError> {
    if input_len > max_input_size {
        return Err(CompressError::InputTooLarge);
    }
    Ok(input_len + input_len / 255 + 16)
}

#[inline]
fn read_u16(input: &[u8], pos: usize) -> u16 {
    u16::from_le_bytes([input[pos], input[pos + 1]])
}

#[inline]
fn read_u32(input: &[u8], pos: usize) -> u32 {
    u32::from_le_bytes([input[pos], input[pos + 1], input[pos + 2], input[pos + 3]])
}

#[inline]
fn write_u16(output: &mut [u8], pos: usize, value: u16) {
    output[pos..pos + 2].copy_from_slice(&value.to_le_bytes());
}

#[inline]
fn hash_sequence(sequence: u32) -> usize {
    (sequence.wrapping_mul(hash_multiplier) >> (32 - hash_log)) as usize
}

#[inline]
fn remember_position(table: &mut HashTable, hash: usize, position: usize) {
    let low = position as u16;
    if low == u16::MAX {
        return;
    }
    table[hash] = ((table[hash] as u16) as u32) << 16 | low as u32;
}

#[inline]
fn candidate_position(ip: usize, stored: u16) -> Option<usize> {
    if stored == u16::MAX {
        return None;
    }
    let distance = (ip as u16).wrapping_sub(stored);
    if distance == 0 {
        return None;
    }
    Some(ip - distance as usize)
}

#[inline]
fn advance_search(ip: &mut usize, anchor: usize, attempts: &mut usize) {
    if *attempts == 0 {
        *ip += 1;
        if *ip - anchor == 1024 {
            *attempts = 1;
        }
        return;
    }
    *attempts += 1;
    *ip += 1 + *attempts / 64;
}

/// Extend a match backwards without crossing the literal anchor.
fn match_begin(input: &[u8], position_: usize, candidate_: usize, anchor: usize) -> (usize, usize) {
    let mut position = position_;
    let mut candidate = candidate_;
    while position - anchor >= 8 && candidate >= 8 {
        let pw = position - 8;
        let cw = candidate - 8;
        let difference = read_u64(input, pw) ^ read_u64(input, cw);
        if difference != 0 {
            let equal_bytes = (difference.leading_zeros() / 8) as usize;
            position -= equal_bytes;
            candidate -= equal_bytes;
            return (position, candidate);
        }
        position = pw;
        candidate = cw;
    }
    while position > anchor && candidate > 0 && input[position - 1] == input[candidate - 1] {
        position -= 1;
        candidate -= 1;
    }
    (position, candidate)
}

#[inline]
fn read_u64(input: &[u8], pos: usize) -> u64 {
    let mut b = [0u8; 8];
    b.copy_from_slice(&input[pos..pos + 8]);
    u64::from_le_bytes(b)
}

/// Return the first position where two matching runs differ, or `limit`.
fn match_end(input: &[u8], position_: usize, candidate_: usize, limit: usize) -> usize {
    let mut position = position_;
    let mut candidate = candidate_;
    while limit - position >= 8 {
        let difference = read_u64(input, position) ^ read_u64(input, candidate);
        if difference != 0 {
            return position + (difference.trailing_zeros() / 8) as usize;
        }
        position += 8;
        candidate += 8;
    }
    while position < limit && input[position] == input[candidate] {
        position += 1;
        candidate += 1;
    }
    position
}

fn encoded_length_bytes(encoded_len: usize) -> usize {
    if encoded_len < 15 {
        return 0;
    }
    (encoded_len - 15) / 255 + 1
}

fn write_length(output: &mut [u8], op: &mut usize, length_: usize) {
    let mut length = length_;
    while length >= 255 {
        output[*op] = 255;
        *op += 1;
        length -= 255;
    }
    output[*op] = length as u8;
    *op += 1;
}

fn decode_length(input: &[u8], ip: &mut usize, nibble: usize) -> Result<usize, DecompressError> {
    let mut length = nibble;
    if nibble != 15 {
        return Ok(length);
    }
    loop {
        if *ip >= input.len() {
            return Err(DecompressError::TruncatedInput);
        }
        let value = input[*ip] as usize;
        *ip += 1;
        length = length
            .checked_add(value)
            .ok_or(DecompressError::TruncatedInput)?;
        if value != 255 {
            return Ok(length);
        }
    }
}

fn emit_sequence(
    output: &mut [u8],
    op: &mut usize,
    literals: &[u8],
    offset: u16,
    match_len: usize,
) -> Result<(), CompressError> {
    assert!(match_len >= min_match);
    assert!(offset > 0);
    let encoded_match_len = match_len - min_match;
    let required = 1
        + encoded_length_bytes(literals.len())
        + literals.len()
        + 2
        + encoded_length_bytes(encoded_match_len);
    if required > output.len() - *op {
        return Err(CompressError::OutputTooSmall);
    }

    let token_pos = *op;
    *op += 1;
    output[token_pos] = ((literals.len().min(15) as u8) << 4) | (encoded_match_len.min(15) as u8);
    if literals.len() >= 15 {
        write_length(output, op, literals.len() - 15);
    }
    output[*op..*op + literals.len()].copy_from_slice(literals);
    *op += literals.len();
    write_u16(output, *op, offset);
    *op += 2;
    if encoded_match_len >= 15 {
        write_length(output, op, encoded_match_len - 15);
    }
    Ok(())
}

fn emit_last_literals(output: &mut [u8], op: &mut usize, literals: &[u8]) -> Result<(), CompressError> {
    let required = 1 + encoded_length_bytes(literals.len()) + literals.len();
    if required > output.len() - *op {
        return Err(CompressError::OutputTooSmall);
    }
    output[*op] = (literals.len().min(15) as u8) << 4;
    *op += 1;
    if literals.len() >= 15 {
        write_length(output, op, literals.len() - 15);
    }
    output[*op..*op + literals.len()].copy_from_slice(literals);
    *op += literals.len();
    Ok(())
}

/// Compress `input` into a raw LZ4 block in `output`.
pub fn compress(input: &[u8], output: &mut [u8], table: &mut HashTable) -> Result<usize, CompressError> {
    if input.len() > max_input_size {
        return Err(CompressError::InputTooLarge);
    }
    table.fill(u32::MAX);

    let mut op: usize = 0;
    let mut anchor: usize = 0;

    if input.len() >= match_find_limit {
        let search_end = input.len() - match_find_limit;
        let match_end_limit = input.len() - last_literals;
        let mut ip: usize = 0;
        let mut search_attempts: usize = 0;

        while ip <= search_end {
            let sequence = read_u32(input, ip);
            let hash = hash_sequence(sequence);
            let candidates = table[hash];
            remember_position(table, hash, ip);

            let mut match_pos = candidate_position(ip, candidates as u16)
                .or_else(|| candidate_position(ip, (candidates >> 16) as u16));
            if match_pos.is_none() {
                advance_search(&mut ip, anchor, &mut search_attempts);
                continue;
            }
            let mut mp = match_pos.unwrap();

            if read_u32(input, mp) != sequence {
                // Nearest candidate collided; fall back to the older one,
                // which must additionally match one byte past the minimum.
                let older = candidate_position(ip, (candidates >> 16) as u16);
                match older {
                    Some(o)
                        if read_u32(input, o) == sequence
                            && input[o + min_match] == input[ip + min_match] =>
                    {
                        mp = o;
                    }
                    _ => {
                        advance_search(&mut ip, anchor, &mut search_attempts);
                        continue;
                    }
                }
            }

            let (begin_pos, begin_candidate) = match_begin(input, ip, mp, anchor);
            ip = begin_pos;
            mp = begin_candidate;
            let end = match_end(input, ip + min_match, mp + min_match, match_end_limit);

            emit_sequence(
                output,
                &mut op,
                &input[anchor..ip],
                (ip - mp) as u16,
                end - ip,
            )?;

            if end >= 2 && end - 2 + min_match <= input.len() {
                let seed = end - 2;
                remember_position(table, hash_sequence(read_u32(input, seed)), seed);
            }
            ip = end;
            anchor = ip;
            search_attempts = 0;
        }
    }

    emit_last_literals(output, &mut op, &input[anchor..])?;
    Ok(op)
}

/// Copy one decoded match from `offset` bytes behind `op` (overlap-safe).
fn copy_match(output: &mut [u8], op_: usize, offset: usize, match_len: usize) {
    let end = op_ + match_len;
    let mut op = op_;
    while op < end {
        output[op] = output[op - offset];
        op += 1;
    }
}

/// Decompress a raw LZ4 block into an exact-size output buffer.
pub fn decompress(input: &[u8], output: &mut [u8]) -> Result<usize, DecompressError> {
    let mut ip: usize = 0;
    let mut op: usize = 0;

    loop {
        if ip == input.len() {
            if op != output.len() {
                return Err(DecompressError::OutputSizeMismatch);
            }
            return Ok(op);
        }

        let token = input[ip];
        ip += 1;

        let nibble = (token >> 4) as usize;
        let literal_len = decode_length(input, &mut ip, nibble)?;
        if literal_len > input.len() - ip {
            return Err(DecompressError::TruncatedInput);
        }
        if literal_len > output.len() - op {
            return Err(DecompressError::OutputTooSmall);
        }
        output[op..op + literal_len].copy_from_slice(&input[ip..ip + literal_len]);
        ip += literal_len;
        op += literal_len;

        if ip == input.len() {
            if op != output.len() {
                return Err(DecompressError::OutputSizeMismatch);
            }
            return Ok(op);
        }

        if input.len() - ip < 2 {
            return Err(DecompressError::TruncatedInput);
        }
        let offset = read_u16(input, ip) as usize;
        ip += 2;
        if offset == 0 || offset > op {
            return Err(DecompressError::InvalidOffset);
        }

        let match_nibble = (token & 0x0F) as usize;
        let encoded_match_len = decode_length(input, &mut ip, match_nibble)?;
        let match_len = encoded_match_len
            .checked_add(min_match)
            .ok_or(DecompressError::OutputTooSmall)?;
        if match_len > output.len() - op {
            return Err(DecompressError::OutputTooSmall);
        }
        copy_match(output, op, offset, match_len);
        op += match_len;
    }
}

#[cfg(test)]
fn expect_round_trip(input: &[u8]) {
    let bound = compress_bound(input.len()).unwrap();
    let mut encoded = vec![0u8; bound];
    let mut decoded = vec![0u8; input.len()];
    let mut table = [0u32; 4096];
    let encoded_len = compress(input, &mut encoded, &mut table).unwrap();
    assert_eq!(input.len(), decompress(&encoded[..encoded_len], &mut decoded).unwrap());
    assert_eq!(input, decoded.as_slice());
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "compressBound"
    #[test]
    fn compress_bound() {
        assert_eq!(16, super::compress_bound(0).unwrap());
        assert_eq!(272, super::compress_bound(255).unwrap());
        assert_eq!(Err(CompressError::InputTooLarge), super::compress_bound(max_input_size + 1));
    }

    // upstream test: "literal-only compatibility vectors"
    #[test]
    fn literal_only_compatibility_vectors() {
        let empty: [u8; 0] = [];
        assert_eq!(0, decompress(&[0], &mut empty.clone()).unwrap());
        let mut hello = [0u8; 5];
        assert_eq!(5, decompress(&[0x50, b'h', b'e', b'l', b'l', b'o'], &mut hello).unwrap());
        assert_eq!(b"hello", &hello);
        let mut fifteen = [0u8; 15];
        let mut encoded = [0u8; 17];
        encoded[0] = 0xF0;
        encoded[1] = 0;
        encoded[2..].fill(b'x');
        decompress(&encoded, &mut fifteen).unwrap();
        assert!(fifteen.iter().all(|&b| b == b'x'));
    }

    // upstream test: "overlapping match compatibility vector"
    #[test]
    fn overlapping_match_compatibility_vector() {
        let mut output = [0u8; 5];
        assert_eq!(5, decompress(&[0x10, b'a', 0x01, 0x00], &mut output).unwrap());
        assert_eq!(b"aaaaa", &output);
    }

    // upstream test: "extended overlapping match compatibility vector"
    #[test]
    fn extended_overlapping_match_compatibility_vector() {
        let mut output = [0u8; 275];
        assert_eq!(
            output.len(),
            decompress(&[0x1F, b'a', 0x01, 0x00, 0xFF, 0x00], &mut output).unwrap()
        );
        assert!(output.iter().all(|&b| b == b'a'));
    }

    // upstream test: "short offset compatibility vectors"
    #[test]
    fn short_offset_compatibility_vectors() {
        let mut offset_two = [0u8; 6];
        decompress(&[0x20, b'a', b'b', 0x02, 0x00], &mut offset_two).unwrap();
        assert_eq!(b"ababab", &offset_two);
        let mut offset_three = [0u8; 9];
        decompress(&[0x32, b'a', b'b', b'c', 0x03, 0x00], &mut offset_three).unwrap();
        assert_eq!(b"abcabcabc", &offset_three);
        let mut offset_four = [0u8; 8];
        decompress(&[0x40, b'a', b'b', b'c', b'd', 0x04, 0x00], &mut offset_four).unwrap();
        assert_eq!(b"abcdabcd", &offset_four);
    }

    // upstream test: "bounded wild copies are overwritten by final literals"
    #[test]
    fn bounded_wild_copies_are_overwritten_by_final_literals() {
        let mut repeated_byte = [0u8; 15];
        decompress(
            &[0x15, b'a', 0x01, 0x00, 0x50, b'1', b'2', b'3', b'4', b'5'],
            &mut repeated_byte,
        )
        .unwrap();
        assert_eq!(b"aaaaaaaaaa12345", &repeated_byte);
        let mut word_offset = [0u8; 22];
        decompress(
            &[
                0x85, b'a', b'b', b'c', b'd', b'e', b'f', b'g', b'h', 0x08, 0x00,
                0x50, b'1', b'2', b'3', b'4', b'5',
            ],
            &mut word_offset,
        )
        .unwrap();
        assert_eq!(b"abcdefghabcdefgha12345", &word_offset);
    }

    // upstream test: "maximum match offset compatibility vector"
    #[test]
    fn maximum_match_offset_compatibility_vector() {
        let literal_len = u16::MAX as usize;
        let extension_len = (literal_len - 15) / 255 + 1;
        let mut encoded = vec![0u8; 1 + extension_len + literal_len + 2];
        let mut output = vec![0u8; literal_len + min_match];
        let mut op: usize = 0;
        encoded[op] = 0xF0;
        op += 1;
        write_length(&mut encoded, &mut op, literal_len - 15);
        for (i, byte) in encoded[op..op + literal_len].iter_mut().enumerate() {
            *byte = i as u8;
        }
        op += literal_len;
        write_u16(&mut encoded, op, u16::MAX);
        op += 2;
        assert_eq!(encoded.len(), op);
        assert_eq!(output.len(), decompress(&encoded, &mut output).unwrap());
        assert_eq!(&encoded[1 + extension_len..1 + extension_len + 4], &output[literal_len..]);
    }

    // upstream test: "round trips boundary-sized inputs"
    #[test]
    fn round_trips_boundary_sized_inputs() {
        let lengths = [
            0, 1, 3, 4, 5, 12, 15, 16, 19, 20, 254, 255, 256, 269, 270, 271,
            510, 511, 512, 65_535, 65_536, 65_537,
        ];
        for len in lengths {
            let buf: Vec<u8> = (0..len).map(|i| (i * 31) as u8).collect();
            expect_round_trip(&buf);
        }
    }

    // upstream test: "round trips compressible page-sized inputs"
    #[test]
    fn round_trips_compressible_page_sized_inputs() {
        let page_len = 400 * 1024;
        let zeros = vec![0u8; page_len];
        expect_round_trip(&zeros);
        let mut structured = vec![0u8; page_len];
        for i in 0..page_len / 8 {
            structured[i * 8] = (b' ' + (i % 95) as u8) as u8;
            structured[i * 8 + 4] = ((i / 80) % 16) as u8;
        }
        expect_round_trip(&structured);
    }

    // upstream test: "round trips deterministic random inputs"
    #[test]
    fn round_trips_deterministic_random_inputs() {
        // Deterministic xorshift PRNG; upstream uses std.Random.DefaultPrng.
        // The case (256 random inputs < 32 KiB) is preserved.
        let mut state: u64 = 0x4C5A_3401;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for _ in 0..256 {
            let len = (next() % (32 * 1024)) as usize;
            let input: Vec<u8> = (0..len).map(|_| next() as u8).collect();
            expect_round_trip(&input);
        }
    }

    // upstream test: "compress reports short output"
    #[test]
    fn compress_reports_short_output() {
        let input = b"a terminal page needs enough output space";
        let mut table = [0u32; 4096];
        let mut output = [0u8; 4];
        assert_eq!(Err(CompressError::OutputTooSmall), compress(input, &mut output, &mut table));
    }

    // upstream test: "decompress rejects malformed blocks"
    #[test]
    fn decompress_rejects_malformed_blocks() {
        let mut output = [0u8; 32];
        assert_eq!(Err(DecompressError::TruncatedInput), decompress(&[0xF0], &mut output));
        assert_eq!(Err(DecompressError::TruncatedInput), decompress(&[0x10, b'a', 1], &mut output[..5]));
        assert_eq!(Err(DecompressError::InvalidOffset), decompress(&[0x10, b'a', 0, 0], &mut output[..5]));
        assert_eq!(Err(DecompressError::InvalidOffset), decompress(&[0x10, b'a', 2, 0], &mut output[..5]));
        assert_eq!(Err(DecompressError::OutputTooSmall), decompress(&[0x10, b'a', 1, 0], &mut output[..4]));
        assert_eq!(Err(DecompressError::OutputSizeMismatch), decompress(&[0], &mut output[..1]));
    }
}
