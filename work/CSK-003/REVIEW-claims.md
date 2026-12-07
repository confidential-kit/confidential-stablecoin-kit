<!-- SPDX-License-Identifier: Apache-2.0 -->
# CSK-003 S7 claims audit

Saved by the Lead, 2026-12-05, condensed from the Claims auditor's read-only report. `scripts/check-claims.sh` does not exist at the root; the engine's linter passes but covers none of the S7 files. No G-ZK, G-NOVELTY or G-CRYPTO wording violation found. Accuracy findings:

| Id | Sev | Finding | Where |
|---|---|---|---|
| K1 | Medium | Final failure message says nothing unverified was kept; not always true | fetch-forgery.sh |
| K2 | Medium | Inference about f52bb4eb written as fact | UPSTREAM-FACTS, SPEC 2.4 |
| K3 | Medium | On-disk claims tagged more strongly than their source; "not a fetch by us" too strong | SPEC 2.4, UPSTREAM-FACTS |
| K4 | Medium | Pins notes state planned behaviour and upstream claims as ours | forgeries.json |
| K5 | Low | Source diff and REPORT.md facts had no recorded command | UPSTREAM-FACTS, SPEC 2.4 |
| K6 | Low | Wording ahead of what was done ("demonstrated", "S11 measures", symlink limit) | UPSTREAM-FACTS, SPEC 2.4, script |
| K7 | Low | Small overstatements in the S7 evidence section | EVIDENCE.md |
| K8 | Low | REVIEW-S7 C18 line and counts unclear | REVIEW-S7.md |

Not checked by the auditor: upstream sources, test runs, hashes. Lead handled K2, K3, K5, K6 in UPSTREAM-FACTS and K8 in REVIEW-S7.

## Dispositions added after the final verify run (Lead, 2026-12-05)
- K1: fixed in `fetch-forgery.sh` (new final failure message).
- K4: fixed in the `forgeries.json` note strings.
- Not re-audited and not re-reviewed: the last script, pins, SPEC 2.4 and UPSTREAM-FACTS edits.
- Open nit: SPEC 2.4 and one UPSTREAM-FACTS bullet say the `f52bb4eb` file list was not recorded; a later UPSTREAM-FACTS bullet records it (57 files, tail listed). The text understates what is recorded.

# CSK-003 S8a claims audit

Saved by the Lead, 2026-12-06, condensed. No G-ZK, G-NOVELTY or G-CRYPTO wording breach found. `scripts/check-claims.sh` does not exist; the engine's linter passes and covers none of this diff. `EVIDENCE.md` was not in scope; no tests run.

None of these is fixed in S8a. No writer of regression rows exists yet and no `zkd run` may happen before S9.

| Id | Sev | Finding | Owner |
|---|---|---|---|
| C1 | Medium | "Violations: None recorded." looks at cells only, not regression rows | S8b (with A6) |
| C2 | Medium | No line saying what a rejected regression artefact does not show | S10 (AC13), before any report with rows is shared |
| C3 | Low | "published" in heading, doc comments and schema is not enforced yet | S8b |
| C4 | Low | Doc comment says any other `/2` combination is refused; explicit `null` is accepted | S8b |
| C5 | Low | Escaping comment overstates: GitHub mentions and similar linking not covered (inferred) | S8b |
| C6 | Info | `runcmd.rs` comment says versions "were just checked"; the check runs after | S9 |
| C7 | Info | `profile.rs` mentions `--prover-profile`, which does not exist yet (existed before) | S9 |

# CSK-003 S8b-1 claims audit

Saved by the Lead, 2026-12-07, condensed. No G-ZK, G-NOVELTY or G-CRYPTO breach. `scripts/check-claims.sh` does not exist; the engine's linter passes and covers none of this diff; the auditor ran an `rg` sweep instead. D8 (`"zero_knowledge"` as a fake unknown key in a test) is not a claim: no change.

| Id | Sev | Finding | Decision |
|---|---|---|---|
| E1 | Low | CONTRACT "cannot catch" B5 line said only a "future" path is unguarded; `report.json`/`report.md` in `run` are protected only by order | Fixed by the Lead (wording) |
| E2 | Low | SPEC 3.4 and CONTRACT say `zkd report` renders `/2` "read-only"; it does not check that the output dir differs from the input's location | Fixed by the Spec owner (wording, 2026-12-07) |
| E3 | Low | `REVIEW-S8b1.md` said the reviewers' partial test runs "pass" without a recorded run | Fixed by the Lead (wording) |
| E4 | Info | UPSTREAM-FACTS addendum used a shortened cache path; two copies exist in the cache | Fixed by the Lead (full path, managed folder named) |
| E5 | Info | Locked `pins_duplicate_ids.rs:28` comment: "a real commit that is NOT any pin" (it is `demonstrated_against` in forgeries.json, not a verifier `rev`) | Note only; locked file |
