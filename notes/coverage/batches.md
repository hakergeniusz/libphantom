# Track B backfill batches (authoritative ranges)

Generated from `notes/area-map.md` section 2 at pin c4b980b. Denominators follow
`notes/coverage/README.md`. Each batch lists upstream files and their real test
block counts. Some blocks in these files were already ported in W1; the card's
job is to port the REMAINING blocks, using `notes/coverage/T-0100.md`,
`T-0101.md`, `T-0102.md` to identify them. A block skipped twice needs a FRESH
one-line waiver in the batch's coverage report.

## T-130 (parser) - 449 blocks / 14 files

| Upstream file | Test blocks |
|---|---:|
| `upstream/src/terminal/Parser.zig` | 26 |
| `upstream/src/terminal/UTF8Decoder.zig` | 3 |
| `upstream/src/terminal/ansi.zig` | 0 |
| `upstream/src/terminal/apc.zig` | 22 |
| `upstream/src/terminal/apc/glyph/AGENTS.md` | 0 |
| `upstream/src/terminal/kitty/clipboard_write.zig` | 21 |
| `upstream/src/terminal/modes.zig` | 20 |
| `upstream/src/terminal/osc/parsers/hierarchical_context.zig` | 20 |
| `upstream/src/terminal/osc/parsers/kitty_clipboard_protocol.zig` | 27 |
| `upstream/src/terminal/osc/parsers/semantic_prompt.zig` | 65 |
| `upstream/src/terminal/snapshot/testdata/continuation-csi-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/continuation-osc-v1.hex` | 0 |
| `upstream/src/terminal/stream.zig` | 95 |
| `upstream/src/terminal/stream_terminal.zig` | 150 |

## T-131 (parser) - 452 blocks / 44 files

| Upstream file | Test blocks |
|---|---:|
| `upstream/src/terminal/apc/glyph/Glossary.zig` | 11 |
| `upstream/src/terminal/apc/glyph/execute.zig` | 12 |
| `upstream/src/terminal/apc/glyph/request.zig` | 19 |
| `upstream/src/terminal/apc/glyph/response.zig` | 12 |
| `upstream/src/terminal/c/focus.zig` | 4 |
| `upstream/src/terminal/c/modes.zig` | 7 |
| `upstream/src/terminal/c/osc.zig` | 6 |
| `upstream/src/terminal/c/paste.zig` | 17 |
| `upstream/src/terminal/c/sgr.zig` | 3 |
| `upstream/src/terminal/charsets.zig` | 1 |
| `upstream/src/terminal/clipboard.zig` | 1 |
| `upstream/src/terminal/csi.zig` | 0 |
| `upstream/src/terminal/dcs.zig` | 10 |
| `upstream/src/terminal/device_attributes.zig` | 7 |
| `upstream/src/terminal/device_status.zig` | 4 |
| `upstream/src/terminal/focus.zig` | 2 |
| `upstream/src/terminal/kitty/clipboard.zig` | 1 |
| `upstream/src/terminal/kitty/clipboard_command.zig` | 19 |
| `upstream/src/terminal/kitty/clipboard_grants.zig` | 8 |
| `upstream/src/terminal/kitty/clipboard_response.zig` | 15 |
| `upstream/src/terminal/osc.zig` | 8 |
| `upstream/src/terminal/osc/parsers/change_window_icon.zig` | 1 |
| `upstream/src/terminal/osc/parsers/change_window_title.zig` | 7 |
| `upstream/src/terminal/osc/parsers/clipboard_operation.zig` | 5 |
| `upstream/src/terminal/osc/parsers/color.zig` | 13 |
| `upstream/src/terminal/osc/parsers/hyperlink.zig` | 8 |
| `upstream/src/terminal/osc/parsers/iterm2.zig` | 19 |
| `upstream/src/terminal/osc/parsers/kitty_color.zig` | 5 |
| `upstream/src/terminal/osc/parsers/kitty_desktop_notification.zig` | 58 |
| `upstream/src/terminal/osc/parsers/kitty_dnd_protocol.zig` | 5 |
| `upstream/src/terminal/osc/parsers/kitty_text_sizing.zig` | 9 |
| `upstream/src/terminal/osc/parsers/mouse_shape.zig` | 1 |
| `upstream/src/terminal/osc/parsers/osc9.zig` | 62 |
| `upstream/src/terminal/osc/parsers/program_status.zig` | 17 |
| `upstream/src/terminal/osc/parsers/report_pwd.zig` | 2 |
| `upstream/src/terminal/osc/parsers/rxvt_extension.zig` | 1 |
| `upstream/src/terminal/osc/parsers/unknown.zig` | 13 |
| `upstream/src/terminal/parse_table.zig` | 4 |
| `upstream/src/terminal/paste.zig` | 1 |
| `upstream/src/terminal/sgr.zig` | 31 |
| `upstream/src/terminal/snapshot/testdata/continuation-apc-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/continuation-dcs-v1.hex` | 0 |
| `upstream/src/terminal/stream_continuation.zig` | 11 |
| `upstream/src/terminal/xt_checksum.zig` | 12 |

