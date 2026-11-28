#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
# Copyright (c) 2026 libphantom contributors (MIT)
"""T-0308: generate the single shared binary input for both GL pixel cores.

The file is consumed verbatim by tools/gl-pixel/rust and tools/gl-pixel/zig-oracle.
Every uniform, vertex, and texture byte therefore comes from one source.
"""

import struct
import sys

MAGIC = b"GLPIX1\0\0"
W, H = 64, 32
TEX = 16


def ortho(left: float, right: float, bottom: float, top: float) -> bytes:
    w, h = right - left, top - bottom
    rows = [
        [2 / w, 0.0, 0.0, 0.0],
        [0.0, 2 / h, 0.0, 0.0],
        [0.0, 0.0, -1.0, 0.0],
        [-(right + left) / w, -(top + bottom) / h, 0.0, 1.0],
    ]
    # math.ortho2d returns [4]F32x4, i.e. four columns already. std140 stores
    # mat4 columns consecutively, so emit each row-vector as one column.
    out = b"".join(struct.pack("<4f", *column) for column in rows)
    assert len(out) == 64
    return out


def uniforms(state: dict) -> bytes:
    pad_t, pad_r, pad_b, pad_l = state["padding"]
    b = bytearray()
    b += ortho(-pad_l, W + pad_r, H + pad_b, -pad_t)
    b += struct.pack("<2f", float(W), float(H))
    b += struct.pack("<2f", *state["cell"])
    cols, rows = state["grid"]
    b += struct.pack("<I", cols | (rows << 16))
    b += b"\0" * 12  # Rust _pad0 / GLSL std140 pad before vec4 grid_padding
    b += struct.pack("<4f", *state["padding"])
    b += struct.pack("<I", state["extend"])
    b += struct.pack("<f", state["min_contrast"])
    cx, cy = state["cursor"]
    b += struct.pack("<I", cx | (cy << 16))
    b += bytes(state["cursor_color"])
    b += bytes(state["bg"])
    b += struct.pack("<I", state["bools"])
    b += b"\0" * 8  # align(16) tail: 136 -> 144
    assert len(b) == 144, len(b)
    return bytes(b)


def cell_text(gp, gs, bearings, grid, color, atlas, bools) -> bytes:
    return (
        struct.pack("<4I", *gp, *gs)
        + struct.pack("<2h", *bearings)
        + struct.pack("<2H", *grid)
        + bytes(color)
        + bytes([atlas, bools, 0, 0])
    )


def image_vert(grid, off, src, dst) -> bytes:
    return struct.pack("<10f", *grid, *off, *src, *dst) + b"\0" * 8


def bg_image(opacity: float, info: int) -> bytes:
    return struct.pack("<f", opacity) + bytes([info, 0, 0, 0])


def build_states() -> list[dict]:
    blank_cells = [bytes([40, 50, 70, 255])] * (8 * 4)
    state0 = {
        "id": 0,
        "name": "blank",
        "grid": (8, 4),
        "cell": (8.0, 8.0),
        "padding": (0.0, 0.0, 0.0, 0.0),
        "extend": 0,
        "min_contrast": 1.0,
        "cursor": (0, 0),
        "cursor_color": [255, 255, 255, 255],
        "bg": [16, 24, 40, 255],
        "bools": 0,
        "cells": blank_cells,
        "texts": [
            cell_text((1, 1), (6, 6), (1, 6), (0, 0), [230, 220, 200, 255], 0, 0)
        ],
        "images": [image_vert((0.0, 0.0), (0.0, 0.0), (0.0, 0.0, 16.0, 16.0), (64.0, 32.0))],
        "bginfos": [bg_image(0.5, 4 | (2 << 4))],
    }
    cells1 = []
    for row in range(3):
        for col in range(6):
            cells1.append(bytes([30 + col * 20, 40 + row * 30, 60 + col * 10, 255]))
    state1 = {
        "id": 1,
        "name": "cursor-contrast",
        "grid": (6, 3),
        "cell": (9.0, 9.0),
        "padding": (2.0, 1.0, 2.0, 1.0),
        "extend": 15,
        "min_contrast": 4.5,
        "cursor": (2, 1),
        "cursor_color": [10, 20, 30, 255],
        "bg": [200, 180, 120, 255],
        # CURSOR_WIDE | USE_LINEAR_BLENDING | USE_LINEAR_CORRECTION
        "bools": 1 | 4 | 8,
        "cells": cells1,
        "texts": [
            cell_text((2, 2), (8, 8), (0, 8), (0, 0), [250, 250, 250, 255], 0, 2),
            cell_text((4, 4), (8, 8), (0, 8), (1, 0), [90, 120, 150, 255], 0, 0),
        ],
        "images": [image_vert((0.0, 0.0), (0.0, 0.0), (4.0, 4.0, 8.0, 8.0), (32.0, 16.0))],
        "bginfos": [bg_image(0.25, 0 | (1 << 4))],
    }
    cells2 = []
    for row in range(2):
        for col in range(4):
            cells2.append(bytes([20 + col * 40, 25 + row * 60, 30, 128 + col * 30]))
    state2 = {
        "id": 2,
        "name": "atlas-color",
        "grid": (4, 2),
        "cell": (16.0, 16.0),
        "padding": (0.0, 0.0, 0.0, 0.0),
        "extend": 15,
        "min_contrast": 1.0,
        "cursor": (3, 1),
        "cursor_color": [255, 0, 0, 255],
        "bg": [30, 30, 30, 128],
        "bools": 0,
        "cells": cells2,
        "texts": [
            cell_text((0, 0), (12, 12), (2, 12), (0, 0), [200, 200, 200, 255], 1, 0),
            cell_text((4, 4), (8, 8), (1, 8), (1, 1), [255, 255, 255, 255], 0, 0),
        ],
        "images": [
            image_vert((0.0, 0.0), (0.0, 0.0), (0.0, 0.0, 8.0, 8.0), (32.0, 16.0)),
            image_vert((1.0, 0.0), (0.0, 0.0), (4.0, 4.0, 8.0, 8.0), (32.0, 16.0)),
        ],
        "bginfos": [bg_image(0.75, 8 | (3 << 4) | 0x40)],
    }
    return [state0, state1, state2]


def main() -> int:
    if len(sys.argv) != 2:
        print(f"usage: {sys.argv[0]} OUTPUT", file=sys.stderr)
        return 2
    states = build_states()
    gray = bytes(((x * 16 + y) * 7) % 256 for y in range(TEX) for x in range(TEX))
    color = b"".join(
        bytes([(x * 16) % 256, (y * 16) % 256, ((x ^ y) * 8) % 256, 255])
        for y in range(TEX)
        for x in range(TEX)
    )
    img = b"".join(
        bytes([(x * 13) % 256, (y * 29) % 256, ((x + y) * 11) % 256, 200])
        for y in range(TEX)
        for x in range(TEX)
    )
    with open(sys.argv[1], "wb") as f:
        f.write(MAGIC)
        f.write(struct.pack("<3I", W, H, len(states)))
        for data in (gray, color, img):
            f.write(struct.pack("<I", len(data)))
            f.write(data)
        for s in states:
            f.write(struct.pack("<I", s["id"]))
            f.write(uniforms(s))
            for key, size in (("cells", 4), ("texts", 32), ("images", 48), ("bginfos", 8)):
                items = s[key]
                f.write(struct.pack("<I", len(items)))
                for item in items:
                    assert len(item) == size, (key, len(item))
                    f.write(item)
    print(f"generated {sys.argv[1]} states={len(states)} size={W}x{H}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
