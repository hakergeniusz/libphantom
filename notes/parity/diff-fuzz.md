<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT). Upstream pin c4b980bff796ec248a395241593779c5bfa08a29. -->

# T-0300 - Differential screen-state / implemented-surface fuzz

Date: 2026-11-28. Upstream pin: `c4b980bff796ec248a395241593779c5bfa08a29`
(read-only at `./upstream`, never modified). Worktree HEAD during the run:
`a8c24b81810e9ede01ebcc2f8571480eb875ff27`.

## 1. Scope decision (important)

The v1 screen dump contract in `tools/README.md` requires a full `Terminal` /
`Screen` state. In `port/phantom-vt` those bodies are still largely `todo!()`:

- `screen.rs`: 31 `todo!()` sites (`appendGrapheme`, all cursor moves, `setAttribute`, ...),
- `terminal.rs`: 23 `todo!()` sites (`vtStream`, `print*`, ...),
- `page.rs`: 22 `todo!()` sites (pins, rows, scrollback),
- `osc.rs`: 8 `todo!()` sites (top-level `Parser`, `Terminator`).

A Rust v1 screen dump therefore cannot be produced without editing `port/`, which
this card forbids. Rather than fabricate screen state in the harness, the
differential was run on the **implemented surface only**:

| Surface | Zig oracle source | Rust source | Status |
|---|---|---|---|
| byte-in VT parser (state machine + actions) | `vt.Parser` from pinned `lib_vt.zig` | `phantom_vt::stream::parser::Parser` | fully compared |
| print/execute/CSI/ESC/DCS/APC action payloads | `Parser.Action` | `ParserAction` | fully compared |
| OSC *dispatch timing* (not payload) | `Parser.Action.osc_dispatch` | same | compared; 33 inputs skipped, see section 6 |
| codepoint widths | `vt.unicode.codepointWidth` | `phantom_vt::unicode::codepointWidth` | compared via fixed probes |
| focus + paste encoders | `vt.input.encodeFocus` / `encodePaste` | `phantom_vt::input::*` | compared via fixed probes |
| charset selection | ESC dispatch actions in the parser trace | same | compared |
| charset *tables* | not re-exported by pinned vt public API | `phantom_vt::stream::charsets` | not compared here; 1:1 unit test exists (T-0100) |
| Terminal/Screen grid, scrollback, styles | `vt.Terminal` | `todo!()` | **skipped** - requires unported bodies |

## 2. New harness files (all new, SPDX MIT + project copyright)

- `tools/surface-dump/` - Zig oracle half. `build.zig.zon` uses the lazy path
  dependency `../../upstream` (same pattern as `tools/oracle-dump/`); `build.zig`
  sets `link_libc = true` because the pinned vt module pulls in wuffs C objects.
  `src/main.zig` imports only `lib_vt.zig`, constructs no `Terminal`, and emits
  `libphantom-parser-dump v1`. Provenance comments name the upstream files
  (`Parser.zig`, `charsets.zig`, `unicode/main.zig`, `fuzz_parser.zig`) at the pin.
- `tools/rust-dump/` - Rust half, standalone `[workspace]`, path-depends on
  `../../port/phantom-vt` without editing `port/`. `src/main.rs` uses only
  implemented bodies and emits byte-identical format.
- `tools/surface-fuzz.py` - Python (uv/stdlib only) batch driver: selects files,
  runs both dumpers, compares bytes, classifies OSC-only divergences, writes
  `results.json` plus per-input `.diff` files.

### `libphantom-parser-dump v1`

```
libphantom-parser-dump v1
size <input byte count>
P <byte index> <state after byte> <action[0]|action[1]|action[2]|->
W <codepoint decimal> <width>
F gained <hex bytes>
F lost <hex bytes>
O <probe index> <hex bytes>|err
END
```

`P` actions are ordered exit / transition / entry, exactly as upstream
`Parser.next`. Tags: `print`, `execute`, `csi_dispatch`, `esc_dispatch`,
`osc_dispatch`, `dcs_hook`, `dcs_put`, `dcs_unhook`, `apc_start`, `apc_put`,
`apc_end`. Details use `d:<decimal>` for bytes/codepoints,
`f:<final>;i:<hex intermediates>;p:<comma params>;s:<comma sep bit indices>`
for CSI/DCS, and `f:<final>;i:<hex>` for ESC. `-` means no actions. The OSC
payload is deliberately not printed: only the dispatch *decision* is compared.
No timestamps, paths, or locale-dependent text; LF endings and trailing LF.

