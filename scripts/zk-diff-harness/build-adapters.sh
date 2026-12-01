#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
#
# Build every adapter in adapters/* (each is its own Cargo workspace with its own Cargo.lock and
# its own soroban-sdk major) and collect the results in target/adapters/:
#   zkd-adapter-<id>      host binary (soroban-sdk testutils Env + budget metering)
#   zkd-probe-<id>.wasm   the verifier wrapped in a probe contract, built for wasm32v1-none
#
#   scripts/zk-diff-harness/build-adapters.sh                    # all three, release host + probe wasm
#   scripts/zk-diff-harness/build-adapters.sh nethermind-main    # one adapter (directory name)
#   scripts/zk-diff-harness/build-adapters.sh --check            # cargo check only (host + probe), no artefacts
#
# Needs: Rust 1.97.1 with the wasm32v1-none target, stellar-cli >= 25.2.0 (soroban-sdk 28 refuses a
# plain cargo build for Wasm). Network only for git/crates dependencies on the first run.
# Machine-friendly defaults: nice 10, CARGO_BUILD_JOBS=2, CARGO_INCREMENTAL=0 (override via env).
# ZKD_ADAPTER_TARGET_DIR=<dir> shares one cargo target dir across adapters: dependencies with the
# same version and features compile once (each adapter still resolves from its own Cargo.lock).
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
mode="build"
only=()
for a in "$@"; do
  case "$a" in
    --check) mode="check" ;;
    -h|--help) sed -n '3,15p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) only+=("$a") ;;
  esac
done
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
export CARGO_INCREMENTAL="${CARGO_INCREMENTAL:-0}"
out="$root/target/adapters"
mkdir -p "$out"

command -v stellar >/dev/null 2>&1 || { echo "build-adapters: stellar-cli not found (needed for the probe wasm)" >&2; exit 1; }

dirs=()
if [ "${#only[@]}" -gt 0 ]; then
  for n in "${only[@]}"; do dirs+=("$root/adapters/$n/"); done
else
  for d in "$root"/adapters/*/; do [ -f "$d/Cargo.toml" ] && dirs+=("$d"); done
fi

for dir in "${dirs[@]}"; do
  name="$(basename "$dir")"
  [ -f "$dir/Cargo.toml" ] || { echo "build-adapters: no adapter $name" >&2; exit 1; }
  export CARGO_TARGET_DIR="${ZKD_ADAPTER_TARGET_DIR:-$dir/target}"
  echo "build-adapters: $name ($mode)" >&2
  start=$(date +%s)
  if [ "$mode" = "check" ]; then
    nice -n 10 cargo check --manifest-path "$dir/Cargo.toml"
    SOROBAN_SDK_BUILD_SYSTEM_SUPPORTS_SPEC_SHAKING_V2=1 nice -n 10 cargo check --manifest-path "$dir/Cargo.toml" -p "zkd-probe-$name" --target wasm32v1-none
  else
    SOROBAN_SDK_BUILD_SYSTEM_SUPPORTS_SPEC_SHAKING_V2=1 nice -n 10 \
      stellar contract build --manifest-path "$dir/Cargo.toml" --package "zkd-probe-$name" --profile probe --locked
    wasm="$CARGO_TARGET_DIR/wasm32v1-none/probe/zkd_probe_${name//-/_}.wasm"
    [ -f "$wasm" ] || { echo "build-adapters: expected $wasm" >&2; exit 1; }
    nice -n 10 cargo build --release --locked --manifest-path "$dir/Cargo.toml"
    cp "$CARGO_TARGET_DIR/release/zkd-adapter-$name" "$out/"
    cp "$wasm" "$out/zkd-probe-$name.wasm"
    sha256sum "$out/zkd-probe-$name.wasm" >&2
  fi
  echo "build-adapters: $name done in $(( $(date +%s) - start ))s" >&2
done
