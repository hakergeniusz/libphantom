#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# Copyright (c) 2026 libphantom contributors
#
# tools/cache-pack.sh - zcache-fs fallback packer for libphantom build artifacts.
#
# Mirrors the PLAN.md section 9 fallback flow: zstd -5, one archive per file
# >= 1 MiB, ~1 MiB tar bundles for smaller files, a content-hash-keyed
# manifest.json, batched archive moves, nice -n 19 / ionice -c 3 on every heavy
# step, and a hard refusal to run while cargo holds tasks/build.lock.
# This script never writes to /mnt/bad-computer, .raw/, or an sshfs path.
set -euo pipefail
export LC_ALL=C

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
REPO_DIR="$(cd -- "$SCRIPT_DIR/.." && pwd)"

SOURCE_DIR="/var/cache/zstd5/libphantom-target"
ARCHIVE_DIR="/var/cache/zstd5/libphantom-archive"
LOCK_FILE="$REPO_DIR/tasks/build.lock"
INDIVIDUAL_MIN=1048576
CHUNK_TARGET=1048576
BATCH_SIZE=16
DRY_RUN=0

usage() {
  cat <<'EOF'
Usage: tools/cache-pack.sh [OPTIONS]

Pack the fallback cargo target directory into content-addressed zstd -5
archives. This is the fallback for the missing zcache-fs mount; it never
touches /mnt/bad-computer, .raw/, or the backing sshfs path.

Options:
  --help                    Show this help and exit.
  --source DIR              Directory to pack (default:
                            /var/cache/zstd5/libphantom-target).
  --archive-dir DIR         Where archives + manifest.json are written
                            (default: /var/cache/zstd5/libphantom-archive).
  --lock FILE              Global build lock (default: tasks/build.lock).
  --individual-min BYTES    Files >= BYTES get their own .zst archive
                            (default: 1048576 = 1 MiB).
  --chunk-target BYTES      Approximate unpacked size of a small-file tar
                            bundle (default: 1048576 = 1 MiB).
  --batch-size N            Archives moved per batch (default: 16).
  --dry-run                 List the plan; write no archives or manifest.

Behavior:
  - Takes tasks/build.lock non-blocking for the whole run: if cargo (or any
    other build) holds it, this script exits immediately instead of packing.
  - Every hashing, tar, and zstd step runs under 'nice -n 19 ionice -c 3'.
  - Files >= --individual-min: one <sha256>.zst per file.
  - Smaller files: tar (deterministic order/mtime/owner) piped to zstd -5,
    bundled until the next file would exceed --chunk-target.
  - Archives are staged locally and moved in batches of --batch-size.
  - manifest.json is keyed by the SHA-256 of each input file's content; each
    entry records the original relative path, byte count, and archive.
  - Re-running is idempotent: an archive that already exists is reused.
  - Empty .pack.* staging directories may be left behind after a run; they
    contain no data after a successful move.

Example:
  tools/cache-pack.sh --source /var/cache/zstd5/libphantom-target \
      --archive-dir /var/cache/zstd5/libphantom-archive
EOF
}

die() { printf 'cache-pack: %s\n' "$*" >&2; exit 1; }

