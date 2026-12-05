#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
#
# Fetch the published forgery artefacts pinned in pins/zk-diff-harness/forgeries.json into the
# gitignored cache, verifying every file's SHA-256 against its pin BEFORE it reaches its cache path
# (SPEC 2.4, 5a, I7; CSK-003 D2). Replay only (C18, A2): from upstream (or --source) this script reads
# only the paths named in the committed pins, copies those files and nothing else, and never runs
# anything it fetches. The
# committed pins name none of upstream's forging material; that is a property of the pins file
# (checked by crates/zkd-core/tests/forgery_pins.rs), not something this script enforces.
#
#   scripts/zk-diff-harness/fetch-forgery.sh [--source DIR] [--cache DIR]
#
#   --source DIR  read each pinned file from DIR/<path> (a local tree laid out like the upstream
#                 repository at the pinned rev); no network access. Without it, each pinned path is
#                 fetched from the pinned repo at the pinned rev over HTTPS (raw.githubusercontent.com).
#   --cache DIR   cache root (default <kit root>/.cache/zk-diff-harness/forgeries). A verified file
#                 lands at DIR/<owner>-<rev>/<path>.
#
# The pins file is always the committed one, found from this script's location (trust root; there
# is deliberately no option to swap it).
#
# Exit 0: every pinned file is at its cache path and matches its pin. Exit 1: unreadable or
# malformed pins, a missing source dir or file, a failed download or non-200 reply, a symlink or
# non-directory among the folders below the cache root, a directory at a pinned path, or any
# SHA-256 mismatch (stderr names the pinned path). Exit 2: usage. A file that fails its check is
# removed; a cached file is re-hashed on every run and replaced if it no longer matches.
#
# Symlinks below the cache root are refused: every folder and every pinned path is checked before
# it is used. These are checks at one moment, not a lock; they do not protect against another
# process changing the cache while this script runs (a concurrent writer).
set -euo pipefail

root="$(CDPATH='' cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
pins="$root/pins/zk-diff-harness/forgeries.json"
cache="$root/.cache/zk-diff-harness/forgeries"
source_dir=""
use_source=0

usage() {
  echo "usage: scripts/zk-diff-harness/fetch-forgery.sh [--source DIR] [--cache DIR]" >&2
  exit 2
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --source)
      [ "$#" -ge 2 ] && [ -n "$2" ] || usage
      source_dir="$2"
      use_source=1
      shift 2
      ;;
    --cache)
      [ "$#" -ge 2 ] && [ -n "$2" ] || usage
      cache="$2"
      shift 2
      ;;
    -h | --help) usage ;;
    *) usage ;;
  esac
done

die() {
  echo "fetch-forgery: $*" >&2
  exit 1
}

if [ "$use_source" -eq 1 ] && [ ! -d "$source_dir" ]; then
  die "--source $source_dir is not a directory"
fi
if [ "$use_source" -eq 0 ]; then
  command -v curl >/dev/null 2>&1 || die "curl not found (needed without --source)"
fi
command -v sha256sum >/dev/null 2>&1 || die "sha256sum not found"
command -v python3 >/dev/null 2>&1 || die "python3 not found (needed to parse the pins strictly)"

# Strict parse of the pins (C10): unknown or duplicate keys, wrong types and malformed values are
# rejected. Prints one line per pinned file: owner, name, rev, path, sha256 (tab-separated).
entries="$(
  python3 -I - "$pins" <<'PY'
import json
import re
import sys

HEX40 = re.compile(r"[0-9a-f]{40}")
HEX64 = re.compile(r"[0-9a-f]{64}")
DATE = re.compile(r"[0-9]{4}-[0-9]{2}-[0-9]{2}")
ID = re.compile(r"[a-z0-9_]+")
REPO = re.compile(r"https://github\.com/([A-Za-z0-9-]+)/([A-Za-z0-9._-]+)")
COMPONENT = re.compile(r"[A-Za-z0-9._-]+")
ROLES = ["proof", "public_inputs", "vk"]


def fail(msg):
    sys.stderr.write("fetch-forgery: pins/zk-diff-harness/forgeries.json: " + msg + "\n")
    sys.exit(1)


def no_dupes(pairs):
    out = {}
    for k, v in pairs:
        if k in out:
            fail("duplicate key " + repr(k))
        out[k] = v
    return out


def no_constant(name):
    fail("non-standard JSON constant " + name)


def keys(obj, allowed, required, what):
    if not isinstance(obj, dict):
        fail(what + " must be an object")
    for k in obj:
        if k not in allowed:
            fail(what + ": unknown key " + repr(k))
    for k in required:
        if k not in obj:
            fail(what + ": missing key " + repr(k))


def string(obj, key, what, pattern=None):
    v = obj[key]
    if not isinstance(v, str):
        fail(what + ": " + key + " must be a string")
    if pattern is not None and not pattern.fullmatch(v):
        fail(what + ": malformed " + key + " " + repr(v))
    return v


