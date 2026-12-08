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

# CSK-003 S8b-2a claims audit

Saved by the Lead, 2026-12-08, condensed. No must-fix. No G-ZK, G-NOVELTY or G-CRYPTO breach; the engine's `check-claims.sh` passes and covers none of this diff, so the auditor ran an `rg` sweep of every added line (every hit negated, a role name, an ordinal, AC8's "private-first" or a correct scope statement). AC8 clean by the auditor's own search. `EVIDENCE.md` reports the failed first full run (row 2) honestly; no "all runs passed" claim anywhere.

| Id | Sev | Finding | Decision |
|---|---|---|---|
| F1 | Should-fix | SPEC 3.3 and 3.4 state the S8b-2b row-violation listing and "None recorded." rule in the present tense; `to_markdown` does not do it yet | User 2026-12-08: Spec owner prefixes "From CSK-003 step S8b-2b" |
| F2 | Should-fix | SPEC 3.4 "Regression artefacts are not cells" states S8b-3a behaviour as present fact | User 2026-12-08: Spec owner names the step |
| F3 | Should-fix | `EVIDENCE.md` says `process_group_timeout` was not re-run alone; the Lead re-ran it 3 times afterwards (`logs/lead-s8b2a-pgt-rerun.log`, 6/6 each, load 11.7-13.1; the log records no command, pipefail, HEAD or exit status, so it is information, not evidence) | Verifier addendum at the re-run |
| F4 | Should-fix | `EVIDENCE.md` lists "a git fetch" among other programs; no log shows it | Verifier addendum at the re-run |
| F5 | Should-fix | `REVIEW-S8b2a.md` stated reviewer results without a recorded run | Fixed by the Lead (tagged [I]) |
| F6 | Should-fix | `pins.rs` field docs read as checked guarantees; SPEC 3.4 "`forgeries.json`" means the copy compiled into the binary | Implementer adds a "not checked by this loader" line; Spec owner adds "as compiled into the binary" (user 2026-12-08) |
| F7 | Note | `pins.rs` "of each pinned artefact" true only while one artefact is pinned | Implementer rewords |
| F8 | Note | CONTRACT E8 line lists two extra rules of locked `forgery_pins.rs`; it has three (repeated file SHA-256 too) | Spec owner |
| F9 | Note | SPEC 2.4 "of this paragraph" points at the wrong paragraph | Spec owner (user 2026-12-08) |
| F10 | Note | Locked `report_regression_checks.rs:9-10` "(today `zkd report` renders every row and exits 0)" is stale since S8b-2a | With F9/K5 in TASKS, user-run script |
| F11 | Note | S8b-2a size "~100 [E]"; measured 134 added, 2 removed | Spec owner adds the measured figure |
| F12 | Note | `EVIDENCE.md` header "four sections" stale (older); PID-loop age untagged | Verifier addendum at the re-run |
| F13 | Note | `REVIEW-S8b2a.md` "Complies with SPEC 3.4 as written", overtaken by the new paragraph | Fixed by the Lead ("as it stood on 2026-12-07") |
| F14 | Info | Row refusals print the verifier and artefact ids; cell refusals (S8b-3a) will not, by user decision 2 of 2026-12-08. No verdict or hash printed | No change |

# CSK-003 S8b-2b claims audit

Saved by the Lead, 2026-12-08, condensed. One must-fix. No G-ZK, G-NOVELTY or G-CRYPTO breach (rg sweep of every added line; the engine linter covers none of this diff; "hide"/"fake" describe report structure only). AC8 clean (full values and 8-character prefixes). Nothing claims "None recorded." is reliable for a reader before S10. The Implementer's failed last full run and the Verifier's two passing runs are stated plainly in `EVIDENCE.md`.

| Id | Sev | Finding | Decision |
|---|---|---|---|
| M1 | Must-fix | CONTRACT G6 line described the exit-4 stop of `zkd run` / `zkd forgery replay` as if it exists; neither exists in code yet (S8b-3b, S8c) | Spec owner rewrites with [I] and "not yet built" |
| S1 | Should-fix | S8b-2b size cell lacks the measured 63+/12- | Spec owner adds it |
| S2 | Should-fix | EVIDENCE compares 41 code lines with a ~35 estimate that counted comments | Verifier correction at the re-run |
| S3 | Should-fix | The H-round contract text has no recorded approval | Asked at S8b-2b sign-off |
| S4 | Should-fix | EVIDENCE row 5 lists "claims" among check.sh steps; the engine linter scans none of this step's files | Verifier correction at the re-run |
| S5-S7 | Should-fix | `REVIEW-S8b2b.md` reviewer claims without recorded runs; CSK-005 inference untagged | Fixed by the Lead ([I] tags, sources) |
| S8 | Should-fix | Terminal-effect claims untagged (lib.rs comment, CONTRACT, REVIEW) | Implementer, Spec owner, Lead add [I] |
| S9 | Should-fix | CONTRACT "It covers line breaks and ASCII punctuation" over-states (`-` unescaped; code spans escape `\` and `\|` only) | Spec owner rewords |
| N1 | Note | lib.rs [I] tag on the wrong clause | Implementer |
| N2-N4 | Note | H1 line wording, G4 tag, backed [I] notes | Spec owner |
| N5 | Note | EVIDENCE "known load failure" untagged | Verifier correction |
| N6 | Note | "private" in the Rust-visibility sense | `REVIEW-S8b2b.md` now says non-`pub`; EVIDENCE left (append-only) |
| N7 | Note | "hide"/"fake" uses are structural | No change |
| N8, N9 | Note | Locked test comment cites SPEC 3.3 for the `none` refusal (it is in `matrix.rs`); Expected written as "Reject" in the cell table, "reject" in the row table | S10 (needs the user-run lock update anyway) |
| N10 | Note | In code spans every escape sequence passes; library callers only | Covered by H5, S10 |
| N11, N12 | Note | REVIEW G2 and H4 claims scoped and tagged | Fixed by the Lead |
