<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT). Upstream pin c4b980bff796ec248a395241593779c5bfa08a29. -->

# W2.5 + W3-subset execution report

Date: 2026-11-28. Branch `feat/libphantom-port`. Upstream pin unchanged at
`c4b980bff796ec248a395241593779c5bfa08a29`. No push, no upload, no W3-full card
started. Stop gate respected: request W3-full approval after bodies land and
subset parity is green; neither condition is fully met (section 4).

## 1. Track BODIES: per-card status

| Card | Scope | Bodies / blocks | Coverage evidence | Status |
|---|---|---|---|---|
| T-0160 | PageList + Cell/page storage | 22 `todo!()` bodies filled; `layout.rs`, `pool.rs`, `compress.rs` added | 24 / 403 blocks (5.96%); 50-block denominator gap flagged; `cargo test -p phantom-vt` 1083 pass / 0 fail / 3 ignore | done, partial coverage |
| T-0167 | Orchestrator seam widening (page/storage) | Capacity metadata fields, Page/PageList/Pin pool internals, downstream literals | `cargo build --workspace` exit 0; 1099 pass / 0 fail | done |
| T-0161 | Screen bodies | `screen/body.rs` model + 9 real method bodies | 15 / 232 blocks; 217 fresh waivers; 1099 pass / 0 fail | done, partial coverage |
| T-0162 | Formatter bodies | `formatter.rs`, `formatter/model.rs`, `formatter/tests.rs` | **127 / 127 blocks**, 0 waivers; 1226 pass / 0 fail / 3 ignore; workspace green | done, complete |
| T-0163a | Terminal region 5136-7999 | audit only | 0 / 81; 81 fresh waivers; Terminal fields/methods absent at run time | done as audit, 0 blocks |
| T-0163b | Terminal region 8000-9999 | audit only | 0 / 72; 72 fresh waivers; slice is purely behavioral spec | done as audit, 0 blocks |
| T-0168 | Orchestrator seam widening (Terminal) | upstream-order fields, ~60 `todo!()` method declarations, PageList/Cell accessors | build + `phantom-vt` 1100 pass / 0 fail | done |
| T-0163c..g | Terminal regions 10000-20214 | not executed | exact reason: machine memory gate (1 GB available, external java process using ~5.7 GB) plus need for live Terminal bodies | blocked |
| T-0164 | Kitty graphics storage bodies | not executed | depends on remaining Terminal region bodies; memory gate | blocked |
| T-0165 | C terminal wrappers + C io/sys | not executed | depends on T-0163c and Terminal lifecycle; memory gate | blocked |

Nothing was faked: every unported block has a fresh one-line waiver in its
`notes/coverage/T-016X.md`, and `#[ignore]` was only used for upstream
`SkipZigTest`/platform gates.

## 2. Example runtime evidence

The three examples that previously aborted (`c-vt-hello`, `c-vt-cmake`,
`c-vt-allocator`) were NOT re-run with exit 0. `ghostty_terminal_new` is still a
documented `todo!()` deferral: T-0163a/T-0163b audited 153 blocks and found no
portable Terminal lifecycle body, and T-0168 added declarations only. The
acceptance condition "all three aborting examples RUN unmodified, exit 0" is
therefore **NOT MET**; exact reason: the Terminal state-machine bodies
(lifecycle, modes, scrollback, selection, resize/reflow) remain unimplemented.
Evidence from W2 remains valid: 5/5 examples compile unmodified; 2/5 run
(`c-vt-build-info`, `c-vt-encode-focus`).

## 3. Coverage table (authoritative denominators, `notes/coverage/README.md`)

| Layer | Before W2.5 | New in W2.5 | After W2.5 | Percent |
|---|---:|---:|---:|---:|
| A1 in-scope | 1,014 / 3,638 | +166 | **1,180 / 3,638** | **32.4%** |
| All in-scope | 1,874 / 4,846 | +166 | **2,040 / 4,846** | **42.1%** |

Acceptance ">= 90% of 4,846" is **NOT MET** (shortfall 2,806 blocks). Exact
reason: the 20,214-LOC Terminal state machine and the remaining Screen/Pin/
snapshot bodies are not portable as isolated test blocks; the body cards that
would supply them (T-0163c..g, T-0164, T-0165) are blocked by the machine memory
gate. Seam prerequisites (T-0167, T-0168) did land, so the work is resumable.

