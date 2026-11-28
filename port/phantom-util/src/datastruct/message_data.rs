// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/datastruct/message_data.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Data carrier for thread messages ported from
//! upstream/src/datastruct/message_data.zig. Upstream's three union arms
//! (small inline array / stable slice / allocator-owned) become enum variants;
//! Rust `Vec` supplies the backing storage. Same 3 upstream test blocks.

#[derive(Debug)]
pub enum Error {
    OutOfMemory,
}

pub enum MessageData<E, const SMALL: usize> {
    /// Data small enough to fit inline upstream (modeled by a Vec with the
    /// same capacity limit; `SMALL` is upstream's `Small.Max`).
    Small(Vec<E>),
    /// A stable borrowed slice passed straight through upstream. Rust models
    /// it as an owned copy so the variant has no lifetime parameters.
    Stable(Vec<E>),
    /// Allocated data that must be freed (upstream `Alloc` with its allocator).
    Alloc(Vec<E>),
}

impl<E: Clone, const SMALL: usize> MessageData<E, SMALL> {
    /// Initialize from a slice, choosing `Small` when it fits (upstream
    /// `init` never auto-detects stable pointers).
    pub fn init(data: &[E]) -> Result<Self, Error> {
        let mut buf = Vec::new();
        buf.try_reserve_exact(data.len()).map_err(|_| Error::OutOfMemory)?;
        buf.extend_from_slice(data);
        if data.len() <= SMALL {
            Ok(MessageData::Small(buf))
        } else {
            Ok(MessageData::Alloc(buf))
        }
    }

    /// Construct the stable-pointer variant explicitly (upstream `.stable`).
    pub fn stable(data: &[E]) -> Result<Self, Error> {
        let mut buf = Vec::new();
        buf.try_reserve_exact(data.len()).map_err(|_| Error::OutOfMemory)?;
        buf.extend_from_slice(data);
        Ok(MessageData::Stable(buf))
    }

    /// Upstream `deinit` only frees the `alloc` arm; Rust `Vec` drops itself.
    pub fn deinit(self) {}

    /// Const slice over the contained data (upstream `slice`).
    pub fn slice(&self) -> &[E] {
        match self {
            MessageData::Small(v) | MessageData::Stable(v) | MessageData::Alloc(v) => v,
        }
    }

    pub fn append(&mut self, item: E) -> Result<(), Error> {
        match self {
            MessageData::Small(v) | MessageData::Stable(v) | MessageData::Alloc(v) => {
                v.try_reserve(1).map_err(|_| Error::OutOfMemory)?;
                v.push(item);
                Ok(())
            }
        }
    }

    pub fn is_small(&self) -> bool {
        matches!(self, MessageData::Small(_))
    }

    pub fn is_alloc(&self) -> bool {
        matches!(self, MessageData::Alloc(_))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "MessageData init small"
    #[test]
    fn message_data_init_small() {
        let input = b"hello!";
        let io = MessageData::<u8, 10>::init(input).unwrap();
        assert!(io.is_small());
    }

    // upstream test: "MessageData init alloc"
    #[test]
    fn message_data_init_alloc() {
        let mut input = [0u8; 7 * 100];
        for i in 0..100 {
            input[i * 7..][0..7].copy_from_slice(b"hello! ");
        }
        let io = MessageData::<u8, 10>::init(&input).unwrap();
        assert!(io.is_alloc());
        assert_eq!(io.slice(), &input[..]);
    }

    // upstream test: "MessageData small fits non-u8 sized data"
    #[test]
    fn message_data_small_fits_non_u8_sized_data() {
        const LEN: usize = 500;
        let input = [b'X'; LEN];
        let io = MessageData::<u8, LEN>::init(&input).unwrap();
        assert!(io.is_small());
    }
}
