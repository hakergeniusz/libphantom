<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT). Upstream pin c4b980bff796ec248a395241593779c5bfa08a29. -->

# W2.5-RESUME execution report (REPORT-W25B)

Date: 2026-11-28. Branch `feat/libphantom-port`, upstream pin unchanged at
`c4b980bff796ec248a395241593779c5bfa08a29`. No push, no upload. W3-full was NOT
started; approval is requested at the end of this report.

## 1. Per-card status (resume order)

| Card | Scope | New upstream blocks | Evidence | Status |
|---|---|---:|---|---|
| T-0163c | Terminal 10000-11999 | 0 | pure test spec (63 blocks, 0 fn definitions); 63 fresh waivers; `cargo test -p phantom-vt` 1226 pass | done as audit |
| T-0163d | Terminal 12000-13999 | 0 | 72 blocks, 0 fn definitions; 72 fresh waivers; 1226 pass | done as audit |
| T-0163e | Terminal 14000-15999 | **82** | **82 / 82 ported 1:1**, 0 waivers, 1 upstream `SkipZigTest` ignore; 1321 pass / 0 fail | done, complete |
| T-0163f | Terminal 16000-17999 | 0 | 58 blocks, 0 fn definitions; 58 fresh waivers; 1226 pass | done as audit |
| T-0163g | Terminal 18000-20214 | 0 | 83 blocks, 0 fn definitions; 83 fresh waivers; 1226 pass | done as audit |
| T-0164 | Kitty graphics storage | **6** | Storage init/generation + `encode_error` bodies; 176 fresh waivers for seven missing seam types; 1331 pass / 0 fail | done, partial |
| T-0165 | C wrappers + io/sys | 0 | 30 / 164 already ported (9 terminal NULL + 11 io + 10 sys) re-verified; 137 fresh waivers for live-handle blocks; 1331 pass / 0 fail | done as audit + one fidelity fix |
| T-0169 | CLI action bodies | 0 (upstream files have 0 blocks) | `+show-config` / `+validate-config` bodies replaced; XDG path gap closed; 6 local parity checks; workspace 2048 pass | done, but byte-diff still failing (section 3) |
| T-0170 | OSC payload parsers | **11** | 1:1 OSC parser rewrite; 11 upstream blocks + 3 regressions; 251/251 differential inputs identical | done, complete |

Total new upstream blocks in this resume: **99** (82 + 11 + 6).

Nothing was faked: every unported block has a fresh one-line waiver in its
`notes/coverage/T-016X.md`; `#[ignore]` is used only for upstream `SkipZigTest`
or platform gates. No seam changes were made by body cards.

## 2. Coverage table

Denominators from `notes/coverage/README.md` (real upstream Zig test blocks).

| Layer | Before resume | New | After resume | Percent |
|---|---:|---:|---:|---:|
| A1 in-scope | 1,014 / 3,638 | +99 | **1,279 / 3,638** | **35.2%** |
| All in-scope | 2,040 / 4,846 | +99 | **2,139 / 4,846** | **44.1%** |

Acceptance ">= 90% of 4,846" is **NOT MET** (shortfall 2,707 blocks). Exact
reason: 2,510 of the remaining blocks need the unimplemented `Terminal::init`,
`TerminalHandler::vt`, print/plainString, scroll/resize and Screen/Page seam
bodies (T-0163c/d/f/g, T-0164, T-0165 audits cite exact block-by-block blockers).
A further ~197 are in CLI/input/config areas already documented in W1/W2 waivers.
This is a body-implementation deficit, not a test-writing one.

## 3. Acceptance criteria re-runs

