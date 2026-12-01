#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
#
# OPTIONAL, for humans and reviewers: shallow-fetch the verifier sources at the pinned commits into
# third_party/<id> so they can be read and diffed locally (for example PR #38 against Perch's
# zk.rs). The harness itself does not need this: the adapters pull the same commits as git
# dependencies. third_party/ is git-ignored. Nothing here is copied into the repository (G-LICENCE).
#
#   scripts/zk-diff-harness/fetch-verifiers.sh [DEST]     # default DEST=third_party
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
dest="${1:-$root/third_party}"
mkdir -p "$dest"

cd "$root"
cargo run -q -p sik-zkd-cli -- pins list 2>/dev/null | while IFS=$'\t' read -r id repo rev crate_path; do
  d="$dest/$id"
  mkdir -p "$d"
  if [ ! -d "$d/.git" ]; then git -C "$d" init -q; git -C "$d" remote add origin "$repo"; fi
  if [ "$(git -C "$d" rev-parse -q --verify HEAD 2>/dev/null || true)" != "$rev" ]; then
    echo "fetch-verifiers: $id <- $repo @ $rev" >&2
    git -C "$d" fetch -q --depth 1 origin "$rev"
    git -C "$d" checkout -q --detach FETCH_HEAD
  fi
  echo "fetch-verifiers: $id at $(git -C "$d" rev-parse HEAD) (crate at $crate_path)" >&2
done
