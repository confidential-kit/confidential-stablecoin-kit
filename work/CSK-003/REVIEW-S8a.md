<!-- SPDX-License-Identifier: Apache-2.0 -->
# CSK-003 S8a reviews (spec and security)

Saved by the Lead, 2026-12-06, condensed from two fresh-context read-only reviews. Neither ran `zkd run` or any verifier. No gate wording issue and no scope breach found.

| Id | Source | Sev | Finding | Decision |
|---|---|---|---|---|
| A1 | sec F4 | Medium | Regression row strings can inject Markdown (newline, backtick, `<!--`) into `report.md` | Fix now |
| A2 | sec F8, spec F6 | Low | `expected` accepts `none`; rows may omit `reject_kind`, `cpu_instructions`, `memory_bytes` though the schema requires them | Fix now |
| A3 | sec F9 | Low | Empty `regressions` message reads as if the family ran | Fix now (wording) |
| A4 | spec F2, F3 | Medium | No rejection test for the `/2` refusal branch, unknown schema, or a changed notice/gate status in `/3` | Add tests now |
| A5 | spec F4 | Medium | The `runcmd.rs` profile wiring is untested (code is correct as read) | Open gap, recorded |
| A6 | sec F1, F2 | High/Medium | Failed regression rows are not violations; expected value and identity are not recomputed. No writer of rows exists yet | S8b |
| A7 | sec F3, spec F8 | Medium | `zkd report` renders a row for any verifier; publication rule not enforced at render | S8b |
| A8 | sec F5, spec F1 | Medium | `differential.rs` expectations ignore the profile | S9; no `zkd run` before it |
| A9 | sec F6, spec F5 | Medium | Known-vulnerable control not marked and still counted | S10 |
| A10 | sec F7 | Low | `Verdict`, `Expectation`, `RejectKind`, case, circuit, flavour still parse `{"x":null}` | S8b |
| A11 | sec F10 | Low | Existed before: `budget.rs` multiply overflows on a huge cpu value in a hand-edited file | Not fixed (C12 is M12) |
| A12 | sec F11 | Info | AC8's tracked-tree search must include the combined `vk||proof||public_inputs` hash | S8c |
| A13 | spec F7 | Low | SPEC 3.4 first paragraph still says the schema file defines `/2` | Spec owner in S8b |

Also: the Implementer changed one constructor line in the unlocked in-crate test `schema_sync` (`zkd-report/src/lib.rs`). The spec reviewer found no assertion weakened. For the user to confirm at sign-off.

## From the fix-round implementer (not fixed in S8a)
| Id | Finding | Decision |
|---|---|---|
| A14 | The same Markdown injection exists, from before this step, in the Violations table (`cell.detail`) and in verifier record and header strings of `report.md` | S10, with a test first |
| A15 | On GitHub a backslash inside a code-span field shows doubled; `report.json` keeps the exact value | Accepted |

The fix-round code was not re-reviewed by a fresh reviewer.

## Fix-round re-reviews (2026-12-07)

Saved by the Lead, condensed from two fresh-context read-only reviews of the S8a tree after the fix round (A1-A4). Both ran `cargo test --offline -p sik-zkd-report -p sik-zkd-core` (pass). The security reviewer also mutated a scratch copy of the workspace; nothing in the repo was changed. Neither ran `zkd run`, a verifier or the network. No High or Medium finding. A1-A4 hold for every input tried.

| Id | Source | Sev | Finding | Decision |
|---|---|---|---|---|
| B1 | spec R1, sec F2 | Low | No test refuses a regression row with an extra key (`deny_unknown_fields` at `matrix.rs:120` can be deleted with every test passing) | Fix now: new locked test file |
| B2 | sec F1 | Low | The A1 test would still pass if `md_text_cell` stopped escaping `<` `>`, `[` `]` `(` `)`, `*` `_` `~`, `&` or the backtick | Fix now: same new test file |
| B3 | sec F3 | Low | Unicode bidi, zero-width and line-separator characters (U+202A-202E, U+2066-2069, U+200B, U+FEFF, U+2028, U+0085) reach `report.md` unchanged | S10, with A14 (one escaping step, test first) |
| B4 | sec F4 | Low | `Cell`, `VerifierRecord`, `WitnessHidingRow`, `ResultMatrix` lack `deny_unknown_fields`; schema says `additionalProperties: false` (existed before) | S8b, with A10 |
| B5 | sec F5 | Info | `ResultMatrix::new` builds a `/2` document; a future run path calling it would write a profile-less file | S8b (restrict or rename) |
| B6 | sec F6 | Info | Empty `artefact_id` / `artefact_sha256` / `source_rev` accepted by code, refused by schema | S8b, with the A6 pin checks |
| B7 | spec note | Info | Contract line "S8a / S10: verifier record carries its pins `role`" is not done in S8a; A9 moved it to S10. Whether adding `role` later is still `/3` is a Spec owner decision | Spec owner, S10 |

## Verifier findings for the user (2026-12-07, `EVIDENCE.md` S8a section)
- `cargo audit` exit 1 on all lockfiles, lockfiles unchanged vs HEAD (the advisory database was refreshed). Not caused by S8a.
  - `serde_json` 1.0.154: RUSTSEC-2026-0649, RUSTSEC-2026-0650 (stack overflow on untrusted input; `zkd report` parses matrix files with it). Fix: >=1.0.157, a semver-compatible lockfile update. It changes the root `Cargo.lock`, which AC15 forbids in CSK-003: needs the user's approval and its own ticket.
  - `curve25519-dalek` 4.1.3 and 5.0.0: RUSTSEC-2026-0620, reached only through `soroban-env-host` 29.0.1 (test host), not the engine's own crypto. Fix needs a `soroban-sdk` release. Tracked.
- A14 reproduced on this tree (Violations table breaks on a newline in `cell.detail`). Owned by S10.
- **User decision, 2026-12-07 (approval question in the session):** the `serde_json` bump is a separate small ticket after CSK-003. CSK-003 keeps the root `Cargo.lock` unchanged (AC15).

## Fix round 2 (2026-12-07)
B1 and B2: the Test author added `crates/zkd-report/tests/matrix_v3_guards.rs` (15 coverage tests, locked; they pass on today's code by design). Each of 12 mutants in a scratch copy (row `deny_unknown_fields` removed; each of 11 characters dropped from `md_text_cell` escaping) failed exactly its matching test. Logs: `logs/guards-S8ag.log`, `logs/guards-mutants-S8ag.log`. No production code changed. For the user to confirm: "escaped" accepts a backslash escape or a character reference; B2 covers `regressions[].detail` only.

## Sign-off
- 2026-12-07, user (approval question in the session): S8a signed off, including the one-line `schema_sync` constructor change, the "escaped" definition in `matrix_v3_guards.rs` and its `regressions[].detail`-only scope. Commit and push approved.
