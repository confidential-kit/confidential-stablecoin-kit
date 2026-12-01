<!-- SPDX-License-Identifier: Apache-2.0 -->
# confidential-engine: one-page brief

> **DEMO-ONLY. TESTNET-ONLY. Unaudited.** Amounts hidden from the public; issuer-visible; not zero-knowledge (G-ZK, sigma proofs). Nothing here is a claim of privacy from the issuer, of zero-knowledge, or of novelty (PRIOR-ART.md).

## Problem

Payments on a public ledger show every amount and balance to competitors. Stellar's own developer relations put it bluntly: "For enterprises it's a dealbreaker; they will not make payments their competitors can watch" (SDF dev meeting recap, 2026-08-06 [P], supply-side view, not a customer). SDF's ask to builders is "Pick a jurisdiction and a use case and go be the operator" (same meeting [P]). The open-source confidential token for Stellar (OpenZeppelin `stellar-confidential` v0.8.0) uses a verifier that today accepts proofs that are not zero-knowledge (OZ audit finding CR-03, gate G-ZK), so it cannot honestly be called private yet. Counter-evidence, stated plainly: the largest institutional product on Stellar (Spiko) says its buyers value transparency, and the U.S. Bank USBDC pilot ran on public Stellar without mentioning privacy (sources in `../../../zero-to-one-discovery/notes/privacy_tooling_ahead_of_mainnet.md` section 3). Demand for amount-hiding exists in advocacy, not yet in a signed customer.

## What it does

A Soroban wrapper around any SEP-41 token (here a demo stablecoin, DUSD, on testnet). Holders move value with encrypted amounts. The public sees who paid whom and a ciphertext. The receiver and the issuer can decrypt. Every transfer carries a sigma proof, checked on chain, that all copies encrypt the same amount. The issuer, which already has freeze and clawback powers over a regulated stablecoin, decrypts, checks range and balance against its books, and co-signs through Soroban authorisation. Wrap and unwrap amounts stay public, so the pool backing is auditable by anyone.

## Who it is for

A regulated stablecoin or deposit-token issuer that wants to pilot payments whose amounts competitors cannot read, and that accepts being a full-information party (it already is one for compliance). Not for anyone who needs privacy from the issuer.

## Recorded today (all from one recorded testnet run, 2026-11-08, contract `CCHRL2BDPH7N3PX4SPXRQEQHXY4PHQLVPDABKCAJ6TAMRIHBOT6DAUDT`)

| What | Value | Source |
|---|---|---|
| CPU instructions, one confidential transfer incl. on-chain proof check | 36,682,042 (second transfer 36,693,237) | testnet RPC simulation of the submitted transaction, ledger 5,627,277 [P] |
| Same, modelled before the run (host functions only) | 22.6M (the simulated figure is about 62% higher; the model prices host functions only and leaves out Wasm guest execution and storage) | `scripts/cost_model.py` [E] |
| Fee charged for that transfer | 41,055 stroops | testnet ledger [P] |
| Ciphertext per transfer / proof per transfer | 1,280 B / 1,664 B | wire format, run data [P] |
| Protocol note | Testnet ran protocol 30; the mainnet cost parameters we modelled from (2026-10-31) were protocol 29. These are testnet figures, not mainnet measurements. The per-transaction mainnet CPU limit is 400M | RPC `getVersionInfo` [P], `data/mainnet-cost-params-2026-10-31.json` [P] |
| Contract Wasm size | 45,992 bytes (mainnet limit 131,072) | build [P] |
| Bad transactions refused on chain | 4 of 4 (no issuer co-signature, tampered proof, replay, unregistered sender) | testnet ledger [P] |
| Issuer shadow ledger vs public pool counter | 900 DUSD on both sides (exact match) | testnet run [P] |
| Rust tests passing | 45 (1 bench, 15 client, 9 contract, 17 crypto, 3 testvectors) | `cargo test --workspace`, 2026-11-08 [P] |

## Why Stellar

Soroban has BN254 multi-scalar multiplication and scalar-field host functions (CAP-74, CAP-80), which make sigma-proof verification affordable with no circuits, no trusted setup and no verifier dependency. Soroban authorisation gives the issuer co-signature, nonces and expiry without custom signature code. Stellar's issuer controls (authorisation, clawback) already match the regulated-issuer model this design assumes.

## Roadmap

1. Now (MVP): stage 1 on testnet, investor demo, reference issuer checks as a library.
2. Next: independent implementation and test vectors (CE-027, CE-028), fuzz and mutation suites (CE-034), external review (CE-039). Operators and key rotation (CE-020, CE-024).
3. Then: stage 2 range proofs replace the issuer's attestation for range and balance, without changing state or ciphertexts (CE-036, gated by AUDIT-PLAN.md). Threshold auditor custody as a library (CE-029 to CE-031).

## Risks and gates

* G-CRYPTO: protocol code is new and unaudited; the curve library (arkworks) is itself unreviewed.
* Trust: in stage 1 a compromised issuer key can attest an inflated balance; damage is bounded by the public pool counter and the velocity cap, not eliminated.
* G-ZK: never "private" or "zero-knowledge". G-VALUE: no mainnet. G-LEGAL: the issuer role, freeze and any disclosure service need counsel; auditor and disclosure stay libraries, never hosted.
* Market: OpenZeppelin's token may adopt an audited zero-knowledge verifier, which would end the case for this design for many users (SPEC.md 10.2).

## What launch needs

Static hosting for the demo (DEPLOY.md); an external review and an independent implementation before any value; a pilot issuer with counsel sign-off and a written, capped deployment approval. No package publishing until the review.
