<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT). Upstream pin c4b980bff796ec248a395241593779c5bfa08a29. -->

# W7 scale-up report

Date: 2026-11-29. Countersigned W6 state: parity 2,590 identical / 1,444 diff
/ 0 harness errors / 0 todo panics; coverage 2,744 / 4,828 = 56.8%; gate
4,346; shortfall 1,602. Supervisor ruling: >= 300 blocks via four parallel
agents per wave, three waves. No push.

## 1. Entry and rules

- `tasks/PROMPT-W7.md` seeded ownership lanes A/B/C/D and the three-wave plan.
- 28 second-ledger rows remain APPROVED, not reopened; no new deviation is
  self-approved; no waivers, no comparator/dump/tolerance changes.
- Standing tool rules observed: /usr/bin/nice + /usr/bin/ionice, memory gate,
  fallback CARGO target dir, zcache-fs never probed, no foreign kills.

## 2. Waves and blocks closed

Wave 1 (commit `8d9ea19`), four parallel lanes, guards green after the batch:

| Lane | Cards | New blocks | Remaining after wave 1 |
|---|---|---:|---|
| A | T-0192, T-0324 | 22 (13 + 9) | T-0192 498; T-0324 15 |
| B | T-0193 | 60 | 614 |
| C | T-0194 | 10 | 168 (T-0326 28 unchanged) |
| D | T-0195 | 13 | 581 (T-0322 3 unchanged) |
| **Total wave 1** | | **105** | |

All blocks carry 1:1 upstream tests; no `#[ignore]`, waiver, or
comparator/dump/tolerance change. External file-mode churn was detected and
handled by setting local `core.fileMode false`; no content was reverted or
mass-chmodded.

Wave 2 (commit `548c3ea`), four lanes, guards green after the batch:

| Lane | Cards | New unique blocks | Ledger notes |
|---|---|---:|---|
| A | T-0192, T-0323/0324 | 16 | 17 ledger rows; upstream block 2735 re-counted in T-0323 and T-0324 |
| B | T-0193 | 19 | 6 continuation codecs + 13 Screen selection/dump/clear |
| C | T-0194, T-0326 | 5 | T-0194 2 + T-0326 3; the 3 C-effects rows counted only in T-0326 |
| D | T-0195 | 7 | font Collection/CodepointResolver/sprite bodies |
| **Total wave 2** | | **47** | |

Cumulative after wave 2: **152 unique blocks**. Each wave starts from the
current notes and closes NEW blocks; no recounting.

Wave 3 (commit `7929b04`), final wave, three lanes active and one idle:

| Lane | Cards | New unique blocks | Note |
|---|---|---:|---|
| A | T-0192 | 2 | unknown APC/OSC effect callbacks; 40 across W7 |
| B | T-0193 | 10 | 6 Screen + 4 PageList; 89 across W7 |
| C | T-0194, T-0326 | 0 | no wave-3 process or file change was present; not waited on or padded |
| D | T-0195 | 2 | Collection setSize + cursor sprite metric; 22 across W7 |
| **Total wave 3** | | **14** | |

**W7 total: 166 unique blocks** (105 + 47 + 14). The supervisor's >=300 target
was not met (55% of target). Reasons, taken from the agents' own ledgers:
remaining rows require bodies in other lanes' exclusive files (screen/page
state for T-0192, terminal cursor/selection seams for T-0193, tracked pins and
`WriteStop` for T-0194/T-0326), named allocator fault points, continuation and
C-wrapper seams, or are host-gated (CoreText/Metal/Oniguruma/native PNG/shm).
Lane D's remaining 126 owned rows are cross-crate, host-gated or need a shared
`Cargo.lock` native-binding change. No blocks were padded, waived or
self-approved to approach 300.

## 3. Coverage with counting basis per card

| Layer | Entry W7 | Closed in W7 | After W7 | Percent |
|---|---:|---:|---:|---:|
| All in-scope | 2,744 | +166 (105 + 47 + 14) | 2,910 / 4,828 | 60.3% |

