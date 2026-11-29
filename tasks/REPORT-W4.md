<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT). Upstream pin c4b980bff796ec248a395241593779c5bfa08a29. -->

# W4 execution report (decomposition-driven parity completion)

Date: 2026-11-29. Branch `feat/libphantom-port`, upstream pin unchanged at
`c4b980bff796ec248a395241593779c5bfa08a29`. No push, no upload. The option
"accept current parity" was rejected; every residual was decomposed and
attributed before work proceeded.

## 1. T-0320 residual decomposition

Source: `/var/cache/zstd5/t0310-results/results.json` (4,034 rows: 1,948
identical, 2,078 diff, 8 oracle timeouts). Checked-in evidence:
`notes/parity/t0310-decomposition.md`, `notes/parity/t0320-buckets.json`,
`notes/parity/t0310-residual-attribution.tsv` (2,088-row detailed attribution).

| Bucket | Diffs | Class | Owning card |
|---|---:|---|---|
| K record differs with NO graphics sequence | 731 | IMPLEMENTED-DIVERGENCE | T-0327 (fixed) |
| STYLE_RUNS / WIDTH_RECORDS | 483 | IMPLEMENTED-DIVERGENCE | T-0189 / T-0190 follow-ups |
| CURSOR only | 301 | BLOCKED-ON-QUEUED-FUNCTION | T-0192 (fixed root cause) |
| GRID_CELLS only | 290 | IMPLEMENTED-DIVERGENCE | T-0193 refined: 220 ST/DECALN (fixed by T-0192), 48 zero-width marks, 19 CSI/ED, 3 DCS/ST |
| K record WITH graphics sequences | 273 | BLOCKED-ON-QUEUED-FUNCTION | T-0194 (`graphics_exec`, fixed) |
| Oracle 60 s timeouts | 8 | ORACLE-LIMITED | re-run with 600 s: all 8 exited 0, harness-budget artifacts |

All 2,078 diffs attributed, no silent skips, no comparator leniency.

## 2. Per-card status

| Card | Status | Blocks closed | Evidence |
|---|---|---:|---|
| T-0320 | done | 0 | residual decomposition complete |
| T-0321 | done | 0 | B2 split into 5 queue cards + second ledger proposal |
| T-0192 | done | 1 | ST is a no-op, DECALN is `ESC # 8`, device attributes/HTS fixes; 411+42 residual rows routed here |
| T-0193 | done | 11 | SCREEN 53-byte + saved-cursor 23-byte snapshot codecs; GRID_CELLS re-routed |
| T-0194 | done | 25 | full `graphics_exec` dispatcher wired to `Screen.kitty_images`; 23 graphics_exec + 2 C blocks |
| T-0327 | done | 0 | initial `K` record fixed (field 7 = 34), 139 alternate-screen limit diffs closed |
| T-0195 | done | 78 | input `Set` trie + config keybind tables |
| T-0328 | done | 0 | fixed gate-fatal `setProtectedMode` `todo!()` panic (392 stale dumps); 1:1 test added |

B1 closed in W4: 115 of 2,220 queued (1 + 11 + 25 + 78). The remainder is
precisely queued in `notes/coverage/shortfall.md` v3; no B1 block was waived.

## 3. B2 decomposition / second ledger

B2's 208 blocks were split (T-0321) into 180 implementable blocks queued as
T-0322 (30), T-0323 (38), T-0324 (37), T-0325 (27), T-0326 (48), and 28
structurally deviating allocator-fault blocks proposed in
`notes/coverage/second-ledger.md` with one-line justifications and compensating
evidence. **The 28-item ledger is a PROPOSAL ONLY, awaiting user approval.**
Denominator remains 4,828; the 90% gate remains 4,346.

## 4. Final T-0310 re-gate (redefined steady-state gate)

_PENDING the final 4,034-input run with `--timeout 600`. Fill with identical /
diff / harness-error counts and zero-implemented-divergence verdict._

## 5. Regression guards

| Guard | Result |
|---|---|
| T-0300 surface fuzz | 251/251 identical, 0 unexplained |
| T-0302 all-action CLI | 35/35 PASS |
| Three unmodified examples | exit 0 / 0 / 0 |
| `cargo test --workspace` | exit 0, 2,548 passed / 49 ignored / 0 failed (post T-0328) |
| Provenance audit | 0 of 420 Rust files lack SPDX (7 original seam/scaffold files have no upstream counterpart) |

All commands used snapshot, `flock`, `nice -n 19 ionice -c 3` and the fallback
CARGO target dir; the zcache-fs mount was never probed or remounted.

## 6. Coverage on the 4,828 denominator

| Layer | Before W4 | New | After W4 | Percent |
|---|---:|---:|---:|---:|
| All in-scope | 2,400 | +115 (1 + 11 + 25 + 78) | 2,515 / 4,828 | 52.1% |

90% gate (4,346) still requires the bulk B1 queue to land; the current
shortfall is precise and card-owned, not waived.

## 7. W3-full acceptance verdict

_PENDING final re-gate: on zero implemented-behavior divergence and every
residual attributed to a queued card, approved deviation or oracle-limited
class, W3-full parity is accepted under the redefined gate._

## 8. Second-ledger proposal list (user approval requested)

See `notes/coverage/second-ledger.md`: 28 A1 allocator fault-injection blocks
(PageList, compress/Page, Screen, Tabstops, Terminal) where
`FailingAllocator.fail_index` has no Rust fail point because `Vec` growth is
infallible and `terminal::Allocator` is zero-sized. Approval converts them to
structural deviations; rejection converts them into a fallible-seam card. Not
self-approved.

## 9. Explicitly not verified

- Full-core zero-diff until the final re-gate completes.
- 90% coverage (actual 2,515 / 4,828 = 52.1%).
- The 28-item second ledger awaits user approval.
- Native font binding parity, GL pixel parity beyond 15 frames, macOS/Metal.
