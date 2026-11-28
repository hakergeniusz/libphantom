<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors -->
<!-- Analysis document, not ported source. Upstream pin: c4b980bff796ec248a395241593779c5bfa08a29 -->

# T-0003 area map: upstream inventory, test blocks, dependencies, vt boundary

Upstream: `upstream/` (read-only clone), pinned sha `c4b980bff796ec248a395241593779c5bfa08a29` (1.4.1-dev, `minimum_zig_version 0.17.0`). Generated 2026-11-28 from that tree only. Every number below is reproducible with the commands in the Appendix. This document feeds W1 card contents: each area's table is a copy-paste list of upstream paths, byte sizes, `wc -l` LOC and upstream test-block counts.

## 0. Method and test-block counting (read this first)

- File inventory: `fd -t f . upstream/src | sort`; bytes via `stat -c%s`; LOC via `wc -l` (physical lines, includes blank/comment lines). All 1047 files under `upstream/src` are assigned to exactly one area, so the grand total reconciles.
- Reconciliation with the BASELINE.md total of **4778**: `rg -c 'test "' upstream/src`, summed over files, is 4778. That method counts matching *lines*, not test declarations: **4764** are real Zig 0.17 named declarations at line start, plus **14 false positives** (9 `//!`/`//` commented-out tests in Zig doc comments and code, 5 `if test "$..."` shell commands in fish/bash integration scripts).
- Zig 0.17 test declaration variants observed in this tree, counted with anchored regexes:
  - `rg -c '^[[:space:]]*test[[:space:]]+"'` = **4764** (named, quoted)
  - `rg -c '^[[:space:]]*test[[:space:]]*\{'` = **85** (anonymous `test {`)
  - `rg -c '^[[:space:]]*test[[:space:]]+[_[:alnum:]]+[[:space:]]*\{'` = **68** (bare_identifier, e.g. `test isSafe {`; a 0.17-style name without quotes)
  - Total real test blocks: **4917** (4764 + 85 + 68). Cross-check: `rg -c '^[[:space:]]*test\b' upstream/src` sums to 4918, of which one is prose in `upstream/src/terminal/c/AGENTS.md`.
- The `Test blocks` column in every inventory table is the real declaration count (named + anonymous + bare identifier). The `` `test "` hits `` column is the BASELINE.md method, kept so the 4778 baseline is reproducible and auditable. W1 coverage reports must use `Test blocks` as the denominator, and any waiver must state which block was not ported and why.
- PLAN.md section 6 says `src/terminal.zig`; that file does not exist at this pin. The vt core root is `src/terminal/main.zig`. Root-level `src/*.zig` files are assigned below by actual role (e.g. `termio.zig` to A5, `renderer.zig` to A10, `lib_vt.zig` to A1) rather than all being dumped into A8, so that each W1 card owns a coherent module.

## 1. Area summary

`Raw` = ``rg -c 'test "'`` hits; `Blocks` = real test declarations. `EXCLUDED` is out of v1 scope but included so the file/LOC totals cover the whole pinned `src/` tree.

| Area | Upstream | Target crate / module | Files | Zig files | Bytes | LOC | Raw | Blocks |
|---|---|---|---:|---:|---:|---:|---:|---:|
| A1 | `src/terminal.zig` (actually `src/terminal/main.zig`), `src/terminal/`, `src/lib_vt.zig` | `phantom-vt` (terminal core + vt root) | 226 | 174 | 8,454,114 | 235,089 | 3603 | 3638 |
| A2 | `src/simd/` | `phantom-vt` (simd, scalar-first) | 12 | 6 | 95,961 | 2,518 | 31 | 31 |
| A3 | `src/unicode/` | `phantom-vt` (unicode) | 8 | 8 | 36,651 | 961 | 11 | 12 |
| A4 | `src/terminfo/` | `phantom-vt` (terminfo) | 3 | 3 | 32,678 | 673 | 3 | 4 |
| A5 | `src/termio/`, `src/termio.zig`, `src/pty.zig`, `src/pty.c` | `phantom-termio` | 12 | 11 | 299,455 | 8,000 | 36 | 41 |
| A6 | `src/config/`, `src/config.zig` | `phantom-core` (config) | 25 | 21 | 568,874 | 15,497 | 188 | 191 |
| A7 | `src/input/`, `src/input.zig` | `phantom-core` (input) | 18 | 18 | 469,483 | 13,477 | 258 | 267 |
| A8 | root `src/App.zig`, `Surface.zig`, `Command.zig`, `surface_mouse.zig`, `main*.zig` (app entry), `src/lib/` | `phantom-core` (app/surface/lib) | 31 | 30 | 522,958 | 14,257 | 65 | 69 |
| A9 | `src/font/` | `phantom-font` | 116 | 51 | 28,134,528 | 231,995 | 168 | 190 |
| A10 | `src/renderer/`, `src/renderer.zig` | `phantom-render` | 54 | 39 | 556,544 | 15,852 | 36 | 39 |
| A11 | `src/os/` | `phantom-os` | 34 | 33 | 174,594 | 4,739 | 46 | 56 |
| A12 | `src/cli/`, `src/cli.zig`, `src/helpgen.zig` | `phantom-cli` | 32 | 30 | 365,233 | 10,244 | 110 | 121 |
| A13 | `src/datastruct/`, `src/extra/`, root util (`crc32c`, `fastmem`, `fastprint`, `file_type`, `global`, `math`, `quirks`, `quirks_memset`, `tripwire`) | `phantom-util` | 28 | 28 | 322,495 | 9,215 | 103 | 110 |
| A14 | `src/inspector/` | `phantom-inspector` (feature) | 14 | 13 | 177,281 | 5,068 | 0 | 1 |
| A15 | `src/shell-integration/` | copied data into `phantom-termio` | 7 | 0 | 70,732 | 1,746 | 5 | 0 |
| A16 | `src/crash/`, `src/synthetic/`, `src/benchmark/`, `src/stb/`, `src/build/`, root build helpers | various (criterion benches, build.rs, corpus gen) | 336 | 89 | 2,906,086 | 39,348 | 49 | 76 |
| **In-scope total (A1..A16)** | | | **956** | **554** | **43,187,678** | **608,679** | **4712** | **4846** |
| EXCLUDED | `src/apprt/`, `src/apprt.zig` | phase 2 | 91 | 69 | 1,108,606 | 32,735 | 66 | 71 |
| **Grand total (`upstream/src`)** | | | **1047** | **623** | **44,296,284** | **641,414** | **4778** | **4917** |

Waiver candidates by area (to be converted into one-line waivers in each W1 card if not ported):

- A1: `terminal/c/abi/*.json` (3 x 5921 LOC ABI manifests), `ghostty-vt.map`, `types.schema.json`, `AGENTS.md` are data/attribution, not code; `terminal/c/abi_test.zig` needs translated C headers (`ghostty-vt-h`) and belongs to W2 ABI parity.
- A2: 6 non-Zig files are vendored C++/`h` SIMD kernels; D8 says scalar-first, so these are staged for a later optimization card, not a "ported test" waiver.
- A3: `props_uucode.zig` / `symbols_uucode.zig` tests compare generated tables against the `uucode` dependency; if Rust uses pre-generated tables, port the assertions against the same fixture data (D5).
- A4: terminfo data files ship as data; parser tests port 1:1.
- A5: `src/pty.c` is a C shim, port or replace via Rust pty glue; its 0 test blocks is not a waiver.
- A8: `lib/compat/*.zig` Windows/fd shims and `lib/allocator/wasm.zig` are non-Linux paths; defer with a one-line platform reason.
- A9: 65 non-Zig files are mostly `font/res/*.ttf|otf` plus license texts (verbatim copy, no tests); macOS CoreText/CoreGraphics paths deferred (D4).
- A10: Metal backend/shaders deferred; GLSL shader files copied verbatim with upstream headers (D9).
- A11: macOS/Windows/wasm arms deferred on Linux.
- A14: feature-gated; its single anonymous `refAllDecls` block is a compile-smoke test, port as a Rust `#[test]` that touches the API surface.
- A15: shell scripts are copied verbatim with attribution; the 5 `test "` hits are fish/bash syntax false positives, not upstream Zig tests.
- A16: `src/build/**` becomes cargo/build.rs equivalents (no 1:1 Rust tests), `src/benchmark/**` becomes criterion benches; `src/synthetic/**` is tooling, its 28 blocks are still ported 1:1 because W3 generators use them.
## 2. Per-area file inventories

Every file under `upstream/src` appears exactly once below, grouped by target crate/module (the `####` heading). `Bytes` is `stat -c%s`, `LOC` is `wc -l`, `` `test "` hits `` is the BASELINE.md counting method, and `Test blocks` is the 1:1 porting denominator (named + anonymous + bare identifier). Paths are relative to the libphantom root so they can be copied straight into W1 cards. Section 8 lists waiver candidates per area; `EXCLUDED` is included at the end only for completeness.

### Area A1

#### (src root)

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/lib_vt.zig` | 32599 | 565 | 0 | 1 |

#### terminal

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/terminal/ansi.zig` | 2405 | 109 | 0 | 0 |
| `upstream/src/terminal/apc.zig` | 24630 | 766 | 22 | 22 |
| `upstream/src/terminal/bitmap_allocator.zig` | 43477 | 1221 | 25 | 25 |
| `upstream/src/terminal/build_options.zig` | 13774 | 333 | 1 | 2 |
| `upstream/src/terminal/charsets.zig` | 3272 | 115 | 0 | 1 |
| `upstream/src/terminal/clipboard.zig` | 8702 | 256 | 0 | 1 |
| `upstream/src/terminal/color.zig` | 55512 | 1475 | 26 | 29 |
| `upstream/src/terminal/compress.zig` | 538 | 15 | 0 | 1 |
| `upstream/src/terminal/csi.zig` | 1161 | 56 | 0 | 0 |
| `upstream/src/terminal/cursor.zig` | 811 | 25 | 0 | 0 |
| `upstream/src/terminal/dcs.zig` | 18112 | 571 | 10 | 10 |
| `upstream/src/terminal/device_attributes.zig` | 6925 | 227 | 7 | 7 |
| `upstream/src/terminal/device_status.zig` | 5033 | 147 | 4 | 4 |
| `upstream/src/terminal/dnd.zig` | 5243 | 174 | 1 | 1 |
| `upstream/src/terminal/focus.zig` | 1194 | 39 | 2 | 2 |
| `upstream/src/terminal/formatter.zig` | 286400 | 8427 | 127 | 127 |
| `upstream/src/terminal/fraction.zig` | 5369 | 145 | 0 | 1 |
| `upstream/src/terminal/hash_map.zig` | 71424 | 1918 | 27 | 27 |
| `upstream/src/terminal/highlight.zig` | 7029 | 213 | 0 | 0 |
| `upstream/src/terminal/hyperlink.zig` | 7657 | 236 | 0 | 0 |
| `upstream/src/terminal/kitty.zig` | 554 | 17 | 0 | 1 |
| `upstream/src/terminal/lib.zig` | 7097 | 183 | 1 | 1 |
| `upstream/src/terminal/main.zig` | 4346 | 108 | 0 | 1 |
| `upstream/src/terminal/mem.zig` | 18916 | 436 | 4 | 4 |
| `upstream/src/terminal/modes.zig` | 23787 | 604 | 16 | 20 |
| `upstream/src/terminal/mouse.zig` | 4526 | 169 | 2 | 3 |
| `upstream/src/terminal/osc.zig` | 44926 | 1320 | 7 | 8 |
| `upstream/src/terminal/PageList.zig` | 811162 | 22680 | 317 | 317 |
| `upstream/src/terminal/page.zig` | 207907 | 5550 | 69 | 67 |
| `upstream/src/terminal/Parser.zig` | 36148 | 1128 | 25 | 26 |
| `upstream/src/terminal/parse_table.zig` | 15816 | 448 | 3 | 4 |
| `upstream/src/terminal/paste.zig` | 10100 | 248 | 0 | 1 |
| `upstream/src/terminal/point.zig` | 4697 | 119 | 0 | 0 |
| `upstream/src/terminal/ref_counted_set.zig` | 48806 | 1281 | 7 | 7 |
| `upstream/src/terminal/render.zig` | 233189 | 6084 | 63 | 63 |
| `upstream/src/terminal/ScreenSet.zig` | 5149 | 154 | 1 | 2 |
| `upstream/src/terminal/Screen.zig` | 456427 | 12979 | 232 | 232 |
| `upstream/src/terminal/search.zig` | 749 | 23 | 0 | 1 |
| `upstream/src/terminal/selection_codepoints.zig` | 898 | 31 | 0 | 0 |
| `upstream/src/terminal/SelectionGesture.zig` | 76668 | 2134 | 36 | 36 |
| `upstream/src/terminal/Selection.zig` | 54799 | 1676 | 20 | 20 |
| `upstream/src/terminal/sgr.zig` | 33771 | 1114 | 31 | 31 |
| `upstream/src/terminal/size_report.zig` | 4952 | 184 | 6 | 6 |
| `upstream/src/terminal/size.zig` | 8313 | 227 | 5 | 5 |
| `upstream/src/terminal/stream_continuation.zig` | 34244 | 810 | 11 | 11 |
| `upstream/src/terminal/stream_terminal.zig` | 304701 | 7936 | 150 | 150 |
| `upstream/src/terminal/stream.zig` | 292991 | 7659 | 94 | 95 |
| `upstream/src/terminal/StringMap.zig` | 8782 | 296 | 3 | 3 |
| `upstream/src/terminal/style.zig` | 46814 | 1282 | 41 | 41 |
| `upstream/src/terminal/sys.zig` | 3807 | 102 | 1 | 1 |
| `upstream/src/terminal/Tabstops.zig` | 9039 | 297 | 7 | 7 |
| `upstream/src/terminal/Terminal.zig` | 726065 | 20214 | 511 | 511 |
| `upstream/src/terminal/tmux.zig` | 430 | 13 | 0 | 1 |
| `upstream/src/terminal/UTF8Decoder.zig` | 4818 | 142 | 3 | 3 |
| `upstream/src/terminal/x11_color.zig` | 4352 | 107 | 1 | 2 |
| `upstream/src/terminal/xt_checksum.zig` | 17262 | 479 | 12 | 12 |

