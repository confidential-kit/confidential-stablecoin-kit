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
