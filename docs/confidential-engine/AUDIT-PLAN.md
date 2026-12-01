# AUDIT-PLAN: confidential-engine

> **DEMO-ONLY.** Nothing has been audited. This plan states what must be audited, what evidence an auditor needs, and the rubric for the stage-2 go/no-go. Opening gate G-CRYPTO needs: audited primitives, an independent test-vector suite, a written threat model, and an external review ([docs/GATES.md](../../docs/GATES.md)). Gate G-VALUE additionally needs the user's written approval and capped value. Agents do not contact auditors (G-OUTREACH): the user does.

Date: 2026-10-31. Durations and costs are estimates [E] unless sourced.

## 1. Principles

1. **Audit the specification before the code.** The Solana failure was a transcript omission, a specification-level hole that code review alone can miss. Gate A below is a cryptographer reviewing CRYPTO-SPEC.md, not code.
2. **Smallest trusted surface first.** Stage 1 is audited as a unit; stage 2 is a separate audit and a separate decision.
3. **Independent evidence beats more testing.** One independent implementation reproducing the vectors is worth more than a thousand same-codebase tests (AGENT_GUIDE pitfall: first-pass claims were repeatedly wrong).
4. **The issuer is in scope as a trust assumption, not as software.** The issuer's operational controls are reviewed in the threat model and the pilot agreement, not by a code audit.
5. **Calibration from the neighbours** (read-only, via discovery notes): OZ's v0.8.0 audit ran 2026-09-14 to 09-29 with 0 critical, 0 high, 2 medium, and one client-reported finding (CR-03) about non-ZK proofs; the audit explicitly excluded the unaudited SDK and selective-disclosure tooling [P: OZ audit PDF via `notes/zk_verifier_deep_dive.md`]. Nethermind's non-ZK verifier audit ran 2026-08-10 to 08-28 (about three weeks) with 5 low and 6 notes [P: same]. Perch runs formal methods and fuzzing in CI and keeps an audit-scope manifest (`docs/ARCHITECTURE.md`); we adopt the manifest idea (CE-039).

## 2. Review stages

