#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
# Copyright (c) 2026 libphantom contributors (MIT)
"""T-0308: prove verbatim GLSL identity and identical #include expansion.

Mirrors upstream src/renderer/opengl/shaders.zig processIncludes and the
port's build.rs processIncludes (same algorithm, byte-for-byte output).
"""

import hashlib
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
UP = ROOT / "upstream/src/renderer/shaders/glsl"
PORT = ROOT / "port/phantom-render/shaders/glsl"
HARNESS = ROOT / "tools/gl-pixel/zig-oracle/upstream/src/renderer/shaders/glsl"
PIPELINES = [
    ("full_screen.v.glsl", "bg_color.f.glsl"),
    ("full_screen.v.glsl", "cell_bg.f.glsl"),
    ("cell_text.v.glsl", "cell_text.f.glsl"),
    ("image.v.glsl", "image.f.glsl"),
    ("bg_image.v.glsl", "bg_image.f.glsl"),
]


def find_include(contents: bytes) -> int:
    """Only directives at the start of a line count (matches upstream)."""
    i = 0
    while i < len(contents):
        if contents[i:].startswith(b"#include") and (i == 0 or contents[i - 1] == 10):
            return i
        j = contents.find(b"\n#", i)
        if j < 0:
            return -1
        i = j + 1
    return -1


def expand(base: pathlib.Path, rel: str) -> bytes:
    contents = (base / rel).read_bytes()
    i = find_include(contents)
    if i < 0:
        return contents
    marker = b'#include "'
    if not contents[i:].startswith(marker):
        raise ValueError(f"malformed include in {rel}")
    start = i + len(marker)
    end = contents.index(b'"', start)
    name = contents[start:end].decode()
    included = expand(base, str(pathlib.Path(rel).parent / name))
    return contents[:i] + included + expand_suffix(base, contents[end + 1 :], rel)


def expand_suffix(base: pathlib.Path, contents: bytes, rel: str) -> bytes:
    i = find_include(contents)
    if i < 0:
        return contents
    marker = b'#include "'
    start = i + len(marker)
    end = contents.index(b'"', start)
    name = contents[start:end].decode()
    included = expand(base, str(pathlib.Path(rel).parent / name))
    return contents[:i] + included + expand_suffix(base, contents[end + 1 :], rel)


def sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def main() -> int:
    failed = False
    print(f"UP={UP.relative_to(ROOT)} PORT={PORT.relative_to(ROOT)}")
    glsl_files = sorted(p.name for p in UP.glob("*.glsl"))
    for name in glsl_files:
        a = (UP / name).read_bytes()
        b = (PORT / name).read_bytes()
        c = (HARNESS / name).read_bytes()
        ok = a == b == c
        failed |= not ok
        print(f"GLSL {name} bytes={len(a)} upstream==port==harness={ok} sha256={sha(a)}")
    for vertex, fragment in PIPELINES:
        for rel in (vertex, fragment):
            up_expanded = expand(UP, rel)
            port_expanded = expand(PORT, rel)
            ok = up_expanded == port_expanded
            failed |= not ok
            print(
                f"EXPANDED {rel} bytes={len(up_expanded)} identical={ok} "
                f"sha256={sha(up_expanded)}"
            )
    print("RESULT " + ("FAIL" if failed else "PASS all GLSL assets byte-identical"))
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
