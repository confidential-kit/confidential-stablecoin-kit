# confidential-viewer: RISKS

Gates touched (`docs/GATES.md`): **G-ZK** (closed; banner everywhere; no privacy claims), **G-CRYPTO** (no hand-written crypto; vectors; threat model; DEMO-ONLY label), **G-LEGAL** (local-first only; hosted disclosure, auditor keys and decrypted-data hosting are closed pending counsel), **G-LICENCE**, **G-SECRETS**, **G-OUTREACH**, **G-NOVELTY** (see PRIOR-ART), **G-VALUE** (testnet only). G-DTCC: not touched.

## Risks
| # | Risk | Likelihood / impact [I] | Mitigation | Stop trigger |
|---|---|---|---|---|
| R1 | **Read as a privacy product.** The on-chain proofs are not ZK (CR-03); users may think the viewer shows what only they can see | High / high | Banner in every output (tests); no "private/hidden" wording; package limitations; README label | Any output or doc that claims privacy: fix before anything else |
| R2 | **Absorbed by OZ or the SDK authors.** OZ ships the specs; brozorec's README lists the same gaps (completeness, ordering) | High / medium | Build only the uncovered slice (books, packages, gap reporting) behind a port; contribute fixes upstream as drafts; keep the cost small | OZ/brozorec ships books export or a packaged disclosure: re-plan with the user |
| R3 | **No buyer.** Demand gate G1 of the activity ledger is still pending; no named institution runs OZ confidential tokens (testnet only) [N] | High / high | Cheapest slice first (M0-M2); stop before M3 if no user appears | After M2 with no named user or SCF/SDF interest: ask the user whether to continue |
| R4 | **Dependency risk: the crypto backend** (unaudited, personal repo, single maintainer, drags `bb.js`, `noir_js`, `stellar-sdk ^14`). A git install did not finish on the scaffold author's link | Medium / high | Spike CV-005 with a decision rule; port isolates it; vendoring fallback with attribution; conformance vectors fail closed | Neither dependency nor vendoring works: ask the user |
| R5 | **History beyond the RPC window.** Testnet RPC keeps about 7 days; a public demo token had zero events left on 2026-10-31 | High / high for old accounts | Archive client (CV-008), file capture, lake spike (CV-007); gaps reported and amounts `unknown(missing_history)`; fixtures captured immediately | n/a |
| R6 | **Wrong balance shown.** Replay depends on order, completeness, backend correctness | Medium / high | On-chain commitment check (fails closed); unknown instead of guesses; `W_MISMATCH`; scenario corpus; real-crypto ground truth (CV-015) | Any consistency mismatch that is not explained: stop and diagnose before exporting |
| R7 | **Key leakage** (argv, shell history, logs, swap, JS cannot zeroise bigint) | Medium / high | Viewing key only; file mode check; redacted wrapper; tests that secrets never appear; key-handling doc (CV-041) | A secret in any output |
| R8 | **Legal/accounting misuse of a disclosure package** (completeness not proven; holder can omit events; no signature; wrongly treated as an attestation) | Medium / high | Mandatory limitations; integrity is tamper-evidence only; recipients told to ask for the full range; counsel before real-world use (G-LEGAL) | Anyone asks to host packages or hold keys: refuse (G-LEGAL) |
| R9 | **Accounting treatment errors** (wraps booked as disposals; confidential receipts valued) | Medium / medium | Follow activity-ledger policy; journal only for known+priced; wrap reclass; cross-project request; "not tax advice" | n/a |
| R10 | **Spec drift.** v0.8.0 is a release candidate; `main` moved (2026-10-24); issue #949 says specs disagree with code | Medium / medium | Decode from Rust structs; `specs.ts` single table; drift watch (CV-045); pin the commit | Event layout change: update specs, schemas, decoder, replay together |
| R11 | **Disclosure feasibility.** D-sender may be impossible for transfers whose ephemeral was not wallet-derived; D-balance/aggregate not in the SDK | Medium / medium | Spike CV-030/035; statement matrix; no new circuits here | If no disclosure is feasible with the SDK, ship books only and say so |
| R12 | **Testnet resets or deployments vanish** | Medium / low | Fixtures committed with provenance; no reliance on a specific live contract in default tests | n/a |
| R13 | **Order ambiguity** from sources without `tx_application_order` | Medium / medium | Flag `W_ORDER`; amounts that depend on order become unknown | n/a |

## Open questions for the user
1. Continue past M2 without a named buyer? (R3)
2. May a throwaway testnet viewing key be committed as a fixture for ground-truth tests? (CV-015, G-SECRETS)
3. Which backend fallback is acceptable if the git dependency fails: vendor with attribution (needs programme-doc rows) or stop? (R4)
4. Who owns accounting policy for the wrap/reclass entries and the clearing account names? (R9)
5. Is there an accountant or auditor willing to look at a demo package so the format is shaped by a real reader? (outreach is yours, G-OUTREACH)
6. Should a draft go to OZ/brozorec proposing the completeness and ordering fixes, or to Tally/Lucent about interoperable disclosure packages? (drafts only)

## What would make us stop
- A gate changes direction (for example OZ publishes a ZK verifier and the banner conditions must be reconsidered through an ADR, never ad hoc).
- A secret appears in an output, or the replay shows an unexplained consistency mismatch.
- The only viable path needs hosted keys or decrypted data (G-LEGAL).
- Upstream ships the same slice.
