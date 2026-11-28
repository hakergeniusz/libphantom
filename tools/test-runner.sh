#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# Copyright (c) 2026 libphantom contributors
#
# tools/test-runner.sh - run the libphantom workspace tests under the global
# build lock, at low CPU/IO priority, with the zcache-fs fallback target dir,
# and record per-crate results as JSON.
set -euo pipefail
export LC_ALL=C

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
REPO_DIR="$(cd -- "$SCRIPT_DIR/.." && pwd)"

WORKSPACE_DIR="$REPO_DIR/port"
TARGET_DIR=""
LOCK_FILE="$REPO_DIR/tasks/build.lock"
LOCK_WAIT=900
OUTPUT=""
DRY_RUN=0
declare -a EXTRA=()

usage() {
  cat <<'EOF'
Usage: tools/test-runner.sh --output FILE [OPTIONS] [-- cargo-test-args...]

Run `cargo test` once per workspace crate. Every cargo invocation is wrapped
in `flock -x tasks/build.lock` and `nice -n 19 ionice -c 3`, and uses the
zcache-fs target dir when the mount exists, otherwise the local fallback.

Options:
  --help                  Show this help and exit.
  --output FILE           Required. Where to write the results JSON.
  --workspace-dir DIR     Cargo workspace root (default: <repo>/port).
  --target-dir DIR        Override CARGO_TARGET_DIR (default: auto-detect).
  --lock FILE             Global build lock (default: <repo>/tasks/build.lock).
  --lock-wait SECONDS     Max time to wait for the lock per crate (default: 900).
  --extra ARG             Extra argument passed to `cargo test`; repeatable.
  --dry-run               Print the plan and detected crates; run no tests.
  --                      Remaining arguments are appended to `cargo test`.

Output:
  A JSON document with schema "libphantom-test-results/1", containing the
  target dir used, per-crate status/exit code/test counts/duration, and a
  summary. Per-crate stdout+stderr is kept in <output>.logs/<crate>.log.
  Exit status is 0 only when every crate passed.

Prerequisites:
  - <workspace-dir>/Cargo.toml must exist (T-0006 owns the workspace; this
    tool deliberately does not create one).
  - At least 3 GB available RAM (per tasks/BUILD-PROTOCOL.md).

Example:
  tools/test-runner.sh --output /var/cache/zstd5/libphantom-tests.json \
      --extra --release
EOF
}

die() { printf 'test-runner: %s\n' "$*" >&2; exit 1; }
warn() { printf 'test-runner: %s\n' "$*" >&2; }

