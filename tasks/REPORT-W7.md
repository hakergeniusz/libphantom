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

## 3. Coverage with counting basis per card

| Layer | Entry W7 | Closed in W7 | After W7 | Percent |
|---|---:|---:|---:|---:|
| All in-scope | 2,744 | +105 wave 1 + 47 wave 2 (wave 3 pending) | 2,896 / 4,828 after wave 2 | 60.0% |

Gate is 4,346; shortfall after wave 2 is 1,450 blocks.

| Card | Full owned ledger | Ported after wave 1 | Remaining | Counting basis |
|---|---:|---:|---:|---|
| T-0192 | 542 | 44 | 498 | card ledger, W4/W5/W6/W7 waves |
| T-0193 | 756 | 142 | 614 | W6 section 3 basis (snapshot rows included) |
| T-0194 | 274 | 106 | 168 | C/kitty ledger |
| T-0195 | 680 | 99 | 581 | full owned ledger; W5's 592 superseded |
| T-0322 | 30 | 27 | 3 | B2 ledger rows |
| T-0323 | 38 | 0 | 38 | B2 ledger rows |
| T-0324 | 37 | 22 | 15 | B2 ledger rows (W5 13 + W7 9) |
| T-0325 | 20 | 0 | 20 | B2 ledger rows |
| T-0326 | 28 | 0 | 28 | B2 ledger rows |

Per-card ledgers include legacy re-counted rows, so their sum is not the
4,828-denominator shortfall; the authoritative shortfall is the denominator
number. Final coverage is filled after wave 3.

## 4. Redefined-gate table

_PENDING authoritative parallel gate into fresh w7-final* dirs._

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

A late lane-A re-run failed on a sibling lane's in-flight `page.rs` error;
lane A documented it and did not retry-loop or kill foreign processes, and
its authoritative guard run was green. All runs used /usr/bin/nice +
/usr/bin/ionice, flock, snapshot and the fallback CARGO target dir.

## 6. New deviation requests

None proposed by this report; any structural item is a REQUEST only.

## 7. Verdict / feasibility

_PENDING. STOP for supervisor countersignature._