#### terminal/apc

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/terminal/apc/glyph/AGENTS.md` | 393 | 9 | 0 | 0 |
| `upstream/src/terminal/apc/glyph/execute.zig` | 10869 | 367 | 12 | 12 |
| `upstream/src/terminal/apc/glyph/Glossary.zig` | 19554 | 514 | 11 | 11 |
| `upstream/src/terminal/apc/glyph/request.zig` | 30773 | 872 | 19 | 19 |
| `upstream/src/terminal/apc/glyph/response.zig` | 12664 | 346 | 12 | 12 |
| `upstream/src/terminal/apc/glyph.zig` | 6770 | 165 | 0 | 1 |

#### terminal/c

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/terminal/c/abi/aarch64-macos.json` | 132866 | 5921 | 0 | 0 |
| `upstream/src/terminal/c/abi/check.zig` | 41159 | 1157 | 9 | 9 |
| `upstream/src/terminal/c/abi/symbols.txt` | 6055 | 209 | 0 | 0 |
| `upstream/src/terminal/c/abi_test.zig` | 17978 | 494 | 2 | 2 |
| `upstream/src/terminal/c/abi/wasm32-freestanding.json` | 132819 | 5921 | 0 | 0 |
| `upstream/src/terminal/c/abi/x86_64-linux-gnu.json` | 132865 | 5921 | 0 | 0 |
| `upstream/src/terminal/c/AGENTS.md` | 4861 | 103 | 0 | 0 |
| `upstream/src/terminal/c/allocator.zig` | 2151 | 70 | 6 | 6 |
| `upstream/src/terminal/c/build_info.zig` | 8283 | 246 | 13 | 13 |
| `upstream/src/terminal/c/cell.zig` | 7329 | 245 | 8 | 8 |
| `upstream/src/terminal/c/color_scheme.zig` | 2581 | 66 | 5 | 5 |
| `upstream/src/terminal/c/color.zig` | 20331 | 625 | 23 | 23 |
| `upstream/src/terminal/c/focus.zig` | 2181 | 58 | 4 | 4 |
| `upstream/src/terminal/c/formatter.zig` | 32366 | 1011 | 17 | 17 |
| `upstream/src/terminal/c/ghostty-vt.map` | 1262 | 40 | 0 | 0 |
| `upstream/src/terminal/c/grid_ref_tracked.zig` | 8248 | 236 | 4 | 4 |
| `upstream/src/terminal/c/grid_ref.zig` | 10447 | 327 | 11 | 11 |
| `upstream/src/terminal/c/io.zig` | 28474 | 776 | 11 | 11 |
| `upstream/src/terminal/c/key_encode.zig` | 12794 | 397 | 7 | 7 |
| `upstream/src/terminal/c/key_event.zig` | 11600 | 320 | 5 | 5 |
| `upstream/src/terminal/c/kitty_graphics.zig` | 85570 | 2327 | 45 | 45 |
| `upstream/src/terminal/c/main.zig` | 49820 | 942 | 6 | 7 |
| `upstream/src/terminal/c/modes.zig` | 4049 | 105 | 7 | 7 |
| `upstream/src/terminal/c/mouse_encode.zig` | 25588 | 778 | 10 | 10 |
| `upstream/src/terminal/c/mouse_event.zig` | 7068 | 213 | 5 | 5 |
| `upstream/src/terminal/c/osc.zig` | 8536 | 284 | 6 | 6 |
| `upstream/src/terminal/c/paste.zig` | 23252 | 603 | 17 | 17 |
| `upstream/src/terminal/c/render.zig` | 129463 | 3812 | 64 | 63 |
| `upstream/src/terminal/c/result.zig` | 249 | 12 | 0 | 0 |
| `upstream/src/terminal/c/row.zig` | 5781 | 194 | 6 | 6 |
| `upstream/src/terminal/c/search.zig` | 36778 | 1055 | 18 | 18 |
| `upstream/src/terminal/c/selection_gesture.zig` | 48709 | 1510 | 19 | 19 |
| `upstream/src/terminal/c/selection.zig` | 11359 | 320 | 0 | 0 |
| `upstream/src/terminal/c/sgr.zig` | 4983 | 189 | 3 | 3 |
| `upstream/src/terminal/c/size_report.zig` | 2885 | 91 | 5 | 5 |
| `upstream/src/terminal/c/snapshot.zig` | 69855 | 2026 | 8 | 8 |
| `upstream/src/terminal/c/style.zig` | 12384 | 308 | 3 | 3 |
| `upstream/src/terminal/c/sys.zig` | 15367 | 503 | 10 | 10 |
| `upstream/src/terminal/c/terminal.zig` | 289447 | 8180 | 146 | 146 |
| `upstream/src/terminal/c/types.schema.json` | 15440 | 647 | 0 | 0 |
| `upstream/src/terminal/c/types-schema-verify.py` | 3458 | 114 | 0 | 0 |
| `upstream/src/terminal/c/types.zig` | 95726 | 2035 | 11 | 11 |
| `upstream/src/terminal/c/unicode.zig` | 2520 | 85 | 8 | 8 |
| `upstream/src/terminal/c/version_test.zig` | 4457 | 108 | 3 | 3 |

#### terminal/compress

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/terminal/compress/AGENTS.md` | 4451 | 90 | 0 | 0 |
| `upstream/src/terminal/compress/lz4_differential.zig` | 17944 | 493 | 2 | 2 |
| `upstream/src/terminal/compress/lz4.zig` | 34514 | 891 | 12 | 13 |
| `upstream/src/terminal/compress/Page.zig` | 16275 | 413 | 4 | 4 |

#### terminal/kitty

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/terminal/kitty/clipboard_command.zig` | 18715 | 503 | 19 | 19 |
| `upstream/src/terminal/kitty/clipboard_grants.zig` | 7887 | 238 | 8 | 8 |
| `upstream/src/terminal/kitty/clipboard_response.zig` | 16071 | 469 | 15 | 15 |
| `upstream/src/terminal/kitty/clipboard_write.zig` | 26731 | 720 | 21 | 21 |
| `upstream/src/terminal/kitty/clipboard.zig` | 3860 | 82 | 0 | 1 |
| `upstream/src/terminal/kitty/color.zig` | 3190 | 108 | 2 | 2 |
| `upstream/src/terminal/kitty/dnd_command.zig` | 15361 | 436 | 11 | 11 |
| `upstream/src/terminal/kitty/dnd_drop.zig` | 24675 | 702 | 0 | 0 |
| `upstream/src/terminal/kitty/dnd_embed.zig` | 4880 | 132 | 0 | 0 |
| `upstream/src/terminal/kitty/dnd_response.zig` | 8233 | 248 | 6 | 6 |
| `upstream/src/terminal/kitty/dnd_state.zig` | 8360 | 263 | 0 | 0 |
| `upstream/src/terminal/kitty/dnd_test.zig` | 28006 | 791 | 33 | 33 |
| `upstream/src/terminal/kitty/dnd.zig` | 3168 | 80 | 0 | 1 |
| `upstream/src/terminal/kitty/graphics_animation.zig` | 7842 | 195 | 1 | 1 |
| `upstream/src/terminal/kitty/graphics_command.zig` | 59820 | 1872 | 38 | 38 |
| `upstream/src/terminal/kitty/graphics_exec.zig` | 132491 | 3876 | 68 | 68 |
| `upstream/src/terminal/kitty/graphics_image.zig` | 85445 | 2401 | 39 | 40 |
| `upstream/src/terminal/kitty/graphics_pixel.zig` | 7891 | 235 | 6 | 6 |
| `upstream/src/terminal/kitty/graphics_render.zig` | 940 | 27 | 0 | 0 |
| `upstream/src/terminal/kitty/graphics_storage.zig` | 201899 | 5117 | 76 | 76 |
| `upstream/src/terminal/kitty/graphics_unicode.zig` | 32895 | 1020 | 6 | 6 |
| `upstream/src/terminal/kitty/graphics.zig` | 1446 | 36 | 0 | 1 |
| `upstream/src/terminal/kitty/key.zig` | 4718 | 169 | 3 | 5 |
| `upstream/src/terminal/kitty/testdata/dog.png` | 237387 | 927 | 0 | 0 |
| `upstream/src/terminal/kitty/testdata/image-png-none-50x76-2147483647-raw.data` | 86 | 2 | 0 | 0 |
| `upstream/src/terminal/kitty/testdata/image-png-zlib_deflate-50x76-2147483647-raw.data` | 95 | 0 | 0 | 0 |
| `upstream/src/terminal/kitty/testdata/image-rgb-none-20x15-2147483647-raw.data` | 900 | 4 | 0 | 0 |
| `upstream/src/terminal/kitty/testdata/image-rgb-zlib_deflate-128x96-2147483647-raw.data` | 30455 | 103 | 0 | 0 |
| `upstream/src/terminal/kitty/windows.zig` | 9211 | 277 | 5 | 6 |

#### terminal/osc

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/terminal/osc/encoding.zig` | 1254 | 38 | 0 | 1 |
| `upstream/src/terminal/osc/kitty_metadata.zig` | 3408 | 94 | 2 | 2 |
| `upstream/src/terminal/osc/parsers/change_window_icon.zig` | 877 | 33 | 1 | 1 |
| `upstream/src/terminal/osc/parsers/change_window_title.zig` | 3045 | 116 | 7 | 7 |
| `upstream/src/terminal/osc/parsers/clipboard_operation.zig` | 3379 | 122 | 5 | 5 |
| `upstream/src/terminal/osc/parsers/color.zig` | 25022 | 790 | 13 | 13 |
| `upstream/src/terminal/osc/parsers/hierarchical_context.zig` | 21141 | 623 | 20 | 20 |
| `upstream/src/terminal/osc/parsers/hyperlink.zig` | 4647 | 164 | 8 | 8 |
| `upstream/src/terminal/osc/parsers/iterm2.zig` | 11178 | 436 | 19 | 19 |
| `upstream/src/terminal/osc/parsers/kitty_clipboard_protocol.zig` | 27111 | 681 | 27 | 27 |
| `upstream/src/terminal/osc/parsers/kitty_color.zig` | 7753 | 212 | 5 | 5 |
| `upstream/src/terminal/osc/parsers/kitty_desktop_notification.zig` | 39093 | 1214 | 58 | 58 |
| `upstream/src/terminal/osc/parsers/kitty_dnd_protocol.zig` | 4219 | 138 | 5 | 5 |
| `upstream/src/terminal/osc/parsers/kitty_text_sizing.zig` | 7551 | 265 | 9 | 9 |
| `upstream/src/terminal/osc/parsers/mouse_shape.zig` | 996 | 39 | 1 | 1 |
| `upstream/src/terminal/osc/parsers/osc9.zig` | 35516 | 1156 | 62 | 62 |
| `upstream/src/terminal/osc/parsers/program_status.zig` | 29048 | 819 | 17 | 17 |
| `upstream/src/terminal/osc/parsers/report_pwd.zig` | 1214 | 48 | 2 | 2 |
| `upstream/src/terminal/osc/parsers/rxvt_extension.zig` | 1776 | 59 | 1 | 1 |
| `upstream/src/terminal/osc/parsers/semantic_prompt.zig` | 43211 | 1299 | 65 | 65 |
| `upstream/src/terminal/osc/parsers/unknown.zig` | 12053 | 352 | 13 | 13 |
| `upstream/src/terminal/osc/parsers.zig` | 1333 | 25 | 0 | 1 |

#### terminal/res

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/terminal/res/glitch.txt` | 760 | 1 | 0 | 0 |
| `upstream/src/terminal/res/rgb.txt` | 17780 | 782 | 0 | 0 |

#### terminal/search

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/terminal/search/active.zig` | 6493 | 177 | 2 | 2 |
| `upstream/src/terminal/search/pagelist.zig` | 21443 | 621 | 10 | 10 |
| `upstream/src/terminal/search/screen.zig` | 79151 | 2126 | 24 | 24 |
| `upstream/src/terminal/search/sliding_window.zig` | 66745 | 1798 | 26 | 26 |
| `upstream/src/terminal/search/terminal.zig` | 28893 | 767 | 7 | 7 |
| `upstream/src/terminal/search/Thread.zig` | 22085 | 684 | 0 | 1 |
| `upstream/src/terminal/search/viewport.zig` | 16842 | 449 | 6 | 6 |

#### terminal/snapshot

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/terminal/snapshot/AGENTS.md` | 260 | 7 | 0 | 0 |
| `upstream/src/terminal/snapshot/checkpoint.zig` | 5846 | 186 | 4 | 4 |
| `upstream/src/terminal/snapshot/continuation.zig` | 12196 | 365 | 6 | 6 |
| `upstream/src/terminal/snapshot/envelope.zig` | 3347 | 104 | 3 | 3 |
| `upstream/src/terminal/snapshot/fixture.zig` | 16463 | 482 | 1 | 0 |
| `upstream/src/terminal/snapshot/grid.zig` | 90455 | 2405 | 13 | 13 |
| `upstream/src/terminal/snapshot/history.zig` | 31433 | 892 | 5 | 5 |
| `upstream/src/terminal/snapshot/hyperlink.zig` | 16161 | 493 | 8 | 8 |
| `upstream/src/terminal/snapshot/io.zig` | 1723 | 55 | 1 | 1 |
| `upstream/src/terminal/snapshot/kitty.zig` | 124054 | 3137 | 23 | 23 |
| `upstream/src/terminal/snapshot/main.zig` | 9311 | 226 | 0 | 1 |
| `upstream/src/terminal/snapshot/page.zig` | 76274 | 2096 | 22 | 22 |
| `upstream/src/terminal/snapshot/record.zig` | 29441 | 829 | 11 | 11 |
| `upstream/src/terminal/snapshot/screen.zig` | 88388 | 2584 | 23 | 23 |
| `upstream/src/terminal/snapshot/snapshot.ksy` | 34483 | 1475 | 0 | 0 |
| `upstream/src/terminal/snapshot/snapshot.zig` | 104430 | 2702 | 22 | 22 |
| `upstream/src/terminal/snapshot/style.zig` | 14218 | 423 | 7 | 7 |
| `upstream/src/terminal/snapshot/terminal.zig` | 66103 | 1872 | 12 | 12 |
| `upstream/src/terminal/snapshot/testdata/checkpoint-ready-v1.hex` | 326 | 10 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/complete-v1.hex` | 6065 | 120 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/continuation-apc-v1.hex` | 200 | 8 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/continuation-csi-v1.hex` | 181 | 8 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/continuation-dcs-v1.hex` | 204 | 8 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/continuation-esc-v1.hex` | 194 | 8 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/continuation-ground-v1.hex` | 203 | 8 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/continuation-osc-v1.hex` | 198 | 8 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/continuation-utf8-v1.hex` | 193 | 8 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/envelope-v1.hex` | 306 | 10 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/grid-v1.hex` | 596 | 15 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/history-header-v1.hex` | 301 | 10 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/hyperlink-explicit-v1.hex` | 331 | 10 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/hyperlink-implicit-v1.hex` | 325 | 10 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/kitty-alternate-v1.hex` | 6775 | 133 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/kitty-animation-v1.hex` | 6111 | 120 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/kitty-history-v1.hex` | 6832 | 134 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/kitty-loading-v1.hex` | 5426 | 104 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/kitty-payload-in-history-v1.hex` | 6832 | 134 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/kitty-placed-v1.hex` | 6448 | 122 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/kitty-relative-v1.hex` | 6271 | 120 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/kitty-source-rect-v1.hex` | 5715 | 110 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/kitty-virtual-v1.hex` | 5715 | 110 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/page-empty-record-v1.hex` | 416 | 12 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/page-header-v1.hex` | 352 | 11 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/page-v1.hex` | 954 | 22 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/record-page-header-v1.hex` | 313 | 10 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/screen-header-v1.hex` | 479 | 13 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/screen-saved-cursor-v1.hex` | 362 | 11 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/style-v1.hex` | 321 | 10 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/terminal-header-v1.hex` | 670 | 16 | 0 | 0 |
| `upstream/src/terminal/snapshot/testdata/unknown-records-v1.hex` | 8298 | 174 | 0 | 0 |
| `upstream/src/terminal/snapshot/verify-kaitai.py` | 22408 | 649 | 0 | 0 |

#### terminal/tmux

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/terminal/tmux/control.zig` | 43177 | 1114 | 33 | 33 |
| `upstream/src/terminal/tmux/layout.zig` | 26133 | 716 | 44 | 44 |
| `upstream/src/terminal/tmux/output.zig` | 23320 | 573 | 46 | 46 |
| `upstream/src/terminal/tmux/viewer.zig` | 117026 | 2925 | 19 | 19 |

### Area A2

#### simd

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/simd/base64.cpp` | 480 | 20 | 0 | 0 |
| `upstream/src/simd/base64_scalar.zig` | 6442 | 153 | 0 | 0 |
| `upstream/src/simd/base64.zig` | 16211 | 442 | 7 | 7 |
| `upstream/src/simd/codepoint_width.cpp` | 23037 | 519 | 0 | 0 |
| `upstream/src/simd/codepoint_width.zig` | 2114 | 52 | 2 | 1 |
| `upstream/src/simd/index_of.cpp` | 1307 | 51 | 0 | 0 |
| `upstream/src/simd/index_of.h` | 3387 | 102 | 0 | 0 |
| `upstream/src/simd/index_of.zig` | 1077 | 35 | 1 | 1 |
| `upstream/src/simd/main.zig` | 1005 | 26 | 0 | 1 |
| `upstream/src/simd/vt.cpp` | 16305 | 446 | 0 | 0 |
| `upstream/src/simd/vt.h` | 542 | 30 | 0 | 0 |
| `upstream/src/simd/vt.zig` | 24054 | 642 | 21 | 21 |

### Area A3

