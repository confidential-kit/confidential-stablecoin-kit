# zk-diff-harness: investor brief

<!-- SPDX-License-Identifier: Apache-2.0 -->

Tags: [P] measured or read in this project's recorded run (2026-11-08, `reports/latest/`), [S] stated by a third party and not reproduced here, [I] inference, [E] estimate. Gate G-ZK stays closed: this is evidence for reviewers, not an audit and not a proof of zero-knowledge.

## One line
An independent test bench that runs three Soroban UltraHonk verifiers against OpenZeppelin's six confidential-token circuits and reports, case by case, what each accepts, rejects, or crashes on, what it costs in Soroban CPU, and where it differs from the native reference verifier.

## Problem
- OpenZeppelin's `stellar-confidential` token verifies proofs on-chain with Nethermind's `rs-soroban-ultrahonk`, which implements only the non-ZK UltraHonk flavour, so the proofs on-chain are not zero-knowledge (audit finding CR-03) [S: discovery notes `zk_verifier_deep_dive.md`, `nethermind_zk_stance.md`, see `SOURCES.md`]. Until a ZK verifier ships, amounts are encrypted from the public, not zero-knowledge (G-ZK).
- A ZK port exists as an open pull request (PR #38) with no reviews or comments, and at least one more, Perch's `zk.rs`, says its delta audit is an open release criterion [S: `PRIOR-ART.md` section 1, read 2026-10-31]. Neither has been tested on OZ's real circuits by a third party that we could find (not a novelty claim; see `PRIOR-ART.md` section 5 for what was not searched).
- Maintainers deciding what to merge need cheap, reproducible evidence. Writing it per verifier by hand is slow and each repo only tests its own toy circuits.

## What it does
- Proves each of OZ's six circuits (register, withdraw, transfer, spender_transfer, set_spender, clawback) in both flavours with the pinned `nargo` 1.0.0-beta.11 and `bb` 0.87.0, using OZ's own synthetic test-vector witnesses (no keys, no real data).
- Runs every verifier as a Soroban probe contract inside the Soroban test host, meters CPU and memory per call, and compares each verdict with native `bb verify`.
- Runs rejection suites: byte flips, truncation and extension, public-input value, order, count and alignment, seeded single-bit fuzz, proofs and keys from the wrong circuit, wrong flavour required.
- Re-derives OZ's six verification keys from source and checks them byte for byte.
- Writes `matrix.json`, `report.md` and a static report page. Every number on the page links to the file and date it came from.

## Who it is for
Reviewers and maintainers at OpenZeppelin, Nethermind and the Stellar ecosystem who must decide which ZK verifier to adopt; auditors who want a fixed test corpus; later, teams building their own Soroban verifiers who can run the same suite.

## Measured today [P] (one recorded run, 2026-11-08, this machine: Linux x86-64, 4 shared cores, 800 s)
| Measure | Result |
|---|---|
| Cases / cells | 756 cases, 2,268 verifier cells (6 circuits x 2 flavours x 3 verifiers, plus mutations) |
| Valid proofs handled as each verifier claims | 36 of 36 (non-ZK control rejects ZK proofs, as designed; both ZK ports accept both flavours) |
| Invalid inputs accepted by any verifier | 0 of 2,220 exercised negative cells (12 further negative cells are not applicable: the non-ZK control has no ZK entry point, so they were not run; none among the cases run, not a proof that none exist) |
| Crashes (trap or panic instead of a clean reject) | 0 |
| Verdicts equal to native `bb verify` | 1,830 of 1,890 compared; all 60 differences are the same family: `bb` accepts a proof with trailing bytes appended, every port rejects it (ports stricter than the reference) |
| OZ verification keys rebuilt byte for byte | 6 of 6 |
| Soroban CPU, non-ZK proofs | 78.8M to 83.5M instructions per verification, all three verifiers (400M per-transaction limit) |
| Soroban CPU, ZK proofs | PR #38 port 116.9M to 121.0M; Perch 112.3M to 116.3M (test-host cost model, not a network fee) |
| Witness-hiding sanity | 5 proofs of one witness per circuit: non-ZK all identical, ZK all different. Necessary, not sufficient for zero-knowledge. |

Third-party self-reported costs (PR #38 body 135.1M CPU; Perch 131.0M; Nethermind blog about 80M non-ZK) are [S], on different circuits; our non-ZK figure is consistent with the Nethermind one and our ZK figures are lower than the self-reported ones. We make no claim that either confirms the other.

## Why Stellar
The target is Soroban's own execution budget: whether a ZK UltraHonk verification fits one transaction (it does in the test host, at roughly 30 percent of the CPU limit [P]), and how it compares with the non-ZK path that OZ ships. That question only has meaning on Soroban's cost model and host, which is why the metering runs the verifiers as Wasm in the Soroban test host.

## Roadmap
1. Per-field ZK-only mutations (ZKD-024), seeded fuzz beyond the standard suite (ZKD-019), JSON Schema validation (ZKD-026).
2. Online pin verification and a CI recipe (ZKD-002, ZKD-028); a second matrix for other candidates (ZKD-031).
3. Re-run on moved pins with a report diff (ZKD-032); an upstream review package (ZKD-034). Drafts for maintainers exist in `drafts/` and are not sent: the user decides outreach (G-OUTREACH).

## Risks and gates
- G-ZK closed: nothing here is "zero-knowledge" evidence. G-VALUE closed: no network writes of any kind. G-SECRETS: no keys; witnesses are OZ's synthetic vectors.
- Evidence is bounded by the cases run; a clean result is not a soundness argument. `bb`'s own ZK mode is not audited here.
- Pins can move (PR #38 is a fork branch). Adoption depends on third parties (Nethermind, OpenZeppelin) and cannot be forced from here.
- A real accepted-invalid result would be reported privately first (`AGENTS.md` rule 3); the page shows counts, not bytes.

## What launch needs
Static hosting for the report page; optional crate or binary release of `zkd`; a decision by the user on whether `reports/` is tracked and on sending drafts; later, an external review of the harness if it is ever used as a merge gate. See `DEPLOY.md`. Nothing is deployed and there is nothing to deploy on-chain.