## 3. Build pre-flight and cache

- `mountpoint -q /mnt/bad-computer/rust-build-cache/libphantom` -> exit 1
  (MISSING). Per the card, no probing, debugging or remounting; all artifacts
  went to the fallback `CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target`.
- `free -g` before builds: 15 GB total, 5 GB available; before the workspace
  test: 4 GB available. Machine cap of 2 heavy builds observed (T-0160 was
  building). Every build/test/dump command ran as `nice -n 19 ionice -c 3`.
- All build commands held `flock -x /home/hakergeniusz/Projects/libphantom/tasks/build.lock`.

## 4. Exact commands and exit codes

All commands were run from `/home/hakergeniusz/Projects/libphantom`; shell tool
timeouts were 600000-900000 ms. Full stdout/stderr is retained in
`/tmp/ai-agent/t0300-*.log` (ephemeral) and the durable results are under
`/var/cache/zstd5/t0300-results/`.

1. Corpus generation (4058 files, 27 MiB):
   ```
   nice -n 19 ionice -c 3 tools/corpus-gen.py --seed 42 --count 3 --max-bytes 4096 --out-dir /var/cache/zstd5/t0300-corpus
   ```
   exit **0**; manifest `schema=libphantom-corpus/1`, seed 42, upstream sha from
   BASELINE.md. This includes all 4002 pinned upstream fuzz seeds.
2. Zig oracle dumper build:
   ```
   flock -x tasks/build.lock -c 'cd tools/surface-dump && ZIG_GLOBAL_CACHE_DIR=/var/cache/zstd5/zig-global-cache nice -n 19 ionice -c 3 /var/cache/zstd5/zig-0.17/zig build --cache-dir /var/cache/zstd5/zig-cache --prefix /var/cache/zstd5/surface-dump-out'
   ```
   exit **0** after two iterative fixes (correct zon fingerprint from Zig's
   diagnostic; `link_libc = true` for wuffs C symbols). Binary:
   `/var/cache/zstd5/surface-dump-out/bin/surface-dump`.
3. Rust dumper build:
   ```
   flock -x tasks/build.lock -c 'CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target nice -n 19 ionice -c 3 cargo build --manifest-path tools/rust-dump/Cargo.toml'
   ```
   exit **0** (only pre-existing warnings from `phantom-vt`). Binary:
   `/var/cache/zstd5/libphantom-target/debug/phantom-surface-dump`.
   A later rebuild attempt after the batch run exited **101** because another
   agent was mid-refactor in `port/phantom-vt/src/page/pool.rs` (`E0061`:
   `Pin::down` gained a second argument at line 160 while line 115 still called
   it with one). The 251-input batch had already run against the exit-0 binary
   built from the earlier tree; re-running the batch with that same binary
   reproduced the identical 218/33/0 result (driver exit 0).
4. Batch differential (251 inputs <= 8192 bytes: all 30 edge catalogues, 3 edge
   mixes, 24 generated families, 94 upstream `*-initial`, 40 each from the four
   `*-cmin` sets):
   ```
   nice -n 19 ionice -c 3 tools/surface-fuzz.py --per-set-limit 40 --max-bytes 8192 --out /var/cache/zstd5/t0300-results
   ```
   exit **0**; `results.json` summary
   `{"UNEXPLAINED": 0, "identical": 218, "osc-command-divergence": 33}`.
   Each row records both dumper exit codes (all 0), input sha256, and class.
5. `diff-dump.py --oracle-only` (full-screen Zig dump, proves the W0 harness
   still works and that screen state is available on the oracle side only):
   ```
   tools/diff-dump.py --oracle-only --input /tmp/ai-agent/t0300-simple.seed --out notes/parity/diff-fuzz/simple.zig.dump --stream-mode slice --rows 6 --cols 20
   ```
   exit **0** (dump committed under `notes/parity/diff-fuzz/`).
   ```
   tools/diff-dump.py --oracle-only --input /var/cache/zstd5/t0300-corpus/edges/catalogue/002-c0-controls.vt --out notes/parity/diff-fuzz/edge.zig.dump --stream-mode slice
   ```
   exit **0**. A first attempt with a wrong filename (`000-c0-controls.vt`)
   exited **2** with `input not found`; corrected in the command above.
