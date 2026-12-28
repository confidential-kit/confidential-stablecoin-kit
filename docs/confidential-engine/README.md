# confidential-engine

> ## DEMO-ONLY. DO NOT HOLD VALUE.
> * **Unaudited cryptography** (gate G-CRYPTO): no external review, no independent test vectors yet. Every Cargo manifest says `DEMO-ONLY`.
> * **Stage 1 hides amounts from the public, NOT from the issuer.** The issuer reads every amount and balance and co-signs every transfer.
> * **Nothing here is zero-knowledge** (gate G-ZK). Validity (range, affordability) is asserted by the issuer, not proven. The accurate description is: *amounts are encrypted from the public; visible to the issuer; not zero-knowledge.*
> * Testnet only. No mainnet writes by agents (G-VALUE, ADR-0003). No key custody, no hosted services (G-LEGAL).
> * **Stage 1 MVP, testnet demo.** The contract, client and a recorded testnet run work (see Status). Not in this build: range proofs, contract-wide auditor key, operators, key rotation, clawback, delayed unwrap; those paths revert `FeatureDisabled` or are `todo!("CE-NNN")` with a ticket.

An issuer-attested confidential stablecoin wrapper for Stellar (stage 1), designed so that transparent-setup range proofs (stage 2, no trusted setup, no circuits) can later replace the issuer co-signature; plus a design for threshold auditor-key custody and scoped disclosure verification as a **library, never a hosted service**.

Status date: 2026-11-08. Part of the Stellar Institutional Kit ([ADR-0002](../../docs/decisions/ADR-0002-independent-projects.md): independent project, own workspace).

## Why it exists, honestly

OpenZeppelin's `stellar-confidential` (v0.8.0, audited contracts) is blocked for honest privacy by a verifier that accepts only non-zero-knowledge proofs (audit finding CR-03). A regulated issuer that already holds freeze and clawback can pilot amount-hiding from the public now if it accepts being a full-information party. We do **not** duplicate OZ; the comparison and the conditions that would end this project are in [SPEC.md section 10](SPEC.md). Not a claim of novelty: see [PRIOR-ART.md](PRIOR-ART.md).

## Read order

1. [THREAT-MODEL.md](THREAT-MODEL.md): assets, adversaries, what is and is not hidden, non-goals
2. [CRYPTO-SPEC.md](CRYPTO-SPEC.md): verified Soroban facts, option decision table, the one recommended design, transcript rules, keys, stage 2
3. [SPEC.md](SPEC.md): interface, wire forms, state, errors, events, invariants, OZ compatibility
4. [SOROBAN-COST-MODEL.md](SOROBAN-COST-MODEL.md): verified cost parameters, formulas, spike table
5. [DISCLOSURE.md](DISCLOSURE.md): threshold custody and scoped disclosure (library only), legal gates
6. [AUDIT-PLAN.md](AUDIT-PLAN.md): scope, vectors, fuzz/formal plan, stage-2 go/no-go rubric
7. [ARCHITECTURE.md](ARCHITECTURE.md), [BUILD-PLAN.md](BUILD-PLAN.md), [TASKS.md](TASKS.md) (40 tickets, spikes first), [TESTING.md](TESTING.md), [RISKS.md](RISKS.md), [PRIOR-ART.md](PRIOR-ART.md), [SOURCES.md](SOURCES.md), [AGENTS.md](AGENTS.md)

## Layout

```
crates/sik-ce-crypto/      no_std types, encodings, domain tags, transcript, statement and verifier generic over backends
crates/sik-ce-contract/    Soroban wrapper contract (soroban-sdk 29.0.1): register_key, wrap, merge, confidential_transfer, unwrap, views, pause/freeze, velocity cap
crates/sik-ce-client/      DEMO-ONLY off-chain library and `ce` CLI: twisted ElGamal, BSGS, transfer prover, key PoK, issuer checks, holder checks (arkworks ark-bn254 0.5.0, RustCrypto sha2)
crates/sik-ce-testvectors/ vector format, loader, checker, generator stub (CE-027)
crates/sik-ce-bench/       local-host cost harness (a member of the main workspace since CE-003)
testnet/run.ts             records one testnet run with throwaway keys -> data/testnet-run/latest.json
web/                       investor demo (Vite + React + TS + Tailwind v4), static build, reads the recorded run
tools/ scripts/ vectors/ schemas/ data/ adr/
```

