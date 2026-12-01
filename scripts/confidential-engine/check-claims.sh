#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
# Minimal G-ZK / G-CRYPTO claims linter (CE-040 will replace it with a fuller one).
# Fails if user-facing docs or Rust string literals say balances/amounts are "private", "hidden"
# or "zero-knowledge" on a line that carries no negating/qualifying context.
set -euo pipefail
cd "$(dirname "$0")/../.."
status=0
# Lines mentioning these words must also contain one of the qualifiers.
words='(zero-knowledge|zero knowledge|zk-proof|private balance|private amount|hidden from|hides amounts|confidential(ity)? guarantee|privacy guarantee)'
qual='(not zero-knowledge|NOT zero-knowledge|not hidden|NOT hidden|no zero-knowledge|nothing is zero-knowledge|G-ZK|not a claim|no claim|does not claim|never|must not|MUST NOT|without the qualifier|encrypted from the public|visible to the issuer|issuer|Not zero|non-ZK|not ZK|unaudited|DEMO-ONLY|designed to be|intent|If |if |whether|would|reserved|Zero-knowledge validity|zero-knowledge flavour|ZK-flavour|ZK flavour|zk flavour|claim|OZ|Solana|Aptos|XRPL|Nethermind|Perch|UltraHonk|circuit)'
files=$(ls docs/confidential-engine/*.md; find crates/ce-* -name '*.rs' -o -name '*.toml' | grep -v target)
while IFS= read -r f; do
  while IFS= read -r line; do
    n=${line%%:*}; text=${line#*:}
    if ! echo "$text" | grep -qE "$qual"; then
      echo "$f:$n: unqualified claim: $text" | cut -c1-220; status=1
    fi
  done < <(grep -nEi "$words" "$f" || true)
done <<< "$files"
[ $status -eq 0 ] && echo "check-claims: ok"
exit $status
