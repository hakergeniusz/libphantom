<!-- SPDX-License-Identifier: MIT -->
<!-- Copyright (c) 2026 libphantom contributors -->

# libphantom parity tooling (W0, T-0005a)

These scripts support the W1/W3 port. They are new files under the normal-port
license (SPDX MIT); provenance headers on *ported* files remain the audit trail.
No clean-room attestations exist or are needed.

| Tool | Purpose | Status |
|---|---|---|
| `cache-pack.sh` | zcache-fs fallback packer (`zstd -5`, content-hash manifest) | implemented, smoke-tested |
| `test-runner.sh` | workspace `cargo test` via build lock, per-crate JSON results | implemented, help + dry run verified; real run waits for T-0006 |
| `corpus-gen.py` | deterministic seedable byte-stream corpus (uv/Python, stdlib only) | implemented, help + two-run determinism verified |
| `diff-dump.py` | screen-state dumper / diff harness | **contract below; implemented by a separate card** |

## Build-cache fallback rules (mandatory)

From `PLAN.md` section 9, `BASELINE.md`, and `tasks/BUILD-PROTOCOL.md`:

1. Preferred target dir is the zcache-fs mount
   `/mnt/bad-computer/rust-build-cache/libphantom/target-live`. Pre-flight is
   `mountpoint -q /mnt/bad-computer/rust-build-cache/libphantom`. On 2026-11-28
   it was **MISSING**; the mount is never probed further, debugged, or remounted.
2. Fallback for all cargo artifacts:
   `CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target`. Only regenerable data
   goes there. Nothing ever writes to `rust-build-cache/.raw/` or the raw sshfs
   path; both tools refuse source/target/output paths resolving into
   `/mnt/bad-computer`, `.raw/`, or `rust-build-cache/`.
3. All cargo/zig/test/pack commands run as
   `nice -n 19 ionice -c 3 <cmd>` (no exceptions).
4. Every compile/test holds the global lock for its whole duration:

   ```bash
   flock -x /home/hakergeniusz/Projects/libphantom/tasks/build.lock -c \
     'CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target nice -n 19 ionice -c 3 cargo test -p <crate>'
   ```

   `test-runner.sh` uses `flock -x -w` on the same file per crate;
   `cache-pack.sh` takes it non-blocking and refuses to run if cargo holds it.
5. Check `free -g` before a build; below 3 GB available, do not start.
   Machine-wide cap: 2 concurrent heavy builds, including the Zig oracle.
6. When needed, `cache-pack.sh` archives the fallback target into
   `/var/cache/zstd5/libphantom-archive` (individual `zstd -5` archives for
   files >= 1 MiB, ~1 MiB tarballs for smaller files, batched moves,
   content-hash-keyed `manifest.json`). Re-running is idempotent; content is
   addressed by SHA-256 so identical archives are reused. Empty `.pack.*`
   staging directories are harmless.

## tools/cache-pack.sh

```bash
tools/cache-pack.sh --help
tools/cache-pack.sh --source /var/cache/zstd5/libphantom-target \
    --archive-dir /var/cache/zstd5/libphantom-archive
tools/cache-pack.sh --source ... --dry-run          # plan only
```

Options: `--source DIR`, `--archive-dir DIR`, `--lock FILE`,
`--individual-min BYTES`, `--chunk-target BYTES`, `--batch-size N`,
`--dry-run`, `--help`.

`manifest.json` schema (version 1) has `version`, `created`, `source`,
`compression`, threshold fields, a `summary`, an `archives` object keyed by
archive name (kind, member count, unpacked bytes, archive SHA-256), and
`files_by_hash` keyed by each input file's SHA-256. Each hash maps to a list of
`{path, bytes, archive}` records, so duplicate content is represented once.
Archive names are `individual/<sha256>.zst` and `chunk/<joined-member-hash>.tar.zst`.

## tools/test-runner.sh

```bash
tools/test-runner.sh --help
tools/test-runner.sh --output /var/cache/zstd5/libphantom-tests.json
tools/test-runner.sh --output results.json --extra --release -- --nocapture
tools/test-runner.sh --output results.json --dry-run
```