6. `diff-dump.py compare` on the surface dumps (it compares any two text dumps
   byte-for-byte):
   ```
   tools/diff-dump.py compare --a /tmp/ai-agent/t0300-simple.zig.surface --b /tmp/ai-agent/t0300-simple.rust.surface
   ```
   exit **0**, stdout `dumps identical`. Copies of both dumps are at
   `notes/parity/diff-fuzz/simple.{zig,rust}.surface` (58 lines each).
   ```
   tools/diff-dump.py compare --a notes/parity/diff-fuzz/osc-prompt.zig.surface --b notes/parity/diff-fuzz/osc-prompt.rust.surface --context 1
   ```
   exit **1** (expected; representative OSC divergence, see section 5).
7. `diff-dump.py --compare` with no Rust core command:
   ```
   tools/diff-dump.py --compare --input /tmp/ai-agent/t0300-simple.seed --out /tmp/ai-agent/t0300-pair --stream-mode slice
   ```
   exit **2**, stderr
   `diff-dump: no rust dump command; pass --core-cmd '... {input} {dump} {rows} {cols}'`.
   This is the expected blocker: no full-screen Rust dumper exists.
8. Authoritative workspace test (snapshot first):
   ```
   nice -n 19 ionice -c 3 tools/snapshot.sh
   ```
   exit **0**, snapshot `/var/cache/zstd5/libphantom-snapshots/20261128T154009Z`,
   HEAD `a8c24b8...`, 302 uncommitted lines.
   ```
   flock -x tasks/build.lock -c 'cd port && CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target nice -n 19 ionice -c 3 cargo test --workspace'
   ```
   exit **101** on the first attempt. Blocker was unrelated to T-0300: a
   concurrent agent was editing `port/phantom-vt/src/page.rs` and the tree had
   an unmatched closing brace at `page.rs:447` (`error: unexpected closing
   delimiter: '}'`) at 16:40 local. Running from the repo root without `cd port`
   also exit 101 (`could not find Cargo.toml`), which is why the command
   includes `cd port`.
9. Authoritative retry after a fresh snapshot (the concurrent edit had settled):
   ```
   nice -n 19 ionice -c 3 tools/snapshot.sh
   ```
   exit **0**, snapshot `/var/cache/zstd5/libphantom-snapshots/20261128T154115Z`.
   ```
   flock -x tasks/build.lock -c 'cd port && CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target nice -n 19 ionice -c 3 cargo test --workspace'
   ```
   exit **0**: 25 `test result: ok` lines, 1888 passed, 0 failed, 48 ignored.
   No T-0300 file was changed inside `port/`.

## 5. Evidence: byte-identical comparison

Representative identical dump (first 12 lines of
`notes/parity/diff-fuzz/simple.zig.surface`, byte-identical to the `.rust`
counterpart; body shortened only for readability in this report):

```
libphantom-parser-dump v1
size 31
P 0 ground print/d:104
P 1 ground print/d:101
P 2 ground print/d:108
P 3 ground print/d:108
P 4 ground print/d:111
P 5 ground execute/d:13
P 6 ground execute/d:10
P 7 escape -
P 8 csi_entry -
P 9 csi_param -
```

Trailing probe records from the same dump (identical on both cores):

```
W 0 0
W 7 0
W 27 0
W 32 1
W 127 0
W 128 0
W 769 0
W 8203 0
W 8205 0
W 65039 0
W 55296 0
W 19968 2
W 65313 2
W 44032 2
W 128512 2
W 127462 2
W 11835 2
W 1114111 1
F gained 1b5b49
F lost 1b5b4f
O 0 68656c6c6f
O 1 610962
O 2 err
O 3 -
END
```

All 218 inputs classified `identical` produced byte-identical dumps, including
all 30 `edges/catalogue` fragments except `021-osc-prompt`, all generated
`bytes`, `utf8`, `ascii`, `erase`, `styled`, `hyperlink`, `kitty`, mixed edge
streams without an OSC divergence, and the upstream parser/stream seeds whose
OSC codes are in the implemented set.

Representative divergence (`021-osc-prompt.vt`, OSC 133 semantic prompt):
```
-P 7 ground osc_dispatch
+P 7 ground -
```
The parser state columns are identical; only the OSC command decision differs,
because `phantom_vt::osc::Parser` / the local OSC prefix parser does not yet
handle OSC 133. That belongs to the unported T-0118 OSC payload bodies.

