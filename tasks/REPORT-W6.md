<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT). Upstream pin c4b980bff796ec248a395241593779c5bfa08a29. -->

# W6 execution report (queue-to-90% push, continued)

Date: 2026-11-29. Countersigned W5 state: 2,673 / 4,828 = 55.4%; gate 4,346;
shortfall 1,673 card-owned blocks. No push. Standing rules: nice/ionice,
memory gate, fallback CARGO target dir, zcache-fs never probed, no foreign
kills, no waivers, no comparator/dump/tolerance changes.

## 1. Entry state

- `tasks/PROMPT-W6.md` seeded priority order and ownership (commit `dfa55db`).
- The 28 second-ledger rows remain APPROVED from W5 and are not reopened.
- Priority: T-0193 (705) and T-0195 (594 on the full 680-row owned ledger),
  then T-0192 (528), T-0194 (189), then B2 remainders (8/38/24/20/28). The
  W5 report's "592" for T-0195 was a 4-row basis mismatch; the full ledger
  basis in `notes/coverage/T-0195.md` is 680 owned, 86 ported, 594 remaining,
  reconciled explicitly in section 3.
- Citation shas in this report were re-verified with `git rev-parse --short`
  at citation time: HEAD `905e056`, W5 countersigned `3655ca4`, W6 prompt
  `dfa55db`, wave 1 `3ab6ed2`, wave 2 / gate snapshot `22772f0`.

## 2. Waves and blocks closed

Wave 1 (commit `3ab6ed2`), guards green after the batch (workspace 2,722
passed / 0 failed / 46 ignored, T-0300 251/251, T-0302 35/35, examples exit 0):

| Batch | Card | Blocks closed | Remaining after wave |
|---|---|---:|---:|
| screen/page | T-0193 | 35 | 670 |
| core/font/render | T-0195 | 1 | 596 (full 680-row ledger basis; see section 3) |
| **Total wave 1** | | **36** | |

Wave 2 (commit `22772f0`), guards green after each batch and combined:

| Batch | Cards | Blocks closed | Remaining after wave |
|---|---|---:|---:|
| vt | T-0192, T-0323/0324/0325 | 17 (B2 0) | T-0192 511; B2 38/24/20 |
| kitty/C | T-0194, T-0326 | 11 (T-0326 0) | T-0194 178; T-0326 28 |
| core/font/termio | T-0195, T-0322 | 7 | T-0195 594; T-0322 3 |
| **Total wave 2** | | **35** | |

W6 total: **71 blocks closed** (wave 1 36 + wave 2 35). All 1:1, no
`#[ignore]`, no waiver, no comparator/dump/tolerance change. The 28 approved
second-ledger rows were not reopened. Every escalated row has a fresh
one-line reason citing the exact Rust structure in the per-card notes.

## 3. Coverage on the 4,828 denominator

| Layer | Entry W6 | Closed in W6 | After W6 | Percent |
|---|---:|---:|---:|---:|
| All in-scope | 2,673 | +71 (36 wave 1 + 35 wave 2) | 2,744 / 4,828 | 56.8% |

Gate remains 4,346 (90%); shortfall is **1,602 blocks**. Per-card remainder
rows: T-0192 511, T-0193 670, T-0194 178, T-0195 594, T-0322 3, T-0323 38,
T-0324 24, T-0325 20, T-0326 28 (ledgers include legacy re-counts and
approved rows, so the authoritative shortfall is the 4,828-denominator number).
No row is waived; host-gated CoreText/Metal/Oniguruma/native PNG/shm rows are
precisely escalated.

### Counting basis per card (reconciliation)

| Card | Full owned ledger | W4 closed | W5 closed | W6 closed | Ported | Remaining | Note |
|---|---:|---:|---:|---:|---:|---:|---|
| T-0195 | 680 | 78 | 5 | 3 | 86 | 594 | W5 table's 592 is superseded; 680 - 86 = 594 |

For the other cards the per-card coverage notes are the source of truth for
their own ledger bases (for example T-0193 670, T-0192 511 and T-0194 178
remaining as reported by the wave agents); no cross-ledger arithmetic is
asserted here.

The per-card ledgers include legacy re-counted rows, so their remaining-row
sum is not identical to the 4,828-denominator shortfall; the authoritative
shortfall is 1,602 blocks on the approved denominator.

### Pace and feasibility

W6 closed **71 blocks against a 1,602-block shortfall** (4.4% of the gap) in
this phase. At this pace the 90% gate is not reachable by simply repeating W6
waves; the supervisor and user must decide between scaling up the wave capacity
and re-scoping the gate. No unilateral scope change or new deviation request
is made here.

## 4. Redefined-gate table

The gate table is filled from the authoritative parallel runs into **fresh**
`/var/cache/zstd5/w6-final*` dirs. The driver is the recorded authoritative
`tools/full-core-fuzz-parallel.py --workers 4 --no-resume --timeout 600`; no
comparator, dump record, reason bucket or tolerance was changed.