#### unicode

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/unicode/grapheme.zig` | 17607 | 449 | 8 | 8 |
| `upstream/src/unicode/lut.zig` | 7277 | 188 | 0 | 0 |
| `upstream/src/unicode/main.zig` | 2741 | 63 | 1 | 2 |
| `upstream/src/unicode/props_table.zig` | 648 | 18 | 0 | 0 |
| `upstream/src/unicode/props_uucode.zig` | 3413 | 97 | 1 | 1 |
| `upstream/src/unicode/props.zig` | 2350 | 63 | 0 | 0 |
| `upstream/src/unicode/symbols_table.zig` | 586 | 17 | 0 | 0 |
| `upstream/src/unicode/symbols_uucode.zig` | 2029 | 66 | 1 | 1 |

### Area A4

#### terminfo

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/terminfo/ghostty.zig` | 22746 | 410 | 1 | 1 |
| `upstream/src/terminfo/main.zig` | 584 | 14 | 0 | 1 |
| `upstream/src/terminfo/Source.zig` | 9348 | 249 | 2 | 2 |

### Area A5

#### (src root)

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/pty.c` | 861 | 40 | 0 | 0 |
| `upstream/src/pty.zig` | 18376 | 520 | 0 | 1 |
| `upstream/src/termio.zig` | 1825 | 39 | 0 | 1 |

#### termio

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/termio/backend.zig` | 3612 | 129 | 0 | 0 |
| `upstream/src/termio/Exec.zig` | 91499 | 2359 | 11 | 11 |
| `upstream/src/termio/mailbox.zig` | 4566 | 109 | 0 | 0 |
| `upstream/src/termio/message.zig` | 5232 | 146 | 0 | 2 |
| `upstream/src/termio/Options.zig` | 1509 | 41 | 0 | 0 |
| `upstream/src/termio/shell_integration.zig` | 35643 | 1059 | 20 | 21 |
| `upstream/src/termio/stream_handler.zig` | 86487 | 2155 | 5 | 5 |
| `upstream/src/termio/Termio.zig` | 31690 | 859 | 0 | 0 |
| `upstream/src/termio/Thread.zig` | 18155 | 544 | 0 | 0 |

### Area A6

#### config

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/config/CApi.zig` | 8798 | 280 | 8 | 8 |
| `upstream/src/config/c_get.zig` | 7467 | 240 | 6 | 6 |
| `upstream/src/config/ClipboardCodepointMap.zig` | 1725 | 44 | 0 | 0 |
| `upstream/src/config/command.zig` | 12464 | 341 | 9 | 10 |
| `upstream/src/config/conditional.zig` | 2826 | 92 | 1 | 1 |
| `upstream/src/config/config-template` | 1984 | 52 | 0 | 0 |
| `upstream/src/config/Config.zig` | 434250 | 11451 | 120 | 120 |
| `upstream/src/config/edit.zig` | 5065 | 136 | 0 | 0 |
| `upstream/src/config/ErrorList.zig` | 598 | 23 | 0 | 0 |
| `upstream/src/config/file_load.zig` | 5902 | 176 | 0 | 0 |
| `upstream/src/config/formatter_file.zig` | 3564 | 110 | 2 | 2 |
| `upstream/src/config/formatter.zig` | 6304 | 232 | 8 | 8 |
| `upstream/src/config/io.zig` | 8104 | 254 | 3 | 4 |
| `upstream/src/config/key.zig` | 1650 | 54 | 1 | 1 |
| `upstream/src/config/limit.zig` | 3599 | 115 | 3 | 3 |
| `upstream/src/config/path.zig` | 18186 | 518 | 8 | 8 |
| `upstream/src/config/RepeatableStringMap.zig` | 6879 | 217 | 5 | 5 |
| `upstream/src/config/string.zig` | 6273 | 190 | 13 | 13 |
| `upstream/src/config/theme.zig` | 9945 | 272 | 0 | 0 |
| `upstream/src/config/url.zig` | 19137 | 585 | 1 | 1 |
| `upstream/src/config/Wasm.zig` | 1445 | 54 | 0 | 0 |

#### config/testdata

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/config/testdata/theme_dark` | 21 | 1 | 0 | 0 |
| `upstream/src/config/testdata/theme_light` | 21 | 1 | 0 | 0 |
| `upstream/src/config/testdata/theme_simple` | 38 | 2 | 0 | 0 |

#### (src root)

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/config.zig` | 2629 | 57 | 0 | 1 |

### Area A7

#### input

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/input/Binding.zig` | 168670 | 4949 | 85 | 85 |
| `upstream/src/input/command.zig` | 31435 | 791 | 1 | 1 |
| `upstream/src/input/config.zig` | 194 | 8 | 0 | 0 |
| `upstream/src/input/function_keys.zig` | 18456 | 334 | 1 | 1 |
| `upstream/src/input/helpgen_actions.zig` | 3585 | 112 | 0 | 0 |
| `upstream/src/input/keyboard.zig` | 2268 | 58 | 0 | 0 |
| `upstream/src/input/keycodes.zig` | 31351 | 673 | 0 | 1 |
| `upstream/src/input/key_encode.zig` | 92934 | 2860 | 105 | 105 |
| `upstream/src/input/KeymapDarwin.zig` | 10856 | 289 | 1 | 2 |
| `upstream/src/input/KeymapNoop.zig` | 748 | 39 | 0 | 0 |
| `upstream/src/input/key_mods.zig` | 29899 | 913 | 23 | 24 |
| `upstream/src/input/key.zig` | 26935 | 876 | 4 | 4 |
| `upstream/src/input/kitty.zig` | 4610 | 134 | 0 | 1 |
| `upstream/src/input/Link.zig` | 2670 | 79 | 0 | 0 |
| `upstream/src/input/mouse_encode.zig` | 23920 | 795 | 24 | 24 |
| `upstream/src/input/mouse.zig` | 3342 | 110 | 0 | 1 |
| `upstream/src/input/paste.zig` | 15743 | 409 | 14 | 17 |

#### (src root)

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/input.zig` | 1867 | 48 | 0 | 1 |

### Area A8

#### lib

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/lib/allocator.zig` | 12345 | 371 | 4 | 4 |
| `upstream/src/lib/c_abi.zig` | 1309 | 28 | 0 | 0 |
| `upstream/src/lib/enum.zig` | 7252 | 201 | 5 | 5 |
| `upstream/src/lib/main.zig` | 1130 | 30 | 0 | 1 |
| `upstream/src/lib/packed.zig` | 11158 | 290 | 1 | 1 |
| `upstream/src/lib/parse_int.zig` | 3465 | 81 | 1 | 1 |
| `upstream/src/lib/std_enums.zig` | 11058 | 304 | 0 | 0 |
| `upstream/src/lib/struct.zig` | 14068 | 372 | 6 | 6 |
| `upstream/src/lib/target.zig` | 177 | 6 | 0 | 0 |
| `upstream/src/lib/TinyIo.zig` | 10323 | 266 | 0 | 1 |
| `upstream/src/lib/types.zig` | 1203 | 34 | 1 | 1 |
| `upstream/src/lib/union.zig` | 7866 | 231 | 4 | 4 |
| `upstream/src/lib/windows_dll.zig` | 4617 | 100 | 0 | 0 |

#### lib/allocator

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/lib/allocator/wasm.zig` | 3644 | 98 | 2 | 2 |

#### lib/compat

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/lib/compat/fd.zig` | 2897 | 83 | 0 | 0 |
| `upstream/src/lib/compat/file.zig` | 1963 | 56 | 1 | 1 |
| `upstream/src/lib/compat/reader.zig` | 2239 | 64 | 0 | 0 |
| `upstream/src/lib/compat/README.md` | 1572 | 37 | 0 | 0 |
| `upstream/src/lib/compat/testing.zig` | 753 | 19 | 0 | 0 |
| `upstream/src/lib/compat/thread.zig` | 2957 | 75 | 0 | 0 |

#### lib/tinyio

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/lib/tinyio/posix.zig` | 23556 | 610 | 0 | 0 |
| `upstream/src/lib/tinyio/test.zig` | 29518 | 839 | 21 | 21 |
| `upstream/src/lib/tinyio/windows.zig` | 28887 | 746 | 2 | 2 |

#### (src root)

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/App.zig` | 21838 | 641 | 0 | 0 |
| `upstream/src/Command.zig` | 38081 | 1034 | 10 | 10 |
| `upstream/src/main_c.zig` | 9725 | 265 | 3 | 3 |
| `upstream/src/main_ghostty.zig` | 9637 | 266 | 0 | 1 |
| `upstream/src/main_wasm.zig` | 787 | 26 | 0 | 0 |
| `upstream/src/main.zig` | 1463 | 38 | 0 | 1 |
| `upstream/src/surface_mouse.zig` | 9075 | 297 | 1 | 1 |
| `upstream/src/Surface.zig` | 248395 | 6749 | 3 | 3 |

### Area A9

#### font

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/font/Atlas.zig` | 31411 | 889 | 13 | 13 |
| `upstream/src/font/backend.zig` | 3867 | 128 | 0 | 0 |
| `upstream/src/font/CodepointMap.zig` | 4097 | 125 | 1 | 1 |
| `upstream/src/font/CodepointResolver.zig` | 20757 | 562 | 2 | 3 |
| `upstream/src/font/Collection.zig` | 50815 | 1524 | 6 | 13 |
| `upstream/src/font/DeferredFace.zig` | 18380 | 540 | 2 | 2 |
| `upstream/src/font/discovery.zig` | 53454 | 1442 | 8 | 8 |
| `upstream/src/font/embedded.zig` | 2496 | 55 | 0 | 0 |
| `upstream/src/font/face.zig` | 3529 | 112 | 2 | 3 |
| `upstream/src/font/glyf_rasterize_png_test.zig` | 14057 | 303 | 1 | 1 |
| `upstream/src/font/glyf_rasterize.zig` | 29852 | 827 | 13 | 14 |
| `upstream/src/font/Glyph.zig` | 25076 | 630 | 1 | 1 |
| `upstream/src/font/library.zig` | 1650 | 64 | 0 | 0 |
| `upstream/src/font/main.zig` | 2721 | 83 | 0 | 1 |
| `upstream/src/font/Metrics.zig` | 31731 | 819 | 11 | 11 |
| `upstream/src/font/nerd_font_attributes.zig` | 2509 | 67 | 1 | 1 |
| `upstream/src/font/nerd_font_codegen.py` | 24118 | 585 | 0 | 0 |
| `upstream/src/font/nerd_font_codepoint_tables.py` | 264417 | 10449 | 0 | 0 |
| `upstream/src/font/nerd_font_tables.zig` | 131935 | 2365 | 0 | 0 |
| `upstream/src/font/opentype.zig` | 524 | 19 | 0 | 1 |
| `upstream/src/font/shape.zig` | 3437 | 103 | 0 | 1 |
| `upstream/src/font/SharedGridSet.zig` | 31618 | 853 | 3 | 4 |
| `upstream/src/font/SharedGrid.zig` | 25542 | 780 | 3 | 4 |
| `upstream/src/font/sprite.zig` | 1219 | 45 | 0 | 2 |

#### font/face

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/font/face/coretext.zig` | 43951 | 1163 | 7 | 8 |
| `upstream/src/font/face/freetype.zig` | 53141 | 1440 | 8 | 9 |
| `upstream/src/font/face/web_canvas.zig` | 20871 | 560 | 0 | 0 |

#### font/opentype

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/font/opentype/glyf.zig` | 45182 | 1041 | 14 | 14 |
| `upstream/src/font/opentype/head.zig` | 6718 | 179 | 1 | 1 |
| `upstream/src/font/opentype/hhea.zig` | 3410 | 115 | 1 | 1 |
| `upstream/src/font/opentype/os2.zig` | 27043 | 580 | 1 | 1 |
| `upstream/src/font/opentype/post.zig` | 2714 | 82 | 1 | 1 |
| `upstream/src/font/opentype/sfnt.zig` | 10256 | 317 | 2 | 3 |
| `upstream/src/font/opentype/svg.zig` | 3945 | 121 | 2 | 2 |

#### font/res

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/font/res/BSD-2-Clause.txt` | 1313 | 24 | 0 | 0 |
| `upstream/src/font/res/CodeNewRoman-Regular.otf` | 345680 | 2168 | 0 | 0 |
| `upstream/src/font/res/CozetteVector.ttf` | 307048 | 736 | 0 | 0 |
| `upstream/src/font/res/GeistMono-Regular.ttf` | 112160 | 683 | 0 | 0 |
| `upstream/src/font/res/Inconsolata-Regular.ttf` | 343368 | 4312 | 0 | 0 |
| `upstream/src/font/res/JetBrainsMonoNerdFont-BoldItalic.ttf` | 2290832 | 19130 | 0 | 0 |
| `upstream/src/font/res/JetBrainsMonoNerdFont-Bold.ttf` | 2289604 | 18905 | 0 | 0 |
| `upstream/src/font/res/JetBrainsMonoNerdFont-Italic.ttf` | 2287924 | 19301 | 0 | 0 |
| `upstream/src/font/res/JetBrainsMonoNerdFont-Regular.ttf` | 2285836 | 18798 | 0 | 0 |
| `upstream/src/font/res/JetBrainsMonoNoNF-Regular.ttf` | 273900 | 1479 | 0 | 0 |
| `upstream/src/font/res/JuliaMono-Regular.ttf` | 3109732 | 25151 | 0 | 0 |
| `upstream/src/font/res/KawkabMono-Regular.ttf` | 265316 | 1059 | 0 | 0 |
| `upstream/src/font/res/Lilex-VF.ttf` | 196468 | 1565 | 0 | 0 |
| `upstream/src/font/res/MIT.txt` | 1036 | 19 | 0 | 0 |
| `upstream/src/font/res/MonaspaceNeon-Regular.otf` | 73232 | 1271 | 0 | 0 |
| `upstream/src/font/res/NotoColorEmoji.ttf` | 10673480 | 44296 | 0 | 0 |
| `upstream/src/font/res/NotoEmoji-Regular.ttf` | 880860 | 7864 | 0 | 0 |
| `upstream/src/font/res/OFL.txt` | 4302 | 91 | 0 | 0 |
| `upstream/src/font/res/README.md` | 2707 | 39 | 0 | 0 |
| `upstream/src/font/res/spleen-8x16.bdf` | 149424 | 22328 | 0 | 0 |
| `upstream/src/font/res/spleen-8x16.otb` | 25912 | 3 | 0 | 0 |
| `upstream/src/font/res/spleen-8x16.pcf` | 206164 | 52 | 0 | 0 |
| `upstream/src/font/res/TerminusTTF-Regular.ttf` | 500668 | 245 | 0 | 0 |