## 6. Explicitly skipped inputs (require unported OSC/Terminal/Screen bodies)

These 33 inputs produced only `osc_dispatch`-presence divergences. Every diff
line was verified by `tools/surface-fuzz.py:classify()` to differ *only* in that
action; no state or other payload line differed. They are excluded from the
zero-diff claim. Paths are relative to `/var/cache/zstd5/t0300-corpus/`; full
input bytes, both dumps and diffs are keyed by sha256 under
`/var/cache/zstd5/t0300-results/`.

| # | corpus-relative input | sha256 (12) | diff lines |
|---:|---|---|---:|
| 1 | `edges/catalogue/021-osc-prompt.vt` | `4c245d80b164` | 22 |
| 2 | `edges/mixed/seed-42-0000.vt` | `f7c1fa9491ee` | 97 |
| 3 | `edges/mixed/seed-42-0001.vt` | `7113028c89a0` | 162 |
| 4 | `edges/mixed/seed-42-0002.vt` | `b89895dd1559` | 102 |
| 5 | `generated/osc/seed-42-0000.vt` | `5fba0265b942` | 57 |
| 6 | `generated/osc/seed-42-0001.vt` | `7813f77a1c32` | 117 |
| 7 | `generated/osc/seed-42-0002.vt` | `98efb30ba3a8` | 82 |
| 8 | `upstream/parser-cmin/id_000012,time_0,execs_0,orig_id_000267,src_000003,time_583,execs_33560,op_havoc,rep_14` | `980ef0bcdf70` | 12 |
| 9 | `upstream/parser-cmin/id_000019,time_0,execs_0,orig_id_000397,src_000251,time_1282,execs_83907,op_havoc,rep_7,+cov` | `5a8feb6f76bd` | 12 |
| 10 | `upstream/parser-cmin/id_000025,time_0,execs_0,orig_id_000441,src_000386,time_1636,execs_108369,op_havoc,rep_15` | `d5154ce37ba3` | 12 |
| 11 | `upstream/parser-cmin/id_000028,time_0,execs_0,orig_id_000467,src_000386,time_1733,execs_115697,op_havoc,rep_16,+cov` | `1dd5b6a303a7` | 7 |
| 12 | `upstream/parser-cmin/id_000029,time_0,execs_0,orig_id_000475,src_000386,time_1779,execs_119324,op_havoc,rep_11,+cov` | `15397a67e564` | 7 |
| 13 | `upstream/parser-cmin/id_000030,time_0,execs_0,orig_id_000483,src_000466,time_1838,execs_121940,op_havoc,rep_3,+cov` | `354e51284308` | 7 |
| 14 | `upstream/parser-cmin/id_000032,time_0,execs_0,orig_id_000486,src_000466,time_1847,execs_122604,op_havoc,rep_1,+cov` | `8b28bc5b91b0` | 7 |
| 15 | `upstream/parser-cmin/id_000033,time_0,execs_0,orig_id_000490,src_000466,time_1870,execs_124365,op_havoc,rep_3` | `28636741b410` | 22 |
| 16 | `upstream/parser-cmin/id_000042,time_0,execs_0,orig_id_000573,src_000494,time_2487,execs_164820,op_havoc,rep_13` | `1b700cb05a0c` | 37 |
| 17 | `upstream/parser-cmin/id_000043,time_0,execs_0,orig_id_000595,src_000494,time_2674,execs_174563,op_havoc,rep_13` | `b61ae1863b0d` | 7 |
| 18 | `upstream/parser-cmin/id_000044,time_0,execs_0,orig_id_000597,src_000494,time_2720,execs_177479,op_havoc,rep_7` | `97b718bbe83a` | 12 |
| 19 | `upstream/parser-cmin/id_000048,time_0,execs_0,orig_id_000618,src_000494,time_2975,execs_194733,op_havoc,rep_10` | `1486d91c155a` | 17 |
| 20 | `upstream/parser-cmin/id_000051,time_0,execs_0,orig_id_000635,src_000283,time_3226,execs_209131,op_havoc,rep_16,+cov` | `f1ae53ee6ac2` | 12 |
| 21 | `upstream/parser-cmin/id_000052,time_0,execs_0,orig_id_000637,src_000283,time_3242,execs_210298,op_havoc,rep_16` | `3713bc5eb91a` | 22 |
| 22 | `upstream/parser-cmin/id_000056,time_0,execs_0,orig_id_000654,src_000467,time_3424,execs_221173,op_havoc,rep_2` | `46ce32077bb6` | 12 |
| 23 | `upstream/parser-cmin/id_000058,time_0,execs_0,orig_id_000663,src_000349,time_3514,execs_225827,op_havoc,rep_8,+cov` | `27da77d06283` | 12 |
| 24 | `upstream/parser-cmin/id_000060,time_0,execs_0,orig_id_000668,src_000349,time_3620,execs_233166,op_havoc,rep_4,+cov` | `76c8fdbd39ab` | 12 |
| 25 | `upstream/parser-cmin/id_000067,time_0,execs_0,orig_id_000728,src_000332,time_4454,execs_282164,op_havoc,rep_12` | `dcc6d6c10895` | 12 |
| 26 | `upstream/parser-cmin/id_000068,time_0,execs_0,orig_id_000729,src_000332,time_4456,execs_282289,op_havoc,rep_11` | `f3970f309de2` | 12 |
| 27 | `upstream/parser-cmin/id_000072,time_0,execs_0,orig_id_000740,src_000343,time_4541,execs_286701,op_havoc,rep_10` | `8ae7221281e1` | 17 |
| 28 | `upstream/parser-cmin/id_000076,time_0,execs_0,orig_id_000755,src_000343,time_4700,execs_294596,op_havoc,rep_13` | `00bb8631937c` | 7 |
| 29 | `upstream/parser-cmin/id_000079,time_0,execs_0,orig_id_000759,src_000528,time_4746,execs_296283,op_havoc,rep_10` | `c46b8683b6b8` | 17 |
| 30 | `upstream/parser-cmin/id_000080,time_0,execs_0,orig_id_000761,src_000528,time_4756,execs_297052,op_havoc,rep_9` | `25648139d575` | 17 |
| 31 | `upstream/parser-initial/26-osc-color` | `067ba146a3be` | 7 |
| 32 | `upstream/parser-initial/27-osc-fg` | `fef46483fc41` | 7 |
| 33 | `upstream/stream-cmin/id_000230,time_0,execs_0,orig_id_000612,src_000000,time_3458,execs_19737,op_havoc,rep_2` | `b587a94675b1` | 12 |

