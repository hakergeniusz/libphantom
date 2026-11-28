// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/compress/lz4.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Support codec for the page-compression benchmark: allocation-free raw LZ4
//! block format, translated from `src/terminal/compress/lz4.zig`. Only the
//! codec functions are ported here; the codec's own unit tests remain with the
//! A1 area card. Safe Rust slices replace Zig's wide-copy intrinsics.

/// Maximum input accepted by the reference LZ4 block API.
pub const MAX_INPUT_SIZE: usize = 0x7E00_0000;
const MIN_MATCH: usize = 4;
const LAST_LITERALS: usize = 5;
const MATCH_FIND_LIMIT: usize = 12;
const HASH_LOG: u32 = 12;
const HASH_MULTIPLIER: u32 = 2_654_435_761;
/// 16 KiB scratch table (4096 entries, two packed 16-bit positions each).
pub type HashTable = [u32; 1 << HASH_LOG as usize];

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

pub fn compress_bound(input_len: usize) -> Result<usize, CompressError> {
    if input_len > MAX_INPUT_SIZE {
        return Err(CompressError::InputTooLarge);
    }
    Ok(input_len + input_len / 255 + 16)
}

pub fn compress(
    input: &[u8],
    output: &mut [u8],
    table: &mut HashTable,
) -> Result<usize, CompressError> {
    if input.len() > MAX_INPUT_SIZE {
        return Err(CompressError::InputTooLarge);
    }
    table.fill(u32::MAX);

    let mut op: usize = 0;
    let mut anchor: usize = 0;

    if input.len() >= MATCH_FIND_LIMIT {
        let search_end = input.len() - MATCH_FIND_LIMIT;
        let match_end_limit = input.len() - LAST_LITERALS;
        let mut ip: usize = 0;
        let mut search_attempts: usize = 0;

        while ip <= search_end {
            let sequence = read_u32(input, ip);
            let hash = hash_sequence(sequence);
            let candidates = table[hash];
            remember_position(table, hash, ip);

            let match_pos = candidate_position(ip, candidates as u16)
                .or_else(|| candidate_position(ip, (candidates >> 16) as u16));
            if match_pos.is_none() {
                advance_search(&mut ip, anchor, &mut search_attempts);
                continue;
            }
            let mut pos = match_pos.unwrap();

            if read_u32(input, pos) != sequence {
                // Nearest candidate collided: try the older one, requiring
                // one extra matching byte beyond the minimum.
                if let Some(older) = candidate_position(ip, (candidates >> 16) as u16) {
                    if read_u32(input, older) == sequence
                        && input[older + MIN_MATCH] == input[ip + MIN_MATCH]
                    {
                        pos = older;
                    } else {
                        advance_search(&mut ip, anchor, &mut search_attempts);
                        continue;
                    }
                } else {
                    advance_search(&mut ip, anchor, &mut search_attempts);
                    continue;
                }
            }

            let begin = match_begin(input, ip, pos, anchor);
            ip = begin.0;
            pos = begin.1;

            let match_end = match_end(input, ip + MIN_MATCH, pos + MIN_MATCH, match_end_limit);
            emit_sequence(
                output,
                &mut op,
                &input[anchor..ip],
                (ip - pos) as u16,
                match_end - ip,
            )?;

            if match_end >= 2 && match_end - 2 + MIN_MATCH <= input.len() {
                let seed = match_end - 2;
                let hash = hash_sequence(read_u32(input, seed));
                remember_position(table, hash, seed);
            }

            ip = match_end;
            anchor = ip;
            search_attempts = 0;
        }
    }

    emit_last_literals(output, &mut op, &input[anchor..])?;
    Ok(op)
}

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

        let literal_len: usize = {
            let nibble = (token >> 4) as usize;
            if nibble != 15 && input.len() - ip >= 16 && output.len() - op >= 16 {
                copy_u128(output, op, input, ip);
                nibble
            } else {
                let len = decode_length(input, &mut ip, nibble)?;
                if len > input.len() - ip {
                    return Err(DecompressError::TruncatedInput);
                }
                if len > output.len() - op {
                    return Err(DecompressError::OutputTooSmall);
                }
                output[op..op + len].copy_from_slice(&input[ip..ip + len]);
                len
            }
        };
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
        if match_nibble != 15 && offset >= 8 && output.len() - op >= 18 {
            let m = op - offset;
            // Read each word before writing; source and destination may overlap.
            let w0 = read_u64(output, m);
            output[op..op + 8].copy_from_slice(&w0.to_le_bytes());
            let w1 = read_u64(output, m + 8);
            output[op + 8..op + 16].copy_from_slice(&w1.to_le_bytes());
            let w2 = read_u16(output, m + 16);
            output[op + 16..op + 18].copy_from_slice(&w2.to_le_bytes());
            op += match_nibble + MIN_MATCH;
            continue;
        }

        let encoded_match_len = decode_length(input, &mut ip, match_nibble)?;
        let match_len = encoded_match_len
            .checked_add(MIN_MATCH)
            .ok_or(DecompressError::OutputTooSmall)?;
        if match_len > output.len() - op {
            return Err(DecompressError::OutputTooSmall);
        }
        copy_match(output, op, offset, match_len);
        op += match_len;
    }
}

