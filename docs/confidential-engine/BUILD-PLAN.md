# BUILD-PLAN: confidential-engine

> **DEMO-ONLY.** Estimates are `[E]`: unmeasured, for a team of 3 to 4 engineers plus a part-time cryptographer. Dates anchor to ROADMAP.md (Phase 1 weeks 2 to 8: threat model, spec, stage-1 contracts on testnet; Phase 2 weeks 8 to 16: external review, stage-2 decision).

| Milestone | Scope (tickets) | Exit criteria (all checkable) | Estimate [E] | Needs the user |
|---|---|---|---|---|
| **M0 Scaffold (done 2026-10-31)** | Docs, skeleton, vector format, cost model, bench harness | `scripts/lint.sh`, `scripts/test.sh`, `scripts/build-wasm.sh` pass; every `todo!` carries a ticket | done | Review of this scaffold; go/no-go on Phase 1 |
| **M1 Facts** | CE-001, 003, 004, 005, 006, 007, 008, 011, 012, 040 (CE-002 once CE-003 lands) | Measured cost table filled (local and testnet); ADRs for SDK, library, `H`, limbs, issuer auth, channels, key derivation; spec frozen at v0.1 and tagged; claims linter in CI | 3 to 4 weeks | Decision on the SDK/CONVENTIONS conflict; engage an external cryptographer for Gate A (outreach is the user's) |
| **Gate A** | Design review of CRYPTO-SPEC/SPEC/THREAT-MODEL/DISCLOSURE | Written report; findings closed | 2 to 3 weeks, overlaps M1/M2 start | Choose and contract the reviewer |
| **M2 Stage-1 testnet candidate** | CE-013 to CE-026, 027, 028, 033, 034, 038 | End-to-end testnet flow (register, wrap, merge, transfer with and without auditor, unwrap) on throwaway keys; independent implementation reproduces vectors both directions; transfer under 60M CPU on testnet; fuzz and mutation suites green; DEMO-ONLY banner in metadata | 8 to 10 weeks | An issuer or pilot design partner (named) and its jurisdiction; counsel on the pilot shape |
| **M2 decision point** | Re-read OZ ZK-verifier status (PR #38, OZ README), SDF statements | PRIOR-ART.md updated with date; written continue/reposition/stop decision | 1 day | Decide |
| **M3 Hardening and review** | CE-029 to CE-032, 035, 037, 039; Gate B audit | Audit closed with no open high; disclosure library and threshold verification with vectors; cost gate in CI; audit package; stage-2 rubric evaluated with evidence | 6 to 10 weeks plus audit scheduling | Fund the audit; contact the audit firm; approve caps if a capped pilot is considered (G-VALUE, written) |
| **M4 Stage 2 (conditional)** | CE-036, new tickets | Only after AUDIT-PLAN.md section 7 yields GO; two audits; bounty; soak in `ProofAndIssuer` | 6 to 9 months total engineering to an audited candidate [E: survey R2] | All of S1, S9, S10 |

Dependencies on outside events: Protocol 30 votes (testnet 2026-11-03, mainnet 2026-11-23): re-run CE-001/002 afterwards. Nethermind/OZ ZK verifier merge and audit (could end or redirect the project). DTCC publishing Stellar requirements (no effect on this project beyond demand).

What needs the user, consolidated: Phase 1 go/no-go; the SDK-pin exception; naming a pilot issuer and jurisdiction; engaging cryptographer, audit firm and counsel (G-OUTREACH, G-LEGAL); capping and approving any value (G-VALUE); publishing a security contact; deciding whether and how to ask Nethermind/OZ about the ZK verifier timeline (agents draft only).
