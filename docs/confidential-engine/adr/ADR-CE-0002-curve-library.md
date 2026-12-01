<!-- SPDX-License-Identifier: Apache-2.0 -->
# ADR-CE-0002: arkworks 0.5 and RustCrypto sha2 for off-chain cryptography

Status: accepted for DEMO-ONLY use (project-local). Date: 2026-11-08. Ticket: CE-004.

## Context

Off-chain code (prover, decryption, issuer checks) needs BN254 G1 and Fr arithmetic and SHA-256. Gate G-CRYPTO forbids hand-written primitives. No audited Rust BN254 G1 library was found (CRYPTO-SPEC.md 11, CE-004). The Soroban host (soroban-env-host 29) itself links arkworks `ark-bn254` 0.5 for its BN254 host functions [P: crate dependency tree in the local registry].

## Decision

Use `ark-bn254`, `ark-ec`, `ark-ff` at `=0.5.0` and RustCrypto `sha2` 0.10.9 in `sik-ce-client`. No curve or field arithmetic is written in this repository: the client converts encodings and calls the libraries; the contract calls host functions. The verifier code in `sik-ce-crypto` is generic over a backend trait, so the same verification logic runs on both, and contract tests check that proofs made with arkworks verify on the Soroban host.

## Consequences

* arkworks' README says it is an unreviewed academic prototype, and it is not constant-time by design. Secrets in this build are demo keys that live for one run. Anything holding value stays blocked by G-CRYPTO until an external review.
* Using the host's own library family means the host and the client agree byte for byte, but it is not an independent implementation. The independent cross-check is CE-028 (TypeScript) and remains open.
* The protocol constructions (twisted ElGamal, sigma proofs, transcript) are written here on top of these libraries. They are specified in CRYPTO-SPEC.md, are unaudited, and are what an external review must cover (AUDIT-PLAN.md).
