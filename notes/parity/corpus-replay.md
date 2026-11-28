<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT). Upstream pin: c4b980bff796ec248a395241593779c5bfa08a29 -->
<!-- Analysis/evidence document, not ported source. -->

# T-0301 - replay of the upstream fuzz corpus against phantom-vt stream/OSC seams

Date: 2026-11-28. Upstream pin: `c4b980bff796ec248a395241593779c5bfa08a29`
(verified with `git -C upstream rev-parse HEAD`). Upstream tree stayed clean:
`git -C upstream status --short` printed nothing. Worktree HEAD during the
authoritative run: `a8c24b81810e9ede01ebcc2f8571480eb875ff27`.

## 1. Inventory and counting rule

`notes/area-map.md` section 6 calls the corpus "4002 files"; the exact
breakdown is 4001 fuzz seeds plus one non-seed helper script:

| Directory / file | Files | Classification |
|---|---:|---|
| `corpus/osc-initial` | 20 | seed |
| `corpus/osc-cmin` | 20 | seed |
| `corpus/parser-initial` | 50 | seed |
| `corpus/parser-cmin` | 616 | seed |
| `corpus/stream-initial` | 24 | seed |
| `corpus/stream-cmin` | 3271 | seed |
| `corpus/sanitize-filenames.sh` | 1 | non-seed helper, replayed as data |

Total: **4002 files replayed** (4001 seeds + 1 helper), **11,089,515 seed
bytes**. One seed is zero length (`parser-initial/44-empty`); upstream's
`fuzz_stream` and `fuzz_osc` both return early on length 0, so its stream/OSC
layers are `SKIP-empty-input` and its terminal layer is `NOT-REACHED`.
No upstream test block is in scope (0 real Zig `test` declarations in the
corpus), so the coverage denominator is 0; see `notes/coverage/T-0301.md`.

## 2. Harness (new file, no port seam changes)

`tools/replay-corpus/Cargo.toml` and `tools/replay-corpus/src/main.rs` are new
files: SPDX MIT, project copyright, upstream fuzz-harness provenance, port date
2026-11-28. They are a standalone cargo package (`[workspace]` in its own
manifest) with a path dependency on `port/phantom-vt`; no file under `port/`
was edited by this card.

Three layers mirror the pinned upstream fuzz targets byte for byte in their
input conventions:

1. `parser`: mirrors `test/fuzz-libghostty/src/fuzz_parser.zig`. Every byte,
   including the selector byte, goes through `phantom_vt::stream::Parser::next`.
2. `stream`: mirrors `src/fuzz_stream.zig`. Byte 0 selects the slice path
   (`& 1 == 0`, `Stream::write_slice`) or the scalar path (`& 1 == 1`,
   `Stream::next` per byte); bytes 1.. go into the stream. The handler is a
   counting `Handler` implementation (`KindCollector`) that never calls the
   unported `TerminalHandler`/`Screen` bodies. Our slice path is the D8 scalar
   implementation; no SIMD exists in the port yet.
3. `osc`: mirrors `src/fuzz_osc.zig`. Byte 0 % 3 selects BEL (`0x07`), ST
   (`0x9c`) or missing terminator; bytes 1.. go into
   `phantom_vt::stream::osc_parser::Parser::{next,end}`. The T-0118-owned
   `phantom_vt::osc::Parser` is a `todo!()` skeleton, so the implemented
   T-0100 capture state machine is used instead.

Determinism: no RNG; files are enumerated recursively and sorted by
corpus-relative path byte order. Each seed runs on a worker thread with a
10-second `recv_timeout`; panics are caught per layer with `catch_unwind` and
recorded as `PANIC:<message>` in TSV. Output: `summary.json` plus one
`results.tsv` row per file. Artifacts live outside the repo under
`/var/cache/zstd5/libphantom-replay/` and `/var/cache/zstd5/libphantom-replay-verify/`.

## 3. Exact commands and raw output

Cache pre-flight (mandatory; mount MISSING, fallback used, mount never debugged
or remounted):

