#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# Copyright (c) 2026 libphantom contributors (MIT)
# Upstream: src/cli/ghostty.zig @ c4b980bff796ec248a395241593779c5bfa08a29
# Port date: 2026-11-28
# T-0306: byte-diff every implemented `+` action (plus an action-help sweep)
# against the pinned Zig oracle. Writes raw streams, exit codes, byte counts,
# sha256 and first differing bytes under notes/parity/evidence/all-actions/.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ORACLE="${ORACLE:-/var/cache/zstd5/zig-out/bin/ghostty}"
PHANTOM="${PHANTOM:-/var/cache/zstd5/libphantom-target/debug/phantom-cli-parity-harness}"
OUT="${OUT:-$ROOT/notes/parity/evidence/all-actions}"
CFG="/tmp/ai-agent/t0306-configs"
STATE="/tmp/ai-agent/t0306-state"
CACHE="/tmp/ai-agent/t0306-cache"

# All scratch paths are agent-owned tmpfs scratch; recreate them so the run is
# reproducible and the oracle never sees a host config or SSH cache.
rm -rf "$CFG" "$STATE" "$CACHE"
mkdir -p "$CFG/empty/xdg" "$CFG/simple/xdg/ghostty" "$CFG/invalid/xdg/ghostty" \
         "$STATE/ghostty" "$CACHE/ghostty"
printf 'font-family = JetBrains Mono\nfont-size = 14\nbackground = 0x1a1b26\nwindow-decoration = false\n' \
  > "$CFG/simple/xdg/ghostty/config"
printf 'font-size = not-a-number\nnot-a-real-key = 42\n' \
  > "$CFG/invalid/xdg/ghostty/config"

mkdir -p "$OUT"
summary="$OUT/summary.tsv"
inputs="$OUT/inputs.tsv"
commands="$OUT/commands.tsv"
: > "$summary"
: > "$inputs"
: > "$commands"
{
  printf 'simple\t%s\t' "$CFG/simple/xdg/ghostty/config"
  sha256sum "$CFG/simple/xdg/ghostty/config" | cut -d' ' -f1
  printf 'invalid\t%s\t' "$CFG/invalid/xdg/ghostty/config"
  sha256sum "$CFG/invalid/xdg/ghostty/config" | cut -d' ' -f1
  printf 'empty\t%s\t(none)\n' "$CFG/empty/xdg"
  printf 'state\t%s\t(empty)\n' "$STATE"
} >> "$inputs"

hash() { sha256sum "$1" | cut -d' ' -f1; }
size() { stat -c%s "$1"; }

# `cmp -l` prints nothing when one stream is a strict prefix of the other.
first_diff() {
  local a="$1" b="$2" line sa sb extra off val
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
    extra="$2"; off=$((sa + 1))
    val="$(od -An -tu1 -j "$sa" -N1 "$extra" | tr -d ' ')"
    echo "byte $off: EOF-vs-decimal:$val (extra data in $extra)"
  else
    extra="$1"; off=$((sb + 1))
    val="$(od -An -tu1 -j "$sb" -N1 "$extra" | tr -d ' ')"
    echo "byte $off: EOF-vs-decimal:$val (extra data in $extra)"
  fi
}

