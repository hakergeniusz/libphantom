// SPDX-License-Identifier: MIT
// Upstream: src/renderer/opengl/buffer.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Typed GPU buffers (upstream/src/renderer/opengl/buffer.zig).
use glow::HasContext;

use crate::render::Error;

#[derive(Debug, Clone, Copy)]
pub struct Options {
    pub target: u32,
    pub usage: u32,
}

impl Default for Options {
    fn default() -> Self {
        Self { target: glow::ARRAY_BUFFER, usage: glow::DYNAMIC_DRAW }
    }
}

/// OpenGL data storage for a set of equal types (vertex buffers, etc.).
pub struct Buffer<'a, T> {
    pub gl: &'a glow::Context,
    pub buffer: glow::Buffer,
    pub opts: Options,
    /// Allocated length in units of T (upstream counts T's, not bytes).
    pub len: usize,
    _marker: core::marker::PhantomData<T>,
}

/// Reinterpret POD vertex data as bytes for GL upload. Upstream passes the
/// same memory straight to glBufferData; all T used here are plain structs.
fn as_bytes<T>(data: &[T]) -> &[u8] {
    unsafe {
        core::slice::from_raw_parts(
            data.as_ptr() as *const u8,
            core::mem::size_of_val(data),
        )
    }
}

impl<'a, T> Buffer<'a, T> {
    /// Initialize a buffer with a pre-allocated length.
    pub fn init(gl: &'a glow::Context, opts: Options, len: usize) -> Result<Self, Error> {
        unsafe {
            let buffer = gl.create_buffer().map_err(|_| Error::OpenGLFailed)?;
            gl.bind_buffer(opts.target, Some(buffer));
            gl.buffer_data_size(opts.target, (len * core::mem::size_of::<T>()) as i32, opts.usage);
            gl.bind_buffer(opts.target, None);
            Ok(Self { gl, buffer, opts, len, _marker: core::marker::PhantomData })
        }
    }

    /// Initialize the buffer filled with the given data.
    pub fn init_fill(gl: &'a glow::Context, opts: Options, data: &[T]) -> Result<Self, Error> {
        unsafe {
            let buffer = gl.create_buffer().map_err(|_| Error::OpenGLFailed)?;
            gl.bind_buffer(opts.target, Some(buffer));
            gl.buffer_data_u8_slice(opts.target, as_bytes(data), opts.usage);
            gl.bind_buffer(opts.target, None);
            Ok(Self {
                gl,
                buffer,
                opts,
                // Upstream initFill stores data.len * @sizeOf(T) here.
                len: data.len() * core::mem::size_of::<T>(),
                _marker: core::marker::PhantomData,
            })
        }
    }

    pub fn deinit(self) {
        unsafe { self.gl.delete_buffer(self.buffer) }
    }

    /// Sync new contents; reallocates to double the required size if needed.
    pub fn sync(&mut self, data: &[T]) -> Result<(), Error> {
        unsafe {
            self.gl.bind_buffer(self.opts.target, Some(self.buffer));
            if data.len() > self.len {
                self.len = data.len() * 2;
                self.gl.buffer_data_size(self.opts.target, (self.len * core::mem::size_of::<T>()) as i32, self.opts.usage);
            }
            self.gl.buffer_sub_data_u8_slice(self.opts.target, 0, as_bytes(data));
            self.gl.bind_buffer(self.opts.target, None);
            Ok(())
        }
    }

    /// Sync from an array of lists; returns the number of items synced.
    pub fn sync_from_array_lists(&mut self, lists: &[&[T]]) -> Result<usize, Error> {
        unsafe {
            self.gl.bind_buffer(self.opts.target, Some(self.buffer));
            let total_len: usize = lists.iter().map(|l| l.len()).sum();
            if total_len > self.len {
                self.len = total_len * 2;
                self.gl.buffer_data_size(self.opts.target, (self.len * core::mem::size_of::<T>()) as i32, self.opts.usage);
            }
            let mut i = 0usize;
            for list in lists {
                self.gl.buffer_sub_data_u8_slice(self.opts.target, i as i32, as_bytes(list));
                i += list.len() * core::mem::size_of::<T>();
            }
            self.gl.bind_buffer(self.opts.target, None);
            Ok(total_len)
        }
    }
}
