<!-- SPDX-License-Identifier: Apache-2.0 -->
# DEPLOY: confidential-engine (later phase)

> **DEMO-ONLY. TESTNET-ONLY.** Amounts hidden from the public; issuer-visible; not zero-knowledge (G-ZK, sigma proofs). Unaudited (G-CRYPTO). Nothing in this file authorises a mainnet deployment: G-VALUE is closed, and opening it needs an audit, a value cap and the user's written approval.

Status 2026-11-08: nothing is hosted, published or pushed. This is the checklist for when the user decides to do it.

## 1. What can be published, and where

| Artifact | Where | Build | Allowed now? |
|---|---|---|---|
| Web demo (`web/dist/`) | any static host (GitHub Pages, Cloudflare Pages, Netlify, S3 + CDN). Uses relative paths (`base: './'`), hash routing, no server | `cd web && pnpm install --frozen-lockfile && pnpm build` | Yes, as a demo, with the gate badges intact |
| Testnet contract | Stellar **testnet** only | `stellar contract build --package sik-ce-contract`, then `cd testnet && pnpm install && pnpm run run` | Yes (throwaway keys, runtime only) |
| Rust crates `sik-ce-crypto`, `sik-ce-client`, `sik-ce-contract` | crates.io | `cargo publish -p ...` after removing `publish = false` | **No.** Every manifest says DEMO-ONLY. Publishing unaudited cryptography as a library invites value-holding use (G-CRYPTO). Keep `publish = false` until an external review |
| `ce` CLI binary | GitHub release asset | `cargo build --release -p sik-ce-client --bin ce` | Only as a demo tool, labelled DEMO-ONLY, after the repository is public |
| Docs site | not built (CE-041) | | n/a |
| Mainnet contract | **never by an agent** | | **No** (G-VALUE) |

## 2. Static web demo

1. Make sure `data/testnet-run/latest.json` is the run you want to show (it is committed; `pnpm demo:data` copies it into `web/src/data/demo.json`).
2. `cd web && pnpm install --frozen-lockfile && pnpm build`. Output: `web/dist/` (static files only).
3. Upload `web/dist/` to the host. No environment variables. No secrets exist in the bundle: `scripts/demo-data.mjs` refuses inputs that contain secret-looking fields or Stellar secret seeds.
4. Content security: the only network call the page makes is the optional "Verify live" button, a read-only `POST` to `https://soroban-testnet.stellar.org` (`getLedgerEntries`). If the host sets a CSP, allow `connect-src https://soroban-testnet.stellar.org`.
5. Testnet resets (roughly quarterly) remove the recorded contract. After a reset, "Verify live" reports "Entry not found"; the recorded data stays valid as a record. Re-run section 3 to refresh.

## 3. Testnet contract (re-run)

Prerequisites: Rust 1.97.1 with `wasm32v1-none`, Node >= 22.18, pnpm 10.22.0. Network access to `soroban-testnet.stellar.org` and `friendbot.stellar.org`.

```sh
stellar contract build --package sik-ce-contract   # plain `cargo build` is refused by soroban-sdk; use the CLI (25.2.0)
cargo build -p sik-ce-client --bin ce
cd testnet && pnpm install --frozen-lockfile && pnpm run run   # node --network-family-autoselection-attempt-timeout=3000 run.ts
```

Environment overrides (all optional): `CE_RPC_URL` (must be a testnet RPC; the script refuses mainnet), `CE_BIN` (path to `ce`), `CE_WASM` (path to the Wasm). The script asserts the testnet passphrase and checks it against the RPC's `getNetwork` before signing anything.

Keys: every Stellar keypair and every encryption key is generated in memory by the run and discarded at exit. Nothing is written to disk except `data/testnet-run/run-<date>.json` and `latest.json`, which hold public data only (G-SECRETS).

Deployment parameters used (in `testnet/run.ts`): `max_total_wrapped` 1,000,000 DUSD, velocity cap 500 DUSD per 17,280 ledgers, `max_pending_credits` 255, `key_activation_delay_ledgers` 17,280, clawback off, delayed path off.

### Recorded testnet deployment (2026-11-08, protocol 30)

| Item | Id |
|---|---|
| Wrapper contract | `CCHRL2BDPH7N3PX4SPXRQEQHXY4PHQLVPDABKCAJ6TAMRIHBOT6DAUDT` |
| DUSD Stellar Asset Contract | `CDAM43J6MIDWMHWZZYPJPBPCO565DNSOJLRERWBBRDXKJYY4G2IEOFRH` |
| Wasm sha256 | `29da8c9a6e1bbc5e6099e2f0f59f8cedc9f9ad26798c2a2d790b0d822f40d816` (45,992 B) |

All keys of that deployment were discarded, so nobody can administer or use it any more; it exists as evidence. Every transaction hash is in `data/testnet-run/latest.json`. A fresh run creates a new contract.

## 4. What must not go to mainnet, and why

* The contract and both Rust libraries: unaudited protocol code on an unreviewed curve library (ADR-CE-0002). G-CRYPTO, G-VALUE.
* Any issuer signing service: the issuer's attestation is the only barrier against inflation in stage 1, and hosting it touches custody (G-LEGAL). The repository ships reference logic (`sik-ce-client::issuer`), not a service.
* Any auditor or disclosure service: library only, never hosted (G-LEGAL).
* Any wording on a hosted page that says "private", "hidden" or "zero-knowledge" without "amounts hidden from the public; issuer-visible; not zero-knowledge" (G-ZK). `scripts/check-claims.sh` covers the Rust and Markdown; review the web copy by hand before hosting.

## 5. Before any value-bearing pilot (outside agent authority)

1. External review of the sigma protocol, transcript and contract (AUDIT-PLAN.md scope), and of the arkworks dependency use.
2. Independent implementation and cross-check vectors (CE-027, CE-028).
3. Fuzz, mutation and property suites (CE-034).
4. Deployment parameters chosen by the issuer: value cap, velocity cap, delayed path, key activation delay; issuer account as a multisig or smart account.
5. Counsel review for the issuer role, freeze and any clawback (G-LEGAL).
6. The user's written approval (G-VALUE).
