<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT). Upstream pin c4b980bff796ec248a395241593779c5bfa08a29. -->

# W5 execution report (queue-to-90% push)

Date: 2026-11-29. Branch `feat/libphantom-port`, upstream pin unchanged.
No push. Entry state: 2,515 / 4,828 (52.1%), gate 4,346. The second
structural-deviation ledger (28 A1 rows) was APPROVED by the user in the W5
kickoff; denominator and gate are unchanged.

## 1. Entry corrections and decisions

- `tasks/REPORT-W4.md` corrected to 4,034 authoritative rows in both places
  (commit `f5225a9`); verified `results.json` has 4,034 rows / 4,009 unique
  sha256 values.
- Second ledger recorded as user-approved 2026-11-29 (`e58bf52`); DECLINE was
  not taken, so no fallible-seam card was opened.
- W5 prompt and batch ownership: `tasks/PROMPT-W5.md` (`b14ec8d`).

## 2. Batch results

| Batch | Cards | Blocks closed | Evidence |
|---|---|---:|---|
| A | T-0192, T-0323..T-0326 | 16 | `notes/coverage/T-0192.md`, `T-0323.md`..`T-0326.md` |
| B | T-0193, T-0322 | 18 | `notes/coverage/T-0193.md`, `T-0322.md` |
| C | T-0194 | 50 | `notes/coverage/T-0194.md` |
| D | T-0195 | 5 | `notes/coverage/T-0195.md` |
| Orchestrator | reverse-index Kitty dirty | 0 | 1:1 test `reverse_index_at_top_marks_kitty_dirty`; minimal input `]\x1bM` now byte-identical |

**User override (2026-11-29):** the phase-end authoritative gate is also
parallelized. The sequential run was stopped by explicit user instruction and
the gate was rerun with `tools/full-core-fuzz-parallel.py --workers 4
--no-resume` over all 4,034 rows. No comparator, dump contract or tolerance
changed; the parallel driver was previously proved byte-identical to the
sequential harness on a 16-input sample.

Intermediate sweep 1: `notes/parity/w5-interim-1.md` - of the 1,828 previously
diff inputs, 31 now identical and 1,797 still diff; KITTY reasons fell
807 -> 767. The sweep used the approved parallel driver and is evidence only;
the phase-end gate must use the untouched sequential harness.

### Wave 2 (committed `cf749ee`)

| Batch | Cards | Blocks closed | Notes |
|---|---|---:|---|
| core/util/cli | T-0322, T-0195 | 22 | 3 new 1:1 bodies (2 DiskCache fail points, key-mods translation) + 19 re-verified existing bodies; 8 escalated |
| kitty/C | T-0194, T-0326 | 30 | 20 parser + 10 kitty rows; 69/69 `c::terminal` tests pass |
| vt | T-0192, T-0325 | 17 | STYLE_RUNS root cause: `fc_write_cell` read overwritten cell's style and `commit_pending_style` stamped the cursor cell; 12 + 5 blocks |

Wave-2 parity (approved parallel sweeps, rebuilt dumper): 1,797 -> 1,585 then
1,574 residual diff rows; STYLE_RUNS reasons 1,194 -> 955. All 28 approved
second-ledger rows stayed untouched; no waivers added.

The first authoritative gate exposed 11 STYLE_RUNS regressions from the new
OSC 8 body: `Screen::startHyperlink` stamped the cell under the cursor instead
of only recording the cursor's active link, and `endHyperlink` cleared an
existing cell. Fixed 1:1 against `Screen.zig:2794/2820` (commit `ea572ce`);
all 11 regressions verified fixed and 100/100 sampled closed inputs stayed
identical. The authoritative gate was rerun clean.

All closed blocks carry 1:1 upstream tests; no `#[ignore]`, no comparator or
dump-contract change, no waiver. Precise escalations for every remaining block
are in the per-card notes.

## 3. Coverage on the 4,828 denominator

| Layer | Entry W5 | Closed in W5 | After W5 | Percent |
|---|---:|---:|---:|---:|
| All in-scope | 2,515 | +158 (89 wave 1 + 69 wave 2) | 2,673 / 4,828 | 55.4% |

