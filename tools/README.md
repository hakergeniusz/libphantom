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

## Screen-state dump format (contract for tools/diff-dump.py)

Both cores (upstream Zig oracle and Rust `phantom-vt`) must emit **the same
bytes** for the same input stream and terminal size. Format v1 is plain ASCII,
LF line endings, a trailing LF, no timestamps, no paths, no locale-dependent
formatting, and decimal integers without leading zeros.

```
libphantom-screen-dump v1
input_sha256 <64 lowercase hex of the replayed input bytes>
size <rows> <cols>
cursor <row> <col> <visible:0|1>
scrollback_len <n>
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
- Header and `END` are always present; there are no blank or comment lines.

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
