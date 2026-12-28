#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
# Runs every check in the repo. Each part is skipped while it has nothing in it.
set -euo pipefail
cd "$(dirname "$0")/.."

for f in scripts/*.sh scripts/*/*.sh; do bash -n "$f"; done

if ls packages/*/package.json >/dev/null 2>&1 || [ -f web/package.json ]; then
  echo "== TypeScript"
  pnpm check
else
  echo "== TypeScript: no packages yet, skipped"
fi

if grep -qE '^members = \[\s*\]' Cargo.toml; then
  echo "== Rust: no crates yet, skipped"
else
  echo "== Rust"
  cargo fmt --all -- --check
  cargo clippy --workspace --all-targets -- -D warnings
  cargo test --workspace
  cargo run -q -p sik-zkd-cli -- pins check
fi

if [ -d crates/ce-crypto ]; then
  echo "== confidential-engine: ticket ids, claims, vector regeneration, vector schema"
  bash scripts/confidential-engine/check-todos.sh
  bash scripts/confidential-engine/check-claims.sh
  # The Python generator is independent of the Rust code; regenerating must not change the vectors.
  # It also rewrites the provenance file (today's date); the recorded one is put back.
  v=vectors/confidential-engine
  tmp=$(mktemp -d)
  cp "$v/noncrypto-v1.json" "$v/noncrypto-v1.provenance.json" "$tmp/"
  python3 -I reference/confidential-engine/gen_noncrypto_vectors.py >/dev/null
  cp "$tmp/noncrypto-v1.provenance.json" "$v/noncrypto-v1.provenance.json"
  diff -q "$tmp/noncrypto-v1.json" "$v/noncrypto-v1.json"
  cp "$v/context-hash-v1.json" "$v/context-hash-v1.provenance.json" "$tmp/"
  python3 -I reference/confidential-engine/gen_context_hash_vectors.py >/dev/null
  cp "$tmp/context-hash-v1.provenance.json" "$v/context-hash-v1.provenance.json"
  diff -q "$tmp/context-hash-v1.json" "$v/context-hash-v1.json"
  rm -rf "$tmp"
  python3 -I - <<'PY'
import json, jsonschema
s = json.load(open("schemas/confidential-engine/testvector.schema.json"))
jsonschema.Draft202012Validator.check_schema(s)
for f in ("noncrypto-v1", "context-hash-v1"):
    jsonschema.validate(json.load(open(f"vectors/confidential-engine/{f}.json")), s)
print("vector schema: ok")
PY
fi

if [ -d crates/ce-web ]; then
  echo "== confidential-engine: browser build opens payments made by the ce tool"
  cargo build -q --locked -p sik-ce-client --bin ce
  cargo build -q --locked --target wasm32-unknown-unknown --profile release-wasm -p sik-ce-web
  node --test crates/ce-web/tests/browser.test.mjs
  if [ -f web/package.json ]; then
    echo "== web page: build with the recorded run"
    pnpm --filter ./web build >/dev/null
  fi
fi

for ws in adapters/*/; do
  if [ -f "$ws/Cargo.toml" ]; then
    echo "== Rust adapter ($ws): cargo check only; full builds run in the weekly job"
    (cd "$ws" && cargo check --locked)
  fi
done

echo "== all checks passed"
