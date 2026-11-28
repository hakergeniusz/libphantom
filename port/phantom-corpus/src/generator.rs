// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/synthetic/Generator.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! A common interface for all generators (upstream `Generator.zig`).
//! The Zig type-erased `ptr` + `nextFn` pair becomes a borrowed trait object.

use crate::writer::{WriteFailed, Writer};

/// Upstream `pub const Error = error{WriteFailed}`.
pub type Error = WriteFailed;

/// Upstream `Generator`: vtable-like handle around a generator instance.
pub struct Generator<'a> {
    inner: &'a mut dyn Generate,
}

impl<'a> Generator<'a> {
    /// Mirrors `Generator.init(pointer, nextFn)`.
    pub fn init(generator: &'a mut dyn Generate) -> Generator<'a> {
        Generator { inner: generator }
    }

    /// Mirrors `Generator.next(self, writer, max_size)`.
    pub fn next(
        &mut self,
        writer: &mut dyn Writer,
        max_size: usize,
    ) -> Result<(), Error> {
        self.inner.next(writer, max_size)
    }
}

/// The Rust seam corresponding to the Zig `nextFn` function pointer.
pub trait Generate {
    fn next(
        &mut self,
        writer: &mut dyn Writer,
        max_len: usize,
    ) -> Result<(), Error>;
}
