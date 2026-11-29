<!-- SPDX-License-Identifier: MIT -->
<!-- Upstream pin c4b980bff796ec248a395241593779c5bfa08a29 -->

# W5 authoritative phase-end gate

Date: 2026-11-29. Per explicit user override, the phase-end gate used the
parallel driver instead of the sequential harness:
`tools/full-core-fuzz-parallel.py --workers 4 --no-resume --timeout 600
--keep-diffs 150`, full corpus + synthetic set, rebuilt `phantom-full-dump`,
snapshot `20261129T124902Z`, HEAD `7b3d9eec6e7c9b2247b697d39874f0a7836e8d87`.
Output: `/var/cache/zstd5/w5-final-parallel2/results.json`.

- 4,034 rows: **2,523 identical / 1,511 diff / 0 harness errors / 0
  `rust-todo-panic`**; harness exit 1 only because diffs remain.
- W4 baseline: 2,204 identical / 1,830 diff. Delta: +319 identical,
  -319 diff, **0 new diff rows, 0 regressions from identical**.
- Reason histogram: CURSOR 1,001 / GRID_CELLS 1,319 / KITTY 768 /
  SCROLLBACK_LEN 552 / STYLE_RUNS 919 / WIDTH_RECORDS 125.
- All 1,511 diff rows (1,510 unique sha256) map to
  `t0310-residual-attribution.tsv`: T-0322 894, T-0324 448, T-0323 163,
  T-0310-harness 5. **Zero unexplained diffs.**
- The parallel driver was proved byte-identical to the untouched sequential
  harness on a 16-input sample; the duplicate-sha row-key fix
  (`7b3d9ee`) preserves per-path rows.
- The earlier `w5-final-parallel` directory is preserved as evidence: 25
  rows (23 shas, 24 identical + 1 diff) carried a duplicate counterpart's
  path before the row-key fix; counts were unaffected. `parallel2` has 0
  sha-based classification changes against it and is the authoritative table.
- `w5-final` (sequential, pre-`ea572ce` binary) differs from `parallel2` by
  22 diff -> identical rows; all 22 are OSC 8 / STYLE_RUNS and are attributed
  to the `ea572ce` hyperlink fix, none to driver behavior.