```sh
$ free -g
               total        used        free      shared  buff/cache   available
Mem:              15          10           2           0           3           5
Swap:             31          12          19
$ mountpoint -q /mnt/bad-computer/rust-build-cache/libphantom && echo PRESENT || echo MISSING
ZCACHE-MOUNT: MISSING
```

Build (under the global lock, low priority, fallback target dir):

```sh
$ flock -x tasks/build.lock -c 'CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target nice -n 19 ionice -c 3 cargo build --manifest-path tools/replay-corpus/Cargo.toml --quiet'
BUILD_EXIT=0
```

Snapshots before authoritative runs:

```sh
$ bash tools/snapshot.sh /var/cache/zstd5/libphantom-snapshots/T-0301-final2-20261128T153909Z
SNAPSHOT=/var/cache/zstd5/libphantom-snapshots/T-0301-final2-20261128T153909Z
HEAD=a8c24b81810e9ede01ebcc2f8571480eb875ff27
UNCOMMITTED_LINES=0
```

Authoritative replay:

```sh
$ nice -n 19 ionice -c 3 /var/cache/zstd5/libphantom-target/debug/phantom-corpus-replay \
    --corpus upstream/test/fuzz-libghostty/corpus \
    --out-dir /var/cache/zstd5/libphantom-replay > /var/cache/zstd5/libphantom-replay/run.log 2>&1
EXIT=0
```

Raw output tail of `run.log` (progress lines omitted between 500 and 3500):

```text
progress 3500/4002 files
progress 4000/4002 files
REPLAY harness_version=1 pin=c4b980bff796ec248a395241593779c5bfa08a29
REPLAY total_files=4002 seed_files=4001 non_seed_files=1 bytes=11089515
REPLAY parser pass:4002 panic:0 timeout:0 skip:0 not_run:0
REPLAY stream pass:3726 panic:275 timeout:0 skip:1 not_run:0
REPLAY osc pass:4001 panic:0 timeout:0 skip:1 not_run:0
REPLAY terminal pass:0 panic:0 timeout:0 skip:4001 not_run:1
REPLAY osc_commands={"ChangeWindowTitle": 3, "ClipboardContents": 10, "ColorOperation": 4, "HyperlinkStart": 6, "ReportPwd": 1, "none": 3977}
REPLAY osc_dispatch_gap=20 osc_emit_mismatch=4
REPLAY skipped_by_blocker=4001 reasons={"T0102_TERMINALHANDLER_VT_TODO": 3707, "T0102_TERMINAL_INIT_VTSTREAM_TODO": 4001}
RESULTS_TSV=/var/cache/zstd5/libphantom-replay/results.tsv
SUMMARY_JSON=/var/cache/zstd5/libphantom-replay/summary.json
```

Determinism check (second identical invocation to `-verify` out-dir):

```sh
$ cmp /var/cache/zstd5/libphantom-replay/summary.json /var/cache/zstd5/libphantom-replay-verify/summary.json && echo SUMMARY_IDENTICAL
SUMMARY_IDENTICAL
$ cmp /var/cache/zstd5/libphantom-replay/results.tsv /var/cache/zstd5/libphantom-replay-verify/results.tsv && echo TSV_IDENTICAL
TSV_IDENTICAL
```

Workspace test (the card's literal command from the repo root is invalid:
there is no root manifest; the corrected command was used):

```text
$ flock -x tasks/build.lock -c 'CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target nice -n 19 ionice -c 3 cargo test --workspace'
error: could not find `Cargo.toml` in `/home/hakergeniusz/Projects/libphantom` or any parent directory

$ flock -x tasks/build.lock -c 'CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target nice -n 19 ionice -c 3 cargo test --manifest-path port/Cargo.toml --workspace'
CARGO_TEST_EXIT=0
$ awk '/^test result: ok\./ {...}' /tmp/ai-agent/opencode/replay-cargo-test3.log
passed=1876 failed=0 ignored=48
```

## 4. Totals

