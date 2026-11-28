#!/usr/bin/env -S uv run --script
# SPDX-License-Identifier: MIT
# Copyright (c) 2026 libphantom contributors
# /// script
# requires-python = ">=3.11"
# ///
"""T-0300 batch driver for the implemented-surface differential.

Runs the same byte stream through two deterministic dumpers:

* Zig oracle: tools/surface-dump/ (pinned upstream vt Parser, width and encoders)
* Rust port:  tools/rust-dump/  (phantom-vt implemented bodies only)

Both emit `libphantom-parser-dump v1`; the formats are documented in
notes/parity/diff-fuzz.md. This script never writes to port/ or upstream/.
"""

from __future__ import annotations

import argparse
import difflib
import hashlib
import json
import os
import subprocess
import sys
from pathlib import Path

DEFAULT_ZIG = "/var/cache/zstd5/surface-dump-out/bin/surface-dump"
DEFAULT_RUST = "/var/cache/zstd5/libphantom-target/debug/phantom-surface-dump"


def lower_priority() -> None:
    try:
        os.nice(19)
    except OSError:
        pass
    try:
        subprocess.run(["ionice", "-c", "3", "-p", str(os.getpid())],
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=False)
    except OSError:
        pass


def select(corpus: Path, max_bytes: int, per_set_limit: int) -> list[Path]:
    chosen: list[Path] = []
    for name in ("edges", "generated"):
        root = corpus / name
        if root.is_dir():
            chosen.extend(sorted(p for p in root.rglob("*") if p.is_file()))
    for name in ("osc-initial", "osc-cmin", "parser-initial", "parser-cmin",
                 "stream-initial", "stream-cmin"):
        root = corpus / "upstream" / name
        if not root.is_dir():
            continue
        files = sorted(p for p in root.iterdir() if p.is_file())
        chosen.extend(files if name.endswith("-initial") else files[:per_set_limit])
    return [p for p in chosen if p.stat().st_size <= max_bytes]


def classify(diff: str) -> str:
    """OSC divergence shows up only as an osc_dispatch action present on one side.

    The low-level parser state machine is shared; a differing `osc_dispatch`
    means the OSC payload parser (T-0118, still incomplete) accepted or rejected
    the sequence differently. Everything else is a real unexplained diff.
    """
    minus = [ln[1:] for ln in diff.splitlines()
             if ln.startswith("-") and not ln.startswith("---")]
    plus = [ln[1:] for ln in diff.splitlines()
            if ln.startswith("+") and not ln.startswith("+++")]
    if not minus and not plus:
        return "identical"
    if len(minus) != len(plus):
        return "UNEXPLAINED"
    for a, b in zip(minus, plus):
        a_head, _, a_tail = a.rpartition(" ")
        b_head, _, b_tail = b.rpartition(" ")
        if a_head != b_head or {a_tail, b_tail} != {"osc_dispatch", "-"}:
            return "UNEXPLAINED"
    return "osc-command-divergence"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--corpus", type=Path,
                        default=Path("/var/cache/zstd5/t0300-corpus"))
    parser.add_argument("--out", type=Path,
                        default=Path("/var/cache/zstd5/t0300-results"))
    parser.add_argument("--max-bytes", type=int, default=8192)
    parser.add_argument("--per-set-limit", type=int, default=40)
    parser.add_argument("--zig-dump", default=DEFAULT_ZIG)
    parser.add_argument("--rust-dump", default=DEFAULT_RUST)
    parser.add_argument("--timeout", type=float, default=60.0)
    args = parser.parse_args(argv)

    lower_priority()
    args.out.mkdir(parents=True, exist_ok=True)
    inputs = select(args.corpus, args.max_bytes, args.per_set_limit)
    if not inputs:
        print("surface-fuzz: no inputs selected", file=sys.stderr)
        return 2

    counts: dict[str, int] = {"identical": 0, "osc-command-divergence": 0, "UNEXPLAINED": 0}
    rows: list[dict[str, object]] = []
    for src in inputs:
        data = src.read_bytes()
        digest = hashlib.sha256(data).hexdigest()
        result: dict[str, object] = {
            "path": str(src), "bytes": len(data), "sha256": digest,
            "zig_rc": None, "rust_rc": None, "identical": False, "class": "harness-error",
        }
        try:
            dumps = []
            for label, command in (("zig", args.zig_dump), ("rust", args.rust_dump)):
                target = args.out / f"{digest}.{label}.surface"
                proc = subprocess.run([command, str(src), str(target)],
                                      stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                      timeout=args.timeout, check=False)
                result[f"{label}_rc"] = proc.returncode
                if proc.returncode != 0:
                    result["class"] = "harness-error"
                    result["stderr"] = proc.stderr.decode("utf-8", "replace")[-500:]
                    dumps.append(None)
                else:
                    dumps.append(target.read_bytes())
            z, r = dumps
            if z is not None and r is not None:
                result["identical"] = z == r
                if z == r:
                    result["class"] = "identical"
                else:
                    diff = "".join(difflib.unified_diff(
                        z.decode("ascii").splitlines(keepends=True),
                        r.decode("ascii").splitlines(keepends=True),
                        fromfile="zig", tofile="rust", n=1,
                    ))
                    result["class"] = classify(diff)
                    result["diff_lines"] = len(diff.splitlines())
                    (args.out / f"{digest}.diff").write_text(diff, encoding="ascii")
            if z is None or r is None:
                counts["harness-error"] = counts.get("harness-error", 0) + 1
            else:
                counts[str(result["class"])] = counts.get(str(result["class"]), 0) + 1
        except (OSError, subprocess.TimeoutExpired) as exc:
            result["class"] = "harness-error"
            result["stderr"] = str(exc)
            counts["harness-error"] = counts.get("harness-error", 0) + 1
        rows.append(result)

    (args.out / "results.json").write_text(
        json.dumps({"summary": counts, "rows": rows}, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(counts, sort_keys=True))
    for row in rows:
        if row["class"] not in ("identical", "osc-command-divergence"):
            print(f"{row['class']}: {row['path']}", file=sys.stderr)
    return 0 if counts.get("UNEXPLAINED", 0) == 0 and counts.get("harness-error", 0) == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
