<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors (MIT). Upstream pin c4b980bff796ec248a395241593779c5bfa08a29. -->
<!-- Analysis/report document, not ported source. -->

# T-0303 - W3 criterion benchmark numbers (measurement only)

Date: 2026-11-28. Upstream pin: `c4b980bff796ec248a395241593779c5bfa08a29`
(verified with `git -C upstream rev-parse HEAD`); worktree HEAD
`a8c24b81810e9ede01ebcc2f8571480eb875ff27`. Target crate:
`port/phantom-corpus`, bench target `benches/synthetic.rs`.

## 1. Scope decision

The card allows a new tiny parser/OSC/unicode bench only if all existing benches
are gated on `todo!()` bodies. They are not: `port/phantom-corpus/benches/synthetic.rs`
carries provenance for `src/synthetic/{Bytes,Utf8,Kitty,Osc}.zig`,
`src/synthetic/cli/Styled.zig` and `src/benchmark/PageCompression.zig` @ the pin,
and all six of its functions call ported generator/LZ4 bodies (ported under
T-0117). **No new bench file was added and no source file was changed.** The
separate consumer-seam benches (`port/phantom-corpus/src/benchmark/seams.rs`)
still call `todo!()` parser/OSC/unicode/screen backends and are `#[ignore]`; they
are explicitly out of this measurement and are not reported as numbers.

## 2. Environment and cache pre-flight

- Pre-flight: `mountpoint -q /mnt/bad-computer/rust-build-cache/libphantom` returned
  MISSING. Per the card and `tasks/BUILD-PROTOCOL.md` the fallback
  `CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target` was used; the mount was
  never debugged or remounted and no non-regenerable data was written there.
- Machine: Linux 7.3.5-zen1-1-zen x86_64, 12 CPUs, Intel Core i5-12400F
  (6 cores / 12 threads, scaling 79%).
- Toolchain: rustc 1.100.0 (Arch Linux), cargo 1.100.0; criterion 0.5.1 from
  `port/Cargo.lock`; `cargo bench` default `bench` profile (optimized).
- Memory at pre-flight: 16 GiB total, ~4.6 GiB available (`free -m`);
  load average 16.55 / 9.11 / 8.35 (other agents were porting in parallel).
- CPU control: every heavy command ran under `flock -x tasks/build.lock` with
  `nice -n 19 ionice -c 3`. Upstream was read-only throughout.
- Snapshot before authoritative runs: `tools/snapshot.sh` ->
  `/var/cache/zstd5/libphantom-snapshots/20261128T153341Z` (HEAD
  `a8c24b81810e9ede01ebcc2f8571480eb875ff27`, uncommitted patch 0 lines; the
  untracked `tasks/PROMPT-W25.md` from another agent is not in `git diff`).
- Criterion found no gnuplot and used the plotters backend. Raw benchmark output
  (compiler warnings filtered) is in `notes/parity/bench-raw.txt`.

## 3. Exact commands and exit codes

All commands ran from `/home/hakergeniusz/Projects/libphantom` unless noted.
Shell tool timeouts are in milliseconds.

1. `nice -n 19 ionice -c 3 bash tools/snapshot.sh` -> exit 0
   (timeout 120000 ms).
2. From `port/`: `flock -x /home/hakergeniusz/Projects/libphantom/tasks/build.lock -c 'CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target nice -n 19 ionice -c 3 cargo bench -p phantom-corpus --bench synthetic --no-run'`
   -> exit 0 (timeout 600000 ms), finished with "Finished `bench` profile [optimized] ... in 9.52s".
3. From `port/`: `flock -x /home/hakergeniusz/Projects/libphantom/tasks/build.lock -c 'CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target nice -n 19 ionice -c 3 cargo bench -p phantom-corpus --bench synthetic -- --warm-up-time 0.3 --measurement-time 0.6 --sample-size 10'`
   -> exit 0 (timeout 300000 ms); full stdout+stderr captured in
   `/tmp/ai-agent/t0303-bench-run.log` (scratch, ephemeral).
4. From `port/`: `flock -x /home/hakergeniusz/Projects/libphantom/tasks/build.lock -c 'CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target nice -n 19 ionice -c 3 cargo test --workspace'`
   -> exit 0 (timeout 600000 ms); 25 `test result:` lines sum to
   **1,876 passed, 0 failed, 48 ignored** (doc-tests add 0).

## 4. Numbers

