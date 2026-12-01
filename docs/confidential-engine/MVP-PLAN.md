<!-- SPDX-License-Identifier: Apache-2.0 -->
# MVP-PLAN: confidential-engine

> **DEMO-ONLY. TESTNET-ONLY.** Amounts hidden from the public; issuer-visible; not zero-knowledge (G-ZK, sigma proofs). Unaudited (G-CRYPTO). No mainnet writes (G-VALUE). Disclosure stays a library, never hosted (G-LEGAL).

Date: 2026-11-08. Owner: MVP build session.

## 1. Current state (read 2026-11-08, before this session's work)

* Docs are complete and detailed (SPEC, CRYPTO-SPEC, THREAT-MODEL, DISCLOSURE, AUDIT-PLAN, cost model).
* Code is a scaffold: every contract entry point except `version()` is `todo!("CE-NNN")`; `sik-ce-crypto` has types, encodings, domain tags and traits but no transcript, verifier or prover; no off-chain client; no testnet run; no demo surface.
* The workspace pins soroban-sdk 25, which lacks `g1_msm` and `Bn254Fr` (CE-003). The bench crate is a separate workspace on SDK 29.
* Testnet runs protocol 30 (`getVersionInfo`, 2026-11-08); mainnet protocol 29 (cost-model capture 2026-10-31).

## 2. MVP definition (what an investor sees in 3 to 5 minutes)

A web app with four views over **one recorded testnet run** (every number from that run, labelled "testnet, ledger N, date") plus an optional **live** read-only check against the public testnet RPC:

1. **Public explorer.** What anyone on chain sees for a confidential transfer: sender, receiver, 1,280 bytes of ciphertext, no amount. Links to the testnet transactions. "Verify live" re-fetches the contract events from testnet RPC and compares the bytes.
2. **Issuer console.** The issuer decrypts its channel of each transfer, checks every 16-bit limb is in range and the sender can afford it against its shadow ledger, and co-signs a 32-byte context hash through Soroban authorisation. Shadow ledger total reconciles with the on-chain `total_wrapped`.
3. **Holder view.** Alice and Bob each decrypt only their own amounts and balances with their own keys; the app shows that the holder's balance was checked against the on-chain ciphertext (`C - s*D == b*G`) during the run.
4. **What the chain refuses.** Real testnet rejections: a transfer without the issuer's co-signature, a proof with one flipped byte, a replayed (stale-version) payload, a transfer by an unregistered account.
5. **Cost.** Simulated CPU instructions (testnet RPC resource estimate for the submitted transaction) and charged fees for each operation from the testnet run, next to the modelled numbers (labelled model).

Gate notices (DEMO-ONLY, TESTNET-ONLY, the exact G-ZK sentence) are in the page header, not a footer.

## 3. Surface choice

* **Web app `web/`** (Vite + React + TS strict + Tailwind v4): the issuer console, holder view, explorer view, rejections and costs. Data from `pnpm demo:data`, which reads the recorded run in `data/testnet-run/` (with provenance).
* **Docs site: deferred (new ticket CE-041).** Reason: the design documents already exist as reviewed Markdown in the repo (CRYPTO-SPEC, SPEC, THREAT-MODEL); a separate Astro site would duplicate them without adding evidence. The web app gets a "How it works" view that explains the construction, links to those documents, and states what is and is not proven. If session time remains, a Starlight site rendering the existing Markdown is the next step.

## 4. Tasks this session (ticket ids from TASKS.md)