| Criterion | Result | Evidence |
|---|---|---|
| Three examples run UNMODIFIED, exit 0 | **NOT MET**: `c-vt-hello`, `c-vt-cmake`, `c-vt-allocator` all exit **134** (SIGABRT) at `ghostty_terminal_new`, `phantom-capi/src/lib.rs:1868` `todo!()` | re-run 2026-11-28 with `LD_LIBRARY_PATH=/tmp/ai-agent/t0200/stage/lib`; stdout/stderr in `/tmp/ai-agent/t0200/*.re.*` |
| T-0302 CLI byte-identical | **NOT MET**: 1 / 6 cases byte-identical (`validate-empty`, now a genuine match); 5 explained diffs remain | `notes/coverage/T-0169.md`, `notes/parity/evidence/` |
| T-0300 zero unexplained diffs, no skips | **MET**: 251 / 251 inputs byte-identical, 0 unexplained diffs, 0 skips (all 33 previously skipped OSC shas now compare) | `notes/parity/diff-fuzz.md`, `notes/coverage/T-0170.md` |
| Coverage >= 90% | **NOT MET**: 44.1% (shortfall listed in section 2) | this report |
| Final `cargo test --workspace` + provenance audit | **MET** | snapshot `20261128T173022Z`, HEAD `d53b58e`, 0 uncommitted lines; exit 0, **2,153 passed / 49 ignored / 0 failed**; 0 of 402 Rust files lack SPDX |

T-0169's remaining CLI diffs have exact causes: A6 `Config.finalize` lacks five
environment-derived defaults; `formatter_file.rs` covers only 12 fields;
`load_reader` drops `Location::File { path, line }`; no `loadRecursiveFiles`
seam. Each is an A6 body/declaration change, not a CLI seam change.

## 4. Memory-gate timeline (formalized 3 GB gate)

- Start: `free -g` showed 3 GB available (gate exactly open). The external java
  process from REPORT-W25 had exited; no process was killed by us.
- Wave 1 (T-0163c/d, T-0169, T-0170) started at 3 GB; memory recovered to 4 GB.
- Wave 2 (T-0163e/f/g) plus wave 1: 4-5 GB available throughout.
- Final wave (T-0164/T-0165): 5-6 GB available; two subagent launches initially
  failed with a harness session-database error and were retried successfully.
- Every heavy command: `free -g` checked first, `tools/snapshot.sh`, then
  `flock -x tasks/build.lock -c 'CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target nice -n 19 ionice -c 3 cargo ...'`.
- Never touched swap, oomd/sysctl, display/session lifecycle; never killed any
  process; no GUI app on the host session.
- zcache-fs mount pre-flight stayed MISSING; fallback target dir used and
  `/mnt/bad-computer` was never probed, debugged or remounted.

## 5. W3-full readiness

Not ready. Blocking prerequisites: coverage 44.1% (<90%), three examples still
abort at `ghostty_terminal_new`, CLI byte-diff failing for 5 of 6 cases,
full-core differential fuzz and GL pixel parity not attempted, full benchmark
comparison not done. The implemented-surface differential fuzz is green
(251/251), which is the one W3 gate already satisfied.

Resume order for the next approved phase:
1. Body card for `Terminal::init/deinit/vtHandler/resize/plainString/fullReset`
   and `TerminalHandler::init/vt/resize` (the exact blockers from T-0165), then
   re-run the three examples to exit 0.
2. Body cards for the remaining T-0163c/d/f/g regions now that their fields are
   widened; then the 176 kitty-seam blocks (T-0164) and 137 live-handle C blocks.
3. A6 body cards for the five CLI diff causes (T-0169 follow-up), then re-run T-0302.
4. After 90% coverage and the three examples pass: W3-full cross-core differential
   fuzz, all-action CLI diffs, full bench comparison, GL pixel parity.

## 6. Explicitly not verified

- The three examples with exit 0 (still 134).
- 90% coverage gate (actual 44.1%).
- CLI byte-identical for `+show-config`/`+validate-config` (1/6 only).
- Remaining Terminal regions, kitty live graphics, live C terminal handles.
- Full-core screen-state fuzz (only the implemented subset is proven).
- All-action CLI parity, full benchmark comparison, GL pixel parity, macOS/Metal.