fn emit_sequence(
    output: &mut [u8],
    op: &mut usize,
    literals: &[u8],
    offset: u16,
    match_len: usize,
) -> Result<(), CompressError> {
    assert!(match_len >= MIN_MATCH);
    assert!(offset > 0);
    let encoded_match_len = match_len - MIN_MATCH;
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

fn emit_last_literals(
    output: &mut [u8],
    op: &mut usize,
    literals: &[u8],
) -> Result<(), CompressError> {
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

fn encoded_length_bytes(encoded_len: usize) -> usize {
    if encoded_len < 15 {
        0
    } else {
        (encoded_len - 15) / 255 + 1
    }
}

fn write_length(output: &mut [u8], op: &mut usize, length: usize) {
    let mut length = length;
    while length >= 255 {
        output[*op] = 255;
        *op += 1;
        length -= 255;
    }
    output[*op] = length as u8;
    *op += 1;
}

fn decode_length(
    input: &[u8],
    ip: &mut usize,
    nibble: usize,
) -> Result<usize, DecompressError> {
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

fn read_u16(input: &[u8], pos: usize) -> u16 {
    let mut b = [0u8; 2];
    b.copy_from_slice(&input[pos..pos + 2]);
    u16::from_le_bytes(b)
}

fn read_u32(input: &[u8], pos: usize) -> u32 {
    let mut b = [0u8; 4];
    b.copy_from_slice(&input[pos..pos + 4]);
    u32::from_le_bytes(b)
}

fn read_u64(input: &[u8], pos: usize) -> u64 {
    let mut b = [0u8; 8];
    b.copy_from_slice(&input[pos..pos + 8]);
    u64::from_le_bytes(b)
}

fn write_u16(output: &mut [u8], pos: usize, value: u16) {
    output[pos..pos + 2].copy_from_slice(&value.to_le_bytes());
}

fn copy_u128(output: &mut [u8], op: usize, input: &[u8], ip: usize) {
    let mut b = [0u8; 16];
    b.copy_from_slice(&input[ip..ip + 16]);
    let v = u128::from_le_bytes(b);
    output[op..op + 16].copy_from_slice(&v.to_le_bytes());
}

fn remember_position(table: &mut HashTable, hash: usize, position: usize) {
    let low = position as u16;
    if low == u16::MAX {
        return;
    }
    table[hash] = ((table[hash] as u16 as u32) << 16) | low as u32;
}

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

fn match_begin(
    input: &[u8],
    position_: usize,
    candidate_: usize,
    anchor: usize,
) -> (usize, usize) {
    let (mut position, mut candidate) = (position_, candidate_);
    while (position - anchor).min(candidate) >= 8 {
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

fn match_end(input: &[u8], position_: usize, candidate_: usize, limit: usize) -> usize {
    let (mut position, mut candidate) = (position_, candidate_);
    while limit - position >= 8 {
        let difference = read_u64(input, position) ^ read_u64(input, candidate);
        if difference != 0 {
            let equal_bytes = (difference.trailing_zeros() / 8) as usize;
            return position + equal_bytes;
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

fn copy_match(output: &mut [u8], op_: usize, offset: usize, match_len: usize) {
    let end = op_ + match_len;
    let mut op = op_;

    if offset >= match_len && match_len >= 64 {
        output.copy_within(op - offset..op - offset + match_len, op);
        return;
    }

    match offset {
        1 | 2 | 4 | 8 => {
            let pattern: u64 = match offset {
                1 => output[op - 1] as u64 * 0x0101_0101_0101_0101,
                2 => read_u16(output, op - 2) as u64 * 0x0001_0001_0001_0001,
                4 => read_u32(output, op - 4) as u64 * 0x0000_0001_0000_0001,
                8 => read_u64(output, op - 8),
                _ => unreachable!(),
            };
            let limit = end.min(output.len().saturating_sub(7));
            while op < limit {
                output[op..op + 8].copy_from_slice(&pattern.to_le_bytes());
                op += 8;
            }
        }
        _ if offset >= 16 => {
            let limit = end.min(output.len().saturating_sub(15));
            while op < limit {
                let mut b = [0u8; 16];
                b.copy_from_slice(&output[op - offset..op - offset + 16]);
                let v = u128::from_le_bytes(b);
                output[op..op + 16].copy_from_slice(&v.to_le_bytes());
                op += 16;
            }
        }
        _ if offset >= 8 => {
            let limit = end.min(output.len().saturating_sub(7));
            while op < limit {
                let v = read_u64(output, op - offset);
                output[op..op + 8].copy_from_slice(&v.to_le_bytes());
                op += 8;
            }
        }
        _ => {}
    }

    while op < end {
        output[op] = output[op - offset];
        op += 1;
    }
}

fn hash_sequence(sequence: u32) -> usize {
    (sequence.wrapping_mul(HASH_MULTIPLIER) >> (32 - HASH_LOG)) as usize
}

// Support-code sanity check (not an A16 upstream test block; the codec's own
// 1:1 tests belong to the A1 area card).
#[cfg(test)]
mod sanity {
    use super::*;
    use crate::prng::Random;

    #[test]
    fn round_trips_compressible_and_random_inputs() {
        let rand = Random::init(42);
        for len in [0, 1, 12, 13, 100, 1024, 4096] {
            let mut input = vec![0u8; len];
            rand.bytes(&mut input);
            // Make half the cases compressible so matches are exercised.
            if len % 2 == 0 {
                input.fill(b'a');
            }
            let mut encoded = vec![0u8; compress_bound(len).unwrap()];
            let mut table: HashTable = [0; 4096];
            let n = compress(&input, &mut encoded, &mut table).unwrap();
            let mut decoded = vec![0u8; len];
            assert_eq!(len, decompress(&encoded[..n], &mut decoded).unwrap());
            assert_eq!(input, decoded);
        }
    }
}