#### font/shaper

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/font/shaper/Cache.zig` | 2925 | 106 | 0 | 1 |
| `upstream/src/font/shaper/coretext.zig` | 99912 | 2892 | 30 | 30 |
| `upstream/src/font/shaper/feature.zig` | 14272 | 364 | 2 | 2 |
| `upstream/src/font/shaper/harfbuzz.zig` | 78794 | 2336 | 27 | 27 |
| `upstream/src/font/shaper/noop.zig` | 4455 | 140 | 0 | 1 |
| `upstream/src/font/shaper/run.zig` | 19140 | 479 | 2 | 2 |
| `upstream/src/font/shaper/testdata/arabic.txt` | 248 | 3 | 0 | 0 |
| `upstream/src/font/shaper/web_canvas.zig` | 10808 | 302 | 0 | 0 |

#### font/sprite

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/font/sprite/canvas.zig` | 13588 | 445 | 0 | 0 |
| `upstream/src/font/sprite/draw/block.zig` | 6048 | 177 | 0 | 0 |
| `upstream/src/font/sprite/draw/box.zig` | 34582 | 929 | 0 | 0 |
| `upstream/src/font/sprite/draw/braille.zig` | 4511 | 148 | 0 | 0 |
| `upstream/src/font/sprite/draw/branch.zig` | 15373 | 504 | 0 | 0 |
| `upstream/src/font/sprite/draw/common.zig` | 9513 | 374 | 0 | 0 |
| `upstream/src/font/sprite/draw/geometric_shapes.zig` | 5247 | 198 | 0 | 0 |
| `upstream/src/font/sprite/draw/octants.txt` | 4379 | 234 | 0 | 0 |
| `upstream/src/font/sprite/draw/powerline.zig` | 9258 | 400 | 0 | 0 |
| `upstream/src/font/sprite/draw/README.md` | 2201 | 55 | 0 | 0 |
| `upstream/src/font/sprite/draw/special.zig` | 10691 | 372 | 0 | 0 |
| `upstream/src/font/sprite/draw/symbols_for_legacy_computing_supplement.zig` | 23682 | 633 | 0 | 0 |
| `upstream/src/font/sprite/draw/symbols_for_legacy_computing.zig` | 39265 | 1413 | 0 | 0 |
| `upstream/src/font/sprite/Face.zig` | 22781 | 662 | 3 | 3 |
| `upstream/src/font/sprite/testdata/U+1CC00...U+1CCFF-11x21+2.png` | 941 | 5 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+1CC00...U+1CCFF-12x24+3.png` | 1151 | 6 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+1CC00...U+1CCFF-18x36+4.png` | 1994 | 7 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+1CC00...U+1CCFF-9x17+1.png` | 717 | 3 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+1CD00...U+1CDFF-11x21+2.png` | 2146 | 9 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+1CD00...U+1CDFF-12x24+3.png` | 2529 | 2 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+1CD00...U+1CDFF-18x36+4.png` | 4398 | 10 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+1CD00...U+1CDFF-9x17+1.png` | 1625 | 6 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+1CE00...U+1CEFF-11x21+2.png` | 881 | 2 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+1CE00...U+1CEFF-12x24+3.png` | 1082 | 12 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+1CE00...U+1CEFF-18x36+4.png` | 2371 | 7 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+1CE00...U+1CEFF-9x17+1.png` | 693 | 3 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+1FB00...U+1FBFF-11x21+2.png` | 5871 | 41 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+1FB00...U+1FBFF-12x24+3.png` | 6354 | 40 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+1FB00...U+1FBFF-18x36+4.png` | 11167 | 46 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+1FB00...U+1FBFF-9x17+1.png` | 4598 | 22 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+2500...U+25FF-11x21+2.png` | 2412 | 5 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+2500...U+25FF-12x24+3.png` | 2839 | 20 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+2500...U+25FF-18x36+4.png` | 5323 | 12 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+2500...U+25FF-9x17+1.png` | 1792 | 4 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+2800...U+28FF-11x21+2.png` | 1010 | 4 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+2800...U+28FF-12x24+3.png` | 1276 | 2 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+2800...U+28FF-18x36+4.png` | 1993 | 16 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+2800...U+28FF-9x17+1.png` | 953 | 6 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+E000...U+E0FF-11x21+2.png` | 1030 | 2 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+E000...U+E0FF-12x24+3.png` | 1144 | 2 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+E000...U+E0FF-18x36+4.png` | 1978 | 8 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+E000...U+E0FF-9x17+1.png` | 834 | 4 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+F500...U+F5FF-11x21+2.png` | 1044 | 4 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+F500...U+F5FF-12x24+3.png` | 1279 | 11 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+F500...U+F5FF-18x36+4.png` | 2073 | 3 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+F500...U+F5FF-9x17+1.png` | 831 | 4 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+F600...U+F6FF-11x21+2.png` | 359 | 2 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+F600...U+F6FF-12x24+3.png` | 438 | 3 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+F600...U+F6FF-18x36+4.png` | 752 | 4 | 0 | 0 |
| `upstream/src/font/sprite/testdata/U+F600...U+F6FF-9x17+1.png` | 288 | 2 | 0 | 0 |

#### font/testdata

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/font/testdata/glyf_rasterize.png` | 1291 | 4 | 0 | 0 |

### Area A10

#### renderer

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/renderer/backend.zig` | 402 | 17 | 0 | 0 |
| `upstream/src/renderer/cell.zig` | 22521 | 706 | 5 | 6 |
| `upstream/src/renderer/cursor.zig` | 6444 | 158 | 4 | 4 |
| `upstream/src/renderer/DisplayLink.zig` | 10280 | 256 | 0 | 0 |
| `upstream/src/renderer/Dmabuf.zig` | 2378 | 75 | 0 | 0 |
| `upstream/src/renderer/generic.zig` | 159760 | 3693 | 0 | 0 |
| `upstream/src/renderer/image.zig` | 51079 | 1426 | 9 | 9 |
| `upstream/src/renderer/link.zig` | 11583 | 391 | 4 | 4 |
| `upstream/src/renderer/message.zig` | 4102 | 117 | 0 | 0 |
| `upstream/src/renderer/Metal.zig` | 12665 | 387 | 0 | 0 |
| `upstream/src/renderer/OpenGL.zig` | 14219 | 449 | 0 | 0 |
| `upstream/src/renderer/Options.zig` | 845 | 28 | 0 | 0 |
| `upstream/src/renderer/Overlay.zig` | 12660 | 416 | 0 | 0 |
| `upstream/src/renderer/row.zig` | 2523 | 63 | 0 | 0 |
| `upstream/src/renderer/shadertoy.zig` | 16859 | 494 | 5 | 5 |
| `upstream/src/renderer/size.zig` | 17088 | 458 | 6 | 6 |
| `upstream/src/renderer/State.zig` | 9279 | 235 | 2 | 2 |
| `upstream/src/renderer/Thread.zig` | 28766 | 857 | 0 | 0 |

#### renderer/metal

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/renderer/metal/api.zig` | 11609 | 447 | 0 | 0 |
| `upstream/src/renderer/metal/buffer.zig` | 7096 | 185 | 0 | 0 |
| `upstream/src/renderer/metal/Device.zig` | 5297 | 156 | 0 | 0 |
| `upstream/src/renderer/metal/Frame.zig` | 3750 | 131 | 0 | 0 |
| `upstream/src/renderer/metal/IOSurfaceLayer.zig` | 6556 | 187 | 0 | 0 |
| `upstream/src/renderer/metal/Pipeline.zig` | 7321 | 204 | 0 | 0 |
| `upstream/src/renderer/metal/RenderPass.zig` | 7087 | 229 | 0 | 0 |
| `upstream/src/renderer/metal/Sampler.zig` | 1682 | 64 | 0 | 0 |
| `upstream/src/renderer/metal/shaders.zig` | 14070 | 455 | 0 | 1 |
| `upstream/src/renderer/metal/Target.zig` | 3122 | 108 | 0 | 0 |
| `upstream/src/renderer/metal/Texture.zig` | 4901 | 202 | 0 | 0 |

#### renderer/opengl

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/renderer/opengl/buffer.zig` | 4275 | 126 | 0 | 0 |
| `upstream/src/renderer/opengl/Device.zig` | 3720 | 105 | 0 | 0 |
| `upstream/src/renderer/opengl/Frame.zig` | 2861 | 90 | 0 | 0 |
| `upstream/src/renderer/opengl/Pipeline.zig` | 4172 | 164 | 0 | 0 |
| `upstream/src/renderer/opengl/RenderPass.zig` | 4021 | 144 | 0 | 0 |
| `upstream/src/renderer/opengl/Sampler.zig` | 1162 | 45 | 0 | 0 |
| `upstream/src/renderer/opengl/shaders.zig` | 12527 | 376 | 0 | 0 |
| `upstream/src/renderer/opengl/Target.zig` | 7648 | 242 | 0 | 0 |
| `upstream/src/renderer/opengl/Texture.zig` | 2678 | 104 | 0 | 0 |

#### renderer/shaders

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/renderer/shaders/glsl/bg_color.f.glsl` | 330 | 13 | 0 | 0 |
| `upstream/src/renderer/shaders/glsl/bg_image.f.glsl` | 1983 | 63 | 0 | 0 |
| `upstream/src/renderer/shaders/glsl/bg_image.v.glsl` | 4304 | 145 | 0 | 0 |
| `upstream/src/renderer/shaders/glsl/cell_bg.f.glsl` | 1668 | 61 | 0 | 0 |
| `upstream/src/renderer/shaders/glsl/cell_text.f.glsl` | 3808 | 100 | 0 | 0 |
| `upstream/src/renderer/shaders/glsl/cell_text.v.glsl` | 5084 | 146 | 0 | 0 |
| `upstream/src/renderer/shaders/glsl/common.glsl` | 5169 | 156 | 0 | 0 |
| `upstream/src/renderer/shaders/glsl/full_screen.v.glsl` | 461 | 24 | 0 | 0 |
| `upstream/src/renderer/shaders/glsl/image.f.glsl` | 394 | 21 | 0 | 0 |
| `upstream/src/renderer/shaders/glsl/image.v.glsl` | 1334 | 47 | 0 | 0 |
| `upstream/src/renderer/shaders/shaders.metal` | 25257 | 853 | 0 | 0 |
| `upstream/src/renderer/shaders/shadertoy_prefix.glsl` | 1631 | 52 | 0 | 0 |
| `upstream/src/renderer/shaders/test_shadertoy_crt.glsl` | 1974 | 59 | 0 | 0 |
| `upstream/src/renderer/shaders/test_shadertoy_focus.glsl` | 1465 | 41 | 0 | 0 |
| `upstream/src/renderer/shaders/test_shadertoy_invalid.glsl` | 232 | 12 | 0 | 0 |

#### (src root)

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/renderer.zig` | 2442 | 69 | 1 | 2 |

### Area A11

#### os

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/os/cf_release_thread.zig` | 6307 | 192 | 0 | 0 |
| `upstream/src/os/cgroup.zig` | 1134 | 27 | 0 | 0 |
| `upstream/src/os/dbus.zig` | 891 | 21 | 0 | 0 |
| `upstream/src/os/desktop.zig` | 7061 | 167 | 1 | 1 |
| `upstream/src/os/edit.zig` | 2332 | 69 | 0 | 0 |
| `upstream/src/os/file.zig` | 5609 | 146 | 0 | 1 |
| `upstream/src/os/flatpak.zig` | 19227 | 521 | 0 | 0 |
| `upstream/src/os/homedir.zig` | 6856 | 185 | 1 | 2 |
| `upstream/src/os/hostname.zig` | 2269 | 63 | 3 | 3 |
| `upstream/src/os/i18n_locales.zig` | 1785 | 65 | 0 | 0 |
| `upstream/src/os/i18n.zig` | 7529 | 188 | 2 | 2 |
| `upstream/src/os/kernel_info.zig` | 1225 | 32 | 1 | 1 |
| `upstream/src/os/locale.c` | 20 | 1 | 0 | 0 |
| `upstream/src/os/locale.zig` | 9047 | 232 | 0 | 0 |
| `upstream/src/os/mach.zig` | 6240 | 153 | 1 | 1 |
| `upstream/src/os/macos.zig` | 5456 | 174 | 1 | 1 |
| `upstream/src/os/main.zig` | 2729 | 76 | 0 | 1 |
| `upstream/src/os/mouse.zig` | 814 | 25 | 0 | 0 |
| `upstream/src/os/open.zig` | 4574 | 113 | 1 | 1 |
| `upstream/src/os/passwd.zig` | 5445 | 153 | 0 | 1 |
| `upstream/src/os/path.zig` | 4122 | 117 | 4 | 4 |
| `upstream/src/os/pipe.zig` | 779 | 22 | 0 | 0 |
| `upstream/src/os/resourcesdir.zig` | 5599 | 148 | 0 | 0 |
| `upstream/src/os/shell.zig` | 6312 | 196 | 7 | 8 |
| `upstream/src/os/stderr.zig` | 2005 | 60 | 0 | 1 |
| `upstream/src/os/string_encoding.zig` | 9486 | 307 | 18 | 18 |
| `upstream/src/os/systemd.zig` | 8451 | 200 | 0 | 0 |
| `upstream/src/os/TempDir.zig` | 4107 | 129 | 1 | 2 |
| `upstream/src/os/uri.zig` | 8966 | 204 | 2 | 3 |
| `upstream/src/os/wasm.zig` | 933 | 25 | 0 | 0 |
| `upstream/src/os/windows.zig` | 15061 | 378 | 0 | 0 |
| `upstream/src/os/xdg.zig` | 9139 | 269 | 3 | 5 |

#### os/wasm

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/os/wasm/log.zig` | 2166 | 61 | 0 | 0 |
| `upstream/src/os/wasm/target.zig` | 918 | 20 | 0 | 0 |

### Area A12

#### cli

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/cli/action.zig` | 7802 | 277 | 7 | 7 |
| `upstream/src/cli/args.zig` | 54432 | 1656 | 37 | 37 |
| `upstream/src/cli/boo.zig` | 8024 | 240 | 0 | 0 |
| `upstream/src/cli/CommaSplitter.zig` | 17349 | 517 | 32 | 32 |
| `upstream/src/cli/crash_report.zig` | 3181 | 98 | 0 | 0 |
| `upstream/src/cli/diagnostics.zig` | 6412 | 197 | 0 | 0 |
| `upstream/src/cli/edit_config.zig` | 5784 | 162 | 0 | 0 |
| `upstream/src/cli/explain_config.zig` | 5329 | 152 | 1 | 1 |
| `upstream/src/cli/ghostty.zig` | 11558 | 330 | 4 | 4 |
| `upstream/src/cli/help.zig` | 2941 | 79 | 0 | 0 |
| `upstream/src/cli/list_actions.zig` | 1469 | 53 | 0 | 0 |
| `upstream/src/cli/list_colors.zig` | 6591 | 213 | 0 | 0 |
| `upstream/src/cli/list_fonts.zig` | 6167 | 170 | 0 | 0 |
| `upstream/src/cli/list_keybinds.zig` | 16512 | 439 | 0 | 0 |
| `upstream/src/cli/list_themes.zig` | 70633 | 1821 | 0 | 0 |
| `upstream/src/cli/lorem_ipsum.txt` | 3035 | 45 | 0 | 0 |
| `upstream/src/cli/new_tab.zig` | 11652 | 276 | 0 | 0 |
| `upstream/src/cli/new_window.zig` | 10735 | 262 | 0 | 0 |
| `upstream/src/cli/Pager.zig` | 3017 | 94 | 2 | 2 |
| `upstream/src/cli/README.md` | 563 | 13 | 0 | 0 |
| `upstream/src/cli/show_config.zig` | 3131 | 93 | 0 | 0 |
| `upstream/src/cli/show_face.zig` | 8235 | 240 | 0 | 0 |
| `upstream/src/cli/ssh_cache.zig` | 22464 | 594 | 2 | 6 |
| `upstream/src/cli/ssh.zig` | 28842 | 781 | 13 | 14 |
| `upstream/src/cli/toggle_quick_terminal.zig` | 1907 | 63 | 0 | 0 |
| `upstream/src/cli/tui.zig` | 156 | 6 | 0 | 0 |
| `upstream/src/cli/validate_config.zig` | 2341 | 83 | 0 | 0 |
| `upstream/src/cli/version.zig` | 3616 | 80 | 0 | 0 |

#### cli/ssh-cache

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/cli/ssh-cache/DiskCache.zig` | 31455 | 895 | 9 | 14 |
| `upstream/src/cli/ssh-cache/Entry.zig` | 3251 | 101 | 3 | 3 |

