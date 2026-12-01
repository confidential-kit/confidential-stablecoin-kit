# TESTING: confidential-engine

> **DEMO-ONLY.** Passing tests here are not evidence of security. G-CRYPTO needs an independent implementation, external review and an audit ([AUDIT-PLAN.md](AUDIT-PLAN.md)).

## Layers

| Layer | What | Where | Today |
|---|---|---|---|
| Unit | Encodings, limbs, domain tags, codec parsing, range-mode ratchet, error-code uniqueness | `crates/*/src` | passing (smoke level) |
| Transcript coverage | Every declared statement field absorbed exactly once | `sik-ce-crypto::transcript` (`TranscriptRecorder`) | toy statement demonstrates the check; real statements CE-013 |
| Vectors | Format, loader, independent generator | `vectors/`, `schemas/`, `tools/`, `sik-ce-testvectors` | 26 non-crypto vectors; crypto kinds reserved |
| Contract | State machine against a plaintext shadow model, auth ordering, caps | `crates/sik-ce-contract` | stubs only; CE-021..026 |
| Differential | Host backend vs native backend vs independent TS implementation | CE-015, CE-028 | planned |
| Fuzz and mutation | Parsers, verifier single-byte mutations | CE-034 | planned |
| Cost | Bench (local), testnet (Wasm), regression gate | `crates/sik-ce-bench`, CE-002, CE-037 | harness exists; numbers pending |

## Commands

```
scripts/lint.sh        # fmt, clippy -D warnings, ticket ids, claims, vector schema
scripts/test.sh        # main workspace tests, bench workspace tests, vector regeneration is byte-identical, cost model runs
scripts/build-wasm.sh  # stellar contract build (CLI 25.2.0), fallback cargo --target wasm32v1-none
python3 -I scripts/cost_model.py   # modelled costs from data/mainnet-cost-params-2026-10-31.json
```

## Vectors

* Format: `schemas/testvector.schema.json` (JSON Schema 2020-12). Loader and checker: `sik-ce-testvectors`.
* Capture rule (docs/CONVENTIONS.md "Fixtures"): vectors are produced by a script; the script, tool versions, date and command sit beside the file in `*.provenance.json`. Cost data: `data/mainnet-cost-params-2026-10-31.json` carries the capture command and the CLI warning.
* Non-crypto suite `noncrypto-v1`: produced by `tools/gen_noncrypto_vectors.py` (pure Python integers), consumed by Rust. `scripts/test.sh` regenerates and diffs it; a mismatch means one of the two implementations changed.
* Secrets: vectors contain only throwaway values generated for the vector (G-SECRETS). Never a real key, never a testnet account secret.
* Negative vectors name the valid vector they mutate.

## What "independent" means here

See AUDIT-PLAN.md 4.1: different language, different curve library, no shared code, separate CI command. The Python/Rust pair for non-crypto vectors is a rehearsal; cryptographic independence is CE-028.

## Testnet

No testnet writes at scaffold stage. CE-002 and CE-038 use throwaway keys generated at runtime and never committed; mainnet is read-only for agents (G-VALUE).

## Known gaps

No contract behaviour is tested because none exists. The only tests that prove something are encoding boundaries, limb arithmetic, the coverage-check pattern, the ratchet, and the Python/Rust vector agreement.