## T-132 (screen) - 457 blocks / 16 files

| Upstream file | Test blocks |
|---|---:|
| `upstream/src/terminal/PageList.zig` | 317 |
| `upstream/src/terminal/highlight.zig` | 0 |
| `upstream/src/terminal/page.zig` | 67 |
| `upstream/src/terminal/render.zig` | 63 |
| `upstream/src/terminal/search/pagelist.zig` | 10 |
| `upstream/src/terminal/selection_codepoints.zig` | 0 |
| `upstream/src/terminal/snapshot/testdata/checkpoint-ready-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/continuation-ground-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/grid-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/hyperlink-implicit-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/kitty-history-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/kitty-placed-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/kitty-virtual-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/page-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/screen-saved-cursor-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/unknown-records-v1.hex` | 0 |

## T-133 (screen) - 412 blocks / 28 files

| Upstream file | Test blocks |
|---|---:|
| `upstream/src/terminal/Screen.zig` | 232 |
| `upstream/src/terminal/ScreenSet.zig` | 2 |
| `upstream/src/terminal/SelectionGesture.zig` | 36 |
| `upstream/src/terminal/StringMap.zig` | 3 |
| `upstream/src/terminal/c/color_scheme.zig` | 5 |
| `upstream/src/terminal/c/render.zig` | 63 |
| `upstream/src/terminal/c/size_report.zig` | 5 |
| `upstream/src/terminal/c/style.zig` | 3 |
| `upstream/src/terminal/compress.zig` | 1 |
| `upstream/src/terminal/fraction.zig` | 1 |
| `upstream/src/terminal/hyperlink.zig` | 0 |
| `upstream/src/terminal/kitty/color.zig` | 2 |
| `upstream/src/terminal/kitty/graphics_render.zig` | 0 |
| `upstream/src/terminal/search.zig` | 1 |
| `upstream/src/terminal/size.zig` | 5 |
| `upstream/src/terminal/size_report.zig` | 6 |
| `upstream/src/terminal/snapshot/checkpoint.zig` | 4 |
| `upstream/src/terminal/snapshot/testdata/complete-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/continuation-utf8-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/history-header-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/kitty-alternate-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/kitty-loading-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/kitty-relative-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/page-empty-record-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/record-page-header-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/style-v1.hex` | 0 |
| `upstream/src/terminal/style.zig` | 41 |
| `upstream/src/terminal/x11_color.zig` | 2 |

## T-134 (screen) - 371 blocks / 27 files