#### (src root)

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/cli.zig` | 489 | 14 | 0 | 1 |
| `upstream/src/helpgen.zig` | 6160 | 200 | 0 | 0 |

### Area A13

#### datastruct

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/datastruct/blocking_queue.zig` | 9559 | 261 | 2 | 2 |
| `upstream/src/datastruct/cache_table.zig` | 6558 | 181 | 0 | 1 |
| `upstream/src/datastruct/circ_buf.zig` | 31619 | 1016 | 28 | 29 |
| `upstream/src/datastruct/comparison.zig` | 15493 | 432 | 24 | 24 |
| `upstream/src/datastruct/comptime_int_set.zig` | 6406 | 172 | 5 | 5 |
| `upstream/src/datastruct/intrusive_linked_list.zig` | 5677 | 181 | 1 | 1 |
| `upstream/src/datastruct/limited_allocator.zig` | 3733 | 124 | 3 | 3 |
| `upstream/src/datastruct/main.zig` | 1082 | 25 | 0 | 1 |
| `upstream/src/datastruct/message_data.zig` | 4142 | 126 | 3 | 3 |
| `upstream/src/datastruct/segmented_list.zig` | 20491 | 533 | 2 | 2 |
| `upstream/src/datastruct/split_tree.zig` | 84803 | 2534 | 18 | 18 |
| `upstream/src/datastruct/untouched_pool.zig` | 11469 | 306 | 5 | 5 |
| `upstream/src/datastruct/wasm_page_pool.zig` | 6992 | 170 | 0 | 1 |

#### extra

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/extra/bash.zig` | 12691 | 339 | 0 | 0 |
| `upstream/src/extra/fish.zig` | 7411 | 202 | 1 | 1 |
| `upstream/src/extra/pkg-config.zig` | 5180 | 133 | 0 | 0 |
| `upstream/src/extra/sublime.zig` | 1308 | 50 | 0 | 0 |
| `upstream/src/extra/vim.zig` | 3327 | 121 | 0 | 1 |
| `upstream/src/extra/zsh.zig` | 8375 | 231 | 0 | 0 |

#### (src root)

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/crc32c.zig` | 14269 | 433 | 5 | 5 |
| `upstream/src/fastmem.zig` | 2738 | 78 | 0 | 0 |
| `upstream/src/fastprint.zig` | 2304 | 68 | 0 | 1 |
| `upstream/src/file_type.zig` | 2633 | 102 | 0 | 0 |
| `upstream/src/global.zig` | 16214 | 446 | 0 | 0 |
| `upstream/src/math.zig` | 419 | 15 | 0 | 0 |
| `upstream/src/quirks_memset.zig` | 24419 | 591 | 2 | 3 |
| `upstream/src/quirks.zig` | 2421 | 57 | 0 | 0 |
| `upstream/src/tripwire.zig` | 10762 | 288 | 4 | 4 |

### Area A14

#### inspector

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/inspector/AGENTS.md` | 589 | 12 | 0 | 0 |
| `upstream/src/inspector/Inspector.zig` | 4033 | 129 | 0 | 0 |
| `upstream/src/inspector/main.zig` | 192 | 8 | 0 | 1 |
| `upstream/src/inspector/units.zig` | 68 | 3 | 0 | 0 |
| `upstream/src/inspector/widgets.zig` | 4720 | 138 | 0 | 0 |

#### inspector/widgets

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/inspector/widgets/key.zig` | 19478 | 531 | 0 | 0 |
| `upstream/src/inspector/widgets/pagelist.zig` | 38398 | 1032 | 0 | 0 |
| `upstream/src/inspector/widgets/page.zig` | 16402 | 438 | 0 | 0 |
| `upstream/src/inspector/widgets/renderer.zig` | 4298 | 123 | 0 | 0 |
| `upstream/src/inspector/widgets/screen.zig` | 13932 | 405 | 0 | 0 |
| `upstream/src/inspector/widgets/style.zig` | 4332 | 125 | 0 | 0 |
| `upstream/src/inspector/widgets/surface.zig` | 15526 | 505 | 0 | 0 |
| `upstream/src/inspector/widgets/terminal.zig` | 23311 | 727 | 0 | 0 |
| `upstream/src/inspector/widgets/termio.zig` | 32002 | 892 | 0 | 0 |

### Area A15

#### shell-integration

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/shell-integration/README.md` | 4386 | 116 | 0 | 0 |

#### shell-integration/bash

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/shell-integration/bash/bash-preexec.sh` | 22130 | 572 | 0 | 0 |
| `upstream/src/shell-integration/bash/ghostty.bash` | 11213 | 283 | 2 | 0 |

#### shell-integration/elvish

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/shell-integration/elvish/lib/ghostty-integration.elv` | 4129 | 130 | 0 | 0 |

#### shell-integration/fish

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/shell-integration/fish/vendor_conf.d/ghostty-shell-integration.fish` | 6886 | 178 | 3 | 0 |

#### shell-integration/nushell

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/shell-integration/nushell/vendor/autoload/ghostty.nu` | 1743 | 56 | 0 | 0 |

#### shell-integration/zsh

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/shell-integration/zsh/ghostty-integration` | 20245 | 411 | 0 | 0 |

### Area A16

#### benchmark

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/benchmark/AGENTS.md` | 2090 | 48 | 0 | 0 |
| `upstream/src/benchmark/ApcParser.zig` | 4437 | 147 | 0 | 1 |
| `upstream/src/benchmark/Benchmark.zig` | 6116 | 181 | 0 | 1 |
| `upstream/src/benchmark/CApi.zig` | 860 | 34 | 0 | 0 |
| `upstream/src/benchmark/cli.zig` | 4116 | 120 | 0 | 0 |
| `upstream/src/benchmark/CodepointWidth.zig` | 6344 | 208 | 0 | 1 |
| `upstream/src/benchmark/GraphemeBreak.zig` | 4829 | 157 | 0 | 1 |
| `upstream/src/benchmark/HyperlinkMap.zig` | 4601 | 152 | 0 | 1 |
| `upstream/src/benchmark/IsSymbol.zig` | 4482 | 152 | 0 | 1 |
| `upstream/src/benchmark/main.zig` | 991 | 21 | 0 | 1 |
| `upstream/src/benchmark/options.zig` | 691 | 21 | 0 | 0 |
| `upstream/src/benchmark/OscParser.zig` | 3912 | 125 | 0 | 1 |
| `upstream/src/benchmark/PageCompression.zig` | 18867 | 521 | 1 | 2 |
| `upstream/src/benchmark/ScreenClone.zig` | 21799 | 601 | 0 | 0 |
| `upstream/src/benchmark/ScrollbackCompression.zig` | 13206 | 344 | 2 | 3 |
| `upstream/src/benchmark/ScrollbackSearch.zig` | 9151 | 283 | 1 | 2 |
| `upstream/src/benchmark/ShaperRows.zig` | 5489 | 190 | 0 | 1 |
| `upstream/src/benchmark/TerminalFormatter.zig` | 19160 | 575 | 4 | 5 |
| `upstream/src/benchmark/TerminalParser.zig` | 3543 | 115 | 0 | 1 |
| `upstream/src/benchmark/TerminalResize.zig` | 12405 | 357 | 0 | 1 |
| `upstream/src/benchmark/TerminalSnapshot.zig` | 20657 | 584 | 4 | 5 |
| `upstream/src/benchmark/TerminalStream.zig` | 8281 | 232 | 0 | 1 |

#### build

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/build/c_deps.zig` | 4190 | 115 | 0 | 0 |
| `upstream/src/build/cmake_package_config.zig` | 4578 | 100 | 0 | 0 |
| `upstream/src/build/CombineArchivesStep.zig` | 1944 | 50 | 0 | 0 |
| `upstream/src/build/combine_archives.zig` | 1870 | 55 | 0 | 0 |
| `upstream/src/build/configure_file.zig` | 8293 | 214 | 1 | 1 |
| `upstream/src/build/Config.zig` | 39813 | 1066 | 0 | 0 |
| `upstream/src/build/dist_deps.zig` | 12465 | 320 | 0 | 0 |
| `upstream/src/build/GhosttyBench.zig` | 1667 | 55 | 0 | 0 |
| `upstream/src/build/GhosttyDist.zig` | 12167 | 318 | 0 | 0 |
| `upstream/src/build/GhosttyDocs.zig` | 3981 | 124 | 0 | 0 |
| `upstream/src/build/GhosttyExe.zig` | 4174 | 121 | 0 | 0 |
| `upstream/src/build/GhosttyFrameData.zig` | 2371 | 75 | 0 | 0 |
| `upstream/src/build/GhosttyI18n.zig` | 6860 | 201 | 0 | 0 |
| `upstream/src/build/GhosttyLibVt.zig` | 40770 | 1074 | 0 | 0 |
| `upstream/src/build/GhosttyLib.zig` | 9494 | 283 | 0 | 0 |
| `upstream/src/build/GhosttyPkgConfig.zig` | 6059 | 153 | 0 | 0 |
| `upstream/src/build/GhosttyResources.zig` | 16036 | 435 | 0 | 0 |
| `upstream/src/build/GhosttyWebdata.zig` | 3784 | 119 | 0 | 0 |
| `upstream/src/build/GhosttyXCFramework.zig` | 2373 | 75 | 0 | 0 |
| `upstream/src/build/GhosttyXcodebuild.zig` | 6247 | 200 | 0 | 0 |
| `upstream/src/build/GhosttyZig.zig` | 6340 | 205 | 0 | 0 |
| `upstream/src/build/GitVersion.zig` | 3152 | 95 | 0 | 0 |
| `upstream/src/build/gtk.zig` | 762 | 27 | 0 | 0 |
| `upstream/src/build/HelpStrings.zig` | 1559 | 56 | 0 | 0 |
| `upstream/src/build/InstallDirs.zig` | 16912 | 392 | 2 | 2 |
| `upstream/src/build/libsystem_override.sh` | 7924 | 265 | 0 | 0 |
| `upstream/src/build/LibsystemOverrideStep.zig` | 2489 | 58 | 0 | 0 |
| `upstream/src/build/LibtoolStep.zig` | 2302 | 78 | 0 | 0 |
| `upstream/src/build/LibVtPackages.zig` | 11820 | 309 | 0 | 0 |
| `upstream/src/build/LipoStep.zig` | 1077 | 42 | 0 | 0 |
| `upstream/src/build/main.zig` | 1551 | 35 | 0 | 0 |
| `upstream/src/build/MetallibStep.zig` | 2043 | 73 | 0 | 0 |
| `upstream/src/build/SharedDeps.zig` | 45609 | 1213 | 0 | 0 |
| `upstream/src/build/test_runner.zig` | 27413 | 688 | 0 | 0 |
| `upstream/src/build/UnicodeTables.zig` | 2869 | 92 | 0 | 0 |
| `upstream/src/build/uucode_config.zig` | 5942 | 162 | 0 | 0 |
| `upstream/src/build/wasm_patch_growable_table.zig` | 8838 | 268 | 7 | 7 |
| `upstream/src/build/XCFrameworkStep.zig` | 2844 | 92 | 0 | 0 |
| `upstream/src/build/xcframework.zig` | 170 | 3 | 0 | 0 |
| `upstream/src/build/zig.zig` | 744 | 18 | 0 | 0 |

#### build/docker

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/build/docker/debian/Dockerfile` | 1208 | 46 | 0 | 0 |

#### build/framegen

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/build/framegen/frames/frame_001.txt` | 5974 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_002.txt` | 5923 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_003.txt` | 5947 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_004.txt` | 5991 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_005.txt` | 5994 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_006.txt` | 5975 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_007.txt` | 5911 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_008.txt` | 5904 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_009.txt` | 5900 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_010.txt` | 5901 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_011.txt` | 5898 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_012.txt` | 5878 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_013.txt` | 5884 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_014.txt` | 5878 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_015.txt` | 5875 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_016.txt` | 5853 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_017.txt` | 5830 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_018.txt` | 5901 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_019.txt` | 5894 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_020.txt` | 5827 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_021.txt` | 5826 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_022.txt` | 5802 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_023.txt` | 5809 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_024.txt` | 5872 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_025.txt` | 5836 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_026.txt` | 5906 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_027.txt` | 5879 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_028.txt` | 5864 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_029.txt` | 5931 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_030.txt` | 5922 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_031.txt` | 5900 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_032.txt` | 5881 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_033.txt` | 5929 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_034.txt` | 5880 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_035.txt` | 5895 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_036.txt` | 5897 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_037.txt` | 5918 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_038.txt` | 5924 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_039.txt` | 5952 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_040.txt` | 6003 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_041.txt` | 5993 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_042.txt` | 6032 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_043.txt` | 6027 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_044.txt` | 5968 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_045.txt` | 5947 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_046.txt` | 5951 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_047.txt` | 6043 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_048.txt` | 6015 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_049.txt` | 6017 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_050.txt` | 5923 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_051.txt` | 5923 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_052.txt` | 5999 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_053.txt` | 6014 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_054.txt` | 5974 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_055.txt` | 5926 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_056.txt` | 5898 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_057.txt` | 5851 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_058.txt` | 5849 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_059.txt` | 5872 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_060.txt` | 5848 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_061.txt` | 5852 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_062.txt` | 5882 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_063.txt` | 5848 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_064.txt` | 5805 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_065.txt` | 5808 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_066.txt` | 5883 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_067.txt` | 5883 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_068.txt` | 5808 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_069.txt` | 5800 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_070.txt` | 5810 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_071.txt` | 5831 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_072.txt` | 5944 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_073.txt` | 5876 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_074.txt` | 5937 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_075.txt` | 5847 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_076.txt` | 5855 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_077.txt` | 5896 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_078.txt` | 5935 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_079.txt` | 5942 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_080.txt` | 5900 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_081.txt` | 5899 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_082.txt` | 5970 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_083.txt` | 5897 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_084.txt` | 5896 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_085.txt` | 5919 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_086.txt` | 5916 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_087.txt` | 5942 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_088.txt` | 5966 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_089.txt` | 6015 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_090.txt` | 6002 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_091.txt` | 6018 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_092.txt` | 5977 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_093.txt` | 5973 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_094.txt` | 5999 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_095.txt` | 6028 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_096.txt` | 6041 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_097.txt` | 5968 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_098.txt` | 5952 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_099.txt` | 5950 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_100.txt` | 5991 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_101.txt` | 5995 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_102.txt` | 5970 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_103.txt` | 5904 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_104.txt` | 5906 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_105.txt` | 5881 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_106.txt` | 5877 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_107.txt` | 5900 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_108.txt` | 5877 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_109.txt` | 5876 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_110.txt` | 5878 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_111.txt` | 5882 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_112.txt` | 5831 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_113.txt` | 5832 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_114.txt` | 5898 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_115.txt` | 5893 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_116.txt` | 5828 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_117.txt` | 5805 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_118.txt` | 5857 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_119.txt` | 5838 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_120.txt` | 5912 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_121.txt` | 5858 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_122.txt` | 5923 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_123.txt` | 5881 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_124.txt` | 5865 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_125.txt` | 5927 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_126.txt` | 5928 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_127.txt` | 5927 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_128.txt` | 5899 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_129.txt` | 5915 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_130.txt` | 5901 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_131.txt` | 5902 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_132.txt` | 5924 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_133.txt` | 5926 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_134.txt` | 5933 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_135.txt` | 5951 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_136.txt` | 6029 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_137.txt` | 6020 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_138.txt` | 6024 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_139.txt` | 6020 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_140.txt` | 5979 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_141.txt` | 5976 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_142.txt` | 6021 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_143.txt` | 6047 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_144.txt` | 6041 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_145.txt` | 6014 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_146.txt` | 5951 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_147.txt` | 5946 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_148.txt` | 5991 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_149.txt` | 5998 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_150.txt` | 5996 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_151.txt` | 5906 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_152.txt` | 5906 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_153.txt` | 5881 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_154.txt` | 5876 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_155.txt` | 5924 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_156.txt` | 5878 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_157.txt` | 5872 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_158.txt` | 5876 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_159.txt` | 5879 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_160.txt` | 5832 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_161.txt` | 5833 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_162.txt` | 5900 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_163.txt` | 5916 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_164.txt` | 5831 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_165.txt` | 5804 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_166.txt` | 5831 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_167.txt` | 5881 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_168.txt` | 5901 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_169.txt` | 5853 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_170.txt` | 5919 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_171.txt` | 5879 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_172.txt` | 5863 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_173.txt` | 5925 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_174.txt` | 5939 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_175.txt` | 5926 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_176.txt` | 5900 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_177.txt` | 5909 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_178.txt` | 5899 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_179.txt` | 5898 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_180.txt` | 5919 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_181.txt` | 5924 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_182.txt` | 5930 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_183.txt` | 5948 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_184.txt` | 6023 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_185.txt` | 6016 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_186.txt` | 6034 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_187.txt` | 6031 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_188.txt` | 5976 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_189.txt` | 5973 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_190.txt` | 5974 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_191.txt` | 6025 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_192.txt` | 6043 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_193.txt` | 6013 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_194.txt` | 5946 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_195.txt` | 5948 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_196.txt` | 5992 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_197.txt` | 5998 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_198.txt` | 6019 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_199.txt` | 5907 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_200.txt` | 5906 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_201.txt` | 5881 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_202.txt` | 5876 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_203.txt` | 5901 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_204.txt` | 5878 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_205.txt` | 5873 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_206.txt` | 5876 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_207.txt` | 5879 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_208.txt` | 5832 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_209.txt` | 5833 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_210.txt` | 5899 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_211.txt` | 5893 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_212.txt` | 5831 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_213.txt` | 5804 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_214.txt` | 5831 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_215.txt` | 5881 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_216.txt` | 5901 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_217.txt` | 5853 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_218.txt` | 5918 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_219.txt` | 5880 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_220.txt` | 5862 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_221.txt` | 5925 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_222.txt` | 5939 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_223.txt` | 5927 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_224.txt` | 5900 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_225.txt` | 5909 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_226.txt` | 5899 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_227.txt` | 5898 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_228.txt` | 5919 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_229.txt` | 5924 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_230.txt` | 5930 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_231.txt` | 5947 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_232.txt` | 6000 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_233.txt` | 6016 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_234.txt` | 6034 | 41 | 0 | 0 |
| `upstream/src/build/framegen/frames/frame_235.txt` | 6031 | 41 | 0 | 0 |
| `upstream/src/build/framegen/main.c` | 4422 | 168 | 0 | 0 |

#### build/mdgen

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/build/mdgen/ghostty_1_footer.md` | 1806 | 64 | 0 | 0 |
| `upstream/src/build/mdgen/ghostty_1_header.md` | 952 | 23 | 0 | 0 |
| `upstream/src/build/mdgen/ghostty_5_footer.md` | 1052 | 43 | 0 | 0 |
| `upstream/src/build/mdgen/ghostty_5_header.md` | 4953 | 122 | 0 | 0 |
| `upstream/src/build/mdgen/main_ghostty_1.zig` | 547 | 15 | 0 | 0 |
| `upstream/src/build/mdgen/main_ghostty_5.zig` | 555 | 15 | 0 | 0 |
| `upstream/src/build/mdgen/mdgen.zig` | 3669 | 117 | 0 | 0 |

