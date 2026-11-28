<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT). -->
<!-- Upstream: src/benchmark/ @ c4b980bff796ec248a395241593779c5bfa08a29 (reference only), 2026-11-28 -->
<!-- Analysis/report document, not ported source. -->

# T-0307 - W3-3 full criterion benchmark comparison

Date: 2026-11-28. Upstream pin: `c4b980bff796ec248a395241593779c5bfa08a29`
(verified with `git -C upstream rev-parse HEAD`). Worktree HEAD at the
authoritative snapshot: `e24ebc1819d712f5caa1631f42f11d7f1421f37f`.
This report supersedes the W2 smoke measurement in `notes/parity/bench.md`
(short 0.3 s / 0.6 s / 10-sample run) with a full default-settings run of every
criterion benchmark target in the workspace.

## 1. Suite inventory (what "full" means here)

`cargo bench --workspace --no-run` built 13 bench executables: 12 libtest
harnesses (`benches src/lib.rs` for phantom-app, phantom-capi, phantom-cli,
phantom-core, phantom-corpus, phantom-font, phantom-inspector, phantom-os,
phantom-render, phantom-termio, phantom-util, phantom-vt) containing **zero**
`#[bench]` functions, and exactly **one** criterion target,
`port/phantom-corpus/benches/synthetic.rs` (criterion 0.5.1). Its
`criterion_group!` registers six bench functions, one of which
(`page_compression`) registers two timed cases: **7 measured benchmarks total**.
No new bench files or source edits were made for this card.

`port/phantom-corpus/src/benchmark/seams.rs` holds 14 more upstream benchmark
case families (APC/OSC/terminal parser, codepoint width, grapheme break,
hyperlink map, scrollback compression/search, shaper rows, formatter, resize,
snapshot, stream), but their timed bodies still call `todo!()` backends owned by
W1 cards and their tests are `#[ignore]`; they are not criterion targets and
cannot be timed. See section 6.

## 2. Environment and cache pre-flight

- zcache-fs pre-flight: `mountpoint -q /mnt/bad-computer/rust-build-cache/libphantom`
  returned **1 (MISSING)**. Per the card and `tasks/BUILD-PROTOCOL.md` the
  fallback `CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target` was used. The
  mount was never probed further, remounted, or written to.
- Memory gate: `free -g` at pre-flight showed 15 GiB total, **3 GiB available**;
  `free -m` checks immediately before/after the runs showed 3,587 MB, 3,483 MB
  and 3,929 MB available. Gate (>= 3 GB for full builds) satisfied; `free -g`
  rounds down, `free -m` is the precise figure. No process was killed.
- Machine: Linux `7.3.5-zen1-1-zen` x86_64, 12 CPUs, Intel Core i5-12400F
  (6 cores / 12 threads; hardware details carried from `notes/parity/bench.md`).
  Load average at snapshot: 7.75 / 9.26 / 12.84 (other agents working in parallel).
- Toolchain: rustc/cargo 1.100.0 (Arch Linux packages), criterion 0.5.1 from
  `port/Cargo.lock`, cargo `bench` profile (optimized). Gnuplot not installed,
  so criterion used the plotters backend.
- CPU control: every compile, bench and test command held
  `flock -x tasks/build.lock` and ran under `nice -n 19 ionice -c 3`;
  benchmarks were never run in parallel.
