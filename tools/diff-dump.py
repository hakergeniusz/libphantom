#!/usr/bin/env -S uv run --script
# SPDX-License-Identifier: MIT
# Copyright (c) 2026 libphantom contributors
# /// script
# requires-python = ">=3.11"
# ///
"""Deterministic screen-state dump emitter / comparator for libphantom parity.

Drives a core-specific dump command with one byte stream and verifies that the
output follows the v1 dump contract documented in tools/README.md. The default
zig core is the oracle-dump driver in tools/oracle-dump/, built from the pinned
upstream vt API. A rust core must be supplied with --core-cmd until
phantom-vt ships a dump binary.
"""

from __future__ import annotations

import argparse
import difflib
import hashlib
import os
import shlex
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
TOOLS = REPO / "tools"
DEFAULT_ROWS = 24
DEFAULT_COLS = 80
DEFAULT_SCROLLBACK = 100
ZIG_FALLBACKS = (
    Path("/var/cache/zstd5/oracle-dump-out/bin/oracle-dump"),
    TOOLS / "oracle-dump" / "zig-out" / "bin" / "oracle-dump",
)


def fail(msg: str) -> int:
    print(f"diff-dump: {msg}", file=sys.stderr)
    return 2


def replay_bytes(data: bytes, stream_mode: str) -> bytes:
    """Upstream fuzz_stream.zig consumes byte 0 as slice/scalar selector."""
    if stream_mode == "auto" and data:
        return data[1:]
    return data


def default_core_cmd(core: str) -> str | None:
    if core == "zig":
        override = os.environ.get("LIBPHANTOM_ZIG_DUMP")
        if override:
            return f"{shlex.quote(override)} {{input}} {{dump}} {{rows}} {{cols}} {{scrollback}} {{mode}}"
        for candidate in ZIG_FALLBACKS:
            if candidate.is_file() and os.access(candidate, os.X_OK):
                return f"{shlex.quote(str(candidate))} {{input}} {{dump}} {{rows}} {{cols}} {{scrollback}} {{mode}}"
        return None
    override = os.environ.get("LIBPHANTOM_RUST_DUMP")
    if override:
        return f"{shlex.quote(override)} {{input}} {{dump}} {{rows}} {{cols}} {{scrollback}}"
    found = shutil.which("phantom-vt-dump")
    if found:
        return f"{shlex.quote(found)} {{input}} {{dump}} {{rows}} {{cols}} {{scrollback}}"
    return None


def build_cmd(template: str, core: str, src: Path, dump: Path, args: argparse.Namespace) -> list[str]:
    values = {
        "input": shlex.quote(str(src)),
        "dump": shlex.quote(str(dump)),
        "output": shlex.quote(str(dump)),
        "rows": shlex.quote(str(args.rows)),
        "cols": shlex.quote(str(args.cols)),
        "scrollback": shlex.quote(str(args.scrollback_bytes)),
        "mode": shlex.quote(args.stream_mode if core == "zig" else "slice"),
    }
    try:
        text = template.format(**values)
    except KeyError as exc:
        raise ValueError(f"unknown placeholder in --core-cmd: {exc}") from exc
    cmd = shlex.split(text)
    if not cmd:
        raise ValueError("empty --core-cmd")
    return cmd


def validate(dump: bytes, expected_hash: str, rows: int, cols: int) -> str:
    try:
        text = dump.decode("ascii")
    except UnicodeDecodeError as exc:
        raise ValueError(f"dump is not ASCII: {exc}") from exc
    if not text.endswith("\n"):
        raise ValueError("dump has no trailing LF")
    lines = text.split("\n")[:-1]
    # W3.5: v2 adds a K (Kitty) record after scrollback_len. Both versions use
    # the same byte-for-byte comparator; accepting v2 adds observability only.
    if not lines or lines[0] not in ("libphantom-screen-dump v1", "libphantom-screen-dump v2"):
        raise ValueError("missing v1/v2 header")
    if len(lines) < 6 or lines[-1] != "END":
        raise ValueError("missing END record")
    if lines[1] != f"input_sha256 {expected_hash}":
        raise ValueError(f"input_sha256 mismatch: {lines[1]}")
    if lines[2] != f"size {rows} {cols}":
        raise ValueError(f"size mismatch: {lines[2]}")
    if not lines[3].startswith("cursor ") or not lines[4].startswith("scrollback_len "):
        raise ValueError("missing cursor/scrollback_len records")
    if any(line == "" for line in lines):
        raise ValueError("blank line in dump")
    return text