| Upstream file | Test blocks |
|---|---:|
| `upstream/src/terminal/Selection.zig` | 20 |
| `upstream/src/terminal/Tabstops.zig` | 7 |
| `upstream/src/terminal/bitmap_allocator.zig` | 25 |
| `upstream/src/terminal/c/color.zig` | 23 |
| `upstream/src/terminal/c/formatter.zig` | 17 |
| `upstream/src/terminal/c/search.zig` | 18 |
| `upstream/src/terminal/c/snapshot.zig` | 8 |
| `upstream/src/terminal/color.zig` | 29 |
| `upstream/src/terminal/formatter.zig` | 127 |
| `upstream/src/terminal/hash_map.zig` | 27 |
| `upstream/src/terminal/mem.zig` | 4 |
| `upstream/src/terminal/point.zig` | 0 |
| `upstream/src/terminal/ref_counted_set.zig` | 7 |
| `upstream/src/terminal/snapshot/hyperlink.zig` | 8 |
| `upstream/src/terminal/snapshot/page.zig` | 22 |
| `upstream/src/terminal/snapshot/snapshot.ksy` | 0 |
| `upstream/src/terminal/snapshot/snapshot.zig` | 22 |
| `upstream/src/terminal/snapshot/style.zig` | 7 |
| `upstream/src/terminal/snapshot/testdata/continuation-esc-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/envelope-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/hyperlink-explicit-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/kitty-animation-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/kitty-payload-in-history-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/kitty-source-rect-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/page-header-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/screen-header-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/terminal-header-v1.hex` | 0 |

## T-135 (terminal) - 406 blocks / 66 files

| Upstream file | Test blocks |
|---|---:|
| `upstream/src/lib_vt.zig` | 1 |
| `upstream/src/terminal/apc/glyph.zig` | 1 |
| `upstream/src/terminal/build_options.zig` | 2 |
| `upstream/src/terminal/c/abi/check.zig` | 9 |
| `upstream/src/terminal/c/abi/wasm32-freestanding.json` | 0 |
| `upstream/src/terminal/c/abi_test.zig` | 2 |
| `upstream/src/terminal/c/allocator.zig` | 6 |
| `upstream/src/terminal/c/cell.zig` | 8 |
| `upstream/src/terminal/c/ghostty-vt.map` | 0 |
| `upstream/src/terminal/c/grid_ref_tracked.zig` | 4 |
| `upstream/src/terminal/c/io.zig` | 11 |
| `upstream/src/terminal/c/key_encode.zig` | 7 |
| `upstream/src/terminal/c/key_event.zig` | 5 |
| `upstream/src/terminal/c/main.zig` | 7 |
| `upstream/src/terminal/c/mouse_encode.zig` | 10 |
| `upstream/src/terminal/c/mouse_event.zig` | 5 |
| `upstream/src/terminal/c/row.zig` | 6 |
| `upstream/src/terminal/c/selection_gesture.zig` | 19 |
| `upstream/src/terminal/c/sys.zig` | 10 |
| `upstream/src/terminal/c/types.schema.json` | 0 |
| `upstream/src/terminal/c/types.zig` | 11 |
| `upstream/src/terminal/c/unicode.zig` | 8 |
| `upstream/src/terminal/c/version_test.zig` | 3 |
| `upstream/src/terminal/compress/Page.zig` | 4 |
| `upstream/src/terminal/compress/lz4.zig` | 13 |
| `upstream/src/terminal/compress/lz4_differential.zig` | 2 |
| `upstream/src/terminal/cursor.zig` | 0 |
| `upstream/src/terminal/dnd.zig` | 1 |
| `upstream/src/terminal/kitty.zig` | 1 |
| `upstream/src/terminal/kitty/dnd.zig` | 1 |
| `upstream/src/terminal/kitty/dnd_command.zig` | 11 |
| `upstream/src/terminal/kitty/dnd_drop.zig` | 0 |
| `upstream/src/terminal/kitty/dnd_response.zig` | 6 |
| `upstream/src/terminal/kitty/dnd_test.zig` | 33 |
| `upstream/src/terminal/kitty/graphics.zig` | 1 |
| `upstream/src/terminal/kitty/graphics_animation.zig` | 1 |
| `upstream/src/terminal/kitty/graphics_pixel.zig` | 6 |
| `upstream/src/terminal/kitty/graphics_storage.zig` | 76 |
| `upstream/src/terminal/kitty/graphics_unicode.zig` | 6 |
| `upstream/src/terminal/kitty/key.zig` | 5 |
| `upstream/src/terminal/kitty/testdata/dog.png` | 0 |
| `upstream/src/terminal/kitty/testdata/image-rgb-none-20x15-2147483647-raw.data` | 0 |
| `upstream/src/terminal/kitty/windows.zig` | 6 |
| `upstream/src/terminal/lib.zig` | 1 |
| `upstream/src/terminal/main.zig` | 1 |
| `upstream/src/terminal/mouse.zig` | 3 |
| `upstream/src/terminal/osc/encoding.zig` | 1 |
| `upstream/src/terminal/osc/kitty_metadata.zig` | 2 |
| `upstream/src/terminal/osc/parsers.zig` | 1 |
| `upstream/src/terminal/res/rgb.txt` | 0 |
| `upstream/src/terminal/search/Thread.zig` | 1 |
| `upstream/src/terminal/search/active.zig` | 2 |
| `upstream/src/terminal/search/terminal.zig` | 7 |
| `upstream/src/terminal/search/viewport.zig` | 6 |
| `upstream/src/terminal/snapshot/continuation.zig` | 6 |
| `upstream/src/terminal/snapshot/envelope.zig` | 3 |
| `upstream/src/terminal/snapshot/grid.zig` | 13 |
| `upstream/src/terminal/snapshot/history.zig` | 5 |
| `upstream/src/terminal/snapshot/io.zig` | 1 |
| `upstream/src/terminal/snapshot/main.zig` | 1 |
| `upstream/src/terminal/snapshot/record.zig` | 11 |
| `upstream/src/terminal/snapshot/terminal.zig` | 12 |
| `upstream/src/terminal/snapshot/verify-kaitai.py` | 0 |
| `upstream/src/terminal/sys.zig` | 1 |
| `upstream/src/terminal/tmux.zig` | 1 |
| `upstream/src/terminal/tmux/viewer.zig` | 19 |