# Parse --help first so help works without any preconditions.
while (($#)); do
  case "$1" in
    -h|--help) usage; exit 0 ;;
    --source)
      (($# >= 2)) || die "--source needs a value"
      SOURCE_DIR=$2; shift 2 ;;
    --source=*) SOURCE_DIR=${1#*=}; shift ;;
    --archive-dir)
      (($# >= 2)) || die "--archive-dir needs a value"
      ARCHIVE_DIR=$2; shift 2 ;;
    --archive-dir=*) ARCHIVE_DIR=${1#*=}; shift ;;
    --lock)
      (($# >= 2)) || die "--lock needs a value"
      LOCK_FILE=$2; shift 2 ;;
    --lock=*) LOCK_FILE=${1#*=}; shift ;;
    --individual-min)
      (($# >= 2)) || die "--individual-min needs a value"
      INDIVIDUAL_MIN=$2; shift 2 ;;
    --individual-min=*) INDIVIDUAL_MIN=${1#*=}; shift ;;
    --chunk-target)
      (($# >= 2)) || die "--chunk-target needs a value"
      CHUNK_TARGET=$2; shift 2 ;;
    --chunk-target=*) CHUNK_TARGET=${1#*=}; shift ;;
    --batch-size)
      (($# >= 2)) || die "--batch-size needs a value"
      BATCH_SIZE=$2; shift 2 ;;
    --batch-size=*) BATCH_SIZE=${1#*=}; shift ;;
    --dry-run) DRY_RUN=1; shift ;;
    --) shift; break ;;
    *) die "unknown option: $1 (try --help)" ;;
  esac
done

for tool in nice ionice zstd tar sha256sum jq stat realpath flock mktemp mv; do
  command -v "$tool" >/dev/null 2>&1 || die "required tool not found: $tool"
done
[[ "$INDIVIDUAL_MIN" =~ ^[0-9]+$ ]] && ((INDIVIDUAL_MIN >= 1)) || die "--individual-min must be a positive integer"
[[ "$CHUNK_TARGET" =~ ^[0-9]+$ ]] && ((CHUNK_TARGET >= 1)) || die "--chunk-target must be a positive integer"
[[ "$BATCH_SIZE" =~ ^[0-9]+$ ]] && ((BATCH_SIZE >= 1)) || die "--batch-size must be a positive integer"

canon() { realpath -m -- "$1" 2>/dev/null || printf '%s\n' "$1"; }

# Never let a path resolve into the zcache-fs backing store or sshfs mount.
assert_safe_path() {
  local label=$1 canon_path
  canon_path=$(canon "$2")
  case "$canon_path" in
    /mnt/bad-computer*|*/.raw/*|*/.raw|*/rust-build-cache/*)
      die "$label resolves to a forbidden zcache/sshfs path: $2 -> $canon_path" ;;
  esac
  printf '%s\n' "$canon_path"
}

CANON_SOURCE=$(assert_safe_path "source" "$SOURCE_DIR")
CANON_ARCHIVE=$(assert_safe_path "archive dir" "$ARCHIVE_DIR")
CANON_LOCK=$(assert_safe_path "lock file" "$LOCK_FILE")

case "$CANON_SOURCE" in
  "$CANON_ARCHIVE"|"$CANON_ARCHIVE"/*) die "archive dir must not be inside source" ;;
esac
case "$CANON_ARCHIVE" in
  "$CANON_SOURCE"|"$CANON_SOURCE"/*) die "source must not be inside archive dir" ;;
esac

[[ -d "$SOURCE_DIR" ]] || die "source directory does not exist: $SOURCE_DIR"
[[ -f "$LOCK_FILE" ]] || : > "$LOCK_FILE"

# Hold the global build lock for the entire run. Non-blocking: another
# cargo build/test (or another packer) makes us refuse immediately.
exec 9>"$LOCK_FILE" || die "cannot open lock file: $LOCK_FILE"
if ! flock -n 9; then
  die "tasks/build.lock is held by another build; refusing to pack (try again after it finishes)"
fi

if ((DRY_RUN == 0)); then
  mkdir -p -- "$ARCHIVE_DIR/individual" "$ARCHIVE_DIR/chunk"
  STAGE=$(mktemp -d "$ARCHIVE_DIR/.pack.XXXXXX")
  mkdir -p -- "$STAGE/individual" "$STAGE/chunk"
  TMP_FILES="$STAGE/files.ndjson"
  TMP_ARCHIVES="$STAGE/archives.ndjson"
  : > "$TMP_FILES"
  : > "$TMP_ARCHIVES"
else
  TMP_FILES=$(mktemp /tmp/ai-agent/cache-pack-files.XXXXXX)
  TMP_ARCHIVES=$(mktemp /tmp/ai-agent/cache-pack-archives.XXXXXX)
fi

low() { nice -n 19 ionice -c 3 "$@"; }

hash_file() {
  local out
  out=$(low sha256sum < "$1") || die "sha256sum failed: $1"
  printf '%s\n' "${out%% *}"
}

emit_file() { # sha256 path bytes archive
  jq -cn --arg hash "$1" --arg path "$2" --argjson bytes "$3" --arg archive "$4" \
    '{hash:$hash,path:$path,bytes:$bytes,archive:$archive}' >> "$TMP_FILES"
}

emit_archive() { # archive kind members bytes_in sha256
  jq -cn --arg archive "$1" --arg kind "$2" --argjson members "$3" \
    --argjson bytes "$4" --arg sha "$5" \
    '{archive:$archive,kind:$kind,members:$members,bytes_in:$bytes,sha256:$sha}' \
    >> "$TMP_ARCHIVES"
}

declare -a MOVE_INDIVIDUAL=() MOVE_CHUNK=()
queue_move() {
  if [[ "$2" == individual ]]; then
    MOVE_INDIVIDUAL+=("$1")
    if ((${#MOVE_INDIVIDUAL[@]} >= BATCH_SIZE)); then flush_moves individual; fi
  else
    MOVE_CHUNK+=("$1")
    if ((${#MOVE_CHUNK[@]} >= BATCH_SIZE)); then flush_moves chunk; fi
  fi
  return 0
}

flush_moves() {
  local label=$1 dest arr_name batch
  if [[ "$label" == individual ]]; then
    dest="$ARCHIVE_DIR/individual"; arr_name=MOVE_INDIVIDUAL
  else
    dest="$ARCHIVE_DIR/chunk"; arr_name=MOVE_CHUNK
  fi
  local -n ref=$arr_name
  while ((${#ref[@]})); do
    batch=("${ref[@]:0:BATCH_SIZE}")
    ref=("${ref[@]:BATCH_SIZE}")
    if ((DRY_RUN == 0)); then
      mv -- "${batch[@]}" "$dest/"
    fi
  done
}

# Small-file bundle state. All arrays are indexed in path-sorted order.
declare -a CHUNK_FILES=() CHUNK_RELS=() CHUNK_SIZES=() CHUNK_HASHES=()
CHUNK_BYTES=0

flush_chunk() {
  ((${#CHUNK_FILES[@]})) || return 0
  local key archive_rel archive stage sha i
  key=$(printf '%s\n' "${CHUNK_HASHES[@]}" | low sha256sum)
  key=${key%% *}
  archive_rel="chunk/$key.tar.zst"
  archive="$ARCHIVE_DIR/$archive_rel"

  if ((DRY_RUN == 0)); then
    if [[ -f "$archive" ]]; then
      sha=$(hash_file "$archive")
    else
      stage="$STAGE/chunk/$key.tar.zst"
      # Deterministic tar: sorted names, zero mtime, fixed owner, no extras.
      low tar --format=ustar --sort=name --mtime=@0 --owner=0 --group=0 \
        --numeric-owner --no-acls --no-xattrs --no-selinux \
        -cf - -C "$SOURCE_DIR" -- "${CHUNK_RELS[@]}" \
        | low zstd -5 -q -f -o "$stage"
      sha=$(hash_file "$stage")
      queue_move "$stage" chunk
    fi
  else
    sha=dry-run
  fi

  emit_archive "$archive_rel" chunk "${#CHUNK_FILES[@]}" "$CHUNK_BYTES" "$sha"
  for ((i = 0; i < ${#CHUNK_FILES[@]}; i++)); do
    emit_file "${CHUNK_HASHES[i]}" "${CHUNK_RELS[i]}" "${CHUNK_SIZES[i]}" "$archive_rel"
  done
  printf 'chunk: %s (%d files, %d bytes)\n' "$archive_rel" "${#CHUNK_FILES[@]}" "$CHUNK_BYTES"
  CHUNK_FILES=(); CHUNK_RELS=(); CHUNK_SIZES=(); CHUNK_HASHES=(); CHUNK_BYTES=0
}

shopt -s globstar nullglob
declare -a ALL_FILES=()
for path in "$SOURCE_DIR"/**/*; do
  [[ -f "$path" && ! -L "$path" ]] || continue
  # Refuse symlinked/derived files that resolve into the forbidden store.
  assert_safe_path "file" "$path" >/dev/null
  ALL_FILES+=("$path")
done

FILE_COUNT=0
for path in "${ALL_FILES[@]}"; do
  rel=${path#"$SOURCE_DIR"/}
  size=$(stat -c %s -- "$path") || die "stat failed: $path"
  hash=$(hash_file "$path")
  FILE_COUNT=$((FILE_COUNT + 1))

  if ((size >= INDIVIDUAL_MIN)); then
    archive_rel="individual/$hash.zst"
    archive="$ARCHIVE_DIR/$archive_rel"
    if ((DRY_RUN == 0)); then
      if [[ -f "$archive" ]]; then
        sha=$(hash_file "$archive")
      else
        stage="$STAGE/individual/$hash.zst"
        low zstd -5 -q -f -o "$stage" -- "$path"
        sha=$(hash_file "$stage")
        queue_move "$stage" individual
      fi
    else
      sha=dry-run
    fi
    emit_archive "$archive_rel" individual 1 "$size" "$sha"
    emit_file "$hash" "$rel" "$size" "$archive_rel"
    printf 'individual: %s -> %s\n' "$rel" "$archive_rel"
  else
    if ((${#CHUNK_FILES[@]})) && ((CHUNK_BYTES + size > CHUNK_TARGET)); then
      flush_chunk
    fi
    CHUNK_FILES+=("$path")
    CHUNK_RELS+=("$rel")
    CHUNK_SIZES+=("$size")
    CHUNK_HASHES+=("$hash")
    CHUNK_BYTES=$((CHUNK_BYTES + size))
  fi
done
flush_chunk
flush_moves individual
flush_moves chunk

if ((DRY_RUN)); then
  printf 'dry run: %d file(s) would be packed\n' "$FILE_COUNT"
  exit 0
fi

created=$(date -u +%Y-%m-%dT%H:%M:%SZ)
low jq -n \
  --slurpfile archives "$TMP_ARCHIVES" --slurpfile files "$TMP_FILES" \
  --arg created "$created" --arg source "$CANON_SOURCE" \
  --argjson threshold "$INDIVIDUAL_MIN" --argjson chunk "$CHUNK_TARGET" \
  --argjson file_count "$FILE_COUNT" \
  '($archives) as $a | ($files) as $f |
   {
     version: 1,
     created: $created,
     source: $source,
     compression: "zstd -5",
     threshold_bytes: $threshold,
     chunk_target_bytes: $chunk,
     summary: {files: $file_count, archives: ($a | length)},
     archives: ($a
       | map({key: .archive,
              value: {kind: .kind, members: .members,
                      bytes_in: .bytes_in, sha256: .sha256}})
       | from_entries),
     files_by_hash: ($f
       | group_by(.hash)
       | map({key: .[0].hash,
              value: map({path: .path, bytes: .bytes, archive: .archive})})
       | from_entries)
   }' > "$STAGE/manifest.json"

mv -- "$STAGE/manifest.json" "$ARCHIVE_DIR/manifest.json"
printf 'packed %d file(s) into %s; manifest: %s/manifest.json\n' \
  "$FILE_COUNT" "$CANON_ARCHIVE" "$CANON_ARCHIVE"
