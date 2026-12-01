#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
# Unit and smoke tests for the engine crates (the bench is a member since CE-003), plus the
# independent regeneration check for the non-crypto vectors. Run from the repo root.
set -euo pipefail
cd "$(dirname "$0")/../.."
cargo test -p sik-ce-crypto -p sik-ce-contract -p sik-ce-testvectors -p sik-ce-client -p sik-ce-bench
# The Python generator is independent of the Rust implementation; regenerating must not change the file.
# The generator also rewrites the provenance file (today's date); the recorded one is put back.
v=vectors/confidential-engine
tmp=$(mktemp -d)
cp "$v/noncrypto-v1.json" "$v/noncrypto-v1.provenance.json" "$tmp/"
python3 -I reference/confidential-engine/gen_noncrypto_vectors.py >/dev/null
cp "$tmp/noncrypto-v1.provenance.json" "$v/noncrypto-v1.provenance.json"
diff -q "$tmp/noncrypto-v1.json" "$v/noncrypto-v1.json"
rm -rf "$tmp"
python3 -I scripts/confidential-engine/cost_model.py >/dev/null
echo "test: ok"