## T-136 (terminal) - 524 blocks / 10 files

| Upstream file | Test blocks |
|---|---:|
| `upstream/src/terminal/Terminal.zig` | 511 |
| `upstream/src/terminal/c/abi/aarch64-macos.json` | 0 |
| `upstream/src/terminal/c/abi/x86_64-linux-gnu.json` | 0 |
| `upstream/src/terminal/c/build_info.zig` | 13 |
| `upstream/src/terminal/c/result.zig` | 0 |
| `upstream/src/terminal/c/types-schema-verify.py` | 0 |
| `upstream/src/terminal/kitty/dnd_embed.zig` | 0 |
| `upstream/src/terminal/kitty/testdata/image-png-none-50x76-2147483647-raw.data` | 0 |
| `upstream/src/terminal/kitty/testdata/image-rgb-zlib_deflate-128x96-2147483647-raw.data` | 0 |
| `upstream/src/terminal/snapshot/AGENTS.md` | 0 |

## T-137 (terminal) - 567 blocks / 21 files

| Upstream file | Test blocks |
|---|---:|
| `upstream/src/terminal/c/AGENTS.md` | 0 |
| `upstream/src/terminal/c/abi/symbols.txt` | 0 |
| `upstream/src/terminal/c/grid_ref.zig` | 11 |
| `upstream/src/terminal/c/kitty_graphics.zig` | 45 |
| `upstream/src/terminal/c/selection.zig` | 0 |
| `upstream/src/terminal/c/terminal.zig` | 146 |
| `upstream/src/terminal/compress/AGENTS.md` | 0 |
| `upstream/src/terminal/kitty/dnd_state.zig` | 0 |
| `upstream/src/terminal/kitty/graphics_command.zig` | 38 |
| `upstream/src/terminal/kitty/graphics_exec.zig` | 68 |
| `upstream/src/terminal/kitty/graphics_image.zig` | 40 |
| `upstream/src/terminal/kitty/testdata/image-png-zlib_deflate-50x76-2147483647-raw.data` | 0 |
| `upstream/src/terminal/res/glitch.txt` | 0 |
| `upstream/src/terminal/search/screen.zig` | 24 |
| `upstream/src/terminal/search/sliding_window.zig` | 26 |
| `upstream/src/terminal/snapshot/fixture.zig` | 0 |
| `upstream/src/terminal/snapshot/kitty.zig` | 23 |
| `upstream/src/terminal/snapshot/screen.zig` | 23 |
| `upstream/src/terminal/tmux/control.zig` | 33 |
| `upstream/src/terminal/tmux/layout.zig` | 44 |
| `upstream/src/terminal/tmux/output.zig` | 46 |

## Backfill batch status (append-only row)

