// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/c/io.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Mirrors upstream `src/terminal/c/io.zig`: C byte-stream callbacks and
//! adapters. The `std.Io` vtable shape is replaced by direct Rust methods;
//! callback signatures, state flags and observable behavior are kept 1:1.

use std::ffi::c_void;

/// C: GhosttyReaderFn
pub type ReaderFn = unsafe extern "C" fn(
    userdata: *mut c_void,
    buffer: *mut u8,
    capacity: usize,
    out_read: *mut usize,
) -> bool;

/// C: GhosttyWriterFn
pub type WriterFn =
    unsafe extern "C" fn(userdata: *mut c_void, data: *const u8, len: usize) -> bool;

/// C: GhosttyMimeReaderFn
pub type MimeReaderFn = unsafe extern "C" fn(
    userdata: *mut c_void,
    mime_ptr: *const u8,
    mime_len: usize,
    writer: Writer,
) -> bool;

/// C: GhosttyReader
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Reader {
    pub read: Option<ReaderFn>,
    pub userdata: *mut c_void,
}

impl Reader {
    pub fn valid(self) -> bool {
        self.read.is_some()
    }
}

/// C: GhosttyWriter
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Writer {
    pub write: Option<WriterFn>,
    pub userdata: *mut c_void,
}

impl Writer {
    pub fn valid(self) -> bool {
        self.write.is_some()
    }
}

/// C: GhosttyMimeReader
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MimeReader {
    pub read: Option<MimeReaderFn>,
    pub userdata: *mut c_void,
}

