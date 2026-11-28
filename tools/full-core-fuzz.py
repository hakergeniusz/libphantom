#!/usr/bin/env -S uv run --script
# SPDX-License-Identifier: MIT
# Copyright (c) 2026 libphantom contributors
# /// script
# requires-python = ">=3.11"
# ///
"""T-0305 batch driver: full-core screen-state differential (Zig vs Rust).

Runs the pinned upstream fuzz corpus and synthetic stateful sequences through
both `oracle-dump` (upstream Zig core) and `phantom-full-dump` (Rust core),
compares the libphantom-screen-dump v1 bytes, and records every diff with its
sha256-keyed raw dump pair. Never edits port/ or upstream/.
"""

from __future__ import annotations

import argparse
import difflib
import hashlib
import json
import os
import subprocess
import sys
from collections import Counter
from pathlib import Path

DEFAULT_ZIG = "/var/cache/zstd5/oracle-dump-out/bin/oracle-dump"
DEFAULT_RUST = "/var/cache/zstd5/libphantom-target/debug/phantom-full-dump"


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


def reason_codes(diff: str) -> list[str]:
    """Coarse, stable reason buckets for a unified diff of two screen dumps."""
    codes: set[str] = set()
    for line in diff.splitlines():
        if not line or line[0] not in "+-" or line.startswith(("---", "+++")):
            continue
        body = line[1:]
        if body.startswith("cursor "):
            codes.add("CURSOR")
        elif body.startswith("scrollback_len "):
            codes.add("SCROLLBACK_LEN")
        elif body.startswith("S ") or body.startswith("G "):
            codes.add("GRID_CELLS")
        elif body.startswith("T "):
            codes.add("STYLE_RUNS")
        elif body.startswith("W "):
            codes.add("WIDTH_RECORDS")
        elif body.startswith("K "):
            codes.add("KITTY")
        elif body.startswith("input_sha256 ") or body.startswith("size ") or body.startswith("libphantom-"):
            codes.add("HEADER")
        else:
            codes.add("OTHER")
    return sorted(codes)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--corpus", type=Path,
                        default=Path("upstream/test/fuzz-libghostty/corpus"))
    parser.add_argument("--synthetic", type=Path,
                        default=Path("/var/cache/zstd5/t0305-synthetic"))
    parser.add_argument("--out", type=Path,
                        default=Path("/var/cache/zstd5/t0305-results"))
    parser.add_argument("--rows", type=int, default=24)
    parser.add_argument("--cols", type=int, default=80)
    parser.add_argument("--scrollback", type=int, default=100)
    parser.add_argument("--mode", default="auto", choices=("auto", "slice", "scalar"))
    parser.add_argument("--zig-dump", default=DEFAULT_ZIG)
    parser.add_argument("--rust-dump", default=DEFAULT_RUST)
    parser.add_argument("--timeout", type=float, default=60.0)
    parser.add_argument("--limit", type=int, default=None, help="cap inputs per set")
    parser.add_argument("--keep-diffs", type=int, default=100,
                        help="max number of full raw diff files to retain")
    args = parser.parse_args(argv)

    lower_priority()
    args.out.mkdir(parents=True, exist_ok=True)

    sets: list[tuple[str, list[Path]]] = []
    for label, root in (("corpus", args.corpus), ("synthetic", args.synthetic)):
        if not root.is_dir():
            continue
        files = sorted(p for p in root.rglob("*") if p.is_file())
        if args.limit is not None:
            files = files[: args.limit]
        sets.append((label, files))
    if not sets:
        print("full-core-fuzz: no inputs selected", file=sys.stderr)
        return 2

    summary: Counter[str] = Counter()
    reason_hist: Counter[str] = Counter()
    rows: list[dict[str, object]] = []
    diffs_kept = 0

    for label, files in sets:
        for src in files:
            data = src.read_bytes()
            digest = hashlib.sha256(data).hexdigest()
            row: dict[str, object] = {
                "set": label,
                "path": str(src),
                "bytes": len(data),
                "sha256": digest,
                "zig_rc": None,
                "rust_rc": None,
                "identical": False,
                "class": "harness-error",
                "reasons": [],
            }
            dumps: list[bytes | None] = []
            for core, command in (("zig", args.zig_dump), ("rust", args.rust_dump)):
                target = args.out / f"{digest}.{core}.dump"
                try:
                    proc = subprocess.run(
                        [command, str(src), str(target), str(args.rows), str(args.cols),
                         str(args.scrollback), args.mode],
                        stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                        timeout=args.timeout, check=False,
                    )
                except (OSError, subprocess.TimeoutExpired) as exc:
                    row[f"{core}_rc"] = -1
                    row["class"] = "harness-error"
                    row["stderr"] = str(exc)
                    dumps.append(None)
                    continue
                row[f"{core}_rc"] = proc.returncode
                if proc.returncode != 0:
                    stderr = proc.stderr.decode("utf-8", "replace")[-800:]
                    row["stderr"] = stderr
                    if core == "rust" and "not yet implemented" in stderr:
                        row["class"] = "rust-todo-panic"
                        marker = next(
                            (ln.strip() for ln in stderr.splitlines() if "panicked at" in ln),
                            "unknown todo!() site",
                        )
                        row["todo_site"] = marker
                    else:
                        row["class"] = "harness-error"
                    dumps.append(None)
                else:
                    dumps.append(target.read_bytes())
            z, r = dumps
            if z is not None and r is not None:
                row["identical"] = z == r
                if z == r:
                    row["class"] = "identical"
                    summary["identical"] += 1
                else:
                    diff = "".join(difflib.unified_diff(
                        z.decode("ascii").splitlines(keepends=True),
                        r.decode("ascii").splitlines(keepends=True),
                        fromfile="zig", tofile="rust", n=1,
                    ))
                    reasons = reason_codes(diff)
                    row["class"] = "diff"
                    row["reasons"] = reasons
                    row["diff_lines"] = len(diff.splitlines())
                    for reason in reasons:
                        reason_hist[reason] += 1
                    summary["diff"] += 1
                    if diffs_kept < args.keep_diffs:
                        (args.out / f"{digest}.diff").write_text(diff, encoding="ascii")
                        (args.out / f"{digest}.zig.dump").write_bytes(z)
                        (args.out / f"{digest}.rust.dump").write_bytes(r)
                        diffs_kept += 1
            else:
                summary[str(row["class"])] += 1
            rows.append(row)

    result = {
        "summary": dict(summary),
        "reason_histogram": dict(reason_hist),
        "rows": rows,
    }
    (args.out / "results.json").write_text(
        json.dumps(result, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"summary": dict(summary), "reason_histogram": dict(reason_hist)},
                     sort_keys=True))
    gate_ok = (
        summary.get("harness-error", 0) == 0
        and summary.get("diff", 0) == 0
        and summary.get("rust-todo-panic", 0) == 0
    )
    return 0 if gate_ok else 1


if __name__ == "__main__":
    sys.exit(main())
