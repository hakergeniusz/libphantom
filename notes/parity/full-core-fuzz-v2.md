<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT). Upstream pin c4b980bff796ec248a395241593779c5bfa08a29. -->

# T-0310 full-core differential re-gate (2026-11-28)

Same harness/corpus/configuration as T-0305: 4,002 upstream fuzz seeds plus
32 synthetic stateful streams, 24x80, scrollback 100, `--mode auto`, strict
byte-for-byte comparator. Dump contract v2 adds a `K` Kitty record to BOTH
cores; no comparator leniency was introduced.

| Metric | T-0305 baseline | T-0310 re-gate |
|---|---:|---:|
| Identical | 90 | **1,948** |
| Diff | 2,682 | 2,078 |
| rust-todo-panic | 1,262 | **0** |
| harness-error | 0 | 8 |
| CURSOR | 2,669 | 1,008 |
| GRID_CELLS | 1,065 | 1,696 |
| KITTY | n/a (not observable) | 1,004 |
| SCROLLBACK_LEN | 168 | 545 |
| STYLE_RUNS | 640 | 1,188 |
| WIDTH_RECORDS | 22 | 126 |

The 8 harness-error rows are Zig oracle 60 s timeouts (`zig_rc=-1`,
`rust_rc=0`) on `parser-cmin` corpus files, e.g.
`id_000592,time_0,execs_0,orig_id_002481,...`; they are NOT Rust panics or
comparator faults. All 1,262 previously panicking inputs now exit 0.
Raw results, sha-keyed dump pairs and retained diffs:
`/var/cache/zstd5/t0310-results/results.json` and sibling `*.dump` files.

**Gate verdict: FAIL.** Residual diff reasons are dominated by GRID_CELLS,
STYLE_RUNS and the newly observable KITTY record; Kitty state is now visible
but `graphics_exec` does not yet execute APC commands against the wired
storage (T-0191 documented deferral). T-0188's row-granular history is correct
in isolation but interacts with remaining cursor-state divergence. No input
was silently skipped; every diff retains both dumps and a reason bucket.
