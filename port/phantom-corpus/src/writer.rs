// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Port date: 2026-11-28
//! Support module: Rust mirror of `std.Io.Writer` (fixed-buffer form) used by
//! the synthetic generators at the pinned upstream sha.

use std::fmt;

/// Mirrors `std.Io.Writer.Error` for the fixed writer: the buffer filled up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WriteFailed;

/// Alias used by generator modules mirroring Zig's `std.Io.Writer.Error`.
pub type Error = WriteFailed;

impl fmt::Display for WriteFailed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("write failed: fixed buffer full")
    }
}

impl std::error::Error for WriteFailed {}

/// The subset of `std.Io.Writer` used by the generators.
pub trait Writer {
    fn write_all(&mut self, bytes: &[u8]) -> Result<(), WriteFailed>;

    fn write_byte(&mut self, byte: u8) -> Result<(), WriteFailed> {
        self.write_all(&[byte])
    }

    fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> Result<(), WriteFailed> {
        use std::fmt::Write as _;
        struct Adapter<'a, W: Writer + ?Sized>(&'a mut W);
        impl<W: Writer + ?Sized> fmt::Write for Adapter<'_, W> {
            fn write_str(&mut self, s: &str) -> fmt::Result {
                self.0.write_all(s.as_bytes()).map_err(|_| fmt::Error)
            }
        }
        Adapter(self).write_fmt(args).map_err(|_| WriteFailed)
    }

    fn flush(&mut self) -> Result<(), WriteFailed> {
        Ok(())
    }
}

/// Mirrors `std.Io.Writer.fixed(&buf)`: partial writes fill the buffer, then
/// subsequent writes return `error.WriteFailed` (see `fixedDrain` in Zig 0.17).
pub struct FixedWriter<'a> {
    pub buf: &'a mut [u8],
    pub end: usize,
}

impl<'a> FixedWriter<'a> {
    pub fn new(buf: &'a mut [u8]) -> FixedWriter<'a> {
        FixedWriter { buf, end: 0 }
    }

    /// `writer.buffered()` -> `buffer[0..end]`.
    pub fn buffered(&self) -> &[u8] {
        &self.buf[..self.end]
    }
}

impl Writer for FixedWriter<'_> {
    fn write_all(&mut self, bytes: &[u8]) -> Result<(), WriteFailed> {
        let dest = &mut self.buf[self.end..];
        let len = bytes.len().min(dest.len());
        dest[..len].copy_from_slice(&bytes[..len]);
        self.end += len;
        if bytes.len() > len {
            Err(WriteFailed)
        } else {
            Ok(())
        }
    }
}

/// Growable writer used by the CLI-style generators when streaming to a
/// `Vec<u8>` instead of a fixed buffer (upstream stdout writer equivalent).
#[derive(Debug, Default)]
pub struct VecWriter(pub Vec<u8>);

impl VecWriter {
    pub fn as_slice(&self) -> &[u8] {
        &self.0
    }
}

impl Writer for VecWriter {
    fn write_all(&mut self, bytes: &[u8]) -> Result<(), WriteFailed> {
        self.0.extend_from_slice(bytes);
        Ok(())
    }
}