Choice of crypto crates (ADR-CE-0002): arkworks `ark-bn254` 0.5.0 for off-chain curve arithmetic (the Soroban host's own library family; its README calls arkworks an unreviewed prototype, so it is DEMO-ONLY and G-CRYPTO stays closed) and RustCrypto `sha2`. On chain, all curve arithmetic uses Soroban host functions (CAP-74, CAP-80). No hand-written curve, field or hash code.

## Commands

```
scripts/lint.sh         # fmt, clippy -D warnings, ticket-id and claims checks, vector schema
scripts/test.sh         # cargo test --workspace, vector regeneration diff, cost model
scripts/build-wasm.sh   # stellar contract build --package sik-ce-contract (plain cargo build is refused by soroban-sdk)
(cd web && pnpm build)  # demo data + typecheck + static build -> web/dist
(cd testnet && pnpm run run)  # re-record the testnet run (needs the wasm and target/debug/ce)
python3 -I scripts/cost_model.py
```

Toolchain: Rust 1.97.1 (`rust-toolchain.toml`), Stellar CLI 25.2.0, soroban-sdk 29.0.1 (the CONVENTIONS pin of 25.x lacks `g1_msm` and `Bn254Fr`; ADR-CE-0001, CE-003). Demo: see [DEMO.md](DEMO.md); pitch: [PITCH.md](PITCH.md); later-phase checklist: [DEPLOY.md](DEPLOY.md); plan: [MVP-PLAN.md](MVP-PLAN.md).

## Verified on

2026-11-08 (Rust 1.97.1, this session):
- `scripts/lint.sh` (fmt, clippy `-D warnings`, ticket-id check, claims check, vector schema): pass.
- `scripts/test.sh` (`cargo test --workspace`, non-crypto vector regeneration diff, cost model): pass. 45 Rust tests: 1 bench, 15 client, 9 contract, 17 crypto, 3 testvectors.
- `stellar contract build --package sik-ce-contract` (CLI 25.2.0): 45,992 B Wasm.
- `testnet/run.ts` against Stellar testnet (protocol 30): completed; contract `CCHRL2BDPH7N3PX4SPXRQEQHXY4PHQLVPDABKCAJ6TAMRIHBOT6DAUDT`, final ledger 5,627,322; data in `data/testnet-run/latest.json`.
- Fix pass (same day): 375 px and 390 px overflow probe on all 7 views, light and dark, with Playwright: no horizontal page scroll; no console errors; "Verify live" exercised in headless Chromium (same bytes as recorded for both entries, about 10 s).
- `web`: `pnpm build` (demo data, `tsc --noEmit`, vite build): pass. `testnet`: `pnpm check` (tsc): pass.

## Status

| Part | State (2026-11-08; auditor parts 2026-12-27) |
|---|---|
| Contract: register_key (PoK + issuer co-sign), wrap, merge, confidential_transfer, unwrap, views, pause, freeze, velocity cap, log head, events | Works. Unit and full-flow tests; deployed and exercised on testnet |
| Sigma proof (transfer validity, with or without a payer-chosen auditor) and key PoK: prover (client) and one-MSM verifier (host) | Works, DEMO-ONLY. Native-proved proofs verify on the Soroban host; byte-flip and wrong-context rejections tested |
| Issuer reference checks and holder checks (`ce` CLI, library) | Works, local only. Not a service (G-LEGAL) |
| Testnet run (registrations, wraps, merges, 2 confidential transfers, unwrap, 4 rejected transactions) | Recorded 2026-11-08; pool total reconciles with the issuer's books (900 DUSD) |
| Web demo (explorer, issuer, holder, rejections, cost, how it works) | Builds from the recorded run; every figure carries a provenance chip; optional read-only live check |
| Range proofs (stage 2), contract-wide auditor key, disclosure, threshold custody | Not built (CE-010, CE-025, CE-029 to CE-031, CE-036). `range_mode` is 0 only |
| Operators, key rotation, delayed unwrap, clawback, balance hint | Not built; entry points revert `FeatureDisabled` (CE-006, CE-020, CE-024, CE-026) |
| Independent implementation, test vectors for crypto, fuzz and mutation, audit package | Not built (CE-027, CE-028, CE-034, CE-039). Unaudited (G-CRYPTO) |
| Browser-side proving, wallet integration, docs site | Not built (CE-041, CE-042) |
| Client secret hygiene | Partial: `HolderKey`, `IssuerKey` and `AuditorKey` zeroize their own scalar on drop and print `<secret>`. Not constant time; copies and prover intermediates are not wiped (RISKS.md R22). Throwaway testnet keys only |
| Dependency advisories | `cargo audit` flags RUSTSEC-2026-0387 (crypto-bigint 0.5.5, host/test side only) and unmaintained `paste`; npm advisories not checked, the registry timed out (RISKS.md R23) |
| Known layout limit | Web demo has no horizontal page scroll at 375 px and wider. Below that (320 px) the Overview and Public explorer pages still scroll sideways by a few dozen pixels; not fixed, below the DESIGN.md floor |
| Hosting, crates.io, mainnet | Not done, by design; see [DEPLOY.md](DEPLOY.md). Mainnet is closed (G-VALUE) |

Ticket statuses are in [TASKS.md](TASKS.md) (2 DONE, 18 IN-PROGRESS partial, the rest TODO).
