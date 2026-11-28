<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT) -->
<!-- Upstream: src/unicode/props_uucode.zig @ c4b980bff796ec248a395241593779c5bfa08a29 -->
<!-- Upstream data: uucode 0.2.0 @ 1fb73433bba5d93366c57f23ff2e9d7939746500 (MIT AND Unicode-3.0) -->
<!-- Port date: 2026-11-28 -->

# uucode fixture data (`uucode_fixtures.bin`)

This binary is generated fixture data, not hand-written source. It was emitted
by a Zig helper linked against the **pinned** `uucode 0.2.0` package
(`1fb73433bba5d93366c57f23ff2e9d7939746500`) with Ghostty's pinned
`src/build/uucode_config.zig` and the `tables.zig` produced by that same oracle
build. Nothing is updated from newer Unicode releases.

It backs the 1:1 ports of the two upstream table parity tests
(`props_uucode.zig:78-97`, `symbols_uucode.zig:48-66`) and of
`props_uucode.get`; the generated `props_table.rs` / `symbols_table.rs` stay
byte-identical to the pinned `props-unigen` / `symbols-unigen` output.

Layout (all little-endian byte arrays, offsets in codepoints):

| Offset (bytes) | Length | Field | Upstream source |
|---|---:|---|---|
| `0` | `0x110000` | `uucode.get(.width, cp)` | `src/build/uucode_config.zig:85-126` |
| `0x110000` | `0x110000` | `uucode.get(.is_symbol, cp)` | `symbols_uucode.zig:14-17` |
| `0x220000` | `0x110000` | `uucode.get(.wcwidth_zero_in_grapheme, cp)` | `props_uucode.zig:31-32` |
| `0x330000` | `0x110000` | `uucode.get(.grapheme_break_no_control, cp)` as enum discriminant | `props_uucode.zig:16,33` |
| `0x440000` | `0x110000` | `uucode.get(.is_emoji_vs_base, cp)` | `props_uucode.zig:34` |
| `0x550000` | `8192` | precomputed grapheme-break `Value` bytes: bit 0 result, bits 1-3 `BreakState`; key `state | gb1<<3 | gb2<<8` | `grapheme.zig:157-207` |

Total size: 5,578,752 bytes. The uucode license (`MIT AND Unicode-3.0`) is
copied verbatim as `LICENSE.uucode.txt` in this directory.