#### build/webgen

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/build/webgen/main_actions.zig` | 381 | 9 | 0 | 0 |
| `upstream/src/build/webgen/main_commands.zig` | 2045 | 53 | 0 | 0 |
| `upstream/src/build/webgen/main_config.zig` | 4642 | 134 | 0 | 0 |

#### crash

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/crash/dir.zig` | 2060 | 66 | 0 | 0 |
| `upstream/src/crash/main.zig` | 709 | 21 | 0 | 1 |
| `upstream/src/crash/sentry_envelope.zig` | 20382 | 597 | 8 | 8 |
| `upstream/src/crash/sentry.zig` | 13745 | 373 | 0 | 0 |

#### crash/testdata

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/crash/testdata/macos.dmp` | 447584 | 93 | 0 | 0 |

#### (src root)

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/build_config.zig` | 3837 | 105 | 0 | 0 |
| `upstream/src/main_bench.zig` | 274 | 9 | 0 | 0 |
| `upstream/src/main_build_data.zig` | 1935 | 51 | 0 | 0 |
| `upstream/src/main_gen.zig` | 274 | 9 | 0 | 0 |

#### stb

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/stb/main.zig` | 333 | 7 | 0 | 0 |
| `upstream/src/stb/stb.c` | 410 | 13 | 0 | 0 |
| `upstream/src/stb/stb_image.h` | 284733 | 7987 | 0 | 0 |
| `upstream/src/stb/stb_image_resize.h` | 116516 | 2634 | 0 | 0 |

#### synthetic

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/synthetic/Bytes.zig` | 3506 | 119 | 1 | 1 |
| `upstream/src/synthetic/cli.zig` | 3715 | 122 | 0 | 1 |
| `upstream/src/synthetic/Generator.zig` | 1462 | 42 | 0 | 0 |
| `upstream/src/synthetic/Kitty.zig` | 2743 | 88 | 1 | 1 |
| `upstream/src/synthetic/main.zig` | 994 | 26 | 0 | 1 |
| `upstream/src/synthetic/Osc.zig` | 12642 | 366 | 3 | 3 |
| `upstream/src/synthetic/Utf8.zig` | 10055 | 314 | 4 | 4 |

#### synthetic/cli

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/synthetic/cli/Ascii.zig` | 3164 | 115 | 1 | 2 |
| `upstream/src/synthetic/cli/Erase.zig` | 10962 | 297 | 3 | 4 |
| `upstream/src/synthetic/cli/Hyperlink.zig` | 4988 | 154 | 1 | 2 |
| `upstream/src/synthetic/cli/Kitty.zig` | 1844 | 70 | 0 | 1 |
| `upstream/src/synthetic/cli/Osc.zig` | 2225 | 82 | 0 | 1 |
| `upstream/src/synthetic/cli/Styled.zig` | 15998 | 503 | 4 | 5 |
| `upstream/src/synthetic/cli/Utf8.zig` | 4431 | 149 | 1 | 2 |

### Area EXCLUDED

#### apprt

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/apprt/action.zig` | 31363 | 1104 | 20 | 19 |
| `upstream/src/apprt/browser.zig` | 155 | 4 | 0 | 0 |
| `upstream/src/apprt/embedded.zig` | 90160 | 2580 | 0 | 0 |
| `upstream/src/apprt/gtk.zig` | 810 | 22 | 0 | 1 |
| `upstream/src/apprt/ipc.zig` | 8705 | 252 | 2 | 2 |
| `upstream/src/apprt/none.zig` | 539 | 19 | 0 | 0 |
| `upstream/src/apprt/runtime.zig` | 949 | 29 | 0 | 1 |
| `upstream/src/apprt/structs.zig` | 8167 | 245 | 0 | 0 |
| `upstream/src/apprt/surface.zig` | 10924 | 324 | 4 | 4 |

#### apprt/gtk

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/apprt/gtk/adw_version.zig` | 4317 | 114 | 1 | 1 |
| `upstream/src/apprt/gtk/App.zig` | 2751 | 92 | 0 | 0 |
| `upstream/src/apprt/gtk/build/blueprint.zig` | 4046 | 114 | 0 | 0 |
| `upstream/src/apprt/gtk/build/gresource.zig` | 8815 | 266 | 0 | 0 |
| `upstream/src/apprt/gtk/build/info.zig` | 501 | 18 | 0 | 0 |
| `upstream/src/apprt/gtk/cgroup.zig` | 3361 | 115 | 0 | 0 |
| `upstream/src/apprt/gtk/class/application.zig` | 120147 | 3403 | 1 | 1 |
| `upstream/src/apprt/gtk/class/clipboard_confirmation_dialog.zig` | 20846 | 563 | 0 | 0 |
| `upstream/src/apprt/gtk/class/close_confirmation_dialog.zig` | 5907 | 203 | 0 | 0 |
| `upstream/src/apprt/gtk/class/command_palette.zig` | 25044 | 787 | 0 | 0 |
| `upstream/src/apprt/gtk/class/config_errors_dialog.zig` | 4447 | 160 | 0 | 0 |
| `upstream/src/apprt/gtk/class/config.zig` | 5710 | 175 | 1 | 1 |
| `upstream/src/apprt/gtk/class/debug_warning.zig` | 1384 | 48 | 0 | 0 |
| `upstream/src/apprt/gtk/class/global_shortcuts.zig` | 25351 | 700 | 0 | 0 |
| `upstream/src/apprt/gtk/class/imgui_widget.zig` | 19978 | 557 | 0 | 0 |
| `upstream/src/apprt/gtk/class/inspector_widget.zig` | 8029 | 245 | 0 | 0 |
| `upstream/src/apprt/gtk/class/inspector_window.zig` | 6878 | 217 | 0 | 0 |
| `upstream/src/apprt/gtk/class/key_state_overlay.zig` | 10837 | 342 | 0 | 0 |
| `upstream/src/apprt/gtk/class/Overrides.zig` | 3866 | 124 | 0 | 0 |
| `upstream/src/apprt/gtk/class/render_surface.zig` | 19437 | 508 | 0 | 0 |
| `upstream/src/apprt/gtk/class/resize_overlay.zig` | 10762 | 338 | 0 | 0 |
| `upstream/src/apprt/gtk/class/search_overlay.zig` | 16702 | 495 | 0 | 0 |
| `upstream/src/apprt/gtk/class/split_tree.zig` | 56277 | 1573 | 0 | 0 |
| `upstream/src/apprt/gtk/class/surface_child_exited.zig` | 5907 | 195 | 0 | 0 |
| `upstream/src/apprt/gtk/class/surface_scrolled_window.zig` | 7988 | 245 | 0 | 0 |
| `upstream/src/apprt/gtk/class/surface.zig` | 185068 | 5047 | 2 | 2 |
| `upstream/src/apprt/gtk/class/tab_color_dialog.zig` | 6643 | 207 | 1 | 1 |
| `upstream/src/apprt/gtk/class/tab_color_swatch.zig` | 5701 | 170 | 0 | 0 |
| `upstream/src/apprt/gtk/class/tab.zig` | 20781 | 624 | 0 | 0 |
| `upstream/src/apprt/gtk/class/title_dialog.zig` | 6953 | 236 | 0 | 0 |
| `upstream/src/apprt/gtk/class/window.zig` | 81215 | 2402 | 0 | 0 |
| `upstream/src/apprt/gtk/class.zig` | 15473 | 380 | 0 | 1 |
| `upstream/src/apprt/gtk/css/style.css` | 4719 | 232 | 0 | 0 |
| `upstream/src/apprt/gtk/desktop_notifications.zig` | 13339 | 358 | 6 | 6 |
| `upstream/src/apprt/gtk/ext/actions.zig` | 6461 | 206 | 2 | 2 |
| `upstream/src/apprt/gtk/ext/slice.zig` | 3584 | 111 | 3 | 3 |
| `upstream/src/apprt/gtk/ext.zig` | 2513 | 70 | 0 | 1 |
| `upstream/src/apprt/gtk/flatpak.zig` | 1127 | 29 | 0 | 0 |
| `upstream/src/apprt/gtk/gsettings.zig` | 3901 | 101 | 4 | 4 |
| `upstream/src/apprt/gtk/gtk_version.zig` | 5778 | 153 | 2 | 2 |
| `upstream/src/apprt/gtk/ipc/DBus.zig` | 6314 | 199 | 0 | 0 |
| `upstream/src/apprt/gtk/ipc/new_tab.zig` | 2533 | 71 | 0 | 0 |
| `upstream/src/apprt/gtk/ipc/new_window.zig` | 2213 | 62 | 0 | 0 |
| `upstream/src/apprt/gtk/ipc/toggle_quick_terminal.zig` | 803 | 24 | 0 | 0 |
| `upstream/src/apprt/gtk/key.zig` | 20281 | 655 | 5 | 5 |
| `upstream/src/apprt/gtk/media.zig` | 7806 | 206 | 1 | 1 |
| `upstream/src/apprt/gtk/portal/OpenURI.zig` | 18892 | 599 | 0 | 0 |
| `upstream/src/apprt/gtk/portal.zig` | 3882 | 107 | 4 | 4 |
| `upstream/src/apprt/gtk/post_fork.zig` | 4435 | 120 | 0 | 0 |
| `upstream/src/apprt/gtk/pre_exec.zig` | 2748 | 80 | 0 | 0 |
| `upstream/src/apprt/gtk/scale.zig` | 6373 | 186 | 7 | 7 |
| `upstream/src/apprt/gtk/Surface.zig` | 2631 | 109 | 0 | 0 |
| `upstream/src/apprt/gtk/ui/1.0/imgui-widget.blp` | 1072 | 52 | 0 | 0 |
| `upstream/src/apprt/gtk/ui/1.0/inspector-widget.blp` | 141 | 10 | 0 | 0 |
| `upstream/src/apprt/gtk/ui/1.0/key-state-overlay.blp` | 1263 | 58 | 0 | 0 |
| `upstream/src/apprt/gtk/ui/1.0/resize-overlay.blp` | 752 | 33 | 0 | 0 |
| `upstream/src/apprt/gtk/ui/1.0/search-overlay.blp` | 2153 | 99 | 0 | 0 |
| `upstream/src/apprt/gtk/ui/1.0/split-tree.blp` | 755 | 25 | 0 | 0 |
| `upstream/src/apprt/gtk/ui/1.0/split-tree-split.blp` | 749 | 24 | 0 | 0 |
| `upstream/src/apprt/gtk/ui/1.0/surface.blp` | 9866 | 445 | 0 | 0 |
| `upstream/src/apprt/gtk/ui/1.0/surface-scrolled-window.blp` | 569 | 16 | 0 | 0 |
| `upstream/src/apprt/gtk/ui/1.0/tab.blp` | 645 | 25 | 0 | 0 |
| `upstream/src/apprt/gtk/ui/1.3/debug-warning.blp` | 206 | 9 | 0 | 0 |
| `upstream/src/apprt/gtk/ui/1.3/surface-child-exited.blp` | 451 | 22 | 0 | 0 |
| `upstream/src/apprt/gtk/ui/1.4/inspector-window.blp` | 743 | 38 | 0 | 0 |
| `upstream/src/apprt/gtk/ui/1.4/window.blp` | 8112 | 349 | 0 | 0 |
| `upstream/src/apprt/gtk/ui/1.5/clipboard-confirmation-dialog.blp` | 2715 | 111 | 0 | 0 |
| `upstream/src/apprt/gtk/ui/1.5/close-confirmation-dialog.blp` | 198 | 11 | 0 | 0 |
| `upstream/src/apprt/gtk/ui/1.5/command-palette.blp` | 2662 | 111 | 0 | 0 |
| `upstream/src/apprt/gtk/ui/1.5/config-errors-dialog.blp` | 713 | 29 | 0 | 0 |
| `upstream/src/apprt/gtk/ui/1.5/tab-color-dialog.blp` | 282 | 17 | 0 | 0 |
| `upstream/src/apprt/gtk/ui/1.5/title-dialog.blp` | 320 | 18 | 0 | 0 |
| `upstream/src/apprt/gtk/weak_ref.zig` | 2302 | 61 | 0 | 1 |
| `upstream/src/apprt/gtk/winproto/BlurRegion.zig` | 5495 | 187 | 0 | 0 |
| `upstream/src/apprt/gtk/winproto/noop.zig` | 1921 | 84 | 0 | 0 |
| `upstream/src/apprt/gtk/winproto/wayland/Globals.zig` | 8440 | 255 | 0 | 0 |
| `upstream/src/apprt/gtk/winproto/wayland/Hotkeys.zig` | 4886 | 165 | 0 | 0 |
| `upstream/src/apprt/gtk/winproto/wayland/protocols/vicinae-hotkey-v1.xml` | 16601 | 305 | 0 | 0 |
| `upstream/src/apprt/gtk/winproto/wayland.zig` | 17282 | 515 | 0 | 0 |
| `upstream/src/apprt/gtk/winproto/x11.zig` | 16404 | 505 | 0 | 0 |
| `upstream/src/apprt/gtk/winproto.zig` | 5453 | 176 | 0 | 0 |

#### (src root)

| Path | Bytes | LOC | `test "` hits | Test blocks |
|---|---:|---:|---:|---:|
| `upstream/src/apprt.zig` | 2228 | 60 | 0 | 1 |

## 3. Inter-area dependency graph