# Handle --help before any other checks so help always works.
while (($#)); do
  case "$1" in
    -h|--help) usage; exit 0 ;;
    --output)
      (($# >= 2)) || die "--output needs a value"
      OUTPUT=$2; shift 2 ;;
    --output=*) OUTPUT=${1#*=}; shift ;;
    --workspace-dir)
      (($# >= 2)) || die "--workspace-dir needs a value"
      WORKSPACE_DIR=$2; shift 2 ;;
    --workspace-dir=*) WORKSPACE_DIR=${1#*=}; shift ;;
    --target-dir)
      (($# >= 2)) || die "--target-dir needs a value"
      TARGET_DIR=$2; shift 2 ;;
    --target-dir=*) TARGET_DIR=${1#*=}; shift ;;
    --lock)
      (($# >= 2)) || die "--lock needs a value"
      LOCK_FILE=$2; shift 2 ;;
    --lock=*) LOCK_FILE=${1#*=}; shift ;;
    --lock-wait)
      (($# >= 2)) || die "--lock-wait needs a value"
      LOCK_WAIT=$2; shift 2 ;;
    --lock-wait=*) LOCK_WAIT=${1#*=}; shift ;;
    --extra)
      (($# >= 2)) || die "--extra needs a value"
      EXTRA+=("$2"); shift 2 ;;
    --dry-run) DRY_RUN=1; shift ;;
    --) shift; EXTRA+=("$@"); break ;;
    *) die "unknown option: $1 (try --help)" ;;
  esac
done

[[ -n "$OUTPUT" ]] || die "--output FILE is required (try --help)"
[[ "$LOCK_WAIT" =~ ^[0-9]+$ ]] && ((LOCK_WAIT >= 1)) || die "--lock-wait must be a positive integer"

for tool in nice ionice flock cargo jq awk stat mktemp mv date mountpoint; do
  command -v "$tool" >/dev/null 2>&1 || die "required tool not found: $tool"
done

[[ -f "$WORKSPACE_DIR/Cargo.toml" ]] || die \
  "no Cargo workspace at $WORKSPACE_DIR (T-0006 owns it; this runner does not create one)"

# Memory guard from tasks/BUILD-PROTOCOL.md: do not start below 3 GB available.
# A dry run never starts a build, so it is exempt.
available=$(free -g | awk '/^Mem:/{print $7}')
if ((DRY_RUN == 0)); then
  if [[ "$available" =~ ^[0-9]+$ ]] && ((available < 3)); then
    die "only ${available} GB available RAM; build protocol requires >= 3 GB"
  fi
  if ! [[ "$available" =~ ^[0-9]+$ ]]; then
    warn "could not parse available RAM from 'free -g'; continuing"
  fi
fi

# zcache-fs pre-flight. The mount is never probed beyond mountpoint -q and
# never remounted; when absent, use the local fallback target directory.
if mountpoint -q /mnt/bad-computer/rust-build-cache/libphantom 2>/dev/null; then
  DEFAULT_TARGET=/mnt/bad-computer/rust-build-cache/libphantom/target-live
  TARGET_SOURCE=zcache-fs
else
  DEFAULT_TARGET=/var/cache/zstd5/libphantom-target
  TARGET_SOURCE=fallback
fi
if [[ -z "$TARGET_DIR" ]]; then
  TARGET_DIR=$DEFAULT_TARGET
fi

OUTPUT_DIR="$(cd -- "$(dirname -- "$OUTPUT")" && pwd)"
OUTPUT_FILE="$OUTPUT_DIR/$(basename -- "$OUTPUT")"
LOG_DIR="$OUTPUT_FILE.logs"

case "$TARGET_DIR" in
  */.raw/*|*/.raw)
    die "target dir is the raw zcache backing store; only target-live is allowed" ;;
  /mnt/bad-computer/*)
    [[ "$TARGET_DIR" == /mnt/bad-computer/rust-build-cache/libphantom/target-live ]] \
      || die "under the zcache mount only target-live is allowed" ;;
esac

if ((DRY_RUN)); then
  printf 'workspace: %s\n' "$WORKSPACE_DIR"
  printf 'target:    %s (%s)\n' "$TARGET_DIR" "$TARGET_SOURCE"
  printf 'lock:      %s (wait %ss)\n' "$LOCK_FILE" "$LOCK_WAIT"
  printf 'output:    %s\n' "$OUTPUT_FILE"
  printf 'extra:     %s\n' "${EXTRA[*]:-<none>}"
fi

WORK=$(mktemp -d /tmp/ai-agent/test-runner.XXXXXX)
RESULTS="$WORK/results.ndjson"

low() { nice -n 19 ionice -c 3 "$@"; }

# Hold a global lock across metadata + every test invocation. The lock is
# released between crates so other agents can build in the gaps.
exec 9>"$LOCK_FILE" || die "cannot open lock file: $LOCK_FILE"
if ! flock -x -w "$LOCK_WAIT" 9; then
  die "could not acquire $LOCK_FILE within ${LOCK_WAIT}s"
fi

started=$(date -u +%Y-%m-%dT%H:%M:%SZ)
if ! low cargo metadata --no-deps --format-version 1 \
    --manifest-path "$WORKSPACE_DIR/Cargo.toml" > "$WORK/metadata.json" 2> "$WORK/metadata.err"; then
  cat "$WORK/metadata.err" >&2
  die "cargo metadata failed; is $WORKSPACE_DIR a valid workspace?"
fi
jq -r '.packages[] | [.name, .manifest_path] | @tsv' "$WORK/metadata.json" > "$WORK/crates.tsv"
[[ -s "$WORK/crates.tsv" ]] || die "workspace has no member crates: $WORKSPACE_DIR"

if ((DRY_RUN)); then
  printf 'crates:\n'
  cat "$WORK/crates.tsv"
  printf 'dry run: no tests were executed\n'
  exit 0
fi

mkdir -p -- "$OUTPUT_DIR" "$LOG_DIR" "$TARGET_DIR"
crate_total=0
crate_passed=0
crate_failed=0

while IFS=$'\t' read -r crate_name crate_manifest; do
  [[ -n "$crate_name" ]] || continue
  crate_total=$((crate_total + 1))
  log_file="$LOG_DIR/$crate_name.log"
  printf 'running %s ...\n' "$crate_name" >&2

  if ! flock -x -w "$LOCK_WAIT" 9; then
    printf 'lock timeout before %s\n' "$crate_name" >&2
    jq -cn --arg name "$crate_name" --arg manifest "$crate_manifest" \
      --arg log "$log_file" --arg started "$(date -u +%Y-%m-%dT%H:%M:%SZ)" \
      '{name:$name, manifest_path:$manifest, status:"lock_timeout",
        exit_code:null, tests:{passed:0,failed:0,ignored:0,measured:0},
        duration_ms:0, log:$log, started:$started}' >> "$RESULTS"
    crate_failed=$((crate_failed + 1))
    continue
  fi

  start_ms=$(date +%s%3N)
  set +e
  (
    cd "$WORKSPACE_DIR"
    CARGO_TARGET_DIR="$TARGET_DIR" low cargo test --manifest-path "$crate_manifest" "${EXTRA[@]}" 2>&1
  ) > "$log_file"
  rc=$?
  set -e
  duration_ms=$(( $(date +%s%3N) - start_ms ))
  flock -u 9

  counts=$(awk '
    /test result:/ {
      for (i = 1; i <= NF; i++) {
        if ($i == "passed;") passed += $(i-1)
        else if ($i == "failed;") failed += $(i-1)
        else if ($i == "ignored;") ignored += $(i-1)
        else if ($i == "measured;") measured += $(i-1)
      }
    }
    END { printf "%d %d %d %d", passed, failed, ignored, measured }
  ' "$log_file")
  read -r n_passed n_failed n_ignored n_measured <<< "$counts"

  if ((rc == 0)); then
    status=passed
    crate_passed=$((crate_passed + 1))
  else
    status=failed
    crate_failed=$((crate_failed + 1))
  fi
  printf '  %s (exit %d, %s passed / %s failed, %d ms)\n' \
    "$status" "$rc" "$n_passed" "$n_failed" "$duration_ms" >&2

  jq -cn --arg name "$crate_name" --arg manifest "$crate_manifest" \
    --arg status "$status" --argjson rc "$rc" --arg log "$log_file" \
    --arg started "$(date -u +%Y-%m-%dT%H:%M:%SZ)" \
    --argjson passed "$n_passed" --argjson failed "$n_failed" \
    --argjson ignored "$n_ignored" --argjson measured "$n_measured" \
    --argjson duration "$duration_ms" \
    '{name:$name, manifest_path:$manifest, status:$status, exit_code:$rc,
      tests:{passed:$passed, failed:$failed, ignored:$ignored, measured:$measured},
      duration_ms:$duration, log:$log, started:$started}' >> "$RESULTS"
done < "$WORK/crates.tsv"

finished=$(date -u +%Y-%m-%dT%H:%M:%SZ)
low jq -n --slurpfile crates "$RESULTS" \
  --arg schema "libphantom-test-results/1" \
  --arg started "$started" --arg finished "$finished" \
  --arg workspace "$WORKSPACE_DIR" --arg target "$TARGET_DIR" \
  --arg target_source "$TARGET_SOURCE" --arg lock "$LOCK_FILE" \
  --argjson total "$crate_total" --argjson passed "$crate_passed" \
  --argjson failed "$crate_failed" \
  '($crates[0]) as $c |
   {schema:$schema, started:$started, finished:$finished,
    workspace:$workspace, target_dir:$target, target_source:$target_source,
    lock:$lock, crates:$c,
    summary:{crates:$total, passed:$passed, failed:$failed}}' \
  > "$WORK/results.json"
mv -- "$WORK/results.json" "$OUTPUT_FILE"
printf 'results: %s (logs: %s)\n' "$OUTPUT_FILE" "$LOG_DIR" >&2
((crate_failed == 0))
