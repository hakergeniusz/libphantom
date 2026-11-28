#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# Copyright (c) 2026 libphantom contributors (MIT)
# T-0302 byte-diff harness: run the Zig oracle and phantom-cli on identical
# inputs, capturing stdout/stderr byte-for-byte plus exit codes and hashes.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ORACLE="${ORACLE:-/var/cache/zstd5/zig-out/bin/ghostty}"
PHANTOM="${PHANTOM:-/var/cache/zstd5/libphantom-target/debug/phantom-cli-parity-harness}"
OUT="${OUT:-$ROOT/notes/parity/evidence}"
CFG="/tmp/ai-agent/t0302-configs"
mkdir -p "$OUT"
summary="$OUT/summary.tsv"
: > "$summary"

hash() { sha256sum "$1" | cut -d' ' -f1; }
size() { stat -c%s "$1"; }

# First differing byte. `cmp -l` prints nothing when one file is a strict
# prefix of the other, so handle that case explicitly (offset is 1-based).
first_diff() {
  local a="$1" b="$2" line sa sb shorter longer off val extra
  if cmp -s "$a" "$b"; then
    echo "identical"
    return
  fi
  line="$(cmp -l "$a" "$b" 2>/dev/null | head -n 1)"
  if [[ -n "$line" ]]; then
    echo "$line"
    return
  fi
  sa="$(size "$a")"
  sb="$(size "$b")"
  if (( sa < sb )); then
    shorter="$sa"; longer="$b"; extra="$2"
  else
    shorter="$sb"; longer="$a"; extra="$1"
  fi
  off=$((shorter + 1))
  val="$(od -An -tu1 -j "$shorter" -N1 "$longer" | tr -d ' ')"
  echo "byte $off: EOF-vs-decimal:$val (extra data in $extra)"
}

run_case() {
  local name="$1" xdg="$2"
  shift 2
  local cmd_zig=("$ORACLE" "$@")
  local cmd_rust=("$PHANTOM" "$@")

  printf 'CASE %s\n  zig:   XDG_CONFIG_HOME=%s %s\n  rust:  XDG_CONFIG_HOME=%s %s\n' \
    "$name" "$xdg" "${cmd_zig[*]}" "$xdg" "${cmd_rust[*]}"

  XDG_CONFIG_HOME="$xdg" nice -n 19 ionice -c 3 "${cmd_zig[@]}" \
    > "$OUT/$name.zig.out" 2> "$OUT/$name.zig.err"
  local zst=$?
  XDG_CONFIG_HOME="$xdg" nice -n 19 ionice -c 3 "${cmd_rust[@]}" \
    > "$OUT/$name.rust.out" 2> "$OUT/$name.rust.err"
  local rst=$?

  local first
  first="$(first_diff "$OUT/$name.zig.out" "$OUT/$name.rust.out")"
  local first_err
  first_err="$(first_diff "$OUT/$name.zig.err" "$OUT/$name.rust.err")"

  printf '  zig exit=%s out_bytes=%s out_sha256=%s err_bytes=%s err_sha256=%s\n' \
    "$zst" "$(size "$OUT/$name.zig.out")" "$(hash "$OUT/$name.zig.out")" \
    "$(size "$OUT/$name.zig.err")" "$(hash "$OUT/$name.zig.err")"
  printf '  rust exit=%s out_bytes=%s out_sha256=%s err_bytes=%s err_sha256=%s\n' \
    "$rst" "$(size "$OUT/$name.rust.out")" "$(hash "$OUT/$name.rust.out")" \
    "$(size "$OUT/$name.rust.err")" "$(hash "$OUT/$name.rust.err")"
  printf '  first differing stdout byte: %s\n' "$first"
  printf '  first differing stderr byte: %s\n' "$first_err"

  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' \
    "$name" "$zst" "$rst" \
    "$(size "$OUT/$name.zig.out")" "$(hash "$OUT/$name.zig.out")" \
    "$(size "$OUT/$name.rust.out")" "$(hash "$OUT/$name.rust.out")" \
    "$(size "$OUT/$name.zig.err")" "$(size "$OUT/$name.rust.err")" \
    "$first" >> "$summary"
}

run_case show-empty        "$CFG/empty/xdg"   +show-config --no-pager
run_case show-simple       "$CFG/simple/xdg"  +show-config --no-pager
run_case show-invalid      "$CFG/invalid/xdg" +show-config --no-pager
run_case validate-empty    "$CFG/empty/xdg"   +validate-config
run_case validate-simple   "$CFG/empty/xdg"   +validate-config --config-file="$CFG/simple/xdg/ghostty/config"
run_case validate-invalid  "$CFG/empty/xdg"   +validate-config --config-file="$CFG/invalid/xdg/ghostty/config"

echo "SUMMARY=$summary"
