// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/lib/parse_int.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InvalidCharacter,
    Overflow,
}

pub fn parseInt<T: std::str::FromStr>(input: &str) -> Result<T, Error> {
    todo!()
}
