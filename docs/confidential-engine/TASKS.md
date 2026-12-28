# TASKS: confidential-engine

> **DEMO-ONLY.** Every crypto-touching ticket carries **G-CRYPTO**. Nothing here may be described as private or zero-knowledge (G-ZK). Testnet only (G-VALUE, ADR-0003). Follow [docs/AGENT_GUIDE.md](../../docs/AGENT_GUIDE.md): take the lowest-numbered `TODO` ticket whose dependencies are `DONE`, set it `IN-PROGRESS <date>`, finish it, set `DONE <date> <note>`.

Prefix `CE-NNN`. 40 tickets. Sizes are one agent session (half a day to two days [E]). Spikes come first and each states its question and decision rule. `todo!("CE-NNN")` in code refers to these ids; `scripts/check-todos.sh` verifies it.

**Can start immediately (no dependencies):** CE-001, CE-003, CE-004, CE-005, CE-007, CE-012, CE-040.

Common test commands (from the project root):

* `scripts/lint.sh` fmt, clippy, ticket-id and claims checks, vector schema.
* `scripts/test.sh` unit and smoke tests for the main workspace and the standalone bench workspace.
* `scripts/build-wasm.sh` contract Wasm.

Legend for gates: C = G-CRYPTO, Z = G-ZK (wording), V = G-VALUE, L = G-LEGAL, S = G-SECRETS.

## Stub-to-ticket map

| Stub | Ticket |
|---|---|
| `Sha256Transcript`, `TransferValidityStatement::absorb` | CE-013 |
| `verify_transfer_validity` | CE-019 |
| `TransferProver` implementation | CE-018 |
| `verify_disclosure` | CE-029 |
| `verify_partial_decryption`, `combine_partials` | CE-030 |
| `UnimplementedRangeVerifier` | CE-036 |
| `__constructor`, `name/symbol/decimals/underlying/total_wrapped/get_key/account_state/wrap/merge/extend_ttl` | CE-021 |
| `register_key`, `rotate_key` | CE-020 |
| `unwrap` | CE-022 |
| `confidential_transfer`, `log_head` | CE-023 |
| `confidential_transfer_from`, operator functions | CE-024 |
| auditor and issuer key functions | CE-025 |
| `range_mode`, `set_range_mode`, `set_paused`, `set_frozen`, `clawback`, delayed unwrap functions | CE-026 |
| `sik-ce-testvectors` `gen` binary | CE-027 |

---

## Spikes

### CE-001: Measure BN254 host functions on the local host
* Deps: none. Gates: C (evidence). Files: `crates/sik-ce-bench/**`, `SOROBAN-COST-MODEL.md` section 5.
* Question: what do `g1_add`, `g1_mul`, `g1_msm(n)`, `fr_mul`, `sha256(n)` cost in the host's built-in cost model versus the static model, and is the per-point MSM cost inclusive of decoding?
* Work: run the existing harness; extend to `g1_is_on_curve`, `fr_inv`, `keccak256`, ed25519 verify, a 45/62/147/277-point MSM; read memory; fill the table with date and commit.
* Decision rule: if `msm(62)` is more than 1.5x the model (21.3M), open a note in RISKS.md and revisit equation grouping before CE-018; otherwise mark the model confirmed for local numbers.
* Acceptance: `cd crates/sik-ce-bench && cargo run --bin ce-bench` prints JSON lines for every row; the table in SOROBAN-COST-MODEL.md section 5 has a "Local host" value for each row; `cargo test` passes.
* Test: `cd crates/sik-ce-bench && cargo test`. Status: TODO.

### CE-002: Measure on testnet with a Wasm bench contract
* Deps: CE-001, CE-003. Gates: S, C (evidence). Files: `crates/sik-ce-bench/contract/**` (new), `SOROBAN-COST-MODEL.md`.
* Question: real CPU, memory, write bytes, events and Wasm instantiation for each primitive and for a mock verifier of the exact transfer MSM size.
* Work: throwaway contract, throwaway testnet keys generated at runtime, never committed; simulate and record `simulateTransaction` resources; compare testnet and mainnet cost parameters (`stellar network settings` on both).
* Decision rule: whole stage-1 transfer above 60M CPU means stop and redesign (CRYPTO-SPEC.md section 11).
* Acceptance: table rows "Testnet Wasm" filled with ledger numbers and dates; a script `scripts/measure-testnet.sh` reproduces them; no secret in the repo (`git grep -i secret` clean).
* Test: `scripts/measure-testnet.sh --dry-run`. Status: IN-PROGRESS 2026-11-08. Partial: contract-level CPU, fees and rejections recorded on testnet by testnet/run.ts (data/testnet-run/latest.json; protocol 30). No primitive-level Wasm bench contract and no scripts/measure-testnet.sh yet.