def emit_one(core: str, src: Path, out_path: str | Path | None, args: argparse.Namespace) -> tuple[int, bytes | None]:
    template = getattr(args, "core_cmd", None) or default_core_cmd(core)
    if not template:
        if core == "zig":
            return fail(
                "oracle-dump not built; see tools/README.md 'diff dumper' for the build command"
            ), None
        return fail("no rust dump command; pass --core-cmd '... {input} {dump} {rows} {cols}'"), None

    data = src.read_bytes()
    replay = replay_bytes(data, args.stream_mode)
    expected = hashlib.sha256(replay).hexdigest()

    with tempfile.TemporaryDirectory(prefix="libphantom-dump-") as tmp:
        dump_path = Path(tmp) / "dump.txt"
        try:
            cmd = build_cmd(template, core, src, dump_path, args)
        except ValueError as exc:
            return fail(str(exc)), None
        try:
            proc = subprocess.run(
                cmd,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                timeout=args.timeout,
                check=False,
            )
        except (OSError, subprocess.TimeoutExpired) as exc:
            return fail(f"core command failed: {exc}"), None
        if proc.returncode != 0:
            detail = proc.stderr.decode("utf-8", "replace").strip()
            return fail(f"core command exited {proc.returncode}: {detail}"), None
        if not dump_path.is_file():
            return fail("core command did not write the dump file"), None
        dump = dump_path.read_bytes()

    try:
        validate(dump, expected, args.rows, args.cols)
    except ValueError as exc:
        return fail(f"invalid dump from {core} core: {exc}"), None

    if out_path is not None:
        text = str(out_path)
        if text == "-":
            sys.stdout.buffer.write(dump)
        else:
            Path(out_path).write_bytes(dump)
    return 0, dump


def diff_dumps(a_text: str, b_text: str, context: int) -> int:
    if a_text == b_text:
        print("dumps identical")
        return 0
    lines = difflib.unified_diff(
        a_text.splitlines(keepends=True),
        b_text.splitlines(keepends=True),
        fromfile="a",
        tofile="b",
        n=context,
    )
    sys.stdout.writelines(lines)
    return 1


def compare_pair(args: argparse.Namespace, src: Path, out_override: str | Path | None = None) -> int:
    with tempfile.TemporaryDirectory(prefix="libphantom-compare-") as tmp:
        a_path = Path(tmp) / "zig.dump"
        b_path = Path(tmp) / "rust.dump"
        rc, a_dump = emit_one("zig", src, a_path, args)
        if rc != 0:
            return rc
        rc, b_dump = emit_one("rust", src, b_path, args)
        if rc != 0:
            return rc
        assert a_dump is not None and b_dump is not None
        out_target = out_override if out_override is not None else args.out
        if out_target:
            outdir = Path(out_target)
            if outdir.is_dir() or str(out_target).endswith("/"):
                outdir.mkdir(parents=True, exist_ok=True)
                (outdir / "zig.dump").write_bytes(a_dump)
                (outdir / "rust.dump").write_bytes(b_dump)
            else:
                Path(str(out_target) + ".zig.dump").write_bytes(a_dump)
                Path(str(out_target) + ".rust.dump").write_bytes(b_dump)
        return diff_dumps(
            a_dump.decode("ascii"), b_dump.decode("ascii"), args.context
        )


def corpus_files(root: Path) -> list[Path]:
    return sorted(
        p
        for p in root.rglob("*")
        if p.is_file() and p.name != "manifest.json" and not p.name.startswith(".")
    )


def run_corpus(args: argparse.Namespace) -> int:
    root = Path(args.corpus)
    if not root.is_dir():
        return fail(f"corpus directory not found: {root}")
    files = corpus_files(root)
    if args.limit is not None:
        files = files[: args.limit]
    if not files:
        return fail(f"no corpus files under {root}")
    outdir = Path(args.out) if args.out else TOOLS / "samples"
    outdir.mkdir(parents=True, exist_ok=True)

    failures = 0
    for src in files:
        stem = src.stem or src.name
        label = f"{stem}.zig.dump"
        if args.compare:
            rc = compare_pair(args, src, outdir / f"{stem}.pair")
        else:
            rc, _ = emit_one("zig", src, outdir / label, args)
        if rc != 0:
            failures += 1
            print(f"diff-dump: FAILED {src}", file=sys.stderr)
    if failures:
        return 1
    print(f"diff-dump: {len(files)} corpus input(s) processed -> {outdir}")
    return 0


COMMON_SPECS: tuple[tuple[tuple[str, ...], dict], ...] = (
    (("--oracle-only",), {"action": "store_true", "help": "emit only the upstream zig dump"}),
    (("--compare",), {"action": "store_true", "help": "emit both cores and diff them"}),
    (("--corpus",), {"metavar": "DIR", "help": "batch mode: emit a dump per file in DIR"}),
    (("--out", "--output"), {"dest": "out", "metavar": "PATH", "help": "output file, '-' for stdout, or dir in batch mode"}),
    (("--input",), {"metavar": "FILE", "help": "byte-stream input file"}),
    (("--hex",), {"metavar": "HEX", "help": "input bytes as hex (alternative to --input)"}),
    (("--rows",), {"type": int, "default": DEFAULT_ROWS, "help": f"terminal rows (default {DEFAULT_ROWS})"}),
    (("--cols",), {"type": int, "default": DEFAULT_COLS, "help": f"terminal columns (default {DEFAULT_COLS})"}),
    (("--scrollback-bytes",), {"type": int, "default": DEFAULT_SCROLLBACK, "help": f"max scrollback bytes (default {DEFAULT_SCROLLBACK})"}),
    (("--stream-mode",), {"choices": ("auto", "slice", "scalar"), "default": "auto", "help": "auto mirrors fuzz_stream.zig: byte 0 selects slice/scalar"}),
    (("--core-cmd",), {"metavar": "TEMPLATE", "help": "core command template: {input} {dump} {rows} {cols} {scrollback} {mode}"}),
    (("--timeout",), {"type": float, "default": 120.0, "help": "per-core timeout in seconds (default 120)"}),
    (("--context",), {"type": int, "default": 3, "help": "unified diff context lines (default 3)"}),
    (("--limit",), {"type": int, "help": "max corpus files in batch mode"}),
)


