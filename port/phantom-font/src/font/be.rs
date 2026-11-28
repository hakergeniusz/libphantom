// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Port date: 2026-11-28
//! Big-endian primitive readers used by the verbatim OpenType table parsers.
//! Mirrors `src/lib/compat/reader.zig` `readerInt` / `readStructEndian` for the
//! fixed-width fields the font tables use.

use std::io;

/// Cursor over a byte slice, mirroring `std.Io.Reader = .fixed(data)`.
#[derive(Debug, Clone)]
pub struct Cursor<'a> {
    pub data: &'a [u8],
    pub seek: usize,
}

impl<'a> Cursor<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, seek: 0 }
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], io::Error> {
        let end = self.seek.checked_add(n).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "integer overflow in reader")
        })?;
        let slice = self.data.get(self.seek..end).ok_or_else(|| {
            io::Error::new(io::ErrorKind::UnexpectedEof, "EndOfStream")
        })?;
        self.seek = end;
        Ok(slice)
    }

    pub fn u8(&mut self) -> Result<u8, io::Error> {
        Ok(self.take(1)?[0])
    }

    pub fn i8(&mut self) -> Result<i8, io::Error> {
        Ok(self.u8()? as i8)
    }

    pub fn u16(&mut self) -> Result<u16, io::Error> {
        let b = self.take(2)?;
        Ok(u16::from_be_bytes([b[0], b[1]]))
    }

    pub fn i16(&mut self) -> Result<i16, io::Error> {
        Ok(self.u16()? as i16)
    }

    pub fn u24(&mut self) -> Result<u32, io::Error> {
        let b = self.take(3)?;
        Ok(u32::from_be_bytes([0, b[0], b[1], b[2]]))
    }

    pub fn u32(&mut self) -> Result<u32, io::Error> {
        let b = self.take(4)?;
        Ok(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub fn i32(&mut self) -> Result<i32, io::Error> {
        Ok(self.u32()? as i32)
    }

    pub fn i64(&mut self) -> Result<i64, io::Error> {
        let b = self.take(8)?;
        Ok(i64::from_be_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]))
    }
}
