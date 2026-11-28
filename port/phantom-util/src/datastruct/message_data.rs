// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/datastruct/message_data.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! `pub fn MessageData(comptime Elem, comptime small_size) type`.

pub enum MessageData<E, const SMALL: usize> {
    Small(Vec<E>),
    Large(Vec<E>),
}

impl<E, const SMALL: usize> MessageData<E, SMALL> {
    pub fn init() -> Self {
        todo!()
    }
    pub fn deinit(self) {
        todo!()
    }
    pub fn slice(&self) -> &[E] {
        todo!()
    }
    pub fn append(&mut self, item: E) -> Result<(), Error> {
        todo!()
    }
}

#[derive(Debug)]
pub enum Error {
    OutOfMemory,
}
