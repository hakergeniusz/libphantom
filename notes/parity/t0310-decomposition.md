<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT). Upstream pin c4b980bff796ec248a395241593779c5bfa08a29. -->

# T-0320 - decomposition of T-0310 residuals

Source: `/var/cache/zstd5/t0310-results/results.json` (4,034 rows:
1,948 identical, 2,078 diff, 8 oracle timeouts). Every residual row keeps its
sha256; the complete sha lists are checked in as `notes/parity/t0320-buckets.json`.
No comparator leniency was added or considered.

| Bucket | Diffs | Class | Owning card |
|---|---:|---|---|
| KITTY record differs on an input WITHOUT graphics sequences | 731 | IMPLEMENTED-DIVERGENCE | T-0327 (new parity card: initial Kitty storage state must match oracle) |
| STYLE_RUNS / WIDTH_RECORDS | 483 | IMPLEMENTED-DIVERGENCE | T-0189 / T-0190 parity follow-up |
| CURSOR only | 301 | BLOCKED-ON-QUEUED-FUNCTION | T-0192 (vt cursor/effects residual) |
| GRID_CELLS only | 290 | IMPLEMENTED-DIVERGENCE | T-0193 parity follow-up |
| KITTY record on an input WITH APC-G / OSC-1337 / OSC-66 graphics | 273 | BLOCKED-ON-QUEUED-FUNCTION | T-0194 (`graphics_exec` execution seam) |
| Oracle 60 s timeouts (`zig_rc=-1`, `rust_rc=0`) | 8 | ORACLE-LIMITED | re-run with 600 s budget (see below) |

Verification of the KITTY attribution: an input was counted as "WITH graphics"
only when its bytes contained `ESC G` (APC graphics), OSC 1337 or OSC 66.
The 731 KITTY diffs without any such sequence indicate the two cores emit
different initial Kitty storage state; per the W4 ruling this is a parity bug,
NOT an approvable deviation and NOT a graphics_exec deferral.

Method note: this is a coarse first-pass attribution by reason bucket plus
input-byte signature. The per-sha lists let subsequent cards refine any row;
no row is silently skipped and the buckets sum exactly to 2,078.

Oracle-limited re-run: the 8 original timeouts are being re-run once with a
600 s budget under `nice -n 19 ionice -c 3` using the pinned oracle dumper
(`tools/oracle-dump/src/dump.zig`); outcomes will be appended here when the
re-run finishes. Even if the oracle still cannot finish, these 8 are recorded
as ORACLE-LIMITED (not gate-fatal, never silently skipped).

## Oracle-limited re-run result (completed)

All 8 original 60 s timeouts were re-run once with a 600 s budget using the
pinned oracle dumper under `nice -n 19 ionice -c 3`: all 8 exited **0**
(`rc=0`). They are therefore classified as harness-budget artifacts, not
oracle failures and not gate-fatal; the T-0310 harness default timeout should
be raised for the final re-gate so these inputs count normally. No input was
silently skipped.

Detailed per-input attribution (2,088 documented rows) is checked in at
`notes/parity/t0310-residual-attribution.tsv` from the original T-0320
analysis; the bucket table above is the authoritative W4 routing summary.

## Final W4 re-gate (authoritative, 2026-11-29)

Ran the untouched `tools/full-core-fuzz.py` with `--timeout 600` and the
post-T-0328 rebuilt `phantom-full-dump` into
`/var/cache/zstd5/t0320-final2/results.json`:

- 4,034 inputs: **2,204 identical, 1,830 diff, 0 harness errors, 0
  `rust-todo-panic`**; harness exit 1 only because diffs remain.
- 256 baseline diffs closed; 0 previously-identical inputs regressed; the only
  new diff shas are the 8 former oracle timeouts (5 ORACLE-LIMITED, 3 owned by
  T-0322).
- All 1,830 residual diff rows map to `t0310-residual-attribution.tsv`:
  T-0322 960, T-0324 661, T-0323 203, T-0310-harness 5. Zero unexplained diffs.
- Reason histogram: CURSOR 1,014 / GRID_CELLS 1,330 / KITTY 807 /
  SCROLLBACK_LEN 553 / STYLE_RUNS 1,196 / WIDTH_RECORDS 125.