Gate is 4,346; final shortfall is **1,436 blocks**.

| Card | Full owned ledger | W7 added | Remaining after W7 (agent ledger) | Counting basis |
|---|---:|---:|---:|---|
| T-0192 | 542 | 25 | 486 | entry basis 511 (countersigned W6) - 25 = 486; the earlier 499 implied an undocumented 524 entry basis |
| T-0193 | 756 | 89 | 581 | entry basis 670 (countersigned W6) - 89 = 581; the earlier 585 implied an undocumented 674 entry basis |
| T-0194 | 274 | 12 | 166 | C/kitty ledger; line C-effects rows counted once |
| T-0195 | 680 | 22 | 572 | full owned ledger; W5's 592 superseded |
| T-0322 | 30 | 0 | 3 | B2 ledger rows |
| T-0323 | 38 | 2 | 38 (ledger basis unchanged) | B2 ledger rows; block 2735 overlaps T-0324 |
| T-0324 | 37 | 14 | 10 | B2 ledger rows; W5 13 + W7 14 (one overlap) |
| T-0325 | 20 | 0 | 20 | B2 ledger rows |
| T-0326 | 28 | 3 | 25 | B2 ledger rows |

W7 unique total is 166 after subtracting the one overlapping block 2735
counted in both T-0323 and T-0324 ledgers. Countersign correction: the two
per-card remainders above now chain exactly from the W6 books (511 - 25 = 486,
670 - 89 = 581). The prior 499/585 figures implied an undocumented +13/+4
re-basis and are withdrawn. The denominator top-line (166 unique,
2,910 / 4,828) is unchanged and was independently verified.

Per-card ledgers include legacy re-counted rows, so their sum is not the
4,828-denominator shortfall; the authoritative shortfall is the denominator
number. Final coverage is filled after wave 3.

## 4. Redefined-gate table

Filled from the authoritative parallel runs into **fresh**
`/var/cache/zstd5/w7-final*` dirs with
`tools/full-core-fuzz-parallel.py --workers 4 --no-resume --timeout 600`.
No comparator, dump record, reason bucket or tolerance was changed.

| Metric | W6 authoritative | W7 authoritative (`w7-final`) | Delta |
|---|---:|---:|---:|
| Rows | 4,034 | 4,034 | 0 |
| Identical | 2,590 | 2,590 | 0 |
| Diff | 1,444 | 1,444 | 0 |
| Diff rows (unique sha256) | 1,444 (1,443) | **1,444 (1,443)** | 0 (0) |
| Harness errors / timeouts | 0 | 0 | 0 |
| Rust `todo!()` panics | 0 | 0 | 0 |
| Regressions from identical (sha-based) | - | 0 | - |
| New diff rows vs W6 | - | 0 | - |
| Unexplained diffs | 0 | 0 | 0 |

Reason histogram: CURSOR 917; GRID_CELLS 1,244; KITTY 768; SCROLLBACK_LEN
552; STYLE_RUNS 910; WIDTH_RECORDS 125. Attribution is on **1,443 unique
sha256 values**: T-0322 852 + T-0324 423 + T-0323 163 + oracle-limited 5 =
1,443, accounting for **1,444 diff rows**. The extra row is the duplicate-sha
input `38783e44f2b157f68f562256d639f0973aca6333d81f3d7cfabd57d12f29d6fd`,
occurring as both `osc-cmin/04-osc52-large-payload` and
`osc-initial/04-osc52-large-payload`. The regression check is sha-based, so
duplicate-path bookkeeping cannot affect it: 0 regressions, 0 closures against
W6.

The parity numbers are unchanged because W7's 166 blocks are codec, config,
effect and body ports whose upstream tests are not exercised by this
screen-state differential; no result was suppressed or reclassified.

### Standing audit: self-consistency, lineage, rows/shas