### CE-003: Decide the soroban-sdk version and merge the bench workspace
* Deps: none. Gates: none. Files: `Cargo.toml`, `crates/sik-ce-bench/Cargo.toml`, `adr/ADR-CE-0001-sdk-version.md` (new).
* Question: SDK 25.x (CONVENTIONS) has no `g1_msm` or `Bn254Fr`; 26.0.0+ does. Which version, and does `stellar contract build` from CLI 25.2.0 build it? Is the Wasm under 131,072 B with room for the verifier?
* Work: build the contract skeleton at 26.x, 27.x and 29.x; record Wasm size and any CLI warnings; record which protocol each targets; propose a CONVENTIONS amendment as a "Request for the programme docs" (do not edit docs/).
* Decision rule: choose the lowest SDK with `g1_msm` and Fr ops that builds cleanly with CLI 25.2.0; if none does, record the CLI bump needed.
* Acceptance: ADR written; workspace uses one SDK version; bench merged into the main workspace; `scripts/build-wasm.sh` succeeds and prints the size.
* Test: `scripts/build-wasm.sh && scripts/test.sh`. Status: DONE 2026-11-08. soroban-sdk 29.0.1 chosen, bench merged into the workspace, wasm builds with `stellar contract build` (CLI 25.2.0), 45,992 B; adr/ADR-CE-0001-sdk-version.md. Programme-docs amendment still requested below.