Options: `--output FILE` (required), `--workspace-dir DIR` (default `port/`),
`--target-dir DIR`, `--lock FILE`, `--lock-wait SECONDS`, `--extra ARG`
(repeatable), `--dry-run`, `--` passthrough, `--help`.

The runner enumerates workspace members with `cargo metadata --no-deps`, runs
`cargo test --manifest-path <member>` once per crate under the build lock, and
writes a `libphantom-test-results/1` JSON with `target_dir`, `target_source`
(`zcache-fs` or `fallback`), per-crate `status`/`exit_code`/test counts /
`duration_ms` / log path, and a summary. Logs are written next to the JSON in
`<output>.logs/`. Exit code is 0 only when every crate passes. It does **not**
create a workspace; `port/` is owned by T-0006. As of this card the workspace
does not exist yet, so only `--help` and `--dry-run` (against a throwaway
workspace outside the repo) were exercised.

## tools/corpus-gen.py

Run through uv (the shebang does this automatically):

```bash
tools/corpus-gen.py --help
tools/corpus-gen.py --list-families
tools/corpus-gen.py --seed 42 --count 8 --max-bytes 65536 \
    --out-dir /var/cache/zstd5/libphantom-corpus
tools/corpus-gen.py --families edges,osc --dry-run
```

Stdlib only. Output defaults to `/var/cache/zstd5/libphantom-corpus`, outside
the repo; paths inside the repo and cache backing stores are refused.
Families:

- `upstream`: verbatim copy of the pinned upstream fuzz seeds under
  `upstream/test/fuzz-libghostty/corpus/` (stream-initial, osc-initial,
  osc-cmin, parser corpora, ...).
- `bytes`, `utf8`, `osc`, `kitty`: translations of
  `src/synthetic/Bytes.zig`, `Utf8.zig`, `Osc.zig`, `Kitty.zig` (including the
  invalid UTF-8 sequence table and the OSC valid/invalid kind catalogue).
- `ascii`, `erase`, `styled`, `hyperlink`: translations of the documented CLI
  stream shapes in `src/synthetic/cli/*.zig` (CRLF lines, screen clears with
  optional scrollback clear/line clears, SGR/OSC8 styled runs, one-link-per-line).
- `edges`: fixed catalogue plus seed-mixed streams of C0/C1 controls, CSI
  (subparameters, incomplete, many params, DEC private modes), OSC (BEL/ST,
  truncated, invalid), DCS/APC/PM/SOS, and malformed UTF-8.

Determinism: each family gets its own `random.Random(f"libphantom/{seed}/{family}")`,
so adding a family does not shift other families' streams. `manifest.json`
contains no timestamps and records seed, upstream SHA (read from `BASELINE.md`),
parameters, and per-file SHA-256. Randomness is Python Mersenne Twister, so
streams are seed-stable but are **not** byte-identical to Zig's `DefaultPrng`
for the same seed. Snapshot `.hex` files under `src/terminal/snapshot/testdata`
are serialized state, not input byte streams, and are intentionally excluded.
`src/synthetic` is read as a description only; no Zig is imported or executed.

## Screen-state dump format (v2 contract; extends v1)

Both cores (upstream Zig oracle and Rust `phantom-vt`) must emit **the same
bytes** for the same input stream and terminal size. Format v2 is plain ASCII,
LF line endings, a trailing LF, no timestamps, no paths, no locale-dependent
formatting, and decimal integers without leading zeros. v2 is strictly
additive over v1: every v1 record below keeps its exact bytes and position;
only the header version changes and one `K` record is inserted after
`scrollback_len` (T-0191, fuzz blocker B6).

```
libphantom-screen-dump v2
input_sha256 <64 lowercase hex of the replayed input bytes>
size <rows> <cols>
cursor <row> <col> <visible:0|1>
scrollback_len <n>
K <enabled> <total_bytes> <total_limit> <images> <placements> <loading> <dirty> <generation> <next_image_id> <next_internal_placement_id> <limits_file> <limits_shm> <limits_temp>
S <line> <cells>                         # n lines, oldest first
G <row> <cells>                          # exactly rows lines, 0-based top-down
W <area> <line> <col> <width>            # only cells whose width != 1
T <area> <line> <start> <end> <fg> <bg> <attrs> <link>
END
```

Rules:

- `area` is `S` (scrollback) or `G` (grid). `line`, `col`, `start`, `end` are
  0-based; `<end>` is inclusive. Order of records: all `S` lines, all `G` lines,
  then `W` records sorted by (area, line, col), then `T` runs sorted by
  (area, line, start).
- `<cells>` is exactly `cols` bracketed cells concatenated:
  `[<cell0>][<cell1>]...`. An empty cell is `[]`. Cell content is the stored
  codepoints in order (no Unicode normalization, no wide-glyph padding).
- Escaping inside a cell: printable ASCII `0x20..0x7E` is literal except
  `\`, `[`, `]` which become `\x5c`, `\x5b`, `\x5d`; C0/C1 and DEL become
  `\xNN`; other codepoints become `\uXXXX` or `\UXXXXXXXX` with lowercase hex.
- `W` records capture width/continuation semantics: 2 for a wide cell, 0 for
  its continuation cell. Absence means width 1.
- Colors: `default`, `idx:<0..255>`, `rgb:<rrggbb>` (lowercase), or `other`.
  `attrs` is a comma-sorted subset of
  `bold,dim,italic,underline,blink,reverse,hidden,strikethrough`, or `none`.
  `link` is `none` or `id:<sha256 of the URI bytes>` (hash avoids URI escaping
  ambiguity). `T` runs are emitted for every cell, including default styles.
- `K` is emitted exactly once by both cores, immediately after
  `scrollback_len`. It exposes `Screen.kitty_images` (upstream
  `src/terminal/Screen.zig:78`): `enabled` is `0|1` from
  `ImageStorage.enabled()`; `total_bytes` and `total_limit` are the byte
  ledger and limit; `images` and `placements` are map counts; `loading` is
  `0|1` for an in-progress chunked load; `dirty` is the change counter;
  `generation` is the content-mutation stamp; `next_image_id` and
  `next_internal_placement_id` are the allocators; and the last three fields
  are `0|1` for the `Limits` media flags `file`, `shared_memory` and
  `temporary_file` (the temp directory path is not emitted because it is a
  container path, not terminal state). Values are decimal, unsigned, and
  unmodified: no leniency, canonicalization or omission is applied. Because
  `generation` comes from a process-global counter, each dump is from a fresh
  dumper process.
- Header (`v2`) and `END` are always present; there are no blank or comment
  lines. An empty storage still emits a `K` record (all zeros except the
  configured limit, allocator start and media flags).

Suggested driver interface for `diff-dump.py` (another card owns the file):

```bash
tools/diff-dump.py emit --core zig|rust --input FILE --output FILE \
    --rows 24 --cols 80 [--core-cmd '... {input} {dump} {rows} {cols} ...']
tools/diff-dump.py compare --a DUMP_A --b DUMP_B [--context 3]
```

`emit` writes to stdout when `--output -`; `compare` exits 0 when dumps are
byte-identical, 1 on a diff, 2 on usage/harness error. Oracle invocation
details belong in `notes/oracle.md` (T-0002); until that file exists, this
section is the stable format contract, not a claim that dumps exist yet.

## Diff dumper (T-0005b)

`tools/diff-dump.py` implements the v1 subset of the contract above
(uv/Python 3.11+, stdlib only). It drives a core-specific dumper, verifies the
v1 header/size/hash, and compares two dumps byte-for-byte. It never edits a
core or rewrites the dump. T-0191 did **not** change this comparator: it still
gates on the `v1` header, so the v2 dumps emitted by both cores need a separate
orchestrator card to teach `diff-dump.py` the v2 header and `K` record without
weakening the byte-for-byte comparison. The full-core harness
(`tools/full-core-fuzz.py`) compares raw dumps directly and needs no change.

### Oracle dump driver

There was no ready-made upstream dump entry point. `tools/oracle-dump/` is a
small new Zig driver that imports the **pinned** upstream `ghostty-vt` module
via a lazy path dependency (`../../upstream`) and copies the
`fuzz_stream.zig` pattern: `Terminal.init`, `vtStream()`, first-byte slice vs
scalar selection, 24x80 and 100-byte scrollback defaults. New file, SPDX MIT
with project copyright; the provenance comment names the upstream harness.

Build it once (all Zig caches stay under `/var/cache/zstd5`; no cargo target
dir is involved, and `/mnt/bad-computer` is never touched):

```bash
flock -x /home/hakergeniusz/Projects/libphantom/tasks/build.lock -c '
  cd /home/hakergeniusz/Projects/libphantom/tools/oracle-dump &&
  ZIG_GLOBAL_CACHE_DIR=/var/cache/zstd5/zig-global-cache \
  nice -n 19 ionice -c 3 /var/cache/zstd5/zig-0.17/zig build \
    --cache-dir /var/cache/zstd5/zig-cache \
    --prefix /var/cache/zstd5/oracle-dump-out'