| Results dir | Snapshot (UTC) | HEAD at snapshot (`git rev-parse --short`) | `phantom-full-dump` mtime (CET) | Summary |
|---|---|---|---|---|
| `w7-final` | 20261129T162204Z | `7929b04` | 2026-11-29 17:22:04.579371442 | 2,590 / 1,444 |
| `w7-final-verify` | 20261129T163334Z | `0178924` | 2026-11-29 17:22:04.579371442 | 2,590 / 1,444 |

Both dirs used the same rebuilt binary; the second is a fresh full-corpus
`--no-resume` run. Citation shas were re-verified with `git rev-parse --short`
at citation time: HEAD `0178924`, W6 countersigned `7817dfe`, W7 prompt
`cb26ac6`, wave 1 `8d9ea19`, wave 2 `548c3ea`, wave 3 `7929b04`. A later
documentation commit moves HEAD; re-read `git rev-parse --short HEAD` at
countersign time.

**Self-consistency:** `w7-final` vs `w7-final-verify` agree on all 4,034 rows;
0 classification changes by `(sha, path)` and 0 by sha256. Both report 1,444
diff rows / 1,443 unique shas and 0 unattributed diffs.

## 5. Guards

| Batch | Workspace | T-0300 | T-0302 | Examples |
|---|---|---|---|---|
| Wave 1 A | 2,840 / 0 / 46 | 251/251 | 35/35 | exit 0 |
| Wave 1 B | 2,859 / 0 / 46 | 251/251 | 35/35 | exit 0 |
| Wave 1 C | 2,840 / 0 / 46 | 251/251 | 35/35 | exit 0 |
| Wave 1 D | 2,775 / 0 / 46 | 251/251 | 35/35 | exit 0 |
| Wave 2 A | 2,899 / 0 / 46 | 251/251 | 35/35 | exit 0 |
| Wave 2 B | 2,899 / 0 / 46 | 251/251 | 35/35 | exit 0 |
| Wave 2 C | 2,899 / 0 / 46 | 251/251 | 35/35 | exit 0 |
| Wave 2 D | 2,899 / 0 / 46 | 251/251 | 35/35 | exit 0 |
| Wave 3 A | 2,921 / 0 / 46 | 251/251 | 35/35 | exit 0 |
| Wave 3 B | 2,921 / 0 / 46 | 251/251 | 35/35 | exit 0 |
| Wave 3 C | no run (idle lane, 0 blocks) | - | - | - |
| Wave 3 D | 2,909 / 0 / 46 | 251/251 | 35/35 | exit 0 |
| Final combined (central) | 2,921 / 0 / 46 | 251/251 | 35/35 | exit 0 |

A late lane-A re-run failed on a sibling lane's in-flight `page.rs` error;
lane A documented it and did not retry-loop or kill foreign processes, and
its authoritative guard run was green. All runs used /usr/bin/nice +
/usr/bin/ionice, flock, snapshot and the fallback CARGO target dir.

## 6. New deviation requests

None proposed by this report; any structural item is a REQUEST only.

## 7. Verdict / feasibility

**Redefined parity gate: PASS.** Zero unexplained diffs, zero sha-based
regressions, zero newly introduced divergence, zero harness/todo errors; all
residual diffs are attributed to queued cards or the oracle-limited class.

**Supervisor 300-block target: NOT MET.** W7 closed 166 unique blocks, 55% of
target. Three waves with four lanes ran; lane C produced no wave-3 work. The
remaining rows are structurally blocked by other lanes' exclusive files,
named allocator fault points, continuation/C-wrapper seams, or are host-gated
(CoreText/Metal/Oniguruma/native PNG/shm). Lane D's remaining 126 owned rows
need cross-crate seams or a shared `Cargo.lock` native-binding change. No
blocks were padded, waived or self-approved.

**90% coverage gate: NOT MET.** Coverage is 2,910 / 4,828 = 60.3%, 1,436
blocks short of 4,346. Nothing was pushed, no new deviation was proposed, and
no W8 work was started.

STOP: awaiting supervisor countersignature before W7 is declared done.
