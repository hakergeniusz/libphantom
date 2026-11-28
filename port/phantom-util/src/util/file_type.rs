// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/file_type.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileType {
    Unknown,
    Text,
    Elf,
    MachO,
    Pe,
    Png,
    Jpeg,
    Gif,
    Webp,
    Pdf,
    Zip,
    Gzip,
    Zstd,
    Wasm,
    Font,
    Image,
    Audio,
    Video,
}

impl FileType {
    pub fn detect(contents: &[u8]) -> FileType {
        todo!()
    }
    pub fn guessFromExtension(extension: &str) -> FileType {
        todo!()
    }
}
