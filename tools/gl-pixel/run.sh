#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# Copyright (c) 2026 libphantom contributors (MIT)
# T-0308 reproducible offscreen GL pixel-parity run. Never touches the host
# display session: both cores run inside separate xvfb-run sandboxes.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
OUT=/var/cache/zstd5/libphantom-gl-pixel
LOCK="$ROOT/tasks/build.lock"
export CARGO_TARGET_DIR=/var/cache/zstd5/libphantom-target
export ZIG_GLOBAL_CACHE_DIR=/var/cache/zstd5/zig-global-cache
export ZIG_LOCAL_CACHE_DIR=/var/cache/zstd5/zig-cache-gl-pixel/local
NICE=/usr/bin/nice
IONICE=/usr/bin/ionice
ZIG=/var/cache/zstd5/zig-0.17/zig

mkdir -p "$OUT/rust" "$OUT/zig"

# One shared input for both cores.
"$NICE" -n 19 "$IONICE" -c 3 uv run python "$ROOT/tools/gl-pixel/gen_states.py" "$OUT/states.bin"

# Build both cores under the global build lock.
flock -x "$LOCK" -c "CARGO_TARGET_DIR=$CARGO_TARGET_DIR CARGO_NET_OFFLINE=true $NICE -n 19 $IONICE -c 3 cargo build --manifest-path $ROOT/tools/gl-pixel/rust/Cargo.toml"
cd "$ROOT/tools/gl-pixel/zig-oracle"
flock -x "$LOCK" -c "ZIG_GLOBAL_CACHE_DIR=$ZIG_GLOBAL_CACHE_DIR $NICE -n 19 $IONICE -c 3 $ZIG build --cache-dir /var/cache/zstd5/zig-cache-gl-pixel --prefix /var/cache/zstd5/zig-out-gl-pixel --summary none"

# Run each core offscreen with Mesa llvmpipe only.
flock -x "$LOCK" -c "$NICE -n 19 $IONICE -c 3 xvfb-run -a env LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=llvmpipe EGL_PLATFORM=x11 $CARGO_TARGET_DIR/debug/gl-pixel-rust"
flock -x "$LOCK" -c "$NICE -n 19 $IONICE -c 3 xvfb-run -a env LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=llvmpipe EGL_PLATFORM=x11 /var/cache/zstd5/zig-out-gl-pixel/bin/zig-gl-pixel"

cd "$ROOT"
"$NICE" -n 19 "$IONICE" -c 3 uv run python tools/gl-pixel/shader_identity.py
"$NICE" -n 19 "$IONICE" -c 3 uv run python tools/gl-pixel/compare.py "$OUT/zig" "$OUT/rust"