| Card | Batch | File blocks | Already ported in W1 | Newly ported | Re-waived (fresh reasons) | Cumulative A1 | Cargo `cargo test -p phantom-vt` | Status |
|---|---|---:|---:|---:|---:|---:|---|---|
| `T-132` | screen | 457 | 0 | 4 | 453 | 273/3638 (7.50%) | 331 passed; 6 failed (all sibling `kitty/dnd_command.rs`); 2 ignored; exit 101 | done 2026-11-28 (`notes/coverage/T-132.md`) |
| `T-130` | parser | 449 | 54 | 144 | 251 | 417/3638 (11.46%) incl. T-132's 4 parallel blocks (413/3638 = 11.35% without) | 490 passed; 2 failed (both in sibling `c/io.rs`, not edited here); 2 ignored; `stream::` filter 260 passed / 0 failed; exit 101 | done 2026-11-28 (`notes/coverage/T-130.md`) |
| `T-140` | parser (focused sub-batch of T-131) | 220 | 31 (`sgr.zig`) | 189 | 0 | 606/3638 (16.66%) incl. T-132's 4 parallel blocks (602/3638 = 16.55% without) | 727 passed; 0 failed; 3 ignored; exit 0 (transient sibling `screen/hash_map.rs` mid-edit errors on an earlier run, not edited here) | done 2026-11-28 (`notes/coverage/T-140.md`) |
| `T-143` | screen | 232 | 0 | 1 | 231 | 274/3638 (7.53%) | 503 passed; 0 failed; 2 ignored; new block filter 1 passed / 0 failed; exit 0 | done 2026-11-28 (`notes/coverage/T-143.md`) |
| `T-135` | terminal | 406 | 38 | 38 | 330 | 455/3638 (12.5%) = W1 269 + T-130 144 + T-132 4 + T-135 38 | 502 passed; 0 failed; 2 ignored (504 total); exit 0 | done 2026-11-28 (`notes/coverage/T-135.md`) |
| `T-141` | parser | 220 | 29 | 98 | 93 | 553/3638 (15.20%) = T-135 baseline 455 + T-141 98 | 866 passed; 0 failed; 3 ignored; exit 0 | done 2026-11-28 (`notes/coverage/T-141.md`) |
| `T-145` | screen | 220 | 54 | 27 | 139 | 301/3638 (8.27%) = W1 269 + T-132 4 + T-143 1 + T-145 27 (T-132/T-143 chain; parallel T-135 reports 455) | 727 passed; 0 failed; 3 ignored (730 total); exit 0 | done 2026-11-28 (`notes/coverage/T-145.md`) |
| `T-144` | screen (focused sub-batch of T-133) | 180 | 30 (verified in tree: 8 T-0101, 10 T-0102, 12 T-0118) | 41 (style.zig 38 + c/style.zig 3) | 109 (c/render 63, SelectionGesture 36, style Set 3, checkpoint 4, StringMap 3) | 315/3638 (8.66%) = W1 269 + T-132 4 + T-143 1 + T-144 41 (T-132/T-143 chain; parallel T-145 301, T-135 455) | 860 passed; 0 failed; 3 ignored (863 total); new-test filter 41 passed / 0 failed; exit 0 | done 2026-11-28 (`notes/coverage/T-144.md`) |
| `T-147` | terminal (focused sub-batch of T-136) | 511 | 0 (all 511 `Terminal.zig` blocks waived in T-0102; its 20 `terminal.rs` blocks are from other files) | 0 | 511 | 455/3638 (12.5%) unchanged = W1 269 + T-130 144 + T-132 4 + T-135 38 + 0 (terminal chain, same as T-135) | 793 passed; 3 failed (all sibling `stream/osc_program_status.rs`, not edited here); 3 ignored; exit 101 | done 2026-11-28 (`notes/coverage/T-147.md`) |
| `T-149` | terminal (focused sub-batch of T-137) | 214 | 0 | 9 | 205 | 464/3638 (12.75%) = W1 269 + T-130 144 + T-132 4 + T-135 38 + T-149 9 (T-135/T-149 chain; parallel T-140 reports 606, T-145 reports 301) | 727 passed; 0 failed; 3 ignored (730 total); new-module filter 9 passed / 0 failed; exit 0 | done 2026-11-28 (`notes/coverage/T-149.md`) |
| `T-150` | terminal (focused sub-batch of T-137) | 213 | 0 | 130 | 83 | 594/3638 (16.33%) = W1 269 + T-130 144 + T-132 4 + T-135 38 + T-149 9 + T-150 130 (T-135/T-149/T-150 chain; parallel T-140 reports 606, T-145 reports 301) | 996 passed; 0 failed; 3 ignored (999 total); new-module filters 91 + 46 passed / 0 failed; exit 0 | done 2026-11-28 (`notes/coverage/T-150.md`) |
| `T-146` | screen (focused sub-batch of T-134) | 151 | 7 (`Tabstops.zig`, ported in T-0101) | 23 (`snapshot/style.zig` 7 + `snapshot/hyperlink.zig` 7 + `snapshot/page.zig` Header 2 + `ref_counted_set.zig` 7) | 121 (c/color 23, snapshot/page 20, snapshot/snapshot 22, Selection 20, c/search 18, c/formatter 17, snapshot/hyperlink 1) | 297/3638 (8.16%) = W1 269 + T-132 4 + T-143 1 + T-146 23 (T-132/T-143 chain; parallel T-145 301, T-144 315, T-135 455) | 1060 passed; 0 failed; 3 ignored (1063 total); standalone pre-flight 93 passed / 0 failed; new-module filters list 23 tests; exit 0 | done 2026-11-28 (`notes/coverage/T-146.md`) |
| `T-151` | terminal (focused sub-batch of T-137) | 140 | 0 | 41 (tmux/control 33 + c/grid_ref 8) | 99 (search 50, snapshot 46, c/grid_ref live-handle 3, all fresh) | 635/3638 (17.45%) = W1 269 + T-130 144 + T-132 4 + T-135 38 + T-149 9 + T-150 130 + T-151 41 (T-135/T-149/T-150/T-151 chain; parallel T-140 reports 606, T-145 reports 301) | 1037 passed; 0 failed; 3 ignored (1040 total); new-module filters 33 + 8 passed / 0 failed; exit 0 (doc-tests needed TMPDIR override for a tmpfs quota error, no code change) | done 2026-11-28 (`notes/coverage/T-151.md`) |