Additionally skipped by construction (whole surfaces, not individual inputs):
every grid/scrollback/style/cursor comparison, esctest and vttest suites, and
all inputs larger than 8192 bytes in the capped batch sample.

## 7. Result and claim

**Zero unexplained diffs on the implemented surface.** 218 of 251 compared
inputs are byte-identical across both cores; the remaining 33 differ solely in
OSC command dispatch decisions and are explicitly listed above as requiring the
unported OSC/Terminal/Screen bodies. No parser state, CSI/ESC/DCS/APC payload,
width, or encoder probe diverged. This is *not* a full screen-state parity
claim: that gate remains blocked until the Rust `Terminal`/`Screen` bodies land.

## 8. T-0170 re-run: the 33 skipped inputs are no longer skipped

Update 2026-11-28 (T-0170). All 33 inputs in section 6 were re-run after the OSC
payload dispatch bodies were completed in `port/phantom-vt/src/stream/osc_parser.rs`
(no seam changes; see `notes/coverage/T-0170.md`). The Rust dumper was rebuilt
under `tasks/build.lock` with the fallback target dir and the same batch command
was repeated:

```
nice -n 19 ionice -c 3 tools/surface-fuzz.py --per-set-limit 40 --max-bytes 8192 --out /var/cache/zstd5/t0170-results
```

exit **0**; `results.json` summary:
`{"UNEXPLAINED": 0, "identical": 251, "osc-command-divergence": 0}`.

All 33 previously skipped shas now appear with `class=identical` and
`identical=true`; the section 6 table is retained as the historical T-0300
record, not as a current skip list. Current claim: **251/251 inputs compared,
zero unexplained diffs, zero skips** on the implemented surface. Full-screen
`Terminal`/`Screen` parity remains outside this surface, as stated in section 7.

## W2.6 re-run (2026-11-28, after T-0171..T-0178)

Rebuilt `tools/rust-dump` against the final `phantom-vt` and re-ran
`tools/surface-fuzz.py`: `UNEXPLAINED=0 identical=251 osc-command-divergence=0`.
No skips; T-0300 parity is maintained after the function-cluster body work.