Method: scan every `.zig` file under `upstream/src` for `@import("...")`, resolve each import relative to the importing file (falling back to `upstream/src/<path>`), map the target file to its area, and deduplicate per source file. Std/`builtin`/`uucode`/`build_options`/vendored packages are excluded as external. Result: **2560** internal file-level edges including test blocks, **2483** after stripping `test` blocks. The stripped graph is an *upper bound* for the real vt/app compile graph: Zig lazily analyzes comptime branches (e.g. `terminal/mouse.zig:84` switches on `build_config.app_runtime` and imports GTK code), so a static scan still reaches files that are not compiled into a given artifact. Use the vt boundary section (build.zig) for the authoritative artifact split; use this graph for W1 sequencing and shared-seam identification.

Key structural facts:

- A1 is the hub: 830 internal edges inside A1, 71 A1 -> A13 (mostly `quirks.zig`), 17 A1 -> A7 (input encoders used by vt), 13 A1 -> A8, 11 A1 -> A10, 8 A1 -> A2 (SIMD parser). A1 is a *consumer* of util/input, not a leaf.
- Shared util (A13) is imported by almost everyone: `quirks.zig` has 124 incoming edges, `global.zig` 99, `fastmem.zig`, `fastprint.zig`, `crc32c.zig`, `math.zig`, `file_type.zig`, `tripwire.zig` complete the set. `global.zig` is app-only: it contains `@compileError("global state cannot be used in libghostty-vt")` (`global.zig:22-23`), so any vt-facing port must not take a dependency on it.
- `terminal/lib.zig` (61), `font/main.zig` (50), `config.zig` (49), `os/main.zig` (46), `apprt.zig` (38), `renderer.zig` (34), `build_config.zig` (32) are the other facade modules. These are the seam skeletons T-0006 must expose before W1 can run in parallel.
- Area-level cycles are common (Zig declaration graph is not a DAG): 40 two-cycles including test blocks, 39 after stripping tests. Notable ones: A1 <-> A8 (terminal <-> Surface/App), A1 <-> A7 (terminal <-> input encoders), A1 <-> A10 (render state), A1 <-> A6/A9/A16, A6 <-> A8/A12/A13, A8 <-> A9, A5 <-> A8/A11, A10 <-> A6/A8/A9/A13/A14/A16. W1 cards must fill bodies inside their own crate only; cross-crate changes go through an orchestrator card per PLAN section 4.
- A15 has no Zig imports (shell/data only). A4 is nearly a leaf (3 internal edges). A2 and A3 are mostly leaves plus shared util, which makes them good early parallel cards.

#### Area-to-area import edges (unique file edges, all @import sites including test blocks)

| From | To | Edges |
|---|---|---:|
| A1 | A1 | 830 |
| EXCLUDED | EXCLUDED | 238 |
| A16 | A16 | 183 |
| A9 | A9 | 121 |
| A10 | A10 | 92 |
| A12 | A12 | 75 |
| A1 | A13 | 71 |
| A6 | A6 | 44 |
| A11 | A11 | 38 |
| A7 | A7 | 36 |
| A9 | A13 | 35 |
| A8 | A8 | 33 |
| EXCLUDED | A13 | 27 |
| A16 | A13 | 26 |
| A12 | A13 | 26 |
| A14 | A14 | 24 |
| A5 | A5 | 22 |
| EXCLUDED | A8 | 20 |
| A8 | A13 | 20 |
| A16 | A1 | 20 |
| A13 | A13 | 20 |
| EXCLUDED | A6 | 19 |
| EXCLUDED | A11 | 18 |
| A10 | A13 | 18 |
| A1 | A7 | 17 |
| A11 | A13 | 15 |
| EXCLUDED | A7 | 14 |
| A5 | A13 | 14 |
| A8 | A16 | 13 |
| A6 | A13 | 13 |
| A3 | A3 | 13 |
| A12 | A6 | 13 |
| A1 | A8 | 13 |
| A14 | A1 | 11 |
| A10 | A1 | 11 |
| EXCLUDED | A16 | 9 |
| A8 | A11 | 9 |
| A12 | A11 | 9 |
| A9 | A8 | 8 |
| A5 | A10 | 8 |
| A1 | A2 | 8 |
| A1 | A11 | 8 |
| EXCLUDED | A10 | 7 |
| A5 | A11 | 7 |
| A14 | A13 | 7 |
| A10 | A9 | 7 |
| EXCLUDED | A1 | 6 |
| A9 | A6 | 6 |
| A9 | A11 | 6 |
| A9 | A1 | 6 |
| A2 | A2 | 6 |
| A16 | A11 | 6 |
| A10 | A6 | 6 |
| A8 | EXCLUDED | 5 |
| A8 | A6 | 5 |
| A7 | A1 | 5 |
| A6 | A12 | 5 |
| A6 | A11 | 5 |
| A6 | A1 | 5 |
| A5 | A6 | 5 |
| A5 | A1 | 5 |
| A16 | A12 | 5 |
| A13 | A6 | 5 |
| A12 | EXCLUDED | 5 |
| A11 | A16 | 5 |
| A10 | EXCLUDED | 5 |
| A9 | A3 | 4 |
| A8 | A9 | 4 |
| A8 | A7 | 4 |
| A8 | A5 | 4 |
| A8 | A3 | 4 |
| A8 | A1 | 4 |
| A7 | A13 | 4 |
| A5 | EXCLUDED | 4 |
| A5 | A16 | 4 |
| A16 | EXCLUDED | 4 |
| A13 | A12 | 4 |
| A12 | A7 | 4 |
| A10 | A8 | 4 |
| A1 | A3 | 4 |
| A9 | A16 | 3 |
| A8 | A10 | 3 |
| A6 | A7 | 3 |
| A5 | A8 | 3 |
| A4 | A4 | 3 |
| A2 | A13 | 3 |
| A16 | A9 | 3 |
| A16 | A8 | 3 |
| A16 | A3 | 3 |
| A14 | A8 | 3 |
| A13 | A16 | 3 |
| A12 | A16 | 3 |
| A10 | A7 | 3 |
| A10 | A11 | 3 |
| A1 | A9 | 3 |
| EXCLUDED | A9 | 2 |
| EXCLUDED | A14 | 2 |
| EXCLUDED | A12 | 2 |
| A8 | A2 | 2 |
| A8 | A14 | 2 |
| A8 | A12 | 2 |
| A7 | A6 | 2 |
| A16 | A7 | 2 |
| A16 | A6 | 2 |
| A16 | A10 | 2 |
| A14 | A7 | 2 |
| A14 | A10 | 2 |
| A13 | A11 | 2 |
| A12 | A9 | 2 |
| A12 | A4 | 2 |
| A11 | A8 | 2 |
| A10 | A16 | 2 |
| A9 | A10 | 1 |
| A8 | A4 | 1 |
| A7 | A5 | 1 |
| A7 | A16 | 1 |
| A7 | A11 | 1 |
| A7 | A10 | 1 |
| A6 | A9 | 1 |
| A6 | A8 | 1 |
| A6 | A16 | 1 |
| A6 | A10 | 1 |
| A5 | A4 | 1 |
| A16 | A4 | 1 |
| A16 | A2 | 1 |
| A14 | A9 | 1 |
| A13 | EXCLUDED | 1 |
| A13 | A9 | 1 |
| A13 | A8 | 1 |
| A13 | A10 | 1 |
| A12 | A10 | 1 |
| A12 | A1 | 1 |
| A11 | EXCLUDED | 1 |
| A11 | A5 | 1 |
| A10 | A3 | 1 |
| A10 | A14 | 1 |
| A1 | A6 | 1 |
| A1 | A4 | 1 |
| A1 | A16 | 1 |
| A1 | A10 | 1 |

#### Top imported target files per source area

**A1:** 
`upstream/src/terminal/lib.zig` (61), `upstream/src/quirks.zig` (47), `upstream/src/terminal/osc.zig` (35), `upstream/src/terminal/c/result.zig` (28), `upstream/src/terminal/size.zig` (27)
**A2:** 
`upstream/src/quirks.zig` (3), `upstream/src/simd/index_of.zig` (2), `upstream/src/simd/base64.zig` (1), `upstream/src/simd/base64_scalar.zig` (1), `upstream/src/simd/codepoint_width.zig` (1)
**A3:** 
`upstream/src/unicode/lut.zig` (5), `upstream/src/unicode/props.zig` (3), `upstream/src/unicode/props_table.zig` (3), `upstream/src/unicode/grapheme.zig` (1), `upstream/src/unicode/symbols_table.zig` (1)
**A4:** 
`upstream/src/terminfo/Source.zig` (2), `upstream/src/terminfo/ghostty.zig` (1)
**A5:** 
`upstream/src/renderer.zig` (8), `upstream/src/termio.zig` (8), `upstream/src/global.zig` (7), `upstream/src/os/main.zig` (6), `upstream/src/config.zig` (5)
**A6:** 
`upstream/src/config/formatter.zig` (8), `upstream/src/config/Config.zig` (6), `upstream/src/global.zig` (6), `upstream/src/quirks.zig` (6), `upstream/src/cli.zig` (5)
**A7:** 
`upstream/src/input/key.zig` (10), `upstream/src/input/config.zig` (4), `upstream/src/input/Binding.zig` (3), `upstream/src/input/key_mods.zig` (3), `upstream/src/quirks.zig` (3)
**A8:** 
`upstream/src/global.zig` (6), `upstream/src/apprt.zig` (5), `upstream/src/config.zig` (5), `upstream/src/font/main.zig` (4), `upstream/src/input.zig` (4)
**A9:** 
`upstream/src/font/main.zig` (31), `upstream/src/quirks.zig` (21), `upstream/src/font/embedded.zig` (8), `upstream/src/font/sprite/draw/common.zig` (7), `upstream/src/global.zig` (7)
**A10:** 
`upstream/src/renderer.zig` (11), `upstream/src/renderer/metal/api.zig` (10), `upstream/src/terminal/main.zig` (10), `upstream/src/global.zig` (7), `upstream/src/config.zig` (6)
**A11:** 
`upstream/src/global.zig` (11), `upstream/src/build_config.zig` (5), `upstream/src/os/windows.zig` (4), `upstream/src/os/main.zig` (3), `upstream/src/quirks.zig` (3)
**A12:** 
`upstream/src/global.zig` (22), `upstream/src/cli/args.zig` (18), `upstream/src/cli/ghostty.zig` (17), `upstream/src/config.zig` (8), `upstream/src/os/main.zig` (7)
**A13:** 
`upstream/src/quirks.zig` (6), `upstream/src/config/Config.zig` (5), `upstream/src/cli.zig` (4), `upstream/src/build_config.zig` (2), `upstream/src/fastmem.zig` (2)
**A14:** 
`upstream/src/inspector/widgets.zig` (9), `upstream/src/terminal/main.zig` (8), `upstream/src/quirks.zig` (4), `upstream/src/Surface.zig` (3), `upstream/src/datastruct/main.zig` (2)
**A15:** 

**A16:** 
`upstream/src/global.zig` (19), `upstream/src/benchmark/Benchmark.zig` (17), `upstream/src/benchmark/options.zig` (15), `upstream/src/build/Config.zig` (15), `upstream/src/terminal/main.zig` (12)
**EXCLUDED:** 
`upstream/src/apprt/gtk/class.zig` (25), `upstream/src/apprt/gtk/build/gresource.zig` (19), `upstream/src/config.zig` (19), `upstream/src/apprt.zig` (18), `upstream/src/os/main.zig` (16)
#### Full area-level 2-cycle list (no-test graph, 39 pairs)

```text
A1 <-> A10
A1 <-> A16
A1 <-> A7
A1 <-> A8
A1 <-> A9
A10 <-> A13
A10 <-> A14
A10 <-> A16
A10 <-> A6
A10 <-> A7
A10 <-> A8
A10 <-> A9
A10 <-> EXCLUDED
A11 <-> A13
A11 <-> A16
A11 <-> A5
A11 <-> A8
A11 <-> EXCLUDED
A12 <-> A13
A12 <-> A16
A12 <-> A6
A12 <-> EXCLUDED
A13 <-> A16
A13 <-> A6
A13 <-> A8
A13 <-> A9
A13 <-> EXCLUDED
A14 <-> A8
A16 <-> A6
A16 <-> A7
A16 <-> A8
A16 <-> A9
A16 <-> EXCLUDED
A5 <-> A8
A6 <-> A7
A6 <-> A8
A6 <-> A9
A8 <-> A9
A8 <-> EXCLUDED
```

## 4. Recommended A1 split into W1 cards

A1 is 8.45 MB / 235,089 LOC / 3638 test blocks, 4x the next largest area. Split into three cards, all still inside `phantom-vt`; the seams between them are T-0006's public types, so no card may edit another card's files.

| Proposed card | Slice | Files | Bytes | LOC | Test blocks | Rationale |
|---|---|---:|---:|---:|---:|---|
| T-0100 A1a | Parser + stream + sequence dispatch: `terminal/Parser.zig`, `parse_table.zig`, `stream.zig`, `stream_terminal.zig`, `stream_continuation.zig`, `ansi.zig`, `csi.zig`, `dcs.zig`, `apc.zig` + `terminal/apc/`, `osc.zig` + `terminal/osc/`, `sgr.zig`, `UTF8Decoder.zig`, `charsets.zig`, `modes.zig`, `xt_checksum.zig`, `device_attributes.zig`, `device_status.zig`, `focus.zig`, `clipboard.zig`, `paste.zig` | 59 | 1,351,012 | 37,949 | 827 | Smallest coherent slice; the byte-in/action-out seam is the heart of differential fuzzing (W3). |
| T-0101 A1b | Grid/storage/screen/search/selection/snapshot/formatter: `PageList.zig`, `page.zig` + `terminal/compress/`, `Screen.zig`, `render.zig`, `Selection.zig`, `SelectionGesture.zig`, `terminal/search/`, `terminal/snapshot/`, `formatter.zig`, `style.zig`, `color.zig`, `hash_map.zig`, `bitmap_allocator.zig`, `ref_counted_set.zig`, `mem.zig`, `Tabstops.zig`, `highlight.zig`, `hyperlink.zig`, `StringMap.zig`, `size.zig`, `point.zig`, `fraction.zig`, `x11_color.zig` | 80 | 3,533,836 | 98,009 | 1251 | State and storage semantics (D2 PageList); heaviest test density after A1c. |
| T-0102 A1c | Terminal object + extensions + C API + vt root: `Terminal.zig`, `main.zig`, `lib.zig`, `build_options.zig`, `sys.zig`, `mouse.zig`, `size_report.zig`, `ScreenSet.zig`, `dnd.zig`, `terminal/kitty/`, `terminal/tmux/`, `terminal/c/`, `src/lib_vt.zig` | 87 | 3,569,266 | 99,131 | 1560 | Largest slice; if it stalls, spin off `terminal/c/` (44 files, 50,584 LOC, 525 blocks) as a separate W2-facing ABI card. |

Ordering: T-0100 first (fuzzable byte stream), then T-0101 (screen state), then T-0102 (assembly + public vt API). The groups are a partition: 59+80+87 = 226 files and 827+1251+1560 = 3638 test blocks, matching A1's totals. Top individual files that dominate each card: T-0100 `stream_terminal.zig` (150), `stream.zig` (95), `terminal/osc/parsers/semantic_prompt.zig` (65); T-0101 `PageList.zig` (317), `Screen.zig` (232), `formatter.zig` (127), `page.zig` (67); T-0102 `Terminal.zig` (511), `terminal/c/terminal.zig` (146), `terminal/kitty/graphics_storage.zig` (76), `terminal/kitty/graphics_exec.zig` (68).

## 5. libghostty-vt boundary map (verified, not assumed)

The upstream split is in progress (README.md:152-168: "breaking libghostty down into separate libraries, starting with `libghostty-vt`"; API signatures still in flux). At this pin the vt library is a real, separate Zig module with its own version, not a copy of the app code.

### Authoritative build facts