| Layer | Files in scope | PASS | PANIC (crash) | TIMEOUT | SKIP | NOT-RUN |
|---|---:|---:|---:|---:|---:|---:|
| parser | 4002 | 4002 | 0 | 0 | 0 | 0 |
| stream | 4002 | 3726 | 275 | 0 | 1 (empty) | 0 |
| OSC | 4002 | 4001 | 0 | 0 | 1 (empty) | 0 |
| terminal/screen | 4002 | 0 | 0 | 0 | 4001 SKIPPED-BY-BLOCKER | 1 (empty) |

Action-kind histogram (top 10 of the full histogram in `summary.json`):
`Print` 2,645,848; `Bell` 26,160; `ApcPut` 23,240; `InvokeCharset` 17,560;
`DcsPut` 17,503; `Linefeed` 11,959; `CarriageReturn` 6,876;
`HorizontalTab` 4,364; `CursorDown` 3,991; `ApcStart` 3,650.

## 5. Crashes: 275 stream-layer panics, one root cause

All 275 panics have the identical message
`index out of bounds: the len is 1 but the index is 1`; 273 are from
`stream-cmin`, 2 from `parser-cmin`. A one-seed reproduction with
`REPLAY_PANIC_BACKTRACE=1 RUST_BACKTRACE=1` produced:

```text
thread '<unnamed>' panicked at /home/hakergeniusz/Projects/libphantom/port/phantom-vt/src/stream/engine.rs:168:65:
index out of bounds: the len is 1 but the index is 1
stack backtrace:
   5: <phantom_vt::stream::engine::Stream<phantom_corpus_replay::KindCollector>>::csi_dispatch::{closure#0}
   6: <phantom_vt::stream::engine::Stream<phantom_corpus_replay::KindCollector>>::csi_dispatch
   ...
```

Minimal reproducer (copied seed `stream-cmin/id_000962,src_000002,time_6647,execs_50390,op_havoc,rep_2,+cov`):

```text
00000000: 00 1b 5b 33 72 65 64 1b 5b 34 38 3b 32 3b 30 3b  ..[3red.[48;2;0;
00000010: 32 35 00 48 65 6c 6c 6f 6f 1b 5b 33 4c 1b 5b 40 5b  25.Heloo.[3L.[@[
00000020: 30 6d                                            0m
```

Byte 0 (`0x00`) selects the slice path; the next sequence is `ESC [ 3 r`
(DECSTBM with one parameter). In `port/phantom-vt/src/stream/engine.rs:167-169`
the helper `one(idx, default)` uses `n if n <= idx + 1 => p[idx]`, which indexes
`p[1]` when `p.len() == 1` and `idx == 1`. Upstream's default-substitution rule
needs `n > idx` (or an explicit `get(idx).unwrap_or(default)`). This is a real
port bug, not an upstream seed defect: the pinned Zig oracle exits 0 on this
seed and on two other panicking seeds:

```text
$ nice -n 19 ionice -c 3 /var/cache/zstd5/oracle-dump-out/bin/oracle-dump <seed> /dev/null 24 80 100 auto
warning(stream): invalid CUP command: ESC [  { 48, 2, 0, 25 } H
ORACLE_EXIT=0 seed=minimal-panic
ORACLE_EXIT=0 seed=id_000669,src_000000,time_240,execs_6022,op_havoc,rep_2
ORACLE_EXIT=0 seed=id_000433,time_0,execs_0,orig_id_002177,src_001846,time_619803,execs_34632038,op_havoc,rep_57
```

Fixing `engine.rs` is out of T-0301 scope (no `port/` edits); the exact line,
reproducer and count are the handoff to the owning stream card.

## 6. Non-crash behavioral gaps

- **OSC dispatch coverage (static code gap).**
  `port/phantom-vt/src/stream/engine.rs:251-261` maps only four `osc::Command`
  variants to `Action` (`ChangeWindowTitle`, `ReportPwd`, `HyperlinkEnd`,
  `MouseShape`). The remaining parsed commands (`ClipboardContents`,
  `ColorOperation`, `HyperlinkStart`, hierarchical context, program status,
  Kitty protocols, and all iTerm2/ConEmu variants) are silently dropped by the
  stream layer. This is visible in `summary.json` as `osc_commands` (e.g. 10
  `ClipboardContents`, 4 `ColorOperation`, 6 `HyperlinkStart`) versus
  `osc_dispatch_gap=20`.