| Step | Ticket | What |
|---|---|---|
| 1 | CE-003 | Move the workspace to soroban-sdk 29.0.1 (has `g1_msm`, Fr ops; testnet protocol 30 accepts it); merge the bench crate; ADR |
| 2 | CE-004 | Off-chain curve library: arkworks `ark-bn254` 0.5.0 (the Soroban host's own library family), DEMO-ONLY; SHA-256 from RustCrypto `sha2`; ADR. No hand-written curve or field arithmetic |
| 3 | CE-005 (partial) | Re-derive `H` in Rust with arkworks (second implementation after Python) and check it on the Soroban host with `g1_is_on_curve` |
| 4 | CE-013 | Hash-chained SHA-256 transcript with wide reduction, generic over a hash/field backend so the same code runs on-chain and off-chain |
| 5 | CE-019, CE-020 (PoK only) | Batched one-MSM verifier for the transfer statement (no auditor channel) and the key proof of knowledge |
| 6 | CE-015 (partial) | Host backend (contract) and native backend (arkworks) for the traits; differential test: proofs made natively verify on the host |
| 7 | CE-016, CE-018 | New crate `sik-ce-client`: twisted ElGamal, plain ElGamal issuer channel, BSGS limb decryption, transfer prover, key PoK prover |
| 8 | CE-021, CE-022, CE-023 | Contract: constructor, views, register_key, wrap, merge, confidential_transfer, unwrap, context hash, log head, events |
| 9 | CE-026 (subset) | `set_paused`, `set_frozen`, `range_mode` (mode stays 0; modes 1 and 2 return FeatureDisabled) |
| 10 | CE-032, CE-033 (subset) | `ce` CLI: issuer decrypt-and-check, holder balance reconstruction and on-chain ciphertext check |
| 11 | CE-002 (partial), CE-038 | Testnet run script: throwaway keys at runtime, DUSD demo asset and SAC, deploy, register, wrap, merge, transfer, unwrap, negative cases; records hashes, ledgers, CPU, fees |
| 12 | new | `web/` demo, DEMO.md, PITCH.md, DEPLOY.md, README status |

## 5. Explicitly left out (and why)

| Item | Ticket | Why not in the MVP |
|---|---|---|
| Auditor channel, auditor key scheduling, disclosure proofs, threshold decryption | CE-025, CE-029, CE-030, CE-031 | Adds a second oversight party; G-LEGAL touches custody; library-only work that does not change the demo story. Contract reverts `FeatureDisabled` for any auditor payload |
| Operators (`confidential_transfer_from`) | CE-024 | Not needed to show the core claim |
| Key rotation | CE-020 (rotation half) | Needs an extra equality statement |
| Velocity cap, delayed large unwraps, clawback | CE-026 (rest) | Value-protection features for a value-bearing pilot; the MVP holds no value. `unwrap_window_ledgers` and `large_unwrap_threshold` must be 0 in this build (constructor enforces it) and clawback must be disabled |
| Balance hint (AEAD) | CE-006 | Holders reconstruct balances from events and check them against on-chain ciphertexts instead |
| Stage 2 range proofs | CE-010, CE-036 | Gated by AUDIT-PLAN rubric and user approval |
| Independent TypeScript implementation and full vector suite | CE-027, CE-028 | Large; the MVP has Rust-native vs Soroban-host differential tests instead, which are not independent implementations |
| Fuzzing, mutation testing, bounded model checking | CE-034, CE-035 | Post-MVP hardening |
| Holder key derivation from a wallet signature | CE-012 | Demo keys are random, generated at runtime and discarded |
| Browser-side proving / wallet integration | new CE-042 | Needs a WASM or TS build of the client; out of MVP |

## 6. Honesty rules for the surface

* Every figure carries its source: "testnet run, ledger N, 2026-11-08" or "model (scripts/cost_model.py)" or "live testnet RPC".
* Decrypted amounts shown in the issuer and holder views were decrypted **during the recorded run** by the throwaway keys, which were then discarded. The page says so. No secret key is stored anywhere.
* If the testnet run cannot be completed, the views show "not yet recorded" rather than sample data.

## 7. Outcome (2026-11-08, end of session)

Steps 1 to 12 of section 4 are done to the extent listed in TASKS.md (2 tickets DONE, 18 IN-PROGRESS with the missing parts named, the rest untouched).

* Stage 1 contract, client, issuer and holder checks work end to end on Stellar testnet (protocol 30). Contract `CCHRL2BDPH7N3PX4SPXRQEQHXY4PHQLVPDABKCAJ6TAMRIHBOT6DAUDT`, run recorded in `data/testnet-run/latest.json`. The single recorded run completed on the first attempt after the code fixes below; no failed attempt is hidden (an earlier attempt aborted at friendbot with a Node connection error before any transaction was sent).
* Recorded: one confidential transfer is about 36.7M simulated CPU instructions (model before the run: 22.6M, host functions only). Both are far below the 400M mainnet per-transaction limit, but the figure is a testnet RPC simulation, not a mainnet measurement.
* Fixes made this session: the contract test build (`decode_strict` bound), two tests that expected error names but received numeric codes (`err_of` now maps codes to names), the tampered-proof case now flips a response scalar so the rejection is `ProofInvalid` (#200) rather than an off-curve point (#103), clippy findings, a hero-figure overflow in the web app.
* Deviations from the plan: none in scope. Docs site stays deferred (CE-041).
* Known gaps an investor may ask about are in PITCH.md (risks) and DEMO.md (questions): issuer is trusted for range and balance in stage 1; no independent implementation; arkworks unreviewed; browser-side proving not built (the demo reads a recorded run, it does not let the visitor transact).
