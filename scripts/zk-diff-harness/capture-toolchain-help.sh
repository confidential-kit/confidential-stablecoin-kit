#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
#
# Capture `bb` and `nargo` version/help text as fixtures (ZKD-003), with a provenance file.
# The driver's help_flags test asserts that every flag our command builders emit is documented here.
#   eval "$(scripts/zk-diff-harness/zk-toolchain.sh)" && scripts/zk-diff-harness/capture-toolchain-help.sh
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
out="$root/fixtures/zk-diff-harness/toolchain-help"
: "${BB:?run: eval \"\$(scripts/zk-diff-harness/zk-toolchain.sh)\"}"
: "${NARGO:?run: eval \"\$(scripts/zk-diff-harness/zk-toolchain.sh)\"}"
mkdir -p "$out"
"$BB" --version > "$out/bb-version.txt" 2>&1
for c in prove verify write_vk; do "$BB" "$c" --help > "$out/bb-$c-help.txt" 2>&1 || true; done
"$NARGO" --version > "$out/nargo-version.txt" 2>&1
"$NARGO" execute --help > "$out/nargo-execute-help.txt" 2>&1
"$NARGO" compile --help > "$out/nargo-compile-help.txt" 2>&1
# Strip the absolute install path bb prints in its usage line (no home-directory paths in fixtures).
sed -i "s#$(dirname "$BB")/##g" "$out"/bb-*.txt
files=""
for f in "$out"/*.txt; do
  files="$files{\"path\":\"$(basename "$f")\",\"bytes\":$(wc -c < "$f"),\"sha256\":\"$(sha256sum "$f" | cut -d' ' -f1)\"},"
done
cat > "$out/toolchain-help.provenance.json" <<JSON
{
  "schema": "zkd-fixture-provenance/1",
  "captured_on": "$(date -u +%F)",
  "script": "scripts/zk-diff-harness/capture-toolchain-help.sh",
  "script_sha256": "$(sha256sum "$0" | cut -d' ' -f1)",
  "toolchain": { "profile": "${ZKD_TOOLCHAIN_PROFILE:-oz}", "nargo": "$(head -1 "$out/nargo-version.txt" | sed 's/nargo version = //')", "bb": "$(head -1 "$out/bb-version.txt")" },
  "sources": [],
  "commands": ["bb --version", "bb prove --help", "bb verify --help", "bb write_vk --help", "nargo --version", "nargo execute --help", "nargo compile --help"],
  "files": [${files%,}],
  "synthetic": true,
  "contains_secrets": false,
  "machine": "$(uname -s | tr A-Z a-z)-$(uname -m)"
}
JSON
echo "capture-toolchain-help: wrote $out" >&2
