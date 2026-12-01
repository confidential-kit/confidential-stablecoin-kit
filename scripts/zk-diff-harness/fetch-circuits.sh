#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
#
# Read-only checkout of OpenZeppelin/stellar-contracts at the commit pinned in
# pins/zk-diff-harness/circuits.json, sparse (only packages/confidential/circuits), into .cache/oz-stellar-contracts.
# Nothing is pushed anywhere; the checkout is git-ignored and is never edited by the harness.
#
#   scripts/zk-diff-harness/fetch-circuits.sh [DEST]          # default DEST=.cache/oz-stellar-contracts
#   cargo run -q -p sik-zkd-cli -- circuits check .cache/oz-stellar-contracts   # then verify the 6 VKs
#
# Network: GitHub over HTTPS (git fetch of one commit). No credentials are used or needed.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
dest="${1:-$root/.cache/oz-stellar-contracts}"
repo="https://github.com/OpenZeppelin/stellar-contracts"
# Keep in sync with pins/zk-diff-harness/circuits.json "rev" (checked by: zkd pins check / scripts/check.sh).
rev="ddc327eb92d63709436da3a8455f641c2d5476c5"

if ! grep -q "\"rev\": \"$rev\"" "$root/pins/zk-diff-harness/circuits.json"; then
  echo "fetch-circuits: rev in this script differs from pins/zk-diff-harness/circuits.json; fix one of them" >&2
  exit 1
fi

mkdir -p "$dest"
cd "$dest"
if [ ! -d .git ]; then
  git init -q .
  git remote add origin "$repo"
fi
git config core.sparseCheckout true
printf 'packages/confidential/circuits/\n' > .git/info/sparse-checkout

if [ "$(git rev-parse -q --verify HEAD 2>/dev/null || true)" != "$rev" ]; then
  echo "fetch-circuits: fetching $rev from $repo" >&2
  git fetch -q --depth 1 origin "$rev"
  git checkout -q --detach FETCH_HEAD
fi

head="$(git rev-parse HEAD)"
if [ "$head" != "$rev" ]; then
  echo "fetch-circuits: checkout is $head, expected $rev" >&2
  exit 1
fi
echo "fetch-circuits: $dest at $head" >&2
ls packages/confidential/circuits/vks/*.vk.bin >&2
