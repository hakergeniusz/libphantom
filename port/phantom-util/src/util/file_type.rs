// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/file_type.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Ported from upstream/src/file_type.zig. `type_details` becomes a static
//! table of (type, signatures-with-wildcards, extensions); the two `inline for`
//! loops become ordinary loops (D11 section 3). Upstream has 0 test blocks.

/// A `?u8` signature byte: `None` is a wildcard (upstream `null`).
type Sig = &'static [Option<u8>];

struct TypeDetail {
    typ: FileType,
    sigs: &'static [Sig],
    exts: &'static [&'static str],
}

static TYPE_DETAILS: &[TypeDetail] = &[
    TypeDetail {
        typ: FileType::Jpeg,
        sigs: &[
            &[Some(0xFF), Some(0xD8), Some(0xFF), Some(0xDB)],
            &[
                Some(0xFF), Some(0xD8), Some(0xFF), Some(0xE0), Some(0x00), Some(0x10),
                Some(b'J'), Some(b'F'), Some(b'I'), Some(b'F'), Some(0x00), Some(0x01),
            ],
            &[Some(0xFF), Some(0xD8), Some(0xFF), Some(0xEE)],
            &[
                Some(0xFF), Some(0xD8), Some(0xFF), Some(0xE1), None, None,
                Some(b'E'), Some(b'x'), Some(b'i'), Some(b'f'), Some(0x00), Some(0x00),
            ],
            &[Some(0xFF), Some(0xD8), Some(0xFF), Some(0xE0)],
        ],
        exts: &[".jpg", ".jpeg", ".jfif"],
    },
    TypeDetail {
        typ: FileType::Png,
        sigs: &[&[
            Some(0x89), Some(b'P'), Some(b'N'), Some(b'G'),
            Some(0x0D), Some(0x0A), Some(0x1A), Some(0x0A),
        ]],
        exts: &[".png"],
    },
    TypeDetail {
        typ: FileType::Gif,
        sigs: &[
            &[Some(b'G'), Some(b'I'), Some(b'F'), Some(b'8'), Some(b'7'), Some(b'a')],
            &[Some(b'G'), Some(b'I'), Some(b'F'), Some(b'8'), Some(b'9'), Some(b'a')],
        ],
        exts: &[".gif"],
    },
    TypeDetail {
        typ: FileType::Bmp,
        sigs: &[&[Some(b'B'), Some(b'M')]],
        exts: &[".bmp"],
    },
    TypeDetail {
        typ: FileType::Qoi,
        sigs: &[&[Some(b'q'), Some(b'o'), Some(b'i'), Some(b'f')]],
        exts: &[".qoi"],
    },
    TypeDetail {
        typ: FileType::Webp,
        sigs: &[&[
            Some(b'R'), Some(b'I'), Some(b'F'), Some(b'F'),
            None, None, None, None,
            Some(b'W'), Some(b'E'), Some(b'B'), Some(b'P'),
        ]],
        exts: &[".webp"],
    },
];

/// Helper for detecting file types based on magic bytes.
/// Ref: https://en.wikipedia.org/wiki/List_of_file_signatures
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileType {
    Jpeg,
    Png,
    Gif,
    Bmp,
    Qoi,
    Webp,
    Unknown,
}

impl FileType {
    /// Detect file type based on the magic bytes at the start of the contents.
    pub fn detect(contents: &[u8]) -> FileType {
        for detail in TYPE_DETAILS {
            for signature in detail.sigs {
                if contents.len() >= signature.len() {
                    let matched = signature
                        .iter()
                        .enumerate()
                        .all(|(i, sig)| match sig {
                            Some(s) => contents[i] == *s,
                            None => true,
                        });
                    if matched {
                        return detail.typ;
                    }
                }
            }
        }
        FileType::Unknown
    }

    /// Guess file type from its extension (ASCII case-insensitive).
    pub fn guessFromExtension(extension: &str) -> FileType {
        for detail in TYPE_DETAILS {
            for ext in detail.exts {
                if extension.eq_ignore_ascii_case(ext) {
                    return detail.typ;
                }
            }
        }
        FileType::Unknown
    }
}