- **`osc_emit_mismatch=4` is explained, not an unexplained differential.**
  The upstream OSC fuzz target feeds the whole payload directly into
  `osc.Parser` with no `ESC ]` framing, while the stream target runs the same
  bytes through the VT parser. Example `stream-cmin/id_001350,...` begins
  `32 3b 31 ...` (parsed as OSC prefix `2` by the OSC layer) and only later
  contains an unterminated `ESC ] 8;pe...`. The OSC layer can therefore report
  `ChangeWindowTitle`/`ReportPwd` where the stream layer legitimately emits no
  OSC action. Examples in `results.tsv` columns `osc_gap`/`osc_mismatch`.
- **No screen-state differential is possible yet.** `Terminal::init`
  (`terminal.rs:979`), `Terminal::vtStream` (`terminal.rs:985`) and
  `TerminalHandler::vt` (`stream.rs:414-416`) are still `todo!()`, and there is
  no Rust screen-dump core for `tools/diff-dump.py`. Byte-for-byte parity of
  grid state remains unverified.

## 7. SKIPPED-BY-BLOCKER ledger

4001 of 4002 files are `SKIPPED-BY-BLOCKER` for the terminal/screen layer;
the zero-length seed is `NOT-REACHED` because both upstream harnesses return
early. No skipped input was silently dropped: each appears in `results.tsv`
with its status and reason code.

| Reason code | Count | Exact reason |
|---|---:|---|
| `T0102_TERMINAL_INIT_VTSTREAM_TODO` | 4001 | Every non-empty seed would construct a full `Terminal`; `port/phantom-vt/src/terminal.rs:979` (`init`) and `:985` (`vtStream`) are `todo!()`. |
| `T0102_TERMINALHANDLER_VT_TODO` | 3707 | These seeds emitted at least one `Action` in the stream layer, which would enter `port/phantom-vt/src/stream.rs:414-416` (`TerminalHandler::vt`, `todo!()`). |

## 8. Blockers and limitations

1. Terminal/Screen bodies are unported (T-0102/T-0101 ownership). This is why
   the card's "full terminal stream replay" cannot run; the three implemented
   seams were replayed in full instead.
2. The 275 `engine.rs:168` panics need a body-card fix; T-0301 is read-only on
   `port/`.
3. The literal card command `cargo test --workspace` from the repo root fails
   (no root `Cargo.toml`); `--manifest-path port/Cargo.toml` succeeds.
4. zcache-fs mount `MISSING`; fallback `/var/cache/zstd5/libphantom-target`
   used for every cargo command. No mount debugging or remounting.
5. The harness mirrors upstream input conventions but is not byte-identical
   to the Zig fuzzer's PRNG or SIMD slice path (D8 scalar only), and it does
   not produce screen dumps, so cross-core state parity is not claimed.
6. Concurrent agents changed `port/phantom-vt/src/page.rs` at 16:40 local time,
   after the authoritative replay binary was built (16:39). The change is
   outside the stream/OSC seam used here; the two verification runs were byte
   identical against the same binary.

## T-0166 fix verification (2026-11-28, orchestrator)

The original replay found 275 stream panics from the CSI default-parameter
off-by-one at `port/phantom-vt/src/stream/engine.rs:168`. T-0166 changed the
guard to `p.len() > idx` (upstream AFL regression pattern at
`upstream/src/terminal/stream_terminal.zig:5717-5729`). Re-running the exact
4,002-file corpus after the fix, under `flock` + `nice -n 19 ionice -c 3` with
`CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target`:
`parser pass:4002 panic:0; stream pass:4001 panic:0; osc pass:4001 panic:0`.
The 4,001 full-terminal skips remain blocked on `todo!()` Terminal/Screen bodies.