## Split sub-batches (a 400-600 block batch did not fit one agent pass)
Observed 2026-11-28: T-132 (457 blocks) landed 4; T-130 (449) landed 144.
The following focused sub-batches are the authoritative ranges for the
remaining backfill work. Totals still partition A1 exactly.

### T-140 (sub-batch of T-131, parser) - 220 blocks

| `upstream/src/terminal/osc/parsers/osc9.zig` | 62 |
| `upstream/src/terminal/osc/parsers/kitty_desktop_notification.zig` | 58 |
| `upstream/src/terminal/sgr.zig` | 31 |
| `upstream/src/terminal/apc/glyph/request.zig` | 19 |
| `upstream/src/terminal/kitty/clipboard_command.zig` | 19 |
| `upstream/src/terminal/osc/parsers/iterm2.zig` | 19 |
| `upstream/src/terminal/apc/glyph/execute.zig` | 12 |
| `upstream/src/terminal/csi.zig` | 0 |

### T-141 (sub-batch of T-131, parser) - 220 blocks

| `upstream/src/terminal/c/paste.zig` | 17 |
| `upstream/src/terminal/osc/parsers/program_status.zig` | 17 |
| `upstream/src/terminal/kitty/clipboard_response.zig` | 15 |
| `upstream/src/terminal/osc/parsers/color.zig` | 13 |
| `upstream/src/terminal/osc/parsers/unknown.zig` | 13 |
| `upstream/src/terminal/apc/glyph/response.zig` | 12 |
| `upstream/src/terminal/xt_checksum.zig` | 12 |
| `upstream/src/terminal/apc/glyph/Glossary.zig` | 11 |
| `upstream/src/terminal/stream_continuation.zig` | 11 |
| `upstream/src/terminal/dcs.zig` | 10 |
| `upstream/src/terminal/osc/parsers/kitty_text_sizing.zig` | 9 |
| `upstream/src/terminal/kitty/clipboard_grants.zig` | 8 |
| `upstream/src/terminal/osc.zig` | 8 |
| `upstream/src/terminal/osc/parsers/hyperlink.zig` | 8 |
| `upstream/src/terminal/c/modes.zig` | 7 |
| `upstream/src/terminal/device_attributes.zig` | 7 |
| `upstream/src/terminal/osc/parsers/change_window_title.zig` | 7 |
| `upstream/src/terminal/c/osc.zig` | 6 |
| `upstream/src/terminal/osc/parsers/clipboard_operation.zig` | 5 |
| `upstream/src/terminal/osc/parsers/kitty_color.zig` | 5 |
| `upstream/src/terminal/osc/parsers/kitty_dnd_protocol.zig` | 5 |
| `upstream/src/terminal/c/focus.zig` | 4 |
| `upstream/src/terminal/device_status.zig` | 4 |
| `upstream/src/terminal/parse_table.zig` | 4 |
| `upstream/src/terminal/focus.zig` | 2 |
| `upstream/src/terminal/snapshot/testdata/continuation-apc-v1.hex` | 0 |