```

Driver interface:

```bash
oracle-dump <input> <output|-> <rows> <cols> [max_scrollback_bytes] [slice|scalar|auto]
```

`auto` (default) mirrors upstream exactly: byte 0 is a mode selector (even =
slice, odd = scalar) and the remaining bytes are replayed and hashed. With an
explicit `slice`/`scalar`, the whole input is replayed and hashed. `diff-dump.py`
uses the same rule, so the `input_sha256` check always refers to replayed bytes.

### CLI

```bash
tools/diff-dump.py --help
tools/diff-dump.py emit --core zig --input seed.bin --out - --rows 24 --cols 80
tools/diff-dump.py emit --core rust --input seed.bin --out rust.dump \
    --core-cmd 'phantom-vt-dump {input} {dump} {rows} {cols} {scrollback}'
tools/diff-dump.py --oracle-only --input seed.bin --out oracle.dump
tools/diff-dump.py --compare --input seed.bin --out /tmp/dump-pair/
tools/diff-dump.py compare --a oracle.dump --b rust.dump --context 3
tools/diff-dump.py --corpus /var/cache/zstd5/libphantom-corpus \
    --out /var/cache/zstd5/libphantom-dumps --limit 5
```

Global options: `--help`, `--oracle-only`, `--compare`, `--corpus DIR`,
`--out/--output PATH`, `--input FILE`, `--hex HEX`, `--rows`, `--cols`,
`--scrollback-bytes`, `--stream-mode {auto,slice,scalar}`, `--core-cmd`,
`--timeout`, `--context`, `--limit`. They work before or after `emit`/
`compare`. `--out -` means stdout for single emits; in `--compare` mode `--out`
is a directory (trailing `/`) or a path prefix, producing `<prefix>.zig.dump`
and `<prefix>.rust.dump`. Corpus mode skips `manifest.json`, emits one
`<stem>.zig.dump` per file and never writes into the corpus.

`--core-cmd` placeholders (`{input}`, `{dump}`/`{output}`, `{rows}`, `{cols}`,
`{scrollback}`, `{mode}`) are shell-quoted automatically. A Rust core is not
shipped yet; W3 should supply one via `--core-cmd`, wrapped in the global
build lock with `nice -n 19 ionice -c 3` and
`CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target`. Without a Rust command,
`--compare` exits 2 with an explicit message rather than silently passing.

### Sample evidence and limitations

Two oracle dumps are committed under `tools/samples/` (generated, no SPDX
header because the contract forbids non-record lines):

```bash
printf 'hello\r\n\033[1;31mred\033[0m\n\033[2Jdone\n' > /tmp/libphantom-simple.seed
tools/diff-dump.py --oracle-only --input /tmp/libphantom-simple.seed \
  --out tools/samples/simple.zig.dump --stream-mode slice --rows 6 --cols 20

printf 'a\033[1;31mBOLD\033[0m\n\033[42mgreen\033[0m\n\346\274\242\345\255\227 Z\n' \
  > /tmp/libphantom-rich.seed
tools/diff-dump.py emit --core zig --input /tmp/libphantom-rich.seed \
  --out tools/samples/rich.zig.dump --stream-mode slice --rows 3 --cols 12
```

`rich.zig.dump` exercises scrollback (`S` lines), wide cells (`W` records),
styled runs (`T` records) and cursor state. Verified on 2026-11-28: oracle
build exit 0; both emits exit 0; `compare` of identical files exit 0;
`--compare` without a Rust core exits 2; two-seed corpus batch exit 0. Details
and the W3 handoff are in `notes/T-0005b.md`. No Rust/phantom-vt dump exists
yet, so no cross-core parity claim is made here.
