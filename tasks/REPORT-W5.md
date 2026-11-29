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

Intermediate sweep 1: `notes/parity/w5-interim-1.md` - of the 1,828 previously
diff inputs, 31 now identical and 1,797 still diff; KITTY reasons fell
807 -> 767. The sweep used the approved parallel driver and is evidence only;
the phase-end gate must use the untouched sequential harness.

All closed blocks carry 1:1 upstream tests; no `#[ignore]`, no comparator or
dump-contract change, no waiver. Precise escalations for every remaining block
are in the per-card notes.

## 3. Coverage on the 4,828 denominator

_PENDING final wave and authoritative gate._

## 4. Redefined-gate table

_PENDING authoritative sequential harness run._

## 5. Guards

| Batch | Workspace | T-0300 | T-0302 | Examples |
|---|---|---|---|---|
| A | 2,569 / 0 / 49 | 251/251 | 35/35 | exit 0 |
| B | 2,610 / 0 / 49 | 251/251 | 35/35 | exit 0 |
| C | 2,632 / 0 / 49 | 251/251 | 35/35 | exit 0 |
| D | 2,610 / 0 / 49 | 251/251 | 35/35 | exit 0 |

All guards used snapshot + global lock + `nice -n 19 ionice -c 3` + fallback
CARGO target dir; zcache-fs mount stayed MISSING and was never touched.

## 6. New deviation requests

_PENDING. Any new request is PROPOSAL ONLY and is never self-approved._

## 7. Verdict / explicitly open

_PENDING authoritative gate result._
