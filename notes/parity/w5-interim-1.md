<!-- SPDX-License-Identifier: MIT -->
<!-- Upstream pin c4b980bff796ec248a395241593779c5bfa08a29 -->

# W5 intermediate parity sweep 1 (approved parallel driver)

Date: 2026-11-29. Input: the 1,829 unique sha256 inputs that were `diff` in
`/var/cache/zstd5/t0320-final2/results.json` (1,830 rows, one duplicate sha),
replayed through the approved `tools/full-core-fuzz-parallel.py` with
`--workers 4 --timeout 600 --keep-diffs 150` after W5 wave 1 and the
reverse-index Kitty dirty fix. Output: `/var/cache/zstd5/w5-interim-1/results.json`.

| Metric | W4 authoritative | W5 sweep 1 |
|---|---:|---:|
| Inputs | 4,034 | 1,828 (diff subset only) |
| Identical | 2,204 | 31 |
| Diff | 1,830 | 1,797 |

Reason-bucket deltas (full-corpus histogram): CURSOR 1,014 -> 1,012,
GRID_CELLS 1,330 -> 1,328, KITTY 807 -> 767, SCROLLBACK_LEN 553 -> 551,
STYLE_RUNS 1,196 -> 1,194, WIDTH_RECORDS 125 -> 125.

The reverse-index fix (`fc_reverse_index` delegating to `fc_scroll_down`, with
the upstream `scrollDown` dirty stamp) accounts for the KITTY reduction; the
minimal corpus input `]\x1bM` is now byte-identical to the Zig oracle. All
other reason buckets remain attributed to their queued cards. This sweep is
intermediate evidence only; the phase-end authoritative gate must use the
untouched sequential harness.
