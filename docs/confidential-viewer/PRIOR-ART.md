# confidential-viewer: PRIOR-ART

Searched on **2026-10-31**, read-only: `gh api` (repos, trees, READMEs, file contents), `gh search repos` (short queries; multi-word queries returned nothing, so the lists are partial), `curl` to npm and the Soroban testnet RPC. Nothing third-party was built or executed except by `pnpm add` in a scratch directory (see PROVENANCE). G-NOVELTY: this file records a search, not a novelty claim; the programme's first-pass "nobody built it" verdicts were wrong repeatedly, and one more correction is below.

## 1. What exists

| Repo @ pin | Created / last push | Licence | Covers | Misses (public evidence) |
|---|---|---|---|---|
| `brozorec/stellar-confidential-token-sdk` @ `aad1706` (v0.3.0) | 2026-09-01 / 2026-10-24 | MIT | OZ engineer's SDK: crypto core (noble Grumpkin, Poseidon2), witness builders for 5 circuits, bb.js proving, chain client, **event ingestion + `StateEngine` replay with on-chain consistency check**, single-event auditor decryption, spender wallet, **D-recipient / D-sender disclosure** (holder and receiver sides). Its 18 fixtures are byte-identical to OZ v0.8.0 [P: git blob SHAs] | Declared open MUST-level gaps in its README: no VK-identity check, indexer completeness signal not propagated, same-ledger order not guaranteed (indexer rows lack `tx_application_order`), no warning outside the retention window, silent reduction of `r`. No D-balance, no aggregate, no clawback proving, no stateful auditor. **No books/accounting export. No "unknown amount" model.** "Not audited." Personal repo, not in the OZ org |
| `aguilar1x/stellar-confidential-token-sdk` @ `45178c4` (npm 0.1.9, 2026-08-06) | 2026-08-05 / 2026-08-08 | Apache-2.0 | Conformant client written against OZ's earlier `SDK.md`; **indexer implementing INDEXER.md C1-C4 with a client-side tamper check** (`apps/indexer`, `tamper.js`); D-recipient/D-sender circuits; demo web app and a live testnet token | **Stale against v0.8.0**: its 17 vectors differ from the 18 upstream (4 values differ: `derive_spend_r`, `encrypt_balance`, `sponge_squeeze_2`, `vk_from_sk`; 1 file upstream no longer has: `encrypt_auditor_sender_balance`; 2 upstream files missing: `encrypt_esc_allow_r_auditor`, `sponge_squeeze_3`); no spender circuits; indexer rows have no `tx_application_order`; pins `@stellar/stellar-sdk 16.2.0`; 82 days dormant on 2026-10-31 [P] |
| OZ `stellar-contracts` v0.8.0 docs | 2026-10-20 | MIT | Normative `indexer.md`, `sdk/*` (wallet, auditor client, clients, conformance, key derivation, proving), `selective-disclosure/*` (D-recipient, D-sender, D-balance, aggregate, D-auditor) [P] | Specs, not tools. Open issue #949 "specs disagree with the code" [N: nethermind_zk_stance.md, not re-opened] — so this project reads the Rust event structs, not the prose, for wire formats |
| `Tally-Network/Tally` | 2026-08-21 / 2026-10-27 | MIT | "Privacy compliance and selective disclosure for Stellar confidential tokens": multi-sender **aggregate** disclosure circuits (Noir/UltraHonk, n in {8,16,64}) with pinned VKs; recipient-bound requests | The broader operator service (auditor-key custody, scoped audit requests) is "not built" per its own docs; no holder-side books |
| `ToluLabs/Lucent` | 2026-07-01 / 2026-10-28 | MIT | A full confidential-token app: auditor console, selective disclosure, **local state engine** (client-side reconstruction persisting decrypted openings, re-verified against on-chain commitments), Next.js front end, Freighter | App, not a library/CLI; no accounting export seen in its README (grep for csv/accounting/books/tax: no hits) |
| `34m0r/payslip` | 2026-10-25 / 2026-10-26 | none | Employee decrypts salary events on device; proves income threshold to a verifier using the SDK's disclosure circuits | Demo app; no licence |
| `Trustless-Work/privacy-poc` | 2026-08-01 / 2026-08-04 | MIT | Escrow as confidential spender; recovery via an indexer | Different problem [N: hackathon_inventory.md] |
| `yripper/openzeppelin-stellar-privacy-wallet` | 2026-08-03 / 2026-08-21 | none | Browser wallet, own indexer and bootnode (SPP pool) | Different pool design; no licence |
| `ZKELLA-org/zkella` | 2026-06-14 / 2026-10-31 | Apache-2.0 | Separate Circom/Groth16 confidential system with a reference indexer | Not OZ's token |
| `activity-ledger` (ours, read-only here) | 2026-10-25 | (programme) | Mainnet/Soroban books engine: lots, journal, Koinly | Cannot decode OZ confidential events (they appear as `unclassified`/generic) [N] |
| Koinly-type tax tools | n/a | n/a | n/a | Do not cover Soroban at all [N: soroban_ledger_prior_art.md; not re-checked] |