90% gate is 4,346, so **1,673 blocks remain**. This is not met. Every residual
block is precisely queued with a fresh one-line reason citing the exact Rust
structure in the per-card coverage notes; none is waived. The 28 approved
second-ledger rows are structural deviations, are not counted as ported, and
do not change the denominator.

## 4. Redefined-gate table

Authoritative phase-end run (user override made it parallel):
`tools/full-core-fuzz-parallel.py --workers 4 --no-resume --timeout 600`
over all inputs, output `/var/cache/zstd5/w5-final-parallel2/results.json`.
The driver was byte-identical to the untouched sequential harness on a
16-input equivalence sample and keeps per-path rows for duplicate shas.

| Metric | W4 authoritative | W5 authoritative | Delta |
|---|---:|---:|---:|
| Rows | 4,034 | 4,034 | 0 |
| Identical | 2,204 | 2,523 | +319 |
| Diff | 1,830 | 1,511 | -319 |
| Harness errors / timeouts | 0 | 0 | 0 |
| Rust `todo!()` panics | 0 | 0 | 0 |
| Regressions from identical | - | 0 | - |
| New diff rows | - | 0 | - |
| Unexplained diffs | 0 | 0 | 0 |

Reason histogram: CURSOR 1,001; GRID_CELLS 1,319; KITTY 768;
SCROLLBACK_LEN 552; STYLE_RUNS 919; WIDTH_RECORDS 125.
All 1,511 diff rows (1,510 unique sha256) map to checked-in attribution:
T-0322 894, T-0324 448, T-0323 163, T-0310-harness 5. No comparator,
dump record, reason bucket or tolerance was changed.

## 5. Guards

| Batch | Workspace | T-0300 | T-0302 | Examples |
|---|---|---|---|---|
| A | 2,569 / 0 / 49 | 251/251 | 35/35 | exit 0 |
| B | 2,610 / 0 / 49 | 251/251 | 35/35 | exit 0 |
| C | 2,632 / 0 / 49 | 251/251 | 35/35 | exit 0 |
| D | 2,610 / 0 / 49 | 251/251 | 35/35 | exit 0 |
| Wave 2 core | 2,679 / 0 / 46 | 251/251 | 35/35 | exit 0 |
| Wave 2 vt | 2,680 / 0 / 46 | 251/251 | 35/35 | exit 0 |
| Wave 2 kitty | 2,685 / 0 / 46 | 251/251 | 35/35 | exit 0 |
| Final combined state | 2,685 / 0 / 46 | 251/251 | 35/35 | exit 0 (all `CMP_*=0`) |

All guards used snapshot + global lock + `nice -n 19 ionice -c 3` + fallback
CARGO target dir; zcache-fs mount stayed MISSING and was never touched.

## 6. New deviation requests

**None proposed.** All remaining blocks are queued with fresh precise
escalations (cross-crate seams, host-gated CoreText/Metal/Oniguruma/native
PNG/shm, metadata-node and command-table seams) rather than new structural
deviation requests. The only approved structural deviations remain the 28
second-ledger rows approved by the user 2026-11-29. No request is self-approved.

## 7. Verdict / explicitly open

**Redefined gate: PASS.** Zero unexplained diffs, zero newly introduced
divergence, zero regressions, zero harness/todo errors; every residual diff
is attributed to a queued card or the oracle-limited class.

**90% coverage gate: NOT MET.** Coverage is 2,673 / 4,828 = 55.4%, which is
1,673 blocks below the 4,346 requirement. The remaining blocks are precisely
queued with fresh structure-citing reasons in `notes/coverage/T-0192.md`..
`T-0195.md` and `T-0322.md`..`T-0326.md`; none was waived, and the 28
approved second-ledger rows are not counted as ported. W5 therefore delivers
the parity gate and a large, honest reduction in residuals, but it does not
deliver the 90% target. No W6 work was started and nothing was pushed.

Still open: native font bindings, renderer image seams, GL pixel parity
beyond 15 frames, macOS/Metal/wasm, and the host-gated CoreText/Metal/
Oniguruma blocks.
