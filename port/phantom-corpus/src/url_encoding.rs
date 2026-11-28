// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/string_encoding.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Support helper for the OSC generator: `urlPercentEncode` from upstream
//! `src/os/string_encoding.zig:296-306` (using `std.Uri.Component.percentEncode`).

use crate::writer::{Error, Writer};

fn is_valid_char(c: u8) -> bool {
    !matches!(c, b' ' | b';' | b'=') && c.is_ascii_graphic()
}

/// Write data to the writer after URI percent encoding.
pub fn url_percent_encode(writer: &mut dyn Writer, data: &[u8]) -> Result<(), Error> {
    let mut start = 0;
    for (index, char) in data.iter().enumerate() {
        if is_valid_char(*char) {
            continue;
        }
        writer.write_all(&data[start..index])?;
        writer.write_fmt(format_args!("%{:02X}", char))?;
        start = index + 1;
    }
    writer.write_all(&data[start..])
}