- `build.zig:16`: `const lib_version = "1.0.3-dev";` released under `vt-X.Y.Z` tags, separate from app `1.4.1-dev`. `build.zig.zon` holds the app version.
- `build.zig:84-106` defines `test-lib-vt`, `test-lib-vt-build`, `test-lib-vt-schema`, `test-lib-vt-abi`, `update-lib-vt-abi` steps; `build.zig:174-248` builds shared/static vt libraries; `upstream/AGENTS.md:19-27` documents `zig build -Demit-lib-vt`, `zig build test-lib-vt`.
- `src/build/GhosttyZig.zig:159`: both exported modules use `.root_source_file = b.path("src/lib_vt.zig")`. `vtOptions()` sets `.artifact = .lib`, `oniguruma = false`; `vtCOptions()` adds `c_abi = true`. The Zig module is named `ghostty-vt`, the C-ABI module `ghostty-vt-c`.
- `src/build/GhosttyLibVt.zig` builds every vt artifact (shared, static, wasm, xcframework) from `zig.vt_c`. `src/build/GhosttyLib.zig` builds the separate internal embedder library from `src/main_c.zig`. They are distinct artifacts.
- `src/global.zig:22-23` contains `@compileError("global state cannot be used in libghostty-vt")`: a hard boundary guard. Anything reaching `global.zig` cannot be in the vt library.
- `src/build/GhosttyDist.zig:241+` `lib_vt_excludes` lists what the vt source tarball drops: `macos`, `example`, `test`, `po`, `images`, `vendor`, `src/font/res`, `src/crash/testdata`, app dist dirs. The rest of `src/` (including `src/lib/`, `src/simd/`, `src/terminal/c/`) ships in the vt tarball.

### Which `src/lib*` files belong where

Careful: `src/lib_vt.zig` (underscore) and `src/lib/` (directory) are different things.

| Path | Role | Evidence |
|---|---|---|
| `src/lib_vt.zig` | **vt public API root** (Zig and C modules), 565 LOC, 1 anonymous test | `GhosttyZig.zig:159`; re-exports `terminal/main.zig`, targeted `input/` encoders (focus, paste, key, key_encode, mouse_encode), `unicode/main.zig`, `lib/TinyIo.zig`, `os/stderr.zig`, `quirks_memset.zig`, and force-exports the `ghostty_*` C functions from `terminal/c_api` when built as C. Comment at top: "public API of the ghostty-vt Zig module". |
| `src/lib/` (23 files) | **shared low-level utility layer**, not the internal embedder API | vt uses `lib/TinyIo.zig` (`lib_vt.zig:51`), `lib/allocator/wasm.zig` (:407), `lib/windows_dll.zig` (:494, Windows DLL CRT init for libghostty-vt), `lib/main.zig` (:559); app uses `lib/main.zig` (`renderer.zig:33`, `main_ghostty.zig:251`). Contains C ABI helpers (`allocator.zig`, `c_abi.zig`, `enum.zig`, `packed.zig`, `struct.zig`, `union.zig`, `types.zig`), `parse_int.zig`, and `lib/compat/` IO shims. In PLAN section 6 these files are part of A8 inventory, but their semantics are shared with A1/vt: keep them in `phantom-util`-style seams rather than duplicating them in `phantom-vt`. |
| `src/main_c.zig` | **internal embedder C ABI root** (libghostty-internal) | Header comment: "main file for the C API ... used only to embed ghostty within a macOS app"; imports `apprt.zig`, `global.zig`, `Surface.zig`-side app modules; `GhosttyLib.zig` compiles it to the internal library. Not part of vt. |
| `src/main_ghostty.zig`, `src/App.zig`, `src/Surface.zig`, `src/apprt.zig` | **app/embedder side**, not vt | They import `global.zig`/`apprt.zig`; static graph reaches them from vt only through comptime branches and test fixtures. |
| `src/terminal/c/` (44 files, 50,584 LOC, 525 blocks) | **vt's C ABI implementation and ABI manifests** | `terminal/c/main.zig` is imported as `terminal.c_api`; `abi/symbols.txt`, `abi/*.json`, `ghostty-vt.map`, `types.schema.json`, `types-schema-verify.py`, `abi_test.zig` are the vt ABI stability gate. Counted in A1, but W2 owns the C header parity work. |
| `src/os/stderr.zig` | **vt-adjacent** | `lib_vt.zig:8` imports it directly for `sys` logging; one of the few `os/` files in the vt compile graph. |

### Headers, CMake, examples

- `include/ghostty.h` explicitly says: "Ghostty's internal embedder API, a.k.a. 'libghostty-internal'. The only consumer ... is the macOS app ... External embedders should instead use `libghostty-vt`". Symbols are `ghostty_config_*`, `ghostty_app_*`, `ghostty_surface_*`, `ghostty_action_*`.
- `include/ghostty/vt.h` plus `include/ghostty/vt/*.h` (35 headers under `vt/`, 37 total `.h` files including `ghostty.h`: allocator, build_info, color, color_scheme, device, focus, formatter, grid_ref, io, key, kitty_graphics, modes, mouse, osc, paste, point, render, screen, search, selection, sgr, size_report, snapshot, style, sys, terminal, types, unicode, version, wasm) are the **public vt C API**; `include/module.modulemap` exposes them to Swift.
- Root `CMakeLists.txt` is a wrapper that runs `zig build -Demit-lib-vt`; `dist/cmake/` contains only `ghostty-vt-config.cmake.in`, `GhosttyZigCompiler.cmake`, `README.md`. No internal-ABI CMake config exists: the CMake consumer story is vt-only.
- `example/` contains 37 directories, all vt-oriented (`c-vt-*`, `zig-vt*`, `cpp-vt-stream`, `wasm-vt`, `swift-vt-xcframework`, plus `zig-formatter`, `wasm-key-encode`, `wasm-sgr`). There is **no** example of the internal `ghostty.h` ABI in this tree, so W2's "build upstream example embedders unchanged" acceptance item applies to the vt C ABI only; internal ABI parity must be checked against `ghostty.h` declarations instead.
- `PACKAGING-LIBGHOSTTY.md:191-202` lists installed files: `libghostty-vt.so`, `.a`, and pkg-config modules `libghostty-vt`/`libghostty-vt-static` (W4 packaging target).

### Static import graph is only an upper bound

A naive transitive `@import` closure from `src/lib_vt.zig` reaches 544 files (all-imports: 570), including `apprt/`, `font/` and `renderer/`. Example path: `lib_vt.zig -> terminal/main.zig -> terminal/mouse.zig:84 -> build_config.zig -> apprt.zig -> App.zig`. Those branches are gated by comptime options (`app_runtime == .none` for vt; `terminal/build_options.zig` `.artifact = .lib`), so they are not compiled into vt. The test-stripped vt closure differs from the `main_c.zig` closure by only 3 files (`lib_vt.zig`, `lib/windows_dll.zig`, `os/wasm/log.zig`): both artifacts share almost all source, which is precisely why the upstream split is still in progress. Do not treat "reachable from lib_vt.zig" as "is in libghostty-vt"; treat the build.zig module root, `terminal/build_options.zig` gates and dist excludes as authoritative.

## 6. `upstream/test/` and `src/synthetic/` (W3 fuzzing/suites)

### `upstream/test/` (4026 files total, 4002 of them fuzz corpus, 24 non-corpus)

| Path | Files | Bytes / LOC (non-corpus) | Purpose for W3 |
|---|---:|---|---|
| `test/README.md` | 1 | 159 B / 4 LOC | "Anything related to testing Ghostty that doesn't fit within the standard Zig testing framework alongside the source." |
| `test/esctest/` | 4 | 13.2 KB total | **esctest conformance suite**, not vttest. `src/main.zig` (283 LOC) is a pty runner: feeds esctest output through `ghostty-vt.Terminal`, writes DECRQCRA/DA/cursor replies back; 80x25, `--expected-terminal=xterm --xterm-checksum=411 --xterm-reverse-wrap=411 --timeout=0.2`. `build.zig.zon` pins esctest2 commit `2798f12149a19c3295e9b4853ab2da4b2eff1b2b`. README documents known gaps (DECSTR unimplemented; resize tests fail) so compare tallies, not just pass/fail. |
| `test/abi/` | 5 | ~493 KB / 5494 LOC | ABI regression: `baseline.abi` (459,869 B), `baseline.txt`, `check.sh` (libabigail), `libghostty-vt.suppr`, `README.md`. Pairs with `src/terminal/c/abi/*.json` manifests and `zig build test-lib-vt-abi`. |
| `test/fuzz-libghostty/` | 4011 | see below | AFL++ harnesses for the vt library. |
| `test/clipboard-multipart.py` | 1 | 5.4 KB / 158 LOC | OSC 52 multipart clipboard helper. |
| `test/ucs-detect.sh` | 1 | 1.3 KB / 10 LOC | Terminal UCS detection helper. |
| `test/wasm-alloc.mjs` | 1 | 5.0 KB / 136 LOC | Smoke test of low-level vt Wasm allocation helpers. |
| `test/windows/` | 2 | 2.6 KB / 88 LOC | Manual Windows DLL-CRT init regression (`test_dll_init.c`); out of scope on Linux. |

`test/fuzz-libghostty/` breakdown:

- 4 Zig harness sources: `src/fuzz_osc.zig` (OSC parser, first input byte selects BEL/ST/missing terminator; bump allocator), `src/fuzz_parser.zig` (VT parser byte-at-a-time), `src/fuzz_stream.zig` (full `Terminal` + read-only `Stream` handler, first byte chooses slice/SIMD vs scalar path, 64 MiB fixed allocator), `src/mem.zig` (deterministic fixed-buffer `FuzzAllocator`).
- `build.zig` / `build.zig.zon`, `README.md`, `AGENTS.md`, `replay-crashes.nu`, `corpus/sanitize-filenames.sh`.
- Corpus: **4002** files. `osc-initial` 20, `osc-cmin` 20, `parser-initial` 50, `parser-cmin` 616, `stream-initial` 24, `stream-cmin` 3271, plus `sanitize-filenames.sh`. `*-initial` are hand-written seeds; `*-cmin` are AFL-cmin minimized queues. These are ready-made differential-fuzz inputs for T-0300; copy them as data (no translation, keep attribution).
- There is no `vttest` directory at this pin; esctest is the conformance suite.

### `src/synthetic/` (14 files, 78,729 bytes, 2447 LOC, 28 test blocks) - A16 tooling for W3

| Path | Bytes | LOC | Blocks | Generator |
|---|---:|---:|---:|---|
| `upstream/src/synthetic/main.zig` | 994 | 26 | 1 | Package root, exports `cli`, `Generator`, `Bytes`, `Utf8`, `Kitty`, `Osc`; anonymous `refAllDecls` test. |
| `upstream/src/synthetic/Generator.zig` | 1462 | 42 | 0 | Generator abstraction (`interface`). |
| `upstream/src/synthetic/Bytes.zig` | 3506 | 119 | 1 | Raw byte stream generator. |
| `upstream/src/synthetic/Utf8.zig` | 10055 | 314 | 4 | UTF-8 generator (valid/invalid sequences). |
| `upstream/src/synthetic/Kitty.zig` | 2743 | 88 | 1 | Kitty graphics protocol data. |
| `upstream/src/synthetic/Osc.zig` | 12642 | 366 | 3 | OSC sequences. |
| `upstream/src/synthetic/cli.zig` | 3715 | 122 | 1 | CLI-oriented generators facade. |
| `upstream/src/synthetic/cli/Ascii.zig` | 3164 | 115 | 2 | ASCII output. |
| `upstream/src/synthetic/cli/Erase.zig` | 10962 | 297 | 4 | Erase sequences. |
| `upstream/src/synthetic/cli/Hyperlink.zig` | 4988 | 154 | 2 | Hyperlinks. |
| `upstream/src/synthetic/cli/Kitty.zig` | 1844 | 70 | 1 | Kitty subset. |
| `upstream/src/synthetic/cli/Osc.zig` | 2225 | 82 | 1 | OSC subset. |
| `upstream/src/synthetic/cli/Styled.zig` | 15998 | 503 | 5 | Styled text. |
| `upstream/src/synthetic/cli/Utf8.zig` | 4431 | 149 | 2 | UTF-8 for CLI. |

Upstream's own module doc says generators are for generating large batches of benchmark/fuzz data offline, not streaming in real time; port them into a `phantom-corpus` helper crate (or a `tools/` binary) and reuse their 28 tests as corpus-generation parity checks. `src/benchmark/` (22 files, 5168 LOC, 29 block tests) is the other A16 test-bearing group; `src/build/` (287 files) has build helpers that become cargo/build.rs equivalents and are not 1:1 test candidates.

## 7. Appendix: reproducibility

Run from `/home/hakergeniusz/Projects/libphantom`:

```sh
# inventory (one row per file: area, path, bytes, LOC, raw hits, named, anon, ident, blocks)
nice -n 19 ionice -c 3 bash /tmp/ai-agent/area_inventory.sh
# import edges (all / test-stripped) and vt/main/main_c closures
nice -n 19 ionice -c 3 bash /tmp/ai-agent/area_imports.sh
nice -n 19 ionice -c 3 bash /tmp/ai-agent/imports_notest.sh
nice -n 19 ionice -c 3 bash /tmp/ai-agent/reachability.sh
# markdown tables for this document
nice -n 19 ionice -c 3 bash /tmp/ai-agent/gen_inventory_md.sh
```

Core one-liners (baseline-compatible):

```sh
git -C upstream rev-parse HEAD
fd -t f . upstream/src | wc -l                       # 1047
rg -c 'test "' upstream/src | awk -F: '{s+=$2} END{print s}'   # 4778 (baseline)
rg -c '^[[:space:]]*test[[:space:]]+"' upstream/src | awk -F: '{s+=$2} END{print s}'   # 4764
rg -c '^[[:space:]]*test[[:space:]]*\{' upstream/src | awk -F: '{s+=$2} END{print s}'   # 85
rg -c '^[[:space:]]*test[[:space:]]+[_[:alnum:]]+[[:space:]]*\{' upstream/src | awk -F: '{s+=$2} END{print s}' # 68
```

### File-to-area assignment rules (so the map is reproducible without the scratch scripts)

Each path under `upstream/src` is assigned by the first matching rule:

1. `src/terminal/**` or `src/lib_vt.zig` -> A1.
2. `src/simd/**` -> A2; `src/unicode/**` -> A3; `src/terminfo/**` -> A4.
3. `src/termio/**`, `src/termio.zig`, `src/pty.zig`, `src/pty.c` -> A5.
4. `src/config/**`, `src/config.zig` -> A6; `src/input/**`, `src/input.zig` -> A7.
5. `src/lib/**`, `src/App.zig`, `src/Surface.zig`, `src/Command.zig`, `src/surface_mouse.zig`, `src/main.zig`, `src/main_c.zig`, `src/main_ghostty.zig`, `src/main_wasm.zig` -> A8.
6. `src/font/**` -> A9; `src/renderer/**`, `src/renderer.zig` -> A10; `src/os/**` -> A11.
7. `src/cli/**`, `src/cli.zig`, `src/helpgen.zig` -> A12.
8. `src/datastruct/**`, `src/extra/**`, and root `crc32c.zig`, `fastmem.zig`, `fastprint.zig`, `file_type.zig`, `global.zig`, `math.zig`, `quirks.zig`, `quirks_memset.zig`, `tripwire.zig` -> A13.
9. `src/inspector/**` -> A14; `src/shell-integration/**` -> A15.
10. `src/crash/**`, `src/synthetic/**`, `src/benchmark/**`, `src/stb/**`, `src/build/**`, root `build_config.zig`, `main_bench.zig`, `main_gen.zig`, `main_build_data.zig` -> A16.
11. `src/apprt/**`, `src/apprt.zig` -> EXCLUDED.

The helper scripts live in `/tmp/ai-agent/` (ephemeral); the rules above plus the one-liners make every total reproducible from the pinned tree even if the scratch files disappear.

## 8. Status

Mapping complete. No source translation, no builds, no upstream modifications. Open items for the orchestrator are the A1 split card IDs (section 4), W2 ownership of `terminal/c/` ABI tests, and the decision on where `src/lib/` utility seams live (`phantom-util` vs `phantom-vt`) before T-0006 freezes the skeleton APIs.
