#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# Copyright (c) 2026 libphantom contributors
#
# tools/use-pinned-libs.sh - source this file to build/test against the pinned
# native libraries (FreeType 2.13.2, fontconfig 2.18.3, HarfBuzz 11.0.0) in
# /var/cache/zstd5/libphantom-libs. Usage: . tools/use-pinned-libs.sh
# Context: libphantom @ c4b980b (2026-11-28); no upstream file was ported here.

PINNED_LIBS_PREFIX=${PINNED_LIBS_PREFIX:-/var/cache/zstd5/libphantom-libs}

if [ ! -d "$PINNED_LIBS_PREFIX/lib/pkgconfig" ]; then
  printf 'use-pinned-libs: prefix missing: %s\n' "$PINNED_LIBS_PREFIX" >&2
  return 1 2>/dev/null || exit 1
fi

export PKG_CONFIG_PATH="$PINNED_LIBS_PREFIX/lib/pkgconfig${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"
export LIBRARY_PATH="$PINNED_LIBS_PREFIX/lib${LIBRARY_PATH:+:$LIBRARY_PATH}"
export LD_LIBRARY_PATH="$PINNED_LIBS_PREFIX/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export CFLAGS="${CFLAGS:+$CFLAGS }-I$PINNED_LIBS_PREFIX/include"
export LDFLAGS="${LDFLAGS:+$LDFLAGS }-L$PINNED_LIBS_PREFIX/lib -Wl,-rpath,$PINNED_LIBS_PREFIX/lib"
export PINNED_LIBS_PREFIX
