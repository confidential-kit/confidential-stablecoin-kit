<!-- SPDX-License-Identifier: Apache-2.0 -->
# DEMO: confidential-engine

> **DEMO-ONLY. TESTNET-ONLY.** Amounts hidden from the public; issuer-visible; not zero-knowledge (G-ZK, sigma proofs). Unaudited (G-CRYPTO). Say this out loud at the start of the demo; it is also in the header of every screen.

## 1. Run it from a clean checkout

Prerequisites: Rust 1.97.1 (`rust-toolchain.toml`, target `wasm32v1-none`), Node >= 22.18, pnpm 10.22.0, Python 3 (only for the lint and cost-model scripts).

### Show the recorded run (offline, no keys, nothing to sign)

```sh
cd web
pnpm install --frozen-lockfile
pnpm build            # runs demo:data (data/testnet-run/latest.json -> src/data/demo.json), typecheck, vite build
pnpm preview          # http://localhost:4331
```

`pnpm dev` (port 4330) also works. The page reads only committed data. The one network call is the optional "Verify live" button on the Public explorer, a read-only `getLedgerEntries` against the public testnet RPC.

### Re-record the run on testnet (optional, about 3 to 5 minutes)

```sh
stellar contract build --package sik-ce-contract   # CLI 25.2.0; plain cargo refuses (soroban-sdk requires it)
cargo build -p sik-ce-client --bin ce
cd testnet && pnpm install --frozen-lockfile && pnpm run run
cd ../web && pnpm build
```

`pnpm run run` is `node --network-family-autoselection-attempt-timeout=3000 run.ts`; the longer timeout avoids spurious `ETIMEDOUT` from Node's IPv6/IPv4 racing on some networks. Friendbot can be slow (about a minute for the first funding). The run generates throwaway Stellar accounts and encryption keys in memory, funds them with friendbot, issues a demo asset (DUSD), deploys its SAC and the wrapper, then registers, wraps, merges, transfers, unwraps and submits four bad transactions. It writes `data/testnet-run/run-<date>.json` and `latest.json` (public data only) and discards every key at exit.

### Checks

```sh
scripts/lint.sh        # fmt, clippy -D warnings, ticket ids, G-ZK claims check, vector schema
scripts/test.sh        # cargo test --workspace, vector regeneration, cost model
(cd web && pnpm typecheck) && (cd testnet && pnpm check)
```

## 2. Investor demo script (3 to 5 minutes)

Open the built page. Light or dark theme both work (toggle top right).

**0:00 Overview.** Point at the header: DEMO-ONLY, TESTNET ONLY, G-ZK badges. Read the notice under the hero: "Amounts hidden from the public; issuer-visible; not zero-knowledge." Say the one-line pitch: a regulated issuer can run a Stellar token where the public cannot read amounts or balances, while the issuer still sees and approves every movement, which is the oversight it already has. The big figure is the CPU cost of one confidential transfer as simulated by the testnet RPC for the submitted transaction (chip: Testnet run, ledger, date); say "simulated", not "metered". The transaction itself then succeeded on chain; the footnote gives the pre-run model and the 400M mainnet per-transaction limit. The tiles show the pool total reconciling with the issuer's books and the four bad transactions the chain refused.

**0:45 Public explorer.** "This is what anyone sees." In the events table, wraps and unwraps show their amounts (public by design, so the pool is auditable); confidential transfers show "Encrypted". Click "Transfer 1": 1,280 bytes split into commitments, sender handles, receiver handles and the issuer channel, and the context hash the issuer signed. Scroll to the account entries: the balance is a 128-byte ciphertext. Click **Verify live** (allow about 10 seconds; the button shows "Reading testnet" while it waits): the page reads both entries from the public testnet RPC and shows "Same bytes as recorded" with a Live read chip (or, after a testnet reset, "Entry not found", which is also the truth). Optionally open the transaction on stellar.expert.

**1:45 Issuer console.** "Now the issuer's view." The notice says the issuer reads every amount: that is the stage-1 trust model. The on-chain total_wrapped equals the issuer's shadow-ledger total. In the decisions table: registrations co-signed, a 5,000 DUSD request refused (Alice only had 1,000 DUSD; never signed, never submitted, so its row shows an off-chain provenance chip with no ledger and is counted as "refused by the issuer (expected)", not as a failure), two transfers decrypted limb by limb, proof re-verified, balance checked, co-signed, and the unwrap co-signed.

**2:30 Holder view.** Switch between Alice and Bob. Each decrypted only their own transfers, and the final balance is confirmed against the on-chain ciphertext (C - s*D = balance*G). Nobody else can do that check without the key.

**3:00 Rejections.** Four transactions submitted on purpose and refused on chain: no issuer co-signature (host auth failure), one proof bit flipped after the issuer signed (ProofInvalid), a replayed payload (StaleVersion), an unregistered sender (AccountNotRegistered). Each links to its failed testnet transaction. Then read "What this does not show": range and affordability are the issuer's attestation, bounded by the public pool and the velocity cap.

**3:40 Cost.** Chart of CPU instructions per contract call; table view adds the model and the fee charged. Say plainly: testnet numbers, protocol 30, not mainnet measurements.

**4:10 How it works.** The construction in four paragraphs, who can read what, and the "Not in this build" list: range proofs (stage 2), auditor channel, operators, key rotation, clawback, independent implementation and review. Close on the path: stage 2 replaces the issuer's attestation with range proofs without changing state or ciphertexts, gated by an external review.

## 3. Questions to expect, with honest answers

* *Is this private?* No. Amounts are hidden from the public; the issuer sees them; nothing is zero-knowledge.
* *Can a bug mint money?* Inside the pool, only if the issuer signs a bad transfer or its key is compromised; total_wrapped and the velocity cap bound what can leave. Range proofs (stage 2) would remove that trust; not built.
* *Is it audited?* No. The curve library (arkworks) is itself unreviewed; the protocol code here is new. See AUDIT-PLAN.md.
* *How does it compare to OpenZeppelin stellar-confidential?* Different trust model and proof system (circuits vs sigma proofs plus issuer attestation). See SPEC.md section 10 and PRIOR-ART.md. No novelty claim.