- Authoritative snapshot: `nice -n 19 ionice -c 3 bash tools/snapshot.sh` under
  the build lock ->
  `/var/cache/zstd5/libphantom-snapshots/20261128T191329Z`,
  HEAD `e24ebc1819d712f5caa1631f42f11d7f1421f37f`, `UNCOMMITTED_LINES=0`.
  (Concurrent agents modified other files after this snapshot; those edits are
  outside this card's evidence.)

## 3. Exact commands and exit codes

All commands ran from `/home/hakergeniusz/Projects/libphantom` unless noted.
Shell tool `timeout` values are in milliseconds.

1. `mountpoint -q /mnt/bad-computer/rust-build-cache/libphantom` -> exit 1 (MISSING).
2. `nice -n 19 ionice -c 3 flock -x tasks/build.lock -c 'nice -n 19 ionice -c 3 bash tools/snapshot.sh'`
   -> exit 0 (timeout 180000).
3. From `port/`: `flock -x /home/hakergeniusz/Projects/libphantom/tasks/build.lock -c 'CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target nice -n 19 ionice -c 3 cargo bench --workspace --no-run'`
   -> exit 0 (timeout 600000); finished `Finished 'bench' profile [optimized] target(s) in 1m 24s`, 13 executables listed.
4. From `port/`: `flock -x /home/hakergeniusz/Projects/libphantom/tasks/build.lock -c 'CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target nice -n 19 ionice -c 3 cargo bench -p phantom-corpus --bench synthetic'`
   -> exit 0 (timeout 600000); criterion defaults: 3.0000 s warm-up,
   100 samples in about 5 s measurement per bench (no CLI overrides).
   Full stdout+stderr: `/tmp/ai-agent/t0307-bench-full.log` (ephemeral scratch;
   criterion lines reproduced verbatim in section 5).
5. From `port/`: `flock -x /home/hakergeniusz/Projects/libphantom/tasks/build.lock -c 'CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target nice -n 19 ionice -c 3 cargo test --workspace'`
   -> exit 0 (timeout 900000); 25 `test result:` lines sum to
   **2,263 passed, 0 failed, 49 ignored, 0 measured** (doc-tests 0).
   Full log: `/tmp/ai-agent/t0307-test-workspace.log` (ephemeral).

## 4. Full measurement table

Criterion reports `[lower bound, median, upper bound]`; the middle value is the
headline median. `ns/op = median_us * 1000`, `ops/s = 1 / median_seconds`.
Nominal MB/s uses the fixed per-iteration byte counts in
`port/phantom-corpus/benches/synthetic.rs` (4096 B for bytes/utf8/styled, 8192 B
for kitty, 1024 B for osc, 400 KiB for LZ4) and decimal MB (10^6 B), matching
the convention of `notes/parity/bench.md`. These are derived capacities, not
criterion measurements; the styled generator's emitted length varies, so its
number is capacity-based only.

| Bench (criterion id) | Median [95% CI] | ns/op | ops/s | Nominal MB/s |
|---|---|---:|---:|---:|
| `synthetic/bytes` | 4.4123 us [4.3049, 4.5308] | 4,412.3 | 226,639 | 928.3 |
| `synthetic/utf8` | 39.514 us [39.053, 40.069] | 39,514 | 25,307 | 103.7 |
| `synthetic/kitty` | 6.2661 us [6.1055, 6.4651] | 6,266.1 | 159,589 | 1,307.4 |
| `synthetic/osc` | 192.74 ns [190.26, 195.20] | 192.74 | 5,188,337 | 5,312.9 |
| `synthetic/styled` | 24.242 us [23.625, 24.996] | 24,242 | 41,251 | 169.0 |
| `benchmark/page-compression/compress` | 48.900 us [47.536, 50.378] | 48,900 | 20,450 | 8,376.3 |
| `benchmark/page-compression/decompress` | 23.696 us [23.351, 24.133] | 23,696 | 42,201 | 17,285.6 |

Outliers: bytes 10/100 (9 mild high, 1 severe high); utf8 12/100 (7 mild,
5 severe high); kitty 8/100 (3 mild, 5 severe high); osc none reported;
styled 7/100 (all mild high); compress 1/100 (mild high); decompress 6/100
(4 mild, 2 severe high). All benches completed with no panics or `todo!()`
hits.

## 5. Upstream comparison and documented deviations

`upstream/src/benchmark/` contains 22 files of tooling and instructions but
**no checked-in timings**. `upstream/src/benchmark/AGENTS.md:20-30` prescribes
`zig build -Demit-bench -Doptimize=ReleaseFast`, pre-generated `--data`,
`hyperfine` on the `ghostty-bench` consumer (never on the generator), identical
inputs/flags across branches, and no parallel benchmarks. A full search of
`upstream/**/*.md` for `MB/s|GB/s|ns/op|µs/op|ops/s|hyperfine` found only two
files: that AGENTS.md and `upstream/dist/doxygen/pages/release-notes.md`.
Therefore the only numeric upstream figures available are release notes:

- 1.0.1 (`release-notes.md:81-96`): 1,000-line scrollback ASCII throughput
  **298 -> 1,983 MB/s on Linux** (6.7x) and 2,214 -> 4,093 MB/s on macOS;
  ASCII with no scrollback 23% faster on arm64 / 10% on x86_64 with glibc
  memops; resizing 4-10% faster; invalid-sequence UTF-8 decode 6-10% faster;
  style-heavy streams up to 5% faster.
- 1.0.2 (`release-notes.md:37-48`): styled insert/delete-line stream
  **1,716 -> 936 ms on x86_64** and 1,100 -> 695 ms on M1 Pro; OSC 8
  hyperlink output **1.3x** faster; scrolling streams up to 6% faster;
  erase-heavy streams 3-6% faster.

Per-benchmark mapping and verdict:

| Port bench | Upstream workload | Upstream checked-in timing | Usable upstream number | Comparison / deviation |
|---|---|---|---|---|
| `synthetic/bytes` | `src/synthetic/Bytes.zig`, generator via `ghostty-gen` | none | 1,983 MB/s Linux ASCII stream (1.0.1) | 928 MB/s nominal generation; same decade as stream throughput, different workload (generation vs parser+screen); upstream explicitly does not bench generators. |
| `synthetic/utf8` | `src/synthetic/Utf8.zig`, generator | none | invalid-sequence UTF-8 decode 6-10% faster (relative) | 104 MB/s nominal generation; no absolute upstream counterpart. |
| `synthetic/kitty` | `src/synthetic/Kitty.zig`, generator | none | none | 1,307 MB/s nominal generation; no upstream generator timing checked in. |
| `synthetic/osc` | `src/synthetic/Osc.zig`, generator | none | OSC 8 hyperlink output 1.3x faster (relative) | 5,313 MB/s nominal generation; upstream number is a consumer ratio, not comparable. |
| `synthetic/styled` | `src/synthetic/cli/Styled.zig`, generator | none | style-heavy streams up to 5% faster (relative) | 169 MB/s nominal generation; different workload. |
| `page-compression/compress` | `src/benchmark/PageCompression.zig`, `--mode=compress`, 400 KiB pages | none | none | 8,376 MB/s on a fixed all-zero 400 KiB buffer; upstream takes a pre-generated page dump and uses hyperfine on the whole process, so no ratio is defensible. |
| `page-compression/decompress` | same, `--mode=decompress` | none | none | 17,286 MB/s on the same synthetic input; upstream `store` (allocation-bearing) mode is not ported. |

Order-of-magnitude sanity (the acceptance criterion): our measured work spans
**103.7 MB/s to 17.3 GB/s** nominal across the seven benches. Upstream's
documented end-to-end ASCII stream throughput is **0.3-4.1 GB/s** (Linux/macOS,
1.0.1-era). All seven results sit within roughly one decade of that band, with
the pure LZ4 codec about 4-9x faster than a full terminal stream, which is the
expected shape for a memory-bound codec on highly compressible data. This is a
sanity check, **not** a parity verdict: workloads differ (generator/codec vs
parser+screen), binaries differ (Rust `bench` profile vs Zig `ReleaseFast`),
hardware and upstream release era differ, and no upstream oracle binary was
built in this card.

Criterion's own `change:` lines in section 6 are comparisons with the **local
saved baseline from the T-0303 smoke run** (10 samples, 0.3/0.6 s), not with
Zig: bytes +12.150%, utf8 +6.4592% (p=0.15, no significant change), kitty
+11.701%, osc +23.777%, styled +18.565%, compress +17.374%, decompress
-11.514%. With the baseline taken at 10 samples on a busy shared machine,
these deltas are not evidence of a real regression or improvement and no
optimization was attempted.

## 6. Raw criterion output (verbatim, compiler warnings filtered)

Captured from `/tmp/ai-agent/t0307-bench-full.log`, criterion lines only:

```text
Gnuplot not found, using plotters backend
Benchmarking synthetic/bytes
Benchmarking synthetic/bytes: Warming up for 3.0000 s
Benchmarking synthetic/bytes: Collecting 100 samples in estimated 5.0012 s (1.1M iterations)
Benchmarking synthetic/bytes: Analyzing
synthetic/bytes         time:   [4.3049 µs 4.4123 µs 4.5308 µs]
                        change: [+7.7747% +12.150% +15.728%] (p = 0.00 < 0.05)
                        Performance has regressed.
Found 10 outliers among 100 measurements (10.00%)
  9 (9.00%) high mild
  1 (1.00%) high severe

Benchmarking synthetic/utf8
Benchmarking synthetic/utf8: Warming up for 3.0000 s
Benchmarking synthetic/utf8: Collecting 100 samples in estimated 5.1304 s (126k iterations)
Benchmarking synthetic/utf8: Analyzing
synthetic/utf8          time:   [39.053 µs 39.514 µs 40.069 µs]
                        change: [+1.5931% +6.4592% +11.065%] (p = 0.15 > 0.05)
                        No change in performance detected.
Found 12 outliers among 100 measurements (12.00%)
  7 (7.00%) high mild
  5 (5.00%) high severe

Benchmarking synthetic/kitty
Benchmarking synthetic/kitty: Warming up for 3.0000 s
Benchmarking synthetic/kitty: Collecting 100 samples in estimated 5.0273 s (737k iterations)
Benchmarking synthetic/kitty: Analyzing
synthetic/kitty         time:   [6.1055 µs 6.2661 µs 6.4651 µs]
                        change: [+9.1971% +11.701% +14.774%] (p = 0.00 < 0.05)
                        Performance has regressed.
Found 8 outliers among 100 measurements (8.00%)
  3 (3.00%) high mild
  5 (5.00%) high severe

Benchmarking synthetic/osc
Benchmarking synthetic/osc: Warming up for 3.0000 s
Benchmarking synthetic/osc: Collecting 100 samples in estimated 5.0009 s (26M iterations)
Benchmarking synthetic/osc: Analyzing
synthetic/osc           time:   [190.26 ns 192.74 ns 195.20 ns]
                        change: [+21.887% +23.777% +25.578%] (p = 0.00 < 0.05)
                        Performance has regressed.

Benchmarking synthetic/styled
Benchmarking synthetic/styled: Warming up for 3.0000 s
Benchmarking synthetic/styled: Collecting 100 samples in estimated 5.0211 s (197k iterations)
Benchmarking synthetic/styled: Analyzing
synthetic/styled        time:   [23.625 µs 24.242 µs 24.996 µs]
                        change: [+11.639% +18.565% +25.232%] (p = 0.00 < 0.05)
                        Performance has regressed.
Found 7 outliers among 100 measurements (7.00%)
  7 (7.00%) high mild

Benchmarking benchmark/page-compression/compress
Benchmarking benchmark/page-compression/compress: Warming up for 3.0000 s
Benchmarking benchmark/page-compression/compress: Collecting 100 samples in estimated 5.0803 s (106k iterations)
Benchmarking benchmark/page-compression/compress: Analyzing
benchmark/page-compression/compress
                        time:   [47.536 µs 48.900 µs 50.378 µs]
                        change: [+12.280% +17.374% +22.204%] (p = 0.00 < 0.05)
                        Performance has regressed.
Found 1 outliers among 100 measurements (1.00%)
  1 (1.00%) high mild

Benchmarking benchmark/page-compression/decompress
Benchmarking benchmark/page-compression/decompress: Warming up for 3.0000 s
Benchmarking benchmark/page-compression/decompress: Collecting 100 samples in estimated 5.0105 s (197k iterations)
Benchmarking benchmark/page-compression/decompress: Analyzing
benchmark/page-compression/decompress
                        time:   [23.351 µs 23.696 µs 24.133 µs]
                        change: [-17.070% -11.514% -6.4064%] (p = 0.00 < 0.05)
                        Performance has improved.
Found 6 outliers among 100 measurements (6.00%)
  4 (4.00%) high mild
  2 (2.00%) high severe
```

## 7. Limitations / blockers

- No upstream Zig `ReleaseFast` oracle benchmark was built or run: upstream
  ships no timings, so all upstream numbers here come from 1.0.1/1.0.2 release
  notes and cannot be head-to-head matched to this pin or machine. This is the
  main documented deviation from a strict comparison.
- Five of the seven benches time generators; upstream's documented workflow
  times consumers with pre-generated data. Direct generator-vs-consumer parity
  is not defined by the upstream tooling.
- The LZ4 bench uses a fixed all-zero 400 KiB buffer, not a real page dump;
  upstream's page-compression corpus and `store` mode are not reproduced.
- The 14 `seams.rs` consumer benchmark families remain unmeasurable while their
  `todo!()` backends belong to W1 cards; no seam or interface change was made
  (orchestrator cards only) and no optimization was attempted.
- Shared machine under load with low priority and a global lock; all runs were
  serialized, but interference cannot be excluded. 100-sample defaults are far
  stronger than W2's smoke run, yet still not a perf gate.
- zcache-fs mount missing; the mandated fallback target dir was used.
- No commit, push, upload or source-file change was made by this card.
