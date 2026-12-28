# confidential-viewer: SOURCES

Tags: [P] primary read/measured on the stated date; [S] secondary; [V] vendor; [I] inference; [E] estimate; [U] unverified. Discovery notes: `zero-to-one-discovery/notes/`.

## Discovery notes
| Note | Used for |
|---|---|
| `zk_verifier_deep_dive.md` | Section 4 (OZ model), 8 (reading (ii) holder-side tool: "fully buildable on testnet", decrypt/view code unaffected by the verifier switch), 9 (safety), CR-03 context. PRIMARY |
| `nethermind_zk_stance.md` | Context for G-ZK; confirms no ZK verifier merged. PRIMARY |
| `privacy_tooling_ahead_of_mainnet.md` | Candidate 1 (confidential-aware books) and 2 (indexer), absorb-risk analysis, SDF "taxes" ask, regulatory framing (local-first is the safest posture) |
| `hackathon_inventory.md` | aguilar1x and other repos: licences and last pushes (re-verified below) |
| `privacy_cross_chain_survey.md` | Context only |
| `../activity-ledger/docs/SPEC.md`, `EXPORTS.md`, `ACCOUNTING-POLICY.md`, `src/export/{reports,csv}.ts`, `src/ledger/money.ts` | Read-only: export formats (events.csv, journal.csv), CSV escaping, USD rendering, manual price CSV, accounting defaults |

## Primary sources read on 2026-10-31
| What | Where |
|---|---|
| Event structs (topics/data) | `OpenZeppelin/stellar-contracts@ddc327eb92d63709436da3a8455f641c2d5476c5` `packages/confidential/src/lib.rs`, `src/compliance/mod.rs` |
| Wallet state and recovery algorithm | same commit `docs/protocol/wallet-state.md` |
| Indexer spec (C1-C4, archived record, ordering, seam, trust model) | same commit `docs/indexer.md` |
| Event schema table, read methods | same commit `docs/protocol/interface.md` |
| SDK requirements (proving rules, adapter errors) | same commit `docs/sdk/proving.md`; `docs/sdk/README.md` (roles) |
| Selective disclosure overview | same commit `docs/selective-disclosure/README.md` (circuit pages listed, not read in full) |
| Primitive vectors | same commit `packages/confidential/circuits/lib/testdata/*.json` + `README.md` (18 files; SHA-256 in the manifest) |
| brozorec SDK | `brozorec/stellar-confidential-token-sdk@aad17069714713bcb36fa376d0f2a87743e8e2a7`: tree, `package.json`, README (coverage and gaps), `src/disclosure/types.ts` |
| aguilar1x SDK | `aguilar1x/stellar-confidential-token-sdk@45178c4fd96d37729f6d68063e587b1673d22b4d`: tree, `package.json`, README, `apps/indexer/src/handler.js`, NOTICE, fixtures tree |
| Testnet RPC | `https://soroban-testnet.stellar.org` `getHealth`, `getVersionInfo` (protocol 29), `getEvents` (0 events for aguilar1x's demo token in the current window) |
| npm registry | `stellar-confidential-token-sdk` versions and licence (aguilar1x only) |
| Related repos' READMEs | Tally, Lucent, payslip, zkella, privacy-wallet, veilpay (see PRIOR-ART) |

## Not opened / unverified
OZ audit PDF; OZ docs site; circuit pages of selective-disclosure (d-recipient, d-sender, d-balance, aggregate); the sk-derivation vector; brozorec SDK source beyond the listed files (so its API surface is [U] until CV-005); whether `getEvents` carries the tx application order [U]; whether a testnet lake exists [U]; the exact data encoding of events (map vs vector) [U]; whether any OZ testnet deployment currently has events in the RPC window other than ones we create.
