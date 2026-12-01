# zk-diff-harness: ARCHITECTURE

## 1. Shape

```
                 scripts/zk-toolchain.sh ──► .toolchain/{nargo-*,bb-*}   (SHA-256 pinned downloads)
                 scripts/fetch-circuits.sh ─► .cache/oz-stellar-contracts (read-only, sparse, pinned commit)
                                  │
   witnesses (synthetic) ─► sik-zkd-driver ── nargo execute / bb prove [--zk] / bb verify ──► ProofArtifact
                                  │                                              (proof, public inputs, VK, native verdict)
                                  ▼
                       sik-zkd-harness ── cases = valid + mutations + cross cases ──┐
                                  │                                                  ▼
                                  │            sik-zkd-verifiers::ProcessAdapter ── JSON line ──► adapters/<verifier>/ (own soroban-sdk,
                                  │                  (host: crash = non-zero exit/timeout/garbage)      own Cargo.lock, pinned git dep)
                                  ▼
                       ResultMatrix (sik-zkd-core::matrix) ──► sik-zkd-report ──► report.md + report.json
                                                                   (schema: schemas/result-matrix.schema.json)
```

Crates (all in one Cargo workspace; `sik-zkd-*` per `docs/CONVENTIONS.md`):

| crate | responsibility | heavy deps |
|---|---|---|
| `sik-zkd-core` | circuits, flavours, verifier ids, adapter protocol, result matrix, embedded pins, evidence notice | none (serde, sha2, hex, thiserror) |
| `sik-zkd-driver` | pure `nargo`/`bb` argument builders, toolchain discovery and version check, OZ checkout VK check, `ProofGenerator` interface | none |
| `sik-zkd-verifiers` | `VerifierUnderTest` trait; `ProcessAdapter` host with crash classification | none |
| `sik-zkd-harness` | mutations and cross cases, differential comparison, witness-hiding statistic, budget summary, run plan | none |
| `sik-zkd-report` | Markdown + JSON from the matrix; refuses matrices without the notice | none |
| `sik-zkd-cli` | `zkd` binary | clap |

`adapters/{nethermind-main,nethermind-pr38,perch-zk}` are **not** workspace members: three tiny binaries, each its own Cargo workspace root, each pinning one verifier as a git dependency by full commit SHA.

## 2. Decisions

**D1. Evidence, not a verifier.** The harness never implements or patches a verifier. Everything it knows about a verifier comes through the adapter protocol. Rationale: the point is independent evidence for the maintainers; a harness that edited the code under test would be circular.

**D2. One process and one lockfile per verifier (adapters outside the workspace).** The three verifiers link three different `soroban-sdk` majors (28, 26, 27) [P: pinned manifests]. Linking them into one binary would force one resolver graph with three SDK/host stacks, three `testutils` builds, and one `Env` type per major. A process boundary removes all of that, isolates panics and host traps (a trap is the *finding* "verifier crashed", not a harness failure), and lets us meter each verifier in its own host. Cost: a JSON hop per call (microseconds against a 100M-instruction verification) and three builds. The brief allowed "git dependencies behind cargo features or a fetch script"; features would still force the lockfile to resolve all three git trees and three SDK majors for every `cargo check`, so the main workspace would need network and ~12 minutes (measured: `cargo check` of the Perch adapter alone took 12 min on this network, 2026-10-31) to type-check offline-capable code. Keeping them out of the workspace keeps `cargo check/test/fmt` to about two minutes cold and fully offline after the first fetch.

**D3. Git dependencies pinned by commit; nothing vendored.** G-LICENCE and ADR-0001: no third-party source is committed. `scripts/fetch-verifiers.sh` makes an optional read-only checkout under `third_party/` for human review. Provenance of every external input is in `PROVENANCE.md`.

**D4. The native `bb` is the oracle.** Accept/reject agreement is measured against `bb verify` at the pinned version, not against another Soroban port. Where `bb` and a verifier disagree, `bb` defines expected behaviour for that bb version; the report shows both.

