<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT). Upstream pin c4b980bff796ec248a395241593779c5bfa08a29. -->

# W5 execution report (queue-to-90% push)

Date: 2026-11-29. Branch `feat/libphantom-port`, upstream pin unchanged.
No push. Entry state: 2,515 / 4,828 (52.1%), gate 4,346. The second
structural-deviation ledger (28 A1 rows) was APPROVED by the user in the W5
kickoff; denominator and gate are unchanged. Standing rules unchanged
(`nice -n 19 ionice -c 3`, memory gate, fallback CARGO target dir, zcache-fs
MISSING and never probed beyond the nacre subtree, no foreign-process kills).

## 1. Entry corrections and decisions

- `tasks/REPORT-W4.md` correction confirmed done: both "4,009" occurrences are
  now **4,034** (`f5225a9`); `results.json` has 4,034 rows / 4,009 unique
  sha256 values.
- Second ledger recorded as user-approved 2026-11-29 (`e58bf52`); DECLINE was
  not taken, so no fallible-seam card was opened.
- W5 prompt and batch ownership: `tasks/PROMPT-W5.md` (`b14ec8d`).
- User override: the phase-end gate was parallelized too (`dbfe130`); the
  sequential run was stopped by explicit instruction, not by a timeout or a
  foreign kill.

## 2. Batch results and coverage legs

Wave 1 (commits `8d3d09d`, `418d8d5`):

| Batch | Cards | Blocks closed | Evidence |
|---|---|---:|---|
| A | T-0192, T-0323..T-0326 | 16 | `notes/coverage/T-0192.md`, `T-0323.md`..`T-0326.md` |
| B | T-0193, T-0322 | 18 | `notes/coverage/T-0193.md`, `T-0322.md` |
| C | T-0194 | 50 | `notes/coverage/T-0194.md` |
| D | T-0195 | 5 | `notes/coverage/T-0195.md` |
| Orchestrator | reverse-index Kitty dirty | 0 | 1:1 test; minimal input `]\x1bM` byte-identical |

Wave 2 (commit `cf749ee`):

| Batch | Cards | Blocks closed | Notes |
|---|---|---:|---|
| core/util/cli | T-0322, T-0195 | 22 | 3 new 1:1 bodies + 19 re-verified existing bodies; 8 escalated |
| kitty/C | T-0194, T-0326 | 30 | 20 parser + 10 kitty rows; 69/69 `c::terminal` tests |
| vt | T-0192, T-0325 | 17 | STYLE_RUNS root cause: `fc_write_cell` read overwritten cell's style and `commit_pending_style` stamped the cursor cell |

### Blocks closed per card (B1 remainder and B2 cards)

| Card | Class | Wave 1 | Wave 2 | Total | Remaining queued rows |
|---|---|---:|---:|---:|---:|
| T-0192 | B1 vt | 1 | 12 | 13 | 528 |
| T-0193 | B1 screen/page | 18 | 0 | 18 | 705 |
| T-0194 | B1 kitty/C | 50 | 10 | 60 | 189 |
| T-0195 | B1 core/font/render | 5 | 0 | 5 | 592 |
| T-0322 | B2 non-terminal allocator | 0 | 22 | 22 | 8 |
| T-0323 | B2 terminal allocator | 0 | 0 | 0 | 38 |
| T-0324 | B2 semantic_failure | 13 | 0 | 13 | 24 |
| T-0325 | B2 DECRQSS | 2 | 5 | 7 | 20 |
| T-0326 | B2 parser | 0 | 20 | 20 | 28 |
| **Total** | | **89** | **69** | **158** | **2,132** |

B1 closed 96, B2 closed 62. The 28 APPROVED second-ledger rows are structural
deviations, are not counted as ported and are not reopened. The per-card
ledgers carry 2,132 remaining rows including legacy re-counts and approved
rows; the authoritative shortfall on the 4,828 denominator is 1,673 blocks.

### Parity closures per card (unique sha256 basis)

| Owning card | W4 diff shas | W5 diff shas | Closed |
|---|---:|---:|---:|
| T-0322 | 960 | 894 | 66 |
| T-0324 | 661 | 448 | 213 |
| T-0323 | 203 | 163 | 40 |
| T-0310-harness (oracle-limited) | 5 | 5 | 0 |
| **Total** | **1,829** | **1,510** | **319** |

The OSC 8 / `Screen::startHyperlink` correction (`ea572ce`) fixed 11 STYLE_RUNS
regressions introduced by wave 2 and closed a further 11 W4 STYLE_RUNS diffs;
the `fc_write_cell` pen fix closed the rest. No comparator, dump record,
reason bucket or tolerance was changed.

## 3. Coverage on the 4,828 denominator

| Layer | Entry W5 | Closed in W5 | After W5 | Percent |
|---|---:|---:|---:|---:|
| All in-scope | 2,515 | +158 (89 wave 1 + 69 wave 2) | 2,673 / 4,828 | 55.4% |

The W5 phase gate is **90% coverage = 4,346 / 4,828**, not the parity re-gate
alone. The gate is **NOT MET**: 1,673 blocks short. The precise remainder is
card-owned and listed in section 2 (T-0192 528, T-0193 705, T-0194 189,
T-0195 592, T-0322 8, T-0323 38, T-0324 24, T-0325 20, T-0326 28 ledger rows;
none waived), with fresh one-line reasons citing exact Rust structures in the
per-card notes. Host-gated CoreText/Metal/Oniguruma/native PNG/shm rows are
escalated, not silently skipped.

The regression check is **sha-based** (content-keyed), so the 25-row path bug
described in section 4 could not have affected it: sha-based regressions 0,
sha-based closures 319.