try:
    with open(sys.argv[1], "r", encoding="utf-8") as fh:
        text = fh.read()
except OSError as e:
    fail("cannot read: " + str(e))
try:
    doc = json.loads(text, object_pairs_hook=no_dupes, parse_constant=no_constant)
except ValueError as e:
    fail("invalid JSON: " + str(e))

keys(doc, ["schema", "checked_on", "note", "artefacts"], ["schema", "checked_on", "artefacts"], "top level")
if string(doc, "schema", "top level") != "zkd-pins-forgeries/1":
    fail("schema must be zkd-pins-forgeries/1")
string(doc, "checked_on", "top level", DATE)
if "note" in doc:
    string(doc, "note", "top level")
arts = doc["artefacts"]
if not isinstance(arts, list) or not arts:
    fail("artefacts must be a non-empty array")

ids = set()
cache_paths = set()
lines = []
for a in arts:
    keys(
        a,
        ["id", "repo", "rev", "demonstrated_against", "publish_verdicts_for", "note", "files"],
        ["id", "repo", "rev", "demonstrated_against", "publish_verdicts_for", "files"],
        "artefact",
    )
    aid = string(a, "id", "artefact", ID)
    what = "artefact " + aid
    if aid in ids:
        fail("duplicate artefact id " + aid)
    ids.add(aid)
    m = REPO.fullmatch(string(a, "repo", what))
    if m is None or m.group(2) in (".", ".."):
        fail(what + ": repo must be https://github.com/<owner>/<name>")
    owner, name = m.group(1), m.group(2)
    rev = string(a, "rev", what, HEX40)
    string(a, "demonstrated_against", what, HEX40)
    pub = a["publish_verdicts_for"]
    if not isinstance(pub, list) or not all(isinstance(x, str) and ID.fullmatch(x) for x in pub):
        fail(what + ": publish_verdicts_for must be an array of verifier ids")
    if "note" in a:
        string(a, "note", what)
    files = a["files"]
    if not isinstance(files, list):
        fail(what + ": files must be an array")
    roles = []
    for f in files:
        keys(f, ["role", "path", "sha256"], ["role", "path", "sha256"], what + " file entry")
        role = string(f, "role", what)
        path = string(f, "path", what)
        sha = string(f, "sha256", what, HEX64)
        parts = path.split("/")
        if not all(COMPONENT.fullmatch(c) and c not in (".", "..") for c in parts):
            fail(what + ": path must be relative, without empty, . or .. components: " + repr(path))
        key = (owner, rev, path)
        if key in cache_paths:
            fail(what + ": duplicate path " + path)
        cache_paths.add(key)
        roles.append(role)
        lines.append("\t".join([owner, name, rev, path, sha]))
    if sorted(roles) != ROLES:
        fail(what + ": files must have exactly one each of proof, public_inputs, vk")

sys.stdout.write("\n".join(lines) + "\n")
PY
)" || die "cannot use the pins file"

sha256_of() {
  local h
  h="$(sha256sum <"$1")" || return 1
  printf '%s\n' "${h%% *}"
}

