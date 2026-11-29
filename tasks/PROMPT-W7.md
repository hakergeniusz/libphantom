<!-- SPDX-License-Identifier: MIT -->
<!-- Upstream pin c4b980bff796ec248a395241593779c5bfa08a29 -->

# W7 execution prompt (scale-up wave: four agents per wave, three waves)

Date: 2026-11-29. Countersigned W6 state: parity 2,590 identical / 1,444 diff
/ 0 harness errors / 0 todo panics; coverage 2,744 / 4,828 = 56.8%; gate
4,346; shortfall 1,602 card-owned blocks. W6 pace 71 blocks/phase was judged
too slow. Supervisor ruling: target >= 300 blocks with **four parallel batch
agents per wave and three waves**. If unrealistic, report the real number with
reasons; never pad.

## Priority

Big three first: T-0193 (670), T-0195 (594), T-0192 (511), together 97% of
the gap. Then T-0194 (178) and B2 remainders (T-0322 3, T-0323 38, T-0324
24, T-0325 20, T-0326 28).

## Four fixed ownership lanes (one agent each, every wave)

| Lane | Cards | Exclusive files |
|---|---|---|
| A | T-0192, T-0323/0324/0325 | `port/phantom-vt/src/terminal*`, `stream*` + their notes |
| B | T-0193 | `port/phantom-vt/src/screen*`, `page*` + note |
| C | T-0194, T-0326 | `port/phantom-vt/src/kitty*`, `c*` + notes |
| D | T-0195, T-0322 | `port/phantom-core/**`, `phantom-font/**`, `phantom-render/**`, `phantom-termio/**`, `phantom-util/**`, `phantom-cli/**` + notes |

Agents never edit outside their lane, never commit or push. The orchestrator
commits after each wave. Each wave starts from the current per-card notes and
must close NEW blocks, not recount earlier ones.

## Rules

SPDX MIT + pinned `Upstream:` @ c4b980b + date on new files; pin read-only;
1:1 tests; seam-first; translation not redesign; no premature optimization;
zcache-fs NEVER probed; fallback `CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target`;
`/usr/bin/nice -n 19 /usr/bin/ionice -c 3`; `flock -x tasks/build.lock` +
`tools/snapshot.sh` before authoritative runs; fd/rg/trash/uv/bun; real
timeouts; no foreign-process kills; no GUI/display/logind/swap ops.
Memory gate: >=3 GB workspace/test, >=2 GB single-crate; below that write code
only. The 28 APPROVED second-ledger rows stay approved; host-gated
CoreText/Metal/Oniguruma/native PNG/shm rows stay escalated with fresh
one-line reasons. No waivers, no `#[ignore]`, no comparator/dump/tolerance
changes, no self-approved deviations.

## Guards after every batch

`cd port && cargo test --workspace` (floor 2,752 passed / 0 failed / 46
ignored), T-0300 251/251, T-0302 35/35, three unmodified examples exit 0.
Any regression is fixed 1:1 before the next wave (W5 `ea572ce` precedent).

## Parity re-gate

`tools/full-core-fuzz-parallel.py --workers 4 --no-resume --timeout 600` into
FRESH `/var/cache/zstd5/w7-final*` dirs plus a self-consistency second run.
W5/W6 four audit requirements are standing: self-consistency, rows AND unique
shas with duplicates named, lineage with `git rev-parse` shas and binary
mtimes, sha-based regression check, coverage leg with counting basis per card.

## Deliverable

`tasks/REPORT-W7.md`. STOP after saving; supervisor countersigns before W7 is
declared done.
