#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
# Format check, clippy (deny warnings), ticket-id check, claims check, vector schema check.
set -euo pipefail
cd "$(dirname "$0")/../.."
pkgs=(-p sik-ce-crypto -p sik-ce-contract -p sik-ce-testvectors -p sik-ce-client -p sik-ce-bench)
cargo fmt "${pkgs[@]}" -- --check
cargo clippy "${pkgs[@]}" --all-targets -- -D warnings
scripts/confidential-engine/check-todos.sh
scripts/confidential-engine/check-claims.sh
python3 -I - <<'PY'
import json, jsonschema
s = json.load(open("schemas/confidential-engine/testvector.schema.json"))
jsonschema.Draft202012Validator.check_schema(s)
jsonschema.validate(json.load(open("vectors/confidential-engine/noncrypto-v1.json")), s)
print("vector schema: ok")
PY