impl MimeReader {
    pub fn valid(self) -> bool {
        self.read.is_some()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadError {
    /// The callback returned false, was NULL, or violated its contract.
    ReadFailed,
    /// The callback returned true with zero bytes (permanent EOF).
    EndOfStream,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteError {
    /// The callback returned false, was NULL, or offset accounting overflowed.
    WriteFailed,
}

/// Adapts a `GhosttyReader` to Rust reads.
pub struct ReaderAdapter {
    /// Copy of the C callback pair. The pointed-to userdata remains borrowed.
    pub source: Reader,
    /// Bytes successfully obtained from the callback.
    pub offset: usize,
    /// The callback returned false.
    pub callback_failed: bool,
    /// The callback was NULL, returned too many bytes, or overflowed offset.
    pub invalid_read: bool,
    /// The callback returned true with zero bytes. EOF is permanent.
    pub eof: bool,
    /// One-byte backing storage for `peek_byte`.
    peek_buffer: [u8; 1],
    peek_pending: bool,
    /// Scratch for unbuffered destination streams (upstream: 4 KiB).
    transfer_buffer: [u8; 4096],
}

impl ReaderAdapter {
    pub fn init(source: Reader) -> ReaderAdapter {
        ReaderAdapter {
            source,
            offset: 0,
            callback_failed: false,
            invalid_read: false,
            eof: false,
            peek_buffer: [0; 1],
            peek_pending: false,
            transfer_buffer: [0; 4096],
        }
    }

    /// Perform exactly one C callback invocation into caller-selected storage.
    /// This is the single place that interprets the public callback contract.
    fn read_into(&mut self, destination: &mut [u8]) -> Result<usize, ReadError> {
        assert!(!destination.is_empty());

        // Failure and EOF are sticky.
        if self.callback_failed || self.invalid_read {
            return Err(ReadError::ReadFailed);
        }
        if self.eof {
            return Err(ReadError::EndOfStream);
        }

        let read_fn = self.source.read.ok_or_else(|| {
            self.invalid_read = true;
            ReadError::ReadFailed
        })?;

        // A callback returning false is not required to initialize out_read.
        let mut read_len: usize = 0;
        if !unsafe {
            read_fn(
                self.source.userdata,
                destination.as_mut_ptr(),
                destination.len(),
                &mut read_len,
            )
        } {
            self.callback_failed = true;
            return Err(ReadError::ReadFailed);
        }

        if read_len > destination.len() {
            self.invalid_read = true;
            return Err(ReadError::ReadFailed);
        }
        if read_len == 0 {
            self.eof = true;
            return Err(ReadError::EndOfStream);
        }

        self.offset = self
            .offset
            .checked_add(read_len)
            .ok_or_else(|| {
                self.invalid_read = true;
                ReadError::ReadFailed
            })?;
        Ok(read_len)
    }

    pub fn peek_byte(&mut self) -> Result<u8, ReadError> {
        if self.peek_pending {
            return Ok(self.peek_buffer[0]);
        }
        // Raw slice avoids borrowing `self` twice: `read_into` needs `&mut self`.
        let peek = unsafe { std::slice::from_raw_parts_mut(self.peek_buffer.as_mut_ptr(), 1) };
        self.read_into(peek)?;
        self.peek_pending = true;
        Ok(self.peek_buffer[0])
    }

    pub fn take_byte(&mut self) -> Result<u8, ReadError> {
        let byte = self.peek_byte()?;
        self.peek_pending = false;
        Ok(byte)
    }

    pub fn read_slice_all(&mut self, dest: &mut [u8]) -> Result<(), ReadError> {
        let mut offset = 0;
        while offset < dest.len() {
            let n = self.read_into(&mut dest[offset..])?;
            offset += n;
        }
        Ok(())
    }

    /// Read exactly `limit` bytes through a writer with no writable buffer.
    pub fn stream_exact(
        &mut self,
        writer: &mut WriterAdapter<'_>,
        limit: usize,
    ) -> Result<(), ReadError> {
        let mut remaining = limit;
        while remaining > 0 {
            let n = remaining.min(self.transfer_buffer.len());
            let transfer =
                unsafe { std::slice::from_raw_parts_mut(self.transfer_buffer.as_mut_ptr(), n) };
            let read_len = self.read_into(transfer)?;
            let written =
                unsafe { std::slice::from_raw_parts(self.transfer_buffer.as_ptr(), read_len) };
            writer
                .write_all(written)
                .map_err(|_| ReadError::ReadFailed)?;
            remaining -= read_len;
        }
        Ok(())
    }
}

/// Adapts a `GhosttyWriter` to Rust writes.
pub struct WriterAdapter<'a> {
    /// Copy of the C callback pair. The pointed-to userdata remains borrowed.
    pub destination: Writer,
    /// Bytes accepted by successful callback invocations.
    pub offset: usize,
    /// The callback returned false.
    pub callback_failed: bool,
    /// The callback was NULL or offset accounting overflowed.
    pub invalid_write: bool,
    /// Optional batching buffer; must outlive the adapter (upstream borrows it).
    buffer: Option<&'a mut [u8]>,
    end: usize,
}

impl<'a> WriterAdapter<'a> {
    /// An unbuffered adapter: every write reaches the callback immediately.
    pub fn init(destination: Writer) -> WriterAdapter<'static> {
        WriterAdapter {
            destination,
            offset: 0,
            callback_failed: false,
            invalid_write: false,
            buffer: None,
            end: 0,
        }
    }

    /// A buffered adapter. The owner must flush before treating the
    /// operation as successful.
    pub fn init_buffered(destination: Writer, buffer: &'a mut [u8]) -> WriterAdapter<'a> {
        WriterAdapter {
            destination,
            offset: 0,
            callback_failed: false,
            invalid_write: false,
            buffer: Some(buffer),
            end: 0,
        }
    }

    /// Write through the adapter: batched when a buffer is attached, direct
    /// otherwise (upstream `interface.writeAll`).
    pub fn write_all(&mut self, data: &[u8]) -> Result<(), WriteError> {
        self.write_slice(data)
    }

    /// Submit one ordinary slice through the all-or-nothing C callback.
    fn submit(&mut self, data: &[u8]) -> Result<(), WriteError> {
        if data.is_empty() {
            return Ok(());
        }
        if self.callback_failed || self.invalid_write {
            return Err(WriteError::WriteFailed);
        }
        let write_fn = self.destination.write.ok_or_else(|| {
            self.invalid_write = true;
            WriteError::WriteFailed
        })?;
        if !unsafe { write_fn(self.destination.userdata, data.as_ptr(), data.len()) } {
            self.callback_failed = true;
            return Err(WriteError::WriteFailed);
        }
        self.offset = self
            .offset
            .checked_add(data.len())
            .ok_or_else(|| {
                self.invalid_write = true;
                WriteError::WriteFailed
            })?;
        Ok(())
    }

    /// Hand buffered bytes to the callback. A raw slice avoids a double
    /// mutable borrow of `self` through `buffer`.
    fn drain_buffered(&mut self) -> Result<(), WriteError> {
        if self.end > 0 {
            let end = self.end;
            let buffered = unsafe {
                std::slice::from_raw_parts(self.buffer.as_ref().unwrap().as_ptr(), end)
            };
            self.submit(buffered)?;
            self.end = 0;
        }
        Ok(())
    }

    fn write_slice(&mut self, slice: &[u8]) -> Result<(), WriteError> {
        let cap = self.buffer.as_ref().map_or(0, |b| b.len());
        if slice.len() <= cap - self.end {
            self.buffer.as_mut().unwrap()[self.end..][..slice.len()].copy_from_slice(slice);
            self.end += slice.len();
            return Ok(());
        }
        self.drain_buffered()?;
        if slice.len() <= cap {
            self.buffer.as_mut().unwrap()[..slice.len()].copy_from_slice(slice);
            self.end = slice.len();
        } else {
            self.submit(slice)?;
        }
        Ok(())
    }

    pub fn flush(&mut self) -> Result<(), WriteError> {
        self.drain_buffered()
    }

    /// Write ordinary slices; upstream's trailing splat pattern is empty.
    pub fn write_vec_all(&mut self, slices: &[&[u8]]) -> Result<(), WriteError> {
        for slice in slices {
            self.write_slice(slice)?;
        }
        Ok(())
    }

    /// Write the final pattern element `splat` times (upstream `writeSplatAll`).
    pub fn write_splat_all(&mut self, slices: &[&[u8]], splat: usize) -> Result<(), WriteError> {
        let pattern = slices[slices.len() - 1];
        for _ in 0..splat {
            self.write_slice(pattern)?;
        }
        Ok(())
    }

    /// Upstream `splatByteAll`: single-byte splats are batched into the
    /// buffer when one is attached; otherwise they go through one by one.
    pub fn splat_byte_all(&mut self, byte: u8, splat: usize) -> Result<(), WriteError> {
        let cap = self.buffer.as_ref().map_or(0, |b| b.len());
        if cap > 0 {
            let mut remaining = splat;
            while remaining > 0 {
                if self.end == cap {
                    self.drain_buffered()?;
                }
                let n = remaining.min(cap - self.end);
                self.buffer.as_mut().unwrap()[self.end..][..n].fill(byte);
                self.end += n;
                remaining -= n;
            }
            return Ok(());
        }
        let bytes = [byte];
        for _ in 0..splat {
            self.submit(&bytes)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "C reader and writer layouts keep callback first"
    #[test]
    fn c_reader_and_writer_layouts_keep_callback_first() {
        assert_eq!(0, std::mem::offset_of!(Reader, read));
        assert_eq!(
            std::mem::size_of::<Option<ReaderFn>>(),
            std::mem::offset_of!(Reader, userdata)
        );
        assert_eq!(
            std::mem::size_of::<Option<ReaderFn>>() + std::mem::size_of::<*mut c_void>(),
            std::mem::size_of::<Reader>()
        );

        assert_eq!(0, std::mem::offset_of!(Writer, write));
        assert_eq!(0, std::mem::offset_of!(MimeReader, read));
        assert_eq!(
            std::mem::size_of::<Option<MimeReaderFn>>(),
            std::mem::offset_of!(MimeReader, userdata)
        );
        assert_eq!(
            std::mem::size_of::<Option<WriterFn>>(),
            std::mem::offset_of!(Writer, userdata)
        );
        assert_eq!(
            std::mem::size_of::<Option<WriterFn>>() + std::mem::size_of::<*mut c_void>(),
            std::mem::size_of::<Writer>()
        );
    }

    // upstream test: "ReaderAdapter supports short reads and permanent EOF"
    #[test]
    fn reader_adapter_supports_short_reads_and_permanent_eof() {
        struct Context {
            data: &'static [u8],
            offset: usize,
            calls: usize,
        }
        unsafe extern "C" fn read(
            userdata: *mut c_void,
            buffer: *mut u8,
            capacity: usize,
            out_read: *mut usize,
        ) -> bool {
            let self_: &mut Context = &mut *(userdata as *mut Context);
            self_.calls += 1;
            let remaining = &self_.data[self_.offset..];
            let len = remaining.len().min(capacity).min(2);
            std::ptr::copy_nonoverlapping(remaining.as_ptr(), buffer, len);
            self_.offset += len;
            *out_read = len;
            true
        }

        let mut context = Context {
            data: b"abcdef",
            offset: 0,
            calls: 0,
        };
        let mut adapter = ReaderAdapter::init(Reader {
            read: Some(read),
            userdata: &mut context as *mut Context as *mut c_void,
        });

        let mut actual = [0u8; 6];
        adapter.read_slice_all(&mut actual).unwrap();
        assert_eq!(b"abcdef", &actual);
        assert_eq!(6, adapter.offset);
        assert!(!adapter.eof);

        assert_eq!(Err(ReadError::EndOfStream), adapter.take_byte());
        assert!(adapter.eof);
        assert!(!adapter.callback_failed);

        let calls_at_eof = context.calls;
        assert_eq!(Err(ReadError::EndOfStream), adapter.take_byte());
        assert_eq!(calls_at_eof, context.calls);
    }

    // upstream test: "ReaderAdapter peek reads only the requested byte"
    #[test]
    fn reader_adapter_peek_reads_only_the_requested_byte() {
        struct Context {
            data: &'static [u8],
            offset: usize,
            last_capacity: usize,
        }
        unsafe extern "C" fn read(
            userdata: *mut c_void,
            buffer: *mut u8,
            capacity: usize,
            out_read: *mut usize,
        ) -> bool {
            let self_: &mut Context = &mut *(userdata as *mut Context);
            self_.last_capacity = capacity;
            let remaining = &self_.data[self_.offset..];
            let len = remaining.len().min(capacity);
            std::ptr::copy_nonoverlapping(remaining.as_ptr(), buffer, len);
            self_.offset += len;
            *out_read = len;
            true
        }

        let mut context = Context {
            data: b"ab",
            offset: 0,
            last_capacity: 0,
        };
        let mut adapter = ReaderAdapter::init(Reader {
            read: Some(read),
            userdata: &mut context as *mut Context as *mut c_void,
        });

        assert_eq!(Ok(b'a'), adapter.peek_byte());
        assert_eq!(1, context.last_capacity);
        assert_eq!(1, adapter.offset);
        assert_eq!(Ok(b'a'), adapter.take_byte());
        assert_eq!(1, adapter.offset);
    }

    // upstream test: "ReaderAdapter distinguishes callback failure and invalid length"
    #[test]
    fn reader_adapter_distinguishes_callback_failure_and_invalid_length() {
        unsafe extern "C" fn failing(
            _: *mut c_void,
            _: *mut u8,
            _: usize,
            _: *mut usize,
        ) -> bool {
            false
        }
        let mut failing_adapter = ReaderAdapter::init(Reader {
            read: Some(failing),
            userdata: std::ptr::null_mut(),
        });
        assert_eq!(Err(ReadError::ReadFailed), failing_adapter.take_byte());
        assert!(failing_adapter.callback_failed);
        assert!(!failing_adapter.eof);
        assert!(!failing_adapter.invalid_read);

        unsafe extern "C" fn oversized(
            _: *mut c_void,
            _: *mut u8,
            capacity: usize,
            out_read: *mut usize,
        ) -> bool {
            *out_read = capacity + 1;
            true
        }
        let mut oversized_adapter = ReaderAdapter::init(Reader {
            read: Some(oversized),
            userdata: std::ptr::null_mut(),
        });
        assert_eq!(Err(ReadError::ReadFailed), oversized_adapter.take_byte());
        assert!(!oversized_adapter.callback_failed);
        assert!(!oversized_adapter.eof);
        assert!(oversized_adapter.invalid_read);
    }

    // upstream test: "ReaderAdapter rejects a null callback"
    #[test]
    fn reader_adapter_rejects_a_null_callback() {
        let mut adapter = ReaderAdapter::init(Reader {
            read: None,
            userdata: std::ptr::null_mut(),
        });
        assert_eq!(Err(ReadError::ReadFailed), adapter.take_byte());
        assert!(adapter.invalid_read);
        assert!(!adapter.callback_failed);
    }

    // upstream test: "WriterAdapter writes vectors and splats"
    #[test]
    fn writer_adapter_writes_vectors_and_splats() {
        struct Context {
            data: [u8; 32],
            len: usize,
        }
        unsafe extern "C" fn write(
            userdata: *mut c_void,
            data: *const u8,
            len: usize,
        ) -> bool {
            let self_: &mut Context = &mut *(userdata as *mut Context);
            std::ptr::copy_nonoverlapping(data, self_.data[self_.len..].as_mut_ptr(), len);
            self_.len += len;
            true
        }

        let mut context = Context {
            data: [0; 32],
            len: 0,
        };
        let mut adapter = WriterAdapter::init(Writer {
            write: Some(write),
            userdata: &mut context as *mut Context as *mut c_void,
        });

        adapter.write_vec_all(&[b"ab", b"cd"]).unwrap();
        adapter.write_splat_all(&[b"!"], 2).unwrap();

        assert_eq!(b"abcd!!", &context.data[..context.len]);
        assert_eq!(6, adapter.offset);
        assert!(!adapter.callback_failed);
    }

    // upstream test: "WriterAdapter buffered batches small writes"
    #[test]
    fn writer_adapter_buffered_batches_small_writes() {
        struct Context {
            data: [u8; 256],
            len: usize,
            calls: usize,
        }
        unsafe extern "C" fn write(
            userdata: *mut c_void,
            data: *const u8,
            len: usize,
        ) -> bool {
            let self_: &mut Context = &mut *(userdata as *mut Context);
            std::ptr::copy_nonoverlapping(data, self_.data[self_.len..].as_mut_ptr(), len);
            self_.len += len;
            self_.calls += 1;
            true
        }

        let mut context = Context {
            data: [0; 256],
            len: 0,
            calls: 0,
        };
        let mut buffer = [0u8; 64];
        let mut adapter = WriterAdapter::init_buffered(
            Writer {
                write: Some(write),
                userdata: &mut context as *mut Context as *mut c_void,
            },
            &mut buffer,
        );

        // Many small writes fit in the buffer: no callback yet.
        for _ in 0..16 {
            adapter.write_all(b"ab").unwrap();
        }
        assert_eq!(0, context.calls);

        // Flush delivers everything in a single call.
        adapter.flush().unwrap();
        assert_eq!(1, context.calls);

        for i in 0..16 {
            assert_eq!(b"ab", &context.data[i * 2..][..2]);
        }
        assert_eq!(32, adapter.offset);
    }

    // upstream test: "WriterAdapter buffered splats and large writes"
    #[test]
    fn writer_adapter_buffered_splats_and_large_writes() {
        struct Context {
            data: [u8; 256],
            len: usize,
            calls: usize,
        }
        unsafe extern "C" fn write(
            userdata: *mut c_void,
            data: *const u8,
            len: usize,
        ) -> bool {
            let self_: &mut Context = &mut *(userdata as *mut Context);
            std::ptr::copy_nonoverlapping(data, self_.data[self_.len..].as_mut_ptr(), len);
            self_.len += len;
            self_.calls += 1;
            true
        }

        let mut context = Context {
            data: [0; 256],
            len: 0,
            calls: 0,
        };
        let mut buffer = [0u8; 16];
        let mut adapter = WriterAdapter::init_buffered(
            Writer {
                write: Some(write),
                userdata: &mut context as *mut Context as *mut c_void,
            },
            &mut buffer,
        );

        // A splat larger than the buffer is chunked, not one call per byte.
        adapter.splat_byte_all(b' ', 40).unwrap();
        // A write larger than the buffer flushes and goes to the callback.
        adapter.write_all(b"0123456789abcdef0").unwrap();
        adapter.write_all(b"xy").unwrap();
        adapter.flush().unwrap();

        let mut expect = [b' '; 40].to_vec();
        expect.extend_from_slice(b"0123456789abcdef0xy");
        assert_eq!(&expect[..], &context.data[..context.len]);
        assert_eq!(context.len, adapter.offset);
        // Chunked delivery: far fewer calls than bytes.
        assert!(context.calls <= 6);
    }

    // upstream test: "WriterAdapter makes callback failure sticky"
    #[test]
    fn writer_adapter_makes_callback_failure_sticky() {
        struct Context {
            calls: usize,
        }
        unsafe extern "C" fn write(
            userdata: *mut c_void,
            _: *const u8,
            _: usize,
        ) -> bool {
            let self_: &mut Context = &mut *(userdata as *mut Context);
            self_.calls += 1;
            false
        }

        let mut context = Context { calls: 0 };
        let mut adapter = WriterAdapter::init(Writer {
            write: Some(write),
            userdata: &mut context as *mut Context as *mut c_void,
        });
        assert_eq!(Err(WriteError::WriteFailed), adapter.write_all(b"x"));
        assert!(adapter.callback_failed);
        assert_eq!(0, adapter.offset);

        assert_eq!(Err(WriteError::WriteFailed), adapter.write_all(b"y"));
        assert_eq!(1, context.calls);
    }

    // upstream test: "WriterAdapter rejects a null callback"
    #[test]
    fn writer_adapter_rejects_a_null_callback() {
        let mut adapter = WriterAdapter::init(Writer {
            write: None,
            userdata: std::ptr::null_mut(),
        });
        assert_eq!(Err(WriteError::WriteFailed), adapter.write_all(b"x"));
        assert!(adapter.invalid_write);
        assert!(!adapter.callback_failed);
    }

    // upstream test: "ReaderAdapter streams into an unbuffered WriterAdapter"
    #[test]
    fn reader_adapter_streams_into_an_unbuffered_writer_adapter() {
        struct ReadContext {
            data: &'static [u8],
            offset: usize,
        }
        unsafe extern "C" fn read(
            userdata: *mut c_void,
            buffer: *mut u8,
            capacity: usize,
            out_read: *mut usize,
        ) -> bool {
            let self_: &mut ReadContext = &mut *(userdata as *mut ReadContext);
            let remaining = &self_.data[self_.offset..];
            let len = remaining.len().min(capacity);
            std::ptr::copy_nonoverlapping(remaining.as_ptr(), buffer, len);
            self_.offset += len;
            *out_read = len;
            true
        }

        struct WriteContext {
            data: [u8; 8],
            len: usize,
        }
        unsafe extern "C" fn write(
            userdata: *mut c_void,
            data: *const u8,
            len: usize,
        ) -> bool {
            let self_: &mut WriteContext = &mut *(userdata as *mut WriteContext);
            std::ptr::copy_nonoverlapping(data, self_.data[self_.len..].as_mut_ptr(), len);
            self_.len += len;
            true
        }

        let mut read_context = ReadContext {
            data: b"stream",
            offset: 0,
        };
        let mut reader = ReaderAdapter::init(Reader {
            read: Some(read),
            userdata: &mut read_context as *mut ReadContext as *mut c_void,
        });
        let mut write_context = WriteContext {
            data: [0; 8],
            len: 0,
        };
        let mut writer = WriterAdapter::init(Writer {
            write: Some(write),
            userdata: &mut write_context as *mut WriteContext as *mut c_void,
        });

        reader.stream_exact(&mut writer, b"stream".len()).unwrap();
        assert_eq!(b"stream", &write_context.data[..write_context.len]);
        assert_eq!(b"stream".len(), reader.offset);
        assert_eq!(b"stream".len(), writer.offset);
    }
}