**D5. Crash is a first-class verdict.** Only the host assigns it. This is the one place the harness can see "panics instead of rejecting", which for a verifier that will run inside a contract is a denial-of-service-shaped finding even when no forged proof is accepted.

**D6. Pins are data, checked from three sides.** `pins/*.json` (embedded), Rust constants (`CircuitId::spec`), `scripts/zk-toolchain.sh` and the adapters (`rev`, `VERIFIER_REV`) carry duplicated facts on purpose so each tool works alone; unit tests and `zkd pins check` fail on any divergence.

**D7. Two toolchain profiles.** OZ's CI pins nargo `1.0.0-beta.11`; Nethermind and Perch document `1.0.0-beta.9`. Both profiles are installable and, as measured, produce identical VKs for OZ's six circuits, so the default is `oz` and `nethermind` is a regression profile (ZKD-004).

**D8. Synthetic witnesses only.** Witnesses are generated from throwaway values (G-SECRETS). `register` can be built from OZ's published test vectors; the rest need a decided source (ZKD-005).

**D9. Results are append-only evidence.** Reports are written to `reports/<date>-<commit-short>/` (git-tracked is the user's call); a re-run on a moved pin is a new report, and ZKD-032 adds a diff between two reports.

**D10. Verifiers run as Wasm (2026-11-08, ZKD-008).** Each adapter workspace has two crates sharing one lockfile: `probe/`, a `no_std` contract with one `verify(vk, proof, public_inputs, flavour)` function that dispatches to the pinned verifier (built with `stellar contract build`, profile `probe`), and the host binary, which registers that Wasm in a `soroban-sdk` `testutils` Env and meters one invocation. Rationale: native calls meter only host functions, so costs would not be comparable with on-chain figures; a trap in Wasm is contained by the host and becomes exit status 70 (`crash`). `docs/metering.md` has the details. The adapter code shared by the three hosts is `adapters/shared/host.rs` (included by path; each adapter still links its own SDK major).

**D11. Witnesses from OZ's own fixtures (2026-11-08, ZKD-005).** `sik-zkd-driver::witness` reads the `matches_fixture` tuple from each circuit's `tests.nr` at the pinned commit; `docs/witness-source.md`.

## 3. Data flow in one case
1. `CircuitId::Transfer`, flavour `UltraKeccakZk`, witness W. `ProofGenerator::prove` -> `ProofArtifact{proof(16,224 B), public_inputs(25x32 B), vk(1,760 B)}`.
2. Native: `bb verify ... --zk` -> reference verdict.
3. Cases: the valid case plus `standard_suite` mutations plus cross cases built from other artifacts.
4. For every verifier id: `ProcessAdapter::locate(...)`, `verify(&VerifyRequest)`; `Unsupported` for flavours the verifier does not claim.
5. `Cell` per (verifier, circuit, flavour, case) with `expected` from `expected_for_valid_proof` or `Reject`.
6. `witness_hiding_row` from N proofs of W.
7. `to_markdown` / `to_json`.

## 4. What lives where after the scaffold
Implemented and tested now: pins and their cross-checks, circuit specs, flavour arithmetic, adapter wire format, process host with crash classification, mutation engine and suites, cross cases, differential helpers, witness-hiding statistic, budget summary, report generator, CLI plumbing, toolchain and circuit fetch scripts (both exercised against the real network). Stubbed with `todo!("ZKD-NNN")` at scaffold time: `BbProofGenerator::prove` (ZKD-007), the adapters' `verify` (ZKD-008/010/011), `harness::run::run` (ZKD-020). All implemented on 2026-11-08; no `todo!` remains on the run path.

## 5. Platform notes
Linux x86-64 and macOS (arm64, x86-64) have pinned `bb` 0.87.0 builds; Linux arm64 has none among the release assets [P: asset list 2026-10-31], so the script exits with a message. `bb prove` downloads the SRS to `--crs_path` (about 0.5 MB for the 2^13 to 2^14 circuits observed) on first use and needs network once.
