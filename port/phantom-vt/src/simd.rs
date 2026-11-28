// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/simd/main.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/simd/vt.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/simd/base64.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/simd/base64_scalar.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/simd/codepoint_width.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/simd/index_of.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! SIMD parser seam, scalar-first (D8). Vendored C++ kernels deferred.

pub mod base64 {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Error {
        Base64Invalid,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Padding {
        Required,
        Optional,
    }

    pub fn maxLen(input: &[u8]) -> usize {
        todo!()
    }
    pub fn decode<'a>(input: &[u8], output: &'a mut [u8]) -> Result<&'a [u8], Error> {
        todo!()
    }
    pub fn decodeStrict<'a>(input: &[u8], output: &'a mut [u8], padding: Padding) -> Result<&'a [u8], Error> {
        todo!()
    }

    pub struct Streaming {
        pub buf: [u8; 4],
        pub len: usize,
    }

    impl Streaming {
        pub fn maxLen(&self, input: &[u8]) -> usize {
            todo!()
        }
        pub fn feed(&mut self, input: &[u8], output: &mut [u8]) -> Result<usize, Error> {
            todo!()
        }
        pub fn finish(&mut self) -> Result<(), Error> {
            todo!()
        }
    }
}

pub mod vt {
    #[derive(Debug, Clone, Copy)]
    pub struct Decoded {
        pub consumed: usize,
        pub codepoint: u32,
    }

    /// `pub fn utf8DecodeUntilControlSeq(...)`.
    pub fn utf8DecodeUntilControlSeq(input: &[u8]) -> Decoded {
        todo!()
    }
}

pub fn codepointWidth(cp: u32) -> i8 {
    todo!()
}
pub fn indexOf(input: &[u8], needle: u8) -> Option<usize> {
    todo!()
}
pub fn lanes<T>() -> Option<usize> {
    todo!()
}