### CE-004: Select the off-chain BN254 G1 library
* Deps: none. Gates: C. Files: `adr/ADR-CE-0002-curve-library.md`, `THIRD_PARTY` request.
* Question: which library for the prover, BSGS decryption and native verifier: arkworks `ark-bn254` 0.6.0 (the Soroban host's library; its README calls the project an unreviewed prototype), `substrate-bn`/`bn`, `halo2curves` (archived, licence NOASSERTION), gnark-crypto via FFI (no)? Constant-time? `no_std`? Review or audit evidence?
* Work: for each candidate record licence, last release, maintenance, audit evidence (primary links), constant-time posture for scalar multiplication, `no_std`, MSM support, encodings; test that its point encoding can be converted exactly to the CAP-74 form.
* Decision rule: adopt only a library with a stated review position and a plan for what G-CRYPTO still needs; if none has independent review, adopt arkworks for DEMO-ONLY work and record that G-CRYPTO stays closed for it.
* Acceptance: ADR with a table; `sik-ce-crypto` gets no curve dependency yet (backend traits only).
* Test: `scripts/lint.sh`. Status: DONE 2026-11-08. arkworks ark-bn254 0.5.0 for DEMO-ONLY off-chain work, sha2 from RustCrypto, no hand-written curve or field arithmetic; adr/ADR-CE-0002-curve-library.md. G-CRYPTO stays closed for the dependency.

### CE-005: Ratify the Pedersen generator H
* Deps: none. Gates: C. Files: `tools/derive_generator_h.py`, `vectors/generator-h-v1.json` (new), `CRYPTO-SPEC.md` 4.2.
* Question: is the candidate `H` (counter 1) reproducible independently, on-curve on the host, and derived by a procedure the reviewers accept (try-and-increment versus RFC 9380 SWU as `nixprotocol/bulletproofs-bn254` uses)?
* Work: reimplement the derivation in TypeScript (noble) and Rust-free Python; check `bn254_g1_is_on_curve` through the bench harness; decide the procedure; write the vector with provenance.
* Decision rule: if two independent implementations disagree, fix the procedure text, not the code. Prefer the standardised hash-to-curve if a reviewed implementation is available for the chosen library.
* Acceptance: `vectors/generator-h-v1.json` validates against the schema, checked by Rust and by the independent implementation; CRYPTO-SPEC.md updated with the ratified value or the new procedure.
* Test: `scripts/test.sh`. Status: IN-PROGRESS 2026-11-08. Partial: H re-derived in Rust (arkworks) and checked on the Soroban host with g1_is_on_curve, matches the Python derivation. No TypeScript re-derivation and no vectors/generator-h-v1.json yet.

### CE-006: Limb width, pending cap, carry handling and balance hint
* Deps: CE-001. Gates: C. Files: `adr/ADR-CE-0003-limbs.md`, `CRYPTO-SPEC.md` 4.3 and 5.3, `crates/sik-ce-crypto/src/limbs.rs`.
* Question: is 4x16 right? What is the maximum pending credits so BSGS stays fast? How are limbs recombined at `merge` without overflow? Is an AEAD hint worth it, and which AEAD (RustCrypto, review status [U])?
* Work: model decrypt time (BSGS table sizes) for 16/20/24-bit limbs and pending caps 16/255/4095; measure merge MSM cost; decide hint format; document wallet recovery without a hint.
* Decision rule: smallest ciphertext keeping browser decryption under 100 ms and merge MSM under 8M CPU.
* Acceptance: ADR; constants in `limbs.rs` updated or confirmed with tests; SPEC.md 3.1 and 5.6 updated.
* Test: `cargo test -p sik-ce-crypto`. Status: TODO.

### CE-007: Issuer co-signature through Soroban auth (`require_auth_for_args`)
* Deps: none. Gates: C. Files: `crates/sik-ce-contract/tests/issuer_auth.rs` (new), `adr/ADR-CE-0004-issuer-auth.md`.
* Question: does an auth entry signed by the issuer for the invocation `(contract, fn, [context_hash])` compose with a user-built transaction (simulation, footprint, `signature_expiration_ledger`, nonce)? Does it work for a multisig/custom-account issuer? What is the extra CPU?
* Work: a minimal test contract; real auth entries (not `mock_all_auths`); test replay, expiry, wrong hash, wrong function, multisig issuer account.
* Decision rule: if it does not compose, fall back to an ed25519 signature over `context_hash` verified in-contract and update SPEC.md section 7.
* Acceptance: tests pass for success and for each failure; ADR records the flow a wallet and an issuer service must follow.
* Test: `cargo test -p sik-ce-contract --test issuer_auth`. Status: IN-PROGRESS 2026-11-08. Partial: issuer co-signature via require_auth_for_args works with real auth entries on testnet (see data/testnet-run/latest.json); missing co-signature is rejected on chain. No ADR-CE-0004, no multisig-issuer test, no standalone tests/issuer_auth.rs.

### CE-008: Oversight channel structure and the cancellation leak
* Deps: CE-006. Gates: C, L (threshold custody consequences). Files: `adr/ADR-CE-0005-oversight-channels.md`, `CRYPTO-SPEC.md` 3.2 and 5.3.
* Question: (1) plain ElGamal oversight channels versus twisted handles with an MPC inversion ceremony; (2) how to handle a sender crafting a credit that cancels its earlier credit to probe the receiver's pending commitment.
* Work: size and cost comparison; a written argument on DKG complexity; evaluate rejecting identity results, receiver re-randomisation at `merge`, or documenting.
* Decision rule: prefer the design that needs no MPC multiplication, provided the size delta stays under 500 B per transfer; for the leak, prefer the mitigation that adds no on-chain randomness.
* Acceptance: ADR; THREAT-MODEL.md 4.5 row updated from "open".
* Test: `scripts/lint.sh`. Status: TODO.

### CE-009: Operator model under stage 2 (design only)
* Deps: CE-008. Gates: C. Files: `adr/ADR-CE-0006-operators-stage2.md`.
* Question: stage 2's equality statement needs the holder's `s`; how can an ERC-7984-style operator act? Capped, escrowed allowance as in OZ, a delegation key, or no operators in stage 2?
* Decision rule: if the delegation design adds a new proof statement, record its cost; if it needs key sharing, reject it.
* Acceptance: ADR with the chosen option and the consequences for SPEC.md 5.8.
* Test: `scripts/lint.sh`. Status: TODO.

### CE-010: Range-proof feasibility (cost and library survey)
* Deps: CE-001. Gates: C, Z. Files: `crates/sik-ce-bench/src/ipa.rs` (new), `adr/ADR-CE-0007-stage2-feasibility.md`, `SOROBAN-COST-MODEL.md`.
* Question: verifier MSM size and CPU for 16, 64 and 128 bits on BN254 via the host MSM, including the Fr work for the folding scalars; which implementation can be built on (nixprotocol Go, none in Rust)?
* Work: a throwaway verifier skeleton that builds the verification MSM with dummy data to measure; survey implementations; estimate prover time.
* Decision rule: feeds AUDIT-PLAN.md section 7 rows S2, S3, S12.
* Acceptance: report with measured CPU and memory; recommendation on build, port or adopt.
* Test: `cd crates/sik-ce-bench && cargo test`. Status: TODO.

### CE-011: Budgets, issuer mirror, archive and unilateral exit options
* Deps: CE-006. Gates: V. Files: `adr/ADR-CE-0008-budgets-exit.md`.
* Question: event, entry and rent budgets with real sizes; is an on-chain issuer balance mirror worth its rotation cost; what archive guarantees are required; is there an acceptable emergency exit when the issuer is unavailable in stage 1?
* Acceptance: ADR with numbers; THREAT-MODEL.md 5.2 "refuse to attest" row updated.
* Test: `scripts/lint.sh`. Status: TODO.

### CE-012: Holder encryption key derivation across wallets
* Deps: none. Gates: C, S. Files: `adr/ADR-CE-0009-holder-key.md`, `vectors/holder-kdf-v1.json` (new).
* Question: how does a wallet derive `s` deterministically from something secret (SEP-53 style message signature with ed25519; passkeys cannot sign deterministically)? Input must include a secret (rule K1) and the contract id.
* Decision rule: if passkey wallets cannot derive deterministically, require an explicit key backup.
* Acceptance: ADR; a vector and a test that the key differs from any function of public data; no real key in the repo.
* Test: `scripts/test.sh`. Status: TODO.

---

## Cryptography implementation

### CE-013: Transcript implementation, statement coverage and known-answer tests
* Deps: CE-003, CE-004. Gates: C. Files: `crates/sik-ce-crypto/src/transcript.rs`, `sigma.rs`, `vectors/transcript-v1.json`.
* Work: implement `Sha256Transcript` per rules T1 to T14 (length-prefixed labels, wide reduction); a host-backed variant for on-chain use; declare `FIELDS` for every statement matching SPEC.md; KATs.
* Acceptance: coverage test passes for each statement; changing any absorbed byte changes the challenge (test); KAT file validated.
* Test: `cargo test -p sik-ce-crypto transcript`. Status: IN-PROGRESS 2026-11-08. Partial: hash-chained SHA-256 transcript with wide reduction, generic over backends, same code on host and native; statement coverage tests for the transfer statement and key PoK. No KAT file.

### CE-014: Canonical codecs for payloads, proofs and state
* Deps: CE-006. Gates: C. Files: `crates/sik-ce-crypto/src/types.rs`, `crates/sik-ce-contract/src/types.rs`.
* Work: wire forms for proofs (SPEC.md 3.3), payload size checks, round-trip and trailing-byte rejection, fuzz entry points.
* Acceptance: accept implies canonical re-encode equals input; `cargo fuzz run codec` runs 60 s clean.
* Test: `cargo test -p sik-ce-crypto`. Status: IN-PROGRESS 2026-11-08. Partial: canonical encodings for points, scalars, bundles and proofs; contract rejects non-canonical XDR payloads (re-encode check). No fuzz target.

### CE-015: Group and field backends (host and native) with differential tests
* Deps: CE-003, CE-004, CE-005. Gates: C. Files: `crates/sik-ce-crypto/src/backend.rs`, new `crates/sik-ce-backend-host`, `crates/sik-ce-backend-native`.
* Work: implement `G1Backend` and `FrBackend` over `soroban_sdk::crypto::bn254` and over the CE-004 library; canonical-scalar checks before every host call; differential test of add, mul, msm, fr ops across the two.
* Acceptance: 10,000 random cases agree; non-canonical input rejected before reaching the host.
* Test: `cargo test --workspace`. Status: IN-PROGRESS 2026-11-08. Partial: host and native backends implemented; differential tests on fixed cases (host_and_native_backends_agree, native tests). Not the 10,000-case sweep.

### CE-016: Twisted ElGamal encrypt/decrypt and BSGS (client library)
* Deps: CE-006, CE-015. Gates: C. Files: `crates/sik-ce-client` (new).
* Acceptance: encrypt/decrypt round trip for limbs up to the pending bound; homomorphic add/sub; recombination to `u64`; fixed-seed vectors.
* Test: `cargo test -p sik-ce-client`. Status: IN-PROGRESS 2026-11-08. Partial: twisted ElGamal, BSGS limb decryption, balance check C - s*D == b*G in sik-ce-client; round-trip tests. No fixed-seed vectors.

### CE-017: Oversight-channel ElGamal
* Deps: CE-008, CE-015. Gates: C. Files: `crates/sik-ce-client`.
* Acceptance: same as CE-016 for `(E1, E2)`; per-limb independent randomness enforced by API; linear decryption test that a Shamir-split key decrypts (plaintext test only, no ceremony).
* Test: `cargo test -p sik-ce-client`. Status: IN-PROGRESS 2026-11-08. Partial: plain ElGamal issuer channel (decrypt per limb); no Shamir-split decryption test (auditor path is out of the MVP).

### CE-018: Transfer-validity prover
* Deps: CE-013, CE-016, CE-017, CE-008. Gates: C, Z. Files: `crates/sik-ce-client/src/prover.rs`, `SPEC.md` 3.3 (freeze the proof wire form).
* Work: hedged nonces (N1), CSPRNG randomness (N2, N4), zeroisation, no logging of secrets.
* Acceptance: produces proofs the CE-019 verifier accepts for with/without auditor; deterministic under a fixed seed for vectors; a test that nonce reuse is not possible through the API.
* Test: `cargo test -p sik-ce-client prover`. Status: IN-PROGRESS 2026-11-08. Partial: transfer prover without auditor channel; proofs verify on the Soroban host; rng module prevents nonce reuse. Auditor variant (payer-chosen, SPEC section 14) built 2026-12-27. Zeroisation: only `HolderKey`/`IssuerKey`/`AuditorKey` wipe their own scalar on drop (2026-11-08 fix pass; `AuditorKey` 2026-12-27); `secret()` copies, prover intermediates and BSGS are not wiped and nothing is constant time (RISKS.md R22).

### CE-019: Transfer-validity verifier and negative tests
* Deps: CE-013, CE-015, CE-008. Gates: C, Z. Files: `crates/sik-ce-crypto/src/sigma.rs`.
* Work: batched single-MSM verifier over the backend traits; rejection of identity, off-curve, non-canonical inputs.
* Acceptance: accepts honest proofs; rejects every single-byte mutation of statement and proof in a 1,000-case sweep; rejects wrong key, wrong context, swapped limbs, swapped channels.
* Test: `cargo test -p sik-ce-crypto sigma`. Status: IN-PROGRESS 2026-11-08. Partial: batched one-MSM verifier for the no-auditor statement; sampled single-byte-flip rejection, wrong context, swapped receiver, inconsistent issuer channel tests. Not the 1,000-case sweep.

### CE-020: Key proof of knowledge and key rotation proof
* Deps: CE-013, CE-015. Gates: C. Files: `crates/sik-ce-crypto/src/sigma.rs`, contract `register_key`, `rotate_key`.
* Acceptance: PoK accepted/rejected correctly including rogue-key attempt; rotation preserves the plaintext balance; contract tests for both entry points.
* Test: `cargo test -p sik-ce-crypto key && cargo test -p sik-ce-contract key`. Status: IN-PROGRESS 2026-11-08. Partial: key proof of knowledge (register_key) built, verified on chain on testnet. Key rotation proof not built; rotate_key reverts FeatureDisabled.

---

## Contract

### CE-021: Contract core (constructor, storage, wrap, merge, views, TTL)
* Deps: CE-003, CE-006, CE-015. Gates: V. Files: `crates/sik-ce-contract/src/**`.
* Acceptance: SPEC.md 5.1, 5.4, 5.6 behaviour; invariants I1, I2, I3, I5 property-tested against a plaintext model; underlying-token balance-delta check; TTL extended on touch.
* Test: `cargo test -p sik-ce-contract`. Status: IN-PROGRESS 2026-11-08. Partial: constructor, views, register_key, wrap, merge, unwrap with unit tests and a full-flow test; also run on testnet. extend_ttl entry point exists. No property tests against a plaintext model; TTL-on-touch behaviour not tested.

### CE-022: Issuer attestation, context hash and unwrap
* Deps: CE-007, CE-021, CE-013. Gates: C, V. Files: `crates/sik-ce-contract/src/attest.rs` (new), `unwrap`.
* Acceptance: SPEC.md section 7 hash with a vector for each field; attestation required for unwrap and register; cheap-checks-first ordering test (no MSM before issuer auth).
* Test: `cargo test -p sik-ce-contract attest`. Status: IN-PROGRESS 2026-11-08. Partial: context hash, issuer attestation for register, unwrap and transfer; chain rejects a missing co-signature. No per-field vectors, no ordering test.

### CE-023: Confidential transfer and `log_head`
* Deps: CE-019, CE-021, CE-022. Gates: C, V. Files: `crates/sik-ce-contract/src/transfer.rs` (new).
* Acceptance: SPEC.md 5.7; stale version, expired deadline, epoch mismatch, bad proof, missing attestation each revert with the specified error; sender/receiver ciphertext arithmetic verified by decryption in the test; event carries the bundle; `log_head` chain recomputed by a test archive.
* Test: `cargo test -p sik-ce-contract transfer`. Status: IN-PROGRESS 2026-11-08. Partial: confidential_transfer with stale version, expired deadline, bad proof, bad encoding, missing attestation, self transfer and unregistered sender tests; log_head chained; events carry the bundle. Epoch-mismatch tests absent (epochs fixed at 1 and 0).

### CE-024: Operator model (stage 1)
* Deps: CE-023. Gates: C. Files: contract operator functions.
* Acceptance: SPEC.md 5.8; expiry, revocation while paused, `FeatureDisabled` outside mode 0.
* Test: `cargo test -p sik-ce-contract operator`. Status: TODO.

### CE-025: Auditor and issuer key scheduling and epochs
* Deps: CE-021, CE-020. Gates: C, L. Files: contract key functions.
* Acceptance: activation delay, lazy promotion, in-flight rejection with the right errors, epoch monotonicity, removal of the auditor channel.
* Test: `cargo test -p sik-ce-contract keys`. Status: TODO.

### CE-026: Range-mode ratchet, pause, freeze, velocity cap, delayed unwrap, clawback
* Deps: CE-022. Gates: V, L. Files: contract admin functions.
* Acceptance: ratchet never goes back (property test); velocity window arithmetic; delayed path including admin cancel; clawback reverts `FeatureDisabled` unless configured; pause semantics I6.
* Test: `cargo test -p sik-ce-contract admin`. Status: IN-PROGRESS 2026-11-08. Partial: set_paused, set_frozen, velocity cap, range_mode view (mode 0 only; 1 and 2 revert FeatureDisabled), clawback reverts FeatureDisabled. Delayed unwrap path not built.

---

## Evidence, tooling and operations

### CE-027: Cryptographic test-vector generator
* Deps: CE-016, CE-017, CE-018, CE-019. Gates: C, S. Files: `crates/sik-ce-testvectors/src/bin/gen.rs`, `schemas/testvector.schema.json`.
* Acceptance: generates every reserved kind with throwaway secrets and provenance files; negative vectors name `mutation_of`; regeneration is byte-identical under a fixed seed.
* Test: `cargo run -p sik-ce-testvectors --bin gen -- all && git diff --exit-code vectors/`. Status: TODO.

### CE-028: Independent reference implementation and cross-check CI
* Deps: CE-013, CE-018. Gates: C. Files: `independent/**` (new, TypeScript with `@noble/curves`; optional second in Go).
* Acceptance: AUDIT-PLAN.md 4.1 independence criteria documented and met; reproduces all vectors; Rust-prover/TS-verifier and TS-prover/Rust-verifier agree on 1,000 random statements each; audit status of the library recorded.
* Test: `pnpm --dir independent test && scripts/test.sh`. Status: TODO.

### CE-029: Disclosure verifier library
* Deps: CE-015, CE-016, CE-017. Gates: C, L. Files: `crates/sik-ce-crypto/src/disclosure.rs`, `schemas/disclosure-request.schema.json`.
* Acceptance: transfer and balance scopes per DISCLOSURE.md section 4; wrong audience, scope, epoch, expiry rejected; vectors.
* Test: `cargo test -p sik-ce-crypto disclosure`. Status: TODO.

### CE-030: Threshold partial-decryption verification and combination
* Deps: CE-015, CE-017. Gates: C, L. Files: `crates/sik-ce-crypto/src/threshold.rs`.
* Acceptance: DLEQ verification, Lagrange combination for several (t, n), duplicate/zero index and sub-threshold rejected, DKG-output consistency check; library only, no key generation.
* Test: `cargo test -p sik-ce-crypto threshold`. Status: TODO.

### CE-031: Threshold custody selection, rotation drill and runbook
* Deps: CE-030, CE-025. Gates: L, S. Files: `adr/ADR-CE-0010-custody.md`, `docs-runbooks/custody.md` (new).
* Question: is any reviewed DKG/MPC implementation usable with BN254 G1? If not, which fallback?
* Acceptance: ADR; testnet drill with throwaway shares run by the agent only in a local simulation, never real custodians; runbook.
* Test: `scripts/lint.sh`. Status: TODO.

### CE-032: Issuer reference tooling (local shadow ledger and attestation signer)
* Deps: CE-022, CE-023, CE-016, CE-017. Gates: C, L, S. Files: `crates/sik-ce-issuer-tool` (new).
* Acceptance: runs locally, reads an event archive, maintains a plaintext shadow ledger, verifies each pending payload, signs only a hash it reproduces; no network service; no key material in the repo; reconciles `total_wrapped`.
* Test: `cargo test -p sik-ce-issuer-tool`. Status: IN-PROGRESS 2026-11-08. Partial: sik-ce-client::issuer (decrypt channel, per-limb range, proof re-verify, shadow-ledger affordability check, context hash recomputation) and `ce issuer-check`. Not a separate crate, no event-archive reader.

### CE-033: Holder wallet library (no UI)
* Deps: CE-016, CE-023. Gates: C. Files: `crates/sik-ce-client/src/wallet.rs`.
* Acceptance: reconstructs balances from events plus state, verifies against on-chain ciphertexts, hint handling, recovery without a hint.
* Test: `cargo test -p sik-ce-client wallet`. Status: IN-PROGRESS 2026-11-08. Partial: holder decrypt of own transfers and pending limbs, balance check against on-chain ciphertext (`ce holder-*`). No event-archive reconstruction, no hint.

### CE-034: Fuzz, property and mutation suites
* Deps: CE-019, CE-023. Gates: C. Files: `fuzz/**`, `crates/*/tests/**`.
* Acceptance: AUDIT-PLAN.md section 5 targets exist and run in CI: parser fuzz, verifier mutation, plaintext-model state machine tests for I1 to I9, `cargo mutants` report.
* Test: `scripts/test.sh && cargo fuzz run codec -- -max_total_time=60`. Status: TODO.

### CE-035: Bounded model checking and soundness write-up
* Deps: CE-019. Gates: C. Files: `proofs/**`, `CRYPTO-SPEC.md` appendix.
* Acceptance: Kani (if available for the toolchain, else documented alternative) on codec and limb functions; written special-soundness and batching argument ready for Gate A.
* Test: `scripts/lint.sh` and the proof command recorded in `proofs/README.md`. Status: TODO.

### CE-036: Stage-2 range-proof verifier prototype (blocked by the rubric)
* Deps: CE-010. Gates: C, Z. Files: `crates/sik-ce-crypto/src/range.rs`, feature `stage2`.
* Note: prototype for cost and review only, never enabled by default. Do not start until AUDIT-PLAN.md rows S1 and S3 are at least PASS on paper and the user approves.
* Acceptance: feature-gated verifier passing vectors from the independent implementation; measured cost recorded.
* Test: `cargo test -p sik-ce-crypto --features stage2`. Status: TODO.

### CE-037: Cost regression gate
* Deps: CE-002, CE-023. Gates: none. Files: `scripts/cost-gate.sh`, `data/cost-baseline.json`.
* Acceptance: fails if a modelled or measured cost grows more than 10% over baseline; baseline recorded from CE-002.
* Test: `scripts/cost-gate.sh`. Status: TODO.

### CE-038: Testnet deployment scripts and pilot runbook
* Deps: CE-023, CE-026. Gates: S, V, L. Files: `scripts/deploy-testnet.sh`, `docs-runbooks/pilot.md`.
* Acceptance: throwaway keys generated at runtime; contract metadata and README banner say DEMO-ONLY; deploy refuses a non-testnet network passphrase; `max_total_wrapped` mandatory.
* Test: `scripts/deploy-testnet.sh --dry-run`. Status: IN-PROGRESS 2026-11-08. Partial: testnet/run.ts deploys and exercises the contract with throwaway keys, asserts the testnet passphrase, requires max_total_wrapped. No scripts/deploy-testnet.sh, no pilot runbook.

### CE-039: Audit package
* Deps: CE-034, CE-028. Gates: C. Files: `audit/SCOPE.toml`, `audit/KNOWN-ISSUES.md`, `scripts/make-scope.sh`.
* Acceptance: AUDIT-PLAN.md section 6 checklist complete; scope file lists hashes; reproducible Wasm hash recorded.
* Test: `scripts/make-scope.sh --check`. Status: TODO.

### CE-040: Claims linter and spec-versus-code consistency checks
* Deps: none. Gates: Z. Files: `scripts/check-claims.sh`, `scripts/check-spec.py` (new).
* Work: replace the crude shell linter by a scripted check with an allow-list; compare SPEC.md error-code table with `errors.rs`, event table with `events.rs`, domain tags with `domain.rs` and vectors, `Statement::FIELDS` with SPEC tables.
* Acceptance: fails on an unqualified "private", "hidden" or "zero-knowledge" claim in README, docs and string literals; fails on any spec/code drift.
* Test: `scripts/check-claims.sh && python3 -I scripts/check-spec.py`. Status: TODO.

### CE-041: Docs site for the design (Astro + Starlight, re-themed)
* Deps: none. Gates: Z. Files: `site/` (new).
* Work: render THREAT-MODEL, CRYPTO-SPEC, SPEC and DISCLOSURE as a Starlight site using the kit theme (`design/astro/`), gate notices with the exact G-ZK sigma wording, one measured figure with its provenance chip.
* Acceptance: `pnpm build` offline; claims check passes on the rendered pages; no figure without provenance.
* Test: `cd site && pnpm build`. Status: TODO (deferred from the MVP, see MVP-PLAN.md section 3).

### CE-042: Browser-side proving and wallet integration
* Deps: CE-012, CE-033. Gates: C, Z, S. Files: `crates/sik-ce-client` (wasm target), `web/`.
* Work: compile the client prover to WASM or reimplement in TypeScript against the vectors (CE-028); derive holder keys from a wallet signature (CE-012); never prove remotely by default (rule N3).
* Acceptance: a holder can build and submit a testnet transfer from the browser with a wallet; proofs match the native prover's vectors.
* Test: `cd web && pnpm test`. Status: TODO.

---

## Cross-project requests (for the programme docs; not edited by this project)

1. `docs/CONVENTIONS.md`: the soroban-sdk pin (25.x, the CLI 25.2.0 template) lacks the BN254 MSM and Fr wrappers needed here (26.0.0+); two SDK majors cannot share one lockfile. Request an amendment or per-project exception (CE-003).
2. `docs/GATES.md` G-ZK: clarify whether "sigma proofs designed to be simulatable but unreviewed" may be described as anything; this project says nothing beyond "not zero-knowledge".
3. `docs/THIRD_PARTY.md`: candidate reuse (idea or vector-cross-check only, Apache-2.0): `nixprotocol/elgamal-bn254`, `nixprotocol/bulletproofs-bn254`, `nixprotocol/confidential-module`.
4. `docs/SOURCES.md`: add the nixprotocol repositories as sources for `confidential-engine`.