### T-142 (sub-batch of T-131, parser) - 12 blocks

| `upstream/src/terminal/c/sgr.zig` | 3 |
| `upstream/src/terminal/osc/parsers/report_pwd.zig` | 2 |
| `upstream/src/terminal/charsets.zig` | 1 |
| `upstream/src/terminal/clipboard.zig` | 1 |
| `upstream/src/terminal/kitty/clipboard.zig` | 1 |
| `upstream/src/terminal/osc/parsers/change_window_icon.zig` | 1 |
| `upstream/src/terminal/osc/parsers/mouse_shape.zig` | 1 |
| `upstream/src/terminal/osc/parsers/rxvt_extension.zig` | 1 |
| `upstream/src/terminal/paste.zig` | 1 |
| `upstream/src/terminal/snapshot/testdata/continuation-dcs-v1.hex` | 0 |

### T-143 (sub-batch of T-133, screen) - 232 blocks

| `upstream/src/terminal/Screen.zig` | 232 |
| `upstream/src/terminal/hyperlink.zig` | 0 |
| `upstream/src/terminal/snapshot/testdata/complete-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/history-header-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/kitty-loading-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/page-empty-record-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/style-v1.hex` | 0 |

### T-144 (sub-batch of T-133, screen) - 180 blocks

| `upstream/src/terminal/c/render.zig` | 63 |
| `upstream/src/terminal/style.zig` | 41 |
| `upstream/src/terminal/SelectionGesture.zig` | 36 |
| `upstream/src/terminal/size_report.zig` | 6 |
| `upstream/src/terminal/c/color_scheme.zig` | 5 |
| `upstream/src/terminal/c/size_report.zig` | 5 |
| `upstream/src/terminal/size.zig` | 5 |
| `upstream/src/terminal/snapshot/checkpoint.zig` | 4 |
| `upstream/src/terminal/StringMap.zig` | 3 |
| `upstream/src/terminal/c/style.zig` | 3 |
| `upstream/src/terminal/ScreenSet.zig` | 2 |
| `upstream/src/terminal/kitty/color.zig` | 2 |
| `upstream/src/terminal/x11_color.zig` | 2 |
| `upstream/src/terminal/compress.zig` | 1 |
| `upstream/src/terminal/fraction.zig` | 1 |
| `upstream/src/terminal/search.zig` | 1 |
| `upstream/src/terminal/kitty/graphics_render.zig` | 0 |
| `upstream/src/terminal/snapshot/testdata/continuation-utf8-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/kitty-alternate-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/kitty-relative-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/record-page-header-v1.hex` | 0 |

### T-145 (sub-batch of T-134, screen) - 220 blocks

| `upstream/src/terminal/formatter.zig` | 127 |
| `upstream/src/terminal/color.zig` | 29 |
| `upstream/src/terminal/hash_map.zig` | 27 |
| `upstream/src/terminal/bitmap_allocator.zig` | 25 |
| `upstream/src/terminal/c/snapshot.zig` | 8 |
| `upstream/src/terminal/mem.zig` | 4 |
| `upstream/src/terminal/point.zig` | 0 |
| `upstream/src/terminal/snapshot/testdata/continuation-esc-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/hyperlink-explicit-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/kitty-payload-in-history-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/page-header-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/terminal-header-v1.hex` | 0 |

