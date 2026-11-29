#!/usr/bin/env -S uv run --script
# SPDX-License-Identifier: MIT
# Copyright (c) 2026 libphantom contributors
# /// script
# requires-python = ">=3.11"
# ///
"""Parallel + resumable T-0310 full-core differential driver.

This is a WRAPPER, not a replacement: tools/full-core-fuzz.py is left byte-for-byte
untouched. It imports that module's reason_codes()/lower_priority() so reason
buckets and priority handling are literally the same functions, runs the same
two dumper commands with the same arguments and timeout, and emits the same
results.json schema with rows in the same input order.

Inputs are independent and outputs are sha256-keyed, so each input can be run
N-wide. A resume manifest stores both dumper return codes; a row is reused only
when the manifest proves rc=0/0 and both dump files still exist. No stale or
half-written dump is ever trusted.
"""

from __future__ import annotations

import argparse
import difflib
import hashlib
import importlib.util
import json
import subprocess
import sys
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
_spec = importlib.util.spec_from_file_location("full_core_fuzz", HERE / "full-core-fuzz.py")
assert _spec is not None and _spec.loader is not None
_session = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_session)

reason_codes = _session.reason_codes
lower_priority = _session.lower_priority
DEFAULT_ZIG = _session.DEFAULT_ZIG
DEFAULT_RUST = _session.DEFAULT_RUST


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--corpus", type=Path,
                        default=Path("upstream/test/fuzz-libghostty/corpus"))
    parser.add_argument("--synthetic", type=Path,
                        default=Path("/var/cache/zstd5/t0305-synthetic"))
    parser.add_argument("--out", type=Path,
                        default=Path("/var/cache/zstd5/t0310-results"))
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
    parser.add_argument("--workers", type=int, default=4,
                        help="number of independent inputs processed at once")
    parser.add_argument("--no-resume", dest="resume", action="store_false",
                        help="ignore a prior resume manifest and rerun every input")
    parser.set_defaults(resume=True)
    return parser


def seed_row(label: str, src: Path, data: bytes, digest: str) -> dict[str, object]:
    return {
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


def classify(row: dict[str, object], z: bytes | None, r: bytes | None) -> None:
    if z is not None and r is not None:
        row["identical"] = z == r
        if z == r:
            row["class"] = "identical"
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
    else:
        row["class"] = "harness-error"


def run_one(args, label: str, src: Path, data: bytes, digest: str) -> tuple[dict[str, object], dict[str, object]]:
    row = seed_row(label, src, data, digest)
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
    classify(row, dumps[0], dumps[1])
    manifest = {
        "sha256": digest,
        "zig_rc": row["zig_rc"],
        "rust_rc": row["rust_rc"],
    }
    return row, manifest


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    if args.workers < 1:
        print("full-core-fuzz-parallel: --workers must be >= 1", file=sys.stderr)
        return 2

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

    manifest_path = args.out / "resume-manifest.jsonl"
    manifest: dict[str, dict[str, object]] = {}
    if args.resume and manifest_path.is_file():
        for line in manifest_path.read_text(encoding="utf-8").splitlines():
            if not line.strip():
                continue
            entry = json.loads(line)
            manifest[str(entry["sha256"])] = entry

    work: list[tuple[str, Path, bytes, str]] = []
    for label, files in sets:
        for src in files:
            data = src.read_bytes()
            digest = hashlib.sha256(data).hexdigest()
            work.append((label, src, data, digest))

    # Dump paths are sha-keyed, but two distinct corpus files may have
    # identical bytes. Results must stay keyed by (sha, path) so each input
    # keeps its own row/path even when its dump is shared.
    def row_key(label: str, src: Path, digest: str) -> tuple[str, str, str]:
        return (label, str(src), digest)

    def reusable(digest: str) -> bool:
        entry = manifest.get(digest)
        if entry is None or entry.get("zig_rc") != 0 or entry.get("rust_rc") != 0:
            return False
        return ((args.out / f"{digest}.zig.dump").is_file()
                and (args.out / f"{digest}.rust.dump").is_file())

    todo = [(label, src, data, digest) for label, src, data, digest in work
            if not reusable(digest)]
    print(f"full-core-fuzz-parallel: {len(work)} inputs, {len(work) - len(todo)} reused, "
          f"{len(todo)} to run with {args.workers} workers", file=sys.stderr, flush=True)

    results: dict[str, tuple[dict[str, object], dict[str, object]]] = {}
    with ThreadPoolExecutor(max_workers=args.workers) as pool:
        futures = [pool.submit(run_one, args, label, src, data, digest)
                   for label, src, data, digest in todo]
        for (label, src, data, digest), future in zip(todo, futures):
            row, entry = future.result()
            results[row_key(label, src, digest)] = (row, entry)

    summary: Counter[str] = Counter()
    reason_hist: Counter[str] = Counter()
    rows: list[dict[str, object]] = []
    new_manifest: list[dict[str, object]] = []
    diffs_kept = 0
    for label, src, data, digest in work:
        key = row_key(label, src, digest)
        if key in results:
            row, entry = results[key]
            new_manifest.append(entry)
        else:
            row = seed_row(label, src, data, digest)
            # The manifest proved rc=0/0 for both dumpers on the earlier run.
            entry = manifest[digest]
            row["zig_rc"] = entry["zig_rc"]
            row["rust_rc"] = entry["rust_rc"]
            z = (args.out / f"{digest}.zig.dump").read_bytes()
            r = (args.out / f"{digest}.rust.dump").read_bytes()
            classify(row, z, r)
            new_manifest.append({"sha256": digest, "zig_rc": 0, "rust_rc": 0})
        rows.append(row)
        summary[str(row["class"])] += 1
        for reason in row.get("reasons", []):
            reason_hist[str(reason)] += 1
        if row["class"] == "diff" and diffs_kept < args.keep_diffs:
            z = (args.out / f"{digest}.zig.dump").read_bytes()
            r = (args.out / f"{digest}.rust.dump").read_bytes()
            diff = "".join(difflib.unified_diff(
                z.decode("ascii").splitlines(keepends=True),
                r.decode("ascii").splitlines(keepends=True),
                fromfile="zig", tofile="rust", n=1))
            (args.out / f"{digest}.diff").write_text(diff, encoding="ascii")
            diffs_kept += 1

    (args.out / "results.json").write_text(
        json.dumps({"summary": dict(summary), "reason_histogram": dict(reason_hist),
                    "rows": rows}, indent=2) + "\n", encoding="utf-8")
    manifest_path.write_text(
        "".join(json.dumps(e, sort_keys=True) + "\n" for e in new_manifest), encoding="utf-8")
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
