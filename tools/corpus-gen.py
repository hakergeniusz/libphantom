#!/usr/bin/env -S uv run --script
# SPDX-License-Identifier: MIT
# Copyright (c) 2026 libphantom contributors
# /// script
# requires-python = ">=3.11"
# ///
"""Deterministic byte-stream corpus generator for libphantom parity testing.

This is a Python translation of the *descriptions* in Ghostty's
`src/synthetic` generators (Generator.zig, Bytes.zig, Utf8.zig, Osc.zig,
Kitty.zig and the cli/* streams). The Zig source is read as a reference only;
nothing here imports or executes Zig. Randomness comes from Python's stdlib
`random.Random`, so streams are stable for a given --seed but are NOT
byte-identical to Zig's DefaultPrng for the same seed.

The corpus also copies the upstream fuzz seeds from
`upstream/test/fuzz-libghostty/corpus/` and synthesizes control-byte, CSI,
OSC and DCS edge cases.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import random
import re
import shutil
import string
import subprocess
import sys
import urllib.parse
from pathlib import Path

GENERATOR_VERSION = "1"
SCRIPT_DIR = Path(__file__).resolve().parent
REPO_ROOT = SCRIPT_DIR.parent
DEFAULT_OUT = Path("/var/cache/zstd5/libphantom-corpus")

PRINTABLE = bytes(range(0x20, 0x7F))
ASCII_NO_SPACE = bytes(range(0x21, 0x7F))
ALPHABETIC = bytes(string.ascii_letters, "ascii")
ALPHANUMERIC = bytes(string.ascii_letters + string.digits, "ascii")
BASE64_ALPHABET = bytes(string.ascii_letters + string.digits + "+/", "ascii")
KV_ALPHABET = bytes(c for c in PRINTABLE if c not in (0x1B, 0x07, ord(";"), ord("=")))
OSC_ALPHABET = bytes(c for c in range(256) if c not in (0x1B, 0x07))

# Mirrors upstream src/synthetic/Utf8.zig invalid_sequences, verbatim.
INVALID_SEQUENCES = (
    b"\x80",
    b"\xc0",
    b"\xff",
    b"\xc2\x20",
    b"\xc0\xaf",
    b"\x80\x80",
    b"\xed\xa0\x80",
    b"\xe2\x28\x7a",
    b"\xf0\x90\x28\x7a",
)

VALID_OSC_KINDS = (
    "change_window_title",
    "prompt_start",
    "prompt_end",
    "end_of_input",
    "end_of_command",
    "rxvt_notify",
    "mouse_shape",
    "clipboard_operation",
    "report_pwd",
    "hyperlink_start",
    "hyperlink_end",
    "conemu_progress",
    "iterm2_notification",
)
INVALID_OSC_KINDS = ("random", "good_prefix")

FAMILIES = (
    "upstream",
    "bytes",
    "utf8",
    "osc",
    "kitty",
    "ascii",
    "erase",
    "styled",
    "hyperlink",
    "edges",
)


def rng_for(seed: int, name: str) -> random.Random:
    """Per-family RNG: adding a family never perturbs existing families."""
    return random.Random(f"libphantom/{seed}/{name}")


def weighted_index(rng: random.Random, weights: list[float] | tuple[float, ...]) -> int:
    total = sum(weights)
    if total <= 0:
        return 0
    x = rng.random() * total
    acc = 0.0
    for index, weight in enumerate(weights):
        acc += weight
        if x < acc:
            return index
    return len(weights) - 1


def random_bytes(rng: random.Random, size: int, alphabet: bytes | None = None) -> bytes:
    """Bytes generator from upstream src/synthetic/Bytes.zig."""
    if size <= 0:
        return b""
    if alphabet is None:
        return rng.randbytes(size)
    return bytes(alphabet[rng.randrange(len(alphabet))] for _ in range(size))


def utf8_next(
    rng: random.Random,
    max_len: int,
    *,
    min_len: int = 1,
    length_weights: tuple[float, float, float, float] = (1.0, 1.0, 1.0, 1.0),
    ascii_printable_only: bool = False,
    invalid_rate: float = 0.0,
    p_wide: float = 0.0,
    space_rate: float = 0.0,
) -> bytes:
    """UTF-8 generator from upstream src/synthetic/Utf8.zig."""
    length = min(rng.randint(min_len, max(max_len, min_len)), max_len)
    out = bytearray()
    remaining = length
    ranges = {
        1: (0x20, 0x7E) if ascii_printable_only else (0x00, 0x7F),
        2: (0x80, 0x7FF),
        3: (0x800, 0xFFFF),
        4: (0x10000, 0x10FFFF),
    }
    while remaining > 0:
        if invalid_rate > 0 and rng.random() < invalid_rate:
            candidates = [seq for seq in INVALID_SEQUENCES if len(seq) <= remaining]
            if candidates:
                seq = candidates[rng.randrange(len(candidates))]
                out.extend(seq)
                remaining -= len(seq)
                continue

        total_weight = sum(length_weights)
        if p_wide > 0 and remaining >= 3 and rng.random() * (p_wide + total_weight) < p_wide:
            encoded = chr(rng.randint(0x4E00, 0x9FFF)).encode("utf-8")
        elif total_weight <= 0:
            # Upstream pads with a space when only wide weights are set.
            encoded = b" "
        else:
            utf8_len = weighted_index(rng, length_weights) + 1
            while utf8_len > remaining and utf8_len > 1:
                utf8_len -= 1
            utf8_len = min(utf8_len, remaining)
            low, high = ranges[utf8_len]
            encoded = b" "
            for _ in range(16):  # surrogate halves trigger a retry upstream
                cp = rng.randint(low, high)
                if 0xD800 <= cp <= 0xDFFF:
                    continue
                candidate = chr(cp).encode("utf-8")
                if len(candidate) == utf8_len:
                    encoded = candidate
                    break
        out.extend(encoded)
        remaining -= len(encoded)

        if remaining > 0 and space_rate > 0 and rng.random() < space_rate:
            out.append(0x20)
            remaining -= 1
    return bytes(out)


def osc_unwrapped(rng: random.Random, max_len: int, p_valid: float) -> bytes:
    """OSC body generator from upstream src/synthetic/Osc.zig."""
    if rng.random() > p_valid:
        kind = INVALID_OSC_KINDS[weighted_index(rng, [1.0, 1.0])]
    else:
        kind = VALID_OSC_KINDS[weighted_index(rng, [1.0] * len(VALID_OSC_KINDS))]

    def bts(count: int, alphabet: bytes = OSC_ALPHABET) -> bytes:
        return random_bytes(rng, max(0, min(count, max_len)), alphabet)

    if kind == "change_window_title":
        return b"0;" + bts(max_len - 3) if max_len >= 3 else b""
    if kind == "prompt_start":
        out = bytearray()
        remaining = max_len
        if remaining < 4:
            return b""
        out += b"133;A"
        remaining -= 5
        if rng.random() < 0.5 and remaining >= 6:
            out += b";aid=" + bts(min(16, remaining - 5), KV_ALPHABET)
            remaining -= 5 + min(16, remaining - 5)
        if rng.random() < 0.5 and remaining >= 9:
            out += b";redraw=" + (b"1" if rng.random() < 0.5 else b"0")
        return bytes(out)
    if kind == "prompt_end":
        return b"133;B" if max_len >= 4 else b""
    if kind == "end_of_input":
        out = bytearray(b"133;C")
        remaining = max_len - 5
        if rng.random() < 0.5 and remaining >= 14:
            raw = random_bytes(rng, min(remaining - 13, 128), PRINTABLE).decode("ascii", "replace")
            out += b";cmdline_url=" + urllib.parse.quote(raw, safe="").encode("ascii")
        return bytes(out)
    if kind == "end_of_command":
        out = bytearray(b"133;D")
        if rng.random() < 0.5:
            out += b";" + str(rng.randint(0, 255)).encode("ascii")
        return bytes(out)
    if kind == "mouse_shape":
        return b"22;" + bts(min(32, max_len - 3), ALPHABETIC) if max_len >= 4 else b""
    if kind == "rxvt_notify":
        prefix = b"777;notify;"
        if max_len < len(prefix):
            return b""
        remaining = max_len - len(prefix)
        title_len = min(remaining - 2, 32)
        title = bts(title_len, KV_ALPHABET)
        remaining -= title_len + 1
        return prefix + title + b";" + bts(remaining)
    if kind == "clipboard_operation":
        out = bytearray(b"52;")
        remaining = max_len - 3
        if rng.random() < 0.5:
            out += bts(1, ALPHABETIC)
            remaining -= 1
        out += b";"
        if rng.random() < 0.5:
            out += bts(remaining)
        return bytes(out)
    if kind == "report_pwd":
        prefix = b"7;file://localhost"
        if max_len < len(prefix):
            return b""
        out = bytearray(prefix)
        remaining = max_len - len(prefix)
        for _ in range(rng.randint(2, 5)):
            if remaining <= 0:
                break
            piece = bts(min(16, remaining - 1), ALPHANUMERIC)
            out += b"/" + piece
            remaining -= 1 + len(piece)
        return bytes(out)
    if kind == "hyperlink_start":
        out = bytearray(b"8;")
        if rng.random() < 0.5:
            out += b"id=" + bts(16, ALPHANUMERIC)
        out += b";https://localhost"
        for _ in range(rng.randint(2, 5)):
            out += b"/" + bts(16, ALPHANUMERIC)
        return bytes(out)
    if kind == "hyperlink_end":
        return b"8;;" if max_len >= 3 else b""
    if kind == "conemu_progress":
        value = rng.choice((0, 1, 2, 3, 4))
        out = bytearray(b"9;;" + str(value).encode("ascii"))
        if value in (1, 2, 4) and rng.random() < 0.5:
            out += b";" + str(rng.randint(0, 100)).encode("ascii")
        return bytes(out)
    if kind == "iterm2_notification":
        return b"9;_" + bts(max_len - 3, PRINTABLE) if max_len >= 3 else b""
    if kind == "good_prefix":
        return b"133;" + bts(max_len - 4) if max_len >= 4 else b""
    # InvalidKind.random: "might even be valid, but probably not".
    return bts(max_len)


def osc_next(rng: random.Random, max_len: int, p_valid: float = 1.0) -> bytes:
    """Full OSC sequence: ESC ] ... BEL (upstream uses BEL as the terminator)."""
    max_len = max(3, max_len)
    return b"\x1b]" + osc_unwrapped(rng, max_len - 3, p_valid) + b"\x07"


def kitty_next(rng: random.Random, max_len: int, data_len: int = 4096) -> bytes:
    """Kitty graphics APC from upstream src/synthetic/Kitty.zig (random base64)."""
    prefix, terminator = b"\x1b_G", b"\x1b\\"
    control = b"a=t,f=100,i=" + str(rng.randint(1, 1_000_000)).encode("ascii") + b";"
    overhead = len(prefix) + len(control) + len(terminator)
    if max_len <= overhead:
        return b""
    available = min(data_len, max_len - overhead)
    payload_len = available - (available % 4)
    payload = random_bytes(rng, payload_len, BASE64_ALPHABET)
    return prefix + control + payload + terminator


def ascii_next(
    rng: random.Random,
    size: int,
    *,
    lines: bool = False,
    line_min: int = 0,
    line_max: int = 0,
) -> bytes:
    """Printable-ASCII stream from upstream src/synthetic/cli/Ascii.zig."""
    out = bytearray()
    while len(out) < size:
        if lines:
            length = rng.randint(max(1, line_min), max(line_max, line_min))
            chunk = random_bytes(rng, length, ASCII_NO_SPACE) + b"\r\n"
        else:
            chunk = random_bytes(rng, 1024, ASCII_NO_SPACE)
        out.extend(chunk)
    return bytes(out[:size])


def erase_next(
    rng: random.Random,
    size: int,
    *,
    text_min: int = 5,
    text_max: int = 10,
    erase_rate: float = 1.0,
    scroll_clear: bool = False,
    line_clears: int = 0,
    rows: int = 24,
    cols: int = 80,
) -> bytes:
    """Clear/redraw stream described in upstream src/synthetic/cli/Erase.zig."""
    def text() -> bytes:
        return random_bytes(rng, rng.randint(text_min, max(text_max, text_min)), ASCII_NO_SPACE)

    out = bytearray()
    while len(out) < size:
        if rng.random() > erase_rate:
            out += text() + b"\r\n"
            continue
        out += b"\x1b[22J" if scroll_clear else b"\x1b[2J"
        for _ in range(line_clears):
            row, col = rng.randint(1, rows), rng.randint(1, cols)
            if rng.random() < 0.5:
                out += f"\x1b[{row};1H\x1b[2K".encode("ascii")
            else:
                out += f"\x1b[{row};{col}H\x1b[K".encode("ascii")
        out += b"\x1b[H" + text()
        out += f"\x1b[{rng.randint(1, rows)};{rng.randint(1, cols)}H".encode("ascii") + text()
        out += b"\x1b[2K"
        out += f"\x1b[{rng.randint(1, rows)};1H".encode("ascii")
        out += b"\x1b[31m" + text() + b"\x1b[0m\r\n"
    return bytes(out[:size])


def styled_next(
    rng: random.Random,
    size: int,
    *,
    line_min: int = 40,
    line_max: int = 80,
    style_rate: float = 0.0,
    sgr_attrs: int = 1,
    run_min: int = 4,
    run_max: int = 16,
    weights: tuple[float, float, float, float] = (1.0, 0.0, 0.0, 0.0),
    grapheme_rate: float = 0.0,
    osc8_rate: float = 0.0,
) -> bytes:
    """Styled stream described in upstream src/synthetic/cli/Styled.zig."""
    ranges = {
        1: (0x20, 0x7E),
        2: (0xA1, 0x24F),
        3: rng.choice(((0x3041, 0x30FF), (0x4E00, 0x9FFF))),
        4: (0x1F300, 0x1FAFF),
    }
    attrs_pool = ("0", "1", "2", "3", "4", "5", "7", "9", "31", "32", "38;5;%d", "48;2;1;2;3")
    out = bytearray()
    link_open = False
    while len(out) < size:
        chars = rng.randint(line_min, max(line_max, line_min))
        written = 0
        while written < chars:
            run = rng.randint(run_min, max(run_max, run_min))
            run = min(run, chars - written)
            if style_rate > 0 and rng.random() < style_rate:
                attrs = []
                for i in range(max(1, min(sgr_attrs, 4))):
                    attr = attrs_pool[rng.randrange(len(attrs_pool))]
                    if i > 0 and attr == "0":
                        attr = "1"
                    if "%d" in attr:
                        attr = attr % rng.randint(0, 255)
                    attrs.append(attr)
                out += b"\x1b[" + ";".join(attrs).encode("ascii") + b"m"
            if osc8_rate > 0 and rng.random() < osc8_rate:
                if link_open:
                    out += b"\x1b]8;;\x1b\\"
                    link_open = False
                else:
                    uri = f"https://example.com/{rng.randint(0, 9999)}".encode("ascii")
                    out += b"\x1b]8;;" + uri + b"\x1b\\"
                    link_open = True
            for _ in range(run):
                index = weighted_index(rng, list(weights)) + 1
                low, high = ranges[index]
                for _ in range(16):
                    cp = rng.randint(low, high)
                    if not (0xD800 <= cp <= 0xDFFF):
                        break
                out += chr(cp).encode("utf-8")
                written += 1
                if grapheme_rate > 0 and rng.random() < grapheme_rate:
                    out += chr(rng.randint(0x0300, 0x036F)).encode("utf-8")
        if link_open:
            out += b"\x1b]8;;\x1b\\"
            link_open = False
        out += b"\r\n"
    return bytes(out[:size])


def hyperlink_next(
    rng: random.Random,
    size: int,
    *,
    uris: int = 1,
    line_min: int = 40,
    line_max: int = 80,
) -> bytes:
    """One OSC 8 link per line, from upstream src/synthetic/cli/Hyperlink.zig."""
    out = bytearray()
    while len(out) < size:
        uri = f"https://example.com/{rng.randrange(max(1, uris))}".encode("ascii")
        count = rng.randint(line_min, max(line_max, line_min))
        out += b"\x1b]8;;" + uri + b"\x1b\\"
        out += random_bytes(rng, count, ASCII_NO_SPACE)
        out += b"\x1b]8;;\x1b\\\r\n"
    return bytes(out[:size])


def edge_fragments() -> dict[str, bytes]:
    """Control-byte, CSI, OSC, DCS, APC and malformed-UTF-8 edge cases."""
    fragments: dict[str, bytes] = {
        "c0-controls": bytes(range(0x00, 0x20)),
        "del-and-c1": bytes([0x7F]) + bytes(range(0x80, 0xA0)),
        "csi-cursor-sgr": b"\x1b[2J\x1b[H\x1b[10;20H\x1b[0;1;38;5;196;48;2;1;2;3mX\x1b[0m",
        "csi-erase-scroll": b"\x1b[2K\x1b[1K\x1b[J\x1b[22J\x1b[?25l\x1b[?25h",
        "csi-scroll-region": b"\x1b[2;10r\x1bM\x1bL\x1bS\x1bT\x1b[1;80H",
        "csi-decset-decrst": b"\x1b[?1049h\x1b[?1h\x1b[?25l\x1b[?1049l\x1b[?1l\x1b[?25h",
        "csi-insert-delete": b"\x1b[@\x1b[3@\x1b[P\x1b[2P\x1b[X\x1b[4X",
        "csi-subparams": b"\x1b[1:2:3m\x1b[38:2:1:2:3m\x1b[1;2:3;4H",
        "csi-many-params": b"\x1b[" + b";".join(str(i).encode() for i in range(40)) + b"m",
        "csi-incomplete": b"\x1b[\x1b[1\x1b[1;2\x1b[?\x1b[38;5",
        "csi-invalid-final": b"\x1b[1A\x1b[9999;9999H\x1b[1z\x1b[1~",
        "osc-title-bel": b"\x1b]0;hello world\x07",
        "osc-title-st": b"\x1b]2;title\x1b\\",
        "osc-clipboard": b"\x1b]52;c;aGVsbG8=\x07\x1b]52;p;?\x07",
        "osc-hyperlink": b"\x1b]8;;https://example.com/\x07link\x1b]8;;\x07",
        "osc-prompt": b"\x1b]133;A\x07X\x1b]133;B\x07\x1b]133;C\x07\x1b]133;D;0\x07",
        "osc-truncated": b"\x1b]0;no terminator",
        "osc-invalid-number": b"\x1b]99999;x\x07",
        "dcs-decrqss": b"\x1bP$q q\x1b\\",
        "dcs-sixel-like": b"\x1bPq\x1b\\",
        "dcs-truncated": b"\x1bP1;2;3data",
        "apc-kitty": b"\x1b_Ga=t,f=100,i=1;QUJD\x1b\\",
        "apc-truncated": b"\x1b_Ga=t,f=100",
        "pm-sos": b"\x1b^privacy\x1b\\\x1bXstring\x1b\\",
        "esc-misc": b"\x1b7\x1b8\x1bc\x1bD\x1bM\x1b=\x1b>\x1b(B\x1b(0",
        "utf8-valid": "Aé中😀 e\u0301".encode("utf-8"),
        "utf8-malformed": b"".join(INVALID_SEQUENCES) + b"\xf0\x9f\x98\x80\xff",
        "utf8-truncated": b"\xe2\x82\xac\xe2\x82\xf0\x9f\x98",
        "tab-backspace": b"\t\b\r\n\x0b\x0c",
        "empty": b"",
    }
    return fragments


def edge_mixed(rng: random.Random, size: int, fragments: dict[str, bytes]) -> bytes:
    keys = sorted(fragments)
    out = bytearray()
    while len(out) < size:
        key = keys[rng.randrange(len(keys))]
        out.extend(fragments[key])
        if rng.random() < 0.5:
            out.extend(b"\r\n")
    return bytes(out[:size])


def generate_stream(family: str, rng: random.Random, size: int) -> bytes:
    """Dispatch one generated stream. Sizes are byte caps, not exact lengths."""
    if family == "bytes":
        return random_bytes(rng, size)
    if family == "utf8":
        return utf8_next(rng, size)
    if family == "osc":
        out = bytearray()
        while len(out) < size:
            out += osc_next(rng, min(256, max(16, size - len(out))))
        return bytes(out[:size])
    if family == "kitty":
        out = bytearray()
        payload = max(64, min(4096, size // 4))
        while len(out) < size:
            out += kitty_next(rng, min(max(64, size - len(out)), payload + 128), payload)
        return bytes(out[:size])
    if family == "ascii":
        return ascii_next(rng, size)
    if family == "erase":
        return erase_next(rng, size)
    if family == "styled":
        return styled_next(rng, size, style_rate=0.3, weights=(1.0, 0.5, 0.25, 0.1),
                           grapheme_rate=0.05, osc8_rate=0.1)
    if family == "hyperlink":
        return hyperlink_next(rng, size)
    if family == "edges":
        return edge_mixed(rng, size, edge_fragments())
    raise ValueError(f"unknown generated family: {family}")


def upstream_sha(upstream_dir: Path) -> str:
    baseline = REPO_ROOT / "BASELINE.md"
    if baseline.is_file():
        match = re.search(r"Full sha: `([0-9a-f]{40})`", baseline.read_text("utf-8"))
        if match:
            return match.group(1)
    return "unknown"


def assert_safe_out_dir(path: Path) -> None:
    resolved = path.resolve()
    if resolved == REPO_ROOT or REPO_ROOT in resolved.parents:
        raise SystemExit(f"corpus-gen: refusing to write inside the repo: {resolved}")
    parts = resolved.parts
    if "bad-computer" in parts or ".raw" in parts or "rust-build-cache" in parts:
        raise SystemExit(f"corpus-gen: refusing to write to a cache backing store: {resolved}")


def lower_priority() -> None:
    """Heavy work must run at nice 19 / ionice 3 (AGENTS.md hard rule)."""
    try:
        os.nice(19)
    except OSError:
        pass
    try:
        subprocess.run(["ionice", "-c", "3", "-p", str(os.getpid())],
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=False)
    except OSError:
        pass


def parse_args(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        prog="corpus-gen.py",
        description=(
            "Build a deterministic byte-stream corpus from upstream fuzz seeds, "
            "translations of Ghostty's src/synthetic generators, and CSI/OSC/DCS "
            "edge cases. Stdlib only; run through uv."
        ),
        epilog=(
            "Example: tools/corpus-gen.py --seed 42 --count 8 "
            "--out-dir /var/cache/zstd5/libphantom-corpus"
        ),
    )
    parser.add_argument("--out-dir", type=Path, default=DEFAULT_OUT,
                        help=f"output directory (default: {DEFAULT_OUT}, outside the repo)")
    parser.add_argument("--seed", type=int, default=0,
                        help="PRNG seed, applied per family (default: 0)")
    parser.add_argument("--count", type=int, default=4,
                        help="generated streams per family (default: 4)")
    parser.add_argument("--max-bytes", type=int, default=65536,
                        help="upper bound for each generated stream (default: 65536)")
    parser.add_argument("--families", default=",".join(FAMILIES),
                        help="comma-separated families to generate (default: all)")
    parser.add_argument("--upstream-dir", type=Path, default=REPO_ROOT / "upstream",
                        help="pinned upstream checkout (default: <repo>/upstream)")
    parser.add_argument("--no-upstream", action="store_true",
                        help="do not copy upstream fuzz corpus seeds")
    parser.add_argument("--list-families", action="store_true",
                        help="list available families and exit")
    parser.add_argument("--dry-run", action="store_true",
                        help="print the plan without writing files")
    args = parser.parse_args(argv)
    args.family_list = tuple(s.strip() for s in args.families.split(",") if s.strip())
    unknown = [f for f in args.family_list if f not in FAMILIES]
    if unknown:
        parser.error(f"unknown families: {', '.join(unknown)} (try --list-families)")
    if args.count < 1:
        parser.error("--count must be >= 1")
    if args.max_bytes < 16:
        parser.error("--max-bytes must be >= 16")
    return args


def main(argv: list[str] | None = None) -> int:
    args = parse_args(sys.argv[1:] if argv is None else argv)
    if args.list_families:
        for family in FAMILIES:
            print(family)
        return 0

    assert_safe_out_dir(args.out_dir)
    out_dir = args.out_dir
    families = set(args.family_list)
    if args.no_upstream:
        families.discard("upstream")

    plan = [
        f"out-dir: {out_dir}",
        f"seed: {args.seed}",
        f"count per family: {args.count}",
        f"max bytes per stream: {args.max_bytes}",
        f"families: {', '.join(f for f in FAMILIES if f in families) or '<none>'}",
        f"upstream: {args.upstream_dir / 'test/fuzz-libghostty/corpus'}",
    ]
    print("\n".join(plan))
    if args.dry_run:
        print("dry run: no files written")
        return 0

    lower_priority()
    out_dir.mkdir(parents=True, exist_ok=True)
    entries: list[dict[str, object]] = []

    def record(rel: str, family: str, source: str, data: bytes) -> None:
        path = out_dir / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
        entries.append({
            "path": rel,
            "family": family,
            "source": source,
            "bytes": len(data),
            "sha256": hashlib.sha256(data).hexdigest(),
        })

    if "upstream" in families:
        corpus_root = args.upstream_dir / "test/fuzz-libghostty/corpus"
        if corpus_root.is_dir():
            for corpus_set in sorted(p for p in corpus_root.iterdir() if p.is_dir()):
                for item in sorted(p for p in corpus_set.iterdir() if p.is_file()):
                    rel = f"upstream/{corpus_set.name}/{item.name}"
                    record(rel, "upstream", "upstream", item.read_bytes())
        else:
            print(f"warning: upstream fuzz corpus not found: {corpus_root}", file=sys.stderr)

    for family in FAMILIES:
        if family in ("upstream", "edges") or family not in families:
            continue
        rng = rng_for(args.seed, family)
        target_dir = f"generated/{family}"
        for index in range(args.count):
            size = rng.randint(max(16, args.max_bytes // 2), args.max_bytes)
            data = generate_stream(family, rng, size)
            record(f"{target_dir}/seed-{args.seed}-{index:04d}.vt", family, "generated", data)

    if "edges" in families:
        fragments = edge_fragments()
        for index, (name, data) in enumerate(sorted(fragments.items())):
            record(f"edges/catalogue/{index:03d}-{name}.vt", "edges", "edge_case", data)
        rng = rng_for(args.seed, "edges-mixed")
        for index in range(args.count):
            size = rng.randint(max(16, args.max_bytes // 4), args.max_bytes)
            data = edge_mixed(rng, size, fragments)
            record(f"edges/mixed/seed-{args.seed}-{index:04d}.vt", "edges", "edge_case", data)

    entries.sort(key=lambda item: str(item["path"]))
    manifest = {
        "schema": "libphantom-corpus/1",
        "version": GENERATOR_VERSION,
        "seed": args.seed,
        "upstream_sha": upstream_sha(args.upstream_dir),
        "upstream_dir": str(args.upstream_dir),
        "max_bytes": args.max_bytes,
        "count_per_family": args.count,
        "families": [f for f in FAMILIES if f in families],
        "files": entries,
    }
    (out_dir / "manifest.json").write_text(
        json.dumps(manifest, indent=2, sort_keys=True) + "\n", encoding="utf-8"
    )
    print(f"wrote {len(entries)} files to {out_dir}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