## 4. Track PARITY (W3 subset, on implemented surface)

| Card | Result | Evidence |
|---|---|---|
| T-0300 differential fuzz | 218 / 251 inputs byte-identical, **0 unexplained diffs**; 33 inputs skipped because OSC payload parsers are incomplete (listed by path + sha) | `notes/parity/diff-fuzz.md` |
| T-0301 corpus replay | 4,002 files / 11,089,515 bytes; parser 4002 pass, stream 4001 pass, OSC 4001 pass; **0 panics after T-0166**; full-terminal replay skipped for 4,001 seeds (`terminal.rs` bodies still `todo!()`) | `notes/parity/corpus-replay.md` |
| T-0302 CLI byte-diff | **FAIL by design**: 5 / 6 cases differ; causes are stubbed `show_config.rs`/`validate_config.rs` and A6 path handling; zero unexplained diffs | `notes/parity/cli-diff.md` |
| T-0303 criterion benches | 6 benches recorded (osc 151 ns, bytes 4.01 us, utf8 38.3 us, styled 22.0 us, LZ4 42.2/27.2 us); order-of-magnitude comparison only | `notes/parity/bench.md` |
| T-0304 offscreen GL smoke | PASS: OpenGL 4.3 core surfaceless under `xvfb-run -a`, Mesa llvmpipe, 5/5 upstream GLSL pipelines compiled and linked; no pixel-parity claim | `notes/parity/gl-smoke.md` |
| T-0166 orchestrator fix | CSI default-parameter off-by-one at `stream/engine.rs:168` fixed (`p.len() > idx`); 275 replay panics became 0; upstream AFL regression pattern cited | `tasks/cards/T-0166.md`, replay evidence appended |

All commands ran under `tasks/build.lock` with `nice -n 19 ionice -c 3` and the
fallback `CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target`; the zcache-fs
mount was MISSING throughout and was never debugged or remounted.
`tools/snapshot.sh` was used before authoritative test runs.

## 5. Housekeeping and infra

- Provenance: every new ported file has SPDX MIT + pinned `Upstream:` + 2026-11-28.
- Bookkeeping: `notes/coverage/README.md` denominators used in all reports.
- Native library pins from W2 remain in `/var/cache/zstd5/libphantom-libs/`.
- Final green authoritative tests: T-0162 ran `cargo test --workspace` exit 0
  (all crate result lines green) after snapshot `20261128T163137Z`; T-0168 ran
  `cargo test -p phantom-vt` 1100 pass / 0 fail. No further source edits were
  made after those runs except queue/report bookkeeping.
- **Machine memory gate:** after T-0162 an external `java` process occupied
  ~5.7 GB, leaving 1 GB available (<3 GB gate). No new heavy build was started;
  this is the exact reason T-0163c..g / T-0164 / T-0165 were not executed.

## 6. W3-full readiness

Not ready. Missing prerequisites: 42.1% coverage (gate 90%), three terminal
examples still abort, cross-core differential fuzz blocked on Terminal bodies,
CLI byte-diff failing for two stubbed actions, full benchmark comparison and GL
pixel parity not attempted. Do NOT start W3-full without the next approval.

Resume order when approved and memory is available:
1. T-0163c..g (Terminal regions against the now-widened seams).
2. T-0164 kitty graphics storage; T-0165 C terminal wrappers.
3. Re-run T-0200 example runtime for the three aborting embedders.
4. Re-run T-0300/T-0301 against the full core; then W3-full cross-core fuzz,
   all-action CLI byte-diff, full bench comparison and GL pixel parity.

## 7. Explicitly not verified

- The three aborting examples with exit 0 (not attempted after body work).
- 90% coverage gate (actual 42.1%).
- Terminal regions 10000-20214, kitty graphics storage, C terminal wrappers.
- Cross-core screen-state fuzz, all-action CLI parity, GL pixel parity,
  macOS/Metal paths, native HarfBuzz linkage.
- A final post-bookkeeping `cargo test --workspace` was not re-run because the
  1 GB memory gate forbids a heavy build; the last authoritative green run is
  cited in section 5.