def add_common(parser: argparse.ArgumentParser, *, suppress: bool = False) -> None:
    for flags, kwargs in COMMON_SPECS:
        opts = dict(kwargs)
        if suppress:
            opts["default"] = argparse.SUPPRESS
        parser.add_argument(*flags, **opts)


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="diff-dump.py",
        description=(
            "Emit deterministic libphantom-screen-dump v1 text from a byte "
            "stream and compare upstream oracle (zig) with phantom-vt (rust)."
        ),
        epilog=(
            "Examples:\n"
            "  tools/diff-dump.py emit --core zig --input seed.bin --out -\n"
            "  tools/diff-dump.py --oracle-only --hex 48656c6c6f --out sample.dump\n"
            "  tools/diff-dump.py --compare --input seed.bin --out /tmp/dumps\n"
            "  tools/diff-dump.py --corpus /var/cache/zstd5/libphantom-corpus "
            "--out /var/cache/zstd5/libphantom-dumps --limit 5\n"
            "  tools/diff-dump.py compare --a zig.dump --b rust.dump"
        ),
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    add_common(parser)

    sub = parser.add_subparsers(dest="cmd")
    emit = sub.add_parser("emit", help="emit one dump (use --core zig|rust)")
    emit.add_argument("--core", choices=("zig", "rust"), required=True)
    add_common(emit, suppress=True)
    cmp = sub.add_parser("compare", help="compare two existing dump files")
    cmp.add_argument("--a", required=True, metavar="DUMP_A")
    cmp.add_argument("--b", required=True, metavar="DUMP_B")
    add_common(cmp, suppress=True)
    return parser


def main(argv: list[str] | None = None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)
    for name, default in {
        "oracle_only": False,
        "compare": False,
        "corpus": None,
        "out": None,
        "input": None,
        "hex": None,
        "rows": DEFAULT_ROWS,
        "cols": DEFAULT_COLS,
        "scrollback_bytes": DEFAULT_SCROLLBACK,
        "stream_mode": "auto",
        "core_cmd": None,
        "timeout": 120.0,
        "context": 3,
        "limit": None,
    }.items():
        setattr(args, name, getattr(args, name, default))
    if args.rows < 1 or args.cols < 1 or args.scrollback_bytes < 0:
        return fail("rows/cols must be positive and scrollback non-negative")

    if args.cmd == "compare":
        text_a = Path(args.a).read_text(encoding="ascii")
        text_b = Path(args.b).read_text(encoding="ascii")
        return diff_dumps(text_a, text_b, args.context)

    if args.cmd == "emit":
        src_arg = args.input
        hex_arg = args.hex
        if src_arg and hex_arg:
            return fail("use either --input or --hex")
        with tempfile.TemporaryDirectory(prefix="libphantom-input-") as tmp:
            if hex_arg:
                try:
                    raw = bytes.fromhex("".join(hex_arg.split()))
                except ValueError as exc:
                    return fail(f"invalid --hex: {exc}")
                src = Path(tmp) / "seed.bin"
                src.write_bytes(raw)
            elif src_arg:
                src = Path(src_arg)
                if not src.is_file():
                    return fail(f"input not found: {src}")
            else:
                return fail("emit needs --input or --hex")
            rc, _ = emit_one(args.core, src, args.out or "-", args)
            return rc

    if args.corpus:
        return run_corpus(args)

    if args.oracle_only or args.compare:
        src_arg, hex_arg = args.input, args.hex
        if src_arg and hex_arg:
            return fail("use either --input or --hex")
        with tempfile.TemporaryDirectory(prefix="libphantom-input-") as tmp:
            if hex_arg:
                try:
                    raw = bytes.fromhex("".join(hex_arg.split()))
                except ValueError as exc:
                    return fail(f"invalid --hex: {exc}")
                src = Path(tmp) / "seed.bin"
                src.write_bytes(raw)
            elif src_arg:
                src = Path(src_arg)
                if not src.is_file():
                    return fail(f"input not found: {src}")
            else:
                return fail("shortcut needs --input or --hex")
            if args.compare:
                return compare_pair(args, src)
            rc, _ = emit_one("zig", src, args.out or "-", args)
            return rc

    parser.print_help()
    return 2


if __name__ == "__main__":
    sys.exit(main())
