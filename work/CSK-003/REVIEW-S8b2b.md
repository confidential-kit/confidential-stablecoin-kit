<!-- SPDX-License-Identifier: Apache-2.0 -->
# CSK-003 S8b-2b reviews (spec and security)

Saved by the Lead, 2026-12-08, condensed from two fresh-context read-only reviews of the uncommitted S8b-2b diff on HEAD 63e8cc3 (`crates/zkd-report/src/lib.rs`: Violations listing of regression rows, the "None recorded." rule, non-`pub` `row_violates`, C5 comments; locked `crates/zkd-report/tests/regression_violations.rs`). Spec: the change does what CONTRACT S8b-2b and SPEC 3.3/3.4 ask; one test gap. Security: no blocking finding; one way around the new "None recorded." rule through the older cell `detail` rendering. Both reviewers report `cargo test -p sik-zkd-report` passing in their own sessions [I: not evidence; partial runs]. The spec reviewer traced the dependency graph: `sik-zkd-verifiers` does not depend on `sik-zkd-report`, so the code of this diff is not linked into the CSK-005 test binaries (`EVIDENCE.md`, Step S8b-2b). The Implementer's last full workspace run (`logs/green-s8b2b-g1.log`) failed two `process_group_timeout` tests at load about 19; the failure is attributed to load (TASKS L1) [I]. The Verifier's two full runs (rows 2 and 5) passed.

| Id | Source | Sev | Finding | Decision |
|---|---|---|---|---|
| G1 | sec F1 | Should-fix | A violating cell's `detail` has only `\|` escaped (older code, A14, assigned to S10). A detail holding line breaks can print a fake "None recorded." line and move the new row table under another heading, which defeats this step's C1 rule. Reachable through the CLI: `check_regressions` checks rows only [I: reviewer's scratch reproduction, deleted, not recorded] | User 2026-12-08: fix now, test first. Cell `detail` and case name in the Violations table go through `md_text_cell`; the 2026-11-08 `/2` file has no violations, so its pinned render hash is not expected to move |
| G2 | spec F1 | Should-fix (test gap) | No test feeds hostile text to the new row table: `str::lines()` does not split on a lone CR, and the locked A1 payload test never reaches a violating row. A wrong escaper in the Violations row table (`one_line` only, raw `artefact_id`) passes every test [I; later shown by mutants M2 and M4 in `logs/red-s8b2b-g2-mutants.log`] | User 2026-12-08: add a locked test file (A1 payloads against a violating row and, with G1, a violating cell; lone CR counted as a line break) |
| G3 | spec F2, sec F2 | Should-fix (C5 wording) | `md_text_cell` comment's list of what passes unchanged leaves out ASCII space, tab, C0 controls other than CR/LF (NUL, BS, VT, FF, ESC) and DEL; backspaces can hide a glyph from a terminal reader [I] | Implementer rewords in the fix round; C0/DEL added to the B3/S10 item |
| G4 | spec F3, sec F3 | Follow-up (older, S8a) | `md_code_cell` writes `\` as `\\`; a code span does not process escapes, so a renderer may show it doubled [I]. Unreachable through the CLI (pinned values hold no backslash) | Noted; comment already says renderer behaviour is not checked |
| G5 | sec F4 | Follow-up | `row_violates` copies `Cell::is_violation` | S8b-3b may move it to `RegressionRow::is_violation()` when the run exit status needs it |
| G6 | sec F5 | Follow-up | `zkd report` has no C18 stop: a hand-built `/3` row `nethermind_pr38` accept-vs-reject is listed under Violations and written. SPEC 3.3's exit-4 stop covers `zkd run` and replay only | Spec owner adds a "cannot catch" line |

## Decisions
- 2026-12-08, user (approval questions in the session): G1 fixed in S8b-2b with tests first; G2 new locked test file.
- 2026-12-08, user: amended S8b-2b contract text approved; the disagreement-table case name stays with S10.

## Re-review of the fix round (2026-12-08)

Two fresh-context reviews of G1-G3. Spec: no correctness finding; G1 done exactly (`lib.rs` Violations cell table, case name and detail via `md_text_cell`; disagreement table untouched per decision); G2 test matches the contract item, all six mutants caught [I for the reviewer; recorded in the Test author's `logs/red-s8b2b-g2-mutants.log`, not reproduced by the Verifier]; G3 comment lists exactly what `md_text_cell` leaves unchanged; S10 carried items consistent; `/2` render pin held (`EVIDENCE.md`, Step S8b-2b, rows 2 and 5). Info note: the `md_code_cell` comment's "Not covered" list does not name C0 controls and DEL, while "Nothing else is changed" is accurate; reach is library callers only. Security: the fix holds inside `## Violations` for every payload tried [I: reviewer's scratch probes, deleted, no run recorded].

| Id | Source | Sev | Finding | Decision |
|---|---|---|---|---|
| H1 | sec F1 | Medium | The disagreement-table case name (`lib.rs:406`, raw), and the header and verifier record strings (rest of A14), come before `## Violations`. A hand-edited matrix can use them to print a fake `## Violations` / "None recorded." above the real section, or to open an unclosed `<!--` that hides the real section in a CommonMark view [I: rendering not run]. Reachable through `zkd report`, which checks rows, not cells. Applies to the most serious violation (expected reject, observed accept, compared) | User 2026-12-08: stays with S10 (escaping these fields changes `/2` bytes pinned by a locked test); Spec owner states the reach in the contract now: until S10, C1's "None recorded." rule holds for the `## Violations` section's own lines in the raw file, not for what a reader sees; S10 must land before any report is published |
| H2 | sec F2 | Low | C0 escape sequences other than `ESC [` (`ESC c`, `ESC M`, `ESC 7/8`) and U+009B pass in `detail` and case name; in a terminal they can move the cursor and overwrite or clear printed lines [I] | Widen the B3/S10 item |
| H3 | sec F3 | Info | U+2028/2029, NEL, VT, FF are not CommonMark line endings; no line or "None recorded." added in the reviewer's scratch probes [I: probes deleted, no run recorded]; some viewers may show them as breaks [I] | B3, S10, as recorded |
| H4 | sec F4 | Info | No input size limit; linear time, no panic [I: reviewer's probe, not recorded] | No action (local tool) |
| H5 | spec N1 | Info | `md_code_cell` comment does not list C0/DEL under "Not covered" | No change required; note for S10 |

- 2026-12-08, user (approval question in the session): H1 stays with S10; the contract wording is fixed now.

## Sign-off
- 2026-12-08, user (approval question in the session): S8b-2b signed off on the tree of `EVIDENCE.md` "Step S8b-2b, final re-run (2026-12-08)" (diff hash `c0da2e80...cb21` without `EVIDENCE.md`), including the H-round contract wording and the claims-audit wording fixes. Commit and push approved.
