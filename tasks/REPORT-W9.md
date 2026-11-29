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

_PENDING._

## 3. Redefined-gate audit

_PENDING fresh w9-final* runs plus self-consistency second run._

## 4. Guards

_PENDING per-batch evidence._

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

_PENDING. Phase state must be countersign-ready: report + evidence + ledger +
queue + green guards + clean workspace._
