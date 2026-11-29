<!-- SPDX-License-Identifier: MIT -->
<!-- Upstream pin c4b980bff796ec248a395241593779c5bfa08a29 -->

# W5 execution prompt (queue-to-90% push)

Date: 2026-11-29. Branch `feat/libphantom-port`. Upstream pin unchanged.
No push. Second structural-deviation ledger (28 A1 rows) APPROVED by the user
2026-11-29; denominator stays **4,828**, 90% gate **4,346**.

## Entry state

- Ported: 2,515 / 4,828 (52.1%). Shortfall to gate: **1,831 blocks**.
- Final W4 gate: 4,034 rows, 2,204 identical / 1,830 attributed diff / 0
  harness errors / 0 todo panics, 0 regressions.
- Residual diff owners: T-0322 960, T-0324 661, T-0323 203, oracle-limited 5.
- B1 remainder: T-0192 541, T-0193 723, T-0194 249, T-0195 602.
- B2 remainder: T-0322 30, T-0323 38, T-0324 37, T-0325 27, T-0326 48.

## Batches and exclusive file ownership

| Batch | Cards | Owned files |
|---|---|---|
| A | T-0192, T-0323, T-0324, T-0325, T-0326 | `port/phantom-vt/src/terminal*`, `stream*` |
| B | T-0193, T-0322 | `port/phantom-vt/src/screen*`, `page*` |
| C | T-0194 | `port/phantom-vt/src/kitty*`, `c*` |
| D | T-0195 | `port/phantom-core`, `phantom-font`, `phantom-render`, `phantom-termio` |

Agents do not commit; the orchestrator commits each settled batch. No file
outside the owned set may be edited by a batch.

## Rules (all batches)

Provenance SPDX MIT + pinned `Upstream:` + port date on new files; pin never
rebased; tests 1:1; seam-first (signature changes need an orchestrator card);
translation not redesign; no premature optimization; zcache-fs MISSING, fallback
`CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target`; `nice -n 19 ionice -c 3`;
`flock -x tasks/build.lock` + `tools/snapshot.sh` before authoritative runs;
fd/rg/trash/uv/bun; real timeouts; no GUI/host-session/display/logind/swap ops;
no push, no secrets. Memory gate: >=3 GB workspace/test, >=2 GB single-crate;
below that write code only. Never kill foreign processes.

## Guards after every batch

1. `cd port && cargo test --workspace` - floor 2,548 passed / 0 failed / 49 ignored.
2. `uv run --script tools/surface-fuzz.py` - 251/251 identical, 0 unexplained.
3. `bash tools/cli-all-actions.sh` - 35/35 PASS.
4. Three unmodified C examples - compile and run exit 0, sources byte-identical.

## Gate sequence

- Intermediate parity sweeps: `tools/full-core-fuzz-parallel.py` (APPROVED),
  distinct output dirs, `--timeout 600 --workers 4`, kept as evidence only.
- Phase-end authoritative gate: **USER OVERRIDE 2026-11-29** - the user
  explicitly made the phase-end gate parallel too. It now uses
  `tools/full-core-fuzz-parallel.py` with `--workers 4 --no-resume` over the
  full corpus, `--timeout 600`, rebuilt `phantom-full-dump`, snapshot + lock +
  nice/ionice. The comparator is still the untouched harness's own
  `reason_codes()`/classification logic; equivalence was proved byte-for-byte
  on a 16-input sample. The earlier sequential requirement is superseded.
- Redefined gate: zero unexplained diffs, zero newly introduced divergence,
  zero regressions; residual diffs must map to queued cards, approved
  deviations or oracle-limited classes.

## Deliverable

`tasks/REPORT-W5.md` with coverage on 4,828, the redefined-gate table, exact
batch counts, guard results, and any new deviation requests. New deviation
requests are PROPOSALS ONLY and are never self-approved.