## 2. Verdict, per capability (hypotheses under G-NOVELTY, not claims)
| Capability | State | Absorb risk |
|---|---|---|
| Decode OZ events and replay a holder balance | **Covered** by brozorec's SDK and Lucent's state engine | High: this is the SDK's own job. We consume it through the port, we do not re-implement it |
| Gap/completeness/ordering reporting, "unknown amount" semantics | Declared as open by brozorec's own README | Medium: a natural SDK fix |
| **Books export (CSV, activity-ledger formats)** | No repo found that exports accounting data for OZ confidential tokens (searched: "confidential stellar", "stellar-confidential", "stellar privacy wallet", plus READMEs above) | Low-medium: discovery note rates the books half "no entrant found" and SDF named taxes as open space [N: privacy_tooling_ahead_of_mainnet.md] |
| Per-event selective disclosure (D-recipient/D-sender) | Covered by the SDKs, payslip, Lucent | High |
| **Disclosure package: period/counterparty scoping, integrity, limitations, recipient verification CLI** | Not found as a packaged accountant-facing artefact; Tally targets aggregate/operator flows | Medium |
| Archive/indexer (C1-C4) | aguilar1x (stale), ZKELLA (other token), OZ spec asks for two archives | Medium |

**Correction to earlier notes.** `privacy_tooling_ahead_of_mainnet.md` and `hackathon_inventory.md` treat aguilar1x's SDK as the reuse candidate and the reference for "17 published fixtures". As of v0.8.0 it is stale (above) and the maintained, v0.8.0-conformant SDK is brozorec's. The "17" is aguilar1x's count; OZ publishes 18.

## 3. Searches run
`gh search repos` for: "confidential stellar soroban", "confidential-token stellar", "stellar privacy wallet", "stellar-confidential", "stellar viewing key" (created since 2026-01-01 filter applied client-side), plus multi-word variants ("stellar confidential token accounting|tax|indexer|balance viewer", "stellar selective disclosure") that returned nothing. READMEs grepped for `export|accounting|csv|books|tax|disclos|viewing key|indexer|decrypt` for: payslip, Lucent, zkella, openzeppelin-stellar-privacy-wallet, Tally, veilpay. File trees and licences read for brozorec and aguilar1x. npm registry for `stellar-confidential-token-sdk` (only aguilar1x's 0.1.0..0.1.9 is published; brozorec's SDK is not on npm).

## 4. Not searched
Private repos; Discord/Telegram; SDF/OZ/Arcane/Predicate product roadmaps (Arcane + Predicate announced a bank stack 2026-10-28 [N]); crates.io and PyPI; Go/Rust/Swift/Kotlin clients; GitLab; accounting vendors' roadmaps; repos created in the last days that the search index may not list; full source of Lucent, Tally and payslip (only READMEs).
