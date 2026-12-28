# confidential-viewer: one-page brief

> Written for the separate project on 2026-11-08. Its web app and screenshots are not in this kit. The command line tool is now in `packages/viewer`, its fixtures in `fixtures/confidential-viewer`.

<!-- SPDX-License-Identifier: Apache-2.0 -->

**Status 2026-11-08: testnet demo, unaudited. G-ZK: amounts are encrypted from the public; not zero-knowledge (OZ audit finding CR-03).**

**Problem.** OpenZeppelin's `stellar-confidential` token (v0.8.0, testnet) keeps transfer amounts on chain only as ciphertexts. In four real testnet tokens captured on 2026-11-08, **683 of the 866** decoded balance events are transfers, and none of those carries a readable amount (the rest are registrations, merges, deposits and withdrawals) [P: `fixtures/testnet/`, counted by the app]. A holder who needs books, or an auditor who needs evidence, gets nothing from an explorer. History also expires: testnet RPC serves about 7 days of events (`ledgerRetentionWindow` 120,960 [P: getHealth 2026-10-31 and 2026-11-08]). OZ's own SDK docs and brozorec's SDK README list open gaps in completeness signalling and same-ledger ordering [S: PRIOR-ART.md]. The discovery work found no tool that exports accounting data for these tokens [S: PRIOR-ART.md, search dated 2026-10-31; a search record, not a novelty claim].

**What it does.** A local-first CLI and web app for the holder:
1. reads the token's events read-only (RPC; captured files);
2. replays the holder's own timeline and keeps every amount it cannot derive as **unknown, with a reason**, never zero or estimated;
3. exports books in activity-ledger formats plus `unknown.csv` and a SHA-256 manifest;
4. builds a sealed **disclosure package** for an accountant, scoped by period and counterparty, with limitations that cannot be removed. The recipient verifies it against chain data, and tampering is detected.

**Who it is for.** Holders and treasury operators of confidential tokens on Stellar, their accountants and auditors, and token issuers who need to show their holders a workable books path.

**Working today (real numbers only).**
- Strict decoder: **866 of 866** balance events in 4 third-party testnet tokens decode against the v0.8.0 layout [P 2026-11-08].
- Replay, books export and public-amount disclosure run on that data in the CLI and in the browser with the same code. The test suite (`pnpm run check`) passes [P].
- Live read-only `sync` against testnet RPC reproduced a capture's 15 events [P 2026-11-08].
- **Not working yet:** decryption with a viewing key and transfer disclosure proofs. Both need the pinned crypto backend (CV-005), which this build session could not install. The app shows them as not available.

**Why Stellar.** OpenZeppelin ships the confidential token for Soroban (v0.8.0, testnet), with a compliance extension (freeze, allowlist, clawback) aimed at regulated issuers. The protocol's events and its D-recipient/D-sender disclosure design (OZ docs) are what make holder-side books possible. This tool is the accounting end of that design.

**Roadmap.** (1) CV-005: install the pinned SDK behind the `CryptoBackend` port, pass OZ's 18 primitive vectors, and decrypt locally with the holder's key. (2) CV-015: our own testnet token with known ground truth and an on-chain commitment check. (3) CV-031..034: D-recipient/D-sender proofs in packages. (4) CV-007/008: archive source for history older than 7 days. (5) activity-ledger integration (cross-project request).

**Risks and gates.** G-ZK (no privacy claims until a ZK verifier is merged, released, adopted and audited). G-CRYPTO (no own cryptography; the backend must pass the vectors). G-LEGAL (no hosted variant, no auditor keys). Testnet only (the upstream token is testnet-only). Upstream churn (spec/code drift, OZ issue #949). Absorb risk: SDKs already do replay, so the differentiator is books, unknown-amount semantics and accountant-facing packages.

**What launch needs.** An audit of the key-handling path and the backend adapter. Static hosting for the web app (or local use only; it uploads nothing). An npm package for the CLI after CV-005. Mainnet only after the upstream token and verifier are mainnet-ready and audited. See DEPLOY.md.
