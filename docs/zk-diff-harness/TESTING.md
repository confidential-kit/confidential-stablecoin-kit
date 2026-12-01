# zk-diff-harness: TESTING

This project is a test harness, so "testing" has two layers: tests OF the harness (cheap, offline, deterministic, run by `scripts/check.sh`) and the harness's own runs against verifiers (slow, need network once, produce reports).

## 1. Tests of the harness
| Layer | Where | Needs | Notes |
|---|---|---|---|
| Unit | `crates/*/src/**` `#[cfg(test)]` | nothing | 57 tests at scaffold: pins consistency, circuit constants, flavour lengths, adapter wire format, crash classification with `sh` fakes, mutation engine, statistic, budget, report, schema key sync |
| Pin consistency | `sik-zkd-core::pins`, `zkd pins check` | nothing | Fails if `pins/*.json`, Rust constants, `scripts/zk-toolchain.sh` or the adapters disagree |
| Native toolchain (ignored by default) | `crates/zkd-driver/tests/` (ZKD-006, 015) | `NARGO`, `BB` via `eval "$(scripts/zk-toolchain.sh)"`, a checkout via `scripts/fetch-circuits.sh` | Run with `cargo test -- --ignored`; skipped, not failed, when tools are missing |
| Adapter builds | `scripts/build-adapters.sh --check` | network (git deps) | 9-12 min cold per adapter on a slow link |
| Matrix runs | `zkd run` | toolchain + built adapters | Produces `matrix.json` and the report |

Commands: `scripts/check.sh` (fmt, clippy `-D warnings`, tests, pins check). Individual: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.

## 2. Conventions
- A test that needs `nargo`/`bb`/network is `#[ignore]` and says why; the default `cargo test` is hermetic.
- Mutation names are API: they appear in the JSON matrix and in reviewers' notes. Changing one is a schema-visible change (bump `zkd-result-matrix/N` if it changes meaning).
- Fakes: `ProcessAdapter` is tested with `/bin/sh -c` scripts (accept, exit 101, garbage, missing program); verifier-level tests use a fake `VerifierUnderTest`.
- Determinism: no randomness in default suites. The fuzz-lite (ZKD-019) uses a seeded xorshift and prints the seed.
- Golden files live under `fixtures/report-golden/` (ZKD-013); update them with an explicit `UPDATE_GOLDEN=1` run and review the diff.
- No test may print or store a secret; witnesses are synthetic (G-SECRETS).

## 3. Fixtures
- Captured by script, never by hand; each has `<name>.provenance.json` (format in `fixtures/PROVENANCE-FORMAT.md`): tool versions, source commit, command lines, SHA-256 of every file, date, machine class.
- Allowed content: synthetic witnesses, proofs, VKs, public inputs, `--help` text. Not allowed: keys, mainnet data, third-party source.
- Large artefacts (proof sets for all circuits) are git-ignored; a committed manifest of SHA-256s lets anyone confirm a rebuild.
- OZ's own VKs are read from the pinned checkout, not copied here.

## 4. Capturing new fixtures (procedure)
1. `eval "$(scripts/zk-toolchain.sh)"`; `scripts/fetch-circuits.sh`.
2. Run the capture script named in the ticket; it writes into `fixtures/<name>/` and emits the provenance file.
3. `cargo test --workspace -- --ignored` to confirm the fixture passes the native checks.

## 5. What the tests deliberately do not establish
Soundness, completeness or zero-knowledge of any verifier; correctness of `bb --zk`; absence of accepting inputs beyond those tried; behaviour on a live network. A green matrix means "no violation among the cases run", nothing more.

## 6. Measured evidence at scaffold time (2026-10-31, one machine)
- `register` natively: non-ZK proof 14,592 B, ZK 16,224 B, public inputs 192 B; non-ZK proofs of one witness byte-identical (0 of 456 words differ), ZK proofs differ in 281 of 507 words; `bb verify` accepts a proof only with the matching `--zk` setting.
- All six OZ VKs reproduced byte for byte under both nargo profiles with `bb write_vk -s ultra_honk --oracle_hash keccak`.
- These were run by hand with the pinned tools; ZKD-004 and ZKD-006 turn them into tests.
