<!-- SPDX-License-Identifier: MIT -->
<!-- Upstream pin c4b980bff796ec248a395241593779c5bfa08a29 -->

# Parallel / resumable T-0310 gate driver

`tools/full-core-fuzz-parallel.py` is a wrapper around the untouched strict
comparator `tools/full-core-fuzz.py`. It imports that module's
`reason_codes()` and `lower_priority()`, invokes the same two dumper
binaries with the same arguments and timeout, and writes the same
`results.json` schema with rows in the same input order. The original
harness was not modified.

## When to use

Use it for any future full-core re-gate. Each input is independent and dump
paths are sha256-keyed, so N inputs can run at once. The pathological
`parser-cmin` inputs with a 600 s budget no longer serialise the wave.

## Usage

```sh
/usr/bin/nice -n 19 /usr/bin/ionice -c 3 uv run --script tools/full-core-fuzz-parallel.py \
  --corpus upstream/test/fuzz-libghostty/corpus \
  --synthetic /var/cache/zstd5/t0305-synthetic \
  --out /var/cache/zstd5/<wave-dir> \
  --rows 24 --cols 80 --scrollback 100 --mode auto \
  --timeout 600 --keep-diffs 150 --workers 4
```

Re-run the same command to resume: inputs with a verified `rc=0/0` entry in
`resume-manifest.jsonl` and both dump files present are reused; everything
else is rerun. `--no-resume` forces a clean run. A killed or interrupted run
leaves the previous manifest intact, so no half-written dump is ever trusted.

## Equivalence evidence (2026-11-29)

On the first 8 corpus + 8 synthetic inputs:

| Run | `results.json` |
|---|---|
| sequential `full-core-fuzz.py` | baseline |
| parallel, `--workers 4` | byte-identical to baseline |
| resumed from manifest, `--workers 4` | byte-identical to baseline |

Retained `.diff` files were also byte-identical. Reason histogram and
summary matched exactly (13 identical / 3 diff). Exit codes follow the original
gate: 0 only when diff / harness-error / rust-todo-panic are all zero.