## 4. Redefined-gate table

The gate table is filled **only** from the clean rerun
`/var/cache/zstd5/w5-final-parallel2/results.json` (4,034 rows):

| Metric | W4 authoritative | W5 authoritative (parallel2) | Delta |
|---|---:|---:|---:|
| Rows | 4,034 | 4,034 | 0 |
| Identical | 2,204 | 2,523 | +319 |
| Diff | 1,830 | 1,511 | -319 |
| Diff rows (unique sha256) | 1,830 (1,829) | **1,511 (1,510)** | -319 (-319) |
| Harness errors / timeouts | 0 | 0 | 0 |
| Rust `todo!()` panics | 0 | 0 | 0 |
| Regressions from identical (sha-based) | - | 0 | - |
| New diff rows | - | 0 | - |
| Unexplained diffs | 0 | 0 | 0 |

Reason histogram: CURSOR 1,001; GRID_CELLS 1,319; KITTY 768; SCROLLBACK_LEN
552; STYLE_RUNS 919; WIDTH_RECORDS 125. Attribution is on **1,510 unique
sha256 values**: T-0322 894 + T-0324 448 + T-0323 163 + oracle-limited 5 =
1,510, accounting for **1,511 diff rows**. The extra row is the duplicate-sha
input `38783e44f2b157f68f562256d639f0973aca6333d81f3d7cfabd57d12f29d6fd`,
which occurs twice with the same bytes and both rows diff:
`upstream/test/fuzz-libghostty/corpus/osc-cmin/04-osc52-large-payload` and
`upstream/test/fuzz-libghostty/corpus/osc-initial/04-osc52-large-payload`.

### Evidence preservation, self-consistency and wrapper bug

- `/var/cache/zstd5/w5-final` (sequential) and `/var/cache/zstd5/w5-final-parallel`
  are preserved unchanged as lineage evidence. The gate table uses only `parallel2`.
- **parallel2 self-consistency:** comparing `w5-final-parallel` with
  `w5-final-parallel2` by sha256 gives **0 identical/diff flag changes** across
  all 4,034 inputs. The only differences are the **25 path fields** corrected
  by the row-key fix; no classification shifted.
- **Wrapper bug:** the first parallel run keyed result rows by sha only, so 25
  rows (23 shas: 24 identical, 1 diff) carried the duplicate counterpart's
  path; the counts were unaffected. Fixed in `7b3d9ee` by keying rows on
  `(label, path, sha)`. After the fix, a fresh 16-input sequential-vs-parallel
  comparison produced byte-identical `results.json` (`SEQ_CMP=0`,
  `/tmp/ai-agent/reproof-16.log`) in addition to the full-corpus agreement above.

### Run lineage and the 22-row delta

| Results dir | Driver | Results mtime (CET) | Source commit at snapshot | `phantom-full-dump` mtime (CET) | Summary |
|---|---|---|---|---|---|
| `w5-final` | sequential, untouched | 13:00:32 | `cf749ee` (pre-`ea572ce`) | rebuild superseded by 13:04:38 | 2,501 / 1,533; STYLE_RUNS 946 |
| `w5-final-parallel` | parallel, 4 workers | 13:48:10 | `7f1203a` (post-`ea572ce`, pre-row-key fix) | 13:04:38 | 2,523 / 1,511; STYLE_RUNS 919; 25 wrong-path rows |
| `w5-final-parallel2` | parallel, 4 workers, fixed row keys | 14:00:16 | `7b3d9ee` (tool-only fix, same binary) | 13:04:38 | 2,523 / 1,511; authoritative |

The exact pre-fix binary mtime is not preserved: the binary was rebuilt in
place at 13:04:38 CET after `ea572ce`; the snapshot HEADs and commit order are
the reliable lineage record. `w5-final` (sequential) to `w5-final-parallel2`
differ by **22 rows, all diff -> identical**: 11 were W4-identical rows that
became STYLE_RUNS diffs through the wave-2 hyperlink body (the regressions
fixed by `ea572ce`), and 11 were W4-diff STYLE_RUNS rows closed by the same
fix. **All 22 inputs contain OSC 8**, all 22 diffs are STYLE_RUNS-only, and
none is attributable to driver behavior; the driver change is supported by
runs sharing the `ea572ce` binary (`parallel` vs `parallel2`: full-corpus
4,034-row agreement, 0 classification changes), not merely by the 16-input
sample.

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

## 6. New deviation requests

**None proposed.** All remaining blocks are queued with fresh precise
escalations (cross-crate seams, host-gated CoreText/Metal/Oniguruma/native
PNG/shm, metadata-node and command-table seams) rather than new structural
deviation requests. The only approved structural deviations remain the 28
second-ledger rows approved by the user 2026-11-29. No request is self-approved.

## 7. Verdict / explicitly open

**Redefined gate: PASS.** Zero unexplained diffs, zero newly introduced
divergence, zero sha-based regressions, zero harness/todo errors; every
residual diff is attributed to a queued card or the oracle-limited class.

**90% coverage gate: NOT MET.** Coverage is 2,673 / 4,828 = 55.4%, which is
1,673 blocks below the 4,346 requirement. The remainder is precisely
card-owned (section 2) with no waivers. W5 delivers the parity gate and a
large, honest reduction in residuals, but not the 90% target. No W6 work was
started and nothing was pushed. Supervisor countersignature is required before
W5 is declared done.

Still open: native font bindings, renderer image seams, GL pixel parity
beyond 15 frames, macOS/Metal/wasm, and the host-gated CoreText/Metal/
Oniguruma blocks.