run_case() {
  local name="$1" xdg="$2" kind="$3"; shift 3
  local cmd_zig=("$ORACLE" "$@")
  local cmd_rust=("$PHANTOM" "$@")
  local env_prefix="XDG_CONFIG_HOME=$xdg XDG_STATE_HOME=$STATE XDG_CACHE_HOME=$CACHE"

  printf 'CASE %s [%s]\n  zig:   %s timeout 10s nice -n 19 ionice -c 3 %s\n  rust:  %s timeout 10s nice -n 19 ionice -c 3 %s\n' \
    "$name" "$kind" "$env_prefix" "${cmd_zig[*]}" "$env_prefix" "${cmd_rust[*]}"
  printf '%s\t%s\t%s\t%s\t%s\n' "$name" "$kind" "$*" \
    "$env_prefix timeout 10s nice -n 19 ionice -c 3 ${cmd_zig[*]}" \
    "$env_prefix timeout 10s nice -n 19 ionice -c 3 ${cmd_rust[*]}" >> "$commands"

  XDG_CONFIG_HOME="$xdg" XDG_STATE_HOME="$STATE" XDG_CACHE_HOME="$CACHE" \
    timeout 10s nice -n 19 ionice -c 3 "${cmd_zig[@]}" \
    > "$OUT/$name.zig.out" 2> "$OUT/$name.zig.err"
  local zst=$?
  XDG_CONFIG_HOME="$xdg" XDG_STATE_HOME="$STATE" XDG_CACHE_HOME="$CACHE" \
    timeout 10s nice -n 19 ionice -c 3 "${cmd_rust[@]}" \
    > "$OUT/$name.rust.out" 2> "$OUT/$name.rust.err"
  local rst=$?

  local first_out first_err status
  first_out="$(first_diff "$OUT/$name.zig.out" "$OUT/$name.rust.out")"
  first_err="$(first_diff "$OUT/$name.zig.err" "$OUT/$name.rust.err")"
  if [[ "$zst" == "$rst" && "$first_out" == "identical" && "$first_err" == "identical" ]]; then
    status=PASS
  else
    status=FAIL
  fi

  printf '  zig exit=%s out_bytes=%s out_sha256=%s err_bytes=%s err_sha256=%s\n' \
    "$zst" "$(size "$OUT/$name.zig.out")" "$(hash "$OUT/$name.zig.out")" \
    "$(size "$OUT/$name.zig.err")" "$(hash "$OUT/$name.zig.err")"
  printf '  rust exit=%s out_bytes=%s out_sha256=%s err_bytes=%s err_sha256=%s\n' \
    "$rst" "$(size "$OUT/$name.rust.out")" "$(hash "$OUT/$name.rust.out")" \
    "$(size "$OUT/$name.rust.err")" "$(hash "$OUT/$name.rust.err")"
  printf '  first differing stdout byte: %s\n  first differing stderr byte: %s\n  verdict: %s\n' \
    "$first_out" "$first_err" "$status"

  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' \
    "$name" "$kind" "$zst" "$rst" \
    "$(size "$OUT/$name.zig.out")" "$(hash "$OUT/$name.zig.out")" \
    "$(size "$OUT/$name.rust.out")" "$(hash "$OUT/$name.rust.out")" \
    "$(size "$OUT/$name.zig.err")" "$(size "$OUT/$name.rust.err")" \
    "$first_out" "$first_err" "$status" >> "$summary"
}

E="$CFG/empty/xdg"
S="$CFG/simple/xdg"
I="$CFG/invalid/xdg"

# Implemented action bodies: primary, non-interactive invocations.
run_case version_plus       "$E" implemented +version
run_case version_flag       "$E" implemented --version
run_case help_plus          "$E" implemented +help
run_case help_flag          "$E" implemented --help
run_case list_actions       "$E" implemented +list-actions
run_case list_actions_docs  "$E" implemented +list-actions --docs
run_case explain_option     "$E" implemented +explain-config font-size --no-pager
run_case explain_keybind    "$E" implemented +explain-config --keybind=copy_to_clipboard --no-pager
run_case explain_unknown    "$E" implemented +explain-config no-such-option --no-pager
run_case ssh_cache_empty    "$E" implemented +ssh-cache
run_case show_empty         "$E" implemented +show-config --no-pager
run_case show_simple        "$S" implemented +show-config --no-pager
run_case show_invalid       "$I" implemented +show-config --no-pager
run_case validate_empty     "$E" implemented +validate-config
run_case validate_simple    "$E" implemented +validate-config --config-file="$CFG/simple/xdg/ghostty/config"
run_case validate_invalid   "$E" implemented +validate-config --config-file="$CFG/invalid/xdg/ghostty/config"

# Framework help path: every action has an implemented `--help` route in the
# ported dispatcher, even where the action body itself is deferred.
for a in version help list-fonts list-keybinds list-themes list-colors \
         list-actions ssh ssh-cache edit-config show-config explain-config \
         validate-config show-face crash-report boo new-window new-tab \
         toggle-quick-terminal; do
  run_case "help_$a" "$E" help-path "+$a" --help
done

echo "SUMMARY=$summary"
echo "INPUTS=$inputs"
