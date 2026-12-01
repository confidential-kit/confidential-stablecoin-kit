# SOURCES: confidential-engine

Trust tags: [P] primary read by an agent on the date, [S] secondary, [V] vendor, [I] inference, [E] estimate, [U] unverified. Re-verify anything you build on.

## Discovery notes (`../zero-to-one-discovery/notes/`; research output, not truth)

| Note | Used for |
|---|---|
| `privacy_cross_chain_survey.md` (primary) | Design convergence (Solana, XRPL, Aptos), Soroban feasibility table, options R1 to R7, Solana disablement history |
| `zk_verifier_deep_dive.md` | OZ model, CR-03, Nethermind verifier costs, limits table |
| `privacy_tooling_ahead_of_mainnet.md` | SDF/OZ asks, Arcane+Predicate, Spiko evidence, legal red lines |
| `nethermind_zk_stance.md` | Other ZK-flavour verifiers, Perch, PR #38 status |
| `hackathon_inventory.md` | Licences of privacy assets (aguilar1x Apache-2.0, anchorshield Apache-2.0, Trustless Work MIT, Nebula no licence) |
| `arc_chain_ideas.md`, `canton_playbook.md` | Competitive context only |

## Primary sources read directly for this scaffold (2026-10-31)

| Source | What | Tag |
|---|---|---|
| https://github.com/stellar/stellar-protocol/blob/master/core/cap-0074.md | BN254 host functions, encodings (Final, protocol 25) | [P] |
| .../cap-0075.md, cap-0080.md, cap-0059.md, cap-0051.md | Poseidon (25), BN254 MSM/Fr (26), BLS12-381 (22), secp256r1 (21) | [P] |
| soroban-sdk 25.3.2, 26.0.0, 29.0.1 (crates.io) `src/crypto/bn254.rs`, `src/crypto.rs`, `src/prng.rs`, `src/address.rs` | API presence (MSM absent in 25.x), PRNG warning, `require_auth_for_args` | [P] |
| soroban-env-host 29.0.2 `src/host.rs`, `src/crypto/bn254.rs`, `src/crypto/metered_scalar.rs` | Host behaviour: on-curve checks, silent scalar reduction, MSM validation | [P] |
| stellar-xdr 28.0.0 `ContractCostType` | Cost type names and indexes | [P] |
| `stellar network settings` against https://mainnet.sorobanrpc.com (stellar-cli 25.2.0, protocol 29, 2026-10-31T15:25Z) | Cost parameters and limits; saved in `data/` | [P] |
| https://github.com/OpenZeppelin/stellar-contracts (v0.8.0, MIT) `packages/confidential/README.md`, `docs/protocol/interface.md`, `auditing.md` | OZ interface, events, auditor rotation | [P] |
| https://github.com/XRPLF/XRPL-Standards XLS-0096 (Final) | Ciphertext layout rationale, split balance, versions, conversions public | [P] |
| https://github.com/arkworks-rs/algebra README | "academic proof-of-concept prototype ... NOT ready for production" | [P] |
| https://github.com/nixprotocol/{elgamal-bn254,bulletproofs-bn254,confidential-module} READMEs (Apache-2.0) | Same primitive family on BN254 in Go; hardening lessons | [P] |
| https://registry.npmjs.org/@noble/curves, https://crates.io API | Version and export facts | [P] |
| GitHub search API (repos created since 2026-01-01) | Prior-art queries listed in PRIOR-ART.md | [P] |

## Not read (see PRIOR-ART.md and RISKS.md)

solana.com post-mortem (bot challenge; relied on the survey's secondary reading and agave PR numbers); Solana Token-2022 docs directly; Aptos AIP-143 directly; ERC-7984 directly; EU AMLR/MiCA/Travel Rule primary texts; any audit report of gnark-crypto, `@noble/curves`, arkworks or RustCrypto crates; the OZ audit PDF (relied on `notes/zk_verifier_deep_dive.md`, which read it).
