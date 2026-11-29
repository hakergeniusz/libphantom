#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# Copyright (c) 2026 libphantom contributors (MIT)
# Worktree snapshot for authoritative consolidated test runs (W2 housekeeping #3).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
STAMP="$(date -u +%Y%m%dT%H%M%SZ)"
DEST="${1:-/var/cache/zstd5/libphantom-snapshots/${STAMP}}"
mkdir -p "$DEST"

cd "$ROOT"
/usr/bin/git rev-parse HEAD > "$DEST/HEAD.txt"
/usr/bin/git status --short > "$DEST/git-status.txt"
/usr/bin/git diff > "$DEST/uncommitted.patch"

tar --exclude='./.git' --exclude='./upstream' --exclude='./target' \
    --exclude='*/target' --exclude='*.png' -cf - . | tar -xf - -C "$DEST"

echo "SNAPSHOT=$DEST"
echo "HEAD=$(cat "$DEST/HEAD.txt")"
echo "UNCOMMITTED_LINES=$(wc -l < "$DEST/uncommitted.patch")"