Criterion reports `[lower bound, median, upper bound]`; the median column is the
headline number. `ns/op` and `ops/s` are derived from the median
(`ns = µs * 1000`; `ops/s = 1 / (median seconds)`). Nominal MB/s uses the fixed
buffer/iter sizes in the bench source (4096 B for bytes/utf8/styled, 8192 B for
kitty, 1024 B for osc, 400 KiB for LZ4) and is a derived throughput, not a
criterion measurement. The styled generator's emitted length varies, so its
MB/s is capacity-based only.

| Bench | Median (95% CI) | ns/op (median) | ops/s (median) | Nominal MB/s |
|---|---|---:|---:|---:|
| `synthetic/bytes` | 4.0084 us [3.8424, 4.2228] | 4,008.4 | 249,476 | 1,022 |
| `synthetic/utf8` | 38.292 us [36.752, 40.759] | 38,292 | 26,115 | 107 |
| `synthetic/kitty` | 5.6664 us [5.6335, 5.7113] | 5,666.4 | 176,479 | 1,446 |
| `synthetic/osc` | 151.22 ns [150.39, 152.64] | 151.22 | 6,612,882 | 6,772 |
| `synthetic/styled` | 21.955 us [20.642, 23.320] | 21,955 | 45,548 | 187 |
| `benchmark/page-compression/compress` | 42.232 us [41.277, 44.102] | 42,232 | 23,679 | 9,699 |
| `benchmark/page-compression/decompress` | 27.187 us [25.427, 29.196] | 27,187 | 36,782 | 15,066 |

Every bench had exactly one high outlier, except `page-compression/compress`
(two high severe). No baseline comparison or performance regression analysis was
run; this is a smoke-level measurement only.

## 5. Order-of-magnitude comparison with upstream numbers

- `upstream/src/benchmark/` contains tooling and instructions but **no checked-in
  timings** (`upstream/src/benchmark/AGENTS.md:20-48` says to use `hyperfine`
  against `ghostty-bench ... --data <path>` built with `-Doptimize=ReleaseFast`,
  reusing identical inputs; no branch measurements are stored).
- The only numeric upstream performance figures found are release notes at
  `upstream/dist/doxygen/pages/release-notes.md:43-48,79-96`:
  - release 1.0.1: with a 1,000-line scrollback limit, ASCII throughput went
    from **298 to 1,983 MB/s on Linux** (6.7x) and from **2,214 to 4,093 MB/s on
    macOS** (1.8x);
  - glibc `memset`/`memcpy`/`memmove`: ASCII with no scrollback 23% faster on
    arm64 and 10% faster on x86_64; resizing 4-10% faster;
  - OSC 8 hyperlink output 1.3x faster; erase-heavy streams 3-6% faster;
    style-heavy streams up to 5% faster (CSI parsing); invalid-sequence UTF-8
    decoding 6-10% faster.
- Comparison: our measured iterations span ~151 ns (OSC generator) to ~38 us
  (UTF-8 generator), i.e. nominal 0.1-6.8 GB/s. Upstream's documented
  end-to-end ASCII stream throughput is 0.3-4.1 GB/s, so the generator/LZ4
  numbers are in the **same order of magnitude** (within roughly one decade)
  as upstream's terminal-stream throughput. The 400 KiB all-zero LZ4 codec
  benches run at ~9.7 GB/s compress and ~15 GB/s decompress, about one order of
  magnitude faster than upstream's full terminal path, which is expected for a
  pure memory-bound codec on highly compressible data. This is context, not a
  parity verdict: different workload (generation/codec vs parser+screen),
  different binary (Rust `bench` profile vs Zig `ReleaseFast`), different
  hardware and a 1.0.1-era upstream release, and no upstream oracle binary was
  built in this card.

## 6. Limitations / blockers

- Short run by design: 0.3 s warm-up, 0.6 s measurement, 10 samples per bench.
  Confidence intervals and outliers are reported above; these are not stable
  baselines for a perf gate. Longer runs should precede any optimization card.
- Shared machine at load average ~16; low priority and the global lock reduce
  but do not eliminate interference.
- No upstream Zig oracle benchmark was run here (would need a `ReleaseFast`
  build and identical data per upstream AGENTS.md), so the comparison in
  section 5 is documentation-based and order-of-magnitude only.
- Parser/OSC-consumer/unicode/screen consumer benches remain unmeasurable while
  their `todo!()` backends are assigned to W1 cards (see
  `notes/coverage/T-0117.md`). No optimization or seam change was attempted.
- No push/upload and no commit were made.