| Metric | W5 authoritative | W6 authoritative (`w6-final`) | Delta |
|---|---:|---:|---:|
| Rows | 4,034 | 4,034 | 0 |
| Identical | 2,523 | 2,590 | +67 |
| Diff | 1,511 | 1,444 | -67 |
| Diff rows (unique sha256) | 1,511 (1,510) | **1,444 (1,443)** | -67 (-67) |
| Harness errors / timeouts | 0 | 0 | 0 |
| Rust `todo!()` panics | 0 | 0 | 0 |
| Regressions from identical (sha-based) | - | 0 | - |
| New diff rows | - | 0 | - |
| Unexplained diffs | 0 | 0 | 0 |

Reason histogram: CURSOR 917; GRID_CELLS 1,244; KITTY 768; SCROLLBACK_LEN 552;
STYLE_RUNS 910; WIDTH_RECORDS 125. Attribution is on **1,443 unique sha256
values**: T-0322 852 + T-0324 423 + T-0323 163 + oracle-limited 5 = 1,443,
accounting for **1,444 diff rows**. The extra row is the duplicate-sha input
`38783e44f2b157f68f562256d639f0973aca6333d81f3d7cfabd57d12f29d6fd`, present
as both `upstream/test/fuzz-libghostty/corpus/osc-cmin/04-osc52-large-payload`
and `upstream/test/fuzz-libghostty/corpus/osc-initial/04-osc52-large-payload`.
The regression check is sha-based, so duplicate-path bookkeeping cannot affect
it: 0 regressions, 67 closures against W5.

### Standing audit: self-consistency, lineage, rows/shas

| Results dir | Snapshot (UTC) | HEAD at snapshot (`git rev-parse --short`) | `phantom-full-dump` mtime (CET) | Summary |
|---|---|---|---|---|
| `w6-final` | 20261129T141019Z | `22772f0` | 2026-11-29 15:01:21.557869610 | 2,590 / 1,444 |
| `w6-final-verify` | 20261129T142217Z | `905e056` | 2026-11-29 15:01:21.557869610 | 2,590 / 1,444 |

Both dirs used the same rebuilt binary and the same driver; the second is a
fresh full-corpus run with `--no-resume`, not a reload of the first. Citation
shas were re-verified with `git rev-parse --short` at citation time: HEAD at
the gate audit was `905e056` (each later documentation commit moves HEAD; read
`git rev-parse --short HEAD` again at countersign time), W5 countersigned
`3655ca4`, W6 prompt `dfa55db`, wave 1 `3ab6ed2`, wave 2 / first gate snapshot
`22772f0`. (A `22772f6` spelling seen in session messages was wrong; the real
commit is `22772f0`.)

**Self-consistency:** `w6-final` vs `w6-final-verify` agree on all 4,034 rows;
0 classification changes by `(sha, path)` and 0 by sha256. No path-only
drift was observed after the W5 row-key fix (`7b3d9ee`). Both dirs report
1,444 diff rows / 1,443 unique shas and 0 unattributed diffs.

## 5. Guards

| Batch | Workspace | T-0300 | T-0302 | Examples |
|---|---|---|---|---|
| Wave 1 T-0193 | 2,722 / 0 / 46 | 251/251 | 35/35 | exit 0 |
| Wave 2 T-0195/T-0322 | 2,749 / 0 / 46 | 251/251 | 35/35 | exit 0 |
| Wave 2 T-0194/T-0326 | 2,750 / 0 / 46 | 251/251 | 35/35 | exit 0 |
| Wave 2 T-0192/B2 | 2,752 / 0 / 46 | 251/251 | 35/35 | exit 0 |
| Final combined (central) | 2,752 / 0 / 46 | 251/251 | 35/35 | exit 0 |

All guards used snapshot + global lock + `nice -n 19 ionice -c 3` + fallback
CARGO target dir; zcache-fs was never probed. Transient sibling build failures
were waited out under the lock; no foreign process was killed.

## 6. New deviation requests

None proposed. Any structural request would be PROPOSAL ONLY, never self-approved.

## 7. Verdict / explicitly open

**Redefined parity gate: PASS.** Zero unexplained diffs, zero sha-based
regressions, zero newly introduced divergence, zero harness/todo errors; all
residual diffs are attributed to queued cards or the oracle-limited class.

**90% coverage gate: NOT MET.** Coverage is 2,744 / 4,828 = 56.8%, 1,602
blocks short of 4,346. W6 closed 71 blocks (4.4% of the shortfall); see the
pace-and-feasibility statement in section 3 for the scale-up vs re-scope
decision now owed by the supervisor and user. Remaining rows are card-owned
with fresh one-line reasons and no waivers. Nothing was pushed, no new
deviation was proposed or self-approved, and no W7 work was started.

STOP: awaiting supervisor countersignature before W6 is declared done.