| Gate | What | Who | Precondition | Output |
|---|---|---|---|---|
| **A. Design review** | CRYPTO-SPEC.md, SPEC.md, THREAT-MODEL.md, DISCLOSURE.md: construction, soundness argument for the AND-composed sigma proof and batching, transcript rules, key lifecycle, trust assumptions | External applied cryptographer(s), independent of the authors | Spikes CE-004, CE-005, CE-006, CE-007, CE-008 resolved and recorded; spec frozen at a git hash | Written report; every finding closed or accepted with a rationale |
| **B. Stage-1 code audit** | Section 3 scope | Audit firm with Soroban and elliptic-curve experience | Gate A closed; scope manifest; test vectors with an independent implementation reproducing them; fuzz and property suites green; cost gate green; reproducible build | Report; fixes re-reviewed |
| **C. Pilot readiness** | Pilot agreement, issuer controls (HSM/MPC, shadow-ledger reconciliation, caps), monitoring, incident runbook, counsel opinion on the pilot | User, issuer, counsel | Gate B closed | Go/no-go on capped value (G-VALUE, user's written approval) |
| **D. Stage-2 audit(s)** | Range-proof verifier and prover, equality statement, mode transitions | Two independent firms, at least one crypto specialist; plus a public bounty | Section 7 rubric says GO | Reports; bounty period without critical finding before removing the issuer co-signature requirement |

## 3. Stage-1 audit scope

### 3.1 In scope (files frozen by CE-039 into `audit/SCOPE.toml` with hashes)

| Area | Files / modules | Why it matters | Key questions |
|---|---|---|---|
| Encodings | `sik-ce-crypto/src/encoding.rs`, `limbs.rs`, `types.rs` | Non-canonical encodings are malleability and aliasing bugs; the host reduces scalars silently | Are all rejection paths complete; is every parse exact-length; are limb bounds and merge overflow safe |
| Domain tags and transcript | `domain.rs`, `transcript.rs` | **The Solana bug class** | Does every statement absorb every public input exactly once; are encodings length-prefixed; is the challenge uniformly distributed (wide reduction); is the version byte first |
| Sigma statements | `sigma.rs`, verifier backend over host functions | Soundness of cross-channel plaintext equality | Do the batched equations equal the declared statement; is the batching weight derived after absorbing the whole proof; are identity and off-curve inputs rejected; are the equations sufficient for what SPEC.md says is proven (and not more) |
| Key and PoK statements | key registration, rotation, auditor/issuer key scheduling | Rogue-key and replay | Context binding; PoK transcript |
| Contract | `sik-ce-contract/src/*` | State machine, auth, arithmetic, caps | Check-ordering for DoS (no MSM before issuer auth); version/epoch handling; context-hash construction; caps and velocity; pause semantics; TTL handling; cross-contract call to the underlying token (balance-delta check, reentrancy: the host is believed to forbid re-entry into a contract already on the call stack [U: verify]); fee-on-transfer rejection; events and `log_head` |
| Threshold and disclosure verifiers | `threshold.rs`, `disclosure.rs` | Wrong verification lets a forged disclosure be accepted | DLEQ soundness, Lagrange coefficient handling (index 0, duplicates), epoch/audience binding |
| Off-chain prover (client library) | prover crate (CE-018) | Nonce reuse and RNG failures leak amounts and keys | Hedged nonces, zeroisation, constant-time posture, no logging of secrets |
| Dependencies and build | `Cargo.lock`, toolchain pin, library selection ADR (CE-004) | Supply chain; the off-chain curve library self-describes as unreviewed (arkworks algebra README [P]) | Pinned versions; `cargo deny`/`cargo vet` baseline; reproducible Wasm hash from `stellar contract build` |
| Test evidence | vectors, fuzz corpora, mutation reports | Auditor reproduces them | Provenance files exist; independent implementation reproduces |

### 3.2 Out of scope (stated so nobody assumes otherwise)

Soroban host, `soroban-sdk`, stellar-core (trusted base; their own audits); the underlying token; the issuer's operations, HSM/MPC, shadow ledger and policy engine; the DKG implementation and custodians (DISCLOSURE.md; reviewed separately if one is chosen); any UI, SDK or wallet; OZ's contracts; hosted services (none exist); stage-2 code (Gate D).

## 4. Test-vector requirements (G-CRYPTO evidence)

### 4.1 Independence definition

A vector suite counts as independent evidence only if at least one implementation that **reproduces it** satisfies all of:

1. different programming language from the primary Rust implementation;
2. different elliptic-curve library (not arkworks, which is also the Soroban host's backend and the likely off-chain library);
3. written without copying code from the Rust crates (the spec is the only shared input);
4. run in CI by a different command, so a regression in either breaks the build.

Plan: TypeScript with `@noble/curves` (MIT; npm latest 2.4.0 published 2026-08-27; exports `bn254` [P: npm registry]; its audit status is [U] and must be recorded in CE-028). Alternative or second independent implementation: Go on gnark-crypto, taking `nixprotocol/elgamal-bn254` and `nixprotocol/bulletproofs-bn254` (Apache-2.0, pushed 2026-08-12) as design references only: their statements and transcripts differ from ours, so they are not a drop-in oracle, and their audit status is [U]. Plus a small Python big-integer reference for hash-to-curve and transcript byte layouts (already used for `tools/gen_noncrypto_vectors.py` and `tools/derive_generator_h.py`). Neither is a production dependency.

### 4.2 Vector classes (file format: [`schemas/testvector.schema.json`](schemas/testvector.schema.json), loader in `sik-ce-testvectors`)

| Class | Content | Negative cases | Status |
|---|---|---|---|
| Encodings (`scalar_canonical`, `point_syntax`) | Boundary values around `r` and `p`, flag bits, infinity, lengths | Every boundary | **Implemented**, 26 vectors, generated by Python, checked by Rust (`vectors/noncrypto-v1.json`) |
| Limbs (`limb_split`) | `u64` and `i128` splits, bounds | `-1`, `2^64`, `2^127-1` | **Implemented** |
| Domain tags (`domain_tag_list`) | The 12 tags | Drift detection | **Implemented** |
| Generator `H` | Derivation counter, bytes; host `is_on_curve` result | Wrong counter, off-curve | Reserved (CE-005) |
| Twisted and plain ElGamal | Fixed-seed encrypt, decrypt, homomorphic add, limb recombination | Wrong key, wrong limb | Reserved (CE-016, CE-017) |
| Transcript KATs (`transcript_challenge`) | Byte-exact absorbed streams and challenges for every statement | Flip any absorbed byte or omit any field: challenge must change | Reserved (CE-013) |
| Context hash (`context_hash`) | Every field permutation | Change any field | Reserved (CE-022) |
| Transfer validity (`transfer_validity_verify`) | Valid proofs with and without auditor, produced by both implementations | **Mutation of every byte of statement and proof**, swapped limbs, swapped channels, wrong key, wrong context, cross-statement replay, identity points, non-canonical scalars | Reserved (CE-018/019/028) |
| Key PoK and rotation | As above | As above | Reserved (CE-020) |
| Threshold (`partial_decrypt_dleq_verify`) | t-of-n partials and combination for several `(t, n)`, index edge cases | Duplicate index, zero index, wrong share, `t-1` partials | Reserved (CE-030) |
| Disclosure (`disclosure_verify`) | Transfer and balance scopes | Wrong audience, wrong scope, expired, wrong epoch | Reserved (CE-029) |

Rules: vectors contain only throwaway secrets generated for the vector (G-SECRETS); every vector file has a `*.provenance.json` (generator, versions, date, command, `independent_of`); negative vectors name the valid vector they mutate (`mutation_of`).

### 4.3 Cross-checks required before Gate B

* Rust prover to TypeScript verifier and TypeScript prover to Rust verifier, on at least 1,000 random statements each, both directions.
* Native verifier (Rust) versus the on-chain verifier executed in the Soroban test environment versus the TypeScript verifier: identical accept/reject on the full vector set plus 10,000 fuzzed mutations. Any divergence blocks the gate.
* Cost: the measured CPU of the on-chain verifier on testnet is recorded in SOROBAN-COST-MODEL.md and does not exceed the CE-002 gate.

## 5. Fuzz, property and formal plans

| Technique | Target | Property | Ticket |
|---|---|---|---|
| `cargo fuzz` | Wire parsers (`TransferCiphertexts::from_wire`, payload decoders, proof parsers) | No panic; accept implies canonical re-encode equals input | CE-034 |
| Mutation harness | Sigma verifier | Flipping any single byte of statement or proof rejects; flipping a byte of an unrelated context field changes the context hash | CE-034 |
| `proptest` | Limb split/join, merge arithmetic, homomorphic updates in a plaintext model | Round trips; plaintext model conservation | CE-034 |
| Reference-model state machine tests | Contract operations against a plaintext shadow ledger | I1 to I9 of SPEC.md section 6.1 hold after random operation sequences, including pause, freeze, operator expiry, key epoch changes | CE-034 |
| Transcript coverage | `Statement::FIELDS` versus absorbed labels | Exactly-once absorption (already demonstrated in the skeleton) plus a check that `FIELDS` equals the SPEC table | CE-013, CE-040 |
| `cargo mutants` | Verifier and codec crates | No surviving mutant in rejection paths without a justification | CE-034 |
| Bounded model checking (Kani or equivalent; availability for the pinned toolchain is [U]) | Codec bounds, limb arithmetic, canonicality checks | Absence of overflow and panics; accept implies in-range | CE-035 |
| Machine-checkable argument (optional) | Special soundness of the AND-composed sigma protocol and the batching lemma | Written proof reviewed at Gate A; mechanisation only if the reviewer asks | CE-035 |
| Static analysis | `cargo clippy -D warnings`, `cargo deny`, `cargo audit` | Clean | CE-039 |
| Cost regression | Bench versus recorded baselines | Within 10% | CE-037 |

## 6. Audit-readiness checklist

1. Spec, threat model, disclosure design frozen at a tagged commit; changelog of every change since Gate A.
2. `audit/SCOPE.toml`: file list with content hashes, toolchain versions, SDK version, lockfile hash.
3. Known-issues list including every open item of RISKS.md.
4. All `todo!` removed from scope files (`scripts/check-todos.sh` verifies every remaining one carries a ticket id; scope files must have none).
5. Test-vector suites with provenance, independent implementation green in CI.
6. Fuzz corpora, mutation reports, coverage report.
7. Reproducible Wasm build and recorded hash.
8. Cost baseline recorded from testnet.
9. Threat model sign-off by the user; counsel's note on the pilot (G-LEGAL).
10. A written statement of what the code does **not** do (README, this repo's DEMO-ONLY banner, G-ZK wording) so the report cannot be mistaken for a privacy guarantee.

## 7. Stage-2 go/no-go rubric (range proofs replace the issuer co-signature)

Stage 2 is a **decision**, not a plan. It is evaluated at BUILD-PLAN M3 using only measured evidence. Scoring: each criterion is PASS, FAIL or UNKNOWN. GO requires PASS on every row marked required. UNKNOWN counts as FAIL.

| # | Criterion | Required | PASS threshold | Evidence |
|---|---|---|---|---|
| S1 | Demand: a named issuer or pilot partner wants unilateral exit or trust minimisation enough to fund it | yes | Written statement from at least one issuer/partner (obtained by the user, G-OUTREACH) | Letter or notes in RISKS.md |
| S2 | Cost on testnet | yes | Stage-2 transfer (stage-1 plus range MSM) measured at no more than 150M CPU (37.5% of the 400M transaction limit) and no more than 10 MiB memory; Wasm size no more than 110 KB | SOROBAN-COST-MODEL.md table (CE-002, CE-010) |
| S3 | Verifier and prover implementation path | yes | A reviewed BN254-G1 inner-product-argument implementation exists to build on (today: no Rust one; a Go one, `nixprotocol/bulletproofs-bn254`, is unaudited as far as its README says), **or** budget is committed to commission one and an independent second implementation | CE-010 report |
| S4 | Specification review | yes | External cryptographer signs off the stage-2 spec including transcript, aggregation and the equality statement | Gate A style report |
| S5 | Differential evidence | yes | At least two independent implementations pass all vectors including every single-byte mutation of proof and statement; fuzz time at least 100 CPU-hours without divergence | CE-028, CE-034, CE-036 |
| S6 | Stage-1 track record | yes | Stage-1 audit (Gate B) closed with no open high or critical finding; at least 8 weeks of stage-1 testnet operation with no soundness incident | Audit report; issue log |
| S7 | Alternatives re-checked | yes (may redirect) | OZ's ZK-flavour verifier status re-read (merged? released? adopted? audited?). If it is audited and adopted by OZ's token, the default decision is STOP and reposition (adopt OZ for trust-minimised use, keep the issuer-attested variant and disclosure library) | PRIOR-ART.md update, dated |
| S8 | Operator model | yes | CE-009 delivers a delegated-capability design compatible with the equality statement, or the product explicitly drops operators in stage 2 | CE-009 ADR |
| S9 | Legal | yes | Counsel's note that removing the issuer's validity role does not change the issuer's regulatory obligations in the pilot jurisdiction, and that the oversight model still satisfies the pilot's regulator | User-obtained opinion |
| S10 | Budget and schedule | yes | Funding for two audit firms and a public bounty; schedule that does not leave a half-built verifier on testnet | User |
| S11 | Throughput acceptability | no | Ledger-share of one transfer no more than 25% of 580M | Cost model |
| S12 | Prover performance | no | A browser or desktop prover finishes in under 10 s for 128 bits | CE-036 |

**NO-GO / STOP triggers** (any one): measured stage-2 transfer above 250M CPU; no reviewed implementation and no budget for one; a critical transcript-class flaw found in stage-1 code that survives one remediation cycle (this means the team's process is not ready for stage 2); the user withdraws approval; counsel advises against.

**After GO:** deploy with `RangeMode::ProofAndIssuer` first (both checks required) for a soak period of at least 8 weeks under a public bounty with no critical finding; only then may the admin ratchet to `ProofOnly`. The ratchet is irreversible by design.

## 8. Disclosure policy (draft handling)

No public vulnerability disclosure channel exists yet. Before any audit report or deployment is announced, the user publishes a security contact and policy; agents draft it under a `drafts/` folder (not created at scaffold stage) and never post it (G-OUTREACH). A public bounty is opened only after Gate B and before Gate D.

## 9. Estimates [E]

| Item | Estimate | Basis |
|---|---|---|
| Gate A design review | 2 to 3 weeks of reviewer time | Spec is about 30 pages; not benchmarked |
| Gate B stage-1 audit | 3 to 4 weeks | Nethermind verifier audit ran about 3 weeks [P via notes]; our verifier is smaller but the contract is new |
| Independent implementation and cross-check | 3 to 4 weeks of one engineer | CE-028 |
| Gate D (stage 2) | 6 to 8 weeks across two firms plus 8 weeks soak | Survey R2 estimates 6 to 9 months total engineering to an audited candidate [E: `notes/privacy_cross_chain_survey.md`] |

No cost figures are given because none were sourced.