### T-146 (sub-batch of T-134, screen) - 151 blocks

| `upstream/src/terminal/c/color.zig` | 23 |
| `upstream/src/terminal/snapshot/page.zig` | 22 |
| `upstream/src/terminal/snapshot/snapshot.zig` | 22 |
| `upstream/src/terminal/Selection.zig` | 20 |
| `upstream/src/terminal/c/search.zig` | 18 |
| `upstream/src/terminal/c/formatter.zig` | 17 |
| `upstream/src/terminal/snapshot/hyperlink.zig` | 8 |
| `upstream/src/terminal/Tabstops.zig` | 7 |
| `upstream/src/terminal/ref_counted_set.zig` | 7 |
| `upstream/src/terminal/snapshot/style.zig` | 7 |
| `upstream/src/terminal/snapshot/snapshot.ksy` | 0 |
| `upstream/src/terminal/snapshot/testdata/envelope-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/kitty-animation-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/kitty-source-rect-v1.hex` | 0 |
| `upstream/src/terminal/snapshot/testdata/screen-header-v1.hex` | 0 |

### T-147 (sub-batch of T-136, terminal) - 511 blocks

| `upstream/src/terminal/Terminal.zig` | 511 |
| `upstream/src/terminal/c/abi/aarch64-macos.json` | 0 |
| `upstream/src/terminal/c/result.zig` | 0 |
| `upstream/src/terminal/kitty/dnd_embed.zig` | 0 |
| `upstream/src/terminal/kitty/testdata/image-rgb-zlib_deflate-128x96-2147483647-raw.data` | 0 |

### T-148 (sub-batch of T-136, terminal) - 13 blocks

| `upstream/src/terminal/c/build_info.zig` | 13 |
| `upstream/src/terminal/c/abi/x86_64-linux-gnu.json` | 0 |
| `upstream/src/terminal/c/types-schema-verify.py` | 0 |
| `upstream/src/terminal/kitty/testdata/image-png-none-50x76-2147483647-raw.data` | 0 |
| `upstream/src/terminal/snapshot/AGENTS.md` | 0 |

### T-149 (sub-batch of T-137, terminal) - 214 blocks

| `upstream/src/terminal/c/terminal.zig` | 146 |
| `upstream/src/terminal/kitty/graphics_exec.zig` | 68 |
| `upstream/src/terminal/c/AGENTS.md` | 0 |
| `upstream/src/terminal/compress/AGENTS.md` | 0 |
| `upstream/src/terminal/res/glitch.txt` | 0 |

### T-150 (sub-batch of T-137, terminal) - 213 blocks

| `upstream/src/terminal/tmux/output.zig` | 46 |
| `upstream/src/terminal/c/kitty_graphics.zig` | 45 |
| `upstream/src/terminal/tmux/layout.zig` | 44 |
| `upstream/src/terminal/kitty/graphics_image.zig` | 40 |
| `upstream/src/terminal/kitty/graphics_command.zig` | 38 |
| `upstream/src/terminal/c/abi/symbols.txt` | 0 |
| `upstream/src/terminal/kitty/dnd_state.zig` | 0 |
| `upstream/src/terminal/snapshot/fixture.zig` | 0 |

### T-151 (sub-batch of T-137, terminal) - 140 blocks

| `upstream/src/terminal/tmux/control.zig` | 33 |
| `upstream/src/terminal/search/sliding_window.zig` | 26 |
| `upstream/src/terminal/search/screen.zig` | 24 |
| `upstream/src/terminal/snapshot/kitty.zig` | 23 |
| `upstream/src/terminal/snapshot/screen.zig` | 23 |
| `upstream/src/terminal/c/grid_ref.zig` | 11 |
| `upstream/src/terminal/c/selection.zig` | 0 |
| `upstream/src/terminal/kitty/testdata/image-png-zlib_deflate-50x76-2147483647-raw.data` | 0 |