tmp=""
cleanup() {
  if [ -n "$tmp" ]; then rm -f -- "$tmp"; fi
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM

# Walks the directories from the cache root down to "$cache/$1", never following a symlink below
# the cache root (SPEC 2.4 "Cache symlinks"). With $2 = 1 it creates the missing ones; with $2 = 0
# it only checks the ones that exist. Fails if a component is a symlink or not a directory.
cache_dirs() {
  local d="$cache" c parts
  if [ "$2" -eq 1 ]; then
    mkdir -p -- "$cache" || return 1
  fi
  IFS=/ read -r -a parts <<<"$1"
  for c in "${parts[@]}"; do
    d="$d/$c"
    if [ -L "$d" ]; then
      echo "fetch-forgery: FAIL $path: $d is a symlink below the cache root; not following it" >&2
      return 1
    fi
    if [ ! -e "$d" ]; then
      [ "$2" -eq 1 ] || return 0
      mkdir -- "$d" || {
        echo "fetch-forgery: FAIL $path: cannot create $d" >&2
        return 1
      }
    fi
    if [ ! -d "$d" ]; then
      echo "fetch-forgery: FAIL $path: $d is not a directory" >&2
      return 1
    fi
  done
}

failed=0
# Newline-delimited sets of folders (relative to the cache root): every one seen, and those that
# failed the symlink / non-directory check.
seen_dirs=$'\n'
bad_dirs=$'\n'

# Pass 1, before any file is placed: check every folder a pinned file needs (symlink check first),
# then remove temporary files left in it by an earlier run that was killed (links, not their
# targets). Doing this once per folder up front means a cleanup can never remove a file that this
# run has already placed and verified.
while IFS=$'\t' read -r owner name rev path want; do
  [ -n "$owner" ] || continue
  reldir="$owner-$rev"
  case "$path" in */*) reldir="$reldir/${path%/*}" ;; esac
  case "$seen_dirs" in *$'\n'"$reldir"$'\n'*) continue ;; esac
  seen_dirs="$seen_dirs$reldir"$'\n'

  if ! cache_dirs "$reldir" 0; then
    bad_dirs="$bad_dirs$reldir"$'\n'
    failed=1
    continue
  fi
  if [ -d "$cache/$reldir" ]; then
    for stale in "$cache/$reldir"/.fetch-forgery.*; do
      if [ -L "$stale" ] || [ -f "$stale" ]; then
        rm -f -- "$stale" || echo "fetch-forgery: cannot remove stale temporary file $stale" >&2
      fi
    done
  fi
done <<<"$entries"

# Pass 2: place and verify each pinned file.
while IFS=$'\t' read -r owner name rev path want; do
  [ -n "$owner" ] || continue
  final="$cache/$owner-$rev/$path"
  reldir="$owner-$rev"
  case "$path" in */*) reldir="$reldir/${path%/*}" ;; esac

  # A folder that failed pass 1 was reported there; each file in it is named here too.
  case "$bad_dirs" in *$'\n'"$reldir"$'\n'*)
    echo "fetch-forgery: FAIL $path: its folder $cache/$reldir failed the check above" >&2
    failed=1
    continue
    ;;
  esac
  if ! cache_dirs "$reldir" 0; then
    failed=1
    continue
  fi

  # A cached file is never trusted without re-hashing it, and a symlink is never trusted at all.
  if [ -L "$final" ]; then
    echo "fetch-forgery: cached $path is a symlink; removing the link (not its target)" >&2
    rm -f -- "$final" || {
      echo "fetch-forgery: FAIL $path: cannot remove the symlink $final" >&2
      failed=1
      continue
    }
  elif [ -d "$final" ]; then
    echo "fetch-forgery: FAIL $path: $final is a directory, not a file; not removing it" >&2
    failed=1
    continue
  elif [ -e "$final" ] && [ ! -f "$final" ]; then
    echo "fetch-forgery: cached $path is not a regular file; removing it" >&2
    rm -f -- "$final" || {
      echo "fetch-forgery: FAIL $path: cannot remove $final" >&2
      failed=1
      continue
    }
  elif [ -f "$final" ]; then
    if [ "$(sha256_of "$final")" = "$want" ]; then
      echo "fetch-forgery: ok (cached) $path sha256 $want" >&2
      continue
    fi
    echo "fetch-forgery: cached $path does not match its pin; removing it" >&2
    rm -f -- "$final" || {
      echo "fetch-forgery: FAIL $path: cannot remove the stale cached file" >&2
      failed=1
      continue
    }
  fi

  if [ "$use_source" -eq 1 ]; then
    src="$source_dir/$path"
    if [ ! -f "$src" ] || [ ! -r "$src" ]; then
      echo "fetch-forgery: FAIL $path: missing from --source $source_dir" >&2
      failed=1
      continue
    fi
  fi

  if ! cache_dirs "$reldir" 1; then
    failed=1
    continue
  fi
  # Bytes go to a temporary name next to the final path; they move into place only if they match
  # the pin for this exact path.
  tmp="$(mktemp -- "$(dirname -- "$final")/.fetch-forgery.XXXXXX")"
  if [ "$use_source" -eq 1 ]; then
    if ! cat -- "$src" >"$tmp"; then
      echo "fetch-forgery: FAIL $path: cannot read from --source $source_dir" >&2
      rm -f -- "$tmp"
      tmp=""
      failed=1
      continue
    fi
  else
    url="https://raw.githubusercontent.com/$owner/$name/$rev/$path"
    echo "fetch-forgery: $path <- $url" >&2
    # Redirects are not followed (no -L); any reply other than 200 is a failure.
    if ! status="$(curl -q --fail --silent --show-error --proto '=https' --connect-timeout 20 \
      --max-time 120 --max-filesize 1048576 --write-out '%{http_code}' --output "$tmp" -- "$url")"; then
      echo "fetch-forgery: FAIL $path: download failed" >&2
      rm -f -- "$tmp"
      tmp=""
      failed=1
      continue
    fi
    if [ "$status" != "200" ]; then
      echo "fetch-forgery: FAIL $path: HTTP status $status, expected 200 (redirects are not followed)" >&2
      rm -f -- "$tmp"
      tmp=""
      failed=1
      continue
    fi
  fi

  got="$(sha256_of "$tmp")" || got=""
  if [ "$got" != "$want" ]; then
    echo "fetch-forgery: FAIL $path: sha256 ${got:-unreadable} does not match the pin $want" >&2
    rm -f -- "$tmp"
    tmp=""
    failed=1
    continue
  fi
  mv -f -- "$tmp" "$final"
  tmp=""
  echo "fetch-forgery: ok $path sha256 $want -> $final" >&2
done <<<"$entries"

if [ "$failed" -ne 0 ]; then
  die "one or more pinned files could not be placed and verified (see the messages above); do not use this cache until a run exits 0"
fi
echo "fetch-forgery: every pinned file matches its SHA-256 under $cache" >&2
