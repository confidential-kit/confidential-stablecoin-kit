#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
#
# The zk-diff-harness checks, run from the repo root and scoped to the harness packages
# (docs/zk-diff-harness/AGENTS.md definition of done). Offline-friendly: nothing here touches the
# adapters' git dependencies (use scripts/zk-diff-harness/build-adapters.sh --check for those).
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
pkgs=(-p sik-zkd-core -p sik-zkd-driver -p sik-zkd-verifiers -p sik-zkd-harness -p sik-zkd-report -p sik-zkd-cli)
for f in scripts/zk-diff-harness/*.sh; do bash -n "$f"; done
cargo fmt "${pkgs[@]}" -- --check
cargo clippy "${pkgs[@]}" --all-targets -- -D warnings
cargo test "${pkgs[@]}"
cargo run -q -p sik-zkd-cli -- pins check
