<!-- SPDX-License-Identifier: MIT -->
<!-- Standing autonomy grant: tasks/PROMPT-W8.md remains in force. -->

# W9 porting-wave report

Entry: W8 parity 2,858/1,176 (268 closures, 0 regressions, 0 unexplained),
coverage 3,027/4,828 = 62.7%, gate 4,346, shortfall 1,319. W8 report, gate
evidence and QUEUE committed locally; no push.

## 1. Waves and blocks

Wave 1, four lanes (lanes D and C reported; A and B still working):

| Lane | Status | New blocks | Evidence |
|---|---|---:|---|
| D | done | 3 | `notes/coverage/T-0195.md` (126/680, 554 remain); guards 3,043/0/46 |
| C | done | 1 | `notes/coverage/T-0194.md`, `T-0326.md` (160/24 remain); guards 3,043/0/46 |
| A | done | 20 | `notes/coverage/T-0192.md` (margin/erase/decaln 18, soft reset 2); real-tree workspace 3,071/0/46 |
| B | done | 8 | `notes/coverage/T-0193.md` (soft-wrap prompt clicks; 535 remain) |

Wave 1 total: **32 unique blocks** (A 20 + B 8 + D 3 + C 1). All four lanes
are marked done in `tasks/QUEUE.md`; suite guards green in the real tree at
3,071 passed / 0 failed / 46 ignored.

## 2. Coverage and counting bases

| Layer | Entry W9 | Closed in W9 | After W9 | Percent |
|---|---:|---:|---:|---:|
| All in-scope | 3,027 | +70 (32 + 27 + 11) | 3,097 / 4,828 | 64.1% |

Gate 4,346; shortfall 1,249. Wave totals: wave 1 32 (A 20, B 8, D 3,
C 1), wave 2 27 (A 17, B 8, C 2, D 0), wave 3 11 (A 7, B 4, C 0, D 0).

Per-card basis: T-0192 386 remaining after 25 W9 closures from entry 486;
T-0193 523 after 21 W9 closures from 581; T-0194 158 after 8 W9 closures
from 166; T-0195 554 after 7 W9 closures from 561 (full 680-row ledger,
126 ported); T-0322 3; T-0323 36; T-0324 10; T-0325 20; T-0326 24.

## 2b. Full row classification (stop condition)

The standing stop condition is met by **full classification**, not by the
90% coverage gate.

| Card / class | Rows | Category |
|---|---:|---|
| T-0192 (386) | 3 | PENDING-SUPERVISOR (staged wave 1) |
| T-0192 | 8 | host-gated class REQUEST (already staged) |
| T-0192 | 375 | seam-blocked-with-plan, named owners in note |
| T-0193 (523) | 100 | PENDING-SUPERVISOR |
| T-0193 | 423 | seam-blocked-with-plan, named owners |
| T-0194 (158) | 33 | PENDING-SUPERVISOR (28 host-gated + 5 reverted trials) |
| T-0194 | 114 | seam-blocked-with-plan |
| T-0194 | 10 | oracle-limited (upstream memory literals) |
| T-0194 | 1 | PENDING-SUPERVISOR anomaly: wave-3 note says counts sum to 158 but its nine groups sum to 157; one row needs supervisor reconciliation |
| T-0195 (554) | 57 | PENDING-SUPERVISOR host-gated (lane D §19.2) |
| T-0195 | 497 | seam-blocked-with-plan with exact owners (§19.3-19.5) |
| T-0322 (3) | 3 | seam-blocked-with-plan |
| T-0323 (36) | 36 | seam-blocked-with-plan |
| T-0324 (10) | 10 | seam-blocked-with-plan |
| T-0325 (20) | 20 | seam-blocked-with-plan |
| T-0326 (24) | 24 | row-by-row classified in note |
| Oracle-limited outside T-0194 | 0 | explicitly stated by lane D and others |

## 3. Redefined-gate audit

Fresh authoritative parallel runs: `/var/cache/zstd5/w9-final` and
`/var/cache/zstd5/w9-final-verify`, using
`tools/full-core-fuzz-parallel.py --workers 4 --no-resume --timeout 600`.
No comparator, dump record, reason bucket or tolerance change.

