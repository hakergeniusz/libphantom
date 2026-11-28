#!/usr/bin/env -S uv run --script
# SPDX-License-Identifier: MIT
# Copyright (c) 2026 libphantom contributors
# /// script
# requires-python = ">=3.11"
# ///
"""Deterministic synthetic STATEFUL sequences for the T-0305 full-core diff.

Every file starts with byte 0x00 so the fuzz-stream auto selector picks the
slice path; the remaining bytes are the replayed stream. No randomness.

Coverage families: modes, scroll regions, charsets, saved cursors, kitty
storage, and mixed stateful combinations that exercise the same seams.
"""

from __future__ import annotations

import argparse
from pathlib import Path

ESC = b"\x1b"
CSI = ESC + b"["


def seq(*parts: bytes) -> bytes:
    return b"\x00" + b"".join(parts)


def cases() -> dict[str, bytes]:
    c: dict[str, bytes] = {}
    # --- modes -------------------------------------------------------------
    c["01-decsc-decrc"] = seq(b"AAAA", ESC + b"7", b"BBB", ESC + b"8", b"CCC")
    c["02-cursor-visible"] = seq(CSI + b"?25l", b"hidden", CSI + b"?25h", b"shown")
    c["03-alt-screen-1049"] = seq(b"main", CSI + b"?1049h", b"alt", CSI + b"?1049l", b"back")
    c["04-alt-screen-47"] = seq(b"main", CSI + b"?47h", b"alt", CSI + b"?47l", b"back")
    c["05-origin-mode"] = seq(CSI + b"5;10r", CSI + b"?6h", b"X", CSI + b"1;1H", b"Y", CSI + b"?6l")
    c["06-wraparound-off"] = seq(CSI + b"?7l", b"A" * 25, CSI + b"?7h", b"B")
    c["07-insert-mode"] = seq(b"abcdef", CSI + b"1;1H", CSI + b"4h", b"XY", CSI + b"4l")
    c["08-linefeed-newline"] = seq(CSI + b"20h", b"a\nb", CSI + b"20l", b"c\nd")
    c["09-keypad-app"] = seq(CSI + b"?1h", b"x", CSI + b"?1l", b"y")
    c["10-autowrap-pending"] = seq(b"A" * 80, b"B", CSI + b"1;1H", b"Z")
    # --- scroll regions ----------------------------------------------------
    c["11-decstbm-up"] = seq(CSI + b"3;8r", CSI + b"1;1H", b"\n" * 12, b"bottom")
    c["12-decstbm-reset"] = seq(CSI + b"2;6r", b"one\n", CSI + b"r", b"two\n")
    c["13-su-sd"] = seq(b"top\n", b"mid\n", b"low\n", CSI + b"2S", b"afterSU", CSI + b"1T", b"afterSD")
    c["14-ind-ri"] = seq(b"a\n", ESC + b"D", b"b", ESC + b"M", b"c")
    c["15-scroll-narrow-region"] = seq(CSI + b"2;4r", CSI + b"2;2H", b"X\n" * 5)
    c["16-scroll-partial-width"] = seq(CSI + b"1;3r", CSI + b"2;2H", CSI + b"1;2H", b"Q\n" * 4)
    # --- charsets ----------------------------------------------------------
    c["17-g0-decspecial"] = seq(ESC + b"(0", b"abc" + b"\x0e" + b"def" + b"\x0f" + b"ghi")
    c["18-g1-decspecial"] = seq(ESC + b")0", b"\x0e" + b"abc" + b"\x0f" + b"xyz")
    c["19-charset-switch"] = seq(ESC + b"(B", b"A", ESC + b"(0", b"b", ESC + b"(B", b"C")
    c["20-charset-utf8"] = seq("\u4e2d\u6587 Z".encode("utf-8"))
    # --- saved cursors -----------------------------------------------------
    c["21-save-restore-scroll"] = seq(b"row0\n", ESC + b"7", b"row1\nrow2\n", ESC + b"8", b"X")
    c["22-save-restore-attrs"] = seq(CSI + b"1;31m", ESC + b"7", b"RED", CSI + b"0m", ESC + b"8", b"PLAIN")
    c["23-save-restore-region"] = seq(CSI + b"2;5r", ESC + b"7", CSI + b"r", ESC + b"8", b"Z")
    # --- kitty storage -----------------------------------------------------
    c["24-kitty-put"] = seq(CSI + b"1;1H", ESC + b"_g", b"a=T,f=100,d= AAA", ESC + b"\\", b"after")
    c["25-kitty-transmit"] = seq(ESC + b"_g", b"a=t,f=100,i=1,s=4,v=4,d=AAAA", ESC + b"\\")
    c["26-kitty-query"] = seq(ESC + b"_g", b"a=q,i=1", ESC + b"\\", b"tick")
    c["27-kitty-multi"] = seq(
        ESC + b"_g", b"a=T,f=24,i=1,d=AAAA", ESC + b"\\",
        b"row\n", ESC + b"_g", b"a=T,f=24,i=2,d=BBBB", ESC + b"\\",
    )
    c["28-kitty-and-scroll"] = seq(
        ESC + b"_g", b"a=T,f=12,i=3,d=ZZZZ", ESC + b"\\",
        b"line1\nline2\nline3\n", CSI + b"2A", b"tail",
    )
    # --- mixed stateful combinations --------------------------------------
    c["29-mix-modes-region-charset"] = seq(
        CSI + b"?25l", CSI + b"2;6r", ESC + b"(0", b"abc", ESC + b"(B",
        ESC + b"7", b"\n\n\n", ESC + b"8", b"q", CSI + b"?25h",
    )
    c["30-mix-alt-save-kitty"] = seq(
        CSI + b"?1049h", ESC + b"_g", b"a=T,f=24,d=QQQQ", ESC + b"\\",
        ESC + b"7", b"alt-text\n", ESC + b"8", CSI + b"?1049l", b"primary",
    )
    c["31-mix-insert-wrap"] = seq(
        CSI + b"4h", b"A" * 78, CSI + b"4l", b"B", CSI + b"1;1H", b"C",
    )
    c["32-mix-scrollback"] = seq(b"".join(f"line{i}\n".encode() for i in range(40)), b"END")
    return c


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=Path("/var/cache/zstd5/t0305-synthetic"))
    args = parser.parse_args(argv)
    args.out.mkdir(parents=True, exist_ok=True)
    items = cases()
    for name, payload in items.items():
        (args.out / f"{name}.vt").write_bytes(payload)
    print(f"full-core-synth: wrote {len(items)} files to {args.out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
