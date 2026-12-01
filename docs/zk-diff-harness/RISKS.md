# zk-diff-harness: RISKS

Gates touched (`docs/GATES.md`): **G-ZK** (closed; this project must never be read as opening it), **G-LICENCE** (git dependencies only, nothing copied), **G-OUTREACH** (drafts only), **G-SECRETS** (synthetic witnesses), **G-CRYPTO** (no hand-written cryptography in this repo), **G-NOVELTY** (see `PRIOR-ART.md`). G-VALUE, G-LEGAL, G-DTCC: not touched.

## Risks
| # | Risk | Likelihood / impact [I] | Mitigation | Trigger to stop or change course |
|---|---|---|---|---|
| R1 | **Misread as an audit or ZK assurance** | High / high | Notice and G-ZK line in every output (tested); disclaimers on the statistic; README and SPEC non-claims; report generator refuses matrices without them | Any reviewer or press use that says "verified zero-knowledge"; fix wording immediately |
| R2 | **No upstream uptake**: Nethermind has not touched PR #38 in 113+ days, has closed or ignored external PRs and re-implements maintenance work itself [P: nethermind_zk_stance.md sections 1-2, 6]; OZ is dependent, not driving | High / medium | The harness is useful on its own (Perch and any fork can use it); drafts are short and specific; the escalation path (b) in the deep dive is the user's call | After a review-ready report plus 4-6 weeks with no maintainer engagement, ask the user whether to stop at "published evidence" |
| R3 | **Pins rot**: PR #38's fork branch, Perch `main` and Nethermind `main` move; a pin can be force-pushed away | Medium / medium | Full-SHA pins; `zkd pins verify --online` (ZKD-002); `zkd report-diff` (ZKD-032) | A pinned commit becomes unreachable: re-pin, re-run, note it in the report |
| R4 | **Witness source for five circuits unresolved** (ZKD-005); the OZ SDK git install took over 4.5 min without finishing on the scaffold author's link | Medium / high (blocks M2) | Three options with a decision rule; `register` already works | If neither (A) nor (B) yields valid witnesses for all five, ship `register` + whatever works and report coverage honestly |
| R5 | **Soroban metering API unclear** (ZKD-008) | Medium / medium | Spike with a decision rule; report states what is measured | If per-call attribution is impossible, report whole-`Env` totals and say so |
| R6 | **A verifier accepts an invalid input** | Low-medium / very high | Stop, tell the user, no public detail; negative tests are rejection tests only, no exploit tooling | Any `accept` in a negative cell |
| R7 | **Verifier crashes (panic/trap) instead of rejecting** | Medium / medium | Crash is its own verdict and counts as a violation; adapters never self-report it | Listed in the report; DoS-shaped finding for reviewers |
| R8 | **bb 0.87.0 is 17 months old** (Aztec is at v6.0.0, 2026-10-22 [P: notes]); a bb bump invalidates proofs, VK size and verifier ports | Medium / high long-term | Pin the toolchain; ZKD-033 spike; second matrix for newer bb (ZKD-031); never mix VKs across bb versions | OZ or Nethermind announces a bb bump: open ZKD-031 |
| R9 | **Licence misstep**: `ghxst` has no licence; `zicket` has only a crate-level MIT; Perch's vendored crate is MIT inside an Apache-2.0 repo | Low / medium | Git dependencies only; no copying; `pins/verifiers.json` records licences; `ghxst` excluded | Anyone proposes vendoring a source file: stop, file a programme-doc request (`docs/THIRD_PARTY.md`, `NOTICE`) |
| R10 | **Supply chain**: the toolchain script downloads binaries; adapters pull git dependencies | Low / high | SHA-256 verified before unpacking; pins from three sources agree for linux-x86_64 (downloaded and hashed myself, Perch script, GitHub digest); darwin hashes not independently downloaded | Hash mismatch: the script exits 1 and installs nothing |
| R11 | **Same witness reused across runs weakens the statistic** | Low / low | The statistic's only claim is "flag did something"; disclaimers | n/a |
| R12 | **Native `bb` is also unaudited for `--zk`** (Aztec's property; audit history not verified [U]) | Medium / medium | Say so in reports; agreement with `bb` is evidence of port fidelity, not of security | n/a |
| R13 | **Solo-maintainer ecosystems**: all three verifiers and the OZ SDK are small-team or individual repos | Medium / low | Pin and re-verify; do not depend on their CI | n/a |
| R14 | **Cost of running**: adapters take 10-12 min cold; CRS download needs network once | Low / low | Documented; cache keys in ZKD-028 | n/a |

## Open questions for the user
1. Which of the three active verifiers matters most to you commercially or strategically (affects report emphasis)?
2. Is publishing the report (and drafts) acceptable under your first-mover strategy, and under what name? The scaffold writes nothing that names you or a company.
3. Should `reports/` be git-tracked? Large artefacts will not be.
4. Do you want a macOS run for the darwin hashes (ZKD-003), or is Linux enough?
5. If Nethermind engages, do you want to offer the harness upstream (as a repo or as PRs to theirs)? That decision is outreach and yours.
6. Should the second matrix (newer bb, Boundless branch) be funded in this programme or left to upstream?

## What would make us stop
- A gate changes: if G-ZK ever opens, update the notice constants and every doc in one change, with an ADR.
- Nethermind merges and releases a ZK verifier and OZ adopts it: the harness shifts from "evidence for a port under review" to "regression suite for the released crate"; re-plan with the user.
- Findings that are soundness bugs: stop the public track, hand to the user.
- Legal or licence objection from an author: remove the affected pin.
