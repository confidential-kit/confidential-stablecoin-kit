# zk-diff-harness: BUILD-PLAN

Estimates are `[E]`: the scaffold author's guesses in agent-sessions (one session is roughly half a day to two days of work), not measured. Wall-clock is dominated by two things measured on 2026-10-31 on a slow link (about 20 KiB/s to the npm registry; GitHub release downloads were faster): the toolchain download (3.5 min for both tools) and a cold `cargo check` of one adapter (10-12 min, mostly dependency fetch and the Soroban host build).

| Milestone | Tickets | Exit criteria | Estimate [E] | Needs the user |
|---|---|---|---|---|
| **M0 Foundations** | ZKD-001..009 | `scripts/check.sh` green; three adapters build from pinned commits with committed lockfiles; toolchain script verified on Linux (and macOS if available); VK reproduction automated for both profiles; witness-source decision written; `register` proven natively in both flavours with a committed, provenance-tagged fixture; `ProcessAdapter` hardened | 6-8 sessions, parallelisable (001, 002, 003, 009 are independent) | Decide ZKD-005 option if (A) cannot install; approve the pnpm git-install of the OZ SDK for witness generation |
| **M1 One circuit, three verifiers, first report** | ZKD-010..013 | `zkd run --circuits register` fills 6 cells; control rejects ZK proofs; `report.md` reviewed for wording | 3-4 sessions | Read the first report for tone (no overclaiming) |
| **M2 All six circuits** | ZKD-014..018 | 36 positive cells, metering for every accept, oracle agreement and public-input tables | 5-7 sessions | None |
| **M3 Negative, VK equality, witness hiding** | ZKD-019..025 | Standard + cross + ZK-field mutation suites run on the full matrix; zero accepts; crashes listed; VK equality 6/6 or exact diffs; witness-hiding rows | 6-8 sessions | Immediate routing of any `accept` of an invalid input (do not publish details) |
| **M4 Report and review package** | ZKD-026..030, 032, 034 | Schema-validated JSON, golden Markdown, reproduction guide, budget notes, flavour-enforcement note, review folder | 4-6 sessions | Review `drafts/` and decide what to send, to whom, when (G-OUTREACH) |
| **M5 Extensions** | ZKD-031, 033 | Written decisions on other candidates and on bb drift | 3-5 sessions | Licence permission for `ghxst` only if wanted |

Critical path: 003 -> 005 -> 014 -> 015 -> 016 -> 020 -> 022..025 -> 034. Everything on M0 except 005 and 006 can run in parallel on separate branches.

First credible deliverable [E: 2-3 weeks elapsed for one agent, less with parallel agents]: M0-M3 for the three active verifiers with one consolidated report. This aligns with option (a) in `zk_verifier_deep_dive.md` section 7 (a differential/fuzz harness over OZ's six circuits with accept/reject parity against `bb verify` and a budget table, offered upstream), which that note estimated at 3-4 weeks for the harness workstream [E, same note].

## What needs the user (collected)
1. Outreach: sending anything in `drafts/` to Nethermind (PR #38 thread), OZ (issue), or Perch (G-OUTREACH). Agents never post.
2. Any finding where a verifier accepts an invalid input: stop, tell the user, do not publish detail.
3. Licence permission if the `ghxst` verifier is ever wanted (no licence file).
4. Whether `reports/` is committed or kept out of git.
5. A macOS run to confirm the two darwin hashes (ZKD-003).
