# RISKS: confidential-engine

> **DEMO-ONLY. Highest-risk project in the kit: it involves cryptography.** Gates: G-ZK, G-CRYPTO, G-VALUE, G-LEGAL, G-SECRETS, G-NOVELTY.

Date: 2026-10-31.

## Risk register

| # | Risk | Gate | Likelihood / impact [I] | Mitigation | Ticket |
|---|---|---|---|---|---|
| R1 | Issuer is validity oracle and full-information party; compromised attestation key empties the pool up to the caps | G-VALUE, G-LEGAL | medium / critical | Mandatory caps, velocity limit, delayed large unwrap, multisig/HSM issuer, monitoring; testnet only until approved | CE-022, 026, 038 |
| R2 | Home-grown sigma verifier; Fiat-Shamir omission class (Solana 2025-06) | G-CRYPTO | medium / high | Rules T1 to T14, coverage and mutation tests, independent implementation, design review before code | CE-013, 019, 028, 034 |
| R3 | Stage-2 inner-product verifier: no reviewed Rust BN254 implementation; largest code-risk | G-CRYPTO, G-ZK | high / critical | Rubric (AUDIT-PLAN.md section 7); do not start before GO | CE-010, 036 |
| R4 | Cost: real MSM or Wasm instantiation exceeds model; ledger-level throughput is shared | none | medium / high | Spikes before design freeze; 60M gate; cost regression | CE-001, 002, 037 |
| R5 | SDK pin conflict (25.x lacks MSM/Fr; two SDK majors cannot share a lockfile) | none | certain / medium | Decision and CONVENTIONS exception | CE-003 |
| R6 | Off-chain curve library self-describes as unreviewed (arkworks); constant-time unknown | G-CRYPTO | high / high | Library ADR; stated review plan; DEMO-ONLY | CE-004 |
| R7 | `H` with known discrete log equivocates commitments | G-CRYPTO | low / critical | NUMS derivation reproduced independently; regression test | CE-005 |
| R8 | Key derivation from public data (nixprotocol v0.1.3 class) or non-deterministic wallet signatures | G-CRYPTO, G-SECRETS | medium / high | Rule K1; vectors | CE-012 |
| R9 | Randomness reuse on resubmission leaks relation between ciphertexts | G-CRYPTO | medium / high | Rule N4; hedged nonces | CE-018 |
| R10 | Cancellation / chosen-randomness probe of a receiver's pending commitment | G-CRYPTO | medium / medium | Decision in spike | CE-008 |
| R11 | No unilateral exit while the issuer refuses or is offline (stage 1) | G-VALUE | medium / high | Pilot terms; exit design spike; stage 2 | CE-011 |
| R12 | Public ciphertexts are permanent; BN254 about 100-bit, not post-quantum | G-ZK wording | certain / medium | Plain statement in README and THREAT-MODEL; no long-horizon secrecy claims | CE-040 |
| R13 | A marketing or doc phrase says "private"/"zero-knowledge" | G-ZK | medium / high | Claims linter in CI | CE-040 |
| R14 | OZ ships an audited ZK-flavour verifier and the case for this project weakens | none | medium / project-ending | Scheduled decision point; PRIOR-ART refresh; adopt rather than compete if so | M2 |
| R15 | Competition on the same primitive family on other chains (nixprotocol Cosmos module, XRPL XLS-96 pending activation) | G-NOVELTY | certain / low for novelty on Stellar | Differentiate by Soroban fit, issuer attestation, disclosure library; never claim "first" | PRIOR-ART |
| R16 | Threshold custody has no reviewed DKG for BN254 G1 | G-CRYPTO, G-LEGAL | medium / medium | Spike; fallback to HSM dual control | CE-031 |
| R17 | Legal: issuer shadow ledger, auditor-key custody, hosted anything, freeze/clawback, immutable ciphertext vs erasure | G-LEGAL | high / high | Libraries only; counsel gates listed in DISCLOSURE.md section 6 | all |
| R18 | Event retention loss strands holders' ability to reconstruct | none | medium / medium | `log_head`, two archives, hint | CE-011, 033 |
| R19 | Demand is unproven: Solana confidential transfers existed since 2023 and mid-2026 sources report no major issuer enabling them for users [S: survey]; Spiko says treasurers like visible funds [P] | none | medium / project-level | Demand check with a named issuer before M2 hardening spend | BUILD-PLAN |
| R20 | Dependency/supply-chain compromise in the Rust tree (soroban-sdk testutils pull a large tree) | G-CRYPTO | low / high | Lockfile, `cargo deny`/vet at audit freeze; contract has few direct deps | CE-039 |
| R22 | Client secrets: only `HolderKey`, `IssuerKey` and `AuditorKey` zeroize their own scalar on drop (best effort). Copies from `secret()`, prover intermediates, BSGS and decryption are not zeroized and not constant time; the `ce` CLI passes secrets as hex over stdin/stdout JSON. The browser module (`ce-web`) works on a copy of the auditor secret in Wasm memory: it overwrites its parsed copy (best effort) and `ce_free` wipes the buffers the page returns, but stack copies and the page's own copies in JavaScript can remain | G-CRYPTO, G-SECRETS | medium / high for any real key; none for the throwaway testnet keys | DEMO-ONLY, throwaway keys only; secret-bearing types print `<secret>`; zeroize and constant-time review (`tob-constant-time-analysis`) before Gate C | CE-018, CE-039 |
| R23 | `cargo audit` (advisory database 2026-11-04): RUSTSEC-2026-0387, crypto-bigint 0.5.5 timing variability, reached through soroban-env-host -> k256 -> elliptic-curve. Host/test side only (soroban-sdk testutils and the bench); not in the Wasm contract or the arkworks client path. `paste` is flagged unmaintained. npm advisories (`pnpm audit` for `web/` and `testnet/`) could not be checked: the registry timed out | G-CRYPTO | low / medium | Track the upstream soroban-env-host bump; re-run `cargo audit` and `pnpm audit` before any release; lockfiles pin exact versions | CE-039 |
| R24 | Stage-1 contract design notes (read from the code, consistent with the trust model, no code change needed for the testnet demo): (1) unwrap and transfer solvency rest only on the issuer co-signature; (2) a single admin key can pause unwrap and so lock funds; (3) a holder's own `merge` bumps the version and invalidates an in-flight issuer-signed transfer, so a holder can grief their own pending transfers; (4) account-entry TTL is extended only on writes (`extend_ttl` is public, so anyone can bump); (5) the balance hint is stored unverified and must never be trusted | G-VALUE, G-LEGAL | medium / high at value | Stage 2 range proofs for (1); multisig or HSM admin and issuer for (2); documented UX for (3); keeper job for (4); AEAD hint (CE-024) for (5) | CE-010, 022, 024, 026 |
| R21 | Single maintainer/agent errors in unreviewed crypto code | G-CRYPTO | high / high | Everything is DEMO-ONLY; independent implementation and external review before any value | all |

## Open questions for the user

1. Is there a named issuer or pilot partner and jurisdiction? (decides policy hooks, caps, counsel)
2. May the SDK pin convention be amended for this project (CE-003)?
3. Who engages the external cryptographer (Gate A) and the audit firm? Budget?
4. Should anyone ask Nethermind/OZ about the ZK-verifier timeline? (agents draft, the user sends: G-OUTREACH)
5. Is a clawback feature acceptable to ship even disabled by default?
6. Is stage 2 a commitment or an option? (The rubric treats it as an option.)
7. Does the user want the independent implementation in TypeScript, Go or both?

## What would make us stop

* Measured transfer above 60M CPU on testnet with no redesign that fits (CE-002).
* No external cryptographer willing to review the design.
* OZ's ZK verifier merged, released, adopted and audited, and no remaining niche for the issuer-attested variant (M2 decision).
* Counsel advises against the issuer-readable design for every candidate jurisdiction.
* A transcript-class flaw in our own code that survives one remediation cycle.
* The user withdraws approval.