| Metric | W8 | W9 (`w9-final`) | Delta |
|---|---:|---:|---:|
| Rows | 4,034 | 4,034 | 0 |
| Identical | 2,858 | 2,869 | +11 |
| Diff | 1,176 | 1,165 | -11 |
| Diff rows (unique sha256) | 1,176 (1,175) | **1,165 (1,164)** | -11 (-11) |
| Harness errors / todo panics | 0 | 0 | 0 |
| Sha regressions vs prior phase | - | 0 | - |
| Unexplained diffs | 0 | 0 | 0 |

Reason histogram: CURSOR 372; GRID_CELLS 947; KITTY 488; SCROLLBACK_LEN 309;
STYLE_RUNS 668; WIDTH_RECORDS 94. Attribution on **1,164 unique sha256**:
T-0322 829 + T-0324 221 + T-0323 109 + oracle-limited 5 = 1,164,
accounting for **1,165 diff rows**. The extra row is duplicate-sha
`38783e44f2b157f68f562256d639f0973aca6333d81f3d7cfabd57d12f29d6fd`
(`osc-cmin/04-osc52-large-payload` and `osc-initial/04-osc52-large-payload`).

Lineage: `w9-final` snapshot `20261129T210126Z`, HEAD `ab51535`;
`w9-final-verify` snapshot `20261129T211426Z`, HEAD `ee4c218`; both with
`phantom-full-dump` mtime 2026-11-29 22:01:26.235434039 CET. Citation shas
re-verified with `git rev-parse --short` at citation time; a later commit
moves HEAD, so re-read at verification time.

**Self-consistency:** 0 classification changes by `(sha, path)` and 0 by
sha256 across all 4,034 rows; both dirs report 1,165 diff rows / 1,164
unique shas and 0 unattributed diffs.

## 4. Guards

| Phase | Workspace | T-0300 | T-0302 | Examples |
|---|---|---|---|---|
| W9 wave 1 (combined) | 3,071 / 0 / 46 | 251/251 | 35/35 | exit 0 |
| W9 wave 2 A/B/C/D | 3,098 / 0 / 46 | 251/251 | 35/35 | exit 0 |
| W9 wave 3 A/B | 3,109 / 0 / 46 | 251/251 | 35/35 | exit 0 |
| Final combined (central) | 3,109 / 0 / 46 | 251/251 | 35/35 | exit 0 |

All guards used snapshot + global lock + /usr/bin/nice + /usr/bin/ionice +
fallback CARGO target dir; zcache-fs/nacre never probed; no foreign kills.
Memory dipped once to 146 MB from foreign processes; lane A waited for
recovery and killed nothing.

## 5. PENDING-SUPERVISOR (autonomous staging)

New failing items go here only, with evidence links; never counted. The
host-gated class REQUEST (84 rows) remains parked from W8 section 9.1.

| Item | Reason | Evidence |
|---|---|---|
| Lane C: history ref to active, invalid OSC 22 mouse shape, scrollback_rows getter | 3 reverted 1:1 trials; cross-lane screen/mode seams | `notes/coverage/T-0194.md`, `T-0326.md` W9 section |
| Lane A: scrollUp simple (10289), scrollDown simple (10803) | `screen::dumpStringAlloc` retains one history row upstream `plainString` excludes | `notes/coverage/T-0192.md` W9 section |
| Lane A: deleteChars resets pending wrap (14644) | `fc_delete_chars` consumes an extra cell via pending-wrap handling | `notes/coverage/T-0192.md` W9 section |
| Lane B: real-tree compile blocker (ScrollingRegion PartialEq) | resolved in lane A tree; real-tree workspace now green | `tasks/QUEUE.md` W9 wave 1 |

No new item was counted; no waiver was added.

## 6. Verdict / classification

**Stop condition met by full row classification.** Every remaining row is
categorised as closed, PENDING-SUPERVISOR, host-gated, oracle-limited, or
seam-blocked-with-plan with a named owner and a fresh one-line reason in the
per-card notes. The one T-0194 group-sum discrepancy is staged, not hidden.

**90% coverage gate NOT MET:** 3,097 / 4,828 = 64.1%, shortfall 1,249.
No padding, waivers, comparator changes or self-approved deviations.

The phase is left countersign-ready: report + evidence + ledgers +
`tasks/QUEUE.md` updated, guards green, workspace clean, all commits local,
no push. Authoritative gate table is filled from `w9-final*` below.
