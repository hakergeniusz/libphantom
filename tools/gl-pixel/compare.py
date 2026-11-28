#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
# Copyright (c) 2026 libphantom contributors (MIT)
"""T-0308: byte-exact pixel diff between the Zig oracle and Rust pixel dumps."""

import hashlib
import pathlib
import sys

PIPELINES = ["bg_color", "cell_bg", "cell_text", "image", "bg_image"]
W, H = 64, 32


def sha(path: pathlib.Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> int:
    if len(sys.argv) != 3:
        print(f"usage: {sys.argv[0]} ZIG_DIR RUST_DIR", file=sys.stderr)
        return 2
    zig, rust = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
    echo_z = (zig / "input_echo.bin").read_bytes()
    echo_r = (rust / "input_echo.bin").read_bytes()
    echo_equal = echo_z == echo_r
    print(f"INPUT echo_bytes={len(echo_z)} identical={echo_equal}")
    print(f"INPUT sha256 zig={hashlib.sha256(echo_z).hexdigest()}")
    print(f"INPUT sha256 rust={hashlib.sha256(echo_r).hexdigest()}")

    total_byte_diffs = 0
    total_pixel_diffs = 0
    max_delta = 0
    failures = []
    for state in range(3):
        for name in PIPELINES:
            rel = f"s{state}_{name}.rgba"
            a = (zig / rel).read_bytes()
            b = (rust / rel).read_bytes()
            if a[:8] != b"GLPIXEL1" or b[:8] != b"GLPIXEL1":
                failures.append(f"{rel}: bad header")
                continue
            pa, pb = a[8:], b[8:]
            if len(pa) != W * H * 4 or len(pb) != W * H * 4:
                failures.append(f"{rel}: bad length {len(pa)}/{len(pb)}")
                continue
            byte_diffs = sum(x != y for x, y in zip(pa, pb))
            pixel_diffs = sum(
                pa[i : i + 4] != pb[i : i + 4] for i in range(0, len(pa), 4)
            )
            delta = max((abs(x - y) for x, y in zip(pa, pb)), default=0)
            total_byte_diffs += byte_diffs
            total_pixel_diffs += pixel_diffs
            max_delta = max(max_delta, delta)
            nonblank = any(pa)
            print(
                f"FRAME {rel} bytes={len(pa)} nonblank={nonblank} "
                f"byte_diffs={byte_diffs} pixel_diffs={pixel_diffs} max_delta={delta} "
                f"sha256_zig={hashlib.sha256(pa).hexdigest()} "
                f"sha256_rust={hashlib.sha256(pb).hexdigest()}"
            )
            if byte_diffs or not nonblank:
                failures.append(rel)
    print(
        f"TOTAL frames=15 byte_diffs={total_byte_diffs} "
        f"pixel_diffs={total_pixel_diffs} max_channel_delta={max_delta}"
    )
    if failures:
        print("FAIL " + ",".join(failures))
        return 1
    if not echo_equal:
        print("FAIL input_echo_mismatch")
        return 1
    print("RESULT PASS zero_unexplained_pixel_diffs")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
